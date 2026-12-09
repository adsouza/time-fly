//! Shell roofs (landmark plan D5 "Engineering", Task 18): a granite podium carrying halls
//! roofed by shells, each shell a pair of curved triangles cut from one sphere (Utzon's
//! "spherical solution"), standing on a pedestal at each side of its hall and meeting its twin
//! along the ridge, with glass walls hung under the mouths (`shell_house`, the Sydney Opera
//! House).
//!
//! Model space as [`super::models`]: `+x` along the footprint's length axis, `+z` across, `+y`
//! up from the entry's fixed ground height (the harbour). Each hall has its own frame: its
//! ridge line's start, and its bearing from `+x` toward `+z`; a shell is given in that frame by
//! its ridge's two ends (along the hall), their heights, and its pedestal (along, and out from
//! the ridge to either side). Each half is the triangle on the sphere of the shell's radius
//! through its pedestal and the ridge's two ends, its edges arcs of great circles.
//!
//! Stages can show what stood on the site before (a castellated fort, a tram depot in the
//! fort's style) and the building going up: the podium to a share of its height, then the
//! shells to a share of the roof's height, then the glass.

use bevy::prelude::*;
use serde_json::{Map, Value};

use super::bridges::pair;
use super::models::{Lod, Model, num, text};
use super::parts::{block, face, prism};
use crate::geometry::Builder;

/// The shells' white and cream tiles, and their ribbed undersides.
const TILES: [u8; 3] = [238, 234, 222];
const UNDERSIDE: [u8; 3] = [206, 198, 180];
/// The bronze-tinted glass walls under the mouths.
const GLASS: [u8; 3] = [64, 72, 80];
/// The louvre shells closing the mouths between nested shells.
const LOUVRE: [u8; 3] = [222, 216, 200];
/// The podium's pink granite aggregate.
const PODIUM: [u8; 3] = [204, 180, 162];
/// The fort's sandstone, the depot's brick and roofs, and the point's ground before the
/// podium.
const SANDSTONE: [u8; 3] = [196, 170, 128];
const BRICK: [u8; 3] = [150, 72, 52];
const DEPOT_ROOF: [u8; 3] = [118, 118, 116];
const POINT_GROUND: [u8; 3] = [150, 140, 120];
/// The point's sea wall, and its paved forecourt and promenades once the house stands.
const SEA_WALL: [u8; 3] = [128, 124, 116];
const FORECOURT: [u8; 3] = [196, 186, 170];

/// How far (m) the podium and the older buildings reach below the base, so none floats over
/// a harbour bed or ground lower than the model assumes.
const FOOTING_M: f32 = 4.0;
/// The shells' thickness (m) from tiles to underside.
const SHELL_THICK_M: f32 = 1.2;
/// The podium's colliders are strips this long (m) along `x`.
const PODIUM_STRIP_M: f32 = 15.0;
/// The ground of the point (m above the base) under the fort and the depot.
const POINT_M: f32 = 3.0;

/// A hall's frame: where its ridge line starts, and its bearing from `+x` toward `+z`.
#[derive(Clone, Copy, Debug)]
struct Hall {
    at: Vec2,
    yaw: f32,
}

impl Hall {
    /// The model-space point `s` along the hall's ridge line, `t` to its right and `y` up.
    fn point(&self, s: f32, t: f32, y: f32) -> Vec3 {
        let (sin, cos) = self.yaw.sin_cos();
        Vec3::new(
            self.at.x + s * cos - t * sin,
            y,
            self.at.y + s * sin + t * cos,
        )
    }
}

/// One half of a shell: its sphere's centre and its corners (pedestal, ridge start, ridge
/// end), and which ridge end is its tip.
#[derive(Clone, Copy, Debug)]
struct Half {
    centre: Vec3,
    corners: [Vec3; 3],
    /// The index in `corners` of the higher ridge end, where the mouth's edge rises to.
    tip: usize,
    /// What closes the mouth: glass walls, or louvre shells where the next shell nests in.
    mouth: Mouth,
}

/// What closes a shell's mouth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mouth {
    Glass,
    Louvre,
}

impl Half {
    /// The point on the sphere of radius `r` in the direction of the corners weighted by `w`.
    fn at(&self, w: [f32; 3], r: f32) -> Vec3 {
        let v = (self.corners[0] - self.centre) * w[0]
            + (self.corners[1] - self.centre) * w[1]
            + (self.corners[2] - self.centre) * w[2];
        self.centre + v.normalize() * r
    }
}

