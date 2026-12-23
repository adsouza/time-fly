//! From the Indus to Gandhara: the brick and stone cities of Moenjodaro and Dholavira, Taxila's
//! great stupa and the streets of Sirkap, the monastery of Takht-i-Bahi, a tomb at Makli, Lahore's
//! gate and garden, the walls of Rohtas, and the mosques and stepwell of Gujarat.
use super::anatolia::arch;
use super::greek::TIMBER;
use super::greek::order::spread;
use super::maya::Plan;
use super::persia::MUD;
use super::*;

mod bahi;
mod dholavira;
mod gujarat;
mod lahore;
mod makli;
mod moenjodaro;
mod rohtas;
mod taxila;
#[cfg(test)]
mod tests;
mod vav;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "moenjodaro-citadel" => moenjodaro::citadel(s),
        "dholavira" => dholavira::city(s),
        "dharmarajika-stupa" => taxila::stupa(s),
        "sirkap" => taxila::sirkap(s),
        "takht-i-bahi" => bahi::monastery(s),
        "makli-isa-khan-tomb" => makli::tomb(s),
        "lahore-alamgiri-gate" => lahore::gate(s),
        "shalimar-gardens-lahore" => lahore::garden(s),
        "rohtas-sohail-gate" => rohtas::walls(s),
        "champaner-jami-masjid" => gujarat::champaner(s),
        "ahmedabad-jama-masjid" => gujarat::ahmedabad(s),
        "rani-ki-vav" => vav::stepwell(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Baked brick, clean and long in the weather.
const BAKED: Colour = [178, 104, 76];
const OLD_BRICK: Colour = [170, 126, 98];
const EARTH: Colour = [172, 142, 108];
const LIME: Colour = [234, 228, 212];
const SHADE: Colour = [46, 38, 34];
/// The game's opaque water, for tanks and channels.
const POOL: Colour = [64, 128, 136];
const LAWN: Colour = [104, 138, 70];
const GOLD: Colour = [212, 172, 74];
/// Yellow sandstone of Sindh and Gujarat.
const HONEY: Colour = [208, 170, 112];

/// Cells of a grid cut by the edges of `holes`, joined along `x`, that lie in none of them.
fn round_holes([x, z, l, w]: [f32; 4], holes: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let edges = |lo: f32, hi: f32, k: usize| {
        let mut e = vec![lo, hi];
        for h in holes {
            e.extend([h[k] - 0.5 * h[k + 2], h[k] + 0.5 * h[k + 2]].map(|v| v.clamp(lo, hi)));
        }
        e.sort_by(f32::total_cmp);
        e.dedup_by(|a, b| (*a - *b).abs() < 0.01);
        e
    };
    let (xs, zs) = (
        edges(x - 0.5 * l, x + 0.5 * l, 0),
        edges(z - 0.5 * w, z + 0.5 * w, 1),
    );
    let open = |px: f32, pz: f32| {
        holes
            .iter()
            .any(|h| (px - h[0]).abs() < 0.5 * h[2] && (pz - h[1]).abs() < 0.5 * h[3])
    };
    let mut cells = Vec::new();
    for v in zs.windows(2) {
        let mid = 0.5 * (v[0] + v[1]);
        let mut from = None;
        for (i, u) in xs.windows(2).enumerate() {
            let solid = !open(0.5 * (u[0] + u[1]), mid);
            if solid && from.is_none() {
                from = Some(u[0]);
            }
            let ends = i + 2 == xs.len();
            if let Some(a) = from.filter(|_| !solid || ends) {
                let b = if solid { u[1] } else { u[0] };
                cells.push([0.5 * (a + b), mid, b - a, v[1] - v[0]]);
                from = None;
            }
        }
    }
    cells
}

impl Site<'_> {
    /// A slab over `at` with oblong holes through it.
    pub(super) fn slab_round(
        &mut self,
        c: Colour,
        at: [f32; 4],
        holes: &[[f32; 4]],
        lo: f32,
        hi: f32,
    ) {
        for cell in round_holes(at, holes) {
            self.block(c, cell, lo, hi);
        }
    }

    /// Upright teeth from `a` to `b` on a wall's top, each `size` wide, high and thick.
    pub(super) fn merlons(
        &mut self,
        c: Colour,
        [a, b]: [Vec2; 2],
        y: f32,
        gap: f32,
        size: [f32; 3],
    ) {
        let way = (b - a).normalize();
        let long = a.distance(b);
        let n = ((long / gap) as usize).max(1);
        if !self.near() {
            self.strip(c, [a, b], [y, y + 0.6 * size[1]], size[2]);
            return;
        }
        for i in 0..n {
            let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
            let half = way * 0.5 * size[0];
            self.strip(c, [p - half, p + half], [y, y + size[1]], size[2]);
        }
    }

    /// A straight wall of any bearing.
    pub(super) fn strip(&mut self, c: Colour, [a, b]: [Vec2; 2], y: [f32; 2], thick: f32) {
        let side = (b - a).normalize().perp() * 0.5 * thick;
        self.polygon(c, &[a + side, b + side, b - side, a - side], y[0], y[1]);
    }

    /// A domed kiosk on posts, `r` out to them and `h` up to its eaves.
    fn chhatri(&mut self, [stone, roof]: [Colour; 2], p: Vec2, lo: f32, r: f32, h: f32) {
        let n = self.steps(8, 4, 4);
        for i in 0..n {
            let q = p + radial(i, n) * r;
            self.block(stone, [q.x, q.y, 0.18 * r, 0.18 * r], lo, lo + h);
        }
        let k = self.steps(12, 8, 6);
        let eave = [
            (1.5 * r, lo + h),
            (1.1 * r, lo + h + 0.18 * r),
            (r, lo + h + 0.3 * r),
        ];
        self.post(stone, p, &eave, k);
        self.cupola(roof, p, lo + h + 0.3 * r, 0.96 * r, 0.9 * r);
        if self.near() {
            let top = lo + h + 1.15 * r;
            self.post(stone, p, &[(0.1 * r, top), (0.02 * r, top + 0.45 * r)], 4);
        }
    }

    /// Blocks of flat-roofed courtyard houses, one to each `gap` over `[x, z, l, w]`.
    pub(super) fn dwellings(
        &mut self,
        [x, z, l, w]: [f32; 4],
        lo: f32,
        gap: f32,
        h: f32,
        tones: [Colour; 2],
    ) {
        let (n, m) = (
            (l / gap).round().max(1.) as usize,
            (w / gap).round().max(1.) as usize,
        );
        let size = [l / n as f32, w / m as f32].map(|v| v - 2.4);
        for i in 0..n * m {
            let at = |u: f32, v: f32| {
                [
                    x + l * (((i % n) as f32 + 0.5) / n as f32 - 0.5) + u * size[0],
                    z + w * (((i / n) as f32 + 0.5) / m as f32 - 0.5) + v * size[1],
                ]
            };
            let c = tones[i % 2];
            let hi = lo + h * (0.8 + 0.5 * spread(i * 3 + n));
            if !self.near() {
                let p = at(0., 0.);
                self.block(c, [p[0], p[1], size[0], size[1]], lo, hi);
                continue;
            }
            let side = if spread(i * 7 + 3) < 0.5 { -1. } else { 1. };
            let [p, q] = [at(0., -0.3 * side), at(0.32 * side, 0.2 * side)];
            self.block(c, [p[0], p[1], size[0], 0.4 * size[1]], lo, hi);
            self.block(c, [q[0], q[1], 0.36 * size[0], 0.6 * size[1]], lo, hi - 1.1);
            let q = at(-0.18 * side, 0.48 * side);
            self.block(c, [q[0], q[1], 0.64 * size[0], 0.5], lo, lo + 2.3);
            let q = at(-0.48 * side, 0.2 * side);
            self.block(c, [q[0], q[1], 0.5, 0.6 * size[1]], lo, lo + 2.3);
            if self.full() {
                let p = at(-0.1, -0.1 * side);
                let door = [p[0], p[1] + 0.03 * side, 1.1, 0.1];
                self.block(SHADE, door, lo, lo + 1.9);
            }
        }
    }
}
