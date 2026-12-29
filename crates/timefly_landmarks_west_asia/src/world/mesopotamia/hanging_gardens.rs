//! The Hanging Gardens of Babylon, one of the ancient wonders, as the Greeks told of them. Nobody
//! knows where they stood, or whether they did. This builds what Diodorus (2.10), Strabo (16.1.5)
//! and Curtius (5.1) describe: a square four plethra a side whose terraces rise "tier on tier like
//! a theatre" on brick vaults to 50 cubits, planted with full-grown trees and watered by screws
//! from the Euphrates.
//!
//! Local `+x` is the open front, toward the Processional Way. The city wall and the river are behind.
use super::super::falls::Fall;
use super::super::levant_kit::acre::palm;
use super::*;

const BAKED: Colour = [184, 138, 96];
const COPING: Colour = [212, 178, 132];
const GLAZE: Colour = [34, 86, 150];
const GOLD: Colour = [214, 174, 86];
const SHADOW: Colour = [74, 56, 44];
const SOIL: Colour = [104, 84, 58];
const LAWN: Colour = [98, 128, 62];
const VINE: Colour = [70, 116, 54];
const BLOOM: Colour = [176, 74, 92];
const FLAGS: Colour = [208, 192, 160];
const CEDAR: Colour = [122, 84, 54];
const WATERS: Colour = [58, 104, 112];
const MUDDY: Colour = [160, 134, 100];

/// Half the square's side.
const HALF: f32 = 58.;
/// The terraces: how many, how deep each is, and how much higher than the one below.
const TIERS: usize = 6;
const DEEP: f32 = 7.2;
const RISE: f32 = 4.15;
const PAVED: f32 = 0.7;
/// How far each tier's wings stop short of the front past the wings below.
const BACK_OFF: f32 = 5.4;
/// Half the court between the lowest wings.
const COURT: f32 = HALF - TIERS as f32 * DEEP;

/// A run of one terrace, from `a` to `b` along its outer edge.
#[derive(Clone, Copy)]
struct Run {
    a: Vec2,
    b: Vec2,
    /// The way down toward the court.
    down: Vec2,
}

fn top_m(tier: usize) -> f32 {
    PAVED + RISE * (tier + 1) as f32
}

/// Where tier `i`'s wings end toward the front.
fn wing_end(i: usize) -> f32 {
    HALF - BACK_OFF * i as f32
}

/// The inner edges of tier `i`: a wing, the back and the other wing.
fn runs(i: usize) -> [Run; 3] {
    let d = COURT + DEEP * i as f32;
    let front = wing_end(i);
    [
        Run {
            a: Vec2::new(front, -d),
            b: Vec2::new(-d, -d),
            down: Vec2::Y,
        },
        Run {
            a: Vec2::new(-d, -d),
            b: Vec2::new(-d, d),
            down: Vec2::X,
        },
        Run {
            a: Vec2::new(-d, d),
            b: Vec2::new(front, d),
            down: Vec2::NEG_Y,
        },
    ]
}

/// The bays of an open vault let into a wall from `a` to `b` that looks along `out`.
fn vaults(s: &mut Site, [a, b]: [Vec2; 2], out: Vec2, [lo, high]: [f32; 2], bay: f32) {
    if !s.near() {
        return;
    }
    let long = a.distance(b);
    let n = (long / bay) as usize;
    let line = arch(0.58 * bay, high, false, s.steps(5, 2, 1));
    for k in 0..n {
        let p = a.lerp(b, (k as f32 + 0.5) / n as f32);
        s.relief(SHADOW, point(p + out * 0.02, lo), out, &line, 0.1);
        if s.full() {
            // Piers stand out between them.
            let q = a.lerp(b, k as f32 / n as f32) + out * 0.2;
            let size = out.abs() * 0.5 + out.perp().abs() * 0.8;
            s.block(COPING, [q.x, q.y, size.x, size.y], lo, lo + high + 0.25);
        }
    }
}

