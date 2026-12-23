//! What the bed under the nymph is made of, and the stones that lie on it. Pure rules; the shell
//! paints the ground with them (`bed.wesl` mirrors [`BedGround::mix`]) and draws the stones.
//!
//! The region knows only the bed's height, every few hundred metres. What it is made of follows
//! from its water: a brisk river washes it down to gravel, a slow one drops silt, a lake is sandy
//! by the shore and muddy further down, and the sea is sand until it is deep. Steep ground is
//! bare rock whatever the water.

use bevy_math::{DVec2, IVec2};

use super::dive::Water;
use crate::region::noise::gradient_noise2;

/// The shares of mud, sand, gravel and rock at a point of the bed; they add to 1.
pub type BedMix = [f32; 4];

/// The bed's make-up round the nymph: one mix in the shallows, another in the deep, and the
/// depths (m) between which it changes.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BedGround {
    /// Mud, sand and gravel at the water's edge...
    pub shallow: [f32; 3],
    /// ...and in deep water.
    pub deep: [f32; 3],
    pub from_m: f32,
    pub to_m: f32,
}

/// Ground this steep (rise over run) starts to show bare rock...
pub const ROCK_SLOPE_FROM: f32 = 0.35;
/// ...and this steep is nothing else.
pub const ROCK_SLOPE_TO: f32 = 0.8;
/// How far a patch of ground shifts the balance: patches run from -1 (finer) to 1 (coarser).
pub const PATCH_SHIFT: f32 = 0.9;

/// The patches' noise, on lattices of 2^5 and 2^3 finest cells of the terrain (9.2 m and 2.3 m).
const PATCH_SEED: u32 = 0x5eabed;

/// How coarse the bed is `at` a point in finest cells from the region's corner, -1 (finer) to 1
/// (coarser): the shader's own patches (`bed_patch` in `bed.wesl`), so the stones lie on gravel.
pub fn patch(at: DVec2) -> f32 {
    let noise = |cells: f64, seed| {
        let q = at / cells;
        let cell = q.floor();
        gradient_noise2(
            cell.as_ivec2().to_array(),
            (q - cell).as_vec2().to_array(),
            seed,
        )
    };
    (1.3 * noise(32.0, PATCH_SEED) + 0.5 * noise(8.0, PATCH_SEED + 1)).clamp(-1.0, 1.0)
}

/// The bed of `water`. `brisk`: the river runs fast here. `cold`: ice has dropped stones here.
pub fn bed_ground(water: Water, brisk: bool, cold: bool) -> BedGround {
    let mut ground = match water {
        Water::River { .. } if brisk => BedGround {
            shallow: [0.0, 0.25, 0.75],
            deep: [0.0, 0.4, 0.6],
            from_m: 1.0,
            to_m: 5.0,
        },
        Water::River { half_width_m } => {
            // A broad slow river carries silt; a small one is sand and some gravel.
            let big = ((half_width_m - 15.0) / 100.0).clamp(0.0, 1.0) as f32;
            BedGround {
                shallow: [0.2 + 0.2 * big, 0.45 + 0.1 * big, 0.35 - 0.3 * big],
                deep: [0.4 + 0.25 * big, 0.45 - 0.12 * big, 0.15 - 0.13 * big],
                from_m: 1.0,
                to_m: 6.0,
            }
        }
        // Black silt, and the rubble of the houses along it.
        Water::Canal => BedGround {
            shallow: [0.72, 0.16, 0.12],
            deep: [0.80, 0.12, 0.08],
            from_m: 1.0,
            to_m: 3.0,
        },
        Water::Lake => BedGround {
            shallow: [0.1, 0.6, 0.3],
            deep: [0.88, 0.1, 0.02],
            from_m: 2.0,
            to_m: 9.0,
        },
        Water::Sea => BedGround {
            shallow: [0.0, 0.88, 0.12],
            deep: [0.55, 0.42, 0.03],
            from_m: 15.0,
            to_m: 45.0,
        },
    };
    if cold {
        for mix in [&mut ground.shallow, &mut ground.deep] {
            let taken = 0.3 * (1.0 - mix[2]);
            let rest = 1.0 - mix[2];
            mix[0] *= (rest - taken) / rest;
            mix[1] *= (rest - taken) / rest;
            mix[2] += taken;
        }
    }
    ground
}

fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl BedGround {
    /// The mix `depth_m` below the surface on ground of `slope` (rise over run), in a patch
    /// `patch` (-1 to 1) finer or coarser than the rest.
    pub fn mix(&self, depth_m: f32, slope: f32, patch: f32) -> BedMix {
        let t = smoothstep(self.from_m, self.to_m, depth_m);
        let mut w = [0, 1, 2].map(|k| self.shallow[k] + (self.deep[k] - self.shallow[k]) * t);
        w[0] *= (-PATCH_SHIFT * 2.0 * patch).exp();
        w[2] *= (PATCH_SHIFT * 2.0 * patch).exp();
        let rock = smoothstep(ROCK_SLOPE_FROM, ROCK_SLOPE_TO, slope);
        let sum = (w[0] + w[1] + w[2]).max(1e-6);
        let loose = (1.0 - rock) / sum;
        [w[0] * loose, w[1] * loose, w[2] * loose, rock]
    }

    /// This ground a share `t` of the way to `other`: the nymph swims from one into the next.
    pub fn toward(&self, other: &BedGround, t: f32) -> BedGround {
        let mix = |a: f32, b: f32| a * (1.0 - t) + b * t;
        BedGround {
            shallow: [0, 1, 2].map(|k| mix(self.shallow[k], other.shallow[k])),
            deep: [0, 1, 2].map(|k| mix(self.deep[k], other.deep[k])),
            from_m: mix(self.from_m, other.from_m),
            to_m: mix(self.to_m, other.to_m),
        }
    }
}

/// The two sizes of stones, each with its own tiles round the nymph.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum StoneSize {
    /// Pebbles and shells, seen only close by.
    Pebble,
    /// Cobbles and small boulders.
    Cobble,
}

impl StoneSize {
    pub const ALL: [StoneSize; 2] = [StoneSize::Pebble, StoneSize::Cobble];

    /// The side of a tile (m).
    pub fn tile_m(self) -> f64 {
        match self {
            StoneSize::Pebble => 2.0,
            StoneSize::Cobble => 6.0,
        }
    }

    /// How far from the nymph its tiles are laid (m).
    pub fn reach_m(self) -> f64 {
        match self {
            StoneSize::Pebble => 6.0,
            StoneSize::Cobble => 20.0,
        }
    }

    /// The smallest and the largest radius (m).
    fn radii_m(self) -> [f32; 2] {
        match self {
            StoneSize::Pebble => [0.012, 0.05],
            StoneSize::Cobble => [0.07, 0.45],
        }
    }

    /// How many are tried on a tile of nothing but gravel.
    fn tries(self) -> u32 {
        match self {
            StoneSize::Pebble => 150,
            StoneSize::Cobble => 40,
        }
    }

    /// The share of the tries that lands on each part of a [`BedMix`].
    fn liking(self) -> BedMix {
        match self {
            StoneSize::Pebble => [0.02, 0.12, 1.0, 0.25],
            StoneSize::Cobble => [0.01, 0.03, 0.8, 0.7],
        }
    }
}

/// No stone stands higher than this (m) over the bed: the nymph's belly clears it.
pub const STONE_MAX_HEIGHT_M: f32 = 0.24;

/// A stone on the bed.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BedStone {
    /// Where it lies (region-local m).
    pub at: DVec2,
    pub radius_m: f32,
    /// How high it stands over the bed (m).
    pub height_m: f32,
    /// How much longer than wide it is (1 to 1.6), and its turn (radians).
    pub stretch: f32,
    pub yaw: f32,
    /// From dark (0) to pale (1).
    pub tone: f32,
    /// A pale shell or its bits, on sea sand.
    pub shell: bool,
}

/// A well-mixed hash of a stone's place in the world.
fn hash(tile: IVec2, size: StoneSize, i: u32, k: u32) -> f32 {
    let mut h = 0x9e37_79b9_u32;
    for part in [tile.x as u32, tile.y as u32, size as u32, i, k] {
        h = (h ^ part).wrapping_mul(0x2c1b_3c6d);
        h ^= h >> 15;
        h = h.wrapping_mul(0x297a_2d39);
        h ^= h >> 13;
    }
    h as f32 / u32::MAX as f32
}

