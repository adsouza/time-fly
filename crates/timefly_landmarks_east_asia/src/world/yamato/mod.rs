//! Japan's shrines, temples and first villages: a red shrine that the tide comes in under, the
//! oldest wooden buildings there are, a shogun's tomb with sleeping cats and wise monkeys, a room
//! made of gold, a waterfall that is a god, a grave of thirty stones, the shrine on the shore of
//! an island nobody may land on, the red castle of Ryukyu, and a tower from before there was rice.
use super::china::eased;
use super::greek::order::spread;
use super::japan::roof::{self, Cover};
use super::*;

mod asuka;
mod golden_hall;
mod horyuji;
mod itsukushima;
mod jomon;
pub(in crate::world) mod meiji;
mod munakata;
mod nachi;
mod nikko;
mod shuri;
mod tiered;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "itsukushima-shrine" => itsukushima::shrine(s),
        "horyuji" => horyuji::temple(s),
        "nikko-toshogu" => nikko::toshogu(s),
        "chusonji-konjikido" => golden_hall::konjikido(s),
        "nachi-falls" => nachi::falls(s),
        "ishibutai-kofun" => asuka::ishibutai(s),
        "munakata-hetsumiya" => munakata::hetsumiya(s),
        "shuri-castle" => shuri::castle(s),
        "sannai-maruyama" => jomon::village(s),
        _ => return meiji::build(s, id),
    }
    s.m.one_finish_a_colour();
    Some(())
}

const VERMILION: Colour = [196, 76, 48];
const LIME: Colour = [234, 230, 218];
const BARK: Colour = [116, 98, 80];
const TILE: Colour = [104, 108, 110];
const WOOD: Colour = [122, 94, 68];
const SHADE: Colour = [50, 42, 38];
const GRANITE: Colour = [176, 170, 156];
const GRAVEL: Colour = [204, 196, 174];
const GILT: Colour = [222, 180, 78];
const CEDAR: Colour = [52, 78, 50];
const TRUNK: Colour = [112, 84, 62];
/// The top of the ground each model lays, clear of the pad it stands on.
const LOW: f32 = 0.66;

/// What a building is made of.
#[derive(Clone, Copy)]
struct Style {
    post: Colour,
    wall: Colour,
    roof: Colour,
    /// What is on the roof: tiles, or layers of bark.
    laid: Finish,
    /// The gable's face and its boards.
    gable: Colour,
    trim: Colour,
}

/// Red posts, white walls and a roof of cypress bark.
const SHRINE: Style = Style {
    post: VERMILION,
    wall: LIME,
    roof: BARK,
    laid: Finish::Matte,
    gable: VERMILION,
    trim: [142, 120, 94],
};
/// Bare old wood, white plaster and grey tiles.
const TEMPLE: Style = Style {
    post: WOOD,
    wall: LIME,
    roof: TILE,
    laid: Finish::RoofTile,
    gable: LIME,
    trim: WOOD,
};

