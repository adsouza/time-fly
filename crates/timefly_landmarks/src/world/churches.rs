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
    use super::florence::{self, DOME, DRUM_TOP_M, OCTAGON_C as P, PHASE};
    let green = [74, 109, 96];
    // Up close the cathedral is hollow, open to the fly through its west portals.
    let hollow = s.near();
    if hollow {
        florence::build(s);
        // The nave's roof stops at the octagon's west face.
        let east = P.x - 25.87;
        let west = -68.;
        let mid = (east + west) / 2.;
        s.taper(
            RED,
            [mid, 0., east - west, 42.],
            33.,
            45.,
            [east - west, 2.],
        );
    } else {
        s.block(WHITE, [-19., 0., 96., 40.], 0., 33.);
        s.taper(RED, [-19., 0., 98., 42.], 33., 45., [98., 2.]);
        for d in [Vec2::X, Vec2::Y, Vec2::NEG_Y] {
            let a = P + d * 27.;
            s.turn(
                WHITE,
                a.to_array(),
                &[(19., 0.), (19., 30.), (15., 39.), (0., 46.)],
            );
        }
        // Eight planar sails. Keep the marble ribs aligned with the vertices.
        for (c, ring) in [(WHITE, &[(28., 0.), (28., DRUM_TOP_M)][..]), (RED, &DOME)] {
            super::super::parts::lathe(s.m.part(c), P, ring, 8, PHASE);
        }
        for ab in [(0., 54., 25.), (54., 78., 23.), (78., 97., 13.)] {
            s.m.collide(
                point(P, (ab.0 + ab.1) / 2.),
                Vec3::new(ab.2 * 2., ab.1 - ab.0, ab.2 * 2.),
            );
        }
    }
    for i in 0..8 {
        let out = Vec2::from_angle(PHASE + TAU * i as f32 / 8.);
        for pair in DOME.windows(2) {
            let at = |(r, y)| point(P + out * r, y);
            s.rod(WHITE, at(pair[0]), at(pair[1]), 0.74);
        }
    }
    s.turn(WHITE, P.to_array(), &[(6., 97.), (5., 105.), (0.6, 116.)]);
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
            if hollow {
                // The portal's green frame round its open door.
                let (_, half, head) = florence::portals()
                    .into_iter()
                    .find(|p| p.0 == z)
                    .expect("a portal");
                for d in [-1., 1.] {
                    let w = 4.5 - half;
                    s.block(green, [-67.4, z + d * (half + w / 2.), 0.8, w], 0., 17.);
                }
                s.block(green, [-67.4, z, 0.8, 2. * half], head, 17.);
            } else {
                s.block(green, [-67., z, 1.6, 9.], 0., 17.);
                s.block(DARK, [-68., z, 1., 6.], 0., 13.);
            }
            s.taper(PALE, [-67., z, 2., 11.], 17., 25., [2., 0.2]);
        }
    }
}

