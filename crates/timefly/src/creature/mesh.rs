//! The dragonfly's mesh, generated in code (M3 design §5.1, M4 Task 12). Since M4 it is also
//! seen at its true size close behind (`fly_camera`'s `region_fly_scale`, 8 cm a metre or two
//! from the eye), so the silhouette must read at a few dozen pixels and the detail in a close-up:
//! a trunk (head, thorax and a 10-segment abdomen), two large compound eyes, six legs folded
//! under the thorax, and four veined wings, the hind pair broader at the root.
//!
//! Model axes: the body runs along `z` (the head toward `−z`, Bevy's forward), the wings spread
//! along `±x` and `+y` is up. The body is 1 unit long, so the drawn scale is the body length
//! (`timefly_core::flight::chase::fly_scale`). Every vertex carries [`ATTRIBUTE_WING`] (`0` on
//! the body, `1` on a fore wing, `2` on a hind wing) for the shader's flap, a vertex colour
//! (iridescent green to blue, dark joints and legs) and `UV_0`: on a wing, `u` from the root to
//! the tip and `v` from the leading edge to the trailing one, which the shader draws the veins
//! from; on the body [`BODY_UV`], outside the wings' square, so it draws none.
//!
//! Each wing is flat, pitched leading edge up by [`WING_INCIDENCE_DEG`], so its plane never
//! holds the body axis. The flap turns the wings about a line parallel to that axis, so a wing
//! plane that held it would stay edge-on to a view along it, whatever the flap.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, MeshVertexAttribute, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::VertexFormat;

/// Per-vertex part: `0` on the body, `1` on a fore wing, `2` on a hind wing (the shader flaps
/// only the wings, and lags the hind pair behind the fore pair); on the nymph `3`, `4` and `5` on
/// its fore, middle and hind legs and `6` on its abdomen (`super::nymph`).
pub const ATTRIBUTE_WING: MeshVertexAttribute =
    MeshVertexAttribute::new("TimeflyWing", 0x7f1e_0a01, VertexFormat::Float32);

/// The body's `UV_0`: outside the wings' `[0, 1]²`, so the shader draws no veins on it.
pub const BODY_UV: [f32; 2] = [-1.0, -1.0];

/// The abdomen's segments, each a swelling between two joints.
pub const ABDOMEN_SEGMENTS: usize = 10;
/// Where the abdomen meets the thorax (model `z`); it runs back from here to the tail's tip at
/// `0.5`.
pub(crate) const ABDOMEN_START_Z: f32 = -0.25;
/// The tail's tip (model `z`).
const TAIL_Z: f32 = 0.5;
/// Each abdomen segment's share of the abdomen's length and its greatest radius, front to back:
/// two short swollen segments, a narrow waist, four long slim ones, then shorter ones to the tail.
const ABDOMEN: [(f32, f32); ABDOMEN_SEGMENTS] = [
    (0.55, 0.036),
    (0.75, 0.033),
    (1.05, 0.021),
    (1.20, 0.019),
    (1.20, 0.019),
    (1.20, 0.018),
    (1.10, 0.018),
    (0.90, 0.019),
    (0.70, 0.018),
    (0.55, 0.015),
];
/// The head and thorax's rings, front to back: `(z, radius)`. The head's small front between
/// the eyes, a neck, then the thick thorax the wings and legs hang from.
const HEAD_AND_THORAX: [(f32, f32); 8] = [
    (-0.500, 0.008),
    (-0.485, 0.026),
    (-0.455, 0.034),
    (-0.425, 0.022),
    (-0.400, 0.050),
    (-0.350, 0.064),
    (-0.295, 0.060),
    (-0.265, 0.042),
];
/// The thorax's rings are this much taller than wide.
const THORAX_TALL: f32 = 1.15;
/// Sides of each trunk ring.
const BODY_SIDES: u32 = 8;
/// The compound eyes: their centre (the right one; the left mirrors it) and radius. Large, as a
/// hawker's are: they nearly meet on top of the head.
const EYE_CENTRE: Vec3 = Vec3::new(0.034, 0.014, -0.458);
const EYE_RADIUS: f32 = 0.040;
/// The eyes' sphere: segments around and rings pole to pole.
const EYE_SEGMENTS: u32 = 10;
const EYE_RINGS: u32 = 7;
/// The legs (the right ones; the left mirror them), front to back: each a bent tube through
/// hip, knee and foot, folded forward under the thorax as a dragonfly holds them in flight.
const LEGS: [[Vec3; 3]; 3] = [
    [
        Vec3::new(0.016, -0.045, -0.395),
        Vec3::new(0.050, -0.085, -0.400),
        Vec3::new(0.030, -0.125, -0.455),
    ],
    [
        Vec3::new(0.020, -0.050, -0.350),
        Vec3::new(0.062, -0.095, -0.345),
        Vec3::new(0.042, -0.140, -0.405),
    ],
    [
        Vec3::new(0.020, -0.048, -0.305),
        Vec3::new(0.070, -0.100, -0.285),
        Vec3::new(0.050, -0.150, -0.355),
    ],
];
/// The legs' radius at the hip, the knee and the foot.
const LEG_RADII: [f32; 3] = [0.007, 0.005, 0.003];

