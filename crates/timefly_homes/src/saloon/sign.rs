//! A saloon's name in painted wooden letters over its door (Tony, 2026-12-28: "Did you give the
//! saloons whimsical names?").

use bevy_math::prelude::*;
use timefly_core::settlement::frontier_town::SALOON_NAMES;
use timefly_geom::lettering::{GAP, strokes, width};
use timefly_settlement::meshes::frontier::SALOON_SIGN;

use super::{S, block, flat, tint, v, z_of};
use crate::patch::Patch;

/// What they are called. The first row are names real saloons had, in Tombstone, Dodge City,
/// Deadwood, Virginia City and elsewhere; the rest are made up.
#[rustfmt::skip]
const NAMES: [&str; SALOON_NAMES as usize] = [
    "ORIENTAL", "CRYSTAL PALACE", "LONG BRANCH", "BUCKET OF BLOOD", "BELLA UNION", "ALHAMBRA",
    "OCCIDENTAL", "BONANZA", "BIRD CAGE", "ARCADE", "BUCKHORN", "LONE TREE",
    "THIRSTY MULE", "LAST DROP", "TWO-HEADED CALF", "LAUGHING COYOTE", "BASHFUL BUFFALO",
    "TIPSY GOPHER", "CROOKED ACE", "POLITE RATTLER", "LUCKY CACTUS", "SOBER JUDGE",
    "HONEST GAMBLER", "LIMPING ROOSTER", "DANCING SKUNK", "THREE-LEGGED DOG", "SLEEPY SHERIFF",
    "WOBBLY STOOL", "FOOL'S GOLD", "SNORING BEAR", "HICCUPING HOG", "WRONG TURN",
    "PICKLED PARSON", "DIZZY DRAGONFLY", "MULE'S OPINION", "NERVOUS OYSTER", "SQUEAKY BOOT",
    "WHISKERED TROUT", "BORROWED HAT", "ONE MORE JUG", "FLYING PIANO", "PROUD POSSUM",
    "QUIET VULTURE", "EXTRA DRY GULCH",
];

/// The name of the saloon of `seed`: the same on every visit, and no other in its town has it
/// ([`timefly_core::settlement::frontier_town::saloon_look`]).
fn name(seed: u32) -> &'static str {
    NAMES[(seed % SALOON_NAMES) as usize]
}

/// The name of the saloon of `seed` over the word `SALOON`, on the board over its door.
pub(super) fn sign(seed: u32) -> Vec<Patch> {
    let [foot, head] = SALOON_SIGN.1;
    let mut out = Vec::new();
    line(name(seed), [foot + 0.44, head - 0.13], &mut out);
    line("SALOON", [foot + 0.13, foot + 0.35], &mut out);
    out
}

/// A line of letters between two heights (m), set closer where the board is too short for it.
fn line(word: &str, [foot, head]: [f32; 2], out: &mut Vec<Patch>) {
    let high = head - foot;
    let long = timefly_geom::lettering::length(word);
    let across = high.min(2.0 * (SALOON_SIGN.0 - 0.3) / long);
    let c = tint(0xe9d9a6);
    let z = z_of(SALOON_SIGN.2) - 0.01;
    let mut x0 = -across * long / 2.0;
    for letter in word.chars() {
        let wide = width(letter) * across;
        // Strokes cross: each stands a little prouder than the last.
        for (n, (y, low, top)) in strokes(letter).into_iter().flatten().enumerate() {
            let first = out.len();
            block(S::Plain, c, Vec3::ZERO, Vec3::ONE, out);
            for p in &mut out[first..] {
                let at = p.at.map(|q| {
                    let side = usize::from(q.x > 0.5);
                    let x = low[side] + (top[side] - low[side]) * q.y;
                    let deep = 0.04 + 0.003 * n as f32;
                    v(
                        x0 + x * wide,
                        foot + high * (y[0] + (y[1] - y[0]) * q.y),
                        z + deep * q.z,
                    )
                });
                *p = flat(S::Plain, c, at, Vec2::ZERO);
            }
        }
        x0 += wide + GAP * across;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_can_be_written_and_stays_on_its_board() {
        let (half, [foot, head], _) = SALOON_SIGN;
        let mut seen = std::collections::HashSet::new();
        for seed in 0..2_000 {
            if !seen.insert(name(seed)) {
                continue;
            }
            let at: Vec<Vec3> = sign(seed).iter().flat_map(|p| p.at).collect();
            let widest = at.iter().map(|p| p.x.abs()).fold(0.0, f32::max);
            assert!(
                widest < half - 0.1 && widest > half * 0.3,
                "{} {widest}",
                name(seed)
            );
            assert!(at.iter().all(|p| p.y > foot + 0.1 && p.y < head - 0.1));
        }
        assert_eq!(seen.len(), NAMES.len(), "every name is somewhere");
        for name in NAMES {
            assert!(name.chars().all(|c| strokes(c).is_some()), "{name}");
        }
    }
}
