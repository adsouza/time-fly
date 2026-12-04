//! Where a vessel is and how it moves (M5 plan D8, "Motion" and "Look"), as pure functions of
//! its route, its slot and the clock.
//!
//! - **Along its route.** Slot `k` of route `id` is `(phase(id, k) + elapsed_s × speed) mod 2L`
//!   along a ping-pong cycle of a route `L` long: down the river for the first half, back up for
//!   the second ([`travel`]). `elapsed_s` is the shell's virtual clock, so leaving and coming back
//!   finds the vessel where the clock says, and a long frame just moves it on. Nothing is saved.
//! - **Bobbing, roll and sail sway** ([`sway`]): sums of two sines each, their periods fixed and
//!   their phases from the slot's seed, so no two boats rock in step.

use std::f64::consts::TAU;

/// The most a hull heaves (m), rolls and pitches (radians), and its sail sways (radians).
pub const HEAVE_M: f64 = 0.06;
pub const ROLL_RAD: f64 = 0.035;
pub const PITCH_RAD: f64 = 0.015;
pub const SAIL_SWAY_RAD: f64 = 0.07;

/// A stable seed for slot `slot` of route `route_id` (FNV-1a over the id's bytes, then the
/// slot's).
pub fn slot_seed(route_id: &str, slot: u32) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in route_id.bytes().chain(slot.to_le_bytes()) {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    // A final mix, so neighbouring slots spread over the whole range.
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^ (h >> 33)
}

/// `seed`'s bits `shift..shift + 16` as a fraction in `[0, 1)`.
fn unit(seed: u64, shift: u32) -> f64 {
    f64::from(((seed >> shift) & 0xffff) as u32) / 65_536.0
}

/// Where slot `slot` of `route_id` starts its ping-pong cycle on a route `length_m` long (m, in
/// `[0, 2 × length)`).
pub fn phase_m(route_id: &str, slot: u32, length_m: f64) -> f64 {
    let seed = slot_seed(route_id, slot);
    (seed >> 11) as f64 / (1u64 << 53) as f64 * 2.0 * length_m
}

/// Where a vessel is along its route.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Travel {
    /// The distance from the route's upstream end (m), in `[0, length]`.
    pub along_m: f64,
    /// Whether it is heading down the route (away from the upstream end).
    pub downstream: bool,
}

/// Where a vessel starting its cycle at `phase_m` is after `elapsed_s` at `speed_mps` on a route
/// `length_m` long (module docs).
pub fn travel(length_m: f64, phase_m: f64, elapsed_s: f64, speed_mps: f64) -> Travel {
    if length_m <= 0.0 {
        return Travel {
            along_m: 0.0,
            downstream: true,
        };
    }
    let u = (phase_m + elapsed_s * speed_mps).rem_euclid(2.0 * length_m);
    if u <= length_m {
        Travel {
            along_m: u,
            downstream: true,
        }
    } else {
        Travel {
            along_m: (2.0 * length_m - u).max(0.0),
            downstream: false,
        }
    }
}

/// A hull's motion on the water at a moment: its heave (m, up), roll and pitch (radians), and
/// its sail's sway about the mast (radians).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Sway {
    pub heave_m: f64,
    pub roll: f64,
    pub pitch: f64,
    pub sail: f64,
}

/// Two sines of periods `p0` and `p1` (s) with phases from `seed` at `shift`, weighted 0.6 and
/// 0.4: within `[-1, 1]`.
fn wave(t: f64, seed: u64, shift: u32, p0: f64, p1: f64) -> f64 {
    0.6 * (TAU * (t / p0 + unit(seed, shift))).sin()
        + 0.4 * (TAU * (t / p1 + unit(seed, shift + 16))).sin()
}

/// The hull's motion at `elapsed_s` for a slot of seed `seed` (module docs).
pub fn sway(elapsed_s: f64, seed: u64) -> Sway {
    Sway {
        heave_m: HEAVE_M * wave(elapsed_s, seed, 0, 3.1, 4.7),
        roll: ROLL_RAD * wave(elapsed_s, seed, 8, 5.3, 3.3),
        pitch: PITCH_RAD * wave(elapsed_s, seed, 24, 3.7, 2.9),
        sail: SAIL_SWAY_RAD * wave(elapsed_s, seed, 40, 6.1, 8.3),
    }
}
