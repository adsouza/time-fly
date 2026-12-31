//! Pictures a landmark for its poster: its own model from the front and a little above, in a few
//! flat tones, as printed travel posters have them. It rests between its steps
//! ([`super::print::rest`]).

use bevy::prelude::*;
use timefly_core::landmarks::table::{Entry, Stage};
use timefly_landmarks::Seat;
use timefly_landmarks::models::{self, Lod};
use timefly_wording::ads::posters::Poster;

use super::print::rest;

type Rgb = [u8; 3];

/// How many points a texel of the poster is drawn from, across and down.
const FINE: usize = 2;
/// A model of more triangles than this is drawn from its coarser one.
const MOST: usize = 120_000;

/// A landmark drawn on nothing: its colour in each texel, and how much of the texel it covers.
pub(super) struct View {
    pub size: [u32; 2],
    texels: Vec<([f32; 3], f32)>,
    /// How far down (texels) the ground it stands on begins behind it.
    pub horizon: u32,
}

impl View {
    /// The colour at a texel over `behind`.
    pub fn over(&self, [x, y]: [u32; 2], behind: Rgb) -> Rgb {
        let (colour, cover) = self.texels[(y * self.size[0] + x) as usize];
        [0, 1, 2].map(|i| (colour[i] + f32::from(behind[i]) * (1.0 - cover)).round() as u8)
    }

    /// The share of the picture that the landmark covers.
    pub fn covers(&self) -> f32 {
        self.texels.iter().map(|t| t.1).sum::<f32>() / self.texels.len() as f32
    }
}

/// A triangle in the model's own space and its flat colour.
struct Face([Vec3; 3], Rgb);

/// The mesh's triangles. Most models are flat shaded, whose corners follow each other unlisted.
fn triangles(mesh: &Mesh) -> Vec<[Vec3; 3]> {
    let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION);
    let points = points.and_then(|p| p.as_float3()).unwrap_or_default();
    let listed = mesh.indices().map(|i| i.iter().collect::<Vec<_>>());
    let order = listed.unwrap_or_else(|| (0..points.len()).collect());
    let corners: Vec<_> = order.into_iter().map(|i| Vec3::from(points[i])).collect();
    let (threes, _) = corners.as_chunks::<3>();
    threes.to_vec()
}

fn faces(stage: &Stage, most: usize) -> Option<Vec<Face>> {
    let of = |lod| {
        let model = models::build(&stage.params, &Seat::default(), lod)?;
        let mut faces = Vec::new();
        for (colour, mesh) in model.meshes() {
            faces.extend(triangles(&mesh).into_iter().map(|t| Face(t, colour)));
        }
        Some(faces)
    };
    let mid = of(Lod::Mid).filter(|f| !f.is_empty());
    let mut faces = match mid {
        Some(faces) if faces.len() <= most => faces,
        rest => of(Lod::Far).filter(|f| !f.is_empty()).or(rest)?,
    };
    let height = |f: fn(f32, f32) -> f32| {
        let ys = faces.iter().flat_map(|Face(t, _)| t).map(|p| p.y);
        ys.reduce(f)
    };
    let (deep, tall) = (height(f32::min)?, height(f32::max)?);
    if is_pit(deep, tall) {
        return Some(faces);
    }
    // What others have below the ground are their foundations.
    let foot = 0.0f32.max(deep);
    faces.retain(|Face(t, _)| t.iter().any(|p| p.y > foot + 0.05));
    for Face(t, _) in &mut faces {
        t.iter_mut().for_each(|p| p.y = p.y.max(foot));
    }
    Some(faces)
}

/// Whether something from `deep` to `tall` (m) over the ground is a pit in it.
fn is_pit(deep: f32, tall: f32) -> bool {
    tall < -deep * 0.5
}

/// From `part`'s model space to `whole`'s: a model's `x` runs along its footprint, and its `z` to
/// the right of that.
fn joined(whole: &Entry, part: &Entry) -> impl Fn(Vec3) -> Vec3 + use<> {
    let ([lat, lon], [to_lat, to_lon]) = (whole.anchor, part.anchor);
    let north = (to_lat - lat) * M_PER_DEGREE;
    let east = (to_lon - lon) * M_PER_DEGREE * lat.to_radians().cos();
    let (sin, cos) = whole.yaw_deg.to_radians().sin_cos();
    let at = Vec3::new(
        (east * sin + north * cos) as f32,
        0.0,
        (east * cos - north * sin) as f32,
    );
    let turn = Quat::from_rotation_y((whole.yaw_deg - part.yaw_deg).to_radians() as f32);
    move |p| at + turn * p
}
const M_PER_DEGREE: f64 = 111_320.0;

