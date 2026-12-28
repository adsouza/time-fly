//! The patterns of the surfaces inside buildings (boards, tiles, cloth and so on). Each is made
//! once, for the first room that has it, and then shared.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use timefly_homes::patch::Surface;
use timefly_homes::texture::{Texture, Textures};

/// The patterns made so far: none for a plain surface.
#[derive(Resource, Default)]
pub(super) struct Patterns(HashMap<Surface, Option<Handle<Image>>>);

impl Patterns {
    /// The surfaces whose patterns are made.
    pub fn made(&self) -> Vec<Surface> {
        self.0.keys().copied().collect()
    }

    /// Takes in those of `textures` that are new.
    pub fn add(&mut self, images: &mut Assets<Image>, textures: Textures) {
        for (surface, texture) in textures {
            let drawn = || texture.map(|t| images.add(image(t)));
            self.0.entry(surface).or_insert_with(drawn);
        }
    }

    /// The paint of `surface`, whose light is worked out with its room, in its vertices' colours.
    pub fn lit_paint(&self, surface: Surface) -> StandardMaterial {
        StandardMaterial {
            base_color: Color::WHITE.with_alpha(surface.opacity()),
            alpha_mode: if surface.opacity() < 1.0 {
                AlphaMode::Blend
            } else {
                AlphaMode::Opaque
            },
            base_color_texture: self.0.get(&surface).cloned().flatten(),
            unlit: true,
            ..default()
        }
    }
}

/// A surface's pattern: its side, its sizes and their texels.
fn image((side, levels, data): Texture) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    image
}
