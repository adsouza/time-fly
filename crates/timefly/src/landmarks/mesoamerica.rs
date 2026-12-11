//! Mesoamerican stepped platforms (landmark plan Task 24): Teotihuacán's pyramids, the platforms
//! round its plazas and along the Avenue of the Dead (`talud_tablero`). Cholula, Tikal and
//! Chichén Itzá can be drawn with the same parts.
//!
//! Model space as [`super::models`]: `+x` along the entry's yaw, `+z` across it, `+y` up from
//! the footprint's graded ground.
//!
//! A site lists its parts, each placed in model space:
//!
//! - **Pyramids** (`pyramids`): bodies stacked on a base rectangle. Each body is
//!   `[rise, run, tablero, ledge]`: a sloping *talud* that climbs `rise − tablero` while drawing
//!   in by `run` on every side, then an upright *tablero* panel `tablero` high, framed and
//!   standing a little proud of the talud, then a walk `ledge` wide round the next body's foot.
//!   A pyramid may stand on another part (`base_m`), carry stairs up chosen faces, a temple on
//!   its summit and a row of projecting heads along its tableros (the Feathered Serpent's).
//! - **Floors** (`floors`): plastered or paved rectangles (a plaza, the avenue's surface).
//! - **Walls** (`walls`): straight walls between two points, from `bottom_m` to `top_m` (the
//!   avenue's cross walls where it steps down the slope).
//!
//! - **Colonnades** (`columns`): square columns on a grid over a rectangle (Chichén Itzá's
//!   Thousand Columns), roofed as built.
//! - **Towers** (`towers`): round towers on a platform, domed as built (El Caracol).
//!
//! The finish draws the same parts four ways: as built, under red-painted lime plaster with
//! pale floors; as ruins, each body a grassed rubble slope without its panels, stairs or temple;
//! overgrown, standing whole under scrub (stairs kept, a temple only where it survived); and as
//! excavated and rebuilt, in bare stone. A pyramid may take its own finish (one restored before
//! its neighbours) and its own turn (`yaw_deg`) about its centre. The `palette` picks the stone:
//! Teotihuacán's grey-brown volcanic stone or the Maya's pale limestone.

use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::models::{GROUND_TOP_M, Lod, Model};
use super::parts::{face, lathe, prism};
use crate::geometry::Builder;

/// The red-painted lime plaster of the built city, and its paler plastered floors and tops.
const PLASTER: [u8; 3] = [164, 74, 60];
const PLASTER_TOP: [u8; 3] = [204, 186, 160];
/// The temples' white walls under their painted roofs.
const TEMPLE: [u8; 3] = [214, 204, 186];
/// Excavated and rebuilt: the grey-brown volcanic stone, set in mud with small chinking stones;
/// the stairs and walks a little paler with wear.
const STONE: [u8; 3] = [118, 108, 98];
const STONE_TOP: [u8; 3] = [142, 132, 118];
/// The ruined mounds' grass and scrub over rubble, and the bare earth on their tops.
const RUIN: [u8; 3] = [118, 112, 76];
const RUIN_TOP: [u8; 3] = [130, 118, 84];
/// The Maya's pale limestone, as excavated, and its worn tops and stairs.
pub const LIMESTONE: [u8; 3] = [192, 182, 160];
const LIMESTONE_TOP: [u8; 3] = [208, 200, 180];
/// Scrub over standing masonry, and the bare stone showing on its tops and stairs.
pub const SCRUB: [u8; 3] = [92, 106, 66];
const SCRUB_TOP: [u8; 3] = [124, 122, 96];
/// A column's side (m), and a stub's share of its height once fallen.
const COLUMN_M: f32 = 1.1;
const COLUMN_STUB: f32 = 0.35;
/// The sides of a round tower.
const TOWER_SIDES: usize = 16;