/// Every triangle of a poster's landmark, with all its parts.
async fn scene(poster: &Poster) -> Option<Vec<Face>> {
    let mut all = Vec::new();
    let mut parts = poster.parts();
    if ALONE.contains(&poster.entry.id.as_str()) {
        parts.truncate(1);
    }
    for (entry, stage) in parts {
        let put = joined(poster.entry, entry);
        let faces = faces(stage, MOST.saturating_sub(all.len())).unwrap_or_default();
        all.extend((faces.into_iter()).map(|Face(t, colour)| Face(t.map(&put), colour)));
        rest().await;
    }
    (!all.is_empty()).then_some(all)
}

/// Landmarks whose best side the rule below misses: how much farther round to the left (degrees)
/// they are looked at from.
const ROUND: &[(&str, f32)] = &[("cliff-palace", 180.0), ("guggenheim-new-york", 180.0)];

/// Landmarks whose grounds have towers of their own: the share of the height, from the top, that
/// only the landmark itself reaches into.
const UPPER: &[(&str, f32)] = &[("kansai", 1.0), ("taj-mahal", 0.45)];
const UPPER_SHARE: f32 = 0.65;

/// Landmarks of small things whose tallest is no picture of them.
const WHOLE: &[&str] = &["central-park"];

/// Landmarks pictured without their parts, which are too far off to be in one picture with them.
const ALONE: &[&str] = &["great-zimbabwe", "national-mall", "three-gorges-dam"];

/// Landmarks that stand on a mountain of their own: the share of its height, from the top, that
/// is worth a picture.
const SUMMIT: &[(&str, f32)] = &[("christ-the-redeemer", 0.07)];

fn found(table: &[(&str, f32)], id: &str) -> Option<f32> {
    table.iter().find(|(of, _)| *of == id).map(|(_, n)| *n)
}

/// What of a model is worth showing: its lowest and highest corners in the model's own space.
#[derive(Clone, Copy)]
struct Frame {
    low: Vec3,
    high: Vec3,
    /// Whether the rest of it runs on past the picture's edges.
    part: bool,
    /// Whether it is a pit, as a mine is: all below the ground, and looked into over its rim.
    pit: bool,
}

impl Frame {
    /// Itself, or half as large again all round when there is more about it to show.
    fn around(self) -> Self {
        let more = if self.part { 0.5 } else { 0.0 };
        let more = (self.high - self.low).with_y(0.0) * more;
        Self {
            low: self.low - more,
            high: self.high + more,
            ..self
        }
    }

    fn holds(&self, p: Vec3) -> bool {
        (self.low.x..=self.high.x).contains(&p.x) && (self.low.z..=self.high.z).contains(&p.z)
    }

    /// Whether `p`, down a pit, is seen through its mouth by an eye that is `toward` it.
    fn sees(&self, p: Vec3, toward: Vec3) -> bool {
        let over = p + toward * ((self.low.y - p.y).max(0.0) / toward.y);
        let half = (self.high - self.low) * 0.5;
        let off = (over - (self.low + half)) / half.max(Vec3::splat(1e-3));
        off.xz().length_squared() < 1.0
    }
}

/// The upper part of a landmark is what people come for: when it stands on a small share of the
/// ground, as the Taj Mahal does in its garden, the picture closes in on it.
fn frame(points: impl Iterator<Item = Vec3> + Clone, id: &str) -> Option<Frame> {
    let low = points.clone().reduce(Vec3::min)?;
    let high = points.clone().reduce(Vec3::max)?;
    if is_pit(low.y, high.y) {
        // It is as wide as its rim.
        let low = low.with_y(high.y.min(0.0));
        return Some(Frame {
            low,
            high,
            part: false,
            pit: true,
        });
    }
    let summit = found(SUMMIT, id);
    let share = summit.or_else(|| found(UPPER, id)).unwrap_or(UPPER_SHARE);
    let from = high.y - (high.y - low.y) * share;
    let upper = points.filter(|p| p.y >= from);
    let mut upper_low = upper.clone().reduce(Vec3::min)?;
    let upper_high = upper.reduce(Vec3::max)?;
    let across = |a: Vec3, b: Vec3| (b - a).x.max((b - a).z);
    if summit.is_none() {
        upper_low.y = low.y;
        if across(upper_low, upper_high) > across(low, high) * 0.6 {
            return Some(Frame {
                low,
                high,
                part: false,
                pit: false,
            });
        }
    }
    Some(Frame {
        low: upper_low,
        high: upper_high,
        part: true,
        pit: false,
    })
}

