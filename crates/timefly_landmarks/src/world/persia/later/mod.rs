//! Iran after the Arabs came: mosques and tombs under brick domes, a bazaar, a caravanserai and a
//! palace of tiles, a castle on a rock, villages cut into a hill and stacked up one, the oldest
//! water tunnel, a church, and a bridge for a railway.
use super::*;

mod alamut;
mod arabia;
mod ardabil;
mod caucasus;
mod coast;
mod gachin;
mod golestan;
mod gulf;
mod hawraman;
mod horn;
mod jameh;
mod limpopo;
mod maghreb;
mod maymand;
mod oases;
mod qabus;
pub(in crate::world) mod qanat;
mod rumelia;
mod savanna;
mod soltaniyeh;
mod tabriz;
mod thaddeus;
mod veresk;
mod zanj;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "jameh-mosque-isfahan" => jameh::mosque(s),
        "soltaniyeh-dome" => soltaniyeh::tomb(s),
        "sheikh-safi-ardabil" => ardabil::shrine(s),
        "tabriz-bazaar" => tabriz::bazaar(s),
        "gonbad-e-qabus" => qabus::tower(s),
        "golestan-palace" => golestan::palace(s),
        "saint-thaddeus-monastery" => thaddeus::monastery(s),
        "deyr-e-gachin" => gachin::inn(s),
        "maymand" => maymand::village(s),
        "alamut-castle" => alamut::castle(s),
        "hawraman-takht" => hawraman::village(s),
        "veresk-bridge" => veresk::bridge(s),
        _ => arabia::build(s, id)
            .or_else(|| caucasus::build(s, id))
            .or_else(|| gulf::build(s, id))
            .or_else(|| maghreb::build(s, id))
            .or_else(|| oases::build(s, id))
            .or_else(|| rumelia::build(s, id))
            .or_else(|| savanna::build(s, id))
            .or_else(|| coast::build(s, id))
            .or_else(|| horn::build(s, id))
            .or_else(|| zanj::build(s, id))
            .or_else(|| limpopo::build(s, id))?,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// The top of the paving over the pad.
const LOW: f32 = 0.66;
const BUFF: Colour = [196, 160, 114];
const FIRED: Colour = [178, 138, 96];
const WORN: Colour = [172, 146, 110];
const TURQUOISE: Colour = [48, 156, 172];
const COBALT: Colour = [38, 74, 144];
const CREAM: Colour = [228, 216, 184];
const NIGHT: Colour = [54, 44, 36];
const FLAGS: Colour = [186, 170, 140];
const CYPRESS: Colour = [52, 84, 48];

/// How far to turn a part so that its front, `+z`, looks along `out`.
fn facing(out: Vec2) -> f32 {
    (-out.x).atan2(out.y)
}

/// An arch as a flat outline, its foot at the middle of the bottom.
fn pointed(wide: f32, high: f32, n: usize) -> Vec<Vec2> {
    arch(wide, high, true, n)
}

/// A tall arched porch with a room's depth behind it.
#[derive(Clone, Copy)]
struct Iwan {
    /// Its front's middle, and the way it looks.
    at: Vec2,
    out: Vec2,
    /// The arch's width and height, and the wall's.
    wide: f32,
    crown: f32,
    top: f32,
    /// The jambs' width together, and how deep it goes.
    pier: f32,
    deep: f32,
    /// The frame round the arch, and the wall at the back.
    frame: Colour,
    back: Colour,
}

