//! The stack room: a well of light between five tiers of cast-iron galleries, the alcoves of
//! books behind them, and the glass ceiling 19 m over a marble floor.
//!
//! Drawn about the middle of the well, its long way along `z`.
use super::*;
use crate::interiors::column;
use crate::models::Lod;
use crate::ornament::{Faces, Facets, lining};

pub(super) const BLACK: Colour = [44, 42, 44];
pub(super) const GILT: Colour = [196, 156, 78];
pub(super) const CREAM: Colour = [206, 198, 180];
pub(super) const DAY: Colour = [236, 238, 228];
const IRON: Colour = [170, 164, 150];
const LIGHT: Colour = [250, 246, 230];
const LUNETTE: Colour = [198, 200, 188];
/// The dark behind the books, and their bindings: the first two, the commonest, fill each shelf.
const SHELF: Colour = [58, 42, 34];
const BINDINGS: [Colour; 7] = [
    [98, 68, 50],
    [80, 62, 52],
    [132, 102, 72],
    [70, 76, 64],
    [148, 126, 92],
    [96, 50, 44],
    [64, 66, 78],
];

/// The south wall's distance from the middle, and the north wall's.
pub(super) const END: f32 = 14.;
const NORTH: f32 = 14.4;
/// The alcoves' back walls, and where the stacks between the alcoves begin.
const ASIDE: f32 = 11.7;
const STACK: f32 = 6.6;
/// The columns' lines about the well.
const WELL: Vec2 = Vec2::new(5.6, 11.75);
const BAY: f32 = 4.7;
const END_BAY: f32 = 11.2 / 3.;
/// The galleries' floors, how thick they are, and the lid over the top one.
const TIERS: [f32; 5] = [4.7, 7.2, 9.7, 12.2, 14.7];
const DECK: f32 = 0.25;
const LID: f32 = 17.1;
/// How far a gallery's edge stands inside its columns.
const LIP: f32 = 0.15;
/// The glass ceiling: half its size, and its height.
const GLASS_HALF: Vec2 = Vec2::new(3.9, 10.3);
const GLASS_Y: f32 = 19.7;

/// The stretch of the well's side between two columns, seen from the well.
struct Span {
    panel: Panel,
    half: f32,
}

impl Span {
    fn inward(&self) -> Vec3 {
        self.panel.right.cross(self.panel.up)
    }

    /// The same stretch `out` metres nearer the well, and its other side.
    fn sides(&self, out: f32) -> [Panel; 2] {
        let at = self.panel.at + self.inward() * out;
        [
            Panel::wall(at, self.inward()),
            Panel::wall(at, -self.inward()),
        ]
    }

    /// A box along it between `u` (from its middle), `y` and `out` (toward the well).
    fn corners(&self, u: [f32; 2], y: [f32; 2], out: [f32; 2]) -> [Vec3; 2] {
        let [a, b] = [0, 1].map(|k| self.panel.point(v2(u[k], y[k])) + self.inward() * out[k]);
        [a.min(b), a.max(b)]
    }
}

/// All sixteen: five bays on each long side and three on each short one.
fn spans() -> Vec<Span> {
    let mut all = Vec::new();
    for side in [-1.0f32, 1.] {
        let long = (-2..=2).map(|k| (v(side * WELL.x, 0., BAY * k as f32), -side * Vec3::X, BAY));
        let short = (-1..=1).map(|k| {
            (
                v(END_BAY * k as f32, 0., side * WELL.y),
                -side * Vec3::Z,
                END_BAY,
            )
        });
        all.extend(long.chain(short).map(|(at, inward, wide)| Span {
            panel: Panel::wall(at, inward),
            half: wide / 2.,
        }));
    }
    all
}

/// Where the columns stand.
fn columns() -> Vec<Vec2> {
    let mut all = Vec::new();
    for side in [-1.0f32, 1.] {
        all.extend((0..6).map(|k| v2(side * WELL.x, BAY * (k as f32 - 2.5))));
        all.extend([-0.5, 0.5].map(|k| v2(END_BAY * k, side * WELL.y)));
    }
    all
}

