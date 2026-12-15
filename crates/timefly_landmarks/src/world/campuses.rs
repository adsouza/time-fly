//! Selected courts and gathering places. The site origin is the centre of
//! the modeled precinct, which may be offset from its landmark tower.
use super::*;
use super::{parks::grove, stations::clock};
pub(super) const SAND: Colour = [193, 156, 108];
const CLAY: Colour = [179, 83, 47];
const LEAD: Colour = [99, 110, 113];

impl Site<'_> {
    // Put the ridge along the long axis. Window reveals are thin inlaid
    // panels so they do not add a second set of collision boxes.
    pub(super) fn range(
        &mut self,
        [wall, roof]: [Colour; 2],
        [x, z, l, w]: [f32; 4],
        h: f32,
        rise: f32,
    ) {
        self.block(wall, [x, z, l, w], 0., h);
        let ridge = if l >= w { [l - 1., 0.4] } else { [0.4, w - 1.] };
        self.taper(roof, [x, z, l + 0.8, w + 0.8], h, h + rise, ridge);
        if self.near() {
            let along = if l >= w { Vec2::X } else { Vec2::Y };
            let n = (l.max(w) / 4.).floor().max(1.) as usize;
            for sign in [-1., 1.] {
                let normal = along.perp() * sign;
                let p = Vec2::new(x, z) + normal * (l.min(w) * 0.5 + 0.06);
                for i in 0..n {
                    let q = p + along * l.max(w) * ((i as f32 + 0.5) / n as f32 - 0.5);
                    let rows = if self.full() && h > 9. { 2 } else { 1 };
                    for j in 0..rows {
                        let y = h / rows as f32;
                        let base = y * (j as f32 + 0.22);
                        let window = [
                            (-0.82, 0.),
                            (0.82, 0.),
                            (0.82, 0.54),
                            (0., 0.65),
                            (-0.82, 0.54),
                        ]
                        .map(|(u, v)| point(q + along * u, base + y * v));
                        face(self.m.part(DARK), &window, point(normal, 0.));
                    }
                }
            }
        }
    }
    // Four pinnacles at the corners of a square tower.
    pub(super) fn pinnacles(&mut self, c: Colour, [x, z]: [f32; 2], span: f32, y: f32, h: f32) {
        for dx in [-0.5, 0.5] {
            for dz in [-0.5, 0.5] {
                self.roundel(
                    c,
                    [x + span * dx, z + span * dz],
                    &[(0.84, y), (0.84, y + h * 0.6), (0., y + h)],
                );
            }
        }
    }
}

pub(super) fn oxford_radcliffe(s: &mut Site) {
    // Schools Quadrangle to the north, St Mary's spire to the south.
    s.block([180, 171, 152], [0., 0., 67., 73.], 0., 0.65);
    for z in [-57., -33.] {
        s.range([PALE, TILE], [0., z, 68., 9.], 14., 3.);
    }
    for x in [-29., 29.] {
        s.range([PALE, TILE], [x, -45., 10., 15.], 14., 3.);
    }
    s.block(SAND, [29., -45., 11., 11.], 0., 23.);
    s.pinnacles(PALE, [29., -45.], 10., 22., 4.);
    s.range([PALE, LEAD], [0., 51., 62., 18.], 15., 6.);
    s.block(STONE, [-10., 39., 10., 10.], 0., 27.);
    s.pinnacles(PALE, [-10., 39.], 9., 25., 10.);
    s.roundel(SAND, [-10., 39.], &[(5., 27.), (3.8, 36.), (0., 55.)]);
    s.turn(
        PALE,
        [0., 0.],
        &[
            (16., 0.),
            (16., 2.),
            (14., 3.),
            (14., 8.),
            (12.3, 9.),
            (12.3, 22.),
            (14., 23.),
            (11., 25.),
            (11., 28.),
        ],
    );
    s.dome_on(LEAD, [0., 0.], 28., 11.6, 10.);
    s.roundel(PALE, [0., 0.], &[(1.65, 37.6), (1.65, 40.), (0., 41.5)]);
    for i in 0..16 {
        let a = radial(i, 16);
        let b = Vec2::from_angle(PI / 16.).rotate(a);
        s.roundel(
            SAND,
            (a * 13.3).to_array(),
            &[(0.84, 8.), (0.67, 21.), (1., 22.)],
        );
        if s.near() {
            for (y, h, r) in [(3., 4., 14.), (12., 7., 12.3), (25., 2., 11.)] {
                let arch = [(-1., 0.), (1., 0.), (1., 0.8), (0., 1.), (-1., 0.8)]
                    .map(|(u, v)| point(b * (r + 0.08) + b.perp() * u, y + v * h));
                face(s.m.part(DARK), &arch, point(b, 0.));
            }
        }
    }
}

