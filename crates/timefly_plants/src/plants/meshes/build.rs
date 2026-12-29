//! The toolkit every plant builder shares: a two-part mesh builder that routes each part to its
//! material's mesh, and the shapes plants are made of (tubes, leaf cards, ribbons and upright
//! cards), plus a small seeded random source.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use timefly_core::vegetation::buttress::Buttress;
use timefly_core::vegetation::kinds::PlantKind;

use super::PlantVariantMeshes;
use crate::plants::material::{
    LEAF_CANOPY, LEAF_LARCH, PlantPart, pcg, plant_part_of, plant_vertex_colour,
};
use crate::scene::PlantLod;

/// A seeded random source: PCG over a counter, so a kind's variant is the same every run.
pub(super) struct Rng(u32);

impl Rng {
    pub fn new(kind: PlantKind, variant: usize) -> Rng {
        Rng(pcg((kind as u32) << 8 ^ variant as u32 ^ 0x7A11_5EED))
    }

    fn next(&mut self) -> u32 {
        self.0 = pcg(self.0.wrapping_add(0x9E37_79B9));
        self.0
    }

    /// A value in [0, 1).
    pub fn unit(&mut self) -> f32 {
        (self.next() >> 8) as f32 / 16_777_216.0
    }

    /// A value in [a, b).
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }

    /// A value in [−1, 1).
    pub fn signed(&mut self) -> f32 {
        2.0 * self.unit() - 1.0
    }

    /// A unit direction, uniform on the sphere.
    pub fn direction(&mut self) -> Vec3 {
        let y = self.signed();
        let a = std::f32::consts::TAU * self.unit();
        let r = (1.0 - y * y).max(0.0).sqrt();
        Vec3::new(r * a.cos(), y, r * a.sin())
    }
}

/// The horizontal direction at `angle` radians from `+x` toward `+z`.
pub(super) fn heading(angle: f32) -> Vec3 {
    Vec3::new(angle.cos(), 0.0, angle.sin())
}

/// The unit horizontal direction from the plant's axis to `p` (`None` on the axis).
fn out_of_axis(p: Vec3) -> Option<Vec3> {
    let d = Vec3::new(p.x, 0.0, p.z);
    (d.length_squared() > 1e-12).then(|| d.normalize())
}

/// How a builder writes normals.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Normals {
    /// As each shape gives them (the full meshes: soft, painterly normals).
    AsGiven,
    /// Facing out of the plant's axis and up, keeping only the given normal's part across the
    /// direction out (a two-sided card's side): a low LOD's cards shade like the volume they
    /// stand for.
    OutOfAxis,
}

#[derive(Default)]
struct Buffers {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    /// Each vertex's geometric normal hint: triangles face it.
    facing: Vec<Vec3>,
    uvs: Vec<[f32; 2]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Buffers {
    fn mesh(self, scale: f32) -> Option<Mesh> {
        if self.indices.is_empty() {
            return None;
        }
        let positions: Vec<[f32; 3]> = self
            .positions
            .iter()
            .map(|p| (*p * scale).to_array())
            .collect();
        let normals: Vec<[f32; 3]> = self.normals.iter().map(|n| n.to_array()).collect();
        // Bark's lengths (its UV's `v` and its colour's round) scale with the mesh.
        let mut uvs = self.uvs;
        let mut colours = self.colours;
        for (uv, c) in uvs.iter_mut().zip(colours.iter_mut()) {
            if plant_part_of(*c) == Some(PlantPart::Bark) {
                uv[1] *= scale;
                c[3] *= scale;
            }
        }
        // Kept in the main world too (the default usages), so pooled slots get their bounds.
        Some(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
            .with_inserted_indices(Indices::U32(self.indices)),
        )
    }
}

/// A plant's two meshes being built: parts that [`PlantPart::is_foliage`] go to the
/// alpha-masked foliage mesh, the rest to the opaque one.
pub(super) struct PlantBuilder {
    opaque: Buffers,
    foliage: Buffers,
    /// What replaces a part of the opaque mesh close to the eye ([`PlantBuilder::close_up`]).
    close: Buffers,
    normals: Normals,
    /// The middle LOD's thinning ([`PlantBuilder::detailed`]), `None` at full detail.
    thin: Option<Thin>,
    /// Leaf cards offered so far (the middle LOD keeps one in [`Thin::cards`]).
    cards: usize,
    /// The colour (linear) of the [`PlantPart::Painted`] vertices that follow.
    paint: [f32; 3],
    /// Its leaves' colour alpha ([`LEAF_CANOPY`] unless [`PlantBuilder::larch_needles`]).
    leaf_tone: f32,
}

/// How the middle LOD thins the full mesh: it keeps one leaf card in `cards`, each `grow` times
/// as wide so the crown's cover and outline stay; bark tubes round with at most `bark_sides`
/// sides, other tubes (skirts, columns) with about half theirs (at least `min_sides`), and
/// fronds with every other station.
#[derive(Copy, Clone, Debug)]
struct Thin {
    cards: usize,
    grow: f32,
    bark_sides: usize,
    min_sides: usize,
}

/// The middle LOD's thinning: a quarter of the leaf cards, 1.8 times as wide (their area
/// covers a little less than the four they stand for, so the crown stays as open), and
/// three-sided bark.
const MID_THIN: Thin = Thin {
    cards: 4,
    grow: 1.8,
    bark_sides: 3,
    min_sides: 4,
};

/// A bark tube this wide somewhere (its radius, in tree heights) is a trunk that carries the
/// silhouette, such as a baobab's barrel: thinned, it keeps [`THICK_TRUNK_SIDES`] sides.
const THICK_TRUNK: f32 = 0.08;
const THICK_TRUNK_SIDES: usize = 5;

/// Half a buttress root's thickness at the trunk and at its toe, as shares of the tree's height.
const BUTTRESS_HALF_THICK: [f32; 2] = [0.0045, 0.002];

/// A vertex in a builder: which mesh it is in, and its index there.
#[derive(Copy, Clone, Debug)]
pub(super) struct Vx {
    foliage: bool,
    i: u32,
}

impl PlantBuilder {
    pub fn new(normals: Normals) -> PlantBuilder {
        PlantBuilder {
            opaque: Buffers::default(),
            foliage: Buffers::default(),
            close: Buffers::default(),
            normals,
            thin: None,
            cards: 0,
            paint: [1.0; 3],
            leaf_tone: LEAF_CANOPY,
        }
    }

