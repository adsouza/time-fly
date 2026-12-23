//! The University of Waterloo: five adjoining sites of surveyed buildings
//! (`data/landmarks/sites/waterloo.json`, from `tools/bakers/bake_waterloo.py`), each standing
//! from the year it opened. A stage's phase is its year; the last stage has none and shows
//! everything. Walls are dressed by kind; the library, the Davis Centre's glass vault, the
//! Quantum-Nano Centre's lattice and the gymnasium's space frame are modelled by name.
use super::super::models::GROUND_TOP_M;
use super::super::parts::triangulate;
use super::*;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::LazyLock;
use timefly_core::deep_time::CalendarYear;

const BUFF: Colour = [186, 164, 128];
const BROWN: Colour = [136, 104, 80];
const CLAY: Colour = [158, 84, 62];
const CONCRETE: Colour = [186, 180, 166];
const PRECAST: Colour = [226, 223, 212];
const LIMESTONE: Colour = [206, 194, 168];
const PANEL: Colour = [188, 193, 194];
const PINK: Colour = [196, 128, 122];
const TEAL: Colour = [50, 128, 124];
const PANE: Colour = [54, 68, 78];
const GLAZING: Colour = [46, 65, 76];
const FRIT: Colour = [204, 211, 213];
const GRAVEL: Colour = [139, 137, 130];
const MACHINE: Colour = [150, 154, 154];
const TIMBER: Colour = [150, 112, 74];
/// Tree trunks and timber posts: a colour takes one finish, and [`TIMBER`] has its own.
const POST: Colour = [112, 84, 60];
const PAVING: Colour = [176, 170, 158];
const ASPHALT: Colour = [92, 92, 90];
const LEAVES: [Colour; 3] = [[84, 122, 58], [104, 136, 66], [70, 112, 62]];
/// How far (m) a pane or panel stands off the wall behind it.
const PROUD_M: f32 = 0.07;

#[derive(Deserialize)]
struct Survey {
    sites: BTreeMap<String, Grounds>,
}
#[derive(Deserialize)]
struct Grounds {
    buildings: Vec<Building>,
    water: Vec<Vec<[f32; 2]>>,
    trees: Vec<[f32; 2]>,
    paths: Vec<Path>,
}
#[derive(Deserialize)]
struct Path {
    width: f32,
    at: Vec<[f32; 2]>,
}
#[derive(Deserialize)]
struct Building {
    name: String,
    from: i32,
    /// The year its last floors were done, where they followed the opening.
    #[serde(default)]
    topped: Option<i32>,
    facade: Facade,
    storey: f32,
    blocks: Vec<Block>,
}
/// A flat-roofed block; each corner carries the height up to which the wall from it to the
/// next corner is hidden by a neighbouring block.
#[derive(Deserialize)]
struct Block {
    lo: f32,
    hi: f32,
    at: Vec<[f32; 3]>,
    plant: Option<[f32; 4]>,
    from: Option<i32>,
    facade: Option<Facade>,
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Facade {
    Buff,
    Brown,
    Brick,
    Stone,
    Concrete,
    Fins,
    Glass,
    Frit,
    Honeycomb,
    Panel,
    Steel,
    Timber,
    Library,
}

static SURVEY: LazyLock<Survey> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/landmarks/sites/waterloo.json"
    ))
    .expect("the campus survey parses")
});

/// One stretch of wall in the open air.
pub(super) struct Wall {
    a: Vec2,
    along: Vec2,
    out: Vec2,
    pub(super) length: f32,
    lo: f32,
    pub(super) hi: f32,
}

