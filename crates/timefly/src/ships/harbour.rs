//! Moored boats (M5 plan Task 20): each shown settlement with a landing (its layout's, from
//! [`add_landing`](timefly_core::settlement::add_landing)) moors the boats its tier holds
//! ([`berths_for`]) along the shore there ([`berths_avoiding`]).
//!
//! - **Which boats.** A harbour moors the vessel of the nearest route drawn in the region on its
//!   kind of water (a river bank a river route's vessel; a sea or lake shore a coast's, a sea
//!   lane's or a lake's), within [`MOOR_REACH_M`] of its landing: the craft the vessel table puts
//!   on that water at that date. A river bank with no river route near, within [`MOUTH_REACH_M`]
//!   of a coast's or sea lane's, moors the sea craft: a river mouth or estuary (owner,
//!   2026-12-05: "let sea vessels moor in river mouths"), where a berth still has to fit the
//!   hull. Where the nearest craft finds no berth (a deep-draught ship off a shallow river), the
//!   harbour moors the next nearest that does (owner, 2026-12-05: "moor local river craft when
//!   the lane's ship can't fit"). A harbour with no such route near moors nothing, and none
//!   moors a raider's ships
//!   or a cruise ship ([`super::cruise_pier`] has those).
//! - **Streaming.** Harbours follow the shown settlement tiles: a tile's boats are moored when the
//!   tile shows and cast off when it goes, and all of them when the boats' region grid changes or
//!   the tiles are not yet placed from it.
//! - **No pile-ups.** A berth within reach of a boat already moored (by any harbour: the lattice
//!   puts towns close together where a modern city is built up) is left empty
//!   ([`clear_of`]), so neighbouring harbours' boats never overlap.
//! - **Each frame** ([`pose_moored`]) a moored boat floats at the drawn water's level at its
//!   berth, heaving and rolling at half a sailing boat's motion, its sails furled (not drawn).

use std::collections::HashMap;
use std::sync::Arc;

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;

use timefly_core::maritime::harbours::{
    Berth, MAX_BERTH_OUT_M, Shore, WaterAt, berths_avoiding, drawn_water_depth,
};
use timefly_core::maritime::motion::{slot_seed, sway};
use timefly_core::maritime::{Water, shipped_vessels};
use timefly_core::region::frame::{FrameBasis, RegionFrame};
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::berths_for;
use timefly_core::settlement::{Landing, Site};
use timefly_core::terrain::blended_water;

use super::submarine::is_submarine;
use super::{BoatPose, Rig, ShipAssets, Ships, ShownRoute, dropped, inside, spawn_hull};
use crate::render_origin::RenderOrigin;
use crate::scene::RegionCamera;
use crate::settlement::SettlementTiles;
use crate::settlement::tiles::SettlementTileKey;

/// A harbour moors the vessel of a route drawn within this far (m) of its shore.
pub const MOOR_REACH_M: f64 = 25_000.0;
/// A river bank moors a coast's or sea lane's craft drawn within this far (m), with no river
/// craft near.
pub const MOUTH_REACH_M: f64 = 15_000.0;
/// A moored boat's motion, as a share of a sailing boat's.
pub const MOORED_MOTION: f64 = 0.5;

/// A moored boat: its vessel (index into [`shipped_vessels`]), its berth and its seed.
#[derive(Component, Clone, Debug)]
pub struct Moored {
    pub vessel: usize,
    pub berth: Berth,
    pub seed: u64,
    /// The level (m) of the water, where a canal is held at its own.
    pub level_m: Option<f32>,
}

/// The moored boats of the shown settlement tiles.
#[derive(Resource, Default)]
pub struct Harbours {
    grid: Option<Arc<RegionGrid>>,
    by_tile: HashMap<SettlementTileKey, Vec<Entity>>,
    /// Each tile's moored boats as (berth, hull length in m).
    spots: HashMap<SettlementTileKey, Vec<(DVec2, f64)>>,
    port_groups: HashMap<SettlementTileKey, Vec<u64>>,
}

impl Harbours {
    /// How many boats are moored.
    pub fn moored(&self) -> usize {
        self.by_tile.values().map(Vec::len).sum()
    }

