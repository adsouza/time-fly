//! Put generated lots and block masses on the active mapped street frontage before
//! water fitting. Source buildings, designed city plans and grade-separated roads retain
//! their own geometry.
use bevy_math::DVec2;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};
use timefly_core::cell_map::CellMap;
use timefly_core::deep_time::YearCe;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::lookup::examined;
use timefly_core::region::frame::FrameBasis;
use timefly_core::settlement::architecture::Design;
use timefly_core::settlement::city::civic::Ground;
use timefly_core::settlement::city::fabric::schools;
use timefly_core::settlement::city::survey::{MappedBlocks, SurveyGround};
use timefly_core::settlement::layout::{
    FORM_MOUND, FORM_PALISADE, FORM_SPHERE, FormId, OrientedRect,
};
use timefly_core::settlement::{Building, Layout, Site, SiteCarry, SiteOrigin, Style, europe};

use crate::roads::block_street_m;
use crate::street_fronts::{StreetFronts, lines_streets};

const CELL: f64 = 64.;
const FRONT_YARD: f64 = 19.;
const SETBACK: f64 = 1.;
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Street {
    a: DVec2,
    b: DVec2,
    half: f64,
    id: u64,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct StreetFrontages {
    streets: Vec<Street>,
    cells: CellMap<(i32, i32), Vec<usize>>,
}
fn cells(a: DVec2, b: DVec2) -> impl Iterator<Item = (i32, i32)> {
    let lo = (a.min(b) / CELL).floor().as_ivec2();
    let hi = (a.max(b) / CELL).floor().as_ivec2();
    (lo.x..=hi.x).flat_map(move |x| (lo.y..=hi.y).map(move |y| (x, y)))
}

/// The widest strip (m) between a divided street's two carriageways: narrower than a lot.
const MEDIAN_M: f64 = 10.0;
/// A measured bay-and-gable house wider (m) than this is a pair under one roof.
const PAIR_M: f64 = 8.5;
/// The least share of a street's width that its other carriageway has: a drive beside it has less.
const CARRIAGEWAY_SHARE: f64 = 0.75;
/// The sine of the most (about 15°) two carriageways of one street turn from each other.
const PARALLEL_SIN: f64 = 0.26;

impl StreetFrontages {
    /// Coarse terrain coverage of the surface streets used to align houses.
    pub(crate) fn occupied_cells(&self) -> impl Iterator<Item = DVec2> + '_ {
        self.cells
            .keys()
            .map(|&(x, z)| (DVec2::new(x as f64, z as f64) + 0.5) * CELL)
    }

    pub fn insert(&mut self, id: u64, a: DVec2, b: DVec2, half: f64) {
        if a.distance_squared(b) < 0.01 {
            return;
        }
        let slot = self.streets.len();
        self.streets.push(Street { a, b, half, id });
        for cell in cells(a.min(b) - half, b.max(a) + half) {
            self.cells.entry(cell).or_default().push(slot);
        }
    }

    /// The streets in the cells within `reach` of `p`, one in several cells as often.
    fn round(&self, p: DVec2, reach: f64) -> impl Iterator<Item = usize> {
        cells(p - reach, p + reach)
            .filter_map(|key| self.cells.get(&key))
            .flatten()
            .copied()
    }

    /// The streets round the spot `p`, as [`round`](Self::round) lists them.
    pub fn beside(&self, p: DVec2, reach: f64) -> impl Iterator<Item = (DVec2, DVec2, f64)> {
        examined("streets beside", self.round(p, reach)).map(|i| {
            let s = self.streets[i];
            (s.a, s.b, s.half)
        })
    }

    /// Surface streets in the district, once per segment even across index cells.
    pub fn nearby(
        &self,
        centre: DVec2,
        radius: f64,
    ) -> impl Iterator<Item = (DVec2, DVec2, f64)> + '_ {
        let mut ids: Vec<_> = self.round(centre, radius).collect();
        ids.sort_unstable();
        ids.dedup();
        ids.into_iter().map(|i| {
            let s = self.streets[i];
            (s.a, s.b, s.half)
        })
    }

    /// The yaw of a lot at `p` whose front faces the nearest street within `reach` of it.
    fn along(&self, p: DVec2, reach: f64) -> Option<f64> {
        let (_, foot, a, b) = self
            .beside(p, reach)
            .map(|(a, b, _)| {
                let d = b - a;
                let foot = a + d * ((p - a).dot(d) / d.length_squared()).clamp(0.0, 1.0);
                (p.distance(foot), foot, a, b)
            })
            .filter(|&(gap, ..)| gap <= reach)
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        let axis = (b - a).normalize();
        let yaw = (-axis.y).atan2(axis.x);
        // A lot's front is its local +z: (sin yaw, cos yaw).
        let front = DVec2::new(yaw.sin(), yaw.cos());
        Some(if (foot - p).dot(front) < 0.0 {
            yaw + std::f64::consts::PI
        } else {
            yaw
        })
    }

    /// Whether the way at `p`, running along `axis` and `half` m wide to its edge, has its other
    /// carriageway on the side `out` points to (unit, across it): a street alongside, not much
    /// narrower, the ground between them under [`MEDIAN_M`] wide.
    pub fn divided(&self, p: DVec2, axis: DVec2, half: f64, out: DVec2) -> bool {
        self.beside(p, half + MEDIAN_M).any(|(a, b, other)| {
            let d = b - a;
            let along = (p - a).dot(d) / d.length_squared();
            let gap = (a + d * along - p).dot(out) - half - other;
            // Its own line lies half a road away on both sides.
            (0.0..=1.0).contains(&along)
                && other >= half * CARRIAGEWAY_SHARE
                && d.normalize().perp_dot(axis).abs() < PARALLEL_SIN
                && (-half..MEDIAN_M).contains(&gap)
        })
    }

    /// The streets that run along `axis` past `p`, within `reach` m from their edge: how far that
    /// is, and their half width.
    pub fn alongside(&self, p: DVec2, axis: DVec2, reach: f64) -> impl Iterator<Item = (f64, f64)> {
        self.beside(p, reach).filter_map(move |(a, b, half)| {
            let d = b - a;
            let along = (p - a).dot(d) / d.length_squared();
            let gap = (a + d * along).distance(p) - half;
            ((0.0..=1.0).contains(&along)
                && d.normalize().perp_dot(axis).abs() < PARALLEL_SIN
                && gap < reach)
                .then_some((gap, half))
        })
    }

    /// Whether `p`, on a way along `axis`, lies on the carriageway of a street that crosses it.
    pub fn crosses(&self, p: DVec2, axis: DVec2) -> bool {
        self.beside(p, 0.0).any(|(a, b, half)| {
            let d = b - a;
            let along = ((p - a).dot(d) / d.length_squared()).clamp(0.0, 1.0);
            d.normalize().perp_dot(axis).abs() >= PARALLEL_SIN
                && (a + d * along).distance_squared(p) < half * half
        })
    }

    /// A narrow, low measured house may take the rowhouse finish if a
    /// street identifies its front. Only permute axes and reverse direction,
    /// preserving all four measured lot corners and the reported height. The design is the
    /// neighbourhood's own ([`rowhouse_at`](timefly_core::settlement::architecture::rowhouse_at)).
    pub fn brownstone(
        &self,
        mut lot: OrientedRect,
        height: f32,
        basis: &FrameBasis,
        year: YearCe,
    ) -> Option<(OrientedRect, Design)> {
        use timefly_core::settlement::{
            architecture::{brownstone_share, rowhouse_at},
            sites::seed_unit_at,
        };
        if self.streets.is_empty() {
            return None;
        }
        if lot.half[0] > lot.half[1] {
            lot.half.swap(0, 1);
            lot.yaw += FRAC_PI_2;
        }
        let [width, depth] = lot.half;
        let p = DVec2::from(lot.centre);
        let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(p.x, p.y)));
        let mut design = rowhouse_at(lat, lon);
        if design == Design::BayHouse && width > PAIR_M / 2. {
            design = Design::BayPair;
        }
        // Baltimore's are smaller: some of two storeys, on lots of thirteen feet.
        let (heights, widths, depths) = match design {
            Design::MarbleRowhouse => (5.8..=14.0, 1.9..=3.6, 4.5..=11.5),
            // The survey guesses most heights here.
            Design::BayHouse => (5.0..=14.0, 2.0..=PAIR_M / 2., 4.5..=13.0),
            Design::BayPair => (5.0..=14.0, PAIR_M / 2.0..=7.2, 4.5..=13.0),
            _ => (9.0..=15.5, 2.4..=3.95, 6.0..=11.5),
        };
        if !heights.contains(&height) || !widths.contains(&width) || !depths.contains(&depth) {
            return None;
        }
        let share = brownstone_share(lat, lon, year);
        if share == 0. {
            return None;
        }
        let front = DVec2::new(lot.yaw.sin(), lot.yaw.cos());
        let reach = depth + 12.;
        let (sign, id, _) = examined("brownstone", self.round(p, reach))
            .filter_map(|i| {
                let s = self.streets[i];
                let axis = (s.b - s.a).normalize();
                let along = (p - s.a).dot(axis);
                if axis.dot(front).abs() > 0.25 || !(0.0..=s.a.distance(s.b)).contains(&along) {
                    return None;
                }
                let offset = (s.a + axis * along - p).dot(front);
                let gap = offset.abs() - depth - s.half;
                (-1.0..=10.)
                    .contains(&gap)
                    .then_some((offset.signum(), s.id, gap))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2).then(a.1.cmp(&b.1)))?;
        if seed_unit_at((id >> 32) as u32, 12, id) >= share {
            return None;
        }
        if sign < 0. {
            lot.yaw += std::f64::consts::PI;
        }
        Some((lot, design))
    }

    /// A corner can have two eligible frontages. Pick the nearest one with room for
    /// the whole footprint after its turn and setback. Preserve the source side of the street.
    fn fit(
        &self,
        original: OrientedRect,
        reservations: &[&SurveyGround],
        blocks: &MappedBlocks,
    ) -> Option<OrientedRect> {
        if blocks.overlaps(&original) {
            return None;
        }
        let available =
            |r: &OrientedRect| !reservations.iter().any(|g| g.overlaps(r)) && !blocks.overlaps(r);
        let p = DVec2::from(original.centre);
        let reach = FRONT_YARD + original.half[0].hypot(original.half[1]);
        let mut ids: Vec<_> = examined("frontage", self.round(p, reach)).collect();
        ids.sort_unstable();
        ids.dedup();
        let mut options = Vec::new();
        for i in ids {
            let s = self.streets[i];
            let d = s.b - s.a;
            let len = d.length();
            let axis = d / len;
            let along = (p - s.a).dot(axis);
            // An endpoint has no frontage beyond the street. Permit only the part
            // of an end lot whose face can actually meet its last segment.
            if along < -original.half[0].min(original.half[1])
                || along > len + original.half[0].min(original.half[1])
            {
                continue;
            }
            let dist = p.distance(s.a + axis * along.clamp(0., len));
            if dist - s.half > reach {
                continue;
            }
            let yaw = (-axis.y).atan2(axis.x);
            let turn = (yaw - original.yaw + FRAC_PI_4).rem_euclid(FRAC_PI_2) - FRAC_PI_4;
            let mut lot = OrientedRect {
                yaw: original.yaw + turn,
                ..original
            };
            let side = axis.perp();
            let signed = (p - s.a).dot(side);
            let depth = lot
                .corners()
                .into_iter()
                .map(|v| (DVec2::from(v) - p).dot(side).abs())
                .fold(0., f64::max);
            if dist - s.half - depth > FRONT_YARD {
                continue;
            }
            let shift = (s.half + SETBACK + depth - signed.abs()).max(0.);
            if signed.abs() < 0.05 || shift > depth.min(11.) {
                continue;
            }
            lot.centre = (p + side * (signed.signum() * shift)).to_array();
            options.push((dist - s.half, turn.abs(), s.id, i, lot));
        }
        if options.is_empty() {
            return available(&original).then_some(original);
        }
        options.sort_unstable_by(|a, b| {
            a.0.total_cmp(&b.0)
                .then_with(|| a.1.total_cmp(&b.1))
                .then(a.2.cmp(&b.2))
                .then(a.3.cmp(&b.3))
        });
        options.into_iter().map(|o| o.4).find(available)
    }
}

