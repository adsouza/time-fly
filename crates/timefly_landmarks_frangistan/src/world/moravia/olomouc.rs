//! The Holy Trinity Column at Olomouc, 32 m of saints. The town made it, from 1717 to 1754, and most of
//! the makers died before it was finished. There's a chapel in its foot.
use super::*;

const STONE: Colour = [178, 172, 158];
const PALE: Colour = [204, 198, 182];

pub(super) fn column(s: &mut Site) {
    let o = Vec2::ZERO;
    let six = |i: usize, half: f32| Vec2::from_angle(TAU * (i as f32 + half) / 6.);
    let n = s.steps(24, 18, 12);
    for (r, y) in [(9., 0.7), (8.4, 1.), (7.8, 1.3)] {
        s.post(FLAGS, o, &[(r, 0.), (r, y)], n);
    }
    s.with_finish(Finish::Stone, |s| {
        // Three floors, each smaller than the one below.
        for (r, lo, hi) in [(5.4, 1.3, 6.4), (3.9, 6.4, 10.6), (2.6, 10.6, 14.6)] {
            s.post(STONE, o, &[(r, lo), (r, hi)], 6);
            s.post(
                PALE,
                o,
                &[(r + 0.2, hi - 0.5), (r + 0.55, hi), (r + 0.55, hi + 0.2)],
                6,
            );
        }
        for i in 0..6 {
            let v = six(i, 0.5);
            s.light(PALE, point(v * 4.72, 2.2), v, [2.6, 3.4], false);
            let c = if i == 0 { DARK } else { STONE };
            s.light(c, point(v * 4.8, 2.2), v, [1.9, 2.9], false);
            // A pier leans out from every corner and carries saints.
            let u = six(i, 0.);
            s.beam(PALE, point(u * 7.2, 1.3), point(u * 5., 5.8), 1.);
            s.beam(PALE, point(u * 5.4, 6.4), point(u * 3.6, 10.), 0.7);
            s.beam(PALE, point(u * 3.9, 10.6), point(u * 2.3, 14.), 0.5);
            for (r, y, h) in [(7., 2.3, 2.7), (5.2, 6.7, 2.6), (3.7, 10.9, 2.5)] {
                s.figure(PALE, u * r, y, h);
            }
        }
        let shaft = [
            (1.5, 14.6),
            (1.3, 15.6),
            (1.05, 16.4),
            (0.86, 24.6),
            (1.4, 25.6),
            (1.4, 26.),
        ];
        s.post(STONE, o, &shaft, 8);
        for i in 0..6 {
            let v = six(i, 0.5);
            s.beam(PALE, point(v * 1.7, 14.8), point(v * 0.8, 17.4), 0.36);
        }
    });
    s.with_finish(Finish::Matte, gilt);
    // Torch-bearers stand round the steps.
    let k = s.steps(12, 12, 6);
    for i in 0..k {
        let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / k as f32) * 8.5;
        s.block(PALE, [v.x, v.y, 0.8, 0.8], 0.6, 2.2);
        s.figure(PALE, v, 2.2, 1.4);
    }
}

/// Copper covered with gold: Mary carried up by angels half way, and the Trinity with the globe on top.
fn gilt(s: &mut Site) {
    let o = Vec2::ZERO;
    s.figure(GOLD, Vec2::new(1.2, 0.), 19.4, 2.2);
    for z in [-0.8, 0.8] {
        s.figure(GOLD, Vec2::new(1.2, z), 18.4, 1.3);
    }
    s.post(GOLD, o, &[(0.9, 26.), (1.2, 26.8), (0.8, 27.6)], 8);
    for z in [-0.75, 0.75] {
        s.figure(GOLD, Vec2::new(0., z), 27.2, 2.4);
    }
    s.post(GOLD, o, &[(0.1, 28.6), (0.6, 29.2), (0.1, 29.8)], 8);
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let v = Vec3::new(0., a.sin(), a.cos());
        let c = Vec3::new(-0.1, 30.9, 0.);
        s.rod(GOLD, c, c + v * if i % 2 == 0 { 1.1 } else { 0.8 }, 0.07);
    }
}