/// The sphere of radius `r` through `a`, `b` and `c`, its centre on the side away from `out`.
fn sphere(a: Vec3, b: Vec3, c: Vec3, r: f32, out: Vec3) -> Option<Vec3> {
    let (u, v) = (b - a, c - a);
    let mut n = u.cross(v);
    if n.length_squared() < 1e-6 {
        return None;
    }
    n = n.normalize();
    let (uu, vv, uv) = (u.dot(u), v.dot(v), u.dot(v));
    let den = 2.0 * (uu * vv - uv * uv);
    let l1 = vv * (uu - uv) / den;
    let l2 = uu * (vv - uv) / den;
    let circ = a + u * l1 + v * l2;
    let rc = (circ - a).length();
    if rc > r {
        return None;
    }
    if n.dot(out) < 0.0 {
        n = -n;
    }
    Some(circ - n * (r * r - rc * rc).sqrt())
}

/// What stood on the site at this stage, if not the building itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Site {
    House,
    Fort,
    Depot,
}

/// The building from its stage's parameters.
#[derive(Clone, Debug)]
struct ShellHouse {
    site: Site,
    podium: Vec<Vec2>,
    /// The land the house stands on, if surveyed.
    point: Option<Vec<Vec2>>,
    podium_h: f32,
    halves: Vec<Half>,
    /// The fort's or depot's centre and size (along, across).
    old: (Vec2, Vec2),
    /// The share of the podium built, of the roof's height built, and whether the glass is in.
    podium_built: f32,
    shells_built: f32,
    glass: bool,
}

fn share(params: &Map<String, Value>, key: &str) -> Option<f32> {
    match params.get(key) {
        None => Some(1.0),
        Some(v) => {
            let s = v.as_f64()? as f32;
            (0.0..=1.0).contains(&s).then_some(s)
        }
    }
}

fn points(v: &Value) -> Option<Vec<Vec2>> {
    v.as_array()?
        .iter()
        .map(|p| {
            let p = p.as_array()?;
            match p.as_slice() {
                [x, z] => Some(Vec2::new(x.as_f64()? as f32, z.as_f64()? as f32)),
                _ => None,
            }
        })
        .collect()
}

impl ShellHouse {
    fn from_params(params: &Map<String, Value>) -> Option<ShellHouse> {
        let site = match text(params, "site") {
            None | Some("house") => Site::House,
            Some("fort") => Site::Fort,
            Some("depot") => Site::Depot,
            _ => return None,
        };
        let podium = points(params.get("podium_m")?)?;
        let point = match params.get("point_m") {
            None => None,
            Some(p) => Some(points(p)?),
        };
        let podium_h = num(params, "podium_height_m")?;
        let radius = num(params, "sphere_radius_m")?;
        let halls: Vec<Hall> = params
            .get("halls")?
            .as_array()?
            .iter()
            .map(|h| {
                let h = h.as_object()?;
                Some(Hall {
                    at: Vec2::from(pair(h, "at_m")?),
                    yaw: num(h, "yaw_deg")?.to_radians(),
                })
            })
            .collect::<Option<_>>()?;
        let mut halves = Vec::new();
        for s in params.get("shells")?.as_array()? {
            let s = s.as_object()?;
            let hall = *halls.get(num(s, "hall")? as usize)?;
            let [s0, s1] = pair(s, "ridge_m")?;
            let [h0, h1] = pair(s, "heights_m")?;
            let [ps, pt] = pair(s, "pedestal_m")?;
            if !(s0 < s1 && h0 > podium_h && h1 > podium_h && pt > 0.0) {
                return None;
            }
            let mouth = match text(s, "mouth") {
                None | Some("glass") => Mouth::Glass,
                Some("louvre") => Mouth::Louvre,
                _ => return None,
            };
            for side in [-1.0f32, 1.0] {
                let corners = [
                    hall.point(ps, side * pt, podium_h),
                    hall.point(s0, 0.0, h0),
                    hall.point(s1, 0.0, h1),
                ];
                let out = Vec3::Y + (hall.point(0.0, side, 0.0) - hall.point(0.0, 0.0, 0.0));
                let centre = sphere(corners[0], corners[1], corners[2], radius, out)?;
                halves.push(Half {
                    centre,
                    corners,
                    tip: if h1 >= h0 { 2 } else { 1 },
                    mouth,
                });
            }
        }
        let old = (
            Vec2::from(pair(params, "old_at_m").unwrap_or([0.0, 0.0])),
            Vec2::from(pair(params, "old_size_m").unwrap_or([60.0, 60.0])),
        );
        let house = ShellHouse {
            site,
            podium,
            point,
            podium_h,
            halves,
            old,
            podium_built: share(params, "podium_built")?,
            shells_built: share(params, "shells_built")?,
            glass: params.get("glass").map_or(Some(true), Value::as_bool)?,
        };
        let valid = house.podium.len() >= 3
            && house.podium.iter().all(|p| p.is_finite())
            && house
                .point
                .as_ref()
                .is_none_or(|p| p.len() >= 3 && p.iter().all(|q| q.is_finite()))
            && podium_h > 0.0
            && radius > 0.0
            && !house.halves.is_empty()
            && house.old.1.min_element() > 10.0;
        valid.then_some(house)
    }

