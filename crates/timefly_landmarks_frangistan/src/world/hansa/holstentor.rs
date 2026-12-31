//! The Holsten Gate of Lübeck: two fat round towers that lean toward each other, with a gate between.
//! The side that faced the enemy, `-x`, has walls three and a half metres thick; the side that faced
//! the town is nearly all windows. A second gate stood before it from 1585 to 1853.
use super::*;

/// The gate's middle and the towers' radius.
const AT: f32 = 16.5;
const R: f32 = 6.6;
const APART: f32 = 10.6;
const TOP: f32 = 20.;
const CLAY: Colour = [178, 100, 74];

pub(super) fn gate(s: &mut Site) {
    let new = s.phase == Some("new");
    let outer = s.phase == Some("outer");
    let ground = if s.phase == Some("now") {
        TURF
    } else {
        COBBLES
    };
    s.block(ground, [0., 0., 50., 36.], 0., LOW);
    s.block(FLAGS, [0., 0., 50., 4.6], LOW, LOW + 0.05);
    s.with_finish(Finish::Plaster, |s| {
        for side in [-1., 1.] {
            round_tower(s, side);
        }
        middle(s, new || outer);
        if outer {
            fore_gate(s);
        }
    });
    if s.phase == Some("now") {
        lions(s);
    }
}

fn bands(s: &mut Site, p: Vec2, r: f32) {
    // Two belts of tiles from one mould: lilies, lattice and thistles.
    for y in [6.6, 12.4] {
        s.post(
            CLAY,
            p,
            &[(r + 0.12, y), (r + 0.12, y + 1.3)],
            s.steps(24, 14, 8),
        );
        if s.full() {
            for i in 0..34 {
                let v = radial(i, 34);
                if v.x < 0.5 {
                    let at = point(p + v * (r + 0.14), y + 0.65);
                    s.medal([210, 146, 112], at, v, 0.36);
                }
            }
        }
    }
}

fn round_tower(s: &mut Site, side: f32) {
    let p = Vec2::new(AT - 1., side * APART);
    let n = s.steps(24, 14, 8);
    // Both towers sank into the marsh; the southern one is the worse.
    let lean = if side > 0. { 0.42 } else { 0.2 };
    let q = p - Vec2::Y * side * lean;
    s.post(BRICK, p, &[(R + 0.2, 0.), (R, 3.)], n);
    for i in 0..3 {
        let t = i as f32 / 3.;
        let c = p.lerp(q, t + 0.16);
        s.post(
            BRICK,
            c,
            &[(R, 3. + 17. * t), (R, 3. + 17. * (t + 0.34))],
            n,
        );
    }
    bands(s, p.lerp(q, 0.5), R);
    s.block(BRICK, [AT + 3., p.y, 7.6, 2. * R - 0.4], 0., TOP);
    for (y, h, k, from) in [(8.4, 3., 11, 0.6), (14.2, 4.2, 11, 0.6), (3., 1.2, 5, 0.9)] {
        for i in 0..k {
            let a = PI * (from + (2. - 2. * from) * i as f32 / (k - 1) as f32);
            let v = Vec2::from_angle(a);
            let at = point(p.lerp(q, 0.5) + v * (R + 0.1), y);
            let glass = if i % 3 == 1 { DARK } else { [120, 66, 54] };
            s.light(glass, at, v, [1.1, h], true);
        }
    }
    for (y, h) in [(1.6, 3.4), (8.4, 3.2), (14.2, 4.4)] {
        for u in bays(10.4, 4) {
            let at = Vec3::new(AT + 6.8, y, p.y + u);
            s.light(PLASTER, at, Vec2::X, [1.8, h], true);
            s.light(PANE, at + Vec3::X * 0.06, Vec2::X, [1.3, h - 0.4], true);
        }
    }
    s.post(BLACK_BRICK, q, &[(R + 0.35, TOP), (R + 0.35, TOP + 0.7)], n);
    s.steep(SLATE, q, [R + 0.8, TOP + 0.7, 37.4], n);
    s.post(GOLD, q, &[(0.3, 37.2), (0.3, 38.)], 6);
}

