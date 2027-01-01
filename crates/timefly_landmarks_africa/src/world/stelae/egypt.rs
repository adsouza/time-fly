//! A temple with too many door plates, and the pyramid that changed its mind.
use super::*;

/// Serabit el-Khadim. The caves are at the `-x` end, and it's grown along `+x` ever since.
pub(super) fn serabit(s: &mut Site) {
    let phase = s.phase.unwrap_or("petrie");
    let red: Colour = [176, 124, 88];
    let high = |p: Vec2| {
        let knoll = 6.5
            * ease(
                1.,
                0.35,
                ((p - Vec2::new(-52., -2.)) / Vec2::new(24., 20.)).length(),
            );
        LOW + 0.3 + knoll * ease(-34., -40., p.x) + 0.5 * slow(p, 0.08) * ease(12., 24., p.y.abs())
    };
    ground(s, [104., 74.], [76, 54], high, |p, _, steep| {
        mix(
            mix(red, [206, 156, 112], 0.5 + 0.7 * slow(p, 0.07)),
            [132, 88, 64],
            1.3 * steep,
        )
    });
    for i in 0..s.steps(40, 24, 10) {
        let p = Vec2::from_angle(TAU * odd(i)) * Vec2::new(82., 56.) * (0.5 + 0.44 * odd(i + 50));
        if p.y.abs() > 13. {
            s.boulder(
                tone(red, (24. * odd(i + 90)) as i32 - 20),
                p,
                high(p),
                0.5 + 1.1 * odd(i + 130),
            );
        }
    }
    let y = LOW + 0.3;
    // Two caves, side by side: one for her, and one for somebody who'd come with her.
    for z in [-5.5, 3.5] {
        s.block(DARK_DOOR, [-37.2, z, 4.4, 2.4], y, y + 2.9);
        s.block([196, 146, 104], [-36.8, z - 1.7, 4.4, 1.], y, y + 3.5);
        s.block([196, 146, 104], [-36.8, z + 1.7, 4.4, 1.], y, y + 3.5);
        s.block([196, 146, 104], [-36.8, z, 4.4, 4.4], y + 2.9, y + 3.9);
    }
    let whole = phase == "rooms";
    let c: Colour = if whole {
        [214, 168, 122]
    } else {
        [186, 138, 100]
    };
    if phase != "caves" {
        for i in 0..11 {
            // Every king wanted a room, so they put it on the front. You go through everybody to get to her.
            let (x, w) = (-29. + 6.4 * i as f32, 9.6 - 0.12 * i as f32);
            let skew = 0.35 * i as f32;
            if whole {
                for side in [-1., 1.] {
                    s.block(c, [x, skew + side * 0.5 * w, 6.4, 0.7], y - 0.3, y + 3.6);
                    s.block(
                        c,
                        [x + 3.2, skew + side * (0.25 * w + 0.45), 0.8, 0.5 * w - 0.9],
                        y - 0.3,
                        y + 4.2,
                    );
                }
                if i % 3 != 1 {
                    s.block(tone(c, 10), [x, skew, 6.4, w + 0.7], y + 3.6, y + 4.1);
                }
                s.block([196, 86, 62], [x + 3.2, skew, 0.9, w], y + 4.1, y + 4.5);
            } else {
                for side in [-1., 1.] {
                    s.broken(
                        c,
                        [x, skew + side * 0.5 * w, 6.2, 0.7],
                        y - 0.2,
                        0.8 + 0.5 * odd(i),
                    );
                }
                s.broken(c, [x + 3.2, skew + 0.32 * w, 0.8, 0.3 * w], y - 0.2, 1.6);
            }
        }
    }
    let posts = match phase {
        "caves" => 9,
        "rooms" => 20,
        _ => 26,
    };
    for i in 0..posts {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let x = if phase == "caves" {
            -29. + 5. * (i / 2) as f32
        } else {
            -28. + 6.1 * (i / 2) as f32
        };
        let off = if phase == "caves" {
            3.4
        } else {
            8. + 3. * odd(i)
        };
        let p = Vec2::new(
            x,
            side * off
                + if phase == "caves" {
                    0.
                } else {
                    0.055 * (x + 29.)
                },
        );
        let turn = 0.2 * (odd(i + 7) - 0.5);
        stela(
            s,
            tone([206, 156, 112], (20. * odd(i + 3)) as i32 - 10),
            p,
            turn,
            high(p),
            [0.9, 1.9 + 0.9 * odd(i + 11)],
        );
    }
    match phase {
        "caves" => folk(s, &[(-20., 0.), (-16., 1.), (-6., -2.), (4., 6.)], y),
        "rooms" => {
            folk(s, &[(44., 4.), (47., 5.), (50., 3.), (46., 8.)], y);
            // Somebody in the queue is scratching something on a small sphinx. It's his ABC.
            s.block([196, 142, 102], [49., 9.5, 0.9, 0.4], y, y + 0.42);
            s.boulder([196, 142, 102], Vec2::new(49.5, 9.5), y + 0.36, 0.22);
        }
        _ => {
            for (x, z) in [(34., 22.), (40., 24.), (46., 22.)] {
                let p = Vec2::new(x, z);
                tent(s, [226, 218, 196], p, high(p));
            }
            folk(s, &[(36., 17.), (12., 2.), (-8., 1.), (20., 12.)], y);
        }
    }
}

const BEND: f32 = 47.;
const TOP: f32 = 104.7;
const LOWER: f32 = 94.7;
const UPPER: f32 = 61.5;

