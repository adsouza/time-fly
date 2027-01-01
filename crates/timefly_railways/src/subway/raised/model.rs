//! Puts a raised station together.

use bevy_math::Vec3;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::transport::arrivals::has_clocks;
use timefly_core::transport::elevated::Station;
use timefly_core::transport::subway::City;

use super::super::Era;
use super::super::paint::Paint;
use super::super::waiters;
use super::works::{Look, Works};
use super::{Raised, RaisedModel, house, top};

/// What is left of the daylight on a face turned away from the sun.
const SHADE: f32 = 0.42;

pub(super) fn build(
    raised: &Raised,
    station: &Station,
    era: Era,
    near: bool,
    sun: Vec3,
) -> (RaisedModel, Vec<Obstacle>) {
    let mut works = Works {
        body: Paint::default(),
        glow: Paint::default(),
        ads: Paint::default(),
        hung: station.name.len() * 5,
        solid: Vec::new(),
        look: Look::of(era),
        near,
        origin: raised.origin,
    };
    let levels = raised.levels.len();
    let mut benches = Vec::new();
    for (i, level) in raised.levels.iter().enumerate() {
        benches.extend(top::level(&mut works, level, station, i + 1 < levels));
    }
    for house in &raised.houses {
        house::house(&mut works, &raised.levels[0], house);
    }
    for flight in &raised.flights {
        house::flight(&mut works, flight);
    }
    for climb in &raised.climbs {
        house::climb(&mut works, climb, station);
    }
    if near && has_clocks(era.year) {
        for clocks in top::clocks(raised) {
            clocks.cases(&mut works.body);
        }
    }
    let people = if near && !benches.is_empty() {
        waiters::seat(&benches, &station.stop, City::NewYork, era, 1.0, |_, _| {
            true
        })
    } else {
        None
    };
    works.body.part_from_sun(sun, SHADE, &mut works.glow);
    let model = RaisedModel {
        body: works.body.mesh(),
        glow: (!works.glow.is_empty()).then(|| works.glow.mesh()),
        ads: (!works.ads.is_empty()).then(|| works.ads.mesh()),
        people,
    };
    (model, works.solid)
}
