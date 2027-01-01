//! Which buildings draw: each tier's reach, the caps on how many draw in it, and a tile's
//! buildings laid out to be ranked against them quickly ([`Ranking`]).
//!
//! The caps are applied again every few metres the camera moves, over every building of every
//! tile round it: 400,000 round Midtown. Reading that many [`PlacedBuilding`]s took most of a
//! frame. A [`Ranking`] keeps only what the rank needs, in groups of near neighbours of like
//! height, so a pass reads the groups that can hold a drawn building and skips the rest.

use bevy_math::{DVec3, Vec3};

use crate::reach::{BUILDING_BLOCK_RANGE_M, BUILDING_FULL_RANGE_M, CITY_BAND_M, TIER_BAND_M};
use crate::tile_types::{Band, PlacedBuilding};

/// How the block tier's cap ranks a building `d` metres away and `height_m` tall: by its
/// apparent size, its distance scaled by [`CAP_HEIGHT_M`] over its height, so a far tower
/// outranks a nearer house. Buildings up to [`CAP_HEIGHT_M`] rank by distance alone. From
/// 2,500 m over Harlem the 20,000 nearest boxes were the low blocks round it, and Midtown's
/// towers were hidden.
pub fn block_rank(d: f32, height_m: f32) -> f32 {
    d * CAP_HEIGHT_M / height_m.max(CAP_HEIGHT_M)
}

/// The height (m) up to which the block cap ranks buildings by distance alone ([`block_rank`]).
pub const CAP_HEIGHT_M: f32 = 12.0;

/// A mapped roof can be 25% farther away than equally tall infill and still compete.
/// Making this preference absolute hides even the largest towers when a survey fills
/// the entire block budget with small roofs.
pub const MAPPED_REACH_FACTOR: f32 = 1.25;

/// A building's block rank per metre of distance: [`block_rank`] with the mapped preference.
fn block_nearness(band: Band, height_m: f32) -> f32 {
    let nearness = block_rank(1.0, height_m);
    if band == Band::Mapped {
        nearness / MAPPED_REACH_FACTOR
    } else {
        nearness
    }
}

/// The distance (m) within which the `cap` nearest of `distances` lie: the cap'th smallest, or
/// infinity while there are no more than `cap`.
pub fn cap_distance(distances: &mut [f32], cap: usize) -> f32 {
    if distances.len() <= cap {
        return f32::INFINITY;
    }
    let (_, nth, _) = distances.select_nth_unstable_by(cap, f32::total_cmp);
    *nth
}

/// The ranks of the buildings within each tier's reach: scratch lists, kept between passes.
/// Full meshes always go to mapped buildings first, then to the nearest infill.
#[derive(Default)]
pub struct Ranks {
    mapped: Vec<f32>,
    generated: Vec<f32>,
    block: Vec<f32>,
}

impl Ranks {
    fn push_full(&mut self, band: Band, rank: f32) {
        if band == Band::Mapped {
            self.mapped.push(rank);
        } else {
            self.generated.push(rank);
        }
    }
    fn full_limits(&mut self, budget: usize) -> [f32; 2] {
        let remaining = budget.saturating_sub(self.mapped.len());
        [
            cap_distance(&mut self.generated, remaining),
            cap_distance(&mut self.mapped, budget),
        ]
    }
    pub fn full_len(&self) -> usize {
        self.mapped.len() + self.generated.len()
    }
    pub fn block_len(&self) -> usize {
        self.block.len()
    }
}

/// The full tier's reach (m) at a model-LOD `scale`: its range and half its crossfade.
pub fn full_reach_m(scale: f32) -> f32 {
    (BUILDING_FULL_RANGE_M + TIER_BAND_M / 2.0) * scale
}

/// The block tier's reach for each band: from its start crossfade's near edge to its end.
fn block_reach(band: Band, scale: f32) -> (f32, f32) {
    let (start, end) = band.block_reach_scaled(scale);
    let edge = if start == BUILDING_FULL_RANGE_M * scale {
        (TIER_BAND_M * scale) / 2.0
    } else {
        (CITY_BAND_M * scale) / 2.0
    };
    let end = if end == BUILDING_BLOCK_RANGE_M {
        end
    } else {
        end + (CITY_BAND_M * scale) / 2.0
    };
    (start - edge, end)
}

