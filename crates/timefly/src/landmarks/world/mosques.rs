//! Prayer halls, courtyards and minarets.
use super::*;
use castles::GOLD;
const JADE: Colour = [34, 123, 100];
const BLUE: Colour = [43, 137, 166];
const SAND: Colour = [197, 151, 98];

pub(super) fn samarra(s: &mut Site) {
    s.block(SAND, [0., -34., 158., 240.], 0., 0.65);
    for side in [-1., 1.] {
        s.block([177, 125, 77], [side * 78., -34., 3., 240.], 0., 10.);
        for x in [-43., 43.] {
            s.block([177, 125, 77], [x, -34. + 119. * side, 72., 3.], 0., 10.);
        }
        for i in 0..=14 {
            s.roundel(
                SAND,
                [side * 79., -153. + 17. * i as f32],
                &[(2.8, 0.), (2.3, 10.3)],
            );
        }
        for i in 1..9 {
            s.roundel(
                SAND,
                [-79. + 17.55 * i as f32, -34. + 120. * side],
                &[(2.8, 0.), (2.3, 10.3)],
            );
        }
        if s.phase.is_some() {
            s.block(PALE, [side * 62., -34., 28., 232.], 1., 10.5);
        }
    }
    if s.phase.is_some() {
        s.block(PALE, [0., -122., 98., 59.], 0., 11.);
    }
    s.block(SAND, [0., 130., 33., 33.], 0., 4.);
    s.turn(
        [172, 115, 74],
        [0., 130.],
        &[(12., 4.), (3.6, 47.), (3.6, 52.)],
    );
    let n = s.steps(150, 85, 45);
    let path = |u: f32, v: f32| {
        point(
            Vec2::new(0., 130.) + Vec2::from_angle(u * 5. * TAU) * (11.7 - 8.5 * u + 3.8 * v),
            4. + 43. * u,
        )
    };
    s.shell(PALE, n, 1, path);
    s.shell(SAND, n, 1, |u, v| {
        path(u, 1.) - Vec3::Y * (v * 6.).min(43. * u)
    });
}
pub(super) fn hassan_ii(s: &mut Site) {
    s.block(PALE, [0., 0., 216., 156.], -2., 2.);
    s.block([212, 192, 152], [0., -18., 192., 102.], 2., 30.);
    for x in [-69., 0., 69.] {
        let w = if x == 0. { 86. } else { 52. };
        let h = if x == 0. { 51. } else { 42. };
        s.taper(JADE, [x, -18., w, 103.], 30., h, [2., 78.]);
        s.block(GOLD, [x, -18., 1., 78.], h, h + 0.7);
    }
    for i in -6..=6 {
        let x = i as f32 * 14.;
        s.block(DARK, [x, 33., 9., 1.], 2., 18.);
        s.taper(DARK, [x, 33., 9., 1.], 18., 24., [1., 1.]);
        s.block(WHITE, [x, 34., 12., 2.], 25., 27.);
    }
    s.block(WHITE, [81., 49., 26., 26.], 0., 155.);
    for sign in [-1., 1.] {
        s.block(JADE, [81., 49. + 13. * sign, 15., 0.6], 37., 138.);
        s.block(JADE, [81. + 13. * sign, 49., 0.6, 15.], 37., 138.);
        for i in 0..9 {
            let y = 39. + 11. * i as f32;
            for d in [-7., 7.] {
                s.rod(
                    PALE,
                    Vec3::new(81. + d, y, 49. + 13.2 * sign),
                    Vec3::new(81. - d, y + 11., 49. + 13.2 * sign),
                    0.68,
                );
            }
        }
    }
    s.block(JADE, [81., 49., 28., 28.], 150., 155.);
    s.block(PALE, [81., 49., 15., 15.], 155., 188.);
    s.taper(JADE, [81., 49., 17., 17.], 188., 196., [2., 2.]);
    s.roundel(
        GOLD,
        [81., 49.],
        &[(1., 196.), (3., 199.), (1., 203.), (0., 210.)],
    );
}
fn minaret(s: &mut Site, c: Colour, [x, z]: [f32; 2], h: f32, r: f32) {
    s.roundel(
        c,
        [x, z],
        &[(r, 0.), (r * 0.65, h * 0.7), (r * 0.48, h * 0.86)],
    );
    for k in [0.51, 0.68, 0.83] {
        s.roundel(
            PALE,
            [x, z],
            &[(r * 0.58, h * k - r * 0.48), (r, h * k), (r, h * k + 0.55)],
        );
    }
    s.roundel(GOLD, [x, z], &[(r * 0.62, h * 0.86), (0., h)]);
}
fn bulb(s: &mut Site, c: Colour, p: [f32; 2], y: f32, r: f32) {
    s.turn(
        c,
        p,
        &[
            (r * 0.84, y),
            (r, y + r * 0.43),
            (r * 0.86, y + r * 0.81),
            (r * 0.48, y + r * 1.1),
            (r * 0.05, y + r * 1.42),
        ],
    );
    s.roundel(GOLD, p, &[(0.08 * r, y + 1.38 * r), (0., y + 1.72 * r)]);
}
pub(super) fn sheikh_zayed(s: &mut Site) {
    s.block(WHITE, [0., 0., 276., 236.], 0., 1.);
    for side in [-1., 1.] {
        s.block(WATER, [side * 129., 0., 14., 221.], 1., 1.3);
        s.block(PALE, [side * 107., 0., 18., 210.], 1., 13.);
        for z in [-103., 103.] {
            minaret(s, WHITE, [side * 112., z], 107., 6.);
        }
        for i in -5..=7 {
            bulb(s, WHITE, [107. * side, i as f32 * 14.], 13., 6.);
        }
        s.block(WHITE, [side * 60., -67., 80., 70.], 0., 27.);
        bulb(s, WHITE, [side * 60., -67.], 27., 24.);
    }
    s.block(WHITE, [0., -67., 74., 83.], 0., 34.);
    bulb(s, WHITE, [0., -67.], 34., 30.);
    s.colonnade(PALE, [0., 97., 197.], 0., 11., 24, 2.);
    s.block(WHITE, [0., 97., 198., 18.], 11., 13.);
    for i in -6..=6 {
        bulb(s, WHITE, [15. * i as f32, 97.], 13., 6.);
    }
    s.ring(PALE, Vec2::new(0., 29.), [32., 35.], 1., 1.25);
}
pub(super) fn faisal(s: &mut Site) {
    s.block(PALE, [0., 0., 144., 130.], 0., 3.);
    for x in [-56., 56.] {
        for z in [-56., 56.] {
            minaret(s, WHITE, [x, z], 90., 3.6);
        }
    }
    for i in 0..4 {
        let a = radial(i, 4) * 49.;
        let b = a.perp();
        let ridge = Vec3::new(0., 44., 0.);
        for p in [a, b] {
            let corner = point((a + b) * 0.82, 3.);
            let edge = point(p, 28.);
            s.shell(WHITE, 4, 4, |u, v| corner.lerp(edge.lerp(ridge, u), v));
            s.shell(GLASS, 2, 2, |u, v| {
                corner.lerp(edge.with_y(3.).lerp(edge, u), v)
            });
            s.beam(WHITE, corner, edge, 1.2);
        }
        s.rod(GOLD, ridge, point(a, 28.), 0.46);
    }
}
fn iwan(s: &mut Site, x: f32, z: f32, y: f32) {
    s.block(BLUE, [x, z, 24., 8.], 0., y);
    s.block(PALE, [x, z + 4., 21., 0.8], 1., y - 1.);
    s.block(DARK, [x, z + 4.4, 16., 0.6], 1., y * 0.61);
    s.taper(DARK, [x, z + 4.4, 16., 0.6], y * 0.61, y * 0.92, [0.4, 0.6]);
}
pub(super) fn shah_isfahan(s: &mut Site) {
    s.block(PALE, [0., -14., 105., 119.], 0., 1.);
    for side in [-1., 1.] {
        s.block(SAND, [side * 44., -11., 18., 109.], 1., 12.);
        s.block(BLUE, [side * 44., -11., 19., 110.], 12., 13.);
        minaret(s, BLUE, [side * 16., -26.], 48., 3.);
    }
    s.block(SAND, [0., -49., 63., 44.], 0., 22.);
    bulb(s, BLUE, [0., -49.], 22., 18.);
    iwan(s, 0., -25., 29.);
    s.block(WATER, [0., 9., 24., 35.], 1., 1.45);
    // The square and the qibla court meet at a dogleg.
    let mut gate = Site {
        m: Model::default(),
        lod: s.lod,
        phase: None,
    };
    iwan(&mut gate, 0., 49., 26.);
    for x in [-14., 14.] {
        minaret(&mut gate, BLUE, [x, 49.], 41., 2.4);
    }
    s.block(SAND, [0., 40., 72., 10.], 0., 11.);
    s.m.extend_turned(gate.m, Vec2::new(0., 49.), -0.75);
}
pub(super) fn xian_mosque(s: &mut Site) {
    s.block(STONE, [0., 0., 47., 224.], 0., 0.8);
    for x in [-22., 22.] {
        s.block(PALE, [x, 0., 2., 224.], 0., 4.);
        s.block(TILE, [x, 0., 3., 224.], 4., 5.);
    }
    for z in [-53., 22., 66., 102.] {
        s.pavilion([0., z, 21., 9.], 0.8, 6., TILE);
    }
    for z in [-83., -98.] {
        s.pavilion([0., z, 38., 18.], 0.8, 11., JADE);
    }
    for i in 0..3 {
        let y = i as f32 * 5.;
        let w = 10. - y * 0.35;
        s.roundel(RED, [0., -12.], &[(w * 0.62, y), (w * 0.62, y + 4.)]);
        s.roundel(JADE, [0., -12.], &[(w, y + 4.), (w * 0.42, y + 7.)]);
    }
    for x in [-16., 16.] {
        for z in [-30., 1., 45., 86.] {
            s.pavilion([x, z, 10., 17.], 0.8, 4., TILE);
        }
    }
}
pub(super) fn omar_ali(s: &mut Site) {
    s.turn(WATER, [0., 0.], &[(94., 0.), (94., 0.8)]);
    s.turn(GRASS, [0., -21.], &[(62., 0.8), (61., 1.3)]);
    s.block(WHITE, [0., -20., 62., 48.], 1., 15.);
    s.block(WHITE, [0., -20., 36., 36.], 14., 26.);
    s.colonnade(PALE, [0., 8., 56.], 1., 12., 12, 1.4);
    s.block(WHITE, [0., 6., 58., 7.], 12., 13.);
    for i in -5..=5 {
        let x = i as f32 * 4.7;
        s.block(JADE, [x, 4., 3.2, 0.5], 1., 7.);
        s.taper(JADE, [x, 4., 3.2, 0.5], 7., 10., [0.2, 0.5]);
    }
    bulb(s, GOLD, [0., -20.], 26., 13.);
    minaret(s, WHITE, [-32., -7.], 52., 4.8);
    for x in [-25., 25.] {
        bulb(s, JADE, [x, -7.], 15., 5.);
    }
    s.block(PALE, [7., 40., 4., 61.], 2., 3.);
    for j in 0..7 {
        s.block(WHITE, [7., 13. + j as f32 * 9., 4., 1.], 0., 2.);
    }
    if s.phase.is_none() {
        s.polygon(
            GOLD,
            &[
                (-22., 70.),
                (-12., 63.),
                (20., 63.),
                (32., 70.),
                (20., 77.),
                (-12., 77.),
            ]
            .map(Vec2::from),
            0.7,
            4.,
        );
        s.colonnade(WHITE, [5., 75., 24.], 4., 9., 6, 0.55);
        s.colonnade(WHITE, [5., 65., 24.], 4., 9., 6, 0.55);
        s.taper(JADE, [5., 70., 27., 13.], 9., 14., [17., 1.]);
    }
}
pub(super) fn istiqlal(s: &mut Site) {
    s.block(PALE, [0., 0., 160., 240.], 0., 1.);
    s.block([193, 184, 158], [0., -54., 118., 113.], 1., 36.);
    for x in [-59., 59.] {
        for i in 0..23 {
            s.block(WHITE, [x, -107. + 4.8 * i as f32, 2., 1.6], 1., 36.);
        }
    }
    s.block(TILE, [0., 2.5, 116., 1.], 2., 34.);
    s.colonnade(WHITE, [0., 3., 115.], 1., 36., 28, 1.5);
    for y in [8., 15., 22., 29.] {
        s.block(WHITE, [0., 3., 116., 1.6], y, y + 0.85);
    }
    s.dome_on(METAL, [0., -54.], 36., 23., 18.);
    s.block(WHITE, [0., 8., 39., 36.], 1., 26.);
    s.dome_on(METAL, [0., 8.], 26., 6., 5.);
    for x in [-69., 69.] {
        s.block(STONE, [x, 0., 12., 228.], 1., 12.);
    }
    s.block(STONE, [0., 108., 130., 12.], 1., 12.);
    s.turn(WHITE, [63., 88.], &[(5., 1.), (3., 65.), (4., 67.)]);
    s.roundel(TILE, [63., 88.], &[(2., 67.), (0.15, 96.)]);
}
pub(super) fn ibn_tulun(s: &mut Site) {
    s.block(SAND, [0., 0., 155., 157.], 0., 0.8);
    for side in [-1., 1.] {
        s.block(SAND, [side * 76., 0., 2., 157.], 0., 7.);
        s.block(SAND, [0., side * 77., 155., 2.], 0., 7.);
        s.block(BRICK, [side * 54., 0., 18., 130.], 0.8, 12.);
        let z = side * 54.;
        s.block(BRICK, [0., z, 99., 20.], 10., 12.);
        s.colonnade(SAND, [0., z - side * 9., 90.], 0., 10., 16, 2.);
        s.colonnade(SAND, [0., z + side * 9., 90.], 0., 10., 16, 2.);
    }
    s.block(PALE, [0., 0., 16., 16.], 0.8, 2.);
    if s.phase.is_none() {
        for x in [-6., 6.] {
            for z in [-6., 6.] {
                s.block(SAND, [x, z, 3., 3.], 2., 12.);
            }
        }
        s.block(PALE, [0., 0., 16., 16.], 12., 14.);
        s.dome_on(STONE, [0., 0.], 14., 7., 8.);
        s.block(SAND, [-38., 68., 14., 14.], 0.8, 17.);
        s.turn(
            SAND,
            [-38., 68.],
            &[(5., 17.), (4., 29.), (3., 31.), (3., 37.), (0., 40.)],
        );
        s.shell(PALE, 44, 1, |u, v| {
            point(
                Vec2::new(-38., 68.) + Vec2::from_angle(4. * PI * u) * (4. + v * 2.6),
                17. + 12. * u,
            )
        });
    }
}
pub(super) fn touba(s: &mut Site) {
    s.block(WHITE, [0., 0., 173., 130.], 0., 1.);
    s.block(PALE, [0., -23., 140., 75.], 1., 22.);
    for x in [-52., 0., 52.] {
        bulb(s, JADE, [x, -23.], 22., if x == 0. { 21. } else { 13. });
    }
    for sign in [-1., 1.] {
        for z in [-53., 6., 53.] {
            minaret(s, WHITE, [sign * 69., z], 62., 5.5);
        }
        s.block(PALE, [sign * 68., 28., 14., 56.], 1., 14.);
    }
    s.colonnade(WHITE, [0., 53., 128.], 1., 13., 24, 1.8);
    s.block(PALE, [0., 53., 132., 12.], 13., 15.);
    s.block(SAND, [0., 52., 18., 18.], 0., 57.);
    for y in [29., 51., 67.] {
        s.block(WHITE, [0., 52., 21., 21.], y, y + 3.);
    }
    s.block(PALE, [0., 52., 13., 13.], 57., 76.);
    bulb(s, JADE, [0., 52.], 76., 6.);
}
pub(super) fn selimiye(s: &mut Site) {
    s.block(PALE, [0., 0., 89., 149.], 0., 1.);
    s.block(SAND, [0., -30., 65., 63.], 0., 21.);
    for side in [-1., 1.] {
        for z in [-62., 2.] {
            minaret(s, STONE, [side * 34., z], 83., 3.1);
        }
        s.block(PALE, [side * 29., 34., 9., 58.], 1., 10.);
        for i in 0..6 {
            s.dome_on(METAL, [side * 29., 10. + i as f32 * 10.], 10., 4.7, 4.);
        }
    }
    for j in 0..8 {
        let p = Vec2::new(0., -30.) + radial(j, 8) * 20.;
        s.roundel(PALE, p.into(), &[(5., 20.), (4., 32.), (0., 39.)]);
    }
    s.turn(PALE, [0., -30.], &[(19., 21.), (17., 31.)]);
    s.dome_on(TILE, [0., -30.], 31., 17., 13.);
    s.roundel(GOLD, [0., -30.], &[(1., 44.), (0., 47.)]);
    s.colonnade(PALE, [0., 61., 54.], 0., 9., 11, 1.);
    s.block(STONE, [0., 61., 55., 7.], 9., 10.);
    s.roundel(WHITE, [0., 32.], &[(4., 1.), (4., 3.)]);
}
pub(super) fn umayyad(s: &mut Site) {
    s.block(PALE, [0., 0., 158., 98.], 0., 1.);
    for z in [-9., -24., -39.] {
        s.block(SAND, [0., z, 155., 15.], 1., 17.);
        s.taper(TILE, [0., z, 155., 15.], 17., 23., [155., 0.6]);
    }
    s.block(SAND, [0., -23., 23., 44.], 0., 26.);
    s.taper(PALE, [0., -23., 24., 45.], 26., 32., [1., 45.]);
    s.turn(STONE, [0., -22.], &[(9., 27.), (9., 34.)]);
    s.dome_on(METAL, [0., -22.], 34., 10., 9.);
    s.colonnade(STONE, [0., 39., 144.], 1., 13., 26, 1.4);
    s.block(TILE, [0., 43., 149., 11.], 13., 15.);
    for x in [-73., 73.] {
        s.block(SAND, [x, 21., 11., 44.], 1., 14.);
    }
    minaret(s, PALE, [73., -41.], 77., 4.);
    for (x, z, h) in [(-73., -41., 48.), (-10., 43., 37.)] {
        s.block(SAND, [x, z, 8., 8.], 0., h);
        s.roundel(JADE, [x, z], &[(5., h), (0., h + 9.)]);
    }
    s.roundel(
        STONE,
        [-47., 19.],
        &[(3., 1.), (3., 6.), (6., 6.1), (6., 12.)],
    );
    s.dome_on(METAL, [-47., 19.], 12., 6., 4.);
}
pub(super) fn cordoba(s: &mut Site) {
    s.block([204, 162, 118], [0., 0., 128., 177.], 0., 0.9);
    s.block(SAND, [0., -26., 128., 122.], 0.9, 12.);
    for i in -9..=9 {
        s.taper(
            RED,
            [i as f32 * 6.7, -26., 6.65, 122.],
            12.,
            15.,
            [0.32, 122.],
        );
    }
    for side in [-1., 1.] {
        s.block(SAND, [side * 61., 61., 5., 54.], 0., 9.);
    }
    s.block(SAND, [0., 85., 124., 5.], 0., 9.);
    for i in -5..=5 {
        for j in 0..4 {
            let p = [i as f32 * 10., 42. + 11. * j as f32];
            s.roundel(
                [63, 111, 48],
                p,
                &[(1., 0.9), (1., 3.), (3.5, 5.), (0., 9.)],
            );
        }
    }
    s.block(SAND, [31., 82., 13., 13.], 0., 35.);
    if s.phase != Some("mosque") {
        s.block(PALE, [0., -27., 26., 82.], 12., 28.);
        s.taper(RED, [0., -27., 28., 83.], 28., 37., [0.7, 80.]);
        s.block(PALE, [0., -27., 66., 22.], 12., 29.);
        s.taper(RED, [0., -27., 67., 23.], 29., 36., [64., 1.]);
        s.dome_on(STONE, [0., -27.], 33., 12., 9.);
        if s.phase.is_none() {
            s.block(PALE, [31., 82., 11., 11.], 35., 47.);
            s.dome_on(STONE, [31., 82.], 47., 6., 7.);
        }
    }
}
pub(super) fn jama_masjid(s: &mut Site) {
    s.block(RED, [0., 0., 131., 145.], 0., 6.);
    s.block(PALE, [0., 0., 126., 140.], 6., 7.);
    s.block(WATER, [0., 12., 18., 18.], 7., 7.4);
    for side in [-1., 1.] {
        s.block(RED, [side * 60., 0., 9., 140.], 7., 13.);
        minaret(s, RED, [side * 43., -48.], 47., 4.);
        for i in 0..5 {
            let y = 12. + i as f32 * 5.;
            s.roundel(
                WHITE,
                [side * 43., -48.],
                &[(4. - 0.2 * i as f32, y), (4. - 0.2 * i as f32, y + 1.)],
            );
        }
    }
    s.block(RED, [0., -51., 75., 31.], 7., 22.);
    for x in [-24., 0., 24.] {
        bulb(s, WHITE, [x, -51.], 22., 11.);
        for i in 0..10 {
            let p = Vec2::new(x, -51.);
            let r = radial(i, 10);
            for (a, b) in [
                ((9.3, 22.), (11.1, 26.73)),
                ((11.1, 26.73), (9.56, 30.91)),
                ((9.56, 30.91), (5.38, 34.1)),
                ((5.38, 34.1), (0.6, 37.62)),
            ] {
                s.rod(TILE, point(p + r * a.0, a.1), point(p + r * b.0, b.1), 0.21);
            }
        }
    }
    s.block(RED, [0., -35., 19., 6.], 7., 29.);
    s.taper(DARK, [0., -32., 12., 0.3], 7., 25., [2., 0.3]);
    s.block(RED, [0., 66., 27., 13.], 6., 23.);
    s.block(PALE, [0., 72.5, 18., 0.5], 6., 22.);
    s.block(DARK, [0., 73., 13., 0.6], 6., 15.);
    s.taper(DARK, [0., 73., 13., 0.6], 15., 21., [0.3, 0.6]);
    for x in [-11., 11.] {
        bulb(s, WHITE, [x, 66.], 23., 2.7);
    }
    s.stairs([0., 83., 25., 23.], 0., 6.);
}
pub(super) fn west_sumatra(s: &mut Site) {
    s.block(PALE, [0., 0., 108., 108.], 0., 4.);
    s.block([116, 73, 53], [0., 0., 84., 84.], 4., 16.);
    let roof = |u: f32, v: f32| {
        let x = u * 2. - 1.;
        let z = v * 2. - 1.;
        let corner = (x * z).abs();
        Vec3::new(
            x * (52. + 4. * corner),
            26. - 7. * (x * x + z * z) + 34. * corner.powi(3),
            z * (52. + 4. * corner),
        )
    };
    let n = s.steps(24, 14, 8);
    s.shell(RED, n, n, roof);
    for i in 0..4 {
        let a = radial(i, 4);
        let edge = |u: f32| {
            let q = roof(u, 1.);
            point(a.rotate(q.xz()), q.y)
        };
        s.shell([112, 73, 42], n, 3, |u, v| {
            let p = edge(u);
            let d = a.rotate(Vec2::new(84. * u - 42., 42.));
            point(d, 12.).lerp(p, v)
        });
        for j in 0..n {
            let u = j as f32 / n as f32;
            s.rod(GOLD, edge(u), edge((j + 1) as f32 / n as f32), 0.62);
            if s.near() {
                let foot = point(a.rotate(Vec2::new(84. * u - 42., 42.)), 11.);
                s.rod(GOLD, foot, edge(u), 0.29);
            }
        }
    }
    s.stairs([0., 64., 46., 21.], 0., 4.);
    if s.phase.is_none() {
        s.taper(BRICK, [70., -42., 12., 12.], 0., 70., [7., 7.]);
        s.block(GOLD, [70., -42., 11., 11.], 70., 73.);
        s.taper(RED, [70., -42., 7., 7.], 73., 85., [0.6, 0.6]);
    }
}
pub(super) fn bobo_dioulasso(s: &mut Site) {
    let clay = [194, 155, 107];
    s.block(clay, [0., 0., 38., 31.], 0., 5.);
    for side in [-1., 1.] {
        for i in -5..=5 {
            s.taper(
                SAND,
                [i as f32 * 3.5, side * 15.5, 1.8, 2.],
                0.,
                6.6,
                [0.46, 0.6],
            );
        }
    }
    for (x, z, h) in [(-13., -9., 16.), (10., 11., 20.)] {
        s.taper(clay, [x, z, 10., 10.], 2., h, [3., 3.]);
        s.taper(PALE, [x, z, 3., 3.], h, h + 2., [0.3, 0.3]);
        for i in 0..7 {
            let t = i as f32 / 7.;
            let y = 6. + t * (h - 6.);
            let r = 5.5 - t * 3.;
            for d in [-0.52, 0., 0.52] {
                s.rod(
                    DARK,
                    Vec3::new(x - r, y, z + r * d),
                    Vec3::new(x + r, y, z + r * d),
                    0.18,
                );
                s.rod(
                    DARK,
                    Vec3::new(x + r * d, y, z - r),
                    Vec3::new(x + r * d, y, z + r),
                    0.18,
                );
            }
        }
    }
    for x in [-13., -5., 4.] {
        s.block(DARK, [x, 15.5, 1.7, 0.4], 0., 3.6);
    }
}
