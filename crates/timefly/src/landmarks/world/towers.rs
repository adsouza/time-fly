//! Broadcast structures. Keep the skyline open between the legs, even in the far model.
use super::*;

pub(super) fn sutro_tower(s: &mut Site) {
    let levels = [
        (34., 0.),
        (26., 45.),
        (19., 91.),
        (16., 138.),
        (18., 184.),
        (27., 227.),
    ];
    for i in 0..3 {
        let leg = |j, (r, y)| point(radial(j, 3) * r, y);
        for (k, ab) in levels.windows(2).enumerate() {
            let (a, b) = (leg(i, ab[0]), leg(i, ab[1]));
            let (c, d) = (leg(i + 1, ab[0]), leg(i + 1, ab[1]));
            let paint = if k % 2 == 0 { RED } else { WHITE };
            s.beam(paint, a, b, 2.4);
            s.beam(paint, b, d, 1.8);
            if s.near() {
                s.rod(paint, a, d, 0.62);
                s.rod(paint, c, b, 0.62);
            }
            if s.full() {
                s.rod(WHITE, a.lerp(b, 0.5), c.lerp(d, 0.5), 0.45);
            }
        }
        let base = leg(i, levels[5]);
        for j in 0..7 {
            let v = Vec3::Y * (71. / 7.);
            s.beam(
                if j % 2 == 0 { RED } else { WHITE },
                base + v * j as f32,
                base + v * (j + 1) as f32,
                1.5 - 0.12 * j as f32,
            );
        }
    }
}
pub(super) fn canton_tower(s: &mut Site) {
    // Straight members between elliptical rings rotated relative to one another.
    let n = s.steps(24, 16, 10);
    let node = |i, t: f32| {
        let a = TAU * i as f32 / n as f32;
        let p = Vec2::from_angle(a) * Vec2::new(40., 29.);
        let q = Vec2::from_angle(a + 2.42) * Vec2::new(26., 20.);
        point(p.lerp(q, t), 454. * t)
    };
    s.turn(
        GLASS,
        [0., 0.],
        &[(10., 0.), (9., 315.), (14., 380.), (20., 433.), (18., 451.)],
    );
    for i in 0..n {
        s.beam(WHITE, node(i, 0.), node(i, 1.), 1.);
        let rows = s.steps(44, 19, 7);
        for j in 0..=rows {
            let t = j as f32 / rows as f32;
            s.rod(METAL, node(i, t), node(i + 1, t), 0.62);
            if s.full() && j > 0 {
                s.rod(METAL, node(i, t), node(i + 1, t - 1. / rows as f32), 0.32);
            }
        }
    }
    s.turn(
        METAL,
        [0., 0.],
        &[(22., 449.), (23., 454.), (5., 455.), (3., 516.), (1., 600.)],
    );
}

// Alternating red and white antenna sections, tapering towards the tip.
fn aerial(s: &mut Site, p: [f32; 2], base: f32, top: f32, r: f32, bands: usize) {
    let at = |i| {
        let t = i as f32 / bands as f32;
        (r * (1. - 0.79 * t), base + (top - base) * t)
    };
    for j in 0..bands {
        s.turn(if j % 2 == 0 { WHITE } else { RED }, p, &[at(j), at(j + 1)]);
    }
}
pub(super) fn shukhov(s: &mut Site) {
    let n = s.steps(24, 14, 8);
    for i in 0..6 {
        let r = 20. - i as f32 * 2.5;
        let y = i as f32 * 25.;
        s.ring(TILE, Vec2::ZERO, [r - 0.7, r + 0.4], y, y + 0.75);
        for j in 0..n {
            let a = TAU * j as f32 / n as f32;
            let start = point(Vec2::from_angle(a) * r, y);
            for sign in [-1., 1.] {
                let end = point(Vec2::from_angle(a + sign * 1.47) * (r - 2.5), y + 25.);
                if sign > 0. {
                    s.beam(TILE, start, end, 0.24);
                } else {
                    s.rod(TILE, start, end, 0.24);
                }
            }
        }
    }
    s.turn(
        STONE,
        [0., 0.],
        &[(5.5, 149.), (5.5, 152.), (1.3, 153.), (0.4, 160.)],
    );
}
pub(super) fn berlin_fernsehturm(s: &mut Site) {
    s.turn(
        WHITE,
        [0., 0.],
        &[(16., 0.), (9., 20.), (5., 198.), (4., 248.)],
    );
    for i in 0..8 {
        let d = radial(i, 8);
        let p = d * 19.;
        s.beam(WHITE, point(p, 0.), point(d * 8., 18.), 1.);
    }
    let n = s.steps(18, 10, 6);
    let level = |i| {
        let t = PI * i as f32 / n as f32;
        (16. * t.sin().max(0.), 213. - 16. * t.cos())
    };
    for i in 0..n {
        let (r, y) = level(i);
        let c = if (205.0..216.0).contains(&y) {
            GLASS
        } else {
            METAL
        };
        s.turn(c, [0., 0.], &[(r, y), level(i + 1)]);
    }
    aerial(s, [0., 0.], 248., 368., 3., 11);
}
pub(super) fn zizkov(s: &mut Site) {
    for i in 0..3 {
        let p = radial(i, 3) * 9.;
        let h = if i == 0 { 134. } else { 118. };
        s.turn(WHITE, p.to_array(), &[(5., 0.), (4., h)]);
        if s.phase.is_some() {
            continue;
        }
        for y in [56., 89., 103.] {
            let c = p * 1.43;
            s.taper(METAL, [c.x, c.y, 9., 10.], y - 5., y, [17., 17.]);
            s.block(GLASS, [c.x, c.y, 17., 17.], y, y + 4.);
            s.block(WHITE, [c.x, c.y, 17., 17.], y + 4., y + 5.);
        }
    }
    if s.phase.is_none() {
        aerial(s, [9., 0.], 134., 216., 2.7, 7);
    }
}
pub(super) fn milad(s: &mut Site) {
    s.turn(
        PALE,
        [0., 0.],
        &[
            (57., 0.),
            (51., 16.),
            (24., 20.),
            (12., 247.),
            (23., 251.),
            (30., 264.),
        ],
    );
    s.turn(
        GLASS,
        [0., 0.],
        &[(30., 264.), (30., 282.), (21., 297.), (16., 304.)],
    );
    s.turn(
        WHITE,
        [0., 0.],
        &[(17., 300.), (16., 307.), (6., 315.), (1., 435.)],
    );
    for y in [266., 273., 282.] {
        s.turn(METAL, [0., 0.], &[(31., y), (31., y + 1.5)]);
    }
    for i in 0..s.steps(24, 12, 6) {
        let d = radial(i, s.steps(24, 12, 6));
        s.rod(WHITE, point(d * 25., 250.), point(d * 31., 280.), 0.68);
        s.rod(WHITE, point(d * 31., 280.), point(d * 16., 305.), 0.68);
    }
}
