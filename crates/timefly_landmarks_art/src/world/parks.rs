//! Selected gardens and park features, measured around each focal point.
use super::*;
const LEAF: Colour = [50, 107, 68];
const LIME: Colour = [144, 173, 79];
const BARK: Colour = [105, 76, 48];
const BLOOM: Colour = [207, 82, 105];

fn lawn(s: &mut Site, x: f32, z: f32, a: f32, b: f32) {
    let n = s.steps(40, 24, 12);
    let outline: Vec<_> = (0..n)
        .map(|i| Vec2::new(x, z) + radial(i, n) * Vec2::new(a, b))
        .collect();
    s.polygon(GRASS, &outline, 0., 0.72);
}
pub(super) fn grove(s: &mut Site, n: usize, at: impl Fn(f32) -> [f32; 2], y: f32, h: f32) {
    for i in 0..n {
        let [x, z] = at(i as f32 / n as f32);
        let a = h * (0.8 + 0.1 * (i * 7 % 5) as f32);
        if s.near() {
            s.block(BARK, [x, z, 0.085 * a, 0.085 * a], y, y + a * 0.55);
        }
        let r = a * 0.36;
        s.roundel(
            [LEAF, LIME, [64, 126, 64]][i % 3],
            [x, z],
            &[
                (r * 0.5, y + a * 0.28),
                (r, y + a * 0.56),
                (r * 0.78, y + a * 0.84),
                (0., y + a),
            ],
        );
    }
}
pub(super) fn gardens_by_the_bay(s: &mut Site) {
    lawn(s, 0., 0., 104., 85.);
    grove(
        s,
        46,
        |t| (Vec2::from_angle(TAU * t) * Vec2::new(94., 76.)).into(),
        0.6,
        13.,
    );
    let steel = [145, 64, 96];
    for (x, z, h) in [
        (-66., -9., 33.),
        (-37., -36., 42.),
        (0., -58., 27.),
        (36., -43., 35.),
        (65., -8., 31.),
        (46., 23., 41.),
        (20., 47., 30.),
        (-13., 54., 26.),
        (-53., 33., 32.),
        (5., -12., 50.),
        (-30., 0., 35.),
        (11., 20., 26.),
    ] {
        let p = Vec2::new(x, z);
        let r = h * 0.29;
        s.roundel(
            LEAF,
            [x, z],
            &[(r * 0.47, 0.), (r * 0.26, h * 0.63), (r * 0.42, h * 0.83)],
        );
        s.roundel(
            steel,
            [x, z],
            &[(r * 0.42, h * 0.81), (r * 0.52, h * 0.95), (r * 0.49, h)],
        );
        let n = s.steps(18, 10, 6);
        for i in 0..n {
            let d = radial(i, n);
            let fork = point(p + d * r * 0.48, h * 0.78);
            s.rod(steel, point(p + d * r * 0.24, h * 0.48), fork, 0.39);
            for side in [-1., 1.] {
                s.beam(
                    steel,
                    fork,
                    point(p + (d + d.perp() * side * 0.16) * r, h * 0.97),
                    0.31,
                );
            }
            s.rod(
                BLOOM,
                point(p + d * r, h * 0.97),
                point(p + radial(i + 1, n) * r, h * 0.97),
                0.4,
            );
        }
        if h == 50. {
            s.dome_on(GLASS, [x, z], h, r * 0.45, 1.8);
        }
    }
    let path = |t: f32| Vec3::new(-37. + 83. * t, 22., -36. + 59. * t - 24. * (TAU * t).sin());
    let n = s.steps(36, 20, 10);
    for i in 0..n {
        let t = i as f32 / n as f32;
        s.beam(castles::GOLD, path(t), path((i + 1) as f32 / n as f32), 1.3);
        if s.near() && i % 3 == 0 {
            s.rod(
                METAL,
                path(t),
                if t < 0.5 { path(0.) } else { path(1.) } + Vec3::Y * 16.,
                0.14,
            );
        }
    }
}
pub(super) fn park_guell(s: &mut Site) {
    s.block([196, 166, 119], [0., -23., 77., 48.], 13., 15.);
    for k in 0..8 {
        s.colonnade(PALE, [0., -44. + 6. * k as f32, 70.], 0., 13., 10, 1.6);
    }
    s.block(STONE, [0., -33., 77., 27.], 0., 13.);
    for j in 0..32 {
        let x = j as f32 * 2.4 - 37.2;
        let z = (x * 0.46).sin() * 2.;
        s.roundel(
            [WHITE, GLASS, castles::GOLD, WHITE][j % 4],
            [x, z - 1.],
            &[(2.2, 13.1), (2.2, 16.3)],
        );
    }
    s.stairs([0., 13., 16., 26.], 0., 6.);
    s.taper(GRASS, [0., 12., 4., 20.], 0., 5.2, [2., 4.]);
    s.roundel(
        [30, 139, 150],
        [0., 12.],
        &[(1.4, 4.), (1., 5.8), (0.2, 6.2)],
    );
    for (x, h) in [(-18., 9.), (18., 13.)] {
        s.block([184, 135, 83], [x, 33., 14., 14.], 0., h);
        s.taper(RED, [x, 33., 16., 16.], h, h + 5., [6., 6.]);
        for i in 0..7 {
            s.roundel(
                WHITE,
                [x - 6. + i as f32 * 2., 40.],
                &[(1.5, h), (1.2, h + 1.), (0., h + 2.)],
            );
        }
        s.roundel(
            WHITE,
            [x, 33.],
            &[(3., h + 4.), (1.2, h + 7.), (2., h + 9.), (0., h + 10.)],
        );
        for d in [-4., 0., 4.] {
            s.block(DARK, [x + d, 40., 1.8, 0.4], 2., 6.);
        }
        grove(s, 7, |t| [x * 1.86, 6. + 37. * t], 0., 9.);
    }
    for i in 0..8 {
        s.block(
            [WHITE, GLASS][i % 2],
            [14., 30., 2., 2.],
            16. + i as f32 * 1.4,
            17.4 + i as f32 * 1.4,
        );
    }
    s.block(WHITE, [14., 30., 0.7, 0.7], 27., 31.);
    s.block(WHITE, [14., 30., 4., 0.7], 29., 29.7);
}
pub(super) fn high_line(s: &mut Site) {
    // Chelsea section across the side streets. Steel bents stay in both eras.
    s.block(DARK, [0., 0., 238., 14.], 6., 8.5);
    for i in -7..=7 {
        let x = i as f32 * 16.;
        s.block(TILE, [x, 0., 1.2, 15.], 5.5, 6.5);
        for side in [-1., 1.] {
            s.block(DARK, [x, side * 5., 1., 1.], 0., 6.);
            s.rod(
                METAL,
                Vec3::new(x, 2., side * 5.),
                Vec3::new(x, 6., 0.),
                0.24,
            );
        }
    }
    for z in [-4., -2.5, 2.5, 4.] {
        s.block(STONE, [0., z, 238., 0.22], 8.5, 8.84);
    }
    if s.phase.is_some() {
        return;
    }
    s.block(PALE, [0., 0., 238., 4.], 8.5, 8.91);
    for side in [-1., 1.] {
        s.block(GRASS, [0., side * 4.4, 238., 4.7], 8.5, 9.1);
        grove(s, 18, |u| [-110. + 230. * u, 4.7 * side], 9., 5.);
        for i in -5..=5 {
            s.block(BLOOM, [i as f32 * 20. + 4., side * 3., 7., 1.], 9., 9.7);
        }
    }
    s.stairs([73., 14., 4., 15.], 0., 9.);
}
pub(super) fn ibirapuera(s: &mut Site) {
    lawn(s, 0., 0., 181., 122.);
    grove(
        s,
        66,
        |t| (Vec2::from_angle(TAU * t) * Vec2::new(166., 110.)).into(),
        0.6,
        18.,
    );
    s.dome_on(WHITE, [89., -12.], 0.6, 38., 18.);
    let canopy = |u: f32, v: f32| {
        Vec3::new(
            -135. + 183. * u,
            6.,
            17. + 30. * (u * TAU).cos() + v * (17. + 25. * u),
        )
    };
    s.shell(WHITE, 32, 1, canopy);
    for i in 0..19 {
        for v in [0.14, 0.86] {
            let p = canopy(i as f32 / 18., v);
            s.beam(WHITE, p, p.with_y(0.), 0.8);
        }
    }
    s.block(PALE, [-61., -54., 130., 39.], 0., 15.);
    for y in [4., 9.] {
        s.block(GLASS, [-61., -54., 131., 40.], y, y + 3.);
    }
    if s.phase.is_none() {
        s.shell(WHITE, 1, 1, |u, v| {
            Vec3::new(46. + 63. * u, 1. + 21. * v, 7. + 58. * v)
        });
        s.block(WHITE, [77., 64., 63., 3.], 0., 22.);
        for x in [46., 109.] {
            s.shell(WHITE, 1, 1, |u, v| {
                Vec3::new(x, 1. + 21. * v * u, 7. + 58. * v)
            });
        }
        s.shell(RED, 12, 3, |u, v| {
            Vec3::new(
                77. + (v - 0.5) * (16. + 14. * u),
                19. - 14. * (u * PI * 0.63).sin(),
                65. + 20. * u,
            )
        });
    }
}
pub(super) fn chapultepec_aztec(s: &mut Site) {
    // Wooded volcanic hill with pre-Hispanic royal shrine and stone aqueduct terrace (1428–1784).
    s.turn(GRASS, [0., 0.], &[(110., 0.), (85., 22.), (65., 29.)]);
    grove(
        s,
        42,
        |t| (Vec2::from_angle(TAU * t) * 88.).into(),
        12.,
        22.,
    );
    s.block(STONE, [0., 0., 56., 40.], 24., 30.);
    s.taper(PALE, [-8., 0., 28., 22.], 30., 37., [18., 16.]);
    s.block(RED, [-8., 0., 12., 10.], 37., 42.);
    s.block(STONE, [48., 0., 70., 6.], 14., 22.);
}
pub(super) fn chapultepec_viceregal(s: &mut Site) {
    // Wooded hill crowned by the late-18th-century Viceregal palace / Military Academy (1785–1865).
    s.turn(GRASS, [0., 0.], &[(110., 0.), (85., 22.), (65., 29.)]);
    grove(
        s,
        38,
        |t| (Vec2::from_angle(TAU * t) * 90.).into(),
        12.,
        22.,
    );
    s.block(STONE, [0., 0., 96., 54.], 23., 30.);
    s.block(PALE, [-8., 0., 72., 38.], 30., 40.);
    s.block(GRASS, [-8., 0., 42., 20.], 40., 40.5);
    s.turn(STONE, [-38., 0.], &[(11., 30.), (11., 45.), (12., 46.)]);
}
pub(super) fn chapultepec(s: &mut Site) {
    match s.phase {
        Some("aztec") => {
            chapultepec_aztec(s);
            return;
        }
        Some("viceregal") => {
            chapultepec_viceregal(s);
            return;
        }
        _ => {}
    }
    s.turn(GRASS, [0., 0.], &[(110., 0.), (85., 22.), (65., 29.)]);
    grove(
        s,
        38,
        |t| (Vec2::from_angle(TAU * t) * 90.).into(),
        12.,
        22.,
    );
    s.block(STONE, [0., 0., 122., 68.], 23., 30.);
    for z in [-25., 25.] {
        s.block([189, 148, 82], [0., z, 112., 16.], 30., 44.);
        s.colonnade(PALE, [0., z + 8., 108.], 31., 44., 21, 1.7);
        s.block(PALE, [0., z, 114., 18.], 44., 45.);
    }
    s.block(GRASS, [24., 0., 54., 32.], 30., 30.7);
    for z in [-9., 9.] {
        grove(s, 7, |t| [56. * t, z], 30.7, 6.);
    }
    s.turn(PALE, [-38., 0.], &[(13., 30.), (13., 49.), (14., 50.)]);
    s.ring(STONE, Vec2::new(-38., 0.), [13., 14.], 50., 52.);
    s.beam(
        DARK,
        Vec3::new(-38., 50., 0.),
        Vec3::new(-38., 71., 0.),
        0.35,
    );
}
pub(super) fn kirstenbosch(s: &mut Site) {
    lawn(s, 0., 0., 66., 48.);
    for (z, h) in [(-31., 15.), (-15., 11.), (11., 8.), (29., 12.)] {
        grove(
            s,
            15,
            |t| [-48. + 100. * t, z + 5. * (t * TAU * 3.).cos()],
            0.55,
            h,
        );
    }
    if s.phase.is_some() {
        return;
    }
    let path = |t: f32| {
        Vec3::new(
            -53. + 106. * t,
            1. + 11. * (PI * t).sin(),
            16. * (TAU * t).sin(),
        )
    };
    let n = s.steps(54, 28, 14);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let a = path(t);
        let b = path((i + 1) as f32 / n as f32);
        s.beam(BARK, a, b, 1.1);
        for side in [-1., 1.] {
            let d = Vec3::new(0., 1.7, side * 1.4);
            s.rod(PALE, a + d, b + d, 0.21);
            s.rod(WHITE, a - Vec3::Y, a + d, 0.16);
        }
        if i % 4 == 0 {
            s.beam(TILE, a.with_y(0.6), a, 0.4);
        }
    }
}
fn pool(s: &mut Site, [x, z, a, b]: [f32; 4], y: f32) {
    let n = s.steps(36, 20, 12);
    let outline: Vec<_> = (0..n)
        .map(|i| Vec2::new(x, z) + radial(i, n) * Vec2::new(a, b))
        .collect();
    s.polygon(WATER, &outline, y, y + 0.36);
}
pub(super) fn al_azhar(s: &mut Site) {
    lawn(s, 0., 0., 121., 220.);
    pool(s, [0., 123., 65., 54.], 0.72);
    s.block(PALE, [0., -46., 21., 244.], 0.7, 1.);
    s.block(WATER, [0., -34., 5., 222.], 1., 1.28);
    for side in [-1., 1.] {
        grove(s, 23, |t| [side * 17., -145. + 211. * t], 0.7, 12.);
        grove(
            s,
            24,
            |t| [side * (64. + 19. * (t * TAU).sin()), -129. + 258. * t],
            0.7,
            18.,
        );
        for i in 0..6 {
            let z = -111. + 31. * i as f32;
            s.block(PALE, [42. * side, z, 51., 4.], 0.7, 1.1);
            s.ring(LEAF, Vec2::new(38. * side, z + 14.), [8., 11.], 0.7, 2.);
        }
    }
    s.taper(GRASS, [0., -153., 103., 73.], 0., 11., [59., 47.]);
    s.block([189, 143, 94], [0., -156., 48., 31.], 11., 22.);
    s.colonnade(PALE, [0., -137., 43.], 11., 22., 9, 1.4);
    s.block(PALE, [0., -140., 48., 12.], 22., 23.);
    s.dome_on(STONE, [0., -156.], 22., 9., 7.);
}
pub(super) fn kenrokuen(s: &mut Site) {
    lawn(s, 0., 0., 94., 78.);
    pool(s, [0., 0., 70., 51.], 0.72);
    for (x, z, r) in [(6., -4., 17.), (-47., 32., 14.), (51., -22., 11.)] {
        s.roundel(GRASS, [x, z], &[(r, 1.), (r * 0.76, 3.)]);
        grove(
            s,
            6,
            |t| [x + r * 0.6 * (TAU * t).cos(), z + r * 0.4 * (TAU * t).sin()],
            2.,
            10.,
        );
    }
    grove(
        s,
        42,
        |t| (Vec2::from_angle(TAU * t) * Vec2::new(82., 63.)).into(),
        0.7,
        12.,
    );
    s.pavilion([-48., -38., 15., 11.], 0.8, 4., TILE);
    s.block(BARK, [-46., 44., 4., 23.], 1., 2.3);
    // Two uneven stone legs support the Kotoji lantern at the waterline.
    for x in [-1., 1.] {
        s.block(STONE, [x, 50. + x, 0.56, 0.56], 0.8, 3.);
    }
    s.block(STONE, [0., 50., 2.6, 2.], 3., 4.4);
    s.taper(STONE, [0., 50., 4., 4.], 4.4, 5.8, [0.45, 0.45]);
}
fn ribbon(s: &mut Site, c: Colour, f: impl Fn(f32) -> Vec3, width: f32) {
    let n = s.steps(56, 32, 18);
    s.shell(c, n, 1, |u, v| {
        let t = (f(u + 0.001) - f(u - 0.001)).xz().normalize();
        f(u) + point(t.perp(), 0.) * ((v - 0.5) * width)
    });
}
pub(super) fn butchart(s: &mut Site) {
    s.block(GRASS, [0., 0., 170., 110.], 0., 1.);
    for side in [-1., 1.] {
        s.taper(LEAF, [side * 76., 0., 18., 109.], 1., 12., [10., 106.]);
        grove(s, 17, |u| [side * 76., 100. * u - 49.], 11., 14.);
        grove(s, 22, |u| [140. * u - 67., side * 50.], 0.8, 15.);
    }
    s.turn(LEAF, [-4., 0.], &[(17., 0.8), (14., 9.), (8., 16.)]);
    for j in 0..6 {
        let r = 22. + j as f32 * 4.;
        ribbon(
            s,
            [PALE, BLOOM, [224, 155, 58], PALE, [143, 79, 152], LIME][j],
            |t| {
                let a = t * TAU;
                Vec3::new(
                    -5. + r * 1.26 * a.cos(),
                    1.4,
                    r * a.sin() * (0.85 + 0.15 * (3. * a).cos()),
                )
            },
            3.7,
        );
    }
    pool(s, [50., -16., 13., 21.], 1.);
    s.stairs([-4., 16., 3., 19.], 1., 16.);
}
pub(super) fn summer_palace(s: &mut Site) {
    // Kunming Lake shoreline framing the southern foot of Longevity Hill.
    s.block(WATER, [0.0, 114.0, 256.0, 68.0], 0.0, 0.7);
    s.block(PALE, [0.0, 82.0, 256.0, 6.0], 0.0, 1.4);
    s.block(PALE, [0.0, 114.0, 12.0, 66.0], 0.5, 2.2);
    s.turn(GRASS, [0., -31.], &[(113., 0.), (75., 18.), (33., 49.)]);
    for side in [-1., 1.] {
        grove(
            s,
            18,
            |t| [side * (85. + 10. * (t * TAU).sin()), -82. + 142. * t],
            0.,
            27.,
        );
        // Long Corridor waterfront gallery along Kunming Lake.
        s.pavilion([side * 68., 93., 101., 8.], 1., 5., LEAF);
    }
    for j in 0..3 {
        let y = j as f32 * 15.;
        let z = 82. - j as f32 * 34.;
        s.block(STONE, [0., z, 54., 32.], 0., y + 15.);
        s.pavilion([0., z, 38., 15.], y + 15., 8., castles::GOLD);
        s.stairs([0., z + 22., 14., 21.], y, y + 15.);
    }
    s.block(STONE, [0., -22., 57., 49.], 0., 58.);
    if s.phase != Some("burnt") {
        for j in 0..3 {
            let y = 58. + 10. * j as f32;
            let r = 21. - 2. * j as f32;
            s.roundel(RED, [0., -22.], &[(r * 0.72, y), (r * 0.72, y + 8.)]);
            s.roundel(
                castles::GOLD,
                [0., -22.],
                &[(r, y + 8.), (r * 0.6, y + 12.)],
            );
        }
        s.roundel(castles::GOLD, [0., -22.], &[(11., 90.), (1., 97.)]);
    }
}
pub(super) fn la_villette(s: &mut Site) {
    s.block(GRASS, [0., 0., 336., 310.], 0., 0.7);
    s.block(WATER, [0., 32., 336., 32.], 0.7, 1.);
    for i in -1..=1 {
        let x = i as f32 * 120.;
        s.block(PALE, [x + 13., 0., 7., 310.], 0.7, 1.2);
        s.block(TILE, [x + 13., 32., 7., 47.], 1.2, 3.);
        for j in -1..=1 {
            let z = j as f32 * 120.;
            for d in [-5., 0., 5.] {
                for offset in [-5., 5.] {
                    s.block(RED, [x + d, z + offset, 0.65, 0.65], 0., 13.);
                    s.block(RED, [x + offset, z + d, 0.65, 0.65], 0., 13.);
                    s.block(RED, [x + d, z, 0.65, 11.], 7. + offset, 7.7 + offset);
                }
            }
            s.block(RED, [x, z, 11., 11.], 6., 7.);
            if j == 0 {
                s.roundel(RED, [x - 5., z - 5.], &[(3.8, 0.), (3.8, 17.)]);
            } else {
                s.block(RED, [x, z + 4., 10., 2.], 7., 13.);
            }
        }
    }
    pool(s, [-62., -72., 49., 36.], 0.71);
    s.turn(
        [122, 163, 186],
        [-62., -72.],
        &[
            (9., 1.),
            (16., 9.),
            (18., 17.),
            (16., 25.),
            (10., 32.),
            (0., 35.),
        ],
    );
    ribbon(
        s,
        PALE,
        |u| Vec3::new(-155. + 310. * u, 1.27, 87. + 16. * (TAU * 2. * u).sin()),
        7.,
    );
}
pub(super) fn keukenhof(s: &mut Site) {
    lawn(s, 0., 0., 146., 94.);
    pool(s, [-38., 0., 45., 24.], 0.72);
    for j in 0..9 {
        let a = j as f32 * 6.;
        ribbon(
            s,
            [
                BLOOM,
                WHITE,
                [230, 155, 37],
                RED,
                [133, 84, 155],
                PALE,
                LIME,
                [240, 193, 50],
                BLOOM,
            ][j],
            |u| {
                let t = u * TAU;
                Vec3::new(
                    -17. + (71. + a) * t.cos(),
                    1.3,
                    (31. + a) * t.sin() + 11. * (3. * t).sin(),
                )
            },
            5.7,
        );
    }
    grove(
        s,
        43,
        |u| (Vec2::from_angle(TAU * u) * Vec2::new(139., 86.)).into(),
        0.7,
        15.,
    );
    if s.phase.is_none() {
        s.roundel(BARK, [98., 0.], &[(7., 1.), (4., 16.), (0., 20.)]);
        s.roundel(WHITE, [98., 0.], &[(8., 7.), (8., 8.)]);
        for i in 0..4 {
            let d = Vec2::from_angle(0.55 + PI * 0.5 * i as f32);
            let hub = Vec3::new(98., 15., 6.);
            s.beam(PALE, hub, hub + (d * 13.).extend(0.), 0.78);
        }
    }
}
pub(super) fn sydney_garden(s: &mut Site) {
    lawn(s, 0., 0., 143., 98.);
    for side in [-1., 1.] {
        ribbon(
            s,
            PALE,
            |t| Vec3::new(-132. + 264. * t, 1.1, side * 65. * (PI * t).sin()),
            5.,
        );
        grove(
            s,
            27,
            |t| [119. * (t * PI).cos(), side * (78. * (t * PI).sin() + 6.)],
            0.6,
            17.,
        );
    }
    pool(s, [55., -16., 32., 22.], 0.72);
    ribbon(
        s,
        PALE,
        |t| Vec3::new(-113. + 219. * t, 1.14, 36. + 10. * (TAU * t).sin()),
        4.,
    );
    if s.phase.is_some() {
        return;
    }
    let p = Vec2::new(-37., -9.);
    s.ring(WHITE, p, [34., 37.], 9., 10.);
    s.ring(WATER, p, [18., 28.], 0.74, 1.2);
    for i in 0..54 {
        let a = radial(i, 54);
        s.beam(WHITE, point(p + a * 32., 1.), point(p + a * 36., 10.), 0.58);
        if i > 26 {
            let b = radial(i + 1, 54);
            s.polygon(
                GLASS,
                &[a * 23., a * 34., b * 34., b * 23.].map(|v| v + p),
                0.,
                8.,
            );
        }
    }
}
pub(super) fn majorelle(s: &mut Site) {
    let blue = [39, 74, 180];
    s.block(GRASS, [0., 0., 71., 103.], 0., 0.8);
    s.block([206, 141, 88], [0., 9., 17., 68.], 0.8, 1.);
    s.block(WATER, [0., 9., 10., 59.], 1., 1.3);
    s.block(blue, [0., -31., 26., 18.], 0., 9.);
    s.block(blue, [9., -28., 11., 16.], 0., 14.);
    s.block([232, 175, 46], [9., -28., 12., 17.], 14., 15.);
    for x in [-9., -2., 8.] {
        s.block([42, 138, 120], [x, -21.8, 4., 4.], 2., 7.);
    }
    for sign in [-1., 1.] {
        for i in 0..8 {
            let z = i as f32 * 8. - 15.;
            s.roundel(castles::GOLD, [sign * 7., z], &[(0.76, 0.9), (1.25, 2.8)]);
            s.roundel(LEAF, [sign * 7., z], &[(1., 2.8), (0., 5.1)]);
        }
        for x in [18., 29.] {
            grove(
                s,
                14,
                |t| [sign * (x + 2. * (t * TAU).sin()), -43. + 92. * t],
                0.7,
                x * 0.48,
            );
        }
    }
    s.ring(blue, Vec2::new(0., 29.), [3., 4.], 1., 2.);
}
pub(super) fn cosmic_speculation(s: &mut Site) {
    lawn(s, 0., 0., 113., 86.);
    pool(s, [-32., -7., 65., 52.], 0.72);
    pool(s, [49., 19., 44., 35.], 0.72);
    for (x, z, r, h) in [
        (-47., -6., 36., 21.),
        (47., 18., 29., 14.),
        (4., -46., 19., 9.),
    ] {
        let c = Vec2::new(x, z);
        s.turn(LIME, [x, z], &[(r, 0.8), (r * 0.16, h), (0., h)]);
        // Each winding follows the cone, with a narrow verge between turns.
        let n = s.steps(168, 96, 48);
        s.shell(PALE, n, 1, |u, v| {
            let d = Vec2::from_angle(5. * TAU * u);
            point(c + d * (r * (1. - 0.84 * u) + 2. * v), 1.18 + (h - 0.8) * u)
        });
    }
    s.block(BARK, [3., -4., 48., 4.], 1.25, 1.9);
    grove(
        s,
        30,
        |u| (Vec2::from_angle(TAU * u) * Vec2::new(105., 78.)).into(),
        0.6,
        13.,
    );
}
pub(super) fn parque_amor(s: &mut Site) {
    lawn(s, 0., 0., 55., 35.);
    let c = Vec2::new(0., 6.);
    s.turn(PALE, c.into(), &[(14., 0.7), (14., 1.)]);
    // El Beso, two reclining figures on a round plinth.
    for side in [-1., 1.] {
        let shoulder = Vec3::new(side * 1.6, 3.9, 6.);
        let hip = Vec3::new(side * 4., 2., 6. + side * 0.8);
        s.beam(BRICK, hip, shoulder, 1.45);
        s.roundel(
            BRICK,
            [side * 0.82, 6.],
            &[(0.48, 4.), (1., 4.85), (0.78, 5.72), (0., 5.94)],
        );
        for z in [-0.62, 0.62] {
            s.beam(
                BRICK,
                hip + Vec3::Z * z,
                Vec3::new(7. * side, 1.6, 6. + z),
                0.62,
            );
            s.rod(
                BRICK,
                shoulder + Vec3::Z * z,
                Vec3::new(-side, 3.5, 6. + z * 1.8),
                0.48,
            );
        }
    }
    for side in [-1., 1.] {
        let path = |u: f32| {
            Vec3::new(
                side * (11. + 32. * u),
                1.,
                -12. + 5. * (TAU * u * 1.5).sin(),
            )
        };
        for i in 0..36 {
            let a = path(i as f32 / 36.);
            let b = path((i + 1) as f32 / 36.);
            s.beam(WHITE, a, b, 1.);
            s.rod(
                [BLOOM, GLASS, RED, castles::GOLD][i % 4],
                a + Vec3::Y,
                b + Vec3::Y,
                0.65,
            );
        }
        grove(
            s,
            6,
            |t| [side * (24. + 18. * t), 10. + 6. * (TAU * t).sin()],
            0.7,
            8.,
        );
    }
}
