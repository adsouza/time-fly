//! Megawatt Mogul's logo on what it owns: the gantries and transformers of its substations
//! ([`super::power`]) and the transformers on the streets' poles ([`super::street_detail`]).

use bevy::prelude::*;
use timefly_texgen::TEXTURE_PX;
use timefly_texgen::logos::megawatt_mogul_layer;

use super::street_detail::sign_look;
use super::street_signs::with_smaller_copies;

fn image() -> Image {
    let texels = megawatt_mogul_layer().iter().flatten().copied().collect();
    with_smaller_copies(texels, [TEXTURE_PX; 2])
}

/// What the logo is drawn in: nothing shows round its corners.
pub(super) fn material(
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        alpha_mode: AlphaMode::Mask(0.5),
        ..sign_look(images.add(image()))
    })
}
