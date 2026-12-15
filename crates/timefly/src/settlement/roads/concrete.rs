//! Cast concrete for the parapets, deck undersides and piers of elevated roads.
use super::*;
use crate::textures::{
    TEXTURE_PX, colour_mip, fbm, hash3, mip_chain, periodic_noise, texture_array, unit,
};
use bevy::render::render_resource::TextureFormat;

// Four panels across, eight lifts high. The 8 m repeat divides a survey chunk
// exactly, so the pattern continues across chunk boundaries and recentres.
const REPEAT_M: f32 = 8.;

fn texture() -> Image {
    let mut pixels = Vec::with_capacity((TEXTURE_PX * TEXTURE_PX) as usize);
    for y in 0..TEXTURE_PX {
        for x in 0..TEXTURE_PX {
            let u = (x as f32 + 0.5) / TEXTURE_PX as f32;
            let v = (y as f32 + 0.5) / TEXTURE_PX as f32;
            let panel = unit(hash3(x / 64, y / 32, 13));
            let grain = unit(hash3(x, y, 27));
            let mottling = fbm(u, v, 7, 7, 4, 41);
            // Runoff varies slowly down the face, with finer streaks of dirt.
            let rain = periodic_noise(u, v, 57, 3, 71);
            let dirt = (rain - 0.5).max(0.) * periodic_noise(u, v, 110, 5, 91);
            let mut shade =
                122. + 13. * (panel - 0.5) + 39. * (mottling - 0.5) + 25. * (grain - 0.5)
                    - 46. * dirt;
            // Recessed joints, a worn lip and small paired form-tie holes.
            if x.is_multiple_of(64) || y.is_multiple_of(32) {
                shade -= 24.;
            } else if x % 64 == 1 || y % 32 == 1 {
                shade += 7.;
            }
            let hole = (x % 64).abs_diff(32).abs_diff(22).pow(2) + (y % 32).abs_diff(16).pow(2);
            if hole <= 1 {
                shade -= 42.;
            }
            pixels.push([(shade + 2.) as u8, shade as u8, (shade - 5.) as u8, 255]);
        }
    }
    texture_array(
        &[mip_chain(&pixels, colour_mip)],
        TextureFormat::Rgba8UnormSrgb,
    )
}

pub(in crate::settlement) fn material(images: &mut Assets<Image>) -> StandardMaterial {
    let cast = images.add(texture());
    StandardMaterial {
        base_color_texture: Some(cast.clone()),
        emissive_texture: Some(cast),
        ..crate::landmarks::material([255; 3])
    }
}

// Project along the dominant face normal. Vertical faces share the same
// height coordinate, including on skewed parapets and rotated columns.
pub(in crate::settlement) fn mesh(builder: &Builder) -> Mesh {
    let mesh = builder.mesh();
    let vectors = |attr| mesh.attribute(attr).unwrap().as_float3().unwrap();
    let uv: Vec<_> = vectors(Mesh::ATTRIBUTE_POSITION)
        .iter()
        .zip(vectors(Mesh::ATTRIBUTE_NORMAL))
        .map(|(&[x, y, z], &[nx, ny, nz])| {
            if ny.abs() > 0.7 {
                [x / REPEAT_M, z / REPEAT_M]
            } else {
                let across = if nx.abs() > nz.abs() { z } else { x };
                [across / REPEAT_M, -y / REPEAT_M]
            }
        })
        .collect();
    mesh.with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cast_surface_is_matte_and_varied_with_a_muted_distant_colour() {
        let mut images = Assets::default();
        let material = material(&mut images);
        assert_eq!(material.base_color_texture, material.emissive_texture);
        assert!(material.perceptual_roughness > 0.9);
        let image = images
            .get(material.base_color_texture.unwrap().id())
            .unwrap();
        assert_eq!(
            image.texture_descriptor.mip_level_count,
            crate::textures::mip_levels()
        );
        let data = image.data.as_ref().unwrap();
        assert_eq!(data.len(), crate::textures::layer_bytes());
        let pixels = data.as_chunks::<4>().0;
        let mean = pixels.last().unwrap()[1];
        assert!((110..130).contains(&mean));
        assert!(pixels.iter().any(|p| p[1] < mean - 30));
        assert!(pixels.iter().any(|p| p[1] > mean + 15));
    }

    #[test]
    fn every_face_of_a_rotated_pier_has_texture_area() {
        let mut pier = Builder::default();
        pier.cuboid(
            Vec3::ZERO,
            Vec3::new(2., 12., 1.7),
            Quat::from_rotation_y(0.83),
        );
        let mesh = mesh(&pier);
        let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) =
            mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("missing concrete coordinates")
        };
        assert_eq!(uv.len(), 36);
        for tri in uv.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(Vec2::from);
            assert!((b - a).perp_dot(c - a).abs() > 0.01);
        }
        assert_eq!(
            timefly_settlement::survey::CHUNK_M % f64::from(REPEAT_M),
            0.
        );
    }
}
