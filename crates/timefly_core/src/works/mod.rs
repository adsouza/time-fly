//! The works index (landmark plan D3, B8): every built footprint in a region, airport strips and
//! landmarks today and canals later, bucketed so that plants, boulders, crops, houses and rock ask
//! one place whether a point is taken.
//!
//! Airport strips keep the reservation they had ([`crate::aviation::Strip::reserve`]): the
//! ground within their clearance of the centre line, water strips excepted. A landmark reserves
//! its cleared ground (its footprint unless the entry clears less) and [`LANDMARK_MARGIN_M`]
//! round it; a wall piece (the Great Wall, a city's wall), the ground within [`WALL_RESERVE_M`] of its course;
//! a canal standing at the region's age, its water and [`canals::BANK_M`] of bank either side
//! ([`Works::with_canals`]); a passenger ropeway's station or tower, its footprint and
//! [`SUPPORT_MARGIN_M`] round it; a subway stair, its opening and the way to it.

use crate::aviation::{self, Strip};
use crate::deep_time::CalendarYear;
use crate::landmarks::canals;
use crate::landmarks::enclosure::{self, WallLine};
use crate::landmarks::lines::{self, Piece, Sections};
use crate::landmarks::{self, Placed};
use crate::region::grid::{RegionGrid, RegionSpec};
use crate::transport::docks;
use bevy_math::DVec2;

mod clearance;
mod index;
use index::Index;
pub mod gorges;
pub use clearance::Clearance;
mod rails;
pub use crate::region::grid::MAX_GRADED_STEP_M;
pub use rails::{
    BIN as RAIL_BIN, CROWN_SHARE, MAX_HALF_WIDTH as RAIL_MAX_HALF_WIDTH, RailClearance,
};
mod grade;
pub use grade::{
    GRID_PAD_TEXELS, Pad, Wet, analytic_pads, grade, grade_pad, grade_with, hill_knobs, inland_wet,
    relief_knobs, smooth_under, texel_wet,
};

/// The margin (m) round a landmark's footprint that stays clear of plants and houses.
pub const LANDMARK_MARGIN_M: f64 = 2.0;
/// How far (m) from a wall's course no plant or house stands: half the widest base (a tower's
/// 5 m) and a few metres more.
pub const WALL_RESERVE_M: f64 = 8.0;
/// [`WALL_RESERVE_M`] for a Chinese city wall ([`lines::Build::Rampart`]): half its 15 m foot
/// and its bastions' 10 m, and a few metres more.
pub const RAMPART_RESERVE_M: f64 = 13.0;

/// How far (m) outside a town's wall no house stands while the wall defends it: its ditch and
/// the field of fire beyond, and as deep as the half cell of a town's footprint its wall can cut
/// off, so no fringe of houses is left on the far side.
pub const WALL_OPEN_GROUND_M: f64 = 75.0;
/// The last year walls kept that ground open. Railways and rifled guns ended their use, and
/// towns built over it.
pub const WALL_OPEN_GROUND_UNTIL: CalendarYear = CalendarYear(1870);
/// How far (m) across a walled town is looked for its wall.
const WALLED_TOWN_REACH_M: f64 = 12_000.0;

/// How far (m) from the course of a wall of `build` no plant or house stands.
pub fn wall_reserve_m(build: lines::Build) -> f64 {
    match build {
        lines::Build::Rampart => RAMPART_RESERVE_M,
        // Room for the Roman frontier ditch, the military route and overhanging crowns.
        lines::Build::RomanCurtain | lines::Build::RomanBuried => 18.,
        _ => WALL_RESERVE_M,
    }
}
/// The margin (m) round a ropeway's station or tower that stays clear of plants and houses.
pub const SUPPORT_MARGIN_M: f64 = 1.0;

fn widened(a: &landmarks::Area, by: f64) -> landmarks::Area {
    landmarks::Area {
        half: a.half + by,
        ..*a
    }
}

/// What a work is.
#[derive(Clone, Debug, PartialEq)]
pub enum Work {
    /// An airport strip, reserved within its clearance of the centre line.
    Strip(Strip),
    /// A landmark's footprint at the region's age.
    Landmark(Placed),
    /// Open ground round a ground mark (a Nazca figure) or of a container dock: no plant, crop or
    /// house, and no painted field ([`crate::landmarks::marks::open_areas`]).
    Open(landmarks::Area),
    /// A piece of a line landmark's course (the Great Wall) standing at the region's age.
    Wall(Piece),
    /// A piece of a canal holding water or a dry bed at the region's age: its water and its
    /// banks ([`canals::BANK_M`]).
    Canal(canals::Piece),
    /// The ground a passenger ropeway's station or tower takes, or an outdoor escalator
    /// (`transport::supports`).
    Support(landmarks::Area),
    /// A subway stair's opening in the sidewalk and the way to it
    /// (`transport::subway::Opening::ground`), or the ground under a ferry house
    /// (`maritime::ferries::house_grounds`).
    Stair(landmarks::Area),
    /// The open ground about a subway stair (`transport::subway::Opening::forecourt`), which only
    /// the houses that the game makes up keep off: the mapped ones stand where they do.
    Forecourt(landmarks::Area),
}

/// How far (m) from a canal piece's course its work holds: its half-width and its bank.
fn canal_reach_m(p: &canals::Piece) -> f64 {
    p.look.width_m / 2.0 + canals::BANK_M
}

