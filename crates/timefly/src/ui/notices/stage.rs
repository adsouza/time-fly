//! Where the long hold's pictures (a dive's or time step's hourglass, late water's faucet) are
//! drawn: into an image of their own, which the 3D view lays over its cloud and under the fly
//! ([`CloudPicture`]). As plain UI nodes they would hide the fly, which flies in the middle of
//! the view (owner's ask, 2026-12-24). The line's column keeps an empty frame, so the picture is
//! laid out with its caption as before.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{CameraUpdateSystems, RenderTarget};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::ui::{ComputedUiRenderTargetInfo, UiSystems};
use timefly_core::deep_time::YearsBp;

use super::{NavigationNotices, ReconstructionMotion, faucet, show_node, time_glass};
use crate::cloud::picture::{CloudPicture, Tour};

/// The pictures' side (logical px).
const SIDE_PX: f32 = 240.0;
/// The stage camera's layer: nothing is on it (it draws only the pictures' UI).
const STAGE_LAYER: usize = 9;
/// It draws before the worlds do, which show its image.
const STAGE_CAMERA_ORDER: isize = -9;

/// The line's column: the caption over its picture's frame.
#[derive(Component)]
pub(super) struct DiveColumn;

/// The room a picture takes under its caption.
#[derive(Component)]
pub(super) struct PictureFrame;

/// The camera that draws the pictures into their image.
#[derive(Component)]
pub(super) struct StageCamera;

/// The frame in the caption's column.
pub(super) fn frame() -> impl Bundle {
    (
        Name::new("Picture frame"),
        PictureFrame,
        Node {
            display: Display::None,
            width: px(SIDE_PX),
            height: px(SIDE_PX),
            max_width: Val::VMin(48.0),
            max_height: Val::VMin(48.0),
            ..default()
        },
        Pickable::IGNORE,
    )
}

/// A picture's own node, which fills the stage; hidden until its hold.
pub(super) fn picture_node() -> Node {
    Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    }
}

/// Spawns the stage the pictures are children of, on its own camera where images exist
/// (headless tests have none).
pub(super) fn spawn<'a>(
    commands: &'a mut Commands,
    images: Option<&mut Assets<Image>>,
) -> EntityCommands<'a> {
    let camera = images.map(|images| {
        commands
            .spawn((
                Name::new("Picture camera"),
                StageCamera,
                // A 3D camera, single-sampled and with no tone mapping, for the pipelines the
                // game already has (as the region's stretch camera, `terrain::render_scale`).
                Camera3d::default(),
                Camera {
                    order: STAGE_CAMERA_ORDER,
                    is_active: false,
                    clear_color: ClearColorConfig::Custom(Color::NONE),
                    ..default()
                },
                RenderTarget::Image(images.add(stage_image(UVec2::ONE)).into()),
                Msaa::Off,
                Tonemapping::None,
                DebandDither::Disabled,
                RenderLayers::layer(STAGE_LAYER),
            ))
            .id()
    });
    let mut stage = commands.spawn((
        Name::new("Picture stage"),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        Pickable::IGNORE,
    ));
    if let Some(camera) = camera {
        stage.insert(UiTargetCamera(camera));
    }
    stage
}

/// A clear image to draw a picture of `size` into.
fn stage_image(size: UVec2) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage |= TextureUsages::RENDER_ATTACHMENT;
    image.sampler = ImageSampler::linear();
    image
}

/// Gives the caption and its picture room to centre together above the flight controls.
pub(super) fn make_room(
    notices: Res<NavigationNotices>,
    mut column: Single<&mut Node, (With<DiveColumn>, Without<PictureFrame>)>,
    mut frame: Single<&mut Node, (With<PictureFrame>, Without<DiveColumn>)>,
) {
    let pictured = time_glass::shown(&notices).is_some() || faucet::shown(&notices);
    show_node(&mut frame, pictured);
    let bounds = if pictured {
        (px(0), percent(12))
    } else {
        (percent(40), Val::Auto)
    };
    if (column.top, column.bottom) != bounds {
        (column.top, column.bottom) = bounds;
    }
}

/// The age a dive's hold descends into, or a resumed flight's whose region is late: the fly
/// circles the hourglass for these.
pub(super) fn dive_shown(notices: &NavigationNotices) -> Option<YearsBp> {
    let dives = notices.motion == ReconstructionMotion::Dive;
    notices.age.filter(|_| dives).or(notices.resume_held)
}

/// Where the picture goes, in shares of the view, and its size in pixels: where the frame was
/// laid out, and with `to_foot` on down to the foot of the view. `None` while the frame takes
/// no room.
fn framed(
    node: &ComputedNode,
    at: &UiGlobalTransform,
    target: &ComputedUiRenderTargetInfo,
    to_foot: bool,
) -> Option<(Rect, UVec2)> {
    let view = target.physical_size().as_vec2();
    let mut area = Rect::from_center_size(at.translation, node.size());
    if area.size().min_element() < 1.0 || view.min_element() < 1.0 {
        return None;
    }
    if to_foot {
        area.max.y = area.max.y.max(view.y);
    }
    let share = Rect::from_corners(area.min / view, area.max / view);
    Some((share, area.size().round().as_uvec2()))
}

