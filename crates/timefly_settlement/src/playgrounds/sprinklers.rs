//! The sprinklers in New York's playgrounds
//! ([`timefly_core::settlement::city::spray_showers`]): each takes the cell of the play area
//! nearest where the city's map has it, on a round of dark wet concrete with a drain in its
//! middle, and its water flies as loops of drops, as a fountain's does ([`super::spray`]).

use std::f32::consts::{PI, TAU};

use super::{Cells, Colour, GRAVITY, Look, PlacedPlayground, SINK_M};
use crate::prelude::*;
use timefly_core::settlement::city::spray_showers::Spray;

/// The round of wet concrete, and its drain.
const WET: Colour = [92, 98, 102];
const DRAIN: Colour = [52, 54, 56];
/// The round's radius (m) in an open cell; less in a narrow play area.
const ROUND_M: f32 = 3.4;
/// How far (m) the round stands over the play area.
const ROUND_TOP_M: f32 = 0.05;
/// A post's height, its ring's radius and the hoop's height and half width (m).
const POST_M: f32 = 2.5;
const RING_M: f32 = 0.45;
const HOOP_M: [f32; 2] = [2.4, 1.25];
/// The jets round the ground sprinkler, and the drops in one spray.
const JETS: usize = 6;
const DROPS: usize = 220;

/// The cell of `p`'s play area that its sprinkler takes, if it has one.
pub(super) fn cell(p: &PlacedPlayground) -> Option<usize> {
    let towards = Vec2::from(p.sprinkler?.towards);
    let cells = Cells::of(p);
    (0..cells.count()).min_by(|&a, &b| {
        let off = |q: usize| cells.middle(q).distance_squared(towards);
        off(a).total_cmp(&off(b))
    })
}

/// Where `p`'s sprinkler stands (park-local), and its round's radius (m).
fn round(p: &PlacedPlayground) -> Option<(Vec3, f32)> {
    let cells = Cells::of(p);
    let at = cells.middle(cell(p)?);
    let y = p.ground_at([f64::from(at.x), f64::from(at.y)]) - p.ground[4];
    let [a, b] = cells.half;
    let room = (a - at.x.abs()).min(b - at.y.abs());
    Some((Vec3::new(at.x, y, at.y), ROUND_M.min(room - 0.2)))
}

/// Stands `p`'s sprinkler: its round, its drain and what it sprays from.
pub(super) fn fittings(parts: &mut super::Parts, look: &Look, p: &PlacedPlayground) {
    let (Some((at, r)), Some(sprinkler)) = (round(p), p.sprinkler) else {
        return;
    };
    let flat = Vec2::new(at.x, at.z);
    let top = at.y + ROUND_TOP_M;
    parts.disc(WET, flat, r, at.y - SINK_M, top, 24);
    parts.disc(DRAIN, flat, 0.3, top, top + 0.01, 10);
    let foot = at.with_y(at.y - SINK_M);
    match sprinkler.spray {
        Spray::Post => {
            // Beside the drain, its ring of nozzles over it.
            let head = at + Vec3::Y * POST_M;
            parts.bar(look.frame, foot, head, 0.07);
            for k in 0..12 {
                let on = |k: usize| {
                    let (s, c) = (TAU * k as f32 / 12.0).sin_cos();
                    head + Vec3::new(c, 0.0, s) * RING_M
                };
                parts.bar(look.roof, on(k), on(k + 1), 0.045);
                if k % 3 == 0 {
                    parts.bar(look.frame, head, on(k), 0.03);
                }
            }
        }
        Spray::Hoop => {
            let [h, w] = HOOP_M;
            for k in 0..14 {
                let on = |k: usize| at + hoop(k as f32 / 14.0, [h, w]);
                parts.bar(look.frame, on(k), on(k + 1), 0.06);
            }
            for x in [-w, w] {
                parts.bar(look.frame, foot + Vec3::X * x, at + Vec3::X * x, 0.06);
            }
        }
        Spray::Jets => {
            for k in 0..JETS {
                let nozzle = at + jet(k, r);
                parts.disc(
                    look.slide,
                    Vec2::new(nozzle.x, nozzle.z),
                    0.14,
                    top,
                    top + 0.04,
                    8,
                );
            }
        }
    }
}

/// The point a share `t` of the way over a hoop from one foot to the other.
fn hoop(t: f32, [h, w]: [f32; 2]) -> Vec3 {
    let (s, c) = (PI * t).sin_cos();
    Vec3::new(-c * w, s * h, 0.0)
}

/// Where jet `k` comes out of a round of radius `r`.
fn jet(k: usize, r: f32) -> Vec3 {
    let (s, c) = (TAU * k as f32 / JETS as f32).sin_cos();
    Vec3::new(c, 0.0, s) * (0.62 * r)
}