// Axial churches. The local -X end faces the square. Keep the buttresses,
// clerestory, transepts and ambulatory distinct from the towers at the west end.
fn nave(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], h: f32, rise: f32, bays: usize) {
    s.block(c, [x, z, l, w], 0., h);
    s.taper(TILE, [x, z, l + 0.8, w + 0.8], h, h + rise, [l + 0.8, 0.25]);
    for d in [-1., 1.] {
        let side = z + d * w * 0.5;
        s.block(c, [x, side, l, w * 0.45], 0., 0.57 * h);
        s.taper(METAL, [x, side, l, w * 0.48], 0.57 * h, 0.71 * h, [l, 0.2]);
        if !s.near() {
            continue;
        }
        for j in 0..bays {
            let step = l / bays as f32;
            let px = x - l / 2. + step * (0.5 + j as f32);
            s.block(GLASS, [px, side, step * 0.48, 0.28], h * 0.73, h * 0.94);
            s.block(
                GLASS,
                [px, side + d * w * 0.225, step * 0.39, 0.28],
                h * 0.19,
                h * 0.48,
            );
            let foot = Vec3::new(px + step * 0.4, h * 0.57, side + d * w * 0.28);
            s.block(c, [foot.x, foot.z, step * 0.18, w * 0.13], 0., foot.y);
            if s.full() {
                s.beam(c, foot, Vec3::new(foot.x, h * 0.92, side), w * 0.035);
            }
        }
    }
}
fn dome(s: &mut Site, p: [f32; 2], base: f32, r: f32) {
    let mut profile = vec![(r, base), (r * 1.06, base + 1.)];
    let n = s.steps(12, 7, 4);
    for j in 0..=n {
        let a = j as f32 * 1.48 / n as f32;
        profile.push((r * a.cos(), base + 2. + r * 1.13 * a.sin()));
    }
    s.turn([87, 136, 129], p, &profile);
    if s.near() {
        for i in 0..16 {
            let pos = |(radius, y)| point(Vec2::from(p) + radial(i, 16) * radius, y);
            for ab in profile[2..].windows(2) {
                s.rod(PALE, pos(ab[0]), pos(ab[1]), r * 0.014);
            }
        }
    }
}
fn cross(s: &mut Site, p: [f32; 2], lo: f32, h: f32) {
    let at = |t| point(Vec2::from(p), lo + t * h);
    s.beam([200, 155, 55], at(0.), at(1.), h * 0.045);
    s.beam(
        [200, 155, 55],
        at(0.65) - Vec3::X * h * 0.24,
        at(0.65) + Vec3::X * h * 0.24,
        h * 0.045,
    );
}
pub(super) fn yamoussoukro(s: &mut Site) {
    s.turn(
        WHITE,
        [49., 0.],
        &[
            (107., 0.),
            (107., 4.),
            (79., 5.),
            (79., 35.),
            (84., 37.),
            (51., 39.),
            (51., 65.),
        ],
    );
    s.turn(GLASS, [49., 0.], &[(50., 39.), (50., 66.)]);
    dome(s, [49., 0.], 65., 51.);
    s.turn(PALE, [49., 0.], &[(9., 124.), (8., 138.), (4., 142.)]);
    cross(s, [49., 0.], 142., 16.);
    for i in 0..s.steps(48, 24, 12) {
        let d = radial(i, s.steps(48, 24, 12));
        let p = d * 81. + Vec2::X * 49.;
        s.block(PALE, [p.x, p.y, 3., 3.], 4., 37.);
        let q = d * 51. + Vec2::X * 49.;
        s.block(WHITE, [q.x, q.y, 2.2, 2.2], 39., 67.);
    }
    for d in [-1., 1.] {
        let n = s.steps(46, 28, 13);
        let at = |i: usize| {
            let a = i as f32 / n as f32 * 2.2;
            Vec2::new(
                -69. - 91. * (a - 1.1).sin(),
                d * (43. + 99. * (a - 1.1).cos()),
            )
        };
        for i in 0..n {
            let p = at(i);
            castles::segment(&mut s.m, WHITE, p, at(i + 1), 18., 21., 10.);
            s.block(PALE, [p.x, p.y, 2.5, 2.5], 0., 18.);
        }
    }
}
pub(super) fn cologne_cathedral(s: &mut Site) {
    let stone = [109, 103, 94];
    let finished = s.phase.is_none();
    nave(s, stone, [39., 0., 43., 26.], 45., 16., 5);
    s.turn(stone, [56., 0.], &[(20., 0.), (20., 44.), (0., 61.)]);
    if !finished {
        s.block(stone, [-29., 0., 85., 42.], 0., 10.);
        s.block(stone, [-56., 17., 23., 23.], 0., 54.);
        s.beam(
            BRICK,
            Vec3::new(-56., 54., 17.),
            Vec3::new(-56., 68., 17.),
            1.,
        );
        s.beam(
            BRICK,
            Vec3::new(-56., 68., 17.),
            Vec3::new(-38., 55., 17.),
            1.,
        );
        return;
    }
    nave(s, stone, [-17., 0., 82., 25.], 45., 16., 9);
    s.block(stone, [16., 0., 30., 86.], 0., 46.);
    s.taper(TILE, [16., 0., 31., 87.], 46., 61., [1., 87.]);
    spire(s, [16., 0.], 7., 60., 76., 109.);
    for d in [-1., 1.] {
        let z = d * 18.;
        s.block(stone, [-58., z, 25., 25.], 0., 88.);
        s.turn(TILE, [-58., z], &[(12., 88.), (10., 105.), (0., 157.)]);
        for j in 0..8 {
            let dir = radial(j, 8);
            let p = Vec2::new(-58., z);
            s.rod(STONE, point(p + dir * 13., 88.), point(p, 157.), 0.75);
            if s.near() {
                let q = p + dir * 14.;
                s.turn(stone, q.to_array(), &[(1.6, 0.), (1.6, 92.), (0., 112.)]);
            }
        }
        for y in [20., 43., 65.] {
            s.block(DARK, [-70.6, z, 0.6, 10.], y, y + 16.);
            s.block(stone, [-71., z, 0.7, 1.2], y, y + 16.);
        }
    }
}
pub(super) fn maringa_cathedral(s: &mut Site) {
    s.turn(
        PALE,
        [0., 0.],
        &[(26., 0.), (26., 6.), (21., 11.), (12., 43.)],
    );
    let n = 16;
    for i in 0..n {
        let a = radial(i, n);
        let b = radial(i + 1, n);
        let foot = point(a * 29., 0.);
        s.beam(WHITE, foot, point(a * 1.3, 114.), 1.2);
        if s.near() {
            s.rod(WHITE, point(a * 23., 24.), point((a + b) * 6.5, 65.), 0.9);
            s.rod(WHITE, point(b * 23., 24.), point((a + b) * 6.5, 65.), 0.9);
        }
    }
    s.turn(WHITE, [0., 0.], &[(8., 89.), (1.7, 115.)]);
    cross(s, [0., 0.], 115., 9.);
}
pub(super) fn saint_joseph_oratory(s: &mut Site) {
    for i in 0..s.steps(36, 15, 6) {
        let t = (i + 1) as f32 / s.steps(36, 15, 6) as f32;
        s.block(
            STONE,
            [(-109. + t * 78. - 30.) / 2., 0., 79. - 78. * t, 30.],
            0.,
            t * 21.,
        );
    }
    s.block(PALE, [16., 0., 128., 72.], 0., 25.);
    if s.phase.is_some() {
        return;
    }
    s.block(WHITE, [20., 0., 110., 58.], 25., 53.);
    for i in 0..8 {
        s.block(PALE, [-40., (i as f32 - 3.5) * 7., 3., 3.], 25., 53.);
    }
    s.taper(WHITE, [-38., 0., 14., 59.], 53., 64., [14., 1.]);
    s.turn(
        PALE,
        [40., 0.],
        &[(38., 24.), (38., 61.), (32., 66.), (32., 78.)],
    );
    dome(s, [40., 0.], 78., 32.);
    s.turn([87, 136, 129], [40., 0.], &[(5., 115.), (4., 123.)]);
    cross(s, [40., 0.], 123., 6.);
}
pub(super) fn paoay_church(s: &mut Site) {
    s.block([191, 157, 110], [4., -8., 64., 25.], 0., 13.);
    s.taper(RED, [4., -8., 66., 26.], 13., 21., [66., 0.6]);
    for sign in [-1., 1.] {
        for i in 0..9 {
            let x = -27. + 7.8 * i as f32;
            let z = -8. + sign * 14.;
            s.taper(PALE, [x, z, 4., 14.], 0., 9., [3., 6.]);
            s.taper(PALE, [x, z, 3., 6.], 9., 15., [2., 2.]);
        }
    }
    s.taper(PALE, [-29., -8., 3., 31.], 0., 22., [3., 6.]);
    s.block(DARK, [-30.6, -8., 0.6, 5.], 0., 7.);
    s.turn(
        STONE,
        [-39., 23.],
        &[
            (8., 0.),
            (7., 11.),
            (8., 12.),
            (6., 13.),
            (6., 22.),
            (7., 23.),
            (5., 24.),
            (5., 30.),
            (0., 35.),
        ],
    );
}
pub(super) fn good_shepherd_tekapo(s: &mut Site) {
    s.block(STONE, [0., 0., 12., 5.6], 0., 3.6);
    s.taper(TILE, [0., 0., 12.6, 6.], 3.6, 6.8, [12.6, 0.2]);
    s.block(GLASS, [6., 0., 0.3, 3.5], 1., 3.4);
    if s.near() {
        for z in [-2.8, 2.8] {
            for x in [-3.8, -0.8, 2.2, 4.2] {
                s.block(GLASS, [x, z, 0.8, 0.3], 1.1, 3.);
                s.taper(STONE, [x + 0.9, z, 0.55, 1.2], 0., 3., [0.48, 0.5]);
            }
        }
    }
    s.block(STONE, [-6., 0., 1., 2.7], 3., 7.);
    for z in [-0.8, 0.8] {
        s.block(STONE, [-6., z, 1., 0.55], 7., 8.4);
    }
    s.taper(TILE, [-6., 0., 1.2, 2.4], 8.4, 9.4, [1.2, 0.1]);
    s.turn(BRICK, [-6., 0.], &[(0.4, 7.3), (0.2, 8.3)]);
    s.block(DARK, [-6.1, 0., 0.4, 1.7], 0., 2.7);
}