/// The caps this frame: the full tier's rank limit for infill and for mapped buildings, and
/// the block tier's (infinite while a cap does not bind).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caps {
    pub full: [f32; 2],
    pub block: f32,
}

impl Caps {
    pub fn bind(self) -> bool {
        self.block.is_finite() || self.full.into_iter().any(f32::is_finite)
    }

    /// The two tiers a building of `band` may be drawn in: the full tier within its reach,
    /// the block tier within the band's; a tier that never draws the band has no reach.
    fn tiers(self, band: Band, scale: f32) -> [Tier; 2] {
        let (inner, outer) = block_reach(band, scale);
        let full_outer = if band.full() {
            full_reach_m(scale)
        } else {
            0.0
        };
        let source = usize::from(band == Band::Mapped);
        [
            Tier {
                inner: 0.0,
                outer: full_outer,
                cap: self.full[source],
            },
            Tier {
                inner,
                outer,
                cap: self.block,
            },
        ]
    }
}

/// One tier's reach and cap for a building.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tier {
    inner: f32,
    outer: f32,
    cap: f32,
}

/// What a building's slot in a tier should hold.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Slot {
    /// Within the reach and the cap: an entity, spawned if missing.
    Wanted,
    /// Within the cap and the keep margin of the reach: an entity there stays shown, but none
    /// is spawned.
    Shown,
    /// Past the cap by less than the keep margin: an entity there is hidden.
    Hidden,
    /// Past the keep margins: an entity there is despawned.
    Dropped,
}

impl Tier {
    /// Wanted within the reach and the cap; kept up to `keep_m` past either (hidden past the
    /// cap); dropped beyond. `d_inner` checks the inner reach and `d_outer` checks the outer
    /// reach (differing for `Band::CityHouse`, whose far fade tracks its parent `CityBlock`).
    fn slot(self, d_inner: f32, d_outer: f32, rank: f32, keep_m: f32) -> Slot {
        let kept = d_inner > self.inner - keep_m
            && d_outer < self.outer + keep_m
            && rank < self.cap + keep_m;
        if !kept {
            Slot::Dropped
        } else if rank >= self.cap {
            Slot::Hidden
        } else if d_inner > self.inner && d_outer < self.outer {
            Slot::Wanted
        } else {
            Slot::Shown
        }
    }
}

/// A change to one building's entity in one tier.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    /// It wants an entity; [`Ranking::hold`] once it has one.
    Spawn {
        rank: f32,
        /// Where [`Ranking::hold`] finds it.
        at: usize,
    },
    Show,
    Hide,
    Despawn,
}

/// Buildings to a group.
const GROUP: usize = 64;
/// The side (m) of the squares that order the buildings within a height class.
const SQUARE_M: f64 = 125.0;

/// What a tier's entity does, in [`Key::held`]: bit 0 (full tier) or 1 (block tier) while there
/// is one, bit 2 or 3 while it is hidden.
const HELD: [u8; 2] = [1, 2];
const HIDDEN: [u8; 2] = [4, 8];

#[derive(Clone, Copy, Debug)]
struct Key {
    /// Its footprint's centre on its ground, from the tile's anchor.
    at: Vec3,
    /// Offset from `at` to its parent `CityBlock` origin (zero except for `Band::CityHouse`).
    block_offset: Vec3,
    /// Its block rank per metre.
    nearness: f32,
    building: u32,
    band: Band,
    held: u8,
}

#[derive(Clone, Copy, Debug)]
struct Group {
    lo: Vec3,
    hi: Vec3,
    /// The least of its buildings' block ranks per metre.
    nearness: f32,
    /// Its buildings with an entity in any tier.
    held: u32,
}

