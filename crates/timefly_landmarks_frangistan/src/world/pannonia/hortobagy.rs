//! The Nine-arched Bridge of Hortobágy, white and low, whose walls spread like open arms at both ends so
//! that herds would find their way onto it. `+x` runs along it to the village; zero is the water.
use super::*;

const HALF: f32 = 46.;
const WIDE: f32 = 4.4;

fn deck(x: f32) -> f32 {
    4.2 + 1.2 * (1. - (x / HALF).powi(2)).max(0.)
}

pub(super) fn bridge(s: &mut Site) {
    if s.phase == Some("wood") {
        s.with_finish(Finish::Timber, planks);
        return;
    }
    let step = 2. * HALF / 9.;
    for i in 0..9 {
        let x = -HALF + step * (i as f32 + 0.5);
        let top = deck(x);
        s.bay(
            LIME,
            Vec2::new(x, 0.),
            s.foot(-1.),
            [step - 2.6, top - 1.2, top],
            [2.6, 2. * WIDE],
            false,
        );
        s.block(
            COBBLES,
            [x, 0., step + 0.02, 2. * WIDE - 1.],
            top - 0.1,
            top + 0.08,
        );
        for side in [-1., 1.] {
            let z = side * (WIDE - 0.25);
            s.block(LIME, [x, z, step + 0.02, 0.5], top - 0.3, top + 1.);
            // A round column of brick at every pier, with a cap on the wall.
            let q = Vec2::new(x + 0.5 * step, side * (WIDE + 0.2));
            if i < 8 {
                s.post(LIME, q, &[(1., -1.), (1., top + 0.9), (0.7, top + 1.4)], 10);
            }
        }
    }
    // Beyond the arches the walls spread out over a bank of earth.
    for end in [-1., 1.] {
        let top = deck(HALF);
        for i in 0..6 {
            let [a, b] = [i, i + 1].map(|k| {
                let t = k as f32 / 6.;
                let x = end * (HALF + 36. * t);
                (x, WIDE + 7.6 * t * t, top - 1.6 * t)
            });
            let line = [
                Vec2::new(a.0, -a.1),
                Vec2::new(b.0, -b.1),
                Vec2::new(b.0, b.1),
                Vec2::new(a.0, a.1),
            ];
            let mean = 0.5 * (a.2 + b.2);
            s.polygon(COBBLES, &line, s.foot(-1.), mean);
            for side in [-1., 1.] {
                let ends = [a, b].map(|p| Vec2::new(p.0, side * p.1));
                let low = s.foot(-1.);
                s.strip(LIME, ends, [low, mean + 1.], 0.6);
            }
        }
        for side in [-1., 1.] {
            let q = Vec2::new(end * (HALF + 36.4), side * 12.1);
            s.post(LIME, q, &[(0.9, 0.), (0.9, 4.2), (0.5, 4.8)], 10);
        }
    }
}

/// The wooden bridge before it, on piles, with a rail that a cow could lean on.
fn planks(s: &mut Site) {
    let top = 3.4;
    s.block(TIMBER, [0., 0., 2. * HALF, 6.4], top - 0.4, top);
    for i in 0..=14 {
        let x = -HALF + 2. * HALF * i as f32 / 14.;
        for z in [-2.8, 0., 2.8] {
            let foot = Vec3::new(x, s.foot(-1.), z * 1.25);
            s.beam(TIMBER, foot, Vec3::new(x, top - 0.3, z), 0.22);
        }
        s.block(TIMBER, [x, 0., 0.4, 7.], top - 0.8, top - 0.4);
        for side in [-1., 1.] {
            s.block(TIMBER, [x, side * 3.1, 0.2, 0.2], top, top + 1.2);
        }
    }
    for side in [-1., 1.] {
        for y in [0.55, 1.1] {
            s.block(
                TIMBER,
                [0., side * 3.1, 2. * HALF, 0.14],
                top + y,
                top + y + 0.14,
            );
        }
    }
    for end in [-1., 1.] {
        let x = end * (HALF + 9.);
        s.taper(EARTH, [x, 0., 19., 9.], s.foot(-1.), top - 0.05, [17.6, 7.]);
    }
}

const EARTH: Colour = [142, 124, 92];
