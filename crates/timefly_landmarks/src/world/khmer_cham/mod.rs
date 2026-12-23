//! Khmer, Cham and older monuments of the Mekong lands: Preah Vihear on its cliff, Sambor Prei
//! Kuk, Koh Ker, Vat Phou, My Son, the great stupa of Si Thep, Phu Phrabat's rock tower, the
//! Plain of Jars and the memorial at Choeung Ek.
use super::greek::order::spread;
use super::greek::{EARTH, TIMBER};
use super::persia::LEAF;
use super::*;

mod jars;
mod koh_ker;
mod my_son;
mod phrabat;
mod preah_vihear;
mod sambor;
mod si_thep;
mod stupa;
mod vat_phou;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "preah-vihear" => preah_vihear::summit(s),
        "preah-vihear-gopura-v" => preah_vihear::first_gate(s),
        "sambor-prei-kuk" => sambor::yeai_poeun(s),
        "koh-ker" => koh_ker::city_temple(s),
        "vat-phou" => vat_phou::hillside(s),
        "my-son" => my_son::valley(s),
        "khao-khlang-nok" => si_thep::great_stupa(s),
        "phu-phrabat-hor-nang-usa" => phrabat::tower(s),
        "plain-of-jars" => jars::field(s),
        "choeung-ek-memorial" => stupa::memorial(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const SANDSTONE: Colour = [172, 156, 128];
const LATERITE: Colour = [142, 92, 66];
const BRICK: Colour = [166, 98, 70];
const TILE: Colour = [158, 84, 58];
const SHADE: Colour = [46, 40, 36];
const TURF: Colour = [110, 134, 72];
const MOSS: Colour = [116, 122, 84];
const PATH: Colour = [186, 164, 128];
const WATER: Colour = [70, 110, 100];
const GOLD: Colour = [214, 172, 70];

/// How a temple is at one date: in use, left to the forest, or cleared and visited.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    New,
    Lost,
    Now,
}

impl Look {
    fn of(s: &Site) -> Self {
        match s.phase.unwrap_or("now") {
            "new" => Self::New,
            "lost" => Self::Lost,
            _ => Self::Now,
        }
    }
}

/// The walls and the roof of a hall, its eaves over the floor, and its ridge over the eaves.
struct Hall {
    tone: [Colour; 2],
    high: f32,
    rise: f32,
    /// Whether the roof is on.
    whole: bool,
}

