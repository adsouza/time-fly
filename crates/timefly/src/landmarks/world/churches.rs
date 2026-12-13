//! Church silhouettes, including earlier states of the same sites.
use super::*;

fn spire(s: &mut Site, p: [f32; 2], w: f32, lo: f32, bell: f32, top: f32) {
    let [x, z] = p;
    s.block(WHITE, [x, z, w, w], lo, bell);
    s.taper(TILE, [x, z, w + 0.6, w + 0.6], bell, top, [0.15, 0.15]);
    if s.near() {
        for d in [-1., 1.] {
            s.block(
                DARK,
                [x + d * w / 2., z, 0.18, w * 0.37],
                bell - w * 0.86,
                bell - 0.8,
            );
            s.block(
                DARK,
                [x, z + d * w / 2., w * 0.37, 0.18],
                bell - w * 0.86,
                bell - 0.8,
            );
        }
    }
}
pub(super) fn hallgrimskirkja(s: &mut Site) {
    s.block(WHITE, [7., 0., 59., 24.], 0., 17.);
    s.taper(METAL, [7., 0., 60., 25.], 17., 26., [60., 0.4]);
    s.turn(PALE, [34., 0.], &[(9., 0.), (9., 17.), (0., 24.)]);
    let n = s.steps(20, 10, 5);
    for sign in [-1., 1.] {
        for i in 0..n {
            let t = i as f32 / n as f32;
            let y = 7. + 45. * (1. - t).powf(3.);
            s.block(
                if i % 2 == 0 { WHITE } else { [198, 197, 186] },
                [
                    -25. + 6. * t,
                    sign * (5. + (i as f32 + 0.5) * 21. / n as f32),
                    10. - 5. * t,
                    21. / n as f32,
                ],
                0.,
                y,
            );
        }
    }
    spire(s, [-28., 0.], 11., 0., 63., 74.5);
    s.block(DARK, [-33.6, 0., 0.4, 4.], 0., 14.);
    if s.full() {
        for i in -2..=2 {
            s.block(METAL, [-33.8, i as f32 * 1.25, 0.6, 0.42], 16., 53.);
        }
        s.beam(
            WHITE,
            Vec3::new(-34., 56., 0.),
            Vec3::new(-34.4, 56., 0.),
            2.1,
        );
    }
}

pub(super) fn las_lajas(s: &mut Site) {
    // The walled cut puts the river below the two abutments. Leave the arch open.
    s.block(WATER, [0., 0., 111., 43.], 0., 0.8);
    for x in [-43., 43.] {
        s.taper(STONE, [x, 0., 26., 44.], 0., 43., [20., 43.]);
    }
    s.block(STONE, [0., 0., 90., 12.], 40., 44.);
    let n = s.steps(30, 14, 7);
    let curve = |i: usize| {
        let a = PI * i as f32 / n as f32;
        Vec3::new(34. * a.cos(), 6. + 33. * a.sin(), 0.)
    };
    for i in 0..n {
        let (a, b) = (curve(i), curve(i + 1));
        for z in [-5., 5.] {
            s.beam(PALE, a + Vec3::Z * z, b + Vec3::Z * z, 1.6);
            s.block(STONE, [a.x, z, 1.2, 1.3], a.y, 41.);
        }
    }
    s.block(TILE, [-27., 0., 43., 22.], 40., 48.);
    if s.phase.is_some() {
        return;
    }
    s.block(STONE, [-27., 0., 40., 17.], 48., 69.);
    s.taper(TILE, [-27., 0., 41., 18.], 69., 78., [41., 0.8]);
    spire(s, [-32., 0.], 7., 68., 82., 95.);
    for z in [-8., 8.] {
        spire(s, [-8., z], 5., 48., 73., 88.);
        for i in 0..6 {
            let x = -15. - 6. * i as f32;
            s.block(WHITE, [x, z, 1.2, 4.], 48., 71.);
            if s.near() {
                s.block(GLASS, [x + 3., z, 3., 1.5], 53., 66.);
            }
        }
    }
}