/// The brick mass of the terraces, with the vaults that bear them open on every side.
fn masonry(s: &mut Site) {
    s.with_finish(Finish::Brick, |s| {
        for i in 0..TIERS {
            let d = COURT + DEEP * i as f32;
            let (hi, front) = (top_m(i), wing_end(i));
            let mid = d + 0.5 * DEEP;
            s.block(BAKED, [-mid, 0., DEEP, 2. * (d + DEEP)], 0., hi);
            for z in [-1., 1.] {
                let wing = [0.5 * (front - d), z * mid, front + d, DEEP];
                s.block(BAKED, wing, 0., hi);
                vaults(
                    s,
                    [Vec2::new(front, z * d), Vec2::new(front, z * (d + DEEP))],
                    Vec2::X,
                    [if i == 0 { PAVED } else { top_m(i - 1) - RISE }, 3.2],
                    0.5 * DEEP,
                );
            }
            // The step up from the terrace below.
            for run in runs(i) {
                let lo = if i == 0 { PAVED } else { top_m(i - 1) };
                vaults(s, [run.a, run.b], run.down, [lo + 0.75, 2.7], 5.2);
            }
        }
    });
    // Outside, three storeys of deep vaults carry the highest terrace.
    let end = wing_end(TIERS - 1);
    for k in 0..3 {
        let lo = PAVED + 8.2 * k as f32;
        for (a, b, out) in [
            (Vec2::new(-HALF, -HALF), Vec2::new(-HALF, HALF), Vec2::NEG_X),
            (Vec2::new(-HALF, -HALF), Vec2::new(end, -HALF), Vec2::NEG_Y),
            (Vec2::new(-HALF, HALF), Vec2::new(end, HALF), Vec2::Y),
        ] {
            vaults(s, [a, b], out, [lo, 6.4], 7.6);
            let (mid, span) = ((a + b) * 0.5, (b - a).abs() + out.abs() * 0.7);
            s.block(COPING, [mid.x, mid.y, span.x, span.y], lo + 7.2, lo + 7.7);
        }
    }
}

/// One terrace: its parapet, its bed of deep earth, and what grows there.
fn planted(s: &mut Site, i: usize) {
    let hi = top_m(i);
    for (k, run) in runs(i).into_iter().enumerate() {
        let Run { a, b, down } = run;
        let way = (b - a).normalize();
        let long = a.distance(b);
        let up = -down;
        // The parapet along the drop: a blue band of glazed brick under a gold line.
        let mid = (a + b) * 0.5;
        let bar = |off: f32, wide: f32, less: f32| {
            let p = mid + up * off;
            let size = way.abs() * (long - less) + up.abs() * wide;
            [p.x, p.y, size.x, size.y]
        };
        s.block(GLAZE, bar(0.3, 0.62, 0.), hi - 0.55, hi + 0.7);
        s.block(GOLD, bar(0.3, 0.72, 0.), hi + 0.1, hi + 0.28);
        // A walk behind the parapet, a runnel of water, and the bed against the next wall. The
        // back's beds reach into the corners.
        let into = if k == 1 { -2. * (DEEP - 0.6) } else { 0.8 };
        s.block(FLAGS, bar(1.3, 1.4, 0.), hi, hi + 0.06);
        s.block(COPING, bar(2.3, 0.9, into), hi, hi + 0.3);
        s.block(WATERS, bar(2.3, 0.5, into + 0.3), hi + 0.3, hi + 0.36);
        s.block(SOIL, bar(4.7, 4., into), hi, hi + 0.75);
        s.block(LAWN, bar(4.7, 3.7, into + 0.3), hi + 0.75, hi + 0.85);
        let span = long - into;
        let bed = hi + 0.8;
        let n = (span / s.steps(5, 7, 14) as f32) as usize;
        for j in 0..n {
            let seed = 97 * i + 31 * k + j;
            let u = ((j as f32 + 0.5) / n as f32 - 0.5) * span + 1.6 * (spread(seed) - 0.5);
            let p = mid + way * u + up * (4.6 + 1.3 * (spread(seed + 7) - 0.5));
            let tall = 5. + 3.6 * spread(seed + 3);
            match seed % 7 {
                0 | 3 => palm(s, p, bed, 1.1 * tall),
                1 | 5 => s.cypress(p, bed, 1.25 * tall),
                _ => s.tree(p, bed, tall),
            }
        }
        if !s.near() {
            continue;
        }
        // The fly pushes through leaves.
        let solid = s.m.colliders.len();
        // Low flowering bushes at the bed's edge.
        let n = (span / s.steps(4, 8, 30) as f32) as usize;
        for j in 0..n {
            let seed = 53 * i + 17 * k + j;
            let u = ((j as f32 + spread(seed)) / n as f32 - 0.5) * (span - 1.);
            let p = mid + way * u + up * 3.4;
            let c = [VINE, LAWN, BLOOM][seed % 3];
            s.boulder(c, p, bed - 0.1, 0.55 + 0.35 * spread(seed + 5));
        }
        // Creepers trail over the parapet and down the wall.
        let n = (long / s.steps(3, 6, 30) as f32) as usize;
        for j in 0..n {
            let seed = 71 * i + 13 * k + j;
            if seed.is_multiple_of(5) {
                continue;
            }
            let u = ((j as f32 + spread(seed)) / n as f32 - 0.5) * (long - 2.4);
            let drop = 0.9 + 2.4 * spread(seed + 2) * spread(seed + 8);
            let p = mid + way * u - up * 0.12;
            let wide = 0.8 + 1.1 * spread(seed + 4);
            let size = way.abs() * wide + up.abs() * 0.34;
            let foot = way.abs() * 0.35 * wide + up.abs() * 0.2;
            trail(s, p, [foot, size], [hi - drop, hi + 0.82]);
        }
        s.m.colliders.truncate(solid);
    }
}

