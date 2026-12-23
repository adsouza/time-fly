//! The tomb of Tongmyong, who is said to have come out of an egg and founded Koguryo. `+z` is
//! south.
use super::*;

const HALF: Vec2 = Vec2::new(62., 84.);
const MARBLE: Colour = [226, 224, 216];
/// Half the side of the mound, and how high it stands over its base.
const SIDE: f32 = 16.;
const HIGH: f32 = 9.9;

pub(super) fn mound(s: &mut Site) {
    let new = s.phase == Some("now");
    let o = Vec2::new(0., -30.);
    let stone = if new { MARBLE } else { GRANITE };
    s.block(TURFED, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    s.block(
        if new { MARBLE } else { SAND },
        [o.x, o.y, 46., 46.],
        0.,
        LOW + 0.25,
    );
    // Three courses of squared stone, each set back, then earth.
    for (i, wide) in [2. * SIDE + 2., 2. * SIDE + 1., 2. * SIDE]
        .into_iter()
        .enumerate()
    {
        let y = LOW + 0.2 + 0.5 * i as f32;
        s.block(stone, [o.x, o.y, wide, wide], y - 0.1, y + 0.5);
    }
    let lo = LOW + 1.6;
    let grass = if new { [112, 134, 70] } else { [120, 128, 76] };
    // Square at the foot and round at the head, as four faces that bend inward going up.
    let n = s.steps(8, 5, 3);
    let at = |side: usize, u: f32, t: f32| {
        let way = radial(side, 4);
        let w = 2. * u - 1.;
        let flat = way + way.perp() * w;
        let round = flat.normalize();
        let r = (SIDE - 0.3) * (1. - t).powf(0.72);
        point(o + flat.lerp(round, 0.2 + 0.8 * t) * r, lo + HIGH * t)
    };
    for side in 0..4 {
        for i in 0..n {
            for j in 0..n {
                let f = |a: usize, b: usize| {
                    at(side, (i + a) as f32 / n as f32, (j + b) as f32 / n as f32)
                };
                let quad = [f(0, 0), f(1, 0), f(1, 1), f(0, 1)];
                for t in [[0, 1, 2], [0, 2, 3]] {
                    let t = t.map(|k: usize| quad[k]);
                    let up = point(radial(side, 4), 1.);
                    face(s.m.smooth_part(grass), &t, up);
                }
            }
        }
    }
    let steps = 5;
    for i in 0..steps {
        let [a, b] = [i, i + 1].map(|k| HIGH * k as f32 / steps as f32);
        let r = 1.9 * SIDE * (1. - (a + 0.5 * (b - a)) / HIGH).powf(0.72);
        s.m.collide(point(o, lo + 0.5 * (a + b)), Vec3::new(r, b - a, r));
    }
    let keep = |p: Vec2| {
        let clear = (p - o).abs().max_element() > 34.;
        let way = p.x.abs() > 25. || p.y < -30.;
        (clear && way).then_some(LOW)
    };
    if !new {
        // An altar stone, a worn path, and pine woods all round.
        s.block(GRANITE, [0., -9., 3., 1.8], 0., LOW + 1.);
        s.block(SAND, [0., 38., 4., 90.], 0., LOW + 0.1);
        s.pines(HALF - 5., 130, [9., 14.], keep);
        return;
    }
    s.block(MARBLE, [0., 38., 12., 90.], 0., LOW + 0.2);
    s.block(MARBLE, [0., -8., 4., 2.2], 0., LOW + 1.3);
    for side in [-1., 1.] {
        // Ministers, generals and horses of new white stone, in two rows.
        for (i, z) in [2., 9., 16., 23., 30., 37., 44.].into_iter().enumerate() {
            let p = Vec2::new(side * 13., z);
            if i == 3 || i == 6 {
                horse(s, p);
            } else {
                officer(s, p, i);
            }
        }
        let pillar = [
            (0.9, LOW - 0.2),
            (0.9, LOW + 0.8),
            (0.5, LOW + 1.),
            (0.42, LOW + 7.),
            (0.8, LOW + 7.3),
            (0., LOW + 8.3),
        ];
        s.post(MARBLE, Vec2::new(side * 13., 54.), &pillar, 8);
        // Tigers at the mound's front corners.
        let p = o + Vec2::new(side * 20., 20.);
        s.block(MARBLE, [p.x, p.y, 1.8, 3.4], 0., LOW + 1.);
        s.block(MARBLE, [p.x, p.y, 1.1, 2.6], LOW + 1.5, LOW + 2.6);
        s.block(MARBLE, [p.x, p.y + 0.9, 0.9, 0.8], LOW + 0.9, LOW + 3.3);
        s.block(MARBLE, [p.x, p.y - 0.9, 1., 0.8], LOW + 0.9, LOW + 1.6);
    }
    s.pines(HALF - 5., 130, [9., 14.], keep);
}

fn officer(s: &mut Site, p: Vec2, i: usize) {
    s.block(MARBLE, [p.x, p.y, 2., 2.], 0., LOW + 0.7);
    let y = LOW + 0.7;
    let hat = 0.4 + 0.3 * (i % 2) as f32;
    let man = [
        (0.75, y - 0.1),
        (0.62, y + 1.6),
        (0.66, y + 2.5),
        (0.26, y + 2.8),
        (0.36, y + 3.3),
        (0., y + 3.5 + hat),
    ];
    s.post(MARBLE, p, &man, s.steps(9, 6, 5));
}

fn horse(s: &mut Site, p: Vec2) {
    s.block(MARBLE, [p.x, p.y, 3.4, 1.6], 0., LOW + 0.6);
    let y = LOW + 0.6;
    let front = -p.x.signum();
    s.block(MARBLE, [p.x, p.y, 2.4, 0.8], y + 1.1, y + 2.);
    for u in [-0.95, 0.95] {
        for v in [-0.25, 0.25] {
            s.block(MARBLE, [p.x + u, p.y + v, 0.28, 0.24], y - 0.1, y + 1.2);
        }
    }
    s.block(MARBLE, [p.x + front * 1.2, p.y, 0.5, 0.5], y + 1.6, y + 2.8);
    s.block(MARBLE, [p.x + front * 1.6, p.y, 1., 0.42], y + 2.5, y + 3.);
}
