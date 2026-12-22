//! Lakes on closed ground (water-fit Task 3): a lake planned on the coarse lattice is checked
//! against the fine ground ([`super::fine`]) before it is drawn.
//!
//! The lattice cannot see an outlet narrower than its cells (a gorge through a ridge, a gap in
//! a moraine), so it can hold water in a basin that the fine ground drains. The check floods the
//! fine ground from the lake's own nodes, lowest first (a priority flood): the water needed to
//! reach a node is the highest ground on the lowest path to it. Once that path leaves the lake's
//! domain (its reach plus the spread, where it may be drawn) below the lake's level, the basin is
//! open there, and the lake falls to that path's height, its fine spill. A lake left shallower
//! than [`MIN_LAKE_DEPTH_M`] over its lowest fine ground is no lake.
//!
//! The result is a function of the lake, the domain and the fine heights alone, so every region
//! that reads the same heights over the domain gets the same answer.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashSet};

use super::fine::{FineGrid, FineNode};
use super::rivers::river_end_reach_m;
use super::water::{lake_spread_m, reach_distances};
use timefly_core::geo::RenderDir;
use timefly_core::hydrology::params::{MIN_LAKE_DEPTH_M, SUBPOINT_M};
use timefly_core::hydrology::{EraHydrology, LakeKind};
use timefly_core::region::REGION_SIZE_M;
use timefly_core::region::coarse::CoarseField;
use timefly_core::region::frame::{EARTH_RADIUS_M, FrameBasis, RegionFrame};
use timefly_core::region::tiles::TILE_MARGIN_M;

/// The most fine nodes one lake's flood visits before the check gives up and keeps the lake as
/// planned: about 360,000 km² of ground at 300 m.
pub const LAKE_FIT_MAX_NODES: usize = 4_000_000;

/// A lake after the check.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum LakeFit {
    /// The fine ground holds the lake at its planned level.
    Held,
    /// The fine ground drains the basin at this height (m), below the planned level: the lake
    /// stands there instead.
    Lowered(f32),
    /// The basin drains, or the lake stands on no ground below its level, or its water would be
    /// shallower than [`MIN_LAKE_DEPTH_M`]: no lake. The height (m) its basin drains to (where
    /// the rivers that ran into it now end): the fine spill, the lowest fine ground of a basin
    /// too shallow to hold water, or the planned level over no lower ground.
    Dry(f32),
    /// The check could not finish: a height it needed was unknown, or the flood passed
    /// [`LAKE_FIT_MAX_NODES`]. The lake stays as planned.
    Unknown,
}

impl LakeFit {
    /// The level the lake is drawn at, from its planned `level_m`; `None` where it is no lake.
    pub fn level_m(self, level_m: f32) -> Option<f32> {
        match self {
            LakeFit::Held | LakeFit::Unknown => Some(level_m),
            LakeFit::Lowered(l) => Some(l),
            LakeFit::Dry(_) => None,
        }
    }
}

/// Lakes reaching farther than this (m) from their centre are not checked (they stay as
/// planned): the tiles under them would be too many for one region to load.
pub const LAKE_FIT_MAX_RADIUS_M: f64 = 400_000.0;

/// Where a lake is checked: its footprint, its centre and how far its domain (its reach plus
/// the spread) reaches from it.
#[derive(Clone, Debug, PartialEq)]
pub struct LakeDomain {
    pub lake: u16,
    pub level_m: f32,
    footprint: Vec<u32>,
    pub centre: RenderDir,
    /// The farthest the domain reaches from the centre (m).
    pub radius_m: f64,
    spread_m: f64,
}

impl LakeDomain {
    /// The domain of `lake` with footprint nodes `footprint`; `None` for a lake held by the
    /// data's own surface (a mapped lake is real whatever the ground says) or with no nodes.
    fn new(hydro: &EraHydrology, lake: u16, footprint: Vec<u32>) -> Option<LakeDomain> {
        let l = &hydro.lakes[lake as usize];
        if l.kind == LakeKind::Data || footprint.is_empty() {
            return None;
        }
        let dirs: Vec<_> = footprint.iter().map(|&v| hydro.lattice.dir(v).0).collect();
        let sum: bevy_math::DVec3 = dirs.iter().copied().sum();
        let centre = sum.try_normalize().unwrap_or(dirs[0]);
        let far = dirs
            .iter()
            .map(|d| centre.angle_between(*d) * EARTH_RADIUS_M)
            .fold(0.0, f64::max);
        let spread_m = lake_spread_m(hydro);
        // A footprint node's reach is the square of the four cells around it: its corners lie
        // up to a cell's diagonal away.
        let reach_m = 1.5 * hydro.lattice.mean_spacing_m();
        Some(LakeDomain {
            lake,
            level_m: l.level_m,
            footprint,
            centre: RenderDir(centre),
            radius_m: far + reach_m + spread_m,
            spread_m,
        })
    }

