//! Sri Lanka and the Pyu city of Sri Ksetra in Burma: the dagobas of Anuradhapura, Polonnaruwa's
//! quadrangle and rock Buddhas, the painted caves of Dambulla, the Temple of the Tooth, the fort
//! of Galle, Adam's Peak and the rain forest of Sinharaja.
use super::anatolia::arch;
use super::greek::TIMBER;
use super::greek::order::spread;
use super::holy_land::acre::palm;
use super::maya::Plan;
use super::persia::LEAF;
use super::*;

mod dagobas;
mod dambulla;
mod gal_vihara;
mod galle;
mod heights;
mod kandy;
mod polonnaruwa;
mod pyu;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "anuradhapura-ruwanwelisaya" => dagobas::ruwanweli(s),
        "anuradhapura-jetavanaramaya" => dagobas::jetavana(s),
        "polonnaruwa-quadrangle" => polonnaruwa::quadrangle(s),
        "polonnaruwa-gal-vihara" => gal_vihara::rock(s),
        "dambulla-cave-temple" => dambulla::caves(s),
        "kandy-temple-of-the-tooth" => kandy::temple(s),
        "galle-fort-land-front" => galle::front(s),
        "galle-lighthouse" => galle::light(s),
        "sri-ksetra-bawbawgyi" => pyu::bawbawgyi(s),
        "adams-peak" => heights::peak(s),
        "sinharaja-giant-tree" => heights::forest_giant(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const LIME: Colour = [240, 236, 224];
const BRICK: Colour = [158, 92, 66];
const GNEISS: Colour = [142, 134, 124];
const SHADE: Colour = [44, 36, 32];
const GOLD: Colour = [216, 172, 66];
const TURF: Colour = [106, 132, 70];
const SAND: Colour = [206, 184, 146];
const TILE: Colour = [160, 82, 58];
const WATER: Colour = [66, 112, 108];

impl Site<'_> {
    /// A Buddha standing with his arms crossed or lowered, looking along `way`.
    pub(in crate::world) fn standing(&mut self, c: Colour, p: Vec2, way: Vec2, lo: f32, h: f32) {
        self.placed(p, way.to_angle(), |s| {
            s.taper(
                c,
                [0., 0., 0.15 * h, 0.26 * h],
                lo,
                lo + 0.52 * h,
                [0.13 * h, 0.2 * h],
            );
            s.taper(
                c,
                [0., 0., 0.14 * h, 0.22 * h],
                lo + 0.52 * h,
                lo + 0.83 * h,
                [0.12 * h, 0.3 * h],
            );
            let n = s.steps(10, 6, 4);
            let head = [
                (0.035 * h, lo + 0.83 * h),
                (0.06 * h, lo + 0.88 * h),
                (0.055 * h, lo + 0.95 * h),
                (0., lo + h),
            ];
            s.post(c, Vec2::ZERO, &head, n);
            if s.full() {
                for side in [-1., 1.] {
                    let shoulder = Vec3::new(0., lo + 0.8 * h, side * 0.15 * h);
                    let elbow = Vec3::new(0.05 * h, lo + 0.63 * h, side * 0.17 * h);
                    let hand = Vec3::new(0.09 * h, lo + 0.69 * h, side * 0.02 * h);
                    s.rod(c, shoulder, elbow, 0.028 * h);
                    s.rod(c, elbow, hand, 0.024 * h);
                }
            }
        });
    }

    /// A Buddha lying on his right side, `long` from crown to sole, his middle at `p`. His head
    /// lies toward `head`, and he looks to the left of that way.
    fn sleeper(&mut self, c: Colour, p: Vec2, head: Vec2, lo: f32, long: f32) {
        self.placed(p, head.to_angle(), |s| {
            let k = long;
            let bed = [0., 0., 1.02 * k, 0.24 * k];
            s.block(c, bed, lo, lo + 0.03 * k);
            let y = lo + 0.03 * k;
            // Legs, hips, chest and shoulder, under one smooth robe.
            let line = [
                (-0.5, 0.05, 0.08),
                (-0.3, 0.06, 0.1),
                (-0.08, 0.075, 0.155),
                (0.06, 0.066, 0.13),
                (0.25, 0.085, 0.175),
                (0.34, 0.07, 0.14),
                (0.37, 0.03, 0.09),
            ];
            let n = s.steps(12, 8, 4);
            s.shell(c, line.len() - 1, n, |u, v| {
                let (x, w, h) = line[(u * (line.len() - 1) as f32).round() as usize];
                let (up, out) = (PI * v).sin_cos();
                let up = up.max(0.).powf(0.7);
                Vec3::new(x * k, y + h * k * up, w * k * out)
            });
            for (x, l, w, h) in [(-0.29, 0.42, 0.1, 0.09), (0.14, 0.44, 0.13, 0.13)] {
                let size = Vec3::new(l, h, w) * k;
                s.m.collide(Vec3::new(x * k, y + 0.5 * h * k, 0.), size);
            }
            s.block(c, [-0.495 * k, 0., 0.03 * k, 0.12 * k], y, y + 0.12 * k);
            // The head on its pillow.
            s.block(c, [0.43 * k, 0., 0.13 * k, 0.17 * k], y, y + 0.045 * k);
            let n = s.steps(12, 8, 5);
            let q = Vec2::new(0.42 * k, 0.);
            let line = [
                (0.04 * k, y + 0.045 * k),
                (0.066 * k, y + 0.09 * k),
                (0.05 * k, y + 0.14 * k),
                (0., y + 0.16 * k),
            ];
            s.post(c, q, &line, n);
            if s.full() {
                let arm = [
                    Vec3::new(0.27 * k, y + 0.16 * k, -0.02 * k),
                    Vec3::new(-0.1 * k, y + 0.155 * k, -0.02 * k),
                ];
                s.rod(c, arm[0], arm[1], 0.022 * k);
            }
        });
    }

    /// A tiled roof with a hip at each end over `[x, z, l, w]`.
    fn hip_roof(&mut self, c: Colour, [x, z, l, w]: [f32; 4], eaves: f32, rise: f32) {
        let cap = [(l - 0.92 * w).max(0.12 * l), (w - 0.92 * l).max(0.05 * w)];
        self.taper(c, [x, z, l, w], eaves, eaves + rise, cap);
    }
}
