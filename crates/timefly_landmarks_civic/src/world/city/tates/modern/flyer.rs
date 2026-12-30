//! What hangs in the Turbine Hall: a dragonfly of steel wire, 22 m long, slung from the roof. The
//! hall's own commissions change by the year, and this one is the game's.
use super::*;
use crate::parts::wire;

const COPPER_WIRE: Colour = [168, 104, 64];
const EYES: Colour = [58, 120, 104];

/// The dragonfly with its chest at `at`, looking west to whoever comes down the ramp.
pub(super) fn draw(s: &mut Site, at: Vec3) {
    let st = Stand::new(at, PI, 1.);
    let n = s.steps(12, 7, 0);
    let b = s.m.part(STEELWORK);
    let chest = [
        (v(-1.9, 0.1, 0.), 0.7, 0.7),
        (v(-1., 0.35, 0.), 1.25, 1.35),
        (v(0.4, 0.3, 0.), 1.3, 1.5),
        (v(1.6, 0., 0.), 0.95, 1.05),
        (v(2.1, -0.1, 0.), 0.45, 0.5),
    ];
    tube(b, &st, &chest, n);
    // The tail, ring by ring.
    let joints = 9;
    for k in 0..joints {
        let x = |k: f32| -1.9 - 13.6 * k / joints as f32;
        let r = 0.62 - 0.028 * k as f32 + if k > 6 { 0.12 } else { 0. };
        let y = |k: f32| 0.1 - 0.7 * (k / joints as f32).powi(2);
        let (a, b0) = (k as f32, k as f32 + 0.93);
        let ring = [
            (v(x(a), y(a), 0.), 0.8 * r, 0.8 * r),
            (v(x(a + 0.15), y(a + 0.15), 0.), r, r),
            (v(x(b0), y(b0), 0.), 0.86 * r, 0.86 * r),
        ];
        let paint = if k % 2 == 0 { COPPER_WIRE } else { STEELWORK };
        tube(s.m.part(paint), &st, &ring, n);
    }
    let head = [
        (v(2., 0., 0.), 0.4, 0.4),
        (v(2.6, 0., 0.), 0.95, 0.7),
        (v(3.2, -0.1, 0.), 0.6, 0.55),
    ];
    tube(s.m.part(STEELWORK), &st, &head, n);
    for z in [-0.72, 0.72] {
        let eye = [
            (v(2., 0.3, z), 0.25, 0.3),
            (v(2.35, 0.35, z), 0.66, 0.7),
            (v(2.8, 0.3, z), 0.7, 0.74),
            (v(3.25, 0.2, z), 0.42, 0.46),
            (v(3.4, 0.15, z), 0.1, 0.1),
        ];
        tube(s.m.part(EYES), &st, &eye, n);
    }
    for (x, reach) in [(1.4, 1.3), (0.6, 0.6), (-0.2, -0.5)] {
        for z in [-1f32, 1.] {
            let leg = [
                v(x, -0.7, 0.5 * z),
                v(x + 0.5 * reach, -1.9, 1.9 * z),
                v(x + reach, -3.4, 1.3 * z),
            ];
            limb(s.m.part(STEELWORK), &st, &leg, &[0.13, 0.09, 0.04], 5);
        }
    }
    for (x, sweep, chord) in [(0.9, 1.3, 2.3), (-0.7, -1.6, 2.9)] {
        for z in [-1., 1.] {
            wing(s, &st, v(x, 1.5, 0.6 * z), v(sweep, 1.7, 9.2 * z), chord);
        }
    }
    for (x, y) in [(1.6, 1.), (-1.4, 1.2), (-12., 0.1)] {
        let a = st.put(v(x, y, 0.));
        wire(s.m.part(EBONY), a, a.with_y(CEILING - 0.3), 0.03);
    }
    s.m.collide(st.put(v(0.6, 0.1, 0.)), v(5.6, 2.8, 2.8));
    s.m.collide(st.put(v(-8.6, -0.1, 0.)), v(13.8, 1.5, 1.3));
}

/// A wing of wire from its `root` out by `reach`, its veins closed along its two edges.
fn wing(s: &mut Site, st: &Stand, root: Vec3, reach: Vec3, chord: f32) {
    let ribs = s.steps(16, 6, 0);
    let lines = s.steps(5, 2, 0);
    // A point `t` of the way out and `u` of the way from the front edge to the back one.
    let at = |t: f32, u: f32| {
        let wide = chord * (0.3 + 0.7 * (PI * (0.12 + 0.72 * t)).sin()) * (1. - 0.55 * t.powi(5));
        st.put(root + reach * t - Vec3::X * wide * u)
    };
    let b = s.m.part(COPPER_WIRE);
    for k in 0..ribs {
        let [t0, t1] = [k, k + 1].map(|k| k as f32 / ribs as f32);
        for j in 0..=lines {
            let u = j as f32 / lines as f32;
            let r = if j == 0 { 0.07 } else { 0.03 };
            wire(b, at(t0, u), at(t1, u), r);
        }
        wire(b, at(t1, 0.), at((t1 - 0.03).max(0.), 1.), 0.03);
    }
    // The dark cell near the tip.
    let cell = [at(0.86, 0.), at(0.94, 0.), at(0.94, 0.16), at(0.86, 0.16)];
    for way in [Vec3::Y, Vec3::NEG_Y] {
        face(s.m.part(EBONY), &cell, way);
    }
    for k in 0..4 {
        let [a, b] = [k, k + 1].map(|k| at(k as f32 / 4., 0.5));
        let size = (b - a).abs() + v(chord, 0.1, 0.);
        s.m.collide((a + b) / 2., size);
    }
}
