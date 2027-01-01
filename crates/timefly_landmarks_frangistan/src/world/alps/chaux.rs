//! The Great Fountain of La Chaux-de-Fonds, put up in 1888 when water at last came up to the town of
//! watchmakers, 1,000 m high. Six turtles spit into its basin.
use super::*;

const STONE: Colour = [206, 200, 186];
const BRONZE: Colour = [92, 116, 98];

pub(super) fn fountain(s: &mut Site) {
    let n = s.steps(32, 20, 12);
    s.post(FLAGS, Vec2::ZERO, &[(9.5, 0.), (9.5, LOW)], n);
    let basin = [(5.6, 0.), (5.6, 1.3), (5.9, 1.4), (5.9, 1.7)];
    s.post(STONE, Vec2::ZERO, &basin, n);
    s.post(WATER, Vec2::ZERO, &[(5.2, 0.), (5.2, 1.76)], n);
    s.post(
        STONE,
        Vec2::ZERO,
        &[(2.1, 0.), (2., 2.6), (1.5, 2.8), (1.4, 4.2)],
        s.steps(16, 10, 8),
    );
    s.with_finish(Finish::Matte, |s| {
        column(s);
        for i in 0..6 {
            turtle(s, TAU * i as f32 / 6.);
        }
    });
    if s.near() {
        for i in 0..4 {
            let v = Vec2::from_angle(0.25 * PI * (2 * i + 1) as f32);
            bed(s, v * 8.);
        }
    }
}

fn column(s: &mut Site) {
    let n = s.steps(16, 10, 8);
    // Four children hold up the lower bowl, and a woman with a jug stands over the upper one.
    for i in 0..4 {
        let v = Vec2::from_angle(0.5 * PI * i as f32);
        s.figure(BRONZE, v * 1.1, 4.2, 2.2);
    }
    s.post(BRONZE, Vec2::ZERO, &[(0.5, 4.2), (0.5, 6.2)], n);
    s.post(
        BRONZE,
        Vec2::ZERO,
        &[(0.6, 6.2), (2.4, 6.9), (2.5, 7.2), (0.5, 7.25)],
        n,
    );
    s.post(BRONZE, Vec2::ZERO, &[(0.36, 7.2), (0.3, 9.)], n);
    s.post(
        BRONZE,
        Vec2::ZERO,
        &[(0.4, 9.), (1.4, 9.5), (1.45, 9.7), (0.3, 9.75)],
        n,
    );
    s.figure(BRONZE, Vec2::ZERO, 9.7, 2.2);
    let c = [206, 224, 230];
    for (r, top, foot) in [(2.44, 7.15, 1.7), (1.42, 9.65, 7.1)] {
        for i in 0..s.steps(12, 8, 6) {
            let v = Vec2::from_angle(TAU * i as f32 / s.steps(12, 8, 6) as f32);
            s.rod(c, point(v * r, top), point(v * (r + 0.24), foot), 0.05);
        }
    }
}

fn turtle(s: &mut Site, a: f32) {
    let v = Vec2::from_angle(a);
    s.placed(v * 3., a, |s| {
        s.block(STONE, [0., 0., 1.5, 1.2], 0., 2.1);
        s.taper(BRONZE, [0., 0., 1.5, 1.2], 2.1, 2.7, [0.8, 0.6]);
        s.beam(
            BRONZE,
            Vec3::new(0.6, 2.35, 0.),
            Vec3::new(1.15, 2.7, 0.),
            0.16,
        );
        for (x, z) in [(0.55, 0.6), (0.55, -0.6), (-0.55, 0.6), (-0.55, -0.6)] {
            s.beam(
                BRONZE,
                Vec3::new(0.6 * x, 2.2, 0.7 * z),
                Vec3::new(1.5 * x, 2.12, 1.4 * z),
                0.1,
            );
        }
        let c = [206, 224, 230];
        let [p, q, r] = [
            Vec3::new(1.25, 2.75, 0.),
            Vec3::new(1.8, 2.8, 0.),
            Vec3::new(2.3, 1.7, 0.),
        ];
        s.rod(c, p, q, 0.05);
        s.rod(c, q, r, 0.05);
    });
}

fn bed(s: &mut Site, p: Vec2) {
    let c = [
        [212, 76, 82],
        [236, 196, 84],
        [222, 120, 164],
        [240, 236, 226],
    ];
    s.post([88, 124, 68], p, &[(1.1, 0.), (1.1, LOW + 0.3)], 10);
    for (i, c) in c.into_iter().enumerate() {
        let q = p + Vec2::from_angle(0.5 * PI * i as f32) * 0.6;
        s.post(
            c,
            q,
            &[(0.36, LOW), (0.36, LOW + 0.55), (0.05, LOW + 0.7)],
            6,
        );
    }
}
