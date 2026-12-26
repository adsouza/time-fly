//! The grove of the goddess Osun by her river at Osogbo. The shrines are old; in the 1960s Susanne
//! Wenger, Adebisi Akanji and others built them again in cement and mud, and nobody had seen such
//! shapes: a hall under three roofs like huge lizards, and walls that run like water.
//!
//! `+x` is east, `+z` south; the river lies to the north.
use super::*;

const CLAY: Colour = [172, 110, 76];
const RED: Colour = [150, 76, 54];
const CEMENT: Colour = [186, 170, 146];
const THATCH: Colour = [122, 98, 66];

pub(super) fn shrines(s: &mut Site) {
    let old = s.phase == Some("old");
    s.with_finish(Finish::Plaster, |s| {
        river_shrine(s, old);
        if old {
            hut(s, [RED, STRAW], Vec2::new(10., 12.), 0., [2.6, 2.2, 3.]);
            hut(s, [CLAY, STRAW], Vec2::new(-14., 9.), 0., [2.1, 2., 2.5]);
        } else {
            s.placed(Vec2::new(5., 11.), 0.25, lizards);
            wave(s);
            s.placed(Vec2::new(-19., 15.), -0.6, mother);
            gate(s);
        }
    });
    for i in 0..26 {
        let p = radial(i * 5, 26) * Vec2::new(27. + 7. * spread(i), 24. + 7. * spread(i * 3));
        if p.y > -21. {
            s.tree(p, 0., 9. + 7. * spread(i * 7));
        }
    }
}

/// The oldest shrine: a low hall with posts before it, on the river's bank.
fn river_shrine(s: &mut Site, old: bool) {
    let (x, z) = (-6., -13.);
    let c = if old { CLAY } else { RED };
    s.block(c, [x, z, 13., 7.], 0., 3.);
    thatch(
        s,
        if old { STRAW } else { [150, 138, 126] },
        [x, z - 0.8, 15.4, 10.4],
        3.1,
        3.4,
    );
    for k in 0..6 {
        let p = Vec2::new(x - 6.4 + 2.56 * k as f32, z - 5.2);
        s.post(
            if k % 2 == 0 { CEMENT } else { c },
            p,
            &[(0.34, 0.), (0.24, 1.4), (0.36, 2.9)],
            s.steps(9, 6, 4),
        );
    }
    for k in 0..3 {
        let p = Vec2::new(x - 4. + 4. * k as f32, z - 3.5);
        s.panel(SHADE, p, Vec2::NEG_Y, [1.1, 2.], 0.1);
    }
    if s.near() {
        // Bands of white and of indigo.
        s.block([214, 204, 184], [x, z, 13.14, 7.14], 0.9, 1.3);
        s.block([70, 82, 120], [x, z, 13.12, 7.12], 1.5, 1.7);
    }
}

/// The hall of the Ogboni: three roofs that rear up on carved posts.
fn lizards(s: &mut Site) {
    let line = oval(Vec2::new(8.5, 6.), s.steps(26, 16, 10), 0.12, 3);
    for (i, &a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        if a.y > 4. && a.x.abs() < 1.6 {
            continue;
        }
        let h = 2.2 + 0.7 * (1.3 * i as f32).sin();
        mudwall(s, CLAY, [a, b], 0.5, [0., h]);
    }
    for (foot, turn, long, high) in [
        ([-7., 3.], -0.35, 19., 12.),
        ([5., 6.5], -1.75, 16., 10.),
        ([8., -3.], 2.7, 17., 8.6),
    ] {
        s.placed(foot.into(), turn, |s| lizard(s, long, high));
    }
}

