//! What grows on the bed round the nymph, and the dead wood on it, laid in tiles as the nymph
//! comes near. What grows where is the core's ([`timefly_core::vegetation::bed_life`]); the shapes
//! are [`super::growth_models`]'s. From the air what grows in the shallows shows too
//! ([`super::looked_into`]).

use std::collections::HashMap;

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3, IVec2};
use bevy::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::landmarks::wrecks::footprints;
use timefly_core::region::grid::RegionSpec;
use timefly_core::region::tidal_rivers;
use timefly_core::vegetation::bed_life::{Grown, Growth, Habitat, Plot, growths};
use timefly_core::water::Water;
use timefly_core::water::bed::BedMix;
use timefly_underwater_models::growth_models::{Shapes, Stand, Trunk};

use super::bed::{TileFloor, bed_view, cells, ground_round, in_sight_of_bed, rise};
use super::current::{Current, is_brisk, river_flow};
use super::looked_into::LookedInto;
use super::submerged::{SubmergedMaterial, growth_material};
use super::wrecks::SunkenWreck;
use crate::application::dive::Waters;
use crate::application::flight::FlyEye;
use crate::application::view::{BedHere, BedObstacles, BedView, Canals, DrawnRegion};
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;
use crate::sky::RegionSky;
use crate::terrain::TerrainScene;

/// Tiles planted in one frame at most.
const TILES_PER_FRAME: usize = 3;
/// The habitat is read afresh once the nymph has swum this far (m).
const READ_EVERY_M: f64 = 60.0;
/// A river wider than twice this (m) clouds the sea...
const MUDDY_HALF_WIDTH_M: f64 = 20.0;
/// ...this far (m) from its mouth.
const MUDDY_REACH_M: f64 = 5_000.0;
/// How far water bends the leaves in it: a slow river's, a brisk one's and one that runs
/// [`FAST_MPS`].
const SLOW_LEAN: f32 = 0.45;
const BRISK_LEAN: f32 = 1.1;
const FAST_LEAN: f32 = 1.7;
/// A river as fast as they come (m/s).
const FAST_MPS: f32 = 5.0;
/// The solid things within this distance (m) of the nymph are in its way.
const IN_THE_WAY_M: f64 = 12.0;
/// The same for a wreck's plates, which are many and are found wherever they come near.
const WRECK_IN_THE_WAY_M: f32 = 5.0;

/// A tile of what grows on the bed.
#[derive(Component, Clone, Debug)]
pub struct GrowthTile {
    plot: Plot,
    tile: IVec2,
    /// The region it was planted in.
    spec: RegionSpec,
    /// Only what shows from the air.
    from_air: bool,
    /// How long it has stood there (s).
    age_s: f32,
    /// What on it the nymph can't swim through.
    solid: Vec<Obstacle>,
}

/// The water round the nymph as what lives in it knows it; `None` in the air.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct HabitatHere(pub Option<Habitat>);

/// What was last read of the water round the nymph.
#[derive(Clone, Copy, Debug)]
pub(super) struct Read {
    at: DVec2,
    spec: RegionSpec,
    here: Habitat,
    /// The way it bends leaves.
    drift: Vec2,
}

/// The plants' one material, made with the first tile, and the water they grow in.
#[derive(Default)]
pub(super) struct Planting {
    material: Option<Handle<SubmergedMaterial>>,
    read: Option<Read>,
}

/// Whether no broad river reaches the sea near `p`.
fn clear_sea(waters: &Waters, p: DVec2) -> bool {
    let muddy = |q| matches!(waters.kind(q), Water::River { half_width_m } if half_width_m > MUDDY_HALF_WIDTH_M);
    (1..=5).all(|ring| {
        let r = MUDDY_REACH_M * f64::from(ring) / 5.0;
        (0..24)
            .all(|k| !muddy(p + r * DVec2::from_angle(f64::from(k) / 24.0 * std::f64::consts::TAU)))
    })
}

/// How far, and which way, a river of flow `flow` (m/s) bends the leaves in it.
fn lean(flow: Vec2, brisk: bool) -> Vec2 {
    let far = if brisk {
        BRISK_LEAN + (FAST_LEAN - BRISK_LEAN) * (flow.length() / FAST_MPS).min(1.0)
    } else {
        SLOW_LEAN
    };
    flow.normalize_or_zero() * far
}

