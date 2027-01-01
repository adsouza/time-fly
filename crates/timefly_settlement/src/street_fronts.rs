//! Rows of houses along the mapped streets of a city.
//!
//! A district is laid on a plan of its own, and its blocks are then moved to the mapped streets
//! ([`crate::frontages::StreetFit`]). That fits a few surveyed streets, or outlying ones a
//! block's width apart. Where today's whole street plan stands at an old stop
//! ([`timefly_core::settlement::city::replanned`]) the two plans' blocks never match, and the
//! houses that survived stood about in fragments (Mexico City 1900 renders, 2026-12-23). So the
//! district's own houses are first dealt out along the streets, wall to wall on both sides,
//! each beside those it was laid with. The rest stand behind them, in rows along the same
//! streets that look at one another over a court or share a yard (London 1820 renders,
//! 2026-12-24: the middles of its blocks lay bare).

use bevy_math::{DVec2, IVec2};
use timefly_core::cell_map::CellMap;
use timefly_core::deep_time::YearCe;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::frame::FrameBasis;
use timefly_core::settlement::city::fabric::{self, District};
use timefly_core::settlement::city::replanned::todays_streets;
use timefly_core::settlement::city::street_detail;
use timefly_core::settlement::layout::OrientedRect;
use timefly_core::settlement::sites::seed_unit_at;
use timefly_core::settlement::{Building, Site, SiteCarry, SiteOrigin};

use crate::survey_types::StreetFrontages;

/// How far (m) a house stands back from a street without a pavement.
const DOORSTEP_M: f64 = 0.8;
/// How far (m) along a street the next try is, where a house didn't fit.
const TRY_M: f64 = 2.0;
/// The length (m) of the runs of a street's side that stand or lie open together.
const RUN_M: f64 = 45.0;
/// How far (m) from its place along a street a house may have been laid, before the run goes on
/// with houses laid nearer by.
const NEIGHBOURHOOD_M: f64 = 60.0;
/// The side (m) of the squares its houses are looked up in.
const LAID_CELL_M: f64 = 32.0;
/// How much of a street's side holds houses where every run stands: the rest is crossings and
/// corners.
const FRONTED_SHARE: f64 = 0.75;
/// The least share of the runs that stand, however thin the district.
const MIN_STANDING: f64 = 0.4;
/// How near (m) a mapped street a town house laid on the district's own plan is left out: the
/// rows along the street stand there.
const BEHIND_ROWS_M: f64 = 45.0;
/// The width (m) of the yards between two rows that back on to each other.
const YARD_M: f64 = 8.0;
/// The width (m) of the court between two rows that look at each other.
const COURT_M: f64 = 6.0;
/// The most rows one behind another on a side of a street.
const DEEPEST_ROW: usize = 5;
/// The shortest stretch (m) of a street a row stands behind.
const BACK_ROW_M: f64 = 25.0;
/// How much of the line of the back rows has room for houses: the rest is other rows.
const BACK_SHARE: f64 = 0.4;
/// The clear ground (m) kept before and behind a house in a back row.
const LIGHT_M: f64 = 3.0;
/// The part of a house's depth it keeps where its whole depth has no room.
const SHALLOW: f64 = 0.6;
/// The random stream of the runs that stand.
const STREAM_RUN: u32 = 61;

/// A side of a street still to be lined: its near kerb's line, running from `from` along the
/// unit `axis`, and the unit normal toward its houses.
#[derive(Clone, Copy, Debug)]
struct Side {
    from: DVec2,
    axis: DVec2,
    out: DVec2,
    length: f64,
    /// Whether its houses turn their backs on the street, to a court behind.
    inward: bool,
    /// Whether it carries on from the side before it, round a bend of one street.
    follows: bool,
}

/// The kerb of a side of a mapped street, from `a` to `b`, and the unit normal toward its houses.
#[derive(Clone, Copy, Debug)]
struct Kerb {
    a: DVec2,
    b: DVec2,
    out: DVec2,
}

