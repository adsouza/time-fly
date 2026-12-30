//! The homes in the mapped buildings, which the survey draws a chunk at a time
//! ([`super::super::survey`]): an open one's walls are hidden in its chunk's mesh and drawn
//! apart, and its slabs taken out of its chunk's obstacles, until it shuts.

use std::ops::Range;

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_homes::footprint::{fit, holds};
use timefly_settlement::meshes::SurveyWalls;
use timefly_settlement::survey::{Alone, CHUNK_M, Solid};

use super::{Key, Made, ONE_IN, OPEN_M, Order, Slot, Stand, stalls};
use crate::scene::obstacles::SurveyObstacles;
use crate::settlement::kits::shipped_kits;
use crate::settlement::survey::{ChunkWalls, metro, plain_walls};
use crate::settlement::tiles::{SettlementTiles, ShownTile};
use timefly_homes::build::{habits, inside};
use timefly_homes::facade::pcg;
use timefly_homes::market;
use timefly_homes::patch::Solid as Block;
use timefly_homes::plan::Site;
use timefly_homes::shell::Plan;
use timefly_homes::style::{Place, Warmth};

/// The chunks of the survey as they are drawn.
pub(super) type Chunks<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static ChunkWalls,
        Option<&'static mut SurveyObstacles>,
    ),
>;

/// The mapped building `key` names, and the origin of its chunk.
pub(super) fn solid(tiles: &SettlementTiles, key: Key) -> Option<(&Solid, DVec2)> {
    let Slot::Mapped(cell, k) = key.1 else {
        return None;
    };
    let chunks = &tiles.shown.get(&key.0)?.layout.survey.chunks;
    let solid = chunks.get(&cell)?.buildings.get(k)?;
    Some((solid, corner(cell)))
}

fn corner((x, z): (i32, i32)) -> DVec2 {
    DVec2::new(f64::from(x), f64::from(z)) * CHUNK_M
}

/// The mapped buildings within [`OPEN_M`] of the fly that stand open, and how far (m) they are.
pub(super) fn near(tiles: &SettlementTiles, fly: DVec3) -> Vec<(f64, Key)> {
    let mut out = Vec::new();
    for (key, tile) in &tiles.shown {
        let open = round(tile, fly).filter(|(_, _, s, _)| s.homely() && airs(s));
        out.extend(open.map(|(cell, k, _, d)| (d, (*key, Slot::Mapped(cell, k)))));
    }
    out
}

/// The mapped buildings of a tile within [`OPEN_M`] of the fly: the chunk each is in, its number
/// there, and how far (m) it is.
pub(super) fn round(
    tile: &ShownTile,
    fly: DVec3,
) -> impl Iterator<Item = ((i32, i32), usize, &Solid, f64)> {
    let chunks = tile.layout.survey.chunks.iter().filter(move |(cell, _)| {
        // A building may stand out of the chunk its middle is in.
        let past = (fly.xz() - corner(**cell) - CHUNK_M / 2.0).abs() - CHUNK_M / 2.0;
        past.max_element() <= OPEN_M + 40.0
    });
    chunks.flat_map(move |(&cell, chunk)| {
        let all = chunk.buildings.iter().enumerate();
        all.filter_map(move |(k, s)| {
            let d = away(s, fly).filter(|&d| d < OPEN_M)?;
            Some((cell, k, s, d))
        })
    })
}

fn airs(s: &Solid) -> bool {
    s.windows()
        .is_some_and(|w| pcg(w.0 ^ 0x51a7_33c5).is_multiple_of(ONE_IN))
}

/// How far (m) `p` is from the upright box round it.
fn away(s: &Solid, p: DVec3) -> Option<f64> {
    let ring = s.rings().first()?;
    let at = p.xz();
    // Most are far: one corner tells.
    if (*ring.first()? - at).abs().max_element() > OPEN_M + 80.0 {
        return None;
    }
    let lo = ring.iter().copied().reduce(DVec2::min)?;
    let hi = ring.iter().copied().reduce(DVec2::max)?;
    let beside = at.distance(at.clamp(lo, hi));
    let top = f64::from(s.foot_m() + s.eaves_m());
    Some(beside.hypot((p.y - top).max(0.0)))
}

/// What the homes of a mapped building are made from, besides its surroundings.
pub(super) struct Mapped {
    pub solid: Solid,
    /// The corner of its chunk, and it drawn alone there.
    pub origin: DVec2,
    pub alone: Alone,
}