    /// Whether the domain is small enough to check ([`LAKE_FIT_MAX_RADIUS_M`]).
    pub fn checkable(&self) -> bool {
        self.radius_m <= LAKE_FIT_MAX_RADIUS_M
    }

    /// Whether `dir` lies in the domain: within the spread of the lake's reach.
    pub fn contains(&self, hydro: &EraHydrology, dir: RenderDir) -> bool {
        let mut inside = false;
        reach_distances(hydro, dir, self.spread_m, |id, _| inside |= id == self.lake);
        inside
    }

    /// The fine nodes at the lake's footprint nodes, where its flood starts.
    pub fn seeds(&self, hydro: &EraHydrology, grid: &FineGrid) -> Vec<FineNode> {
        self.footprint
            .iter()
            .map(|&v| grid.nearest(hydro.lattice.dir(v)))
            .collect()
    }

    /// A square covering the domain and [`TILE_MARGIN_M`] beyond: a frame at the centre and
    /// the margin past its inner square, as a field's `tiles_needed_with_margin` takes them.
    pub fn tile_square(&self) -> (RegionFrame, f64) {
        (
            RegionFrame {
                center: self.centre,
            },
            self.radius_m + TILE_MARGIN_M - REGION_SIZE_M / 2.0,
        )
    }
}

/// The domains of the lakes a region's inner square can draw or its inner rivers can end in
/// (unmapped lakes with a footprint node within its square, widened by the reach and the
/// spread or by [`river_end_reach_m`], whichever is more), checkable or not, by lake.
pub fn lakes_near(hydro: &EraHydrology, basis: &FrameBasis) -> Vec<LakeDomain> {
    let drawn = 1.5 * hydro.lattice.mean_spacing_m() + lake_spread_m(hydro);
    let half = REGION_SIZE_M / 2.0 + drawn.max(river_end_reach_m(&hydro.lattice, SUBPOINT_M));
    let mut near: Vec<u16> = hydro
        .lake_footprints()
        .filter(|&(v, _)| {
            basis
                .dir_to_local(hydro.lattice.dir(v))
                .is_some_and(|(x, z)| x.abs() <= half && z.abs() <= half)
        })
        .map(|(_, l)| l)
        .collect();
    near.sort_unstable();
    near.dedup();
    let mut footprints: BTreeMap<u16, Vec<u32>> = near.iter().map(|&l| (l, Vec::new())).collect();
    for (v, l) in hydro.lake_footprints() {
        if let Some(f) = footprints.get_mut(&l) {
            f.push(v);
        }
    }
    footprints
        .into_iter()
        .filter_map(|(l, f)| LakeDomain::new(hydro, l, f))
        .collect()
}