pub(super) fn room(lod: Lod) -> Model {
    let mut m = Model::default();
    let full = lod == Lod::Full;
    floor(&mut m);
    galleries(&mut m);
    colonnade(&mut m, full);
    for span in spans() {
        balconies(&mut m, &span, full);
    }
    alcoves(&mut m, full);
    vault(&mut m, full);
    skylight(&mut m);
    furniture(&mut m);
    lights(&mut m);
    m
}

/// The height from a level's floor to the gallery over it.
fn levels() -> [[f32; 2]; 6] {
    let [a, b, c, d, e] = TIERS;
    [[FLOOR, a], [a, b], [b, c], [c, d], [d, e], [e, LID]].map(|[lo, hi]| [lo, hi - DECK])
}

/// White marble set with black squares, and small black lozenges between them.
fn floor(m: &mut Model) {
    let p = Panel::floor(v(0., FLOOR, 0.), Vec3::Z);
    p.fill(m, MARBLE, 0.02, v2(-ASIDE, -END), v2(ASIDE, NORTH));
    let cell = v2(1.6, BAY / 3.);
    for i in -3..=3 {
        for j in -7..=7 {
            let c = cell * v2(i as f32, j as f32);
            let r = cell * 0.3;
            p.fill(m, BLACK, 0.04, c - r, c + r);
            p.star(m, BLACK, 0.04, c + cell / 2., [0.2, 0.2], 2);
        }
    }
}

/// The floors of the five tiers and the lid over the last, round the well.
fn galleries(m: &mut Model) {
    let (x, z) = (WELL.x - LIP, WELL.y - LIP);
    for top in TIERS.into_iter().chain([LID]) {
        let y = [top - DECK, top];
        for side in [-1.0f32, 1.] {
            let (a, b) = (side * x, side * ASIDE);
            solid_box(m, CREAM, v(a.min(b), y[0], -END), v(a.max(b), y[1], NORTH));
        }
        solid_box(m, CREAM, v(-x, y[0], -END), v(x, y[1], -z));
        solid_box(m, CREAM, v(-x, y[0], z), v(x, y[1], NORTH));
    }
}

/// Piers on the ground, and two orders of giant columns over them, two tiers high each.
fn colonnade(m: &mut Model, full: bool) {
    let n = if full { 10 } else { 8 };
    for c in columns() {
        let r = v(0.34, 0., 0.34);
        let at = v(c.x, 0., c.y);
        solid_box(
            m,
            CREAM,
            at - r + FLOOR * Vec3::Y,
            at + r + (TIERS[0] - DECK) * Vec3::Y,
        );
        let attic = v(0.28, 0., 0.28);
        solid_box(
            m,
            CREAM,
            at - attic + TIERS[4] * Vec3::Y,
            at + attic + (LID - DECK) * Vec3::Y,
        );
        for y in [[TIERS[0], TIERS[2] - DECK], [TIERS[2], TIERS[4] - DECK]] {
            column(m, CREAM, c, 0.21, y, n);
            for ring in [
                [(0.235, y[1] - 0.76), (0.235, y[1] - 0.62)],
                [(0.34, y[1] - 0.12), (0.38, y[1])],
            ] {
                lathe_sides(m.part(GILT), c, &ring, n, 0.);
            }
        }
        // A globe on each pier's face toward the well.
        let out = v2(c.x.signum(), c.y.signum()) * v2(1., 0.);
        let out = if c.x.abs() < WELL.x - 0.1 {
            v2(0., c.y.signum())
        } else {
            out
        };
        let globe = [(0.04, 3.2), (0.15, 3.32), (0.15, 3.44), (0.04, 3.56)];
        lathe_sides(m.glass_part(GLOBE), c - out * 0.55, &globe, 6, 0.);
        let (a, b) = (c - out * 0.55, c - out * 0.3);
        let (lo, hi) = (a.min(b) - 0.02, a.max(b) + 0.02);
        deco_box(m, GILT, v(lo.x, 3.12, lo.y), v(hi.x, 3.2, hi.y));
    }
}

