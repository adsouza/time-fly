//! Shared world-site builder (`Site`), palette constants, and cross-region helpers.

pub use crate::castles::{self, Colour, PALE, RED, STONE, TILE, WHITE};
pub use crate::models::{Finish, Lod, Model};
pub use crate::parts::{face, prism, prism_colliders, wire};
pub use crate::prelude::*;
pub use std::f32::consts::{PI, TAU};

pub mod anatolia;
pub mod east_asia;
pub mod facade;
pub mod falls;
pub mod france_range;
pub mod greek;
pub mod historic;
pub mod italy;
pub mod japan_roof;
pub mod jordan;
pub mod knights;
pub mod levant;
pub mod limbs;
pub mod masonry;
pub mod maya;
pub mod mining;
pub mod parks;
pub mod persia;
pub mod rain_forest;
pub mod shared_site;
pub mod stations;

pub const GLASS: Colour = [61, 109, 129];
pub const METAL: Colour = [172, 186, 192];
pub const DARK: Colour = [49, 53, 55];
pub const GRASS: Colour = [114, 146, 76];
pub const WATER: Colour = [52, 117, 131];
pub const BRICK: Colour = [165, 89, 57];

/// A crossing's part whose foot is this low (m) or lower is one of its foundations.
pub const FOUNDED_BELOW_M: f32 = -3.0;

pub struct Site<'a> {
    pub m: Model,
    pub lod: Lod,
    pub phase: Option<&'a str>,
    /// Whether it stands in a river: what is founded under the water's level goes on down to the
    /// bed (`crate::RIVER_FOOTING_M`), where the nymph swims round it.
    pub founded: bool,
}

impl<'a> Site<'a> {
    pub fn new(lod: Lod, phase: Option<&'a str>, founded: bool) -> Self {
        Self {
            m: Model::default(),
            lod,
            phase,
            founded,
        }
    }
}

/// The plain shapes of a `Site` in the finish that a model's own `finish_of` gives their colour.
#[macro_export]
macro_rules! finished {
    ($finish_of:ident: $($shape:ident)+) => {
        $($crate::finished!(@$shape $finish_of);)+
    };
    (@block_t $finish_of:ident) => {
        fn block_t(s: &mut Site, c: Colour, rect: [f32; 4], lo: f32, hi: f32) {
            s.with_finish($finish_of(c), |s| s.block(c, rect, lo, hi));
        }
    };
    (@taper_t $finish_of:ident) => {
        fn taper_t(s: &mut Site, c: Colour, rect: [f32; 4], lo: f32, hi: f32, cap: [f32; 2]) {
            s.with_finish($finish_of(c), |s| s.taper(c, rect, lo, hi, cap));
        }
    };
    (@round_t $finish_of:ident) => {
        fn round_t(s: &mut Site, c: Colour, centre: [f32; 2], profile: &[(f32, f32)], sides: usize) {
            s.with_finish($finish_of(c), |s| {
                castles::round(&mut s.m, c, centre.into(), profile, sides);
            });
        }
    };
    (@turn_t $finish_of:ident) => {
        fn turn_t(s: &mut Site, c: Colour, centre: [f32; 2], profile: &[(f32, f32)]) {
            s.with_finish($finish_of(c), |s| s.turn(c, centre, profile));
        }
    };
    (@ring_t $finish_of:ident) => {
        fn ring_t(s: &mut Site, c: Colour, centre: [f32; 2], radii: [f32; 2], lo: f32, hi: f32) {
            s.with_finish($finish_of(c), |s| s.ring(c, centre.into(), radii, lo, hi));
        }
    };
    (@beam_t $finish_of:ident) => {
        fn beam_t(s: &mut Site, c: Colour, a: Vec3, b: Vec3, r: f32) {
            s.with_finish($finish_of(c), |s| s.beam(c, a, b, r));
        }
    };
    (@polygon_t $finish_of:ident) => {
        fn polygon_t(s: &mut Site, c: Colour, outline: &[Vec2], lo: f32, hi: f32) {
            s.with_finish($finish_of(c), |s| s.polygon(c, outline, lo, hi));
        }
    };
    (@roundel_t $finish_of:ident) => {
        fn roundel_t(s: &mut Site, c: Colour, p: [f32; 2], profile: &[(f32, f32)]) {
            s.with_finish($finish_of(c), |s| s.roundel(c, p, profile));
        }
    };
    (@rod_t $finish_of:ident) => {
        fn rod_t(s: &mut Site, c: Colour, a: Vec3, b: Vec3, r: f32) {
            s.with_finish($finish_of(c), |s| s.rod(c, a, b, r));
        }
    };
}

