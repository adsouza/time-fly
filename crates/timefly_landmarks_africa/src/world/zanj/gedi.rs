//! Gedi, a Swahili town of coral stone that nobody lives in, with the forest grown up through it: its
//! great mosque, a tomb with a pillar, and the palace with its pointed gate.
//!
//! `+x` is east, `+z` south.
use super::*;

/// The palace's walls: courts in front, then rooms one behind another.
const PALACE: [&[[f32; 2]]; 7] = [
    &[
        [-40., 28.],
        [-40., -6.],
        [-8., -6.],
        [-8., 28.],
        [-22., 28.],
    ],
    &[[-26., 28.], [-40., 28.]],
    &[[-40., 14.], [-27., 14.]],
    &[[-23., 14.], [-8., 14.]],
    &[[-40., 6.], [-33., 6.]],
    &[[-30., 6.], [-8., 6.]],
    &[[-24., 6.], [-24., -6.]],
];
/// Houses with their courts.
const HOUSES: [[f32; 4]; 4] = [
    [8., 20., 14., 12.],
    [26., 24., 12., 14.],
    [30., 4., 12., 10.],
    [-18., 38., 18., 8.],
];

pub(super) fn town(s: &mut Site) {
    let whole = s.phase == Some("built");
    let c = if whole { LIME } else { CORAL };
    s.with_finish(Finish::Plaster, |s| {
        mosque(s, whole);
        for (i, line) in PALACE.iter().enumerate() {
            if whole {
                wall(s, c, line, [0., 3.4], 0.6);
            } else {
                worn(s, c, line, if i == 0 { 3.2 } else { 2.4 }, 0.6);
            }
        }
        gate(s, c, Vec2::new(-24., 28.));
        for (i, r) in HOUSES.into_iter().enumerate() {
            house(s, r, whole, i);
        }
        if whole {
            s.block(c, [-24., 0., 31., 11.4], 3.4, 3.8);
        }
        tomb(s, c, Vec2::new(6., 4.));
        well(s, c, Vec2::new(-1., -12.));
    });
    wood(s);
}

/// Pillars in three rows under a flat roof, and a niche in the north wall.
fn mosque(s: &mut Site, whole: bool) {
    let c = if whole { LIME } else { CORAL };
    let (x, z) = (14., -20.);
    let [l, w] = [22., 14.];
    let (a, b, n, f) = (x - 0.5 * l, x + 0.5 * l, z - 0.5 * w, z + 0.5 * w);
    s.block(c, [x, z, l + 1.2, w + 1.2], 0., LOW);
    let sides: [&[[f32; 2]]; 4] = [
        &[[a, n], [b, n]],
        &[[a, f], [a, z - 1.], [a, n]],
        &[[b, f], [b, z + 1.2]],
        &[[b, z - 1.2], [b, n]],
    ];
    for line in sides {
        if whole {
            wall(s, c, line, [0., 4.2], 0.55);
        } else {
            worn(s, c, line, 3., 0.55);
        }
    }
    for i in 0..3 {
        let at = a + l * (i as f32 + 0.5) / 3.;
        for side in [-1., 1.] {
            s.block(
                c,
                [at + side * 0.5 * (l / 3. - 0.8), f, l / 3. - 2., 0.55],
                0.,
                if whole { 4.2 } else { 2.1 },
            );
        }
    }
    for i in 0..6 {
        for k in 0..3 {
            let p = [x + 3.4 * (i as f32 - 2.5), z + 3.6 * (k as f32 - 1.)];
            let h = if whole {
                3.9
            } else {
                0.9 + 0.9 * spread(i * 3 + k)
            };
            s.block(c, [p[0], p[1], 0.7, 0.7], LOW, h);
        }
    }
    s.panel(DUSK, Vec2::new(x, n + 0.3), Vec2::Y, [1.3, 2.3], LOW);
    if whole {
        s.block(c, [x, z, l + 0.8, w + 0.8], 4.2, 4.65);
    }
}

/// The pointed arch people have their picture taken in.
fn gate(s: &mut Site, c: Colour, p: Vec2) {
    s.bay(c, p, 0., [2.2, 3.1, 4.3], [2.4, 0.8], true);
}

fn house(s: &mut Site, [x, z, l, w]: [f32; 4], whole: bool, i: usize) {
    let c = if whole { LIME } else { CORAL };
    let (a, b, n, f) = (x - 0.5 * l, x + 0.5 * l, z - 0.5 * w, z + 0.5 * w);
    let lines: [&[[f32; 2]]; 3] = [
        &[[x + 0.8, f], [b, f], [b, n], [a, n], [a, f], [x - 0.8, f]],
        &[[a, z], [x - 0.7, z]],
        &[[x + 0.7, z], [b, z]],
    ];
    for line in lines {
        if whole {
            wall(s, c, line, [0., 3.2], 0.5);
        } else {
            worn(s, c, line, 2.2, 0.5);
        }
    }
    if whole {
        s.block(c, [x, z - 0.25 * w, l + 0.4, 0.5 * w + 0.4], 3.2, 3.6);
    } else if i == 1 {
        // A fig grows on a wall with its roots down both sides.
        giant(s, Vec2::new(b, z), 0., 15.);
    }
}

/// A tomb with panels on its walls and a tall pillar with six sides.
fn tomb(s: &mut Site, c: Colour, p: Vec2) {
    s.block(c, [p.x, p.y, 4.6, 3.4], 0., 1.5);
    s.block(c, [p.x, p.y, 4.9, 3.7], 1.5, 1.7);
    s.post(
        c,
        p + Vec2::X * 1.6,
        &[(0.42, 1.6), (0.36, 5.6), (0.44, 5.7), (0., 6.1)],
        6,
    );
    if s.near() {
        for k in 0..3 {
            let at = Vec3::new(p.x + 1.4 * (k as f32 - 1.), 0.45, p.y + 1.7);
            pane(s, DUSK, at, Vec2::Y, [0.8, 0.8]);
        }
    }
}

fn well(s: &mut Site, c: Colour, p: Vec2) {
    for i in 0..8 {
        let (a, b) = (p + radial(i, 8) * 1.2, p + radial(i + 1, 8) * 1.2);
        segment(&mut s.m, c, a, b, 0., 0.9, 0.35);
    }
}

/// Few trees while people lived here, a forest after.
fn wood(s: &mut Site) {
    let stage = s.phase;
    if stage == Some("built") {
        for i in 0..14 {
            let at = Vec2::new(-1. + 6. * spread(i * 3), 36. - 64. * spread(i * 7 + 1));
            if i < 5 {
                palm(s, at + Vec2::new(-2., 0.), 8. + 3. * spread(i));
            }
            let p = Vec2::from_angle(0.9 * i as f32 + 0.3) * Vec2::new(43., 43.);
            let peak = 3. + spread(i);
            hut(s, [MUD, STRAW], p, 0., [2., 1.7, peak]);
        }
        return;
    }
    let n = if stage == Some("lost") { 46 } else { 30 };
    for i in 0..n {
        let r = if stage == Some("lost") {
            0.18 + 0.82 * spread(i * 5)
        } else {
            0.86 + 0.14 * spread(i * 5)
        };
        let p = Vec2::from_angle(2.4 * i as f32) * 43. * r;
        giant(s, p, 0., 12. + 9. * spread(i * 3 + 1));
    }
    baobab(s, point(Vec2::new(36., -34.), 0.), 16., 2.2, true);
}