/// One stretch of the five balconies: the bands on their edges, their railings, and the arches
/// that spring from the columns' heads.
fn balconies(m: &mut Model, span: &Span, full: bool) {
    let mut lines = Facets::default();
    let half = span.half;
    for top in TIERS {
        let edge = span.sides(LIP)[0];
        band(&mut lines, &edge, half, [top - DECK, top], full);
        railing(&mut lines, span, top, full);
        let [lo, hi] = span.corners([-half, half], [top + 0.98, top + 1.05], [0.02, 0.1]);
        deco_box(m, IRON, lo, hi);
        let [lo, hi] = span.corners([-half, half], [top, top + 1.05], [0.02, 0.1]);
        m.collide((lo + hi) / 2., hi - lo);
    }
    band(
        &mut lines,
        &span.sides(LIP)[0],
        half,
        [LID - DECK, LID],
        full,
    );
    for (head, rise) in [
        (TIERS[0], 0.75),
        (TIERS[2], 0.8),
        (TIERS[4], 0.8),
        (LID, 0.7),
    ] {
        arch(&mut lines, span, head - DECK, rise);
    }
    lines.draw(m);
}

/// A flat outline on `p`, `lift` off it.
fn figure(f: &mut Facets, p: &Panel, colour: Colour, lift: f32, ring: &[Vec2]) {
    let out = p.right.cross(p.up);
    let points = ring.iter().map(|q| p.point(*q) + out * lift).collect();
    f.push(colour, points, out);
}

fn rect(lo: Vec2, hi: Vec2) -> [Vec2; 4] {
    [lo, v2(hi.x, lo.y), hi, v2(lo.x, hi.y)]
}

/// A gilded band with a key pattern along a gallery's edge.
fn band(f: &mut Facets, p: &Panel, half: f32, [lo, hi]: [f32; 2], full: bool) {
    figure(
        f,
        p,
        GILT,
        0.01,
        &rect(v2(-half, lo + 0.02), v2(half, hi - 0.02)),
    );
    if !full {
        return;
    }
    let n = (half / 0.4).round() as usize;
    let step = 2. * half / n as f32;
    for i in 0..n {
        let x = -half + step * (i as f32 + 0.5);
        let up = if i % 2 == 0 { 0.05 } else { 0.11 };
        let key = rect(v2(x - 0.12, lo + up), v2(x + 0.12, lo + up + 0.07));
        figure(f, p, CREAM, 0.02, &key);
    }
}

/// Five panels of iron tracery: a lozenge in each, crossed by its stems.
fn railing(f: &mut Facets, span: &Span, foot: f32, full: bool) {
    let sides = span.sides(0.06);
    let mut stroke = |a: Vec2, b: Vec2, w: f32, colour: Colour| {
        let side = (b - a).perp().normalize() * w;
        for (p, s) in sides.iter().zip([1., -1.]) {
            let ring = [a - side, b - side, b + side, a + side].map(|q| v2(q.x * s, q.y));
            figure(f, p, colour, 0.005, &ring);
        }
    };
    let (half, y0, y1) = (span.half, foot + 0.06, foot + 0.98);
    stroke(v2(-half, y0), v2(half, y0), 0.03, IRON);
    stroke(v2(-half, y0 + 0.2), v2(half, y0 + 0.2), 0.012, IRON);
    let wide = 2. * half / 5.;
    for i in 0..5 {
        let x = -half + wide * (i as f32 + 0.5);
        stroke(v2(x - wide / 2., y0), v2(x - wide / 2., y1), 0.025, IRON);
        if !full {
            continue;
        }
        let (mid, low) = ((y0 + 0.2 + y1) / 2., y0 + 0.2);
        let r = wide * 0.42;
        for (a, b) in [
            (v2(x, low), v2(x + r, mid)),
            (v2(x + r, mid), v2(x, y1)),
            (v2(x, y1), v2(x - r, mid)),
            (v2(x - r, mid), v2(x, low)),
        ] {
            stroke(a, b, 0.013, IRON);
        }
        stroke(v2(x - 0.07, mid), v2(x + 0.07, mid), 0.07, GILT);
    }
}