fn transformed(rect: OrientedRect, old: &OrientedRect, new: &OrientedRect) -> OrientedRect {
    let [x, z] = old.to_local(rect.centre[0], rect.centre[1]);
    let (s, c) = new.yaw.sin_cos();
    OrientedRect {
        centre: [new.centre[0] + x * c + z * s, new.centre[1] - x * s + z * c],
        yaw: rect.yaw + new.yaw - old.yaw,
        ..rect
    }
}

/// The least half-side (m) of a piece of a street block split round a surveyed lane
/// ([`block_pieces`]): about one house wide.
pub const BLOCK_PIECE_MIN_HALF_M: f64 = 4.0;

/// Block `b` cut in halves along each side long enough to leave pieces at least
/// [`BLOCK_PIECE_MIN_HALF_M`] across: four pieces, two, or none. A street block a mapped
/// lane crosses is tried again in these, and each of them in its own, so the pieces between
/// the lanes still stand (Granada 1450 renders, 2026-12-21: the Albaicín's and the Realejo's
/// surveyed lanes left bare ground under the city, every block touching a lane dropped).
pub fn block_pieces(b: &Building) -> Vec<Building> {
    let split = b.footprint.half.map(|h| h >= 2.0 * BLOCK_PIECE_MIN_HALF_M);
    if !split[0] && !split[1] {
        return Vec::new();
    }
    let half = [0, 1].map(|k| b.footprint.half[k] / if split[k] { 2.0 } else { 1.0 });
    let steps = |k: usize| -> &'static [f64] { if split[k] { &[-1.0, 1.0] } else { &[0.0] } };
    let (s, c) = b.footprint.yaw.sin_cos();
    let [cx, cz] = b.footprint.centre;
    steps(0)
        .iter()
        .flat_map(|&i| steps(1).iter().map(move |&j| (i * half[0], j * half[1])))
        .map(|(u, v)| Building {
            footprint: OrientedRect {
                centre: [cx + u * c + v * s, cz - u * s + v * c],
                half,
                yaw: b.footprint.yaw,
            },
            ..*b
        })
        .collect()
}

/// The most (m) a street may drift across a block's piece from one end to the other, before the
/// block is first halved along the street ([`cut_along`]).
const CUT_DRIFT_M: f64 = 6.0;

