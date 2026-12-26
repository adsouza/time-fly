//! The splash image behind "Preparing graphics..." on native builds.
//!
//! While the GPU warms up ([`GlobeRenderStatus::WaitingForGraphics`] and
//! [`GlobeRenderStatus::PreparingGpu`]), the status overlay ([`super::status`]) shows the
//! project's social preview art (`.github/social-preview.jpg`, saved again at JPEG quality 85 as
//! `images/splash.jpg`) above the status panel. It is sized like the web page's start-up image
//! (`packaging/web/index.html`): as large as fits in a box at most 960 px wide (less the 24 px
//! padding each side) and at most 544 px or 63% of the window tall.
//!
//! The JPEG is embedded with `include_bytes!` and decoded into `Assets<Image>` at startup, so it
//! is there before the first frame and needs no asset loader or file next to the binary. Once
//! the globe is interactive the image is removed from `Assets<Image>`, which frees its texture.
//!
//! Native only: the web page draws its own startup screen (`web_startup.js`), and the wasm
//! build is spared the image bytes and the JPEG decoder.

use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;

use super::status::StatusOverlay;
use crate::scene::GlobeRenderStatus;

/// The splash JPEG.
pub const SPLASH_JPG: &[u8] = include_bytes!("../../../timefly/images/splash.jpg");
/// The splash's size in pixels (the social preview's).
pub const SPLASH_SIZE: UVec2 = UVec2::new(1280, 640);

const SPLASH: Handle<Image> = uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6b01");

/// The web page's padding around its start-up screen (px).
const PADDING_PX: f32 = 24.0;
/// The web page's largest image box (px): `min(100%, 60rem)` by `min(63vh, 34rem)`.
const MAX_BOX_PX: Vec2 = Vec2::new(960.0, 544.0);
/// The share of the window's height the image box may take (`63vh`).
const MAX_BOX_HEIGHT_SHARE: f32 = 0.63;

/// The splash image's node, the status overlay's first child (under the panel).
#[derive(Component)]
pub struct SplashImage;

/// Whether the splash shows for this status: while "Preparing graphics..." does.
pub fn shows_splash(status: &GlobeRenderStatus) -> bool {
    matches!(
        status,
        GlobeRenderStatus::WaitingForGraphics | GlobeRenderStatus::PreparingGpu
    )
}

/// The splash's size (logical px) in a window of `window` logical px: as large as fits in the
/// web page's image box with the image's aspect ratio.
pub fn fit_splash(window: Vec2) -> Vec2 {
    let bounds = Vec2::new(
        (window.x - 2.0 * PADDING_PX).min(MAX_BOX_PX.x),
        (window.y * MAX_BOX_HEIGHT_SHARE).min(MAX_BOX_PX.y),
    )
    .max(Vec2::ZERO);
    let aspect = SPLASH_SIZE.x as f32 / SPLASH_SIZE.y as f32;
    if bounds.x > bounds.y * aspect {
        Vec2::new(bounds.y * aspect, bounds.y)
    } else {
        Vec2::new(bounds.x, bounds.x / aspect)
    }
}

