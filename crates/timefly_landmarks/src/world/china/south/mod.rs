//! China's southern towns: a pavilion on a pond, round houses for a whole clan, towers against
//! bandits, a white village on a lake, a church front with nothing behind it, and rice up to the
//! clouds.
use super::*;

mod bagua;
mod hongcun;
mod kaiyuan;
mod kiln;
mod lijiang;
mod macao;
mod tangya;
mod terraces;
mod tulou;
mod wengji;
mod zili;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "deyue-pavilion" => lijiang::pool(s),
        "tianluokeng-tulou" => tulou::cluster(s),
        "zili-towers" => zili::village(s),
        "hongcun-south-lake" => hongcun::lake(s),
        "ruins-of-st-pauls" => macao::church(s),
        "bagua-mansion" => bagua::mansion(s),
        "kaiyuan-twin-pagodas" => kaiyuan::temple(s),
        "tangya-archway" => tangya::archway(s),
        "jingdezhen-imperial-kiln" => kiln::works(s),
        "duoyishu-terraces" => terraces::hillside(s),
        "wengji-village" => wengji::village(s),
        _ => return None,
    }
    Some(())
}

const POND: Colour = [84, 118, 104];
const WHITE: Colour = [232, 228, 216];
const SLATE: Colour = [78, 80, 82];
const STONE: Colour = [178, 172, 158];
const YARD: Colour = [170, 158, 134];
const PADDY: Colour = [118, 142, 70];

/// Whether `p` is inside `ring`.
fn inside(ring: &[Vec2], p: Vec2) -> bool {
    let mut odd = false;
    for (i, &a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            odd = !odd;
        }
    }
    odd
}

/// How far `p` is from the line round `ring`.
fn shore(ring: &[Vec2], p: Vec2) -> f32 {
    (0..ring.len())
        .map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
            p.distance(a.lerp(b, t))
        })
        .fold(f32::MAX, f32::min)
}

