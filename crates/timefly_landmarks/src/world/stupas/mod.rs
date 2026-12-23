//! Buddhist India and its neighbours: the stupas of Sanchi and Sarnath, the temple at Bodh Gaya,
//! the caves of Ajanta, the monasteries of Nalanda and Paharpur, Lumbini, and three later places
//! near them: the burial mounds of Charaideo, Tagore's glass hall and the mosque of Bagerhat.
use super::greek::TIMBER;
use super::greek::order::spread;
use super::maya::Plan;
use super::persia::LEAF;
use super::*;

mod ajanta;
mod bagerhat;
mod bodhgaya;
mod lumbini;
mod moidams;
mod nalanda;
mod paharpur;
mod sanchi;
mod santiniketan;
mod sarnath;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "sanchi-great-stupa" => sanchi::hilltop(s),
        "bodh-gaya-mahabodhi" => bodhgaya::temple(s),
        "sarnath-dhamek" => sarnath::park(s),
        "nalanda" => nalanda::town(s),
        "ajanta-caves" => ajanta::gorge(s),
        "lumbini-maya-devi" => lumbini::garden(s),
        "paharpur-somapura" => paharpur::monastery(s),
        "charaideo-moidams" => moidams::field(s),
        "santiniketan-glass-hall" => santiniketan::ashram(s),
        "bagerhat-sixty-dome" => bagerhat::mosque(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const LIME: Colour = [234, 228, 212];
const SAND: Colour = [204, 178, 138];
const BRICK: Colour = [166, 98, 72];
/// Brick under centuries of moss and rain.
const OLD_BRICK: Colour = [142, 96, 76];
const SHADE: Colour = [44, 36, 32];
const GOLD: Colour = [214, 172, 72];
const TURF: Colour = [112, 136, 74];
const POOL: Colour = [70, 118, 116];

impl Site<'_> {
    /// A mast of parasols, one over another, `r` out at the lowest.
    fn parasols(&mut self, p: Vec2, y: f32, r: f32, count: usize) {
        let tall = 0.6 * r * (count as f32 + 0.6);
        self.beam(SAND, point(p, y), point(p, y + tall), 0.07 * r);
        let n = self.steps(14, 8, 5);
        for i in 0..count {
            let lo = y + 0.6 * r * (i as f32 + 0.6);
            let wide = r * (1. - 0.55 * i as f32 / count as f32);
            self.post(SAND, p, &[(wide, lo), (0.12 * wide, lo + 0.2 * r)], n);
        }
    }

    /// A seated Buddha looking along `way`, `h` high.
    pub(super) fn seated(&mut self, c: Colour, p: Vec2, way: Vec2, lo: f32, h: f32) {
        self.placed(p, way.to_angle(), |s| {
            s.taper(
                c,
                [0.06 * h, 0., 0.56 * h, 0.86 * h],
                lo,
                lo + 0.22 * h,
                [0.42 * h, 0.66 * h],
            );
            s.taper(
                c,
                [-0.05 * h, 0., 0.3 * h, 0.44 * h],
                lo + 0.22 * h,
                lo + 0.7 * h,
                [0.22 * h, 0.5 * h],
            );
            let n = s.steps(10, 6, 4);
            let head = [
                (0.07 * h, lo + 0.7 * h),
                (0.12 * h, lo + 0.8 * h),
                (0.1 * h, lo + 0.91 * h),
                (0.05 * h, lo + 0.95 * h),
                (0., lo + h),
            ];
            s.post(c, Vec2::new(-0.03 * h, 0.), &head, n);
            if s.full() {
                for side in [-1., 1.] {
                    let shoulder = Vec3::new(-0.04 * h, lo + 0.66 * h, side * 0.25 * h);
                    let elbow = Vec3::new(0.04 * h, lo + 0.36 * h, side * 0.31 * h);
                    let hand = Vec3::new(0.2 * h, lo + 0.26 * h, side * 0.08 * h);
                    s.rod(c, shoulder, elbow, 0.055 * h);
                    s.rod(c, elbow, hand, 0.045 * h);
                }
            }
        });
    }

    /// A spreading fig tree with several crowns.
    fn great_fig(&mut self, p: Vec2, lo: f32, h: f32) {
        let trunk = [(0.09 * h, lo), (0.05 * h, lo + 0.45 * h)];
        self.post(TIMBER, p, &trunk, self.steps(8, 6, 4));
        for i in 0..self.steps(7, 5, 3) {
            let way = Vec2::from_angle(2.4 * i as f32);
            let q = p + way * h * (0.1 + 0.2 * (i % 3) as f32);
            let y = lo + h * (0.42 + 0.08 * ((i * 2) % 3) as f32);
            let r = h * (0.24 - 0.02 * (i % 3) as f32);
            if self.full() {
                self.rod(
                    TIMBER,
                    point(p, lo + 0.3 * h),
                    point(q, y + 0.5 * r),
                    0.02 * h,
                );
            }
            let crown = [
                (0.35 * r, y),
                (r, y + 0.6 * r),
                (0.8 * r, y + 1.2 * r),
                (0., y + 1.7 * r),
            ];
            self.post(LEAF, q, &crown, self.steps(9, 7, 5));
        }
    }

    /// A round fence of uprights and three rails about `p`, open for `gap` radians at each of the
    /// `ways`, which run in order round the circle.
    fn round_rail(&mut self, c: Colour, p: Vec2, [r, h]: [f32; 2], lo: f32, open: (&[f32], f32)) {
        let (ways, gap) = open;
        for (i, &from) in ways.iter().enumerate() {
            let to = if i + 1 < ways.len() {
                ways[i + 1]
            } else {
                ways[0] + TAU
            };
            let [a, b] = [from + 0.5 * gap, to - 0.5 * gap];
            let long = (b - a) * r;
            let n = self.steps(12, 7, 4);
            if !self.near() {
                self.arc(c, p, [r - 0.15, 0.3], [a, b], n, [lo, lo + h]);
                continue;
            }
            for k in 0..3 {
                let y = lo + h * (0.2 + 0.24 * k as f32);
                self.arc(c, p, [r - 0.08, 0.16], [a, b], n, [y, y + 0.13 * h]);
            }
            self.arc(c, p, [r - 0.2, 0.4], [a, b], n, [lo + 0.87 * h, lo + h]);
            let posts = (long / (if self.full() { 1.3 } else { 3. })) as usize;
            for k in 0..=posts {
                let way = Vec2::from_angle(a + (b - a) * k as f32 / posts as f32);
                let at = p + way * r;
                self.block(c, [at.x, at.y, 0.34, 0.34], lo, lo + 0.87 * h);
            }
        }
    }
}
