//! The patterns of the surfaces inside buildings (boards, tiles, cloth and so on). Each is made
//! once, for the first room that has it, and then shared. What is on television is drawn anew
//! while a set is in view.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use timefly_homes::broadcast::Programme;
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
            let drawn = || {
                let on_air = Programme::on(surface).map(first_picture);
                on_air.or(texture.map(image)).map(|i| images.add(i))
            };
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

/// A mesh that shows what is on television.
#[derive(Component)]
pub(super) struct TvPicture(pub Programme);

/// Draws the next picture of each programme that a set in view shows.
pub(super) fn broadcast(
    time: Res<Time>,
    patterns: Res<Patterns>,
    mut images: ResMut<Assets<Image>>,
    sets: Query<(&TvPicture, &ViewVisibility)>,
    mut shown: Local<[Option<u32>; Programme::ALL.len()]>,
) {
    for (programme, shown) in Programme::ALL.into_iter().zip(&mut *shown) {
        let in_view = |(set, seen): (&TvPicture, &ViewVisibility)| set.0 == programme && seen.get();
        let next = (time.elapsed_secs_wrapped() * programme.rate_hz()) as u32;
        if *shown == Some(next) || !sets.iter().any(in_view) {
            continue;
        }
        let Some(Some(handle)) = patterns.0.get(&Surface::OnAir(programme)) else {
            continue;
        };
        // The texture is written over where it is, so what is painted with it needs no change.
        if let Some(mut image) = images.get_mut(handle) {
            image.data = Some(programme.picture(next as f32 / programme.rate_hz()));
            *shown = Some(next);
        }
    }
}

/// The picture a programme starts with.
fn first_picture(programme: Programme) -> Image {
    let [width, height] = programme.size();
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        programme.picture(0.0),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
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
        anisotropy_clamp: if cfg!(all(feature = "webgl", target_arch = "wasm32")) {
            if timefly_shell::region::worker::on_mobile() {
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

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    /// A programme goes on while a set that shows it is in view, and only then.
    #[test]
    fn a_set_in_view_shows_the_next_picture() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_resource::<Patterns>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .add_systems(Update, broadcast);
        let pong = Surface::OnAir(Programme::Pong);
        let handle = app
            .world_mut()
            .resource_scope(|world, mut p: Mut<Patterns>| {
                p.add(
                    &mut world.resource_mut::<Assets<Image>>(),
                    vec![(pong, None)],
                );
                p.0[&pong].clone().unwrap()
            });
        let shown = |app: &App| {
            let images = app.world().resource::<Assets<Image>>();
            images.get(&handle).unwrap().data.clone().unwrap()
        };
        let first = shown(&app);
        let set = TvPicture(Programme::Pong);
        let set = app.world_mut().spawn((set, ViewVisibility::HIDDEN)).id();
        for _ in 0..30 {
            app.update();
        }
        assert_eq!(shown(&app), first);
        app.world_mut()
            .entity_mut(set)
            .insert(ViewVisibility::VISIBLE);
        app.update();
        let next = shown(&app);
        assert_ne!(next, first);
        app.update();
        assert_ne!(shown(&app), next);
    }
}