fn onion(s: &mut Site, p: Vec2, y: f32, r: f32) {
    let head = y + 2.2 * r;
    s.turn(
        [149, 139, 121],
        p.to_array(),
        &[
            (r * 0.55, y),
            (r, y + r * 0.65),
            (r * 0.88, y + r * 1.22),
            (r * 0.28, y + r * 1.82),
            (0.1, head),
        ],
    );
    s.rod(DARK, point(p, head), point(p, head + 1.7), 0.11);
    if s.near() {
        s.rod(
            DARK,
            point(p, head + 1.) - Vec3::X * 0.6,
            point(p, head + 1.) + Vec3::X * 0.6,
            0.1,
        );
    }
}
pub(super) fn kizhi(s: &mut Site) {
    let wood = [113, 83, 62];
    let centre = Vec2::new(38., 0.);
    for (count, y, d, r) in [
        (8, 10., 10., 2.6),
        (8, 16., 7., 2.2),
        (4, 22., 4., 2.),
        (1, 28., 0., 2.7),
    ] {
        s.turn(
            wood,
            centre.to_array(),
            &[(d + r, 0.), (d + r, y - 3.), (d + 0.9, y)],
        );
        for i in 0..count {
            onion(s, centre + radial(i, count) * d, y, r);
        }
    }
    s.block(wood, [21., 0., 16., 12.], 0., 8.);
    onion(s, Vec2::new(17., 0.), 8., 2.1);
    if s.phase == Some("single") {
        return;
    }
    s.block(wood, [-40., 0., 40., 16.], 0., 9.);
    s.taper(TILE, [-40., 0., 42., 18.], 9., 13., [33., 2.]);
    s.turn(wood, [-32., 0.], &[(9., 6.), (9., 14.), (5., 17.)]);
    for i in 0..8 {
        onion(s, Vec2::new(-32., 0.) + radial(i, 8) * 7., 14., 1.7);
    }
    onion(s, Vec2::new(-32., 0.), 17., 2.4);
    if s.phase.is_none() {
        s.turn(
            wood,
            [0., 14.],
            &[(5., 0.), (5., 18.), (6., 18.5), (6., 22.), (1., 28.)],
        );
        onion(s, Vec2::new(0., 14.), 28., 1.25);
    }
}

pub(super) fn florence_duomo(s: &mut Site) {
    let green = [74, 109, 96];
    let p = Vec2::new(46., 0.);
    s.block(WHITE, [-19., 0., 96., 40.], 0., 33.);
    s.taper(RED, [-19., 0., 98., 42.], 33., 45., [98., 2.]);
    for d in [Vec2::X, Vec2::Y, Vec2::NEG_Y] {
        let a = p + d * 27.;
        s.turn(
            WHITE,
            a.to_array(),
            &[(19., 0.), (19., 30.), (15., 39.), (0., 46.)],
        );
    }
    // Eight planar sails. Keep the marble ribs aligned with the vertices.
    let profile = [(27., 53.), (26., 65.), (22., 77.), (15., 89.), (6., 98.)];
    for (c, ring) in [(WHITE, &[(28., 0.), (28., 53.)][..]), (RED, &profile)] {
        super::super::parts::lathe(s.m.part(c), p, ring, 8, 0.);
    }
    for ab in [(0., 54., 25.), (54., 78., 23.), (78., 97., 13.)] {
        s.m.collide(
            point(p, (ab.0 + ab.1) / 2.),
            Vec3::new(ab.2 * 2., ab.1 - ab.0, ab.2 * 2.),
        );
    }
    for i in 0..8 {
        for pair in profile.windows(2) {
            let at = |(r, y)| point(p + radial(i, 8) * r, y);
            s.rod(WHITE, at(pair[0]), at(pair[1]), 0.74);
        }
    }
    s.turn(WHITE, p.to_array(), &[(6., 97.), (5., 105.), (0.6, 116.)]);
    s.block(WHITE, [-58., 32., 15., 15.], 0., 85.);
    s.turn(
        WHITE,
        [-91., 0.],
        &[(16., 0.), (16., 21.), (3., 29.), (2., 33.)],
    );
    if s.near() {
        for i in 1..10 {
            let y = i as f32 * 8.;
            s.block(green, [-58., 32., 15.3, 15.3], y, y + 1.);
        }
        for d in [-1., 1.] {
            for j in 0..9 {
                s.block(green, [-60. + j as f32 * 10., 20. * d, 1.2, 1.2], 0., 33.);
            }
        }
    }
    if s.phase.is_none() {
        for z in [-12., 0., 12.] {
            s.block(green, [-67., z, 1.6, 9.], 0., 17.);
            s.taper(PALE, [-67., z, 2., 11.], 17., 25., [2., 0.2]);
            s.block(DARK, [-68., z, 1., 6.], 0., 13.);
        }
    }
}