fn read(
    waters: &Waters,
    at: DVec2,
    region: &DrawnRegion,
    sky: &RegionSky,
    brisk: bool,
    flow: Vec2,
) -> Read {
    let spec = region.grid.spec;
    let water = waters.kind(at);
    let dir = spec.frame().local_to_dir(at.x, at.y);
    let (lat_deg, lon_deg) = geo_to_latlon(render_to_geo(dir));
    Read {
        at,
        spec,
        here: Habitat {
            water,
            age: spec.snapshot,
            biome: sky.biome,
            lat_deg,
            lon_deg,
            clear: water == Water::Sea && clear_sea(waters, at),
            brisk,
            tidal: water == Water::Sea && tidal_rivers::holds(spec.snapshot, lat_deg, lon_deg),
        },
        drift: lean(flow, brisk),
    }
}

/// What the bed `floor` is made of at `p` and its depth (m), `None` out of the water.
fn ground_at(
    floor: &TileFloor,
    bed: &BedView,
    region: &DrawnRegion,
    p: DVec2,
) -> Option<(BedMix, f64)> {
    let (height, slope, level) = floor.at(p)?;
    let coarse = timefly_core::water::bed::patch(cells(&region.settings, p));
    let depth = level - height;
    let mix = bed.ground.mix(depth as f32, slope.length() as f32, coarse);
    Some((mix, depth))
}

/// What an animal can hold on to on the small plot `tile`: each plant and the height (m) of its
/// foot.
pub(super) fn holds_on(
    waters: &Waters,
    here: &Habitat,
    bed: &BedView,
    region: &DrawnRegion,
    tile: IVec2,
) -> Vec<(Growth, f64)> {
    /// The ground changes a little as the nymph swims on: only the plants that would stand on
    /// poorer ground too are sure to be there.
    const SURE: f32 = 0.7;
    let side = Plot::Small.tile_m();
    let floor = TileFloor::read_ebbed(waters, tile.as_dvec2() * side, side);
    let wrecks = footprints(&region.grid.spec);
    let poorer = |p| {
        if wrecks.iter().any(|w| w.holds(p)) {
            return None;
        }
        let (mix, depth) = ground_at(&floor, bed, region, p)?;
        Some((mix.map(|share| share * SURE), depth))
    };
    growths(tile, Plot::Small, here, poorer)
        .into_iter()
        .filter_map(|g| Some((g, floor.at(g.at)?.0)))
        .collect()
}