/// How far (m) a pyramid on the ground and a wall reach below it.
const FOOTING_M: f32 = 1.5;
/// How far (m) a tablero's frame stands proud of the body under it.
const TABLERO_OUT_M: f32 = 0.5;
/// A stair's foot reaches out from its body's foot by this share of the body's rise.
const STAIR_REACH: f32 = 0.12;
/// A ruined body's rise kept, and the share of its rise added to its run as the rubble slumps.
const RUIN_RISE: f32 = 0.88;
const RUIN_SLUMP: f32 = 0.35;
/// The share of a fallen wall's height its bank keeps.
const RUIN_WALL: f32 = 0.45;
/// A projecting head's size `[out, across, up]` (m).
const HEAD_M: [f32; 3] = [1.0, 0.9, 1.1];
/// The most parts of each kind a site may list.
const MAX_PARTS: usize = 200;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Finish {
    Plaster,
    Ruin,
    Overgrown,
    Stone,
}

/// Which stone the site is built of.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Palette {
    #[default]
    Teotihuacan,
    Maya,
    Adobe,
}

/// The side of a rectangle a stair climbs: `+x`, `-x`, `+z` or `-z`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
enum Face {
    #[serde(rename = "+x")]
    PlusX,
    #[serde(rename = "-x")]
    MinusX,
    #[serde(rename = "+z")]
    PlusZ,
    #[serde(rename = "-z")]
    MinusZ,
}

impl Face {
    /// The outward direction in `(x, z)`.
    fn out(self) -> Vec2 {
        match self {
            Face::PlusX => Vec2::X,
            Face::MinusX => Vec2::NEG_X,
            Face::PlusZ => Vec2::Y,
            Face::MinusZ => Vec2::NEG_Y,
        }
    }
}

/// A stair up `face`, `width_m` wide, centred on the face (or `offset_m` along it), from body
/// `first` (counted from 0 at the foot) up to body `bodies` (the summit when unset): a stair
/// that starts above a platform built against the body's foot.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stair {
    face: Face,
    width_m: f32,
    #[serde(default)]
    offset_m: f32,
    #[serde(default)]
    first: usize,
    #[serde(default)]
    bodies: Option<usize>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pyramid {
    /// The first body's foot `[x0, z0, x1, z1]`.
    rect_m: [f32; 4],
    /// The height (m) its foot stands at: 0 on the ground, or the top of the part it stands on.
    #[serde(default)]
    base_m: f32,
    bodies: Vec<[f32; 4]>,
    #[serde(default)]
    stairs: Vec<Stair>,
    /// A temple on the summit, `[height, inset]` (m): drawn only as built.
    #[serde(default)]
    temple_m: Option<[f32; 2]>,
    /// The spacing (m) of the heads projecting from its tableros, where it has them.
    #[serde(default)]
    heads_m: Option<f32>,
    /// Its turn (degrees, from `+x` toward `+z`) about its foot's centre.
    #[serde(default)]
    yaw_deg: f32,
    /// Its own finish, where it differs from the site's.
    #[serde(default)]
    finish: Option<Finish>,
    /// Whether its summit temple outlasted the city (stone vaults, not thatch): drawn overgrown
    /// and restored too.
    #[serde(default)]
    temple_survives: bool,
}

/// Square columns on a grid over `rect_m`, `spacing_m` apart, `height_m` tall, standing on
/// `base_m`; roofed as built.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Columns {
    rect_m: [f32; 4],
    spacing_m: f32,
    height_m: f32,
    #[serde(default)]
    base_m: f32,
    #[serde(default)]
    yaw_deg: f32,
    /// Its own finish, where it differs from the site's.
    #[serde(default)]
    finish: Option<Finish>,
}

