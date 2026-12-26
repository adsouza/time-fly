//! Khoo Kongsi, a clan house in George Town: the temple on its raised floor, a paved square and
//! the opera stage that faces it. `+x` runs north-west, from the temple to the stage.
use super::*;

const GRANITE: Colour = [176, 170, 158];
const CARVED: Colour = [186, 138, 66];
const RED: Colour = [162, 52, 40];
const GLAZE: Colour = [196, 116, 62];
const JADE: Colour = [78, 128, 104];
/// The temple's middle and the stage's along the axis, and the raised floor.
const TEMPLE: f32 = -21.;
const STAGE: f32 = 32.;
const FLOOR: f32 = 3.4;

pub(super) fn hall(s: &mut Site) {
    s.block(GRANITE, [0., 0., 84., 34.], 0., LOW);
    match s.phase {
        Some("house") => bungalow(s),
        _ => {
            temple(s);
            stage(s);
        }
    }
    for side in [-1., 1.] {
        s.tree(Vec2::new(12., 13. * side), 0.4, 5. + side);
    }
}

/// The planter's house that the clan bought first.
fn bungalow(s: &mut Site) {
    s.block(LIME, [TEMPLE, 0., 18., 22.], 0., 7.);
    s.four_slopes(TILE, [TEMPLE, 0., 21., 25.], 7.2, 4.6);
    for z in [-9., -3., 3., 9.] {
        s.post(
            LIME,
            Vec2::new(TEMPLE + 10.8, z),
            &[(0.4, 0.5), (0.34, 7.)],
            8,
        );
    }
    let ends = [-10., 10.].map(|z| Vec2::new(TEMPLE + 9., z));
    s.openings(
        [92, 104, 84],
        ends,
        Vec2::X,
        s.steps(6, 4, 0),
        3.8,
        [1.3, 2.4],
    );
}

/// Three halls side by side under roofs crowded with dragons, with a porch for prayers in front.
fn temple(s: &mut Site) {
    s.block(GRANITE, [TEMPLE - 1., 0., 28., 30.], 0., FLOOR);
    // A kitchen and stores lie under the hall, behind a row of arches.
    let front = [-14., 14.].map(|z| Vec2::new(TEMPLE + 13., z));
    s.openings(DARK, front, Vec2::X, s.steps(8, 6, 0), 0.9, [1.5, 1.8]);
    s.block(PATH, [TEMPLE - 1., 0., 27., 29.], FLOOR, FLOOR + 0.1);
    let y = FLOOR + 0.1;
    for (z, w, h) in [(0., 12., 6.8), (-9.8, 7.6, 5.8), (9.8, 7.6, 5.8)] {
        let at = [TEMPLE - 5., z, 18., w];
        s.room(
            LIME,
            at,
            0.6,
            [y, y + h],
            [[0., 0.], [0.5 * w, 3.8], [0., 0.], [0., 0.]],
        );
        let x = TEMPLE + 4.1;
        s.block(CARVED, [x, z, 0.3, w - 0.8], y + 3.8, y + h - 0.5);
        for k in [-0.34, 0.34] {
            s.block(RED, [x, z + k * w, 0.24, 0.2 * w], y, y + 3.7);
        }
        // An altar with golden tablets, lit by lamps.
        s.block(RED, [TEMPLE - 12., z, 1.6, 0.5 * w], y, y + 1.3);
        s.stepped(
            CARVED,
            [TEMPLE - 13., z, 1.2, 0.6 * w],
            [y + 1.3, y + 3.6],
            4,
            [0.5, 0.3 * w],
        );
        s.m.light(
            Vec3::new(TEMPLE - 6., y + 3.6, z),
            9.,
            [
                Vec3::new(TEMPLE - 14., y - 0.2, z - 0.5 * w),
                Vec3::new(TEMPLE + 4.6, y + h, z + 0.5 * w),
            ],
        );
        swallowtail(s, [TEMPLE - 4.6, z, 20.4, w + 1.4], y + h, 3.6);
    }
    // The porch: carved posts and a second roof lower than the hall's.
    for x in [TEMPLE + 6., TEMPLE + 11.6] {
        for z in [-13., -7.4, -3.2, 3.2, 7.4, 13.] {
            let n = s.steps(10, 7, 5);
            s.post(
                GRANITE,
                Vec2::new(x, z),
                &[(0.42, y), (0.3, y + 0.4), (0.3, y + 4.6), (0.42, y + 4.9)],
                n,
            );
        }
    }
    s.block(CARVED, [TEMPLE + 8.8, 0., 6.6, 27.4], y + 4.9, y + 5.4);
    swallowtail(s, [TEMPLE + 8.8, 0., 8., 14.], y + 5.4, 2.8);
    for side in [-1., 1.] {
        swallowtail(s, [TEMPLE + 8.8, 10.6 * side, 7.4, 7.], y + 5.2, 2.);
    }
    s.block(GRANITE, [TEMPLE + 12.6, 8.6, 0.3, 10.], y, y + 1.1);
    s.block(GRANITE, [TEMPLE + 12.6, -8.6, 0.3, 10.], y, y + 1.1);
    let (a, b) = (
        Vec3::new(TEMPLE + 19.4, LOW, 0.),
        Vec3::new(TEMPLE + 13., y, 0.),
    );
    s.climb(GRANITE, a, b, 5.4, 0.3);
}