impl Group {
    /// The least distance from `camera` to a building in it.
    fn distance(&self, camera: Vec3) -> f32 {
        camera.distance(camera.clamp(self.lo, self.hi))
    }
}

/// A tile's buildings as the caps read them.
#[derive(Clone, Debug, Default)]
pub struct Ranking {
    anchor: DVec3,
    keys: Vec<Key>,
    groups: Vec<Group>,
}

/// The bits of `v`, each followed by a clear one.
fn spread(v: u32) -> u64 {
    let mut v = u64::from(v & 0xffff);
    for (shift, mask) in [
        (8, 0x00ff_00ff),
        (4, 0x0f0f_0f0f),
        (2, 0x3333_3333),
        (1, 0x5555_5555),
    ] {
        v = (v | (v << shift)) & mask;
    }
    v
}

impl Ranking {
    /// `buildings` in a tile with its corner at `anchor`.
    pub fn of(buildings: &[PlacedBuilding], anchor: DVec3) -> Ranking {
        let mut order: Vec<(u64, u32)> = (0..)
            .zip(buildings)
            .map(|(i, b)| {
                let c = b.building.footprint.centre;
                let square = |v: f64| ((v / SQUARE_M) as i32 + 0x4000).max(0).cast_unsigned();
                let place = spread(square(c[0] - anchor.x)) | spread(square(c[1] - anchor.z)) << 1;
                // Half powers of two of the rank per metre: a group's least is near them all.
                let class = (-2.0 * block_nearness(b.band, b.building.height_m).log2()) as u64;
                (class.min(255) << 48 | place, i)
            })
            .collect();
        order.sort_unstable();
        let keys: Vec<Key> = order
            .into_iter()
            .map(|(_, i)| {
                let b = &buildings[i as usize];
                let c = b.building.footprint.centre;
                Key {
                    at: (DVec3::new(c[0], f64::from(b.ground_m), c[1]) - anchor).as_vec3(),
                    block_offset: Vec3::from_array(b.block_offset),
                    nearness: block_nearness(b.band, b.building.height_m),
                    building: i,
                    band: b.band,
                    held: 0,
                }
            })
            .collect();
        let groups = keys
            .chunks(GROUP)
            .map(|keys| Group {
                lo: keys.iter().fold(Vec3::INFINITY, |lo, k| {
                    lo.min(k.at).min(k.at + k.block_offset)
                }),
                hi: keys.iter().fold(Vec3::NEG_INFINITY, |hi, k| {
                    hi.max(k.at).max(k.at + k.block_offset)
                }),
                nearness: keys.iter().fold(f32::INFINITY, |n, k| n.min(k.nearness)),
                held: 0,
            })
            .collect();
        Ranking {
            anchor,
            keys,
            groups,
        }
    }

    fn local(&self, camera: DVec3) -> Vec3 {
        (camera - self.anchor).as_vec3()
    }

    /// Adds the ranks within each tier's reach to `ranks`; block ranks of `below` or more may be
    /// left out.
    fn collect(&self, camera: DVec3, scale: f32, below: f32, ranks: &mut Ranks) {
        let camera = self.local(camera);
        let full_reach = full_reach_m(scale);
        let block_reaches = Band::ALL.map(|band| block_reach(band, scale));
        for (group, keys) in self.groups.iter().zip(self.keys.chunks(GROUP)) {
            let nearest = group.distance(camera);
            if nearest >= full_reach
                && (nearest >= BUILDING_BLOCK_RANGE_M || nearest * group.nearness >= below)
            {
                continue;
            }
            for k in keys {
                let d = k.at.distance(camera);
                if d < full_reach && k.band.full() {
                    ranks.push_full(k.band, d);
                }
                let d_outer = if k.band == Band::CityHouse {
                    (k.at + k.block_offset).distance(camera)
                } else {
                    d
                };
                let (inner, outer) = block_reaches[k.band as usize];
                let rank = d_outer * k.nearness;
                if d_outer < outer && d > inner && rank < below {
                    ranks.block.push(rank);
                }
            }
        }
    }

