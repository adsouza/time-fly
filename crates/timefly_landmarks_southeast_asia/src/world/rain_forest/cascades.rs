//! Haew Narok, whose first drop is as tall as a fifteen-storey house, and the low steps of Pala-U.
use super::*;
use crate::sculpt::carve;

const HALF: Vec2 = Vec2::new(78., 92.);
/// The plateau the river comes over.
const RIM: f32 = 50.2;
const POOL: f32 = 1.5;
const LIP: f32 = -29.;

/// The rock round the gorge of Haew Narok: the forest plateau with a pit worn into it by the
/// river. `+z` looks down the gorge.
fn gorge(p: Vec3) -> f32 {
    let q = p.xz();
    // Level beds, each worn back a little under the one above.
    let beds = 1.1 * (0.55 * p.y + 0.3 * (0.05 * p.x).sin()).sin() + 0.7 * (1.3 * p.y).sin();
    let edge = (q.abs() / HALF).max_element();
    let rough = (1. - eased(0.72, 0.92, edge)) * waves(q * 0.11);
    let land = (p.y - RIM - 0.9 * rough) * 0.9;
    let (a, b) = (Vec2::new(0., 12.), Vec2::new(9., 44.));
    let t = ((q - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
    let wide = 35. + 0.1 * p.y + beds + 3.4 * waves(Vec2::new(q.to_angle() * 4., 0.02 * p.y));
    let pit = q.distance(a.lerp(b, t)) - wide;
    // The river's own groove, back from the lip.
    let bed = (q.x.abs() - 6.5).max(RIM - 2.6 - p.y).max(q.y - LIP - 8.);
    // Moss and earth between the pools, and heaped against the foot of the walls.
    let dry = POOLS_BELOW.map(|(at, r)| q.distance(at) - r);
    let dry = dry.into_iter().fold(f32::MAX, f32::min);
    let floor = 0.3 + (2.7 + 0.8 * waves(q * 0.13)) * eased(-1.5, 7., dry);
    carve(carve(land, pit, 2.5), bed, 1.).min(0.9 * (p.y - floor))
}

/// The pools at the foot of the first drop.
const POOLS_BELOW: [(Vec2, f32); 3] = [
    (Vec2::new(0., -4.), 19.),
    (Vec2::new(6., 22.), 12.),
    (Vec2::new(9., 45.), 10.),
];

pub(super) fn plunge(s: &mut Site) {
    let cell = [2.7, 4.6, 8.][s.steps(0, 1, 2)];
    s.block(WET, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    s.rock_skin(
        gorge,
        [point(-HALF, -3.), point(HALF, RIM + 4.)],
        cell,
        [WET, [100, 96, 84], ROCK],
        Some((1.7, FLOOR)),
    );
    s.solid_rock(HALF, RIM + 2., 4., gorge);
    let n = s.steps(28, 18, 10);
    for (at, r) in POOLS_BELOW {
        s.post(WATER, at, &[(r + 3., 0.4), (r + 3., POOL), (0., POOL)], n);
    }
    // The river, the sheet that leaves the lip, and a thinner one beside it.
    let river = [0., 0.5 * (LIP - HALF.y), 12.4, HALF.y + LIP];
    s.block(WATER, river, RIM - 3., RIM - 1.3);
    for (x, wide, drop) in [(-1.6, 8.4, 0.), (4.6, 2.2, 0.4)] {
        s.waterfall(Fall {
            lip: Vec3::new(x, RIM - 1.2 - drop, LIP + 0.2),
            out: Vec2::Y,
            wide,
            drop: RIM - 1.4 - drop - POOL,
            throw: 9.5,
        });
    }
    for i in 0..s.steps(46, 26, 12) {
        let way = radial(i * 7 % 46, 46);
        let p = Vec2::new(4., 14.) + way * Vec2::new(27., 40.) * (0.75 + 0.25 * spread(i * 3));
        if gorge(point(p, 4.)) > 2. && p.y > -20. {
            s.boulder([104, 100, 90], p, 1.4, 1. + 2.6 * spread(i * 5 + 1));
        }
    }
    let open = |p: Vec2| {
        let clear = p.x.abs() > 9. || p.y > LIP;
        let deck = p.distance(DECK) > 9.;
        (clear && deck && gorge(point(p, RIM - 5.)) < -2.).then_some(RIM - 0.4)
    };
    s.rain_forest(HALF - 5., 150, [9., 22.], open);
    // Young trees and tall herbs on the floor, where the spray doesn't reach.
    for i in 0..s.steps(34, 24, 12) {
        let p = Vec2::new(4., 26.) + radial(i * 11 % 34, 34) * Vec2::new(29., 38.);
        let dry = POOLS_BELOW.iter().all(|(at, r)| p.distance(*at) > r + 5.);
        if dry && p.y > 0. && gorge(point(p, 9.)) > 3. {
            s.forest_tree(p, 2., 6. + 9. * spread(i * 3), i);
        }
    }
    if s.phase == Some("now") {
        lookout(s);
    }
}

/// Where people stand to look: on the rim, across from the water.
const DECK: Vec2 = Vec2::new(-37., 66.);

fn lookout(s: &mut Site) {
    let steel: Colour = [120, 122, 118];
    let y = RIM + 0.9;
    s.placed(DECK, -0.62, |s| {
        s.block(TIMBER, [0., 0., 8., 6.], y - 0.25, y);
        for x in [-3.6, 0., 3.6] {
            for z in [-2.6, 2.6] {
                s.block(steel, [x, z, 0.2, 0.2], RIM - 1., y + 1.1);
            }
        }
        for y in [y + 0.6, y + 1.1] {
            for z in [-2.6, 2.6] {
                s.beam(steel, Vec3::new(-3.8, y, z), Vec3::new(3.8, y, z), 0.05);
            }
            s.beam(steel, Vec3::new(3.8, y, -2.6), Vec3::new(3.8, y, 2.6), 0.05);
        }
    });
}

const SIDE: Vec2 = Vec2::new(46., 34.);
/// Where each step of Pala-U starts, and the water's height above it: the last is the lowest pool.
const LEDGES: [f32; 3] = [-28., -6., 16.];
const POOLS: [f32; 4] = [11.4, 7.9, 4.5, 1.2];

/// The hillside before the stream cut into it, falling along `+x`.
fn hillside(x: f32) -> f32 {
    LOW + 0.155 * (SIDE.x - x)
}

fn stream(x: f32) -> f32 {
    3.4 * (0.07 * x + 0.6).sin()
}

fn bank(p: Vec2) -> f32 {
    let step = LEDGES.iter().filter(|&&x| p.x > x).count();
    let edge = 1. - eased(0.8, 1., (p.abs() / SIDE).max_element());
    let off = (p.y - stream(p.x)).abs() + 1.6 * waves(p * 0.3) * edge;
    let up = eased(5.2, 12.5, off);
    let bed = (POOLS[step] - 0.8).min(hillside(p.x)).max(LOW);
    bed + (hillside(p.x) + 0.7 * waves(p * 0.21) * edge - bed).max(0.) * up
}

pub(super) fn steps(s: &mut Site) {
    s.land(SIDE, [80, 60], bank, |p, steep| {
        let off = (p.y - stream(p.x)).abs();
        let bare = off < 9. || steep > 0.8;
        Some(if bare { [134, 126, 110] } else { FLOOR })
    });
    s.heap(SIDE, 2., bank);
    let ends = [-SIDE.x, LEDGES[0], LEDGES[1], LEDGES[2], SIDE.x - 7.];
    for (i, &y) in POOLS.iter().enumerate() {
        let (a, b) = (ends[i], ends[i + 1]);
        let parts = 4;
        for k in 0..parts {
            let x = a + (b - a) * (k as f32 + 0.5) / parts as f32;
            let at = [x, stream(x), (b - a) / parts as f32, 14.5];
            s.block(
                WATER,
                at,
                y.min(hillside(x)) - 0.5,
                y.min(hillside(x) + 0.2),
            );
        }
    }
    for (i, &x) in LEDGES.iter().enumerate() {
        let lip = Vec3::new(x + 0.1, POOLS[i] + 0.12, stream(x) - 0.8);
        s.waterfall(Fall {
            lip,
            out: Vec2::X,
            wide: 7. - i as f32,
            drop: POOLS[i] - POOLS[i + 1],
            throw: 1.5,
        });
        for k in 0..6 {
            let side = if k % 2 == 0 { -1. } else { 1. };
            let z = lip.z + side * (4.6 + 1.7 * (k / 2) as f32);
            let r = 1.3 + 0.9 * spread(i * 11 + k);
            let p = Vec2::new(x - 0.6 + 1.2 * spread(k + i), z);
            s.boulder(ROCK, p, POOLS[i] - 1.1, r);
        }
    }
    for i in 0..s.steps(40, 24, 10) {
        let x = 86. * (spread(i * 3 + 2) - 0.5);
        let p = Vec2::new(x, stream(x) + 13. * (spread(i * 7) - 0.5));
        let ledge = LEDGES.iter().any(|l| (p.x - l - 2.).abs() < 5.);
        if !ledge && p.x < 40. {
            s.boulder(ROCK, p, bank(p) + 0.3, 0.7 + 1.1 * spread(i * 13));
        }
    }
    // The stream goes to ground among boulders at the end.
    for i in 0..14 {
        let p = Vec2::new(SIDE.x - 7. + 2.6 * (i % 2) as f32, 1.15 * (i as f32 - 6.5));
        let p = p + Vec2::Y * stream(SIDE.x - 7.);
        s.boulder(ROCK, p, bank(p), 1.1 + 0.5 * spread(i * 5));
    }
    let away = |p: Vec2| ((p.y - stream(p.x)).abs() > 12.).then(|| bank(p));
    s.rain_forest(SIDE - 3., 90, [9., 21.], away);
}