impl Site<'_> {
    /// A hip-and-gable roof over walls of `[x, z, l, w]`, its eaves `over` out at `y`, `rise`
    /// high, its ridge along the longer side.
    fn irimoya(&mut self, st: Style, [x, z, l, w]: [f32; 4], y: f32, [over, rise]: [f32; 2]) {
        let (size, turn) = if l >= w {
            (Vec2::new(l, w), 0.)
        } else {
            (Vec2::new(w, l), 0.5 * PI)
        };
        let cover = self.cover(st);
        self.placed(Vec2::new(x, z), turn, |s| {
            roof::hip_and_gable(&mut s.m, cover, size, y, over, y + rise);
            let whole = size + 2. * over;
            for (long, deep, lo, hi) in [
                (1., 1., 0., 0.2),
                (0.93, 0.78, 0.2, 0.42),
                (0.86, 0.42, 0.42, 0.72),
                (0.86, 0.18, 0.72, 1.),
            ] {
                s.m.collide(
                    Vec3::new(0., y + 0.5 * (lo + hi) * rise, 0.),
                    Vec3::new(whole.x * long, (hi - lo) * rise, whole.y * deep),
                );
            }
        });
    }

    /// A hipped roof about `p`: `half` its eaves' half sizes, `ridge` the half length of its ridge
    /// along `x` (0 for a pyramid).
    fn hosho(&mut self, st: Style, p: Vec2, half: Vec2, ridge: f32, [y, rise]: [f32; 2]) {
        let cover = self.cover(st);
        self.placed(p, 0., |s| {
            let top = Vec2::new(ridge + 0.12, 0.12);
            roof::skirt(&mut s.m, cover, half, y, top, y + rise);
            for (t, lo, hi) in [(0., 0., 0.2), (0.4, 0.2, 0.45), (0.7, 0.45, 1.)] {
                let size = 2. * half.lerp(top, t);
                s.m.collide(
                    Vec3::Y * (y + 0.5 * (lo + hi) * rise),
                    Vec3::new(size.x, (hi - lo) * rise, size.y),
                );
            }
        });
    }

    fn cover(&self, st: Style) -> Cover {
        Cover {
            tile: st.roof,
            gable: st.gable,
            trim: st.trim,
            laid: st.laid,
            lod: self.lod,
        }
    }

    /// A shrine's roof over `[x, z, l]`: a gable whose slopes sag, from `back` behind the ridge
    /// (toward `-z`) to `front` before it.
    fn nagare(
        &mut self,
        st: Style,
        [x, z, l]: [f32; 3],
        [back, front]: [f32; 2],
        [y, rise]: [f32; 2],
    ) {
        let n = self.steps(5, 3, 1);
        // Height against how far down the slope: steep at the ridge, nearly flat at the eaves.
        let at = |t: f32| rise * (1. - t) * (1. - 0.42 * t);
        let mut line = Vec::new();
        for k in 0..=n {
            let t = 1. - k as f32 / n as f32;
            line.push(Vec2::new(-back * t, at(t)));
        }
        for k in 1..=n {
            let t = k as f32 / n as f32;
            line.push(Vec2::new(front * t, at(t)));
        }
        let thick = 0.35;
        let under: Vec<Vec2> = line.iter().rev().map(|p| *p - Vec2::Y * thick).collect();
        line.extend(under);
        let line: Vec<Vec2> = line.into_iter().rev().collect();
        self.with_finish(st.laid, |s| {
            s.pierced(st.roof, Vec3::new(x, y, z), Vec2::Y, &line, l);
        });
        self.block(
            st.trim,
            [x, z, l + 0.3, 0.7],
            y + rise - 0.2,
            y + rise + 0.45,
        );
        if self.near() {
            // The forked ends of the ridge, and the logs across it.
            for side in [-1., 1.] {
                let end = Vec3::new(x + side * (0.5 * l - 0.4), y + rise - 0.1, z);
                for v in [-1., 1.] {
                    self.rod(st.post, end, end + Vec3::new(0., 1.7, v * 1.1), 0.11);
                }
            }
        }
        for k in 0..3 {
            let [a, b] = [k, k + 1].map(|k| k as f32 / 3.);
            let (hi, lo) = (at(a), at(b));
            let mid = 0.5 * b * (front - back);
            self.m.collide(
                Vec3::new(x, y + 0.5 * (lo + hi), z + mid),
                Vec3::new(l, hi - lo + 0.3, b * (front + back)),
            );
        }
    }

    /// A closed room over `[x, z, l, w]`: plaster between posts, doors along its front (`+z`).
    fn shut_room(&mut self, st: Style, [x, z, l, w]: [f32; 4], [lo, hi]: [f32; 2], bays: usize) {
        self.block(st.wall, [x, z, l, w], lo, hi);
        let tall = hi - lo;
        for y in [lo, hi - 0.12 * tall] {
            let h = if y == lo { 0.1 } else { 0.12 } * tall;
            self.block(st.post, [x, z, l + 0.24, w + 0.24], y, y + h);
        }
        if !self.near() {
            return;
        }
        let deep = ((w * bays as f32 / l).round() as usize).max(1);
        for (n, long, across, turned) in [(bays, l, w, false), (deep, w, l, true)] {
            for i in 0..=n {
                let u = (long - 0.1) * (i as f32 / n as f32 - 0.5);
                for v in [-1., 1.] {
                    let v = v * 0.5 * across;
                    let (px, pz) = if turned { (v, u) } else { (u, v) };
                    self.block(st.post, [x + px, z + pz, 0.42, 0.42], lo, hi);
                }
            }
        }
        for i in 0..bays {
            let u = l * ((i as f32 + 0.5) / bays as f32 - 0.5);
            let door = [x + u, z + 0.5 * w, 0.72 * l / bays as f32, 0.2];
            self.block(st.post, door, lo, lo + 0.78 * tall);
        }
    }

    /// Rows of posts round `[x, z, l, w]`, with a beam on top of them: a hall with no walls.
    fn posts(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        [lo, hi]: [f32; 2],
        [n, k]: [usize; 2],
        thick: f32,
    ) {
        for i in 0..=n {
            for j in 0..=k {
                if (1..n).contains(&i) && (1..k).contains(&j) {
                    continue;
                }
                let u = l * (i as f32 / n as f32 - 0.5);
                let v = w * (j as f32 / k as f32 - 0.5);
                self.block(c, [x + u, z + v, thick, thick], lo, hi);
            }
        }
        for v in [-1., 1.] {
            self.block(
                c,
                [x, z + v * 0.5 * w, l + thick, 0.8 * thick],
                hi - 0.4,
                hi,
            );
            self.block(
                c,
                [x + v * 0.5 * l, z, 0.8 * thick, w + thick],
                hi - 0.4,
                hi,
            );
        }
    }

    /// A covered way from `a` to `b`, `wide` across, its floor at `lo` and its posts `tall`. The
    /// side to the left of the way (looking from `a` to `b`) is a wall of slats if `slats` is so.
    fn covered_way(
        &mut self,
        st: Style,
        [a, b]: [Vec2; 2],
        wide: f32,
        [lo, tall]: [f32; 2],
        slats: bool,
    ) {
        let long = a.distance(b);
        self.placed(0.5 * (a + b), (b - a).to_angle(), |s| {
            let apart = [3., 4.5, 9.][s.steps(0, 1, 2)];
            let n = (long / apart).round().max(1.) as usize;
            let hi = lo + tall;
            for i in 0..=n {
                let u = (long - 0.4) * (i as f32 / n as f32 - 0.5);
                for v in [-1., 1.] {
                    s.block(st.post, [u, v * 0.42 * wide, 0.32, 0.32], lo - 0.1, hi);
                }
            }
            if slats {
                let wall = [0., -0.42 * wide, long, 0.16];
                s.block(st.wall, wall, lo - 0.1, lo + 0.3 * tall);
                s.block(st.wall, wall, lo + 0.8 * tall, hi);
                s.block(
                    st.post,
                    [0., wall[1], long, 0.08],
                    lo + 0.3 * tall,
                    lo + 0.8 * tall,
                );
            }
            s.block(st.post, [0., 0., long, 0.94 * wide], hi - 0.15, hi + 0.12);
            s.with_finish(st.laid, |s| {
                s.taper(
                    st.roof,
                    [0., 0., long + 0.8, wide + 1.3],
                    hi + 0.1,
                    hi + 0.36 * wide,
                    [long + 0.8, 0.35],
                );
            });
        });
    }

    /// The gate of a shrine across `+z`: two leaning posts, a beam through them, and one on top
    /// whose ends turn up. `cap` is the colour of the very top.
    fn torii(&mut self, [c, cap]: [Colour; 2], wide: f32, [lo, high]: [f32; 2]) {
        let r = 0.034 * wide;
        let n = self.steps(12, 8, 5);
        for side in [-1., 1.] {
            let foot = Vec3::new(side * 0.5 * wide, lo, 0.);
            let head = Vec3::new(side * 0.46 * wide, lo + 0.86 * high, 0.);
            for k in 0..4 {
                let [a, b] = [k, k + 1].map(|k| foot.lerp(head, k as f32 / 4.));
                let line = [(r, a.y), (r, b.y)];
                self.post(c, 0.5 * (a + b).xz(), &line, n);
            }
        }
        let beam = 0.62 * high;
        self.block(
            c,
            [0., 0., 1.24 * wide, 0.9 * r],
            lo + beam,
            lo + beam + 0.075 * high,
        );
        self.block(
            c,
            [0., 0., 0.07 * wide, 0.7 * r],
            lo + beam + 0.07 * high,
            lo + 0.88 * high,
        );
        let half = 0.7 * wide;
        let m = self.steps(6, 4, 2);
        for (from, to, deep, c, long) in [
            (0.84, 0.92, 1.9 * r, c, 0.94),
            (0.92, 0.965, 2.6 * r, cap, 1.),
        ] {
            let up = |x: f32| 0.035 * high * (x / half).powi(2);
            let mut line = Vec::new();
            for k in 0..=2 * m {
                let x = long * half * (k as f32 / m as f32 - 1.);
                line.push(Vec2::new(x, from * high + up(x)));
            }
            for k in (0..=2 * m).rev() {
                let x = (long + 0.02) * half * (k as f32 / m as f32 - 1.);
                line.push(Vec2::new(x, to * high + up(x)));
            }
            self.pierced(c, Vec3::new(0., lo, 0.), Vec2::X, &line, deep);
            let mid = lo + 0.5 * (from + to) * high;
            let size = Vec3::new(2. * half * long, (to - from) * high, deep);
            self.m.collide(Vec3::new(0., mid, 0.), size);
        }
    }

    /// Japanese cedars `[low, high]` tall over `half`, where `lo` gives them ground. The highest
    /// stands at every distance.
    fn cedars(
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
                self.cedar(p, y, h, i);
            }
        }
    }

    /// A bare trunk and a tall narrow crown.
    fn cedar(&mut self, p: Vec2, lo: f32, h: f32, seed: usize) {
        let n = self.steps(7, 5, 4);
        self.post(TRUNK, p, &[(0.022 * h, lo), (0.014 * h, lo + 0.5 * h)], n);
        let r = h * (0.13 + 0.03 * spread(seed * 3));
        let leaves = [CEDAR, [62, 90, 54], [46, 70, 48]][seed % 3];
        let crown = [
            (0.4 * r, lo + 0.26 * h),
            (r, lo + 0.36 * h),
            (0.78 * r, lo + 0.62 * h),
            (0.42 * r, lo + 0.84 * h),
            (0., lo + h),
        ];
        self.post(leaves, p, &crown, n);
    }

    /// A stone lantern as tall as a person.
    fn stone_lantern(&mut self, p: Vec2, lo: f32, h: f32) {
        let line = [
            (0.2 * h, lo - 0.1),
            (0.07 * h, lo + 0.12 * h),
            (0.07 * h, lo + 0.52 * h),
            (0.17 * h, lo + 0.6 * h),
            (0.13 * h, lo + 0.78 * h),
            (0.26 * h, lo + 0.8 * h),
            (0., lo + h),
        ];
        self.post(GRANITE, p, &line, self.steps(6, 5, 4));
    }

    /// A rough stone, `half` its sizes, with its corners knocked off.
    fn megalith(&mut self, c: Colour, at: Vec3, half: Vec3, seed: usize) {
        let n = self.steps(10, 8, 6);
        let ring = |k: usize| -> Vec<Vec3> {
            let (share, y): (f32, f32) = [(0.86, -1.), (1., -0.45), (0.98, 0.4), (0.72, 1.)][k];
            (0..n)
                .map(|i| {
                    let way = radial(2 * i + 1, 2 * n);
                    // A box with round corners, then knocked about.
                    let box_ = way / way.x.abs().max(way.y.abs()).powf(0.75);
                    let r = share * (0.88 + 0.12 * spread(seed * 17 + i * 5 + k * 3));
                    let dip = 0.14 * (spread(seed * 7 + i * 3 + k) - 0.5) * y.abs();
                    let q = box_ * r * half.xz();
                    at + point(q, half.y * (y + dip))
                })
                .collect()
        };
        for k in 0..3 {
            let (a, b) = (ring(k), ring(k + 1));
            for i in 0..n {
                let j = (i + 1) % n;
                let out = a[i] + a[j] - 2. * at;
                for t in [[a[i], a[j], b[j]], [a[i], b[j], b[i]]] {
                    face(self.m.part(c), &t, point(out.xz(), 0.1));
                }
            }
        }
        let (foot, top) = (ring(0), ring(3));
        for i in 1..n - 1 {
            face(self.m.part(c), &[top[0], top[i], top[i + 1]], Vec3::Y);
            face(
                self.m.part(c),
                &[foot[0], foot[i], foot[i + 1]],
                Vec3::NEG_Y,
            );
        }
        self.m.collide(at, 2. * half * Vec3::new(0.92, 0.94, 0.92));
    }
}