/// How the model is looked at: the way right, the way up and the way toward the eye.
fn look(frame: &Frame, id: &str) -> [Vec3; 3] {
    let size = (frame.high - frame.low).max(Vec3::splat(0.1));
    // A park or a city plan is looked down on, a tower up at.
    let flat = size.y / size.x.max(size.z);
    // A bridge is seen along its deck, or it would be a line.
    let long = size.x.max(size.z) / size.x.min(size.z) > 6.0;
    let down: f32 = if long {
        0.22
    } else if flat < 0.08 {
        0.72
    } else if flat < 0.3 {
        0.42
    } else {
        0.2
    };
    // Its long side is turned to the eye, and a bit of the other shows.
    let off = if long { 1.05 } else { 0.5 };
    let turn = if size.x >= size.z {
        off
    } else {
        std::f32::consts::FRAC_PI_2 - off
    };
    let turn = turn + found(ROUND, id).unwrap_or(0.0).to_radians();
    let toward = Vec3::new(turn.sin() * down.cos(), down.sin(), turn.cos() * down.cos());
    let right = Vec3::Y.cross(toward).normalize();
    [right, toward.cross(right), toward]
}

/// The tones the light falls into, as so many inks: from the shade to the full sun.
const TONES: [f32; 5] = [0.50, 0.66, 0.82, 0.96, 1.1];

fn ink(normal: Vec3, colour: Rgb, shade: Rgb) -> [f32; 3] {
    let light = Vec3::new(-0.45, 0.7, 0.56);
    let lit = 0.5 + 0.5 * normal.dot(light);
    let tone = TONES[((lit * TONES.len() as f32) as usize).min(TONES.len() - 1)];
    // What is in shade goes over to the poster's own dark ink.
    let toward = (1.0 - tone).max(0.0) * 0.55;
    [0, 1, 2].map(|i| {
        let own = f32::from(colour[i]) * tone;
        (own + (f32::from(shade[i]) - own) * toward).clamp(0.0, 255.0)
    })
}

/// A landmark that covers less of its picture than this is a scatter of small things, as Bagan's
/// temples are: the picture goes to the tallest of them.
const LEAST: f32 = 0.05;
/// How far round the tallest it then shows, by its height: as near as lets it fill no more than
/// [`FULL`] of the picture.
const NEAR_BY: [f32; 3] = [2.5, 6.0, 15.0];
const FULL: f32 = 0.6;

/// The poster's landmark in a picture of `size` texels, its shaded sides toward the colour
/// `shade`. `None` when it has no model to draw.
pub(super) async fn picture(poster: &Poster, size: [u32; 2], shade: Rgb) -> Option<View> {
    let faces = scene(poster).await?;
    let id = poster.entry.id.as_str();
    let points = || faces.iter().flat_map(|Face(t, _)| t).copied();
    let whole = frame(points(), id)?;
    let view = whole.draw(&faces, id, size, shade).await;
    if view.covers() >= LEAST || WHOLE.contains(&id) {
        return Some(view);
    }
    let top = points().max_by(|a, b| a.y.total_cmp(&b.y))?;
    for near_by in NEAR_BY {
        let by = Vec3::new(1.0, 0.0, 1.0) * ((top.y - whole.low.y) * near_by).max(3.0);
        let near = Frame {
            low: (top - by).with_y(whole.low.y),
            high: top + by,
            part: true,
            pit: false,
        };
        let near = near.draw(&faces, id, size, shade).await;
        if (LEAST..FULL).contains(&near.covers()) {
            return Some(near);
        }
    }
    Some(view)
}