/// A district's ground in the region's frame: its middle, and the turn from the frame to its
/// own axes.
#[derive(Clone, Copy)]
struct Ground {
    district: District,
    centre: DVec2,
    turn: DVec2,
}

impl Ground {
    /// The region-local `p` along the district's axes, from its middle.
    fn plan(&self, p: DVec2) -> DVec2 {
        self.turn.rotate(p - self.centre)
    }

    /// Whether region-local `p` is on ground the district builds.
    fn built(&self, p: DVec2) -> bool {
        let q = self.plan(p);
        self.district.built_at(q.x, q.y)
    }

    /// Whether `lot` lies inside the district, its middle on built ground. The next district's
    /// rows end at the same line.
    fn holds(&self, lot: &OrientedRect) -> bool {
        let half = self.district.side_m() * 0.5;
        self.built(lot.centre.into())
            && lot
                .corners()
                .iter()
                .all(|&c| self.plan(c.into()).abs().max_element() <= half)
    }

    /// The sides of the streets along `kerbs`, `back` m behind them.
    fn sides(&self, kerbs: &[Kerb], back: f64, inward: bool) -> Vec<Side> {
        let mut before = None;
        kerbs
            .iter()
            .filter_map(|k| {
                let set_back = k.out * back;
                let follows = before == Some(k.a);
                let clipped = self.clip(k.a + set_back, k.b + set_back);
                before = clipped.map(|_| k.b);
                let (from, to) = clipped?;
                Some(Side {
                    from,
                    axis: (k.b - k.a).normalize(),
                    out: k.out,
                    length: from.distance(to),
                    inward,
                    follows,
                })
            })
            .collect()
    }

    /// The length (m) of `sides` on ground the district builds.
    fn front_m(&self, sides: &[Side]) -> f64 {
        sides
            .iter()
            .filter(|s| self.built(s.from + s.axis * (s.length * 0.5)))
            .map(|s| s.length)
            .sum()
    }

    /// The part of the line from `a` to `b` inside the district.
    fn clip(&self, a: DVec2, b: DVec2) -> Option<(DVec2, DVec2)> {
        let half = DVec2::splat(self.district.side_m() * 0.5);
        let (from, to) = crate::roads::clip(self.plan(a), self.plan(b), -half, half)?;
        let back = |q: DVec2| self.centre + DVec2::new(self.turn.x, -self.turn.y).rotate(q);
        Some((back(from), back(to)))
    }
}

/// Where a district laid its houses, in the region's frame.
#[derive(Clone)]
struct Laid {
    at: Vec<DVec2>,
    /// The houses in each square of [`LAID_CELL_M`], and the first and last square.
    cells: CellMap<(i32, i32), Vec<usize>>,
    bounds: (IVec2, IVec2),
}

impl Laid {
    fn new(at: Vec<DVec2>) -> Self {
        let mut cells: CellMap<(i32, i32), Vec<usize>> = CellMap::default();
        let mut bounds = (IVec2::MAX, IVec2::MIN);
        for (k, &p) in at.iter().enumerate() {
            let cell = Self::cell(p);
            cells.entry((cell.x, cell.y)).or_default().push(k);
            bounds = (bounds.0.min(cell), bounds.1.max(cell));
        }
        Self { at, cells, bounds }
    }

    fn cell(p: DVec2) -> IVec2 {
        (p / LAID_CELL_M).floor().as_ivec2()
    }

    /// The house laid nearest to `p`, the first of them where several are.
    fn nearest(&self, p: DVec2) -> Option<usize> {
        let middle = Self::cell(p);
        let (lo, hi) = self.bounds;
        let last = (middle - lo).max(hi - middle).max_element();
        let mut best: Option<(f64, usize)> = None;
        for ring in 0..=last {
            // Every house further out is at least this far.
            let clear = f64::from(ring - 1).max(0.0) * LAID_CELL_M;
            if best.is_some_and(|(d, _)| d < clear * clear) {
                break;
            }
            for x in -ring..=ring {
                let step = if x.abs() == ring { 1 } else { 2 * ring.max(1) };
                for y in (-ring..=ring).step_by(step as usize) {
                    let cell = (middle.x + x, middle.y + y);
                    for &k in self.cells.get(&cell).into_iter().flatten() {
                        let d = self.at[k].distance_squared(p);
                        if best.is_none_or(|b| (d, k) < b) {
                            best = Some((d, k));
                        }
                    }
                }
            }
        }
        best.map(|(_, k)| k)
    }
}

