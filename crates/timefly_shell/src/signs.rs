//! What the painted signs are drawn in, and Megawatt Mogul's logo, which is on everything that the
//! power company owns: its plants ([`crate::landmarks`]), its substations and its transformers.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use timefly_texgen::TEXTURE_PX;
use timefly_texgen::logos::megawatt_mogul_layer;

/// How many sizes a sign's texture comes in, each half the one before.
pub const MIPS: u32 = 5;

/// `texels` (`w` by `h`) at half the size, each the mean of four.
fn halved(texels: &[u8], [w, h]: [u32; 2]) -> Vec<u8> {
    let at = |x: u32, y: u32, c: u32| u32::from(texels[((y * w + x) * 4 + c) as usize]);
    let mut out = Vec::with_capacity(texels.len() / 4);
    for (x, y) in (0..h / 2).flat_map(|y| (0..w / 2).map(move |x| (x * 2, y * 2))) {
        for c in 0..4 {
            let sum = at(x, y, c) + at(x + 1, y, c) + at(x, y + 1, c) + at(x + 1, y + 1, c);
            out.push(((sum + 2) / 4) as u8);
        }
    }
    out
}

/// A texture of the sRGB `texels` (`size` across and down), with its smaller copies.
pub fn with_smaller_copies(texels: Vec<u8>, size: [u32; 2]) -> Image {
    let mut level = texels.clone();
    let mut data = texels;
    for k in 1..MIPS {
        level = halved(&level, size.map(|n| n >> (k - 1)));
        data.extend_from_slice(&level);
    }
    let mut image = Image::new_uninit(
        Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = MIPS;
    image.data = Some(data);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: if cfg!(all(feature = "webgl", target_arch = "wasm32")) {
            if crate::region::worker::on_mobile() {
                2
            } else {
                4
            }
        } else {
            8
        },
        ..default()
    });
    image
}

/// What a lettered sign is drawn in. Its light in the shade takes its own colours too: a plain
/// grey one hid the letters on every wall turned from the sun.
pub fn sign_look(texture: Handle<Image>) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(texture.clone()),
        emissive: crate::scene::shade_floor_emissive(Color::WHITE),
        emissive_texture: Some(texture),
        perceptual_roughness: 0.78,
        reflectance: 0.2,
        ..default()
    }
}

/// What the logo is drawn in: nothing shows round its corners.
pub fn megawatt_mogul(
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) -> Handle<StandardMaterial> {
    let texels = megawatt_mogul_layer().iter().flatten().copied().collect();
    let image = with_smaller_copies(texels, [TEXTURE_PX; 2]);
    materials.add(StandardMaterial {
        alpha_mode: AlphaMode::Mask(0.5),
        ..sign_look(images.add(image))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signs_letters_show_in_the_shade() {
        let texture = Assets::<Image>::default().add(Image::default());
        let sign = sign_look(texture.clone());
        assert_eq!(sign.emissive_texture, Some(texture));
        assert_eq!(sign.base_color_texture, sign.emissive_texture);
    }
}
