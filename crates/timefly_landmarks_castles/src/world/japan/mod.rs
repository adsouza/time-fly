//! The castles of Osaka and Edo, and the Imperial Palace that took Edo's place: real moats,
//! walls, gates and halls (OpenStreetMap, ODbL, by way of Overture Maps) in one dated plan each,
//! `data/landmarks/sites/<site>.json`. [`ground`] draws the moats and the raised wards,
//! [`crossings`] their bridges, [`keep`] the keeps, [`works`] every other building, and
//! [`roof`] the tiled roofs they share.
use super::*;
use serde::Deserialize;
use std::collections::HashMap;
use timefly_core::deep_time::CalendarYear;

mod crossings;
mod ground;
mod keep;
pub(super) use super::japan_roof as roof;
#[cfg(test)]
mod tests;
mod works;

const PLANS: &[(&str, &str)] = &[
    (
        "osaka-castle",
        include_str!("../../../../../data/landmarks/sites/osaka-castle.json"),
    ),
    (
        "edo-castle",
        include_str!("../../../../../data/landmarks/sites/edo-castle.json"),
    ),
];

const PLASTER: Colour = [236, 233, 224];
const TIMBER: Colour = [104, 74, 50];
const GRANITE: Colour = [150, 144, 132];
const GRAVEL: Colour = [196, 186, 164];
const LAWN: Colour = [112, 138, 78];
const GOLD: Colour = [214, 172, 72];
const LACQUER: Colour = [38, 36, 38];

/// The years (CE) a thing stood: from the first to the last, open where the plan leaves it out.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
struct Span {
    from: Option<CalendarYear>,
    to: Option<CalendarYear>,
}

impl Span {
    fn holds(self, year: CalendarYear) -> bool {
        self.from.is_none_or(|y| y <= year) && self.to.is_none_or(|y| year < y)
    }
}

type Ring = Vec<Vec2>;

#[derive(Debug, Deserialize)]
struct Plan {
    /// The year each phase of the site draws.
    phases: HashMap<String, CalendarYear>,
    water: Vec<ground::Pool>,
    wards: Vec<ground::Ward>,
    ramps: Vec<crossings::Ramp>,
    bridges: Vec<crossings::Bridge>,
    buildings: Vec<works::Building>,
    groves: Vec<ground::Grove>,
    drives: Vec<ground::Drive>,
}

impl Plan {
    fn named(site: &str) -> Option<Self> {
        let (_, text) = PLANS.iter().find(|(n, _)| *n == site)?;
        serde_json::from_str(text).ok()
    }

    /// The openings in the wards' parapets: where a ramp or a bridge comes in.
    fn ways(&self, year: CalendarYear) -> Vec<(Vec2, Vec2, f32)> {
        let ramps = self.ramps.iter().map(|r| (r.span, r.a, r.b, r.width));
        let bridges = self.bridges.iter().map(|b| (b.span, b.a, b.b, b.width));
        ramps
            .chain(bridges)
            .filter(|(s, ..)| s.holds(year))
            .map(|(_, a, b, w)| (a, b, w * 0.5 + 2.))
            .collect()
    }
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    let plan = Plan::named(id)?;
    let year = *plan.phases.get(s.phase?)?;
    let ways = plan.ways(year);
    for pool in plan.water.iter().filter(|p| p.span.holds(year)) {
        ground::pool(s, pool);
    }
    for ward in plan.wards.iter().filter(|w| w.span.holds(year)) {
        ground::ward(s, ward, year, &ways);
    }
    for drive in plan.drives.iter().filter(|d| d.span.holds(year)) {
        ground::drive(s, drive);
    }
    for ramp in plan.ramps.iter().filter(|r| r.span.holds(year)) {
        crossings::ramp(s, ramp);
    }
    for bridge in plan.bridges.iter().filter(|b| b.span.holds(year)) {
        crossings::bridge(s, bridge);
    }
    for (i, building) in plan.buildings.iter().enumerate() {
        if building.span.holds(year) {
            works::building(s, building, i);
        }
    }
    for grove in plan.groves.iter().filter(|g| g.span.holds(year)) {
        ground::grove(s, grove);
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Draw with `finish`, then go back to the finish before.
fn finished(m: &mut Model, finish: Finish, f: impl FnOnce(&mut Model)) {
    let before = m.set_finish(finish);
    f(m);
    m.set_finish(before);
}

/// A box collider standing from `lo` to `hi`, along `a` to `b` and `thick` through.
fn bar(m: &mut Model, a: Vec2, b: Vec2, lo: f32, hi: f32, thick: f32) {
    let d = b - a;
    m.colliders.push(super::super::models::Collider {
        shell: None,
        yaw: (-d.y).atan2(d.x),
        centre: point((a + b) * 0.5, (lo + hi) * 0.5),
        half: Vec3::new(d.length() * 0.5, (hi - lo) * 0.5, thick * 0.5),
    });
}
