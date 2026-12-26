//! The hall's vault, its two end windows and the clock.

use super::*;
use crate::ornament::Facets;

/// Where the vault springs, how high it rises and its crown.
const SPRING: f32 = 16.65;
const RISE: f32 = 16.0;
pub(super) const CROWN: f32 = SPRING + RISE;
/// Half an arch's width, and the part of the vault's round, from each side, that is plaster.
const RIB: f32 = 1.6;
const PLASTERED: f32 = 0.22;
const GILT: Colour = [178, 144, 74];
const RECESS: Colour = [150, 140, 116];
const FACE: Colour = [246, 242, 228];
const HANDS: Colour = [34, 34, 40];

/// The vault's outline `(z, y)` at `t` of the way round it, `lift` metres off it, inwards.
fn round(t: f32, lift: f32) -> Vec2 {
    let d = Vec2::from_angle(PI * t);
    v2(AXIS + d.x * (HALF - lift), SPRING + d.y * (RISE - lift))
}

/// The hall itself: the vault and its boxes, the end walls' windows and the clock in the west one.
pub(super) fn room(s: &mut Site) {
    vaulting(s);
    let n = s.steps(20, 14, 6);
    let [inner, outer] = [0., -0.6]
        .map(|lift| -> Vec<Vec2> { (0..=n).map(|i| round(i as f32 / n as f32, lift)).collect() });
    guard_along(&mut s.m, HALL_X, &inner, &outer);
    let [x0, x1] = HALL_X;
    let segs = s.steps(32, 20, 10);
    for (x, out) in [(x0, Vec3::X), (x1, Vec3::NEG_X)] {
        let p = Panel::wall(v(x, SPRING + 0.4, AXIS), out);
        fan(&mut s.m, &p, v2(HALF - 1.6, RISE - 1.6), PANE, segs);
    }
    let p = Panel::wall(v(x1 - 0.2, 21.6, AXIS), Vec3::NEG_X);
    clock(&mut s.m, &p, segs);
    cornices(s);
}

/// The arches across the vault: one at each end of every bay of the river front, and on past them.
fn ribs() -> impl Iterator<Item = f32> {
    (0..10).map(|k| bay(k) - 1.5 * BAY)
}

/// A panel of the vault between `x` and round it between `t`, `lift` off it.
fn leaf([a, b]: [f32; 2], [t0, t1]: [f32; 2], lift: f32) -> (Vec<Vec3>, Vec3) {
    let [p, q] = [round(t0, lift), round(t1, lift)];
    let ring = vec![
        v(a, p.y, p.x),
        v(b, p.y, p.x),
        v(b, q.y, q.x),
        v(a, q.y, q.x),
    ];
    let mid = 0.5 * (p + q);
    (ring, v(0., SPRING - mid.y - 1., AXIS - mid.x))
}

/// `i` of `n` equal steps from the first to the second of `ends`, and the next one.
fn step(ends: [f32; 2], i: usize, n: usize) -> [f32; 2] {
    [i, i + 1].map(|i| ends[0] + (ends[1] - ends[0]) * i as f32 / n as f32)
}

/// Plaster over the panel of the vault between `x` and round it between `t`, in `cells` coffers
/// along and round, gilded rosettes in them when `rosettes`.
fn coffers(on: &mut Facets, x: [f32; 2], t: [f32; 2], [across, up]: [usize; 2], rosettes: bool) {
    for j in 0..up {
        let t = step(t, j, up);
        let (ring, look) = leaf(x, t, 0.);
        on.push(PLASTER, ring, look);
        for i in 0..across {
            let [a, b] = step(x, i, across);
            let (dx, dt) = (0.16 * (b - a), 0.16 * (t[1] - t[0]));
            let (ring, look) = leaf([a + dx, b - dx], [t[0] + dt, t[1] - dt], 0.05);
            on.push(RECESS, ring, look);
            if rosettes {
                // A square on its point.
                let mid = [0.5 * (a + b), 0.5 * (t[0] + t[1])];
                let r = [0.2 * (b - a).min(2.6), 0.2 * (t[1] - t[0])];
                let point = |[du, dv]: [f32; 2]| {
                    let q = round(mid[1] + r[1] * dv, 0.12);
                    v(mid[0] + r[0] * du, q.y, q.x)
                };
                let ring = [[-1., 0.], [0., -1.], [1., 0.], [0., 1.]].map(point);
                on.push(GILT, ring.to_vec(), look);
            }
        }
    }
}

/// The panes over the panel of the vault between `x`, in `cells` along and round, and their bars.
fn skylight(glass: &mut Facets, bars: &mut Facets, x: [f32; 2], [across, up]: [usize; 2]) {
    let span = [PLASTERED, 1. - PLASTERED];
    for j in 0..up {
        let t = step(span, j, up);
        let (ring, look) = leaf(x, t, 0.);
        glass.push(PANE, ring, look);
        let (bar, look) = leaf(x, [t[0] - 0.0015, t[0] + 0.0015], 0.06);
        bars.push(IRON, bar, look);
        for i in 1..across {
            let c = step(x, i, across)[0];
            let (bar, look) = leaf([c - 0.07, c + 0.07], t, 0.06);
            bars.push(IRON, bar, look);
        }
    }
}