/// Block `r` cut along the street from `a` to `b` (`half` m wide to its edge) that runs through
/// it: on each side with room for one, the larger of a piece turned to the street and one left
/// as the block lies. Where the street runs so aslant that either would waste much ground, the
/// block's two halves along it instead, for each to be cut in its turn.
fn cut_along(r: &OrientedRect, (a, b, half): (DVec2, DVec2, f64)) -> Vec<OrientedRect> {
    let axis = (b - a).normalize();
    let yaw = (-axis.y).atan2(axis.x);
    // The block's side that runs nearest the street's way, and the street's turn from it.
    let quarters = ((yaw - r.yaw) / FRAC_PI_2).round();
    let own = r.yaw + quarters * FRAC_PI_2;
    let (sin, cos) = (yaw - own).sin_cos();
    let [long, deep] = if quarters.rem_euclid(2.0) == 0.0 {
        r.half
    } else {
        [r.half[1], r.half[0]]
    };
    let centre = DVec2::from(r.centre);
    let way = DVec2::new(own.cos(), -own.sin());
    let drift = long * sin.abs();
    if drift > CUT_DRIFT_M && long >= 2.0 * BLOCK_PIECE_MIN_HALF_M {
        return [-0.5, 0.5]
            .map(|k| OrientedRect {
                centre: (centre + way * (long * k)).to_array(),
                half: [long * 0.5, deep],
                yaw: own,
            })
            .to_vec();
    }
    // A piece from the street's edge, `near` m out from the middle, to the block's, `far`.
    let piece = |across: DVec2, yaw: f64, near: f64, far: f64| {
        let depth = (far - near.max(-far)) * 0.5;
        let lost = if yaw == own { 0.0 } else { depth * sin.abs() };
        OrientedRect {
            centre: (centre + across * (far - depth)).to_array(),
            half: [long * if yaw == own { 1.0 } else { cos } - lost, depth],
            yaw,
        }
    };
    let clear = half + SETBACK + 0.05;
    let (square, plumb) = (axis.perp(), way.perp());
    let street = (a - centre).dot(square);
    [-1.0, 1.0]
        .into_iter()
        .filter_map(|side| {
            let turned = piece(
                square * side,
                yaw,
                street * side + clear,
                deep * cos - drift * 0.5,
            );
            let edge = (street * side + clear + drift) / cos;
            [turned, piece(plumb * side, own, edge, deep)]
                .into_iter()
                .filter(|r| r.half[0].min(r.half[1]) >= BLOCK_PIECE_MIN_HALF_M)
                .max_by(|a, b| spread(a).total_cmp(&spread(b)))
        })
        .collect()
}

/// A quarter of the ground (m²) `r` covers.
fn spread(r: &OrientedRect) -> f64 {
    r.half[0] * r.half[1]
}

/// How much (m) of the street from `a` to `b`, `half` m wide to its edge, runs within `r`.
fn length_within(r: &OrientedRect, (a, b, half): (DVec2, DVec2, f64)) -> f64 {
    let [a, b] = [a, b].map(|p| DVec2::from(r.to_local(p.x, p.y)));
    let (d, reach) = (b - a, DVec2::from(r.half) + half);
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for i in 0..2 {
        if d[i].abs() < 1e-9 {
            if a[i].abs() >= reach[i] {
                return 0.0;
            }
            continue;
        }
        let ends = [(-reach[i] - a[i]) / d[i], (reach[i] - a[i]) / d[i]];
        from = from.max(ends[0].min(ends[1]));
        to = to.min(ends[0].max(ends[1]));
    }
    (to - from).max(0.0) * d.length()
}

/// A city block and its near-detail houses get the same rigid transform. A block
/// spanning an intersection can be left out while eligible individual lots still fit.
#[derive(Clone)]
pub struct StreetFit {
    pub site: Site,
    pub layout: Layout,
    carry: SiteCarry,
    masses: Vec<Building>,
    houses: Vec<Building>,
    /// Which of `houses` were laid wall to wall with another, and those of them placed so far
    /// (in the layout's buildings, in order).
    in_row: Vec<bool>,
    of_rows: Vec<usize>,
    transforms: Vec<(OrientedRect, OrientedRect)>,
    next: usize,
    /// The rows still being laid along the streets, whether there are any, and how many houses
    /// the district wants in all.
    fronts: Option<Box<StreetFronts>>,
    lined: bool,
    wanted: usize,
    /// The least width (m) of a street that parts its blocks ([`block_street_m`]).
    parting_m: f64,
    occupied: SurveyGround,
    moved: SurveyGround,
    /// The distant blocks placed so far.
    built: SurveyGround,
    /// Whether its schools have their lots ([`StreetFit::settle_schools`]).
    schooled: bool,
}
impl StreetFit {
    pub fn eligible(site: &Site, streets: &StreetFrontages, year: YearCe) -> bool {
        !streets.streets.is_empty()
            && !site.city
            && !matches!(site.origin, SiteOrigin::Skyline(_))
            && (matches!(
                site.style,
                Style::Grid
                    | Style::Plain
                    | Style::Packed
                    | Style::Longhouses
                    | Style::Tell
                    | Style::Modern
                    | Style::Metro
                    | Style::Colonial
                    | Style::Medieval
                    | Style::Medina
            ) || (matches!(site.style, Style::Wards | Style::Machi)
                && lines_streets(site, year)))
    }
    pub fn new(
        site: Site,
        mut layout: Layout,
        carry: SiteCarry,
        streets: &StreetFrontages,
        basis: &FrameBasis,
        year: YearCe,
    ) -> Self {
        let masses = std::mem::take(&mut layout.masses);
        let houses = std::mem::take(&mut layout.buildings);
        // Its blocks turn to the mapped streets, which carry their own pavements.
        layout.street_blocks.clear();
        let (mut occupied, mut dealt) = (SurveyGround::default(), Vec::new());
        if lines_streets(&site, year) {
            for b in &houses {
                if !stays_put(b) {
                    dealt.push(*b);
                } else if schools::is_school(b.form) {
                    // It finds its lot before any house does.
                } else if let Some(b) = carry.building(basis, b) {
                    keep_lot(&mut occupied, &b.footprint);
                }
            }
            if dealt.iter().any(|b| terraced(b.form)) {
                dealt.retain(|b| terraced(b.form));
            }
        }
        let wanted = houses.len();
        let (lat, lon) = geo_to_latlon(render_to_geo(site.centre));
        let parting_m = block_street_m(lat, lon, year);
        let fronts = StreetFronts::new(&site, dealt, &carry, streets, basis, year).map(Box::new);
        Self {
            lined: fronts.is_some(),
            fronts,
            wanted,
            site,
            layout,
            carry,
            masses,
            in_row: if own_lots(&site) {
                vec![false; houses.len()]
            } else {
                joined(&houses)
            },
            of_rows: Vec::new(),
            houses,
            transforms: Vec::new(),
            next: 0,
            parting_m,
            occupied,
            moved: SurveyGround::default(),
            built: SurveyGround::default(),
            schooled: false,
        }
    }
    pub fn step(
        &mut self,
        survey: &crate::survey::Survey,
        basis: &FrameBasis,
        budget: usize,
    ) -> bool {
        if !std::mem::replace(&mut self.schooled, true) {
            self.settle_schools(survey, basis);
        }
        if self.step_fronts(survey, basis, budget) {
            return false;
        }
        let end = (self.next + budget).min(self.masses.len() + self.houses.len());
        while self.next < end {
            let i = self.next;
            self.next += 1;
            let mass = i < self.masses.len();
            // A distant block stands over today's narrow streets ([`Survey::lanes`]).
            // Neighbouring blocks turn to different streets, so each keeps off those placed
            // (Nairobi 1991 renders, 2026-12-23: blocks stood through each other).
            let grounds: &[&SurveyGround] = if mass {
                &[&survey.ground, &self.built]
            } else {
                &[&survey.ground, &survey.lanes]
            };
            let reserved = |r: &OrientedRect| grounds.iter().any(|g| g.overlaps(r));
            let mut b = if mass {
                self.masses[i]
            } else {
                self.houses[i - self.masses.len()]
            };
            if !mass && stays_put(&b) {
                self.layout.buildings.push(b);
                continue;
            }
            let Some(original) = self.carry.building(basis, &b).map(|v| v.footprint) else {
                continue;
            };
            let fit = if mass {
                let turned = survey.streets.fit(original, grounds, &survey.blocks);
                self.block_fit(survey, basis, grounds, original, turned)
            } else {
                self.house_fit(survey, grounds, &b, original)
            };
            let Some(fit) = fit else {
                // A block too big for the room between the mapped lanes stands in pieces
                // that fit (Granada 1450: the Albaicín's lanes left their blocks bare).
                if mass && !survey.blocks.overlaps(&original) {
                    let pieces = self.pieces(survey, basis, &b, &original);
                    self.masses.extend(pieces);
                }
                continue;
            };
            if !mass && fit == original && self.moved.overlaps(&fit) {
                continue;
            }
            if fit != original {
                if reserved(&fit)
                    || survey.blocks.overlaps(&fit)
                    || (!mass && self.occupied.overlaps(&fit))
                {
                    continue;
                }
                let Some(local) = self.carry.local_footprint(basis, &fit) else {
                    continue;
                };
                b.footprint = local;
                if mass {
                    self.transforms.push((original, fit));
                }
            }
            self.place(i, b, &fit, fit != original);
        }
        let done = self.next == self.masses.len() + self.houses.len();
        if done {
            self.drop_broken_rows();
        }
        done
    }