pub fn point(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}
pub fn radial(i: usize, n: usize) -> Vec2 {
    Vec2::from_angle(TAU * i as f32 / n as f32)
}

impl Site<'_> {
    pub fn with_finish(&mut self, finish: Finish, f: impl FnOnce(&mut Self)) {
        let previous = self.m.set_finish(finish);
        f(self);
        self.m.set_finish(previous);
    }
    pub fn full(&self) -> bool {
        self.lod == Lod::Full
    }
    pub fn near(&self) -> bool {
        self.lod != Lod::Far
    }
    pub fn steps(&self, full: usize, mid: usize, far: usize) -> usize {
        match self.lod {
            Lod::Full => full,
            Lod::Mid => mid,
            Lod::Far => far,
        }
    }
    pub fn block(&mut self, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, hi: f32) {
        let lo = self.foot(lo);
        castles::block(&mut self.m, c, Vec2::new(x, z), lo, hi, Vec2::new(l, w));
    }
    /// How far down a straight-sided part whose foot is at `lo` goes.
    pub fn foot(&self, lo: f32) -> f32 {
        if self.founded && lo <= FOUNDED_BELOW_M {
            -crate::RIVER_FOOTING_M
        } else {
            lo
        }
    }
    pub fn taper(&mut self, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, hi: f32, cap: [f32; 2]) {
        let foot = self.foot(lo);
        if foot < lo {
            // Straight down from where the batter ends, so nothing above changes.
            self.block(c, [x, z, l, w], foot, lo);
        }
        castles::taper(
            &mut self.m,
            c,
            Vec2::new(x, z),
            lo,
            hi,
            Vec2::new(l, w),
            cap.into(),
        );
    }
    pub fn turn(&mut self, c: Colour, p: [f32; 2], profile: &[(f32, f32)]) {
        let n = self.steps(32, 16, 8);
        castles::round(&mut self.m, c, p.into(), profile, n)
    }
    pub fn polygon(&mut self, c: Colour, outline: &[Vec2], lo: f32, hi: f32) {
        let lo = self.foot(lo);
        prism(self.m.part(c), outline, lo, hi, true);
        prism_colliders(&mut self.m, outline, lo, hi);
    }
    /// A wall from one point to another.
    pub fn walling(&mut self, c: Colour, [a, b]: [Vec2; 2], thick: f32, [lo, hi]: [f32; 2]) {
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
    /// A straight wall of any bearing.
    pub fn strip(&mut self, c: Colour, [a, b]: [Vec2; 2], y: [f32; 2], thick: f32) {
        let side = (b - a).normalize().perp() * 0.5 * thick;
        self.polygon(c, &[a + side, b + side, b - side, a - side], y[0], y[1]);
    }
    /// Upright teeth from `a` to `b` on a wall's top, each `size` wide, high and thick.
    pub fn merlons(&mut self, c: Colour, [a, b]: [Vec2; 2], y: f32, gap: f32, size: [f32; 3]) {
        let way = (b - a).normalize();
        let long = a.distance(b);
        let n = ((long / gap) as usize).max(1);
        if !self.near() {
            self.strip(c, [a, b], [y, y + 0.6 * size[1]], size[2]);
            return;
        }
        for i in 0..n {
            let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
            let half = way * 0.5 * size[0];
            self.strip(c, [p - half, p + half], [y, y + size[1]], size[2]);
        }
    }
    /// A pointed arch of shadow lying on a wall that looks along `out`, its foot at `at`.
    pub fn niche(&mut self, c: Colour, at: Vec3, out: Vec2, [w, h]: [f32; 2]) {
        let line = anatolia::arch(w, h, true, self.steps(4, 2, 1));
        self.relief(c, at, out, &line, 0.12);
    }
    pub fn rod(&mut self, c: Colour, a: Vec3, b: Vec3, r: f32) {
        if self.full() && r >= 0.5 {
            self.m.part(c).prism(a, b, r)
        } else {
            wire(self.m.part(c), a, b, r)
        }
    }
    // Keep space between supports flyable. Subdivide on the second longest
    // axis so a vertical mast costs one collider even at several hundred metres.
    pub fn beam(&mut self, c: Colour, a: Vec3, b: Vec3, r: f32) {
        self.rod(c, a, b, r);
        let mut span = (b - a).abs().to_array();
        span.sort_by(f32::total_cmp);
        let n = (span[1] / (2. * r).max(2.)).ceil().clamp(1., 32.) as usize;
        let step = (b - a) / n as f32;
        for i in 0..n {
            self.m.collide(
                a + step * (i as f32 + 0.5),
                step.abs() + Vec3::splat(2. * r),
            );
        }
    }
    // Four-corner floor plates can shift as well as taper. Interpolate the
    // collision bounds in horizontal slices along the lean of the building.
    pub fn loft(&mut self, c: Colour, base: Vec3, roof: Vec3, size: Vec2) {
        let ring = |p: Vec3| {
            [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
                .map(|(x, z)| p + Vec3::new(x * size.x, 0., z * size.y) * 0.5)
        };
        let a = ring(base);
        let b = ring(roof);
        let part = self.m.part(c);
        face(part, &a, Vec3::NEG_Y);
        face(part, &b, Vec3::Y);
        for i in 0..4 {
            let j = (i + 1) % 4;
            face(part, &[a[i], a[j], b[j], b[i]], a[i] + a[j] - 2. * base);
        }
        let n = ((roof - base).xz().length() / 3.).ceil().max(1.);
        for i in 0..n as usize {
            self.m.collide(
                base.lerp(roof, (i as f32 + 0.5) / n),
                Vec3::new(size.x, (roof.y - base.y) / n, size.y),
            );
        }
    }
}

impl Site<'_> {
    // Annular gallery or wall with a hollow centre, including the inner faces.
    pub fn ring(&mut self, c: Colour, centre: Vec2, radii: [f32; 2], lo: f32, hi: f32) {
        let n = self.steps(48, 24, 12);
        let [inner, outer] = radii;
        for i in 0..n {
            let a = radial(i, n);
            let b = radial(i + 1, n);
            let wedge = [a * inner, a * outer, b * outer, b * inner].map(|p| centre + p);
            prism(self.m.part(c), &wedge, lo, hi, true);
            let mid = centre + (a + b) * (inner + outer) * 0.25;
            let span = (a - b).abs() * outer + (a + b).abs() * (outer - inner) * 0.5;
            self.m.collide(
                point(mid, (lo + hi) * 0.5),
                Vec3::new(span.x, hi - lo, span.y),
            );
        }
    }
}