/// Decodes the embedded JPEG.
pub fn decode_splash() -> Result<Image, bevy::image::TextureError> {
    Image::from_buffer(
        SPLASH_JPG,
        ImageType::Extension("jpg"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        // The UI only draws it, so the CPU copy goes once it is on the GPU.
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// The splash node, hidden until [`shows_splash`].
pub(super) fn splash_node() -> impl Bundle {
    (
        Name::new("Splash"),
        SplashImage,
        Node {
            display: Display::None,
            flex_shrink: 0.0,
            ..default()
        },
        ImageNode::new(SPLASH).with_mode(NodeImageMode::Stretch),
    )
}

/// Added by [`super::StatusUiPlugin`] on native builds.
pub(super) struct SplashPlugin;

impl Plugin for SplashPlugin {
    #[tracing::instrument(name = "SplashPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, insert_splash).add_systems(
            PostUpdate,
            (show_splash, fit_splash_node)
                .chain()
                .after(super::status::ShowStatus)
                .before(bevy::ui::UiSystems::Prepare),
        );
    }
}

/// Puts the decoded splash in `Assets<Image>` (absent in headless apps without the image plugin).
fn insert_splash(images: Option<ResMut<Assets<Image>>>) {
    let Some(mut images) = images else {
        return;
    };
    match decode_splash() {
        Ok(image) => {
            if let Err(error) = images.insert(SPLASH.id(), image) {
                warn!("the splash image could not be stored: {error}");
            }
        }
        Err(error) => warn!("the splash image could not be decoded: {error}"),
    }
}

/// Shows the splash while the status calls for it, and frees the image once the globe is
/// interactive.
fn show_splash(
    status: Res<GlobeRenderStatus>,
    images: Option<ResMut<Assets<Image>>>,
    mut splashes: Query<&mut Node, With<SplashImage>>,
) {
    if !status.is_changed() {
        return;
    }
    let shown = shows_splash(&status);
    for mut node in &mut splashes {
        node.display = if shown { Display::Flex } else { Display::None };
    }
    if matches!(*status, GlobeRenderStatus::Interactive { .. })
        && let Some(mut images) = images
    {
        images.remove(SPLASH.id());
    }
}

/// Sizes the splash to fit the overlay (as laid out last frame).
fn fit_splash_node(
    overlays: Query<&ComputedNode, With<StatusOverlay>>,
    mut splashes: Query<&mut Node, With<SplashImage>>,
) {
    let Ok(overlay) = overlays.single() else {
        return;
    };
    let size = fit_splash(overlay.size() * overlay.inverse_scale_factor());
    for mut node in &mut splashes {
        if node.display == Display::None {
            continue;
        }
        let size = (px(size.x), px(size.y));
        if (node.width, node.height) != size {
            (node.width, node.height) = size;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::StatusUiPlugin;

    #[test]
    fn the_embedded_splash_decodes_at_its_stated_size() {
        let image = decode_splash().unwrap();
        assert_eq!(image.size(), SPLASH_SIZE);
    }

    #[test]
    fn the_splash_shows_only_while_graphics_prepare() {
        let shown = |s: GlobeRenderStatus| shows_splash(&s);
        assert!(shown(GlobeRenderStatus::WaitingForGraphics));
        assert!(shown(GlobeRenderStatus::PreparingGpu));
        assert!(!shown(GlobeRenderStatus::LoadingData));
        assert!(!shown(GlobeRenderStatus::SettingUpScene));
        assert!(!shown(GlobeRenderStatus::Interactive { first_frame: 1 }));
        assert!(!shown(GlobeRenderStatus::Failed("no adapter".into())));
    }

    /// The web page's sizes: `min(100%, 60rem)` by `min(63vh, 34rem)` inside 24 px of padding,
    /// with the 2:1 image contained.
    #[test]
    fn the_splash_fits_the_web_pages_image_box() {
        // A large window: the 960 px cap.
        assert_eq!(
            fit_splash(Vec2::new(1920.0, 1080.0)),
            Vec2::new(960.0, 480.0)
        );
        // A short window: 63% of its height.
        assert_eq!(
            fit_splash(Vec2::new(1600.0, 500.0)),
            Vec2::new(630.0, 315.0)
        );
        // A narrow window: its width less the padding.
        assert_eq!(fit_splash(Vec2::new(448.0, 900.0)), Vec2::new(400.0, 200.0));
        // Before the first layout (a zero-sized overlay) the splash is empty, not negative.
        assert_eq!(fit_splash(Vec2::ZERO), Vec2::ZERO);
    }

    /// The overlay shows the splash with "Preparing graphics..." only, and frees the image when
    /// the globe is interactive.
    #[test]
    fn the_overlay_shows_the_splash_while_graphics_prepare() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .add_plugins(StatusUiPlugin);
        let state = |app: &mut App| {
            let world = app.world_mut();
            let splash = world
                .query_filtered::<&Node, With<SplashImage>>()
                .single(world)
                .unwrap()
                .display;
            let stored = world.resource::<Assets<Image>>().contains(SPLASH.id());
            (splash != Display::None, stored)
        };

        app.update();
        assert_eq!(state(&mut app), (false, true));
        for status in [
            GlobeRenderStatus::WaitingForGraphics,
            GlobeRenderStatus::PreparingGpu,
        ] {
            *app.world_mut().resource_mut::<GlobeRenderStatus>() = status;
            app.update();
            assert_eq!(state(&mut app), (true, true));
        }
        *app.world_mut().resource_mut::<GlobeRenderStatus>() =
            GlobeRenderStatus::Interactive { first_frame: 3 };
        app.update();
        assert_eq!(state(&mut app), (false, false));
    }
}
