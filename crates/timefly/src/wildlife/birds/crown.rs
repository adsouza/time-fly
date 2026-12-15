//! The supporting fork shared by birds and tree mammals.
use super::{Part, Perch, PerchedAnimal, Seat};
use crate::plants::PlantSurface;
use crate::plants::tiles::{PlantAssets, PoolKey};
use crate::scene::PlantLod;
use bevy::{mesh::VertexAttributeValues, prelude::*};
use timefly_core::vegetation::{kinds::plant_variant, place::Plant};
use timefly_landmarks::geometry::{Builder, profile, shaded_mesh_in, taper};

pub(super) const RANGE: f64 = 85.;
pub(super) const GRIP: f32 = 0.05;
const BARK: [u8; 3] = [96, 79, 62];
pub(super) fn perch(
    p: &Plant,
    assets: &PlantAssets,
    meshes: &Assets<Mesh>,
    species: PerchedAnimal,
) -> Option<Perch> {
    let (handles, present) = assets.pool_meshes(&PoolKey {
        kind: p.kind,
        lod: PlantLod::Full,
        surface: PlantSurface::Solid,
    })?;
    let variant = plant_variant(p.seed);
    if !present[variant] {
        return None;
    }
    let mesh = meshes.get(&handles[variant])?;
    on_wood(p, mesh, species)
}

fn on_wood(p: &Plant, mesh: &Mesh, species: PerchedAnimal) -> Option<Perch> {
    // Bark tubes run from u=0 to a repeated seam vertex at u=1. Average the
    // highest ring without that duplicate, so the limb grows from its centre.
    let positions = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
    let VertexAttributeValues::Float32x2(uv) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)? else {
        return None;
    };
    let VertexAttributeValues::Float32x4(colours) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)? else {
        return None;
    };
    let (i, _) = positions
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a[1].total_cmp(&b[1]))?;
    let first = uv[..=i].iter().rposition(|v| v[0] == 0.)?;
    let sides = uv[first..].iter().position(|v| v[0] == 1.)?;
    let centre = positions[first..first + sides]
        .iter()
        .copied()
        .map(Vec3::from)
        .sum::<Vec3>()
        / sides as f32;
    let radius = centre.distance(Vec3::from(positions[first])) * p.height_m;
    let width = radius / STEM_RADIUS;
    let clearance = if species == PerchedAnimal::ThreeToedSloth {
        0.66
    } else {
        0.32
    };
    let rise = (1. - centre.y) * p.height_m + clearance;
    let mut perch = Perch::at(
        p,
        centre,
        colours[first][1],
        Seat::Crown {
            rise,
            width,
            species,
        },
    );
    perch.root.y += f64::from(rise);
    Some(perch)
}

const STEM_RADIUS: f32 = 0.09;

pub(super) fn model() -> [(Mesh, Part); 2] {
    // Stretch only the stem down to the wood. Keep the fork the same size as the feet.
    // A collar starts inside the last bark ring, widens over its rim, then
    // narrows in one continuous curve into the crotch of the fork.
    let mut limb = Builder::default();
    profile(
        &mut limb,
        &[
            [-1.24, 0., 0.068, 0.068],
            [-1.02, 0., STEM_RADIUS * 1.06, STEM_RADIUS * 1.06],
            [-0.86, 0.004, 0.089, 0.087],
            [-0.59, 0.026, 0.069, 0.074],
            [-0.35, 0.038, 0.057, 0.063],
            [-0.13, 0.016, 0.047, 0.052],
            [0., 0., 0.039, 0.04],
        ],
        0.,
    );
    let mut stem = Builder::default();
    stem.append_with(&limb, |p| Vec3::new(-p.y, p.x, p.z - p.y));
    let mut fork = Builder::default();
    let grip = -Vec3::Y * GRIP;
    taper(
        &mut fork,
        grip - Vec3::Z * 0.34,
        grip + Vec3::Z * 0.33,
        0.056,
        0.038,
    );
    taper(
        &mut fork,
        grip + Vec3::Z * 0.21,
        Vec3::new(-0.14, 0.066, 0.46),
        0.036,
        0.012,
    );

    [
        (shaded_mesh_in(&[(stem, BARK)], 0.79), Part::Branch),
        (shaded_mesh_in(&[(fork, BARK)], 0.79), Part::Fork),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{render_origin::RenderOrigin, wildlife::attention::Response};
    use timefly_core::vegetation::kinds::PlantKind;

    #[test]
    fn crown_limb_follows_the_centre_of_the_swaying_trunk() {
        use crate::plants::{
            material::{SWAY_AMPLITUDE, sway_offset},
            meshes::plant_meshes,
        };
        use timefly_core::region::biome::{BiomeClass, VegetationEra};
        for (v, tree) in plant_meshes(PlantKind::ConiferTree, PlantLod::Full)
            .into_iter()
            .enumerate()
        {
            let p = Plant {
                kind: PlantKind::ConiferTree,
                height_m: 16.,
                yaw: 1.3,
                seed: 0xAB000053 + (v as u32 * 4096),
                local_m: Default::default(),
                biome: BiomeClass::Boreal,
                era: VegetationEra::Modern,
            };
            let trunk = tree.opaque.unwrap();
            let positions = trunk
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            // The conifer trunk has six sides, plus the seam. Opposite vertices
            // bracket the centre even on the leaning fir.
            let rim = &positions[28..35];
            let centre = (Vec3::from(rim[0]) + Vec3::from(rim[3])) * 0.5;
            let VertexAttributeValues::Float32x4(colours) =
                trunk.attribute(Mesh::ATTRIBUTE_COLOR).unwrap()
            else {
                panic!()
            };
            let perch = on_wood(&p, &trunk, PerchedAnimal::Raptor).unwrap();
            for frame in 0..48 {
                let clock = frame as f32 / 10.;
                let pose = perch.pose(
                    &RenderOrigin::default(),
                    Vec3::ZERO,
                    clock,
                    0.,
                    &mut Response::default(),
                );
                let bend = sway_offset(clock, p.seed & 0xffffff, colours[28][1], SWAY_AMPLITUDE);
                let top = Quat::from_rotation_y(p.yaw)
                    * (centre + Vec3::new(bend.x, 0., bend.y))
                    * p.height_m;
                assert!(pose.branch.transform_point(-Vec3::Y).distance(top) < 1e-4);
                assert!(
                    (pose.branch.scale.x * STEM_RADIUS
                        - centre.distance(Vec3::from(rim[0])) * p.height_m)
                        .abs()
                        < 1e-4
                );
            }
        }
    }
}
