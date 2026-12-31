//! Santa Bárbara in Mompox, on the river. The tower's got a balcony all the way round, like somebody's
//! house, and lions. `-x` is the front.
use super::*;

const MUSTARD: Colour = [230, 178, 84];
const RED: Colour = [172, 66, 54];
const WHITE: Colour = [244, 240, 228];

pub(super) fn church(s: &mut Site) {
    s.block([196, 180, 150], [-30., 0., 24., 44.], 0., 0.63);
    if s.phase == Some("mud") {
        s.block([188, 156, 118], [4., 0., 24., 9.], 0., 3.4);
        s.ridged([176, 150, 100], [4., 0., 27., 12.4], 2.8, 5.4);
        pane(s, OAK, Vec3::new(-8.04, 0.2, 0.), Vec2::NEG_X, [2.2, 2.7]);
        cross(s, Vec2::new(-9., 0.), 7.8, 1.6);
        for (x, z) in [(-2., 15.), (10., -16.), (-14., -15.)] {
            hut(s, [x, z, 7., 5.], 0., 2.2);
        }
        s.placed(Vec2::new(-36., 14.), 1.2, |s| boat(s, 7., 0.6));
        palm(s, Vec2::new(20., 14.), 0., 12.);
        folk(s, &[(-14., 2.), (-15., 3.), (-20., -6.), (-30., 12.)], 0.63);
        return;
    }
    s.block(MUSTARD, [2., 0., 36., 20.], 0., 6.6);
    s.block(WHITE, [2., 0., 36.4, 20.4], 0., 1.);
    s.ridged(TILES, [2., 0., 37.6, 21.6], 6.5, 6.2);
    for side in [-1., 1.] {
        for i in 0..5 {
            sash(
                s,
                WHITE,
                Vec3::new(-10. + 6. * i as f32, 2.2, 10.03 * side),
                Vec2::new(0., side),
                [1.4, 2.8],
            );
        }
    }
    front(s);
    tower(s);
    for (x, z, h) in [(-26., -17., 11.), (-22., 19., 13.), (26., 14., 12.)] {
        palm(s, Vec2::new(x, z), 0.4, h);
    }
    folk(
        s,
        &[(-22., 2.), (-23., 3.), (-26., -6.), (-30., 8.), (-20., -9.)],
        0.63,
    );
}

fn front(s: &mut Site) {
    let x = -16.6;
    let out = Vec2::NEG_X;
    s.block(MUSTARD, [x, 0., 1.6, 20.], 0., 9.);
    s.block(WHITE, [x, 0., 2., 20.6], 8.8, 9.3);
    s.block(MUSTARD, [x, 0., 1.4, 11.], 9.2, 12.);
    s.taper(MUSTARD, [x, 0., 1.4, 11.], 12., 15.6, [1.2, 2.]);
    let f = x - 0.83;
    for (z, w, h) in [(0., 3.2, 5.2), (-6.6, 2.2, 3.8), (6.6, 2.2, 3.8)] {
        s.light(WHITE, Vec3::new(f, 0.6, z), out, [w + 0.9, h + 0.6], false);
        s.light(RED, Vec3::new(f - 0.06, 0.6, z), out, [w, h], false);
    }
    s.light(WHITE, Vec3::new(f + 0.08, 9.6, 0.), out, [2.2, 2.8], false);
    s.figure([206, 120, 104], Vec2::new(f - 0.1, 0.), 9.8, 2.);
    if s.near() {
        for side in [-1., 1.] {
            s.post(
                WHITE,
                Vec2::new(x, 5.4 * side),
                &[(0.4, 9.2), (0.24, 10.4), (0.4, 11.), (0., 11.8)],
                6,
            );
            flower(s, Vec3::new(f - 0.04, 7., 3.4 * side));
        }
    }
}

/// A plaster flower.
fn flower(s: &mut Site, p: Vec3) {
    for i in 0..5 {
        let v = Vec2::from_angle(TAU * i as f32 / 5.);
        s.medal(
            WHITE,
            p + Vec3::new(0., 0.5 * v.y, 0.5 * v.x),
            Vec2::NEG_X,
            0.34,
        );
    }
    s.medal(RED, p - 0.05 * Vec3::X, Vec2::NEG_X, 0.26);
}

fn tower(s: &mut Site) {
    let p = Vec2::new(-15., -13.6);
    let ring = |r: f32| -> Vec<Vec2> {
        (0..8)
            .map(|i| p + r * Vec2::from_angle((i as f32 + 0.5) * PI / 4.))
            .collect()
    };
    s.polygon(MUSTARD, &ring(4.4), 0., 12.);
    s.polygon(WHITE, &ring(4.6), 0., 1.);
    s.polygon(MUSTARD, &ring(3.9), 12., 17.6);
    s.polygon(WHITE, &ring(4.3), 17.4, 18.);
    // The balcony.
    s.polygon(OAK, &ring(6.1), 11.8, 12.1);
    s.polygon(TILES, &ring(6.2), 15.4, 15.7);
    for i in 0..8 {
        let v = Vec2::from_angle(i as f32 * PI / 4.);
        let corner = p + 5.8 * Vec2::from_angle((i as f32 + 0.5) * PI / 4.);
        let next = p + 5.8 * Vec2::from_angle((i as f32 + 1.5) * PI / 4.);
        s.block(OAK, [corner.x, corner.y, 0.26, 0.26], 12., 15.5);
        s.beam(OAK, point(corner, 13.1), point(next, 13.1), 0.09);
        for k in 0..s.steps(6, 0, 0) {
            let q = corner.lerp(next, (k as f32 + 0.5) / 6.);
            s.rod(OAK, point(q, 12.1), point(q, 13.1), 0.05);
        }
        s.light(DARK, point(p + 3.64 * v, 12.2), v, [1.5, 2.8], false);
        s.light(DARK, point(p + 3.64 * v, 15.9), v, [0.9, 1.2], false);
        s.light(WHITE, point(p + 4.1 * v, 7.6), v, [1.5, 2.6], false);
        s.light(RED, point(p + 4.16 * v, 7.8), v, [1., 2.1], false);
        if s.near() {
            lion(s, p + 4.3 * v, 4.4, v);
        }
    }
    s.dome_on(MUSTARD, [p.x, p.y], 17.9, 3.6, 3.6);
    s.post(
        WHITE,
        p,
        &[(1., 21.2), (0.9, 22.6), (1.2, 22.7), (0., 24.)],
        8,
    );
    cross(s, p, 23.8, 1.6);
}

/// A lion with his eyes wide open, stuck on the wall. Whoever made him hadn't met one.
fn lion(s: &mut Site, p: Vec2, y: f32, out: Vec2) {
    s.medal([206, 148, 70], point(p, y + 0.8), out, 0.7);
    s.medal(MUSTARD, point(p + 0.08 * out, y + 0.8), out, 0.46);
    for t in [-0.17, 0.17] {
        s.medal(
            WHITE,
            point(p + 0.13 * out + t * out.perp(), y + 0.92),
            out,
            0.12,
        );
        s.medal(
            DARK,
            point(p + 0.17 * out + t * out.perp(), y + 0.92),
            out,
            0.06,
        );
    }
}
