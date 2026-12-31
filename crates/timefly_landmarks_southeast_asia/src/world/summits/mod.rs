//! A mountain with ears, and a river that comes to the sea by jumping.
use super::moana::{LEAF, OAK, folk, odd, tone};
use super::*;

mod bowen;
mod ears;

/// The top of any flat thing that lies on a pad, clear of the pad.
const LOW: f32 = 0.64;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "donkeys-ears" => ears::peak(s),
        "bowen-falls" => bowen::falls(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A ring with a wobble, `half` across each way.
fn ring(half: [f32; 2], seed: usize) -> Vec<Vec2> {
    (0..22)
        .map(|i| {
            let v = Vec2::from_angle(TAU * (i as f32 + 0.37) / 22.);
            v * Vec2::from(half) * (0.86 + 0.14 * odd(i + seed))
        })
        .collect()
}
