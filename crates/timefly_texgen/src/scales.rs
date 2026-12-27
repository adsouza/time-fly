//! A crocodile's or an alligator's skin, unrolled: `v` runs round one side of the body, from the
//! ridge of the back (0) to the middle of the belly (1), and `u` along it, over [`ROWS`] rows of
//! scutes. So the texture repeats along `u` only.
//!
//! The back is armoured with rows of squarish plates, each with a keel ([`scute`]); the flanks have
//! small pebbled scales with a big one here and there ([`pebble`]), and the belly smooth oblong
//! plates ([`plate`]). As a boat's wood ([`crate::wood`]), the texture holds the factor that
//! multiplies a paint.

use super::{PaintTexture, Texel, fbm, hash3, paint_texture, periodic_noise, ramp, unit, worley};

/// Rows of scutes along the texture, and how many lie side by side from the ridge of the back to
/// the flank.
pub const ROWS: u32 = 8;
const FILES: f32 = 4.0;
/// How wide a scute is round the body.
pub const SCUTE: f32 = 0.105;
/// Where round the body the back's scutes end and the belly's plates begin.
const BACK_TO: f32 = FILES * SCUTE;
const BELLY_FROM: f32 = 0.74;
/// The band of the flanks' scales, from one edge to the other, clear of the scutes and the plates.
/// The head and the legs, which have small scales all over, are laid within it.
pub const FLANK: [f32; 2] = [BACK_TO + 0.04, BELLY_FROM - 0.03];
/// Scales of the flanks to the texture's length.
const PEBBLES: u32 = 22;
/// Belly plates from the flank to the middle of the belly.
const PLATES: f32 = 4.0;
/// How long the texture is along the body for its half girth, which keeps the scutes about square.
pub const LONG_FOR_GIRTH: f32 = ROWS as f32 * SCUTE;

const RELIEF: f32 = 4.5;

/// How far `(x, y)`, in a cell from 0 to 1 both ways, lies inside its rounded edge.
fn inside(x: f32, y: f32) -> f32 {
    const ROUND: f32 = 0.24;
    let [dx, dy] = [x, y].map(|c| (c - 0.5).abs() - (0.5 - ROUND));
    ROUND - dx.max(0.0).hypot(dy.max(0.0)) - dx.max(dy).min(0.0)
}

/// Skin of `shade` and `height`; what is dark is a little greener, for the algae in the seams.
fn skin(shade: f32, height: f32) -> Texel {
    let green = 0.06 * (1.0 - shade).clamp(-0.5, 1.0);
    Texel {
        shade: [shade * (1.0 - green), shade, shade * (1.0 - 0.5 * green)],
        height,
        rough: 0.5,
    }
}

/// The back's armour: a plate of bone under each scale, pitted, with a keel that rises to the rear.
fn scute(u: f32, v: f32) -> Texel {
    // No two rows are quite in line.
    let wander = periodic_noise(u, v, 16, 9, 401) - 0.5;
    let x = u * ROWS as f32 + 0.12 * wander;
    let y = v / SCUTE + 0.1 * (periodic_noise(u, v, 16, 9, 402) - 0.5);
    let (row, file) = (x.floor(), y.floor().max(0.0));
    let id = hash3(
        (row as i32).rem_euclid(ROWS as i32) as u32,
        file as u32,
        403,
    );
    let (x, y) = (x - row, y - file);
    let edge = inside(x, y);
    let body = ramp(0.0, 0.12, edge);
    let across = (y - 0.5).abs() / 0.5;
    let keel = (1.0 - across / 0.5).max(0.0) * ramp(0.0, 0.2, edge) * (1.0 - 0.55 * x);
    let pits = ramp(0.55, 0.8, periodic_noise(u, v, 96, 96, 404)) * (1.0 - keel);
    let worn = periodic_noise(u, v, 40, 40, 405) - 0.5;
    let tone = 0.86 + 0.3 * unit(id);
    skin(
        (0.34 + 0.72 * body + 0.34 * keel - 0.2 * pits * body + 0.18 * worn) * tone,
        0.08 + 0.5 * body + 0.5 * keel - 0.1 * pits * body,
    )
}

/// The flanks: small rounded scales, no two alike, parted by folds of bare skin.
fn pebble(u: f32, v: f32) -> Texel {
    let bend = |seed| 0.012 * (periodic_noise(u, v, 12, 12, seed) - 0.5);
    let c = worley(u + bend(411), v + bend(412), PEBBLES, 413);
    let body = ramp(0.02, 0.34, c.f2 - c.f1);
    let dome = (1.0 - c.f1 / 0.75).clamp(0.0, 1.0);
    // One in seven is a big keeled one.
    let big = if c.id.is_multiple_of(7) { 1.0 } else { 0.0 };
    let tone = 0.82 + 0.34 * unit(c.id.rotate_left(9));
    skin(
        (0.42 + 0.5 * body + 0.22 * dome * (1.0 + 0.5 * big)) * tone,
        0.1 + 0.3 * body + (0.32 + 0.22 * big) * dome * dome.sqrt(),
    )
}