    /// Calls `change` for each building's tier (`true`: the block tier) whose entity should
    /// change under `caps`, and notes the change; a spawn is noted by [`Self::hold`]. An entity
    /// is kept `keep_m` past where it would be spawned.
    pub fn apply(
        &mut self,
        camera: DVec3,
        caps: Caps,
        scale: f32,
        keep_m: f32,
        mut change: impl FnMut(usize, Band, bool, Change),
    ) {
        let camera = self.local(camera);
        let full_reach = full_reach_m(scale) + keep_m;
        let block_reach = BUILDING_BLOCK_RANGE_M + keep_m;
        let tiers = Band::ALL.map(|band| caps.tiers(band, scale));
        for (g, (group, keys)) in self
            .groups
            .iter_mut()
            .zip(self.keys.chunks_mut(GROUP))
            .enumerate()
        {
            let nearest = group.distance(camera);
            if group.held == 0
                && nearest >= full_reach
                && (nearest >= block_reach || nearest * group.nearness >= caps.block + keep_m)
            {
                continue;
            }
            for (i, k) in keys.iter_mut().enumerate() {
                let d = k.at.distance(camera);
                let d_block_outer = if k.band == Band::CityHouse {
                    (k.at + k.block_offset).distance(camera)
                } else {
                    d
                };
                let before = k.held;
                for (t, tier) in tiers[k.band as usize].into_iter().enumerate() {
                    let (d_outer, rank) = if t == 1 {
                        (d_block_outer, d_block_outer * k.nearness)
                    } else {
                        (d, d)
                    };
                    let slot = tier.slot(d, d_outer, rank, keep_m);
                    let held = k.held & HELD[t] != 0;
                    let hidden = k.held & HIDDEN[t] != 0;
                    let what = match slot {
                        Slot::Dropped if held => {
                            k.held &= !(HELD[t] | HIDDEN[t]);
                            Change::Despawn
                        }
                        Slot::Hidden if held && !hidden => {
                            k.held |= HIDDEN[t];
                            Change::Hide
                        }
                        Slot::Wanted | Slot::Shown if hidden => {
                            k.held &= !HIDDEN[t];
                            Change::Show
                        }
                        Slot::Wanted if !held => Change::Spawn {
                            rank,
                            at: g * GROUP + i,
                        },
                        _ => continue,
                    };
                    change(k.building as usize, k.band, t == 1, what);
                }
                if before != 0 && k.held == 0 {
                    group.held -= 1;
                }
            }
        }
    }

    /// Notes that the building [`Change::Spawn`] put `at` has its entity in the block tier or
    /// the full one, shown.
    pub fn hold(&mut self, at: usize, block: bool) {
        let k = &mut self.keys[at];
        if k.held == 0 {
            self.groups[at / GROUP].held += 1;
        }
        k.held |= HELD[usize::from(block)];
    }
}

/// The last pass's block cap, for the next one to start from.
#[derive(Clone, Copy, Debug)]
pub struct Last {
    pub block: f32,
    pub camera: DVec3,
}