impl Wall {
    /// The walls between `lo` and `hi` round a block's `outline`, all in the open air.
    pub(super) fn round(outline: &[Vec2], lo: f32, hi: f32) -> Vec<Wall> {
        let block = Block {
            lo,
            hi,
            at: outline.iter().map(|p| [p.x, p.y, lo]).collect(),
            plant: None,
            from: None,
            facade: None,
        };
        block.walls(outline)
    }
    /// The point `u` metres along the wall at height `y`, `off` metres in front of it.
    fn at(&self, u: f32, y: f32, off: f32) -> Vec3 {
        point(self.a + self.along * u + self.out * off, y)
    }
    /// A panel over `[u0, u1]` and `[y0, y1]`, `off` metres in front of the wall.
    pub(super) fn panel(
        &self,
        s: &mut Site,
        c: Colour,
        [u0, u1]: [f32; 2],
        [y0, y1]: [f32; 2],
        off: f32,
    ) {
        let corners = [
            self.at(u0, y0, off),
            self.at(u1, y0, off),
            self.at(u1, y1, off),
            self.at(u0, y1, off),
        ];
        face(s.m.part(c), &corners, point(self.out, 0.));
    }
    /// A pier or band standing `deep` metres out: its face, and its sides or its top.
    fn rib(&self, s: &mut Site, c: Colour, u: [f32; 2], y: [f32; 2], deep: f32) {
        self.panel(s, c, u, y, deep);
        let ([u0, u1], [y0, y1]) = (u, y);
        let (along, up) = (point(self.along, 0.), Vec3::Y);
        let sides = [
            ([(u0, y1), (u1, y1)], up),
            ([(u0, y0), (u0, y1)], -along),
            ([(u1, y0), (u1, y1)], along),
        ];
        let flat = u1 - u0 > y1 - y0;
        for ([p, q], out) in if flat { &sides[..1] } else { &sides[1..] }.iter().copied() {
            let corners = [
                self.at(p.0, p.1, 0.),
                self.at(q.0, q.1, 0.),
                self.at(q.0, q.1, deep),
                self.at(p.0, p.1, deep),
            ];
            face(s.m.part(c), &corners, out);
        }
    }
    /// How many bays of about `width` metres the wall takes, half as many at middle range.
    fn bays(&self, s: &Site, width: f32) -> usize {
        let wide = if s.full() { width } else { width * 2. };
        (self.length / wide).round().max(1.) as usize
    }
    fn storeys(&self, storey: f32) -> usize {
        ((self.hi - self.lo) / storey).round().max(1.) as usize
    }
    /// One window a bay and storey, `fill` of the bay wide, between the shares `sill` of the
    /// storey's height.
    pub(super) fn windows(&self, s: &mut Site, storey: f32, width: f32, fill: f32, sill: [f32; 2]) {
        let (n, rows) = (self.bays(s, width), self.storeys(storey));
        let (du, dy) = (self.length / n as f32, (self.hi - self.lo) / rows as f32);
        for i in 0..n {
            let u = (i as f32 + 0.5) * du;
            for j in 0..rows {
                let y = self.lo + j as f32 * dy;
                let half = du * fill / 2.;
                self.panel(
                    s,
                    PANE,
                    [u - half, u + half],
                    [y + dy * sill[0], y + dy * sill[1]],
                    PROUD_M,
                );
            }
        }
    }
    /// Piers between the bays, the wall's full height.
    pub(super) fn piers(&self, s: &mut Site, c: Colour, width: f32, thick: f32, deep: f32) {
        if !s.full() {
            return;
        }
        let n = self.bays(s, width);
        for i in 0..=n {
            let u = (self.length * i as f32 / n as f32).clamp(thick / 2., self.length - thick / 2.);
            self.rib(
                s,
                c,
                [u - thick / 2., u + thick / 2.],
                [self.lo, self.hi],
                deep,
            );
        }
    }
    /// A band across the wall at each floor.
    fn floors(&self, s: &mut Site, c: Colour, storey: f32, tall: f32) {
        let rows = self.storeys(storey);
        for j in 1..=rows {
            let y = self.lo + (self.hi - self.lo) * j as f32 / rows as f32;
            self.panel(s, c, [0., self.length], [y - tall, y], PROUD_M);
        }
    }
    /// The pale triangles printed on the glass of Engineering 5 and 7, turning over from pane
    /// to pane.
    fn triangles(&self, s: &mut Site, storey: f32) {
        let (n, rows) = (self.bays(s, storey), self.storeys(storey));
        let (du, dy) = (self.length / n as f32, (self.hi - self.lo) / rows as f32);
        for i in 0..n {
            for j in 0..rows {
                let (u, y) = (i as f32 * du, self.lo + j as f32 * dy);
                let (left, up) = ((i + j) % 2 == 0, (i * 3 + j) % 4 < 2);
                let foot = if up { 0.05 } else { 0.95 };
                let corners = [
                    (0.04, foot),
                    (0.96, foot),
                    (if left { 0.04 } else { 0.96 }, 1. - foot),
                ]
                .map(|(p, q)| self.at(u + du * p, y + dy * q, PROUD_M));
                face(s.m.part(FRIT), &corners, point(self.out, 0.));
            }
        }
    }
    /// A steel honeycomb a little way off the glass.
    fn honeycomb(&self, s: &mut Site) {
        const SIDE: f32 = 2.3;
        const BAR: f32 = 0.18;
        const OFF: f32 = 0.7;
        let step = Vec2::new(SIDE * 3_f32.sqrt(), SIDE * 1.5);
        let (cols, rows) = (
            (self.length / step.x).ceil() as usize,
            ((self.hi - self.lo) / step.y).ceil() as usize,
        );
        let inside = |p: Vec2| p.clamp(Vec2::new(0., self.lo), Vec2::new(self.length, self.hi));
        for j in 0..rows {
            for i in 0..=cols {
                let shift = if j % 2 == 0 { 0. } else { 0.5 };
                let foot = Vec2::new(
                    (i as f32 + shift) * step.x,
                    self.lo + j as f32 * step.y + SIDE / 2.,
                );
                let top = foot + Vec2::new(0., SIDE);
                for end in [
                    foot,
                    top + Vec2::new(step.x / 2., SIDE / 2.),
                    top + Vec2::new(-step.x / 2., SIDE / 2.),
                ] {
                    let (p, q) = (inside(top), inside(end));
                    let Some(d) = (q - p).try_normalize() else {
                        continue;
                    };
                    let w = d.perp() * BAR;
                    let corners = [p - w, q - w, q + w, p + w].map(|c| {
                        let c = inside(c);
                        self.at(c.x, c.y, OFF)
                    });
                    if (corners[1] - corners[0])
                        .cross(corners[2] - corners[0])
                        .length_squared()
                        > 1e-6
                    {
                        face(s.m.part(METAL), &corners, point(self.out, 0.));
                    }
                }
            }
        }
    }
}