impl Site<'_> {
    // A gridded, double-sided shell. Local boxes follow each patch so that
    // projecting roofs and the spaces beneath them remain distinct.
    pub fn shell(&mut self, c: Colour, rows: usize, cols: usize, at: impl Fn(f32, f32) -> Vec3) {
        let part = self.m.round_part(c);
        let mut bounds = Vec::new();
        for i in 0..rows {
            for j in 0..cols {
                let p = |u: usize, v: usize| {
                    at((i + u) as f32 / rows as f32, (j + v) as f32 / cols as f32)
                };
                let a = p(0, 0);
                let b = p(0, 1);
                let d = p(1, 0);
                let e = p(1, 1);
                for tri in [[a, b, e], [a, e, d]] {
                    if (tri[1] - tri[0]).cross(tri[2] - tri[0]).length_squared() > 1e-10 {
                        part.add(&tri, &[[0, 1, 2], [2, 1, 0]]);
                    }
                }
                let lo = a.min(b).min(e).min(d);
                let hi = a.max(b).max(e).max(d);
                bounds.push(((lo + hi) * 0.5, (hi - lo).max(Vec3::splat(0.2))));
            }
        }
        for (centre, size) in bounds {
            self.m.collide(centre, size);
        }
    }
}
impl Site<'_> {
    // Small repeated solids (eaves, foliage, balusters) need fewer sides
    // than the large domes built with turn.
    pub fn roundel(&mut self, c: Colour, p: [f32; 2], profile: &[(f32, f32)]) {
        let n = self.steps(12, 8, 5);
        castles::round(&mut self.m, c, p.into(), profile, n);
    }
    pub fn dome_on(&mut self, c: Colour, p: [f32; 2], y: f32, r: f32, rise: f32) {
        self.turn(
            c,
            p,
            &[
                (r, y),
                (r * 0.94, y + rise * 0.38),
                (r * 0.71, y + rise * 0.72),
                (r * 0.38, y + rise * 0.93),
                (0., y + rise),
            ],
        );
    }
    pub fn stairs(&mut self, [x, z, l, w]: [f32; 4], lo: f32, hi: f32) {
        // A ground-level flight needs a first tread above the embedded pad at every LOD.
        let mut n = self.steps(16, 8, 4) as f32;
        if lo == 0. {
            n = n.min((hi / super::models::GROUND_TOP_M).floor().max(1.));
        }
        for i in 0..n as usize {
            let t = (i as f32 + 0.5) / n;
            self.block(
                PALE,
                [x, z + w * (0.5 - t), l, w / n],
                lo,
                lo + (hi - lo) * (t + 0.5 / n),
            );
        }
    }
    pub fn colonnade(
        &mut self,
        c: Colour,
        [x, z, span]: [f32; 3],
        base: f32,
        top: f32,
        bays: usize,
        width: f32,
    ) {
        for j in 0..=bays {
            let u = x + span * (j as f32 / bays as f32 - 0.5);
            self.block(c, [u, z, width, width], base, top);
            if self.full() {
                self.block(
                    c,
                    [u, z, width * 1.45, width * 1.45],
                    top - width * 0.6,
                    top + 0.1,
                );
            }
        }
    }
}
impl Site<'_> {
    pub fn pavilion(&mut self, [x, z, l, w]: [f32; 4], y: f32, h: f32, tile: Colour) {
        self.block(RED, [x, z, l * 0.9, w * 0.85], y, y + h);
        self.block(DARK, [x, z, l * 0.92, w * 0.86], y + h * 0.3, y + h * 0.81);
        self.colonnade(RED, [x, z + w * 0.44, l * 0.91], y, y + h, 6, 0.75);
        self.taper(tile, [x, z, l, w], y + h, y + h * 1.62, [l * 0.67, 0.65]);
        // A shallow sweep beyond the hipped roof curls up at all four corners.
        let n = self.steps(12, 8, 4);
        for sign in [-1., 1.] {
            self.shell(tile, n, 2, |u, v| {
                let t = 2. * u - 1.;
                Vec3::new(
                    x + l * t * (0.46 + 0.09 * v),
                    y + h * (1.08 - 0.1 * v + 0.17 * t.powi(6) * v),
                    z + sign * w * (0.43 + 0.14 * v),
                )
            });
        }
    }
}