/// Whether `p` is within a canal piece's interpolated half-width plus `bank_margin`.
fn hits_canal(c: &canals::Piece, p: DVec2, bank_margin: f64) -> bool {
    c.points.windows(2).enumerate().any(|(i, w)| {
        let d = w[1] - w[0];
        let t = ((p - w[0]).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
        let hw = c.segment_half_widths(i);
        let h = hw[0] + (hw[1] - hw[0]) * t;
        p.distance(w[0] + d * t) < h + bank_margin
    })
}

/// Whether the straight lines between the ends of `p` and of `q` cross.
fn segments_cross(p: [DVec2; 2], q: [DVec2; 2]) -> bool {
    let parts = |[a, b]: [DVec2; 2], [c, d]: [DVec2; 2]| {
        (b - a).perp_dot(c - a) * (b - a).perp_dot(d - a) < 0.0
    };
    parts(p, q) && parts(q, p)
}

/// Whether the segment `a`–`b` comes within `r` of a rectangle (`centre`, unit `axis` of its
/// first side, `half` sizes): it meets the rectangle widened by `r` (corners square).
pub fn segment_meets_rect(
    a: DVec2,
    b: DVec2,
    (centre, axis, half): (DVec2, DVec2, DVec2),
    r: f64,
) -> bool {
    let local = |p: DVec2| {
        let d = p - centre;
        DVec2::new(d.dot(axis), d.dot(axis.perp()))
    };
    let (a, b) = (local(a), local(b));
    let ext = half + DVec2::splat(r);
    // Liang–Barsky: clip the segment's parameter range to the widened rectangle.
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    let d = b - a;
    for (p, q) in [
        (-d.x, a.x + ext.x),
        (d.x, ext.x - a.x),
        (-d.y, a.y + ext.y),
        (d.y, ext.y - a.y),
    ] {
        if p.abs() < 1e-12 {
            if q < 0.0 {
                return false;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                lo = lo.max(t);
            } else {
                hi = hi.min(t);
            }
        }
    }
    lo <= hi
}

impl Work {
    /// Whether region-local `p` is taken by the work, widened by `margin` metres.
    fn holds(&self, p: DVec2, margin: f64) -> bool {
        match self {
            Work::Strip(s) => s.surface != 2 && s.distance(p) < s.clearance() + margin,
            Work::Landmark(l) => l.in_clearing(p, LANDMARK_MARGIN_M + margin),
            Work::Wall(w) => w.distance(p) < wall_reserve_m(w.build) + margin,
            Work::Canal(c) => hits_canal(c, p, canals::BANK_M + margin),
            Work::Open(a) => {
                let d = p - a.centre;
                d.dot(a.axis).abs() <= a.half.x + margin
                    && d.dot(a.axis.perp()).abs() <= a.half.y + margin
            }
            Work::Support(a) => widened(a, SUPPORT_MARGIN_M + margin).contains(p),
            Work::Stair(a) => widened(a, margin).contains(p),
            Work::Forecourt(_) => false,
        }
    }

    /// The square round the work's reach, region-local `(lo, hi)`: a landmark's takes in its
    /// precinct and its ruins too, so a plant tile out on the precinct learns of it
    /// (`Works::touches`) and keeps its trees off.
    fn bounds(&self) -> (DVec2, DVec2) {
        match self {
            Work::Strip(s) => {
                let end = s.point(s.length, 0.0);
                let r = DVec2::splat(s.clearance());
                (s.a.min(end) - r, s.a.max(end) + r)
            }
            Work::Landmark(l) => {
                let r = DVec2::splat(l.half.length() + LANDMARK_MARGIN_M);
                let (lo, hi) = (l.centre - r, l.centre + r);
                l.precinct
                    .iter()
                    .chain(&l.ruins)
                    .fold((lo, hi), |(lo, hi), a| {
                        let r = DVec2::splat(a.half.length());
                        (lo.min(a.centre - r), hi.max(a.centre + r))
                    })
            }
            Work::Wall(w) => w.bounds(wall_reserve_m(w.build)),
            Work::Canal(c) => {
                let r = canal_reach_m(c);
                let (lo, hi) = c.points.iter().fold(
                    (DVec2::splat(f64::INFINITY), DVec2::splat(f64::NEG_INFINITY)),
                    |(lo, hi), &p| (lo.min(p), hi.max(p)),
                );
                (lo - r, hi + r)
            }
            Work::Open(a) | Work::Stair(a) | Work::Forecourt(a) => {
                let r = DVec2::splat(a.half.length());
                (a.centre - r, a.centre + r)
            }
            Work::Support(a) => {
                let r = DVec2::splat(a.half.length() + SUPPORT_MARGIN_M);
                (a.centre - r, a.centre + r)
            }
        }
    }
}

pub use crate::landmarks::rects_overlap;
pub use aviation::{Grounds as AirportGrounds, grounds as airport_grounds};

/// Clears the crops and pasture off the region's trunk and hub airports' grounds
/// ([`airport_grounds`]) in its inner land use, so no painted field or crop shows on airport land
/// between the city's houses. A grass-era airfield ([`aviation::fields`]) is cleared to meadow
/// outright: no crops, pasture or built share, the whole texel cleared, which the terrain paints
/// as grass (Midway 1950 drew as a brown lot under the city's built share, 2026-12-17).
pub fn clear_airport_grounds(grid: &mut RegionGrid) {
    use crate::region::grid::{
        LANDUSE_BUILT, LANDUSE_CLEARING, LANDUSE_CROPLAND, LANDUSE_PASTURE, decode_landuse_share,
        encode_landuse_share,
    };
    let grounds = airport_grounds(&grid.spec);
    let fields = aviation::fields(&grid.spec);
    if grounds.is_empty() && fields.is_empty() {
        return;
    }
    let res = grid.inner.res();
    let size_m = grid.inner.size_m;
    let last = f64::from(res - 1);
    let local = |k: u32| (f64::from(k) / last - 0.5) * size_m;
    let (none, all) = (
        encode_landuse_share(Some(0.0)),
        encode_landuse_share(Some(1.0)),
    );
    for (k, texel) in grid.inner.landuse_mut().iter_mut().enumerate() {
        let k = k as u32;
        let p = DVec2::new(local(k % res), local(k / res));
        if fields.iter().any(|g| g.contains(p, 0.)) {
            texel[LANDUSE_CROPLAND] = none;
            texel[LANDUSE_PASTURE] = none;
            texel[LANDUSE_BUILT] = none;
            texel[LANDUSE_CLEARING] = all;
            continue;
        }
        if !grounds.iter().any(|g| g.contains(p, 0.)) {
            continue;
        }
        for band in [LANDUSE_CROPLAND, LANDUSE_PASTURE] {
            if decode_landuse_share(texel[band]).is_some() {
                texel[band] = none;
            }
        }
    }
}

/// A region's works, filed under squares of the ground.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Works(Index);

impl Works {
    /// The works of the region at its age: its airport strips, its grass-era airfields and its
    /// landmarks.
    pub fn for_region(spec: &RegionSpec) -> Works {
        Works::for_region_with(spec, &[])
    }

    /// [`Works::for_region`] with the pieces of `walls` standing in the region: the Great Wall,
    /// which the shell loads as a separate asset, and the region's city walls
    /// (`settlement::walls`).
    pub fn for_region_with(spec: &RegionSpec, walls: &[&Sections]) -> Works {
        let pieces: Vec<Piece> = walls
            .iter()
            .flat_map(|w| lines::for_region(w, spec))
            .collect();
        Works::of(
            aviation::strips(spec)
                .into_iter()
                .map(Work::Strip)
                .chain(aviation::fields(spec).into_iter().map(|g| {
                    Work::Open(crate::landmarks::Area {
                        centre: g.centre,
                        axis: g.axis,
                        half: g.half,
                    })
                }))
                .chain(docks::quaysides(spec).into_iter().flat_map(|quay| {
                    let taken = quay.ground.into_iter().chain([quay.basin]);
                    taken.map(move |(centre, half)| {
                        Work::Open(crate::landmarks::Area {
                            centre,
                            axis: quay.along,
                            half,
                        })
                    })
                }))
                .chain(landmarks::for_region(spec).into_iter().map(Work::Landmark))
                .chain(pieces.into_iter().map(Work::Wall))
                .chain(
                    landmarks::marks::open_areas(spec)
                        .into_iter()
                        .map(Work::Open),
                ),
        )
    }

    /// These works and the pieces of the canals in `courses` standing at the region's age (water
    /// or a dry bed).
    pub fn with_canals(self, courses: &canals::Courses, spec: &RegionSpec) -> Works {
        let pieces = canals::for_region(courses, spec)
            .into_iter()
            .filter(|p| p.look.state != canals::State::Gone)
            .map(Work::Canal);
        let water = landmarks::waterways::for_region(spec);
        Works::of(
            self.0
                .into_works()
                .into_iter()
                .chain(pieces)
                .chain(water.works().cloned().map(Work::Canal)),
        )
    }

    /// These works and the ground the region's ropeways stand on.
    pub fn with_supports(self, supports: impl IntoIterator<Item = landmarks::Area>) -> Works {
        Works::of(
            self.0
                .into_works()
                .into_iter()
                .chain(supports.into_iter().map(Work::Support)),
        )
    }

    /// These works and the ground the region's open subway stairs and ferry houses take.
    pub fn with_stairs(self, stairs: impl IntoIterator<Item = landmarks::Area>) -> Works {
        let mut stairs = stairs.into_iter().map(Work::Stair).peekable();
        if stairs.peek().is_none() {
            return self;
        }
        Works::of(self.0.into_works().into_iter().chain(stairs))
    }

    /// These works and the open ground about the region's subway stairs.
    pub fn with_forecourts(self, grounds: impl IntoIterator<Item = landmarks::Area>) -> Works {
        let mut grounds = grounds.into_iter().map(Work::Forecourt).peekable();
        if grounds.peek().is_none() {
            return self;
        }
        Works::of(self.0.into_works().into_iter().chain(grounds))
    }

    /// An index of `works`, in the order given.
    pub fn of(works: impl IntoIterator<Item = Work>) -> Works {
        let mut index = Index::default();
        for w in works {
            index.push(w);
        }
        Works(index)
    }

    pub fn is_empty(&self) -> bool {
        self.works().is_empty()
    }

    /// Every work, for what goes through the whole region once: no lookup asked at each plant or
    /// house may walk it ([`crate::lookup`]).
    pub fn works(&self) -> &[Work] {
        self.0.as_slice()
    }

    /// Whether region-local `(x, z)` is taken by a work: no plant, boulder, crop or house there.
    pub fn reserved(&self, x: f64, z: f64) -> bool {
        self.within(x, z, 0.0)
    }

    /// [`Works::within`] but for canals: a surveyed house stands on a canal's very bank
    /// ([`Works::within_canal`]), and so does a street's tree.
    pub fn reserved_ashore(&self, x: f64, z: f64, margin: f64) -> bool {
        let p = DVec2::new(x, z);
        self.candidates("reserved_ashore", p, margin)
            .any(|w| !matches!(w, Work::Canal(_)) && w.holds(p, margin))
    }

    /// Whether region-local `(x, z)` lies within `margin` metres of a work's reserved ground.
    pub fn within(&self, x: f64, z: f64, margin: f64) -> bool {
        let p = DVec2::new(x, z);
        self.candidates("within", p, margin)
            .any(|w| w.holds(p, margin))
    }

    /// The works whose squares come within `r` of `centre`, one in several squares as often.
    fn candidates(&self, name: &'static str, centre: DVec2, r: f64) -> impl Iterator<Item = &Work> {
        self.0.round(name, centre - r, centre + r).map(|(_, w)| w)
    }

    /// Whether a rectangle (region-local `centre`, unit `axis` of its first side, `half` sizes)
    /// overlaps a landmark's footprint widened by [`LANDMARK_MARGIN_M`] (or, for a footprint of
    /// cleared spots, one of its spots): a building larger than a landmark can straddle it with
    /// no corner on it (a city block over the Empire State Building's lot). Or a ropeway's
    /// tower, which is smaller than most houses.
    pub fn overlaps_landmark(&self, centre: DVec2, axis: DVec2, half: DVec2) -> bool {
        self.overlaps_landmark_where(centre, axis, half, |_| true)
            || self.overlaps_support(centre, axis, half)
    }

    /// Whether a rectangle (as [`Works::overlaps_landmark`] takes it) reaches the ground a wall
    /// keeps clear ([`wall_reserve_m`]): a city block's box can straddle a town wall with no
    /// corner near it.
    pub fn overlaps_wall(&self, centre: DVec2, axis: DVec2, half: DVec2) -> bool {
        self.near("overlaps_wall", centre, half.length())
            .into_iter()
            .any(|w| {
                let Work::Wall(piece) = w else {
                    return false;
                };
                piece.points.windows(2).any(|w| {
                    let along = w[1] - w[0];
                    let run = DVec2::new(along.length() / 2.0, wall_reserve_m(piece.build));
                    let middle = (w[0] + w[1]) / 2.0;
                    rects_overlap(
                        (centre, axis, half),
                        (middle, along.normalize_or(DVec2::X), run),
                    )
                })
            })
    }

    /// Whether the straight way from `a` to `b` runs through a wall, not by one of its gates.
    pub fn walled_across(&self, a: DVec2, b: DVec2) -> bool {
        self.near("walled_across", (a + b) * 0.5, a.distance(b) * 0.5)
            .into_iter()
            .any(|w| {
                matches!(w, Work::Wall(w)
                    if w.points.windows(2).any(|run| segments_cross([a, b], [run[0], run[1]])))
            })
    }

    /// Whether `p` stands on the open ground outside a town's wall ([`WALL_OPEN_GROUND_M`]).
    pub fn on_open_ground(&self, p: DVec2) -> bool {
        let by_wall = self
            .near("on_open_ground", p, WALL_OPEN_GROUND_M)
            .into_iter()
            .any(|w| {
                matches!(w, Work::Wall(w)
                if w.inside.is_some() && w.distance(p) < WALL_OPEN_GROUND_M)
            });
        by_wall && {
            let lines: Vec<WallLine> = self
                .walls()
                .filter_map(|w| Some((w, w.inside?)))
                .flat_map(|(w, inside)| {
                    w.points.windows(2).map(move |e| WallLine {
                        ends: [e[0], e[1]],
                        inside,
                    })
                })
                .collect();
            enclosure::outside(&lines, p, WALLED_TOWN_REACH_M, |_, _| false)
        }
    }

    /// Whether a rectangle (as [`Works::overlaps_landmark`] takes it) stands over a subway stair or
    /// in the way of it.
    pub fn overlaps_stair(&self, centre: DVec2, axis: DVec2, half: DVec2) -> bool {
        self.near("overlaps_stair", centre, half.length())
            .into_iter()
            .any(|w| {
                matches!(w, Work::Stair(a)
                    if rects_overlap((centre, axis, half), (a.centre, a.axis, a.half)))
            })
    }

    /// Whether a rectangle (as [`Works::overlaps_landmark`] takes it) stands on the open ground
    /// about a subway stair.
    pub fn overlaps_forecourt(&self, centre: DVec2, axis: DVec2, half: DVec2) -> bool {
        self.near("overlaps_forecourt", centre, half.length())
            .into_iter()
            .any(|w| {
                matches!(w, Work::Forecourt(a)
                    if rects_overlap((centre, axis, half), (a.centre, a.axis, a.half)))
            })
    }

    fn overlaps_support(&self, centre: DVec2, axis: DVec2, half: DVec2) -> bool {
        self.near("overlaps_support", centre, half.length())
            .into_iter()
            .any(|w| {
                matches!(w, Work::Support(a) if {
                    let a = widened(a, SUPPORT_MARGIN_M);
                    rects_overlap((centre, axis, half), (a.centre, a.axis, a.half))
                })
            })
    }

    /// [`Works::overlaps_landmark`] for a mapped building: an island drawn as narrow land
    /// ([`landmarks::narrow_land`]) carries it rather than displacing it.
    pub fn displaces_mapped(&self, centre: DVec2, axis: DVec2, half: DVec2) -> bool {
        self.overlaps_landmark_where(centre, axis, half, |l| {
            !landmarks::narrow_land::is_island(l)
        }) || self.overlaps_support(centre, axis, half)
    }

    /// [`Works::displaces_mapped`] for the outline in the north-south box `[min, max]` that
    /// `triangles` fill: a landmark that goes by outlines
    /// ([`by_outline`](landmarks::table::Footprint::by_outline)) leaves a neighbour whose box
    /// alone reaches it.
    pub fn displaces_outline(
        &self,
        [min, max]: [DVec2; 2],
        triangles: impl Iterator<Item = [DVec2; 3]> + Clone,
    ) -> bool {
        let (centre, half) = ((min + max) * 0.5, (max - min) * 0.5);
        let on = |l: &Placed| {
            !landmarks::narrow_land::is_island(l)
                && (!l.entry.footprint.by_outline
                    || l.keep_off(0.).into_iter().any(|sq| {
                        triangles
                            .clone()
                            .any(|t| landmarks::triangle_meets_rect(t, sq))
                    }))
        };
        self.overlaps_landmark_where(centre, DVec2::X, half, on)
            || self.overlaps_support(centre, DVec2::X, half)
    }

    /// The height (m above the sea) of the narrow island at region-local `p`, if one is there.
    pub fn island_ground_m(&self, p: DVec2) -> Option<f32> {
        self.candidates("island_ground_m", p, 0.)
            .find_map(|w| match w {
                Work::Landmark(l) => landmarks::narrow_land::island_ground_m(l, p),
                _ => None,
            })
    }

    /// The works whose squares come within `r` of `centre`, each once.
    fn near(&self, name: &'static str, centre: DVec2, r: f64) -> Vec<&Work> {
        let mut found: Vec<_> = self.0.round(name, centre - r, centre + r).collect();
        found.sort_unstable_by_key(|(k, _)| *k);
        found.dedup_by_key(|(k, _)| *k);
        found.into_iter().map(|(_, w)| w).collect()
    }

    /// Whether a playing field (as [`Works::overlaps_landmark`] takes it) lies in a park whose
    /// lawn the terrain paints (Central Park), clear of the other landmarks: it is marked out on
    /// that lawn.
    pub fn on_park_lawn(&self, centre: DVec2, axis: DVec2, half: DVec2) -> bool {
        let park = |l: &Placed| matches!(l.stage.params, landmarks::params::Params::Park(_));
        self.overlaps_landmark_where(centre, axis, half, park)
            && !self.overlaps_landmark_where(centre, axis, half, |l| !park(l))
    }

    /// Whether a churchyard (as [`Works::overlaps_landmark`] takes it) goes all round every
    /// landmark on it, as the Sedlec Ossuary stands among its graves.
    pub fn stands_in(&self, centre: DVec2, axis: DVec2, half: DVec2) -> bool {
        let round = |l: &Placed| {
            [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)]
                .iter()
                .all(|&(a, b)| {
                    let corner = l.centre + l.axis * a * l.half.x + l.axis.perp() * b * l.half.y;
                    let p = corner - centre;
                    p.dot(axis).abs() <= half.x && p.dot(axis.perp()).abs() <= half.y
                })
        };
        self.overlaps_landmark_where(centre, axis, half, |_| true)
            && !self.overlaps_landmark_where(centre, axis, half, |l| !round(l))
    }

    fn overlaps_landmark_where(
        &self,
        centre: DVec2,
        axis: DVec2,
        half: DVec2,
        counts: impl Fn(&Placed) -> bool,
    ) -> bool {
        let near = self.near("overlaps_landmark", centre, half.length());
        near.into_iter().any(|w| match w {
            Work::Landmark(l) => {
                counts(l)
                    && rects_overlap(
                        (centre, axis, half),
                        (l.centre, l.axis, l.half + DVec2::splat(LANDMARK_MARGIN_M)),
                    )
                    && l.keep_off(LANDMARK_MARGIN_M)
                        .into_iter()
                        .any(|sq| rects_overlap((centre, axis, half), sq))
            }
            Work::Strip(_)
            | Work::Wall(_)
            | Work::Open(_)
            | Work::Canal(_)
            | Work::Support(_)
            | Work::Stair(_)
            | Work::Forecourt(_) => false,
        })
    }

    /// Whether a rectangle (as [`Works::overlaps_landmark`] takes it) comes onto a canal's
    /// water or its banks: a city block's box spanning a canal with no corner on it.
    pub fn overlaps_canal(&self, centre: DVec2, axis: DVec2, half: DVec2) -> bool {
        self.within_canal(centre, axis, half, canals::BANK_M)
    }

    /// Whether a rectangle (as [`Works::overlaps_landmark`] takes it) comes within `bank_m` of a
    /// canal's water (negative: that far into it).
    pub fn within_canal(&self, centre: DVec2, axis: DVec2, half: DVec2, bank_m: f64) -> bool {
        let near = self.near("within_canal", centre, half.length());
        near.into_iter().any(|w| match w {
            Work::Canal(c) => c.points.windows(2).enumerate().any(|(i, w)| {
                let hw = c.segment_half_widths(i);
                segment_meets_rect(w[0], w[1], (centre, axis, half), hw[0].max(hw[1]) + bank_m)
            }),
            _ => false,
        })
    }

    /// Whether a canal's water lies within `reach_m` of `p`.
    pub fn canal_near(&self, p: DVec2, reach_m: f64) -> bool {
        self.candidates("canal_near", p, reach_m)
            .any(|w| matches!(w, Work::Canal(c) if hits_canal(c, p, reach_m)))
    }

    /// Whether any work reaches the region-local square `[lo, hi]`.
    pub fn touches(&self, lo: DVec2, hi: DVec2) -> bool {
        self.0.round("touches", lo, hi).any(|(_, w)| {
            let (a, b) = w.bounds();
            a.x <= hi.x && b.x >= lo.x && a.y <= hi.y && b.y >= lo.y
        })
    }

    /// Whether region-local `(x, z)` lies in a landmark's precinct (the Giza plateau) or the open
    /// ground round a ground mark, where no house stands.
    pub fn in_precinct(&self, x: f64, z: f64) -> bool {
        let p = DVec2::new(x, z);
        self.candidates("in_precinct", p, 0.).any(|w| match w {
            Work::Landmark(l) => l.precinct.is_some_and(|a| a.contains(p)),
            Work::Open(a) => a.contains(p),
            Work::Strip(_)
            | Work::Wall(_)
            | Work::Canal(_)
            | Work::Support(_)
            | Work::Stair(_)
            | Work::Forecourt(_) => false,
        })
    }

    /// Whether region-local `(x, z)` lies in a precinct of open ground or the open ground round
    /// a ground mark, where no tree stands either; a wild precinct keeps its trees.
    pub fn in_open_precinct(&self, x: f64, z: f64) -> bool {
        let p = DVec2::new(x, z);
        self.candidates("in_open_precinct", p, 0.).any(|w| match w {
            Work::Landmark(l) => l.treeless(p),
            Work::Open(a) => a.contains(p),
            Work::Strip(_)
            | Work::Wall(_)
            | Work::Canal(_)
            | Work::Support(_)
            | Work::Stair(_)
            | Work::Forecourt(_) => false,
        })
    }

    /// Whether region-local `p` lies in a precinct left wild
    /// ([`crate::landmarks::table::PrecinctGround::Wild`]).
    pub fn in_wild_precinct(&self, p: DVec2) -> bool {
        self.candidates("in_wild_precinct", p, 0.).any(|w| {
            matches!(w, Work::Landmark(l)
                if l.wild_precinct() && l.precinct.is_some_and(|a| a.contains(p)))
        })
    }

    /// Whether a mapped street at region-local `p` would run over the yard of a landmark with halls
    /// under its hill (a mine, a cellar) or over the ground kept round it: its walls and banks
    /// stand where the survey's ground lay, the hill is steeper than the survey's, and it draws
    /// its own yard.
    pub fn over_halls(&self, p: DVec2) -> bool {
        self.candidates("over_halls", p, 0.).any(|w| {
            matches!(w, Work::Landmark(l) if l.entry.ground.halls_m > 0.
                && (l.contains(p, 0.) || l.precinct.is_some_and(|a| a.contains(p))))
        })
    }

    /// Whether region-local `p` lies on a landmark's excavated ruins, whose surveyed outlines are
    /// no houses.
    pub fn in_ruins(&self, p: DVec2) -> bool {
        self.candidates("in_ruins", p, 0.)
            .any(|w| matches!(w, Work::Landmark(l) if l.ruins.is_some_and(|a| a.contains(p))))
    }

    /// The wall pieces among the works (the Great Wall standing at the region's age).
    pub fn walls(&self) -> impl Iterator<Item = &Piece> {
        self.0.walls().filter_map(|w| match w {
            Work::Wall(p) => Some(p),
            Work::Strip(_)
            | Work::Landmark(_)
            | Work::Open(_)
            | Work::Canal(_)
            | Work::Support(_)
            | Work::Stair(_)
            | Work::Forecourt(_) => None,
        })
    }

    /// The open ground round the ground marks among the works.
    pub fn open_areas(&self) -> impl Iterator<Item = &landmarks::Area> {
        self.0.open().filter_map(|w| match w {
            Work::Open(a) => Some(a),
            Work::Strip(_)
            | Work::Landmark(_)
            | Work::Wall(_)
            | Work::Canal(_)
            | Work::Support(_)
            | Work::Stair(_)
            | Work::Forecourt(_) => None,
        })
    }

    /// The landmarks among the works.
    pub fn landmarks(&self) -> impl Iterator<Item = &Placed> {
        self.0.landmarks().filter_map(|w| match w {
            Work::Landmark(l) => Some(l),
            Work::Strip(_)
            | Work::Wall(_)
            | Work::Open(_)
            | Work::Canal(_)
            | Work::Support(_)
            | Work::Stair(_)
            | Work::Forecourt(_) => None,
        })
    }
}