impl Facade {
    fn body(self) -> (Colour, Finish) {
        match self {
            Facade::Buff => (BUFF, Finish::Brick),
            Facade::Brown => (BROWN, Finish::Brick),
            Facade::Brick => (CLAY, Finish::Brick),
            Facade::Stone => (LIMESTONE, Finish::Stone),
            Facade::Concrete | Facade::Fins => (CONCRETE, Finish::Matte),
            Facade::Panel | Facade::Steel => (PANEL, Finish::Matte),
            Facade::Timber => (TIMBER, Finish::Timber),
            Facade::Library => (PRECAST, Finish::Matte),
            Facade::Glass | Facade::Frit | Facade::Honeycomb => (GLAZING, Finish::Glass),
        }
    }
    /// The coping along the wall's head.
    fn coping(self) -> Option<Colour> {
        match self {
            Facade::Buff | Facade::Brown | Facade::Fins => Some(CONCRETE),
            Facade::Panel => Some(TEAL),
            Facade::Brick | Facade::Stone | Facade::Steel => Some(METAL),
            Facade::Glass | Facade::Frit | Facade::Honeycomb => Some(METAL),
            Facade::Concrete | Facade::Timber | Facade::Library => None,
        }
    }
    fn dress(self, s: &mut Site, wall: &Wall, storey: f32) {
        match self {
            Facade::Buff => {
                wall.windows(s, storey, 4.8, 0.46, [0.24, 0.8]);
                wall.piers(s, CONCRETE, 9.6, 0.4, 0.22);
            }
            Facade::Brown => {
                wall.windows(s, storey, 4.6, 0.88, [0.36, 0.78]);
                wall.floors(s, CONCRETE, storey, 0.45);
            }
            Facade::Brick => wall.windows(s, storey, 4.2, 0.6, [0.2, 0.84]),
            Facade::Stone => {
                wall.windows(s, storey, 4., 0.7, [0.1, 0.86]);
                wall.piers(s, CONCRETE, 7.2, 0.7, 0.3);
            }
            Facade::Concrete => wall.windows(s, storey, 5., 0.22, [0.15, 0.85]),
            Facade::Fins => {
                wall.windows(s, storey, 3., 0.6, [0.12, 0.8]);
                wall.piers(s, CONCRETE, 3., 0.5, 0.6);
            }
            Facade::Glass => {
                wall.floors(s, METAL, storey, 0.5);
                wall.piers(s, METAL, 6., 0.2, 0.25);
            }
            Facade::Frit => wall.triangles(s, storey),
            Facade::Honeycomb => {
                if s.full() {
                    wall.honeycomb(s);
                } else {
                    wall.floors(s, METAL, storey, 0.5);
                }
            }
            Facade::Panel => {
                let plinth = (wall.hi - wall.lo).min(1.1);
                if wall.lo < 0.1 {
                    let y = [wall.lo, wall.lo + plinth];
                    wall.panel(s, PINK, [0., wall.length], y, PROUD_M);
                }
                wall.windows(s, storey, 3.6, 0.78, [0.34, 0.82]);
                wall.piers(s, TEAL, 7.2, 0.3, 0.3);
            }
            Facade::Steel => {
                wall.windows(s, wall.hi - wall.lo, 6., 0.7, [0.55, 0.82]);
                wall.piers(s, METAL, 6., 0.25, 0.15);
            }
            Facade::Timber => wall.piers(s, POST, 2., 0.3, 0.3),
            Facade::Library => {}
        }
    }
}

