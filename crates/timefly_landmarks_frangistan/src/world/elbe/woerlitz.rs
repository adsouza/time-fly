//! The island called Stein in the gardens of Wörlitz: a prince had been up Vesuvius, and in 1794 he had his
//! own finished, 17 metres high, with a fireplace in the top. `+x` is east; the bridge is on the south-east.
use super::*;

const ROCK: [Colour; 3] = [[120, 110, 102], [142, 128, 112], [102, 96, 94]];
const VILLA: Colour = [222, 188, 164];
const FIRE: Colour = [238, 118, 44];
/// The island's shore.
const SHORE: [Vec2; 14] = [
    Vec2::new(20., 37.),
    Vec2::new(28., 31.),
    Vec2::new(28., 21.),
    Vec2::new(23., 15.),
    Vec2::new(26., -13.),
    Vec2::new(24., -28.),
    Vec2::new(13., -38.),
    Vec2::new(5., -37.),
    Vec2::new(-10., -31.),
    Vec2::new(-24., -14.),
    Vec2::new(-26., 2.),
    Vec2::new(-24., 18.),
    Vec2::new(-12., 32.),
    Vec2::new(4., 37.),
];
const CONE: Vec2 = Vec2::new(-6., 15.);

pub(super) fn island(s: &mut Site) {
    let phase = s.phase;
    let shut = phase == Some("shut");
    s.polygon(LAWN, &SHORE, 0., LOW);
    for i in 0..SHORE.len() {
        let [a, b] = [SHORE[i], SHORE[(i + 1) % SHORE.len()]];
        for k in 0..s.steps(3, 2, 1) {
            let p = a.lerp(b, (k as f32 + 0.5) / s.steps(3, 2, 1) as f32);
            s.boulder(ROCK[(i + k) % 3], p, -0.6, 1.6 + 0.4 * ((i + k) % 3) as f32);
        }
    }
    mountain(s, shut);
    s.with_finish(Finish::Plaster, |s| villa(s, shut));
    theatre(s);
    for i in 0..s.steps(8, 8, 5) {
        let p = SHORE[[4, 5, 6, 7, 8, 9, 10, 2][i]] * 0.8;
        tree(s, p, if shut { 12. } else { 6. } + (i % 3) as f32, i);
    }
    if !shut {
        eruption(s);
    }
}

/// Five floors of brick inside, and boulders all over the outside.
fn mountain(s: &mut Site, shut: bool) {
    let n = s.steps(14, 10, 8);
    let rough = |i: usize, k: usize| 1. + 0.13 * ((i * 7 + k * 5) as f32 * 1.7).sin();
    let rings: [(f32, f32); 5] = [(15., 0.), (13.4, 4.), (10., 7.6), (6.4, 11.4), (3.6, 15.4)];
    let count = if shut { 4 } else { 5 };
    for k in 0..count - 1 {
        let [(a, lo), (b, hi)] = [rings[k], rings[k + 1]];
        let mid = 0.5 * (a + b);
        let line: Vec<_> = (0..n)
            .map(|i| CONE + radial(i, n) * mid * rough(i, k))
            .collect();
        s.polygon(ROCK[k % 3], &line, 0., hi);
        for i in 0..n {
            let p = CONE + radial(i, n) * (mid - 0.3) * rough(i, k);
            s.boulder(
                ROCK[(i + k) % 3],
                p,
                lo.max(0.) + 0.5 * (hi - lo) - 1.2,
                2.3,
            );
        }
    }
    if shut {
        // One side slid down in 1983.
        s.post([64, 60, 58], CONE, &[(4.6, 11.3), (4.6, 11.5)], n);
        s.strewn(
            ROCK[1],
            [CONE.x + 14., CONE.y + 2., 14., 14.],
            0.,
            s.steps(22, 14, 7),
            1.6,
        );
        for i in 0..s.steps(16, 10, 6) {
            let v = radial(i * 5 % 16, 16);
            let k = i % 3;
            let p = CONE + v * (rings[k].0 - 1.);
            s.post(
                [84, 112, 58],
                p,
                &[
                    (0.2, rings[k].1),
                    (1.6, rings[k].1 + 2.6),
                    (0., rings[k].1 + 4.4),
                ],
                6,
            );
        }
    } else {
        // The hollow cone of the top.
        s.ring(ROCK[2], CONE, [2., 3.8], 14.4, 17.);
        s.post([58, 52, 50], CONE, &[(2.1, 14.), (2.1, 15.6)], n);
    }
    // Caves lead in at the bottom, to a temple of the night.
    for a in [-0.5_f32, 0.9, 2.4] {
        let v = Vec2::from_angle(a);
        s.light(
            [48, 44, 46],
            point(CONE + v * 16.4, LOW),
            v,
            [2.6, 3.],
            false,
        );
    }
}

