//! The church at Pampulha is a line that went up and down five times. The bishop wouldn't bless it for
//! fourteen years because it looked wrong and there was a dog in the picture. `-x` is the lake.
use super::*;

const CONCRETE: Colour = [236, 236, 232];
const SKY: Colour = [104, 160, 204];

pub(super) fn church(s: &mut Site) {
    let blessed = s.phase != Some("shut");
    s.block(PAVING, [-24., 0., 14., 20.], 0., 0.63);
    // The big wave, which gets smaller towards the altar.
    vault(s, [-15., 4.], 0., [6.6, 9.4], [5.4, 7.4]);
    vault(s, [4., 13.], 0., [5.8, 10.4], [5.8, 10.4]);
    // Four small ones side by side at the back, and that's the wall with the picture.
    for (z, w, h) in [(-10.6, 3.6, 4.6), (8.8, 3., 4.), (14.6, 2.8, 3.8)] {
        vault(s, [5., 13.], z, [w, h], [w, h]);
    }
    picture(s);
    glass(s);
    // A slab to stand under, and a bell tower that's thin end down.
    s.placed(Vec2::new(-19., -1.), 0.05, |s| {
        s.block(CONCRETE, [0., 0., 10., 5.], 3.9, 4.15)
    });
    for (x, z) in [(-23., -2.8), (-23., 0.8), (-15.4, 0.8), (-15.4, -2.8)] {
        s.rod(CONCRETE, Vec3::new(x, 0., z), Vec3::new(x, 4., z), 0.1);
    }
    tower(s, Vec2::new(-19., -9.6));
    for (x, z) in [(-6., 17.), (18., -18.), (-10., -20.), (20., 18.)] {
        palm(s, Vec2::new(x, z), 0., 10.);
    }
    if blessed {
        folk(
            s,
            &[
                (-26., 2.),
                (-27., 3.),
                (-23., 6.),
                (-28., -5.),
                (-21., 8.),
                (17., 2.),
            ],
            0.63,
        );
        dog(s, Vec2::new(-24.6, 3.4), 0.63);
    } else {
        s.rod(
            OAK,
            Vec3::new(-15.7, 1.8, -1.6),
            Vec3::new(-15.7, 1.8, 1.6),
            0.12,
        );
        dog(s, Vec2::new(-19., 2.4), 0.63);
        folk(s, &[(-30., 4.)], 0.63);
    }
}

/// Half a hoop of concrete along `x`, `[half width, height]` at each end.
fn vault(s: &mut Site, [a, b]: [f32; 2], z: f32, near: [f32; 2], far: [f32; 2]) {
    let n = s.steps(22, 14, 8);
    let at = |i: usize, [w, h]: [f32; 2], x: f32, o: f32| {
        let t = 2. * i as f32 / n as f32 - 1.;
        Vec3::new(x, (h + o) * (1. - t * t), z + (w + o) * t)
    };
    for i in 0..n {
        let [p, q, r, u] = [
            at(i, near, a, 0.),
            at(i, far, b, 0.),
            at(i + 1, far, b, 0.),
            at(i + 1, near, a, 0.),
        ];
        let up = Vec3::new(0., 1., 2. * (2. * (i as f32 + 0.5) / n as f32 - 1.));
        face(s.m.part(SKY), &[p, q, r, u], up);
        let low = |v: Vec3| Vec3::new(v.x, 0.96 * v.y - 0.02, z + 0.95 * (v.z - z));
        face(s.m.part(CONCRETE), &[low(p), low(q), low(r), low(u)], -up);
        for (e, d, out) in [(p, u, Vec3::NEG_X), (q, r, Vec3::X)] {
            face(s.m.part(CONCRETE), &[e, d, low(d), low(e)], out);
        }
    }
    s.m.collide(
        Vec3::new(0.5 * (a + b), 0.35 * near[1], z),
        Vec3::new(b - a, 0.7 * near[1], 1.3 * near[0]),
    );
    if s.near() {
        // Little tiles in stripes over the top.
        for k in 0..5 {
            let x = a + (b - a) * (k as f32 + 0.5) / 5.;
            let t = (x - a) / (b - a);
            let m = [
                near[0] + (far[0] - near[0]) * t,
                near[1] + (far[1] - near[1]) * t,
            ];
            for i in 0..n {
                s.rod(LIME, at(i, m, x, 0.02), at(i + 1, m, x, 0.02), 0.07);
            }
        }
    }
}

