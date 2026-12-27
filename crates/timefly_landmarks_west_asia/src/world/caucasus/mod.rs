//! The Caucasus: churches with tall drums under pointed stone caps, a monastery half inside a
//! cliff, villages of towers and of steps, a striped tower by the sea, and a palace of coloured
//! glass.
use super::anatolia::arch;
use super::arabia::pane;
use super::persia::{LEAF, MUD};
use super::*;
use crate::world::masonry::gulf::{each_side, rampart};
use crate::world::masonry::maghreb::{WAYS, hillside};
use crate::world::masonry::rumelia::{hip, saddle};

mod derbent;
mod derbent_lie;
mod echmiadzin;
mod geghard;
mod gelati;
mod haghpat;
mod jvari;
mod khinalig;
mod khinalig_houses;
mod maiden;
mod sheki;
mod svetitskhoveli;
mod ushguli;
mod ushguli_houses;
mod zvartnots;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "svetitskhoveli" => svetitskhoveli::cathedral(s),
        "jvari-monastery" => jvari::church(s),
        "gelati-monastery" => gelati::monastery(s),
        "chazhashi-ushguli" => ushguli::village(s),
        "haghpat-monastery" => haghpat::monastery(s),
        "geghard-monastery" => geghard::monastery(s),
        "echmiadzin-cathedral" => echmiadzin::cathedral(s),
        "zvartnots" => zvartnots::temple(s),
        "maiden-tower-baku" => maiden::tower(s),
        "sheki-khans-palace" => sheki::palace(s),
        "khinalig" => khinalig::village(s),
        "naryn-kala" => derbent::citadel(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const TURF: Colour = [112, 128, 70];
const SLAB: Colour = [150, 148, 140];
const TUFA: Colour = [178, 132, 108];

/// The Caucasian dome: a drum of `n` flat sides with a blind arch on each and a window in every
/// other, a moulded edge, and a pointed cap of stone. `[radius, foot, eaves, tip]`.
fn crown(s: &mut Site, [wall, roof]: [Colour; 2], p: Vec2, [r, lo, hi, tip]: [f32; 4], n: usize) {
    let turn = PI / n as f32;
    let sides = s.steps(n, n, 8);
    s.placed(p, turn, |s| {
        s.post(wall, Vec2::ZERO, &[(r, lo), (r, hi)], sides);
        s.post(
            wall,
            Vec2::ZERO,
            &[(r, hi - 0.5), (1.09 * r, hi - 0.1), (1.09 * r, hi + 0.1)],
            sides,
        );
        s.post(roof, Vec2::ZERO, &[(1.12 * r, hi), (0., tip)], sides);
    });
    if !s.near() {
        return;
    }
    let shade = wall.map(|v| (f32::from(v) * 0.8) as u8);
    let wide = 2. * r * turn.sin();
    let high = 0.86 * (hi - lo);
    for i in 0..n {
        let way = radial(i, n);
        let at = p + way * r * turn.cos();
        let line = arch(0.76 * wide, high, false, s.steps(5, 3, 1));
        s.relief(shade, point(at, lo + 0.02), way, &line, 0.05);
        if i % 2 == 0 {
            let line = arch(0.3 * wide, 0.74 * high, false, s.steps(4, 2, 1));
            s.relief(NIGHT, point(at, lo + 0.1 * high), way, &line, 0.1);
        }
    }
}

/// A church whose four high arms make a cross over a lower block.
#[derive(Clone, Copy)]
struct Cross4 {
    /// The low block's length and width.
    size: [f32; 2],
    /// The width of the arm that crosses it, and of the long one.
    arms: [f32; 2],
    /// Where the arms meet, along `x`.
    at: f32,
    /// The eaves of the low corners and of the arms, and how far a gable rises.
    low: f32,
    high: f32,
    rise: f32,
}

fn cruciform(s: &mut Site, [wall, roof]: [Colour; 2], c: Cross4) {
    let [l, w] = c.size;
    let [ax, az] = c.arms;
    s.block(wall, [0., 0., l, w], 0., c.low);
    let slope = 0.5 * (c.high - c.low);
    s.taper(
        roof,
        [0., 0., l + 0.5, w + 0.6],
        c.low,
        c.low + slope,
        [l + 0.3, az],
    );
    s.block(wall, [0., 0., l - 0.1, az], c.low, c.high);
    saddle(s, roof, [0., 0., l - 0.1, az], c.high, c.rise);
    s.block(wall, [c.at, 0., ax, w - 0.1], c.low, c.high);
    s.placed(Vec2::new(c.at, 0.), 0.5 * PI, |s| {
        saddle(s, roof, [0., 0., w - 0.1, ax], c.high, c.rise)
    });
    if !s.near() {
        return;
    }
    // The gable walls under the roof's ends, each with a tall window in a blind arch.
    let shade = wall.map(|v| (f32::from(v) * 0.84) as u8);
    for (i, out) in WAYS.into_iter().enumerate() {
        let (wide, mid, far) = if i % 2 == 0 {
            (az, Vec2::ZERO, 0.5 * l)
        } else {
            (ax, Vec2::new(c.at, 0.), 0.5 * w)
        };
        let at = mid + out * far;
        s.panel(shade, at, out, [0.5 * wide, 0.8 * c.high], LOW);
        for u in [-0.36, 0.36] {
            s.panel(
                shade,
                at + out.perp() * u * wide,
                out,
                [0.17 * wide, 0.62 * c.high],
                LOW,
            );
        }
        s.panel(
            NIGHT,
            at + out * 0.05,
            out,
            [0.14 * wide, 0.26 * c.high],
            0.44 * c.high,
        );
        s.panel(NIGHT, at + out * 0.05, out, [1.5, 2.8], LOW);
    }
}

/// An open belfry of `n` pillars under a pointed cap: `[radius, foot, eaves, tip]`.
fn belfry(s: &mut Site, [wall, roof]: [Colour; 2], p: Vec2, [r, lo, hi, tip]: [f32; 4], n: usize) {
    let thick = 0.13 * r + 0.1;
    for i in 0..n {
        let q = p + radial(i, n) * (r - thick);
        s.post(wall, q, &[(thick, lo), (thick, hi)], s.steps(8, 5, 4));
    }
    let sides = s.steps(n.max(8), 8, 6);
    s.post(
        wall,
        p,
        &[(r, hi - 0.28 * (hi - lo)), (1.08 * r, hi)],
        sides,
    );
    s.post(roof, p, &[(1.2 * r, hi), (0., tip)], sides);
}

/// Ground heights over a model's `half` measured from its base, on a lattice, read bilinearly. The
/// rows run along `z`.
pub(super) struct Lie {
    pub(super) half: [f32; 2],
    pub(super) cell: f32,
    pub(super) decimetres: &'static [i16],
}

impl Lie {
    pub(super) fn at(&self, p: Vec2) -> f32 {
        let n = self.half.map(|h| (2. * h / self.cell).round() as usize + 1);
        let u = ((p.x + self.half[0]) / self.cell).clamp(0., n[0] as f32 - 1.001);
        let v = ((p.y + self.half[1]) / self.cell).clamp(0., n[1] as f32 - 1.001);
        let (i, k) = (u as usize, v as usize);
        let get = |i: usize, k: usize| 0.1 * f32::from(self.decimetres[k * n[0] + i]);
        let (f, g) = (u.fract(), v.fract());
        let row = |k: usize| get(i, k) * (1. - f) + get(i + 1, k) * f;
        row(k) * (1. - g) + row(k + 1) * g
    }
}
