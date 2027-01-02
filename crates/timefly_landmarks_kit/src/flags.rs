//! Waving flags on landmarks: where each flag hangs, its shape and procedural pattern, the mesh
//! that `flag.wesl` ripples in the wind, and the rasterizer that paints its pattern without image
//! files.

use std::f32::consts::{PI, TAU};

use bevy_asset::RenderAssetUsages;
use bevy_mesh::{Indices, PrimitiveTopology};

use crate::models::Lod;
use crate::prelude::*;

/// How a flag is pinned and shaped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Shape {
    /// A rectangular flag pinned along its hoist (`u = 0`), flying out along `u = 1`.
    #[default]
    Rect,
    /// A triangular pennant pinned along its hoist (`u = 0`), tapering to a point at `u = 1`.
    Pennant,
    /// A vertical banner or prayer flag pinned along its top edge (`v = 0`), fluttering at `v = 1`.
    Hanging,
}

/// Simple centred or geometric emblems painted on a solid field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EmblemKind {
    /// A crescent opening toward the fly, with width/height × 100 in `aspect_centi`.
    Crescent { aspect_centi: u16 },
    /// A centred rectangle covering 32% of the fly and 50% of the hoist.
    Square,
    /// A 2×2 chequer pattern alternating `field` and `emblem`.
    Checkered2x2,
}

/// Procedural flag pattern painted to an RGBA8 sRGB texture in the shell.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Pattern {
    /// One flat colour.
    Solid([u8; 3]),
    /// Horizontal bands from top to bottom with integer height weights.
    HorizontalStripes(Vec<([u8; 3], u8)>),
    /// Equal vertical bands from hoist to fly.
    VerticalStripes(Vec<[u8; 3]>),
    /// Alternating horizontal stripes with an upper-hoist canton and optional star grid.
    Canton {
        stripes: u8,
        stripe_a: [u8; 3],
        stripe_b: [u8; 3],
        canton: [u8; 3],
        canton_fly_milli: u16,
        canton_stripes: u8,
        star: [u8; 3],
        star_rows: u8,
        star_cols: u8,
        aspect_centi: u16,
    },
    /// A centred horizontal and vertical cross.
    Cross {
        field: [u8; 3],
        cross: [u8; 3],
        width_milli: u16,
    },
    /// A diagonal X cross (saltire).
    Saltire {
        field: [u8; 3],
        cross: [u8; 3],
        width_milli: u16,
    },
    /// A solid field with a geometric emblem.
    Emblem {
        field: [u8; 3],
        emblem: [u8; 3],
        kind: EmblemKind,
    },
}

impl Pattern {
    /// Convenience builder for a Stars-and-Stripes style canton flag.
    #[expect(clippy::too_many_arguments, reason = "explicit flag specification")]
    pub fn us(
        stripes: u8,
        canton_stripes: u8,
        star_rows: u8,
        star_cols: u8,
        aspect_centi: u16,
        red: [u8; 3],
        white: [u8; 3],
        blue: [u8; 3],
    ) -> Self {
        Self::Canton {
            stripes,
            stripe_a: red,
            stripe_b: white,
            canton: blue,
            canton_fly_milli: 400,
            canton_stripes,
            star: white,
            star_rows,
            star_cols,
            aspect_centi,
        }
    }
}

/// One waving flag attached to a landmark model.
#[derive(Clone, Debug, PartialEq)]
pub struct Flag {
    /// Top hoist attachment point on the pole centreline (or top-left corner along `way` for
    /// [`Shape::Hanging`]), in model space.
    pub hoist: Vec3,
    /// Horizontal length of the cloth from hoist to fly edge (or bar width for `Hanging`), in m.
    pub fly_m: f32,
    /// Vertical height of the cloth downward along `-Y`, in m.
    pub hoist_m: f32,
    /// Offset along the fly direction so `u = 0` clears the staff surface (`0.0` for `Hanging`).
    pub staff_radius_m: f32,
    /// Optional fixed horizontal direction in model `(x, z)`; `None` follows the prevailing wind
    /// (or `wind.perp()` for `Hanging`).
    pub way: Option<Vec2>,
    /// Pinning and silhouette shape.
    pub shape: Shape,
    /// Pattern painted across `[0, 1] × [0, 1]`.
    pub pattern: Pattern,
}

impl Flag {
    /// A rectangular wind-aligned flag pinned at `hoist`.
    pub fn new(
        hoist: Vec3,
        fly_m: f32,
        hoist_m: f32,
        staff_radius_m: f32,
        pattern: Pattern,
    ) -> Self {
        Self {
            hoist,
            fly_m,
            hoist_m,
            staff_radius_m,
            way: None,
            shape: Shape::Rect,
            pattern,
        }
    }