    /// The builder with its leaves coloured as a larch's soft needles ([`LEAF_LARCH`]) rather
    /// than the biome's canopy.
    pub fn larch_needles(self) -> PlantBuilder {
        PlantBuilder {
            leaf_tone: LEAF_LARCH,
            ..self
        }
    }

    /// The colour alpha of the leaves that follow ([`LEAF_CANOPY`] or `LEAF_BRACT`).
    pub fn leaf_tone(&mut self, tone: f32) {
        self.leaf_tone = tone;
    }

    /// A builder for a tree's full or middle mesh: the full shapes with their own normals, the
    /// middle one thinned ([`Thin`]) so the same calls give the same tree, lighter.
    pub fn detailed(lod: PlantLod) -> PlantBuilder {
        PlantBuilder {
            thin: (lod == PlantLod::Mid).then_some(MID_THIN),
            ..PlantBuilder::new(Normals::AsGiven)
        }
    }

    fn buffers(&mut self, foliage: bool) -> &mut Buffers {
        if foliage {
            &mut self.foliage
        } else {
            &mut self.opaque
        }
    }

    /// One vertex: `p` (set on the ground if below it), normal `n` (also the facing its
    /// triangles take), `uv` (clamped to the card), sway weight `sway` (none on the ground:
    /// what touches it is anchored), leaf card or not; a leaf's colour alpha is the builder's
    /// leaf tone.
    pub fn vertex(
        &mut self,
        part: PlantPart,
        card: bool,
        p: Vec3,
        n: Vec3,
        uv: Vec2,
        sway: f32,
    ) -> Vx {
        if part == PlantPart::Painted {
            // Its own colour, in the UV and the alpha.
            let [r, g, blue] = self.paint;
            return self.vertex_with(part, card, p, n, Vec2::new(r, g), sway, blue);
        }
        let tone = if part == PlantPart::Leaf {
            self.leaf_tone
        } else {
            1.0
        };
        self.vertex_with(
            part,
            card,
            p,
            n,
            uv.clamp(Vec2::ZERO, Vec2::ONE),
            sway,
            tone,
        )
    }

    /// `vertex` with its triangles facing `facing` instead of its normal.
    fn face(&mut self, vertex: Vx, facing: Vec3) -> Vx {
        self.buffers(vertex.foliage).facing[vertex.i as usize] = facing;
        vertex
    }

    /// A bark vertex of a [`PlantBuilder::tube`]: `uv` its share of the way round (0 to 1) and
    /// its length up the tube's spine (mesh units, unclamped), and `round` the tube's
    /// circumference (mesh units, in its colour's alpha). Both scale with the mesh
    /// ([`PlantBuilder::finish`]), so `plants.wesl` wraps the bark round each stem and up it
    /// at its own size, whichever way the stem runs.
    fn bark_vertex(&mut self, p: Vec3, n: Vec3, uv: Vec2, sway: f32, round: f32) -> Vx {
        self.vertex_with(PlantPart::Bark, false, p, n, uv, sway, round)
    }