impl Frame {
    /// The `faces` in it, as [`picture`] has them.
    async fn draw(self, faces: &[Face], id: &str, size: [u32; 2], shade: Rgb) -> View {
        let axes = look(&self, id);
        let seen = |p: Vec3| Vec3::from(axes.map(|a| a.dot(p)));
        let (mut least, mut most) = (Vec3::MAX, Vec3::MIN);
        let points = faces.iter().flat_map(|Face(t, _)| t);
        for &p in points.filter(|p| self.holds(**p) && p.y >= self.low.y) {
            (least, most) = (least.min(seen(p)), most.max(seen(p)));
        }
        let around = self.around();
        let (low, high) = (around.low, around.high);
        let ground = |x: f32, z: f32| seen(Vec3::new(x, self.low.y.max(0.0), z)).y;
        // The farthest corner of its ground, which the horizon is behind.
        let corners = [
            (low.x, low.z),
            (high.x, low.z),
            (low.x, high.z),
            (high.x, high.z),
        ];
        let back = corners
            .map(|(x, z)| ground(x, z))
            .into_iter()
            .fold(f32::MIN, f32::max);

        let [wide, high_px] = size.map(|n| n as usize * FINE);
        let span = (most - least).max(Vec3::splat(1e-3));
        // Some of what is around a part is shown on both sides of it.
        let margin = if self.part { 1.2 } else { 1.03 };
        let mut scale = (wide as f32 / (span.x * margin)).min(high_px as f32 / (span.y * 1.03));
        if !self.part {
            // There is sky over the ground's far end.
            scale = scale.min(high_px as f32 * (1.0 - SKY) / (back - least.y).max(1e-3));
        }
        let middle = (least.x + most.x) * 0.5;
        let place = |p: Vec3| {
            let s = seen(p);
            // It stands on the picture's foot.
            Vec3::new(
                wide as f32 * 0.5 + (s.x - middle) * scale,
                high_px as f32 - (s.y - least.y) * scale - 1.0,
                s.z,
            )
        };
        let back = high_px as f32 - (back - least.y) * scale;
        let horizon = (back / FINE as f32).clamp(size[1] as f32 * SKY, size[1] as f32) as u32;
        // What stands beyond the horizon would hang in the sky.
        let beyond =
            |p: &Vec3| place(p.with_y(self.low.y.max(0.0))).y < (horizon as usize * FINE) as f32;
        let mut fine = Fine::new(wide, high_px);
        for (k, Face(t, colour)) in faces.iter().enumerate() {
            if k % 15_000 == 14_999 {
                rest().await;
            }
            if t.iter().all(beyond) {
                continue;
            }
            let normal = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
            let away = normal.dot(axes[2]) < 0.0;
            // Thin things are drawn from both sides, lit on the side that is seen.
            let normal = if away { -normal } else { normal };
            let ink = ink(normal, *colour, shade);
            if self.pit {
                fine.fill(t.map(place), ink, |[a, b, c]| {
                    self.sees(t[0] * a + t[1] * b + t[2] * c, axes[2])
                });
            } else if t.iter().all(|&p| around.holds(p)) {
                fine.fill(t.map(place), ink, |_| true);
            } else {
                fine.fill(t.map(place), ink, |[a, b, c]| {
                    around.holds(t[0] * a + t[1] * b + t[2] * c)
                });
            }
        }
        rest().await;
        View {
            size,
            texels: fine.texels(size),
            horizon,
        }
    }
}
/// The least share of a picture, from the top, that is sky.
const SKY: f32 = 0.35;

/// The points a picture is drawn from: how near the eye each is, and its colour.
struct Fine {
    wide: usize,
    near: Vec<f32>,
    colour: Vec<[f32; 3]>,
}

impl Fine {
    fn new(wide: usize, high: usize) -> Self {
        Self {
            wide,
            near: vec![f32::MIN; wide * high],
            colour: vec![[0.0; 3]; wide * high],
        }
    }

    /// Fills a triangle where it is `wanted`, by the share that each corner has in the spot.
    fn fill(&mut self, [a, b, c]: [Vec3; 3], colour: [f32; 3], wanted: impl Fn([f32; 3]) -> bool) {
        let area = (b - a).truncate().perp_dot((c - a).truncate());
        if area.abs() < 1e-6 {
            return;
        }
        let high = self.near.len() / self.wide;
        let (low, top) = (a.min(b).min(c), a.max(b).max(c));
        let span = |from: f32, to: f32, most: usize| {
            let from = (from - 0.5).ceil().max(0.0) as usize;
            let to = (to + 0.5).floor().clamp(0.0, most as f32) as usize;
            from..to
        };
        for y in span(low.y, top.y, high) {
            for x in span(low.x, top.x, self.wide) {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - a.truncate();
                let u = p.perp_dot((c - a).truncate()) / area;
                let v = (b - a).truncate().perp_dot(p) / area;
                if u < 0.0 || v < 0.0 || u + v > 1.0 {
                    continue;
                }
                let near = a.z + (b.z - a.z) * u + (c.z - a.z) * v;
                let k = y * self.wide + x;
                if near > self.near[k] && wanted([1.0 - u - v, u, v]) {
                    self.near[k] = near;
                    self.colour[k] = colour;
                }
            }
        }
    }

    fn texels(&self, [wide, high]: [u32; 2]) -> Vec<([f32; 3], f32)> {
        const SHARE: f32 = 1.0 / (FINE * FINE) as f32;
        let texel = |x: usize, y: usize| {
            let mut sum = ([0.0; 3], 0.0);
            for k in 0..FINE * FINE {
                let at = (y * FINE + k / FINE) * self.wide + x * FINE + k % FINE;
                if self.near[at] > f32::MIN {
                    sum.1 += SHARE;
                    for (to, from) in sum.0.iter_mut().zip(self.colour[at]) {
                        *to += from * SHARE;
                    }
                }
            }
            sum
        };
        let rows = 0..high as usize;
        rows.flat_map(|y| (0..wide as usize).map(move |x| texel(x, y)))
            .collect()
    }
}
