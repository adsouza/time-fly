//! Static sea ice and icebergs in flight: the floes `timefly_core::maritime::sea_ice` decides,
//! drawn as scatter instances round the fly.
use super::*;
use crate::application::flight::FlyEye;
use crate::application::view::IceFloes;
use crate::scene::BOULDER_SHADE_FLOOR;
use crate::spotting::{Sight, Sights};
use bevy::math::{DVec2, DVec3};
use timefly_core::discoveries::Find;
use timefly_core::discoveries::kinds::Phenomenon;
use timefly_core::maritime::sea_ice::{self, Floe, LIMIT, STEP, hash, region_has_ice, rise_m};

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
        Sights::default(),
        ScatterSet::empty(ScatterKind::Ice),
        ScatterAnchor::default(),
        ScatterPool::new(shapes, material, ScatterRange::Abrupt(8000.)),
    ));
}

// Ragged polygon with a submerged skirt and a smaller, tilted crown.
pub(super) fn shape(k: u32) -> Mesh {
    let (height, taper) = match k {
        0..=3 => (0.006, 0.96),
        4 | 5 => (0.24, 0.84),
        _ => (0.55, 0.48),
    };
    // Pack floes span at least 54 m in radius. Their skirt reaches below the
    // deepest swell trough even when the thin crown clears a wave crest.
    let draft = if k < 4 { 0.06 } else { height };
    let mut points = vec![Vec3::NEG_Y * draft, Vec3::Y * height];
    let mut faces = Vec::new();
    for i in 0..9 {
        let a = i as f32 * std::f32::consts::TAU / 9.;
        let h = hash(91 * k + i + 1);
        let r = 0.73 + (h & 255) as f32 * 0.001;
        let edge = Vec3::new(a.cos(), 0., 0.79 * a.sin()) * r;
        points.push(edge - Vec3::Y * draft);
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

/// The scatter instance that draws `floe`.
pub(crate) fn instance(floe: &Floe) -> ScatterInstance {
    // The static cap spans several wave vertices. Keep the displaced sea
    // below the whole cap, including between the floe's fan triangles.
    let swell = if floe.variant < 4 {
        crate::water::SWELL_AMPLITUDE_M * crate::water::SWELL_WAVELENGTHS_M.len() as f32
    } else {
        0.0
    };
    ScatterInstance {
        translation: Vec3::new(floe.at.x as f32, swell, floe.at.y as f32),
        scale: floe.radius as f32,
        yaw: floe.yaw as f32,
        tag: ScatterInstance::tag_of(0.5, (hash(floe.seed) & !(7 << 12)) | (floe.variant << 12)),
    }
}

/// The drawn floes in the 57 × 57 cells round `cell`.
#[cfg(test)]
pub(crate) fn field(g: &RegionGrid, cell: IVec2, rise: f64) -> Arc<[ScatterInstance]> {
    sea_ice::field(g, cell, rise).iter().map(instance).collect()
}

/// What seeing `floe` counts as.
fn sight(floe: &Floe) -> Sight {
    let what = if floe.variant < 4 {
        Phenomenon::PackIce
    } else {
        Phenomenon::Iceberg
    };
    Sight {
        find: Find::phenomenon(what),
        at_m: DVec3::new(floe.at.x, 0.0, floe.at.y),
        size_m: 2.0 * floe.radius as f32,
    }
}

pub(super) fn sync(
    scene: Option<Res<TerrainScene>>,
    globe: Option<Res<crate::data::GlobeData>>,
    fly: FlyEye,
    mut sets: Query<(&mut ScatterSet, &mut Sights), With<Ice>>,
    mut last: Local<Option<(Arc<RegionGrid>, IVec2)>>,
    mut commands: Commands,
) {
    let fly = fly.spot();
    let Ok((mut set, mut sights)) = sets.single_mut() else {
        return;
    };
    let Some(g) = scene
        .as_ref()
        .map(|s| &s.grid)
        .filter(|g| region_has_ice(g))
    else {
        if last.take().is_some() {
            *set = ScatterSet::empty(ScatterKind::Ice);
            sights.0.clear();
            commands.remove_resource::<IceFloes>();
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
            rise_m(g.spec.snapshot, |t| data.timeline.sea_level_anomaly_m(t))
        });
    let floes = sea_ice::field(g, cell, rise);
    set.instances = floes.iter().map(instance).collect();
    sights.0 = floes.iter().map(sight).collect();
    commands.insert_resource(IceFloes(floes.iter().map(|f| (f.at, f.radius)).collect()));
    *last = Some((g.clone(), cell));
}
