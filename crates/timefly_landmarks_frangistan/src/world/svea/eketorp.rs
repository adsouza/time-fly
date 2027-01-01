//! Eketorp, a village inside a round wall on the flat end of Öland. People lived in it, went away for five
//! hundred years, and came back. `+x` is east.
use super::*;

const LIME: Colour = [204, 196, 178];
const REED: Colour = [170, 152, 108];

pub(super) fn fort(s: &mut Site) {
    match s.phase {
        Some("first") => {
            ring(s, 28.5, [3.6, 4.4], true);
            folk(s, &[(2., 3.), (3., 4.), (-34., 1.)], 0.62);
        }
        Some("village") => {
            ring(s, 40., [4.6, 4.8], true);
            for i in 0..19 {
                house(s, i, 19, true);
            }
            block(s, true);
            folk(
                s,
                &[
                    (20., 2.),
                    (21., 4.),
                    (-18., -10.),
                    (-46., 2.),
                    (4., 20.),
                    (14., -16.),
                ],
                0.62,
            );
        }
        Some("garrison") => {
            ring(s, 40., [4.6, 4.8], true);
            ring(s, 50., [1.8, 2.2], false);
            for i in 0..19 {
                if i % 3 != 2 {
                    house(s, i, 19, true);
                }
            }
            s.block(LIME, [0., 0., 3., 3.], 0., 1.5);
            s.ring(LIME, Vec2::new(10., 8.), [1.2, 1.8], 0., 1.3);
            folk(
                s,
                &[
                    (20., 2.),
                    (21., 4.),
                    (22., 2.6),
                    (-18., -10.),
                    (-46., 2.),
                    (4., 20.),
                ],
                0.62,
            );
        }
        Some("ruin" | "empty") => {
            fallen(s);
            flock(
                s,
                &[
                    (8., 6.),
                    (11., 8.),
                    (6., 10.),
                    (-12., -9.),
                    (-15., -6.),
                    (54., 10.),
                ],
            );
        }
        _ => {
            ring(s, 40., [4.6, 4.8], true);
            ring(s, 50., [1.8, 1.2], false);
            for i in 0..19 {
                house(s, i, 19, (7..14).contains(&i));
            }
            block(s, false);
            flock(s, &[(16., -6.), (18., -8.), (14., -10.)]);
            folk(
                s,
                &[
                    (20., 2.),
                    (21., 4.),
                    (22., 2.6),
                    (18., 3.),
                    (-46., 2.),
                    (-48., 3.),
                    (4., 20.),
                ],
                0.62,
            );
        }
    }
}

/// A wall of flat stones with nothing between them: its middle line, how thick and how high it is, and
/// whether it has teeth. The gates are at the south, the north and the west.
fn ring(s: &mut Site, r: f32, [thick, high]: [f32; 2], teeth: bool) {
    let n = s.steps(48, 32, 20);
    let gates: &[f32] = if r > 30. {
        &[0.5 * PI, PI, 1.5 * PI]
    } else {
        &[PI]
    };
    s.with_finish(Finish::Stone, |s| {
        for i in 0..n {
            let a = 2. * PI * (i as f32 + 0.5) / n as f32;
            let gate = gates
                .iter()
                .any(|g| (a - g).abs() * r < 0.5 * (2. * PI * r / n as f32) + 0.6);
            let v = Vec2::from_angle(a);
            let l = 2. * PI * (r + 0.5 * thick) / n as f32 + 0.1;
            s.placed(r * v, facing(v), |s| {
                if gate {
                    if teeth {
                        s.block(OAK, [0., 0., l, thick + 0.4], high - 1.2, high - 0.7);
                        s.block(LIME, [0., 0., l, thick], high - 0.8, high);
                    }
                    return;
                }
                s.block(LIME, [0., 0., l, thick], 0., high);
                if teeth && s.near() {
                    for x in [-0.25, 0.25] {
                        s.block(
                            LIME,
                            [x * l, 0.5 * thick - 0.4, 0.28 * l, 0.8],
                            high - 0.05,
                            high + 1.,
                        );
                    }
                }
            });
        }
    });
}

/// One of the houses that stand like slices of cake with their backs to the wall.
fn house(s: &mut Site, i: usize, n: usize, whole: bool) {
    let a = 2. * PI * (i as f32 + 0.5) / n as f32;
    if [0.5 * PI, PI, 1.5 * PI]
        .iter()
        .any(|g| (a - g).abs() < 0.11)
    {
        return;
    }
    let v = Vec2::from_angle(a);
    s.placed(30.4 * v, a, |s| {
        let [l, w] = [13.6, 6.6];
        if !whole {
            footing(s, [0., 0., l, w]);
            return;
        }
        s.block(LIME, [0., 0., l, w], 0., 1.9);
        s.gabled(LOG, [0., 0., l - 0.6, w - 1.], [1.8, 5.]);
        s.ridged(
            if i.is_multiple_of(4) { GRASS } else { REED },
            [0., 0., l + 0.4, w + 0.5],
            1.8,
            3.7,
        );
        s.square_pane(
            OAK,
            Vec3::new(-0.5 * l - 0.04, 0.6, 0.),
            Vec2::NEG_X,
            [1.3, 1.9],
        );
    });
}

/// Where a wall was: a low line of stones round an oblong.
fn footing(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    for side in [-0.5, 0.5] {
        s.block(LIME, [x, z + side * (w - 0.8), l, 0.8], 0., 1.);
        s.block(LIME, [x + side * (l - 0.8), z, 0.8, w], 0., 1.);
    }
}

/// The houses back to back in the middle.
fn block(s: &mut Site, whole: bool) {
    for i in 0..5 {
        for (side, x) in [(-1., -1.), (1., -1.)] {
            let c = [x + 6.9 * side, -13. + 6.4 * i as f32, 12.6, 5.8];
            if !whole {
                footing(s, c);
                continue;
            }
            s.block(LIME, c, 0., 1.9);
            s.gabled(LOG, [c[0], c[1], 12., 5.], [1.8, 4.6]);
            s.ridged(REED, [c[0], c[1], 13., 6.2], 1.8, 3.4);
        }
    }
}

/// Five hundred years of nobody: a ring of loose stones with grass in it.
fn fallen(s: &mut Site) {
    let n = s.steps(40, 28, 16);
    for i in 0..n {
        let a = 2. * PI * (i as f32 + 0.5) / n as f32;
        let v = Vec2::from_angle(a);
        let h = 1.5 + 0.35 * ((i * 7) % 4) as f32;
        s.placed(40. * v, facing(v), |s| {
            let l = 2. * PI * 44. / n as f32 + 0.6;
            s.taper(LIME, [0., 0., l, 9.], 0., h, [l, 3.]);
        });
    }
    for i in 0..19 {
        if i % 2 == 0 {
            house(s, i, 19, false);
        }
    }
}

fn flock(s: &mut Site, all: &[(f32, f32)]) {
    for (i, &p) in all.iter().enumerate() {
        sheep(s, p.into(), i);
    }
}
