//! Rajput, Mughal and Maratha India, and the wild places beside it: Fatehpur Sikri, Jaipur's
//! observatory and Palace of Winds, the sea fort of Sindhudurg, two mountain railways, and the
//! parks of Keoladeo, Kaziranga and Manas.
use super::anatolia::arch;
use super::greek::TIMBER;
use super::greek::order::spread;
use super::holy_land::acre::palm;
use super::maya::Plan;
use super::*;

mod hawa;
mod narrow_gauge;
mod observatory;
mod sikri;
mod sikri_mosque;
mod sindhudurg;
mod wild;

pub(super) use narrow_gauge::TRACKS;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "fatehpur-sikri-mosque" => sikri_mosque::court(s),
        "fatehpur-sikri-palace" => sikri::palace(s),
        "jaipur-hawa-mahal" => hawa::mahal(s),
        "jaipur-jantar-mantar" => observatory::yard(s),
        "sindhudurg-fort" => sindhudurg::fort(s),
        "batasia-loop" => narrow_gauge::batasia(s),
        "kanoh-bridge" => narrow_gauge::kanoh(s),
        "keoladeo-heronry" => wild::keoladeo(s),
        "kaziranga-high-ground" => wild::kaziranga(s),
        "manas-mathanguri" => wild::manas(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const SANDSTONE: Colour = [172, 92, 70];
const BUFF: Colour = [208, 174, 126];
const MARBLE: Colour = [238, 234, 224];
const SHADE: Colour = [48, 34, 32];
const LAWN: Colour = [116, 142, 74];
const POOL: Colour = [70, 116, 108];
const IRON: Colour = [62, 64, 68];
/// The back of a walk, always in the shade.
const DIM: Colour = [122, 66, 54];
const EARTH: Colour = [150, 118, 82];

impl Site<'_> {
    /// A little domed roof on four posts, `w` across and `h` up to its eaves.
    fn kiosk(&mut self, [stone, roof]: [Colour; 2], p: Vec2, lo: f32, w: f32, h: f32) {
        if self.near() {
            for (x, z) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
                let at = [p.x + 0.42 * w * x, p.y + 0.42 * w * z, 0.12 * w, 0.12 * w];
                self.block(stone, at, lo, lo + h);
            }
        } else {
            self.block(SHADE, [p.x, p.y, 0.7 * w, 0.7 * w], lo, lo + h);
        }
        let eave = [p.x, p.y, 1.5 * w, 1.5 * w];
        self.taper(stone, eave, lo + h, lo + h + 0.12 * w, [1.1 * w; 2]);
        self.cupola(roof, p, lo + h + 0.12 * w, 0.5 * w, 0.52 * w);
    }

    /// A walk of pointed arches from `a` to `b`, `n` of them, open to the right of the way: a
    /// front of arches, a wall `deep` behind it and a flat roof.
    fn cloister(&mut self, c: Colour, [a, b]: [Vec2; 2], n: usize, [lo, hi]: [f32; 2], deep: f32) {
        let long = a.distance(b);
        let mid = 0.5 * (a + b);
        self.placed(mid, (b - a).to_angle(), |s| {
            let gap = long / n as f32;
            let top = lo + 0.86 * (hi - lo);
            for i in 0..n {
                let x = gap * (i as f32 + 0.5) - 0.5 * long;
                let size = [0.78 * gap, lo + 0.68 * (hi - lo), top];
                s.bay(
                    c,
                    Vec2::new(x, 0.5 * deep - 0.35),
                    lo,
                    size,
                    [0.22 * gap, 0.7],
                    true,
                );
            }
            s.block(DIM, [0., 0.5 - 0.5 * deep, long, 1.], lo, top);
            s.block(c, [0., 0.4 - 0.5 * deep, long, 1.], lo, hi);
            s.block(c, [0., 0., long, deep], top, hi);
            // The sloping eave that keeps the sun off.
            s.taper(
                c,
                [0., 0.5 * deep + 0.3, long, 1.8],
                top - 0.1,
                top + 0.3,
                [long, 0.8],
            );
        });
    }

    /// A pointed arch of shadow lying on a wall that looks along `out`, its foot at `at`.
    fn niche(&mut self, c: Colour, at: Vec3, out: Vec2, [w, h]: [f32; 2]) {
        let line = arch(w, h, true, self.steps(4, 2, 1));
        self.relief(c, at, out, &line, 0.12);
    }
}