    #[allow(clippy::too_many_arguments)]
    fn vertex_with(
        &mut self,
        part: PlantPart,
        card: bool,
        p: Vec3,
        n: Vec3,
        uv: Vec2,
        sway: f32,
        round: f32,
    ) -> Vx {
        let p = Vec3::new(p.x, p.y.max(0.0), p.z);
        let sway = if p.y <= 0.0 { 0.0 } else { sway };
        let facing = n.normalize_or(Vec3::Y);
        let n = match self.normals {
            Normals::AsGiven => facing,
            Normals::OutOfAxis => match out_of_axis(p) {
                Some(d) => {
                    let across = facing - facing.dot(d) * d - facing.y * Vec3::Y;
                    (d * 0.8 + Vec3::Y * 0.45 + across * 0.6).normalize()
                }
                None => Vec3::Y,
            },
        };
        let foliage = part.is_foliage();
        let b = self.buffers(foliage);
        b.positions.push(p);
        b.normals.push(n);
        b.facing.push(facing);
        b.uvs.push(uv.to_array());
        let mut colour = plant_vertex_colour(part, sway.clamp(0.0, 1.0), card);
        colour[3] = round;
        b.colours.push(colour);
        Vx {
            foliage,
            i: b.positions.len() as u32 - 1,
        }
    }

    /// A triangle of three vertices of one mesh, wound to face its vertices' facing (so the
    /// front of an opaque face is the outside, and a foliage face's front its lit side).
    /// Degenerate triangles are dropped.
    pub fn triangle(&mut self, a: Vx, b: Vx, c: Vx) {
        assert!(
            a.foliage == b.foliage && b.foliage == c.foliage,
            "a triangle across meshes"
        );
        let buf = self.buffers(a.foliage);
        let [pa, pb, pc] = [a, b, c].map(|v| buf.positions[v.i as usize]);
        let g = (pb - pa).cross(pc - pa);
        if g.length_squared() < 1e-14 {
            return;
        }
        let want: Vec3 = [a, b, c].iter().map(|v| buf.facing[v.i as usize]).sum();
        if g.dot(want) >= 0.0 {
            buf.indices.extend([a.i, b.i, c.i]);
        } else {
            buf.indices.extend([a.i, c.i, b.i]);
        }
    }

    pub fn quad(&mut self, a: Vx, b: Vx, c: Vx, d: Vx) {
        self.triangle(a, b, c);
        self.triangle(a, c, d);
    }

    /// The finished meshes, scaled about the base so the top is at `y = 1` (the base is on the
    /// ground, `y = 0`: every shape starts there).
    pub fn finish(self) -> PlantVariantMeshes {
        let top = self.top();
        assert!(top > 0.0, "a plant with no height");
        let scale = 1.0 / top;
        PlantVariantMeshes {
            opaque: self.opaque.mesh(scale),
            foliage: self.foliage.mesh(scale),
            close: self.close.mesh(scale),
        }
    }

    /// Builds what `draw` does into the close-up mesh, which is drawn over the full one near
    /// the eye and has the same scale.
    pub fn close_up(&mut self, draw: impl FnOnce(&mut PlantBuilder)) {
        std::mem::swap(&mut self.opaque, &mut self.close);
        draw(self);
        std::mem::swap(&mut self.opaque, &mut self.close);
    }

    /// A generalised cylinder along `t.spine`: a ring of `t.sides` vertices at each spine
    /// point, `t.radius` across (a radius of 0 at either end closes it to a point), its sway
    /// `t.sway`, each ring vertex's radius times `shape(ring, side)` (ribs, teeth, lumps).
    /// Normals are radial, tilted by the radius's slope along the spine (soft, as a lathe's);
    /// `top` closes the last ring with a fan to a point `top` radii further along.
    ///
    /// Bark takes the tube's own coordinates ([`PlantBuilder::bark_vertex`]): its rings close
    /// with a seam vertex (the first again, a whole turn round), so the way round runs 0 to 1
    /// without wrapping back inside a face; other parts' UVs are shares of the way round and
    /// along.
    pub fn tube(&mut self, part: PlantPart, t: &Tube, shape: impl Fn(usize, usize) -> f32) {
        if let Some(thin) = self.thin {
            let thick = t.radius.iter().copied().fold(0.0f32, f32::max) >= THICK_TRUNK;
            let sides = if part == PlantPart::Bark {
                t.sides.min(if thick {
                    THICK_TRUNK_SIDES
                } else {
                    thin.bark_sides
                })
            } else {
                t.sides.div_ceil(2).max(thin.min_sides).min(t.sides)
            };
            if sides < t.sides {
                // The rings' sides spread over the whole turn, each taking the shape of the
                // full tube's side at its angle, and grow so the tube looks as wide on
                // average: a regular polygon's mean width is its perimeter over π.
                let full = t.sides;
                let width = |n: usize| n as f32 * (std::f32::consts::PI / n as f32).sin();
                let grow = width(full) / width(sides);
                let thinned = Tube {
                    sides,
                    radius: t.radius.iter().map(|r| r * grow).collect(),
                    ..t.clone()
                };
                self.tube_rings(part, &thinned, &|ring, side| {
                    shape(ring, side * full / sides)
                });
                return;
            }
        }
        self.tube_rings(part, t, &shape);
    }