// Tange's eight ruled surfaces rise from a diamond to a cross of skylights.
pub(super) fn saint_mary_tokyo(s: &mut Site) {
    if s.phase.is_some() {
        nave(s, BRICK, [0., 0., 39., 14.], 11., 6., 6);
        spire(s, [-19., 0.], 6., 0., 18., 29.);
        return;
    }
    let n = s.steps(22, 12, 6);
    for dx in [-1., 1.] {
        for dz in [-1., 1.] {
            let base = Vec3::new(26. * dx, 0., 21. * dz);
            let x = Vec3::new(39. * dx, 39., 0.);
            let z = Vec3::new(0., 28., 30. * dz);
            let centre = Vec3::new(0., 31., 0.);
            for (end, corner) in [(x, x * Vec3::X), (z, z * Vec3::Z)] {
                let surface = |t: f32| [base.lerp(corner, t), centre.lerp(end, t)];
                for j in 0..n {
                    let [a, b] = surface(j as f32 / n as f32);
                    let [c, d] = surface((j + 1) as f32 / n as f32);
                    let out = Vec3::new(dx, 1., dz);

                    let col = if j % 2 == 0 { METAL } else { [200, 208, 213] };
                    face(s.m.part(col), &[a, c, d, b], out);
                    for k in 0..5 {
                        let f = (k as f32 + 0.5) / 5.;
                        let mid = a.lerp(b, f).lerp(c.lerp(d, f), 0.5);
                        s.m.collide(
                            mid,
                            ((b - a).abs() / 5. + (d - b).abs() + Vec3::splat(0.3)).max(Vec3::ONE),
                        );
                    }
                }
                s.rod(GLASS, centre, end, 0.9);
            }
        }
    }
    s.block(WHITE, [-36., 29., 3., 4.], 0., 61.);
}
pub(super) fn saint_mary_sydney(s: &mut Site) {
    nave(s, [201, 161, 104], [0., 0., 100., 23.], 29., 13., 12);
    s.block(PALE, [15., 0., 22., 64.], 0., 29.);
    s.taper(TILE, [15., 0., 24., 66.], 29., 42., [1., 66.]);
    s.block(STONE, [15., 0., 16., 16.], 34., 57.);
    s.block(PALE, [-53., 0., 7., 18.], 0., 32.);
    s.block(DARK, [-56.6, 0., 0.4, 7.], 0., 13.);
    let centre = Vec3::new(-56.8, 22., 0.);
    s.m.part(GLASS).prism(centre, centre - Vec3::X * 0.3, 6.);
    if s.full() {
        for j in 0..12 {
            let p = radial(j, 12);
            s.rod(
                PALE,
                centre - Vec3::X * 0.4,
                centre - Vec3::X * 0.4 + Vec3::new(0., p.x, p.y) * 6.,
                0.17,
            );
        }
    }
    for d in [-1., 1.] {
        let z = 15. * d;
        s.block(PALE, [-50., z, 13., 13.], 0., 43.);
        if s.near() {
            for offset in [-2., 2.] {
                s.block(DARK, [-56.55, z + offset, 0.4, 2.], 28., 39.);
                s.block(DARK, [-50. + offset, z + 6.5 * d, 2., 0.4], 28., 39.);
            }
            s.block(STONE, [-50., z, 13.4, 13.4], 25., 26.);
            s.block(GLASS, [15., 32. * d, 11., 0.4], 8., 25.);
            s.block(DARK, [15., 8. * d, 9., 0.5], 43., 54.);
        }
        if s.phase.is_none() {
            s.taper(STONE, [-50., z, 13., 13.], 43., 75., [0.3, 0.3]);
        }
        for dx in [-5., 5.] {
            for dz in [-5., 5.] {
                s.turn(
                    PALE,
                    [-50. + dx, z + dz],
                    &[(1., 40.), (1., 46.), (0., 51.)],
                );
            }
        }
    }
}

