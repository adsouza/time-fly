//! Round tombs of dry stone from the first farmers of the Oman mountains: a row like beehives on a
//! ridge at Al-Ayn, and the great dressed one at Hili, with animals carved over its doors.
use super::*;

const SLATE: Colour = [150, 122, 94];
const SHADOW: Colour = [120, 98, 78];
const DRESSED: Colour = [216, 204, 178];

/// Nineteen tombs in a row along a low ridge. `+x` runs along it, `+z` looks south-east.
pub(super) fn al_ayn(s: &mut Site) {
    let new = s.phase == Some("new");
    ridge(s);
    for i in 0..19 {
        let t = i as f32 / 18. - 0.5;
        let p = Vec2::new(112. * t, 1.6 * (9. * t).sin() + 1.2 * spread(i) - 0.6);
        let whole = new || !matches!(i, 2 | 5 | 9 | 10 | 15 | 17);
        beehive(
            s,
            p,
            crest(p),
            if whole { 1. } else { 0.4 + 0.3 * spread(i * 7) },
            i,
        );
    }
}

/// How high the ridge is at `p`.
fn crest(p: Vec2) -> f32 {
    let end = (1. - (p.x / 68.).powi(4)).max(0.);
    LOW + end * (3.6 + 0.8 * (0.07 * p.x + 1.).sin()) * (1. - (p.y / 17.).powi(2)).max(0.)
}

fn ridge(s: &mut Site) {
    let (n, m) = (s.steps(30, 18, 10), s.steps(10, 6, 4));
    let at = |i: usize, k: usize| {
        let p = Vec2::new(
            136. * (i as f32 / n as f32 - 0.5),
            34. * (k as f32 / m as f32 - 0.5),
        );
        point(p, crest(p))
    };
    let part = s.m.part(GRAVEL);
    for i in 0..n {
        for k in 0..m {
            let quad = [at(i, k), at(i, k + 1), at(i + 1, k + 1), at(i + 1, k)];
            face(part, &[quad[0], quad[1], quad[2]], Vec3::Y);
            face(part, &[quad[0], quad[2], quad[3]], Vec3::Y);
        }
    }
    s.heap(Vec2::new(68., 17.), 4., crest);
}

/// One tomb, its walls leaning in to a flat top, with a small pointed door on the south-east.
fn beehive(s: &mut Site, p: Vec2, lo: f32, share: f32, seed: usize) {
    let r = 2.4 + 0.4 * spread(seed * 3);
    let h = 4. + 0.6 * spread(seed * 5);
    let n = s.steps(16, 10, 6);
    let full = [
        (r, 0.),
        (1.02 * r, 0.3 * h),
        (0.86 * r, 0.62 * h),
        (0.52 * r, 0.92 * h),
        (0.3 * r, h),
    ];
    let mut line = vec![(r + 0.2, lo - 0.6)];
    for (r, y) in full {
        if y <= share * h {
            line.push((r, lo + y));
        }
    }
    s.post(SLATE, p, &line, n);
    if share < 1. {
        // Fallen stone round the foot.
        for i in 0..s.steps(7, 3, 0) {
            let q = p + radial(i, 7) * (r + 0.7 + spread(seed + i));
            s.block(SHADOW, [q.x, q.y, 0.8, 0.6], lo - 0.5, lo + 0.35);
        }
        return;
    }
    if s.near() {
        // The outer wall stops short of the top, a step all the way round.
        s.post(
            SHADOW,
            p,
            &[(1.06 * r, lo + 0.3 * h), (1.06 * r, lo + 0.34 * h)],
            n,
        );
        s.panel(NIGHT, p + Vec2::Y * 1.0 * r, Vec2::Y, [0.7, 1.1], lo + 0.2);
    }
}

/// The Grand Tomb at Hili: a ring of dressed blocks 12 m across. `+z` looks out of one of its two
/// doors, over which two people stand between two oryxes.
pub(super) fn hili(s: &mut Site) {
    const R: f32 = 6.;
    let stage = s.phase.unwrap_or("now");
    let n = s.steps(36, 20, 12);
    s.block(GRAVEL, [0., 0., 19., 19.], 0., LOW);
    let mid = Vec2::ZERO;
    if stage == "fallen" {
        s.post(
            GRAVEL,
            mid,
            &[(8.4, 0.3), (6.2, 1.2), (3.4, 1.8), (0., 2.)],
            n,
        );
        for i in 0..s.steps(20, 10, 4) {
            let p = radial(i, 20) * (5. + 3. * spread(i * 3));
            let size = 0.8 + 0.8 * spread(i);
            s.placed(p, spread(i * 7) * PI, |s| {
                s.block(
                    PALE,
                    [0., 0., 1.5 * size, size],
                    0.,
                    1.2 + 0.7 * spread(i * 5),
                );
            });
        }
        return;
    }
    s.post(PALE, mid, &[(R + 1.1, 0.), (R + 1.1, 0.95)], n);
    let top = if stage == "tomb" { 4.6 } else { 3.9 };
    s.post(DRESSED, mid, &[(R, 0.9), (R - 0.12, top)], n);
    if stage == "tomb" {
        s.post(
            PALE,
            mid,
            &[(R - 0.1, top), (R - 0.5, top + 0.4), (0., top + 0.9)],
            n,
        );
    }
    if !s.near() {
        return;
    }
    for out in [Vec2::Y, Vec2::NEG_Y] {
        let p = out * (R - 0.06);
        // A doorway a step up from the plinth, closed by a slab with a handle.
        s.panel(PALE, p, out, [2.1, 2.4], 1.);
        s.block(NIGHT, [p.x, p.y, 0.9, 0.3], 1., 2.2);
        if s.full() {
            carving(s, point(p + out * 0.16, 2.5), out);
        }
    }
    if s.full() {
        for k in 1..5 {
            let y = 0.9 + 0.72 * k as f32;
            s.post(PALE, mid, &[(R + 0.02, y), (R + 0.02, y + 0.04)], n);
        }
    }
}

/// Two people hand in hand between two oryxes with long straight horns.
fn carving(s: &mut Site, at: Vec3, out: Vec2) {
    let across = point(out.perp(), 0.);
    let mut stroke = |a: [f32; 2], b: [f32; 2], r: f32| {
        let lay = |[u, v]: [f32; 2]| at + across * u + Vec3::Y * v;
        s.beam(PALE, lay(a), lay(b), r);
    };
    for side in [-1., 1.] {
        stroke([side * 0.12, 0.1], [side * 0.12, 0.42], 0.05);
        stroke([side * 0.12, 0.44], [side * 0.12, 0.54], 0.06);
        stroke([side * 0.12, 0.3], [0., 0.2], 0.025);
        stroke([side * 0.5, 0.3], [side * 0.95, 0.3], 0.09);
        for x in [0.52, 0.6, 0.86, 0.94] {
            stroke([side * x, 0.24], [side * x, 0.], 0.025);
        }
        stroke([side * 0.5, 0.34], [side * 0.38, 0.46], 0.06);
        stroke([side * 0.4, 0.5], [side * 0.62, 0.84], 0.018);
    }
}