    /// The roof's highest point.
    fn roof_top(&self) -> f32 {
        self.halves
            .iter()
            .flat_map(|h| h.corners)
            .map(|c| c.y)
            .fold(self.podium_h, f32::max)
    }

    /// The height the shells are built to at this stage.
    fn shell_cut(&self) -> f32 {
        self.podium_h + self.shells_built * (self.roof_top() - self.podium_h)
    }

    fn podium_top(&self) -> f32 {
        -FOOTING_M + self.podium_built * (self.podium_h + FOOTING_M)
    }
}

/// A shell house: `podium_m` (its outline, `[x, z]` points), `podium_height_m`,
/// `sphere_radius_m`, `halls` (each `at_m` `[x, z]` and `yaw_deg`) and `shells` (each `hall`,
/// `ridge_m` `[start, end]` along the hall, `heights_m` at those ends, and `pedestal_m`
/// `[along, out]`, and `mouth`: `glass`, the default, or `louvre` where the next shell nests
/// into it). For a building going up: `podium_built` and `shells_built` (shares) and
/// `glass` (false before the walls are hung). For what stood before: `site` (`fort` or
/// `depot`), with `old_at_m` and `old_size_m`. `point_m`, if given, outlines the land the
/// house stands on, drawn out of the water at every stage.
pub fn shell_house(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let h = ShellHouse::from_params(params)?;
    let mut m = Model::default();
    match h.site {
        Site::House => {
            if h.point.is_some() {
                point_ground(&mut m, &h, FORECOURT);
            }
            podium(&mut m, &h);
            if h.podium_built >= 1.0 && h.shells_built > 0.0 {
                shells(&mut m, &h, lod);
            }
        }
        Site::Fort => fort(&mut m, &h, lod),
        Site::Depot => depot(&mut m, &h, lod),
    }
    Some(m)
}

fn podium(m: &mut Model, h: &ShellHouse) {
    let top = h.podium_top();
    prism(m.part(PODIUM), &h.podium, -FOOTING_M, top, false);
    for (lo, hi) in strips(&h.podium, -FOOTING_M, top) {
        m.collide((lo + hi) / 2.0, hi - lo);
    }
}

/// Whether `p` lies inside the polygon `poly` (even-odd).
fn inside(poly: &[Vec2], p: Vec2) -> bool {
    let mut odd = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            odd = !odd;
        }
    }
    odd
}