/// A flat arch under a gallery from column to column, its head at `head` and `rise` high, with
/// a gilded edge.
fn arch(f: &mut Facets, span: &Span, head: f32, rise: f32) {
    let half = span.half - 0.1;
    let curve = |t: f32, drop: f32| {
        let u = 2. * t - 1.;
        v2(half * u, head - 0.06 - drop - (rise - 0.06) * u * u)
    };
    const N: usize = 6;
    let [front, back] = [span.sides(0.06)[0], span.sides(-0.06)[1]];
    for i in 0..N {
        let [s, t] = [i, i + 1].map(|k| k as f32 / N as f32);
        let (a, b) = (curve(s, 0.), curve(t, 0.));
        let ring = [a, b, v2(b.x, head), v2(a.x, head)];
        figure(f, &front, CREAM, 0., &ring);
        figure(f, &back, CREAM, 0., &ring.map(|q| v2(-q.x, q.y)));
        let edge = [a, b, b + 0.05 * Vec2::Y, a + 0.05 * Vec2::Y];
        figure(f, &front, GILT, 0.01, &edge);
        let other = |q: Vec2| back.point(v2(-q.x, q.y));
        let under = vec![front.point(a), front.point(b), other(b), other(a)];
        f.push(CREAM, under, Vec3::NEG_Y);
    }
}

/// Shelves of books `wide` metres across on `p`, from `lo` to `hi`.
pub(super) fn books(m: &mut Model, p: &Panel, wide: f32, y: [f32; 2], seed: u32) {
    let mut f = Facets::default();
    shelves(&mut f, p, wide, y, seed, true);
    f.draw(m);
}

/// On each shelf a long row of one binding, and up close a few sets of others among them.
fn shelves(f: &mut Facets, p: &Panel, wide: f32, [lo, hi]: [f32; 2], seed: u32, full: bool) {
    let half = wide / 2.;
    figure(f, p, SHELF, 0.03, &rect(v2(-half, lo), v2(half, hi)));
    let rows = ((hi - lo) / 0.38).round().max(1.) as u32;
    let high = (hi - lo) / rows as f32;
    let sets = if full { (wide / 1.25).ceil() as u32 } else { 0 };
    for j in 0..rows {
        let dice = |k: u32| (seed * 131 + j * 17 + k * 5).wrapping_mul(2_654_435_761) >> 12;
        let binding = |k: u32| BINDINGS[dice(k) as usize % BINDINGS.len()];
        let foot = lo + high * j as f32 + 0.04;
        let row = rect(v2(-half, foot), v2(half, foot + high * 0.78));
        figure(f, p, BINDINGS[dice(0) as usize % 2], 0.05, &row);
        for k in 0..sets {
            let step = wide / sets as f32;
            let [at, size, tall] = [3, 7, 11].map(|s| (dice(k + 1) >> s) % 16);
            let x = step * (k as f32 + at as f32 / 32.) - half;
            let long = step * (0.14 + size as f32 / 36.);
            let set = rect(
                v2(x, foot),
                v2(x + long, foot + high * (0.8 + tall as f32 / 150.)),
            );
            figure(f, p, binding(k + 1), 0.07, &set);
        }
    }
}

