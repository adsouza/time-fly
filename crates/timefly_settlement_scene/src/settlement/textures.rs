//! The kit textures as GPU arrays (re-exported from [`crate::textures`] so settlements and
//! landmarks share one GPU copy). The texels themselves are made in
//! [`timefly_settlement::textures`].

pub use crate::textures::{
    KIT_COLOUR_TEXTURES, KIT_NORMAL_TEXTURES, add_kit_textures, ensure_kit_textures,
    kit_texture_arrays,
};
pub use timefly_settlement::textures::*;

#[cfg(test)]
mod tests {
    use super::*;

    const N: usize = KIT_TEXTURE_PX as usize;
    /// Both arrays, every layer and mip, fit the kit's budget.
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
