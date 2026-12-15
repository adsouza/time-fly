//! Temple precincts and their local changes in relief.
use super::*;
use castles::GOLD;
const ROCK: Colour = [125, 104, 89];
const OXIDE: Colour = [161, 52, 32];

pub(super) fn kailasa_ellora(s: &mut Site) {
    // U-shaped scarp around the excavated court. The fourth side opens west.
    s.block(STONE, [0., 0., 62., 92.], 0., 0.7);
    s.block(ROCK, [0., -42., 62., 8.], 0., 32.);
    for sign in [-1., 1.] {
        s.taper(ROCK, [sign * 27., -2., 8., 88.], 0., 29., [6., 84.]);
        for i in 0..13 {
            let z = -35. + 6. * i as f32;
            s.block(DARK, [sign * 23., z, 0.6, 4.], 1., 7.);
            s.block(STONE, [sign * 23., z + 2., 1.8, 1.], 1., 9.);
        }
        s.taper(STONE, [sign * 15., 20., 2., 2.], 0., 15., [1., 1.]);
        s.block(ROCK, [sign * 15., 20., 2.6, 2.6], 15., 16.);
    }
    for (z, w, d) in [(-14., 28., 39.), (20., 13., 13.), (40., 35., 8.)] {
        s.block(ROCK, [0., z, w, d], 0., 7.);
        s.block(STONE, [0., z, w - 3., d - 3.], 7., 13.);
        s.block(PALE, [0., z, w, d], 13., 14.);
        s.colonnade(ROCK, [0., z + d * 0.5 - 1., w - 2.], 7., 13., 6, 0.95);
    }
    s.block(ROCK, [0., 20., 4., 36.], 6., 8.);
    for j in 0..5 {
        let w = 18. - j as f32 * 2.8;
        let y = 14. + j as f32 * 3.;
        s.taper(STONE, [0., -22., w, w], y, y + 3., [w - 3., w - 3.]);
        s.block(ROCK, [0., -22., w + 0.4, w + 0.4], y, y + 0.65);
    }
    s.dome_on(STONE, [0., -22.], 29., 3.8, 3.);
}
pub(super) fn wat_arun(s: &mut Site) {
    for (x, z, k) in [
        (0., 0., 1.),
        (-30., -30., 0.45),
        (30., -30., 0.45),
        (-30., 30., 0.45),
        (30., 30., 0.45),
    ] {
        for i in 0..4 {
            let w = (43. - 6. * i as f32) * k;
            let y = i as f32 * 6. * k;
            s.block(WHITE, [x, z, w, w], y, y + 5. * k);
            s.block(
                [87, 139, 125],
                [x, z, w + 0.5, w + 0.5],
                y + 5. * k,
                y + 6. * k,
            );
        }
        s.turn(
            WHITE,
            [x, z],
            &[
                (11. * k, 24. * k),
                (9. * k, 39. * k),
                (4. * k, 57. * k),
                (0., 65. * k),
            ],
        );
        for i in 0..10 {
            let r = (11.8 - 0.74 * i as f32) * k;
            let y = (25. + 3.3 * i as f32) * k;
            s.roundel(
                if i % 2 == 0 { PALE } else { [183, 119, 74] },
                [x, z],
                &[(r, y), (r, y + 1. * k)],
            );
        }
        s.roundel(GOLD, [x, z], &[(1.8 * k, 61. * k), (0., 70. * k)]);
    }
    s.stairs([0., 19., 5., 18.], 0., 24.);
}
pub(super) fn meenakshi(s: &mut Site) {
    s.block(PALE, [0., 0., 242., 222.], 0., 1.);
    for side in [-1., 1.] {
        s.block(STONE, [side * 114., 0., 9., 207.], 1., 10.);
        s.block(STONE, [0., side * 103., 220., 10.], 1., 10.);
        for x in [-53., 36.] {
            s.block(STONE, [x, side * 32., 70., 54.], 1., 9.);
            s.taper(GOLD, [x, side * 32., 24., 23.], 9., 25., [6., 6.]);
        }
    }
    s.block(WATER, [68., 74., 58., 40.], 1., 1.45);
    for (x, z, h) in [
        (0_f32, 103., 52.),
        (0., -103., 47.),
        (114., 0., 47.),
        (-114., 0., 49.),
        (-75., 74., 29.),
        (65., -74., 28.),
        (-79., -74., 31.),
    ] {
        let axis = if x.abs() > 100_f32 { Vec2::Y } else { Vec2::X };
        for i in 0..10 {
            let t = i as f32 / 10.;
            let size = (Vec2::splat(15.) + axis * 16.) * (1. - t * 0.65);
            let y = t * h;
            let c = [BLUE_TILE, OXIDE, [87, 145, 106], PALE][i % 4];
            s.taper(
                c,
                [x, z, size.x, size.y],
                y,
                y + h * 0.1,
                (size - Vec2::splat(2.)).into(),
            );
            if s.near() {
                for j in -3..=3 {
                    let q = Vec2::new(x, z)
                        + axis * j as f32 * size.max_element() * 0.13
                        + axis.perp() * (size.min_element() * 0.48);
                    s.roundel(
                        if j % 2 == 0 { GOLD } else { PALE },
                        q.into(),
                        &[(0.82, y + 0.4), (0., y + h * 0.09)],
                    );
                }
            }
        }
        s.roundel(GOLD, [x, z], &[(2., h), (0., h + 2.)]);
    }
}
const BLUE_TILE: Colour = [58, 109, 150];
pub(super) fn kinkaku_ji(s: &mut Site) {
    s.turn(WATER, [0., 5.], &[(33., 0.), (33., 0.88)]);
    s.turn(GRASS, [1., -10.], &[(14., 0.88), (12., 1.6)]);
    for (i, x, z) in [(0, -15., 9.), (1, 15., 13.), (2, -7., 22.)] {
        s.roundel(STONE, [x, z], &[(4., 0.88), (3., 2.4), (0., 3. + i as f32)]);
        s.roundel(GRASS, [x, z], &[(2., 2.), (3., 3.5), (0., 5.)]);
    }
    if s.phase == Some("fire") {
        return;
    }
    for i in 0..3 {
        let w = 12. - i as f32 * 1.6;
        let y = 1.6 + i as f32 * 3.6;
        let c = if i == 0 || (i == 1 && s.phase.is_some()) {
            ROCK
        } else {
            GOLD
        };
        s.block(c, [0., -3., w, w * 0.8], y, y + 2.9);
        s.block(DARK, [0., -3., w + 0.1, w * 0.8 + 0.1], y + 0.8, y + 2.2);
        s.colonnade(c, [0., -3. + w * 0.41, w], y, y + 3., 6, 0.26);
        s.taper(
            TILE,
            [0., -3., w + 4., w + 3.],
            y + 2.9,
            y + 4.9,
            [w * 0.47, 1.],
        );
    }
    s.roundel(GOLD, [0., -3.], &[(0.67, 13.5), (0., 15.5)]);
}
pub(super) fn kiyomizu(s: &mut Site) {
    s.block(ROCK, [0., -14., 55., 23.], 0., 13.);
    s.block([125, 70, 37], [0., 3., 39., 19.], 12.7, 14.);
    for x in -5..=5 {
        for z in [1., 6., 11.] {
            s.block(ROCK, [x as f32 * 3.6, z, 0.9, 0.9], 0., 13.);
            for y in [4., 9.] {
                s.block(ROCK, [x as f32 * 3.6, z, 1., 6.], y, y + 0.7);
            }
        }
    }
    for y in [4., 9., 14.] {
        s.block(ROCK, [0., 11., 39., 1.], y, y + 0.65);
    }
    s.pavilion([0., -10., 40., 27.], 13., 11., [100, 83, 70]);
    s.colonnade(ROCK, [0., 12., 38.], 14., 15., 16, 0.26);
    s.block(ROCK, [0., 12., 39., 0.3], 15., 15.4);
}
pub(super) fn qufu(s: &mut Site) {
    s.block(STONE, [0., 0., 133., 330.], 0., 1.);
    for x in [-58., 58.] {
        for i in -3..=3 {
            s.pavilion([x, i as f32 * 43., 15., 35.], 1., 5., GOLD);
        }
    }
    for z in [-139., -39., 28., 89., 148.] {
        s.pavilion([0., z, 44., 22.], 1., 8., GOLD);
    }
    s.block(PALE, [0., -86., 62., 42.], 0., 5.);
    s.pavilion([0., -86., 52., 30.], 5., 14., GOLD);
    s.pavilion([0., -86., 42., 26.], 22., 8., GOLD);
    s.stairs([0., -58., 14., 15.], 1., 5.);
    for x in [-32., 32.] {
        for i in 0..11 {
            let z = -18. + i as f32 * 14.;
            s.roundel([52, 105, 65], [x, z], &[(2., 1.), (6., 8.), (0., 19.)]);
        }
    }
}
pub(super) fn hanging_temple(s: &mut Site) {
    for i in -4..=4 {
        let x = i as f32 * 11.;
        s.taper(
            ROCK,
            [x, -10., 12., 17.],
            0.,
            53. + (x * 0.3).sin() * 5.,
            [10., 13.],
        );
        s.block(STONE, [x, -8., 11., 14.], 36., 38.);
    }
    for (x, y, w) in [(-31., 21., 24.), (0., 22., 20.), (29., 25., 25.)] {
        for j in -2..=2 {
            let a = x + j as f32 * w * 0.19;
            s.beam(ROCK, Vec3::new(a, 0., 7.), Vec3::new(a, y, 8.), 0.37);
            s.block(OXIDE, [a, 3., 0.68, 15.], y - 0.7, y);
        }
        s.block(ROCK, [x, 4., w, 12.], y, y + 0.7);
        s.pavilion([x, 3., w, 10.], y + 0.7, 4., TILE);
        if x != 0. {
            s.pavilion([x, 3., w * 0.8, 9.], y + 6., 4., TILE);
        }
    }
    s.block(OXIDE, [0., 10., 80., 2.6], 24., 25.);
    s.colonnade(RED, [0., 11., 78.], 25., 26., 26, 0.24);
    s.block(RED, [0., 11., 80., 0.32], 26., 26.3);
}
pub(super) fn bulguksa(s: &mut Site) {
    s.block(STONE, [0., -5., 109., 79.], 0., 8.);
    for x in [-27., 22.] {
        s.stairs([x, 46., 11., 24.], 0., 8.);
        if s.phase != Some("fire") {
            s.pavilion([x, 29., 24., 10.], 8., 6., TILE);
            s.pavilion([x, -23., 37., 24.], 8., 9., TILE);
        }
    }
    for x in [8., 36.] {
        s.block(PALE, [x, 6., 7., 7.], 8., 10.);
        for j in 0..3 {
            let y = 10. + j as f32 * 3.;
            let w = 6. - j as f32;
            if x == 36. {
                s.colonnade(PALE, [x, 6., 3.], y, y + 2., 2, 0.59);
            } else {
                s.block(PALE, [x, 6., w * 0.55, w * 0.55], y, y + 2.);
            }
            s.taper(STONE, [x, 6., w, w], y + 2., y + 3., [w * 0.34, w * 0.34]);
        }
        s.roundel(PALE, [x, 6.], &[(1., 19.), (0., 21.)]);
    }
}
pub(super) fn ulun_danu(s: &mut Site) {
    s.turn(WATER, [0., 0.], &[(46., 0.), (46., 0.8)]);
    for (x, z, n) in [(-11., -4., 11), (16., 11., 3), (-23., 18., 5)] {
        s.turn(GRASS, [x, z], &[(11., 0.8), (10., 2.)]);
        s.block(STONE, [x, z, 9., 9.], 2., 4.);
        s.block(OXIDE, [x, z, 5., 5.], 4., 8.);
        for i in 0..n {
            let w = 10. - 7. * i as f32 / n as f32;
            let y = 7. + 1.7 * i as f32;
            s.taper(DARK, [x, z, w, w], y, y + 2.4, [1., 1.]);
        }
    }
    s.block(ROCK, [-26., -4., 25., 2.], 1.4, 1.8);
}
pub(super) fn lotus_temple(s: &mut Site) {
    s.turn(GRASS, [0., 0.], &[(94., 0.), (94., 0.8)]);
    s.turn(PALE, [0., 0.], &[(44., 0.8), (44., 2.)]);
    for j in 0..9 {
        let a = radial(j, 9);
        let b = a.perp();
        s.polygon(
            WATER,
            &[
                a * 46. - b * 12.,
                a * 74. - b * 20.,
                a * 86.,
                a * 74. + b * 20.,
                a * 46. + b * 12.,
            ],
            0.8,
            1.2,
        );
        // Nine entrance petals turn outwards. Two steeper rings close around a skylight.
        for (r, end, h, shift) in [
            (31., 44., 10., 0.),
            (30., 25., 25., 0.35),
            (23., 4., 35., 0.),
        ] {
            let n = s.steps(12, 8, 4);
            let d = Vec2::from_angle(shift).rotate(a);
            s.shell(WHITE, n, n, |u, v| {
                let t = 2. * v - 1.;
                let spread = (1. - u * u).sqrt();
                let radius = r + (end - r) * u + 5. * (PI * u).sin() - 4. * t * t * spread;
                point(
                    d * radius + d.perp() * t * r * 0.37 * spread,
                    2. + h * (u + 0.17 * (PI * u).sin()) - 6. * t.abs() * spread * u,
                )
            });
        }
    }
    s.dome_on(GLASS, [0., 0.], 34., 6., 2.);
}
fn pylon(s: &mut Site, z: f32, h: f32) {
    for x in [-12., 12.] {
        s.taper([201, 157, 99], [x, z, 19., 9.], 0., h, [16., 6.]);
        s.block(PALE, [x, z, 17., 7.], h, h + 1.);
    }
    s.block(STONE, [0., z, 9., 6.], h * 0.47, h * 0.61);
}
pub(super) fn philae(s: &mut Site) {
    let n = s.steps(40, 24, 12);
    let island: Vec<_> = (0..n)
        .map(|i| radial(i, n) * Vec2::new(56., 108.))
        .collect();
    s.polygon(STONE, &island, 0., 1.4);
    pylon(s, -5., 18.);
    pylon(s, -36., 14.);
    s.block(PALE, [0., -62., 34., 42.], 1., 13.);
    for x in [-17., 17.] {
        s.block(ROCK, [x, -22., 7., 21.], 1., 9.);
    }
    for i in 0..14 {
        let z = 6. + i as f32 * 5.;
        for side in [-1., 1.] {
            let x = side * 22. - z * 0.12;
            s.roundel(PALE, [x, z], &[(1., 1.), (0.8, 7.), (1.4, 8.)]);
        }
    }
    if s.phase != Some("ptolemaic") {
        for z in [8., 23.] {
            s.colonnade(PALE, [35., z, 14.], 1., 12., 4, 1.5);
        }
        for x in [28., 42.] {
            s.block(STONE, [x, 15.5, 2., 18.], 12., 14.);
            for z in [13., 18.] {
                s.block(PALE, [x, z, 1.5, 1.5], 1., 12.);
            }
        }
        for z in [8., 23.] {
            s.block(STONE, [35., z, 15., 2.], 12., 14.);
        }
    }
    if s.phase == Some("flooded") {
        s.polygon(WATER, &island, 1.4, 5.);
    }
}
pub(super) fn hatshepsut(s: &mut Site) {
    let sand = [207, 168, 117];
    // Layer the eroded escarpment behind the highest portico.
    let n = s.steps(50, 32, 16);
    let ridge = |u: f32| {
        let x = (u - 0.5) * 160.;
        47. + 8. * (0.11 * x).sin() + 4. * (0.37 * x).sin() + 0.13 * x.abs()
    };
    s.shell(sand, n, 6, |u, v| {
        let x = (u - 0.5) * 160.;
        Vec3::new(
            x,
            ridge(u) * v,
            -66. - 16. * v + 3. * (0.43 * x).sin() + 1.4 * (v * 16.).sin(),
        )
    });
    s.shell(STONE, n, 1, |u, v| {
        let x = (u - 0.5) * 160.;
        Vec3::new(
            x,
            ridge(u) * (1. - v),
            -82. + 3. * (0.43 * x).sin() + 1.4 * 16_f32.sin() - 8. * v,
        )
    });
    for j in 0..3 {
        let y = j as f32 * 10.;
        let z = 37. - j as f32 * 43.;
        s.block(sand, [0., z - 18., 126., 36.], 0., y + 1.);
        for x in [-34., 34.] {
            s.colonnade(PALE, [x, z, 54.], y, y + 9., 13, 1.8);
            s.block(PALE, [x, z - 4., 57., 12.], y + 9., y + 10.);
            s.block(sand, [x, z - 20., 57., 33.], y, y + 9.);
        }
        s.shell(PALE, 14, 1, |u, v| {
            Vec3::new((v - 0.5) * 12., y + 10.4 * u, z + 42. - 43. * u)
        });
        for x in [-6., 6.] {
            s.beam(
                sand,
                Vec3::new(x, y + 1., z + 42.),
                Vec3::new(x, y + 11., z - 1.),
                0.8,
            );
        }
    }
    s.block(ROCK, [0., -68., 13., 10.], 20., 31.);
}
fn classical(s: &mut Site, [w, d]: [f32; 2], cols: usize, rows: usize, h: f32) {
    s.block(STONE, [0., 0., w + 5., d + 5.], 0., 2.);
    s.block(PALE, [0., 0., w + 3., d + 3.], 2., 3.);
    let r = w / cols as f32 * 0.24;
    for side in [-1., 1.] {
        for i in 0..cols + rows {
            let p = if i < cols {
                [side * w * (i as f32 / cols as f32 - 0.5), side * d * 0.5]
            } else {
                [
                    side * w * 0.5,
                    side * d * (0.5 - (i - cols) as f32 / rows as f32),
                ]
            };
            s.roundel(PALE, p, &[(r, 3.), (r * 0.79, h - 1.), (r * 1.25, h)]);
        }
        s.block(PALE, [0., side * d * 0.5, w + 2., 2.], h, h + 2.);
        s.block(PALE, [side * w * 0.5, 0., 2., d], h, h + 2.);
        s.block(STONE, [side * w * 0.32, -d * 0.06, 1.2, d * 0.69], 3., h);
    }
    s.block(STONE, [0., -d * 0.4, w * 0.65, 1.4], 3., h);
}
pub(super) fn bacchus(s: &mut Site) {
    classical(s, [31., 62.], 7, 14, 21.);
    s.stairs([0., 39., 28., 14.], 0., 3.);
    s.colonnade(STONE, [0., 20., 16.], 3., 21., 4, 2.);
    s.block(PALE, [0., 18., 21., 6.], 21., 24.);
    if s.phase.is_some() {
        s.taper(RED, [0., 0., 34., 65.], 23., 30., [1., 65.]);
    }
}
pub(super) fn inscriptions(s: &mut Site) {
    for i in 0..9 {
        let y = i as f32 * 2.4;
        let w = 59. - i as f32 * 4.;
        s.taper(
            STONE,
            [0., 0., w, w * 0.74],
            y,
            y + 2.4,
            [w - 2.5, w * 0.74 - 1.8],
        );
    }
    s.stairs([0., 18.5, 7., 17.], 0., 21.6);
    s.block(PALE, [0., 0., 23., 11.], 21.6, 26.);
    for i in -2..=2 {
        s.block(DARK, [i as f32 * 4., 5.5, 2.3, 0.3], 21.6, 25.3);
    }
    s.taper(STONE, [0., 0., 25., 13.], 26., 30., [20., 4.]);
    if s.phase.is_some() {
        s.block(OXIDE, [0., 0., 19., 1.], 30., 34.);
    }
}
pub(super) fn paro_taktsang(s: &mut Site) {
    // Steep, broken shelves allow the individual buildings to overhang the gorge.
    let n = s.steps(36, 22, 12);
    let cliff = |u: f32, v: f32| {
        let x = 118. * (u - 0.5);
        Vec3::new(
            x,
            v * (82. + 6. * (x * 0.2).sin()),
            4. * (x * 0.43).cos() - 29. * v,
        )
    };
    s.shell(ROCK, n, 8, cliff);
    s.shell(STONE, n, 1, |u, v| {
        cliff(u, 1.).lerp(Vec3::new(118. * (u - 0.5), 0., -38.), v)
    });
    for (x, z, y, w) in [
        (-43., -7., 30., 18.),
        (-21., -3., 39., 22.),
        (4., 1., 44., 25.),
        (26., -8., 53., 17.),
        (44., -13., 62., 16.),
    ] {
        s.loft(
            ROCK,
            Vec3::new(x, y - 25., -15.),
            Vec3::new(x, y, z),
            Vec2::new(w + 2., 22.),
        );
        if s.phase == Some("fire") && x.abs() < 25_f32 {
            continue;
        }
        s.block(WHITE, [x, z, w, 18.], y, y + 10.);
        s.block(OXIDE, [x, z, w + 0.4, 18.4], y + 7., y + 9.);
        for dx in [-0.33, 0., 0.33] {
            s.block(DARK, [x + w * dx, z + 9., 2.5, 0.5], y + 3., y + 6.);
        }
        s.taper(GOLD, [x, z, w + 3., 21.], y + 10., y + 15., [w * 0.5, 1.]);
        s.roundel(GOLD, [x, z], &[(1., y + 14.), (0., y + 18.)]);
    }
}
pub(super) fn concordia(s: &mut Site) {
    classical(s, [17., 38.], 5, 12, 10.);
    for side in [-1., 1.] {
        s.taper(PALE, [0., side * 19., 19., 2.], 12., 15., [0.4, 2.]);
        if s.phase == Some("church") {
            s.block(STONE, [side * 8.5, 0., 1., 37.], 3., 10.);
        }
    }
    if s.phase.is_some() {
        s.taper(BRICK, [0., 0., 20., 41.], 12., 15.3, [0.6, 41.]);
    }
}