pub(super) fn virginia_lawn(s: &mut Site) {
    s.block(GRASS, [0., 25., 62., 210.], 0., 0.68);
    for sign in [-1., 1.] {
        s.block(BRICK, [sign * 42., 23., 10., 210.], 0., 5.);
        s.block(WHITE, [sign * 36., 23., 4., 211.], 4.7, 5.4);
        for i in 0..61 {
            s.block(
                WHITE,
                [sign * 34.5, -81. + 3.45 * i as f32, 0.6, 0.6],
                0.,
                4.7,
            );
        }
        for j in 0..5 {
            let z = -64. + j as f32 * 42.;
            s.range([BRICK, LEAD], [sign * 43., z, 19., 18.], 12., 2.);
            s.taper(WHITE, [sign * 33., z, 9., 20.], 11., 14.3, [9., 0.3]);
            for i in 0..4 {
                s.roundel(
                    WHITE,
                    [sign * 29.7, z - 8. + i as f32 * 5.33],
                    &[(0.65, 0.), (0.5, 11.)],
                );
            }
        }
        grove(s, 9, |t| [sign * 22., -65. + t * 198.], 0.68, 13.);
        s.block(BRICK, [sign * 24., -101., 25., 9.], 0., 6.);
    }
    let p = [0., -110.];
    s.ring(BRICK, p.into(), [10.7, 12.], 0., 16.);
    s.ring(WHITE, p.into(), [10.6, 12.6], 15.8, 17.);
    if s.phase == Some("fire") {
        return;
    }
    s.dome_on(WHITE, p, 17., 12.2, 7.);
    for sign in [-1., 1.] {
        if sign < 0. && s.phase.is_some() {
            continue;
        }
        let z = -110. + sign * 12.;
        s.block(BRICK, [0., z, 19., 10.], 0., 5.);
        s.colonnade(WHITE, [0., z + sign * 4., 17.], 5., 15., 5, 1.);
        s.taper(WHITE, [0., z, 20., 11.], 15., 18., [0.3, 11.]);
    }
    s.stairs([0., -87., 17., 12.], 0., 5.);
}

pub(super) fn unam_library(s: &mut Site) {
    s.block(STONE, [0., 0., 95., 71.], 0., 3.);
    s.block(GLASS, [0., 0., 85., 62.], 3., 8.);
    s.block(PALE, [0., 0., 91., 66.], 8., 9.);
    s.block([93, 69, 50], [0., 0., 52., 16.], 9., 49.);
    s.block(STONE, [0., 0., 53., 17.], 49., 50.);
    // Suggest the four mosaic fields with original geometric stone patterns.
    let palette = [SAND, [61, 128, 132], BRICK, [198, 154, 63], PALE, DARK];
    for side in 0..4 {
        let normal = radial(side, 4);
        let wide = side % 2 == 1;
        let n = if wide {
            s.steps(39, 19, 9)
        } else {
            s.steps(13, 7, 3)
        };
        let rows = s.steps(29, 15, 7);
        let w = if wide { 52. } else { 16. };
        for i in 0..n {
            for j in 0..rows {
                let x = i.abs_diff(n / 2);
                let y = j.abs_diff(rows / 2);
                let r = ((x * x + y * y) as f32).sqrt() as usize;
                let motif = if r < rows / 4 {
                    r / 2 + side
                } else {
                    (x ^ y) + side + 2 * (j / 4)
                };
                let p = |a: usize, b: usize| {
                    point(
                        normal * (if wide { 8.1 } else { 26.1 })
                            + normal.perp() * w * (a as f32 / n as f32 - 0.5),
                        9. + 40. * b as f32 / rows as f32,
                    )
                };
                face(
                    s.m.part(palette[motif % 6]),
                    &[p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)],
                    point(normal, 0.),
                );
            }
        }
    }
    for z in [-32., 32.] {
        s.colonnade(PALE, [0., z, 84.], 3., 8., 16, 0.8);
    }
    s.stairs([0., 37., 26., 8.], 0., 3.);
}