/// What of `growth`, standing as `s` about `middle` at `base_m`, is in the nymph's way.
fn solid(growth: &Growth, s: &Stand, middle: DVec2, base_m: f64) -> Vec<Obstacle> {
    let to_region = |p: Vec3| {
        DVec3::new(
            middle.x + f64::from(p.x),
            base_m + f64::from(p.y),
            middle.y + f64::from(p.z),
        )
    };
    let h = growth.tall_m;
    match growth.kind {
        Grown::BrainCoral | Grown::Stromatoporoid if h > 0.35 => vec![Obstacle::Sphere {
            centre_m: to_region(s.foot),
            radius_m: 0.9 * h,
        }],
        Grown::Stromatolite => vec![Obstacle::Capsule {
            base_m: to_region(s.foot),
            height_m: h,
            radius_m: 0.55 * h,
        }],
        Grown::TableCoral => vec![Obstacle::OrientedBox {
            centre_m: to_region(s.foot + Vec3::Y * 0.94 * h),
            half_m: Vec3::new(h, 0.05 * h, h),
            yaw: 0.0,
        }],
        Grown::Log => {
            let trunk = Trunk::of(s);
            let pieces = (trunk.long_m / 1.5).ceil().max(1.0);
            let half = trunk.long_m / pieces / 2.0;
            (0..pieces as usize)
                .map(|k| {
                    let along = (k as f32 + 0.5) / pieces - 0.5;
                    Obstacle::OrientedBox {
                        centre_m: to_region(trunk.middle + trunk.way * trunk.long_m * along),
                        half_m: Vec3::new(half, 0.85 * h, 0.8 * h),
                        yaw: -trunk.way.z.atan2(trunk.way.x),
                    }
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

/// A tile as it is planted: its mesh about `middle`, the height it stands on and what is solid.
struct Planted {
    mesh: Option<Mesh>,
    base_m: f64,
    solid: Vec<Obstacle>,
}

fn plant(all: &[Growth], floor: &TileFloor, middle: DVec2, drift: Vec2) -> Planted {
    let stands = all.iter().filter_map(|g| Some((g, floor.at(g.at)?)));
    let mut shapes = Shapes::default();
    let mut solids = Vec::new();
    let mut base_m = None;
    for (growth, (height, slope, _)) in stands {
        let base_m = *base_m.get_or_insert(height);
        let at = growth.at - middle;
        let stand = Stand {
            foot: Vec3::new(at.x as f32, (height - base_m) as f32, at.y as f32),
            tall_m: growth.tall_m,
            yaw: growth.yaw,
            shade: growth.shade,
            drift,
            slope: slope.as_vec2(),
        };
        shapes.grow(growth.kind, &stand);
        solids.extend(solid(growth, &stand, middle, base_m));
    }
    Planted {
        mesh: (!shapes.is_empty()).then(|| shapes.mesh()),
        base_m: base_m.unwrap_or_default(),
        solid: solids,
    }
}

/// Tells the leaves' material how far `current` has carried the water they sway in.
fn sway_in(
    current: &Current,
    material: &Handle<SubmergedMaterial>,
    materials: &mut Assets<SubmergedMaterial>,
) {
    let carried = current.carried_m.as_vec2();
    let told = |m: &SubmergedMaterial| m.extension.look.facing.yz() == carried;
    if materials.get(material).is_none_or(told) {
        return;
    }
    if let Some(mut m) = materials.get_mut(material) {
        let facing = &mut m.extension.look.facing;
        *facing = Vec4::new(facing.x, carried.x, carried.y, facing.w);
    }
}

/// Plants the bed round the nymph, nearest first, and takes up what is left behind.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn plant_bed(
    mut commands: Commands,
    looked: Res<LookedInto>,
    current: Res<Current>,
    bed: Res<BedHere>,
    region: Option<Res<DrawnRegion>>,
    terrain: Option<Res<TerrainScene>>,
    sky: Option<Res<RegionSky>>,
    canals: Option<Res<Canals>>,
    time: Res<Time>,
    mut planting: Local<Planting>,
    mut habitat: ResMut<HabitatHere>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SubmergedMaterial>>,
    mut grown: Query<(Entity, &mut GrowthTile, &mut Transform)>,
) {
    let scene = looked.0.zip(region).zip(sky);
    if let Some(handle) = &planting.material {
        sway_in(&current, handle, &mut materials);
    }
    let Some(((looked, region), sky)) = scene else {
        for (entity, ..) in &grown {
            commands.entity(entity).despawn();
        }
        planting.read = None;
        habitat.set_if_neq(HabitatHere(None));
        return;
    };
    let (eye, wet) = (looked.at, looked.wet);
    let spec = region.grid.spec;
    let waters = Waters::new(&region.grid, None, eye).with_canals(canals.as_deref());
    let brisk = is_brisk(&waters, terrain.as_deref(), wet);
    let bed = bed
        .0
        .unwrap_or_else(|| bed_view(&waters, wet, ground_round(&waters, wet, brisk, Some(&sky))));
    let fresh = |r: &Read| r.spec == spec && r.at.distance(wet) < READ_EVERY_M;
    let read = *match planting.read.take().filter(fresh) {
        Some(read) => planting.read.insert(read),
        None => {
            let flow = river_flow(&waters, terrain.as_deref(), wet);
            let read = self::read(&waters, wet, &region, &sky, brisk, flow);
            planting.read.insert(read)
        }
    };
    habitat.set_if_neq(HabitatHere(Some(read.here)));
    let mut wanted: HashMap<(Plot, IVec2), f64> = HashMap::new();
    if looked.from_air || in_sight_of_bed(&looked.water, looked.y_m, &waters, eye) {
        for plot in Plot::ALL {
            for tile in looked.plots(plot) {
                let middle = (tile.as_dvec2() + 0.5) * plot.tile_m();
                wanted.insert((plot, tile), middle.distance(eye));
            }
        }
    }
    for (entity, mut tile, mut transform) in &mut grown {
        if tile.spec != spec
            || tile.from_air != looked.from_air
            || wanted.remove(&(tile.plot, tile.tile)).is_none()
        {
            commands.entity(entity).despawn();
        } else if transform.scale.y < 1.0 {
            tile.age_s += time.delta_secs();
            transform.scale.y = rise(tile.age_s);
        }
    }
    let mut missing: Vec<_> = wanted.into_iter().collect();
    missing.sort_by(|a, b| a.1.total_cmp(&b.1));
    let wrecks = if missing.is_empty() {
        Vec::new()
    } else {
        footprints(&spec)
    };
    let material = planting
        .material
        .get_or_insert_with(|| materials.add(growth_material()));
    for ((plot, tile), _) in missing.into_iter().take(TILES_PER_FRAME) {
        let side = plot.tile_m();
        let floor = TileFloor::read_ebbed(&waters, tile.as_dvec2() * side, side);
        let middle = (tile.as_dvec2() + 0.5) * side;
        let ground = |p| {
            if wrecks.iter().any(|w| w.holds(p)) {
                return None;
            }
            ground_at(&floor, &bed, &region, p).filter(|_| !waters.too_salt(p))
        };
        // From the air, what lies on the water and what shows through it.
        let seen = |g: &Growth| {
            let shows = |at| ground(at).is_some_and(|(_, depth)| looked.shows(depth));
            !looked.from_air || g.kind.on_the_water() || !g.kind.breaks_surface() && shows(g.at)
        };
        let all = growths(tile, plot, &read.here, ground);
        let all: Vec<_> = all.into_iter().filter(seen).collect();
        let planted = plant(&all, &floor, middle, read.drift);
        let mut entity = commands.spawn((
            Name::new("Growth on the bed"),
            GrowthTile {
                plot,
                tile,
                spec,
                from_air: looked.from_air,
                age_s: 0.0,
                solid: planted.solid,
            },
            ScatterAnchor {
                local_m: DVec3::new(middle.x, planted.base_m, middle.y),
            },
            Transform::from_scale(Vec3::new(1.0, rise(0.0), 1.0)),
            Visibility::default(),
            RenderLayers::layer(TERRAIN_LAYER),
        ));
        if let Some(mesh) = planted.mesh {
            entity.insert((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material.clone()),
                NotShadowCaster,
            ));
        }
    }
}

/// Gathers what is solid near the nymph for its next stroke.
pub(super) fn gather_solid(
    fly: FlyEye,
    grown: Query<&GrowthTile>,
    wrecks: Query<&SunkenWreck>,
    mut near: ResMut<BedObstacles>,
) {
    let eye = fly.spot().map(|s| s.pos_m);
    let close = |o: &&Obstacle| {
        let at = match **o {
            Obstacle::Sphere { centre_m, .. } | Obstacle::OrientedBox { centre_m, .. } => centre_m,
            Obstacle::Capsule { base_m, .. } => base_m,
            _ => return false,
        };
        eye.is_some_and(|eye| at.distance(eye) < IN_THE_WAY_M)
    };
    let growth = grown.iter().flat_map(|t| &t.solid).filter(close).copied();
    let plates = eye.into_iter().flat_map(|eye| {
        let wrecks = wrecks.iter();
        wrecks.flat_map(move |w| w.obstacles(eye, WRECK_IN_THE_WAY_M))
    });
    near.set_if_neq(BedObstacles(growth.chain(plates).collect()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::flight::obstacles::Contact;

    fn stand(tall_m: f32) -> Stand {
        Stand {
            foot: Vec3::new(1.0, 0.0, -1.0),
            tall_m,
            yaw: 0.9,
            shade: 0.4,
            drift: Vec2::ZERO,
            slope: Vec2::new(0.1, 0.0),
        }
    }

    fn growth(kind: Grown, tall_m: f32) -> Growth {
        Growth {
            kind,
            at: DVec2::new(101.0, 199.0),
            tall_m,
            yaw: 0.9,
            shade: 0.4,
        }
    }

    #[test]
    fn a_log_is_solid_along_its_whole_length() {
        let s = stand(0.3);
        let boxes = solid(&growth(Grown::Log, 0.3), &s, DVec2::new(100.0, 200.0), -5.0);
        let trunk = Trunk::of(&s);
        for k in 0..=10 {
            let p = trunk.middle + trunk.way * trunk.long_m * 0.99 * (k as f32 / 10.0 - 0.5);
            let p = DVec3::new(100.0, -5.0, 200.0) + p.as_dvec3();
            let hit: Option<Contact> = boxes.iter().find_map(|b| b.contact(p, 0.05));
            assert!(hit.is_some(), "{k}");
            let over = p + DVec3::Y * 1.0;
            assert!(boxes.iter().all(|b| b.contact(over, 0.05).is_none()));
        }
    }

    #[test]
    fn faster_rivers_bend_the_leaves_further_downstream() {
        let slow = lean(Vec2::new(0.2, 0.0), false);
        let brisk = lean(Vec2::new(0.5, 0.0), true);
        let fast = lean(Vec2::new(6.0, 0.0), true);
        assert!(0.0 < slow.x && slow.x < brisk.x && brisk.x < fast.x);
        assert_eq!(lean(Vec2::new(0.0, -6.0), true), Vec2::new(0.0, -FAST_LEAN));
        assert_eq!(lean(Vec2::ZERO, false), Vec2::ZERO);
    }

    #[test]
    fn leaves_are_not_in_the_way() {
        for kind in [Grown::Kelp, Grown::Seagrass, Grown::Reed, Grown::SeaFan] {
            assert!(solid(&growth(kind, 1.0), &stand(1.0), DVec2::ZERO, 0.0).is_empty());
        }
    }
}
