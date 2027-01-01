//! Edges. It's where the country stops, and you can see what it's made of, like when you cut a cake. It's
//! columns, and a hole, and chalk, and more chalk, and a dog, and a mountain that's full of lizards.
use super::azulejo::aloft;
use super::france::fronts::tone;
use super::france::{DARK, OAK, TURF};
use super::lowlands::tree;
use super::portico::{TILE, WHITE, along, odd};
use super::sund::folk;
use super::*;

mod chalk;
mod stone;

const CHALK: Colour = [236, 236, 228];
const FLINT: Colour = [76, 78, 86];
const BASALT: Colour = [82, 80, 82];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "giants-causeway" => stone::causeway(s),
        "durdle-door" => chalk::durdle(s),
        "hojerup-old-church" => chalk::hojerup(s),
        "mons-klint" => chalk::mon(s),
        "calanche-dogs-head" => stone::dog(s),
        "meride-monte-san-giorgio" => stone::meride(s),
        "knudeklint-fur" => chalk::knude(s),
        "skagefla-farm" => stone::skagefla(s),
        "skuleberget" => stone::skule(s),
        "forsinard-flows" => stone::flows(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A wall of rock on `[x, z, l, w]` from `lo` to about `hi`, in `n` lumps. It looks out along +z, and it isn't tidy.
fn scarp(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], [lo, hi]: [f32; 2], n: usize) {
    let d = l / n as f32;
    for i in 0..n {
        let at = x - 0.5 * l + d * (i as f32 + 0.5);
        let back = 0.2 * w * odd(i + 11);
        let top = hi - 0.06 * (hi - lo) * odd(i + 2);
        s.block(
            tone(c, (16. * odd(i + 7)) as i32 - 8),
            [at, z - 0.5 * back, d + 0.02, w - back],
            lo,
            top,
        );
        s.block(
            TURF,
            [at, z - 0.5 * back - 0.4, d + 0.02, w - back - 0.6],
            top,
            top + 0.35,
        );
    }
}

/// A sheep. It's a cloud with a face.
pub(super) fn sheep(s: &mut Site, p: Vec2, y: f32) {
    s.boulder([232, 228, 216], p, y + 0.6, 0.42);
    s.boulder([232, 228, 216], p + Vec2::new(0.35, 0.), y + 0.62, 0.36);
    s.boulder([52, 48, 48], p + Vec2::new(0.75, 0.), y + 0.72, 0.16);
    for e in [-0.16, 0.16] {
        s.rod(
            [52, 48, 48],
            point(p + Vec2::new(-0.1, e), y),
            point(p + Vec2::new(-0.1, e), y + 0.4),
            0.04,
        );
        s.rod(
            [52, 48, 48],
            point(p + Vec2::new(0.45, e), y),
            point(p + Vec2::new(0.45, e), y + 0.4),
            0.04,
        );
    }
}