impl Block {
    fn outline(&self) -> Vec<Vec2> {
        self.at.iter().map(|p| Vec2::new(p[0], p[1])).collect()
    }
    fn area(outline: &[Vec2]) -> f32 {
        let n = outline.len();
        (0..n)
            .map(|i| outline[i].perp_dot(outline[(i + 1) % n]))
            .sum::<f32>()
            / 2.
    }
    fn walls(&self, outline: &[Vec2]) -> Vec<Wall> {
        let turn = Self::area(outline).signum();
        let n = outline.len();
        (0..n)
            .filter_map(|i| {
                let (a, b) = (outline[i], outline[(i + 1) % n]);
                let along = (b - a).try_normalize()?;
                let lo = self.at[i][2].max(self.lo);
                (self.hi - lo > 0.1).then_some(Wall {
                    a,
                    along,
                    out: -along.perp() * turn,
                    length: a.distance(b),
                    lo,
                    hi: self.hi,
                })
            })
            .collect()
    }
    fn raise(&self, s: &mut Site, facade: Facade, storey: f32) {
        let outline = self.outline();
        if s.lod == Lod::Far && Self::area(&outline).abs() < 60. {
            return;
        }
        let (c, finish) = facade.body();
        for t in triangulate(&outline) {
            let at = |y: f32| t.map(|i| point(outline[i], y));
            face(s.m.part(GRAVEL), &at(self.hi), Vec3::Y);
            if self.lo > 0. {
                face(s.m.part(CONCRETE), &at(self.lo), -Vec3::Y);
            }
        }
        for wall in self.walls(&outline) {
            s.with_finish(finish, |s| {
                wall.panel(s, c, [0., wall.length], [wall.lo, wall.hi], 0.)
            });
            if !s.near() {
                continue;
            }
            if wall.length > 2.2 {
                facade.dress(s, &wall, storey);
            }
            if let Some(c) = facade.coping() {
                let y = [self.hi - 0.5, self.hi + 0.35];
                wall.rib(s, c, [0., wall.length], y, 0.18);
            }
        }
        prism_colliders(&mut s.m, &outline, self.lo, self.hi);
    }
}

