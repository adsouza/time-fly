//! Roads stream in after rail reservations. Keep supports in small meshes so
//! only neighbours of a changed road chunk need another clearance check.
use std::collections::HashMap;

use bevy_math::{DVec2, IVec2, Rect, Vec3, Vec3Swizzles};
use bevy_mesh::Mesh;
use timefly_core::terrain::curvature_drop_m;
use timefly_core::transport::subway::on_ground;

use super::{bridge::Structure, urban, urban::Support};

pub struct Group {
    center: bevy_math::Vec2,
    pub bounds: Rect,
    supports: Vec<Support>,
}

pub fn group(groups: &mut HashMap<IVec2, Group>, center: DVec2, support: Support) {
    let center = center.as_vec2();
    let span = support.span;
    let a = center + span.a.xz();
    let b = if support.arch {
        center + span.b.xz()
    } else {
        a
    };
    let reach = span.straddles().map_or(span.footprint(), |_| span.reach());
    let bounds = Rect::from_corners(a, b).inflate(reach);
    let group = groups
        .entry((a / 400.).floor().as_ivec2())
        .or_insert_with(|| Group {
            center,
            bounds,
            supports: Vec::new(),
        });
    group.bounds = group.bounds.union(bounds);
    group.supports.push(support);
}

// Separating axes of the road triangle and a vertical box around the
// entire support. Testing just the centre line misses wide and banked roads.
fn intersects([a, b, c]: [Vec3; 3], half: Vec3) -> bool {
    if a.min(b).min(c).cmpgt(half).any() || a.max(b).max(c).cmplt(-half).any() {
        return false;
    }
    let separated = |axis: Vec3| {
        let extent = half.dot(axis.abs());
        let p = Vec3::new(axis.dot(a), axis.dot(b), axis.dot(c));
        p.min_element() > extent || p.max_element() < -extent
    };
    !separated((b - a).cross(c - a))
        && ![b - a, c - b, a - c].into_iter().any(|edge| {
            [Vec3::X, Vec3::Y, Vec3::Z]
                .into_iter()
                .any(|axis| separated(edge.cross(axis)))
        })
}

impl Group {
    pub fn supports_len(&self) -> usize {
        self.supports.len()
    }

    /// A point of the drawn railway in the roads' region frame, before curvature.
    fn in_region(&self, p: Vec3) -> Vec3 {
        let drop = curvature_drop_m(p.xz().length() as f64) as f32;
        Vec3::new(self.center.x + p.x, p.y + drop, self.center.y + p.z)
    }

    pub fn mesh(&self, road_faces: &[&[[Vec3; 4]]]) -> Option<Mesh> {
        let mut mesh = Structure::default();
        for support in &self.supports {
            let span = support.span;
            // The faces that any of its columns could meet.
            let own = |v: Vec3| self.in_region(v).xz();
            let around = Rect::from_corners(own(span.a), own(span.b)).inflate(span.reach());
            let faces: Vec<&[Vec3; 4]> = road_faces
                .iter()
                .flat_map(|faces| faces.iter())
                .filter(|[a, b, c, d]| {
                    let [a, b, c, d] = [a, b, c, d].map(|v| v.xz());
                    let face = Rect::from_corners(a.min(b).min(c).min(d), a.max(b).max(c).max(d));
                    face.min.cmple(around.max).all() && face.max.cmpge(around.min).all()
                })
                .collect();
            let clear = |top: Vec3, rise: f32, reach: f32| {
                // Compare in the roads' region frame, with the same vertical
                // reach as the track check, including the space for vehicles.
                let Vec3 { x, y, z } = self.in_region(top);
                let [low, high] = urban::clearance_heights(y, rise);
                let center = Vec3::new(x, (low + high) * 0.5, z);
                let half = Vec3::new(reach, (high - low) * 0.5, reach);
                !faces.iter().any(|face| {
                    let [a, b, c, d] = face.map(|v| v - center);
                    intersects([a, b, c], half) || intersects([a, c, d], half)
                })
            };
            let stands = match span.straddles() {
                Some(reach) => span.stands(|aside| {
                    let top = span.a + span.side * aside;
                    let at = self.in_region(top).xz().as_dvec2();
                    let kept = |ground: &[DVec2; 3]| on_ground(*ground, at, reach.into());
                    clear(top, span.rise[0], reach) && !support.keep_off.iter().any(kept)
                }),
                None if clear(span.a, span.rise[0], span.footprint()) => span.stands(|_| true),
                None => continue,
            };
            if !stands.is_empty() {
                let arch = support.arch && clear(span.b, span.rise[1], span.footprint());
                mesh.urban_support(support, arch, &stands);
            }
        }
        mesh.mesh()
    }
}