/// A drop in the air: where, how large (m), and its colour (linear RGBA).
type Drop = (Vec3, f32, [f32; 4]);

/// `p`'s sprinkler's drops at time `t` (s), park-local; none if it has no sprinkler. Each falls
/// back on the round.
pub fn drops(p: &PlacedPlayground, t: f32) -> Vec<Drop> {
    let (Some((at, r)), Some(sprinkler)) = (round(p), p.sprinkler) else {
        return Vec::new();
    };
    let floor = ROUND_TOP_M;
    (0..DROPS)
        .map(|i| {
            // Each drop starts at its own moment and place, the same every time round.
            let (own, place) = (
                (i as f32 * 0.618_034).fract(),
                (i as f32 * 0.754_878).fract(),
            );
            let (from, out, up) = match sprinkler.spray {
                Spray::Post => {
                    let (s, c) = (TAU * place).sin_cos();
                    let way = Vec3::new(c, 0.0, s);
                    let from = way * RING_M + Vec3::Y * POST_M;
                    (from, way * (0.35 + 0.65 * own) * (0.9 * r - RING_M), 0.8)
                }
                Spray::Hoop => {
                    let from = hoop(0.06 + 0.88 * place, HOOP_M);
                    let across = if i % 2 == 0 { 0.5 } else { -0.5 };
                    let inward = Vec3::new(-0.25 * from.x, 0.0, across * own * r);
                    (from, inward, 0.0)
                }
                Spray::Jets => {
                    let nozzle = jet(i % JETS, r);
                    (nozzle + Vec3::Y * floor, nozzle * (-0.9 + 0.3 * own), 4.6)
                }
            };
            // Up at `up` m/s, down to the round, `out` metres off by then.
            let drop = from.y - floor;
            let flight = (up + (up * up + 2.0 * GRAVITY * drop).sqrt()) / GRAVITY;
            let share = (t / flight + own * 7.0 + place).fract();
            let age = share * flight;
            let y = up * age - 0.5 * GRAVITY * age * age;
            let size = 0.028 + 0.016 * own;
            (
                at + from + out * share + Vec3::Y * y,
                size,
                [0.86, 0.94, 1.0, 0.6],
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::{model, tests::play_area};
    use super::*;
    use timefly_core::settlement::city::spray_showers::Sprinkler;

    const KINDS: [Spray; 3] = [Spray::Post, Spray::Hoop, Spray::Jets];

    /// A sprinkler takes the cell nearest where it is mapped, in place of what would stand there,
    /// and stays in the play area however small that is.
    #[test]
    fn a_sprinkler_takes_the_nearest_cell() {
        for (half, towards, middle) in [
            ([14.0, 9.0], [9.0, -3.0], Vec2::new(7.0, -4.5)),
            ([14.0, 9.0], [-30.0, 20.0], Vec2::new(-7.0, 4.5)),
            ([4.0, 3.0], [1.0, 1.0], Vec2::ZERO),
        ] {
            for spray in KINDS {
                let p = play_area(half, 5);
                let dry = model(&p).len();
                let p = p.with(Vec::new(), Some(Sprinkler { spray, towards }));
                let (at, r) = round(&p).unwrap();
                assert_eq!(at.xz(), middle);
                assert!((2.0..=ROUND_M).contains(&r), "{r}");
                let parts = model(&p);
                assert!(parts.iter().any(|(c, _)| *c == WET), "{dry}");
                for (c, b) in parts {
                    for v in b.positions().iter().filter(|_| c == WET || c == DRAIN) {
                        assert!(f64::from(v.x.abs()) <= half[0] && f64::from(v.z.abs()) <= half[1]);
                    }
                }
            }
        }
        assert_eq!(cell(&play_area([14.0, 9.0], 5)), None);
    }

    /// Its drops fall from its nozzles on to its round, all the time.
    #[test]
    fn its_drops_fall_on_its_round() {
        assert!(drops(&play_area([14.0, 9.0], 5), 1.0).is_empty());
        for spray in KINDS {
            let towards = [9.0, 3.0];
            let p = play_area([14.0, 9.0], 5).with(Vec::new(), Some(Sprinkler { spray, towards }));
            let (at, r) = round(&p).unwrap();
            let mut top = 0.0f32;
            for k in 0..30 {
                let all = drops(&p, k as f32 * 0.21);
                assert_eq!(all.len(), DROPS);
                for (d, ..) in all {
                    assert!(d.xz().distance(at.xz()) <= r + 0.01, "{spray:?}: {d}");
                    assert!(d.y >= at.y - 0.01, "{spray:?}: {d}");
                    top = top.max(d.y - at.y);
                }
            }
            assert!((1.0..3.2).contains(&top), "{spray:?}: {top}");
        }
    }
}