/// The alcoves on every level: stacks that stand out from the side walls at each column and
/// between them, with books on both sides, and more against the walls.
fn alcoves(m: &mut Model, full: bool) {
    for side in [-1.0f32, 1.] {
        let p = Panel::wall(v(side * ASIDE, 0., 0.), -side * Vec3::X);
        p.fill(m, CREAM, 0.01, v2(-NORTH, FLOOR), v2(NORTH, LID));
    }
    let mut f = Facets::default();
    let mid = (STACK + ASIDE) / 2.;
    let deep = ASIDE - STACK;
    for (level, [lo, hi]) in levels().into_iter().enumerate() {
        let y = [lo + 0.1, hi - 0.2];
        let seed = level as u32 * 100;
        for side in [-1.0f32, 1.] {
            let turn = if side < 0. { 50 } else { 0 };
            for k in 0..11 {
                let z = BAY / 2. * (k as f32 - 5.);
                let (a, b) = (side * STACK, side * ASIDE);
                let thick = 0.3;
                solid_box(
                    m,
                    CREAM,
                    v(a.min(b), lo, z - thick),
                    v(a.max(b), hi, z + thick),
                );
                for (s, out) in [(-1., Vec3::NEG_Z), (1., Vec3::Z)] {
                    let p = Panel::wall(v(side * mid, 0., z + s * thick), out);
                    let seed = seed + turn + 2 * k + u32::from(s > 0.);
                    shelves(&mut f, &p, deep - 0.2, y, seed, full);
                }
            }
            for k in 0..12 {
                let ends = |k: u32| match k {
                    0 => -END,
                    12 => NORTH,
                    k => BAY / 2. * (k as f32 - 6.),
                };
                let (z0, z1) = (ends(k), ends(k + 1));
                let p = Panel::wall(v(side * ASIDE, 0., (z0 + z1) / 2.), -side * Vec3::X);
                shelves(&mut f, &p, z1 - z0 - 0.7, y, seed + turn + 30 + k, full);
            }
        }
        let walls = [(-END, Vec3::Z, 0), (NORTH, Vec3::NEG_Z, 1)];
        for (z, out, k) in walls {
            for (x, wide) in [(-mid, deep), (0., 10.8), (mid, deep)] {
                if k == 1 && x == 0. && level == 0 {
                    continue;
                }
                let p = Panel::wall(v(x, 0., z), out);
                shelves(&mut f, &p, wide, y, seed + 90 + k + (x + mid) as u32, full);
            }
        }
    }
    f.draw(m);
}

/// The coved ceiling between the cornice and the glass: `u` along a side, `t` up it.
fn cove(side: usize, u: f32, t: f32) -> Vec3 {
    let foot = WELL - LIP + 0.1;
    let (sin, cos) = (t * PI / 2.).sin_cos();
    let half = GLASS_HALF + (foot - GLASS_HALF) * cos;
    let y = LID + (GLASS_Y - LID) * sin;
    let along = 2. * u - 1.;
    match side {
        0 => v(half.x, y, along * half.y),
        1 => v(-half.x, y, along * half.y),
        2 => v(along * half.x, y, half.y),
        _ => v(along * half.x, y, -half.y),
    }
}

fn vault(m: &mut Model, full: bool) {
    let (fine, rows) = if full { (12, 5) } else { (6, 5) };
    for side in 0..4 {
        let bays = if side < 2 { 5 } else { 3 };
        let paint = |i: usize, j: usize, _| {
            let across = ((i % fine) as f32 + 0.5) / fine as f32 * 2. - 1.;
            if across.abs() > 1. - 1.5 / fine as f32 || j + 1 == rows {
                GILT
            } else {
                CREAM
            }
        };
        let at = |u: f32, t: f32| cove(side, u, t);
        let middle = Faces::Toward(v(0., LID, 0.));
        lining(m, [bays * fine, rows], &at, middle, &paint);
        for bay in 0..bays {
            lunette(m, side, [bay, bays], fine);
        }
        const STEPS: usize = 6;
        for k in 0..STEPS {
            let [t0, t1] = [k, k + 1].map(|k| k as f32 / STEPS as f32);
            let ends = [
                cove(side, 0., t0),
                cove(side, 1., t0),
                cove(side, 0., t1),
                cove(side, 1., t1),
            ];
            let lo = ends.into_iter().reduce(Vec3::min).unwrap_or_default();
            let hi = ends.into_iter().reduce(Vec3::max).unwrap_or_default();
            let away = if side < 2 { Vec3::X } else { Vec3::Z };
            let away = if side % 2 == 0 { away } else { -away } * 0.3;
            let (lo, hi) = (lo.min(lo + away), hi.max(hi + away));
            m.collide((lo + hi) / 2., hi - lo);
        }
    }
}

