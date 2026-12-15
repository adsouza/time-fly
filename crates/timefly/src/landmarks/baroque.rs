//! A palace and its formal gardens on terraces (landmark plan Task 26): Versailles, laid out
//! by Le Nôtre down the slope from the palace to the Grand Canal (`formal_garden`).
//!
//! Model space as [`super::models`]: `+x` along the entry's yaw, `+z` across it, `+y` up from
//! the pad. The site is a set of terraces ("pads"), each its own landmark entry on its own pad
//! at its own level; an entry draws one of them, named by `pad`, from the site file under
//! `data/landmarks/sites/` named by `site`. Each terrace draws:
//!
//! - its **floor** over the whole footprint, gravel walks or grass, laid just over the seat;
//!   a terrace below laid later blends its shoulder into this one's edge, and the floor and
//!   the terrace walls hide the cut;
//! - **lawns**, **flower beds**, **groves** (bosquets: a dark floor under crowns on a jittered
//!   lattice) and clipped **hedges** (the parterres' box embroidery), from the survey;
//! - **water** in stone rims: basins and the canal;
//! - lone **trees** and **tree rows** along the walks;
//! - **buildings**: boxes (`rect`, along the axes) with flat roofs behind a balustrade,
//!   mansards, hipped roofs or walkable terraces, or surveyed outlines (`ring`) with flat roofs;
//! - **walls** on a terrace's edge, dropping to the terrace below (an arcade where they front a
//!   gallery: the Orangerie), and **stairs** climbing from a terrace to the one above.
//!
//! Each piece stands from its `from` year until its `until` year (exclusive): the stage's
//! `year` picks what stands. The trees take the stage's `trees` size: the groves were felled
//! and replanted in 1774–1775 and again after the storms of 1990 and 1999.

use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};
use timefly_core::deep_time::CalendarYear;

use super::models::{GROUND_TOP_M, Lod, Model, jitter};
use super::parts::{block, face, triangulate};
use crate::geometry::Builder;

/// The surveyed sites, by name.
const SITES: &[(&str, &str)] = &[(
    "versailles",
    include_str!("../../../../data/landmarks/sites/versailles.json"),
)];

/// Versailles' pale limestone, Louis XIII's brick, the slate of the mansards, the lead of the
/// flat roofs behind their balustrades, and the Grand Trianon's pink marble.
pub const STONE: [u8; 3] = [214, 204, 180];
pub const BRICK: [u8; 3] = [164, 84, 64];
pub const SLATE: [u8; 3] = [78, 84, 96];
const LEAD: [u8; 3] = [128, 130, 132];
pub const PINK: [u8; 3] = [190, 124, 120];
/// Windows and arcades.
const OPENING: [u8; 3] = [52, 50, 54];
/// The walks' gravel, a mown lawn, the beds' flowers, the box hedges, the groves' floor and
/// crowns, trunks, the basins' water and their stone rims.
pub const GRAVEL: [u8; 3] = [208, 198, 172];
pub const LAWN: [u8; 3] = [98, 142, 66];
const BED: [u8; 3] = [178, 118, 116];
const HEDGE: [u8; 3] = [46, 80, 42];
pub const GROVE_FLOOR: [u8; 3] = [58, 76, 46];
const CROWN: [u8; 3] = [52, 86, 46];
const TRUNK: [u8; 3] = [76, 62, 50];
pub const WATER: [u8; 3] = [72, 102, 116];
const RIM: [u8; 3] = [196, 188, 168];
/// The marble court's paving.
const MARBLE: [u8; 3] = [176, 172, 168];

/// The heights (m over the seat) of the laid surfaces, each clear of the one under it: the
/// floor just over the seat, then lawns and groves, beds, a court's paving, and the water
/// over its rim.
const FLOOR_Y: f32 = GROUND_TOP_M + 0.01;
const GROVE_Y: f32 = 0.62;
const LAWN_Y: f32 = 0.66;
const BED_Y: f32 = 0.70;
const COURT_Y: f32 = 0.85;
const RIM_Y: f32 = 0.95;
const WATER_Y: f32 = 1.05;
/// A clipped box hedge's top and width (m).
const HEDGE_M: [f32; 2] = [1.5, 0.8];
/// A balustrade's height over a roof or a terrace, and a terrace wall's thickness (m).
const BALUSTRADE_M: f32 = 1.1;
const WALL_M: f32 = 1.5;
/// A storey (m) and the window bays' spacing along a façade.
const STOREY_M: f32 = 6.5;
const BAY_M: f32 = 5.0;
/// A stair's tread rise (m): a step every this much height.
const STEP_RISE_M: f32 = 0.5;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Trees {
    /// Just planted: the 1670s, after 1775 and after 1999.
    Young,
    /// Half grown.
    Medium,
    /// Full grown.
    Mature,
}

