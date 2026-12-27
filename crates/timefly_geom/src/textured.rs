//! Laying a texture on a mesh.
use bevy_math::prelude::*;
use bevy_mesh::{Mesh, VertexAttributeValues};

/// `mesh`, which has three corners a triangle and is not indexed, with `uv` for its corners' places
/// on their texture and the tangents that carry the texture's relief.
pub fn textured(mesh: Mesh, uv: &[Vec2]) -> Mesh {
    let vectors = |attribute| match mesh.attribute(attribute) {
        Some(VertexAttributeValues::Float32x3(v)) => v.iter().map(|v| Vec3::from(*v)).collect(),
        _ => Vec::new(),
    };
    let points: Vec<Vec3> = vectors(Mesh::ATTRIBUTE_POSITION);
    let normals: Vec<Vec3> = vectors(Mesh::ATTRIBUTE_NORMAL);
    debug_assert!(points.len() == uv.len() && normals.len() == uv.len());
    let ((points, _), (uvs, _), (normals, _)) =
        (points.as_chunks(), uv.as_chunks(), normals.as_chunks());
    let tangents: Vec<[f32; 4]> = points
        .iter()
        .zip(uvs)
        .zip(normals)
        .flat_map(|((p, uv), n)| tangents(p, uv, n))
        .collect();
    let uv: Vec<[f32; 2]> = uv.iter().map(Vec2::to_array).collect();
    mesh.with_removed_attribute(Mesh::ATTRIBUTE_UV_1)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents)
}

/// The tangents at a triangle's corners `p` with normals `n`: along the texture's `u`, and in `w`
/// the side of `n × t` that its `v` runs to.
fn tangents(p: &[Vec3; 3], uv: &[Vec2; 3], n: &[Vec3; 3]) -> [[f32; 4]; 3] {
    let (e, f) = (p[1] - p[0], p[2] - p[0]);
    let (a, b) = (uv[1] - uv[0], uv[2] - uv[0]);
    let turn = a.perp_dot(b).signum();
    let along = (e * b.y - f * a.y) * turn;
    let across = (f * a.x - e * b.x) * turn;
    [0, 1, 2].map(|k| {
        let t = along.reject_from_normalized(n[k]);
        let t = t
            .try_normalize()
            .unwrap_or_else(|| n[k].any_orthonormal_vector());
        t.extend(n[k].cross(t).dot(across).signum()).to_array()
    })
}