pub(super) fn boya_pagoda(s: &mut Site) {
    let p = Vec2::ZERO;
    castles::round(
        &mut s.m,
        STONE,
        p,
        &[(6., 0.), (6., 1.6), (4.6, 2.7), (4.4, 9.)],
        8,
    );
    for i in 0..13 {
        let r = 5.5 - i as f32 * 0.21;
        let y = 9. + i as f32 * 2.;
        castles::round(
            &mut s.m,
            TILE,
            p,
            &[(r * 0.74, y), (r, y + 0.44), (r * 0.66, y + 1.)],
            8,
        );
        castles::round(
            &mut s.m,
            STONE,
            p,
            &[(r * 0.66, y + 1.), (r * 0.65, y + 2.)],
            8,
        );
        if s.near() {
            for j in 0..8 {
                let dir = radial(j, 8);
                s.rod(
                    TILE,
                    point(dir * (r - 0.85), y + 0.6),
                    point(dir * (r + 0.28), y + 0.85),
                    0.15,
                );
            }
        }
    }
    s.roundel(TILE, [0., 0.], &[(2., 35.), (0.52, 36.3), (0.3, 37.)]);
    for x in [-1., 1.] {
        grove(s, 4, |u| [x * (13. + u * 4.), u * 32. - 13.], 0., 9.);
    }
    s.block(DARK, [0., 4.57, 2., 0.4], 2., 6.);
}

pub(super) fn cape_town_hall(s: &mut Site) {
    let plaster = [209, 176, 134];
    s.block(STONE, [0., -26., 136., 68.], 0., 5.);
    s.stairs([0., 33., 32., 50.], 0., 5.);
    for sign in [-1., 1.] {
        s.range([plaster, CLAY], [sign * 52., -24., 24., 61.], 17., 5.);
        s.colonnade(PALE, [sign * 52., 7., 22.], 5., 15., 5, 1.);
        s.block(plaster, [sign * 52., 8., 25., 4.], 15., 16.);
        s.block(GRASS, [sign * 44., 34., 49., 48.], 0., 0.7);
        grove(s, 6, |t| [sign * 59., 14. + t * 48.], 0.7, 13.);
        s.block(PALE, [sign * 17., 32., 2., 52.], 0., 2.);
    }
    s.range([plaster, CLAY], [0., -32., 36., 51.], 24., 6.);
    s.block(SAND, [0., -6., 40., 16.], 5., 6.);
    for i in 0..8 {
        s.roundel(
            PALE,
            [-16.8 + 4.8 * i as f32, 0.],
            &[(1.35, 6.), (1.1, 7.), (0.95, 22.), (1.45, 23.)],
        );
    }
    s.block(PALE, [0., -3., 39., 10.], 23., 24.5);
    s.taper(plaster, [0., -3., 39., 10.], 24.5, 30., [0.4, 10.]);
    s.stairs([0., 4., 39., 5.], 5., 6.);
}

pub(super) fn coimbra_palace(s: &mut Site) {
    let range = [WHITE, CLAY];
    s.block([191, 182, 151], [0., 0., 108., 96.], 0., 0.65);
    s.range(range, [0., -40., 101., 16.], 15., 4.);
    s.range(range, [45., -2., 16., 61.], 13., 5.);
    s.range(range, [-41., -18., 22., 36.], 19., 6.);
    s.range([SAND, CLAY], [-43., 21., 25., 37.], 17., 6.);
    s.block(STONE, [0., 47., 108., 1.], 0., 1.6);
    if s.phase == Some("library") {
        return;
    }
    let p = [-25., -42.];
    s.block(PALE, [p[0], p[1], 10., 10.], 0., 29.);
    for y in [17., 24., 29.] {
        s.block(STONE, [p[0], p[1], 11., 11.], y, y + 0.72);
    }
    s.pinnacles(PALE, p, 9., 29., 4.);
    clock(s, p[0], -36.9, 26.9, 1.87);
    s.roundel(
        TILE,
        p,
        &[(4.7, 29.7), (3.4, 31.), (2.5, 34.), (1., 35.), (0., 36.)],
    );
    if s.phase.is_none() {
        s.colonnade(PALE, [5., -26., 55.], 1., 11., 14, 0.93);
        s.taper(CLAY, [5., -29., 58., 9.], 11., 14., [56., 0.4]);
        s.taper(PALE, [5., -25., 16., 7.], 11., 17., [0.25, 7.]);
        s.block(SAND, [5., -28., 57., 9.], 0., 2.5);
        s.stairs([5., -19., 18., 10.], 0.65, 2.5);
    }
}