/// A painted arch in each bay of the cove, with a gilded edge.
fn lunette(m: &mut Model, side: usize, [bay, bays]: [usize; 2], fine: usize) {
    let mut f = Facets::default();
    let middle = v(0., LID, 0.);
    let at = |a: f32, t: f32| {
        let p = cove(side, (bay as f32 + 0.5 + 0.36 * a) / bays as f32, t);
        p + (middle - p).normalize() * 0.06
    };
    for i in 0..fine {
        let [p, q] =
            [i, i + 1].map(|i| Vec2::from_angle(PI * i as f32 / fine as f32) * v2(1., 0.72));
        let (a, b) = (p * 0.92, q * 0.92);
        let edge = vec![at(a.x, a.y), at(b.x, b.y), at(q.x, q.y), at(p.x, p.y)];
        f.push(GILT, edge, middle - at(p.x, p.y));
        for j in 0..3 {
            let [s, t] = [j, j + 1].map(|j| j as f32 / 3.);
            let ring = vec![
                at(a.x, a.y * s),
                at(b.x, b.y * s),
                at(b.x, b.y * t),
                at(a.x, a.y * t),
            ];
            f.push(LUNETTE, ring, middle - at(a.x, a.y));
        }
    }
    f.draw(m);
}

/// The glass ceiling: panes in a gilded frame, with pendants where the bars cross.
fn skylight(m: &mut Model) {
    let g = GLASS_HALF;
    let p = Panel::ceiling(v(0., GLASS_Y, 0.), Vec3::Z);
    p.fill(m, GILT, 0., -g, g);
    m.collide(
        v(0., GLASS_Y + 0.15, 0.),
        v(2. * g.x + 0.4, 0.3, 2. * g.y + 0.4),
    );
    let n = [3, 9];
    let cell = 2. * g / v2(n[0] as f32, n[1] as f32);
    for i in 0..n[0] {
        for j in 0..n[1] {
            let c = cell * (v2(i as f32, j as f32) + 0.5) - g;
            // Each bay of glass is four panes.
            for (sx, sz) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                let q = c + cell * 0.25 * v2(sx, sz) * 0.92;
                let r = cell * 0.25 * 0.88;
                p.fill(m, LIGHT, 0.02, q - r, q + r);
            }
            if i > 0 && j > 0 {
                let c = c - cell / 2.;
                let drop = [
                    (0.02, GLASS_Y - 0.6),
                    (0.14, GLASS_Y - 0.4),
                    (0.06, GLASS_Y),
                ];
                lathe_sides(m.part(GILT), c, &drop, 6, 0.);
            }
        }
    }
}

/// Two rows of reading desks down the well, and the card catalogue at its south end.
fn furniture(m: &mut Model) {
    for side in [-1.0f32, 1.] {
        for k in 0..5 {
            let c = v(side * 2.3, FLOOR, BAY * (k as f32 - 2.));
            let top = v(0.6, 0.78, 1.2);
            solid_box(m, OAK, c - v(top.x, -0.68, top.z), c + top);
            for s in [-1., 1.] {
                let foot = c + v(0., 0., s * 0.95);
                deco_box(m, OAK, foot - v(0.45, 0., 0.06), foot + v(0.45, 0.68, 0.06));
            }
        }
    }
    let (lo, hi) = (v(-3., FLOOR, -13.6), v(3., FLOOR + 1.3, -13.));
    solid_box(m, OAK, lo, hi);
    let p = Panel::wall(v(0., FLOOR, -13.), Vec3::Z);
    for i in 0..20 {
        for j in 0..5 {
            let q = v2(-2.9 + 0.29 * i as f32, 0.2 + 0.2 * j as f32);
            p.fill(m, GILT, 0.02, q + v2(0.11, 0.07), q + v2(0.18, 0.12));
        }
    }
}

/// Lamps at three heights down the well: their light reaches into the alcoves.
fn lights(m: &mut Model) {
    let room = [v(-12., FLOOR - 0.1, -END - 0.1), v(12., LID, NORTH + 0.05)];
    // The cove lies under the roof's slopes, which its lamps mustn't light.
    let cove = [v(-5.7, LID, -11.9), v(5.7, GLASS_Y + 0.15, 11.9)];
    for z in [-7., 0., 7.] {
        m.light(v(0., LID + 0.1, z), 9., cove);
    }
    for (y, reach) in [(4.5, 7.), (12., 7.)] {
        for z in [-7.5, 7.5] {
            m.light(v(0., y, z), reach, room);
        }
    }
}
