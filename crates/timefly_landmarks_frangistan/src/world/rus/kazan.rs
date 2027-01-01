//! The Söyembikä Tower in the Kremlin of Kazan: seven boxes of brick, each smaller than the one below, that
//! lean a little. `+x` is along the wall, east.
use super::*;

const RED: Colour = [176, 96, 74];

pub(super) fn tower(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(FLAGS, [0., 0., 40., 40.], 0., 0.62);
    // Three square floors with a gate through the lowest, on stout corners.
    for z in [-6., 6.] {
        s.block(RED, [0., z, 12., 6.], 0., 14.);
    }
    s.block(RED, [0., 0., 12., 6.2], 8., 14.);
    for x in [-1., 1.] {
        s.light(
            CREAM,
            Vec3::new(6.1 * x, LOW, 0.),
            Vec2::new(x, 0.),
            [6.8, 8.],
            false,
        );
        s.light(
            DARK,
            Vec3::new(6.2 * x, LOW, 0.),
            Vec2::new(x, 0.),
            [5.8, 7.4],
            false,
        );
        for z in [-7.6, -4., 4., 7.6] {
            s.post(RED, Vec2::new(6.2 * x, z), &[(0.7, 0.), (0.7, 13.6)], 8);
        }
    }
    // It leans north-east: nearly two metres at the top.
    let lean = |y: f32| Vec2::new(0.35, -0.94) * 1.9 * (y / 58.);
    let mut lo = 14.;
    for (l, w, high) in [(9.4, 12.6, 9.), (7.4, 9., 7.4)] {
        let c = lean(lo);
        s.block(CREAM, [c.x, c.y, l + 2.6, w + 2.6], lo - 0.4, lo + 0.9);
        s.block(RED, [c.x, c.y, l, w], lo, lo + high);
        for v in SIDES {
            let (half, long) = if v.x != 0. {
                (0.5 * l, w)
            } else {
                (0.5 * w, l)
            };
            for t in bays(long, 3) {
                s.light(
                    CREAM,
                    point(c + half * v + t * v.perp(), lo + 2.),
                    v,
                    [1.5, 0.52 * high],
                    false,
                );
                s.light(
                    DARK,
                    point(c + (half + 0.05) * v + t * v.perp(), lo + 2.2),
                    v,
                    [0.9, 0.44 * high],
                    false,
                );
            }
        }
        lo += high;
    }
    // Then four with eight sides.
    for (r, high) in [(3.7, 6.4), (2.9, 5.2)] {
        let c = lean(lo);
        s.post(
            CREAM,
            c,
            &[(r + 1., lo - 0.3), (r + 1., lo + 0.7), (0., lo + 0.7)],
            8,
        );
        s.post(RED, c, &[(r, lo), (r, lo + high)], 8);
        for i in 0..8 {
            let v = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (i as f32 + 0.5));
            s.light(
                DARK,
                point(c + 0.93 * r * v, lo + 1.5),
                v,
                [0.34 * r, 0.56 * high],
                false,
            );
        }
        lo += high;
    }
    let c = lean(lo);
    s.post(
        CREAM,
        c,
        &[(3.2, lo - 0.2), (3.2, lo + 0.4), (0., lo + 0.4)],
        8,
    );
    s.post(RED, c, &[(2.7, lo), (1.1, lo + 7.)], 8);
    let c = lean(lo + 7.);
    s.post(RED, c, &[(1.1, lo + 6.9), (1.1, lo + 10.)], 8);
    let c = lean(lo + 10.);
    s.post(
        IRON,
        c,
        &[(1.4, lo + 9.9), (0.12, lo + 15.), (0.12, lo + 16.4)],
        8,
    );
    let at = point(c, lo + 16.2);
    match phase {
        "eagle" => {
            s.block(GOLD, [c.x, c.y, 0.3, 0.7], at.y, at.y + 1.2);
            for k in [-1., 1.] {
                s.beam(
                    GOLD,
                    at + Vec3::Y * 0.7,
                    at + Vec3::new(0., 1.3, 1.1 * k),
                    0.26,
                );
                s.beam(
                    GOLD,
                    at + Vec3::Y * 1.1,
                    at + Vec3::new(0., 1.7, 0.4 * k),
                    0.2,
                );
            }
        }
        "star" => {
            for i in 0..5 {
                let v = Vec2::from_angle(
                    std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * i as f32 / 5.,
                );
                let m = at + Vec3::Y * 0.9;
                s.beam([188, 52, 46], m, m + Vec3::new(0., v.y, v.x) * 0.95, 0.3);
            }
        }
        _ => {
            let n = s.steps(9, 6, 4);
            let on = |i: usize| {
                let v = Vec2::from_angle(-3.9 + 4.7 * i as f32 / n as f32);
                at + Vec3::new(0., 0.9 + 0.8 * v.y, 0.8 * v.x)
            };
            for i in 0..n {
                s.beam(GOLD, on(i), on(i + 1), 0.22);
            }
        }
    }
    // The wall of the tsars' yard beside it.
    s.block(WHITE, [0., -14., 1.4, 10.], 0., 4.2);
    s.block(WHITE, [0., 14., 1.4, 10.], 0., 4.2);
}