impl Site<'_> {
    /// A pond with a stone edge, its water at `level`.
    fn pond(&mut self, ring: &[Vec2], level: f32) {
        self.polygon(POND, ring, 0., level);
        for (i, &a) in ring.iter().enumerate() {
            let b = ring[(i + 1) % ring.len()];
            self.walling(STONE, [a, b], 0.5, [0., level + 0.38]);
        }
    }

    /// A wall from one point to another.
    pub(in crate::world) fn walling(
        &mut self,
        c: Colour,
        [a, b]: [Vec2; 2],
        thick: f32,
        [lo, hi]: [f32; 2],
    ) {
        let way = (b - a).normalize_or_zero();
        let side = way.perp() * 0.5 * thick;
        let end = way * 0.5 * thick;
        let ring = [
            a - end - side,
            b + end - side,
            b + end + side,
            a - end + side,
        ];
        self.polygon(c, &ring, lo, hi);
    }

    /// A humped stone bridge from `a` to `b`, `wide` across, over `arches` of which the middle
    /// one is the widest. Its ends stand on `lo`; its back is `rise` higher.
    fn humped_bridge(
        &mut self,
        c: Colour,
        [a, b]: [Vec2; 2],
        wide: f32,
        arches: usize,
        [lo, rise]: [f32; 2],
    ) {
        let long = a.distance(b);
        let way = (b - a) / long;
        let side = way.perp() * 0.5 * wide;
        let n = arches * self.steps(12, 8, 5);
        let deck = |t: f32| lo + 0.5 + rise * (PI * t).sin().max(0.);
        // Each arch is a half circle between piers a tenth of it wide.
        let under = |t: f32| {
            let u = t * arches as f32;
            let k = u.floor().min(arches as f32 - 1.);
            let v = 2. * (u - k) - 1.;
            let high = deck((k + 0.5) / arches as f32) - 0.9 - lo;
            lo - 0.4 + (high + 0.4) * (1. - (v / 0.86).powi(2)).max(0.).sqrt()
        };
        for i in 0..n {
            let [t, u] = [i, i + 1].map(|k| k as f32 / n as f32);
            let [p, q] = [t, u].map(|t| a + way * long * t);
            let top = [deck(t), deck(u)];
            // Just inside each slice, so that a pier's sides stand upright.
            let foot = [under(t + 1e-4), under(u - 1e-4)];
            let box_of = |s: Vec2| {
                [
                    point(p + s, top[0]),
                    point(q + s, top[1]),
                    point(q + s, foot[1]),
                    point(p + s, foot[0]),
                ]
            };
            let (l, r) = (box_of(-side), box_of(side));
            let part = self.m.part(c);
            face(part, &l, point(-side, 0.));
            face(part, &r, point(side, 0.));
            face(part, &[l[0], l[1], r[1], r[0]], Vec3::Y);
            face(part, &[l[3], l[2], r[2], r[3]], Vec3::NEG_Y);
            let low = foot[0].max(foot[1]);
            let high = top[0].max(top[1]);
            let span = (q - p).abs() + 2. * side.abs();
            self.m.collide(
                point(0.5 * (p + q), 0.5 * (low + high)),
                Vec3::new(span.x, high - low, span.y),
            );
            if self.near() {
                for s in [-side, side] {
                    let s = s * 0.95;
                    self.rod(
                        c,
                        point(p + s, top[0] + 0.9),
                        point(q + s, top[1] + 0.9),
                        0.09,
                    );
                    if i % 2 == 0 {
                        self.beam(c, point(p + s, top[0]), point(p + s, top[0] + 1.1), 0.12);
                    }
                }
            }
        }
    }

    /// A white house of Huizhou over `[x, z, l, w]`: a black roof between end walls that go up in
    /// steps like a horse's neck, and one door to `+z`.
    fn hui_house(&mut self, [x, z, l, w]: [f32; 4], lo: f32, h: f32) {
        let rise = 0.24 * w;
        self.block(WHITE, [x, z, l, w], lo - 0.6, lo + h);
        self.with_finish(Finish::RoofTile, |s| {
            s.taper(
                SLATE,
                [x, z, l - 0.6, w + 1.2],
                lo + h,
                lo + h + rise,
                [l - 0.6, 0.3],
            );
        });
        for side in [-1., 1.] {
            let u = x + side * 0.5 * l;
            for (deep, up) in [(1.04, 0.35), (0.62, 0.72), (0.26, 1.12)] {
                let top = lo + h + up * rise;
                self.block(WHITE, [u, z, 0.5, deep * w], lo + h - 0.3, top);
                self.block(SLATE, [u, z, 1., deep * w + 0.5], top, top + 0.3);
            }
        }
        if self.near() {
            let front = z + 0.5 * w;
            self.block(SHADE, [x, front + 0.03, 1.5, 0.12], lo, lo + 2.4);
            self.block(STONE, [x, front + 0.12, 2.6, 0.3], lo + 2.6, lo + 3.);
            self.block(SLATE, [x, front + 0.3, 3., 0.8], lo + 3.2, lo + 3.5);
            for k in 0..(l / 5.) as usize {
                let u = x + 5. * (k as f32 + 0.5) - 0.5 * l;
                self.block(
                    SHADE,
                    [u, front + 0.03, 0.6, 0.1],
                    lo + 0.7 * h,
                    lo + 0.7 * h + 0.7,
                );
            }
        }
    }

    /// `n` round-headed trees over `half`, where `keep` has room for them, on `lo`.
    pub(in crate::world) fn trees(
        &mut self,
        half: Vec2,
        n: usize,
        lo: f32,
        keep: impl Fn(Vec2) -> bool,
    ) {
        let height = |i: usize| 6. + 5. * spread(i * 3 + 1);
        let place =
            |i: usize| 2. * half * (Vec2::new(spread(i * 17 + 5), spread(i * 29 + 11)) - 0.5);
        let all: Vec<_> = (0..n).filter(|&i| keep(place(i))).collect();
        // The highest stands at every distance.
        let highest = all.iter().map(|&i| height(i)).fold(0., f32::max);
        let shown = self.steps(n, 2 * n / 3, n / 3);
        for i in all {
            if i < shown || height(i) == highest {
                self.tree(place(i), lo - 0.1, height(i));
            }
        }
    }
}