/// The stones of `size` on `tile` (its place in whole tiles from the region's centre): always the
/// same ones, wherever the nymph comes from. `mix` tells what the bed is made of at a point,
/// `None` where there is no water to lie in. `salty`: shells lie among the pebbles.
pub fn stones(
    tile: IVec2,
    size: StoneSize,
    salty: bool,
    mix: impl Fn(DVec2) -> Option<BedMix>,
) -> Vec<BedStone> {
    let side = size.tile_m();
    let [least, most] = size.radii_m();
    let liking = size.liking();
    let mut out = Vec::new();
    for i in 0..size.tries() {
        let r = |k| hash(tile, size, i, k);
        let at = (tile.as_dvec2() + DVec2::new(f64::from(r(0)), f64::from(r(1)))) * side;
        let Some(mix) = mix(at) else {
            continue;
        };
        let share: f32 = (0..4).map(|k| mix[k] * liking[k]).sum();
        if r(2) >= share {
            continue;
        }
        // Many small ones, few large.
        let radius_m = least * (most / least).powf(r(3) * r(3));
        let shell = salty && size == StoneSize::Pebble && r(4) < 0.35 * mix[1];
        out.push(BedStone {
            at,
            radius_m,
            height_m: (radius_m * (0.45 + 0.4 * r(5))).min(STONE_MAX_HEIGHT_M),
            stretch: 1.0 + 0.6 * r(6),
            yaw: r(7) * std::f32::consts::TAU,
            tone: r(8),
            shell,
        });
    }
    out
}

