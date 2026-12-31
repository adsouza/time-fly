//! Bom Jesus at Congonhas. There are twelve prophets standing about on the steps, and every one of them's
//! telling somebody off. `-x` is the front, and downhill.
use super::*;

/// Where the prophets stand, from the map: one on every corner of the wall.
const PROPHETS: [[f32; 2]; 12] = [
    [-37.5, -10.],
    [-34.5, -13.],
    [-29.5, -9.],
    [-29.5, -3.],
    [-28.5, 7.],
    [-29.5, 1.],
    [-33.5, 3.],
    [-33.5, -5.],
    [-37.5, -3.],
    [-37.5, 1.],
    [-37.5, 8.],
    [-34.5, 11.],
];

pub(super) fn sanctuary(s: &mut Site) {
    let phase = s.phase.unwrap_or("chapels");
    plain_church(s, SOAPSTONE, [-22., 6., 14., 12.]);
    s.placed(Vec2::new(15., 0.), 0., |s| {
        plain_church(s, SOAPSTONE, [-9., 9., 10., 9.])
    });
    for side in [-1., 1.] {
        Tower {
            at: Vec2::new(-21.6, 6.6 * side),
            half: 2.5,
            foot: 12.6,
            wall: WHITE,
            trim: SOAPSTONE,
            tiers: &[Tier(2.3, 4.4, 1)],
            bells: true,
            cap: (SOAPSTONE, 3.),
        }
        .build(s);
    }
    s.block(WHITE, [-23., 0., 2., 9.], 0., 12.);
    s.taper(WHITE, [-23., 0., 2., 9.], 12., 16.6, [1.4, 1.6]);
    cross(s, Vec2::new(-23., 0.), 16.4, 2.);
    let out = Vec2::NEG_X;
    s.light(
        SOAPSTONE,
        Vec3::new(-24.04, 0.6, 0.),
        out,
        [3.6, 6.2],
        false,
    );
    s.light(
        [64, 104, 128],
        Vec3::new(-24.1, 0.6, 0.),
        out,
        [2.2, 4.8],
        false,
    );
    s.medal(PANE, Vec3::new(-24.04, 11., 0.), out, 1.1);
    for z in [-2.9, 2.9] {
        sash(s, SOAPSTONE, Vec3::new(-24.04, 7.2, z), out, [1.2, 2.3]);
    }
    if phase == "promise" {
        folk(s, &[(-30., 1.), (-31., 2.), (-36., -5.), (-34., 8.)], 0.);
        return;
    }
    // A yard with a wall that goes in and out, and steps up through it.
    s.block([196, 188, 170], [-31., -1., 13., 21.], 0., 1.9);
    for side in [-1., 1.] {
        s.block(WHITE, [-34., -1. + 10.6 * side, 8.4, 0.8], 0., 2.9);
        s.block(WHITE, [-37.6, -1. + 7.8 * side, 0.8, 5.4], 0., 2.9);
    }
    s.stairs([-41., -1., 7., 7.], 0., 1.9);
    for (i, &[x, z]) in PROPHETS.iter().enumerate() {
        s.block(SOAPSTONE, [x, z, 1.3, 1.3], 1.8, 3.4);
        prophet(s, Vec2::new(x, z), 3.4, i);
    }
    if phase == "chapels" {
        // The story, told in little houses on the way up, with life-size wooden people inside.
        for i in 0..6 {
            let p = Vec2::new(-54. - 11. * i as f32, if i % 2 == 0 { 13. } else { -13. });
            chapel(s, p, i);
        }
        for i in 0..5 {
            palm(
                s,
                Vec2::new(-60. - 12. * i as f32, if i % 2 == 0 { -5. } else { 5. }),
                0.,
                14.,
            );
        }
        folk(
            s,
            &[
                (-58., 6.),
                (-59., 7.),
                (-80., -4.),
                (-46., -3.),
                (-100., 2.),
                (-47., 5.),
            ],
            0.,
        );
    } else {
        folk(s, &[(-46., 1.), (-47., 2.), (-50., -6.), (-49., 9.)], 0.);
    }
    folk(s, &[(-27., -1.)], 1.9);
}

fn prophet(s: &mut Site, p: Vec2, y: f32, i: usize) {
    let c = tone(SOAPSTONE, 8 * (i % 3) as i32);
    let v = Vec2::from_angle(PI + 0.9 * (i as f32 * 1.7).sin());
    s.post(
        c,
        p,
        &[(0.55, y), (0.42, y + 0.9), (0.52, y + 1.7), (0.18, y + 2.)],
        7,
    );
    s.boulder(c, p, y + 1.95, 0.24);
    s.post(c, p, &[(0.34, y + 2.25), (0.3, y + 2.5), (0., y + 2.52)], 7);
    // One arm's up, and there's a letter in the other hand.
    s.beam(
        c,
        point(p + 0.3 * v.perp(), y + 1.6),
        point(p + 0.5 * v.perp() + 0.4 * v, y + 2.3),
        0.11,
    );
    s.block(
        tone(c, 26),
        [p.x + 0.5 * v.x, p.y + 0.5 * v.y, 0.3, 0.3],
        y + 0.5,
        y + 1.3,
    );
}

fn chapel(s: &mut Site, p: Vec2, i: usize) {
    s.block(WHITE, [p.x, p.y, 6.4, 6.4], 0., 5.);
    s.block(SOAPSTONE, [p.x, p.y, 6.9, 6.9], 4.7, 5.2);
    s.taper(TILES, [p.x, p.y, 6.4, 6.4], 5.2, 7.6, [0.7, 0.7]);
    s.post(
        SOAPSTONE,
        p,
        &[(0.36, 7.4), (0.2, 8.2), (0.3, 8.4), (0., 9.)],
        6,
    );
    let v = Vec2::new(0., if i.is_multiple_of(2) { -1. } else { 1. });
    s.light(SOAPSTONE, point(p + 3.23 * v, 0.3), v, [2.2, 3.6], false);
    s.light(
        [64, 104, 128],
        point(p + 3.29 * v, 0.3),
        v,
        [1.5, 2.9],
        false,
    );
    for a in SIDES {
        s.post(
            SOAPSTONE,
            p + 3. * (a + a.perp()),
            &[(0.3, 5.2), (0.2, 6.), (0., 6.5)],
            5,
        );
    }
}