/// Fire, smoke and water lit red from behind that runs over the edge like lava.
fn eruption(s: &mut Site) {
    s.post(
        FIRE,
        CONE,
        &[(1.9, 15.6), (1.5, 17.8), (0.7, 20.4), (0., 23.)],
        7,
    );
    s.post(
        [252, 206, 96],
        CONE + Vec2::new(0.6, 0.4),
        &[(1.2, 15.7), (0.8, 18.), (0., 20.6)],
        6,
    );
    smoke(s, [128, 122, 120], point(CONE, 21.), 20.);
    let v = Vec2::new(0.94, -0.34);
    let path = [
        (3.6, 17.1),
        (6.6, 12.8),
        (10., 9.4),
        (13.4, 5.6),
        (16.2, 1.),
    ];
    for w in path.windows(2) {
        let [a, b] = [w[0], w[1]].map(|(r, y)| point(CONE + v * r, y));
        s.beam(FIRE, a, b, 0.8);
        s.beam([250, 176, 70], a + Vec3::Y * 0.5, b + Vec3::Y * 0.5, 0.45);
    }
}

/// The house of Sir William Hamilton, who had shown the prince round Naples.
fn villa(s: &mut Site, shut: bool) {
    let wall = if shut { [196, 178, 160] } else { VILLA };
    s.block(wall, [19.6, 27., 7.6, 12.], 0., 5.);
    s.block(WHITE, [19.6, 27., 8.2, 12.6], 4.8, 5.3);
    s.taper(TILES, [19.6, 27., 7.6, 12.], 5.3, 7., [2., 5.]);
    s.block(wall, [14.6, 28.4, 3., 5.4], 0., 4.4);
    s.block(WHITE, [14.6, 28.4, 3.4, 5.8], 4.2, 4.6);
    for z in bays(10.6, 3) {
        for side in [-1., 1.] {
            let at = Vec3::new(19.6 + side * 3.8, 1.2, 27. + z);
            s.square_pane(
                if shut { SOOT } else { PANE },
                at,
                Vec2::new(side, 0.),
                [1.2, 2.4],
            );
        }
    }
    // A porch of four columns looks over the lake.
    for x in bays(7., 4) {
        s.post(
            WHITE,
            Vec2::new(19.6 + x, 34.4),
            &[(0.32, 0.), (0.26, 4.)],
            s.steps(10, 6, 4),
        );
    }
    s.block(WHITE, [19.6, 34., 7.8, 2.2], 4., 4.7);
    s.taper(WHITE, [19.6, 34., 7.8, 2.2], 4.7, 6., [0.1, 2.2]);
}

/// Half a ring of steps with room for a small audience.
fn theatre(s: &mut Site) {
    let mid = Vec2::new(8., -12.);
    let n = s.steps(12, 8, 5);
    for k in 0..4 {
        let (r, y) = (4. + 1.5 * k as f32, LOW + 0.5 * k as f32 + 0.3);
        for i in 0..n {
            let at = |i: usize, r: f32| mid + Vec2::from_angle(PI + PI * i as f32 / n as f32) * r;
            let quad = [at(i, r), at(i + 1, r), at(i + 1, r + 1.5), at(i, r + 1.5)];
            s.polygon([196, 186, 164], &quad, 0., y);
        }
    }
}