impl Site<'_> {
    fn iwan(&mut self, c: Colour, i: Iwan) {
        let near = self.near();
        self.placed(i.at, facing(i.out), |s| {
            let mid = Vec2::new(0., -0.5 * i.deep);
            let whole = i.wide + i.pier;
            if near {
                s.bay(c, mid, 0., [i.wide, i.crown, i.top], [i.pier, i.deep], true);
            } else {
                s.block(c, [0., mid.y, whole, i.deep], 0., i.top);
                s.panel(NIGHT, Vec2::ZERO, Vec2::Y, [i.wide, i.crown], 0.);
                return;
            }
            s.block(
                i.back,
                [0., 0.4 - i.deep, i.wide + 0.4, 0.8],
                0.,
                i.top - 0.4,
            );
            // Tiles round the arch, a step out of the wall.
            let edge = 0.13 * whole;
            for side in [-1., 1.] {
                let x = side * 0.5 * (whole - edge);
                s.block(i.frame, [x, 0.06, edge, 0.24], LOW, i.top - 0.2);
            }
            let lintel = [0., 0.06, whole - 2. * edge, 0.24];
            s.block(i.frame, lintel, i.top - 0.2 - edge, i.top - 0.2);
        });
    }

    /// The flat shape of a pointed arch, laid on a wall that looks along `out`.
    fn panel(&mut self, c: Colour, at: Vec2, out: Vec2, [wide, high]: [f32; 2], lo: f32) {
        let line = pointed(wide, high, self.steps(4, 2, 1));
        self.relief(c, point(at, lo), out, &line, 0.07);
    }

    /// `n` blind arches along a wall from `a` to `b`, `wide` of each bay and `high`.
    fn blind(
        &mut self,
        c: Colour,
        [a, b]: [Vec2; 2],
        out: Vec2,
        n: usize,
        [lo, wide, high]: [f32; 3],
    ) {
        for i in 0..n {
            let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
            self.panel(c, p, out, [wide, high], lo);
        }
    }

    /// A pointed dome of radius `r` and `rise` from `lo`; `swell` is how much wider it gets above
    /// its foot.
    fn onion(&mut self, c: Colour, p: Vec2, lo: f32, [r, rise]: [f32; 2], swell: f32) {
        let n = self.steps(8, 5, 3);
        let line: Vec<_> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                let wide = (1. - t.powf(2.1)).max(0.).powf(0.62) * (1. + swell * (PI * t).sin());
                (if i == n { 0. } else { r * wide }, lo + rise * t)
            })
            .collect();
        self.turn(c, p.into(), &line);
    }

    /// A slim round tower with two rings of tiles and a balcony near its top.
    fn spire(&mut self, c: Colour, band: Colour, p: Vec2, [lo, h, r]: [f32; 3]) {
        let n = self.steps(12, 8, 5);
        self.post(c, p, &[(r, lo), (0.66 * r, lo + 0.84 * h)], n);
        let deck = lo + 0.84 * h;
        self.post(band, p, &[(0.7 * r, deck), (1.25 * r, deck + 0.05 * h)], n);
        self.post(
            c,
            p,
            &[
                (0.5 * r, deck + 0.05 * h),
                (0.46 * r, deck + 0.13 * h),
                (0., lo + h),
            ],
            n,
        );
        if self.near() {
            for t in [0.34, 0.6] {
                let wide = r * (1. - 0.4 * t) + 0.06;
                let y = lo + t * h;
                self.post(band, p, &[(wide, y), (wide, y + 0.05 * h)], n);
            }
        }
    }

    /// Rows of little domes over a flat roof `[x, z, l, w]`, about `gap` apart, but for `skip`.
    fn cupolas(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        y: f32,
        gap: f32,
        skip: impl Fn(Vec2) -> bool,
    ) {
        let gap = gap * self.steps(2, 3, 100) as f32 * 0.5;
        if !self.near() {
            return;
        }
        let n = [l, w].map(|v| (v / gap).floor() as usize);
        for i in 0..n[0] {
            for k in 0..n[1] {
                let p = Vec2::new(
                    x + l * ((i as f32 + 0.5) / n[0] as f32 - 0.5),
                    z + w * ((k as f32 + 0.5) / n[1] as f32 - 0.5),
                );
                if !skip(p) {
                    let r = 0.4 * gap * (0.92 + 0.12 * spread(i * 31 + k * 7));
                    let line = [(r, y), (0.72 * r, y + 0.42 * r), (0., y + 0.66 * r)];
                    self.post(c, p, &line, self.steps(8, 6, 4));
                }
            }
        }
    }

    fn cypress(&mut self, p: Vec2, lo: f32, h: f32) {
        let n = self.steps(7, 5, 4);
        let line = [
            (0.05 * h, lo),
            (0.12 * h, lo + 0.25 * h),
            (0.09 * h, lo + 0.62 * h),
            (0., lo + h),
        ];
        self.post(CYPRESS, p, &line, n);
    }
}