    /// [`PlantBuilder::tube`] as given, whatever the thinning.
    fn tube_rings(&mut self, part: PlantPart, t: &Tube, shape: &dyn Fn(usize, usize) -> f32) {
        let n = t.spine.len();
        assert!(n >= 2 && t.radius.len() == n && t.sway.len() == n && t.sides >= 3);
        let bark = part == PlantPart::Bark;
        // The bark's length up the spine at each point, and the tube's mean circumference.
        let mut along = Vec::with_capacity(n);
        let mut run = 0.0f32;
        for i in 0..n {
            if i > 0 {
                run += (t.spine[i] - t.spine[i - 1]).length();
            }
            along.push(run);
        }
        let rings_r: Vec<f32> = t.radius.iter().copied().filter(|r| *r > 1e-6).collect();
        let round =
            std::f32::consts::TAU * rings_r.iter().sum::<f32>() / rings_r.len().max(1) as f32;
        // A bark ring's last vertex repeats its first, a whole turn on.
        let ring_len = if bark { t.sides + 1 } else { t.sides };
        let mut rings: Vec<Vec<Vx>> = Vec::with_capacity(n);
        for i in 0..n {
            let (prev, next) = (t.spine[i.saturating_sub(1)], t.spine[(i + 1).min(n - 1)]);
            let tangent = (next - prev).normalize_or(Vec3::Y);
            let length = (next - prev).length().max(1e-6);
            let slope = (t.radius[(i + 1).min(n - 1)] - t.radius[i.saturating_sub(1)]) / length;
            let turn = Quat::from_rotation_arc(Vec3::Y, tangent);
            let (x, z) = (turn * Vec3::X, turn * Vec3::Z);
            let v = i as f32 / (n - 1) as f32;
            if t.radius[i] <= 1e-6 {
                let normal = tangent * if i == 0 { -1.0 } else { 1.0 };
                let vx = if bark {
                    let uv = Vec2::new(0.5, along[i]);
                    self.bark_vertex(t.spine[i], normal, uv, t.sway[i], round)
                } else {
                    self.vertex(
                        part,
                        false,
                        t.spine[i],
                        normal,
                        Vec2::new(0.5, v),
                        t.sway[i],
                    )
                };
                rings.push(vec![vx]);
                continue;
            }
            let ring = (0..ring_len)
                .map(|j| {
                    let a = t.phase + std::f32::consts::TAU * j as f32 / t.sides as f32;
                    let radial = x * a.cos() + z * a.sin();
                    let r = t.radius[i] * shape(i, j % t.sides);
                    let normal = radial - tangent * slope;
                    let p = t.spine[i] + radial * r;
                    let u = j as f32 / t.sides as f32;
                    if bark {
                        let uv = Vec2::new(u, along[i]);
                        self.bark_vertex(p, normal, uv, t.sway[i], round)
                    } else {
                        self.vertex(part, false, p, normal, Vec2::new(u, v), t.sway[i])
                    }
                })
                .collect();
            rings.push(ring);
        }
        // The faces round a ring: to the next vertex, past the last back to the first unless
        // the ring closes with a seam vertex.
        let faces = |len: usize| if bark { len - 1 } else { len };
        let after = |j: usize, len: usize| if bark { j + 1 } else { (j + 1) % len };
        for i in 0..n - 1 {
            let (a, b) = (rings[i].clone(), rings[i + 1].clone());
            match (a.len(), b.len()) {
                (1, 1) => {}
                (1, _) => {
                    for j in 0..faces(b.len()) {
                        self.triangle(a[0], b[j], b[after(j, b.len())]);
                    }
                }
                (_, 1) => {
                    for j in 0..faces(a.len()) {
                        self.triangle(a[j], a[after(j, a.len())], b[0]);
                    }
                }
                _ => {
                    for j in 0..faces(a.len()) {
                        let k = after(j, a.len());
                        self.quad(a[j], a[k], b[k], b[j]);
                    }
                }
            }
        }
        if let Some(bulge) = t.top {
            let last = rings[n - 1].clone();
            if last.len() > 1 {
                let tangent = (t.spine[n - 1] - t.spine[n - 2]).normalize_or(Vec3::Y);
                let tip = t.spine[n - 1] + tangent * t.radius[n - 1] * bulge;
                let apex = if bark {
                    let uv = Vec2::new(0.5, along[n - 1] + t.radius[n - 1] * bulge);
                    self.bark_vertex(tip, tangent, uv, t.sway[n - 1], round)
                } else {
                    self.vertex(
                        part,
                        false,
                        tip,
                        tangent,
                        Vec2::new(0.5, 1.0),
                        t.sway[n - 1],
                    )
                };
                for j in 0..faces(last.len()) {
                    self.triangle(last[j], last[after(j, last.len())], apex);
                }
            }
        }
    }

    /// Paints the [`PlantPart::Painted`] shapes that follow in `colour` (linear, each 0 to 1).
    pub fn paint(&mut self, colour: [f32; 3]) {
        self.paint = colour;
    }