/// The wings' hinge: the line parallel to the body axis, this high above it, that each wing
/// turns about in the flap (the shader's `look.flap.w`), at the thorax's top.
pub const WING_HINGE_Y: f32 = 0.05;
/// Each wing's pitch about its own span, leading edge up (degrees) *(call)*. The chase eye sits
/// `CHASE_ELEVATION_DEG` (20°) above the fly's horizon at the start look and a full-speed descent pitches the fly
/// `MAX_PITCH_DEG` (20°) nose down, so the camera then looks straight along the body axis: flat
/// wings in the body plane were edge-on there whatever the flap (it turns them about that axis).
/// Pitched, they show at least this angle to that view, and about twice it in level flight.
pub const WING_INCIDENCE_DEG: f32 = 20.0;
/// A wing's outline, the right one (the left mirrors it): the root's `x`, the tip's, and at each
/// station along the span (`s`, 0 at the root, 1 at the tip) the leading edge's `z` and the
/// chord. The last station is the tip, a single point a quarter chord behind the leading edge.
struct WingShape {
    root_x: f32,
    tip_x: f32,
    stations: [(f32, f32, f32); 9],
}
/// The fore wing: narrow at the root, about 1.3 body lengths tip to tip for the pair.
const FORE_WING: WingShape = WingShape {
    root_x: 0.022,
    tip_x: 0.660,
    stations: [
        (0.00, -0.412, 0.055),
        (0.08, -0.411, 0.068),
        (0.20, -0.410, 0.078),
        (0.40, -0.409, 0.084),
        (0.60, -0.408, 0.084),
        (0.75, -0.407, 0.078),
        (0.87, -0.406, 0.064),
        (0.95, -0.406, 0.044),
        (1.00, -0.406, 0.000),
    ],
};
/// The hind wing: broad at the root (the anal lobe), as long as the fore wing less a little.
/// Its leading edge stays behind the fore wing's trailing edge all along, so the two pairs, which
/// flap out of phase, never pass through each other.
const HIND_WING: WingShape = WingShape {
    root_x: 0.022,
    tip_x: 0.620,
    stations: [
        (0.00, -0.316, 0.130),
        (0.08, -0.315, 0.140),
        (0.20, -0.313, 0.118),
        (0.40, -0.310, 0.100),
        (0.60, -0.307, 0.094),
        (0.75, -0.305, 0.086),
        (0.87, -0.303, 0.068),
        (0.95, -0.302, 0.046),
        (1.00, -0.302, 0.000),
    ],
};

/// One part of the dragonfly or its nymph, as plain vertex arrays.
#[derive(Default)]
pub(super) struct Part {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    wing: Vec<f32>,
    indices: Vec<u32>,
}