impl Site<'_> {
    /// A long hall over `[x, z, l, w]` with a door in each end, windows of turned bars, and gables
    /// that curl up to a point over the doors.
    fn long_hall(&mut self, hall: &Hall, at: [f32; 4], lo: f32) {
        let [x, z, l, w] = at;
        let [wall, roof] = hall.tone;
        let along = l > w;
        let (long, wide) = (l.max(w), l.min(w));
        let door = [(0.34 * wide).min(1.8), (0.68 * hall.high).min(2.8)];
        let none = [0., 0.];
        let doors = if along {
            [door, door, none, none]
        } else {
            [none, none, door, door]
        };
        let (t, top) = ((0.14 * wide).clamp(0.4, 1.), lo + hall.high);
        self.room(wall, at, t, [lo, top], doors);
        let way = if along { Vec2::X } else { Vec2::Y };
        let mid = Vec2::new(x, z);
        if self.near() {
            let n = ((long - 2.) / 4.5) as usize;
            for i in 0..n {
                for side in [-1., 1.] {
                    let u = (long - 2.) * ((i as f32 + 0.5) / n as f32 - 0.5);
                    let p = mid + way * u + way.perp() * side * 0.5 * (wide + 0.06);
                    let size = way.abs() * 1.3 + way.perp().abs() * 0.08;
                    let y = [lo + 0.32 * hall.high, lo + 0.74 * hall.high];
                    self.block(SHADE, [p.x, p.y, size.x, size.y], y[0], y[1]);
                }
            }
        }
        for side in [-1., 1.] {
            let half = 0.56 * wide;
            let h = hall.rise * 1.25;
            let curl = [
                Vec2::new(-half, 0.),
                Vec2::new(half, 0.),
                Vec2::new(0.8 * half, 0.45 * h),
                Vec2::new(0.35 * half, 0.72 * h),
                Vec2::new(0., h),
                Vec2::new(-0.35 * half, 0.72 * h),
                Vec2::new(-0.8 * half, 0.45 * h),
            ];
            let p = mid + way * side * (0.5 * long - 0.25);
            self.crest(wall, point(p, top), way * side, &curl, 0.5);
            let size = way.abs() * 0.5 + way.perp().abs() * wide * 0.6;
            let up = Vec3::new(size.x, h * 0.8, size.y);
            self.m.collide(point(p, top + 0.4 * h), up);
        }
        if hall.whole {
            let e = 0.5 * way.perp().abs();
            let size = way.abs() * (long - 0.9) + way.perp().abs() * wide + e;
            self.gabled(roof, [x, z, size.x, size.y], [top, top + hall.rise]);
        }
    }

    /// A temple tower: a square or (`round`) eight-sided chamber with a door in one face and false
    /// doors in the others, under storeys that repeat it, each smaller. `share` is how much of it
    /// still stands.
    fn prasat(&mut self, c: Colour, p: Vec2, lo: f32, size: [f32; 2], round: bool, share: f32) {
        let [wide, high] = size;
        let top = lo + share * high;
        let body = 0.42 * high;
        let n = 4;
        let mut y = lo;
        for i in 0..=n {
            let t = i as f32 / (n + 1) as f32;
            let w = wide * (1. - 0.62 * t.powf(1.25));
            let h = if i == 0 { body } else { 0.52 * high / n as f32 };
            let next = (y + h).min(top);
            if next - y < 0.2 {
                break;
            }
            self.storey(c, p, [w, 0.93 * w], [y, next], round);
            // A cornice, and on it small copies of the tower at the corners.
            if self.near() && y + h <= top {
                self.storey(c, p, [w * 1.07; 2], [next - 0.07 * h, next], round);
                if self.full() && !round && i < n {
                    for k in 0..4 {
                        let q = p + Vec2::from_angle(0.5 * PI * k as f32 + 0.25 * PI) * 0.62 * w;
                        let s = 0.13 * w;
                        self.taper(c, [q.x, q.y, s, s], next, next + 0.3 * h, [0.3 * s; 2]);
                    }
                }
            }
            y = next;
        }
        if share >= 0.99 {
            let r = 0.17 * wide;
            let pot = [(r, y - 0.1), (1.25 * r, y + 0.02 * high), (0., lo + high)];
            self.post(c, p, &pot, self.steps(10, 8, 6));
        }
        self.blind_doors(c, p, [wide, body.min(share * high)], lo);
    }

    /// One storey of a tower, straight-sided or eight-sided, from width to width.
    fn storey(&mut self, c: Colour, p: Vec2, [w, cap]: [f32; 2], [lo, hi]: [f32; 2], round: bool) {
        if round {
            let r = 0.5 * w / (PI / 8.).cos();
            let ring: Vec<_> = (0..8)
                .map(|k| p + Vec2::from_angle(PI * (k as f32 + 0.5) / 4.) * r)
                .collect();
            self.polygon(c, &ring, lo, hi);
            return;
        }
        self.taper(c, [p.x, p.y, w, w], lo, hi, [cap; 2]);
        if self.near() {
            // The middle of each face stands forward.
            let out = 0.08 * w;
            self.taper(
                c,
                [p.x, p.y, w + out, 0.56 * w],
                lo,
                hi,
                [cap + out, 0.56 * cap],
            );
            self.taper(
                c,
                [p.x, p.y, 0.56 * w, w + out],
                lo,
                hi,
                [0.56 * cap, cap + out],
            );
        }
    }

    /// Four doorways round a tower: jambs, a carved lintel and a leaf-shaped gable over each.
    fn blind_doors(&mut self, c: Colour, p: Vec2, [wide, high]: [f32; 2], lo: f32) {
        if !self.near() || high < 2. {
            return;
        }
        for k in 0..4 {
            let way = radial(k, 4);
            let at = p + way * 0.55 * wide;
            let size = |l: f32, d: f32| way.perp().abs() * l + way.abs() * d;
            let (w, h) = (0.26 * wide, 0.5 * high);
            let s = size(w, 0.05 * wide);
            self.block(SHADE, [at.x, at.y, s.x, s.y], lo, lo + h);
            for side in [-1., 1.] {
                let q = at + way.perp() * side * 0.6 * w;
                let s = size(0.2 * w, 0.09 * wide);
                self.block(c, [q.x, q.y, s.x, s.y], lo, lo + h);
            }
            let s = size(1.5 * w, 0.1 * wide);
            self.block(SANDSTONE, [at.x, at.y, s.x, s.y], lo + h, lo + 1.18 * h);
            if self.full() {
                let g = 0.42 * h;
                let leaf = [
                    Vec2::new(-0.85 * w, 0.),
                    Vec2::new(0.85 * w, 0.),
                    Vec2::new(0.6 * w, 0.6 * g),
                    Vec2::new(0., g),
                    Vec2::new(-0.6 * w, 0.6 * g),
                ];
                self.relief(c, point(at, lo + 1.18 * h), way, &leaf, 0.05 * wide);
            }
        }
    }

    /// A wall round `[x, z, l, w]`, `t` thick, with a gap `gate` wide in the middle of each side.
    fn enclosure(&mut self, c: Colour, at: [f32; 4], t: f32, y: [f32; 2], gate: f32) {
        self.room(c, at, t, y, [[gate, y[1] - y[0]]; 4]);
        if !self.full() {
            return;
        }
        // Its coping.
        let [x, z, l, w] = at;
        for side in [-1., 1.] {
            for half in [-1., 1.] {
                let u = 0.25 * (l + gate);
                let v = 0.25 * (w + gate);
                let (long, deep) = (0.5 * (l - gate), 0.5 * (w - gate));
                let over = [y[1], y[1] + 0.35];
                let (px, pz) = (x + half * u, z + side * 0.5 * (w - t));
                self.gabled(c, [px, pz, long, 1.4 * t], over);
                let (px, pz) = (x + side * 0.5 * (l - t), z + half * v);
                self.gabled(c, [px, pz, 1.4 * t, deep], over);
            }
        }
    }

    /// Low posts in a double row from `a` to `b`, `wide` apart, with a lotus bud on each.
    fn bud_posts(&mut self, [a, b]: [Vec2; 2], wide: f32, lo: f32, gap: f32) {
        let n = (a.distance(b) / gap / self.steps(1, 2, 5) as f32).round() as usize;
        let side = (b - a).normalize().perp() * 0.5 * wide;
        for i in 0..=n {
            for s in [-1., 1.] {
                let p = a.lerp(b, i as f32 / n as f32) + side * s;
                self.block(SANDSTONE, [p.x, p.y, 0.5, 0.5], lo, lo + 1.1);
                if self.near() {
                    self.taper(
                        SANDSTONE,
                        [p.x, p.y, 0.66, 0.66],
                        lo + 1.1,
                        lo + 1.8,
                        [0.05; 2],
                    );
                }
            }
        }
    }

    /// The seven-headed serpent that ends a stone rail, looking along `way`.
    fn naga(&mut self, p: Vec2, way: Vec2, lo: f32, h: f32) {
        let fan = [
            Vec2::new(-0.12 * h, 0.),
            Vec2::new(0.12 * h, 0.),
            Vec2::new(0.4 * h, 0.55 * h),
            Vec2::new(0.3 * h, 0.86 * h),
            Vec2::new(0., h),
            Vec2::new(-0.3 * h, 0.86 * h),
            Vec2::new(-0.4 * h, 0.55 * h),
        ];
        self.crest(SANDSTONE, point(p, lo), way, &fan, 0.2 * h);
        self.m.collide(point(p, lo + 0.5 * h), Vec3::splat(0.6 * h));
    }

    /// Forest trees taller than the ruins under them, over `[x, z, l, w]` where `lo` gives ground.
    pub(in crate::world) fn jungle(
        &mut self,
        at: [f32; 4],
        n: usize,
        lo: impl Fn(Vec2) -> Option<f32>,
    ) {
        let [x, z, l, w] = at;
        let trees: Vec<_> = (0..n)
            .filter_map(|i| {
                let p = Vec2::new(
                    x + l * (spread(i * 17 + 5) - 0.5),
                    z + w * (spread(i * 29 + 2) - 0.5),
                );
                lo(p).map(|lo| (i, p, lo - 0.3, 8. + 9. * spread(i * 7 + 1)))
            })
            .collect();
        let top = |t: &(usize, Vec2, f32, f32)| t.2 + t.3;
        // The highest stands at every distance, so that the outline doesn't change.
        let highest = trees.iter().max_by(|a, b| top(a).total_cmp(&top(b)));
        let highest = highest.map(|t| t.0);
        let drawn = self.steps(n, 2 * n / 3, n / 3);
        for (i, p, lo, h) in trees {
            if i < drawn || Some(i) == highest {
                self.tree(p, lo, h);
            }
        }
    }

    /// A flat carved gable or rail end that is seen from both sides, `deep` thick.
    pub(in crate::world) fn crest(
        &mut self,
        c: Colour,
        at: Vec3,
        out: Vec2,
        outline: &[Vec2],
        deep: f32,
    ) {
        self.relief(c, at, out, outline, 0.5 * deep);
        let back: Vec<_> = outline.iter().map(|p| Vec2::new(-p.x, p.y)).collect();
        self.relief(c, at, -out, &back, 0.5 * deep);
    }
}