    /// Fixes the flag's horizontal direction in model `(x, z)`.
    pub fn with_way(mut self, way: Vec2) -> Self {
        self.way = Some(way);
        self
    }

    /// Sets the flag's silhouette and pinning mode.
    pub fn with_shape(mut self, shape: Shape) -> Self {
        self.shape = shape;
        self
    }
}

/// Grid subdivisions `(cols, rows)` for a flag of dimensions `(fly_m, hoist_m)` at `lod`.
fn grid_steps(flag: &Flag, lod: Lod) -> (usize, usize) {
    let small = flag.fly_m.max(flag.hoist_m) < 1.2;
    match (lod, small) {
        (Lod::Full, true) => (6, 4),
        (Lod::Mid, true) => (3, 2),
        (Lod::Far, true) => (1, 1),
        (Lod::Full, false) => (24, 14),
        (Lod::Mid, false) => (10, 6),
        (Lod::Far, false) => (2, 1),
    }
}

/// Builds one mesh holding every flag in `flags`, oriented along `flag.way` or `wind`.
///
/// Vertex layout:
/// - `POSITION`: rest pose in model space.
/// - `NORMAL`: `side = fly × down` (`down × side == fly`, relied on by `flag.wesl`).
/// - `UV_0`: `[u, v]` in `[0, 1]²`.
/// - `UV_1`: `[signed_fly_m, hoist_m]`, negative `x` signalling [`Shape::Hanging`].
pub fn mesh(flags: &[&Flag], lod: Lod, wind: Vec2) -> Mesh {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uv0 = Vec::new();
    let mut uv1 = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    for flag in flags {
        let (cols, rows) = grid_steps(flag, lod);
        let dir = match (flag.shape, flag.way) {
            (_, Some(way)) => way,
            (Shape::Hanging, None) => wind.perp(),
            (Shape::Rect | Shape::Pennant, None) => wind,
        }
        .normalize_or(Vec2::X);
        let fly = Vec3::new(dir.x, 0.0, dir.y);
        let down = Vec3::NEG_Y;
        let side = fly.cross(down);
        let uv1_val = [
            if flag.shape == Shape::Hanging {
                -flag.fly_m
            } else {
                flag.fly_m
            },
            flag.hoist_m,
        ];
        let base = positions.len() as u32;
        for r in 0..=rows {
            let v = r as f32 / rows as f32;
            for c in 0..=cols {
                let u = c as f32 / cols as f32;
                let v_pos = if flag.shape == Shape::Pennant {
                    v * (1.0 - u) + 0.5 * u
                } else {
                    v
                };
                let p = flag.hoist
                    + fly * (flag.staff_radius_m + u * flag.fly_m)
                    + down * (v_pos * flag.hoist_m);
                positions.push(p.to_array());
                normals.push(side.to_array());
                uv0.push([u, v]);
                uv1.push(uv1_val);
            }
        }
        let stride = (cols + 1) as u32;
        for r in 0..rows as u32 {
            for c in 0..cols as u32 {
                let a = base + r * stride + c;
                let b = a + 1;
                let e = a + stride;
                let d = e + 1;
                indices.extend([a, b, d, a, d, e]);
            }
        }
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv0)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, uv1)
    .with_inserted_indices(Indices::U32(indices))
}

/// Whether `(dx, dy)` in isotropic star space lies inside a point-up 5-pointed star of outer
/// radius `outer_r`.
fn in_star(dx: f32, dy: f32, outer_r: f32) -> bool {
    let r = (dx * dx + dy * dy).sqrt();
    if r > outer_r {
        return false;
    }
    let inner_r = outer_r * 0.381_966;
    if r <= inner_r {
        return true;
    }
    // Fold polar angle (0 at top: -y) into [0, PI / 5].
    let sector = TAU / 5.0;
    let angle = dx.atan2(-dy).rem_euclid(sector);
    let a = if angle > PI / 5.0 {
        sector - angle
    } else {
        angle
    };
    let (p0, p1) = (
        Vec2::new(0.0, outer_r),
        Vec2::new(inner_r * (PI / 5.0).sin(), inner_r * (PI / 5.0).cos()),
    );
    let pt = Vec2::new(r * a.sin(), r * a.cos());
    let edge = p1 - p0;
    let side = edge.x * (pt.y - p0.y) - edge.y * (pt.x - p0.x);
    side <= 0.0
}

