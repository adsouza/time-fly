//! Paints the shared texture arrays after the game has started, where there is no other thread to
//! do it on. Only regions draw them, and working them out took a browser half of the time it needs
//! to set the game up. So there the arrays start blank, and their layers are worked out a few at
//! a time: many a frame behind the loading screen, whose frames wait for the graphics card anyway,
//! and one a frame after it. A dive takes far longer than what may be left by then.

use bevy::asset::AssetId;
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::render_asset::{RenderAssets, prepare_assets};
use bevy::render::render_resource::{
    Extent3d, Origin3d, TexelCopyBufferLayout, TexelCopyTextureInfo, TextureAspect,
};
use bevy::render::renderer::RenderQueue;
use bevy::render::texture::GpuImage;
use bevy::render::{ExtractSchedule, MainWorld, Render, RenderApp, RenderSystems};
use std::time::Duration;
use timefly_settlement::textures::{Surface, kit_surface_layers};
use timefly_texgen::{Natural, TEXTURE_PX};

use super::{
    KIT_COLOUR_TEXTURES, KIT_NORMAL_TEXTURES, Mips, NATURAL_TEXTURES, natural_surface_layers,
};
use crate::scene::GlobeRenderStatus;

/// What a frame behind the loading screen spends on it.
const BEHIND_LOADING: Duration = Duration::from_millis(40);

/// A surface whose layers are still blank.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Blank {
    Natural(Natural),
    Kit(Surface),
}

/// The surfaces still to paint, the next one last, and the layers on their way to the render world.
#[derive(Resource, Debug, Default)]
pub(super) struct Painting {
    blank: Vec<Blank>,
    painted: Vec<Layer>,
}

/// One layer of an array, with every mip.
#[derive(Debug)]
struct Layer {
    image: AssetId<Image>,
    index: u32,
    mips: Mips,
}

/// The layers that the render world still has to write: an array's wait until it is on the GPU.
#[derive(Resource, Debug, Default)]
struct LayersToWrite(Vec<Layer>);

impl Blank {
    fn paint(self) -> [Layer; 2] {
        let layer = |image: &Handle<Image>, index, mips| Layer {
            image: image.id(),
            index,
            mips,
        };
        match self {
            Blank::Natural(surface) => {
                let [detail, normal] = natural_surface_layers(surface);
                let at = surface.detail_layer();
                [
                    layer(&NATURAL_TEXTURES, at, detail),
                    layer(&NATURAL_TEXTURES, at + 1, normal),
                ]
            }
            Blank::Kit(surface) => {
                let [colour, normal] = kit_surface_layers(surface);
                let at = surface as u32;
                [
                    layer(&KIT_COLOUR_TEXTURES, at, colour),
                    layer(&KIT_NORMAL_TEXTURES, at, normal),
                ]
            }
        }
    }
}

/// Has `surfaces` painted once the game runs. False where nothing would: an app that doesn't
/// render.
pub(super) fn paint_later(app: &mut App, surfaces: impl IntoIterator<Item = Blank>) -> bool {
    if app.get_sub_app(RenderApp).is_none() {
        return false;
    }
    if !app.world().contains_resource::<Painting>() {
        app.init_resource::<Painting>().add_systems(
            Update,
            paint.run_if(|painting: Res<Painting>| !painting.blank.is_empty()),
        );
        app.sub_app_mut(RenderApp)
            .init_resource::<LayersToWrite>()
            .add_systems(ExtractSchedule, take_layers)
            .add_systems(
                Render,
                write_layers
                    .in_set(RenderSystems::PrepareAssets)
                    .after(prepare_assets::<GpuImage>),
            );
    }
    let mut painting = app.world_mut().resource_mut::<Painting>();
    painting.blank.extend(surfaces);
    true
}

fn paint(mut painting: ResMut<Painting>, status: Option<Res<GlobeRenderStatus>>) {
    let loading = status.is_some_and(|status| {
        !matches!(
            *status,
            GlobeRenderStatus::Interactive { .. } | GlobeRenderStatus::Failed(_)
        )
    });
    let started = Instant::now();
    while let Some(next) = painting.blank.pop() {
        painting.painted.extend(next.paint());
        if !loading || started.elapsed() >= BEHIND_LOADING {
            break;
        }
    }
    if painting.blank.is_empty() {
        debug!("the shared textures are painted");
    }
}

fn take_layers(mut main: ResMut<MainWorld>, mut waiting: ResMut<LayersToWrite>) {
    if let Some(mut painting) = main.get_resource_mut::<Painting>()
        && !painting.painted.is_empty()
    {
        waiting.0.append(&mut painting.painted);
    }
}

fn write_layers(
    mut waiting: ResMut<LayersToWrite>,
    images: Res<RenderAssets<GpuImage>>,
    queue: Res<RenderQueue>,
) {
    waiting.0.retain(|layer| {
        let Some(array) = images.get(layer.image) else {
            return true;
        };
        for (level, texels) in layer.mips.iter().enumerate() {
            let side = TEXTURE_PX >> level;
            queue.write_texture(
                TexelCopyTextureInfo {
                    texture: &array.texture,
                    mip_level: level as u32,
                    origin: Origin3d {
                        x: 0,
                        y: 0,
                        z: layer.index,
                    },
                    aspect: TextureAspect::All,
                },
                texels.as_flattened(),
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * side),
                    rows_per_image: Some(side),
                },
                Extent3d {
                    width: side,
                    height: side,
                    depth_or_array_layers: 1,
                },
            );
        }
        false
    });
}

#[cfg(test)]
mod tests {
    use super::super::{kit_texture_arrays, natural_texture_array};
    use super::*;

    /// Put together, the layers are the arrays that an app with threads makes at once.
    #[test]
    fn the_layers_painted_later_are_those_of_the_whole_arrays() {
        let (colour, normal) = kit_texture_arrays();
        let natural = natural_texture_array();
        let blanks = Natural::ALL
            .map(Blank::Natural)
            .into_iter()
            .chain(Surface::ALL.map(Blank::Kit));
        let mut left = 2 * (Natural::ALL.len() + Surface::ALL.len());
        for layer in blanks.flat_map(Blank::paint) {
            let whole = [
                (KIT_COLOUR_TEXTURES, &colour),
                (KIT_NORMAL_TEXTURES, &normal),
                (NATURAL_TEXTURES, &natural),
            ]
            .into_iter()
            .find(|(handle, _)| handle.id() == layer.image)
            .unwrap()
            .1
            .data
            .as_ref()
            .unwrap();
            let bytes = timefly_texgen::layer_bytes();
            let at = layer.index as usize * bytes;
            assert!(
                layer
                    .mips
                    .iter()
                    .flatten()
                    .flatten()
                    .eq(&whole[at..at + bytes])
            );
            left -= 1;
        }
        assert_eq!(left, 0);
    }

    #[test]
    fn many_are_painted_behind_the_loading_screen_and_one_a_frame_after_it() {
        let mut world = World::new();
        let blank = vec![Blank::Natural(Natural::Soil); 2];
        world.insert_resource(Painting {
            blank: blank.clone(),
            painted: Vec::new(),
        });
        world.insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 });
        world.run_system_cached(paint).unwrap();
        let painting = world.resource::<Painting>();
        assert_eq!((painting.blank.len(), painting.painted.len()), (1, 2));
    }
}