impl Part {
    /// How many vertices it has.
    pub(super) fn len(&self) -> u32 {
        self.positions.len() as u32
    }

    /// Marks every vertex from `first` on as the `part` that moves ([`ATTRIBUTE_WING`]).
    pub(super) fn moves(&mut self, first: u32, part: f32) {
        self.wing[first as usize..].fill(part);
    }

    /// Adds a body vertex.
    pub(super) fn body_vertex(&mut self, position: Vec3, normal: Vec3, color: Vec3) -> u32 {
        let index = self.positions.len() as u32;
        self.positions.push(position.into());
        self.normals.push(normal.normalize_or(Vec3::Y).into());
        self.uvs.push(BODY_UV);
        self.colors.push(color.extend(1.0).into());
        self.wing.push(0.0);
        index
    }

    /// Joins consecutive rings of `sides` vertices each, starting at `first`, into a tube
    /// (outward-facing: counter-clockwise seen from outside, for rings counter-clockwise about
    /// a path running from ring to ring).
    fn tube(&mut self, first: u32, rings: u32, sides: u32) {
        let at = |ring: u32, k: u32| first + ring * sides + k % sides;
        for ring in 0..rings - 1 {
            for k in 0..sides {
                let (a, b) = (at(ring, k), at(ring, k + 1));
                let (c, d) = (at(ring + 1, k), at(ring + 1, k + 1));
                self.indices.extend([a, b, d, a, d, c]);
            }
        }
    }

    /// A tube ([`Part::tube`]) with a fan over its first and last rings.
    pub(super) fn closed_tube(&mut self, first: u32, rings: u32, sides: u32) {
        self.tube(first, rings, sides);
        let at = |ring: u32, k: u32| first + ring * sides + k;
        let last = rings - 1;
        for k in 1..sides - 1 {
            self.indices.extend([at(0, 0), at(0, k + 1), at(0, k)]);
            self.indices
                .extend([at(last, 0), at(last, k), at(last, k + 1)]);
        }
    }

    /// An ellipsoid of `radii` at `centre`, coloured by its normal. Its rings run pole to pole
    /// along `z` (the poles' triangles have no area).
    pub(super) fn ellipsoid(&mut self, centre: Vec3, radii: Vec3, colour: impl Fn(Vec3) -> Vec3) {
        let first = self.len();
        // Rings from the front pole (−z) to the back one, so the tube's winding faces out.
        for ring in 0..=EYE_RINGS {
            let polar = ring as f32 / EYE_RINGS as f32 * core::f32::consts::PI;
            let (sp, cp) = polar.sin_cos();
            for k in 0..EYE_SEGMENTS {
                let a = k as f32 / EYE_SEGMENTS as f32 * core::f32::consts::TAU;
                let (s, c) = a.sin_cos();
                let on = Vec3::new(sp * c, sp * s, -cp);
                let n = (on / radii).normalize();
                self.body_vertex(centre + on * radii, n, colour(n));
            }
        }
        self.tube(first, EYE_RINGS + 1, EYE_SEGMENTS);
    }