/// Samples a `Canton` pattern at `(u, v)` in `[0, 1]²`.
#[expect(clippy::too_many_arguments, reason = "explicit canton parameters")]
fn sample_canton(
    u: f32,
    v: f32,
    stripes: u8,
    stripe_a: [u8; 3],
    stripe_b: [u8; 3],
    canton: [u8; 3],
    canton_fly_milli: u16,
    canton_stripes: u8,
    star: [u8; 3],
    star_rows: u8,
    star_cols: u8,
    aspect_centi: u16,
) -> [u8; 3] {
    let n = stripes.max(1) as f32;
    let c_fly = f32::from(canton_fly_milli) / 1000.0;
    let c_hoist = (f32::from(canton_stripes) / n).clamp(0.0, 1.0);
    if u < c_fly && v < c_hoist {
        if star_rows > 0 && star_cols > 0 {
            let aspect = (f32::from(aspect_centi) / 100.0).max(0.1);
            let cell_w = c_fly / f32::from(star_cols);
            let cell_h = c_hoist / f32::from(star_rows);
            let r = 0.36 * (cell_w * aspect).min(cell_h);
            let col = (u / cell_w).floor().min(f32::from(star_cols - 1));
            let row = (v / cell_h).floor().min(f32::from(star_rows - 1));
            let cx = (col + 0.5) * cell_w;
            let cy = (row + 0.5) * cell_h;
            if in_star((u - cx) * aspect, v - cy, r) {
                return star;
            }
        }
        return canton;
    }
    let idx = (v * n).floor().clamp(0.0, n - 1.0) as u32;
    if idx.is_multiple_of(2) {
        stripe_a
    } else {
        stripe_b
    }
}

/// Samples a `HorizontalStripes` pattern at `v` in `[0, 1]`.
fn sample_horizontal(bands: &[([u8; 3], u8)], v: f32) -> [u8; 3] {
    let total: u32 = bands.iter().map(|&(_, w)| u32::from(w.max(1))).sum();
    if total == 0 {
        return [255, 255, 255];
    }
    let target = (v.clamp(0.0, 0.999_99) * total as f32) as u32;
    let mut acc = 0u32;
    for &(colour, w) in bands {
        acc += u32::from(w.max(1));
        if target < acc {
            return colour;
        }
    }
    bands.last().map_or([255, 255, 255], |&(c, _)| c)
}

/// Samples an `Emblem` pattern at `(u, v)` in `[0, 1]²`.
fn sample_emblem(u: f32, v: f32, field: [u8; 3], emblem: [u8; 3], kind: EmblemKind) -> [u8; 3] {
    match kind {
        EmblemKind::Crescent { aspect_centi } => {
            let aspect = (f32::from(aspect_centi) / 100.0).max(0.1);
            let outer = Vec2::new((u - 0.44) * aspect, v - 0.5);
            let inner = Vec2::new((u - 0.44) * aspect - 0.08, v - 0.5);
            if outer.length() <= 0.26 && inner.length() > 0.21 {
                emblem
            } else {
                field
            }
        }
        EmblemKind::Square => {
            if (0.34..=0.66).contains(&u) && (0.25..=0.75).contains(&v) {
                emblem
            } else {
                field
            }
        }
        EmblemKind::Checkered2x2 => {
            if (u < 0.5) ^ (v < 0.5) {
                emblem
            } else {
                field
            }
        }
    }
}

/// Samples `pattern` at normalized texture coordinates `(u, v)` in `[0, 1]²`.
fn sample(pattern: &Pattern, u: f32, v: f32) -> [u8; 3] {
    match pattern {
        Pattern::Solid(c) => *c,
        Pattern::HorizontalStripes(bands) => sample_horizontal(bands, v),
        Pattern::VerticalStripes(bands) => {
            if bands.is_empty() {
                return [255, 255, 255];
            }
            let idx = (u.clamp(0.0, 0.999_99) * bands.len() as f32) as usize;
            bands[idx]
        }
        Pattern::Canton {
            stripes,
            stripe_a,
            stripe_b,
            canton,
            canton_fly_milli,
            canton_stripes,
            star,
            star_rows,
            star_cols,
            aspect_centi,
        } => sample_canton(
            u,
            v,
            *stripes,
            *stripe_a,
            *stripe_b,
            *canton,
            *canton_fly_milli,
            *canton_stripes,
            *star,
            *star_rows,
            *star_cols,
            *aspect_centi,
        ),
        Pattern::Cross {
            field,
            cross,
            width_milli,
        } => {
            let half = 0.5 * f32::from(*width_milli) / 1000.0;
            if (u - 0.5).abs() <= half || (v - 0.5).abs() <= half {
                *cross
            } else {
                *field
            }
        }
        Pattern::Saltire {
            field,
            cross,
            width_milli,
        } => {
            let half = 0.5 * f32::from(*width_milli) / 1000.0;
            let inv_sqrt2 = std::f32::consts::FRAC_1_SQRT_2;
            let d1 = (u - v).abs() * inv_sqrt2;
            let d2 = (u + v - 1.0).abs() * inv_sqrt2;
            if d1 <= half || d2 <= half {
                *cross
            } else {
                *field
            }
        }
        Pattern::Emblem {
            field,
            emblem,
            kind,
        } => sample_emblem(u, v, *field, *emblem, *kind),
    }
}

