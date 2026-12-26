//! Siam and Vietnam: the royal temples of Ayutthaya, Sukhothai and Nakhon Si Thammarat, the
//! village of Ban Chiang, the stone citadel of the Ho, the bronze shrine on Yen Tu, and the
//! limestone of Ha Long, Trang An and Phong Nha, with two caves to fly through.
use super::greek::TIMBER;
use super::greek::order::spread;
use super::*;

mod ayutthaya;
mod ban_chiang;
mod citadel;
mod doong;
mod nakhon;
mod river_cave;
mod sea_stacks;
mod sukhothai;
mod yen_tu;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "wat-phra-si-sanphet" => ayutthaya::sanphet(s),
        "wat-chaiwatthanaram" => ayutthaya::chai(s),
        "sukhothai-wat-mahathat" => sukhothai::mahathat(s),
        "wat-phra-mahathat-nakhon" => nakhon::great_relic(s),
        "ban-chiang" => ban_chiang::village(s),
        "citadel-of-the-ho" => citadel::walls(s),
        "trang-an-hang-ca" => river_cave::ridge(s),
        "yen-tu-bronze-pagoda" => yen_tu::summit(s),
        "ha-long-fighting-cocks" => sea_stacks::cocks(s),
        "son-doong" => doong::cavern(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const BRICK: Colour = [168, 100, 72];
const WORN: Colour = [148, 112, 88];
const LIME: Colour = [238, 234, 222];
const STUCCO: Colour = [196, 184, 162];
const GOLD: Colour = [218, 174, 66];
const TILE: Colour = [172, 84, 52];
const RED: Colour = [150, 46, 40];
const SHADE: Colour = [44, 38, 34];
const TURF: Colour = [112, 138, 72];
const PATH: Colour = [190, 168, 134];
const WATER: Colour = [72, 112, 100];
const THATCH: Colour = [166, 138, 92];
/// The top of the ground each model lays, clear of the pad it stands on.
const LOW: f32 = 0.66;

/// The corners of a square `w` wide round `p` with its corners cut back in a step.
fn redent(p: Vec2, w: f32) -> Vec<Vec2> {
    let (a, b) = (0.5 * w, 0.34 * w);
    (0..4)
        .flat_map(|k| {
            let way = radial(k, 4);
            let side = way.perp();
            [
                p + way * a - side * b,
                p + way * a + side * b,
                p + way * b + side * b,
            ]
        })
        .collect()
}

impl Site<'_> {
    /// A bell-shaped chedi: moulded rings, the bell, a square throne and a ringed spire, all of it
    /// or only the lowest `share`.
    fn bell_chedi(
        &mut self,
        [c, tip]: [Colour; 2],
        p: Vec2,
        lo: f32,
        [r, h]: [f32; 2],
        share: f32,
    ) {
        let line = [
            (1., 0.),
            (1., 0.05),
            (0.92, 0.05),
            (0.92, 0.1),
            (0.84, 0.1),
            (0.84, 0.15),
            (0.76, 0.15),
            (0.76, 0.2),
            (0.72, 0.22),
            (0.6, 0.28),
            (0.54, 0.36),
            (0.46, 0.43),
            (0.3, 0.47),
            (0.2, 0.48),
        ];
        let mut part: Vec<_> = Vec::new();
        for (w, y) in line {
            if y > share {
                break;
            }
            part.push((w * r, lo + y * h));
        }
        let small = r < 4.5;
        let n = if small {
            self.steps(14, 9, 6)
        } else {
            self.steps(28, 16, 8)
        };
        self.post(c, p, &part, n);
        if share < 0.6 {
            return;
        }
        let w = 0.42 * r;
        self.block(c, [p.x, p.y, w, w], lo + 0.47 * h, lo + 0.54 * h);
        let top = share.min(0.9);
        // The spire is a stack of rings, each smaller.
        let mut spire = vec![(0.17 * r, lo + 0.54 * h)];
        let rings = if small {
            self.steps(6, 3, 1)
        } else {
            self.steps(16, 7, 1)
        };
        for k in 0..rings {
            let at = |t: f32| (0.2 - 0.15 * t) * r;
            let (a, b) = (k as f32 / rings as f32, (k as f32 + 0.6) / rings as f32);
            let y = |t: f32| lo + (0.55 + (top - 0.55) * t) * h;
            spire.extend([(at(a), y(a)), (at(b), y(b)), (0.8 * at(b), y(b))]);
        }
        self.post(
            c,
            p,
            &spire,
            if small {
                self.steps(8, 6, 4)
            } else {
                self.steps(14, 9, 6)
            },
        );
        if share > 0.95 {
            let end = [
                (0.05 * r, lo + 0.88 * h),
                (0.055 * r, lo + 0.91 * h),
                (0., lo + h),
            ];
            self.post(tip, p, &end, self.steps(10, 7, 5));
        }
    }

    /// A tower like an ear of corn: a cut-back square body with a door or niche in each face,
    /// under rings that draw in to a round head.
    fn prang(&mut self, [c, tip]: [Colour; 2], p: Vec2, lo: f32, [w, h]: [f32; 2], share: f32) {
        let body = 0.36;
        let n = self.steps(9, 6, 4);
        let wide = |t: f32| w * 0.78 * (1. - (t * 0.985).powf(2.6)).max(0.02).sqrt();
        let base: [(f32, f32, f32); 3] = [(1.18, 0., 0.05), (1.08, 0.05, 0.1), (0.92, 0.1, body)];
        for (k, a, b) in base {
            if a < share {
                let hi = lo + b.min(share) * h;
                self.polygon(c, &redent(p, k * w), lo + a * h, hi);
            }
        }
        for i in 0..n {
            let t = i as f32 / n as f32;
            let y = |t: f32| lo + (body + (0.95 - body) * t) * h;
            let next = (i as f32 + 1.) / n as f32;
            if y(t) >= lo + share * h {
                break;
            }
            let hi = y(next).min(lo + share * h);
            let k = wide(0.5 * (t + next));
            self.polygon(c, &redent(p, k), y(t), hi);
            if self.near() && hi == y(next) {
                let edge = y(next) - 0.18 * (y(next) - y(t));
                self.polygon(c, &redent(p, 1.07 * k), edge, y(next));
            }
        }
        if share > 0.95 {
            let end = [(0.03 * w, lo + 0.94 * h), (0., lo + h)];
            self.post(tip, p, &end, 5);
        }
        if !self.near() || share < 0.3 {
            return;
        }
        for k in 0..4 {
            let way = radial(k, 4);
            let at = p + way * 0.47 * w;
            let size = |l: f32, d: f32| way.perp().abs() * l + way.abs() * d;
            let (tall, y) = (0.15 * h, lo + 0.1 * h);
            let s = size(0.34 * w, 0.12 * w);
            self.block(c, [at.x, at.y, s.x, s.y], y, y + 1.15 * tall);
            let s = size(0.18 * w, 0.14 * w);
            self.block(SHADE, [at.x, at.y, s.x, s.y], y, y + 0.85 * tall);
            let leaf = [
                Vec2::new(-0.21 * w, 0.),
                Vec2::new(0.21 * w, 0.),
                Vec2::new(0., 0.8 * tall),
            ];
            let foot = point(p + way * 0.45 * w, y + 1.15 * tall);
            self.crest(c, foot, way, &leaf, 0.12 * w);
        }
    }

    /// A temple hall over `[x, z, l, w]`: white walls with slits of windows, a door at each end,
    /// and a tiled roof in two steps with horned gables.
    fn wat_hall(&mut self, tones: [Colour; 3], at: [f32; 4], lo: f32, [high, rise]: [f32; 2]) {
        let [wall, tile, trim] = tones;
        let [x, z, l, w] = at;
        let long = l > w;
        let (along, across) = if long { (l, w) } else { (w, l) };
        let (way, mid) = (if long { Vec2::X } else { Vec2::Y }, Vec2::new(x, z));
        let lay = |u: f32, a: f32, d: f32| {
            let p = mid + way * u;
            let size = way.abs() * a + way.perp().abs() * d;
            [p.x, p.y, size.x, size.y]
        };
        let base = lo + 0.12 * high;
        self.block(wall, lay(0., along, across), lo, base);
        let top = base + high;
        let door = [0.2 * across, 0.55 * high];
        let none = [0.; 2];
        let doors = if long {
            [door, door, none, none]
        } else {
            [none, none, door, door]
        };
        let t = (0.06 * across).max(0.4);
        self.room(
            wall,
            lay(0., along - 2., across - 2.4),
            t,
            [base, top],
            doors,
        );
        if self.near() {
            let n = (along / 4.5) as usize;
            for i in 1..n {
                for side in [-1., 1.] {
                    let q = way * along * (i as f32 / n as f32 - 0.5)
                        + way.perp() * side * 0.5 * (across - 2.36);
                    let p = mid + q;
                    let size = way.abs() * 0.7 + way.perp().abs() * 0.1;
                    let y = [base + 0.28 * high, base + 0.72 * high];
                    self.block(SHADE, [p.x, p.y, size.x, size.y], y[0], y[1]);
                }
            }
        }
        // Skirt and crown of the roof.
        let step = top + 0.34 * rise;
        let skirt = lay(0., along + 0.6, across + 0.8);
        let cap = lay(0., along + 0.6, 0.62 * across);
        self.taper(tile, skirt, top, step, [cap[2], cap[3]]);
        self.gabled(tile, lay(0., along - 1., 0.6 * across), [step, top + rise]);
        for side in [-1., 1.] {
            let half = 0.31 * across;
            let gable = [
                Vec2::new(-half, 0.),
                Vec2::new(half, 0.),
                Vec2::new(0.45 * half, 0.5 * rise),
                Vec2::new(0., 0.8 * rise),
                Vec2::new(-0.45 * half, 0.5 * rise),
            ];
            let p = mid + way * side * 0.5 * (along - 0.7);
            self.crest(trim, point(p, step), way * side, &gable, 0.4);
        }
    }

    /// What is left of a hall: its floor, two double rows of broken columns, and the Buddha at the
    /// far (`-x`) end if there is one.
    fn lost_hall(&mut self, c: Colour, at: [f32; 4], lo: f32, tall: f32, buddha: f32) {
        let [x, z, l, w] = at;
        let floor = lo + 0.9;
        self.block(BRICK, at, lo, floor);
        let n = (l / 5.).round() as usize;
        for i in 0..n {
            for (k, v) in [-0.36_f32, -0.2, 0.2, 0.36].into_iter().enumerate() {
                let r = 0.38 + 0.16 * (1. - (v.abs() - 0.2) * 6.);
                let share = 0.25 + 0.75 * spread(i * 7 + k * 3 + l as usize);
                let p = Vec2::new(x + l * ((i as f32 + 0.5) / n as f32 - 0.5), z + v * w);
                let line = [(r, floor), (r, floor + tall * share)];
                self.post(c, p, &line, self.steps(8, 6, 4));
            }
        }
        if buddha > 0. {
            let p = Vec2::new(x - 0.5 * l + 0.55 * buddha, z);
            let side = 0.95 * buddha;
            self.block(BRICK, [p.x, z, side, side], floor, floor + 0.9);
            self.seated(STUCCO, p, Vec2::X, floor + 0.9, buddha);
        }
    }

    /// A flat floor over the whole ground, `half` each way.
    fn ground(&mut self, c: Colour, half: Vec2) {
        self.block(c, [0., 0., 2. * half.x, 2. * half.y], 0., LOW);
    }

    /// The first `shown` of `trees` (place, foot and height), and always the one that reaches
    /// highest, so that the outline is the same from far off.
    fn scrub(&mut self, trees: &[(Vec2, f32, f32)], shown: usize) {
        let top = |t: &(Vec2, f32, f32)| t.1 + t.2;
        let highest = trees.iter().map(top).fold(0., f32::max);
        for (i, t) in trees.iter().enumerate() {
            if i < shown || top(t) == highest {
                self.tree(t.0, t.1, t.2);
            }
        }
    }

    /// Trees where `keep` lets them stand.
    fn grove(&mut self, half: Vec2, n: usize, keep: impl Fn(Vec2) -> bool) {
        let at = [0., 0., 1.88 * half.x, 1.88 * half.y];
        self.jungle(at, n, |p| keep(p).then_some(LOW));
    }
}
