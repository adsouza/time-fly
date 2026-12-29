//! A saloon's name in painted wooden letters over its door (Tony, 2026-12-28: "Did you give the
//! saloons whimsical names?").

use bevy_math::prelude::*;
use timefly_core::settlement::frontier_town::SALOON_NAMES;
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

/// A part of a letter, in the letter's own box (0 to 1 each way): from one height to another, its
/// sides at its foot and at its head.
type Stroke = ([f32; 2], [f32; 2], [f32; 2]);

/// How wide a letter is, beside most.
fn width(letter: char) -> f32 {
    match letter {
        'I' => 0.26,
        '\'' => 0.2,
        '-' | ' ' => 0.5,
        'M' | 'W' => 1.3,
        _ => 1.0,
    }
}

/// The parts letters share: heavy across and light up and down, as the wood type of the day was.
const T: f32 = 0.23;
const U: f32 = 0.77;
const WHOLE: [f32; 2] = [0.0, 1.0];
const LEFT: [f32; 2] = [0.0, 0.2];
const RIGHT: [f32; 2] = [0.8, 1.0];
const MIDDLE: [f32; 2] = [0.4, 0.6];
const FOOT: [f32; 2] = [0.0, T];
const WAIST: [f32; 2] = [0.39, 0.61];
const HEAD: [f32; 2] = [U, 1.0];
/// A round letter's foot and head, their corners cut.
const CUP: Stroke = (FOOT, [0.2, 0.8], WHOLE);
const CAP: Stroke = (HEAD, WHOLE, [0.2, 0.8]);

fn bar(y: [f32; 2]) -> Stroke {
    (y, WHOLE, WHOLE)
}

fn post(x: [f32; 2], y: [f32; 2]) -> Stroke {
    (y, x, x)
}

/// The parts of `letter`: `None` for one that no name has.
fn strokes(letter: char) -> Option<Vec<Stroke>> {
    if letter < 'N' {
        to_m(letter)
    } else {
        from_n(letter)
    }
}

/// The marks and the letters as far as M.
fn to_m(letter: char) -> Option<Vec<Stroke>> {
    Some(match letter {
        ' ' => vec![],
        '\'' => vec![([0.68, 1.0], [0.25, 0.75], WHOLE)],
        '-' => vec![bar([0.4, 0.6])],
        'A' => vec![
            (WHOLE, [0.0, 0.26], [0.36, 0.56]),
            (WHOLE, [0.74, 1.0], [0.44, 0.64]),
            ([0.22, 0.4], [0.2, 0.8], [0.2, 0.8]),
        ],
        'B' => vec![
            post(LEFT, WHOLE),
            (FOOT, [0.0, 0.85], WHOLE),
            (WAIST, [0.0, 0.92], [0.0, 0.92]),
            (HEAD, WHOLE, [0.0, 0.85]),
            post(RIGHT, [T, 0.44]),
            post(RIGHT, [0.56, U]),
        ],
        'C' => vec![
            CUP,
            CAP,
            post(LEFT, [T, U]),
            post(RIGHT, [T, 0.33]),
            post(RIGHT, [0.67, U]),
        ],
        'D' => vec![
            post(LEFT, WHOLE),
            (FOOT, [0.0, 0.75], WHOLE),
            (HEAD, WHOLE, [0.0, 0.75]),
            post(RIGHT, [T, U]),
        ],
        'E' => vec![
            post(LEFT, WHOLE),
            bar(FOOT),
            (WAIST, [0.0, 0.75], [0.0, 0.75]),
            bar(HEAD),
        ],
        'F' => vec![
            post(LEFT, WHOLE),
            (WAIST, [0.0, 0.75], [0.0, 0.75]),
            bar(HEAD),
        ],
        'G' => vec![
            CUP,
            CAP,
            post(LEFT, [T, U]),
            post(RIGHT, [T, 0.55]),
            ([0.4, 0.55], [0.55, 1.0], [0.55, 1.0]),
        ],
        'H' => vec![post(LEFT, WHOLE), post(RIGHT, WHOLE), bar(WAIST)],
        'I' => vec![bar(WHOLE)],
        'J' => vec![CUP, post(RIGHT, [T, 1.0]), post(LEFT, [T, 0.4])],
        'K' => vec![
            post(LEFT, WHOLE),
            ([0.42, 1.0], [0.18, 0.44], [0.74, 1.0]),
            ([0.0, 0.58], [0.74, 1.0], [0.24, 0.5]),
        ],
        'L' => vec![post(LEFT, WHOLE), bar(FOOT)],
        'M' => vec![
            post([0.0, 0.17], WHOLE),
            post([0.83, 1.0], WHOLE),
            ([0.3, 1.0], [0.41, 0.59], [0.0, 0.2]),
            ([0.3, 1.0], [0.41, 0.59], [0.8, 1.0]),
        ],
        _ => return None,
    })
}

