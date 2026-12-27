//! What the web's WebGL2 build works around in Bevy and wgpu (`gpu_table` has its storage buffers).

use std::ops::Range;

use bevy::camera::visibility::{RenderLayers, VisibilityRange, VisibilitySystems};
use bevy::core_pipeline::prepass::DepthPrepass;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use bevy::render::mesh::RenderMesh;
use bevy::render::render_asset::{ExtractedAssets, prepare_assets};
use bevy::render::render_resource::{TextureDimension, TextureViewDimension};
use bevy::render::texture::GpuImage;
use bevy::render::{Render, RenderApp, RenderSystems};

pub struct WebGlPlugin;

impl Plugin for WebGlPlugin {
    #[tracing::instrument(name = "WebGlPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            leave_one_sun.before(VisibilitySystems::VisibilityPropagate),
        )
        // After everything that spawns: a crossfade drawn for one frame is enough to fail.
        .add_systems(Last, drop_crossfades);
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.add_systems(
                Render,
                (
                    tell_arrays_from_cubes
                        .in_set(RenderSystems::PrepareAssets)
                        .before(prepare_assets::<GpuImage>),
                    share_metadata.before(RenderSystems::PrepareAssets),
                    keep_no_prepass_depth
                        .after(RenderSystems::Queue)
                        .before(RenderSystems::Prepare),
                ),
            );
        }
    }
}

fn tell_arrays_from_cubes(mut images: ResMut<ExtractedAssets<GpuImage>>) {
    for (_, image) in &mut images.extracted {
        pad_array(image);
    }
}

/// Gives an array one more layer where wgpu wouldn't take it for an array: it goes by the layers
/// alone, and takes one for a plain image, and 6, 12, 18... square ones for a cube or an array of
/// cubes, which WebGL2 doesn't have.
fn pad_array(image: &mut Image) {
    let size = &mut image.texture_descriptor.size;
    let layers = size.depth_or_array_layers;
    let view = image
        .texture_view_descriptor
        .as_ref()
        .and_then(|view| view.dimension);
    let mistaken = match layers {
        1 => view == Some(TextureViewDimension::D2Array),
        _ => {
            size.width == size.height
                && layers.is_multiple_of(6)
                && view != Some(TextureViewDimension::Cube)
        }
    };
    if !mistaken || image.texture_descriptor.dimension != TextureDimension::D2 {
        return;
    }
    size.depth_or_array_layers += 1;
    if let Some(data) = &mut image.data {
        data.extend_from_within(..data.len() / layers as usize);
    }
}

fn share_metadata(mut meshes: ResMut<ExtractedAssets<RenderMesh>>) {
    for (_, mesh) in &mut meshes.extracted {
        drop_metadata(mesh);
    }
}

/// Takes the bounds off a mesh on its way to the GPU, so it shares Bevy's fallback metadata.
///
/// Bevy keeps a mesh's bounds on the GPU to unpack compressed vertices. WebGL2 has no storage
/// buffers to pack those in, so each mesh gets a buffer of its own, and Bevy makes three bind
/// groups for every such buffer in every frame, drawn or not: half the globe's frame on a slow
/// processor (2026-12-24). The shaders read them for compressed vertices alone. The main world's
/// mesh keeps its bounds for culling, and Bevy works out the centre it sorts by from the positions.
fn drop_metadata(mesh: &mut Mesh) {
    let packed = mesh.final_uv_ranges.iter().any(Option::is_some)
        || !matches!(
            mesh.try_attribute(Mesh::ATTRIBUTE_POSITION),
            Ok(VertexAttributeValues::Float32x3(_))
        );
    if !packed {
        mesh.final_aabb = None;
    }
}

/// Lets a view draw its depth prepass without Bevy's copy of that depth: once the pipelines are
/// chosen and the draws queued, the view no longer asks for one.
///
/// WebGL2 can neither copy a multisampled depth texture nor read one, and Bevy leaves the copy out
/// of the materials' bindings there. The prepass itself draws into the view's own depth.
fn keep_no_prepass_depth(mut commands: Commands, views: Query<Entity, With<DepthPrepass>>) {
    for view in &views {
        commands.entity(view).remove::<DepthPrepass>();
    }
}

/// Makes the levels of detail change at once, halfway through what would be their crossfade. Bevy's
/// pipelines for a crossfade ask WebGL2 for a buffer (`visibility_ranges`) larger than Bevy's own
/// layout has it, and wgpu refuses them.
fn drop_crossfades(mut ranges: Query<&mut VisibilityRange, Changed<VisibilityRange>>) {
    for mut range in &mut ranges {
        if range.is_abrupt() {
            continue;
        }
        let middle = |margin: &Range<f32>| {
            let at = margin.start.midpoint(margin.end);
            at..at
        };
        range.start_margin = middle(&range.start_margin);
        range.end_margin = middle(&range.end_margin);
    }
}

