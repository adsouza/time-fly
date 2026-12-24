//! Freshwater turtles that sun themselves on the rocks at the water's edge: which rocks have some,
//! and how they lie there. Pure rules; whoever draws rocks tells where they are, and the shell
//! sets the turtles on them.

use bevy_math::Vec2;

/// A rock at least this wide (m, its half-width) has room for turtles...
pub const BASKING_HALF_M: f32 = 0.7;
/// ...and this share of those has some, one to so many.
const BASKED_SHARE: f32 = 0.55;
const BASKERS_MOST: u32 = 3;
/// A turtle's length (m): sliders and painted turtles, young and full-grown.
const LONG_M: [f32; 2] = [0.15, 0.28];

/// A turtle on a rock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Basker {
    /// Its place from the middle of the rock's top (m).
    pub at: Vec2,
    /// The way it faces (radians about +y from +x): over the water, more or less.
    pub yaw: f32,
    pub long_m: f32,
    pub seed: u32,
}

fn unit(seed: u32, k: u32) -> f32 {
    let mut h = seed ^ k.wrapping_mul(0x9e37_79b9);
    for m in [0x2c1b_3c6d_u32, 0x297a_2d39] {
        h ^= h >> 15;
        h = h.wrapping_mul(m);
    }
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}

/// The turtles on a rock `half_m` in half-width, its open water lying along `toward` (a unit
/// vector). They lie side by side.
pub fn baskers(half_m: f32, toward: Vec2, seed: u32) -> Vec<Basker> {
    if half_m < BASKING_HALF_M || unit(seed, 5) >= BASKED_SHARE {
        return Vec::new();
    }
    let count = (1 + (unit(seed, 6) * BASKERS_MOST as f32) as u32).min(BASKERS_MOST);
    (0..count)
        .map(|k| {
            let own = seed ^ (k + 1).wrapping_mul(0xc2b2_ae3d);
            let across = (k as f32 - 0.5 * (count - 1) as f32) * 0.5 * half_m;
            Basker {
                at: toward.perp() * across + toward * 0.1 * half_m,
                yaw: (-toward.y).atan2(toward.x) + 1.1 * (unit(own, 1) - 0.5),
                long_m: LONG_M[0] + (LONG_M[1] - LONG_M[0]) * unit(own, 2),
                seed: own,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turtles_lie_on_some_broad_rocks_clear_of_one_another() {
        let mut had = 0;
        for seed in 0..1_000u32 {
            let seed = seed.wrapping_mul(0x85eb_ca6b);
            assert!(baskers(0.5, Vec2::X, seed).is_empty());
            let all = baskers(0.75, Vec2::Y, seed);
            had += usize::from(!all.is_empty());
            for (k, a) in all.iter().enumerate() {
                assert!(a.at.length() + 0.4 * a.long_m < 0.75, "{a:?}");
                // It looks out over the water.
                let ahead = Vec2::new(a.yaw.cos(), -a.yaw.sin());
                assert!(ahead.y > 0.8, "{a:?}");
                for b in &all[k + 1..] {
                    assert!(
                        a.at.distance(b.at) > 0.36 * (a.long_m + b.long_m),
                        "{a:?} {b:?}"
                    );
                }
            }
        }
        assert!((450..650).contains(&had), "{had}");
    }
}