    /// The inside of a cup or funnel over `at`, seen from above: from its bottom to its rim, each
    /// `(radius, height)`, `sides` round, the rim's radius times `shape(side)`.
    pub fn hollow(
        &mut self,
        at: Vec3,
        [bottom, rim]: [(f32, f32); 2],
        sides: usize,
        sway: impl Fn(Vec3) -> f32,
        shape: impl Fn(usize) -> f32,
    ) {
        let steep = (rim.1 - bottom.1) / (rim.0 - bottom.0).max(1e-3);
        let foot = at + Vec3::Y * bottom.1;
        let middle = self.vertex(
            PlantPart::Painted,
            false,
            foot,
            Vec3::Y,
            Vec2::ZERO,
            sway(foot),
        );
        let ring: Vec<Vx> = (0..sides)
            .map(|k| {
                let out = heading(std::f32::consts::TAU * k as f32 / sides as f32);
                let p = at + out * (rim.0 * shape(k)) + Vec3::Y * rim.1;
                let n = Vec3::Y - out * steep;
                self.vertex(PlantPart::Painted, false, p, n, Vec2::ZERO, sway(p))
            })
            .collect();
        for k in 0..sides {
            self.triangle(middle, ring[k], ring[(k + 1) % sides]);
        }
    }

    /// An open flower at `at` that faces `up`: a star of `petals` petals `reach` long, lifted
    /// toward their tips by `cup`, a dome over its middle and a plain back, each in its colour.
    pub fn bloom(
        &mut self,
        (at, up): (Vec3, Vec3),
        (petals, reach, cup): (usize, f32, f32),
        [colour, heart, back]: [[f32; 3]; 3],
        sway: f32,
    ) {
        let up = up.normalize_or(Vec3::Y);
        let side = up.any_orthonormal_vector();
        let across = up.cross(side);
        let star = |k: usize| {
            let turn = std::f32::consts::PI * k as f32 / petals as f32;
            let (sin, cos) = turn.sin_cos();
            // Every other point lies in the notch between two petals.
            let (r, lift) = [(reach, cup), (0.62 * reach, 0.6 * cup)][k % 2];
            at + (side * cos + across * sin) * r + up * lift
        };
        let edge: Vec<Vec3> = (0..2 * petals).map(star).collect();
        self.paint(colour);
        self.fan(at, &edge, up, sway);
        self.paint(back);
        let tips: Vec<Vec3> = edge.iter().copied().step_by(2).collect();
        self.fan(at - up * (0.08 * reach), &tips, -up, sway);
        self.paint(heart);
        let ring: Vec<Vec3> = (0..5)
            .map(|k| {
                let (sin, cos) = (std::f32::consts::TAU * k as f32 / 5.0).sin_cos();
                at + (side * cos + across * sin) * (0.3 * reach) + up * (0.32 * cup + 0.03 * reach)
            })
            .collect();
        self.fan(at + up * (0.32 * cup + 0.2 * reach), &ring, up, sway);
    }

    /// A fan of [`PlantPart::Painted`] triangles from `middle` out to `ring`, facing `n`.
    fn fan(&mut self, middle: Vec3, ring: &[Vec3], n: Vec3, sway: f32) {
        let mut at = |p| self.vertex(PlantPart::Painted, false, p, n, Vec2::ZERO, sway);
        let m = at(middle);
        let ring: Vec<Vx> = ring.iter().map(|&p| at(p)).collect();
        for k in 0..ring.len() {
            self.triangle(m, ring[k], ring[(k + 1) % ring.len()]);
        }
    }

    /// A flat cord of [`PlantPart::Painted`] from `a` to `b`, `half` to either side, lying against
    /// the plant's sides and seen from inside and out.
    pub fn strap(&mut self, a: Vec3, b: Vec3, half: f32, sway: impl Fn(Vec3) -> f32) {
        let along = (b - a).normalize_or(Vec3::Y);
        let mid = (a + b) / 2.0;
        let out = out_of_axis(mid).unwrap_or(Vec3::X);
        let across = along.cross(out).normalize_or(Vec3::X) * half;
        for n in [out, -out] {
            let [p, q, r, s] = [a - across, a + across, b + across, b - across]
                .map(|p| self.vertex(PlantPart::Painted, false, p, n, Vec2::ZERO, sway(p)));
            self.quad(p, q, r, s);
        }
    }

    /// The height the shapes so far reach: what [`PlantBuilder::finish`] scales to 1.
    pub fn top(&self) -> f32 {
        let positions = self.opaque.positions.iter().chain(&self.foliage.positions);
        positions.map(|p| p.y).fold(0.0, f32::max)
    }