/// The plaster of the arches and of the vault's feet, coffered, and the glass between.
fn vaulting(s: &mut Site) {
    let (mut plaster, mut glass) = (Facets::default(), Facets::default());
    let (n, full) = (s.steps(24, 16, 8), s.full());
    let foot = (PLASTERED * n as f32).round() as usize;
    let mut bays = Vec::new();
    let mut at = HALL_X[0];
    for x in ribs() {
        let rib = [(x - RIB).max(HALL_X[0]), x + RIB];
        if rib[0] - at > 0.2 {
            bays.push([at, rib[0]]);
        }
        coffers(&mut plaster, rib, [0., 1.], [1, n], full);
        at = rib[1];
    }
    bays.push([at, HALL_X[1]]);
    for x in bays {
        let across = ((x[1] - x[0]) / 2.8).round() as usize;
        for t in [[0., PLASTERED], [1. - PLASTERED, 1.]] {
            coffers(&mut plaster, x, t, [across, foot], full);
        }
        skylight(&mut glass, &mut plaster, x, [across, n / 2]);
    }
    plaster.draw(&mut s.m);
    glass.glaze(&mut s.m);
}

/// The cornice the vault springs from, and a pilaster down the wall under each of its arches.
fn cornices(s: &mut Site) {
    for (z, inward) in [(SIDES[0], 1f32), (SIDES[1], -1.)] {
        let slab = |out: f32| [z.min(z + inward * out), z.max(z + inward * out)];
        for (y, tall, out) in [(16.15, 0.5, 0.7), (15.6, 0.15, 0.3)] {
            let [a, b] = slab(out);
            deco_box(
                &mut s.m,
                CARVED,
                v(HALL_X[0], y, a),
                v(HALL_X[1], y + tall, b),
            );
        }
        let [a, b] = slab(0.45);
        for x in ribs() {
            let [lo, hi] = [x - RIB, x + RIB].map(|x| x.clamp(HALL_X[0], HALL_X[1]));
            deco_box(&mut s.m, CARVED, v(lo, STREET, a), v(hi, 16.15, b));
        }
    }
}

/// The disc or ring between the radii `r` on `p`, `lift` off it.
fn ring(m: &mut Model, p: &Panel, colour: Colour, lift: f32, r: [f32; 2], n: usize) {
    let at = |i: usize, r: f32| Vec2::from_angle(TAU * i as f32 / n as f32) * r;
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|i| [at(i, r[0]), at(i, r[1])]);
        if r[0] > 0. {
            p.paint(m, colour, lift, &[a[0], a[1], b[1], b[0]]);
        } else {
            p.paint(m, colour, lift, &[Vec2::ZERO, a[1], b[1]]);
        }
    }
}

/// A clock's face of radius `r` about the origin of `p`, at ten past ten; its rim gilded or carved.
pub(super) fn dial(m: &mut Model, p: &Panel, r: f32, n: usize, gilded: bool) {
    let rim = if gilded { GILT } else { SHADE };
    ring(m, p, FACE, 0.05, [0., 0.86 * r], n);
    ring(m, p, rim, 0.1, [0.84 * r, r], n);
    let mut ray = |a: f32, from: f32, to: f32, wide: f32, lift: f32| {
        let d = Vec2::from_angle(0.5 * PI - TAU * a);
        let w = d.perp() * 0.5 * wide * r;
        let (a, b) = (d * from * r, d * to * r);
        p.paint(m, HANDS, lift, &[a - w, b - w * 0.6, b + w * 0.6, a + w]);
    };
    for hour in 0..12 {
        ray(hour as f32 / 12., 0.62, 0.78, 0.07, 0.08);
    }
    ray(10.17 / 12., -0.1, 0.48, 0.09, 0.12);
    ray(10. / 60., -0.14, 0.72, 0.06, 0.14);
}

/// The gilded station clock, in its frame of scrolls and garlands under a crown.
fn clock(m: &mut Model, p: &Panel, n: usize) {
    let r = 2.5;
    // The frame's body stands a little off the window.
    let corner = [p.point(v2(-3.1, -3.7)), p.point(v2(3.1, 3.1))];
    let (lo, hi) = (corner[0].min(corner[1]), corner[0].max(corner[1]));
    solid_box(m, GILT, lo, hi + Vec3::X * 0.15);
    for side in [-1f32, 1.] {
        let scroll = [
            v2(3.1, -3.7),
            v2(4.6, -3.2),
            v2(4.1, -1.2),
            v2(3.5, 0.4),
            v2(3.1, 2.4),
        ];
        let wing: Vec<Vec2> = scroll.iter().map(|q| v2(side * q.x, q.y)).collect();
        p.paint(m, GILT, 0.06, &wing);
        ring(
            m,
            &p.placed(v2(side * 3.8, -2.6), 1.),
            RECESS,
            0.1,
            [0.3, 0.55],
            10,
        );
    }
    let crown = [
        v2(-3.4, 3.1),
        v2(3.4, 3.1),
        v2(2.2, 3.9),
        v2(0.9, 4.2),
        v2(0., 5.1),
    ];
    let crown: Vec<Vec2> = crown
        .into_iter()
        .chain([v2(-0.9, 4.2), v2(-2.2, 3.9)])
        .collect();
    p.paint(m, GILT, 0.06, &crown);
    p.fill(m, RECESS, 0.08, v2(-1.8, -3.4), v2(1.8, -2.8));
    ring(m, p, RECESS, 0.06, [r, 2.85], n);
    dial(m, p, r, n, true);
}