/// The Bent Pyramid. It starts off very sure of itself.
pub(super) fn bent(s: &mut Site) {
    let phase = s.phase.unwrap_or("bats");
    let y = LOW;
    let pale: Colour = if phase == "bats" {
        [206, 180, 138]
    } else {
        [236, 228, 208]
    };
    ground(
        s,
        [192., 192.],
        [64, 64],
        |p| LOW * 0.9 + 0.2 * (1. + slow(p, 0.05)),
        |p, _, _| sandy(p),
    );
    let wide = |h: f32| LOWER + (UPPER - LOWER) * h / BEND;
    let rows = s.steps(12, 8, 4);
    if phase == "ramp" {
        let to = 41.;
        s.taper(
            pale,
            [0., 0., 2. * LOWER, 2. * LOWER],
            y,
            y + to,
            [2. * wide(to); 2],
        );
        s.taper(
            tone(pale, -22),
            [-9., -6., 92., 84.],
            y + to,
            y + to + 4.,
            [88., 80.],
        );
        ramp(s, y, to);
        return;
    }
    // Courses, so that you can see somebody counted.
    for i in 0..rows {
        let [a, b] = [i, i + 1].map(|k| BEND * k as f32 / rows as f32);
        let c = tone(pale, [0, -7, -3][i % 3]);
        s.taper(
            c,
            [0., 0., 2. * wide(a), 2. * wide(a)],
            y + a,
            y + b,
            [2. * wide(b); 2],
        );
    }
    let n = s.steps(9, 6, 3);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| k as f32 / n as f32);
        let at = |t: f32| 2. * UPPER * (1. - t);
        let c = tone(pale, [-4, 2, -8][i % 3]);
        let [lo, hi] = [a, b].map(|t| y + BEND + (TOP - BEND) * t);
        s.taper(c, [0., 0., at(a), at(a)], lo, hi, [at(b).max(0.4); 2]);
    }
    // A small one next door, for his other self.
    let [small, h] = if phase == "bats" {
        [50., 19.]
    } else {
        [53., 26.]
    };
    s.taper(
        tone(pale, -12),
        [0., 149., small, small],
        y,
        y + h,
        [if phase == "bats" { 11. } else { 0.4 }; 2],
    );
    pane(
        s,
        DARK_DOOR,
        Vec3::new(0., y + 12., -wide(12.) + 0.1),
        -Vec2::Y,
        [1.6, 1.8],
    );
    if phase == "bats" {
        // Somebody's had the corners. They started at the bottom, and then they looked up.
        for i in 0..s.steps(36, 22, 8) {
            let k = i % 4;
            let v = Vec2::from_angle(0.25 * PI + 0.5 * PI * k as f32) * 2_f32.sqrt();
            let d = LOWER - 1. - 7. * odd(i) * odd(i + 9);
            let slide = Vec2::new(-v.y, v.x) * 13. * (odd(i + 50) - 0.5);
            let p = v * d + slide;
            s.boulder([172, 142, 104], p, y - 0.2, 1.2 + 1.8 * odd(i + 90));
        }
        steps_up(s, y, wide(12.));
        folk(
            s,
            &[
                (2., -112.),
                (4., -113.),
                (7., -109.),
                (0., -100.),
                (-6., -116.),
            ],
            y + 0.3,
        );
    } else {
        wall_round(s, y);
        folk(s, &[(20., -112.), (22., -113.), (24., -112.)], y + 0.3);
    }
}

/// The wooden stair up to the door, twelve metres up, and a rail to hold.
fn steps_up(s: &mut Site, y: f32, face: f32) {
    let foot = -LOWER - 7.;
    for i in 0..s.steps(20, 10, 5) {
        let n = s.steps(20, 10, 5) as f32;
        let t = (i as f32 + 0.5) / n;
        let z = foot + (-face - foot) * t;
        let d = (-face - foot) / n;
        s.block(OAK, [0., z, 2., d], y + 12. * t - 0.3, y + 12. * t);
    }
    for x in [-1., 1.] {
        s.rod(
            OAK,
            Vec3::new(x, y + 1., foot),
            Vec3::new(x, y + 13., -face),
            0.07,
        );
    }
}

fn wall_round(s: &mut Site, y: f32) {
    let c: Colour = [222, 208, 180];
    for d in [-1., 1.] {
        s.block(c, [0., 112. * d, 226., 2.], y - 0.4, y + 2.4);
        s.block(c, [112. * d, 0., 2., 222.], y - 0.4, y + 2.4);
    }
}

/// How you'd do it, if you'd got twenty years and a lot of friends.
fn ramp(s: &mut Site, y: f32, to: f32) {
    let c: Colour = [172, 142, 104];
    let n = s.steps(16, 10, 5);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let z = 166. + (72. - 166.) * t;
        s.block(
            c,
            [22., z, 15., 94. / n as f32],
            y - 0.3,
            y + 0.96 * to * t + 0.3,
        );
    }
    if s.near() {
        for i in 0..5 {
            let t = 0.14 + 0.17 * i as f32;
            let (z, h) = (166. - 94. * t, y + 0.96 * to * t + 1.4);
            s.block([236, 228, 208], [22., z, 1.5, 2.2], h, h + 1.3);
            let all = [
                (21.4, z - 3.),
                (22.6, z - 3.4),
                (21.4, z - 4.6),
                (22.6, z - 5.),
            ];
            folk(s, &all, h + 0.8);
        }
    }
    // He's standing back to look at it. He's got his head on one side.
    folk(s, &[(64., 132.), (66., 133.)], y + 0.3);
}
