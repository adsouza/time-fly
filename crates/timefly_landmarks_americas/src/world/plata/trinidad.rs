//! Trinidad. The roof fell in, and there's a row of stone angels still playing. `-x` is the front.
use super::*;

pub(super) fn church(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    let whole = phase == "new";
    if whole {
        s.block([214, 178, 150], [0., 0., 76., 40.], 0., 8.);
        s.block([214, 178, 150], [0., 0., 76., 15.], 7.9, 13.);
        s.ridged(TILES, [-8., 0., 60., 17.], 12.8, 3.8);
        for side in [-1., 1.] {
            s.block(TILES, [0., 13.8 * side, 77., 13.6], 7.9, 8.6);
            for i in 0..8 {
                sash(
                    s,
                    SAND,
                    Vec3::new(-30. + 8.4 * i as f32, 3.4, 20.03 * side),
                    Vec2::new(0., side),
                    [1.5, 2.4],
                );
            }
        }
        s.block([214, 178, 150], [26., 0., 17., 17.], 12.9, 17.);
        s.dome_on(TILES, [26., 0.], 17., 7.4, 7.);
        s.post(
            LIME,
            Vec2::new(26., 0.),
            &[(1.2, 23.6), (1., 26.), (0., 27.6)],
            8,
        );
        s.block([214, 178, 150], [-38., 0., 2.4, 41.], 0., 9.);
        s.taper([214, 178, 150], [-38., 0., 2.4, 24.], 9., 17., [2., 5.]);
        cross(s, Vec2::new(-38., 0.), 16.9, 2.2);
        let out = Vec2::NEG_X;
        for z in [-13., 0., 13.] {
            arch(
                s,
                SAND,
                Vec3::new(-39.24, 0.4, z),
                out,
                [
                    if z == 0. { 3.4 } else { 2.4 },
                    if z == 0. { 6. } else { 4.4 },
                ],
            );
        }
        for z in [-7., 7.] {
            s.block(SAND, [-39.4, z, 0.8, 1.2], 0., 9.);
            s.figure(tone(SAND, 26), Vec2::new(-39.5, z), 9., 1.9);
        }
        band(s, 12.98);
        folk(
            s,
            &[
                (-46., 2.),
                (-47., 3.),
                (-49., -6.),
                (-45., 9.),
                (-51., 1.),
                (-48., 14.),
                (-44., -12.),
            ],
            0.,
        );
        return;
    }
    s.block([176, 128, 98], [0., 0., 76., 40.], 0., 0.62);
    for side in [-1., 1.] {
        s.broken(
            SAND,
            [-4., 19. * side, 68., 1.8],
            0.,
            if phase == "fallen" { 5.4 } else { 3.6 },
        );
        for i in 0..6 {
            s.broken(
                SAND,
                [-28. + 9. * i as f32, 7. * side, 2.6, 2.6],
                0.,
                2. + (i * 5 % 4) as f32,
            );
        }
        // The end by the altar's the bit that stayed up.
        s.block(SAND, [28., 8.6 * side, 19., 2.2], 0., 11.);
        s.block(tone(SAND, 16), [28., 8.6 * side, 19.6, 2.9], 10.6, 11.4);
        arch(
            s,
            tone(SAND, 16),
            Vec3::new(28., 0.7, 7.46 * side),
            Vec2::new(0., -side),
            [2., 4.],
        );
    }
    s.block(SAND, [38.4, 0., 2.2, 19.4], 0., 11.);
    s.block(tone(SAND, 16), [38.2, 0., 3., 20.], 10.6, 11.4);
    s.broken(SAND, [-38., 0., 2.4, 40.], 0., 4.6);
    band(s, 8.6);
    s.block(tone(SAND, 20), [33., 0., 2., 4.], 0.6, 1.8);
    if phase == "fallen" {
        for i in 0..s.steps(26, 14, 7) {
            let p = Vec2::new(
                -32. + 58. * ((i * 11 % 26) as f32 / 26.),
                -14. + 28. * ((i * 7 % 26) as f32 / 26.),
            );
            s.block(
                tone(SAND, 10 * (i % 3) as i32 - 10),
                [p.x, p.y, 2.2, 1.5],
                0.4,
                1.1 + 0.3 * (i % 3) as f32,
            );
        }
        for (x, z, h) in [
            (-16., 11., 8.),
            (6., -12., 10.),
            (-30., -3., 7.),
            (16., 2., 6.),
        ] {
            s.tree(Vec2::new(x, z), 0.5, h);
        }
    } else {
        // They've put the stones back in piles, with numbers on.
        for i in 0..5 {
            s.block(SAND, [-26. + 9. * i as f32, 24.5, 4., 2.], 0., 1.2);
        }
        folk(s, &[(-8., 1.), (-9., 2.), (18., -1.), (-46., 4.)], 0.63);
    }
}

/// The angels go all the way round the altar end, over the arches. They've got a harp and a trumpet and a
/// small piano.
fn band(s: &mut Site, y: f32) {
    let c = tone(SAND, 34);
    for side in [-1., 1.] {
        let z = if y > 12. { 7.7 } else { 7.3 } * side;
        for i in 0..s.steps(8, 8, 4) {
            let x = 20.6 + 2.1 * i as f32;
            let p = Vec2::new(x, z);
            s.post(c, p, &[(0.36, y - 1.6), (0.24, y - 0.7), (0.1, y - 0.5)], 6);
            s.boulder(c, p, y - 0.42, 0.2);
            if s.near() {
                s.beam(
                    c,
                    point(p, y - 0.9),
                    Vec3::new(x + 0.6, y - 0.4, z - 0.2 * side),
                    0.07,
                );
                s.beam(c, point(p, y - 0.8), Vec3::new(x - 0.7, y - 0.3, z), 0.12);
            }
        }
    }
}
