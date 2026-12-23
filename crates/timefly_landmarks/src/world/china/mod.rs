//! China's cave temples and holy mountains: painted caves in a desert cliff, Buddhas as tall as
//! houses, the oldest halls and pagodas still standing, a tower that measured the year, and a
//! weir that has watered a plain since before there was an emperor. Then its palaces and tombs,
//! from a cave with the ash of the first fires to a pagoda with moving stairs. Its old towns are in
//! `south`.
use super::greek::TIMBER;
use super::greek::order::spread;
use super::*;

mod baoding;
mod colossus;
mod forest;
mod general;
mod halls;
mod leifeng;
mod liangzhu;
mod longmen;
mod mogao;
mod peking_man;
mod putuo;
mod south;
mod summit;
mod tower;
mod weir;
mod xanadu;
mod xixia;
mod yinxu;
mod yungang;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "mogao-cave-96" => mogao::cliff(s),
        "longmen-fengxian" => longmen::shrine(s),
        "yungang-cave-20" => yungang::cliff(s),
        "baoding-buddha-bend" => baoding::bend(s),
        "tayuan-white-pagoda" => halls::white_pagoda(s),
        "foguang-east-hall" => halls::foguang(s),
        "wudang-golden-hall" => summit::golden_hall(s),
        "taishan-south-gate" => summit::south_gate(s),
        "songyue-pagoda" => tower::songyue(s),
        "gaocheng-observatory" => tower::observatory(s),
        "shaolin-pagoda-forest" => forest::pagodas(s),
        "dujiangyan-fish-mouth" => weir::fish_mouth(s),
        "putuo-zongcheng" => putuo::red_platform(s),
        "yinxu-palace" => yinxu::palace(s),
        "liangzhu-palace-hill" => liangzhu::palace_hill(s),
        "xanadu-muqing-pavilion" => xanadu::pavilion(s),
        "western-xia-tomb-3" => xixia::tomb(s),
        "tomb-of-the-general" => general::tomb(s),
        "peking-man-cave" => peking_man::dragon_bone_hill(s),
        "leifeng-pagoda" => leifeng::pagoda(s),
        _ => south::build(s, id)?,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const RED: Colour = [152, 58, 44];
const OCHRE: Colour = [186, 104, 78];
const LIME: Colour = [226, 218, 200];
const GREY_TILE: Colour = [96, 98, 96];
const GREY_BRICK: Colour = [138, 134, 126];
const GRANITE: Colour = [166, 160, 148];
const SHADE: Colour = [52, 44, 40];
const GILDED: Colour = [218, 176, 78];
const PINE: Colour = [62, 88, 60];
const BARK: Colour = [96, 78, 60];
/// The top of the ground each model lays, clear of the pad it stands on.
const LOW: f32 = 0.66;

/// What a timber hall is made of.
#[derive(Clone, Copy)]
pub(super) struct Look {
    pub(super) post: Colour,
    pub(super) wall: Colour,
    pub(super) tile: Colour,
}

/// The painted halls most temples have had since the Ming.
const TEMPLE: Look = Look {
    post: RED,
    wall: OCHRE,
    tile: GREY_TILE,
};