/// One roof: from a tail near the ground at the origin up to a raised head at `+x`.
fn lizard(s: &mut Site, long: f32, high: f32) {
    let n = s.steps(12, 8, 5);
    let spine = |t: f32| Vec3::new(long * t, 1.4 + (high - 1.4) * t.powf(1.7), 0.);
    let half = |t: f32| 0.5 + 4.4 * (PI * (0.08 + 0.8 * t)).sin().powf(1.4);
    let drop = |t: f32| 0.5 + 0.45 * half(t);
    let at = |t: f32, side: f32| spine(t) + Vec3::new(0., -drop(t), side * half(t));
    for i in 0..n {
        let (t, u) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        for side in [-1., 1.] {
            let quad = [spine(t), spine(u), at(u, side), at(t, side)];
            let part = s.m.part(if i % 2 == 0 { THATCH } else { [134, 108, 72] });
            face(part, &quad, Vec3::new(0., 1., 0.4 * side));
            face(part, &quad, Vec3::new(0., -1., -0.4 * side));
        }
        s.rod(RED, spine(t), spine(u), 0.2);
        let mid = spine(0.5 * (t + u)) - Vec3::Y * 0.6;
        s.m.collide(mid, Vec3::new(long / n as f32, 1.2, 1.4 * half(t)));
    }
    // The head, and the posts with faces that hold it all up.
    let tip = spine(1.);
    s.rod(RED, tip, tip + Vec3::new(1.6, 0.2, 0.), 0.42);
    for (t, side) in [
        (0.42, -0.55),
        (0.42, 0.55),
        (0.72, -0.6),
        (0.72, 0.6),
        (0.92, 0.),
    ] {
        let p = spine(t);
        let z = side * half(t);
        let top = p.y - drop(t) * f32::abs(side) - 0.1;
        let q = Vec2::new(p.x, z);
        let line = [
            (0.34, 0.),
            (0.2, 0.2 * top),
            (0.34, 0.45 * top),
            (0.2, 0.62 * top),
            (0.3, 0.85 * top),
            (0.14, top),
        ];
        s.post(
            if side < 0. { WOOD } else { RED },
            q,
            &line,
            s.steps(9, 6, 4),
        );
    }
}

/// A wall that runs like the river, high and low, with holes to look through.
fn wave(s: &mut Site) {
    let n = s.steps(44, 26, 14);
    let at = |i: usize| {
        let t = i as f32 / n as f32;
        Vec2::new(-24. + 45. * t, -4.6 + 2.2 * (9. * t).sin())
    };
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        if (t - 0.42).abs() < 0.04 {
            continue;
        }
        let h = 2. + 0.8 * (14. * t).sin() + 0.4 * (31. * t).cos();
        mudwall(s, CEMENT, [at(i), at(i + 1)], 0.55, [0., h]);
        if s.near() && i % 3 == 1 {
            let mid = 0.5 * (at(i) + at(i + 1));
            let way = (at(i + 1) - at(i)).perp().normalize_or_zero();
            for out in [way, -way] {
                s.panel(RED, mid + out * 0.26, out, [0.7, 0.9], 0.7);
            }
        }
    }
}

/// A figure of cement three times as high as a person, arms wide: a mother of the river.
fn mother(s: &mut Site) {
    let n = s.steps(12, 8, 6);
    s.post(
        CEMENT,
        Vec2::ZERO,
        &[(1.7, 0.), (1.2, 1.1), (0.7, 2.6), (0.95, 3.6), (0.4, 4.5)],
        n,
    );
    s.post(
        CEMENT,
        Vec2::ZERO,
        &[(0.3, 4.4), (0.52, 5.), (0.42, 5.6), (0.2, 6.3), (0., 6.6)],
        n,
    );
    for side in [-1., 1.] {
        let shoulder = Vec3::new(0., 3.9, 0.6 * side);
        let elbow = Vec3::new(0.7, 3.3, 2.3 * side);
        s.rod(CEMENT, shoulder, elbow, 0.26);
        s.rod(CEMENT, elbow, Vec3::new(1.4, 4.4, 3.4 * side), 0.2);
    }
}

/// The way in: two pillars with fishes' tails and a beam that sags between them.
fn gate(s: &mut Site) {
    let line = [(0.8, 0.), (0.45, 1.6), (0.6, 3.), (0.3, 4.2)];
    for x in [-3., 3.] {
        let p = Vec2::new(x - 8., 23.);
        s.post(RED, p, &line, s.steps(10, 7, 5));
        s.rod(
            RED,
            point(p, 4.),
            point(p + Vec2::new(0.35 * x, 0.), 5.5),
            0.22,
        );
        s.rod(
            RED,
            point(p, 4.),
            point(p - Vec2::new(0.2 * x, 0.), 5.3),
            0.22,
        );
    }
    for i in 0..6 {
        let y = |i: usize| 3.7 - 0.5 * (PI * i as f32 / 6.).sin();
        let x = |i: usize| -11. + i as f32;
        s.rod(
            CLAY,
            Vec3::new(x(i), y(i), 23.),
            Vec3::new(x(i + 1), y(i + 1), 23.),
            0.24,
        );
    }
}
