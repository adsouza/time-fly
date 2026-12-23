//! Ancient Anatolia: Ephesus, Pergamon, Troy, Nemrut Dağ, Aphrodisias, Sardis, Xanthos and Letoon,
//! Gordion, Arslantepe, Ani, Göreme and Divriği. The Greek and Roman ones use the kit in
//! [`greek`](super::greek).
use super::castles::segment;
use super::greek::order::{Order, spread};
use super::greek::temple::{Dress, PLAIN, Ruin, Temple};
use super::greek::theatre::{Seats, Theatre, Tier};
use super::greek::{
    ASHLAR, CLAY_TILE, EARTH, MARBLE, MARBLE_TILE, PAINT_BLUE, PAINT_RED, PATCH, RUBBLE, SCRUB,
    TIMBER, WORN,
};
use super::*;
use std::f32::consts::FRAC_PI_2;

use super::super::parts::triangulate;

mod ani;
mod aphrodisias;
mod arslantepe;
mod divrigi;
mod ephesus;
mod gordion;
mod goreme;
mod lycia;
mod nemrut;
mod pergamon;
mod sardis;
#[cfg(test)]
mod tests;
mod troy;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "ephesus-artemis-temple" => ephesus::artemis(s),
        "ephesus-celsus-library" => ephesus::library(s),
        "ephesus-theatre" => ephesus::theatre(s),
        "pergamon-great-altar" => pergamon::altar(s),
        "pergamon-trajan-temple" => pergamon::trajan(s),
        "pergamon-theatre" => pergamon::theatre(s),
        "troy-citadel" => troy::citadel(s),
        "troy-wooden-horse" => troy::horse(s),
        "nemrut-dag" => nemrut::mound(s),
        "aphrodisias-temple" => aphrodisias::temple(s),
        "aphrodisias-stadium" => aphrodisias::stadium(s),
        "sardis-artemis-temple" => sardis::temple(s),
        "sardis-marble-court" => sardis::court(s),
        "xanthos-harpy-tomb" => lycia::pillars(s),
        "xanthos-nereid-monument" => lycia::nereids(s),
        "letoon-leto-temple" => lycia::leto(s),
        "gordion-midas-mound" => gordion::mound(s),
        "arslantepe-palace" => arslantepe::palace(s),
        "ani-cathedral" => ani::cathedral(s),
        "goreme-rock-churches" => goreme::rocks_site(s),
        "divrigi-great-mosque" => divrigi::mosque(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A flat roof of beams, reeds and trodden clay.
pub(super) const ROOF: Colour = [186, 166, 128];

impl Site<'_> {
    /// A draped figure, `h` high, standing at `p` on `lo`.
    pub(super) fn figure(&mut self, c: Colour, p: Vec2, lo: f32, h: f32) {
        let r = 0.15 * h;
        self.roundel(
            c,
            p.into(),
            &[
                (r, lo),
                (0.72 * r, lo + 0.5 * h),
                (r, lo + 0.76 * h),
                (0.34 * r, lo + 0.84 * h),
                (0.46 * r, lo + 0.92 * h),
                (0., lo + h),
            ],
        );
    }

    /// A gable whose ends face `±x`, over `[x, z, l, w]`.
    pub(super) fn gable(&mut self, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, rise: f32) {
        self.taper(c, [x, z, l, w], lo, lo + rise, [l, 0.05]);
    }

    /// What `f` lays about the origin, turned by `yaw` (radians, from `+x` toward `+z`) and moved
    /// to `at`.
    pub(super) fn placed(&mut self, at: Vec2, yaw: f32, f: impl FnOnce(&mut Self)) {
        let before = std::mem::take(&mut self.m);
        f(self);
        let laid = std::mem::replace(&mut self.m, before);
        self.m.extend_placed(laid, at, yaw);
    }

    /// Solid ground up to `height` over a floor `half` each way, in columns `cell` wide.
    pub(super) fn heap(&mut self, half: Vec2, cell: f32, height: impl Fn(Vec2) -> f32) {
        let n = (half / cell).ceil();
        for i in 0..2 * n.x as usize {
            for k in 0..2 * n.y as usize {
                let p = (Vec2::new(i as f32, k as f32) + 0.5 - n) * cell;
                let y = height(p);
                if y > 0.3 {
                    self.m.collide(point(p, 0.5 * y), Vec3::new(cell, y, cell));
                }
            }
        }
    }

    /// A round mound with the given profile, radius and height, from its foot up.
    pub(super) fn mound(&mut self, c: Colour, profile: &[(f32, f32)], cell: f32) {
        let n = self.m.colliders.len();
        self.turn(c, [0., 0.], profile);
        self.m.colliders.truncate(n);
        self.heap(Vec2::splat(profile[0].0), cell, |p| on(profile, p.length()));
    }

    /// `outline` (across and up, from `at`) cut out of a slab standing in a wall whose face looks
    /// along `out`, `deep` thick.
    pub(super) fn relief(&mut self, c: Colour, at: Vec3, out: Vec2, outline: &[Vec2], deep: f32) {
        let across = point(out.perp(), 0.);
        let out = point(out, 0.);
        let lay = |p: Vec2, d: f32| at + across * p.x + Vec3::Y * p.y + out * d;
        let part = self.m.part(c);
        for t in triangulate(outline) {
            face(part, &t.map(|i| lay(outline[i], deep)), out);
        }
        let mid = outline.iter().sum::<Vec2>() / outline.len() as f32;
        for (i, &a) in outline.iter().enumerate() {
            let b = outline[(i + 1) % outline.len()];
            let side = (a + b) * 0.5 - mid;
            let quad = [lay(a, 0.), lay(b, 0.), lay(b, deep), lay(a, deep)];
            let mut away = (b - a).perp();
            if away.dot(side) < 0. {
                away = -away;
            }
            face(part, &quad, across * away.x + Vec3::Y * away.y);
        }
    }
}

/// The height of a mound's `profile` at radius `r`.
pub(super) fn on(profile: &[(f32, f32)], r: f32) -> f32 {
    for w in profile.windows(2) {
        let [(a, lo), (b, hi)] = [w[0], w[1]];
        if (b..=a).contains(&r) && a > b {
            return lo + (hi - lo) * (a - r) / (a - b);
        }
    }
    0.
}

/// An arched opening `w` wide and `h` high, round or pointed, in `n` pieces a side.
pub(super) fn arch(w: f32, h: f32, pointed: bool, n: usize) -> Vec<Vec2> {
    let half = 0.5 * w;
    // A pointed arch is two arcs, each centred past the middle.
    let past = if pointed { 0.45 * half } else { 0. };
    let r = half + past;
    let top = (r * r - past * past).sqrt();
    let foot = h - top;
    let turn = (top / r).asin();
    let mut line = vec![Vec2::new(half, 0.)];
    line.extend((0..n).map(|i| {
        let (sin, cos) = (turn * i as f32 / n as f32).sin_cos();
        Vec2::new(r * cos - past, foot + r * sin)
    }));
    line.push(Vec2::new(0., h));
    let other: Vec<_> = line[..=n]
        .iter()
        .rev()
        .map(|p| Vec2::new(-p.x, p.y))
        .collect();
    line.extend(other);
    line
}