impl Mapped {
    /// Its walls in the axes of `stand`.
    fn walls(&self, stand: &Stand) -> Mesh {
        let to_foot = DVec3::new(self.origin.x, 0.0, self.origin.y) - stand.foot;
        let walls = self.alone.walls.clone().translated_by(to_foot.as_vec3());
        walls.rotated_by(stand.turn().as_quat().inverse())
    }
}

impl Order {
    pub(super) fn mapped(&self, m: &Mapped) -> Option<Made> {
        if !self.stalls.is_empty() {
            let shops = self.mapped_row(m);
            if shops.is_some() || !(m.solid.homely() && airs(&m.solid)) {
                return shops;
            }
        }
        let (seed, material, kit) = m.solid.windows()?;
        let (foot, eaves) = (m.solid.foot_m(), m.solid.eaves_m());
        let from = *m.solid.rings().first()?.first()?;
        let rings: Vec<Vec<Vec2>> = m.solid.rings().iter().map(|r| near_to(from, r)).collect();
        let fit = fit(&rings, eaves)?;
        let mid = from + fit.mid.as_dvec2();
        let stand = Stand {
            foot: DVec3::new(mid.x, f64::from(foot), mid.y),
            yaw: f64::from((-fit.along.y).atan2(fit.along.x)),
        };
        let Plan::Block(floor) = fit.shell.plan else {
            return None;
        };
        if self.crowded(&stand, floor.size() / 2.0, eaves) {
            return None;
        }
        let family = shipped_kits().family(kit.unwrap_or_else(metro));
        let place = self.place_of(m);
        let (walls, turn) = (m.walls(&stand), stand.turn().as_quat());
        let (modern, bath) = habits(&place, seed);
        let taken = fit.taken();
        let reach = rings[0].iter().map(|&p| fit.own(p).abs());
        let half = reach.reduce(Vec2::max)?.as_dvec2();
        let site = Site {
            shell: fit.shell,
            mesh: &walls,
            scale: Vec3::ONE,
            seed,
            facade: family.material(material).facade,
            rise_m: self.rise_m(&stand, floor.size() / 2.0),
            modern,
            bath,
            clear: &|p| {
                let p = stand.region(p);
                // The rest of the building stands beside its homes.
                !holds(&rings, (p.xz() - from).as_vec2()) && self.free(p)
            },
        };
        let mut inside = inside(&site, &place, self.hour)?;
        // Drawn as the rest of its chunk is, along the region's axes.
        inside.cut = inside.cut.rotated_by(turn);
        Some(Made {
            inside,
            stand,
            half,
            height_m: f64::from(eaves),
            taken: Some(vec![(taken, eaves)]),
            shops: Vec::new(),
        })
    }

    /// What its rooms are furnished by.
    fn place_of(&self, m: &Mapped) -> Place<'static> {
        // One without windows is of no kit: its rooms are as its land and year have them.
        let kit = m.solid.windows().map(|w| w.2.unwrap_or_else(metro));
        Place {
            kit: kit.map_or("", |kit| &shipped_kits().family(kit).id),
            form: "low_rise",
            part: self.part,
            lat_lon: self.lat_lon,
            year: self.year,
            warmth: Warmth::Mild,
            flue: super::fires::flue(&self.grid, m.solid.chimney_mouth().is_some()),
        }
    }

    /// The rooms of the shops on the walls of a mapped building: of those that stand along the
    /// same axes as most.
    fn mapped_row(&self, m: &Mapped) -> Option<Made> {
        /// How far (m) down the floor of a room is solid.
        const FLOOR_M: f32 = 1.0;
        let ring = m.solid.rings().first()?;
        let mid = ring.iter().sum::<DVec2>() / ring.len() as f64;
        let way = |p| self.neighbours.iter().any(|o| o.holds(p, 0.0));
        let (stand, fronts) = stalls::along(&self.stalls, (mid, m.solid.foot_m()), way)?;
        let (keys, fronts): (Vec<_>, Vec<_>) = fronts.into_iter().unzip();
        let climb = |plan| self.climb_m(&stand, plan);
        let form = (&m.walls(&stand), Vec3::ONE);
        let row = market::inside(form, &fronts, &self.place_of(m), self.hour, climb)?;
        let mut inside = row.inside;
        inside.cut = inside.cut.rotated_by(stand.turn().as_quat());
        if m.solid.windows().is_none() {
            inside.cut = plain_walls(inside.cut);
        }
        let taken = inside.hollow.iter().chain(&inside.before);
        let taken = taken.map(|(plan, y)| (*plan, y[1])).collect();
        let floors = inside.hollow.iter().map(|(plan, y)| {
            let [lo, hi] = [plan.lo, plan.hi];
            Block::between(
                Vec3::new(lo.x, y[0] - FLOOR_M, lo.y),
                Vec3::new(hi.x, y[0], hi.y),
            )
        });
        inside.outer.extend(floors);
        let at = |p: &DVec2| stand.own(p.extend(0.0).xzy()).xz().abs();
        Some(Made {
            half: ring.iter().map(at).reduce(Vec2::max)?.as_dvec2(),
            height_m: f64::from(m.solid.eaves_m()),
            taken: Some(taken),
            shops: row.open.into_iter().map(|k| keys[k]).collect(),
            inside,
            stand,
        })
    }

    /// Whether another building stands in the one here of half this size.
    fn crowded(&self, stand: &Stand, half: Vec2, eaves: f32) -> bool {
        let steps = |half: f32| {
            let n = (half / 1.5).ceil().max(1.0);
            (0..=(2.0 * n) as u32).map(move |k| (half - 0.6) * (k as f32 / n - 1.0))
        };
        steps(half.x).any(|x| {
            steps(half.y).any(|z| {
                [1.3, eaves / 2.0, eaves - 0.6].into_iter().any(|y| {
                    let p = stand.region(Vec3::new(x, y, z));
                    self.neighbours.iter().any(|o| o.holds(p, 0.0))
                })
            })
        })
    }
}

