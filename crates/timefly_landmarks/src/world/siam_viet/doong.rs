//! Son Doong, the largest cave passage known: a stretch of it 400 m long, high enough for a forty
//! storey tower, with a river on the floor and a wood under the hole where its roof fell in. The
//! real one lies deep in the ridge; here it has a hill of its own, open at both ends. `+x` runs
//! down the passage.
use super::*;
use crate::sculpt::{carve, melt};

const HALF: Vec2 = Vec2::new(204., 104.);
const TOP: f32 = 182.;
const ROCK: Colour = [142, 143, 124];
const SHADOW: Colour = [108, 111, 94];
/// The forest floor, which hangs on wherever the rock is not sheer.
const FOREST: Colour = [86, 106, 54];
const DEEP: Colour = [88, 90, 82];
const FLOWSTONE: Colour = [198, 184, 152];
/// Where the roof fell in, and how wide the hole is.
const HOLE: Vec2 = Vec2::new(62., 6.);
const RIM: f32 = 37.;
const RIVER: f32 = 3.2;

/// The middle of the passage at `x`, and half its width.
fn line(x: f32) -> (f32, f32) {
    let wide = 41. + 5. * (0.031 * x).sin();
    (13. * (0.017 * x).sin(), wide)
}

/// How high the cave's floor lies at `p`: sand, a river bed, and the hill of fallen roof.
fn floor(p: Vec2) -> f32 {
    let (mid, wide) = line(p.x);
    let heap = 30.
        * (1. - p.distance_squared(HOLE) / 62_f32.powi(2))
            .max(0.)
            .powf(1.4);
    let rough = 1.2 * (0.21 * p.x + 0.13 * p.y).sin() + 0.8 * (0.37 * p.y - 0.11 * p.x).sin();
    let bank = 7. + 9. * ((p.y - mid) / wide).abs().powi(3) + rough;
    let bed = ((p.y - river(p.x)).abs() - 7.) * 0.8;
    (bank + heap).min(1.4 + bed.max(0.) + 1.3 * heap)
}

fn river(x: f32) -> f32 {
    line(x).0 - 20. + 5. * (0.04 * x).sin()
}

fn rock(p: Vec3) -> f32 {
    let q = p.xz() / Vec2::new(198., 98.);
    let out = (q.x.powi(6) + q.y.powi(6)).powf(1. / 6.);
    let ragged = 3.4 * (0.071 * p.x + 1.2 * (0.05 * p.y).sin()).sin()
        + 2.4 * (0.13 * p.z - 0.06 * p.y + 0.04 * p.x).sin()
        + 1.3 * (0.24 * p.x + 0.31 * p.z).sin();
    let side = (out - 1.) * 98. + 0.19 * p.y + ragged + 4.;
    let top = 152.
        + 13. * (0.036 * p.x + 0.7).sin() * (0.05 * p.z + 0.4).cos()
        + 6. * (0.083 * p.x + 0.06 * p.z).sin();
    let mut d = -melt(-side, -(p.y - top) * 0.9, 16.);
    // The passage: a tall arch, widest a third of the way up.
    let (mid, wide) = line(p.x);
    let high = 104. + 9. * (0.027 * p.x + 1.).sin();
    let up = (p.y - 30.) / if p.y > 30. { high - 30. } else { 58. };
    let bump = 0.05 * (0.11 * p.x + 0.09 * p.y).sin() + 0.03 * (0.23 * p.x - 0.17 * p.y).sin();
    let hollow = (Vec2::new((p.z - mid) / wide, up).length() - 1. + bump) * wide * 0.9;
    let ground = floor(p.xz()) - p.y;
    d = carve(d, hollow.max(ground), 3.);
    // The skylight, flaring where it meets the passage.
    let flare = RIM + 0.0016 * (150. - p.y).max(0.).powi(2) * 0.5 + 0.12 * (p.y - 130.).max(0.);
    let shaft = (p.xz() - HOLE).length() - flare - 0.9 * ragged;
    carve(d, shaft.max(60. - p.y), 6.)
}

pub(super) fn cavern(s: &mut Site) {
    let cell = match s.lod {
        Lod::Full => 5.,
        Lod::Mid => 8.,
        Lod::Far => 15.,
    };
    s.ground(FOREST, HALF);
    let (lo, hi) = (point(-HALF, -4.), point(HALF, TOP));
    s.rock_skin(
        rock,
        [lo, hi],
        cell,
        [DEEP, SHADOW, ROCK],
        Some((60., FOREST)),
    );
    s.solid_rock(Vec2::new(200., 100.), TOP, 5., rock);
    // The river, in short straight reaches.
    for i in 0..26 {
        let x = -200. + 8. * (i as f32 + 0.5);
        if x < -6. {
            s.block(WATER, [x, river(x), 8.2, 17.], LOW, RIVER);
        }
    }
    dripstone(s);
    wood(s);
    if s.phase == Some("camp") {
        camp(s);
    }
}

