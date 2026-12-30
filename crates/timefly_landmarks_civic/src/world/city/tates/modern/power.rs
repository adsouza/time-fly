//! The hall while it was a power station: four turbines, each with its alternator, in a line.
use super::*;

const PLINTH: Colour = [140, 134, 122];
const RUST: Colour = [118, 78, 54];

/// The paint of the machines.
struct Paint {
    casing: Colour,
    second: Colour,
    pipe: Colour,
}

pub(super) fn draw(s: &mut Site, age: Age) {
    let paint = if age == Age::Power {
        Paint {
            casing: [92, 122, 106],
            second: [126, 148, 136],
            pipe: [176, 174, 164],
        }
    } else {
        Paint {
            casing: [96, 104, 90],
            second: RUST,
            pipe: [122, 104, 84],
        }
    };
    let z = (HALL_Z[0] + HALL_Z[1]) / 2. + 1.;
    for x in [-50., -18., 14., 46.] {
        set(s, v(x, STREET, z), &paint);
    }
    panels(s, age);
}

/// A turbine, its alternator and its exciter on one shaft, 26 m long.
fn set(s: &mut Site, at: Vec3, paint: &Paint) {
    let st = Stand::new(at, 0., 1.);
    let n = s.steps(16, 9, 0);
    let shaft = 3.4;
    let on = |x: f32, y: f32, z: f32| at + v(x, y, z);
    solid_box(&mut s.m, PLINTH, on(-13., -0.1, -3.4), on(13., 1.2, 3.4));
    // Every drum: its ends, its radius, its rims and its colour.
    for (x0, x1, r, casing) in [
        (-12., -8.6, 1.3, paint.casing),
        (-7.6, -4.6, 1.7, paint.casing),
        (-3.6, 2., 2.35, paint.second),
        (3.2, 9.6, 2.0, paint.casing),
        (10.4, 12.4, 0.9, paint.second),
    ] {
        let drum = [
            (v(x0, shaft, 0.), 0.7 * r, 0.7 * r),
            (v(x0 + 0.35, shaft, 0.), r, r),
            (v(x1 - 0.35, shaft, 0.), r, r),
            (v(x1, shaft, 0.), 0.7 * r, 0.7 * r),
        ];
        tube(s.m.part(casing), &st, &drum, n);
        if s.full() {
            for x in [x0 + 0.6, x1 - 0.6] {
                let rim = [
                    (v(x - 0.1, shaft, 0.), 1.05 * r, 1.05 * r),
                    (v(x + 0.1, shaft, 0.), 1.05 * r, 1.05 * r),
                ];
                tube(s.m.part(paint.pipe), &st, &rim, n);
            }
        }
        solid_box(
            &mut s.m,
            casing,
            on(x0 + 0.4, 1.2, -0.8 * r),
            on(x1 - 0.4, shaft, 0.8 * r),
        );
        s.m.collide(on((x0 + x1) / 2., shaft, 0.), v(x1 - x0, 1.8 * r, 1.8 * r));
    }
    s.rod(STEELWORK, on(-12.6, shaft, 0.), on(12.6, shaft, 0.), 0.28);
    // Steam goes over from one casing to the next.
    for z in [-0.9, 0.9] {
        let over = [
            v(-6.1, shaft + 1.4, z),
            v(-5.8, shaft + 3., z),
            v(-4.4, shaft + 3.6, z),
            v(-2.4, shaft + 3.4, z),
            v(-1.8, shaft + 2., z),
        ];
        limb(s.m.part(paint.pipe), &st, &over, &[0.4; 5], n.min(8));
    }
    for z in [-3.3, 3.3] {
        hall::rail(s, on(-12.9, 1.2, z), on(12.9, 1.2, z));
    }
}

/// The boards of dials and switches along the south side.
fn panels(s: &mut Site, age: Age) {
    let z = HALL_Z[1] - 1.1;
    let side = Wall::new([0., z - 0.9], [0., -1.], s.lod);
    for x in bays(120., 8) {
        let (lo, hi) = (v(x - 3.4, STREET, z - 0.9), v(x + 3.4, STREET + 2.5, z));
        solid_box(&mut s.m, [96, 100, 98], lo, hi);
        if !s.full() {
            continue;
        }
        for i in 0..6 {
            for (y, r) in [(2.4, 0.26), (1.7, 0.17)] {
                // `u` runs west along a wall that faces the river.
                let o = Opening::new(
                    -x - 2.7 + 1.08 * i as f32,
                    2. * r,
                    y - r,
                    y + r,
                    Head::Round,
                );
                side.pane(s.m.part([214, 210, 194]), o, 0.03);
            }
            let u = -x - 2.7 + 1.08 * i as f32;
            let lit = age == Age::Power && i % 2 == 0;
            let c = if lit { [186, 62, 44] } else { [70, 60, 54] };
            side.rib(s.m.part(c), [u - 0.06, u + 0.06], [1.25, 1.4], 0.06);
        }
    }
}
