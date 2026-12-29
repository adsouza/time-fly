//! Capital letters made of flat pieces, heavy as painted wooden or ship's lettering is: a saloon's
//! name over its door, a line's name down the side of its ships.

use bevy_math::prelude::*;

/// A part of a letter, in the letter's own box (0 to 1 each way): from one height to another, its
/// sides at its foot and at its head.
pub type Stroke = ([f32; 2], [f32; 2], [f32; 2]);

/// The gap after a letter, beside its height.
pub const GAP: f32 = 0.2;

/// How wide a letter is, beside its height.
pub fn width(letter: char) -> f32 {
    let beside_most = match letter {
        'I' => 0.26,
        '\'' => 0.2,
        '-' | ' ' => 0.5,
        'M' | 'W' => 1.3,
        _ => 1.0,
    };
    0.8 * beside_most
}

/// How long `word` is, beside its height.
pub fn length(word: &str) -> f32 {
    word.chars().map(|c| width(c) + GAP).sum::<f32>() - GAP
}

/// The strokes of `word` as four-cornered pieces, anticlockwise to its reader from the lower
/// left, a letter's height being 1 and the word's lower left corner the origin.
pub fn pieces(word: &str) -> Vec<[Vec2; 4]> {
    let mut out = Vec::new();
    let mut left = 0.0;
    for letter in word.chars() {
        let wide = width(letter);
        for (y, foot, head) in strokes(letter).into_iter().flatten() {
            let at = |x: f32, y: f32| Vec2::new(left + x * wide, y);
            out.push([
                at(foot[0], y[0]),
                at(foot[1], y[0]),
                at(head[1], y[1]),
                at(head[0], y[1]),
            ]);
        }
        left += wide + GAP;
    }
    out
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
pub fn strokes(letter: char) -> Option<Vec<Stroke>> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_as_long_as_it_says_and_faces_its_reader() {
        let word = "OCEAN CIRCUS";
        let all = pieces(word);
        let right = all.iter().flatten().map(|p| p.x).fold(0.0, f32::max);
        assert!((right - length(word)).abs() < 1e-5, "{right}");
        for [a, b, c, d] in all {
            for (p, q, r) in [(a, b, c), (a, c, d)] {
                assert!((q - p).perp_dot(r - p) >= 0.0, "{p} {q} {r}");
            }
            assert!(
                [a, b, c, d]
                    .iter()
                    .all(|p| p.x >= 0.0 && (0.0..=1.0).contains(&p.y))
            );
        }
    }
}