/// Stalagmites, among them the great one people call the Hand of Dog, and curtains overhead.
fn dripstone(s: &mut Site) {
    let great = [
        (-92., 16., 15., 66.),
        (-81., 24., 8., 34.),
        (-104., 22., 7., 28.),
        (-150., 14., 8., 30.),
        (-30., 24., 6., 22.),
        (128., 8., 9., 38.),
        (143., -10., 6., 24.),
        (168., 6., 7., 26.),
    ];
    for (i, (x, z, r, h)) in great.into_iter().enumerate() {
        let p = Vec2::new(x, z);
        let lo = floor(p) - 2.;
        let n = s.steps(8, 5, 3);
        let mut line = vec![(r, lo)];
        for k in 0..n {
            let t = |j: f32| j / n as f32;
            let w = |t: f32| {
                r * (1. - 0.8 * t.powf(0.7)) * (1. + 0.12 * (23. * t * t + i as f32).sin())
            };
            let (a, b) = (t(k as f32 + 0.3), t(k as f32 + 0.9));
            line.extend([(w(a), lo + a * h), (0.94 * w(b), lo + b * h)]);
        }
        line.push((0., lo + h));
        s.post(FLOWSTONE, p, &line, s.steps(15, 9, 6));
    }
    if !s.near() {
        return;
    }
    // From the roof, where there is one.
    for i in 0..s.steps(60, 26, 0) {
        let x = 380. * (spread(i * 7 + 3) - 0.5);
        let (mid, wide) = line(x);
        let p = Vec2::new(x, mid + 1.2 * wide * (spread(i * 19 + 1) - 0.5));
        if p.distance(HOLE) < 56. {
            continue;
        }
        let Some(y) = (30..75)
            .map(|k| 2. * k as f32)
            .find(|&y| rock(point(p, y)) < 0.)
        else {
            continue;
        };
        let h = 5. + 11. * spread(i * 5);
        let r = 0.12 * h;
        let drop = [(0., y - h), (0.5 * r, y - 0.6 * h), (r, y + 2.5)];
        s.post(FLOWSTONE, p, &drop, s.steps(7, 5, 4));
    }
}

/// The highest rock at `p`.
fn roof(p: Vec2) -> Option<f32> {
    (0..90)
        .rev()
        .map(|k| 2. * k as f32)
        .find(|&y| rock(point(p, y)) < 0.)
}

/// Trees on the heap under the skylight, thirty metres tall and reaching for the light, and forest
/// over the hill.
fn wood(s: &mut Site) {
    for i in 0..s.steps(60, 34, 16) {
        let way = Vec2::from_angle(2.4 * i as f32);
        let p = HOLE + way * 40. * ((i as f32 + 0.6) / 60.).sqrt();
        let lo = floor(p) - 0.6;
        s.tree(p, lo, 14. + 15. * spread(i * 3 + 1));
    }
    let mut trees = Vec::new();
    for i in 0..380 {
        let p = Vec2::new(
            388. * (spread(i * 11 + 4) - 0.5),
            192. * (spread(i * 23 + 9) - 0.5),
        );
        if p.distance(HOLE) < RIM + 9. {
            continue;
        }
        if let Some(y) = roof(p).filter(|&y| y > 24.) {
            trees.push((p, y - 0.8, 9. + 7. * spread(i)));
        }
    }
    s.scrub(&trees, s.steps(trees.len(), 130, 60));
}

/// Tents on the sand, where people have slept since 2013.
fn camp(s: &mut Site) {
    const ORANGE: Colour = [226, 128, 50];
    for i in 0..9 {
        let p = Vec2::new(-52. + 6. * (i % 5) as f32, 6. + 7. * (i / 5) as f32);
        let lo = floor(p) - 0.3;
        s.gabled(ORANGE, [p.x, p.y, 2.4, 3.4], [lo, lo + 2.1]);
    }
    let p = Vec2::new(-60., 10.);
    let lo = floor(p) - 0.3;
    s.gabled([70, 104, 140], [p.x, p.y, 6., 8.], [lo + 2.2, lo + 4.]);
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        s.block(
            TIMBER,
            [p.x + 2.8 * x, p.y + 3.7 * z, 0.2, 0.2],
            lo,
            lo + 2.4,
        );
    }
}
