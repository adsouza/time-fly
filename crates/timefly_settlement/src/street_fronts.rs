//! Rows of houses along the mapped streets of an old city.
//!
//! A district is laid on a plan of its own, and its blocks are then moved to the mapped streets
//! ([`crate::frontages::StreetFit`]). That fits a few surveyed streets, or outlying ones a
//! block's width apart. Where today's whole street plan stands at an old stop
//! ([`timefly_core::settlement::city::replanned`]) the two plans' blocks never match, and the
//! houses that survived stood about in fragments (Mexico City 1900 renders, 2026-12-23). So the
//! district's own houses are first dealt out along the streets, wall to wall on both sides,
//! each beside those it was laid with; the rest then fill in behind them.

use bevy_math::DVec2;
use timefly_core::deep_time::YearCe;
use timefly_core::region::frame::FrameBasis;
use timefly_core::settlement::city::fabric::{self, District};
use timefly_core::settlement::city::replanned::{CAR_STREETS_FROM_CE, TODAYS_STREETS_FROM_CE};
use timefly_core::settlement::city::street_detail;
use timefly_core::settlement::layout::OrientedRect;
use timefly_core::settlement::sites::seed_unit_at;
use timefly_core::settlement::{Building, Site, SiteCarry, SiteOrigin};

use crate::frontages::StreetFrontages;

/// How far (m) a house stands back from a street without a pavement.
const DOORSTEP_M: f64 = 0.8;
/// How far (m) along a street the next try is, where a house didn't fit.
const TRY_M: f64 = 2.0;
/// The length (m) of the runs of a street's side that stand or lie open together.
const RUN_M: f64 = 45.0;
/// How far (m) from its place along a street a house may have been laid, before the run goes on
/// with houses laid nearer by.
const NEIGHBOURHOOD_M: f64 = 60.0;
/// How much of a street's side holds houses where every run stands: the rest is crossings and
/// corners.
const FRONTED_SHARE: f64 = 0.75;
/// The least share of the runs that stand, however thin the district.
const MIN_STANDING: f64 = 0.4;
/// How near (m) a mapped street a town house laid on the district's own plan is left out: the
/// rows along the street stand there.
const BEHIND_ROWS_M: f64 = 45.0;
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
    /// Whether it carries on from the side before it, round a bend of one street.
    follows: bool,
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

    /// The part of the line from `a` to `b` inside the district.
    fn clip(&self, a: DVec2, b: DVec2) -> Option<(DVec2, DVec2)> {
        let half = DVec2::splat(self.district.side_m() * 0.5);
        let (from, to) = crate::roads::clip(self.plan(a), self.plan(b), -half, half)?;
        let back = |q: DVec2| self.centre + DVec2::new(self.turn.x, -self.turn.y).rotate(q);
        Some((back(from), back(to)))
    }
}

/// The rows of one district being laid.
#[derive(Clone)]
pub struct StreetFronts {
    ground: Ground,
    seed: u32,
    /// The district's houses, in the order it laid them, and the middle of each in the region's
    /// frame.
    houses: Vec<Building>,
    at: Vec<DVec2>,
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
}