/// Dana Porter Library: a plinth behind a square arcade of elliptical concrete arches, two
/// projecting floors, a recessed glass storey, and the floating cube with its slot windows.
fn library(s: &mut Site, [x, z]: [f32; 2], topped: bool) {
    let square = |r: f32| [x, z, r, r];
    let sides = |r: f32| {
        [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y].map(|out| {
            let along = out.perp();
            Wall {
                a: Vec2::new(x, z) + out * r / 2. - along * r / 2.,
                along,
                out,
                length: r,
                lo: 0.,
                hi: 0.,
            }
        })
    };
    s.block(CONCRETE, square(41.), 0., 4.);
    s.block(PRECAST, square(49.6), 5.2, 12.);
    s.with_finish(Finish::Glass, |s| s.block(GLAZING, square(28.6), 12., 16.));
    let top = if topped { 40. } else { 28. };
    s.block(PRECAST, square(33.2), 16., top);
    s.block(MACHINE, square(14.), top, top + 3.);
    for side in sides(49.6) {
        let bays = s.steps(8, 8, 0);
        let bay = side.length / 8.;
        for i in 0..bays {
            let u = i as f32 * bay;
            let arch = |t: f32| {
                let (sin, cos) = (PI * t).sin_cos();
                [u + bay * (0.5 - 0.44 * cos), 2.6 + 2.2 * sin]
            };
            let steps = s.steps(8, 4, 1);
            for k in 0..steps {
                let [p, q] = [k, k + 1].map(|k| arch(k as f32 / steps as f32));
                let up = [
                    side.at(p[0], p[1], 0.),
                    side.at(q[0], q[1], 0.),
                    side.at(q[0], 5.2, 0.),
                    side.at(p[0], 5.2, 0.),
                ];
                face(s.m.part(PRECAST), &up, point(side.out, 0.));
                let soffit = [
                    side.at(p[0], p[1], 0.),
                    side.at(q[0], q[1], 0.),
                    side.at(q[0], q[1], -1.),
                    side.at(p[0], p[1], -1.),
                ];
                face(s.m.part(CONCRETE), &soffit, -Vec3::Y);
            }
        }
        for i in 0..8 {
            let p = side.at(i as f32 * bay, 0., -0.5);
            let half = (side.along * bay * 0.06).abs() + (side.out * 0.5).abs();
            // Each corner's pier stands wholly inside the platform's edge.
            let q = (Vec2::new(p.x, p.z) - Vec2::new(x, z)).clamp(half - 24.8, 24.8 - half);
            s.block(
                PRECAST,
                [x + q.x, z + q.y, half.x * 2., half.y * 2.],
                0.,
                5.2,
            );
        }
    }
    if !s.near() {
        return;
    }
    let storeys = (top - 16.) / 4.;
    for (r, lo, hi, width, rows) in [
        (49.6, 5.6, 11.6, 3.1, 1.),
        (33.2, 16.6, top - 0.8, 1.66, storeys * 2.),
    ] {
        for mut side in sides(r) {
            (side.lo, side.hi) = (lo, hi);
            side.windows(s, (hi - lo) / rows, width, 0.3, [0.14, 0.86]);
        }
    }
}

/// The glass barrel over the Davis Centre's great hall, along the block's length.
fn vault(s: &mut Site, outline: &[Vec2], y: f32) {
    let lo = outline.iter().copied().reduce(Vec2::min).unwrap();
    let hi = outline.iter().copied().reduce(Vec2::max).unwrap();
    let (mid, half, rise) = ((lo.x + hi.x) / 2., 7.5, 6.);
    let (z0, z1) = (lo.y + 4., hi.y - 4.);
    let n = s.steps(14, 8, 4);
    let rib = |t: f32, z: f32| {
        let (sin, cos) = (PI * t).sin_cos();
        Vec3::new(mid - half * cos, y + rise * sin, z)
    };
    s.with_finish(Finish::Glass, |s| {
        s.shell([52, 92, 96], n, 1, |u, v| rib(u, z0 + (z1 - z0) * v))
    });
    for (z, out) in [(z0, -Vec3::Z), (z1, Vec3::Z)] {
        let end: Vec<_> = (0..=n).map(|i| rib(i as f32 / n as f32, z)).collect();
        face(s.m.part(PANE), &end, out);
    }
    if s.full() {
        for j in 0..=14 {
            let z = z0 + (z1 - z0) * j as f32 / 14.;
            for i in 0..n {
                let [a, b] = [i, i + 1].map(|i| rib(i as f32 / n as f32, z));
                s.rod(TEAL, a, b, 0.2);
            }
        }
    }
}

