//! São Francisco in Ouro Preto. The towers are round and lean out of the way of the front, like it's
//! something they don't want to spoil. `-x` is the front.
use super::*;

pub(super) fn church(s: &mut Site) {
    s.block(PAVING, [-37., 0., 14., 30.], 0., 0.63);
    if s.phase == Some("begun") {
        for z in [-7.4, 7.4] {
            s.broken(WHITE, [6., z, 42., 1.4], 0., 5.);
        }
        s.broken(WHITE, [27., 0., 1.4, 15.], 0., 7.);
        s.broken(SOAPSTONE, [-15., 0., 1.6, 15.], 0., 2.4);
        for i in 0..6 {
            s.beam(
                OAK,
                Vec3::new(-10. + 7. * i as f32, 0., 9.6),
                Vec3::new(-10. + 7. * i as f32, 8., 9.),
                0.14,
            );
        }
        for i in 0..4 {
            s.block(
                SOAPSTONE,
                [-25. - 1.6 * (i % 2) as f32, -9. + 6. * i as f32, 2.4, 1.6],
                0.,
                1.3,
            );
        }
        folk(
            s,
            &[(-28., -3.), (-22., 4.), (-34., 6.), (0., 1.), (10., -2.)],
            0.,
        );
        return;
    }
    plain_church(s, SOAPSTONE, [-12., 9., 15.4, 12.]);
    s.placed(Vec2::new(18.6, 0.), 0., |s| {
        plain_church(s, SOAPSTONE, [-9.6, 8.6, 11., 10.6])
    });
    for side in [-1., 1.] {
        s.block(WHITE, [14., 7.6 * side, 22., 4.4], 0., 6.);
        s.block(TILES, [14., 7.8 * side, 23., 5.2], 5.9, 6.4);
        round_tower(s, Vec2::new(-10.4, 8.6 * side));
    }
    front(s);
    folk(
        s,
        &[(-34., 1.), (-35., 2.), (-39., -6.), (-33., 9.), (-41., 11.)],
        0.63,
    );
}

fn round_tower(s: &mut Site, p: Vec2) {
    let n = s.steps(20, 12, 8);
    s.post(WHITE, p, &[(3.1, 0.), (3.1, 17.4)], n);
    s.post(SOAPSTONE, p, &[(3.4, 0.), (3.4, 0.9)], n);
    for y in [11.4, 17.2] {
        s.post(
            SOAPSTONE,
            p,
            &[(3.2, y), (3.6, y + 0.3), (3.6, y + 0.7), (0., y + 0.72)],
            n,
        );
    }
    for v in SIDES {
        s.light(SOAPSTONE, point(p + 3.06 * v, 12.7), v, [2.1, 4.], false);
        s.light(DARK, point(p + 3.15 * v, 12.9), v, [1.4, 3.4], false);
        s.post(
            SOAPSTONE,
            p + 2.4 * (v + v.perp()),
            &[(0.3, 17.9), (0.2, 19.4), (0., 20.)],
            5,
        );
    }
    s.post(
        SOAPSTONE,
        p,
        &[
            (2.9, 17.9),
            (2.6, 19.2),
            (1.5, 20.6),
            (0.5, 21.6),
            (0.4, 23.2),
            (0., 24.6),
        ],
        n,
    );
}

/// The front swells out. Aleijadinho cut it, and later on he cut things with the tools tied to his hands.
fn front(s: &mut Site) {
    let bow: Vec<Vec2> = (0..=8)
        .map(|i| {
            Vec2::new(
                -14.6 - 1.7 * (PI * i as f32 / 8.).sin(),
                5.6 - 1.4 * i as f32,
            )
        })
        .chain([Vec2::new(-11., -5.6), Vec2::new(-11., 5.6)])
        .collect();
    s.polygon(WHITE, &bow, 0., 13.4);
    let wide: Vec<Vec2> = bow
        .iter()
        .map(|p| Vec2::new(p.x - 0.4, 1.06 * p.y))
        .collect();
    s.polygon(SOAPSTONE, &wide, 12.8, 13.6);
    s.taper(WHITE, [-14., 0., 2.6, 10.], 13.6, 17., [1.4, 3.]);
    s.taper(SOAPSTONE, [-14., 0., 2.9, 4.], 16.8, 18., [0.8, 0.8]);
    cross(s, Vec2::new(-14., 0.), 17.9, 2.6);
    let f = -16.36;
    let out = Vec2::NEG_X;
    s.light(SOAPSTONE, Vec3::new(f, 0.6, 0.), out, [3.6, 6.2], false);
    s.light(
        [58, 96, 82],
        Vec3::new(f - 0.08, 0.6, 0.),
        out,
        [2.3, 4.8],
        false,
    );
    // A round picture in stone where there ought to be a window.
    s.medal(SOAPSTONE, Vec3::new(f, 10.4, 0.), out, 2.);
    s.medal(tone(SOAPSTONE, 26), Vec3::new(f - 0.08, 10.4, 0.), out, 1.6);
    s.figure(tone(SOAPSTONE, 40), Vec2::new(f - 0.2, 0.3), 9.2, 1.7);
    s.medal(tone(SOAPSTONE, 26), Vec3::new(f - 0.06, 7.6, 0.), out, 0.9);
    for side in [-1., 1.] {
        s.figure(
            tone(SOAPSTONE, 30),
            Vec2::new(f + 0.1, 1.5 * side),
            6.8,
            1.1,
        );
        s.post(
            SOAPSTONE,
            Vec2::new(-15.6, 4.2 * side),
            &[(0.5, 0.), (0.42, 1.2), (0.36, 12.2), (0.6, 12.9)],
            8,
        );
        sash(
            s,
            SOAPSTONE,
            Vec3::new(-15.98, 7.2, 2.9 * side),
            out,
            [1.1, 2.4],
        );
    }
}