pub(super) fn saint_mary_sf(s: &mut Site) {
    // Four hyperbolic paraboloids. Corner buttresses meet the low points.
    s.block(GLASS, [0., 0., 65., 65.], 0., 12.);
    let n = s.steps(14, 7, 3);
    for dx in [-1., 1.] {
        for dz in [-1., 1.] {
            let at = |u: f32, v: f32| {
                let a = Vec3::new(36. * dx, 0., 36. * dz);
                let b = Vec3::new(36. * dx, 26., 0.);
                let c = Vec3::new(0., 26., 36. * dz);
                let d = Vec3::new(0., 58., 0.);
                a.lerp(b, u).lerp(c.lerp(d, u), v) + Vec3::Y * (u * v * (1. - u * v) * 30.)
            };
            s.shell(WHITE, n, n, at);
            for i in 0..n {
                let u = i as f32 / n as f32;
                let v = (i + 1) as f32 / n as f32;
                s.rod(GLASS, at(u, 1.), at(v, 1.), 0.9);
                s.rod(GLASS, at(1., u), at(1., v), 0.9);
            }
            s.beam(WHITE, at(0., 0.), at(0.31, 0.31), 2.);
        }
    }
}
pub(super) fn ronchamp(s: &mut Site) {
    let plan = [
        [-18., -10.],
        [5., -12.],
        [18., -8.],
        [13., 0.],
        [18., 11.],
        [4., 9.],
        [-5., 10.],
        [-20., 5.],
    ]
    .map(Vec2::from);
    s.polygon(WHITE, &plan, 0., 8.);
    s.block(DARK, [3., 0., 21., 13.], 8., 9.4);
    let n = s.steps(14, 8, 4);
    let roof = |u: f32, v: f32| {
        Vec3::new(
            -23. + u * 46.,
            8.4 + 7. * u.powi(4) + 6. * (v - 0.5).powi(2),
            (-14. + 28. * v) * (0.7 + 0.5 * u),
        )
    };
    for y in [0., 2.] {
        s.shell(TILE, n, n, |u, v| roof(u, v) + Vec3::Y * y);
    }
    for edge in [0., 1.] {
        s.shell(TILE, n, 1, |t, h| roof(t, edge) + Vec3::Y * 2. * h);
        s.shell(TILE, n, 1, |t, h| roof(edge, t) + Vec3::Y * 2. * h);
    }
    for [x, z, h, r] in [
        [-16., 6., 21., 5.],
        [-3., -10., 15., 3.],
        [5., -11., 14., 3.],
    ] {
        s.turn(
            WHITE,
            [x, z],
            &[(r, 0.), (r, h - 3.), (r * 0.79, h - 1.), (0., h)],
        );
    }
    if s.near() {
        for i in 0..17 {
            let t = i as f32 / 17.;
            let z = if t < 0.5 {
                10. - 2. * t
            } else {
                9. + 4. * (t - 0.5)
            };
            let y = 1. + (i * 7 % 11) as f32 * 0.53;
            s.block(
                if i % 3 == 0 { GLASS } else { DARK },
                [-5. + 19. * t, z, 0.5 + t, 0.32],
                y,
                y + 0.88,
            );
        }
    }
}
pub(super) fn georgetown_cathedral(s: &mut Site) {
    nave(s, WHITE, [0., 0., 66., 13.], 13., 10., 12);
    s.block(WHITE, [8., 0., 12., 36.], 0., 14.);
    s.taper(TILE, [8., 0., 13., 37.], 14., 23., [0.2, 37.]);
    spire(s, [8., 0.], 10., 21., 31., 43.5);
    s.block(WHITE, [-34., 0., 5., 8.], 0., 8.);
    s.taper(TILE, [-34., 0., 6., 9.], 8., 12., [6., 0.2]);
    if s.full() {
        for d in [-1., 1.] {
            for i in -5..=5 {
                let p = Vec3::new(i as f32 * 5.5, 1., d * 12.);
                s.beam(WHITE, p, p + Vec3::new(0., 10., -5. * d), 0.26);
            }
        }
    }
}
pub(super) fn voto_nacional(s: &mut Site) {
    let gray = [129, 126, 117];
    nave(s, gray, [6., 0., 122., 24.], 29., 14., 13);
    s.block(gray, [33., 0., 24., 66.], 0., 31.);
    s.taper(TILE, [33., 0., 25., 68.], 31., 44., [1., 68.]);
    if s.phase.is_some() {
        return;
    }
    spire(s, [33., 0.], 15., 39., 57., 77.);
    s.block(gray, [-57., 0., 16., 25.], 0., 31.);
    s.taper(gray, [-57., 0., 16., 24.], 31., 42., [16., 1.]);
    s.m.part(GLASS)
        .prism(Vec3::new(-65.6, 24., 0.), Vec3::new(-64.7, 24., 0.), 7.);
    for z in [-7., 0., 7.] {
        s.block(DARK, [-65., z, 1., 5.], 0., 13.);
        s.taper(DARK, [-65., z, 1., 5.], 13., 17., [1., 0.1]);
    }
    for d in [-1., 1.] {
        let z = d * 19.;
        s.block(gray, [-58., z, 19., 19.], 0., 64.);
        for y in [14., 32., 49., 62.] {
            s.block(STONE, [-58., z, 20., 20.], y, y + 1.);
        }
        for y in [17., 34.] {
            for k in [-4., 0., 4.] {
                s.block(DARK, [-67.55, z + k, 0.5, 2.], y, y + 12.);
                s.block(DARK, [-58. + k, z + 9.55 * d, 2., 0.5], y, y + 12.);
            }
        }
        s.taper(TILE, [-58., z, 19., 19.], 64., 83., [1., 1.]);
        s.m.part(WHITE)
            .prism(Vec3::new(-68., 54., z), Vec3::new(-67., 54., z), 4.);
        for x in [-66., -50.] {
            for side in [-8., 8.] {
                spire(s, [x, z + side], 2.5, 55., 65., 73.);
            }
        }
    }
}