/// The rows of one district being laid.
#[derive(Clone)]
pub struct StreetFronts {
    ground: Ground,
    seed: u32,
    /// The district's houses, in the order it laid them, and where.
    houses: Vec<Building>,
    laid: Laid,
    kerbs: Vec<Kerb>,
    /// How many rows stand between the one being laid and its street.
    row: usize,
    placed: usize,
    sides: Vec<Side>,
    side: usize,
    along: f64,
    next_house: Option<usize>,
    standing: f64,
}

/// A place for one of the district's houses: the house, and its lot in the region's frame at
/// its whole depth and at less.
pub struct Front {
    pub house: Building,
    pub lots: [OrientedRect; 2],
    /// Whether it stands behind another row.
    pub back: bool,
}

impl Front {
    /// The ground `lot` needs free of other houses: a back row keeps light before and behind.
    pub fn needs(&self, lot: &OrientedRect) -> OrientedRect {
        let light = if self.back { LIGHT_M } else { 0.0 };
        OrientedRect {
            half: [lot.half[0], lot.half[1] + light],
            ..*lot
        }
    }
}

/// Whether `site`'s district lines the mapped streets in calendar `year`.
pub fn lines_streets(site: &Site, year: YearCe) -> bool {
    let (lat, lon) = geo_to_latlon(render_to_geo(site.centre));
    matches!(site.origin, SiteOrigin::Fabric(_)) && todays_streets(lat, lon, 0.0, year)
}

impl StreetFronts {
    /// The rows of `site`'s district along `streets`, of its own `houses`; `None` where it lines
    /// no streets or none reach it.
    pub fn new(
        site: &Site,
        houses: Vec<Building>,
        carry: &SiteCarry,
        streets: &StreetFrontages,
        basis: &FrameBasis,
        year: YearCe,
    ) -> Option<Self> {
        let SiteOrigin::Fabric(district) = site.origin else {
            return None;
        };
        if !lines_streets(site, year) || houses.is_empty() {
            return None;
        }
        let (houses, at): (Vec<_>, Vec<_>) = houses
            .into_iter()
            .filter_map(|b| Some((b, DVec2::from(carry.point(basis, b.footprint.centre)?))))
            .unzip();
        let centre = DVec2::from(carry.point(basis, [0.0; 2])?);
        let kerbed = fabric::kerbed(fabric::surfaces(site.style, year).0, true)
            && street_detail::sidewalks_in(year);
        let mut lines: Vec<_> = streets
            .nearby(centre, district.side_m() * 0.75)
            .filter(|&(a, b, _)| a.distance_squared(b) > 1.0)
            // No house looks onto a service lane or a slip road.
            .filter(|&(_, _, half)| !crate::roads::for_cars(2.0 * half))
            .collect();
        // The main streets' corners are theirs. Stable, so a street's bends keep their order.
        lines.sort_by(|a, b| b.2.total_cmp(&a.2));
        let ground = Ground {
            district,
            centre,
            turn: DVec2::from_angle(carry.turn + f64::from(district.turn)),
        };
        let kerbs: Vec<_> = [1.0, -1.0]
            .into_iter()
            .flat_map(|sign| lines.iter().map(move |&line| (sign, line)))
            .map(|(sign, (a, b, half))| {
                let out = (b - a).normalize().perp() * sign;
                let pavement = street_detail::sidewalk_m(2.0 * half, false)
                    .filter(|_| kerbed)
                    .unwrap_or(0.0);
                let kerb = out * (half + pavement.max(DOORSTEP_M));
                Kerb {
                    a: a + kerb,
                    b: b + kerb,
                    out,
                }
            })
            .collect();
        let sides = ground.sides(&kerbs, 0.0, false);
        let front_m = ground.front_m(&sides);
        let mut rows = Self {
            ground,
            seed: site.seed,
            houses,
            laid: Laid::new(at),
            kerbs,
            row: 0,
            placed: 0,
            sides,
            side: 0,
            along: 0.0,
            next_house: None,
            standing: 1.0,
        };
        if front_m == 0.0 || rows.houses.is_empty() {
            return None;
        }
        rows.standing = rows.share(FRONTED_SHARE * front_m).clamp(MIN_STANDING, 1.0);
        Some(rows)
    }