fn middle(s: &mut Site, old: bool) {
    let half = APART - 4.;
    let x = AT + 1.6;
    let l = 10.4;
    if s.near() {
        for side in [-1., 1.] {
            let w = half - 2.;
            s.block(BRICK, [x, side * (2. + 0.5 * w), l, w], 0., 6.4);
        }
        for end in [-1., 1.] {
            s.placed(Vec2::new(x + end * (0.5 * l - 0.5), 0.), 0.5 * PI, |s| {
                s.bay(BRICK, Vec2::ZERO, 0., [3.6, 5.4, 6.4], [0.6, 1.], false);
            });
        }
        s.block(BRICK, [x, 0., l, 2. * half], 6.4, 21.);
    } else {
        s.block(BRICK, [x, 0., l, 2. * half], 0., 21.);
    }
    for (end, out) in [(-1., Vec2::NEG_X), (1., Vec2::X)] {
        let face = x + end * 0.5 * l;
        for (y, h) in [(8.4, 3.), (14.2, 4.4)] {
            for u in bays(9., 5) {
                let at = Vec3::new(face, y, u);
                s.light(DARK, at, out, [1.1, h], true);
            }
        }
        for y in [6.6, 12.4] {
            s.block(CLAY, [face + end * 0.05, 0., 0.3, 2. * half], y, y + 1.3);
        }
        // Gold letters over both arches since 1871.
        if s.phase == Some("now") && s.near() {
            let long = if end > 0. { 2.2 } else { 4. };
            let at = Vec3::new(face, 6.86, 0.);
            let n = if end > 0. { 4 } else { 9 };
            for u in bays(2. * long, n) {
                s.square_pane(GOLD, at + Vec3::new(end * 0.24, 0., u), out, [0.42, 0.72]);
            }
        }
    }
    // The gable, with three small towers on the town's side. The field side lost its own.
    let n = 5;
    for (end, stands) in [(-1., old || s.phase == Some("now")), (1., true)] {
        let face = x + end * (0.5 * l - 0.5);
        if !stands {
            continue;
        }
        for i in 0..n {
            let t = i as f32 / n as f32;
            let w = 2. * half * (1. - 0.86 * t);
            let y = 21. + 9.4 * t;
            s.block(BRICK, [face, 0., 1., w], y, y + 9.4 / n as f32 + 0.5);
            for u in bays(w - 1., (n - i).max(1)) {
                let at = Vec3::new(face + end * 0.5, y + 0.3, u);
                s.light(PLASTER, at, Vec2::new(end, 0.), [0.9, 1.4], true);
            }
        }
        if end > 0. {
            for z in [-half + 1., 0., half - 1.] {
                let lift = if z == 0. { 8. } else { 0. };
                let p = Vec2::new(face, z);
                s.post(BRICK, p, &[(0.8, 21. + lift), (0.8, 24.6 + lift)], 8);
                s.steep(SLATE, p, [1., 24.6 + lift, 28.2 + lift], 8);
            }
        }
    }
    s.taper(SLATE, [x, 0., l - 1., 2. * half], 21., 29.6, [l - 1., 0.3]);
}

/// The gate of 1585, low and full of ornament, joined to the old one by walls.
fn fore_gate(s: &mut Site) {
    let x = -17.;
    for side in [-1., 1.] {
        s.block(BRICK, [x, side * 5.4, 8., 7.2], 0., 8.6);
        s.walling(
            BRICK,
            [Vec2::new(x + 4., side * 6.), Vec2::new(AT - 6., side * 9.)],
            1.,
            [0., 4.6],
        );
        let p = Vec2::new(x, side * 11.4);
        s.post(BRICK, p, &[(3., 0.), (3., 8.6)], s.steps(14, 10, 6));
        s.steep(TILES, p, [3.4, 8.6, 14.], s.steps(14, 10, 6));
    }
    for end in [-1., 1.] {
        s.placed(Vec2::new(x + end * 3.6, 0.), 0.5 * PI, |s| {
            s.bay(SAND, Vec2::ZERO, 0., [3.4, 4.8, 8.6], [0.4, 1.], false);
        });
    }
    s.block(BRICK, [x, 0., 6.4, 3.6], 5.4, 8.6);
    s.block(SAND, [x, 0., 8.6, 18.4], 8.6, 9.2);
    let n = 4;
    for end in [-1., 1.] {
        let face = x + end * 3.7;
        for i in 0..n {
            let w = 15. - 3.7 * i as f32;
            let y = 9.2 + 2. * i as f32;
            s.block(BRICK, [face, 0., 0.8, w], y, y + 1.7);
            s.block(SAND, [face, 0., 1.1, w + 0.5], y + 1.7, y + 2.);
            for u in bays(w - 1., n - i) {
                let at = Vec3::new(face + end * 0.4, y + 0.3, u);
                s.square_pane(PANE, at, Vec2::new(end, 0.), [0.9, 1.1]);
            }
        }
    }
    s.taper(TILES, [x, 0., 7., 15.], 9.2, 16., [7., 0.3]);
}

/// Two iron lions lie before the gate, one awake and one asleep.
fn lions(s: &mut Site) {
    const IRON: Colour = [84, 88, 84];
    for side in [-1., 1.] {
        let z = side * 5.4;
        s.block(SAND, [4., z, 3.4, 1.6], 0., 1.5);
        let at = |x: f32, y: f32| Vec3::new(4. + x, y, z);
        s.beam(IRON, at(1.1, 2.), at(-0.7, 2.1), 0.42);
        let up = if side > 0. { 0.7 } else { 0. };
        s.beam(IRON, at(-0.8, 2.1), at(-1.1, 2.2 + up), 0.46);
        s.beam(IRON, at(-0.7, 1.7), at(-1.6, 1.62), 0.16);
    }
}