#[cfg(test)]
mod grade_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearsBp;
    use crate::geo::{geo_to_render, latlon_to_geo};

    fn spec(year: i32, lat: f64, lon: f64) -> RegionSpec {
        RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp::of_year(year),
            7,
        )
    }

    /// Ellis Island in 1950: its mapped halls stand on it, and no made-up house does.
    #[test]
    fn an_island_carries_mapped_buildings_and_displaces_generated_ones() {
        let works = Works::for_region(&spec(1950, 40.698_687, -74.040_703));
        let island = works
            .landmarks()
            .find(|l| landmarks::narrow_land::is_island(l))
            .unwrap();
        let at = island.centre + island.axis.perp() * 120.;
        let half = DVec2::splat(10.);
        assert!(works.overlaps_landmark(at, DVec2::X, half));
        assert!(!works.displaces_mapped(at, DVec2::X, half));
        assert_eq!(works.island_ground_m(at), Some(3.5));
        assert_eq!(works.island_ground_m(island.centre), None, "the ferry slip");
    }

    /// No plant or house stands on a ropeway's tower, nor a house over it.
    #[test]
    fn a_ropeways_supports_keep_their_ground() {
        let tower = landmarks::Area {
            centre: DVec2::new(490., -1_000.),
            axis: DVec2::new(0.6, 0.8),
            half: DVec2::new(2.5, 1.5),
        };
        let works = Works::default().with_supports([tower]);
        let at = |along: f64, across: f64| {
            let p = tower.centre + tower.axis * along + tower.axis.perp() * across;
            works.reserved(p.x, p.y)
        };
        assert!(at(0., 0.) && at(3.4, 2.4));
        assert!(!at(3.6, 0.) && !at(0., 2.6));
        let house = |off: DVec2| works.overlaps_landmark(off, DVec2::X, DVec2::splat(8.));
        assert!(house(tower.centre + 3.), "no corner of it on the tower");
        assert!(house(tower.centre + DVec2::X * 11.), "over a bucket's edge");
        assert!(!house(tower.centre + 20.));
        assert!(!works.in_precinct(490., -1_000.));
    }

    /// No plant or house stands on a subway stair or in the way of it, but one may stand by it.
    #[test]
    fn a_subway_stair_keeps_its_ground() {
        let stair = landmarks::Area {
            centre: DVec2::new(490., -1_000.),
            axis: DVec2::new(0.6, 0.8),
            half: DVec2::new(3.5, 1.5),
        };
        let works = Works::default().with_stairs([stair]);
        let at = |along: f64, across: f64| {
            stair.centre + stair.axis * along + stair.axis.perp() * across
        };
        let reserved = |p: DVec2| works.reserved(p.x, p.y);
        assert!(reserved(at(3.4, 1.4)) && !reserved(at(3.6, 0.)) && !reserved(at(0., 1.6)));
        // A street's tree stands a little farther off.
        let tree = |p: DVec2| works.reserved_ashore(p.x, p.y, 0.9);
        assert!(tree(at(0., 2.3)) && !tree(at(0., 2.5)));
        let house = |p: DVec2| works.overlaps_stair(p, stair.axis, DVec2::splat(4.));
        assert!(house(at(0., 5.4)) && !house(at(0., 5.6)));
        assert!(!works.overlaps_landmark(at(0., 0.), DVec2::X, DVec2::splat(4.)));
        assert!(Works::default().with_stairs([]).is_empty());
    }

    /// The ground about a stair is free of the houses that ask for it, and of nothing else.
    #[test]
    fn a_subway_stairs_forecourt_is_kept_from_made_up_houses_only() {
        let court = landmarks::Area {
            centre: DVec2::new(490., -1_000.),
            axis: DVec2::X,
            half: DVec2::new(6., 4.),
        };
        let works = Works::default().with_forecourts([court]);
        let house = |z: f64| works.overlaps_forecourt(DVec2::new(490., z), DVec2::X, DVec2::ONE);
        assert!(house(-1_004.9) && !house(-1_005.1));
        assert!(!works.reserved(490., -1_000.));
        assert!(!works.overlaps_stair(court.centre, DVec2::X, DVec2::ONE));
        assert!(Works::default().with_forecourts([]).is_empty());
    }

    /// Karachi's Jinnah airport (bug shots, 2026-12-14): a trunk airport in 1991 and a hub
    /// today, its grounds take in the land round its runways and lose their crops; out past
    /// them, and at the small field of 1929, the land use stands.
    #[test]
    fn a_busy_airports_grounds_keep_no_crops() {
        use crate::region::grid::{
            Field, LANDUSE_CROPLAND, LANDUSE_PASTURE, decode_landuse_share, encode_landuse_share,
        };
        use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
        let local = |s: &RegionSpec, lat: f64, lon: f64| {
            let (x, z) = s
                .frame()
                .basis()
                .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                .unwrap();
            DVec2::new(x, z)
        };
        assert!(airport_grounds(&spec(1929, 24.9065, 67.1608)).is_empty());
        for year in [1991, 2026] {
            let s = RegionSpec {
                inner_res: 1025,
                apron_res: 65,
                ..spec(year, 24.9065, 67.1608)
            };
            let grounds = airport_grounds(&s);
            assert_eq!(grounds.len(), 1, "{year}");
            let g = grounds[0];
            // The runway's middle, the land 900 m north of it, and just past its eastern end.
            for (lat, lon) in [(24.9065, 67.1608), (24.9145, 67.1608), (24.9110, 67.1770)] {
                assert!(g.contains(local(&s, lat, lon), 0.), "{year}: {lat}, {lon}");
            }
            // The city 3 km south, and the desert 3 km north.
            for (lat, lon) in [(24.8795, 67.1608), (24.9335, 67.1608)] {
                assert!(!g.contains(local(&s, lat, lon), 0.), "{year}: {lat}, {lon}");
            }
            let mut crops = [encode_landuse_share(Some(0.0)); 4];
            crops[LANDUSE_CROPLAND] = encode_landuse_share(Some(0.4));
            crops[LANDUSE_PASTURE] = encode_landuse_share(Some(0.3));
            let field = |res: u32, size: f64| {
                let n = (res * res) as usize;
                Field::dry(res, size, vec![20.0; n], vec![[0; 4]; n])
            };
            let mut grid = RegionGrid {
                spec: s,
                inner: field(1025, REGION_SIZE_M),
                apron: field(65, APRON_SIZE_M),
                boulders: vec![],
            };
            grid.inner.landuse_mut().fill(crops);
            clear_airport_grounds(&mut grid);
            let texel = |p: DVec2| {
                let last = 1024.0;
                let k = |v: f64| ((v / REGION_SIZE_M + 0.5) * last).round() as usize;
                grid.inner.landuse()[k(p.y) * 1025 + k(p.x)]
            };
            let share = |t: [u8; 4], band: usize| decode_landuse_share(t[band]);
            let on = texel(g.centre);
            assert_eq!(share(on, LANDUSE_CROPLAND), Some(0.0), "{year}");
            assert_eq!(share(on, LANDUSE_PASTURE), Some(0.0), "{year}");
            let off = texel(local(&s, 24.9335, 67.1608));
            assert!(share(off, LANDUSE_CROPLAND).unwrap() > 0.3, "{year}");
        }
    }

    /// A grass-era airfield was one mown field round its strips (the 1950 render, 2026-12-17):
    /// no house stood between Midway's four strips in its square mile, and wartime Heathrow's
    /// star kept only its strips' own clearance, not the central area's 800 m.
    #[test]
    fn grass_era_airfields_are_one_open_field() {
        use crate::region::grid::{
            Field, LANDUSE_BUILT, LANDUSE_CLEARING, decode_landuse_share, encode_landuse_share,
        };
        use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
        let local = |s: &RegionSpec, lat: f64, lon: f64| {
            let (x, z) = s
                .frame()
                .basis()
                .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                .unwrap();
            DVec2::new(x, z)
        };
        let midway = |year| spec(year, 41.7860, -87.7524);
        let s = midway(1950);
        let works = Works::for_region(&s);
        // Two gaps between the arms, inside the square mile.
        for (lat, lon) in [(41.7905, -87.7590), (41.7810, -87.7460)] {
            let p = local(&s, lat, lon);
            assert!(works.in_precinct(p.x, p.y), "{lat}, {lon}");
        }
        let out = local(&s, 41.7700, -87.7524);
        assert!(!works.in_precinct(out.x, out.y));
        // Square to the streets like the real square mile (55th to 63rd, Cicero to Central), not
        // along the diagonal first strip, whose rectangle took in the blocks past 55th Street.
        let north = local(&s, 41.7950, -87.7524);
        assert!(!works.in_precinct(north.x, north.y));
        let corner = local(&s, 41.7921, -87.7598);
        assert!(works.in_precinct(corner.x, corner.y));
        // Its ground is meadow, not the city's built share round it.
        let mut city = [encode_landuse_share(Some(0.0)); 4];
        city[LANDUSE_BUILT] = encode_landuse_share(Some(0.8));
        city[LANDUSE_CLEARING] = encode_landuse_share(Some(0.8));
        let field = |res: u32, size: f64| {
            let n = (res * res) as usize;
            Field::dry(res, size, vec![200.0; n], vec![[0; 4]; n])
        };
        let mut grid = RegionGrid {
            spec: s,
            inner: field(1025, REGION_SIZE_M),
            apron: field(65, APRON_SIZE_M),
            boulders: vec![],
        };
        grid.inner.landuse_mut().fill(city);
        clear_airport_grounds(&mut grid);
        let texel = |p: DVec2| {
            let k = |v: f64| ((v / REGION_SIZE_M + 0.5) * 1024.0).round() as usize;
            grid.inner.landuse()[k(p.y) * 1025 + k(p.x)]
        };
        let gap = texel(local(&s, 41.7905, -87.7590));
        assert_eq!(decode_landuse_share(gap[LANDUSE_BUILT]), Some(0.0));
        assert_eq!(decode_landuse_share(gap[LANDUSE_CLEARING]), Some(1.0));
        assert_eq!(texel(north), city);
        // Today's Midway is a jet-age layout: its strips keep their own clearances only.
        let today = midway(2026);
        let p = local(&today, 41.7905, -87.7590);
        assert!(!Works::for_region(&today).in_precinct(p.x, p.y));

        let heathrow = |year| aviation::strips(&spec(year, 51.4713, -0.4540));
        let star: Vec<_> = heathrow(1950)
            .into_iter()
            .filter(|r| r.key == "EGLL")
            .collect();
        assert!(!star.is_empty());
        assert!(star.iter().all(|r| r.clearance() < 200.));
        assert!(
            heathrow(1991)
                .iter()
                .filter(|r| r.key == "EGLL")
                .all(|r| r.clearance() == 800.)
        );
    }

    #[test]
    fn a_block_straddles_a_wall_with_no_corner_on_it() {
        use crate::landmarks::lines::{Build, Condition, Era, Look, Piece};
        let works = Works::of([Work::Wall(Piece {
            section: 0,
            era: Era::City,
            build: Build::RedStone,
            look: Look {
                era: Era::City,
                condition: Condition::Standing,
                towers: false,
                caption: String::new(),
            },
            points: vec![DVec2::new(-200.0, -200.0), DVec2::new(200.0, 200.0)],
            start_m: 0.0,
            before: None,
            after: None,
            inside: None,
        })]);
        let half = DVec2::new(60.0, 20.0);
        let over = |x, z| works.overlaps_wall(DVec2::new(x, z), DVec2::X, half);
        assert!(over(20.0, 0.0) && !works.reserved(20.0, 0.0));
        for (a, b) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
            assert!(!works.reserved(20.0 + a * half.x, b * half.y));
        }
        assert!(!over(140.0, 0.0));
    }

    #[test]
    fn a_town_wall_keeps_the_ground_outside_it_open() {
        use crate::landmarks::lines::{Build, Condition, Era, Look, Piece};
        // A square wall 1 km across with a gate in its west side and a palace's wall inside.
        let piece = |points: Vec<DVec2>| {
            Work::Wall(Piece {
                section: 0,
                era: Era::City,
                build: Build::Masonry,
                look: Look {
                    era: Era::City,
                    condition: Condition::Standing,
                    towers: false,
                    caption: String::new(),
                },
                points,
                start_m: 0.0,
                before: None,
                after: None,
                inside: Some(DVec2::ZERO),
            })
        };
        let v = DVec2::new;
        let works = Works::of([
            piece(vec![v(-500., -7.), v(-500., -500.), v(500., -500.)]),
            piece(vec![
                v(500., -500.),
                v(500., 500.),
                v(-500., 500.),
                v(-500., 7.),
            ]),
            piece(vec![v(100., -100.), v(100., 100.)]),
        ]);
        for p in [v(-540., 0.), v(-540., 300.), v(540., -490.), v(0., 570.)] {
            assert!(works.on_open_ground(p), "{p}");
        }
        // A street leaves by the gate, not through the wall.
        assert!(!works.walled_across(v(-520., 0.), v(-480., 0.)));
        assert!(works.walled_across(v(-520., 40.), v(-480., 40.)));
        assert!(!works.walled_across(v(-480., 40.), v(-440., 40.)));
        // Inside it, by the palace, and past the open ground, houses stand.
        for p in [
            v(-460., 0.),
            v(0., 480.),
            v(140., 0.),
            v(60., 0.),
            v(0., 600.),
        ] {
            assert!(!works.on_open_ground(p), "{p}");
        }
    }

    #[test]
    fn walls_reserve_their_course() {
        use crate::deep_time::CalendarYear;
        use crate::landmarks::lines::{Build, Era, Section};
        // A Ming stretch east through Badaling: no house or plant on it or within the reserve.
        let walls = Sections::new(vec![Section {
            era: Era::Ming,
            build: Build::Masonry,
            built: CalendarYear(1474),
            points: (0..=40)
                .map(|i| [40.35417, 115.99 + 0.001 * f64::from(i)])
                .collect(),
            inside: None,
        }]);
        let s = spec(2026, 40.35, 116.0);
        let works = Works::for_region_with(&s, &[&walls]);
        let piece = works
            .works()
            .iter()
            .find_map(|w| match w {
                Work::Wall(p) => Some(p),
                _ => None,
            })
            .expect("a piece");
        let on = (piece.points[0] + piece.points[1]) / 2.0;
        let across = (piece.points[1] - piece.points[0]).perp().normalize();
        assert!(works.reserved(on.x, on.y));
        let near = on + across * (WALL_RESERVE_M - 1.0);
        assert!(works.reserved(near.x, near.y));
        let off = on + across * (WALL_RESERVE_M + 2.0);
        assert!(!works.reserved(off.x, off.y));
        assert_eq!(
            works.landmarks().count(),
            Works::for_region(&s).landmarks().count()
        );
        // Before it was built, nothing.
        let early = Works::for_region_with(&spec(1400, 40.35, 116.0), &[&walls]);
        assert!(!early.reserved(on.x, on.y));
    }

    fn is_plant_or_castle(w: &Work) -> bool {
        matches!(w, Work::Landmark(l) if l.entry.group == crate::landmarks::power_plants::GROUP
            || l.entry.group == crate::landmarks::castles::GROUP)
    }

    #[test]
    fn airport_reservation_is_unchanged() {
        // The index answers exactly as the strips' own reservation, on a 25 m lattice round
        // Heathrow, Croydon, Kai Tak and Chek Lap Kok at every airport stop.
        for (year, lat, lon) in [
            (1929, 51.36, -0.12),
            (1991, 51.47, -0.46),
            (2026, 51.47, -0.46),
            (1929, 22.32, 114.2),
            (1991, 22.32, 114.2),
            (2026, 22.31, 113.92),
        ] {
            let s = spec(year, lat, lon);
            let strips = aviation::strips(&s);
            assert!(!strips.is_empty(), "{year} {lat}");
            // The Colnbrook waste plant stands off the end of Heathrow's north runway, and
            // Someries Castle stands off Luton's runway inside the 1991 Heathrow grid.
            let works = Works::of(
                Works::for_region(&s)
                    .works()
                    .iter()
                    .filter(|w| !is_plant_or_castle(w))
                    .cloned(),
            );
            let mut taken = 0;
            for strip in &strips {
                let end = strip.point(strip.length, 0.0);
                let (lo, hi) = (strip.a.min(end) - 1200.0, strip.a.max(end) + 1200.0);
                let mut z = lo.y;
                while z <= hi.y {
                    let mut x = lo.x;
                    while x <= hi.x {
                        let p = DVec2::new(x, z);
                        let old = strips.iter().any(|r| r.reserve(p));
                        assert_eq!(works.reserved(x, z), old, "{year} {x} {z}");
                        taken += usize::from(old);
                        x += 25.0;
                    }
                    z += 25.0;
                }
            }
            assert!(taken > 100, "{year} {lat}: {taken}");
        }
    }

    #[test]
    fn landmarks_reserve_their_footprints() {
        let s = spec(2026, 29.98, 31.13);
        let works = Works::for_region(&s);
        let khufu = works
            .landmarks()
            .find(|l| l.entry.id == "giza-khufu")
            .expect("Khufu");
        let inside = khufu.point(100.0, -100.0);
        assert!(works.reserved(inside.x, inside.y));
        let edge = khufu.point(khufu.half.x + LANDMARK_MARGIN_M - 0.1, 0.0);
        assert!(works.reserved(edge.x, edge.y));
        let out = khufu.point(khufu.half.x + LANDMARK_MARGIN_M + 0.1, 0.0);
        assert!(!works.reserved(out.x, out.y));
        assert!(works.within(out.x, out.y, 1.0));
        // Before Khufu was built, its ground is free.
        let early = Works::for_region(&spec(-3000, 29.98, 31.13));
        assert!(!early.reserved(inside.x, inside.y));
    }

    #[test]
    fn a_block_straddling_the_empire_state_building_overlaps_it() {
        let s = spec(2026, 40.7484, -73.9857);
        let works = Works::for_region(&s);
        let esb = works
            .landmarks()
            .find(|l| l.entry.id == "empire-state-building")
            .expect("the Empire State Building");
        // A block of flats wider and longer than the lot, centred on it: no corner on it.
        let half = esb.half + DVec2::splat(30.0);
        assert!(works.overlaps_landmark(esb.centre, esb.axis, half));
        // Turned 45 degrees and moved off along the lot's axis until clear.
        let turned = DVec2::from_angle(std::f64::consts::FRAC_PI_4).rotate(esb.axis);
        let r = DVec2::splat(10.0);
        let clear = esb.half.x + LANDMARK_MARGIN_M + r.length() + 0.5;
        assert!(!works.overlaps_landmark(esb.point(clear, 0.0), turned, r));
        assert!(works.overlaps_landmark(esb.point(clear - 3.0, 0.0), turned, r));
    }

    /// A ball field on the Great Lawn is marked out on Central Park's own lawn; one half under
    /// the Empire State Building is not, nor is one in open country.
    #[test]
    fn a_ball_field_on_the_great_lawn_is_on_a_parks_lawn() {
        let half = DVec2::splat(18.0);
        let on_lawn = |id: &str, along: f64| {
            let works = Works::for_region(&spec(2026, 40.7655, -73.9757));
            let l = works
                .landmarks()
                .find(|l| l.entry.id == id)
                .expect("a landmark of New York");
            works.on_park_lawn(l.point(along, 40.0), l.axis, half)
        };
        assert!(on_lawn("central-park", -140.0));
        assert!(!on_lawn("empire-state-building", 0.0));
        assert!(!on_lawn("central-park", 9_000.0));
    }

    #[test]
    fn houses_keep_off_the_giza_plateau() {
        let works = Works::for_region(&spec(2026, 29.98, 31.13));
        let khufu = works
            .landmarks()
            .find(|l| l.entry.id == "giza-khufu")
            .unwrap();
        let khafre = works
            .landmarks()
            .find(|l| l.entry.id == "giza-khafre")
            .unwrap();
        // West of Khafre's pyramid, where the checkpoint renders showed houses.
        let west = khafre.centre + (khafre.centre - khufu.centre).normalize() * 300.0;
        assert!(works.in_precinct(west.x, west.y));
        let far = khufu.centre + DVec2::new(3_000.0, 0.0);
        assert!(!works.in_precinct(far.x, far.y));
        // Before the pyramids, no precinct.
        let early = Works::for_region(&spec(-3000, 29.98, 31.13));
        assert!(!early.in_precinct(west.x, west.y));
    }

    #[test]
    fn trees_keep_off_stonehenge_downland() {
        let works = std::sync::Arc::new(Works::for_region(&spec(2026, 51.18, -1.83)));
        let stones = works
            .landmarks()
            .find(|l| l.entry.id == "stonehenge")
            .unwrap();
        // 300 m out across the axis: well past the pad, inside the downland.
        let out = stones.centre + DVec2::new(-stones.axis.y, stones.axis.x) * 300.0;
        assert!(works.in_precinct(out.x, out.y));
        assert!(!works.reserved(out.x, out.y));
        // A plant tile out there learns of the landmark (the tiles attach works only where
        // they touch them: the precinct's trees stood, 2026-12-09 renders).
        assert!(works.touches(out - 20.0, out + 20.0));
        let field = crate::settlement::SettlementField::default().with_works(works.clone());
        assert!(field.in_crown_reach(out.x, out.y));
        let far = stones.centre + DVec2::new(2_000.0, 0.0);
        assert!(!field.in_crown_reach(far.x, far.y));
    }

    #[test]
    fn no_mapped_street_runs_over_a_mines_yard() {
        // The way up to Ryugenji Mabu hung over the yard's walls as a dark slab.
        let works = Works::for_region(&spec(2026, 35.1063, 132.43769));
        let mine = works
            .landmarks()
            .find(|l| l.entry.id == "iwami-ryugenji-mabu")
            .unwrap();
        for (along, across) in [(5.0, 5.0), (0.0, mine.half.y + 30.0)] {
            assert!(works.over_halls(mine.point(along, across)));
        }
        assert!(!works.over_halls(mine.point(400.0, 0.0)));
        // A landmark without halls leaves the streets round it alone.
        let works = Works::for_region(&spec(2026, 43.878944, -103.458921));
        let rushmore = works
            .landmarks()
            .find(|l| l.entry.id == "mount-rushmore")
            .unwrap();
        assert!(!works.over_halls(rushmore.centre));
    }

    #[test]
    fn rushmore_s_wild_precinct_keeps_houses_off_and_its_trees_on() {
        // Tony, 2026-12-09: cropland ran under the mountain; then an open precinct painted a
        // bare square round it, where the real slopes are pine forest.
        let works = std::sync::Arc::new(Works::for_region(&spec(2026, 43.878944, -103.458921)));
        let rushmore = works
            .landmarks()
            .find(|l| l.entry.id == "mount-rushmore")
            .unwrap();
        assert!(rushmore.wild_precinct());
        // 100 m out from the footprint's end: in the precinct, clear of the footprint.
        let out = rushmore.point(rushmore.half.x + 100.0, 0.0);
        assert!(!works.reserved(out.x, out.y));
        assert!(works.in_precinct(out.x, out.y));
        assert!(!works.in_open_precinct(out.x, out.y));
        let field = crate::settlement::SettlementField::default().with_works(works.clone());
        assert!(!field.in_crown_reach(out.x, out.y));
        // Giza's plateau stays open ground: no tree there.
        let giza = Works::for_region(&spec(2026, 29.98, 31.13));
        let khufu = giza
            .landmarks()
            .find(|l| l.entry.id == "giza-khufu")
            .unwrap();
        assert!(!khufu.wild_precinct());
        let west = khufu.point(-khufu.half.x - 200.0, 0.0);
        assert!(giza.in_open_precinct(west.x, west.y));
    }

    #[test]
    fn olympia_s_dug_out_walls_are_no_houses() {
        // The survey maps Pheidias's workshop and the guest houses round the temple as buildings,
        // and they came out as brick houses (2026-12-22 renders). The museum, north-west of the
        // site, is a real one.
        let works = Works::for_region(&spec(2026, 37.637928, 21.63031));
        let zeus = works
            .landmarks()
            .find(|l| l.entry.id == "olympia-zeus-temple")
            .unwrap();
        let at = |east, north: f64| zeus.centre + DVec2::new(east, -north);
        assert!(works.in_ruins(at(-140.0, 40.0)));
        assert!(works.in_ruins(at(280.0, 160.0)));
        assert!(!works.in_ruins(at(-420.0, 340.0)));
    }

    #[test]
    fn cosquer_stands_inland_until_the_sea_comes_up() {
        use crate::landmarks::table::GroundKind;
        let ground = |year| {
            let works = Works::for_region(&spec(year, 43.2024, 5.4492));
            let cave = works.landmarks().find(|l| l.entry.id == "cosquer").unwrap();
            cave.ground()
        };
        assert_eq!(ground(-19_000), (GroundKind::Pad, None));
        assert_eq!(ground(-6_700), (GroundKind::Pad, None));
        assert_eq!(ground(2026), (GroundKind::Fixed, Some(-2.3)));
    }

    #[test]
    fn a_meadow_is_open_and_round() {
        // Tamgaly's canyon is steppe; the region's own cover is forest at some stops.
        let works = Works::for_region(&spec(2026, 43.80393, 75.53424));
        let rocks = works.landmarks().find(|l| l.entry.id == "tamgaly").unwrap();
        let half = rocks.precinct.unwrap().half;
        let side = rocks.point(0.9 * half.x, 0.0);
        let corner = rocks.point(0.9 * half.x, 0.9 * half.y);
        assert!(works.in_open_precinct(side.x, side.y));
        assert!(!works.in_open_precinct(corner.x, corner.y));
        // No house stands at the corner either way.
        assert!(works.in_precinct(corner.x, corner.y));
        // The paint's rectangles keep inside the round.
        let steps = rocks.open_ground();
        assert_eq!(steps.len(), 6);
        for s in steps {
            let reach = s.centre + 0.99 * (s.axis * s.half.x + s.axis.perp() * s.half.y);
            assert!(works.in_open_precinct(reach.x, reach.y));
        }
    }

    #[test]
    fn the_nazca_figures_keep_their_ground_open() {
        // The Condor (Nazca lines): houses, plants and crops keep off its open area, and the
        // shader keeps field paint out of it.
        let works = Works::for_region(&spec(2026, -14.69724, -75.12634));
        assert!(works.reserved(0.0, 0.0));
        assert!(works.in_precinct(0.0, 0.0));
        assert_eq!(works.open_areas().count(), 14);
    }

    #[test]
    fn a_generic_stadium_keeps_houses_off_its_ground_and_forecourt() {
        // Old Trafford (1910): its footprint reserved, its forecourt a precinct, from opening.
        let s = spec(2026, 53.46314, -2.29138);
        let works = Works::for_region(&s);
        let p = works
            .landmarks()
            .find(|l| l.entry.id == "stadium-old-trafford")
            .expect("Old Trafford reserved");
        assert!(works.reserved(p.centre.x, p.centre.y));
        let out = p.point(p.half.x + 20.0, 0.0);
        assert!(!works.reserved(out.x, out.y));
        assert!(works.in_precinct(out.x, out.y));
        let early = Works::for_region(&spec(1900, 53.46314, -2.29138));
        assert!(!early.reserved(p.centre.x, p.centre.y));
    }

    #[test]
    fn touches_finds_works_near_a_square() {
        let works = Works::for_region(&spec(2026, 29.98, 31.13));
        let khufu = works
            .landmarks()
            .find(|l| l.entry.id == "giza-khufu")
            .unwrap();
        let c = khufu.centre;
        assert!(works.touches(c - 10.0, c + 10.0));
        assert!(!works.touches(c + 5_000.0, c + 6_000.0));
    }

    #[test]
    fn canals_keep_their_water_and_banks() {
        use crate::landmarks::canals::{Course, Courses};
        // A canal 25 m wide (the Herengracht's reach south of the Leidsegracht, dug from 1662)
        // laid east along the region's centre line.
        let s = spec(2026, 52.37, 4.89);
        let basis = s.frame().basis();
        let at = |x: f64| {
            let g = crate::geo::render_to_geo(basis.local_to_dir(x, 0.0));
            let (lat, lon) = crate::geo::geo_to_latlon(g);
            [lat, lon]
        };
        let courses = Courses::new(vec![Course {
            id: "amsterdam-herengracht-2".into(),
            points: vec![at(-400.0), at(400.0)],
        }]);
        let works = Works::for_region(&s).with_canals(&courses, &s);
        assert!(works.works().iter().any(|w| matches!(w, Work::Canal(_))));
        // On the water and on its quay; not past the quay street.
        assert!(works.reserved(0.0, 0.0));
        assert!(works.reserved(0.0, 12.5 + canals::BANK_M - 0.5));
        assert!(!works.reserved(0.0, 12.5 + canals::BANK_M + 0.5));
        // Measured round, whichever way the canal runs.
        assert!(works.canal_near(DVec2::new(0.0, 14.0), 1.6));
        assert!(!works.canal_near(DVec2::new(0.0, 14.0), 1.4));
        assert!(!works.canal_near(DVec2::new(405.0, 13.9), 1.5));
        // A surveyed house may stand on the quay, up to the water.
        assert!(!works.reserved_ashore(0.0, 0.0, 0.0));
        let house = |z: f64| (DVec2::new(0.0, z), DVec2::X, DVec2::splat(6.0));
        for (z, over_m, meets) in [
            (18.0, 0.0, true),
            (19.0, 0.0, false),
            (17.0, 2.0, false),
            (16.0, 2.0, true),
        ] {
            let (centre, axis, half) = house(z);
            assert!(works.overlaps_canal(centre, axis, half), "{z}");
            assert_eq!(
                works.within_canal(centre, axis, half, -over_m),
                meets,
                "{z}"
            );
        }
        // A city block's box spanning the canal with no corner on it.
        let block = (
            DVec2::new(0.0, 0.0),
            DVec2::new(0.0, 1.0),
            DVec2::new(30.0, 8.0),
        );
        assert!(works.overlaps_canal(block.0, block.1, block.2));
        assert!(!works.overlaps_canal(DVec2::new(0.0, 60.0), block.1, block.2));
        // Before the ring was dug, nothing.
        let early = spec(1526, 52.37, 4.89);
        let works = Works::for_region(&early).with_canals(&courses, &early);
        assert!(!works.reserved(0.0, 0.0));
    }

    /// A segment meets a turned rectangle wherever the rectangle stands, crossing it or passing
    /// within `r` of its sides, and misses it beyond.
    #[test]
    fn a_segment_meets_a_turned_rectangle_within_its_reach() {
        let (centre, half) = (DVec2::new(700.0, -400.0), DVec2::new(30.0, 8.0));
        for turn in [0.0, 0.7, 2.0] {
            let axis = DVec2::from_angle(turn);
            let at = |u: f64, v: f64| centre + axis * u + axis.perp() * v;
            let meets = |a: DVec2, b: DVec2| segment_meets_rect(a, b, (centre, axis, half), 5.0);
            assert!(meets(at(0.0, -100.0), at(3.0, 100.0)));
            assert!(meets(at(-100.0, 12.9), at(100.0, 12.9)));
            assert!(!meets(at(-100.0, 13.1), at(100.0, 13.1)));
            assert!(meets(at(34.9, -50.0), at(34.9, 50.0)));
            assert!(!meets(at(35.1, -50.0), at(35.1, 50.0)));
            assert!(meets(at(1.0, 1.0), at(2.0, 2.0)), "inside it");
            assert!(!meets(at(-100.0, 0.0), at(-36.0, 0.0)), "short of it");
            assert!(!meets(at(45.0, 10.0), at(30.0, 20.0)), "past its corner");
        }
    }

    /// A canal's work reaches its bank from its middle, tapering with its narrowed ends, and its
    /// box with it; each kind of wall keeps its own open ground.
    #[test]
    fn canals_and_walls_reserve_their_own_width() {
        let piece = canals::Piece {
            reach: String::new(),
            look: canals::Look {
                state: canals::State::Water,
                width_m: 60.0,
                depth_m: 3.0,
                level_m: None,
                embanked: false,
                painted: false,
                fields_m: 0.0,
                caption: String::new(),
            },
            points: vec![DVec2::new(0.0, 50.0), DVec2::new(100.0, 50.0)],
            half_widths: vec![10.0, 30.0],
        };
        assert_eq!(canal_reach_m(&piece), 30.0 + canals::BANK_M);
        let hits = |x: f64, d: f64| hits_canal(&piece, DVec2::new(x, 50.0 + d), 4.0);
        for (x, half) in [(0.0, 10.0), (50.0, 20.0), (75.0, 25.0), (100.0, 30.0)] {
            for side in [-1.0, 1.0] {
                assert!(hits(x, side * (half + 3.9)), "{x}");
                assert!(!hits(x, side * (half + 4.1)), "{x}");
            }
        }
        use lines::Build;
        assert_eq!(wall_reserve_m(Build::Rampart), RAMPART_RESERVE_M);
        assert_eq!(wall_reserve_m(Build::RomanCurtain), 18.0);
        assert_ne!(WALL_RESERVE_M, RAMPART_RESERVE_M);
    }
}