/// The letters from N on.
fn from_n(letter: char) -> Option<Vec<Stroke>> {
    Some(match letter {
        'N' => vec![
            post(LEFT, WHOLE),
            post(RIGHT, WHOLE),
            (WHOLE, [0.7, 0.98], [0.02, 0.3]),
        ],
        'O' => vec![CUP, CAP, post(LEFT, [T, U]), post(RIGHT, [T, U])],
        'P' => vec![
            post(LEFT, WHOLE),
            bar(WAIST),
            (HEAD, WHOLE, [0.0, 0.85]),
            post(RIGHT, [0.61, U]),
        ],
        'Q' => vec![
            CUP,
            CAP,
            post(LEFT, [T, U]),
            post(RIGHT, [T, U]),
            ([0.0, 0.4], [0.78, 1.0], [0.45, 0.67]),
        ],
        'R' => vec![
            post(LEFT, WHOLE),
            bar(WAIST),
            (HEAD, WHOLE, [0.0, 0.85]),
            post(RIGHT, [0.61, U]),
            ([0.0, 0.39], [0.74, 1.0], [0.44, 0.7]),
        ],
        'S' => vec![
            CUP,
            bar(WAIST),
            CAP,
            post(RIGHT, [T, 0.39]),
            post(LEFT, [0.61, U]),
        ],
        'T' => vec![bar(HEAD), post(MIDDLE, [0.0, U])],
        'U' => vec![CUP, post(LEFT, [T, 1.0]), post(RIGHT, [T, 1.0])],
        'V' => vec![
            (WHOLE, [0.36, 0.56], [0.0, 0.26]),
            (WHOLE, [0.44, 0.64], [0.74, 1.0]),
        ],
        'W' => vec![
            (WHOLE, [0.18, 0.34], [0.0, 0.18]),
            (WHOLE, [0.22, 0.38], [0.41, 0.55]),
            (WHOLE, [0.62, 0.78], [0.45, 0.59]),
            (WHOLE, [0.66, 0.82], [0.82, 1.0]),
        ],
        'X' => vec![
            (WHOLE, [0.0, 0.26], [0.74, 1.0]),
            (WHOLE, [0.74, 1.0], [0.0, 0.26]),
        ],
        'Y' => vec![
            post(MIDDLE, [0.0, 0.45]),
            ([0.4, 1.0], [0.36, 0.56], [0.0, 0.26]),
            ([0.4, 1.0], [0.44, 0.64], [0.74, 1.0]),
        ],
        'Z' => vec![bar(FOOT), bar(HEAD), ([T, U], [0.0, 0.3], [0.7, 1.0])],
        _ => return None,
    })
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
    /// A letter's width and the gap after it, beside its height.
    const WIDE: f32 = 0.8;
    const GAP: f32 = 0.2;
    let high = head - foot;
    let long = word.chars().map(|c| width(c) * WIDE + GAP).sum::<f32>() - GAP;
    let across = high.min(2.0 * (SALOON_SIGN.0 - 0.3) / long);
    let c = tint(0xe9d9a6);
    let z = z_of(SALOON_SIGN.2) - 0.01;
    let mut x0 = -across * long / 2.0;
    for letter in word.chars() {
        let wide = width(letter) * WIDE * across;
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