/// Whether `site`'s district lines the mapped streets in calendar `year`.
pub fn lines_streets(site: &Site, year: YearCe) -> bool {
    matches!(site.origin, SiteOrigin::Fabric(_))
        && (TODAYS_STREETS_FROM_CE..CAR_STREETS_FROM_CE).contains(&year)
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
            .collect();
        // The main streets' corners are theirs. Stable, so a street's bends keep their order.
        lines.sort_by(|a, b| b.2.total_cmp(&a.2));
        let ground = Ground {
            district,
            centre,
            turn: DVec2::from_angle(carry.turn + f64::from(district.turn)),
        };
        let mut sides = Vec::with_capacity(2 * lines.len());
        for sign in [1.0, -1.0] {
            let mut before = None;
            for &(a, b, half) in &lines {
                let axis = (b - a).normalize();
                let out = axis.perp() * sign;
                let pavement = street_detail::sidewalk_m(2.0 * half, false)
                    .filter(|_| kerbed)
                    .unwrap_or(0.0);
                let kerb = out * (half + pavement.max(DOORSTEP_M));
                let Some((from, to)) = ground.clip(a + kerb, b + kerb) else {
                    before = None;
                    continue;
                };
                sides.push(Side {
                    from,
                    axis,
                    out,
                    length: from.distance(to),
                    follows: before == Some(a),
                });
                before = Some(b);
            }
        }
        let mut rows = Self {
            ground,
            seed: site.seed,
            houses,
            at,
            sides: Vec::new(),
            side: 0,
            along: 0.0,
            next_house: None,
            standing: 1.0,
        };
        let front_m: f64 = sides
            .iter()
            .filter(|s| ground.built(s.from + s.axis * (s.length * 0.5)))
            .map(|s| s.length)
            .sum();
        let house_m = 2.0 * rows.houses.iter().map(|b| b.footprint.half[0]).sum::<f64>()
            / rows.houses.len().max(1) as f64;
        let room = FRONTED_SHARE * front_m / house_m.max(1.0);
        rows.standing = (rows.houses.len() as f64 / room.max(1.0)).clamp(MIN_STANDING, 1.0);
        rows.sides = sides;
        (front_m > 0.0 && !rows.houses.is_empty()).then_some(rows)
    }

    /// The house laid nearest to `p`.
    fn nearest(&self, p: DVec2) -> Option<usize> {
        (0..self.at.len()).min_by(|&a, &b| {
            let d = |k: usize| self.at[k].distance_squared(p);
            d(a).total_cmp(&d(b))
        })
    }

    /// The next place to try along the streets; `None` once every side is done. Say whether the
    /// house took it with [`Self::took`].
    pub fn next_front(&mut self) -> Option<Front> {
        loop {
            let side = *self.sides.get(self.side)?;
            let run = (self.along / RUN_M).floor();
            let p = side.from + side.axis * self.along;
            if self.along < side.length && !self.ground.built(p) {
                self.along += TRY_M;
                continue;
            }
            let k = match self.next_house {
                Some(k) if k < self.at.len() && self.at[k].distance(p) < NEIGHBOURHOOD_M => k,
                _ => self.nearest(p)?,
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
            let key = (self.side as u64) << 16 | run as u64;
            let middle = p + side.axis * w;
            if seed_unit_at(self.seed, STREAM_RUN, key) >= self.standing {
                self.along = (run + 1.0) * RUN_M;
                continue;
            }
            // Its front (+z) looks at the street.
            let look = -side.out;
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
            return Some(Front { house, lots });
        }
    }

    /// Moves on past the last place given: by its house where that `stands` there.
    pub fn took(&mut self, stands: bool) {
        match self.next_house {
            Some(k) if stands => {
                self.along += 2.0 * self.houses[k].footprint.half[0];
                self.next_house = Some(k + 1);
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
        streets.nearby(p, BEHIND_ROWS_M).any(|(a, b, half)| {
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
    use crate::survey::Survey;
    use std::sync::Arc;
    use timefly_core::deep_time::CalendarYear;

    /// Mexico City's districts in `year` and the first of them laid along two streets that cross
    /// in its middle at an angle to its plan.
    fn laid(year: i32) -> (Site, Vec<OrientedRect>, Survey) {
        let source =
            crate::test_support::flat_source_in(19.4335, -99.1330, 30., CalendarYear(year));
        let basis = source.grid.spec.frame().basis();
        let tile = crate::tiles::SettlementTileKey { ix: 0, iz: 0 }.rect();
        let full =
            |s: &Site| matches!(s.origin, SiteOrigin::Fabric(d) if d.mask.count_ones() == 25);
        let site = source
            .sites_in(tile)
            .into_iter()
            .find(full)
            .expect("a district");
        let carry = SiteCarry::new(&basis, &site).unwrap();
        let centre = DVec2::from(carry.point(&basis, [0.0; 2]).unwrap());
        let mut survey = Survey::default();
        let mut street = |id, axis: DVec2, half: f64| {
            let (a, b) = (centre - axis * 300.0, centre + axis * 300.0);
            Arc::make_mut(&mut survey.streets).insert(id, a, b, half);
            let side = axis.perp() * half;
            let ground = Arc::make_mut(&mut survey.ground);
            ground.insert([a + side, b - side, a - side]);
            ground.insert([a + side, b + side, b - side]);
        };
        street(1, DVec2::from_angle(0.4), 4.5);
        street(2, DVec2::from_angle(1.9), 3.0);
        let SiteOrigin::Fabric(district) = site.origin else {
            unreachable!()
        };
        let layout = fabric::layout(district, &site);
        let year = source.grid.spec.snapshot.date();
        let mut fit = StreetFit::new(site, layout, carry, &survey.streets, &basis, year);
        while !fit.step(&survey, &basis, 24) {}
        let lots = fit
            .layout
            .buildings
            .iter()
            .map(|b| carry.building(&basis, b).unwrap().footprint)
            .collect();
        (site, lots, survey)
    }

    /// Both sides of an old city's mapped streets are rows of houses that face them, on neither
    /// the streets nor one another; from the cars on, its blocks are only moved to them.
    #[test]
    fn an_old_city_lines_its_mapped_streets_with_rows() {
        let fronted = |year| {
            let (site, lots, survey) = laid(year);
            assert_eq!(lines_streets(&site, YearCe(f64::from(year))), year < 1960);
            assert!(!lots.iter().any(|l| survey.ground.overlaps(l)), "{year}");
            let mut metres = [[0.0; 2]; 2];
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
                        metres[usize::from(half < 4.0)][usize::from(off > 0.0)] +=
                            2.0 * lot.half[0];
                    }
                }
            }
            (lots, metres)
        };
        let (lots, metres) = fronted(1900);
        // The district is 500 m across.
        assert!(metres.iter().flatten().all(|&m| m > 330.0), "{metres:?}");
        for (k, a) in lots.iter().enumerate() {
            let inside = |b: &OrientedRect| b.contains(a.centre[0], a.centre[1], -0.1);
            assert!(!lots[k + 1..].iter().any(inside), "{a:?}");
        }
        let (_, later) = fronted(1974);
        assert!(later.iter().flatten().any(|&m| m < 330.0), "{later:?}");
    }
}