    /// Gives each school a lot clear of the mapped streets and buildings, the nearest within
    /// [`SCHOOL_REACH_M`] of where its district laid it, turned to that spot's street, before
    /// any house is placed. Laid out blind, most stood across a mapped street and were left out.
    /// One with no lot stays where it was laid, for the seating to judge.
    fn settle_schools(&mut self, survey: &crate::survey::Survey, basis: &FrameBasis) {
        for k in 0..self.houses.len() {
            let b = self.houses[k];
            if !schools::is_school(b.form) {
                continue;
            }
            let Some(laid) = self.carry.building(basis, &b).map(|v| v.footprint) else {
                continue;
            };
            let Some((lot, margin)) = self.school_lot(survey, basis, laid) else {
                self.occupy(&laid, false);
                continue;
            };
            let Some(footprint) = self.carry.local_footprint(basis, &lot) else {
                continue;
            };
            let moved = Building { footprint, ..b };
            let at = |g: &Ground| {
                DVec2::from(g.rect.centre).distance(DVec2::from(b.footprint.centre)) < 0.01
            };
            if let Some(yard) = self.layout.grounds.iter_mut().find(|g| at(g)) {
                *yard = schools::yard(&moved, margin);
            }
            self.houses[k] = moved;
            let kept = widened(&lot, margin);
            self.occupy(&kept, true);
            for half in guard(&kept) {
                self.built.insert(half);
            }
        }
    }

    /// The nearest lot to `laid` with room for a school, and how wide (m) its yard is there.
    fn school_lot(
        &self,
        survey: &crate::survey::Survey,
        basis: &FrameBasis,
        laid: OrientedRect,
    ) -> Option<(OrientedRect, f64)> {
        // Square by square: one look at a whole yard reads every sliver of paving round it.
        let clear = |r: &OrientedRect| {
            !survey.ground.overlaps(r)
                && !survey.lanes.overlaps(r)
                && !survey.blocks.overlaps(r)
                && !self.occupied.overlaps(r)
        };
        let free = |r: &OrientedRect| self.within_site(basis, r) && squares(r).all(|r| clear(&r));
        SCHOOL_SHRINK.into_iter().find_map(|k| {
            let half = [laid.half[0] * k, laid.half[1]];
            school_spots(laid.centre.into()).find_map(|p| {
                let street = survey.streets.along(p, SCHOOL_STREET_M);
                [street, Some(laid.yaw)]
                    .into_iter()
                    .flatten()
                    .find_map(|yaw| {
                        let lot = OrientedRect {
                            centre: p.to_array(),
                            half,
                            yaw,
                        };
                        let [least, most] = [schools::LEAST_YARD_M, schools::YARD_M];
                        if !free(&widened(&lot, least)) {
                            return None;
                        }
                        let margin = if free(&widened(&lot, most)) {
                            most
                        } else {
                            least
                        };
                        Some((lot, margin))
                    })
            })
        })
    }

    /// The pieces distant block `b`, laid at `original`, is tried again in: cut along the street
    /// that runs furthest through it, or else in quarters ([`block_pieces`]).
    fn pieces(
        &self,
        survey: &crate::survey::Survey,
        basis: &FrameBasis,
        b: &Building,
        original: &OrientedRect,
    ) -> Vec<Building> {
        let reach = original.half[0].hypot(original.half[1]);
        let street = survey
            .streets
            .nearby(original.centre.into(), reach)
            .filter(|&(_, _, half)| 2.0 * half >= self.parting_m)
            .map(|street| (length_within(original, street), street))
            .filter(|&(length, _)| length > 0.0)
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, street)) = street else {
            return block_pieces(b);
        };
        let cut = cut_along(original, street);
        // A street that only brushes a corner cuts nothing off.
        if cut.iter().any(|r| spread(r) > 0.95 * spread(original)) {
            return block_pieces(b);
        }
        cut.iter()
            .filter_map(|piece| {
                Some(Building {
                    footprint: self.carry.local_footprint(basis, piece)?,
                    ..*b
                })
            })
            .collect()
    }

    /// Where house `b`, laid at `original`, stands: moved with its block, or to the nearest
    /// street; `None` where it has no room, or the rows along the streets stand in its place.
    fn house_fit(
        &self,
        survey: &crate::survey::Survey,
        grounds: &[&SurveyGround],
        b: &Building,
        original: OrientedRect,
    ) -> Option<OrientedRect> {
        if self.fronted(b, &original, &survey.streets) {
            return None;
        }
        let reserved = |r: &OrientedRect| grounds.iter().any(|g| g.overlaps(r));
        let inherited = self
            .transforms
            .iter()
            .find(|(old, _)| old.contains(original.centre[0], original.centre[1], 0.02));
        match inherited {
            // A block that only shrank leaves its houses where they were laid, some of them on
            // the street it shrank from.
            Some((old, new)) if !survey.blocks.overlaps(&original) => {
                Some(transformed(original, old, new)).filter(|r| !reserved(r))
            }
            Some(_) => None,
            // A town house stands wall to wall with its row: it goes with its block, or stays
            // where it was laid. Turned to a street by itself it would show its blank sides.
            None if terraced(b.form) && !own_lots(&self.site) => (!reserved(&original)
                && !survey.blocks.overlaps(&original)
                && !self.occupied.overlaps(&original))
            .then_some(original),
            None => survey.streets.fit(original, grounds, &survey.blocks),
        }
    }

    /// Places its `i`th building (its blocks, then its houses) at `fit`, `moved` there from
    /// where it was laid.
    fn place(&mut self, i: usize, b: Building, fit: &OrientedRect, moved: bool) {
        let Some(house) = i.checked_sub(self.masses.len()) else {
            for half in guard(fit) {
                self.built.insert(half);
            }
            self.layout.masses.push(b);
            return;
        };
        self.occupy(fit, moved);
        if self.in_row[house] {
            self.of_rows.push(self.layout.buildings.len());
        }
        self.layout.buildings.push(b);
    }

    /// Keeps the lot of a house at `fit` its own, `moved` there from where it was laid:
    /// neighbouring blocks rotate independently. Slightly inset, so party walls may meet.
    fn occupy(&mut self, fit: &OrientedRect, moved: bool) {
        keep_lot(&mut self.occupied, fit);
        if moved {
            keep_lot(&mut self.moved, fit);
        }
    }

    /// One batch of the rows along the streets; whether there are more.
    fn step_fronts(
        &mut self,
        survey: &crate::survey::Survey,
        basis: &FrameBasis,
        budget: usize,
    ) -> bool {
        let Some(mut fronts) = self.fronts.take() else {
            return false;
        };
        for _ in 0..budget {
            let Some(front) = fronts.next_front() else {
                return true;
            };
            let free = |lot: &&OrientedRect| {
                !survey.ground.overlaps(lot)
                    && !survey.lanes.overlaps(lot)
                    && !survey.blocks.overlaps(lot)
                    && !self.occupied.overlaps(&front.needs(lot))
            };
            let lot = front.lots.iter().find(free).copied();
            let local = lot.and_then(|lot| Some((lot, self.carry.local_footprint(basis, &lot)?)));
            fronts.took(local.is_some());
            if let Some((lot, footprint)) = local {
                self.occupy(&lot, true);
                if front.back && terraced(front.house.form) {
                    self.of_rows.push(self.layout.buildings.len());
                }
                self.layout.buildings.push(Building {
                    footprint,
                    ..front.house
                });
            }
        }
        self.fronts = Some(fronts);
        true
    }

    /// Whether the rows along the streets stand in place of house `b`, laid at `original`: a
    /// town house near a street, or any once the district has the houses it wants.
    fn fronted(&self, b: &Building, original: &OrientedRect, streets: &StreetFrontages) -> bool {
        self.lined
            && (self.layout.buildings.len() >= self.wanted
                || (terraced(b.form)
                    && StreetFronts::replaces(streets, DVec2::from(original.centre))))
    }

    /// Where the distant block laid at `original` stands: turned to its street (`fit`) where
    /// its neighbours leave it room, else as it was laid, else a little smaller. `None`: only
    /// in pieces, if at all.
    fn block_fit(
        &self,
        survey: &crate::survey::Survey,
        basis: &FrameBasis,
        grounds: &[&SurveyGround],
        original: OrientedRect,
        fit: Option<OrientedRect>,
    ) -> Option<OrientedRect> {
        let room = |laid: &OrientedRect, turned: Option<OrientedRect>| {
            turned
                .filter(|r| r == laid || self.within_site(basis, r))
                .or_else(|| {
                    let free =
                        !grounds.iter().any(|g| g.overlaps(laid)) && !survey.blocks.overlaps(laid);
                    free.then_some(*laid)
                })
        };
        room(&original, fit).or_else(|| {
            BLOCK_SHRINK.into_iter().find_map(|k| {
                let laid = OrientedRect {
                    half: original.half.map(|h| h * k),
                    ..original
                };
                room(&laid, survey.streets.fit(laid, grounds, &survey.blocks))
            })
        })
    }

    /// Whether a block turned to `fit` stays on its own district's ground: the districts beside
    /// it are laid out on their own, and their blocks would stand through it.
    fn within_site(&self, basis: &FrameBasis, fit: &OrientedRect) -> bool {
        let SiteOrigin::Fabric(d) = &self.site.origin else {
            return true;
        };
        let reach = d.side_m() * 0.5;
        let square = DVec2::from_angle(f64::from(d.turn));
        self.carry.local_footprint(basis, fit).is_some_and(|r| {
            r.corners()
                .iter()
                .all(|&c| square.rotate(DVec2::from(c)).abs().max_element() <= reach)
        })
    }

    /// Drops each house whose row the streets have broken up round it.
    fn drop_broken_rows(&mut self) {
        let mut lone = std::mem::take(&mut self.of_rows);
        if lone.is_empty() {
            return;
        }
        let joined = joined(&self.layout.buildings);
        lone.retain(|&k| !joined[k]);
        let (mut k, mut lone) = (0, lone.into_iter().peekable());
        self.layout.buildings.retain(|_| {
            k += 1;
            lone.next_if_eq(&(k - 1)).is_none()
        });
    }
}

