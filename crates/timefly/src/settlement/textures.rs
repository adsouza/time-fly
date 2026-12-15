//! The kit textures as GPU arrays. The texels themselves are made in
//! [`timefly_settlement::textures`]; this packs them into the two texture arrays the settlement
//! material samples.

use bevy::image::Image;
use bevy::render::render_resource::TextureFormat;

pub use timefly_settlement::textures::*;

use crate::textures::texture_array;

/// The kit textures' two arrays: colour (`Rgba8UnormSrgb`) and normal-and-roughness
/// (`Rgba8Unorm`), one layer per surface in [`Surface::ALL`] order, each with a full mip chain.
pub fn kit_texture_arrays() -> (Image, Image) {
    let [colour, normal] = kit_texture_layers();
    (
        texture_array(&colour, TextureFormat::Rgba8UnormSrgb),
        texture_array(&normal, TextureFormat::Rgba8Unorm),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: usize = KIT_TEXTURE_PX as usize;
    /// Both arrays, every layer and mip, fit the 6 MB budget.
    #[test]
    fn all_kit_textures_fit_the_budget_with_mips() {
        let (colour, normal) = kit_texture_arrays();
        assert_eq!(colour.texture_descriptor.mip_level_count, 9);
        let per_layer: usize = (0..kit_mip_levels()).map(|m| (N >> m) * (N >> m) * 4).sum();
        for image in [&colour, &normal] {
            let bytes = image.data.as_ref().unwrap().len();
            assert_eq!(bytes, per_layer * Surface::ALL.len());
        }
        let total = colour.data.unwrap().len() + normal.data.unwrap().len();
        assert!(total <= KIT_TEXTURE_BUDGET_BYTES, "{total}");
    }
}
