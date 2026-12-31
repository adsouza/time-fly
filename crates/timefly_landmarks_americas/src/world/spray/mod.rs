//! Places where the ground falls away and something goes over: water, ice, or a person holding on to a rope.
//! The game has the falls already, so each of these is the thing you'd find beside one.
use super::andean::sash;
use super::antillas::{TURF, hut, palm};
use super::virreinal::{LIME, OAK, PANE, folk, pane, tone};
use super::*;

mod baobab;
mod catwalk;
mod cavern;
mod chapel;
mod flamingo;
mod glacier;
mod icefjord;
mod pink_hotel;
mod pitons;
mod sisters;

/// The top of any flat thing that lies on a pad, clear of the pad.
const LOW: f32 = 0.64;
const LEAF: Colour = [78, 118, 64];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "victoria-falls-big-tree" => baobab::tree(s),
        "iguazu-walkway" => catwalk::walk(s),
        "hotel-das-cataratas" => pink_hotel::hotel(s),
        "jimmie-angels-plane" => flamingo::tepui(s),
        "yosemite-valley-chapel" => chapel::chapel(s),
        "three-sisters" => sisters::three(s),
        "perito-moreno-ice-bridge" => glacier::front(s),
        "sermermiut" => icefjord::shore(s),
        "petit-piton" => pitons::peak(s, true),
        "gros-piton" => pitons::peak(s, false),
        "janelao-cave" => cavern::gallery(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A number from 0 to 1 that looks picked by nobody.
pub(super) fn odd(i: usize) -> f32 {
    let mut h = (i as u32 + 7).wrapping_mul(0x9E37_79B9);
    for by in [0x85EB_CA6B, 0xC2B2_AE35_u32] {
        h = (h ^ (h >> 15)).wrapping_mul(by);
    }
    ((h ^ (h >> 16)) >> 8) as f32 / (1 << 24) as f32
}

/// A shoreline with a wobble, `half` across each way.
pub(super) fn shore(half: [f32; 2], seed: usize) -> Vec<Vec2> {
    (0..22)
        .map(|i| {
            let v = Vec2::from_angle(TAU * (i as f32 + 0.37) / 22.);
            v * Vec2::from(half) * (0.88 + 0.12 * odd(i + seed))
        })
        .collect()
}
