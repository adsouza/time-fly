//! Tomb 1 at Gol Mod II: a square hill with a road down into it, for a lord of the Xiongnu, and
//! the people who had to go with him in a curve beside it. `+z` is south, down the road.
use super::*;

const HALF: Vec2 = Vec2::new(66., 71.);
/// The middle of the platform, half its side, and how high it stands.
const MID: Vec2 = Vec2::new(-26., -20.);
const SIDE: f32 = 23.;
const HIGH: f32 = 2.4;
/// How far the road down runs south of the platform.
const ROAD: f32 = 37.;
const TURF: Colour = [136, 138, 84];

/// How high the made ground is at `p`.
fn made(p: Vec2) -> f32 {
    let q = p - MID;
    let edge = q.abs().max_element();
    // Robbers left a hole in the middle, long ago.
    let hole = 1.5 * eased(7., 1.5, q.length());
    if edge < SIDE {
        return LOW + HIGH * eased(SIDE, SIDE - 1.6, edge) - hole;
    }
    let t = (q.y - SIDE) / ROAD;
    let wide = 10. - 5. * t;
    if (0. ..1.).contains(&t) && q.x.abs() < wide {
        return LOW + (HIGH - 0.4) * (1. - 0.8 * t) * eased(wide, wide - 1.4, q.x.abs());
    }
    LOW
}

pub(super) fn tomb(s: &mut Site) {
    s.land(HALF, [66, 64], made, |p, steep| {
        let bare = steep > 0.5 || (p - MID).length() < 4.;
        Some(if bare { DUST } else { TURF })
    });
    s.heap(HALF, 4., |p| if made(p) > LOW + 0.2 { made(p) } else { 0. });
    // Edges of set stones, and lines of them across.
    let n = s.steps(26, 16, 8);
    for side in 0..4 {
        let way = radial(side, 4);
        for k in 0..n {
            let u = 2. * k as f32 / n as f32 - 1.;
            let p = MID + (way + way.perp() * u) * (SIDE - 0.4);
            s.block(
                GREY,
                [p.x, p.y, 1.3, 1.3],
                0.,
                LOW + 1. + 0.5 * spread(k * 7 + side),
            );
        }
    }
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        for side in [-1., 1.] {
            let p = MID + Vec2::new(side * (9.8 - 5. * t), SIDE + ROAD * t);
            s.block(GREY, [p.x, p.y, 0.9, 1.1], 0., LOW + 0.4 + 0.9 * (1. - t));
        }
        for across in [-11.5, 0., 11.5] {
            let p = MID + Vec2::new(2. * (t - 0.5) * (SIDE - 2.), across);
            if (p - MID).length() > 8. {
                let y = made(p);
                s.block(GREY, [p.x, p.y, 0.8, 0.5], y - 0.3, y + 0.2);
            }
        }
    }
    // Twenty-seven smaller graves, in an arc on the east side.
    for i in 0..27 {
        let t = i as f32 / 26.;
        let way = Vec2::from_angle(-0.95 + 2.05 * t);
        let r = 56. + if i % 2 == 0 { 0. } else { 7. };
        let p = MID + way * r;
        let size = 1.6 + 1.7 * spread(i * 5 + 1);
        let low = [(size, 0.4), (0.7 * size, LOW + 0.35), (0., LOW + 0.45)];
        s.post(GREY, p, &low, s.steps(12, 8, 6));
        for k in 0..s.steps(11, 8, 0) {
            s.boulder(GREY, p + radial(k, 11) * size, LOW - 0.05, 0.36);
        }
    }
    for i in 0..s.steps(40, 30, 18) {
        let p = 2. * (HALF - 5.) * (Vec2::new(spread(i * 13 + 7), spread(i * 31 + 3)) - 0.5);
        let q = p - MID;
        let clear = q.abs().max_element() > SIDE + 4. && !(q.x.abs() < 14. && q.y > 0.);
        let arc = q.length() > 72. || q.length() < 50. || q.x < 12.;
        if clear && arc {
            s.larch(p, LOW, 9. + 4. * spread((i % 18) * 7));
        }
    }
}
