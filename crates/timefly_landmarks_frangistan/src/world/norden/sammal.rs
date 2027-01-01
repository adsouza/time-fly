//! Sammallahdenmäki, a hill with thirty-three heaps of stones on it. People carried every one of them up here
//! three thousand years ago to put on top of somebody. `+x` is east.
use super::*;

const FRESH: Colour = [186, 172, 162];
const OLD: Colour = [142, 144, 134];
const ROCK: Colour = [156, 152, 144];

pub(super) fn cairns(s: &mut Site) {
    let new = s.phase == Some("new");
    let c = if new { FRESH } else { OLD };
    s.block(ROCK, [0., 0., 84., 58.], 0., 0.63);
    floor(s, c);
    long(s, c);
    for (i, (x, z, r)) in [
        (24., -16., 6.),
        (33., 2., 4.4),
        (22., 14., 5.2),
        (-34., 20., 4.2),
        (6., -22., 3.4),
        (38., -20., 3.2),
        (36., 20., 3.6),
        (-38., -22., 3.8),
    ]
    .into_iter()
    .enumerate()
    {
        heap(s, c, Vec2::new(x, z), r, i);
    }
    if new {
        // One more stone, and one more.
        folk(
            s,
            &[
                (10., 4.),
                (11.4, 5.),
                (13., 3.6),
                (16., 9.),
                (-6., 20.),
                (-20., 21.),
            ],
            0.64,
        );
        s.block(OAK, [12., 1., 2.6, 1.], 0.6, 1.);
        s.boulder(FRESH, Vec2::new(12., 1.), 0.8, 0.5);
    } else {
        for i in 0..18 {
            let v = Vec2::from_angle(2.4 * i as f32) * (26. + 1.6 * i as f32);
            let p = Vec2::new(1.1 * v.x, 0.8 * v.y);
            if p.x.abs() > 42. || p.y.abs() > 29. {
                pine(s, p, 9. + (i % 5) as f32, i);
            }
        }
        folk(s, &[(10., 4.), (11.4, 5.)], 0.64);
    }
}

/// A round heap of stones.
fn heap(s: &mut Site, c: Colour, p: Vec2, r: f32, seed: usize) {
    let h = 0.34 * r;
    s.post(
        c,
        p,
        &[(r, 0.), (0.7 * r, 0.7 * h), (0.3 * r, h), (0., 1.04 * h)],
        s.steps(12, 9, 6),
    );
    if !s.near() {
        return;
    }
    for i in 0..s.steps(16, 9, 0) {
        let k = (i as f32 / 16.).sqrt();
        let v = Vec2::from_angle(2.4 * i as f32 + seed as f32) * (r * k);
        s.boulder(
            tone(c, -8 + 6 * (i % 4) as i32),
            p + v,
            (h * (1. - k)).max(0.2),
            0.42 + 0.1 * (i % 3) as f32,
        );
    }
}

/// The Church Floor: sixteen metres by nineteen, square and quite flat, and nobody knows why.
fn floor(s: &mut Site, c: Colour) {
    let p = Vec2::new(-24., 0.);
    s.taper(c, [p.x, p.y, 19., 16.], 0., 1.1, [18., 15.]);
    if !s.near() {
        return;
    }
    for i in 0..s.steps(48, 20, 0) {
        let [u, v] = [
            (i * 7 % 48) as f32 / 47. - 0.5,
            (i * 19 % 48) as f32 / 47. - 0.5,
        ];
        s.boulder(
            tone(c, -10 + 6 * (i % 4) as i32),
            p + Vec2::new(17.4 * u, 14.4 * v),
            0.9,
            0.4 + 0.08 * (i % 3) as f32,
        );
    }
}

/// The long heap of Huilu, with the only wall like it round one end.
fn long(s: &mut Site, c: Colour) {
    s.placed(Vec2::new(0., 18.), -0.18, |s| {
        s.taper(c, [0., 0., 24., 6.], 0., 1.8, [20., 1.6]);
        let n = s.steps(16, 10, 6);
        for i in 0..n {
            let a = 2. * PI * (i as f32 + 0.5) / n as f32;
            let v = Vec2::new(15. * a.cos(), 6.4 * a.sin());
            let t = Vec2::new(-15. * a.sin(), 6.4 * a.cos());
            s.placed(v, t.to_angle(), |s| {
                let l = t.length() * 2. * PI / n as f32 + 0.3;
                s.block(c, [0., 0., l, 0.9], 0., 1.);
            });
        }
        if s.near() {
            for i in 0..s.steps(24, 12, 0) {
                let x = -10. + 20. * (i * 7 % 24) as f32 / 23.;
                let z = 2. * ((i * 5 % 9) as f32 / 8. - 0.5);
                s.boulder(
                    tone(c, -8 + 6 * (i % 4) as i32),
                    Vec2::new(x, z),
                    1.6 - 0.5 * z.abs(),
                    0.44,
                );
            }
        }
    });
}