    /// A buttress root, its lengths times `scale`: a plank of bark from the trunk's axis out to
    /// its toe under [`Buttress::edge`], thinning outward, in `steps` lengths (half as many in
    /// the middle LOD), swaying with the trunk it braces.
    pub fn buttress(&mut self, b: &Buttress, scale: f32, steps: usize, sway: impl Fn(Vec3) -> f32) {
        let steps = if self.thin.is_some() {
            steps.div_ceil(2)
        } else {
            steps
        };
        let edge = |i: usize| Vec3::from(b.edge(i as f32 / steps as f32)) * scale;
        // The bark runs along the plank as it runs round a stem this far about.
        let round = 2.0 * b.reach * scale;
        let mut last: Option<[[Vx; 2]; 3]> = None;
        // How far down the top edge the bark has run.
        let mut run_down = 0.0;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let top = edge(i);
            let along = edge((i + 1).min(steps)) - edge(i.min(steps - 1));
            let run = Vec3::new(along.x, 0.0, along.z).normalize();
            let side = Vec3::new(-run.z, 0.0, run.x);
            let half = side * (BUTTRESS_HALF_THICK[0].lerp(BUTTRESS_HALF_THICK[1], t) * scale);
            // Across the plank's top edge, square to its fall.
            let up = (Vec3::Y * run.dot(along) - run * along.y).normalize();
            if i > 0 {
                run_down += top.distance(edge(i - 1));
            }
            let across = half.length() / round;
            let mut at = |p: Vec3, n: Vec3, uv: [f32; 2]| {
                self.bark_vertex(p, n, Vec2::from(uv), sway(p), round)
            };
            let foot = Vec3::new(top.x, 0.0, top.z);
            let mut side_at = |p: Vec3, n: Vec3| at(p, n, [0.5 * t, p.y]);
            let [left, right] = [
                [side_at(foot + half, side), side_at(top + half, side)],
                [side_at(foot - half, -side), side_at(top - half, -side)],
            ];
            let ridge = [
                at(top + half, up, [2.0 * across, run_down]),
                at(top - half, up, [0.0, run_down]),
            ];
            let faces = [left, right, ridge];
            if let Some(before) = last {
                for (a, b) in before.into_iter().zip(faces) {
                    self.quad(a[0], b[0], b[1], a[1]);
                }
            }
            last = Some(faces);
        }
    }

    /// A leaf card: a square of half-size `half` at `centre`, its plane facing `facing`
    /// (turned by `spin` radians about it), its UVs spanning the card (the shader paints the
    /// clump's silhouette from them), shaded with `normal`, swaying by `sway`.
    pub fn leaf_card(
        &mut self,
        centre: Vec3,
        facing: Vec3,
        spin: f32,
        half: Vec2,
        normal: Vec3,
        sway: f32,
    ) {
        let half = match self.thin {
            Some(thin) => {
                self.cards += 1;
                if !(self.cards - 1).is_multiple_of(thin.cards) {
                    return;
                }
                half * thin.grow
            }
            None => half,
        };
        let f = facing.normalize_or(Vec3::Z);
        let helper = if f.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
        let right = Quat::from_axis_angle(f, spin) * helper.cross(f).normalize();
        let up = f.cross(right);
        // Wind the card toward its shading normal's side.
        let n = if normal.dot(f) >= 0.0 {
            normal
        } else {
            normal - 2.0 * normal.dot(f) * f
        };
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let v: Vec<Vx> = corners
            .iter()
            .map(|&(s, t)| {
                let p = centre + right * (s * half.x) + up * (t * half.y);
                let uv = Vec2::new((s + 1.0) / 2.0, (1.0 - t) / 2.0);
                self.vertex(PlantPart::Leaf, true, p, n, uv, sway)
            })
            .collect();
        self.quad(v[0], v[1], v[2], v[3]);
    }

    /// A strip along `r.spine`: `r.half_width` either side of it along `r.side`, each edge
    /// dropped `r.fold × half-width` along `−r.normal` (a V-folded frond; 0 folds nothing and
    /// skips the midrib's vertices). Normals are `r.normal`'s, tilted out across the strip.
    pub fn ribbon(&mut self, part: PlantPart, r: &Ribbon) {
        if self.thin.is_some() && r.spine.len() > 3 {
            // Every other station, and always the last (the frond's tip).
            let last = r.spine.len() - 1;
            let keep: Vec<usize> = (0..=last).filter(|i| i % 2 == 0 || *i == last).collect();
            let pick = |v: &Vec<Vec3>| keep.iter().map(|&i| v[i]).collect::<Vec<_>>();
            let thinned = Ribbon {
                spine: pick(&r.spine),
                half_width: keep.iter().map(|&i| r.half_width[i]).collect(),
                side: pick(&r.side),
                normal: pick(&r.normal),
                sway: keep.iter().map(|&i| r.sway[i]).collect(),
                fold: r.fold,
            };
            let saved = self.thin.take();
            self.ribbon(part, &thinned);
            self.thin = saved;
            return;
        }
        let n = r.spine.len();
        assert!(n >= 2 && r.half_width.len() == n && r.side.len() == n);
        assert!(r.normal.len() == n && r.sway.len() == n);
        let folded = r.fold != 0.0;
        let mut stations: Vec<Vec<Vx>> = Vec::with_capacity(n);
        for i in 0..n {
            let (c, s, nn, w) = (r.spine[i], r.side[i], r.normal[i], r.half_width[i]);
            let v = i as f32 / (n - 1) as f32;
            let drop = nn * (r.fold * w);
            let mut station = Vec::with_capacity(3);
            station.push(self.vertex(
                part,
                false,
                c - s * w - drop,
                nn - s * 0.35,
                Vec2::new(0.0, v),
                r.sway[i],
            ));
            if folded {
                station.push(self.vertex(part, false, c, nn, Vec2::new(0.5, v), r.sway[i]));
            }
            station.push(self.vertex(
                part,
                false,
                c + s * w - drop,
                nn + s * 0.35,
                Vec2::new(1.0, v),
                r.sway[i],
            ));
            stations.push(station);
        }
        for i in 0..n - 1 {
            let (a, b) = (stations[i].clone(), stations[i + 1].clone());
            for k in 0..a.len() - 1 {
                self.quad(a[k], a[k + 1], b[k + 1], b[k]);
            }
        }
    }