/// How far (m) a school may move from where its district laid it, in steps of how much, the
/// street it turns to, and the shares of its length it is tried at.
const SCHOOL_REACH_M: f64 = 160.0;
const SCHOOL_STEP_M: f64 = 16.0;
const SCHOOL_STREET_M: f64 = 60.0;
const SCHOOL_SHRINK: [f64; 2] = [1.0, 0.7];
const SCHOOL_SQUARE_M: f64 = 20.0;

/// `centre` and the spots round it a school is tried at, the nearest first.
fn school_spots(centre: DVec2) -> impl Iterator<Item = DVec2> {
    let n = (SCHOOL_REACH_M / SCHOOL_STEP_M) as i32;
    let mut spots: Vec<_> = (-n..=n)
        .flat_map(|i| (-n..=n).map(move |j| (i * i + j * j, i, j)))
        .filter(|&(d, ..)| d <= n * n)
        .collect();
    spots.sort_unstable();
    spots
        .into_iter()
        .map(move |(_, i, j)| centre + DVec2::new(i.into(), j.into()) * SCHOOL_STEP_M)
}

/// `r` with a margin of `by` m all round.
fn widened(r: &OrientedRect, by: f64) -> OrientedRect {
    OrientedRect {
        half: r.half.map(|h| h + by),
        ..*r
    }
}

/// `r` cut into pieces of at most [`SCHOOL_SQUARE_M`] on a side.
fn squares(r: &OrientedRect) -> impl Iterator<Item = OrientedRect> {
    let r = *r;
    let [nu, nv] = r.half.map(|h| (2.0 * h / SCHOOL_SQUARE_M).ceil() as u32);
    let half = [r.half[0] / f64::from(nu), r.half[1] / f64::from(nv)];
    let (s, c) = r.yaw.sin_cos();
    (0..nu * nv).map(move |k| {
        let at = |n: u32, half: f64, whole: f64| f64::from(2 * n + 1) * half - whole;
        let (u, v) = (
            at(k % nu, half[0], r.half[0]),
            at(k / nu, half[1], r.half[1]),
        );
        OrientedRect {
            centre: [r.centre[0] + u * c + v * s, r.centre[1] - u * s + v * c],
            half,
            yaw: r.yaw,
        }
    })
}

/// The size a distant block is tried at before it is cut in pieces, which cost more to draw.
const BLOCK_SHRINK: [f64; 1] = [0.92];

/// The two triangles of the lot at `fit`, slightly inset, so that walls may meet.
fn guard(fit: &OrientedRect) -> [[DVec2; 3]; 2] {
    let inset = OrientedRect {
        half: fit.half.map(|h| (h - 0.05).max(0.01)),
        ..*fit
    };
    let [a, b, c, d] = inset.corners().map(DVec2::from);
    [[a, b, c], [a, c, d]]
}

/// Whether `form` stands wall to wall along its street: a town house, or a rowhouse of the
/// neighbourhoods of [`brownstone_share`](timefly_core::settlement::architecture::brownstone_share).
/// The rows along the mapped streets were once dealt town houses alone, which left hardly a
/// rowhouse in Fells Point (Baltimore 1900 renders, 2026-12-24).
fn terraced(form: FormId) -> bool {
    europe::town_house(form) || Design::from_form(form).is_some_and(Design::is_rowhouse)
}

/// Whether each building of `site` takes its own place along the mapped streets, whatever its
/// form: a small present-day town's shops, which turn to the streets as its houses do.
fn own_lots(site: &Site) -> bool {
    site.style == Style::Metro && !matches!(site.origin, SiteOrigin::Fabric(_))
}

/// Whether `b` stands where its district laid it, whatever streets are mapped there.
fn stays_put(b: &Building) -> bool {
    crate::tiles::city_landmark(b) || matches!(b.form, FORM_MOUND | FORM_PALISADE | FORM_SPHERE)
}

/// Marks the lot `fit` in `ground`, slightly inset, so party walls may meet.
fn keep_lot(ground: &mut SurveyGround, fit: &OrientedRect) {
    for half in guard(fit) {
        ground.insert(half);
    }
}

/// How far (m) past a town house's side wall its neighbour in the row is looked for.
const NEIGHBOUR_M: f64 = 1.;