    fn clear(&mut self, commands: &mut Commands) {
        for e in self.by_tile.drain().flat_map(|(_, v)| v) {
            // One in a ferry's way has been cast off.
            commands.entity(e).try_despawn();
        }
        self.spots.clear();
        self.port_groups.clear();
    }
}

/// Whether a hull `length_m` long at `at` keeps clear of every moored boat in `taken` (berth,
/// hull length): their centres at least the mean of their lengths apart (module docs).
pub fn clear_of<'a>(
    mut taken: impl Iterator<Item = &'a (DVec2, f64)>,
    at: DVec2,
    length_m: f64,
) -> bool {
    taken.all(|&(p, len)| p.distance(at) >= (len + length_m) / 2.0)
}

/// The vessels a harbour on `standing` water at `at` may moor, in the order it tries them
/// (module docs): its kind of water's routes nearest first, then, for a river bank, the sea
/// routes within a river mouth's reach nearest first; each vessel once.
pub fn harbour_vessels(shown: &[ShownRoute], at: DVec2, standing: bool) -> Vec<usize> {
    let vessels = shipped_vessels();
    let near = |river: bool, reach: f64| {
        let mut found: Vec<(usize, f64)> = shown
            .iter()
            .filter(|r| river == matches!(vessels[r.vessel].water, Water::River { .. }))
            .filter(|r| {
                let v = &vessels[r.vessel];
                let elsewhere =
                    is_submarine(&v.type_id) || super::cruise::of_type(&v.type_id).is_some();
                !elsewhere && !v.raids
            })
            .filter_map(|r| {
                let d = r
                    .path
                    .points()
                    .windows(2)
                    .map(|w| segment_distance(w[0], w[1], at))
                    .fold(f64::INFINITY, f64::min);
                (d <= reach).then_some((r.vessel, d))
            })
            .collect();
        found.sort_by(|a, b| a.1.total_cmp(&b.1));
        found.into_iter().map(|(v, _)| v)
    };
    let mut order: Vec<usize> = Vec::new();
    let tiers: Vec<(bool, f64)> = if standing {
        vec![(false, MOOR_REACH_M)]
    } else {
        vec![(true, MOOR_REACH_M), (false, MOUTH_REACH_M)]
    };
    for (river, reach) in tiers {
        for v in near(river, reach) {
            if !order.contains(&v) {
                order.push(v);
            }
        }
    }
    order
}

/// The first of `vessels` (indices into [`shipped_vessels`]) that finds a berth at `shore`, and
/// its berths.
fn first_fit(
    water: WaterAt,
    shore: &Shore,
    vessels: &[usize],
    count: u32,
    mapped: bool,
    decks: &[&timefly_core::settlement::city::survey::SurveyGround],
) -> Option<(usize, Vec<Berth>)> {
    let all = shipped_vessels();
    vessels.iter().find_map(|&v| {
        let hull = &all[v].hull;
        let mut found = berths_avoiding(
            water,
            shore,
            hull,
            count,
            if mapped { 120. } else { MAX_BERTH_OUT_M },
            |p, along| {
                let bounds = timefly_core::settlement::layout::OrientedRect {
                    centre: p.to_array(),
                    half: [hull.length_m * 0.5, hull.beam_m * 0.5],
                    yaw: -along.y.atan2(along.x),
                };
                decks.iter().all(|deck| !deck.overlaps(&bounds))
            },
        );
        if mapped {
            found.retain(|b| b.at_m.distance(shore.at_m) <= 120.);
        }
        (!found.is_empty()).then_some((v, found))
    })
}