pub(super) fn sydney_quad(s: &mut Site) {
    let sandstone = [SAND, TILE];
    for sign in [-1., 1.] {
        s.range(sandstone, [35. * sign, 41., 60., 15.], 14., 5.);
        s.block(SAND, [sign * 5.5, 41., 4., 17.], 0., 28.);
    }
    s.block(SAND, [0., 41., 15., 17.], 8., 28.);
    s.block(PALE, [0., 41., 16., 18.], 27., 28.4);
    s.pinnacles(SAND, [0., 41.], 14., 27., 5.);
    clock(s, 0., 49.65, 21., 2.6);
    s.range(sandstone, [-55., 19., 20., 54.], 20., 10.);
    for i in 0..8 {
        let z = -5. + 7. * i as f32;
        s.block(PALE, [-65., z, 2.4, 1.2], 0., 21.);
        s.taper(SAND, [-65., z, 2.4, 1.2], 21., 24., [0.25, 0.25]);
    }
    if s.phase.is_some() {
        return;
    }
    s.range(sandstone, [0., -43., 129., 15.], 15., 5.);
    s.range(sandstone, [-55., -22., 20., 28.], 14., 6.);
    s.range(sandstone, [56., 0., 17., 72.], 13., 4.);
    s.block(GRASS, [1., -1., 83., 62.], 0., 0.68);
    for z in [-32., 31.] {
        s.colonnade(PALE, [0., z, 91.], 0., 5., 21, 0.9);
        s.block(TILE, [0., z, 93., 8.], 5., 5.8);
    }
    // Keep the approach along the gate axis clear.
    for sign in [-1., 1.] {
        s.block(PALE, [25. * sign, 0., 43., 2.], 0., 0.74);
    }
    s.block(PALE, [0., 0., 3., 63.], 0., 0.77);
}

pub(super) fn stanford_quad(s: &mut Site) {
    let walls = [SAND, CLAY];
    s.block([215, 185, 143], [0., 10., 148., 107.], 0., 0.62);
    for sign in [-1., 1.] {
        s.range(walls, [sign * 82., 10., 20., 142.], 9., 4.);
        for z in [-52., 72.] {
            s.range(walls, [sign * 43., z, 63., 18.], 9., 4.);
            let x = sign * 43.;
            let front = if z < 0. { -39. } else { 59. };
            s.colonnade(SAND, [x, front, 62.], 0., 5., 12, 1.3);
            s.taper(CLAY, [x, front, 64., 11.], 5., 7., [63., 1.]);
        }
        for i in 0..17 {
            s.block(SAND, [sign * 66., i as f32 * 6. - 38., 1.6, 1.6], 0., 5.);
        }
        s.taper(CLAY, [sign * 69., 10., 10., 100.], 5., 7., [1., 98.]);
        for z in [-20., 40.] {
            s.turn(GRASS, [sign * 44., z], &[(11., 0.62), (11., 0.93)]);
            grove(
                s,
                4,
                |t| [sign * 44. + 6. * (TAU * t).cos(), z + 6. * (TAU * t).sin()],
                0.93,
                9.,
            );
        }
    }
    s.block(SAND, [0., 72., 24., 14.], 6., 9.);
    s.taper(CLAY, [0., 72., 25., 16.], 9., 12., [24., 1.]);
    if s.phase == Some("quad") {
        return;
    }
    s.block(SAND, [0., -57., 28., 42.], 0., 18.);
    s.block(SAND, [0., -62., 48., 17.], 0., 17.);
    s.colonnade(SAND, [0., -32., 24.], 0., 8., 3, 1.5);
    s.block(PALE, [0., -34., 27., 6.], 8., 18.4);
    if s.phase == Some("quake") {
        return;
    }
    s.taper(CLAY, [0., -55., 30., 48.], 18., 26., [0.6, 48.]);
    s.taper(CLAY, [0., -62., 50., 20.], 17., 24., [49., 1.]);
    s.taper(SAND, [0., -32., 28., 2.], 18., 25., [0.6, 2.]);
    for x in [-6., 0., 6.] {
        s.block([174, 132, 65], [x, -30.9, 5., 0.4], 9., 17.);
        s.block(GLASS, [x, -30.6, 2.5, 0.4], 11., 16.);
    }
    if s.phase == Some("steeple") {
        s.block(SAND, [0., -62., 14., 14.], 19., 35.);
        s.taper(CLAY, [0., -62., 16., 16.], 35., 46., [1., 1.]);
    } else {
        s.dome_on([83, 122, 113], [0., -62.], 22., 9., 6.);
    }
}
