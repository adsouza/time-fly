//! A Sinhalese rock citadel (landmark plan Task 25): Sigiriya, Kashyapa I's palace on its
//! granite column, with the lion stair, the mirror-wall gallery and the water gardens, moats and
//! ramparts of the western precinct (`rock_citadel`).
//!
//! Model space as [`super::models`]: `+x` along the entry's yaw, `+z` across it, `+y` up from
//! the pad. The terrain's grid (1′) smooths a column 200 m across away, so the model carries the
//! rock: rings of points climbing from its foot (the debris slope, stepped into the terraced
//! gardens) up the cliff, which overhangs on the west over the gallery, to the summit's edge,
//! capped flat. On and round it:
//!
//! - **Lion terrace:** a shelf on the north side, halfway up, on a buttress of rock; the brick
//!   paws flank the stair, and while `lion` stands, its body and head against the cliff, the
//!   stair climbing in through its mouth.
//! - **Gallery:** the ledge along the west face under the overhang, behind the polished mirror
//!   wall, climbing north to the lion terrace; the frescoes in their pocket above it.
//! - **Summit:** the palace's rooms on a grid round the cistern and the pool, the upper terrace
//!   raised; while `roofs`, the halls stand plastered under tiled roofs, otherwise only footings.
//! - **Precinct:** the moats and garden pools (silted while `overgrown`), the ramparts inside
//!   the moats, the garden axis from the west gate, the boulders at the rock's foot, and the
//!   trees: the forest round the precinct at every stage, the jungle over the gardens while
//!   `overgrown`.
//! - **Stairs:** while `stairs`, the steel stairway up the north face from the paws to the
//!   summit.
//!
//! The site's geometry lives in its own file under `data/landmarks/sites/`, named by `site`.

use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::models::{Lod, Model, jitter};
use super::parts::{face, prism, triangulate, wire};
use crate::geometry::{Builder, oval};

/// The surveyed sites, by name.
const SITES: &[(&str, &str)] = &[(
    "sigiriya",
    include_str!("../../../../data/landmarks/sites/sigiriya.json"),
)];

/// The gneiss of the rock, the terraced gardens' lawns and their retaining walls, and what
/// takes both when the site is abandoned.
const ROCK: [u8; 3] = [116, 102, 90];
const LAWN: [u8; 3] = [104, 138, 70];
const TERRACE_WALL: [u8; 3] = [150, 124, 100];
const FOREST_FLOOR: [u8; 3] = [58, 82, 46];
const SCRUB: [u8; 3] = [82, 96, 64];
/// The lion terrace's paving, the brick of the paws, lion, footings and ramparts' facing, and
/// the lime plaster over the built lion and halls.
const PAVING: [u8; 3] = [168, 156, 136];
pub const BRICK: [u8; 3] = [156, 90, 64];
pub const PLASTER: [u8; 3] = [224, 212, 188];
/// The mirror wall's polished plaster, and the frescoes' ochre ground.
pub const MIRROR: [u8; 3] = [214, 178, 130];
const FRESCO: [u8; 3] = [196, 122, 72];
/// The halls' tiles.
pub const TILE: [u8; 3] = [150, 76, 52];
/// Water, a silted pool, the pools' stone kerbs and the gravel paths.
pub const WATER: [u8; 3] = [60, 92, 90];
pub const SILT: [u8; 3] = [86, 108, 64];
const KERB: [u8; 3] = [150, 140, 122];
const PATH: [u8; 3] = [176, 160, 132];
/// The ramparts' earth, and the grass over them once abandoned.
const EARTH: [u8; 3] = [132, 108, 80];
const GRASSED: [u8; 3] = [96, 114, 64];
/// The boulders, the tree crowns and the steel stairway.
const BOULDER: [u8; 3] = [130, 118, 104];
pub const CROWN: [u8; 3] = [50, 84, 46];
pub const STEEL: [u8; 3] = [70, 70, 74];

