//! Static sea ice and icebergs in flight. Older icehouses use reconstructed
//! coastlines and a stage-scale temperature proxy.
mod ancient;
mod phanda;
use super::*;
use crate::fly_camera::FlyState;
use bevy::math::DVec2;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::maritime::lanes::standing_depth_at;
use timefly_core::terrain::blended_water;

#[derive(Component)]
pub(super) struct Ice;

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ScatterMaterial>,
    palette: &Handle<Image>,
    water: &ScatterWater,
) {
    let look = ScatterLook {
        texel: UVec4::new(0, 0, SCATTER_MODE_SOLID, 1),
        colour: Vec4::new(0.01, 0.045, 0.18, 0.004),
        pull: Vec4::new(WATER_PULL_M, WATER_DEPTH_PULL, EARTH_RADIUS_M, 0.0),
        light: Vec4::new(BOULDER_SHADE_FLOOR * full_sun_illumination(), 0., 0., 0.),
        ..ScatterLook::ZERO
    };
    let material = materials.add(scatter_material(palette, look, water));
    let shapes = (0..8).map(|i| meshes.add(shape(i))).collect();
    commands.spawn((
        Name::new("Polar ice"),
        Ice,
        ScatterSet::empty(ScatterKind::Ice),
        ScatterAnchor::default(),
        ScatterPool::new(shapes, material, ScatterRange::Abrupt(8000.)),
    ));
}

fn hash(mut n: u32) -> u32 {
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
    n ^ (n >> 16)
}

// Ragged polygon with a submerged skirt and a smaller, tilted crown.
pub(super) fn shape(k: u32) -> Mesh {
    let (height, taper) = match k {
        0..=3 => (0.006, 0.96),
        4 | 5 => (0.24, 0.84),
        _ => (0.55, 0.48),
    };
    let mut points = vec![Vec3::ZERO, Vec3::Y * height];
    points[0].y = -height;
    let mut faces = Vec::new();
    for i in 0..9 {
        let a = i as f32 * std::f32::consts::TAU / 9.;
        let h = hash(91 * k + i + 1);
        let r = 0.73 + (h & 255) as f32 * 0.001;
        let edge = Vec3::new(a.cos(), 0., 0.79 * a.sin()) * r;
        points.push(edge - Vec3::Y * height);
        points.push(edge * taper + Vec3::Y * height * (0.62 + ((h >> 8) & 255) as f32 * 0.002));
        let b = 2 + i * 2;
        let c = 2 + (i + 1) % 9 * 2;
        faces.extend([
            [0, b, c],
            [1, c + 1, b + 1],
            [b, b + 1, c],
            [c, b + 1, c + 1],
        ]);
    }
    flat_mesh(&points, &faces)
}

// Stylised probabilities per cell. Broad discharge pulses, not measured densities.
// Heinrich 1 (Hodell et al., doi:10.1002/2016PA003028) and Antarctic
// meltwater pulse 1A (Weber et al., doi:10.1038/nature13397).
fn coverage(lat: f64, lon: f64, age: f64, sea: f64, rise: f64) -> (f64, f64) {
    if age > LIMIT {
        return (0., 0.);
    }
    let pulse = |peak: f64, width: f64| (1. - (age - peak).abs() / width).max(0.);
    let atlantic = (42.0..=70.).contains(&lat) && (-65.0..=-10.).contains(&lon);
    let discharge = if age > 26_000. && (atlantic || lat <= -54.) {
        // A global proxy only. Sea-level rise does not identify a source ice sheet.
        ((rise - 15.) / 60.).clamp(0., 1.)
    } else if atlantic {
        pulse(16_200., 1500.)
    } else if lat <= -54. {
        pulse(14_600., 1000.)
    } else {
        0.
    };
    // Lower glacial sea level is a proxy for a colder background climate.
    let cold = (-sea / 120.).clamp(0., 1.);

    let greenland = (59.0..=84.).contains(&lat) && (-65.0..=-10.).contains(&lon);
    let pack = if lat < 0. {
        (-lat - 59.) / 11.
    } else if greenland {
        (lat - 61.) / 15.
    } else {
        (lat - 72.) / 9.
    };
    let base = if greenland || lat <= -59. { 0.025 } else { 0. };
    (
        (pack + 0.45 * cold).clamp(0., 0.94),
        base + 0.06 * discharge,
    )
}

const LIMIT: f64 = 798_000.;
/// Rise toward the present over eight millennia, smoothing short fluctuations
/// in the Spratt & Lisiecki stack. Keep both endpoints inside the record.
fn rise_m(age: f64, sea: impl Fn(f64) -> f64) -> f64 {
    let older = (age + 4000.).min(LIMIT);
    sea((older - 8000.) / 1e6) - sea(older / 1e6)
}

pub(crate) const STEP: f64 = 320.;
pub(crate) fn field(g: &RegionGrid, cell: IVec2, rise: f64) -> Arc<[ScatterInstance]> {
    let basis = g.spec.frame().basis();
    let old = if g.spec.snapshot.0 > LIMIT {
        let Some(c) = ancient::climate(g.spec.snapshot.myr()) else {
            return Arc::from([]);
        };
        Some(c)
    } else {
        None
    };
    let mut sources = std::collections::HashMap::new();
    let mut out = Vec::new();
    for z in cell.y - 28..=cell.y + 28 {
        for x in cell.x - 28..=cell.x + 28 {
            if let Some((instance, _)) = cell_ice(g, basis, x, z, rise, old.as_ref(), &mut sources)
            {
                out.push(instance);
            }
        }
    }
    out.into()
}

