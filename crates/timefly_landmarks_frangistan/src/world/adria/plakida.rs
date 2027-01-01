//! The bridge of Plakidas in the Zagori: three arches in a row, and a path of stones that climbs over each
//! of them like a caterpillar. `+x` runs along it; zero is the water.
use super::*;

const HALF: f32 = 28.;
const WIDE: f32 = 1.6;
/// Middle, half the width and height of each arch.
const ARCHES: [[f32; 3]; 3] = [[-15.4, 6.2, 5.6], [0.4, 7., 6.6], [16.2, 6.2, 5.6]];

fn deck(x: f32) -> f32 {
    let hump = |[at, half, high]: [f32; 3]| {
        let t = ((x - at) / (half + 2.6)).abs().min(1.);
        (high + 1.1) - 2.6 * t * t * (3. - 2. * t)
    };
    let top = ARCHES.map(hump).into_iter().fold(0., f32::max);
    let end = ((HALF - x.abs()) / 6.).clamp(0., 1.);
    1.7 + (top - 1.7) * end
}

/// The underside: the arch if there is one here, or the ground.
fn under(x: f32, foot: f32) -> f32 {
    for [at, half, high] in ARCHES {
        let t = (x - at) / half;
        if t.abs() < 1. {
            return high * (1. - t * t).sqrt();
        }
    }
    foot
}

pub(super) fn bridge(s: &mut Site) {
    if s.phase == Some("wood") {
        s.with_finish(Finish::Timber, planks);
        return;
    }
    let foot = s.foot(-1.);
    // Cuts at every edge of an arch, so that the piers stay upright.
    let mut cuts = vec![-HALF, HALF];
    let n = s.steps(14, 9, 5);
    for [at, half, _] in ARCHES {
        for i in 0..=n {
            let a = std::f32::consts::PI * i as f32 / n as f32;
            cuts.push(at - half * a.cos());
        }
    }
    for i in 1..s.steps(28, 14, 6) {
        let x = -HALF + 2. * HALF * i as f32 / s.steps(28, 14, 6) as f32;
        if ARCHES
            .iter()
            .all(|[at, half, _]| (x - at).abs() > half + 0.1)
        {
            cuts.push(x);
        }
    }
    cuts.sort_by(f32::total_cmp);
    s.with_finish(Finish::Stone, |s| {
        for w in cuts.windows(2) {
            let [a, b] = [w[0], w[1]];
            let mid = 0.5 * (a + b);
            let low = |x: f32| {
                if under(mid, foot) > foot + 0.01 {
                    under(x, 0.).max(0.)
                } else {
                    foot
                }
            };
            let [p, q] = [low(a), low(b)];
            let part = s.m.part(SLATE);
            for side in [-1., 1.] {
                let z = side * WIDE;
                let line = [
                    Vec3::new(a, p, z),
                    Vec3::new(b, q, z),
                    Vec3::new(b, deck(b), z),
                    Vec3::new(a, deck(a), z),
                ];
                face(part, &line, Vec3::new(0., 0., side));
            }
            let across = |x: [f32; 2], y: [f32; 2]| {
                [
                    Vec3::new(x[0], y[0], -WIDE),
                    Vec3::new(x[1], y[1], -WIDE),
                    Vec3::new(x[1], y[1], WIDE),
                    Vec3::new(x[0], y[0], WIDE),
                ]
            };
            face(part, &across([a, b], [p, q]), Vec3::NEG_Y);
            let part = s.m.part(COBBLES);
            face(part, &across([a, b], [deck(a), deck(b)]), Vec3::Y);
        }
        // Upright stones along both edges, and a wedge at each pier against the flood.
        for i in 0..s.steps(46, 0, 0) {
            let x = -HALF + 1. + 1.2 * i as f32;
            for side in [-1., 1.] {
                let z = side * (WIDE - 0.14);
                s.block(SLATE, [x, z, 0.5, 0.24], deck(x) - 0.2, deck(x) + 0.42);
            }
        }
        for x in [-7.9, 8.7] {
            let line = [
                Vec2::new(x - 1.2, -WIDE),
                Vec2::new(x, -WIDE - 1.8),
                Vec2::new(x + 1.2, -WIDE),
            ];
            s.polygon(SLATE, &line, foot, 2.8);
        }
    });
}

/// What the monks crossed on before: planks on posts.
fn planks(s: &mut Site) {
    let top = 2.6;
    s.block(WOOD, [0., 0., 2. * HALF, 1.8], top - 0.2, top);
    for i in 0..=8 {
        let x = -HALF + 7. * i as f32;
        for side in [-1., 1.] {
            let foot = Vec3::new(x, s.foot(-1.), side * 1.3);
            s.beam(WOOD, foot, Vec3::new(x, top + 0.9, side * 0.8), 0.12);
        }
    }
    for side in [-1., 1.] {
        s.block(
            WOOD,
            [0., side * 0.84, 2. * HALF, 0.1],
            top + 0.8,
            top + 0.9,
        );
    }
}