    pub(super) fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_attribute(ATTRIBUTE_WING, self.wing)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// Linear RGB, iridescent: green toward the head, blue toward the tail (`t`, 0 to 1).
fn sheen(t: f32) -> Vec3 {
    let green = Vec3::new(0.03, 0.32, 0.20);
    let blue = Vec3::new(0.02, 0.12, 0.42);
    green.lerp(blue, t.clamp(0.0, 1.0))
}

/// The trunk's rings, head to tail: `(z, radius, colour)`. The head and thorax, then each
/// abdomen segment as a dark joint, its swelling, and a slightly narrower, darker rear before
/// the next joint; the tail closes on a small tip.
fn trunk_rings() -> Vec<(f32, f32, Vec3)> {
    let mut rings: Vec<(f32, f32, Vec3)> = HEAD_AND_THORAX
        .iter()
        .map(|&(z, r)| (z, r, sheen(0.0) * if z < -0.43 { 1.4 } else { 1.0 }))
        .collect();
    let total: f32 = ABDOMEN.iter().map(|(share, _)| share).sum();
    let length = TAIL_Z - ABDOMEN_START_Z;
    let mut z = ABDOMEN_START_Z;
    let mut previous = HEAD_AND_THORAX[HEAD_AND_THORAX.len() - 1].1;
    for (i, &(share, r)) in ABDOMEN.iter().enumerate() {
        let len = share / total * length;
        let colour = sheen((z - ABDOMEN_START_Z) / length);
        rings.push((z, 0.8 * previous.min(r), colour * 0.3));
        rings.push((z + 0.3 * len, r, colour));
        rings.push((z + 0.85 * len, 0.92 * r, colour * 0.7));
        previous = r;
        z += len;
        if i == ABDOMEN_SEGMENTS - 1 {
            rings.push((TAIL_Z, 0.4 * r, colour * 0.3));
        }
    }
    rings
}

/// The trunk: rings of [`BODY_SIDES`] around `z`, the thorax's taller than wide, joined into a
/// closed tube, with a darker stripe along the back.
fn trunk(part: &mut Part) {
    let rings = trunk_rings();
    let first = part.positions.len() as u32;
    for &(z, r, colour) in &rings {
        let tall = if (-0.42..ABDOMEN_START_Z).contains(&z) {
            THORAX_TALL
        } else {
            1.0
        };
        for k in 0..BODY_SIDES {
            let a = k as f32 / BODY_SIDES as f32 * core::f32::consts::TAU;
            let (s, c) = a.sin_cos();
            // The back's stripe: darker on top, behind the head.
            let stripe = if z > -0.43 && s > 0.9 { 0.55 } else { 1.0 };
            part.body_vertex(
                Vec3::new(r * c, r * tall * s, z),
                Vec3::new(c, s / tall, 0.0),
                colour * stripe,
            );
        }
    }
    part.closed_tube(first, rings.len() as u32, BODY_SIDES);
}

/// A compound eye: a sphere of [`EYE_RADIUS`] at `centre`, deep blue-green, a little paler on
/// top.
fn eye(part: &mut Part, centre: Vec3) {
    let colour = Vec3::new(0.04, 0.30, 0.38);
    part.ellipsoid(centre, Vec3::splat(EYE_RADIUS), |n| {
        colour * (0.85 + 0.15 * n.y)
    });
}

/// A dragonfly's leg: a dark [`limb`] through the hip, the knee and the foot.
fn leg(part: &mut Part, points: [Vec3; 3]) {
    limb(part, points, LEG_RADII, Vec3::new(0.02, 0.018, 0.012));
}

/// A three-sided tube through `points`, `radii` thick at each, its ends capped.
pub(super) fn limb(part: &mut Part, points: [Vec3; 3], radii: [f32; 3], colour: Vec3) {
    const SIDES: u32 = 3;
    let first = part.len();
    for (i, &p) in points.iter().enumerate() {
        let along = match i {
            0 => points[1] - points[0],
            2 => points[2] - points[1],
            _ => (points[1] - points[0]).normalize() + (points[2] - points[1]).normalize(),
        }
        .normalize();
        // A right-handed frame about the path (`side × up = along`), so the rings turn
        // counter-clockwise about it and the tube faces out, mirrored or not.
        let side = along.cross(Vec3::Z).normalize_or(Vec3::X);
        let up = along.cross(side);
        for k in 0..SIDES {
            let a = k as f32 / SIDES as f32 * core::f32::consts::TAU;
            let (s, c) = a.sin_cos();
            let n = side * c + up * s;
            part.body_vertex(p + n * radii[i], n, colour);
        }
    }
    part.closed_tube(first, 3, SIDES);
}

/// The body: the trunk, the eyes and the legs, each its own piece.
fn body() -> Part {
    let mut part = Part::default();
    trunk(&mut part);
    for side in [1.0f32, -1.0] {
        let mirror = Vec3::new(side, 1.0, 1.0);
        eye(&mut part, EYE_CENTRE * mirror);
        for points in LEGS {
            leg(&mut part, points.map(|p| p * mirror));
        }
    }
    part
}

/// The four wings: flat strips along the span with their own vertices (so each is its own
/// piece), pale and iridescent, blue-green at the root shading to blue at the tip, each pitched
/// [`WING_INCIDENCE_DEG`] leading edge up about the line across its root's mid-chord.
fn wings() -> Part {
    let mut part = Part::default();
    let root = Vec4::new(0.30, 0.62, 0.55, 1.0);
    let tip = Vec4::new(0.35, 0.55, 0.85, 1.0);
    let (sin, cos) = WING_INCIDENCE_DEG.to_radians().sin_cos();
    let rise = sin / cos;
    for side in [1.0f32, -1.0] {
        for (id, shape) in [(1.0f32, &FORE_WING), (2.0, &HIND_WING)] {
            let base = part.positions.len() as u32;
            let (_, root_le, root_chord) = shape.stations[0];
            let pivot_z = root_le + root_chord / 2.0;
            let mut push = |x: f32, z: f32, uv: [f32; 2]| {
                // Ahead of the pivot (toward −z) is higher: the plane y + rise·z = const, whose
                // normal (0, cos, sin) leans back toward the chase eye.
                part.positions
                    .push([side * x, WING_HINGE_Y + (pivot_z - z) * rise, z]);
                part.normals.push([0.0, cos, sin]);
                part.uvs.push(uv);
                part.colors.push(root.lerp(tip, uv[0]).into());
                part.wing.push(id);
            };
            let last = shape.stations.len() - 1;
            for &(s, le, chord) in &shape.stations[..last] {
                let x = shape.root_x + s * (shape.tip_x - shape.root_x);
                push(x, le, [s, 0.0]);
                push(x, le + chord, [s, 1.0]);
            }
            // The tip: one point, a quarter chord back from the leading edge.
            let (s, le, _) = shape.stations[last];
            let previous_chord = shape.stations[last - 1].2;
            push(
                shape.root_x + s * (shape.tip_x - shape.root_x),
                le + 0.25 * previous_chord,
                [s, 0.25],
            );
            // Facing up on both sides of the body (the material draws both faces).
            let mut tri = |a: u32, b: u32, c: u32| {
                let t = if side > 0.0 { [a, b, c] } else { [a, c, b] };
                part.indices.extend(t.map(|i| base + i));
            };
            for k in 0..last as u32 - 1 {
                let (le, te) = (2 * k, 2 * k + 1);
                let (le2, te2) = (le + 2, te + 2);
                tri(le, te, te2);
                tri(le, te2, le2);
            }
            let k = last as u32 - 1;
            tri(2 * k, 2 * k + 1, 2 * k + 2);
        }
    }
    part
}

/// The dragonfly's body alone (drawn opaque).
pub fn dragonfly_body_mesh() -> Mesh {
    body().mesh()
}

/// The dragonfly's four wings alone (drawn translucent).
pub fn dragonfly_wings_mesh() -> Mesh {
    wings().mesh()
}

/// The whole dragonfly: the body and its four wings in one mesh.
pub fn dragonfly_mesh() -> Mesh {
    let mut mesh = dragonfly_body_mesh();
    mesh.merge(&dragonfly_wings_mesh())
        .expect("the body and wings share their attributes");
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn wings(mesh: &Mesh) -> Vec<f32> {
        match mesh.attribute(ATTRIBUTE_WING) {
            Some(VertexAttributeValues::Float32(w)) => w.clone(),
            other => panic!("no wing attribute: {other:?}"),
        }
    }

    fn positions(mesh: &Mesh) -> Vec<[f32; 3]> {
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .expect("positions")
            .to_vec()
    }

    fn uvs(mesh: &Mesh) -> Vec<[f32; 2]> {
        match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
            Some(VertexAttributeValues::Float32x2(uv)) => uv.clone(),
            other => panic!("no UV_0: {other:?}"),
        }
    }