/// What the fly does round the picture that shows.
fn tour(notices: &NavigationNotices, faucet: &faucet::Faucet) -> Tour {
    if dive_shown(notices).is_some() {
        Tour::Glass
    } else if faucet::shown(notices) {
        Tour::Water {
            elapsed_s: faucet.elapsed_s(),
        }
    } else {
        Tour::None
    }
}

/// Draws the stage at the frame's size while a picture shows, and hands its image to the 3D view
/// to lay where the frame is. It reads the last frame's layout.
fn show_stage(
    notices: Res<NavigationNotices>,
    frame: Single<
        (
            &Node,
            &ComputedNode,
            &UiGlobalTransform,
            &ComputedUiRenderTargetInfo,
        ),
        With<PictureFrame>,
    >,
    faucet: Single<&faucet::Faucet>,
    mut stage: Single<(&mut Camera, &mut RenderTarget, &mut Projection), With<StageCamera>>,
    mut picture: ResMut<CloudPicture>,
    mut images: ResMut<Assets<Image>>,
) {
    let (node, computed, at, target) = *frame;
    let framed = framed(computed, at, target, faucet::shown(&notices))
        .filter(|_| node.display != Display::None);
    let (camera, stage_target, projection) = &mut *stage;
    if camera.is_active != framed.is_some() {
        camera.is_active = framed.is_some();
    }
    let Some((area, size)) = framed else {
        picture.set_if_neq(CloudPicture::default());
        return;
    };
    let drawn = stage_target.as_image().cloned();
    let fits = |image: &Handle<Image>| images.get(image).is_some_and(|i| i.size() == size);
    let image = drawn.clone().filter(fits).unwrap_or_else(|| {
        let image = images.add(stage_image(size));
        **stage_target = RenderTarget::Image(image.clone().into());
        // `camera_system` reads a new target only with a changed projection (Bevy 0.20.1).
        projection.set_changed();
        if let Some(old) = drawn {
            images.remove(old.id());
        }
        image
    });
    picture.set_if_neq(CloudPicture {
        image: Some(image),
        area,
        tour: tour(&notices, &faucet),
    });
}

/// Adds [`show_stage`], where there is a renderer.
pub(super) fn add_stage(app: &mut App) {
    app.init_resource::<CloudPicture>().add_systems(
        PostUpdate,
        show_stage
            .before(CameraUpdateSystems)
            .before(UiSystems::Prepare)
            .before(crate::cloud::CloudSystems),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::notices::NavNoticeUiPlugin;
    use timefly_core::deep_time::YearsBp;

    #[test]
    fn a_picture_lies_over_its_frame_and_the_faucets_reaches_the_foot_of_the_view() {
        use bevy::camera::RenderTargetInfo;

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            TransformPlugin,
            AssetPlugin::default(),
            bevy::image::ImagePlugin::default(),
            bevy::text::TextPlugin,
            bevy::input::InputPlugin,
            WindowPlugin::default(),
            bevy::ui::UiPlugin,
            bevy::picking::DefaultPickingPlugins,
            crate::scene::fonts::UiFontsPlugin,
            NavNoticeUiPlugin,
        ))
        .init_asset::<bevy::image::TextureAtlasLayout>();
        add_stage(&mut app);
        let hold = |motion| NavigationNotices {
            age: Some(YearsBp(0.0)),
            motion,
            ..default()
        };
        app.world_mut().spawn((
            Camera {
                computed: bevy::camera::ComputedCameraValues {
                    target_info: Some(RenderTargetInfo {
                        physical_size: UVec2::new(780, 1688),
                        scale_factor: 2.0,
                    }),
                    ..default()
                },
                ..default()
            },
            Camera2d,
            IsDefaultUiCamera,
        ));
        let settle = |app: &mut App, notices: NavigationNotices| {
            app.insert_resource(notices);
            for _ in 0..4 {
                app.update();
            }
            let world = app.world_mut();
            let picture = world.resource::<CloudPicture>().clone();
            let (camera, target) = world
                .query_filtered::<(&Camera, &RenderTarget), With<StageCamera>>()
                .single(world)
                .unwrap();
            if let Some(image) = &picture.image {
                assert_eq!(target.as_image(), Some(image));
            }
            assert_eq!(camera.is_active, picture.image.is_some());
            let size = picture.image.as_ref().map(|image| {
                let images = world.resource::<Assets<Image>>();
                images.get(image).unwrap().size()
            });
            (picture.area, size)
        };

        let (glass, size) = settle(&mut app, hold(ReconstructionMotion::Dive));
        // 48 % of the phone's 390 points across, at two pixels a point.
        let size = size.expect("a picture");
        assert!(size.x == size.y && (374..=375).contains(&size.x), "{size}");
        assert!((glass.center().x - 0.5).abs() < 0.002 && glass.max.y < 0.88);

        let (faucet, size) = settle(&mut app, hold(ReconstructionMotion::LateWater));
        // Its shorter caption leaves it a little higher.
        assert_eq!((faucet.min.x, faucet.max.x), (glass.min.x, glass.max.x));
        assert!((glass.min.y - faucet.min.y).abs() < 0.05);
        assert!((faucet.max.y - 1.0).abs() < 1e-6);
        assert!(size.unwrap().y > 2 * size.unwrap().x);

        // A hop's line has no picture.
        let hop = settle(&mut app, hold(ReconstructionMotion::Hop));
        assert_eq!(hop, (Rect::default(), None));
        assert_eq!(settle(&mut app, NavigationNotices::default()).1, None);
    }
}
