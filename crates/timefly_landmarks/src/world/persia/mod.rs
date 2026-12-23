//! Ancient Persia and Elam: Chogha Zanbil, Pasargadae, Bisotun, Susa, Persepolis, Hegmataneh,
//! Firuzabad, Takht-e Soleyman, Shushtar and Bam, with the older town of Shahr-i Sokhta and a cave
//! of the first hunters.
use super::anatolia::{ROOF, arch};
use super::castles::segment;
use super::greek::order::spread;
use super::greek::{EARTH, RUBBLE, SCRUB, TIMBER};
use super::*;

use super::super::parts::{lathe_caps, lathe_sides, triangulate};

mod bam;
mod bisotun;
mod firuzabad;
mod hegmataneh;
mod kaldar;
pub(in crate::world) mod later;
mod pasargadae;
mod persepolis;
mod shahr_i_sokhta;
mod shushtar;
mod susa;
mod takht;
#[cfg(test)]
mod tests;
mod zanbil;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "persepolis" => persepolis::terrace(s),
        "pasargadae-cyrus-tomb" => pasargadae::tomb(s),
        "bisotun-relief" => bisotun::cliff(s),
        "susa-darius-palace" => susa::palace(s),
        "susa-french-castle" => susa::castle(s),
        "chogha-zanbil" => zanbil::ziggurat(s),
        "firuzabad-ardashir-palace" => firuzabad::palace(s),
        "takht-e-soleyman" => takht::fort(s),
        "shushtar-band-e-kaisar" => shushtar::weir(s),
        "shushtar-water-mills" => shushtar::mills(s),
        "hegmataneh" => hegmataneh::town(s),
        "shahr-i-sokhta" => shahr_i_sokhta::town(s),
        "kaldar-cave" => kaldar::cave(s),
        "bam-citadel" => bam::citadel(s),
        _ => return later::build(s, id),
    }
    s.m.one_finish_a_colour();
    Some(())
}

pub(super) const MUD: Colour = [190, 162, 120];
pub(super) const PLASTER: Colour = [220, 204, 170];
/// The grey limestone of the Achaemenid kings.
const LIME: Colour = [170, 164, 150];
pub(super) const LEAF: Colour = [74, 104, 58];