/// The back wall: Saint Francis in blue tiles, with everybody bent out of shape.
fn picture(s: &mut Site) {
    let x = 13.02;
    let n = s.steps(20, 12, 8);
    for (z, w, h) in [
        (0., 5.5, 9.9),
        (-10.6, 3.4, 4.3),
        (8.8, 2.8, 3.7),
        (14.6, 2.6, 3.5),
    ] {
        let ring: Vec<Vec3> = (0..=n)
            .map(|i| 2. * i as f32 / n as f32 - 1.)
            .map(|t| Vec3::new(x, h * (1. - t * t), z + w * t))
            .collect();
        for (o, out) in [(0., Vec3::X), (-0.2, Vec3::NEG_X)] {
            let ring: Vec<Vec3> = ring.iter().map(|p| *p + o * Vec3::X).collect();
            face(s.m.part([206, 220, 232]), &ring, out);
        }
        if s.near() {
            for i in 0..6 {
                let t = -0.6 + 0.24 * i as f32;
                let y = 0.18 * h + 0.5 * h * (i % 2) as f32 * (1. - t * t);
                s.medal(
                    [70, 112, 168],
                    Vec3::new(x + 0.05, y + 0.6, z + w * t),
                    Vec2::X,
                    0.11 * w,
                );
                s.beam(
                    [70, 112, 168],
                    Vec3::new(x + 0.06, y, z + w * t),
                    Vec3::new(x + 0.06, y + 0.24 * h, z + w * (t + 0.1)),
                    0.09,
                );
            }
        }
    }
    s.figure([52, 84, 140], Vec2::new(x + 0.1, 0.), 1., 5.);
}

fn glass(s: &mut Site) {
    let x = -14.6;
    let n = s.steps(20, 12, 8);
    let ring: Vec<Vec3> = (0..=n)
        .map(|i| 2. * i as f32 / n as f32 - 1.)
        .map(|t| Vec3::new(x, 8.8 * (1. - t * t), 6.2 * t))
        .collect();
    face(s.m.part(PANE), &ring, Vec3::NEG_X);
    for i in 0..9 {
        let z = -4.8 + 1.2 * i as f32;
        let t = z / 6.2;
        // Blades that you can tip, against the sun.
        s.block(
            [150, 116, 84],
            [x - 0.2, z, 0.5, 0.12],
            3.6,
            (8.7 * (1. - t * t)).max(3.7),
        );
    }
    s.light(
        [92, 70, 54],
        Vec3::new(x - 0.06, 0.3, 0.),
        Vec2::NEG_X,
        [2.6, 3.],
        false,
    );
}

fn tower(s: &mut Site, p: Vec2) {
    s.taper(CONCRETE, [p.x, p.y, 1.7, 1.7], 0., 15., [3.2, 3.2]);
    for v in SIDES {
        for i in 0..s.steps(7, 4, 0) {
            let y = 2. + 1.9 * i as f32;
            let w = 0.85 + 0.75 * y / 15.;
            pane(
                s,
                [104, 92, 82],
                point(p + (w + 0.05) * v, y),
                v,
                [1.3 * w, 0.9],
            );
        }
    }
    cross(s, p, 14.9, 2.4);
}

fn dog(s: &mut Site, p: Vec2, y: f32) {
    let c = [150, 108, 70];
    s.beam(
        c,
        point(p - 0.4 * Vec2::X, y + 0.5),
        point(p + 0.35 * Vec2::X, y + 0.55),
        0.16,
    );
    s.boulder(c, p - 0.6 * Vec2::X, y + 0.6, 0.19);
    s.beam(
        c,
        point(p + 0.35 * Vec2::X, y + 0.55),
        point(p + 0.65 * Vec2::X, y + 0.95),
        0.05,
    );
    for (a, b) in [(-0.3, -0.12), (-0.3, 0.12), (0.3, -0.12), (0.3, 0.12)] {
        s.beam(
            c,
            point(p + Vec2::new(a, b), y),
            point(p + Vec2::new(a, b), y + 0.5),
            0.05,
        );
    }
}