/// A roof whose ridge runs across the hall and turns up at the ends like a swallow's tail, with
/// dragons and flowers cut from broken bowls along it.
fn swallowtail(s: &mut Site, [x, z, l, w]: [f32; 4], eaves: f32, rise: f32) {
    let n = s.steps(8, 5, 3);
    for side in [-1., 1.] {
        s.shell(GLAZE, n, s.steps(4, 2, 1), |u, v| {
            let k = 2. * u - 1.;
            let lift = 0.24 * rise * k.powi(4);
            let sag = 0.14 * rise * (PI * v).sin();
            Vec3::new(
                x + side * 0.5 * l * (1. - v),
                eaves + rise * v - sag + lift,
                z + 0.5 * w * k,
            )
        });
        let gable = [
            Vec3::new(x - 0.5 * l, eaves + 0.24 * rise, z + side * 0.5 * w),
            Vec3::new(x + 0.5 * l, eaves + 0.24 * rise, z + side * 0.5 * w),
            Vec3::new(x, eaves + 1.24 * rise, z + side * 0.5 * w),
        ];
        face(s.m.part(LIME), &gable, Vec3::new(0., 0., side));
    }
    s.m.collide(
        Vec3::new(x, eaves + 0.25 * rise, z),
        Vec3::new(l, 0.5 * rise, w),
    );
    s.m.collide(
        Vec3::new(x, eaves + 0.75 * rise, z),
        Vec3::new(0.5 * l, 0.5 * rise, w),
    );
    let y = eaves + rise;
    for i in 0..n {
        let k = |i: usize| 2. * i as f32 / n as f32 - 1.;
        let at = |k: f32| Vec3::new(x, y + 0.24 * rise * k.powi(4) + 0.2, z + 0.49 * w * k);
        s.beam(JADE, at(k(i)), at(k(i + 1)), 0.3);
    }
    if s.full() {
        for i in 0..7 {
            let k = 0.26 * (i as f32 - 3.);
            let c = [RED, JADE, CARVED][i % 3];
            let p = Vec2::new(x, z + 0.5 * w * k);
            s.post(c, p, &[(0.2, y + 0.3), (0.36, y + 0.8), (0., y + 1.3)], 6);
        }
    }
}

/// The opera stage, for the seventh month of the year.
fn stage(s: &mut Site) {
    s.block(GRANITE, [STAGE, 0., 12., 13.], 0., 1.9);
    s.block(TIMBER, [STAGE, 0., 11.6, 12.6], 1.9, 2.);
    for x in [STAGE - 5.2, STAGE + 5.2] {
        for z in [-5.6, 5.6] {
            s.post(
                RED,
                Vec2::new(x, z),
                &[(0.26, 2.), (0.26, 6.6)],
                s.steps(10, 7, 5),
            );
        }
    }
    s.block(RED, [STAGE + 2.4, 0., 0.24, 11.], 2., 5.8);
    s.block(CARVED, [STAGE, 0., 11., 12.], 6.4, 6.8);
    swallowtail(s, [STAGE, 0., 13.4, 14.4], 6.8, 2.8);
}