/// Which of `houses` are town houses with another wall to wall at one side at least.
fn joined(houses: &[Building]) -> Vec<bool> {
    let cell = |p: [f64; 2]| (p[0].div_euclid(CELL) as i32, p[1].div_euclid(CELL) as i32);
    let mut cells: CellMap<(i32, i32), Vec<usize>> = CellMap::default();
    let in_row = |b: &Building| terraced(b.form);
    for (k, b) in houses.iter().enumerate().filter(|(_, b)| in_row(b)) {
        cells.entry(cell(b.footprint.centre)).or_default().push(k);
    }
    let stands = |k: usize, [x, z]: [f64; 2]| {
        let (i, j) = cell([x, z]);
        (i - 1..=i + 1)
            .flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)))
            .filter_map(|c| cells.get(&c))
            .flatten()
            .any(|&n| n != k && houses[n].footprint.contains(x, z, 0.))
    };
    let beside = |(k, b): (usize, &Building)| {
        let f = &b.footprint;
        let (s, c) = f.yaw.sin_cos();
        let out = f.half[0] + NEIGHBOUR_M;
        in_row(b)
            && [-out, out]
                .into_iter()
                .any(|u| stands(k, [f.centre[0] + u * c, f.centre[1] - u * s]))
    };
    houses.iter().enumerate().map(beside).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A site at the equator with its frame centred on it, and the street fit of `layout`.
    fn street_fit(layout: Layout) -> (StreetFit, FrameBasis) {
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::region::frame::RegionFrame;
        use timefly_core::settlement::{KitId, Setting, Tier};
        let site = Site {
            origin: SiteOrigin::Documented(0),
            tier: Tier::Town,
            kit: KitId(0),
            centre: geo_to_render(latlon_to_geo(0., 0.)),
            seed: 5,
            buildings: 4,
            city: false,
            farming: false,
            platform_top_m: None,
            setting: Setting::OPEN,
            style: Style::Grid,
            room_m: None,
        };
        let basis = RegionFrame {
            center: site.centre,
        }
        .basis();
        let carry = SiteCarry::new(&basis, &site).unwrap();
        let streets = StreetFrontages::default();
        let year = YearCe::PRESENT;
        let fit = StreetFit::new(site, layout, carry, &streets, &basis, year);
        (fit, basis)
    }

    fn building(centre: [f64; 2], half: [f64; 2], form: u16) -> Building {
        Building {
            footprint: OrientedRect {
                centre,
                half,
                yaw: 0.,
            },
            height_m: 6.,
            form: timefly_core::settlement::FormId(form),
            material: timefly_core::settlement::MaterialId(0),
        }
    }

    /// A block beside a street turns and sets back to its curb, and a house inside it moves
    /// with it; a mound stays where it was laid; a house far from any street keeps its place.
    /// A block that lands on surveyed ground is left out.
    #[test]
    fn a_street_fit_moves_blocks_to_their_curbs_and_their_houses_with_them() {
        let block = building([0., 0.], [20., 10.], 1);
        let inner = building([0., 0.], [3., 3.], 1);
        let mound = building([0., 40.], [4., 4.], FORM_MOUND.0);
        let far = building([600., 600.], [5., 3.], 1);
        let layout = Layout {
            masses: vec![block],
            buildings: vec![inner, mound, far],
            ..Layout::default()
        };
        let (mut fit, basis) = street_fit(layout.clone());
        let carry = fit.carry;
        let region = |b: &Building| carry.building(&basis, b).unwrap().footprint;
        let (block_at, far_at) = (region(&block), region(&far));
        // A street along the block's long side, a little way off it, at a slant.
        let along = DVec2::new(block_at.yaw.cos(), -block_at.yaw.sin());
        let across = along.perp();
        let centre = DVec2::from(block_at.centre);
        let turned = (along + across * 0.1).normalize();
        let mid = centre + across * 16.;
        let mut survey = crate::survey::Survey::default();
        std::sync::Arc::make_mut(&mut survey.streets).insert(
            1,
            mid - turned * 200.,
            mid + turned * 200.,
            3.,
        );
        assert!(!fit.step(&survey, &basis, 2));
        assert!(fit.step(&survey, &basis, 2));
        let [moved_block] = fit.layout.masses[..] else {
            panic!("{:?}", fit.layout.masses)
        };
        assert_ne!(moved_block, block);
        assert_eq!(fit.layout.buildings.len(), 3);
        assert!(fit.layout.buildings.contains(&mound));
        let kept = fit
            .layout
            .buildings
            .iter()
            .find(|b| region(b).half == far_at.half);
        assert_eq!(kept.map(region).map(|f| f.centre), Some(far_at.centre));
        let moved_inner = fit
            .layout
            .buildings
            .iter()
            .find(|b| b.footprint.half == [3., 3.]);
        assert_ne!(moved_inner, Some(&inner));
        // The block on surveyed ground where it would move to: left out, its house fitted
        // alone; its pieces would move onto that ground too, so none stands.
        let fitted = region(&moved_block);
        let [a, b, c, d] = fitted.corners().map(DVec2::from);
        let ground = std::sync::Arc::make_mut(&mut survey.ground);
        ground.insert([a, b, c]);
        ground.insert([a, c, d]);
        let (mut fit, _) = street_fit(layout);
        while !fit.step(&survey, &basis, 8) {}
        assert!(fit.layout.masses.is_empty());
    }

    /// A terrace whose block has no place of its own keeps its row beside a slanted street,
    /// party wall to party wall: no house turns by itself. Where a mapped road takes the second
    /// of three houses, the two left on their own go with it.
    #[test]
    fn a_terrace_stands_in_its_row_or_not_at_all() {
        use timefly_core::settlement::architecture::Design;
        let form = Design::TerraceHouse.form().0;
        let row = |from: f64, n: usize| -> Vec<Building> {
            (0..n)
                .map(|k| building([from + 6. * k as f64, 0.], [3., 5.], form))
                .collect()
        };
        let (long, short) = (row(0., 4), row(60., 3));
        let layout = Layout {
            buildings: [long.clone(), short.clone()].concat(),
            ..Layout::default()
        };
        assert!(joined(&layout.buildings).iter().all(|&j| j));
        assert_eq!(joined(&row(0., 1)), [false]);
        let (mut fit, basis) = street_fit(layout);
        let carry = fit.carry;
        let region = |b: &Building| carry.building(&basis, b).unwrap().footprint;
        let mut survey = crate::survey::Survey::default();
        let at = region(&long[0]);
        let along = DVec2::new(at.yaw.cos(), -at.yaw.sin());
        let slant = (along + along.perp() * 0.1).normalize();
        let mid = DVec2::from(at.centre) + along.perp() * 14.;
        std::sync::Arc::make_mut(&mut survey.streets).insert(
            1,
            mid - slant * 200.,
            mid + slant * 200.,
            3.,
        );
        let [a, b, c, d] = region(&short[1]).corners().map(DVec2::from);
        let inset = |p: DVec2| p.lerp((a + c) / 2., 0.1);
        let ground = std::sync::Arc::make_mut(&mut survey.ground);
        ground.insert([inset(a), inset(b), inset(c)]);
        ground.insert([inset(a), inset(c), inset(d)]);
        while !fit.step(&survey, &basis, 2) {}
        assert_eq!(fit.layout.buildings, long);
    }

    /// Neighbouring blocks between two streets that run at different angles don't turn through
    /// each other: where one has no room to turn it keeps its bearing, or stands a little
    /// smaller (Nairobi 1991 renders, 2026-12-23).
    #[test]
    fn neighbouring_blocks_turn_without_standing_through_each_other() {
        use timefly_core::settlement::city::playgrounds::overlaps;
        let laid: Vec<_> = (0..8)
            .map(|k| {
                building(
                    [f64::from(k % 4) * 48., f64::from(k / 4) * 98.],
                    [20., 45.],
                    1,
                )
            })
            .collect();
        let (mut fit, basis) = street_fit(Layout {
            masses: laid.clone(),
            ..Layout::default()
        });
        let carry = fit.carry;
        let region = |b: &Building| carry.building(&basis, b).unwrap().footprint;
        let mut survey = crate::survey::Survey::default();
        let streets = std::sync::Arc::make_mut(&mut survey.streets);
        for (k, b) in laid.iter().enumerate() {
            let at = DVec2::from(region(b).centre);
            let along = DVec2::from_angle(if k % 2 == 0 { 1.3 } else { 1.9 });
            let mid = at + along.perp() * 24.;
            streets.insert(k as u64, mid - along * 40., mid + along * 40., 3.);
        }
        while !fit.step(&survey, &basis, 4) {}
        let stood: Vec<_> = fit.layout.masses.iter().map(region).collect();
        assert!(stood.len() >= laid.len(), "{}", stood.len());
        let turned = |r: &OrientedRect| (r.yaw - region(&laid[0]).yaw).abs() > 0.1;
        assert!(stood.iter().any(turned));
        for (i, a) in stood.iter().enumerate() {
            for b in &stood[i + 1..] {
                assert!(!overlaps(a, b, -0.2), "{a:?} through {b:?}");
            }
        }
    }

    /// Where a mapped street clips a block, the block shrinks clear of it, and the houses on
    /// that street go: the others stay where they were laid.
    #[test]
    fn a_shrunk_blocks_houses_keep_off_the_street() {
        let block = building([0., 0.], [40., 20.], 1);
        let houses: Vec<_> = [-36., 0., 36.]
            .map(|x| building([x, 0.], [3., 5.], 1))
            .into();
        let (mut fit, basis) = street_fit(Layout {
            masses: vec![block],
            buildings: houses.clone(),
            ..Layout::default()
        });
        let carry = fit.carry;
        let edge = carry
            .building(&basis, &building([39., 0.], [2., 60.], 1))
            .unwrap();
        let [a, b, c, d] = edge.footprint.corners().map(DVec2::from);
        let mut survey = crate::survey::Survey::default();
        let ground = std::sync::Arc::make_mut(&mut survey.ground);
        ground.insert([a, b, c]);
        ground.insert([a, c, d]);
        while !fit.step(&survey, &basis, 4) {}
        assert_eq!(fit.layout.masses.len(), 1);
        assert!(fit.layout.masses[0].footprint.half[0] < 40.);
        assert_eq!(fit.layout.buildings.len(), 2);
        for (b, laid) in fit.layout.buildings.iter().zip(&houses) {
            let [p, q] = [b, laid].map(|b| DVec2::from(b.footprint.centre));
            assert!(p.distance(q) < 0.01, "{p} {q}");
        }
    }

    /// A block a mapped lane cuts across, too big to stand whole by its street, stands as
    /// pieces on either side of the lane, each smaller than the block and clear of the lane.
    #[test]
    fn a_block_cut_by_a_lane_stands_in_pieces_either_side() {
        let block = building([0., 0.], [20., 10.], 1);
        let layout = Layout {
            masses: vec![block],
            ..Layout::default()
        };
        let (mut fit, basis) = street_fit(layout);
        let carry = fit.carry;
        let region = |b: &Building| carry.building(&basis, b).unwrap().footprint;
        let block_at = region(&block);
        let along = DVec2::new(block_at.yaw.cos(), -block_at.yaw.sin());
        let across = along.perp();
        let centre = DVec2::from(block_at.centre);
        let mut survey = crate::survey::Survey::default();
        // The street along its long side, at its curb already.
        let kerb = centre + across * 14.;
        std::sync::Arc::make_mut(&mut survey.streets).insert(
            1,
            kerb - along * 200.,
            kerb + along * 200.,
            3.,
        );
        // A lane 4 m wide across its middle.
        let ground = std::sync::Arc::make_mut(&mut survey.ground);
        let [p, q] = [centre - across * 60., centre + across * 60.];
        let side = along * 2.;
        ground.insert([p - side, q - side, q + side]);
        ground.insert([p - side, q + side, p + side]);
        while !fit.step(&survey, &basis, 8) {}
        let masses = &fit.layout.masses;
        assert!(!masses.contains(&block));
        let sides: Vec<f64> = masses
            .iter()
            .map(|m| (DVec2::from(region(m).centre) - centre).dot(along))
            .collect();
        assert!(
            sides.iter().any(|s| *s < -5.) && sides.iter().any(|s| *s > 5.),
            "{sides:?}"
        );
        for m in masses {
            let r = region(m);
            assert!(!survey.ground.overlaps(&r), "{r:?}");
            assert!(r.half[0] < block.footprint.half[0]);
        }
    }
    fn lot(p: DVec2) -> OrientedRect {
        OrientedRect {
            centre: p.to_array(),
            half: [5., 3.],
            yaw: 0.,
        }
    }
    fn street(
        streets: &mut StreetFrontages,
        ground: &mut SurveyGround,
        id: u64,
        a: DVec2,
        b: DVec2,
    ) {
        streets.insert(id, a, b, 3.);
        let side = (b - a).normalize().perp() * 3.;
        ground.insert([a + side, b + side, b - side]);
        ground.insert([a + side, b - side, a - side]);
    }
    #[test]
    fn an_oblique_frontage_turns_the_lot_and_sets_its_entire_face_back() {
        let (mut streets, mut ground) = (StreetFrontages::default(), SurveyGround::default());
        let axis = DVec2::new(3., 2.).normalize();
        street(&mut streets, &mut ground, 1, -axis * 100., axis * 100.);
        let lot = streets
            .fit(lot(axis.perp() * 5.), &[&ground], &MappedBlocks::default())
            .unwrap();
        let front = DVec2::new(lot.yaw.cos(), -lot.yaw.sin());
        assert!(front.dot(axis).abs() > 0.999999);
        assert!(
            lot.corners()
                .iter()
                .all(|p| DVec2::from(*p).dot(axis.perp()) >= 3.99)
        );
        assert!(!ground.overlaps(&lot));
    }
    #[test]
    fn lots_between_parallel_streets_keep_the_near_curb_and_their_side() {
        let (mut streets, mut ground) = (StreetFrontages::default(), SurveyGround::default());
        for (n, z) in [(1, 0.), (2, 22.)] {
            street(
                &mut streets,
                &mut ground,
                n,
                DVec2::new(-50., z),
                DVec2::new(50., z),
            );
        }
        let lower = streets
            .fit(
                lot(DVec2::new(-8., 5.2)),
                &[&ground],
                &MappedBlocks::default(),
            )
            .unwrap();
        let upper = streets
            .fit(
                lot(DVec2::new(8., 17.1)),
                &[&ground],
                &MappedBlocks::default(),
            )
            .unwrap();
        assert_eq!(lower.centre[1], 7.);
        assert_eq!(upper.centre[1], 15.);
        assert!(!ground.overlaps(&lower) && !ground.overlaps(&upper));
    }

    #[test]
    fn corner_lots_leave_both_roadways_clear() {
        let (mut streets, mut ground) = (StreetFrontages::default(), SurveyGround::default());
        street(
            &mut streets,
            &mut ground,
            1,
            DVec2::new(-90., 0.),
            DVec2::new(90., 0.),
        );
        street(
            &mut streets,
            &mut ground,
            2,
            DVec2::new(0., -90.),
            DVec2::new(0., 90.),
        );
        assert!(
            streets
                .fit(
                    lot(DVec2::new(4., 3.)),
                    &[&ground],
                    &MappedBlocks::default()
                )
                .is_none()
        );
        let edge = streets
            .fit(
                lot(DVec2::new(13., 5.)),
                &[&ground],
                &MappedBlocks::default(),
            )
            .unwrap();
        assert!(!ground.overlaps(&edge));
    }

    #[test]
    fn a_street_cannot_move_a_generated_house_off_a_mapped_roof_or_onto_one() {
        let (mut streets, mut ground) = (StreetFrontages::default(), SurveyGround::default());
        street(
            &mut streets,
            &mut ground,
            1,
            DVec2::new(-60., 0.),
            DVec2::new(60., 0.),
        );
        let house = lot(DVec2::new(0., 5.));
        for z in [2.5, 9.5] {
            let roof = OrientedRect {
                centre: [0., z],
                half: [0.5, 0.2],
                yaw: 0.,
            };
            let mut blocks = MappedBlocks::default();
            blocks.insert_outline(&roof.corners().map(DVec2::from));
            assert!(streets.fit(house, &[&ground], &blocks).is_none());
        }
    }

    #[test]
    fn an_unmapped_historical_layout_retains_its_coordinates_and_yaw() {
        let lot = OrientedRect {
            yaw: 0.37,
            ..lot(DVec2::new(48., -13.))
        };
        let streets = StreetFrontages::default();
        assert_eq!(
            streets.fit(lot, &[&SurveyGround::default()], &MappedBlocks::default()),
            Some(lot)
        );
    }

    /// Only the side toward the other carriageway, a few metres off and parallel, is a street's
    /// middle.
    #[test]
    fn a_divided_street_knows_its_middle() {
        let mut streets = StreetFrontages::default();
        let line = |streets: &mut StreetFrontages, id, x: f64, slant: f64| {
            streets.insert(id, DVec2::new(x, -50.), DVec2::new(x + slant, 50.), 5.);
        };
        line(&mut streets, 1, 0., 0.);
        let divided = |streets: &StreetFrontages| {
            [-1., 1.].map(|x| streets.divided(DVec2::ZERO, DVec2::Y, 5., DVec2::new(x, 0.)))
        };
        assert_eq!(divided(&streets), [false, false]);
        // A crossing street, one at an angle, and one a lot's depth away.
        streets.insert(2, DVec2::new(-50., 0.), DVec2::new(50., 0.), 5.);
        line(&mut streets, 3, -14., 60.);
        line(&mut streets, 4, 10. + MEDIAN_M + 0.5, 0.);
        // A drive alongside.
        streets.insert(6, DVec2::new(-9., -50.), DVec2::new(-9., 50.), 2.);
        assert_eq!(divided(&streets), [false, false]);
        line(&mut streets, 5, 14., 0.);
        assert_eq!(divided(&streets), [false, true]);
    }

    #[test]
    fn the_block_and_its_lots_turn_together_without_collapsing_the_yards() {
        let old = OrientedRect {
            centre: [3., 8.],
            half: [16., 9.],
            yaw: 0.21,
        };
        let new = OrientedRect {
            centre: [8., 14.],
            yaw: 0.57,
            ..old
        };
        let a = lot(DVec2::new(4., 9.));
        let b = lot(DVec2::new(13., 8.));
        let aa = transformed(a, &old, &new);
        let bb = transformed(b, &old, &new);
        assert!(
            (DVec2::from(aa.centre).distance(DVec2::from(bb.centre))
                - DVec2::from(a.centre).distance(DVec2::from(b.centre)))
            .abs()
                < 1e-9
        );
        assert!((aa.yaw - a.yaw - (new.yaw - old.yaw)).abs() < 1e-9);
    }
    #[test]
    fn mapped_brownstone_keeps_its_extent_and_turns_its_short_side_to_the_street() {
        use timefly_core::{
            geo::{geo_to_render, latlon_to_geo},
            region::frame::RegionFrame,
        };
        let basis = RegionFrame {
            center: geo_to_render(latlon_to_geo(40.667, -73.981)),
        }
        .basis();
        let mut streets = StreetFrontages::default();
        let lot = OrientedRect {
            centre: [0., 0.],
            half: [8., 3.],
            yaw: 0.,
        };
        let style = |roads: &StreetFrontages, h, year| roads.brownstone(lot, h, &basis, year);
        assert!(style(&streets, 12., YearCe(2026.)).is_none());
        streets.insert(1, DVec2::new(-15., -50.), DVec2::new(-15., 50.), 4.);
        let (f, design) = style(&streets, 12., YearCe(2026.)).unwrap();
        assert_eq!(design, Design::Brownstone);
        assert_eq!(f.half, [3., 8.]);
        assert!(f.yaw.sin() < -0.99);
        assert!(f.corners().iter().all(|&[x, z]| lot.contains(x, z, 0.001)));
        assert!(style(&streets, 30., YearCe(2026.)).is_none());
        assert!(style(&streets, 12., YearCe(1800.)).is_none());
    }
}