/// Hides every sun but the one of the view drawn last, over the others: the player's. Bevy has room
/// for one directional light with WebGL2, and hands every view the first it finds, whichever view
/// that sun is for.
fn leave_one_sun(
    cameras: Query<(&Camera, Option<&RenderLayers>), With<Camera3d>>,
    mut suns: Query<(Entity, Option<&RenderLayers>, &mut Visibility), With<DirectionalLight>>,
) {
    let everyone = RenderLayers::default();
    let shown = suns
        .iter()
        .filter_map(|(sun, lit, _)| {
            let lit = lit.unwrap_or(&everyone);
            cameras
                .iter()
                .filter(|(camera, seen)| {
                    camera.is_active && seen.unwrap_or(&everyone).intersects(lit)
                })
                .map(|(camera, _)| camera.order)
                .max()
                .map(|order| (order, sun))
        })
        .max()
        .map(|(_, sun)| sun);
    for (sun, _, mut visibility) in &mut suns {
        visibility.set_if_neq(if Some(sun) == shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureFormat, TextureViewDescriptor};

    use super::*;

    #[test]
    fn an_array_wgpu_would_mistake_gets_a_layer_more() {
        let image = |side: [u32; 2], layers: u32| {
            Image::new_fill(
                Extent3d {
                    width: side[0],
                    height: side[1],
                    depth_or_array_layers: layers,
                },
                TextureDimension::D2,
                &[1, 2, 3, 4],
                TextureFormat::Rgba8Unorm,
                RenderAssetUsages::RENDER_WORLD,
            )
        };
        let padded = |mut image: Image| {
            pad_array(&mut image);
            let size = image.texture_descriptor.size;
            let bytes = 4 * size.width * size.height * size.depth_or_array_layers;
            assert_eq!(image.data.unwrap().len(), bytes as usize);
            size.depth_or_array_layers
        };
        assert_eq!(padded(image([4, 4], 12)), 13);
        assert_eq!(padded(image([4, 4], 6)), 7);
        assert_eq!(padded(image([4, 4], 5)), 5);
        assert_eq!(padded(image([4, 4], 1)), 1);
        assert_eq!(padded(image([4, 2], 6)), 6);
        let seen_as = |mut image: Image, dimension| {
            image.texture_view_descriptor = Some(TextureViewDescriptor {
                dimension: Some(dimension),
                ..default()
            });
            image
        };
        let cube = seen_as(image([4, 4], 6), TextureViewDimension::Cube);
        assert_eq!(padded(cube), 6);
        let array = seen_as(image([4, 2], 1), TextureViewDimension::D2Array);
        assert_eq!(padded(array), 2);
    }

    #[test]
    fn only_a_compressed_mesh_keeps_metadata_of_its_own() {
        use bevy::camera::primitives::MeshAabb;

        let mut kept = Mesh::from(Cuboid::new(1.0, 2.0, 3.0));
        kept.translate_by(Vec3::new(4.0, 5.0, 6.0));
        let mut packed = kept.clone();

        let mut sent = kept.take_gpu_data().unwrap();
        assert!(sent.final_aabb.is_some());
        drop_metadata(&mut sent);
        assert!(sent.final_aabb.is_none());
        // What culls the mesh, and what sorts it, stay as they were.
        assert!(kept.final_aabb.is_some());
        assert_eq!(sent.get_aabb().unwrap(), kept.get_aabb().unwrap());

        packed.compress_positions().unwrap();
        assert!(packed.final_aabb.is_some());
        drop_metadata(&mut packed);
        assert!(packed.final_aabb.is_some());
    }

    #[test]
    fn a_view_with_a_prepass_asks_for_no_copy_of_its_depth() {
        let mut world = World::new();
        let view = world.spawn(DepthPrepass).id();
        world.run_system_cached(keep_no_prepass_depth).unwrap();
        assert!(!world.entity(view).contains::<DepthPrepass>());
        assert!(world.get_entity(view).is_ok());
    }

    #[test]
    fn a_crossfade_becomes_a_change_halfway() {
        let mut app = App::new();
        app.add_plugins(WebGlPlugin);
        // As late in the frame as the game spawns anything.
        app.add_systems(
            PostUpdate,
            (|mut commands: Commands| {
                commands.spawn(VisibilityRange {
                    start_margin: 10.0..20.0,
                    end_margin: 30.0..50.0,
                    use_aabb: true,
                });
            })
            .after(VisibilitySystems::CheckVisibility),
        );
        app.update();
        let world = app.world_mut();
        let range = world.query::<&VisibilityRange>().single(world).unwrap();
        assert!(range.is_abrupt() && range.use_aabb);
        assert_eq!(range.start_margin.start, 15.0);
        assert_eq!(range.end_margin.end, 40.0);
    }

    #[test]
    fn the_sun_of_the_view_on_top_is_the_one_shown() {
        let mut app = App::new();
        app.add_systems(Update, leave_one_sun);
        let mut camera = |order, layer| {
            let camera = Camera { order, ..default() };
            let layers = RenderLayers::layer(layer);
            app.world_mut()
                .spawn((Camera3d::default(), camera, layers))
                .id()
        };
        let [globe, region, _warmup] = [camera(0, 0), camera(0, 1), camera(-10, 2)];
        let suns = [0, 1, 2].map(|layer| {
            app.world_mut()
                .spawn((DirectionalLight::default(), RenderLayers::layer(layer)))
                .id()
        });
        let mut shown = |[on, off]: [Entity; 2]| {
            app.world_mut().get_mut::<Camera>(on).unwrap().is_active = true;
            app.world_mut().get_mut::<Camera>(off).unwrap().is_active = false;
            app.update();
            suns.map(|sun| app.world().get(sun) == Some(&Visibility::Inherited))
        };
        assert_eq!(shown([globe, region]), [true, false, false]);
        assert_eq!(shown([region, globe]), [false, true, false]);
    }
}
