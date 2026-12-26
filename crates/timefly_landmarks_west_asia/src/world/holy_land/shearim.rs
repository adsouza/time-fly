//! The burial caves of Bet She'arim. `+z` looks north-west out of the hill, toward the two courts
//! whose triple doors lead into the caves of the rabbis and of the great coffins.
use super::*;

const HEWN: Colour = [212, 200, 172];
const HILL: Colour = [170, 160, 122];
/// The hill over the caves.
const H: f32 = 8.4;
/// The foot of the fronts.
const FACE: f32 = 9.;
/// The middles of the two courts.
const COURTS: [f32; 2] = [-15., 16.];

pub(super) fn tombs(s: &mut Site) {
    let buried = s.phase == Some("buried");
    s.with_finish(Finish::Stone, |s| {
        hill(s);
        for x in COURTS {
            front(s, x);
            cave(s, x, buried);
        }
    });
    if buried {
        // Earth washed down the hill to the arches' heads.
        for x in COURTS {
            s.taper(HILL, [x, 15., 13.8, 12.], 0., 3.4, [13.8, 0.4]);
            s.strewn(HEWN, [x, 15., 12., 8.], 1.4, s.steps(14, 7, 3), 1.4);
        }
    }
    let n = s.steps(70, 30, 10);
    for i in 0..n {
        let p = Vec2::new(
            62. * (spread(i * 3 + 1) - 0.5),
            -30. + 34. * spread(i * 5 + 2),
        );
        let r = 0.6 + 0.9 * spread(i + 12);
        let c = if i % 2 == 0 { LEAF } else { SCRUB };
        s.roundel(
            c,
            p.into(),
            &[(r, H - 0.2), (0.9 * r, H + 0.7 * r), (0., H + 1.2 * r)],
        );
    }
    for x in [-29., 0.5, 29.] {
        s.tree(Vec2::new(x, 1.), H - 0.1, 6.);
    }
}

/// Solid rock but for a passage behind each front.
fn hill(s: &mut Site) {
    let (back, front) = (-32., FACE - 0.6);
    let deep = front - back;
    let mid = 0.5 * (front + back);
    let cuts = COURTS.map(|x| (x - 2.4, x + 2.4));
    let edges = [-34., cuts[0].0, cuts[0].1, cuts[1].0, cuts[1].1, 34.];
    for k in [0, 2, 4] {
        let (a, b) = (edges[k], edges[k + 1]);
        s.block(HEWN, [0.5 * (a + b), mid, b - a, deep], 0., H - 0.6);
    }
    for (a, b) in cuts {
        s.block(HEWN, [0.5 * (a + b), mid, b - a, deep], 4., H - 0.6);
        s.block(HEWN, [0.5 * (a + b), back + 2., b - a, 4.], 0., 4.);
    }
    s.block(HILL, [0., mid, 68., deep], H - 0.6, H);
    // The slope to either side of the courts, and between them.
    for (x, l) in [(-28.5, 11.), (0.5, 15.), (28.5, 11.)] {
        s.placed(Vec2::new(x, FACE - 0.6), 0., |s| {
            let n = s.steps(8, 5, 3);
            for i in 0..n {
                let t = (i as f32 + 0.5) / n as f32;
                let y = (H * (1. - t)).max(0.62);
                s.block(HILL, [0., 13. * t, l, 13. / n as f32], 0., y);
            }
        });
    }
}

/// Three arches cut in smooth stone, a wide one between two narrow, over the doors.
fn front(s: &mut Site, x: f32) {
    let line = |w: f32, h: f32, s: &Site| arch(w, h, false, s.steps(8, 5, 3));
    s.block(HEWN, [x, FACE - 0.2, 15.6, 0.9], 5.2, H + 0.5);
    s.block(PATCH, [x, FACE + 0.3, 15.6, 0.5], 5.2, 5.55);
    for (u, w, h) in [(-4.6, 3., 4.), (0., 4.2, 4.9), (4.6, 3., 4.)] {
        let half = 0.5 * w;
        let mut wall = vec![
            Vec2::new(-half - 0.8, 0.),
            Vec2::new(-half - 0.8, 5.2),
            Vec2::new(half + 0.8, 5.2),
            Vec2::new(half + 0.8, 0.),
        ];
        wall.extend(line(w, h, s));
        s.pierced(HEWN, Vec3::new(x + u, 0., FACE), Vec2::X, &wall, 1.1);
        for side in [-1., 1.] {
            let p = x + u + side * (half + 0.4);
            s.m.collide(Vec3::new(p, 2.6, FACE), Vec3::new(0.8, 5.2, 1.1));
        }
        if u != 0. {
            // The side doors are of stone, carved like wood, and shut.
            s.block(HEWN, [x + u, FACE - 0.62, w, 0.2], 0., h);
            let door = arch(1.3, 2.2, false, 1);
            let at = Vec3::new(x + u, 0.62, FACE - 0.52);
            s.relief(PATCH, at, Vec2::Y, &door, 0.1);
        }
    }
    for side in [-1., 1.] {
        s.block(HEWN, [x + side * 7.4, FACE + 5.6, 0.8, 11.], 0., 3.6);
    }
    // Seats in a curve over the front, for those who came to remember the dead.
    for i in 0..3 {
        let z = FACE - 2. - 1.3 * i as f32;
        s.block(
            HEWN,
            [x, z, 12. - 1.6 * i as f32, 0.7],
            H,
            H + 0.5 + 0.35 * i as f32,
        );
    }
}

/// The passage and its niches, with stone coffins along the sides.
fn cave(s: &mut Site, x: f32, buried: bool) {
    s.block(PATCH, [x, -10., 4.7, 36.], 0., 0.62);
    if !s.near() {
        return;
    }
    let n = s.steps(9, 5, 0);
    for i in 0..n {
        let z = 3. - 28. * i as f32 / n as f32;
        for side in [-1., 1.] {
            let u = x + side * 1.75;
            let tilt = if buried { 0.4 } else { 0. };
            s.block(HEWN, [u - side * tilt, z, 1., 2.1], 0.6, 1.5);
            if !(buried && i % 2 == 0) {
                s.placed(Vec2::new(u - side * tilt, z), 0.5 * PI, |s| {
                    s.gable(PATCH, [0., 0., 2.2, 1.1], 1.5, 0.4);
                });
            }
        }
        if i % 2 == 0 {
            for side in [-1., 1.] {
                let line = arch(1.7, 2.4, false, 4);
                let at = Vec3::new(x + side * 2.42, 1.7, z);
                s.relief(DARK, at, Vec2::new(-side, 0.), &line, 0.06);
            }
        }
    }
}