/// How far `p` lies from the segment `a`–`b`.
fn segment_distance(a: DVec2, b: DVec2, p: DVec2) -> f64 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(f64::EPSILON)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Moors and casts off boats as the shown settlement tiles change (module docs).
#[allow(clippy::too_many_arguments)]
pub fn moor_boats(
    mut commands: Commands,
    ships: Res<Ships>,
    tiles: Option<Res<SettlementTiles>>,
    assets: Option<ResMut<ShipAssets>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sail_materials: ResMut<Assets<timefly_materials::ships::SailMaterial>>,
    mut harbours: ResMut<Harbours>,
) {
    let same_grid = |a: Option<&Arc<RegionGrid>>, b: Option<&Arc<RegionGrid>>| match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        _ => false,
    };
    let ready = ships.built
        && tiles
            .as_deref()
            .is_some_and(|t| same_grid(t.grid(), ships.grid.as_ref()));
    if !ready || !same_grid(harbours.grid.as_ref(), ships.grid.as_ref()) {
        harbours.clear(&mut commands);
        harbours.grid = ships.grid.clone();
    }
    let (Some(tiles), Some(mut assets), Some(grid), true) =
        (tiles, assets, ships.grid.clone(), ready)
    else {
        return;
    };
    let vessels = shipped_vessels();
    let basis = grid.spec.frame().basis();
    let chart = super::ice::Chart::new(&grid);
    // The container docks have their own ships.
    let docked: Vec<(DVec2, f64)> = timefly_core::transport::docks::for_region(&grid.spec)
        .iter()
        .flat_map(|dock| dock.berths().collect::<Vec<_>>())
        .map(|b| (b.origin + b.out * 40.0, f64::from(b.length_m)))
        // And the cruise ports theirs.
        .chain(
            timefly_core::transport::cruise_berths::for_region(&grid.spec)
                .iter()
                .map(|b| (b.ship_at(), b.pier_length_m())),
        )
        .collect();
    harbours
        .by_tile
        .retain(|key, boats| match tiles.shown().any(|(k, _)| k == key) {
            true => true,
            false => {
                for e in boats.drain(..) {
                    commands.entity(e).try_despawn();
                }
                false
            }
        });
    let Harbours {
        by_tile,
        spots,
        port_groups,
        ..
    } = &mut *harbours;
    port_groups.retain(|key, _| by_tile.contains_key(key));
    spots.retain(|key, _| by_tile.contains_key(key));
    for (key, tile) in tiles.shown() {
        if harbours.by_tile.contains_key(key) {
            continue;
        }
        let mut boats = Vec::new();
        let mut placed: Vec<(DVec2, f64)> = Vec::new();
        // Why the tile's harbour-sized settlements moored nothing, for the log.
        let (mut sized, mut no_shore, mut no_vessel, mut no_berth) = (0u32, 0u32, 0u32, 0u32);
        let decks: Vec<_> = tiles
            .shown()
            .map(|(_, t)| t.layout.pier_decks())
            .filter(|d| !d.is_empty())
            .collect();
        let ports = tile.layout.industrial_ports();
        let water = |p: DVec2| drawn_water_depth(&grid, p);
        let mut landings: Vec<_> = ports
            .iter()
            .filter(|(_, s)| inside(s.at_m))
            .map(|&(id, shore)| (id, shore, 2, true))
            .collect();
        for (site, layout) in &tile.layout.sites {
            let count = berths_for(site.tier);
            let Some((x, z)) = basis.dir_to_local(site.centre) else {
                continue;
            };
            if count == 0 || !inside(DVec2::new(x, z)) {
                continue;
            }
            let Some(shore) = layout
                .landing
                .and_then(|l| landing_shore(&site_basis(site), &basis, &l))
            else {
                no_shore += 1;
                continue;
            };
            if !ports
                .iter()
                .any(|(_, s)| s.at_m.distance(shore.at_m) < 120.)
            {
                landings.push((u64::from(site.seed), shore, count, false));
            }
        }
        for (seed, shore, count, mapped) in landings {
            if mapped
                && harbours
                    .port_groups
                    .values()
                    .flatten()
                    .any(|id| *id == seed)
            {
                continue;
            }
            let before = boats.len();
            sized += 1;
            let near = harbour_vessels(&ships.shown, shore.at_m, shore.standing);
            if near.is_empty() {
                no_vessel += 1;
                continue;
            }
            let Some((vessel, found)) = first_fit(&water, &shore, &near, count, mapped, &decks)
            else {
                no_berth += 1;
                continue;
            };
            let v = &vessels[vessel];
            for (k, berth) in found.into_iter().enumerate() {
                if !chart.clear(berth.at_m, v.hull, 0.) {
                    continue;
                }
                let length = v.hull.length_m;
                let others = harbours
                    .spots
                    .values()
                    .flatten()
                    .chain(&placed)
                    .chain(&docked);
                if !clear_of(others, berth.at_m, length) {
                    continue;
                }
                placed.push((berth.at_m, length));
                assets.ensure(vessel, &mut meshes, &mut materials, &mut sail_materials);
                let root = spawn_hull(&mut commands, &assets, vessel, Rig::Furled);
                commands.entity(root).insert(Moored {
                    vessel,
                    berth,
                    seed: slot_seed(&format!("{}-moored-{}", v.id, seed), k as u32),
                    level_m: None,
                });
                boats.push(root);
            }
            if mapped && boats.len() > before {
                harbours.port_groups.entry(*key).or_default().push(seed);
            }
        }
        if sized > 0 {
            info!(
                tile = ?key,
                boats = boats.len(),
                villages_and_towns = sized,
                no_shore,
                no_vessel,
                no_berth,
                "boats moored at the tile's harbours"
            );
        }
        harbours.by_tile.insert(*key, boats);
        harbours.spots.insert(*key, placed);
    }
}