impl Site<'_> {
    /// A turned solid with one box to bump into, for columns by the hundred.
    pub(super) fn post(&mut self, c: Colour, p: Vec2, profile: &[(f32, f32)], n: usize) {
        let side = if n > 8 {
            self.m.round_part(c)
        } else {
            self.m.part(c)
        };
        lathe_sides(side, p, profile, n, 0.);
        lathe_caps(self.m.part(c), p, profile, n, 0.);
        let r = profile.iter().map(|q| q.0).fold(0., f32::max);
        let (lo, hi) = (profile[0].1, profile[profile.len() - 1].1);
        self.m.collide(
            point(p, 0.5 * (lo + hi)),
            Vec3::new(1.8 * r, hi - lo, 1.8 * r),
        );
    }

    /// A slender Persian column `[radius, height]` on a bell-shaped foot, two bulls back to back
    /// under the beams. `share` of its height is left: 0 leaves the foot.
    fn bull_column(&mut self, p: Vec2, lo: f32, [r, h]: [f32; 2], share: f32) {
        let n = self.steps(10, 6, 4);
        let foot = 0.075 * h;
        let head = h * 0.86;
        // A stump no taller than its foot is only the foot.
        let share = if share < 0.1 { 0. } else { share };
        if self.near() || share <= 0. {
            let bell = [
                (1.75 * r, lo),
                (1.6 * r, lo + 0.6 * foot),
                (1.15 * r, lo + foot),
            ];
            let from = if self.full() { 0 } else { 1 };
            let line: Vec<_> = if from == 0 {
                bell.to_vec()
            } else {
                vec![bell[0], bell[2]]
            };
            self.post(LIME, p, &line, n);
        }
        if share <= 0. {
            return;
        }
        let whole = share >= 1.;
        let top = if whole { head } else { (h * share).min(head) };
        let shaft = [(r, lo + foot), (r * (1. - 0.16 * top / h), lo + top)];
        self.post(LIME, p, &shaft, n);
        if !whole {
            return;
        }
        if !self.full() {
            self.block(LIME, [p.x, p.y, 3.4 * r, 1.7 * r], lo + head, lo + h);
            return;
        }
        // Scrolls on end, then the bulls' backs, chests and heads.
        self.block(LIME, [p.x, p.y, 2.3 * r, 1.8 * r], lo + head, lo + 0.93 * h);
        self.block(LIME, [p.x, p.y, 3.4 * r, 1.5 * r], lo + 0.93 * h, lo + h);
        for side in [-1., 1.] {
            let x = p.x + side * 1.95 * r;
            self.block(
                LIME,
                [x, p.y, 0.7 * r, 0.8 * r],
                lo + 0.95 * h,
                lo + 1.01 * h,
            );
        }
    }

    /// Four walls, `t` thick, round the inside of `[x, z, l, w]`, from `lo` to `hi`. `doors` are the
    /// doorways' width and height on the sides `-x`, `+x`, `-z` and `+z`; 0 leaves the wall whole.
    pub(super) fn room(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        t: f32,
        [lo, hi]: [f32; 2],
        doors: [[f32; 2]; 4],
    ) {
        for (i, [wide, tall]) in doors.into_iter().enumerate() {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let (long, across) = if i < 2 { (w, l) } else { (l - 2. * t, w) };
            let off = side * 0.5 * (across - t);
            let mut wall = |u: f32, len: f32, lo: f32, hi: f32| {
                if len <= 0.01 || hi <= lo {
                    return;
                }
                let at = if i < 2 {
                    [x + off, z + u, t, len]
                } else {
                    [x + u, z + off, len, t]
                };
                self.block(c, at, lo, hi);
            };
            if wide <= 0. {
                wall(0., long, lo, hi);
                continue;
            }
            let part = 0.5 * (long - wide);
            for s in [-1., 1.] {
                wall(s * 0.5 * (wide + part), part, lo, hi);
            }
            wall(0., wide, lo + tall, hi);
        }
    }

    /// A stone doorway left standing on its own, `[wide, tall]`, across `x` or (`turned`) across `z`.
    pub(super) fn door_frame(
        &mut self,
        c: Colour,
        p: Vec2,
        turned: bool,
        lo: f32,
        [wide, tall]: [f32; 2],
    ) {
        let t = 0.32 * wide;
        let lay = |u: f32, l: f32| {
            if turned {
                [p.x, p.y + u, 1.1 * t, l]
            } else {
                [p.x + u, p.y, l, 1.1 * t]
            }
        };
        for side in [-1., 1.] {
            self.block(c, lay(side * 0.5 * (wide + t), t), lo, lo + tall);
        }
        self.block(c, lay(0., wide + 2.3 * t), lo + tall, lo + tall + 1.1 * t);
    }

    /// Stepped teeth along the edge of the roof over `[x, z, l, w]`.
    pub(super) fn teeth(&mut self, c: Colour, [x, z, l, w]: [f32; 4], y: f32, gap: f32) {
        let k = 0.3 * gap;
        for side in [-1., 1.] {
            if !self.full() {
                self.block(c, [x, z + side * 0.5 * (w - k), l, k], y, y + 0.7 * k);
                self.block(c, [x + side * 0.5 * (l - k), z, k, w], y, y + 0.7 * k);
                continue;
            }
            for (long, on_x) in [(l, true), (w, false)] {
                let n = (long / gap).round().max(2.) as usize;
                for i in 0..n {
                    let u = long * ((i as f32 + 0.5) / n as f32 - 0.5);
                    let at = if on_x {
                        [x + u, z + side * 0.5 * (w - k), 2. * k, k]
                    } else {
                        [x + side * 0.5 * (l - k), z + u, k, 2. * k]
                    };
                    self.block(c, at, y, y + 1.2 * k);
                }
            }
        }
    }

    /// Steps climbing from `a` to `b`, `wide` across.
    pub(super) fn climb(&mut self, c: Colour, a: Vec3, b: Vec3, wide: f32, base: f32) {
        let mut n = self.steps(20, 10, 5);
        if a.y < 0.1 {
            // A first tread clears the ground.
            n = n.min((b.y / 0.62) as usize).max(1);
        }
        let way = b - a;
        let flat = way.xz().abs();
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let p = a + way * t;
            let size = if flat.x > flat.y {
                [flat.x / n as f32, wide]
            } else {
                [wide, flat.y / n as f32]
            };
            self.block(
                c,
                [p.x, p.z, size[0], size[1]],
                base,
                a.y + way.y * (i as f32 + 1.) / n as f32,
            );
        }
    }

    /// A small round-headed tree.
    pub(super) fn tree(&mut self, p: Vec2, lo: f32, h: f32) {
        self.post(
            TIMBER,
            p,
            &[(0.05 * h, lo), (0.04 * h, lo + 0.4 * h)],
            self.steps(5, 4, 3),
        );
        let r = 0.26 * h;
        let n = self.steps(8, 6, 4);
        let crown = [
            (0.4 * r, lo + 0.32 * h),
            (r, lo + 0.55 * h),
            (0.75 * r, lo + 0.82 * h),
            (0., lo + h),
        ];
        self.post(LEAF, p, &crown, n);
    }

    /// A small dome of mud brick.
    pub(super) fn cupola(&mut self, c: Colour, p: Vec2, lo: f32, r: f32, rise: f32) {
        let n = self.steps(10, 6, 4);
        let line = [
            (r, lo),
            (0.88 * r, lo + 0.5 * rise),
            (0.5 * r, lo + 0.87 * rise),
            (0., lo + rise),
        ];
        self.post(c, p, &line, n);
    }

    /// A bay of an arched wall: `[wide, spring, crown, top]`, the wall `deep` through and running
    /// along `x` about `p`, with half a pier at each end, `pier` wide in all.
    pub(super) fn bay(
        &mut self,
        c: Colour,
        p: Vec2,
        lo: f32,
        [wide, crown, top]: [f32; 3],
        [pier, deep]: [f32; 2],
        pointed: bool,
    ) {
        let half = 0.5 * (wide + pier);
        let mut line = vec![
            Vec2::new(-half, 0.),
            Vec2::new(-half, top - lo),
            Vec2::new(half, top - lo),
            Vec2::new(half, 0.),
        ];
        line.extend(arch(wide, crown - lo, pointed, self.steps(6, 3, 2)));
        self.pierced(c, point(p, lo), Vec2::X, &line, deep);
        for side in [-1., 1.] {
            let x = p.x + side * (half - 0.25 * pier);
            self.m.collide(
                Vec3::new(x, 0.5 * (lo + top), p.y),
                Vec3::new(0.5 * pier, top - lo, deep),
            );
        }
        self.m.collide(
            Vec3::new(p.x, 0.5 * (crown + top), p.y),
            Vec3::new(2. * half, top - crown, deep),
        );
    }

    /// `outline` (along `way` and up, from `at`), which may be hollowed by an arch, `deep` through.
    pub(super) fn pierced(&mut self, c: Colour, at: Vec3, way: Vec2, outline: &[Vec2], deep: f32) {
        let (along, out) = (point(way, 0.), point(way.perp(), 0.));
        let lay = |p: Vec2, d: f32| at + along * p.x + Vec3::Y * p.y + out * d;
        let part = self.m.part(c);
        for t in triangulate(outline) {
            for d in [-0.5 * deep, 0.5 * deep] {
                face(part, &t.map(|i| lay(outline[i], d)), out * d);
            }
        }
        let next = |i: usize| outline[(i + 1) % outline.len()];
        let area: f32 = (0..outline.len())
            .map(|i| outline[i].perp_dot(next(i)))
            .sum();
        for (i, &a) in outline.iter().enumerate() {
            let b = next(i);
            // To the right of an anticlockwise outline is out of it.
            let away = (a - b).perp() * area.signum();
            let (h, up) = (0.5 * deep, along * away.x + Vec3::Y * away.y);
            face(part, &[lay(a, -h), lay(b, -h), lay(b, h), lay(a, h)], up);
        }
    }
}
