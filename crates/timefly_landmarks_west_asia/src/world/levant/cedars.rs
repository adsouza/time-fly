//! The Cedars of God: what is left of the forest that built the temples of Egypt and Jerusalem.
use super::*;

const NEEDLES: Colour = [52, 84, 62];
const PALE_NEEDLES: Colour = [74, 108, 78];
const BARK: Colour = [106, 92, 78];

/// Where the grove stops, half its length and half its width.
const HALF: Vec2 = Vec2::new(96., 62.);

pub(super) fn grove(s: &mut Site) {
    // The oldest trees stand in every age. The rest thin out and come back.
    let old = [
        (Vec2::new(-22., -8.), 33.),
        (Vec2::new(14., 16.), 35.),
        (Vec2::new(48., -18.), 31.),
        (Vec2::new(-60., 20.), 34.),
    ];
    for (i, (p, h)) in old.into_iter().enumerate() {
        great(s, p, h, i);
    }
    let (count, least, most) = match s.phase {
        Some("forest") => (120, 20., 34.),
        Some("few") => (22, 18., 27.),
        Some("walled") => (74, 7., 21.),
        _ => (112, 12., 26.),
    };
    let mut placed: Vec<Vec2> = old.iter().map(|t| t.0).collect();
    let mut n = 0;
    for i in 0..900 {
        let p = Vec2::new(spread(i * 5 + 2) - 0.5, spread(i * 11 + 7) - 0.5) * 2. * HALF;
        let inside = (p / HALF).length() < 0.96;
        let clear = (p - Vec2::new(-2., 34.)).length() > 13.;
        let gap = if count > 100 { 9. } else { 10. };
        if !inside || !clear || placed.iter().any(|q| q.distance(p) < gap) {
            continue;
        }
        placed.push(p);
        n += 1;
        let h = least + (most - least) * spread(i + 5);
        cedar(s, p, h, i);
        if n >= count {
            break;
        }
    }
    if matches!(s.phase, Some("walled" | "grown")) {
        // The wall that keeps the goats out, and the small chapel.
        let n = s.steps(48, 24, 12);
        for i in 0..n {
            let [a, b] = [radial(i, n), radial(i + 1, n)].map(|p| p * (HALF + 5.));
            segment(&mut s.m, RUBBLE, a, b, 0., 1.7, 0.8);
        }
        let p = Vec2::new(-2., 34.);
        s.with_finish(Finish::Stone, |s| {
            s.block(ASHLAR, [p.x, p.y, 10., 6.6], 0., 4.4);
            s.block(RUBBLE, [p.x, p.y, 10.6, 7.2], 4.4, 4.9);
            s.block(DARK, [p.x - 5.02, p.y, 0.06, 1.3], 0., 2.3);
            for side in [-1., 1.] {
                s.block(ASHLAR, [p.x - 4., p.y + side * 0.8, 0.5, 0.5], 4.9, 6.4);
            }
            s.block(ASHLAR, [p.x - 4., p.y, 0.6, 2.3], 6.4, 6.9);
            s.block(BRONZE, [p.x - 4., p.y, 0.6, 0.6], 5.6, 6.3);
        });
    }
}

/// A flat fan of boughs, `r` across, round but for a notch or two.
fn tier(s: &mut Site, c: Colour, p: Vec2, y: f32, r: f32, seed: usize) {
    let n = s.steps(9, 6, 5);
    let rise = 0.16 * r + 0.3;
    let edge = |i: usize| {
        let i = i % n;
        let far = r * (0.74 + 0.36 * spread(seed * 13 + i * 5));
        let q = p + Vec2::from_angle(TAU * (i as f32 + 0.4 * spread(seed)) / n as f32) * far;
        point(q, y + 0.3 * rise * spread(seed + i))
    };
    let (high, low) = (point(p, y + rise), point(p, y - 0.35 * rise));
    let part = s.m.part(c);
    for i in 0..n {
        let (a, b) = (edge(i), edge(i + 1));
        face(part, &[high, a, b], Vec3::Y);
        face(part, &[low, a, b], Vec3::NEG_Y);
    }
    s.m.collide(point(p, y + 0.4 * rise), Vec3::new(1.5 * r, rise, 1.5 * r));
}

/// A cedar grown among others: one trunk, with its boughs in level tiers.
fn cedar(s: &mut Site, p: Vec2, h: f32, seed: usize) {
    let r = 0.018 * h + 0.1;
    s.post(
        BARK,
        p,
        &[(1.4 * r, 0.), (r, 0.2 * h), (0.4 * r, 0.9 * h)],
        s.steps(6, 5, 4),
    );
    let n = s.steps(6, 4, 2);
    for i in 0..n {
        let t = i as f32 / n as f32;
        // Old cedars are nearly as broad at the top as below.
        let y = h * (0.26 + 0.74 * t);
        let wide = h * 0.25 * (1.05 - 0.55 * t * t);
        let lean = Vec2::from_angle(6. * spread(seed + i * 3)) * 0.25 * wide;
        let c = if (seed + i).is_multiple_of(3) {
            PALE_NEEDLES
        } else {
            NEEDLES
        };
        tier(s, c, p + lean, y, wide, seed + i * 7);
    }
}

/// One of the four giants, 12 to 14 m round the trunk, which forks low into many.
fn great(s: &mut Site, p: Vec2, h: f32, seed: usize) {
    let trunk = [(2.6, 0.), (2.1, 1.5), (2.2, 5.), (1.6, 6.4)];
    s.post(BARK, p, &trunk, s.steps(12, 8, 6));
    let n = 6;
    for i in 0..n {
        let way = Vec2::from_angle(TAU * (i as f32 + 0.5 * spread(seed + i)) / n as f32);
        let far = if i == 0 {
            1.
        } else {
            6. + 3.4 * spread(seed * 3 + i)
        };
        let top = h * if i == 0 {
            1.
        } else {
            0.66 + 0.24 * spread(seed + 5 * i)
        };
        let elbow = point(p + way * far, 0.42 * top);
        s.beam(BARK, point(p + way * 0.8, 4.6), elbow, 0.75);
        let tip = point(p + way * far * 1.2, if i == 0 { top } else { 0.93 * top });
        s.beam(BARK, elbow, tip, 0.45);
        for k in 0..s.steps(5, 3, 2) {
            let t = k as f32 / s.steps(5, 3, 2) as f32;
            let y = top * (0.4 + 0.54 * t);
            let q = p + way * far * (1.1 + 0.2 * t);
            let c = if (k + i).is_multiple_of(3) {
                PALE_NEEDLES
            } else {
                NEEDLES
            };
            tier(s, c, q, y, 5.6 * (1.1 - 0.6 * t), seed * 31 + i * 7 + k);
        }
    }
}