/// The tiles of `size` round `eye` (region-local m) that a stone can be seen on.
pub fn tiles_round(eye: DVec2, size: StoneSize, sight_m: f64) -> Vec<IVec2> {
    let side = size.tile_m();
    let reach = size.reach_m().min(sight_m * 1.3);
    let lo = ((eye - reach) / side).floor().as_ivec2();
    let hi = ((eye + reach) / side).floor().as_ivec2();
    let mut out = Vec::new();
    for y in lo.y..=hi.y {
        for x in lo.x..=hi.x {
            let tile = IVec2::new(x, y);
            let near = eye.clamp(tile.as_dvec2() * side, (tile + 1).as_dvec2() * side);
            if near.distance(eye) <= reach {
                out.push(tile);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const WATERS: [Water; 5] = [
        Water::Sea,
        Water::Lake,
        Water::River { half_width_m: 4.0 },
        Water::River { half_width_m: 50.0 },
        Water::River {
            half_width_m: 600.0,
        },
    ];

    #[test]
    fn every_mix_is_whole_whatever_the_water_depth_slope_and_patch() {
        for water in WATERS {
            for (brisk, cold) in [(false, false), (true, false), (false, true), (true, true)] {
                let ground = bed_ground(water, brisk, cold);
                for depth in [0.0, 1.0, 4.0, 12.0, 30.0, 60.0] {
                    for slope in [0.0, 0.2, 0.5, 3.0] {
                        for patch in [-1.0, 0.0, 1.0] {
                            let mix = ground.mix(depth, slope, patch);
                            let sum: f32 = mix.iter().sum();
                            assert!((sum - 1.0).abs() < 1e-5, "{water:?} {mix:?}");
                            assert!(mix.iter().all(|w| (0.0..=1.0).contains(w)), "{mix:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_bed_follows_its_water() {
        let mix = |water, brisk, depth: f32| bed_ground(water, brisk, false).mix(depth, 0.0, 0.0);
        let [mud, sand, gravel, rock] = [0, 1, 2, 3];
        let river = |half_width_m| Water::River { half_width_m };
        // A brisk river is gravel, a broad slow one mostly silt.
        assert!(mix(river(8.0), true, 1.5)[gravel] > 0.5);
        assert!(mix(river(300.0), false, 8.0)[mud] > 0.5);
        // A lake is sandy by the shore and muddy below; the sea keeps its sand longer.
        assert!(mix(Water::Lake, false, 1.0)[sand] > 0.5);
        assert!(mix(Water::Lake, false, 12.0)[mud] > 0.8);
        assert!(mix(Water::Sea, false, 12.0)[sand] > 0.8);
        assert!(mix(Water::Sea, false, 50.0)[mud] > 0.5);
        // A steep bed is rock in any of them, and the cold leaves more stones.
        for water in WATERS {
            assert_eq!(
                bed_ground(water, false, false).mix(3.0, 1.0, 0.0)[rock],
                1.0
            );
            let stony = |cold| bed_ground(water, false, cold).mix(3.0, 0.0, 0.0)[gravel];
            assert!(stony(true) > stony(false) + 0.1, "{water:?}");
        }
        // Coarser patches hold more gravel and less mud.
        let lake = bed_ground(Water::Lake, false, false);
        assert!(lake.mix(5.0, 0.0, 1.0)[gravel] > lake.mix(5.0, 0.0, -1.0)[gravel]);
        assert!(lake.mix(5.0, 0.0, 1.0)[mud] < lake.mix(5.0, 0.0, -1.0)[mud]);
    }

    #[test]
    fn patches_vary_and_do_not_jump() {
        let at = |x: f64| patch(DVec2::new(3_670_016.0 + x, 3_700_123.5));
        let along: Vec<f32> = (0..4000).map(|k| at(f64::from(k) * 0.25)).collect();
        for w in along.windows(2) {
            assert!((w[1] - w[0]).abs() < 0.12, "{w:?}");
        }
        let (least, most) = along
            .iter()
            .fold((1.0f32, -1.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
        assert!(least < -0.3 && most > 0.3, "{least} {most}");
    }

    #[test]
    fn one_ground_eases_into_the_next() {
        let (a, b) = (
            bed_ground(Water::Sea, false, false),
            bed_ground(Water::Lake, false, false),
        );
        assert_eq!(a.toward(&b, 0.0), a);
        assert_eq!(a.toward(&b, 1.0), b);
        let mid = a.toward(&b, 0.5);
        assert!(mid.deep[0] > a.deep[0] && mid.deep[0] < b.deep[0]);
    }

    #[test]
    fn stones_stay_on_their_tile_and_out_of_the_nymphs_way() {
        for size in StoneSize::ALL {
            let mut count = 0;
            for tile in [IVec2::ZERO, IVec2::new(-7, 3), IVec2::new(1200, -900)] {
                let gravel = |_| Some([0.0, 0.0, 1.0, 0.0]);
                let all = stones(tile, size, false, gravel);
                assert_eq!(all, stones(tile, size, false, gravel));
                for s in &all {
                    assert_eq!((s.at / size.tile_m()).floor().as_ivec2(), tile);
                    assert!(s.height_m <= STONE_MAX_HEIGHT_M && s.height_m > 0.0);
                    assert!(!s.shell);
                }
                count += all.len();
            }
            assert!(count > 60, "{size:?}: {count}");
        }
        // Few on mud, none out of the water; shells only on salty sand.
        let on = |mix: BedMix| stones(IVec2::ONE, StoneSize::Pebble, true, move |_| Some(mix));
        assert!(on([1.0, 0.0, 0.0, 0.0]).len() < 10);
        assert!(stones(IVec2::ONE, StoneSize::Pebble, true, |_| None).is_empty());
        assert!((0..30).any(|k| {
            stones(IVec2::new(k, 0), StoneSize::Pebble, true, |_| {
                Some([0.0, 1.0, 0.0, 0.0])
            })
            .iter()
            .any(|s| s.shell)
        }));
    }

    #[test]
    fn neighbouring_tiles_do_not_repeat() {
        let gravel = |_| Some([0.0, 0.0, 1.0, 0.0]);
        let place = |x, y| {
            let tile = IVec2::new(x, y);
            let s = stones(tile, StoneSize::Cobble, false, gravel)[0];
            s.at - tile.as_dvec2() * StoneSize::Cobble.tile_m()
        };
        let mut seen: Vec<DVec2> = Vec::new();
        for (x, y) in (-4..4).flat_map(|x| (-4..4).map(move |y| (x, y))) {
            let p = place(x, y);
            assert!(seen.iter().all(|q| q.distance(p) > 1e-4), "{x} {y}");
            seen.push(p);
        }
    }

    #[test]
    fn tiles_cover_what_can_be_seen() {
        let eye = DVec2::new(103.4, -57.2);
        for size in StoneSize::ALL {
            let tiles = tiles_round(eye, size, 30.0);
            for k in 0..64 {
                let p = eye
                    + DVec2::from_angle(f64::from(k) / 64.0 * std::f64::consts::TAU)
                        * (size.reach_m() - 0.01);
                assert!(tiles.contains(&(p / size.tile_m()).floor().as_ivec2()));
            }
            assert!(tiles.len() < 60, "{size:?}: {}", tiles.len());
            // Murky water shows fewer.
            assert!(tiles_round(eye, StoneSize::Cobble, 5.0).len() < 12);
        }
    }
}