/// A round tower at `centre_m`, `radius_m` across, from `base_m` up `height_m`; domed as built.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Tower {
    centre_m: [f32; 2],
    radius_m: f32,
    #[serde(default)]
    base_m: f32,
    height_m: f32,
    /// Its own finish, where it differs from the site's.
    #[serde(default)]
    finish: Option<Finish>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Floor {
    rect_m: [f32; 4],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wall {
    from_m: [f32; 2],
    to_m: [f32; 2],
    thick_m: f32,
    bottom_m: f32,
    top_m: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Site {
    finish: Finish,
    #[serde(default)]
    palette: Palette,
    #[serde(default)]
    pyramids: Vec<Pyramid>,
    #[serde(default)]
    columns: Vec<Columns>,
    #[serde(default)]
    towers: Vec<Tower>,
    #[serde(default)]
    floors: Vec<Floor>,
    #[serde(default)]
    walls: Vec<Wall>,
}

fn rect_ok(r: &[f32; 4]) -> bool {
    r.iter().all(|v| v.is_finite()) && r[2] > r[0] && r[3] > r[1]
}

fn inset([x0, z0, x1, z1]: [f32; 4], d: f32) -> [f32; 4] {
    [x0 + d, z0 + d, x1 - d, z1 - d]
}

/// One body as drawn: its foot, the talud's top, the tablero's top, all heights absolute.
#[derive(Clone, Copy, Debug)]
struct Course {
    foot: [f32; 4],
    y0: f32,
    talud: [f32; 4],
    y_talud: f32,
    y_top: f32,
}

impl Pyramid {
    fn ok(&self) -> bool {
        rect_ok(&self.rect_m)
            && self.base_m.is_finite()
            && self.base_m >= 0.0
            && !self.bodies.is_empty()
            && self.bodies.iter().all(|&[rise, run, tablero, ledge]| {
                rise > 0.0 && run >= 0.0 && (0.0..rise).contains(&tablero) && ledge >= 0.0
            })
            && self.stairs.iter().all(|s| {
                s.width_m > 0.0
                    && s.offset_m.is_finite()
                    && s.first < s.bodies.unwrap_or(self.bodies.len())
                    && s.bodies.is_none_or(|n| n <= self.bodies.len())
            })
            && self.temple_m.is_none_or(|[h, i]| h > 0.0 && i >= 0.0)
            && self.heads_m.is_none_or(|s| s >= 2.0)
            && self.yaw_deg.is_finite()
            && self
                .courses(Finish::Plaster)
                .iter()
                .all(|c| rect_ok(&c.talud))
    }

    /// The bodies as drawn under `finish`: a ruin's slump inwards and lose their panels.
    fn courses(&self, finish: Finish) -> Vec<Course> {
        let mut out = Vec::with_capacity(self.bodies.len());
        let (mut foot, mut y) = (self.rect_m, self.base_m);
        for &[rise, run, tablero, ledge] in &self.bodies {
            let (rise, run, tablero) = if finish == Finish::Ruin {
                (rise * RUIN_RISE, run + RUIN_SLUMP * rise, 0.0)
            } else {
                (rise, run, tablero)
            };
            let talud = inset(foot, run);
            let c = Course {
                foot,
                y0: y,
                talud,
                y_talud: y + rise - tablero,
                y_top: y + rise,
            };
            out.push(c);
            foot = inset(talud, ledge);
            y = c.y_top;
        }
        out
    }

    #[cfg(test)]
    fn summit(&self, finish: Finish) -> f32 {
        let top = self.courses(finish).last().map_or(self.base_m, |c| c.y_top);
        match (finish, self.temple_m) {
            (Finish::Plaster, Some([h, _])) => top + h,
            (Finish::Stone | Finish::Overgrown, Some([h, _])) if self.temple_survives => top + h,
            _ => top,
        }
    }
}

impl Site {
    fn from_params(params: &Map<String, Value>) -> Option<Site> {
        let s: Site = serde_json::from_value(Value::Object(params.clone())).ok()?;
        let ok = s.pyramids.len() <= MAX_PARTS
            && s.floors.len() <= MAX_PARTS
            && s.walls.len() <= MAX_PARTS
            && s.columns.len() <= MAX_PARTS
            && s.towers.len() <= MAX_PARTS
            && !(s.pyramids.is_empty() && s.floors.is_empty() && s.walls.is_empty())
            && s.columns.iter().all(|c| {
                rect_ok(&c.rect_m)
                    && c.spacing_m >= 2.0 * COLUMN_M
                    && c.height_m > 0.0
                    && c.base_m >= 0.0
                    && c.yaw_deg.is_finite()
            })
            && s.towers.iter().all(|t| {
                t.centre_m.iter().all(|v| v.is_finite())
                    && t.radius_m > 0.5
                    && t.height_m > 0.0
                    && t.base_m >= 0.0
            })
            && s.pyramids.iter().all(Pyramid::ok)
            && s.floors.iter().all(|f| rect_ok(&f.rect_m))
            && s.walls.iter().all(|w| {
                w.from_m.iter().chain(&w.to_m).all(|v| v.is_finite())
                    && Vec2::from(w.from_m).distance(Vec2::from(w.to_m)) > 0.1
                    && w.thick_m > 0.0
                    && w.top_m > w.bottom_m
            });
        ok.then_some(s)
    }
}

fn corners([x0, z0, x1, z1]: [f32; 4], y: f32) -> [Vec3; 4] {
    [
        Vec3::new(x0, y, z0),
        Vec3::new(x1, y, z0),
        Vec3::new(x1, y, z1),
        Vec3::new(x0, y, z1),
    ]
}

/// The four sloping sides from `lo` at `y0` to `hi` at `y1`.
fn frustum(b: &mut Builder, lo: [f32; 4], y0: f32, hi: [f32; 4], y1: f32) {
    let (a, c) = (corners(lo, y0), corners(hi, y1));
    let mid = Vec3::new((lo[0] + lo[2]) / 2.0, 0.0, (lo[1] + lo[3]) / 2.0);
    for k in 0..4 {
        let j = (k + 1) % 4;
        let centre = (a[k] + a[j]) / 2.0;
        let out = Vec3::new(centre.x - mid.x, 0.0, centre.z - mid.z) + Vec3::Y * 0.01;
        face(b, &[a[k], a[j], c[j], c[k]], out);
    }
}

fn top_cap(b: &mut Builder, r: [f32; 4], y: f32) {
    face(b, &corners(r, y), Vec3::Y);
}

fn rect_outline([x0, z0, x1, z1]: [f32; 4]) -> [Vec2; 4] {
    [
        Vec2::new(x0, z0),
        Vec2::new(x1, z0),
        Vec2::new(x1, z1),
        Vec2::new(x0, z1),
    ]
}

fn collide_rect(m: &mut Model, [x0, z0, x1, z1]: [f32; 4], y0: f32, y1: f32) {
    m.collide(
        Vec3::new((x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0),
        Vec3::new(x1 - x0, y1 - y0, z1 - z0),
    );
}

/// The colours of a finish: the bodies, the tops and walks, the stairs.
fn colours(finish: Finish, palette: Palette) -> ([u8; 3], [u8; 3], [u8; 3]) {
    match (finish, palette) {
        (Finish::Plaster, _) => (PLASTER, PLASTER_TOP, PLASTER),
        (Finish::Stone, Palette::Teotihuacan) => (STONE, STONE_TOP, STONE_TOP),
        (Finish::Stone, Palette::Adobe) => ([174, 139, 99], [187, 153, 113], [187, 153, 113]),
        (Finish::Stone, Palette::Maya) => (LIMESTONE, LIMESTONE_TOP, LIMESTONE_TOP),
        (Finish::Overgrown, _) => (SCRUB, SCRUB_TOP, SCRUB_TOP),
        (Finish::Ruin, _) => (RUIN, RUIN_TOP, RUIN),
    }
}

/// The centre of face `f` of rectangle `r` in `(x, z)`, and the direction along it.
fn face_line(r: [f32; 4], f: Face) -> (Vec2, Vec2) {
    let [x0, z0, x1, z1] = r;
    let (cx, cz) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    match f {
        Face::PlusX => (Vec2::new(x1, cz), Vec2::Y),
        Face::MinusX => (Vec2::new(x0, cz), Vec2::Y),
        Face::PlusZ => (Vec2::new(cx, z1), Vec2::X),
        Face::MinusZ => (Vec2::new(cx, z0), Vec2::X),
    }
}

/// A flight from `foot` (at `y0`) up to `top` (at `y1`), `w` wide: a wedge proud of the body.
fn flight(b: &mut Builder, foot: Vec2, y0: f32, top: Vec2, y1: f32, w: f32) {
    let d = foot - top;
    if d.length() < 1e-3 {
        return;
    }
    let n = Vec2::new(-d.y, d.x).normalize() * w / 2.0;
    let p = |q: Vec2, y: f32| Vec3::new(q.x, y, q.y);
    let out = Vec3::new(d.x, 0.0, d.y).normalize() * (y1 - y0) + Vec3::Y * d.length();
    face(
        b,
        &[
            p(top + n, y1),
            p(top - n, y1),
            p(foot - n, y0),
            p(foot + n, y0),
        ],
        out,
    );
    let side = Vec3::new(n.x, 0.0, n.y);
    face(b, &[p(top + n, y1), p(top + n, y0), p(foot + n, y0)], side);
    face(b, &[p(top - n, y1), p(top - n, y0), p(foot - n, y0)], -side);
}

/// A pyramid in its finish, turned by its own yaw about its foot's centre.
fn pyramid(m: &mut Model, p: &Pyramid, finish: Finish, palette: Palette, lod: Lod) {
    let finish = p.finish.unwrap_or(finish);
    if p.yaw_deg == 0.0 {
        return pyramid_square(m, p, finish, palette, lod);
    }
    let mut own = Model::default();
    pyramid_square(&mut own, p, finish, palette, lod);
    let [x0, z0, x1, z1] = p.rect_m;
    let about = Vec2::new((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    m.extend_turned(own, about, p.yaw_deg.to_radians());
}

fn pyramid_square(m: &mut Model, p: &Pyramid, finish: Finish, palette: Palette, lod: Lod) {
    let (body, top, stair) = colours(finish, palette);
    let courses = p.courses(finish);
    for (k, c) in courses.iter().enumerate() {
        let y0 = if k == 0 && c.y0 <= 0.0 {
            -FOOTING_M
        } else {
            c.y0 - 0.01
        };
        let b = m.part(body);
        frustum(b, c.foot, y0, c.talud, c.y_talud);
        if c.y_top > c.y_talud {
            // The tablero: an upright panel in its frame, standing proud of the talud.
            let frame = if lod == Lod::Far {
                c.talud
            } else {
                inset(c.talud, -TABLERO_OUT_M)
            };
            frustum(b, frame, c.y_talud, frame, c.y_top);
            if lod != Lod::Far {
                // The frame's underside over the talud.
                face(b, &corners(frame, c.y_talud), Vec3::NEG_Y);
            }
        }
        // The top, and the walk round the next body's foot: drawn whole under it, which hides it.
        let cap = if lod == Lod::Far || c.y_top <= c.y_talud {
            c.talud
        } else {
            inset(c.talud, -TABLERO_OUT_M)
        };
        top_cap(m.part(top), cap, c.y_top);
        let mid = [
            (c.foot[0] + c.talud[0]) / 2.0,
            (c.foot[1] + c.talud[1]) / 2.0,
            (c.foot[2] + c.talud[2]) / 2.0,
            (c.foot[3] + c.talud[3]) / 2.0,
        ];
        collide_rect(m, mid, c.y0, c.y_top);
    }
    if finish == Finish::Ruin {
        return;
    }
    if lod != Lod::Far {
        for s in &p.stairs {
            let n = s.bodies.unwrap_or(courses.len()).min(courses.len());
            let out = s.face.out();
            for c in courses.iter().take(n).skip(s.first) {
                let (centre, along) = face_line(c.foot, s.face);
                let (top_centre, _) = face_line(c.talud, s.face);
                let shift = along * s.offset_m;
                let reach = out * STAIR_REACH * (c.y_top - c.y0);
                // The flight climbs the talud and the tablero to the walk above.
                let top_pt = top_centre + shift + out * TABLERO_OUT_M;
                flight(
                    m.part(stair),
                    centre + shift + reach,
                    c.y0.max(0.0),
                    top_pt,
                    c.y_top,
                    s.width_m,
                );
            }
        }
    }
    if lod == Lod::Full
        && let Some(spacing) = p.heads_m
    {
        heads(m, &courses, spacing, body);
    }
    let temple = finish == Finish::Plaster || p.temple_survives;
    if temple && let (Some([h, i]), Some(last)) = (p.temple_m, courses.last()) {
        let r = inset(last.talud, i);
        let (walls, band) = if finish == Finish::Plaster {
            (TEMPLE, PLASTER)
        } else {
            (stair, body)
        };
        let b = m.part(walls);
        prism(b, &rect_outline(r), last.y_top, last.y_top + 0.8 * h, false);
        // The roof: a painted band and its flat top.
        let roof = inset(r, -0.3);
        let b = m.part(band);
        prism(
            b,
            &rect_outline(roof),
            last.y_top + 0.8 * h,
            last.y_top + h,
            true,
        );
        collide_rect(m, r, last.y_top, last.y_top + h);
    }
}

/// Heads standing out from each tablero's middle along all four sides, every `spacing` metres.
fn heads(m: &mut Model, courses: &[Course], spacing: f32, colour: [u8; 3]) {
    let b = m.part(colour);
    let [out, across, up] = HEAD_M;
    for c in courses.iter().filter(|c| c.y_top > c.y_talud) {
        let y = (c.y_talud + c.y_top) / 2.0;
        let r = inset(c.talud, -TABLERO_OUT_M);
        for f in [Face::PlusX, Face::MinusX, Face::PlusZ, Face::MinusZ] {
            let (centre, along) = face_line(r, f);
            let half = if along == Vec2::X {
                (r[2] - r[0]) / 2.0
            } else {
                (r[3] - r[1]) / 2.0
            };
            let n = (2.0 * half / spacing).floor() as i32;
            for k in 0..=n {
                let t = -half + spacing * 0.5 + spacing * k as f32;
                if t > half - spacing * 0.25 {
                    break;
                }
                let at = centre + along * t + f.out() * out / 2.0;
                let size = if along == Vec2::X {
                    Vec3::new(across, up, out)
                } else {
                    Vec3::new(out, up, across)
                };
                b.cuboid(Vec3::new(at.x, y, at.y), size, Quat::IDENTITY);
            }
        }
    }
}

fn wall(m: &mut Model, w: &Wall, colour: [u8; 3]) {
    let (a, c) = (Vec2::from(w.from_m), Vec2::from(w.to_m));
    let d = (c - a).normalize();
    let n = Vec2::new(-d.y, d.x) * w.thick_m / 2.0;
    let outline = [a + n, c + n, c - n, a - n];
    prism(
        m.part(colour),
        &outline,
        w.bottom_m - FOOTING_M,
        w.top_m,
        false,
    );
    let mid = (a + c) / 2.0;
    let len = a.distance(c);
    // An axis-aligned box round the wall: the cross walls run across the avenue's axes.
    let half = Vec2::new(
        (d.x.abs() * len + d.y.abs() * w.thick_m) / 2.0,
        (d.y.abs() * len + d.x.abs() * w.thick_m) / 2.0,
    );
    collide_rect(
        m,
        [
            mid.x - half.x,
            mid.y - half.y,
            mid.x + half.x,
            mid.y + half.y,
        ],
        w.bottom_m,
        w.top_m,
    );
}

/// The highest point (m) a site's stage reaches, as drawn.
#[cfg(test)]
fn summit(params: &Map<String, Value>) -> Option<f32> {
    let s = Site::from_params(params)?;
    let ruin = s.finish == Finish::Ruin;
    let walls = s.walls.iter().map(|w| {
        if ruin {
            w.bottom_m + RUIN_WALL * (w.top_m - w.bottom_m)
        } else {
            w.top_m
        }
    });
    let floors = s.floors.iter().filter(|_| !ruin).map(|_| GROUND_TOP_M);
    let columns = s
        .columns
        .iter()
        .map(|c| match c.finish.unwrap_or(s.finish) {
            Finish::Plaster => c.base_m + c.height_m + 1.0,
            Finish::Stone => c.base_m + c.height_m,
            Finish::Overgrown | Finish::Ruin => c.base_m + COLUMN_STUB * c.height_m,
        });
    let towers = s.towers.iter().map(|t| match t.finish.unwrap_or(s.finish) {
        Finish::Plaster => t.base_m + t.height_m + 0.55 * t.radius_m,
        Finish::Ruin => t.base_m + 0.5 * t.height_m,
        _ => t.base_m + t.height_m,
    });
    s.pyramids
        .iter()
        .map(|p| p.summit(p.finish.unwrap_or(s.finish)))
        .chain(walls)
        .chain(floors)
        .chain(columns)
        .chain(towers)
        .reduce(f32::max)
}

/// A colonnade: its columns (stubs once fallen), roofed as built.
fn colonnade(m: &mut Model, c: &Columns, finish: Finish, palette: Palette) {
    let finish = c.finish.unwrap_or(finish);
    let mut own = Model::default();
    let (body, top, _) = colours(finish, palette);
    let [x0, z0, x1, z1] = c.rect_m;
    let (nx, nz) = (
        ((x1 - x0) / c.spacing_m).floor().max(0.0) as usize + 1,
        ((z1 - z0) / c.spacing_m).floor().max(0.0) as usize + 1,
    );
    let (sx, sz) = (
        (x1 - x0 - (nx - 1) as f32 * c.spacing_m) / 2.0,
        (z1 - z0 - (nz - 1) as f32 * c.spacing_m) / 2.0,
    );
    let height = match finish {
        Finish::Plaster | Finish::Stone => c.height_m,
        Finish::Overgrown | Finish::Ruin => COLUMN_STUB * c.height_m,
    };
    let b = own.part(if finish == Finish::Plaster {
        TEMPLE
    } else {
        body
    });
    for i in 0..nx {
        for j in 0..nz {
            let (x, z) = (
                x0 + sx + i as f32 * c.spacing_m,
                z0 + sz + j as f32 * c.spacing_m,
            );
            b.cuboid(
                Vec3::new(x, c.base_m + (height - FOOTING_M) / 2.0, z),
                Vec3::new(COLUMN_M, height + FOOTING_M, COLUMN_M),
                Quat::IDENTITY,
            );
        }
    }
    if finish == Finish::Plaster {
        let roof = inset(c.rect_m, -1.0);
        prism(
            own.part(top),
            &rect_outline(roof),
            c.base_m + height,
            c.base_m + height + 1.0,
            true,
        );
    }
    collide_rect(&mut own, c.rect_m, c.base_m, c.base_m + height);
    let about = Vec2::new((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    m.extend_turned(own, about, c.yaw_deg.to_radians());
}

/// A round tower, domed as built, its upper part fallen as a ruin.
fn tower(m: &mut Model, t: &Tower, finish: Finish, palette: Palette) {
    let finish = t.finish.unwrap_or(finish);
    let (body, top, _) = colours(finish, palette);
    let r = t.radius_m;
    let (y0, y1) = (t.base_m - FOOTING_M, t.base_m + t.height_m);
    let shaft = match finish {
        Finish::Ruin => t.base_m + 0.5 * t.height_m,
        _ => y1,
    };
    let c = Vec2::from(t.centre_m);
    lathe(m.part(body), c, &[(r, y0), (r, shaft)], TOWER_SIDES, 0.0);
    match finish {
        Finish::Plaster => lathe(
            m.part(top),
            c,
            &[
                (r, shaft),
                (0.8 * r, shaft + 0.35 * r),
                (0.0, shaft + 0.55 * r),
            ],
            TOWER_SIDES,
            0.0,
        ),
        _ => lathe(
            m.part(top),
            c,
            &[(r, shaft), (0.0, shaft)],
            TOWER_SIDES,
            0.0,
        ),
    }
    collide_rect(m, [c.x - r, c.y - r, c.x + r, c.y + r], t.base_m, shaft);
}

pub fn talud_tablero(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let s = Site::from_params(params)?;
    let mut m = Model::default();
    let (_, top, _) = colours(s.finish, s.palette);
    if !matches!(s.finish, Finish::Ruin | Finish::Overgrown) {
        for f in &s.floors {
            prism(
                m.part(top),
                &rect_outline(f.rect_m),
                -0.2,
                GROUND_TOP_M,
                false,
            );
        }
    }
    for w in &s.walls {
        if s.finish == Finish::Ruin {
            // A fallen wall: a low grassed bank along its line.
            let low = Wall {
                top_m: w.bottom_m + RUIN_WALL * (w.top_m - w.bottom_m),
                thick_m: w.thick_m * 2.0,
                ..w.clone()
            };
            wall(&mut m, &low, RUIN);
        } else {
            wall(&mut m, w, colours(s.finish, s.palette).0);
        }
    }
    for p in &s.pyramids {
        pyramid(&mut m, p, s.finish, s.palette, lod);
    }
    for c in &s.columns {
        colonnade(&mut m, c, s.finish, s.palette);
    }
    for t in &s.towers {
        tower(&mut m, t, s.finish, s.palette);
    }
    Some(m)
}

#[cfg(test)]
#[path = "mesoamerica_tests.rs"]
mod tests;