/// The frame of a site's layout.
fn site_basis(site: &Site) -> FrameBasis {
    RegionFrame {
        center: site.centre,
    }
    .basis()
}

/// A layout's landing (site-local, `local`) as a region-local shore (`region`).
fn landing_shore(local: &FrameBasis, region: &FrameBasis, l: &Landing) -> Option<Shore> {
    let to_region = |p: DVec2| {
        region
            .dir_to_local(local.local_to_dir(p.x, p.y))
            .map(|(x, z)| DVec2::new(x, z))
    };
    let at = DVec2::from_array(l.at);
    let (a, b) = (
        to_region(at)?,
        to_region(at + DVec2::from_array(l.out) * 10.0)?,
    );
    Some(Shore {
        at_m: a,
        out: (b - a).normalize_or(DVec2::from_array(l.out)),
        standing: l.standing,
    })
}

/// Where a moored boat floats in `grid` at `elapsed_s` (module docs).
pub fn moored_pose(grid: &RegionGrid, m: &Moored, elapsed_s: f64) -> BoatPose {
    let p = m.berth.at_m;
    let level_m = m
        .level_m
        .unwrap_or_else(|| blended_water(grid, p.x, p.y).level_m);
    let s = sway(elapsed_s, m.seed);
    BoatPose {
        at_m: DVec3::new(p.x, f64::from(level_m) + s.heave_m * MOORED_MOTION, p.y),
        level_m,
        heading: m.berth.heading,
        roll: (s.roll * MOORED_MOTION) as f32,
        pitch: (s.pitch * MOORED_MOTION) as f32,
        sail: 0.0,
    }
}

/// Poses every moored boat for this frame.
pub fn pose_moored(
    time: Res<Time<Virtual>>,
    ships: Res<Ships>,
    origin: Option<Res<RenderOrigin>>,
    mut boats: Query<(&Moored, &mut Transform, &mut Visibility)>,
    cameras: Query<&GlobalTransform, With<RegionCamera>>,
) {
    let Some(grid) = ships.grid.as_ref() else {
        return;
    };
    let origin = origin.map(|o| *o).unwrap_or_default();
    let camera = cameras.iter().next().map(GlobalTransform::translation);
    let elapsed = time.elapsed_secs_f64();
    for (m, mut transform, mut visibility) in &mut boats {
        let pose = moored_pose(grid, m, elapsed);
        let at = origin.to_render(pose.at_m);
        let at = camera.map_or(at, |c| dropped(at, c));
        *transform = Transform::from_translation(at).with_rotation(
            Quat::from_rotation_y(pose.yaw())
                * Quat::from_rotation_x(pose.roll)
                * Quat::from_rotation_z(pose.pitch),
        );
        *visibility = Visibility::Inherited;
    }
}

#[cfg(test)]
mod tests {
    use timefly_core::maritime::drawn::DrawnPath;

    use super::*;