impl Trees {
    /// The crown's radius, the crown's height over the ground, and the groves' spacing (m).
    fn size(self) -> (f32, f32, f32) {
        match self {
            Trees::Young => (2.2, 4.5, 6.0),
            Trees::Medium => (4.0, 9.0, 8.0),
            Trees::Mature => (5.5, 16.0, 10.0),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stage {
    site: String,
    pad: String,
    year: CalendarYear,
    trees: Trees,
    #[serde(default)]
    seed: u32,
}

/// When a piece stands: from `from` until `until` (exclusive).
#[derive(Clone, Copy, Default, Deserialize)]
struct Dated {
    #[serde(default = "always")]
    from: i32,
    #[serde(default = "never")]
    until: i32,
}

fn always() -> i32 {
    i32::MIN
}

fn never() -> i32 {
    i32::MAX
}

impl Dated {
    fn stands(&self, year: CalendarYear) -> bool {
        (self.from..self.until).contains(&year)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Roof {
    /// Lead behind a balustrade (the garden front).
    Flat,
    /// A walkable terrace over a gallery: gravel behind a balustrade.
    Terrace,
    /// A slate mansard: a steep lower slope and a low hip over it.
    Mansard,
    /// A hipped slate roof.
    Hip,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Finish {
    Stone,
    Brick,
    Pink,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Building {
    /// `[x, z, length, width]` along the axes, or
    #[serde(default)]
    rect: Option<[f32; 4]>,
    /// a surveyed outline (flat roofed).
    #[serde(default)]
    ring: Option<Vec<[f32; 2]>>,
    /// The walls' top (m), to the cornice.
    top_m: f32,
    roof: Roof,
    /// The roof's height over the cornice (m), for a mansard or a hip.
    roof_m: f32,
    finish: Finish,
    #[serde(flatten)]
    dated: Dated,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Patch {
    ring: Vec<[f32; 2]>,
    #[serde(flatten)]
    dated: Dated,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Water {
    ring: Vec<[f32; 2]>,
    /// The rim's outer edge.
    rim: Vec<[f32; 2]>,
    #[serde(flatten)]
    dated: Dated,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    line: Vec<[f32; 2]>,
    #[serde(flatten)]
    dated: Dated,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Wall {
    line: Vec<[f32; 2]>,
    /// How far (m) the terrace below lies under this one.
    drop_m: f32,
    #[serde(default)]
    arcade: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stair {
    /// The foot's middle, on this terrace.
    foot_m: [f32; 2],
    /// Which way the flight climbs: `+x`, `-x`, `+z` or `-z`.
    up: String,
    width_m: f32,
    run_m: f32,
    rise_m: f32,
    #[serde(flatten)]
    dated: Dated,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Floor {
    Gravel,
    Grass,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pad {
    name: String,
    half_m: [f32; 2],
    floor: Floor,
    buildings: Vec<Building>,
    waters: Vec<Water>,
    #[serde(default)]
    lawns: Vec<Patch>,
    #[serde(default)]
    beds: Vec<Patch>,
    #[serde(default)]
    woods: Vec<Patch>,
    #[serde(default)]
    courts: Vec<Patch>,
    #[serde(default)]
    hedges: Vec<Line>,
    #[serde(default)]
    trees: Vec<[f32; 2]>,
    #[serde(default)]
    rows: Vec<Line>,
    #[serde(default)]
    walls: Vec<Wall>,
    #[serde(default)]
    stairs: Vec<Stair>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Site {
    pads: Vec<Pad>,
}

impl Site {
    fn named(name: &str) -> Option<Self> {
        let (_, text) = SITES.iter().find(|(n, _)| *n == name)?;
        serde_json::from_str(text).ok()
    }
}

fn outline(ring: &[[f32; 2]]) -> Vec<Vec2> {
    ring.iter().map(|&[x, z]| Vec2::new(x, z)).collect()
}

/// A hash in `[0, 1)`.
fn unit(seed: u32, k: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}

/// A simple polygon laid flat at `y`, facing up.
fn flat(b: &mut Builder, ring: &[Vec2], y: f32) {
    if ring.len() < 3 {
        return;
    }
    for t in triangulate(ring) {
        let pts: Vec<Vec3> = t
            .iter()
            .map(|&i| Vec3::new(ring[i].x, y, ring[i].y))
            .collect();
        face(b, &pts, Vec3::Y);
    }
}

/// Whether `p` lies inside `ring` (even-odd).
fn inside(ring: &[Vec2], p: Vec2) -> bool {
    let mut odd = false;
    let mut j = ring.len() - 1;
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[j]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            odd = !odd;
        }
        j = i;
    }
    odd
}

/// The sides of `ring` from `y0` to `y1`, each facing away from the ring's inside.
fn sides(b: &mut Builder, ring: &[Vec2], y0: f32, y1: f32) {
    let area: f32 = (0..ring.len())
        .map(|i| ring[i].perp_dot(ring[(i + 1) % ring.len()]))
        .sum();
    for i in 0..ring.len() {
        let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
        let e = q - p;
        if e.length_squared() < 1e-6 {
            continue;
        }
        // Outward is to the right of an anticlockwise edge in (x, z).
        let n = if area > 0.0 {
            Vec2::new(e.y, -e.x)
        } else {
            Vec2::new(-e.y, e.x)
        };
        face(
            b,
            &[
                Vec3::new(p.x, y0, p.y),
                Vec3::new(q.x, y0, q.y),
                Vec3::new(q.x, y1, q.y),
                Vec3::new(p.x, y1, p.y),
            ],
            Vec3::new(n.x, 0.0, n.y),
        );
    }
}

/// A frustum from the rectangle `lo` (centre, half size) at `y0` to `hi` at `y1`: its sloping
/// sides and, when `cap`, its top.
fn frustum(b: &mut Builder, c: Vec2, lo: Vec2, y0: f32, hi: Vec2, y1: f32, cap: bool) {
    let corners = |h: Vec2, y: f32| {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(sx, sz)| Vec3::new(c.x + sx * h.x, y, c.y + sz * h.y))
    };
    let (a, t) = (corners(lo, y0), corners(hi, y1));
    let outs = [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_X];
    for k in 0..4 {
        let j = (k + 1) % 4;
        let out = outs[k] + Vec3::Y * 0.5;
        if (t[k] - t[j]).length_squared() < 1e-6 {
            face(b, &[a[k], a[j], t[k]], out);
        } else {
            face(b, &[a[k], a[j], t[j], t[k]], out);
        }
    }
    if cap {
        face(b, &t, Vec3::Y);
    }
}

/// The parts one terrace draws, by colour.
#[derive(Default)]
struct Parts {
    floor: Builder,
    lawn: Builder,
    bed: Builder,
    grove: Builder,
    court: Builder,
    hedge: Builder,
    rim: Builder,
    water: Builder,
    stone: Builder,
    brick: Builder,
    pink: Builder,
    slate: Builder,
    lead: Builder,
    gravel_roof: Builder,
    opening: Builder,
    trunk: Builder,
    crowns: [Builder; 3],
}

impl Parts {
    fn walls(&mut self, f: Finish) -> &mut Builder {
        match f {
            Finish::Stone => &mut self.stone,
            Finish::Brick => &mut self.brick,
            Finish::Pink => &mut self.pink,
        }
    }
}

/// Dark window bays along the long sides of a box `c` ± `half`, a row per storey, standing
/// just proud of the walls.
fn windows(b: &mut Builder, c: Vec2, half: Vec2, top: f32) {
    let storeys = ((top - 1.0) / STOREY_M).floor().max(1.0) as usize;
    for (axis_len, along_x) in [(half.x, true), (half.y, false)] {
        if axis_len < 2.0 * BAY_M {
            continue;
        }
        let bays = (2.0 * axis_len / BAY_M).floor() as usize;
        let start = -axis_len + (2.0 * axis_len - (bays - 1) as f32 * BAY_M) / 2.0;
        for side in [-1.0f32, 1.0] {
            for s in 0..storeys {
                let y0 = 1.6 + s as f32 * STOREY_M;
                let y1 = (y0 + 0.55 * STOREY_M).min(top - 0.8);
                if y1 <= y0 {
                    continue;
                }
                for k in 0..bays {
                    let t = start + k as f32 * BAY_M;
                    let (p, q, out) = if along_x {
                        let z = c.y + side * (half.y + 0.05);
                        (
                            Vec2::new(c.x + t - 0.7, z),
                            Vec2::new(c.x + t + 0.7, z),
                            Vec3::new(0.0, 0.0, side),
                        )
                    } else {
                        let x = c.x + side * (half.x + 0.05);
                        (
                            Vec2::new(x, c.y + t - 0.7),
                            Vec2::new(x, c.y + t + 0.7),
                            Vec3::new(side, 0.0, 0.0),
                        )
                    };
                    face(
                        b,
                        &[
                            Vec3::new(p.x, y0, p.y),
                            Vec3::new(q.x, y0, q.y),
                            Vec3::new(q.x, y1, q.y),
                            Vec3::new(p.x, y1, p.y),
                        ],
                        out,
                    );
                }
            }
        }
    }
}

/// A building: its walls up from under the seat, its roof, and at full detail its windows.
fn building(p: &mut Parts, m: &mut Model, bd: &Building, lod: Lod) {
    let top = bd.top_m;
    if let Some([x, z, l, w]) = bd.rect {
        let (c, half) = (Vec2::new(x, z), Vec2::new(l / 2.0, w / 2.0));
        let walls = p.walls(bd.finish);
        block(
            walls,
            Vec3::new(c.x - half.x, -1.0, c.y - half.y),
            Vec3::new(c.x + half.x, top, c.y + half.y),
        );
        match bd.roof {
            Roof::Flat | Roof::Terrace => {
                // The roof just under the balustrade's top, the balustrade round it.
                let roof = if bd.roof == Roof::Flat {
                    &mut p.lead
                } else {
                    &mut p.gravel_roof
                };
                let inset = (half - 0.6).max(Vec2::splat(0.1));
                frustum(roof, c, inset, top + 0.01, inset, top + 0.02, true);
                let stone = &mut p.stone;
                for (lo, hi) in [
                    (
                        Vec2::new(c.x - half.x, c.y - half.y),
                        Vec2::new(c.x + half.x, c.y - half.y + 0.5),
                    ),
                    (
                        Vec2::new(c.x - half.x, c.y + half.y - 0.5),
                        Vec2::new(c.x + half.x, c.y + half.y),
                    ),
                    (
                        Vec2::new(c.x - half.x, c.y - half.y),
                        Vec2::new(c.x - half.x + 0.5, c.y + half.y),
                    ),
                    (
                        Vec2::new(c.x + half.x - 0.5, c.y - half.y),
                        Vec2::new(c.x + half.x, c.y + half.y),
                    ),
                ] {
                    block(
                        stone,
                        Vec3::new(lo.x, top, lo.y),
                        Vec3::new(hi.x, top + BALUSTRADE_M, hi.y),
                    );
                }
            }
            Roof::Mansard => {
                // The steep lower slope to 70% of the height, set in a fifth of the roof's
                // height on each side; a low hip to the ridge.
                let (h1, h2) = (0.7 * bd.roof_m, 0.3 * bd.roof_m);
                let mid = (half - 0.2 * bd.roof_m).max(Vec2::splat(0.5));
                let ridge = Vec2::new(
                    (mid.x - mid.y + 0.3).max(0.3),
                    (mid.y - mid.x + 0.3).max(0.3),
                );
                frustum(&mut p.slate, c, half, top, mid, top + h1, false);
                frustum(&mut p.slate, c, mid, top + h1, ridge, top + h1 + h2, true);
            }
            Roof::Hip => {
                let ridge = Vec2::new(
                    (half.x - half.y + 0.3).max(0.3),
                    (half.y - half.x + 0.3).max(0.3),
                );
                frustum(&mut p.slate, c, half, top, ridge, top + bd.roof_m, true);
            }
        }
        if lod == Lod::Full {
            windows(&mut p.opening, c, half, top);
        }
        let roof_top = top
            + match bd.roof {
                Roof::Flat | Roof::Terrace => BALUSTRADE_M,
                _ => bd.roof_m,
            };
        m.collide(
            Vec3::new(c.x, roof_top / 2.0, c.y),
            Vec3::new(2.0 * half.x, roof_top, 2.0 * half.y),
        );
    } else if let Some(ring) = &bd.ring {
        let ring = outline(ring);
        if ring.len() < 3 {
            return;
        }
        sides(p.walls(bd.finish), &ring, -1.0, top + BALUSTRADE_M);
        flat(&mut p.lead, &ring, top + BALUSTRADE_M);
        let (lo, hi) = ring.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), q| {
            (lo.min(*q), hi.max(*q))
        });
        let h = top + BALUSTRADE_M;
        m.collide(
            Vec3::new((lo.x + hi.x) / 2.0, h / 2.0, (lo.y + hi.y) / 2.0),
            Vec3::new(hi.x - lo.x, h, hi.y - lo.y),
        );
    }
}

/// A clipped hedge or a wall's run from `a` to `b`, `w` wide, from `y0` to `y1`.
fn run(b: &mut Builder, a: Vec2, c: Vec2, w: f32, y0: f32, y1: f32) {
    let d = c - a;
    let len = d.length();
    if len < 0.05 {
        return;
    }
    let mid = (a + c) / 2.0;
    let turn = Quat::from_rotation_y(-d.y.atan2(d.x));
    b.cuboid(
        Vec3::new(mid.x, (y0 + y1) / 2.0, mid.y),
        Vec3::new(len + w * 0.5, y1 - y0, w),
        turn,
    );
}

/// A terrace wall on this terrace's edge from `a` to `b`, dropping `drop` to the terrace
/// below, with a balustrade over it; an arcade of dark bays down its face where it fronts a
/// gallery.
fn terrace_wall(p: &mut Parts, wall: &Wall, lod: Lod) {
    let pts = outline(&wall.line);
    for w in pts.windows(2) {
        let (a, c) = (w[0], w[1]);
        run(
            &mut p.stone,
            a,
            c,
            WALL_M,
            -wall.drop_m - 1.0,
            FLOOR_Y + BALUSTRADE_M,
        );
        if wall.arcade && lod != Lod::Far {
            // Which side faces down: the one away from the terrace's middle (the origin).
            let d = (c - a).normalize_or_zero();
            let mut n = d.perp();
            if n.dot((a + c) / 2.0) < 0.0 {
                n = -n;
            }
            let len = (c - a).length();
            let bays = (len / BAY_M).floor() as usize;
            for k in 0..bays {
                let t = (k as f32 + 0.5) * len / bays as f32;
                let q = a + d * t + n * (WALL_M / 2.0 + 0.05);
                let (u, v) = (q - d * 1.2, q + d * 1.2);
                let (y0, y1) = (-wall.drop_m + 1.0, -wall.drop_m + 0.65 * wall.drop_m);
                face(
                    &mut p.opening,
                    &[
                        Vec3::new(u.x, y0, u.y),
                        Vec3::new(v.x, y0, v.y),
                        Vec3::new(v.x, y1, v.y),
                        Vec3::new(u.x, y1, u.y),
                    ],
                    Vec3::new(n.x, 0.0, n.y),
                );
            }
        }
    }
}

/// A flight of steps from its foot on this terrace up to the terrace above, between side
/// walls.
fn stair(p: &mut Parts, s: &Stair) {
    let (dir, across) = match s.up.as_str() {
        "+x" => (Vec2::X, Vec2::Y),
        "-x" => (Vec2::NEG_X, Vec2::Y),
        "+z" => (Vec2::Y, Vec2::X),
        _ => (Vec2::NEG_Y, Vec2::X),
    };
    let foot = Vec2::from(s.foot_m);
    let steps = (s.rise_m / STEP_RISE_M).ceil().max(1.0) as usize;
    let tread = s.run_m / steps as f32;
    let half_w = s.width_m / 2.0;
    for k in 0..steps {
        // Step k covers the flight from its own tread to the head, as high as its riser.
        let from = foot + dir * (k as f32 * tread);
        let to = foot + dir * s.run_m;
        let a = from - across * half_w;
        let c = to + across * half_w;
        let y = FLOOR_Y + (k + 1) as f32 * s.rise_m / steps as f32;
        block(
            &mut p.stone,
            Vec3::new(a.x.min(c.x), -1.0, a.y.min(c.y)),
            Vec3::new(a.x.max(c.x), y, a.y.max(c.y)),
        );
    }
    for side in [-1.0f32, 1.0] {
        let edge = across * (half_w + WALL_M / 2.0) * side;
        run(
            &mut p.stone,
            foot + edge,
            foot + dir * s.run_m + edge,
            WALL_M,
            -1.0,
            FLOOR_Y + s.rise_m + BALUSTRADE_M,
        );
    }
}

/// A tree: a crown jittered in size about `size` (radius, height to its top), over a trunk
/// at full detail.
fn tree(p: &mut Parts, at: Vec2, size: (f32, f32), k: u32, seed: u32, lod: Lod) {
    let r = size.0 * (0.8 + 0.4 * unit(seed ^ 0x51, k));
    let top = size.1 * (0.85 + 0.3 * unit(seed ^ 0x77, k));
    let c = Vec3::new(at.x, LAWN_Y + top - 0.8 * r, at.y);
    crown(&mut p.crowns[(k % 3) as usize], c, r);
    if lod == Lod::Full {
        let t = 0.15 + 0.04 * r;
        block(
            &mut p.trunk,
            Vec3::new(at.x - t, 0.0, at.y - t),
            Vec3::new(at.x + t, c.y - 0.5 * r, at.y + t),
        );
    }
}

/// A tree crown: an octahedron, flattened a little.
fn crown(b: &mut Builder, c: Vec3, r: f32) {
    let h = 0.8 * r;
    let p = [
        c + Vec3::new(r, 0.0, 0.0),
        c + Vec3::new(0.0, 0.0, r),
        c + Vec3::new(-r, 0.0, 0.0),
        c + Vec3::new(0.0, 0.0, -r),
        c + Vec3::new(0.0, h, 0.0),
        c + Vec3::new(0.0, -h, 0.0),
    ];
    b.add(
        &p,
        &[
            [0, 4, 1],
            [1, 4, 2],
            [2, 4, 3],
            [3, 4, 0],
            [1, 5, 0],
            [2, 5, 1],
            [3, 5, 2],
            [0, 5, 3],
        ],
    );
}

/// The crowns over a grove, on a jittered lattice inside its outline.
fn grove(p: &mut Parts, ring: &[Vec2], size: (f32, f32, f32), seed: u32, lod: Lod) {
    let (r, top, spacing) = size;
    let (spacing, grow) = match lod {
        Lod::Full => (spacing, 1.0),
        Lod::Mid => (spacing * 1.6, 1.5),
        Lod::Far => (spacing * 2.6, 2.2),
    };
    let (lo, hi) = ring.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), q| {
        (lo.min(*q), hi.max(*q))
    });
    let (nx, nz) = (
        ((hi.x - lo.x) / spacing).ceil() as u32,
        ((hi.y - lo.y) / spacing).ceil() as u32,
    );
    let base = (lo.x * 7.0 + lo.y * 13.0) as i32 as u32;
    for k in 0..nx * nz {
        let (u, v) = ((k % nx) as f32, (k / nx) as f32);
        let q = Vec2::new(
            lo.x + (u + unit(seed ^ base, 2 * k)) * spacing,
            lo.y + (v + unit(seed ^ base, 2 * k + 1)) * spacing,
        );
        if inside(ring, q) {
            tree(p, q, (r * grow, top), k ^ base, seed, Lod::Far);
        }
    }
}

/// Points every `spacing` along a polyline.
fn along(line: &[Vec2], spacing: f32) -> Vec<Vec2> {
    let mut out = Vec::new();
    let mut carry = 0.0;
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = (b - a).length();
        let mut t = carry;
        while t <= len {
            out.push(a + (b - a) * (t / len.max(1e-6)));
            t += spacing;
        }
        carry = t - len;
    }
    out
}

/// One terrace of a formal garden at one stage.
pub fn formal_garden(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let st: Stage = serde_json::from_value(Value::Object(params.clone())).ok()?;
    let site = Site::named(&st.site)?;
    let pad = site.pads.iter().find(|p| p.name == st.pad)?;
    let year = st.year;
    let size = st.trees.size();
    let mut p = Parts::default();
    let mut m = Model::default();

    // The floor over the whole terrace, and a skirt round it down to the land below.
    let half = Vec2::from(pad.half_m);
    let corners = [
        Vec2::new(-half.x, -half.y),
        Vec2::new(half.x, -half.y),
        Vec2::new(half.x, half.y),
        Vec2::new(-half.x, half.y),
    ];
    let floor = if pad.floor == Floor::Gravel {
        &mut p.floor
    } else {
        &mut p.lawn
    };
    flat(floor, &corners, FLOOR_Y);
    // The floor itself, so a terrace of walks and lawns alone still meets the fly.
    m.collide(
        Vec3::new(0.0, FLOOR_Y / 2.0, 0.0),
        Vec3::new(2.0 * half.x, FLOOR_Y, 2.0 * half.y),
    );

    for (patches, y, which) in [
        (&pad.woods, GROVE_Y, 0),
        (&pad.lawns, LAWN_Y, 1),
        (&pad.beds, BED_Y, 2),
        (&pad.courts, COURT_Y, 3),
    ] {
        for patch in patches.iter().filter(|q| q.dated.stands(year)) {
            let ring = outline(&patch.ring);
            let b = match which {
                0 => &mut p.grove,
                1 => &mut p.lawn,
                2 => &mut p.bed,
                _ => &mut p.court,
            };
            flat(b, &ring, y);
            if which == 0 {
                grove(&mut p, &ring, size, st.seed, lod);
                // The canopy, as the box round the grove.
                let (lo, hi) = ring.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), q| {
                    (lo.min(*q), hi.max(*q))
                });
                let c = (lo + hi) / 2.0;
                m.collide(
                    Vec3::new(c.x, size.1 / 2.0, c.y),
                    Vec3::new(hi.x - lo.x, size.1, hi.y - lo.y),
                );
            }
        }
    }
    for w in pad.waters.iter().filter(|w| w.dated.stands(year)) {
        let (ring, rim) = (outline(&w.ring), outline(&w.rim));
        flat(&mut p.rim, &rim, RIM_Y);
        sides(&mut p.rim, &rim, FLOOR_Y - 0.3, RIM_Y);
        flat(&mut p.water, &ring, WATER_Y);
    }
    if lod == Lod::Full {
        for h in pad.hedges.iter().filter(|h| h.dated.stands(year)) {
            for w in h.line.windows(2) {
                run(
                    &mut p.hedge,
                    Vec2::from(w[0]),
                    Vec2::from(w[1]),
                    HEDGE_M[1],
                    LAWN_Y - 0.1,
                    HEDGE_M[0],
                );
            }
        }
    }
    if lod != Lod::Far {
        let row_size = (size.0, size.1);
        let spacing = if lod == Lod::Full { 8.0 } else { 14.0 };
        let mut k = 0u32;
        for row in pad.rows.iter().filter(|r| r.dated.stands(year)) {
            for q in along(&outline(&row.line), spacing) {
                tree(&mut p, q, row_size, k, st.seed, lod);
                k += 1;
            }
        }
        for &t in &pad.trees {
            tree(&mut p, Vec2::from(t), row_size, k, st.seed, lod);
            k += 1;
        }
    }
    for bd in pad.buildings.iter().filter(|b| b.dated.stands(year)) {
        building(&mut p, &mut m, bd, lod);
    }
    for w in &pad.walls {
        terrace_wall(&mut p, w, lod);
    }
    for s in pad.stairs.iter().filter(|s| s.dated.stands(year)) {
        stair(&mut p, s);
    }

    let crowns: Vec<[u8; 3]> = (0..3).map(|k| jitter(CROWN, st.seed + k, 10)).collect();
    let Parts {
        floor,
        lawn,
        bed,
        grove,
        court,
        hedge,
        rim,
        water,
        stone,
        brick,
        pink,
        slate,
        lead,
        gravel_roof,
        opening,
        trunk,
        crowns: crown_parts,
    } = p;
    for (b, c) in [
        (floor, GRAVEL),
        (lawn, LAWN),
        (bed, BED),
        (grove, GROVE_FLOOR),
        (court, MARBLE),
        (hedge, HEDGE),
        (rim, RIM),
        (water, WATER),
        (stone, STONE),
        (brick, BRICK),
        (pink, PINK),
        (slate, SLATE),
        (lead, LEAD),
        (gravel_roof, GRAVEL),
        (opening, OPENING),
        (trunk, TRUNK),
    ]
    .into_iter()
    .chain(crown_parts.into_iter().zip(crowns))
    {
        if !b.is_empty() {
            m.part(c).append_shifted(&b, Vec3::ZERO);
        }
    }
    Some(m)
}

#[cfg(test)]
#[path = "baroque_tests.rs"]
mod tests;