/// A hanging spray of leaves: narrow at its foot and full at its head.
fn trail(s: &mut Site, p: Vec2, [foot, head]: [Vec2; 2], [lo, hi]: [f32; 2]) {
    s.taper(VINE, [p.x, p.y, foot.x, foot.y], lo, hi, head.into());
}

/// The water runs down the middle of the back, tier by tier, to a pool in the court.
fn cascade(s: &mut Site) {
    for i in 0..TIERS {
        let d = COURT + DEEP * i as f32;
        let hi = top_m(i);
        s.block(COPING, [-d - 1.4, 0., 3.4, 5.2], hi, hi + 0.86);
        s.block(WATERS, [-d - 1.3, 0., 3.3, 4.2], hi + 0.86, hi + 0.92);
        if s.near() {
            let foot = if i == 0 {
                PAVED + 0.5
            } else {
                top_m(i - 1) + 0.92
            };
            s.waterfall(Fall {
                lip: v(-d + 0.36, hi + 0.94, 0.),
                out: Vec2::X,
                wide: 3.6,
                drop: hi + 0.94 - foot,
                throw: 1.1,
            });
        }
    }
    let x = -COURT + 8.;
    s.block(COPING, [x, 0., 15., 11.], PAVED, PAVED + 0.45);
    s.block(WATERS, [x, 0., 14., 10.], PAVED + 0.45, PAVED + 0.5);
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The court between the wings, and the stairs from its front up each wing.
fn court(s: &mut Site) {
    s.block(FLAGS, [0., 0., 2. * HALF + 6., 2. * HALF + 6.], 0., PAVED);
    let x = 0.5 * (HALF - COURT) + 9.;
    for z in [-1., 1.] {
        s.block(COPING, [x, z * 8.4, 46., 6.6], PAVED, PAVED + 0.35);
        s.block(LAWN, [x, z * 8.4, 45.4, 6.], PAVED + 0.35, PAVED + 0.45);
        for j in 0..7 {
            let p = Vec2::new(x - 20. + 6.6 * j as f32, z * 8.4);
            palm(s, p, PAVED + 0.4, 7. + 2. * spread(j + 40));
        }
    }
    for i in 0..TIERS {
        // A flight against each wing's wall climbs from the terrace below.
        let lo = if i == 0 { PAVED } else { top_m(i - 1) };
        let front = wing_end(i) - 0.6;
        let steps = s.steps(12, 6, 3);
        for z in [-1., 1.] {
            let off = z * (COURT + DEEP * i as f32 - 0.85);
            for k in 0..steps {
                let run = 7. / steps as f32;
                let at = [front - run * (k as f32 + 0.5), off, run, 1.7];
                s.block(COPING, at, lo, lo + RISE * (k + 1) as f32 / steps as f32);
            }
        }
    }
}

/// The royal porch on the highest terrace, its cedar roof planted too.
fn porch(s: &mut Site) {
    let lo = top_m(TIERS - 1);
    let x = -HALF + 2.6;
    s.block(COPING, [x, 0., 5., 30.], lo, lo + 0.9);
    for j in 0..s.steps(9, 9, 5) {
        let n = s.steps(9, 9, 5) - 1;
        let z = 28. * (j as f32 / n as f32 - 0.5);
        for off in [-1.9, 1.9] {
            s.post(
                CEDAR,
                Vec2::new(x + off, z),
                &[(0.34, lo + 0.9), (0.26, lo + 4.4), (0.62, lo + 5.)],
                s.steps(8, 6, 4),
            );
        }
    }
    s.block(CEDAR, [x, 0., 5.4, 30.], lo + 5., lo + 5.5);
    s.block(GLAZE, [x, 0., 5.6, 30.4], lo + 5.5, lo + 6.1);
    s.block(LAWN, [x, 0., 5., 29.8], lo + 6.1, lo + 6.25);
    for j in 0..s.steps(14, 8, 0) {
        let z = 28. * (spread(j * 3) - 0.5);
        s.boulder(VINE, Vec2::new(x, z), lo + 6.1, 0.8 + 0.5 * spread(j));
    }
}

/// Strabo's screws, "through which the water was continually conducted up into the garden from the
/// Euphrates": three flights up the back wall between landings.
fn screws(s: &mut Site) {
    let x = -HALF - 1.4;
    let flights = 3;
    let rise = (top_m(TIERS - 1) - PAVED) / flights as f32;
    for i in 0..flights {
        let lo = PAVED + rise * i as f32;
        let (from, to) = (44. - 26. * i as f32, 21. - 26. * i as f32);
        // The cistern each one dips into.
        s.block(
            COPING,
            [x, from + 0.6, 2.7, 3.6],
            if i == 0 { 0. } else { lo - 0.6 },
            lo + 0.9,
        );
        s.block(WATERS, [x, from + 0.6, 2., 2.9], lo + 0.9, lo + 0.95);
        if i > 0 {
            for z in [-1.4, 1.4] {
                s.block(BAKED, [x, from + 0.6 + z, 2.4, 0.7], 0., lo - 0.6);
            }
        }
        let (a, b) = (v(x, lo + 0.7, from), v(x, lo + rise + 1.3, to));
        s.beam(CEDAR, a, b, 0.55);
        if s.full() {
            // The hoops round the wooden barrel.
            for k in 1..12 {
                let p = a.lerp(b, k as f32 / 12.);
                let along = (b - a).normalize() * 0.12;
                s.m.part(GOLD).prism(p - along, p + along, 0.62);
            }
        }
        for t in [0.34, 0.68] {
            let p = a.lerp(b, t);
            s.block(CEDAR, [x, p.z, 1.6, 0.4], 0., p.y - 0.5);
        }
    }
}

fn green(s: &mut Site) {
    court(s);
    masonry(s);
    for i in 0..TIERS {
        planted(s, i);
    }
    cascade(s);
    porch(s);
    screws(s);
}

/// The palaces abandoned: vaults fallen in, brick washing back to mud, and scrub where trees grew.
fn ruin(s: &mut Site) {
    s.block(MUDDY, [0., 0., 2. * HALF, 2. * HALF], 0., PAVED);
    for i in 0..TIERS {
        let d = COURT + DEEP * i as f32;
        let (front, mid) = (wing_end(i) - 6., d + 0.5 * DEEP);
        let mean = 1.6 + 1.7 * i as f32;
        let c = if i % 2 == 0 { MUDDY } else { BAKED };
        s.with_finish(Finish::Brick, |s| {
            s.broken(c, [-mid, 0., DEEP, 2. * d], PAVED, mean);
            for z in [-1., 1.] {
                s.broken(
                    c,
                    [0.5 * (front - d), z * mid, front + d, DEEP],
                    PAVED,
                    mean,
                );
            }
        });
    }
    // Slopes of fallen brick lie against the walls.
    for (x, z, l, w, h) in [
        (-46., -20., 22., 26., 8.),
        (-44., 26., 24., 22., 7.),
        (-8., -50., 34., 14., 7.4),
        (6., 50., 30., 14., 6.6),
        (-20., 4., 30., 20., 3.4),
    ] {
        s.taper(MUDDY, [x, z, l, w], PAVED, PAVED + h, [0.4 * l, 0.3 * w]);
    }
    s.strewn(BAKED, [0., 0., 108., 108.], PAVED, s.steps(70, 36, 14), 1.5);
    for i in 0..s.steps(40, 20, 0) {
        let p = Vec2::new(spread(i * 3) - 0.5, spread(i * 7 + 2) - 0.5) * 104.;
        s.boulder(VINE, p, PAVED, 0.6 + 0.6 * spread(i + 60));
    }
}

pub(super) fn build(s: &mut Site) {
    match s.phase {
        Some("ruin") => ruin(s),
        _ => green(s),
    }
}