/// The tiles the lake checks of the region with frame `frame` read: those under every
/// checkable lake near it ([`lakes_near`]), as `field` (a probe; no tiles needed) places them.
/// The shell loads these alongside the region's own tiles once the era's pass is in.
pub fn lake_fit_tiles<F: CoarseField>(
    field: &F,
    hydro: &EraHydrology,
    frame: &RegionFrame,
) -> Vec<(u8, u8)> {
    let mut out: Vec<(u8, u8)> = lakes_near(hydro, &frame.basis())
        .iter()
        .filter(|d| d.checkable())
        .flat_map(|d| {
            let (square, margin_m) = d.tile_square();
            field.tiles_needed_with_margin(&square, margin_m)
        })
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// A node's ordering key: its face, row and column, so ties break the same way everywhere.
fn order(v: FineNode) -> (u8, u32, u32) {
    (v.face as u8, v.row, v.col)
}

/// A node waiting to be flooded, the lowest water first (heights are finite, so their bits
/// order like the numbers once the sign is folded in), ties by node order: water key, node
/// order, node index, water bits.
type Entry = (Reverse<u32>, Reverse<(u8, u32, u32)>, usize, u32);

/// The check of one lake against the fine ground, flooding from its seeds a few nodes at a time
/// ([`LakeFlood::step`]), so that a page can draw between them. See the module's rule.
#[derive(Clone)]
pub struct LakeFlood {
    level_m: f32,
    /// Seeds not yet read, in reverse.
    seeds: Vec<FineNode>,
    heap: BinaryHeap<Entry>,
    nodes: Vec<FineNode>,
    seen: HashSet<FineNode>,
    lowest: f32,
}

impl LakeFlood {
    /// The check of a lake at `level_m` from `seeds` (fine nodes at the lake's footprint).
    pub fn new(level_m: f32, mut seeds: Vec<FineNode>) -> LakeFlood {
        seeds.reverse();
        LakeFlood {
            level_m,
            seeds,
            heap: BinaryHeap::new(),
            nodes: Vec::new(),
            seen: HashSet::new(),
            lowest: f32::INFINITY,
        }
    }

    fn push(&mut self, v: FineNode, water: f32) {
        let bits = water.to_bits();
        let key = if bits >> 31 == 1 {
            !bits
        } else {
            bits | 1 << 31
        };
        self.nodes.push(v);
        let entry = (Reverse(key), Reverse(order(v)), self.nodes.len() - 1, bits);
        self.heap.push(entry);
    }

    /// Floods at most `budget` nodes (one unit each, taken from it) `inside` the lake's domain,
    /// reading heights with `height` (`None`: unknown). The lake's fit once it is known.
    pub fn step(
        &mut self,
        grid: &FineGrid,
        inside: impl Fn(FineNode) -> bool,
        mut height: impl FnMut(FineNode) -> Option<f32>,
        budget: &mut u32,
    ) -> Option<LakeFit> {
        while *budget > 0 {
            let Some(s) = self.seeds.pop() else {
                break;
            };
            *budget -= 1;
            if self.seen.insert(s) {
                let Some(h) = height(s) else {
                    return Some(LakeFit::Unknown);
                };
                if h < self.level_m {
                    self.push(s, h);
                }
            }
        }
        if !self.seeds.is_empty() {
            return None;
        }
        if self.nodes.is_empty() {
            // Every seed stands at or above the level: the lake is over no fine ground.
            return Some(LakeFit::Dry(self.level_m));
        }
        while *budget > 0 {
            // No way on, or the lowest needs the lake's own level: the basin holds it.
            let Some((_, _, k, w)) = self.heap.pop() else {
                return Some(self.held());
            };
            *budget -= 1;
            let (v, w) = (self.nodes[k], f32::from_bits(w));
            if w >= self.level_m {
                return Some(self.held());
            }
            if !inside(v) {
                // The water leaves the domain below the level: the basin is open at `w`.
                return Some(settle(w, self.lowest));
            }
            let Some(h) = height(v) else {
                return Some(LakeFit::Unknown);
            };
            self.lowest = self.lowest.min(h);
            if self.seen.len() > LAKE_FIT_MAX_NODES {
                return Some(LakeFit::Unknown);
            }
            for nb in grid.neighbours(v) {
                if !self.seen.insert(nb) {
                    continue;
                }
                // Past the domain the height is not read: leaving it at all, at the water needed
                // so far, is the escape.
                let need = if inside(nb) {
                    match height(nb) {
                        Some(h) => w.max(h),
                        None => return Some(LakeFit::Unknown),
                    }
                } else {
                    w
                };
                if need < self.level_m {
                    self.push(nb, need);
                }
            }
        }
        None
    }

    /// The lake over a basin that holds it.
    fn held(&self) -> LakeFit {
        if self.level_m - self.lowest < MIN_LAKE_DEPTH_M as f32 {
            LakeFit::Dry(self.lowest)
        } else {
            LakeFit::Held
        }
    }
}

/// The lake after its basin opens at `spill_m`, over fine ground as low as `lowest_m`.
fn settle(spill_m: f32, lowest_m: f32) -> LakeFit {
    if spill_m - lowest_m < MIN_LAKE_DEPTH_M as f32 {
        LakeFit::Dry(spill_m)
    } else {
        LakeFit::Lowered(spill_m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::cube::CubeFace;

    /// A whole check, a few nodes at a time as the page takes it and all at once: the same fit.
    fn fit_lake(
        grid: &FineGrid,
        level_m: f32,
        seeds: &[FineNode],
        inside: impl Fn(FineNode) -> bool,
        height: impl Fn(FineNode) -> Option<f32>,
    ) -> LakeFit {
        let whole = LakeFlood::new(level_m, seeds.to_vec())
            .step(grid, &inside, &height, &mut u32::MAX.clone())
            .expect("a whole flood");
        let mut sliced = LakeFlood::new(level_m, seeds.to_vec());
        let fit = (0..100_000).find_map(|_| {
            let mut budget = 7;
            let fit = sliced.step(grid, &inside, &height, &mut budget);
            assert!(
                fit.is_some() || budget == 0,
                "a slice stops only when spent"
            );
            fit
        });
        assert_eq!(fit, Some(whole));
        whole
    }

    /// A patch of a face around its centre, `r` nodes in each direction, with ground from `f`
    /// at offsets `(dc, dr)` from the centre.
    struct Patch<F> {
        grid: FineGrid,
        mid: FineNode,
        r: i64,
        f: F,
    }

    impl<F: Fn(i64, i64) -> f32> Patch<F> {
        fn new(r: i64, f: F) -> Self {
            let grid = FineGrid::new();
            let mid = FineNode {
                face: CubeFace::PosZ,
                col: grid.n / 2,
                row: grid.n / 2,
            };
            Patch { grid, mid, r, f }
        }

        fn offset(&self, v: FineNode) -> (i64, i64) {
            (
                i64::from(v.col) - i64::from(self.mid.col),
                i64::from(v.row) - i64::from(self.mid.row),
            )
        }

        fn fit(&self, level: f32, seeds: &[(i64, i64)]) -> LakeFit {
            let seeds: Vec<_> = seeds
                .iter()
                .map(|&(dc, dr)| self.grid.step(self.mid, dc, dr))
                .collect();
            fit_lake(
                &self.grid,
                level,
                &seeds,
                |v| {
                    let (dc, dr) = self.offset(v);
                    dc.abs() <= self.r && dr.abs() <= self.r
                },
                |v| {
                    let (dc, dr) = self.offset(v);
                    Some((self.f)(dc, dr))
                },
            )
        }
    }

    /// A round bowl 60 m deep, rim at 100 m, 30 nodes across, inside a domain of 40.
    fn bowl(dc: i64, dr: i64) -> f32 {
        let d = ((dc * dc + dr * dr) as f32).sqrt();
        if d <= 15.0 { 40.0 + 4.0 * d } else { 100.0 }
    }

    #[test]
    fn a_real_bowl_holds_its_lake() {
        let p = Patch::new(40, bowl);
        assert_eq!(p.fit(90.0, &[(0, 0), (3, -2)]), LakeFit::Held);
    }

    #[test]
    fn a_gorge_through_the_rim_lowers_the_lake_to_its_floor() {
        // A notch one node wide through the rim to the east, its floor at 70 m, falling away
        // past the rim to 20 m at the domain's edge.
        let gorge = |dc: i64, dr: i64| {
            if dr == 0 && dc > 0 {
                let d = dc as f32;
                if d <= 15.0 {
                    bowl(dc, dr).min(70.0)
                } else {
                    (70.0 - 2.0 * (d - 15.0)).max(20.0)
                }
            } else {
                bowl(dc, dr)
            }
        };
        let p = Patch::new(40, gorge);
        assert_eq!(p.fit(90.0, &[(0, 0)]), LakeFit::Lowered(70.0));
        // Below the notch the bowl holds.
        assert_eq!(p.fit(65.0, &[(0, 0)]), LakeFit::Held);
    }

    #[test]
    fn a_lake_draining_to_a_few_centimetres_is_no_lake() {
        // The notch cuts to 40.2 m, 0.2 m over the bowl's floor.
        let drained = |dc: i64, dr: i64| {
            if dr == 0 && dc > 0 {
                40.2
            } else {
                bowl(dc, dr)
            }
        };
        let p = Patch::new(40, drained);
        assert_eq!(p.fit(90.0, &[(0, 0)]), LakeFit::Dry(40.2));
    }

    #[test]
    fn a_lake_over_no_lower_ground_is_no_lake_and_unknown_ground_keeps_it() {
        let p = Patch::new(40, |_, _| 120.0);
        assert_eq!(p.fit(90.0, &[(0, 0)]), LakeFit::Dry(90.0));
        let grid = FineGrid::new();
        let mid = grid.nearest(timefly_core::geo::RenderDir(bevy_math::DVec3::Z));
        let fit = fit_lake(
            &grid,
            90.0,
            &[mid],
            |_| true,
            |v| (v == mid).then_some(10.0),
        );
        assert_eq!(fit, LakeFit::Unknown);
    }

    #[test]
    fn a_plain_with_no_rim_drains_at_its_own_height() {
        // Ground falling gently to the east everywhere: the lake leaves the domain at once.
        let p = Patch::new(20, |dc, _| 50.0 - 0.1 * dc as f32);
        assert_eq!(p.fit(60.0, &[(0, 0)]), LakeFit::Dry(50.0));
        // A tilted plain with a 10 m pit: the pit fills to its lip (the lowest ground beside it, one
        // node east of it at 49.7 m) and the rest drains.
        let pit = |dc: i64, dr: i64| {
            let base = 50.0 - 0.1 * dc as f32;
            if dc.abs() <= 2 && dr.abs() <= 2 {
                base - 10.0
            } else {
                base
            }
        };
        let p = Patch::new(20, pit);
        let fit = p.fit(60.0, &[(0, 0)]);
        assert!(
            matches!(fit, LakeFit::Lowered(l) if (l - 49.7).abs() < 1e-4),
            "{fit:?}"
        );
    }
}