/// Boxes `(lo, hi)` covering the outline from `y0` to `y1`: strips along `x`, each cut across
/// into its runs inside the outline, sampled every metre.
fn strips(poly: &[Vec2], y0: f32, y1: f32) -> Vec<(Vec3, Vec3)> {
    let (lo, hi) = poly.iter().fold(
        (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
        |(a, b), p| (a.min(*p), b.max(*p)),
    );
    let mut out = Vec::new();
    let n = ((hi.x - lo.x) / PODIUM_STRIP_M).ceil().max(1.0) as usize;
    for i in 0..n {
        let x0 = lo.x + (hi.x - lo.x) * i as f32 / n as f32;
        let x1 = lo.x + (hi.x - lo.x) * (i + 1) as f32 / n as f32;
        let xm = (x0 + x1) / 2.0;
        let mut run: Option<f32> = None;
        let mut z = lo.y;
        while z <= hi.y + 1.0 {
            let ins = inside(poly, Vec2::new(xm, z));
            match (ins, run) {
                (true, None) => run = Some(z),
                (false, Some(z0)) => {
                    out.push((Vec3::new(x0, y0, z0), Vec3::new(x1, y1, z)));
                    run = None;
                }
                _ => {}
            }
            z += 1.0;
        }
    }
    out
}

/// The barycentric weights of a triangle grid of `n` steps a side, and its triangles.
fn grid(n: usize) -> (Vec<[f32; 3]>, Vec<[usize; 3]>) {
    let mut w = Vec::new();
    let mut idx = vec![vec![0usize; n + 1]; n + 1];
    for (i, row) in idx.iter_mut().enumerate() {
        for (j, slot) in row.iter_mut().enumerate().take(n + 1 - i) {
            *slot = w.len();
            let (a, b) = (i as f32 / n as f32, j as f32 / n as f32);
            w.push([a, b, 1.0 - a - b]);
        }
    }
    let mut tris = Vec::new();
    for i in 0..n {
        for j in 0..n - i {
            tris.push([idx[i][j], idx[i + 1][j], idx[i][j + 1]]);
            if j + i + 1 < n {
                tris.push([idx[i + 1][j], idx[i + 1][j + 1], idx[i][j + 1]]);
            }
        }
    }
    (w, tris)
}

fn shells(m: &mut Model, h: &ShellHouse, lod: Lod) {
    let n = match lod {
        Lod::Full => 12,
        Lod::Mid => 6,
        Lod::Far => 3,
    };
    let (weights, tris) = grid(n);
    let cut = h.shell_cut();
    let radius = |half: &Half| (half.corners[0] - half.centre).length();
    for half in &h.halves {
        let r = radius(half);
        let top: Vec<Vec3> = weights.iter().map(|w| half.at(*w, r)).collect();
        let under: Vec<Vec3> = weights
            .iter()
            .map(|w| half.at(*w, r - SHELL_THICK_M))
            .collect();
        let tiles = m.smooth_part(TILES);
        for t in &tris {
            let p = t.map(|i| top[i]);
            if p.iter().any(|q| q.y > cut) {
                continue;
            }
            let mid = (p[0] + p[1] + p[2]) / 3.0;
            face(tiles, &p, mid - half.centre);
        }
        if lod == Lod::Far {
            continue;
        }
        let ribs = m.part(UNDERSIDE);
        for t in &tris {
            if t.iter().any(|&i| top[i].y > cut) {
                continue;
            }
            let p = t.map(|i| under[i]);
            let mid = (p[0] + p[1] + p[2]) / 3.0;
            face(ribs, &p, half.centre - mid);
        }
        // The shell's edge along its mouth (pedestal to tip) and its back (pedestal to the
        // ridge's other end).
        let edge = |k: usize, step: usize| -> [f32; 3] {
            let mut w = [0.0; 3];
            let s = step as f32 / n as f32;
            w[0] = 1.0 - s;
            w[k] = s;
            w
        };
        for k in [1, 2] {
            for step in 0..n {
                let (w0, w1) = (edge(k, step), edge(k, step + 1));
                let (a, b) = (half.at(w0, r), half.at(w1, r));
                if a.y.max(b.y) > cut {
                    continue;
                }
                let (c, d) = (
                    half.at(w1, r - SHELL_THICK_M),
                    half.at(w0, r - SHELL_THICK_M),
                );
                let out = (a + b) / 2.0 - half.at([1.0 / 3.0; 3], r);
                face(ribs, &[a, b, c, d], out);
            }
        }
    }
    // The glass walls hung from each mouth's edge down to the podium, or the louvre shells
    // closing it.
    if h.shells_built >= 1.0 {
        for half in &h.halves {
            let colour = match half.mouth {
                Mouth::Glass if h.glass => GLASS,
                Mouth::Glass => continue,
                Mouth::Louvre => LOUVRE,
            };
            let b = m.part(colour);
            let r = (half.corners[0] - half.centre).length() - SHELL_THICK_M;
            for step in 0..n {
                let w = |s: usize| {
                    let mut w = [0.0; 3];
                    let f = s as f32 / n as f32;
                    w[0] = 1.0 - f;
                    w[half.tip] = f;
                    w
                };
                let (a, c) = (half.at(w(step), r), half.at(w(step + 1), r));
                let mid = (a + c) / 2.0;
                let toward = mid - half.at([1.0 / 3.0; 3], r);
                face(
                    b,
                    &[a, c, c.with_y(h.podium_h), a.with_y(h.podium_h)],
                    toward.with_y(0.0),
                );
            }
        }
    }
    // The shells' colliders: a box round each piece of a coarse grid, cut at the stage's
    // height.
    let (weights, tris) = grid(3);
    for half in &h.halves {
        let r = radius(half);
        let pts: Vec<Vec3> = weights.iter().map(|w| half.at(*w, r)).collect();
        for t in &tris {
            let p = t.map(|i| pts[i]);
            if p.iter().any(|q| q.y > cut) {
                continue;
            }
            let lo = p[0].min(p[1]).min(p[2]) - Vec3::splat(0.6);
            let hi = p[0].max(p[1]).max(p[2]) + Vec3::splat(0.6);
            m.collide((lo + hi) / 2.0, hi - lo);
        }
    }
}

/// The point's ground: its surveyed outline (or else the podium's) standing out of the
/// harbour behind a sea wall, its top `top` coloured. The terrain's grid is too coarse to hold
/// a point this narrow, so the model carries it.
fn point_ground(m: &mut Model, h: &ShellHouse, top: [u8; 3]) {
    let outline = h.point.as_ref().unwrap_or(&h.podium);
    prism(m.part(SEA_WALL), outline, -FOOTING_M, POINT_M - 0.3, false);
    prism(m.part(top), outline, POINT_M - 0.3, POINT_M, false);
    for (lo, hi) in strips(outline, -FOOTING_M, POINT_M) {
        m.collide((lo + hi) / 2.0, hi - lo);
    }
}

/// Crenellations along the top of a wall from `a` to `b` (`(x, z)`) at height `y`: merlons
/// `w` wide and `h` high, a merlon's width apart.
fn merlons(b: &mut Builder, a: Vec2, c: Vec2, y: f32, w: f32, h: f32, thick: f32) {
    let d = c - a;
    let len = d.length();
    let n = (len / (2.0 * w)).floor() as usize;
    if n == 0 {
        return;
    }
    let dir = d / len;
    for k in 0..n {
        let s = (k as f32 + 0.25) * 2.0 * w;
        let p = a + dir * (s + w / 2.0);
        let half = Vec3::new(
            (dir.x * w / 2.0).abs() + (dir.y * thick / 2.0).abs(),
            h / 2.0,
            (dir.y * w / 2.0).abs() + (dir.x * thick / 2.0).abs(),
        );
        let centre = Vec3::new(p.x, y + h / 2.0, p.y);
        block(b, centre - half, centre + half);
    }
}

/// Fort Macquarie: a square of sandstone walls with crenellations, a round-cornered tower at
/// each corner, and a castellated keep in the middle.
fn fort(m: &mut Model, h: &ShellHouse, lod: Lod) {
    point_ground(m, h, POINT_GROUND);
    let (c, size) = h.old;
    let half = size / 2.0;
    let (wall_h, wall_t, tower, tower_h) = (6.0, 2.0, 7.0, 9.0);
    let b = m.part(SANDSTONE);
    let base = POINT_M;
    let corners = [
        c + Vec2::new(-half.x, -half.y),
        c + Vec2::new(half.x, -half.y),
        c + Vec2::new(half.x, half.y),
        c + Vec2::new(-half.x, half.y),
    ];
    let mut boxes = Vec::new();
    for i in 0..4 {
        let (a, d) = (corners[i], corners[(i + 1) % 4]);
        let lo = a.min(d) - Vec2::splat(wall_t / 2.0);
        let hi = a.max(d) + Vec2::splat(wall_t / 2.0);
        boxes.push((
            Vec3::new(lo.x, base - 1.0, lo.y),
            Vec3::new(hi.x, base + wall_h, hi.y),
        ));
        if lod == Lod::Full {
            merlons(b, a, d, base + wall_h, 1.2, 1.0, wall_t);
        }
    }
    for p in corners {
        boxes.push((
            Vec3::new(p.x - tower / 2.0, base - 1.0, p.y - tower / 2.0),
            Vec3::new(p.x + tower / 2.0, base + tower_h, p.y + tower / 2.0),
        ));
    }
    let keep = Vec2::new(16.0, 16.0);
    boxes.push((
        Vec3::new(c.x - keep.x / 2.0, base - 1.0, c.y - keep.y / 2.0),
        Vec3::new(c.x + keep.x / 2.0, base + 12.0, c.y + keep.y / 2.0),
    ));
    for (lo, hi) in &boxes {
        block(b, *lo, *hi);
    }
    for (lo, hi) in boxes {
        m.collide((lo + hi) / 2.0, hi - lo);
    }
    if lod != Lod::Far {
        let b = m.part(SANDSTONE);
        let k = keep / 2.0;
        let kc = [
            c + Vec2::new(-k.x, -k.y),
            c + Vec2::new(k.x, -k.y),
            c + Vec2::new(k.x, k.y),
            c + Vec2::new(-k.x, k.y),
        ];
        for i in 0..4 {
            merlons(b, kc[i], kc[(i + 1) % 4], base + 12.0, 1.2, 1.0, 1.0);
        }
    }
}

/// The Fort Macquarie Tram Depot: a long brick shed under gabled roofs, its front castellated
/// with turrets in the fort's manner.
fn depot(m: &mut Model, h: &ShellHouse, lod: Lod) {
    point_ground(m, h, POINT_GROUND);
    let (c, size) = h.old;
    let half = size / 2.0;
    let (wall_h, ridge_h) = (8.0, 13.0);
    let base = POINT_M;
    let lo = Vec3::new(c.x - half.x, base - 1.0, c.y - half.y);
    let hi = Vec3::new(c.x + half.x, base + wall_h, c.y + half.y);
    block(m.part(BRICK), lo, hi);
    m.collide((lo + hi) / 2.0, hi - lo);
    // Gabled roofs running along the shed, side by side across it.
    let bays = 5;
    for k in 0..bays {
        let roof = m.part(DEPOT_ROOF);
        let z0 = c.y - half.y + size.y * k as f32 / bays as f32;
        let z1 = c.y - half.y + size.y * (k + 1) as f32 / bays as f32;
        let zm = (z0 + z1) / 2.0;
        let (x0, x1) = (c.x - half.x, c.x + half.x);
        let (y0, y1) = (base + wall_h, base + ridge_h);
        for (za, out) in [(z0, -1.0f32), (z1, 1.0)] {
            face(
                roof,
                &[
                    Vec3::new(x0, y0, za),
                    Vec3::new(x1, y0, za),
                    Vec3::new(x1, y1, zm),
                    Vec3::new(x0, y1, zm),
                ],
                Vec3::new(0.0, 1.0, out),
            );
        }
        let brick = m.part(BRICK);
        for (x, out) in [(x0, -1.0f32), (x1, 1.0)] {
            face(
                brick,
                &[
                    Vec3::new(x, y0, z0),
                    Vec3::new(x, y0, z1),
                    Vec3::new(x, y1, zm),
                ],
                Vec3::new(out, 0.0, 0.0),
            );
        }
    }
    // The castellated front (toward `-x`, the city) with a turret at each end.
    let fx = c.x - half.x;
    for z in [c.y - half.y, c.y + half.y] {
        let tlo = Vec3::new(fx - 2.0, base - 1.0, z - 3.0);
        let thi = Vec3::new(fx + 4.0, base + ridge_h + 3.0, z + 3.0);
        block(m.part(BRICK), tlo, thi);
        m.collide((tlo + thi) / 2.0, thi - tlo);
    }
    let b = m.part(BRICK);
    if lod == Lod::Full {
        merlons(
            b,
            Vec2::new(fx, c.y - half.y + 3.0),
            Vec2::new(fx, c.y + half.y - 3.0),
            base + ridge_h,
            1.5,
            1.2,
            1.0,
        );
    }
    let flo = Vec3::new(fx - 0.5, base + wall_h, c.y - half.y);
    let fhi = Vec3::new(fx + 0.5, base + ridge_h, c.y + half.y);
    block(b, flo, fhi);
}

#[cfg(test)]
#[path = "shells_tests.rs"]
mod tests;