    fn indices(mesh: &Mesh) -> Vec<usize> {
        mesh.indices().expect("indices").iter().collect()
    }

    /// One connected piece of a mesh: its vertices and their bounding box.
    struct Piece {
        vertices: Vec<usize>,
        min: Vec3,
        max: Vec3,
    }

    impl Piece {
        fn centre(&self) -> Vec3 {
            (self.min + self.max) / 2.0
        }
        fn size(&self) -> Vec3 {
            self.max - self.min
        }
    }

    /// The connected pieces among the triangles whose vertices all have a wing value that
    /// `part` accepts (triangles connect through shared vertex indices).
    fn pieces(mesh: &Mesh, part: impl Fn(f32) -> bool) -> Vec<Piece> {
        let wing = wings(mesh);
        let p = positions(mesh);
        let mut parent: Vec<usize> = (0..wing.len()).collect();
        fn root(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        let mut used = std::collections::BTreeSet::new();
        for tri in indices(mesh).chunks(3) {
            if tri.iter().all(|&i| part(wing[i])) {
                used.extend(tri.iter().copied());
                let a = root(&mut parent, tri[0]);
                for &i in &tri[1..] {
                    let b = root(&mut parent, i);
                    parent[b] = a;
                }
            }
        }
        let mut by_root = std::collections::BTreeMap::<usize, Vec<usize>>::new();
        for &i in &used {
            by_root.entry(root(&mut parent, i)).or_default().push(i);
        }
        by_root
            .into_values()
            .map(|vertices| {
                let (mut min, mut max) = (Vec3::MAX, Vec3::MIN);
                for &i in &vertices {
                    min = min.min(Vec3::from(p[i]));
                    max = max.max(Vec3::from(p[i]));
                }
                Piece { vertices, min, max }
            })
            .collect()
    }

    #[test]
    fn the_dragonfly_mesh_has_a_body_and_four_wings() {
        let mesh = dragonfly_mesh();
        let wing = wings(&mesh);
        let p = positions(&mesh);
        assert_eq!(wing.len(), p.len(), "one wing value per vertex");
        assert!(
            wing.iter().all(|&w| w == 0.0 || w == 1.0 || w == 2.0),
            "{wing:?}"
        );
        // Four separate wings: two fore (1) and two hind (2), one of each on either side.
        let wing_pieces = pieces(&mesh, |w| w > 0.5);
        assert_eq!(wing_pieces.len(), 4, "four separate wings");
        for (id, name) in [(1.0, "fore"), (2.0, "hind")] {
            let pair: Vec<&Piece> = wing_pieces
                .iter()
                .filter(|c| c.vertices.iter().all(|&i| wing[i] == id))
                .collect();
            assert_eq!(pair.len(), 2, "two {name} wings");
            assert!(
                pair[0].centre().x * pair[1].centre().x < 0.0,
                "the {name} wings on either side"
            );
        }
        // The fore pair ahead of the hind pair, never overlapping it along the body: each wing
        // turns about the body axis by its own pair's flap, so wings that shared a stretch of
        // the axis could pass through each other.
        let reach = |id: f32| {
            p.iter()
                .zip(&wing)
                .filter(|(_, w)| **w == id)
                .map(|(p, _)| p[2])
                .fold((f32::MAX, f32::MIN), |(lo, hi), z| (lo.min(z), hi.max(z)))
        };
        let (fore, hind) = (reach(1.0), reach(2.0));
        assert!(fore.1 < hind.0, "fore {fore:?} overlaps hind {hind:?}");
        // The body runs along z (forward is −z), 1 unit long.
        let body_z: Vec<f32> = p
            .iter()
            .zip(&wing)
            .filter(|(_, w)| **w == 0.0)
            .map(|(p, _)| p[2])
            .collect();
        assert!(!body_z.is_empty(), "no body vertices");
        let length = body_z.iter().copied().fold(f32::MIN, f32::max)
            - body_z.iter().copied().fold(f32::MAX, f32::min);
        assert!((length - 1.0).abs() <= 0.05, "body length {length}");
        // Every triangle is wholly one part, so the shader flaps whole wings.
        for tri in indices(&mesh).chunks(3) {
            let parts: Vec<f32> = tri.iter().map(|&i| wing[i]).collect();
            assert!(parts.iter().all(|&w| w == parts[0]), "{tri:?} mixes parts");
        }
        // Each wing is flat, pitched leading edge up by WING_INCIDENCE_DEG, and lit by its own
        // plane's normal.
        let normals = mesh
            .attribute(Mesh::ATTRIBUTE_NORMAL)
            .and_then(|a| a.as_float3())
            .expect("normals");
        let incidence = WING_INCIDENCE_DEG.to_radians();
        let want = Vec3::new(0.0, incidence.cos(), incidence.sin());
        for tri in indices(&mesh).chunks(3).filter(|t| wing[t[0]] > 0.5) {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| Vec3::from(p[i]));
            let face = (b - a).cross(c - a).normalize();
            assert!(
                face.abs_diff_eq(want, 1e-5),
                "{tri:?}: face {face}, want {want}"
            );
            for &i in tri {
                assert!(
                    Vec3::from(normals[i]).abs_diff_eq(want, 1e-5),
                    "{i}: {:?}",
                    normals[i]
                );
            }
        }
        // Lit, coloured and mapped: normals, vertex colours and UVs on every vertex.
        assert_eq!(
            mesh.attribute(Mesh::ATTRIBUTE_NORMAL).map(|a| a.len()),
            Some(p.len())
        );
        assert_eq!(
            mesh.attribute(Mesh::ATTRIBUTE_COLOR).map(|a| a.len()),
            Some(p.len())
        );
        // The veins' map: each wing's UVs span [0, 1]² (u from root to tip, v from the leading
        // edge to the trailing one); the body carries BODY_UV, outside it, so it has no veins.
        let uv = uvs(&mesh);
        assert_eq!(uv.len(), p.len());
        for piece in &wing_pieces {
            let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN);
            for &i in &piece.vertices {
                lo = lo.min(Vec2::from(uv[i]));
                hi = hi.max(Vec2::from(uv[i]));
            }
            assert!(lo.abs_diff_eq(Vec2::ZERO, 1e-6), "{lo}");
            assert!(hi.abs_diff_eq(Vec2::ONE, 1e-6), "{hi}");
            // u grows from root to tip.
            for &i in &piece.vertices {
                let root = piece
                    .vertices
                    .iter()
                    .map(|&j| p[j][0].abs())
                    .fold(f32::MAX, f32::min);
                let tip = piece
                    .vertices
                    .iter()
                    .map(|&j| p[j][0].abs())
                    .fold(f32::MIN, f32::max);
                let u = (p[i][0].abs() - root) / (tip - root);
                assert!((u - uv[i][0]).abs() < 1e-5, "{i}: u {} at {u}", uv[i][0]);
            }
        }
        for (i, w) in wing.iter().enumerate() {
            if *w == 0.0 {
                assert_eq!(uv[i], BODY_UV, "{i}");
            }
        }
    }

    #[test]
    fn the_dragonfly_has_eyes_and_six_legs() {
        let mesh = dragonfly_body_mesh();
        let p = positions(&mesh);
        let pieces = pieces(&mesh, |w| w == 0.0);
        // The trunk: head, thorax and abdomen in one piece, the body's whole length.
        let (trunk, rest): (Vec<&Piece>, Vec<&Piece>) =
            pieces.iter().partition(|c| c.size().z > 0.9);
        assert_eq!(trunk.len(), 1, "one trunk");
        let trunk = trunk[0];
        // Two large compound eyes at the head, spheres, one either side, mirrored.
        let is_sphere = |c: &Piece| {
            let r = (Vec3::from(p[c.vertices[0]]) - c.centre()).length();
            c.vertices
                .iter()
                .all(|&i| ((Vec3::from(p[i]) - c.centre()).length() - r).abs() < 1e-3 * r.max(1e-3))
        };
        let eyes: Vec<&Piece> = rest.iter().copied().filter(|c| is_sphere(c)).collect();
        assert_eq!(eyes.len(), 2, "two eyes");
        for eye in &eyes {
            let c = eye.centre();
            assert!(c.z < -0.4, "an eye at {c}, not at the head");
            assert!(eye.size().x >= 0.07, "a small eye: {}", eye.size());
        }
        let (a, b) = (eyes[0].centre(), eyes[1].centre());
        assert!(a.abs_diff_eq(Vec3::new(-b.x, b.y, b.z), 1e-5), "{a} vs {b}");
        assert!(a.x * b.x < 0.0);
        // Six legs, three either side, hanging under the thorax: each rises to the trunk's
        // underside and reaches well below it, and the three pairs stand front to back.
        let legs: Vec<&Piece> = rest.iter().copied().filter(|c| !is_sphere(c)).collect();
        assert_eq!(legs.len(), 6, "six legs");
        let bottom = trunk.min.y;
        for leg in &legs {
            assert!(
                leg.max.y <= 0.0 && leg.max.y > bottom - 0.01,
                "a leg not attached under the body: {:?}..{:?}",
                leg.min,
                leg.max
            );
            assert!(leg.min.y < bottom - 0.03, "a short leg: {:?}", leg.min);
            assert!(
                (-0.47..=ABDOMEN_START_Z).contains(&leg.centre().z),
                "a leg off the thorax: {}",
                leg.centre()
            );
        }
        for side in [1.0f32, -1.0] {
            let mut roots: Vec<f32> = legs
                .iter()
                .filter(|c| c.centre().x * side > 0.0)
                .map(|c| {
                    let top = c
                        .vertices
                        .iter()
                        .max_by(|&&i, &&j| p[i][1].total_cmp(&p[j][1]))
                        .unwrap();
                    p[*top][2]
                })
                .collect();
            assert_eq!(roots.len(), 3, "three legs on side {side}");
            roots.sort_by(f32::total_cmp);
            assert!(
                roots.windows(2).all(|w| w[1] - w[0] > 0.02),
                "the legs' roots stand front to back: {roots:?}"
            );
        }
        // Nothing else.
        assert_eq!(pieces.len(), 1 + 2 + 6);
    }

    #[test]
    fn the_abdomen_has_ten_segments() {
        let mesh = dragonfly_body_mesh();
        let p = positions(&mesh);
        let trunk = pieces(&mesh, |w| w == 0.0)
            .into_iter()
            .max_by(|a, b| a.size().z.total_cmp(&b.size().z))
            .unwrap();
        // The trunk's rings along z, and each ring's radius.
        let mut rings = std::collections::BTreeMap::<i32, f32>::new();
        for &i in &trunk.vertices {
            let [x, y, z] = p[i];
            let r = rings.entry((z * 1e4).round() as i32).or_insert(0.0);
            *r = r.max(x.hypot(y));
        }
        let profile: Vec<f32> = rings
            .range((ABDOMEN_START_Z * 1e4).round() as i32..)
            .map(|(_, r)| *r)
            .collect();
        // One swelling per segment, between the joints' constrictions.
        let swellings = profile
            .windows(3)
            .filter(|w| w[1] > w[0] && w[1] > w[2])
            .count();
        assert_eq!(ABDOMEN_SEGMENTS, 10);
        assert_eq!(swellings, ABDOMEN_SEGMENTS, "{profile:?}");
        // The abdomen is most of the body: from the thorax back to the tail's tip.
        assert!(trunk.max.z - ABDOMEN_START_Z >= 0.6, "{ABDOMEN_START_Z}");
    }
}