/// Water's top over the pad (m), the pools' kerbs and the paths' tops.
const WATER_TOP_M: f32 = super::models::GROUND_TOP_M + 0.05;
const KERB_TOP_M: f32 = 1.0;
const KERB_M: f32 = 1.2;
const PATH_TOP_M: f32 = 0.75;
const PATH_M: f32 = 6.0;
/// A rampart's height (m) and its widths at the foot and on top, as built and once slumped.
const RAMPART_M: [f32; 3] = [6.0, 16.0, 5.0];
const SLUMPED_M: [f32; 3] = [3.5, 16.0, 7.0];
/// The paws' height (m), the lion's plaster over its brick, and the halls' walls and roofs.
const PAW_M: f32 = 4.5;
const HALL_WALL_M: f32 = 4.5;
const HALL_RIDGE_M: f32 = 2.8;
const FOOTING_M: f32 = 0.9;
const BUILT_FOOTING_M: f32 = 1.4;
const WALL_THICK_M: f32 = 0.8;
/// The upper terrace's rise (m) over the summit.
const UPPER_M: f32 = 3.0;
/// The gallery's floor depth and its mirror wall's height and thickness (m).
const GALLERY_DEPTH_M: f32 = 1.2;
const MIRROR_M: f32 = 2.6;
const MIRROR_THICK_M: f32 = 0.6;
/// A crown's centre over the ground, as a share of its radius above the trunk's 6 m.
const TRUNK_M: f32 = 6.0;
/// The stairway's flights: how many zigzags from the terrace to the summit, and how far (m)
/// out from the face they hang.
const FLIGHTS: usize = 9;
const STAIR_OUT_M: f32 = 2.0;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stage {
    site: String,
    #[serde(default)]
    lion: bool,
    #[serde(default)]
    paws: bool,
    #[serde(default)]
    roofs: bool,
    #[serde(default)]
    overgrown: bool,
    #[serde(default)]
    stairs: bool,
    #[serde(default)]
    seed: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Site {
    rock: Rock,
    buttress: Loft,
    lion: Lion,
    /// The gallery's points from south to north: `[inner x, z, outer x, z, floor y]`.
    gallery_m: Vec<[f32; 5]>,
    /// The frescoes' panels, each four `[x, y, z]` corners.
    fresco_m: Vec<[[f32; 3]; 4]>,
    summit: Summit,
    waters: Vec<Water>,
    ramparts_m: Vec<Vec<[f32; 2]>>,
    paths_m: Vec<Vec<[f32; 2]>>,
    /// `[x, z, radius, height]`.
    boulders_m: Vec<[f32; 4]>,
    /// `[x, z, radius]`.
    grove_m: Vec<[f32; 3]>,
    jungle_m: Vec<[f32; 3]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ring {
    y_m: f32,
    ring_m: Vec<[f32; 2]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Loft {
    rings: Vec<Ring>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rock {
    centre_m: [f32; 2],
    rings: Vec<Ring>,
    /// What each band between two rings is: `rock`, `lawn` or `wall`.
    stuff: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lion {
    terrace_m: f32,
    /// Oriented boxes `[x, z, length out from the face, width, turn°]`.
    paws_m: Vec<[f32; 5]>,
    body_m: [f32; 5],
    body_top_m: f32,
    head_m: [f32; 5],
    head_y_m: [f32; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Summit {
    top_m: f32,
    cistern_m: Vec<[f32; 2]>,
    pool_m: Vec<[f32; 2]>,
    terrace_m: Vec<[f32; 2]>,
    /// `[x0, z0, x1, z1]`.
    rooms_m: Vec<[f32; 4]>,
    halls_m: Vec<[f32; 4]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Water {
    outline_m: Vec<[f32; 2]>,
    /// A garden pool with a stone kerb (silts up when abandoned), not a moat.
    kerb: bool,
}

impl Site {
    fn named(name: &str) -> Option<Self> {
        let (_, text) = SITES.iter().find(|(n, _)| *n == name)?;
        serde_json::from_str(text).ok()
    }
}

fn v2(p: [f32; 2]) -> Vec2 {
    Vec2::new(p[0], p[1])
}

/// Whether `p` lies inside the polygon `poly` (even-odd).
fn inside(poly: &[[f32; 2]], p: Vec2) -> bool {
    let mut odd = false;
    for i in 0..poly.len() {
        let (a, b) = (v2(poly[i]), v2(poly[(i + 1) % poly.len()]));
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            odd = !odd;
        }
    }
    odd
}

/// The bands between successive rings (each the same length, taken every `step` points), each
/// band facing out along its own slope from `centre`; a band from `colours`.
fn loft(m: &mut Model, rings: &[Ring], centre: Vec2, step: usize, colours: &[[u8; 3]]) {
    for (k, w) in rings.windows(2).enumerate() {
        let b = m.part(colours[k.min(colours.len() - 1)]);
        let (lo, hi) = (&w[0], &w[1]);
        let n = lo.ring_m.len().min(hi.ring_m.len());
        let idx: Vec<usize> = (0..n).step_by(step).collect();
        for (a, &i) in idx.iter().enumerate() {
            let j = idx[(a + 1) % idx.len()];
            let (p0, p1, q0, q1) = (
                v2(lo.ring_m[i]),
                v2(lo.ring_m[j]),
                v2(hi.ring_m[i]),
                v2(hi.ring_m[j]),
            );
            let mid = (p0 + p1 + q0 + q1) / 4.0;
            let radial = (mid - centre).normalize_or(Vec2::X);
            let (r0, r1) = (
                ((p0 + p1) / 2.0 - centre).length(),
                ((q0 + q1) / 2.0 - centre).length(),
            );
            let out = Vec3::new(radial.x, 0.0, radial.y) * (hi.y_m - lo.y_m) + Vec3::Y * (r0 - r1);
            let at = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
            face(
                b,
                &[
                    at(p0, lo.y_m),
                    at(p1, lo.y_m),
                    at(q1, hi.y_m),
                    at(q0, hi.y_m),
                ],
                out,
            );
        }
    }
}

/// The top ring, taken every `step` points, filled flat.
fn cap(b: &mut Builder, ring: &Ring, step: usize) {
    let pts: Vec<Vec2> = ring.ring_m.iter().step_by(step).map(|p| v2(*p)).collect();
    for t in triangulate(&pts) {
        let p: Vec<Vec3> = t
            .iter()
            .map(|&i| Vec3::new(pts[i].x, ring.y_m, pts[i].y))
            .collect();
        face(b, &p, Vec3::Y);
    }
}

/// A closed solid between a quad `lo` and the quad `hi` over it (corners in the same order).
fn hexa(b: &mut Builder, lo: [Vec3; 4], hi: [Vec3; 4]) {
    let c = (lo.iter().chain(hi.iter()).copied().sum::<Vec3>()) / 8.0;
    let mut quad = |q: [Vec3; 4]| {
        let mid = q.iter().copied().sum::<Vec3>() / 4.0;
        let n = (q[1] - q[0]).cross(q[2] - q[0]);
        let out = if n.length_squared() > 1e-9 {
            mid - c
        } else {
            Vec3::Y
        };
        face(b, &q, out);
    };
    quad(lo);
    quad(hi);
    for k in 0..4 {
        let j = (k + 1) % 4;
        quad([lo[k], lo[j], hi[j], hi[k]]);
    }
}

/// An oriented box `[x, z, length, width, turn°]` from `y0` to `y1`, its length along the turn.
fn oriented(b: &mut Builder, [x, z, l, w, turn]: [f32; 5], y0: f32, y1: f32) {
    b.cuboid(
        Vec3::new(x, (y0 + y1) / 2.0, z),
        Vec3::new(l, y1 - y0, w),
        Quat::from_rotation_y(-turn.to_radians()),
    );
}

/// A bank along `p`–`q`, `foot` wide at the bottom and `top_w` on top, from `y0` to `y0 + h`,
/// run out half its foot past each end so the joints close.
fn bank(b: &mut Builder, p: Vec2, q: Vec2, y0: f32, [h, foot, top_w]: [f32; 3]) {
    let d = (q - p).normalize_or(Vec2::X);
    let s = Vec2::new(-d.y, d.x);
    let (p, q) = (p - d * foot / 2.0, q + d * foot / 2.0);
    let at = |c: Vec2, off: f32, y: f32| {
        let o = c + s * off;
        Vec3::new(o.x, y, o.y)
    };
    let (f, t) = (foot / 2.0, top_w / 2.0);
    hexa(
        b,
        [at(p, -f, y0), at(q, -f, y0), at(q, f, y0), at(p, f, y0)],
        [
            at(p, -t, y0 + h),
            at(q, -t, y0 + h),
            at(q, t, y0 + h),
            at(p, t, y0 + h),
        ],
    );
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
            [0, 1, 5],
            [1, 2, 5],
            [2, 3, 5],
            [3, 0, 5],
        ],
    );
}

fn rock(m: &mut Model, site: &Site, st: &Stage, lod: Lod) {
    let r = &site.rock;
    let step = match lod {
        Lod::Full => 1,
        Lod::Mid => 2,
        Lod::Far => 4,
    };
    let colours: Vec<[u8; 3]> = r
        .stuff
        .iter()
        .enumerate()
        .map(|(k, s)| match (s.as_str(), st.overgrown) {
            ("lawn", false) => LAWN,
            ("lawn", true) => FOREST_FLOOR,
            ("wall", false) => TERRACE_WALL,
            ("wall", true) => SCRUB,
            _ => jitter(ROCK, st.seed + k as u32, 6),
        })
        .collect();
    let centre = v2(r.centre_m);
    loft(m, &r.rings, centre, step, &colours);
    if let Some(top) = r.rings.last() {
        cap(m.part(ROCK), top, step);
    }
    // The buttress under the lion terrace, its top paved.
    let b = &site.buttress;
    let bc = b.rings.last().map_or(centre, |top| {
        top.ring_m.iter().map(|p| v2(*p)).sum::<Vec2>() / top.ring_m.len() as f32
    });
    loft(m, &b.rings, bc, 1, &[ROCK]);
    if let Some(top) = b.rings.last() {
        cap(m.part(PAVING), top, 1);
    }
    // Colliders: each band's ring cut into strips along x, each strip as deep as the ring.
    for w in r.rings.windows(2) {
        let pts: Vec<Vec2> = w[0].ring_m.iter().map(|p| v2(*p)).collect();
        let (x0, x1) = pts
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.x), b.max(p.x)));
        let strips = 6;
        for s in 0..strips {
            let (a, c) = (
                x0 + (x1 - x0) * s as f32 / strips as f32,
                x0 + (x1 - x0) * (s + 1) as f32 / strips as f32,
            );
            let (z0, z1) = pts
                .iter()
                .filter(|p| p.x >= a - 1e-3 && p.x <= c + 1e-3)
                .fold((f32::MAX, f32::MIN), |(lo, hi), p| {
                    (lo.min(p.y), hi.max(p.y))
                });
            if z0 < z1 {
                let lo = Vec3::new(a, w[0].y_m, z0);
                let hi = Vec3::new(c, w[1].y_m, z1);
                m.collide((lo + hi) / 2.0, hi - lo);
            }
        }
    }
}

fn lion(m: &mut Model, l: &Lion, st: &Stage, lod: Lod) {
    let y = l.terrace_m;
    if st.paws || st.lion {
        let b = m.part(if st.lion { PLASTER } else { BRICK });
        for p in &l.paws_m {
            oriented(b, *p, y, y + PAW_M);
        }
        if lod == Lod::Full {
            // Three claws at each paw's front.
            let b = m.part(if st.lion { PLASTER } else { BRICK });
            for p in &l.paws_m {
                let (s, c) = p[4].to_radians().sin_cos();
                let (out, side) = (Vec2::new(c, s), Vec2::new(-s, c));
                for k in [-1.0, 0.0, 1.0] {
                    let at =
                        Vec2::new(p[0], p[1]) + out * (p[2] / 2.0 + 0.8) + side * k * p[3] / 3.2;
                    oriented(b, [at.x, at.y, 1.6, 1.4, p[4]], y, y + 1.4);
                }
            }
        }
    }
    if st.lion {
        let b = m.part(PLASTER);
        oriented(b, l.body_m, y, l.body_top_m);
        oriented(b, l.head_m, l.head_y_m[0], l.head_y_m[1]);
        let [x, z, ..] = l.body_m;
        m.collide(
            Vec3::new(x, (y + l.body_top_m) / 2.0, z),
            Vec3::splat(l.body_m[2].min(l.body_m[3])).with_y(l.body_top_m - y),
        );
    }
}

fn gallery(m: &mut Model, site: &Site, st: &Stage) {
    let g = &site.gallery_m;
    let floor = m.part(if st.overgrown { SCRUB } else { PAVING });
    let at = |x: f32, z: f32, y: f32| Vec3::new(x, y, z);
    for w in g.windows(2) {
        let [ax, az, bx, bz, ay] = w[0];
        let [cx, cz, dx, dz, cy] = w[1];
        let top = [
            at(ax, az, ay),
            at(bx, bz, ay),
            at(dx, dz, cy),
            at(cx, cz, cy),
        ];
        let lo = top.map(|p| p - Vec3::Y * GALLERY_DEPTH_M);
        hexa(floor, lo, top);
    }
    let wall = m.part(MIRROR);
    for w in g.windows(2) {
        let [ax, az, bx, bz, ay] = w[0];
        let [cx, cz, dx, dz, cy] = w[1];
        let (o0, o1) = (Vec2::new(bx, bz), Vec2::new(dx, dz));
        let (i0, i1) = (
            o0 + (Vec2::new(ax, az) - o0).normalize_or(Vec2::X) * MIRROR_THICK_M,
            o1 + (Vec2::new(cx, cz) - o1).normalize_or(Vec2::X) * MIRROR_THICK_M,
        );
        let lo = [
            at(i0.x, i0.y, ay),
            at(o0.x, o0.y, ay),
            at(o1.x, o1.y, cy),
            at(i1.x, i1.y, cy),
        ];
        let hi = lo.map(|p| p + Vec3::Y * MIRROR_M);
        hexa(wall, lo, hi);
    }
    let c = v2(site.rock.centre_m);
    let paint = m.part(FRESCO);
    for q in &site.fresco_m {
        let pts: Vec<Vec3> = q.iter().map(|p| Vec3::new(p[0], p[1], p[2])).collect();
        let mid = pts.iter().copied().sum::<Vec3>() / 4.0;
        face(paint, &pts, Vec3::new(mid.x - c.x, 0.0, mid.z - c.y));
    }
}

/// The four walls of a room `[x0, z0, x1, z1]` from `y0` to `y1`.
fn room(b: &mut Builder, [x0, z0, x1, z1]: [f32; 4], y0: f32, y1: f32) {
    let t = WALL_THICK_M;
    for [a, c, d, e] in [
        [x0, z0, x1, z0 + t],
        [x0, z1 - t, x1, z1],
        [x0, z0 + t, x0 + t, z1 - t],
        [x1 - t, z0 + t, x1, z1 - t],
    ] {
        b.cuboid(
            Vec3::new((a + d) / 2.0, (y0 + y1) / 2.0, (c + e) / 2.0),
            Vec3::new(d - a, y1 - y0, e - c),
            Quat::IDENTITY,
        );
    }
}

/// A hipped roof over `[x0, z0, x1, z1]` from its eaves at `y` up `rise`, overhanging 0.6 m.
fn hip(b: &mut Builder, [x0, z0, x1, z1]: [f32; 4], y: f32, rise: f32) {
    let (x0, z0, x1, z1) = (x0 - 0.6, z0 - 0.6, x1 + 0.6, z1 + 0.6);
    let inset = ((x1 - x0).min(z1 - z0) / 2.0) * 0.9;
    let lo = [
        Vec3::new(x0, y, z0),
        Vec3::new(x1, y, z0),
        Vec3::new(x1, y, z1),
        Vec3::new(x0, y, z1),
    ];
    let hi = [
        Vec3::new(x0 + inset, y + rise, z0 + inset),
        Vec3::new(x1 - inset, y + rise, z0 + inset),
        Vec3::new(x1 - inset, y + rise, z1 - inset),
        Vec3::new(x0 + inset, y + rise, z1 - inset),
    ];
    hexa(b, lo, hi);
}

fn summit(m: &mut Model, s: &Summit, st: &Stage, lod: Lod) {
    let top = s.top_m;
    prism(
        m.part(if st.overgrown { SCRUB } else { PAVING }),
        &s.terrace_m.iter().map(|p| v2(*p)).collect::<Vec<_>>(),
        top - 1.0,
        top + UPPER_M,
        false,
    );
    for (poly, colour) in [(&s.cistern_m, WATER), (&s.pool_m, WATER)] {
        let pts: Vec<Vec2> = poly.iter().map(|p| v2(*p)).collect();
        prism(
            m.part(if st.overgrown { SILT } else { colour }),
            &pts,
            top - 0.5,
            top + 0.15,
            false,
        );
    }
    if lod == Lod::Far {
        return;
    }
    let base = |r: &[f32; 4]| {
        let c = Vec2::new((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
        if inside(&s.terrace_m, c) {
            top + UPPER_M
        } else {
            top
        }
    };
    let footing = if st.roofs { BUILT_FOOTING_M } else { FOOTING_M };
    let b = m.part(BRICK);
    for r in &s.rooms_m {
        if st.roofs && s.halls_m.contains(r) {
            continue;
        }
        let y = base(r);
        room(b, *r, y - 0.5, y + footing);
    }
    if st.roofs {
        let walls = m.part(PLASTER);
        for r in &s.halls_m {
            let y = base(r);
            room(walls, *r, y - 0.5, y + HALL_WALL_M);
        }
        let roofs = m.part(TILE);
        for r in &s.halls_m {
            hip(roofs, *r, base(r) + HALL_WALL_M, HALL_RIDGE_M);
        }
    }
}

fn precinct(m: &mut Model, site: &Site, st: &Stage, lod: Lod) {
    for w in &site.waters {
        let pts: Vec<Vec2> = w.outline_m.iter().map(|p| v2(*p)).collect();
        let silted = w.kerb && st.overgrown;
        prism(
            m.part(if silted { SILT } else { WATER }),
            &pts,
            0.0,
            WATER_TOP_M,
            false,
        );
        if w.kerb && lod != Lod::Far && !st.overgrown {
            let b = m.part(KERB);
            for i in 0..pts.len() {
                let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
                bank(b, p, q, 0.0, [KERB_TOP_M, KERB_M, KERB_M]);
            }
        }
    }
    let shape = if st.overgrown { SLUMPED_M } else { RAMPART_M };
    let mut b = Builder::default();
    for line in &site.ramparts_m {
        for w in line.windows(2) {
            let (p, q) = (v2(w[0]), v2(w[1]));
            bank(&mut b, p, q, 0.0, shape);
            let (lo, hi) = (p.min(q), p.max(q));
            m.collide(
                Vec3::new((lo.x + hi.x) / 2.0, shape[0] / 2.0, (lo.y + hi.y) / 2.0),
                Vec3::new(hi.x - lo.x + 4.0, shape[0], hi.y - lo.y + 4.0),
            );
        }
    }
    m.part(if st.overgrown { GRASSED } else { EARTH })
        .append_shifted(&b, Vec3::ZERO);
    if !st.overgrown {
        let b = m.part(PATH);
        for line in &site.paths_m {
            for w in line.windows(2) {
                bank(b, v2(w[0]), v2(w[1]), 0.0, [PATH_TOP_M, PATH_M, PATH_M]);
            }
        }
    }
    if lod == Lod::Far {
        return;
    }
    for (k, [x, z, r, h]) in site.boulders_m.iter().copied().enumerate() {
        oval(
            m.part(jitter(BOULDER, st.seed + k as u32, 8)),
            Vec3::new(x, h * 0.35, z),
            Vec3::new(r, h, r * 0.85),
        );
        if r > 5.0 {
            m.collide(
                Vec3::new(x, h * 0.6, z),
                Vec3::new(r * 1.4, h * 1.2, r * 1.2),
            );
        }
    }
}

fn trees(m: &mut Model, site: &Site, st: &Stage, lod: Lod) {
    if lod == Lod::Far {
        return;
    }
    // At mid range, every other crown, larger.
    let (every, grow) = if lod == Lod::Full {
        (1, 1.0)
    } else {
        (2, 1.35)
    };
    let parts: Vec<[u8; 3]> = (0..4).map(|k| jitter(CROWN, st.seed + k, 10)).collect();
    let mut builders: Vec<Builder> = parts.iter().map(|_| Builder::default()).collect();
    let jungle: &[[f32; 3]] = if st.overgrown { &site.jungle_m } else { &[] };
    for (k, [x, z, r]) in site
        .grove_m
        .iter()
        .chain(jungle.iter())
        .copied()
        .enumerate()
        .step_by(every)
    {
        let r = r * grow;
        crown(&mut builders[k % 4], Vec3::new(x, TRUNK_M + 0.6 * r, z), r);
    }
    for (colour, b) in parts.into_iter().zip(builders) {
        if !b.is_empty() {
            m.part(colour).append_shifted(&b, Vec3::ZERO);
        }
    }
}

/// The steel stairway up the north face: flights zigzagging from the paws to the summit's edge.
fn stairs(m: &mut Model, site: &Site) {
    let l = &site.lion;
    let Some(top) = site.rock.rings.last() else {
        return;
    };
    let c = v2(site.rock.centre_m);
    // The summit's northernmost edge point (+z), and the stair's foot between the paws.
    let edge = top
        .ring_m
        .iter()
        .map(|p| v2(*p))
        .max_by(|a, b| a.y.total_cmp(&b.y))
        .unwrap_or(c);
    let foot =
        l.paws_m.iter().map(|p| Vec2::new(p[0], p[1])).sum::<Vec2>() / l.paws_m.len().max(1) as f32;
    let out = (edge - c).normalize_or(Vec2::Y);
    let side = Vec2::new(-out.y, out.x);
    let b = m.part(STEEL);
    let mut prev: Option<Vec3> = None;
    for k in 0..=FLIGHTS {
        let t = k as f32 / FLIGHTS as f32;
        let y = l.terrace_m + PAW_M + (top.y_m - l.terrace_m - PAW_M) * t;
        let along = foot.lerp(edge + out * STAIR_OUT_M, t);
        let swing = if k % 2 == 0 { -6.0 } else { 6.0 };
        let p = along + side * swing * (1.0 - t * 0.5);
        let at = Vec3::new(p.x, y, p.y);
        if let Some(q) = prev {
            wire(b, q, at, 0.5);
            wire(b, q + Vec3::Y * 1.1, at + Vec3::Y * 1.1, 0.08);
        }
        prev = Some(at);
    }
}

/// Sigiriya from its surveyed site.
pub fn rock_citadel(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let st: Stage = serde_json::from_value(Value::Object(params.clone())).ok()?;
    let site = Site::named(&st.site)?;
    let mut m = Model::default();
    rock(&mut m, &site, &st, lod);
    summit(&mut m, &site.summit, &st, lod);
    lion(&mut m, &site.lion, &st, lod);
    if lod != Lod::Far {
        gallery(&mut m, &site, &st);
    }
    if st.stairs && lod != Lod::Far {
        stairs(&mut m, &site);
    }
    precinct(&mut m, &site, &st, lod);
    trees(&mut m, &site, &st, lod);
    Some(m)
}

#[cfg(test)]
#[path = "sinhala_tests.rs"]
mod tests;
