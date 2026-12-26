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

// Recess glazing behind the lips of the two floors.
fn deck(s: &mut Site, y: f32, r: f32, h: f32, c: Colour) {
    s.turn(c, [0., 0.], &[(r * 0.81, y), (r, y + h * 0.18)]);
    s.turn(
        GLASS,
        [0., 0.],
        &[(r * 0.94, y + h * 0.18), (r * 0.94, y + h * 0.8)],
    );
    s.turn(c, [0., 0.], &[(r, y + h * 0.8), (r, y + h)]);
    if s.full() {
        for i in 0..32 {
            let p = radial(i, 32) * (r * 0.945);
            s.rod(c, point(p, y + 0.16 * h), point(p, y + 0.83 * h), 0.14);
        }
    }
}

pub(super) fn tashkent_tv(s: &mut Site) {
    s.turn(
        METAL,
        [0., 0.],
        &[(13., 0.), (9., 92.), (7., 193.), (4., 221.)],
    );
    for i in 0..3 {
        let d = radial(i, 3);
        let p = point(d * 66., 0.);
        let q = point(d * 7., 92.);
        s.beam(WHITE, p, q, 4.5);
        s.turn(PALE, (d * 66.).to_array(), &[(9., 0.), (8., 9.)]);
        if s.near() {
            for j in 1..12 {
                let m = p.lerp(q, j as f32 / 12.);
                s.rod(RED, m - Vec3::Y * 2., m + Vec3::Y * 2., 4.9);
            }
        }
    }
    for (y, r, h) in [
        (93., 23., 14.),
        (107., 19., 8.),
        (115., 21., 8.),
        (155., 16., 6.),
        (174., 13., 5.),
        (199., 12., 5.),
    ] {
        deck(s, y, r, h, WHITE);
    }
    aerial(s, [0., 0.], 219., 375., 4., 13);
}
pub(super) fn lotus_tower(s: &mut Site) {
    let stem = [93, 150, 94];
    s.turn(
        stem,
        [0., 0.],
        &[(44., 0.), (39., 17.), (18., 26.), (11., 199.), (20., 219.)],
    );
    s.turn(
        GLASS,
        [0., 0.],
        &[(16., 211.), (23., 230.), (21., 247.), (8., 261.)],
    );
    for j in 0..12 {
        let a = TAU * j as f32 / 12.;
        let n = s.steps(10, 6, 3);
        let petal = |u: f32, v: f32| {
            let angle = a + (u - 0.5) * 0.65 * (PI * v).sin().max(0.).sqrt();
            let r = 14. + 14. * (PI * v).sin();
            point(Vec2::from_angle(angle) * r, 204. + 56. * v)
        };
        s.shell(
            if j % 2 == 0 {
                [193, 68, 106]
            } else {
                [227, 126, 154]
            },
            n,
            n,
            petal,
        );
        let d = Vec2::from_angle(a);
        s.rod(stem, point(d * 11., 193.), point(d * 26., 222.), 1.3);
    }
    aerial(s, [0., 0.], 258., 351.5, 3.5, 11);
}
pub(super) fn hillbrow(s: &mut Site) {
    s.turn(
        [189, 177, 156],
        [0., 0.],
        &[(9., 0.), (8., 169.), (6., 214.)],
    );
    for (j, r) in [13., 15., 15., 15., 14., 11.].into_iter().enumerate() {
        deck(s, 166. + j as f32 * 5.8, r, 5.8, PALE);
    }
    s.turn([64, 145, 175], [0., 0.], &[(10., 201.), (10., 206.)]);
    s.turn(WHITE, [0., 0.], &[(5., 214.), (3., 232.), (1., 269.)]);
}

pub(super) fn cairo_tower(s: &mut Site) {
    s.turn(
        [116, 98, 81],
        [0., 0.],
        &[(8., 0.), (6., 130.), (13., 147.)],
    );
    let n = s.steps(16, 12, 8);
    let rows = s.steps(23, 17, 12);
    let node = |i: usize, j: usize| {
        let t = j as f32 / rows as f32;
        let r = 8.8 + 3.7 * (1. - t).powi(3) + 8. * t.powi(9);
        point(radial(i, n) * r, 147. * t)
    };
    for i in 0..n {
        for j in 0..rows {
            s.rod(PALE, node(i, j), node(i + 1, j + 1), 0.64);
            s.rod(PALE, node(i + 1, j), node(i, j + 1), 0.64);
        }
    }
    deck(s, 147., 16., 9., PALE);
    s.turn(
        STONE,
        [0., 0.],
        &[(13., 156.), (14., 160.), (3., 161.), (0.6, 187.)],
    );
}