    /// An upright card standing on the plant's axis line through `base` along `right`
    /// (horizontal): its outline `levels` of `(height above base, half-width)`, a level of
    /// width 0 a point. `card` maps its UVs over the whole card as a leaf card's (the shader
    /// paints a clump in it); otherwise the outline is the silhouette. Two-sided: built twice,
    /// a hair apart, each side facing out, so both sides shade as lit (the foliage material
    /// draws both faces, and flips a back face's normal). Sway follows `sway(height)`.
    pub fn upright_card(
        &mut self,
        part: PlantPart,
        card: bool,
        base: Vec3,
        right: Vec3,
        levels: &[(f32, f32)],
        sway: impl Fn(f32) -> f32,
    ) {
        let right = right.normalize();
        let forward = right.cross(Vec3::Y);
        let (y0, y1) = (levels[0].0, levels[levels.len() - 1].0);
        let wide = levels.iter().map(|l| l.1).fold(1e-6f32, f32::max);
        for side in [1.0f32, -1.0] {
            let f = forward * side;
            let shift = f * (CARD_SIDE_GAP * wide);
            let mut rows: Vec<Vec<Vx>> = Vec::with_capacity(levels.len());
            for &(y, w) in levels {
                let v = 1.0 - (y - y0) / (y1 - y0);
                let mut row = Vec::with_capacity(2);
                for s in if w > 1e-6 {
                    &[-1.0f32, 1.0][..]
                } else {
                    &[0.0f32][..]
                } {
                    let p = base + shift + right * (s * w) + Vec3::Y * y;
                    let u = 0.5 + s * w / (2.0 * wide);
                    let normal = f + right * (s * 0.8) + Vec3::Y * 0.5;
                    row.push(self.vertex(part, card, p, normal, Vec2::new(u, v), sway(y)));
                }
                rows.push(row);
            }
            for i in 0..rows.len() - 1 {
                let (a, b) = (rows[i].clone(), rows[i + 1].clone());
                match (a.len(), b.len()) {
                    (2, 2) => self.quad(a[0], a[1], b[1], b[0]),
                    (2, 1) => self.triangle(a[0], a[1], b[0]),
                    (1, 2) => self.triangle(a[0], b[1], b[0]),
                    _ => {}
                }
            }
        }
    }

    /// A grass blade through `spine` (base, bend, tip), `width` across at the base, leaning
    /// toward `lean` (horizontal), swaying `sway` at each point: two-sided (3 triangles a
    /// side), each side lit as if facing up, so no blade turns dark from behind. A side is wound
    /// by the way it faces, not by that normal: the underside of a blade leaning far over would
    /// otherwise be wound face up like its top, and be lit from below.
    pub fn blade(
        &mut self,
        part: PlantPart,
        spine: [Vec3; 3],
        lean: Vec3,
        width: f32,
        sway: [f32; 3],
    ) {
        let side = Vec3::new(-lean.z, 0.0, lean.x).normalize_or(Vec3::X);
        let face = (spine[2] - spine[0]).cross(side).normalize_or(lean);
        for s in [1.0f32, -1.0] {
            let f = face * s;
            let shift = f * (CARD_SIDE_GAP * width);
            let n = Vec3::Y * 0.8 + f * 0.5;
            let mut row = |c: Vec3, w: f32, v: f32, sway: f32| -> [Vx; 2] {
                [-1.0f32, 1.0].map(|k| {
                    let uv = Vec2::new((k + 1.0) / 2.0, v);
                    let p = c + shift + side * (k * w);
                    let vertex = self.vertex(part, false, p, n, uv, sway);
                    self.face(vertex, f)
                })
            };
            let a = row(spine[0], width, 1.0, sway[0]);
            let b = row(spine[1], width * 0.7, 0.45, sway[1]);
            let tip = self.vertex(
                part,
                false,
                spine[2] + shift,
                n,
                Vec2::new(0.5, 0.0),
                sway[2],
            );
            let tip = self.face(tip, f);
            self.quad(a[0], a[1], b[1], b[0]);
            self.triangle(b[0], b[1], tip);
        }
    }

