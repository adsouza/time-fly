//! The ball of a 2v2 beach volleyball loop: eight possessions alternating across the net, each
//! either a three-touch bump → set → spike or a two-touch bump → set return. Every arc is a
//! ballistic throw under gravity guaranteed to clear the net tape cleanly.

use bevy_math::{Vec2, Vec3};
use timefly_people::motion::throw;
use timefly_people::roll;

use super::{NET_TOP_M, facing, sand_y};

/// How many possessions make a full loop (even, so the loop returns to team 0).
pub const EXCHANGES: usize = 8;
/// Gravitational acceleration (m/s²), matching `timefly_people::motion::throw`.
const GRAVITY: f32 = 9.81;
/// Minimum vertical clearance above the net's top tape (m) for every cross-net shot.
const NET_CLEARANCE_M: f32 = 0.35;

/// The kind of volleyball contact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchKind {
    Bump,
    Set,
    Spike,
}

/// One touch in the court's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    /// When (s) and where (court frame) the ball is contacted.
    pub at: f32,
    pub spot: Vec3,
    /// When the next touch happens.
    pub ends_at: f32,
    /// Which player (`0..4`) makes the touch.
    pub player: usize,
    pub kind: TouchKind,
}

struct Planned {
    player: usize,
    kind: TouchKind,
    spot: Vec3,
    cross_net: bool,
    flight: f32,
}

/// Builds the closed loop of touches and its total period (s) for `seed` and `slope`.
pub(super) fn shots(seed: u64, slope: Vec2) -> (Vec<Shot>, f32) {
    let between = |k: usize, salt: u64, [a, b]: [f32; 2]| {
        a + (b - a) * roll(seed.wrapping_add(1301 * k as u64), salt)
    };
    let mut planned = Vec::with_capacity(EXCHANGES * 3);
    let mut prev_receiver = [0usize; 2];

    for ex in 0..EXCHANGES {
        let end = ex % 2;
        let base = end * 2;
        // Alternate receivers fairly on each side so all 4 players stay busy.
        let receiver = if ex < 2 {
            (roll(seed.wrapping_add(ex as u64 * 97), 5) < 0.5) as usize
        } else {
            1 - prev_receiver[end]
        };
        prev_receiver[end] = receiver;
        let setter = 1 - receiver;
        let z_sign = if receiver == 0 { -1.0 } else { 1.0 };
        let set_z_sign = -z_sign;

        let to_court = |own_x: f32, own_z: f32, above_sand: f32| {
            let p = facing(end) * Vec3::new(own_x, 0.0, own_z);
            let y = sand_y(slope, p.x, p.z) + above_sand;
            Vec3::new(p.x, y, p.z)
        };

        let three_touch = between(ex, 10, [0.0, 1.0]) < 0.75;
        let bump_x = -between(ex, 11, [4.0, 6.2]);
        let bump_z = z_sign * between(ex, 12, [0.7, 3.0]);
        let bump_h = between(ex, 13, [0.88, 1.12]);
        let bump_spot = to_court(bump_x, bump_z, bump_h);

        if three_touch {
            let mut set_x = -between(ex, 14, [1.85, 2.55]);
            let mut set_z = set_z_sign * between(ex, 15, [0.25, 1.15]);
            // Keep setter comfortably separated from the bump contact.
            if Vec2::new(set_x - bump_x, set_z - bump_z).length() < 1.85 {
                set_z = set_z_sign * 1.45;
                set_x = -2.25;
            }
            let set_h = between(ex, 16, [1.66, 1.82]);
            let set_spot = to_court(set_x, set_z, set_h);

            let mut spike_x = -between(ex, 17, [1.2, 1.8]);
            let mut spike_z = z_sign * between(ex, 18, [1.05, 2.8]);
            if Vec2::new(spike_x - set_x, spike_z - set_z).length() < 1.75 {
                spike_z = z_sign * 2.45;
                spike_x = -1.45;
            }
            let spike_h = between(ex, 19, [2.15, 2.36]);
            let spike_spot = to_court(spike_x, spike_z, spike_h);

            planned.push(Planned {
                player: base + receiver,
                kind: TouchKind::Bump,
                spot: bump_spot,
                cross_net: false,
                flight: between(ex, 20, [1.05, 1.28]),
            });
            planned.push(Planned {
                player: base + setter,
                kind: TouchKind::Set,
                spot: set_spot,
                cross_net: false,
                flight: between(ex, 21, [1.02, 1.24]),
            });
            planned.push(Planned {
                player: base + receiver,
                kind: TouchKind::Spike,
                spot: spike_spot,
                cross_net: true,
                flight: between(ex, 22, [1.28, 1.56]),
            });
        } else {
            let mut set_x = -between(ex, 24, [1.9, 3.1]);
            let mut set_z = set_z_sign * between(ex, 25, [0.55, 2.4]);
            if Vec2::new(set_x - bump_x, set_z - bump_z).length() < 1.85 {
                set_z = set_z_sign * 2.1;
                set_x = -2.4;
            }
            let set_h = between(ex, 26, [1.68, 1.84]);
            let set_spot = to_court(set_x, set_z, set_h);

            planned.push(Planned {
                player: base + receiver,
                kind: TouchKind::Bump,
                spot: bump_spot,
                cross_net: false,
                flight: between(ex, 27, [1.05, 1.28]),
            });
            planned.push(Planned {
                player: base + setter,
                kind: TouchKind::Set,
                spot: set_spot,
                cross_net: true,
                flight: between(ex, 28, [1.30, 1.58]),
            });
        }
    }

    let n = planned.len();
    let mut at = 0.0;
    let mut shots = Vec::with_capacity(n);
    for i in 0..n {
        let cur = &planned[i];
        let next = &planned[(i + 1) % n];
        let mut flight = cur.flight;
        if cur.cross_net {
            flight = ensure_net_clearance(cur.spot, next.spot, flight);
        }
        let ends_at = at + flight;
        shots.push(Shot {
            at,
            spot: cur.spot,
            ends_at,
            player: cur.player,
            kind: cur.kind,
        });
        at = ends_at;
    }
    (shots, at)
}

/// Ensures a cross-net ballistic throw clears `NET_TOP_M + NET_CLEARANCE_M` at `x = 0`.
fn ensure_net_clearance(from: Vec3, to: Vec3, flight: f32) -> f32 {
    let dx = to.x - from.x;
    if dx.abs() < 1e-4 {
        return flight;
    }
    let u = (-from.x / dx).clamp(0.05, 0.95);
    let linear_y = from.y + (to.y - from.y) * u;
    let needed_arc = (NET_TOP_M + NET_CLEARANCE_M - linear_y).max(0.0);
    let denom = 0.5 * GRAVITY * u * (1.0 - u);
    let min_flight = (needed_arc / denom).sqrt();
    flight.max(min_flight)
}

/// Where the ball is at `t` within `[0, period)`.
pub(super) fn ball(shots: &[Shot], period: f32, t: f32) -> Vec3 {
    let k = shots.partition_point(|s| s.at <= t).max(1) - 1;
    let s = &shots[k];
    let next = &shots[(k + 1) % shots.len()];
    let long = s.ends_at - s.at;
    let dt = (t.min(period) - s.at).clamp(0.0, long);
    throw(s.spot, next.spot, long, dt)
}
