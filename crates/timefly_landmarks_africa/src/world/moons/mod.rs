//! The top of the Mountains of the Moon, and how much of it's left.
use super::*;

mod margherita;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "margherita-peak" => margherita::peak(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

pub(super) fn tone(c: Colour, by: i32) -> Colour {
    c.map(|v| (v as i32 + by).clamp(0, 255) as u8)
}

/// A number from 0 to 1 that looks picked by nobody.
pub(super) fn odd(i: usize) -> f32 {
    let mut h = (i as u32 + 7).wrapping_mul(0x9E37_79B9);
    for by in [0x85EB_CA6B, 0xC2B2_AE35_u32] {
        h = (h ^ (h >> 15)).wrapping_mul(by);
    }
    ((h ^ (h >> 16)) >> 8) as f32 / (1 << 24) as f32
}

/// A ring with a wobble, `half` across each way.
pub(super) fn ring(half: [f32; 2], seed: usize) -> Vec<Vec2> {
    (0..22)
        .map(|i| {
            let v = Vec2::from_angle(TAU * (i as f32 + 0.37) / 22.);
            v * Vec2::from(half) * (0.86 + 0.14 * odd(i + seed))
        })
        .collect()
}

/// A few people in big coats. Only near by, since nobody can see a person from there anyway.
pub(super) fn folk(s: &mut Site, all: &[(f32, f32)], lo: f32) {
    const COATS: [Colour; 5] = [
        [196, 62, 54],
        [226, 164, 62],
        [70, 104, 146],
        [228, 220, 204],
        [104, 128, 88],
    ];
    if s.near() {
        for (i, &(x, z)) in all.iter().enumerate() {
            s.figure(
                COATS[(i + (7.3 * x + 300.) as usize + (3.1 * z + 300.) as usize) % 5],
                Vec2::new(x, z),
                lo,
                1.6 + 0.05 * (i % 3) as f32,
            );
        }
    }
}
