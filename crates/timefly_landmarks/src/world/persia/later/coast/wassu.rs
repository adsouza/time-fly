//! The stone circles of Wassu, in the Gambia: eleven rings of laterite pillars round graves a thousand
//! years old, among about a thousand such rings along the river.
//!
//! `+x` is east, `+z` south. Single stones stand in line to the east of each ring.
use super::*;

const STONE: Colour = [142, 92, 70];
const DARK: Colour = [116, 76, 60];
const EARTH: Colour = [176, 130, 92];

/// Each ring's middle, its radius, how many stones it has and how high they are.
const RINGS: [([f32; 2], f32, usize, f32); 11] = [
    ([-26., -30.], 2.9, 14, 2.2),
    ([-12., -38.], 2.4, 12, 1.7),
    ([4., -30.], 3.1, 16, 2.4),
    ([20., -36.], 2.3, 11, 1.4),
    ([-30., -10.], 2.6, 13, 1.5),
    ([-10., -14.], 3., 14, 2.),
    ([12., -8.], 2.5, 12, 1.8),
    ([-24., 12.], 2.8, 14, 1.6),
    ([-2., 10.], 2.3, 10, 1.3),
    ([18., 16.], 2.9, 15, 2.1),
    ([-10., 32.], 2.5, 12, 1.6),
];

pub(super) fn circles(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let n = if stage == "first" { 4 } else { RINGS.len() };
    s.with_finish(Finish::Stone, |s| {
        for (i, &(mid, r, count, high)) in RINGS.iter().take(n).enumerate() {
            let mid = Vec2::from(mid);
            // A low swell of earth over the grave.
            if s.near() {
                let sides = s.steps(16, 10, 6);
                s.post(
                    EARTH,
                    mid,
                    &[(0.8 * r, 0.), (0.5 * r, 0.56), (0., 0.75)],
                    sides,
                );
            }
            for k in 0..count {
                let seed = i * 23 + k;
                pillar(
                    s,
                    mid + radial(k, count) * r,
                    high * (0.82 + 0.2 * spread(seed)),
                    stage == "now",
                    seed,
                );
            }
            for k in 0..1 + i % 3 {
                let p = mid
                    + Vec2::new(
                        r + 3.4 + 0.3 * k as f32,
                        1.7 * (k as f32 - 0.5 * (i % 3) as f32),
                    );
                pillar(s, p, 0.9 * high, stage == "now", i * 31 + k + 7);
            }
        }
    });
    if stage == "first" || stage == "all" {
        // The people who brought the stones lived near by.
        for i in 0..5 {
            let p = Vec2::new(34. + 5. * spread(i), -34. + 15. * i as f32);
            hut(s, [EARTH, STRAW], p, 0., [2.2, 1.9, 2.4]);
        }
    } else {
        for i in 0..7 {
            let p = Vec2::new(-40. + 80. * spread(i * 5 + 1), -44. + 88. * spread(i * 3));
            if RINGS.iter().all(|r| p.distance(r.0.into()) > 7.) {
                s.tree(p, 0., 5. + 4. * spread(i));
            }
        }
    }
}

/// One pillar, a little narrower at the foot, some with a hollow or a ball on top. A few have fallen,
/// and visitors leave small stones on the rest.
fn pillar(s: &mut Site, p: Vec2, h: f32, old: bool, seed: usize) {
    let r = 0.3 + 0.12 * spread(seed * 3);
    let n = s.steps(12, 8, 5);
    let c = if seed.is_multiple_of(3) { DARK } else { STONE };
    if old && seed % 13 == 5 {
        let way = Vec2::from_angle(6. * spread(seed)) * 0.5 * h;
        s.rod(c, point(p - way, r + 0.2), point(p + way, r + 0.15), r);
        return;
    }
    s.post(
        c,
        p,
        &[
            (0.88 * r, 0.),
            (r, 0.35 * h),
            (0.95 * r, 0.94 * h),
            (0.8 * r, h),
        ],
        n,
    );
    if !s.full() {
        return;
    }
    if seed.is_multiple_of(7) {
        s.post(
            c,
            p,
            &[(0.2 * r, h - 0.05), (0.45 * r, h + 0.14), (0., h + 0.3)],
            8,
        );
    } else if old {
        for k in 0..3 {
            let q = p + radial(k, 3) * 0.4 * r;
            s.post(EARTH, q, &[(0.07, h), (0.06, h + 0.07), (0., h + 0.1)], 5);
        }
    }
}