/// The exposed space frame that carries the gymnasium's roof.
fn space_frame(s: &mut Site, block: &Block) {
    let outline = block.outline();
    let Some(wall) = block
        .walls(&outline)
        .into_iter()
        .max_by(|a, b| a.length.total_cmp(&b.length))
    else {
        return;
    };
    let mid = outline.iter().sum::<Vec2>() / outline.len() as f32;
    let (u, v) = (wall.along, wall.out);
    let reach = |axis: Vec2| {
        outline
            .iter()
            .map(|p| (*p - mid).dot(axis).abs())
            .fold(0., f32::max)
    };
    let half = Vec2::new(reach(u), reach(v)) - 1.;
    const N: usize = 8;
    let node = |i: f32, j: f32, y: f32| {
        let t = Vec2::new(i, j) / N as f32 * 2. - 1.;
        point(mid + u * t.x * half.x + v * t.y * half.y, y)
    };
    let (lo, hi) = (block.hi + 0.4, block.hi + 2.8);
    for i in 0..N {
        for j in 0..N {
            let (i, j) = (i as f32, j as f32);
            let foot = node(i + 0.5, j + 0.5, lo);
            for (a, b) in [(0., 0.), (1., 0.), (0., 1.), (1., 1.)] {
                wire(s.m.part(DARK), foot, node(i + a, j + b, hi), 0.1);
            }
            wire(s.m.part(DARK), node(i, j, hi), node(i + 1., j, hi), 0.12);
            wire(s.m.part(DARK), node(i, j, hi), node(i, j + 1., hi), 0.12);
        }
    }
}

fn ground(s: &mut Site, grounds: &Grounds, paths: bool) {
    for pool in &grounds.water {
        let outline: Vec<Vec2> = pool.iter().map(|&p| p.into()).collect();
        for t in triangulate(&outline) {
            face(
                s.m.part(WATER),
                &t.map(|i| point(outline[i], GROUND_TOP_M)),
                Vec3::Y,
            );
        }
    }
    // The street survey draws these at Present.
    if !paths || !s.near() {
        return;
    }
    for path in &grounds.paths {
        let road = path.width > 4.;
        let (c, y) = if road {
            (ASPHALT, GROUND_TOP_M + 0.05)
        } else {
            (PAVING, GROUND_TOP_M + 0.01)
        };
        for w in path.at.windows(2) {
            let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
            let Some(d) = (b - a).try_normalize() else {
                continue;
            };
            let (along, side) = (d * path.width * 0.35, d.perp() * path.width / 2.);
            let strip = [
                a - along - side,
                b + along - side,
                b + along + side,
                a - along + side,
            ];
            face(s.m.part(c), &strip.map(|p| point(p, y)), Vec3::Y);
        }
    }
}

