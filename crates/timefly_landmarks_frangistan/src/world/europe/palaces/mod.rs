//! Palaces, squares and towns of France: a kit for ranges of rooms with rows of windows under steep
//! roofs, and what is built of them.
use super::*;

mod arc;
mod bordeaux;
mod emilion;
mod fontainebleau;
mod havre;
mod locks;
mod nancy;
mod negresco;
mod provins;
pub(super) mod range;
mod vougeot;

use range::{Range, Top, Walls};

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "fontainebleau-palace" => fontainebleau::palace(s),
        "place-stanislas" => nancy::square(s),
        "provins-tour-cesar" => provins::tower(s),
        "saint-joseph-le-havre" => havre::church(s),
        "place-de-la-bourse" => bordeaux::square(s),
        "saint-emilion-monolithic-church" => emilion::church(s),
        "negresco-nice" => negresco::hotel(s),
        "clos-de-vougeot" => vougeot::house(s),
        "fonserannes-locks" => locks::flight(s),
        "arc-et-senans-saltworks" => arc::works(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const POOL: Colour = [104, 146, 158];
const BRONZE: Colour = [84, 104, 92];

impl Site<'_> {
    /// Someone of metal or stone on a block of stone: `[x, z]`, the block's half width and height, and
    /// how tall they are.
    fn on_a_block(
        &mut self,
        [stone, metal]: [Colour; 2],
        p: Vec2,
        [half, lo, high, tall]: [f32; 4],
    ) {
        let top = lo + high;
        self.block(
            stone,
            [p.x, p.y, 2.6 * half, 2.6 * half],
            lo - 0.2,
            lo + 0.18 * high,
        );
        self.block(
            stone,
            [p.x, p.y, 2. * half, 2. * half],
            lo + 0.18 * high,
            top - 0.1 * high,
        );
        self.block(
            stone,
            [p.x, p.y, 2.3 * half, 2.3 * half],
            top - 0.1 * high,
            top,
        );
        let y = |t: f32| top + t * tall;
        let n = self.steps(10, 7, 5);
        let robe = [
            (0.16 * tall, y(0.)),
            (0.12 * tall, y(0.42)),
            (0.1 * tall, y(0.56)),
            (0.14 * tall, y(0.76)),
            (0.05 * tall, y(0.84)),
        ];
        self.post(metal, p, &robe, n);
        let head = [
            (0.03 * tall, y(0.83)),
            (0.066 * tall, y(0.9)),
            (0.05 * tall, y(0.97)),
            (0., y(1.)),
        ];
        self.post(metal, p, &head, n);
    }

    /// A round basin of water with a stone rim: its middle, its radius, its foot and how high the rim is.
    fn basin(&mut self, stone: Colour, p: Vec2, [r, lo, high]: [f32; 3]) {
        let n = self.steps(24, 14, 8);
        self.ring(stone, p, [0.86 * r, r], lo, lo + high);
        self.post(POOL, p, &[(0.9 * r, lo), (0.9 * r, lo + 0.7 * high)], n);
    }

    /// Upright bars between two posts, with rails, from `a` to `b`: a fence of iron.
    fn railing(&mut self, c: Colour, [a, b]: [Vec2; 2], [lo, hi]: [f32; 2]) {
        if !self.near() {
            return;
        }
        for y in [lo + 0.35, hi - 0.35] {
            self.beam(c, point(a, y), point(b, y), 0.05);
        }
        let n = ((b - a).length() / if self.full() { 0.5 } else { 1.5 }) as usize;
        for i in 0..=n {
            let p = a.lerp(b, i as f32 / n.max(1) as f32);
            self.rod(c, point(p, lo), point(p, hi), 0.03);
        }
    }
}