// Ships only sail in the historical part of the recent reconstruction.
// At these ages coverage is independent of the older sea-level rise proxy.
pub(crate) fn historical_cell(g: &RegionGrid, x: i32, z: i32) -> Option<(ScatterInstance, f64)> {
    cell_ice(
        g,
        g.spec.frame().basis(),
        x,
        z,
        0.,
        None,
        &mut std::collections::HashMap::new(),
    )
}

fn cell_ice(
    g: &RegionGrid,
    basis: FrameBasis,
    x: i32,
    z: i32,
    rise: f64,
    old: Option<&ancient::Climate>,
    sources: &mut std::collections::HashMap<IVec2, f64>,
) -> Option<(ScatterInstance, f64)> {
    let seed = hash((x as u32).wrapping_mul(0x9e3779b9) ^ hash(z as u32) ^ g.spec.seed);
    let unit = |shift: u32| f64::from((seed >> shift) & 255) / 256.;
    let p =
        (DVec2::new(x as f64, z as f64) + DVec2::new(unit(0), unit(8)) * 0.46 + DVec2::splat(0.27))
            * STEP;
    let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(p.x, p.y)));
    let (pack, bergs) = if let Some(c) = &old {
        // Stable 16 km source patches, independent of the camera's streaming cell.
        let tile = (p / 16_000.).round().as_ivec2();
        let source = sources
            .entry(tile)
            .or_insert_with(|| c.source(g, tile.as_dvec2() * 16_000.));
        c.coverage(lat, *source)
    } else {
        coverage(
            lat,
            lon,
            g.spec.snapshot.0,
            g.spec.sea_level_anomaly_m,
            rise,
        )
    };
    let berg = unit(16) < bergs;
    if !berg && unit(16) >= pack {
        return None;
    }
    let radius = if berg {
        38. + 78. * unit(24)
    } else {
        54. + 66. * unit(24)
    };
    // Keep each irregular outline inside its cell even at maximum jitter.
    let radius = radius.min(STEP * (0.5 - 0.46 * (unit(0) - 0.5).abs().max((unit(8) - 0.5).abs())));
    let draft = if berg { radius * 1.5 } else { 3. };
    if ![DVec2::ZERO, DVec2::X, DVec2::NEG_X, DVec2::Y, DVec2::NEG_Y]
        .into_iter()
        .all(|d| {
            let q = p + d * radius;
            standing_depth_at(g, q).is_some_and(|v| v >= draft)
                && blended_water(g, q.x, q.y).level_m.abs() < 0.05
        })
    {
        return None;
    }
    // Shape selection uses bits 12..14. Southern bergs are tabular.
    let variant = if !berg {
        seed % 4
    } else if lat < 0. {
        4 + seed % 2
    } else {
        6 + seed % 2
    };
    Some((
        ScatterInstance {
            translation: Vec3::new(p.x as f32, 0., p.y as f32),
            scale: radius as f32,
            yaw: unit(8) as f32 * std::f32::consts::TAU,
            tag: ScatterInstance::tag_of(0.5, (hash(seed) & !(7 << 12)) | (variant << 12)),
        },
        pack,
    ))
}

pub(super) fn sync(
    scene: Option<Res<TerrainScene>>,
    globe: Option<Res<crate::data::GlobeData>>,
    fly: Option<Res<FlyState>>,
    mut sets: Query<&mut ScatterSet, With<Ice>>,
    mut last: Local<Option<(Arc<RegionGrid>, IVec2)>>,
) {
    let Ok(mut set) = sets.single_mut() else {
        return;
    };
    let Some(g) = scene.as_ref().map(|s| &s.grid).filter(|g| {
        (g.spec.snapshot.0 <= LIMIT || ancient::climate(g.spec.snapshot.myr()).is_some())
            && geo_to_latlon(render_to_geo(g.spec.center)).0.abs() > 39.
    }) else {
        if last.take().is_some() {
            *set = ScatterSet::empty(ScatterKind::Ice)
        }
        return;
    };
    let cell = (fly.map_or(DVec2::ZERO, |f| f.pos_m.xz()) / (STEP * 4.))
        .round()
        .as_ivec2()
        * 4;
    if last
        .as_ref()
        .is_some_and(|(old, c)| Arc::ptr_eq(old, g) && *c == cell)
    {
        return;
    }
    let rise = globe
        .as_ref()
        .filter(|_| g.spec.snapshot.0 <= LIMIT)
        .map_or(0., |data| {
            rise_m(g.spec.snapshot.0, |t| data.timeline.sea_level_anomaly_m(t))
        });
    set.instances = field(g, cell, rise);
    *last = Some((g.clone(), cell));
}

#[test]
fn polar_ice_discharge_is_regional_and_distinct_from_pack() {
    let coverage = |lat, lon, age, sea| coverage(lat, lon, age, sea, 0.);
    assert!(coverage(50., -45., 16200., -100.).1 > coverage(50., -45., 0., 0.).1);
    assert_eq!(coverage(50., -45., 16200., -100.).0, 0.);
    assert!(coverage(-65., 40., 14600., -80.).1 > coverage(-65., 40., 0., 0.).1);
    assert!(coverage(66., -40., 21000., -120.).0 > coverage(66., -40., 0., 0.).0);
    assert_eq!(coverage(-70., 0., 1e6, 0.), (0., 0.));
}

#[test]
fn polar_ice_older_terminations_follow_rising_seas() {
    let rise = rise_m(134_000., |myr| -10_000. * (myr - 0.13));
    assert!((rise - 80.).abs() < 1e-8);
    let at = |r| coverage(52., -40., 134_000., -65., r);
    assert!(at(rise).1 > at(-rise).1);
    assert_eq!(at(rise).0, at(-rise).0);
    assert_eq!(coverage(52., 120., 134_000., -65., rise).1, 0.);
}