    /// The mean of its houses' measure along `axis` (0: width, 1: depth), m.
    fn mean_m(&self, axis: usize) -> f64 {
        2.0 * self
            .houses
            .iter()
            .map(|b| b.footprint.half[axis])
            .sum::<f64>()
            / self.houses.len() as f64
    }

    /// The part of a row `room_m` long that its houses still to be placed fill.
    fn share(&self, room_m: f64) -> f64 {
        let left = self.houses.len().saturating_sub(self.placed);
        left as f64 / (room_m / self.mean_m(0).max(1.0)).max(1.0)
    }

    /// Goes on to the rows behind those just laid; whether there are any.
    fn next_row(&mut self) -> bool {
        self.row += 1;
        if self.row >= DEEPEST_ROW || self.placed >= self.houses.len() {
            return false;
        }
        // Rows stand in pairs over a court, the first of each with its back to a yard.
        let gaps = self.row.div_ceil(2) as f64 * YARD_M + (self.row / 2) as f64 * COURT_M;
        let back = self.row as f64 * self.mean_m(1) + gaps;
        self.sides = self.ground.sides(&self.kerbs, back, self.row % 2 == 1);
        self.sides.retain(|s| s.length > BACK_ROW_M);
        let room = BACK_SHARE * self.ground.front_m(&self.sides);
        self.standing = self.share(room).min(1.0);
        (self.side, self.along, self.next_house) = (0, 0.0, None);
        true
    }

    /// The next place to try along the streets; `None` once every side is done. Say whether the
    /// house took it with [`Self::took`].
    pub fn next_front(&mut self) -> Option<Front> {
        loop {
            let Some(&side) = self.sides.get(self.side) else {
                if self.next_row() {
                    continue;
                }
                return None;
            };
            let run = (self.along / RUN_M).floor();
            let p = side.from + side.axis * self.along;
            if self.along < side.length && !self.ground.built(p) {
                self.along += TRY_M;
                continue;
            }
            let k = match self.next_house {
                Some(k)
                    if k < self.houses.len() && self.laid.at[k].distance(p) < NEIGHBOURHOOD_M =>
                {
                    k
                }
                _ => self.laid.nearest(p)?,
            };
            self.next_house = Some(k);
            let house = self.houses[k];
            let [w, d] = house.footprint.half;
            // It may stand past the end of its stretch by half: round a bend the next one's
            // street, and at a crossing the crossing street, stops it.
            if self.along + w > side.length {
                self.end_side(side);
                continue;
            }
            let key = (self.row as u64) << 48 | (self.side as u64) << 16 | run as u64;
            let middle = p + side.axis * w;
            if seed_unit_at(self.seed, STREAM_RUN, key) >= self.standing {
                self.along = (run + 1.0) * RUN_M;
                continue;
            }
            // Its front (+z) looks at the street, or at a court.
            let look = if side.inward { side.out } else { -side.out };
            let lot = |depth: f64| OrientedRect {
                centre: (middle + side.out * depth).to_array(),
                half: [w, depth],
                yaw: look.x.atan2(look.y),
            };
            let lots = [lot(d), lot(d * SHALLOW)];
            if !self.ground.holds(&lots[0]) {
                self.along += TRY_M;
                continue;
            }
            return Some(Front {
                house,
                lots,
                back: self.row > 0,
            });
        }
    }