    /// A horizontal leaf card (a crown seen from above) at height `y`, half-size `half`,
    /// facing up.
    pub fn flat_card(&mut self, centre: Vec3, half: f32, spin: f32, sway: f32) {
        let (r, f) = (heading(spin), heading(spin + std::f32::consts::FRAC_PI_2));
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let v: Vec<Vx> = corners
            .iter()
            .map(|&(s, t)| {
                let p = centre + r * (s * half) + f * (t * half);
                let uv = Vec2::new((s + 1.0) / 2.0, (1.0 - t) / 2.0);
                self.vertex(PlantPart::Leaf, true, p, Vec3::Y, uv, sway)
            })
            .collect();
        self.quad(v[0], v[1], v[2], v[3]);
    }
}

/// A two-sided card's sides stand this share of its width apart, so the side facing the
/// camera is always the nearer and wins the depth test.
pub(super) const CARD_SIDE_GAP: f32 = 0.01;

/// A [`PlantBuilder::tube`]'s path and profile.
#[derive(Clone)]
pub(super) struct Tube {
    pub spine: Vec<Vec3>,
    pub radius: Vec<f32>,
    pub sway: Vec<f32>,
    pub sides: usize,
    /// The first side's angle (radians).
    pub phase: f32,
    /// Closes the last ring with a fan to a point this many radii further on.
    pub top: Option<f32>,
}

impl Tube {
    /// A tube along `spine` with radii `radius`, sway weights from `sway(point)`.
    pub fn along(
        spine: Vec<Vec3>,
        radius: Vec<f32>,
        sides: usize,
        sway: impl Fn(Vec3) -> f32,
    ) -> Tube {
        let sway = spine.iter().map(|p| sway(*p)).collect();
        Tube {
            spine,
            radius,
            sway,
            sides,
            phase: 0.0,
            top: None,
        }
    }

    pub fn phase(mut self, phase: f32) -> Tube {
        self.phase = phase;
        self
    }

    pub fn top(mut self, bulge: f32) -> Tube {
        self.top = Some(bulge);
        self
    }
}

/// A [`PlantBuilder::ribbon`]'s path and profile.
pub(super) struct Ribbon {
    pub spine: Vec<Vec3>,
    pub half_width: Vec<f32>,
    pub side: Vec<Vec3>,
    pub normal: Vec<Vec3>,
    pub sway: Vec<f32>,
    pub fold: f32,
}

/// `n + 1` points along a frond, a blade or a branch from `base`: leaving along horizontal
/// `dir` at `rise` radians above the horizontal, `length` long, bending down by `droop`
/// (radians over its length, so 0 is straight).
pub(super) fn arc(
    base: Vec3,
    dir: Vec3,
    length: f32,
    rise: f32,
    droop: f32,
    n: usize,
) -> Vec<Vec3> {
    let dir = Vec3::new(dir.x, 0.0, dir.z).normalize_or(Vec3::X);
    let step = length / n as f32;
    let mut p = base;
    let mut out = vec![p];
    for i in 0..n {
        let a = rise - droop * (i as f32 + 0.5) / n as f32;
        p += (dir * a.cos() + Vec3::Y * a.sin()) * step;
        out.push(p);
    }
    out
}

/// A frond (or blade) along `spine`: the strip's side is across the spine and level, its
/// normal the side × the spine's tangent turned up, its half-width `width(i, t)` at station
/// `i`, the share `t` of its length, and its sway rising from `sway.0` at the base to `sway.1` at the tip.
pub(super) fn frond(
    spine: Vec<Vec3>,
    width: impl Fn(usize, f32) -> f32,
    sway: (f32, f32),
    fold: f32,
) -> Ribbon {
    let n = spine.len();
    let mut side = Vec::with_capacity(n);
    let mut normal = Vec::with_capacity(n);
    for i in 0..n {
        let tangent =
            (spine[(i + 1).min(n - 1)] - spine[i.saturating_sub(1)]).normalize_or(Vec3::X);
        let flat = Vec3::new(tangent.x, 0.0, tangent.z).normalize_or(Vec3::X);
        let s = Vec3::new(-flat.z, 0.0, flat.x);
        let mut up = tangent.cross(s);
        if up.y < 0.0 {
            up = -up;
        }
        side.push(s);
        normal.push(up.normalize_or(Vec3::Y));
    }
    let t = |i: usize| i as f32 / (n - 1) as f32;
    Ribbon {
        half_width: (0..n).map(|i| width(i, t(i))).collect(),
        sway: (0..n).map(|i| sway.0 + (sway.1 - sway.0) * t(i)).collect(),
        spine,
        side,
        normal,
        fold,
    }
}

/// A leaflet edge: the half-width of a pinnate frond at share `t` of its length, `w` at its
/// widest, alternating between leaflet tips and the gaps between them at every other station
/// (`i` the station), so a strip's outline reads as a comb of leaflets.
pub(super) fn pinnate(t: f32, i: usize, w: f32, gap: f32) -> f32 {
    let body = (std::f32::consts::PI * t.clamp(0.0, 1.0).powf(0.8))
        .sin()
        .max(0.0)
        .powf(0.7);
    let comb = if i % 2 == 1 { 1.0 } else { gap };
    w * body * comb
}
