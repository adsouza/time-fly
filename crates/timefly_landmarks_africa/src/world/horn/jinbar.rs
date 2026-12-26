//! Jinbar Falls: a small river runs over a high grass plain in the Simien Mountains, comes to the edge,
//! and drops more than 500 m, on to one ledge after another. These are the first 215.
//!
//! `+z` is the way the falls look, to the west.
use super::*;
use crate::sculpt::carve;
use crate::world::falls::Fall;

const HALF: Vec2 = Vec2::new(98., 92.);
const RIM: f32 = 215.;
const LIP: f32 = -46.;
const ROCK: Colour = [126, 108, 92];
const DAMP: Colour = [84, 74, 68];
const PALER: Colour = [156, 136, 110];
const GRASS: Colour = [150, 142, 82];
const WATER: Colour = [92, 134, 132];

fn waves(p: Vec2) -> f32 {
    0.6 * (0.9 * p.x + 1.3 * (0.6 * p.y).sin()).sin() + 0.4 * (1.7 * p.y - 0.8 * p.x + 0.7).sin()
}

/// The ledges the water lands on, from the top: how high each one is, and how far forward it reaches.
const LEDGES: [[f32; 2]; 5] = [[RIM, 0.], [116., 21.], [76., 38.], [31., 57.], [0., 76.]];

/// How far forward the cliff stands at height `y`: beds of lava in steps, each a wall over a slope.
fn step_out(y: f32) -> f32 {
    let mut out = 0.;
    for w in LEDGES.windows(2) {
        let [[top, from], [low, to]] = [w[0], w[1]];
        let slope = low + 0.16 * (top - low);
        out = from + (to - from) * ((slope - y) / (slope - low)).clamp(0., 1.);
        if y > low {
            break;
        }
    }
    out
}

fn cliff(p: Vec3) -> f32 {
    let q = p.xz();
    let brow = RIM + 0.7 + 1.6 * waves(q * 0.06) + 0.05 * (q.x.abs() - 12.).max(0.);
    let columns = 1.6 * waves(Vec2::new(0.24 * q.x, 0.05 * p.y)) + 0.6 * (0.9 * q.x).sin();
    // The ledges rise and dip along the cliff, but not under the water.
    let lift = 11. * waves(Vec2::new(0.05 * q.x, 0.4)) * (q.x.abs() / 40. - 0.25).clamp(0., 1.);
    // A bay where the river has worn the edge back, between two headlands.
    let bay = 26. * (1. - (q.x / 62.).powi(2)).max(0.);
    let wall = LIP + 26. - bay + step_out(p.y + lift) + columns;
    let notch = (q.x.abs() - 5.5).max(LIP - 60. - q.y).max(RIM - 1.6 - p.y);
    let edge = ((q.abs() - HALF + 2.).max_element()).max(q.y - wall);
    carve((p.y - brow).max(edge) * 0.8, notch, 1.)
}

pub(super) fn falls(s: &mut Site) {
    let cell = [5., 7.6, 13.][s.steps(0, 1, 2)];
    s.block(DAMP, [0., 0., 2. * HALF.x - 4., 2. * HALF.y - 4.], 0., LOW);
    s.rock_skin(
        cliff,
        [point(-HALF, -4.), point(HALF, RIM + 9.)],
        cell,
        [DAMP, ROCK, PALER],
        Some((6., GRASS)),
    );
    s.solid_rock(HALF, RIM + 7., 9., cliff);
    s.block(
        WATER,
        [0., 0.5 * (LIP - HALF.y) - 2., 9., HALF.y + LIP - 3.],
        RIM - 3.,
        RIM - 0.7,
    );
    // Each bed of lava sends the water out again.
    for (k, w) in LEDGES.windows(2).enumerate() {
        let [[top, from], [low, to]] = [w[0], w[1]];
        s.waterfall(Fall {
            lip: Vec3::new(
                1.4 * waves(Vec2::splat(k as f32)),
                top - 0.7,
                LIP + from + 2.5,
            ),
            out: Vec2::Y,
            wide: 6.5 + 2.4 * k as f32,
            drop: top - low.max(LOW) - 1.,
            throw: to - from - 4.,
        });
    }
    plants(s);
}

/// Giant lobelias and grass on the plain behind the edge.
fn plants(s: &mut Site) {
    for i in 0..s.steps(34, 22, 8) {
        let p = Vec2::new(
            180. * (spread(i * 7 + 1) - 0.5),
            -88. + 34. * spread(i * 3 + 2),
        );
        if p.x.abs() < 9. || cliff(point(p, RIM - 4.)) > -2. {
            continue;
        }
        super::habera::lobelia(s, point(p, RIM - 0.5), 2.4 + 2.2 * spread(i));
    }
}