#[cfg(test)]
mod block_piece_tests {
    use super::*;
    use timefly_core::settlement::{FormId, MaterialId};

    fn block(half: [f64; 2], yaw: f64) -> Building {
        Building {
            footprint: OrientedRect {
                centre: [30., -12.],
                half,
                yaw,
            },
            height_m: 9.,
            form: FormId(3),
            material: MaterialId(1),
        }
    }

    /// A street straight through a block leaves a piece on each side, clear of it, and little
    /// other ground bare; one far aslant halves the block first; one along its edge leaves one.
    #[test]
    fn a_street_cuts_a_block_along_its_own_line() {
        let r = block([40., 20.], 0.7).footprint;
        let street = |turn: f64, off: f64| {
            let (yaw, c) = (r.yaw + turn, DVec2::from(r.centre));
            let way = DVec2::new(yaw.cos(), -yaw.sin());
            let at = c + way.perp() * off;
            (at - way * 90., at + way * 90., 3.)
        };
        let clear = |piece: &OrientedRect, s: (DVec2, DVec2, f64)| {
            let across = (s.1 - s.0).normalize().perp();
            let out = piece.corners().map(|p| (DVec2::from(p) - s.0).dot(across));
            out.iter().all(|&d| d > s.2) || out.iter().all(|&d| d < -s.2)
        };
        for turn in [0., 0.1, -0.1, FRAC_PI_2, FRAC_PI_2 + 0.2, -0.2 - FRAC_PI_2] {
            let s = street(turn, 2.);
            let cut = cut_along(&r, s);
            assert_eq!(cut.len(), 2, "{turn}");
            assert!(cut.iter().all(|p| clear(p, s)), "{turn}: {cut:?}");
            let left: f64 = cut.iter().map(spread).sum();
            assert!(left > 0.6 * spread(&r), "{turn}: {left}");
        }
        let halves = cut_along(&r, street(0.6, 0.));
        assert_eq!(halves.len(), 2);
        assert!((halves.iter().map(spread).sum::<f64>() - spread(&r)).abs() < 1e-6);
        assert_eq!(cut_along(&r, street(0., 18.)).len(), 1);
        assert!(
            length_within(&r, street(0., 0.)) > 80. && length_within(&r, street(0., 24.)) == 0.
        );
    }