    fn index(id: &str) -> usize {
        shipped_vessels().iter().position(|v| v.id == id).unwrap()
    }

    fn route(id: &str, z: f64) -> ShownRoute {
        let points = vec![DVec2::new(-10_000.0, z), DVec2::new(10_000.0, z)];
        ShownRoute {
            vessel: index(id),
            path: Arc::new(DrawnPath::new(points, vec![50.0; 2])),
        }
    }

    #[test]
    fn a_harbour_moors_the_nearest_vessel_on_its_kind_of_water() {
        let shown = [
            route("nile-reed-skiff", 0.0),
            route("nile-plank-boat", 3_000.0),
            route("aegean-galley", 20_000.0),
        ];
        let bank = DVec2::new(0.0, 2_500.0);
        // Nearest first; the galley's lane lies beyond a river mouth's reach.
        assert_eq!(
            harbour_vessels(&shown, bank, false),
            vec![index("nile-plank-boat"), index("nile-reed-skiff")]
        );
        // A shore on standing water moors the lane's galley, though the river boats are nearer.
        assert_eq!(
            harbour_vessels(&shown, bank, true),
            vec![index("aegean-galley")]
        );
        // No route within reach.
        let far = DVec2::new(0.0, -40_000.0);
        assert!(harbour_vessels(&shown, far, false).is_empty());
        assert!(harbour_vessels(&shown, far, true).is_empty());
        // A river mouth: a bank with no river craft near moors the sea lane's within reach.
        let lanes = [
            route("nile-reed-skiff", -60_000.0),
            route("aegean-galley", 20_000.0),
        ];
        let mouth = DVec2::new(0.0, 8_000.0);
        assert_eq!(
            harbour_vessels(&lanes, mouth, false),
            vec![index("aegean-galley")]
        );
        assert!(harbour_vessels(&lanes, DVec2::new(0.0, -10_000.0), false).is_empty());
        // The towns the longships raid keep to their own boats; York, which the Danes held,
        // moors them.
        let thames = [
            route("thames-longship", 0.0),
            route("lundenwic-boat", 100.0),
        ];
        assert_eq!(
            harbour_vessels(&thames, DVec2::ZERO, false),
            vec![index("lundenwic-boat")]
        );
        let ouse = [route("ouse-longship", 0.0)];
        assert_eq!(
            harbour_vessels(&ouse, DVec2::ZERO, false),
            vec![index("ouse-longship")]
        );
    }

    #[test]
    fn a_berth_stays_clear_of_boats_already_moored() {
        let taken = [(DVec2::ZERO, 150.0), (DVec2::new(1_000.0, 0.0), 10.0)];
        // A 150 m ferry beside another needs 150 m between centres; a 10 m boat 80 m.
        assert!(!clear_of(taken.iter(), DVec2::new(120.0, 0.0), 150.0));
        assert!(clear_of(taken.iter(), DVec2::new(160.0, 0.0), 150.0));
        assert!(!clear_of(taken.iter(), DVec2::new(0.0, 70.0), 10.0));
        assert!(clear_of(taken.iter(), DVec2::new(0.0, 85.0), 10.0));
        assert!(clear_of([].iter(), DVec2::ZERO, 150.0));
    }

    #[test]
    fn a_ship_too_deep_for_the_water_gives_way_to_the_next_craft() {
        use timefly_core::maritime::drawn::DrawnWater;
        // A shallow river mouth: standing water 3 m deep east of x = 0.
        let shallow = |p: DVec2| {
            if p.x > 0.0 {
                (DrawnWater::Standing, 3.0)
            } else {
                (DrawnWater::Dry, 0.0)
            }
        };
        let shore = Shore {
            at_m: DVec2::new(20.0, 0.0),
            out: DVec2::X,
            standing: true,
        };
        let nau = index("carreira-da-india");
        let dhow = index("konkan-coast-dhow");
        let (v, berths) =
            first_fit(&shallow, &shore, &[nau, dhow], 2, false, &[]).expect("the dhow fits");
        assert_eq!(v, dhow);
        assert_eq!(berths.len(), 2);
        assert!(first_fit(&shallow, &shore, &[nau], 2, false, &[]).is_none());
    }
}
