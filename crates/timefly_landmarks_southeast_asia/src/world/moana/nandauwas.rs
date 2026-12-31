//! Nandauwas, in Nan Madol: walls of stone logs, laid like firewood, standing in a lagoon. `-x` is the way in.
use super::*;

const L: [f32; 2] = [64., 54.];

pub(super) fn tomb(s: &mut Site) {
    let phase = s.phase.unwrap_or("green");
    let new = phase == "kings";
    s.polygon([104, 128, 116], &shore([52., 45.], 1.), -8., LOW);
    s.block(BASALT, [0., 0., L[0] + 5., L[1] + 5.], -8., 1.1);
    s.block(CORAL, [0., 0., L[0] + 2., L[1] + 2.], 1., 1.5);
    let worn = if new { 0. } else { 1. };
    // The outside wall goes up at the corners, like the ends of a boat.
    logs(s, L, 3.4, [6.4 - 0.5 * worn, 1.8 - 0.4 * worn], worn);
    logs(s, [34., 27.], 2.4, [3.6 - 0.5 * worn, 0.6], worn);
    // The tomb in the middle: a box of logs with a lid of the biggest ones.
    s.block(BASALT, [0., 0., 8.6, 6.8], 1.4, 3.1);
    for i in 0..7 {
        let x = -3.6 + 1.2 * i as f32;
        s.beam(
            tone(BASALT, 14 - 7 * (i % 3)),
            Vec3::new(x, 3.4, -4.),
            Vec3::new(x, 3.4, 4.),
            0.9,
        );
    }
    pane(s, DARK, Vec3::new(-4.32, 1.5, 0.), Vec2::NEG_X, [1.3, 1.3]);
    match phase {
        "kings" => {
            for (x, z, l) in [(-43., 7., 9.), (-44., -8., 7.), (-48., 14., 8.)] {
                s.placed(Vec2::new(x, z), 0.4, |s| canoe(s, l, LOW, true));
            }
            folk(
                s,
                &[
                    (-36., 1.),
                    (-37., -1.),
                    (-25., 6.),
                    (-22., -4.),
                    (-24., 9.),
                    (-6., 1.),
                ],
                1.5,
            );
        }
        _ => {
            let n = if phase == "left" { 24 } else { 13 };
            for i in 0..n {
                let a = TAU * odd(i);
                let r = 0.62 + 0.24 * odd(i + 40);
                let p = Vec2::new(0.5 * L[0] * a.cos() * r, 0.5 * L[1] * a.sin() * r);
                if i % 3 == 0 {
                    palm(s, p, 1.4, 8. + 4. * odd(i + 9));
                } else {
                    s.boulder(LEAF, p, 1.3, 1.1 + 0.9 * odd(i + 3));
                }
            }
            if phase == "green" {
                folk(s, &[(-36., 1.), (-35., -1.), (-25., 2.)], 1.5);
                s.placed(Vec2::new(-43., 5.), 1.2, |s| canoe(s, 5., LOW, false));
            }
        }
    }
}

/// A wall round `[l, w]`, in courses: long logs along, then short ones across with their ends showing.
/// `[high, more]` is how high, and how much more at the corners.
fn logs(s: &mut Site, [l, w]: [f32; 2], t: f32, [high, more]: [f32; 2], worn: f32) {
    let courses = s.steps(8, 5, 3);
    for (k, (at, turn, long)) in [
        (Vec2::new(0., -0.5 * w), 0., l),
        (Vec2::new(0., 0.5 * w), PI, l),
        (Vec2::new(-0.5 * l, 0.), -0.5 * PI, w),
        (Vec2::new(0.5 * l, 0.), 0.5 * PI, w),
    ]
    .into_iter()
    .enumerate()
    {
        s.placed(at, turn, |s| {
            let gate = if k == 2 { 2.4 } else { 0. };
            let n = 6;
            for i in 0..n {
                let mid = long * ((i as f32 + 0.5) / n as f32 - 0.5);
                let out = (2. * mid / long).abs();
                let top = high + more * out.powi(3) - worn * 1.2 * odd(i + 11 * k) * (1. - out);
                let [mut a, mut b] = [mid - 0.5 * long / n as f32, mid + 0.5 * long / n as f32];
                if gate > 0. && i == n / 2 - 1 {
                    b = -gate;
                }
                if gate > 0. && i == n / 2 {
                    a = gate;
                }
                if i == 0 {
                    a -= 0.5 * t;
                }
                if i == n - 1 {
                    b += 0.5 * t;
                }
                let h = top / courses as f32;
                for j in 0..courses {
                    let along = j % 2 == 0;
                    let c = tone(
                        BASALT,
                        if along { 12 } else { -10 } + 5 * ((i + j) % 3) as i32,
                    );
                    let d = if along { t - 0.5 } else { t };
                    s.block(
                        c,
                        [0.5 * (a + b), 0., b - a, d],
                        1.4 + h * j as f32,
                        1.4 + h * (j + 1) as f32,
                    );
                    if !along && s.near() {
                        // The ends of the cross logs, with a dark gap by each.
                        let m = ((b - a) / 1.1) as usize;
                        for q in 0..m {
                            let x = a + (b - a) * (q as f32 + 0.5) / m as f32;
                            for side in [-1., 1.] {
                                pane(
                                    s,
                                    [52, 50, 52],
                                    Vec3::new(x, 1.45 + h * j as f32, side * 0.5 * d),
                                    Vec2::new(0., side),
                                    [0.16, 0.86 * h],
                                );
                            }
                        }
                    }
                }
            }
        });
    }
}
