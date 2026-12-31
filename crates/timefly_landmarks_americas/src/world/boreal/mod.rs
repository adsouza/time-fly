//! What people built in the north, and in the middle: turf halls, whale ovens, big mounds, a cliff that
//! worked, and a hotel that thinks it's a castle.
use super::andean::sash;
use super::antillas::TURF;
use super::virreinal::{LIME, OAK, PANE, SIDES, cross, folk, pane, tone};
use super::*;

mod anse;
mod buffalo;
mod dawson;
mod frontenac;
mod grand_pre;
mod hoodoos;
mod lunenburg;
mod mounds;
mod red_bay;
mod san_jose;
mod sgang;

const SEA: Colour = [58, 98, 116];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "chateau-frontenac" => frontenac::hotel(s),
        "lunenburg-st-johns" => lunenburg::church(s),
        "lanse-aux-meadows" => anse::halls(s),
        "red-bay-whalers" => red_bay::station(s),
        "grand-pre" => grand_pre::village(s),
        "sgang-gwaay" => sgang::village(s),
        "head-smashed-in" => buffalo::jump(s),
        "dawson-riverfront" => dawson::front(s),
        "writing-on-stone" => hoodoos::valley(s),
        "mission-san-jose" => san_jose::mission(s),
        "mound-city" => mounds::city(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A fir: a thin trunk and three skirts.
pub(super) fn fir(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let c = [48, 82, 62];
    let r = 0.2 * h;
    s.post(OAK, p, &[(0.05 * h, lo), (0.04 * h, lo + 0.3 * h)], 5);
    for (k, t) in [(1., 0.18), (0.76, 0.42), (0.5, 0.66)] {
        s.post(
            c,
            p,
            &[(k * r, lo + t * h), (0., lo + (t + 0.34).min(1.) * h)],
            s.steps(7, 5, 4),
        );
    }
}

/// A heap that came to be round because people carried it in baskets. `r` across the foot, `h` up.
fn hump(s: &mut Site, c: Colour, p: Vec2, r: f32, h: f32) {
    let n = s.steps(20, 12, 8);
    let rings: Vec<(f32, f32)> = [(1., 0.), (0.84, 0.3), (0.6, 0.68), (0.3, 0.93), (0., 1.)]
        .map(|(a, b)| (a * r, b * h))
        .to_vec();
    s.post(c, p, &rings, n);
}

/// A bent-over fire's smoke, from `at`, going with the wind.
fn smoke(s: &mut Site, at: Vec3, big: f32) {
    // From far off it is one puff, the top one.
    let from = if s.near() { 0 } else { 3 };
    for i in from..4 {
        let t = i as f32;
        let r = big * (0.4 + 0.3 * t);
        s.boulder(
            [212, 210, 206],
            Vec2::new(at.x + big * (0.5 * t + 0.16 * t * t), at.z),
            at.y + big * 1.1 * t,
            r,
        );
    }
}