fn tree(s: &mut Site, i: usize, [x, z]: [f32; 2]) {
    let h = 9. + (i * 7 % 6) as f32;
    let r = h * 0.34;
    let n = s.steps(5, 4, 3);
    if s.full() {
        let trunk = [point(Vec2::new(x, z), 0.), Vec3::new(x, h * 0.45, z)];
        wire(s.m.part(POST), trunk[0], trunk[1], 0.028 * h);
    }
    castles::round(
        &mut s.m,
        LEAVES[i % 3],
        Vec2::new(x, z),
        &[
            (r * 0.5, h * 0.26),
            (r, h * 0.54),
            (r * 0.74, h * 0.83),
            (0., h),
        ],
        n,
    );
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    let grounds = SURVEY.sites.get(id)?;
    let year = match s.phase {
        Some(phase) => Some(CalendarYear(phase.parse().ok()?)),
        None => None,
    };
    let stands = |from: i32| year.is_none_or(|y| from <= y.get());
    ground(s, grounds, year.is_some());
    for building in grounds.buildings.iter().filter(|b| stands(b.from)) {
        if building.facade == Facade::Library {
            let platform = building.blocks.iter().find(|b| b.lo > 0.)?.outline();
            let mid = platform.iter().sum::<Vec2>() / platform.len() as f32;
            library(s, mid.into(), building.topped.is_none_or(stands));
            continue;
        }
        for block in &building.blocks {
            if block.from.is_some_and(|from| !stands(from)) {
                continue;
            }
            let mut facade = block.facade.unwrap_or(building.facade);
            // The lattice wraps the laboratories alone; the institute's tower is plain glass.
            if facade == Facade::Honeycomb && block.hi != 20. {
                facade = Facade::Glass;
            }
            block.raise(s, facade, building.storey);
            let area = Block::area(&block.outline()).abs();
            if facade == Facade::Panel && area > 4000. {
                vault(s, &block.outline(), block.hi);
            } else if building.name.starts_with("Physical") && block.hi == 20. {
                if s.full() {
                    space_frame(s, block);
                }
            } else if let (Some([x, z, l, w]), true) = (block.plant, s.near()) {
                s.block(MACHINE, [x, z, l, w], block.hi, block.hi + 3.);
            }
        }
    }
    if s.near() {
        for (i, p) in grounds.trees.iter().enumerate() {
            tree(s, i, *p);
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::super::tests::{at, occupied};

    /// A point of the core site by its place on the campus grid.
    fn core([x, z]: [f32; 2]) -> [f32; 2] {
        [x - 24., z - 48.]
    }

    #[test]
    fn the_library_gains_its_last_three_floors() {
        let [x, z] = core([-35.5, 203.]);
        for (year, seventh, tenth) in [
            (1960, false, false),
            (1965, true, false),
            (1991, true, true),
        ] {
            let campus = at("university-of-waterloo", year);
            assert_eq!(occupied(&campus, x + 12., 24., z), seventh, "{year}");
            assert_eq!(occupied(&campus, x + 12., 38., z), tenth, "{year}");
        }
        // The cube floats: its foot is wider than the storey under it.
        let campus = at("university-of-waterloo", 2026);
        assert!(!occupied(&campus, x + 15.5, 14., z));
        assert!(occupied(&campus, x + 15.5, 18., z));
    }

    #[test]
    fn buildings_stand_from_the_year_they_opened() {
        for (site, [x, z], y, opened) in [
            ("university-of-waterloo", core([-35., -90.]), 18., 1972),
            ("university-of-waterloo", core([119., -60.]), 10., 1988),
            ("university-of-waterloo", core([-80., -2.]), 26., 2012),
            ("university-of-waterloo", core([281., -30.]), 20., 2012),
            ("waterloo-east-campus", [-62., 43.], 28., 2019),
        ] {
            for year in [1991, 2026] {
                let there = occupied(&at(site, year), x, y, z);
                assert_eq!(there, year >= opened, "{site} {x} {z} in {year}");
            }
        }
    }

    #[test]
    fn the_footbridge_over_the_railway_is_flown_under() {
        // Its deck hangs two storeys up, between Engineering 3 and the railway's far side.
        let spans = |year| {
            at("university-of-waterloo", year)
                .colliders
                .iter()
                .any(|b| {
                    let foot = b.centre.y - b.half.y;
                    (175. ..240.).contains(&b.centre.x)
                        && (-40. ..0.).contains(&b.centre.z)
                        && (foot - 8.).abs() < 0.1
                })
        };
        assert!(!spans(1991) && spans(2026));
    }

    #[test]
    fn paths_leave_present_day_ground_to_the_street_survey() {
        let level = |year| {
            at("university-of-waterloo", year)
                .triangles()
                .filter(|t| t.iter().all(|p| p.y > 0.5 && p.y < 0.7) && t[0].z.abs() < 400.)
                .count()
        };
        // At Present only the creek and the ponds lie on the ground.
        assert!(level(1991) > level(2026) * 4);
    }
}