    /// A turned block splits into four quarters that tile it exactly; a quarter too narrow to
    /// halve across splits along its length; a house-sized piece not at all. Every piece
    /// keeps the block's turn, height and form.
    #[test]
    fn a_street_block_splits_into_pieces_that_tile_it() {
        let b = block([20., 10.], 0.7);
        let pieces = block_pieces(&b);
        assert_eq!(pieces.len(), 4);
        for p in &pieces {
            assert_eq!(p.footprint.half, [10., 5.]);
            assert_eq!((p.footprint.yaw, p.height_m, p.form), (0.7, 9., FormId(3)));
            for [x, z] in p.footprint.corners() {
                assert!(b.footprint.contains(x, z, 1e-9), "{x}, {z}");
            }
        }
        let local: Vec<[f64; 2]> = pieces
            .iter()
            .map(|p| {
                b.footprint
                    .to_local(p.footprint.centre[0], p.footprint.centre[1])
            })
            .collect();
        for want in [[-10., -5.], [-10., 5.], [10., -5.], [10., 5.]] {
            assert!(
                local
                    .iter()
                    .any(|l| (l[0] - want[0]).hypot(l[1] - want[1]) < 1e-9),
                "{want:?} in {local:?}"
            );
        }
        let halves = block_pieces(&pieces[0]);
        assert_eq!(halves.len(), 2);
        assert!(halves.iter().all(|p| p.footprint.half == [5., 5.]));
        assert!(block_pieces(&halves[0]).is_empty());
    }
}