/// Rasterizes `pattern` into `width * height * 4` RGBA8 sRGB bytes (alpha 255).
///
/// Uses 2×2 supersampling for geometric patterns (`Canton`, `Cross`, `Saltire`, `Emblem`) so
/// diagonal edges, canton borders, and stars anti-alias cleanly.
pub fn rasterize(pattern: &Pattern, width: u32, height: u32) -> Vec<u8> {
    let supersample = !matches!(
        pattern,
        Pattern::Solid(_) | Pattern::HorizontalStripes(_) | Pattern::VerticalStripes(_)
    );
    let mut out = Vec::with_capacity((width * height * 4) as usize);
    let (w, h) = (width.max(1) as f32, height.max(1) as f32);
    for y in 0..height {
        for x in 0..width {
            let rgb = if supersample {
                let mut sum = [0u32; 3];
                for sy in [0.25, 0.75] {
                    for sx in [0.25, 0.75] {
                        let s = sample(pattern, (x as f32 + sx) / w, (y as f32 + sy) / h);
                        for i in 0..3 {
                            sum[i] += u32::from(s[i]);
                        }
                    }
                }
                sum.map(|v| ((v + 2) / 4) as u8)
            } else {
                sample(pattern, (x as f32 + 0.5) / w, (y as f32 + 0.5) / h)
            };
            out.extend([rgb[0], rgb[1], rgb[2], 255]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_mesh::VertexAttributeValues;

    #[test]
    fn mesh_scales_by_lod_and_respects_basis_and_wind() {
        let f = Flag::new(
            Vec3::new(1., 10., 2.),
            6.0,
            4.0,
            0.2,
            Pattern::Solid([200, 0, 0]),
        );
        let wind = Vec2::new(0.8, -0.6);
        let full = mesh(&[&f], Lod::Full, wind);
        let mid = mesh(&[&f], Lod::Mid, wind);
        let far = mesh(&[&f], Lod::Far, wind);
        assert_eq!(full.count_vertices(), 25 * 15);
        assert_eq!(mid.count_vertices(), 11 * 7);
        assert_eq!(far.count_vertices(), 3 * 2);

        let VertexAttributeValues::Float32x3(pos) =
            full.attribute(Mesh::ATTRIBUTE_POSITION).unwrap()
        else {
            panic!("positions");
        };
        let VertexAttributeValues::Float32x3(nrm) = full.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap()
        else {
            panic!("normals");
        };
        let dir = wind.normalize();
        let fly = Vec3::new(dir.x, 0.0, dir.y);
        let expected_hoist = f.hoist + fly * f.staff_radius_m;
        assert!((Vec3::from(pos[0]) - expected_hoist).length() < 1e-5);
        assert!((Vec3::NEG_Y.cross(Vec3::from(nrm[0])) - fly).length() < 1e-5);

        let fixed = f.clone().with_way(Vec2::NEG_Y);
        let m_fixed = mesh(&[&fixed], Lod::Far, wind);
        let VertexAttributeValues::Float32x3(nrm_fixed) =
            m_fixed.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap()
        else {
            panic!("normals");
        };
        assert!((Vec3::NEG_Y.cross(Vec3::from(nrm_fixed[0])) - Vec3::NEG_Z).length() < 1e-5);
    }

    #[test]
    fn pennant_tapers_and_hanging_flags_use_negative_uv1() {
        let p = Flag::new(Vec3::ZERO, 4.0, 2.0, 0.1, Pattern::Solid([10, 20, 30]))
            .with_shape(Shape::Pennant);
        let mp = mesh(&[&p], Lod::Far, Vec2::X);
        let VertexAttributeValues::Float32x3(pos) = mp.attribute(Mesh::ATTRIBUTE_POSITION).unwrap()
        else {
            panic!("positions");
        };
        // Row 0 col 2 and row 1 col 2 both meet at the midline (y = -1.0).
        assert!((pos[2][1] - (-1.0)).abs() < 1e-5);
        assert!((pos[5][1] - (-1.0)).abs() < 1e-5);

        let h = Flag::new(Vec3::ZERO, 1.0, 2.0, 0.0, Pattern::Solid([10, 20, 30]))
            .with_shape(Shape::Hanging);
        let mh = mesh(&[&h], Lod::Far, Vec2::X);
        let VertexAttributeValues::Float32x2(uv1) = mh.attribute(Mesh::ATTRIBUTE_UV_1).unwrap()
        else {
            panic!("uv1");
        };
        assert!(uv1.iter().all(|v| v[0] < 0.0));
    }

    fn px(buf: &[u8], w: u32, x: u32, y: u32) -> [u8; 3] {
        let i = ((y * w + x) * 4) as usize;
        [buf[i], buf[i + 1], buf[i + 2]]
    }

    #[test]
    fn rasterize_paints_canton_stars_and_stripes() {
        let (r, w, b) = ([180, 40, 40], [240, 240, 240], [40, 50, 100]);
        for (stripes, canton_stripes, cols, aspect) in [(15, 8, 3, 141), (13, 7, 6, 148)] {
            let pat = Pattern::us(stripes, canton_stripes, 5, cols, aspect, r, w, b);
            let buf = rasterize(&pat, 128, 128);
            assert_eq!(buf.len(), 128 * 128 * 4);
            // Canton corner is blue.
            assert_eq!(px(&buf, 128, 2, 2), b);
            // Centre of the first star cell is white.
            let cell_w = 0.4 * 128.0 / f32::from(cols);
            let cell_h = (f32::from(canton_stripes) / f32::from(stripes)) * 128.0 / 5.0;
            assert_eq!(
                px(&buf, 128, (0.5 * cell_w) as u32, (0.5 * cell_h) as u32),
                w
            );
            // Top-fly stripe is red, second stripe is white.
            let s0 = (0.5 / f32::from(stripes) * 128.0) as u32;
            let s1 = (1.5 / f32::from(stripes) * 128.0) as u32;
            assert_eq!(px(&buf, 128, 110, s0), r);
            assert_eq!(px(&buf, 128, 110, s1), w);
        }
    }

    #[test]
    fn rasterize_paints_stripes_cross_saltire_and_emblems() {
        let (a, b) = ([200, 30, 30], [30, 60, 180]);
        let hs = rasterize(&Pattern::HorizontalStripes(vec![(a, 2), (b, 1)]), 16, 12);
        assert_eq!(px(&hs, 16, 8, 2), a);
        assert_eq!(px(&hs, 16, 8, 10), b);

        let vs = rasterize(&Pattern::VerticalStripes(vec![a, b]), 16, 16);
        assert_eq!(px(&vs, 16, 2, 8), a);
        assert_eq!(px(&vs, 16, 14, 8), b);

        let cr = rasterize(
            &Pattern::Cross {
                field: b,
                cross: a,
                width_milli: 200,
            },
            32,
            32,
        );
        assert_eq!(px(&cr, 32, 16, 16), a);
        assert_eq!(px(&cr, 32, 2, 2), b);

        let sa = rasterize(
            &Pattern::Saltire {
                field: a,
                cross: b,
                width_milli: 200,
            },
            32,
            32,
        );
        assert_eq!(px(&sa, 32, 16, 16), b);
        assert_eq!(px(&sa, 32, 16, 2), a);

        let sq = rasterize(
            &Pattern::Emblem {
                field: a,
                emblem: b,
                kind: EmblemKind::Square,
            },
            32,
            32,
        );
        assert_eq!(px(&sq, 32, 16, 16), b);
        assert_eq!(px(&sq, 32, 2, 2), a);

        let ck = rasterize(
            &Pattern::Emblem {
                field: a,
                emblem: b,
                kind: EmblemKind::Checkered2x2,
            },
            32,
            32,
        );
        assert_eq!(px(&ck, 32, 4, 4), a);
        assert_eq!(px(&ck, 32, 28, 4), b);

        let crescent = rasterize(
            &Pattern::Emblem {
                field: a,
                emblem: b,
                kind: EmblemKind::Crescent { aspect_centi: 150 },
            },
            64,
            64,
        );
        // Back edge of the crescent is emblem colour; centre bite is field colour.
        assert_eq!(px(&crescent, 64, 19, 32), b);
        assert_eq!(px(&crescent, 64, 30, 32), a);
    }
}