/// The caps for at most `full_cap` full meshes and `block_cap` blocks of `tiles`, ranked within
/// each tier's reach of `camera`. `ranks` is left holding the ranks read: with a `last` pass,
/// not all of the block tier's.
pub fn measure<'a>(
    tiles: impl Iterator<Item = &'a Ranking> + Clone,
    camera: DVec3,
    scale: f32,
    [full_cap, block_cap]: [usize; 2],
    last: Option<Last>,
    ranks: &mut Ranks,
) -> Caps {
    // No rank grows by more than the camera has moved, so while no tile has gone, the cap lies
    // within the last one plus that. Enough ranks below it prove it; else all are read.
    let below = last.map_or(f32::INFINITY, |l| {
        l.block + l.camera.distance(camera) as f32 + 1.0
    });
    for below in [below, f32::INFINITY] {
        ranks.mapped.clear();
        ranks.generated.clear();
        ranks.block.clear();
        for tile in tiles.clone() {
            tile.collect(camera, scale, below, ranks);
        }
        if below == f32::INFINITY || ranks.block.len() > block_cap {
            break;
        }
    }
    Caps {
        full: ranks.full_limits(full_cap),
        block: cap_distance(&mut ranks.block, block_cap),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::settlement::layout::{FORM_HOUSE, MATERIAL_BAKED_BRICK};
    use timefly_core::settlement::{Building, KitId, OrientedRect};

    const KEEP_M: f32 = 50.0;

    #[test]
    fn a_slot_is_wanted_in_reach_kept_at_the_margins_and_dropped_beyond() {
        let tier = Tier {
            inner: 400.,
            outer: 2_000.,
            cap: 900.,
        };
        let slot = |d, rank| tier.slot(d, d, rank, KEEP_M);
        assert_eq!(slot(1_000., 100.), Slot::Wanted);
        // Just outside the reach, within the keep margin: an entity stays, none is spawned.
        assert_eq!(slot(390., 100.), Slot::Shown);
        assert_eq!(slot(2_010., 100.), Slot::Shown);
        // Past the cap but within its margin: hidden, wherever it is.
        assert_eq!(slot(1_000., 905.), Slot::Hidden);
        // Past either margin: dropped.
        assert_eq!(slot(1_000., 900. + KEEP_M + 1.), Slot::Dropped);
        assert_eq!(slot(400. - KEEP_M - 1., 100.), Slot::Dropped);
        assert_eq!(slot(2_000. + KEEP_M + 1., 100.), Slot::Dropped);
    }

    #[test]
    fn every_band_stands_at_its_own_number() {
        for (i, band) in Band::ALL.into_iter().enumerate() {
            assert_eq!(band as usize, i);
        }
    }

    #[test]
    fn bands_that_never_draw_full_meshes_have_no_full_reach() {
        let caps = Caps {
            full: [100., 200.],
            block: f32::INFINITY,
        };
        assert_eq!(caps.tiers(Band::Mapped, 1.0)[0].cap, 200.);
        for band in [Band::Any, Band::Mapped, Band::CityBlock] {
            let [full, _] = caps.tiers(band, 1.0);
            assert_eq!(full.outer > 0.0, band.full());
        }
        assert!(caps.bind());
    }

    #[test]
    fn full_meshes_admit_mapped_buildings_before_nearer_infill() {
        let mut ranks = Ranks::default();
        for rank in [1., 2., 3.] {
            ranks.push_full(Band::Any, rank);
        }
        for rank in [200., 300.] {
            ranks.push_full(Band::Mapped, rank);
        }
        assert_eq!(ranks.full_limits(3), [2., f32::INFINITY]);
        assert_eq!(ranks.full_limits(1), [1., 300.]);
        assert_eq!(ranks.full_limits(0), [1., 200.]);
    }

    #[test]
    fn saturated_survey_keeps_prominent_infill_and_prefers_comparable_mapped_roofs() {
        let rank = |band, d: f32, height_m| d * block_nearness(band, height_m);
        let tower = rank(Band::Any, 6_000., 90.);
        let mapped = rank(Band::Mapped, 1_100., 8.);
        let infill = rank(Band::Any, 1_000., 8.);
        let distant = rank(Band::Mapped, 4_000., 8.);
        let mut ranks = [distant, mapped, infill, tower];
        let cap = cap_distance(&mut ranks, 2);
        assert!(tower < cap && mapped < cap);
        assert!(infill >= cap && distant >= cap);
        assert_eq!(cap, block_rank(1_000., 8.));
        assert!(cap_distance(&mut ranks, 4).is_infinite());
    }

    #[test]
    fn the_block_cap_keeps_far_towers_before_near_houses() {
        // A 200 m tower 8 km off looks bigger than an 8 m house 1 km off.
        assert!(block_rank(8_000.0, 200.0) < block_rank(1_000.0, 8.0));
        // Low buildings rank by distance alone.
        assert_eq!(block_rank(1_500.0, 6.0), 1_500.0);
        assert_eq!(block_rank(1_500.0, CAP_HEIGHT_M), 1_500.0);
    }

    /// A tile of 3,000 buildings of every band and many heights.
    fn tile(seed: u32, anchor: DVec3) -> Vec<PlacedBuilding> {
        let mut state = u64::from(seed) | 1;
        let mut random = || {
            state = state.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(11);
            f64::from((state >> 40) as u32 & 0xffff) / 65_536.
        };
        (0..3_000)
            .map(|i| PlacedBuilding {
                building: Building {
                    footprint: OrientedRect {
                        centre: [anchor.x + 4_000. * random(), anchor.z + 4_000. * random()],
                        half: [5., 7.],
                        yaw: 0.,
                    },
                    height_m: (4. + 200. * random().powi(6)) as f32,
                    form: FORM_HOUSE,
                    material: MATERIAL_BAKED_BRICK,
                },
                ground_m: (30. * random()) as f32,
                seed: i,
                kit: KitId(0),
                mesh: 0,
                platform_base_m: None,
                platform: crate::tiles::PlatformFace::Walls,
                temperate: false,
                band: [
                    Band::Any,
                    Band::Mapped,
                    Band::Mapped,
                    Band::Detached,
                    Band::CityHouse,
                    Band::CityBlock,
                ][i as usize % 6],
                block_offset: [0.0; 3],
                chimney: None,
            })
            .collect()
    }

    /// The caps read plainly: every building's distance and rank, every time.
    struct Plain {
        /// Per building and tier: whether it has an entity, and whether that is hidden.
        held: Vec<Vec<[Option<bool>; 2]>>,
    }

    impl Plain {
        fn pass(
            &mut self,
            tiles: &[Vec<PlacedBuilding>],
            camera: DVec3,
            scale: f32,
            [full_cap, block_cap]: [usize; 2],
        ) -> Caps {
            let distance = |b: &PlacedBuilding| {
                let [x, z] = b.building.footprint.centre;
                DVec3::new(x, f64::from(b.ground_m), z).distance(camera) as f32
            };
            let mut ranks = Ranks::default();
            for b in tiles.iter().flatten() {
                let d = distance(b);
                if d < full_reach_m(scale) && b.band.full() {
                    ranks.push_full(b.band, d);
                }
                let (inner, outer) = block_reach(b.band, scale);
                if d < outer && d > inner {
                    let rank = d * block_nearness(b.band, b.building.height_m);
                    ranks.block.push(rank);
                }
            }
            let caps = Caps {
                full: ranks.full_limits(full_cap),
                block: cap_distance(&mut ranks.block, block_cap),
            };
            for (tile, held) in tiles.iter().zip(&mut self.held) {
                for (b, held) in tile.iter().zip(held) {
                    let d = distance(b);
                    for (t, tier) in caps.tiers(b.band, scale).into_iter().enumerate() {
                        let rank = if t == 1 {
                            d * block_nearness(b.band, b.building.height_m)
                        } else {
                            d
                        };
                        held[t] = match (tier.slot(d, d, rank, KEEP_M), held[t]) {
                            (Slot::Dropped, _) => None,
                            (Slot::Wanted, None) => Some(false),
                            (_, None) => None,
                            (slot, Some(_)) => Some(slot == Slot::Hidden),
                        };
                    }
                }
            }
            caps
        }
    }

    #[test]
    fn a_flight_draws_what_ranking_every_building_every_time_would() {
        let anchors = [[-1, -1], [0, -1], [-1, 0], [0, 0], [1, 0], [2, 0]]
            .map(|[x, z]: [i32; 2]| DVec3::new(f64::from(x), 0., f64::from(z)) * 4_000.);
        let tiles: Vec<_> = (1..).zip(anchors).map(|(s, a)| tile(s, a)).collect();
        let mut fast: Vec<Ranking> = tiles
            .iter()
            .zip(anchors)
            .map(|(t, a)| Ranking::of(t, a))
            .collect();
        let empty = |t: &Vec<PlacedBuilding>| vec![[None; 2]; t.len()];
        let mut plain = Plain {
            held: tiles.iter().map(empty).collect(),
        };
        let mut held: Vec<Vec<[Option<bool>; 2]>> = tiles.iter().map(empty).collect();
        let mut ranks = Ranks::default();
        let mut last = None;
        let (mut hidden, mut partial) = (0, 0);
        for step in 0..60 {
            let t = f64::from(step);
            // Slow, then fast, then a jump, with the budget and the ranges changing on the way.
            let x = if step < 40 {
                25. * t
            } else {
                3_000. + 200. * t
            };
            let camera = DVec3::new(x, 120. + 5. * t, 40. * t);
            let budgets = if step < 50 { [60, 900] } else { [400, 1_200] };
            let scale = if step % 20 < 15 { 1.0 } else { 0.6 };
            let caps = measure(fast.iter(), camera, scale, budgets, last, &mut ranks);
            assert_eq!(
                caps.bind(),
                plain.pass(&tiles, camera, scale, budgets).bind()
            );
            partial += usize::from(ranks.block_len() < 9_000);
            last = caps.block.is_finite().then_some(Last {
                block: caps.block,
                camera,
            });
            for (ranking, held) in fast.iter_mut().zip(&mut held) {
                let mut spawns = Vec::new();
                ranking.apply(camera, caps, scale, KEEP_M, |i, band, block, change| {
                    let slot = &mut held[i][usize::from(block)];
                    *slot = match change {
                        Change::Spawn { rank, at } => {
                            assert!(slot.is_none() && rank < caps.block.max(caps.full[1]));
                            assert!(block || band.full());
                            spawns.push((at, block));
                            Some(false)
                        }
                        Change::Show => Some(false),
                        Change::Hide => Some(true),
                        Change::Despawn => None,
                    };
                });
                for (at, block) in spawns {
                    ranking.hold(at, block);
                }
            }
            hidden += held
                .iter()
                .flatten()
                .flatten()
                .filter(|h| **h == Some(true))
                .count();
            let differ = held
                .iter()
                .flatten()
                .zip(plain.held.iter().flatten())
                .filter(|(a, b)| a != b)
                .count();
            // Centimetres of rounding may move a building that stands right at a limit.
            assert!(differ <= 2, "step {step}: {differ} buildings differ");
        }
        assert!(hidden > 0 && partial > 40, "{hidden} {partial}");
    }

    #[test]
    fn city_house_outer_reach_tracks_parent_block_offset() {
        let anchor = DVec3::ZERO;
        let house = PlacedBuilding {
            building: Building {
                footprint: OrientedRect {
                    centre: [1_080.0, 0.0],
                    half: [5.0, 7.0],
                    yaw: 0.0,
                },
                height_m: 10.0,
                form: FORM_HOUSE,
                material: MATERIAL_BAKED_BRICK,
            },
            ground_m: 0.0,
            seed: 1,
            kit: KitId(0),
            mesh: 0,
            platform_base_m: None,
            platform: crate::tiles::PlatformFace::Walls,
            temperate: false,
            band: Band::CityHouse,
            // Parent block centre is at x = 1000 (80 m closer to camera at origin).
            block_offset: [-80.0, 0.0, 0.0],
            chimney: None,
        };
        let mut ranking = Ranking::of(&[house], anchor);
        let camera = DVec3::ZERO;
        let mut ranks = Ranks::default();
        let caps = measure(
            std::iter::once(&ranking),
            camera,
            1.0,
            [100, 100],
            None,
            &mut ranks,
        );
        // The house at 1080 m would be outside CityHouse's 1050 m outer reach,
        // but its block centre at 1000 m is inside, so its block tier is wanted.
        assert_eq!(ranks.block_len(), 1);
        let mut spawned_block = false;
        ranking.apply(camera, caps, 1.0, 0.0, |i, band, block, change| {
            if i == 0 && band == Band::CityHouse && block && matches!(change, Change::Spawn { .. })
            {
                spawned_block = true;
            }
        });
        assert!(spawned_block);
    }
}