    /// Moves on past the last place given: by its house where that `stands` there.
    pub fn took(&mut self, stands: bool) {
        match self.next_house {
            Some(k) if stands => {
                self.along += 2.0 * self.houses[k].footprint.half[0];
                self.next_house = Some(k + 1);
                self.placed += 1;
            }
            _ => self.along += TRY_M,
        }
    }

    fn end_side(&mut self, side: Side) {
        self.side += 1;
        let on = self.sides.get(self.side).is_some_and(|s| s.follows);
        self.along = if on {
            (self.along - side.length).max(0.0)
        } else {
            self.next_house = None;
            0.0
        };
    }

    /// Whether the rows along `streets` stand in place of a town house laid at `p`.
    pub fn replaces(streets: &StreetFrontages, p: DVec2) -> bool {
        streets.beside(p, BEHIND_ROWS_M).any(|(a, b, half)| {
            let d = b - a;
            let along = ((p - a).dot(d) / d.length_squared()).clamp(0.0, 1.0);
            p.distance(a + d * along) < half + BEHIND_ROWS_M
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontages::StreetFit;
    use crate::survey_types::Survey;
    use std::f64::consts::FRAC_PI_2;
    use std::sync::Arc;
    use timefly_core::deep_time::CalendarYear;
    use timefly_core::settlement::architecture::{Design, regional_layout};
    use timefly_core::settlement::{Layout, Style};

    /// Looking a house up by squares finds the one a look at every house does.
    #[test]
    fn the_nearest_house_is_found_by_squares() {
        let place = |k: u64| {
            let along = |n: u64| (seed_unit_at(7, 3, 2 * k + n) - 0.5) * 900.0;
            DVec2::new(along(0), along(1))
        };
        let laid = Laid::new((0..400).map(place).collect());
        for p in (400..900).map(|k| place(k) * 1.5) {
            let all = (0..400).min_by(|&a, &b| {
                let d = |k: usize| laid.at[k].distance_squared(p);
                d(a).total_cmp(&d(b))
            });
            assert_eq!(laid.nearest(p), all, "{p}");
        }
        assert_eq!(Laid::new(Vec::new()).nearest(DVec2::ZERO), None);
    }

    /// Mexico City's districts in `year` and the first of them laid along `streets`, each
    /// `(past its middle, m; direction, radians; half width, m)`: how many houses it wants, and
    /// their lots.
    fn laid(year: i32, streets: &[(DVec2, f64, f64)]) -> (Site, usize, Vec<OrientedRect>, Survey) {
        let (site, houses, fitted, survey) = fitted([19.4335, -99.1330], year, streets);
        let lots = fitted.into_iter().map(|b| b.footprint).collect();
        (site, houses.len(), lots, survey)
    }

    /// The first whole district of the city round `at` in `year`: its houses as it lays them, and
    /// as they stand along `streets` ([`laid`]) in the region's frame.
    fn fitted(
        [lat, lon]: [f64; 2],
        year: i32,
        streets: &[(DVec2, f64, f64)],
    ) -> (Site, Vec<Building>, Vec<Building>, Survey) {
        let (site, houses, layout, survey) = fitted_with([lat, lon], year, streets, None);
        (site, houses, layout.buildings, survey)
    }

    /// [`fitted`] with `school` in the district, its layout's buildings and grounds in the
    /// region's frame.
    fn fitted_with(
        [lat, lon]: [f64; 2],
        year: i32,
        streets: &[(DVec2, f64, f64)],
        school: Option<Design>,
    ) -> (Site, Vec<Building>, Layout, Survey) {
        let source = crate::test_support::flat_source_in(lat, lon, 30., CalendarYear(year));
        let basis = source.grid.spec.frame().basis();
        let tile = crate::tiles::SettlementTileKey { ix: 0, iz: 0 }.rect();
        let full =
            |s: &Site| matches!(s.origin, SiteOrigin::Fabric(d) if d.mask.count_ones() == 25);
        let mut site = source
            .sites_in(tile)
            .into_iter()
            .find(full)
            .expect("a district");
        if let SiteOrigin::Fabric(d) = &mut site.origin {
            d.school = school.map(|design| (design, 1));
        }
        let carry = SiteCarry::new(&basis, &site).unwrap();
        let centre = DVec2::from(carry.point(&basis, [0.0; 2]).unwrap());
        let mut survey = Survey::default();
        for (id, &(past, angle, half)) in (1..).zip(streets) {
            let (middle, axis) = (centre + past, DVec2::from_angle(angle));
            let (a, b) = (middle - axis * 300.0, middle + axis * 300.0);
            Arc::make_mut(&mut survey.streets).insert(id, a, b, half);
            let side = axis.perp() * half;
            let ground = Arc::make_mut(&mut survey.ground);
            ground.insert([a + side, b - side, a - side]);
            ground.insert([a + side, b + side, b - side]);
        }
        let layout = regional_layout(&site, source.grid.spec.snapshot);
        let houses = layout.buildings.clone();
        let year = source.grid.spec.snapshot.date();
        let mut fit = StreetFit::new(site, layout, carry, &survey.streets, &basis, year);
        while !fit.step(&survey, &basis, 24) {}
        let mut stand = fit.layout;
        for b in &mut stand.buildings {
            *b = carry.building(&basis, b).unwrap();
        }
        for g in &mut stand.grounds {
            g.rect.centre = carry.point(&basis, g.rect.centre).unwrap().into();
            g.rect.yaw += carry.turn;
        }
        (site, houses, stand, survey)
    }

    /// Two sets of five streets 8 m wide, `apart` (m), crossing at right angles.
    fn grid(apart: f64) -> Vec<(DVec2, f64, f64)> {
        [0.4, 0.4 + FRAC_PI_2]
            .into_iter()
            .flat_map(|angle| (-2..=2).map(move |k| (angle, f64::from(k) * apart)))
            .map(|(a, off)| (DVec2::from_angle(a).perp() * off, a, 4.0))
            .collect()
    }

    /// A district's school takes a lot between today's streets, however they cross its plan, its
    /// yard off the streets and no house in it.
    #[test]
    fn a_school_finds_a_lot_between_the_mapped_streets() {
        use timefly_core::settlement::city::fabric::schools;
        use timefly_core::settlement::city::playgrounds::overlaps;
        for apart in [70.0, 85.0, 100.0] {
            let school = Some(Design::BoardSchool);
            let (_, _, stand, survey) = fitted_with([51.5, -0.1], 1900, &grid(apart), school);
            let is_school = |b: &&Building| schools::is_school(b.form);
            let built: Vec<_> = stand.buildings.iter().filter(is_school).collect();
            let [b] = built[..] else {
                panic!("{apart}: {} schools", built.len());
            };
            let near = |c: [f64; 2]| DVec2::from(c).distance(b.footprint.centre.into()) < 0.01;
            let yard = stand.grounds.iter().find(|g| near(g.rect.centre));
            let yard = yard.expect("its yard").rect;
            assert!(
                !survey.ground.overlaps(&yard),
                "{apart}: a street in its yard"
            );
            for house in stand.buildings.iter().filter(|b| !is_school(b)) {
                assert!(
                    !overlaps(&yard, &house.footprint, -0.2),
                    "{apart}: a house in its yard"
                );
            }
            assert!(
                stand.buildings.len() > 50,
                "{apart}: {}",
                stand.buildings.len()
            );
        }
    }

    /// Fells Point's rowhouses line its mapped streets as often as the district lays them, and
    /// aren't left out for its town houses.
    #[test]
    fn rowhouses_line_the_mapped_streets_too() {
        let share = |houses: &[Building]| {
            let marble = |b: &&Building| b.form == Design::MarbleRowhouse.form();
            houses.iter().filter(marble).count() as f64 / houses.len() as f64
        };
        let streets = grid(100.0);
        let (_, houses, stand, _) = fitted([39.283, -76.593], 1900, &streets);
        let (laid, lined) = (share(&houses), share(&stand));
        println!(
            "{laid:.2} of {} laid, {lined:.2} of {} stand",
            houses.len(),
            stand.len()
        );
        assert!(
            laid > 0.5 && lined > laid - 0.15,
            "{laid} laid, {lined} stand"
        );
        assert!(stand.len() * 2 > houses.len());
    }

    /// Kyoto's machiya line its mapped streets, which cut through the blocks they were laid in
    /// (render, 2026-12-26: the middle of the city stood without houses).
    #[test]
    fn machiya_line_the_mapped_streets() {
        for year in [1776, 1900] {
            let (site, houses, stand, survey) = fitted([35.005, 135.76], year, &grid(80.0));
            assert_eq!(site.style, Style::Machi);
            let year = YearCe(f64::from(year));
            assert!(StreetFit::eligible(&site, &survey.streets, year));
            println!("{year:?}: {} laid, {} stand", houses.len(), stand.len());
            assert!(stand.len() * 2 > houses.len());
        }
    }

    /// Both sides of a city's mapped streets are rows of houses that face them, on neither the
    /// streets nor one another. No row looks onto a service lane (4 m wide).
    #[test]
    fn a_city_lines_its_mapped_streets_with_rows() {
        let fronted = |year| {
            let streets = [(0.4, 4.5), (1.9, 3.0), (1.15, 2.0)].map(|(a, h)| (DVec2::ZERO, a, h));
            let (site, _, lots, survey) = laid(year, &streets);
            assert!(lines_streets(&site, YearCe(f64::from(year))));
            assert!(!lots.iter().any(|l| survey.ground.overlaps(l)), "{year}");
            let mut metres = [[0.0; 2]; 3];
            for lot in &lots {
                let (p, look) = (
                    DVec2::from(lot.centre),
                    DVec2::new(lot.yaw.sin(), lot.yaw.cos()),
                );
                for (a, b, half) in survey.streets.nearby(p, 25.0) {
                    let axis = (b - a).normalize();
                    let off = (p - a).dot(axis.perp());
                    let gap = off.abs() - half - lot.half[1];
                    if look.dot(axis.perp()) * off.signum() < -0.999 && gap < 5.0 {
                        let street = [4.5, 3.0, 2.0].iter().position(|&h| h == half);
                        metres[street.unwrap()][usize::from(off > 0.0)] += 2.0 * lot.half[0];
                    }
                }
            }
            (lots, metres)
        };
        for year in [1900, 1974, 2026] {
            let (lots, [streets @ .., lane]) = fronted(year);
            println!("{year}: {streets:?} {lane:?}");
            // The district is 500 m across.
            assert!(
                streets.iter().flatten().all(|&m| m > 330.0),
                "{year}: {streets:?}"
            );
            assert!(lane.iter().all(|&m| m < 60.0), "{year}: {lane:?}");
            for (k, a) in lots.iter().enumerate() {
                let inside = |b: &OrientedRect| b.contains(a.centre[0], a.centre[1], -0.1);
                assert!(!lots[k + 1..].iter().any(inside), "{year}: {a:?}");
            }
        }
    }
    /// The middle of a block 130 m across holds rows of houses too, behind those on its streets,
    /// as many as the district wants, none of them in another.
    #[test]
    fn courts_fill_the_middle_of_a_block() {
        let streets = grid(130.0);
        let (_, wanted, lots, survey) = laid(1900, &streets);
        let behind = lots
            .iter()
            .filter(|l| {
                let p = DVec2::from(l.centre);
                !survey.streets.nearby(p, 60.0).any(|(a, b, half)| {
                    let off = (p - a).dot((b - a).normalize().perp()).abs();
                    off < half + 2.0 * l.half[1] + 3.0
                })
            })
            .count();
        println!("{} of {wanted} houses, {behind} behind", lots.len());
        assert!(lots.len() * 10 >= wanted * 8, "{} of {wanted}", lots.len());
        assert!(behind * 5 > lots.len(), "{behind} of {}", lots.len());
        for (k, a) in lots.iter().enumerate() {
            let inside = |b: &OrientedRect| b.contains(a.centre[0], a.centre[1], -0.1);
            assert!(!lots[k + 1..].iter().any(inside), "{a:?}");
        }
    }
}
