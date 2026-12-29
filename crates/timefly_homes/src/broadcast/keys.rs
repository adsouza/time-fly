//! A computer's keys, in Dvorak's layout, over a pad for a finger: the picture of the lower half
//! of a laptop.

use std::sync::OnceLock;

use super::canvas::Rgb;
use super::screen::{Screen, wide};
use crate::patch::{Tint, tint};

const SIDE: u32 = 256;
/// The part of the picture's height that is used, and that the keys alone take up: from, to.
pub const DECK: f32 = 2.0 / 3.0;
pub const KEYS: [f32; 2] = [0.012, 0.36];

const CASE: u32 = 0xc3c7cb;
const WELL: u32 = 0x9fa4a9;
const KEY: u32 = 0x2b2d31;
const INK: u32 = 0xf2f4f6;
/// How wide (texels) a letter's key is, how high a row is, and where the first ones start.
const UNIT: f32 = 16.4;
const ROW: f32 = 16.0;
const FROM: [f32; 2] = [5.0, 5.0];

/// The rows from the back: what is on each key, and how many letters' keys wide it is.
const ROWS: [&[(&str, f32)]; 5] = [
    &[
        ("`", 1.0),
        ("1", 1.0),
        ("2", 1.0),
        ("3", 1.0),
        ("4", 1.0),
        ("5", 1.0),
        ("6", 1.0),
        ("7", 1.0),
        ("8", 1.0),
        ("9", 1.0),
        ("0", 1.0),
        ("[", 1.0),
        ("]", 1.0),
        ("", 2.0),
    ],
    &[
        ("", 1.5),
        ("'", 1.0),
        (",", 1.0),
        (".", 1.0),
        ("P", 1.0),
        ("Y", 1.0),
        ("F", 1.0),
        ("G", 1.0),
        ("C", 1.0),
        ("R", 1.0),
        ("L", 1.0),
        ("/", 1.0),
        ("=", 1.0),
        ("\\", 1.5),
    ],
    &[
        ("", 1.75),
        ("A", 1.0),
        ("O", 1.0),
        ("E", 1.0),
        ("U", 1.0),
        ("I", 1.0),
        ("D", 1.0),
        ("H", 1.0),
        ("T", 1.0),
        ("N", 1.0),
        ("S", 1.0),
        ("-", 1.0),
        ("", 2.25),
    ],
    &[
        ("", 2.25),
        (";", 1.0),
        ("Q", 1.0),
        ("J", 1.0),
        ("K", 1.0),
        ("X", 1.0),
        ("B", 1.0),
        ("M", 1.0),
        ("W", 1.0),
        ("V", 1.0),
        ("Z", 1.0),
        ("", 2.75),
    ],
    &[
        ("", 1.0),
        ("", 1.0),
        ("", 1.0),
        ("", 1.25),
        ("", 5.5),
        ("", 1.25),
        ("", 1.0),
        ("", 1.0),
        ("", 1.0),
        ("", 1.0),
    ],
];

fn drawn() -> Screen {
    let mut s = Screen::new([SIDE; 2], CASE);
    let long = 15.0 * UNIT;
    let high = ROW * ROWS.len() as f32;
    let [x0, y0] = FROM;
    s.block([x0 - 1.0, y0 - 1.0], [long + 1.0, high + 1.0], WELL);
    for (r, row) in ROWS.iter().enumerate() {
        let (mut x, y) = (x0, y0 + ROW * r as f32);
        for (name, units) in *row {
            let across = units * UNIT;
            s.block([x, y], [across - 1.4, ROW - 1.4], KEY);
            let middle = x + (across - 1.4 - wide(name)) / 2.0;
            s.write(name, [middle.round(), y + 1.0], INK);
            x += across;
        }
    }
    // The pad, with the light on its near edge.
    let pad = [78.0, y0 + high + 9.0];
    s.block(pad, [100.0, 66.0], 0x8d9297);
    s.block([pad[0] + 1.0, pad[1] + 1.0], [98.0, 64.0], 0xb4b9bd);
    s
}

/// The picture at `u` and `v` across and down it.
pub(crate) fn paint(u: f32, v: f32) -> Tint {
    static DRAWN: OnceLock<Vec<Rgb>> = OnceLock::new();
    let texels = DRAWN.get_or_init(|| drawn().texels);
    let at = |t: f32| ((t * SIDE as f32) as u32).min(SIDE - 1);
    let [r, g, b] = texels[(at(v) * SIDE + at(u)) as usize].map(|c| (c * 255.0).round() as u32);
    tint(r << 16 | g << 8 | b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keys_are_dvoraks() {
        let letters = |r: usize| ROWS[r].iter().map(|k| k.0).collect::<String>();
        assert_eq!(letters(1), "',.PYFGCRL/=\\");
        assert_eq!(letters(2), "AOEUIDHTNS-");
        assert_eq!(letters(3), ";QJKXBMWVZ");
        for row in ROWS {
            assert_eq!(row.iter().map(|k| k.1).sum::<f32>(), 15.0);
        }
        // They fill the part of the picture that is theirs.
        let foot = (FROM[1] + ROW * ROWS.len() as f32) / SIDE as f32;
        assert!(foot < KEYS[1] && KEYS[1] < DECK);
    }
}