/// The belly: flat, smooth plates in rows across it.
fn plate(u: f32, v: f32) -> Texel {
    let x = u * ROWS as f32 * 1.5;
    let y = (v - BELLY_FROM) / (1.0 - BELLY_FROM) * PLATES;
    let (row, file) = (x.floor(), y.floor());
    let id = hash3(
        (row as i32).rem_euclid(ROWS as i32 * 3 / 2) as u32,
        file as i32 as u32,
        421,
    );
    let body = ramp(0.0, 0.1, inside(x - row, y - file));
    let tone = 0.96 + 0.12 * unit(id);
    skin((0.66 + 0.4 * body) * tone, 0.2 + 0.25 * body)
}

fn mix(a: Texel, b: Texel, t: f32) -> Texel {
    let m = |a: f32, b: f32| a + (b - a) * t;
    Texel {
        shade: [0, 1, 2].map(|k| m(a.shade[k], b.shade[k])),
        height: m(a.height, b.height),
        rough: m(a.rough, b.rough),
    }
}

fn texel(u: f32, v: f32) -> Texel {
    let side = pebble(u, v);
    let mut t = if v < 0.5 * (BACK_TO + BELLY_FROM) {
        mix(scute(u, v), side, ramp(BACK_TO - 0.008, BACK_TO + 0.008, v))
    } else {
        mix(
            side,
            plate(u, v),
            ramp(BELLY_FROM - 0.015, BELLY_FROM + 0.015, v),
        )
    };
    // Dark blotches over the back and the flanks.
    let blotch = ramp(0.5, 0.72, fbm(u, v, 3, 4, 3, 431)) * (1.0 - ramp(0.6, 0.8, v));
    t.shade = t.shade.map(|s| s * (1.0 - 0.38 * blotch));
    t
}

/// A crocodilian's skin's mip-0 layers.
pub fn scale_texture() -> PaintTexture {
    paint_texture(texel, RELIEF)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TEXTURE_PX, decode_detail};

    const N: usize = TEXTURE_PX as usize;

    /// The rows down the back meet where the texture repeats.
    #[test]
    fn the_skin_repeats_along_the_body() {
        let e = 0.5 / N as f32;
        for k in 0..N {
            let v = (k as f32 + 0.5) / N as f32;
            let (a, b) = (texel(e, v), texel(1.0 + e, v));
            for (x, y) in a.shade.iter().zip(b.shade) {
                assert!((x - y).abs() < 2e-2, "{v}: {x} {y}");
            }
            assert!((a.height - b.height).abs() < 2e-2, "{v}");
        }
    }

    #[test]
    fn the_mean_is_one_and_the_back_is_rougher_than_the_belly() {
        let texture = scale_texture();
        assert_eq!(texture, scale_texture());
        let mean = texture.shade.iter().map(|t| decode_detail(*t)[1]);
        let mean = mean.sum::<f32>() / texture.shade.len() as f32;
        assert!((mean - 1.0).abs() < 0.01, "{mean}");
        // How far its relief leans over a band of `v`, on average.
        let lean = |from: f32, to: f32| {
            let rows = (from * N as f32) as usize..(to * N as f32) as usize;
            let band = &texture.normal_rough[rows.start * N..rows.end * N];
            let up = band.iter().map(|t| f32::from(t[2]) / 127.5 - 1.0);
            1.0 - up.sum::<f32>() / band.len() as f32
        };
        let [back, flank, belly] =
            [[0.0, BACK_TO], FLANK, [BELLY_FROM + 0.02, 1.0]].map(|[a, b]| lean(a, b));
        assert!(
            back > 2.0 * belly && flank > 2.0 * belly,
            "{back} {flank} {belly}"
        );
    }

    /// Scutes stand out of the skin between them, along the back and across it.
    #[test]
    fn scutes_have_dark_seams_round_them() {
        let mean = |x: f32, y: f32| {
            (0..ROWS)
                .map(|row| texel((row as f32 + x) / ROWS as f32, (1.0 + y) * SCUTE))
                .map(|t| (t.shade[1], t.height))
                .fold([0.0; 2], |[s, h], t| [s + t.0, h + t.1])
        };
        let middle = mean(0.5, 0.5);
        for seam in [mean(0.0, 0.5), mean(0.5, 0.0)] {
            assert!(seam[0] < 0.75 * middle[0], "{seam:?} {middle:?}");
            assert!(seam[1] < 0.6 * middle[1], "{seam:?} {middle:?}");
        }
    }
}
