//! The viaduct over the Kalte Rinne, the biggest on the Semmering line: two rows of arches, one on the
//! other, bent round a curve. `+x` is north and `+z` east. The model's zero is in the gully's bottom.
use super::*;

const STONE: Colour = [186, 174, 150];
const BRICK: Colour = [166, 104, 80];
const TOP: f32 = 46.;
const MID: f32 = 21.;
/// The line's middle, from the mapped bridge.
const LINE: [[f32; 2]; 6] = [
    [-76., -14.],
    [-36., -17.],
    [3., -10.],
    [41., 4.],
    [67., 20.],
    [97., 48.],
];

/// The point `t` metres along the line, and which way it runs there.
fn along(t: f32) -> (Vec2, f32) {
    let mut left = t;
    let mut last = (Vec2::from(LINE[0]), 0.);
    for w in LINE.windows(2) {
        let [a, b] = [Vec2::from(w[0]), Vec2::from(w[1])];
        let long = a.distance(b);
        last = (b, (b - a).to_angle());
        if left <= long {
            return (a.lerp(b, left / long), last.1);
        }
        left -= long;
    }
    last
}

fn length() -> f32 {
    LINE.windows(2)
        .map(|w| Vec2::from(w[0]).distance(Vec2::from(w[1])))
        .sum()
}

pub(super) fn viaduct(s: &mut Site) {
    let long = length();
    let wired = s.phase == Some("now");
    s.with_finish(Finish::Stone, |s| {
        // Ten arches above and five under them, in the middle.
        let step = long / 10.;
        for i in 0..10 {
            let (a, _) = along(step * i as f32);
            let (b, _) = along(step * (i + 1) as f32);
            let mid = 0.5 * (a + b);
            let wide = step * 0.74;
            let far = (b - a).length();
            s.placed(mid, (b - a).to_angle(), |s| {
                s.bay(
                    BRICK,
                    Vec2::ZERO,
                    MID + 1.2,
                    [wide, TOP - 2.2, TOP],
                    [far - wide + 0.5, 6.],
                    false,
                );
                s.block(STONE, [0., 0., far + 0.6, 7.2], TOP, TOP + 0.6);
                for side in [-1., 1.] {
                    s.block(
                        STONE,
                        [0., side * 3.4, far + 0.5, 0.5],
                        TOP + 0.6,
                        TOP + 1.7,
                    );
                }
                rails(s, far);
            });
            pier(s, a, i);
            let deep = [-24., -18., -9., -3., -2., -3., -8., -16., -22., -26.][i];
            if (3..=7).contains(&i) {
                s.placed(mid, (b - a).to_angle(), |s| {
                    let shape = [wide - 1., MID - 2., MID + 0.6];
                    s.bay(
                        BRICK,
                        Vec2::ZERO,
                        deep,
                        shape,
                        [far - wide + 1.5, 7.6],
                        false,
                    );
                    s.block(STONE, [0., 0., far + 0.8, 8.6], MID + 0.6, MID + 1.3);
                });
            } else {
                s.placed(mid, (b - a).to_angle(), |s| {
                    s.block(STONE, [0., 0., far + 0.6, 7.6], deep - 10., MID + 1.3);
                });
            }
        }
        let (end, _) = along(long);
        pier(s, end, 10);
    });
    if wired {
        wires(s, long);
    } else {
        train(s, long);
    }
}

fn pier(s: &mut Site, p: Vec2, i: usize) {
    let (_, yaw) = along(length() * i as f32 / 10.);
    s.placed(p, yaw, |s| {
        s.taper(STONE, [0., 0., 5.4, 10.4], -28., MID + 1., [4.6, 8.8]);
        s.taper(STONE, [0., 0., 4.4, 8.4], MID + 1., TOP, [3.6, 7.4]);
    });
}

fn rails(s: &mut Site, far: f32) {
    s.block(
        [128, 120, 110],
        [0., 0., far + 0.5, 6.2],
        TOP + 0.6,
        TOP + 0.9,
    );
    if s.near() {
        for z in [-2.5, -1., 1., 2.5] {
            s.block(
                [92, 78, 70],
                [0., z, far + 0.3, 0.12],
                TOP + 0.9,
                TOP + 1.06,
            );
        }
    }
}

/// Electric since 1959: masts and a wire over each track.
fn wires(s: &mut Site, long: f32) {
    let c = [96, 108, 104];
    for i in 0..5 {
        let (a, yaw) = along(long * (i as f32 + 0.5) / 5.);
        let out = Vec2::from_angle(yaw).perp();
        for side in [-1., 1.] {
            let p = a + out * side * 3.3;
            s.beam(c, point(p, TOP + 0.6), point(p, TOP + 7.6), 0.13);
            s.beam(
                c,
                point(p, TOP + 6.8),
                point(a + out * side * 1.6, TOP + 6.8),
                0.07,
            );
        }
    }
    if s.near() {
        // The wires bend at the corners of the line, so that no gap opens there.
        let n = LINE.len();
        for side in [-1., 1.] {
            let at = |i: usize| {
                let [a, b] = [LINE[i.saturating_sub(1)], LINE[(i + 1).min(n - 1)]];
                let out = (Vec2::from(b) - Vec2::from(a)).normalize().perp();
                point(Vec2::from(LINE[i]) + out * side * 1.75, TOP + 6.2)
            };
            for i in 1..n {
                s.rod(DARK, at(i - 1), at(i), 0.03);
            }
        }
    }
}

/// One of Engerth's engines with a few coaches, steaming up to the pass at the pace of a bicycle.
fn train(s: &mut Site, long: f32) {
    let y = TOP + 1.2;
    for i in 0..5 {
        let (p, yaw) = along(0.34 * long + 9.4 * i as f32);
        let p = p + Vec2::from_angle(yaw).perp() * 1.75;
        s.placed(p, yaw, |s| {
            s.block(DARK, [0., 0., 8., 2.2], y - 0.1, y + 0.8);
            if i == 4 {
                s.beam(
                    [58, 84, 66],
                    Vec3::new(-2., y + 1.7, 0.),
                    Vec3::new(3.6, y + 1.7, 0.),
                    0.8,
                );
                s.block([58, 84, 66], [-2.8, 0., 2., 2.4], y + 0.8, y + 3.2);
                let p = Vec2::new(3., 0.);
                s.post(
                    DARK,
                    p,
                    &[(0.24, y + 2.2), (0.3, y + 3.6), (0.6, y + 4.4)],
                    8,
                );
            } else {
                s.block([150, 78, 58], [0., 0., 8., 2.5], y + 0.8, y + 2.9);
                s.block(DARK, [0., 0., 8.3, 2.8], y + 2.9, y + 3.2);
                for side in [-1., 1.] {
                    let ends = [-3.6, 3.6].map(|x| Vec2::new(x, side * 1.26));
                    panes(s, ends, Vec2::new(0., side), &[[y + 1.7, 0.8]], 5, 0.8);
                }
            }
        });
    }
    let (p, _) = along(0.34 * long + 40.);
    smoke(s, [206, 204, 200], point(p, y + 4.6), 9.);
}