pub(super) fn auckland_sky_tower(s: &mut Site) {
    s.turn(WHITE, [0., 0.], &[(9., 0.), (7., 169.), (6., 225.)]);
    for i in 0..8 {
        let d = radial(i, 8);
        s.beam(WHITE, point(d * 23., 0.), point(d * 7., 48.), 1.8);
    }
    s.turn(METAL, [0., 0.], &[(7., 167.), (18., 180.)]);
    deck(s, 180., 19., 8., METAL);
    deck(s, 188., 18., 7., WHITE);
    s.turn(METAL, [0., 0.], &[(16., 195.), (11., 207.), (7., 211.)]);
    deck(s, 216., 11., 6., WHITE);
    s.turn(
        WHITE,
        [0., 0.],
        &[(6., 225.), (4., 259.), (2., 260.), (1., 328.)],
    );
    if s.near() {
        for y in [229., 235., 242., 249.] {
            s.turn(TILE, [0., 0.], &[(6., y), (6., y + 1.)]);
        }
    }
}
pub(super) fn telstra_tower(s: &mut Site) {
    s.block(STONE, [0., 0., 45., 34.], 0., 10.);
    s.turn(PALE, [0., 0.], &[(9., 0.), (6., 96.), (5., 119.)]);
    deck(s, 46., 18., 10., METAL);
    deck(s, 58., 16., 9., WHITE);
    for y in [71., 78., 85., 92., 99.] {
        s.turn(WHITE, [0., 0.], &[(13., y), (13., y + 1.5)]);
        if s.near() {
            for i in 0..5 {
                let d = radial(i, 5);
                s.beam(METAL, point(d * 9., y + 4.), point(d * 12., y + 4.), 2.1);
            }
        }
    }
    aerial(s, [0., 0.], 118., 195.2, 3.2, 7);
}
pub(super) fn torre_entel(s: &mut Site) {
    s.turn(
        STONE,
        [0., 0.],
        &[(8., 0.), (6., 65.), (9., 82.), (5., 105.)],
    );
    for i in 0..6 {
        let y = 68. + i as f32 * 5.;
        deck(
            s,
            y,
            if i == 5 { 17. } else { 15. },
            4.8,
            if i == 4 { [42, 90, 166] } else { WHITE },
        );
    }
    s.turn(WHITE, [0., 0.], &[(4., 105.), (2., 115.), (0.6, 127.4)]);
    for i in 0..6 {
        let p = radial(i, 6) * 9.;
        s.beam(RED, point(p, 98.), point(p, 108.), 0.38);
    }
}
pub(super) fn montjuic_tower(s: &mut Site) {
    s.turn(WHITE, [-19., 0.], &[(23., 0.), (20., 4.), (7., 7.)]);
    let start = Vec3::new(-20., 3., 0.);
    let hub = Vec3::new(10., 74., 0.);
    s.beam(WHITE, start, hub, 3.2);
    s.beam(WHITE, Vec3::new(-11., 5., 0.), hub, 1.6);
    if s.phase.is_some() {
        return;
    }
    let n = s.steps(44, 24, 12);
    let tip = |i| {
        let a = PI * i as f32 / n as f32;
        Vec3::new(10. + 26. * a.cos(), 99. - 25. * a.sin(), 0.)
    };
    for i in 0..n {
        s.beam(WHITE, tip(i), tip(i + 1), 1.45);
    }
    s.beam(WHITE, hub, Vec3::new(10., 136., 0.), 1.4);
    for y in [87., 92., 97.] {
        s.turn(METAL, [10., 0.], &[(7., y), (7., y + 1.)]);
    }
}

pub(super) fn n_seoul(s: &mut Site) {
    s.block(PALE, [-4., 0., 57., 42.], 0., 9.);
    s.block(GLASS, [-7., 0., 50., 39.], 9., 14.);
    s.block(WHITE, [-7., 0., 52., 41.], 14., 15.);
    s.turn(
        [192, 183, 166],
        [0., 0.],
        &[(10., 15.), (6., 122.), (5., 143.)],
    );
    s.turn(WHITE, [0., 0.], &[(6., 115.), (15., 123.)]);
    deck(s, 123., 16., 8., WHITE);
    deck(s, 131., 15., 7., WHITE);
    s.turn(WHITE, [0., 0.], &[(11., 138.), (9., 143.), (5., 148.)]);
    aerial(s, [0., 0.], 148., 236.7, 3., 9);
}
pub(super) fn riga_tv(s: &mut Site) {
    let copper = [167, 81, 57];
    let n = s.steps(22, 12, 6);
    for i in 0..3 {
        let dir = radial(i, 3);
        let section = |j| {
            let t = j as f32 / n as f32;
            let radius = 8. + 58. * (1. - t).powi(3);
            point(dir * radius, 197. * t)
        };
        for j in 0..n {
            let a = section(j);
            let b = section(j + 1);
            let size = 16. - 10. * j as f32 / n as f32;
            s.loft(copper, a, b, Vec2::splat(size));
            if s.near() {
                s.rod(
                    METAL,
                    a + point(dir * size * 0.51, 0.),
                    b + point(dir * size * 0.51, 0.),
                    0.68,
                );
            }
        }
    }
    deck(s, 93., 16., 9., TILE);
    s.turn(
        METAL,
        [0., 0.],
        &[(10., 101.), (8., 197.), (4., 225.), (2., 246.)],
    );
    aerial(s, [0., 0.], 245., 368.5, 2.7, 11);
}