fn near_to(from: DVec2, ring: &[DVec2]) -> Vec<Vec2> {
    ring.iter().map(|&p| (p - from).as_vec2()).collect()
}

/// An open mapped building's walls in its chunk's mesh.
pub(super) struct Hidden {
    chunk: Entity,
    mesh: Handle<Mesh>,
    walls: Range<usize>,
    /// The paint of walls without windows.
    pub paint: Option<Handle<StandardMaterial>>,
}

/// Whether the chunk that `key`'s building is in is drawn.
pub(super) fn drawn(tiles: &SettlementTiles, chunks: &Chunks, key: Key) -> bool {
    solid(tiles, key).is_some_and(|(s, _)| place(tiles, chunks, key, s).is_some())
}

/// Where the walls of the building `s` that `key` names are drawn.
fn place(tiles: &SettlementTiles, chunks: &Chunks, key: Key, s: &Solid) -> Option<Hidden> {
    let Slot::Mapped(cell, k) = key.1 else {
        return None;
    };
    let tile = tiles.shown.get(&key.0)?.entity;
    let mut all = chunks.iter();
    let (chunk, walls, _) = all.find(|(_, w, _)| w.tile == tile && w.cell == cell)?;
    let (mesh, paint) = match s.windows() {
        Some((_, _, kit)) => (walls.meshes.get(&kit)?, None),
        None => {
            let (mesh, paint) = walls.plain.get(&s.plain_front()?)?;
            (mesh, Some(paint.clone()))
        }
    };
    Some(Hidden {
        chunk,
        mesh: mesh.clone(),
        paint,
        walls: walls.walls.get(k).filter(|w| !w.is_empty())?.clone(),
    })
}

/// Takes the building `key` names, solid by its `own` slabs, out of its chunk.
pub(super) fn hide(
    tiles: &SettlementTiles,
    chunks: &mut Chunks,
    meshes: &mut Assets<Mesh>,
    key: Key,
    own: &[Obstacle],
) -> Option<Hidden> {
    let hidden = place(tiles, chunks, key, solid(tiles, key)?.0)?;
    let mut mesh = meshes.get_mut(&hidden.mesh)?;
    SurveyWalls::show(&mut mesh, hidden.walls.clone(), false);
    if let Ok((_, _, Some(mut there))) = chunks.get_mut(hidden.chunk) {
        there.obstacles.retain(|o| !own.contains(o));
    }
    Some(hidden)
}

/// Puts a building back in its chunk, if that is still there.
pub(super) fn show(
    chunks: &mut Chunks,
    meshes: &mut Assets<Mesh>,
    hidden: &Hidden,
    own: &[Obstacle],
) {
    if let Some(mut mesh) = meshes.get_mut(&hidden.mesh) {
        SurveyWalls::show(&mut mesh, hidden.walls.clone(), true);
    }
    if let Ok((_, _, Some(mut there))) = chunks.get_mut(hidden.chunk) {
        there.obstacles.extend_from_slice(own);
    }
}

/// Whether the chunk is still the one the building was taken out of.
pub(super) fn stands(chunks: &Chunks, hidden: &Hidden) -> bool {
    chunks.contains(hidden.chunk)
}

/// The kit whose material a mapped building's walls are drawn in.
pub(super) fn kit(tiles: &SettlementTiles, key: Key) -> Option<timefly_core::settlement::KitId> {
    Some(solid(tiles, key)?.0.windows()?.2.unwrap_or_else(metro))
}
