//! Which of today's streets are paved in stone: setts, cobbles, slabs or paving bricks, as
//! OpenStreetMap says, by way of Overture Maps. The street packs' map tiles say only "paved".
//! `tools/bakers/bake_stone_streets.py` writes a key for each piece of the packs' streets that runs
//! along one. © OpenStreetMap contributors (ODbL 1.0).

use std::sync::LazyLock;

/// The key of the piece of street `id` that starts at `first` (longitude and latitude in
/// ten-millionths of a degree): the map tiles gather many short streets under one id.
pub(super) fn key(id: u64, [lon, lat]: [i32; 2]) -> u32 {
    let start = u64::from(lon as u32) << 32 | u64::from(lat as u32);
    let mixed = [start, 0x9E37_79B9_7F4A_7C15].iter().fold(id, |h, word| {
        let h = (h ^ word).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^ h >> 31
    });
    (mixed.wrapping_mul(0x94D0_49BB_1331_11EB) >> 32) as u32
}

/// The keys in `raw`: a u32 count, then each one's difference from the last as a varint.
fn read(raw: &[u8]) -> Option<Box<[u32]>> {
    let (count, rows) = raw.split_first_chunk::<4>()?;
    let mut keys = Vec::with_capacity(u32::from_le_bytes(*count) as usize);
    let (mut last, mut step, mut shift) = (0u32, 0u32, 0);
    for &byte in rows {
        step |= u32::from(byte & 127) << shift;
        shift += 7;
        if byte < 128 {
            last += step;
            keys.push(last);
            (step, shift) = (0, 0);
        }
    }
    (keys.len() == u32::from_le_bytes(*count) as usize).then(|| keys.into())
}

static KEYS: LazyLock<Box<[u32]>> = LazyLock::new(|| {
    read(crate::packed::packed_bytes!(
        "roads/modern/stone-streets.bin"
    ))
    .expect("the stone streets")
});

/// Whether today's street `id`, in the piece that starts at `first` (longitude and latitude in
/// ten-millionths of a degree), is paved in stone. One in some ten thousand that isn't shares its
/// key with one that is.
pub fn paved_in_stone(id: u64, first: [i32; 2]) -> bool {
    KEYS.binary_search(&key(id, first)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_the_bakers() {
        // `bake_stone_streets.key(1234567892, -740059700, 407143500)`.
        assert_eq!(key(1_234_567_892, [-740_059_700, 407_143_500]), 525110534);
    }

    #[test]
    fn the_keys_read_back() {
        assert_eq!(read(&[2, 0, 0, 0, 0x85, 0x01, 3]).unwrap()[..], [133, 136]);
        assert!(read(&[2, 0, 0, 0, 3]).is_none() && read(&[0, 0]).is_none());
        assert!(KEYS.len() > 10_000 && KEYS.windows(2).all(|k| k[0] < k[1]));
        assert!(!paved_in_stone(0, [0, 0]));
    }
}