/// 0 at `a`, 1 at `b`, with no corner at either.
pub(super) fn eased(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Site<'_> {
    /// A hipped roof that sags like cloth and turns up at its corners: `half` its eaves' half
    /// sizes, `ridge` the half length of its ridge along `x` (0 for a pyramid).
    pub(super) fn swept_roof(
        &mut self,
        c: Colour,
        p: Vec2,
        half: Vec2,
        ridge: f32,
        [eaves, rise]: [f32; 2],
    ) {
        let (rows, cols) = (self.steps(5, 3, 2), self.steps(8, 4, 2));
        let lift = 0.09 * half.min_element() + 0.12;
        let top = Vec2::new(ridge, 0.);
        // `u` runs along one side from corner to corner, `t` from the eaves up.
        let at = |side: usize, u: f32, t: f32| {
            let h = half.lerp(top, t);
            let w = 2. * u - 1.;
            let q = match side {
                0 => Vec2::new(w * h.x, h.y),
                1 => Vec2::new(h.x, -w * h.y),
                2 => Vec2::new(-w * h.x, -h.y),
                _ => Vec2::new(-h.x, w * h.y),
            };
            let turned = lift * w.abs().powi(5) * (1. - t).powi(3);
            point(p + q, eaves + rise * (0.62 * t + 0.38 * t * t) + turned)
        };
        self.with_finish(Finish::RoofTile, |s| {
            for side in 0..4 {
                let out = [Vec2::Y, Vec2::X, Vec2::NEG_Y, Vec2::NEG_X][side];
                for i in 0..rows {
                    for j in 0..cols {
                        let n = [cols as f32, rows as f32];
                        let f = |a: usize, b: usize| {
                            at(side, (j + a) as f32 / n[0], (i + b) as f32 / n[1])
                        };
                        let quad = [f(0, 0), f(1, 0), f(1, 1), f(0, 1)];
                        for t in [[0, 1, 2], [0, 2, 3]] {
                            face(s.m.part(c), &t.map(|k: usize| quad[k]), point(out, 0.8));
                        }
                    }
                }
            }
        });
        // The boards under the eaves.
        let y = eaves - 0.05;
        let under = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .map(|(a, b)| point(p + half * Vec2::new(a, b), y));
        face(self.m.part(SHADE), &under, Vec3::NEG_Y);
        let n = self.steps(4, 4, 3);
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|k| k as f32 / n as f32);
            let h = half.lerp(top, a).max(Vec2::splat(0.1));
            let [lo, hi] = [a, b].map(|t| eaves + rise * (0.62 * t + 0.38 * t * t));
            self.m.collide(
                point(p, 0.5 * (lo + hi)),
                Vec3::new(2. * h.x, hi - lo, 2. * h.y),
            );
        }
    }

    /// The ridge of a roof `half` long each way, with a horned beast's tail at either end.
    pub(super) fn ridge(&mut self, c: Colour, p: Vec2, half: f32, y: f32, size: f32) {
        self.block(
            c,
            [p.x, p.y, 2. * half, 0.6 * size],
            y - 0.2,
            y + 0.6 * size,
        );
        for side in [-1., 1.] {
            let x = p.x + side * half;
            self.taper(
                c,
                [x, p.y, 1.2 * size, 0.7 * size],
                y - 0.2,
                y + 1.7 * size,
                [0.5 * size, 0.4 * size],
            );
        }
    }

    /// A timber hall over `[x, z, l, w]`, its front to `+z`: `bays` across, posts to `tall`, then
    /// brackets as deep as a third of that, then the roof. Its middle door stands open.
    pub(super) fn hall(
        &mut self,
        look: Look,
        [x, z, l, w]: [f32; 4],
        lo: f32,
        bays: usize,
        size: [f32; 2],
    ) {
        let [tall, rise] = size;
        let top = lo + tall;
        let bay = l / bays as f32;
        let t = 0.35;
        // Back and side walls, and the lattice doors either side of the open one.
        self.block(look.wall, [x, z - 0.5 * w, l, t], lo, top);
        for side in [-1., 1.] {
            self.block(look.wall, [x + side * 0.5 * l, z, t, w], lo, top);
            let part = 0.5 * (l - bay);
            let u = x + side * (0.5 * bay + 0.5 * part);
            self.block(look.post, [u, z + 0.5 * w, part, 0.8 * t], lo, top);
            if self.near() {
                for k in 0..bays / 2 {
                    let u = x + side * bay * (k as f32 + 1.);
                    let pane = [u, z + 0.5 * w + 0.16, 0.7 * bay, 0.1];
                    self.block(LIME, pane, lo + 0.42 * tall, lo + 0.82 * tall);
                }
            }
        }
        self.block(look.post, [x, z + 0.5 * w, bay, t], top - 0.12 * tall, top);
        if self.near() {
            for i in 0..=bays {
                let u = x + bay * i as f32 - 0.5 * l;
                for v in [-1., 1.] {
                    let q = Vec2::new(u, z + v * (0.5 * w + 0.12));
                    let r = 0.05 * tall;
                    self.post(
                        look.post,
                        q,
                        &[(r, lo), (0.9 * r, top)],
                        self.steps(7, 5, 4),
                    );
                }
            }
        }
        // The brackets carry the eaves far out.
        let deep = 0.3 * tall;
        let over = 0.42 * tall;
        self.block(look.post, [x, z, l + 0.3, w + 0.3], top, top + 0.4 * deep);
        if self.full() {
            for i in 0..=2 * bays {
                let u = x + 0.5 * bay * i as f32 - 0.5 * l;
                for v in [-1., 1.] {
                    let arm = [u, z + v * (0.5 * w + 0.22 * tall), 0.3 * deep, 0.5 * tall];
                    self.block(look.wall, arm, top + 0.45 * deep, top + 0.95 * deep);
                }
            }
        }
        let half = 0.5 * Vec2::new(l, w) + over;
        self.block(look.wall, [x, z, l, w], top + 0.4 * deep, top + deep);
        let ridge = (half.x - half.y * 1.05).max(0.25 * half.x);
        let p = Vec2::new(x, z);
        self.swept_roof(look.tile, p, half, ridge, [top + deep, rise]);
        self.ridge(look.tile, p, ridge, top + deep + rise, 0.09 * tall + 0.2);
    }

    /// Eaves round the front (`+z`) and both ends of a storey that stands against a cliff:
    /// `[half its width, its back, its front]`, reaching `out` from its walls, `rise` high.
    fn cliff_eaves(
        &mut self,
        c: Colour,
        [w, back, front]: [f32; 3],
        y: f32,
        [out, rise]: [f32; 2],
    ) {
        let n = self.steps(8, 4, 2);
        let line = |t: f32, up: f32| {
            // Along one end, the front and the other end.
            let (a, b) = (w + out * (1. - up), front + out * (1. - up));
            let q = match t {
                t if t < 1. => Vec2::new(-a, back + (b - back) * t),
                t if t <= 2. => Vec2::new(-a + 2. * a * (t - 1.), b),
                t => Vec2::new(a, b + (back - b) * (t - 2.)),
            };
            let corner = (1. - (t - 1.).abs().min((t - 2.).abs()) * 3.).max(0.);
            point(q, y + rise * up + 0.5 * out * corner.powi(2) * (1. - up))
        };
        self.with_finish(Finish::RoofTile, |s| {
            for i in 0..3 * n {
                let [a, b] = [i, i + 1].map(|k| k as f32 / n as f32);
                let quad = [line(a, 0.), line(b, 0.), line(b, 1.), line(a, 1.)];
                let mid = 0.5 * (quad[0] + quad[1]);
                let away = Vec3::new(mid.x, 0., (mid.z - front).max(0.) * 9.).normalize_or_zero();
                for t in [[0, 1, 2], [0, 2, 3]] {
                    let t = t.map(|k: usize| quad[k]);
                    face(s.m.part(c), &t, away + Vec3::Y);
                    face(
                        s.m.part(SHADE),
                        &t.map(|p| p - Vec3::Y * 0.12),
                        -away - Vec3::Y,
                    );
                }
            }
        });
        let mid = y + 0.5 * rise;
        let span = 2. * (w + out);
        self.m.collide(
            Vec3::new(0., mid, front + 0.5 * out),
            Vec3::new(span, rise, out),
        );
        for side in [-1., 1.] {
            let at = Vec3::new(side * (w + 0.5 * out), mid, 0.5 * (back + front));
            self.m.collide(at, Vec3::new(out, rise, front - back));
        }
    }

    /// An old pine: a leaning trunk, and flat shelves of needles.
    pub(super) fn old_pine(&mut self, p: Vec2, lo: f32, h: f32, seed: usize) {
        let n = self.steps(7, 5, 4);
        self.post(BARK, p, &[(0.04 * h, lo), (0.02 * h, lo + 0.85 * h)], n);
        for k in 0..self.steps(4, 3, 2) {
            let y = lo + h * [1., 0.78, 0.6, 0.45][k];
            let r = h * [0.2, 0.27, 0.3, 0.22][k];
            let away = radial(seed * 5 + k * 4, 9) * 0.1 * h * k as f32 / 2.;
            let shelf = [(0.3 * r, y - 0.42 * r), (r, y - 0.26 * r), (0., y)];
            self.post(PINE, p + away, &shelf, n);
        }
    }

    /// `n` pines `[low, high]` tall over `half`, where `lo` gives them ground. The highest stands
    /// at every distance.
    pub(super) fn pines(
        &mut self,
        half: Vec2,
        n: usize,
        [low, high]: [f32; 2],
        lo: impl Fn(Vec2) -> Option<f32>,
    ) {
        let trees: Vec<_> = (0..n)
            .filter_map(|i| {
                let p = 2. * half * (Vec2::new(spread(i * 13 + 7), spread(i * 31 + 3)) - 0.5);
                let h = low + (high - low) * spread(i * 7 + 2);
                lo(p).map(|y| (p, y - 0.3, h))
            })
            .collect();
        let highest = trees.iter().map(|t| t.1 + t.2).fold(0., f32::max);
        let shown = self.steps(n, 2 * n / 3, n / 3);
        for (i, &(p, y, h)) in trees.iter().enumerate() {
            if i < shown || y + h == highest {
                self.old_pine(p, y, h, i);
            }
        }
    }

    /// The skin of a carved `shape` between `lo` and `hi`, coloured by `paint` from where each
    /// facet is and which way it looks.
    fn sculpted(
        &mut self,
        shape: impl Fn(Vec3) -> f32,
        [lo, hi]: [Vec3; 2],
        cell: f32,
        paint: impl Fn(Vec3, Vec3) -> Colour,
    ) {
        let skin = crate::sculpt::surface(&shape, lo, hi, cell);
        for t in &skin.triangles {
            let t = t.map(|i| skin.points[i]);
            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
            let c = paint((t[0] + t[1] + t[2]) / 3., n);
            self.m.smooth_part(c).add(&t, &[[0, 1, 2]]);
        }
    }
}
