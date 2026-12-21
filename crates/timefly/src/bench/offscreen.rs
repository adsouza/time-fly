//! `--offscreen` (native only): the game draws into an image instead of its window, which opens
//! hidden as for the capture tours ([`crate::args::LaunchArgs::background`]). A bench then
//! measures real frames while the screen is locked or the window is covered: macOS draws no
//! window then, and a globe bench run in a window on a locked Mac timed no main pass at all (Plan
//! B step 6, 2026-12-14). Nothing is presented, so the frames are never paced by the display.
//!
//! Every camera aimed at the primary window is aimed at the image instead, which has the
//! window's physical size and format class (8-bit sRGB), so the passes cost what they would on
//! screen.
//!
//! **Frames in flight.** On screen, acquiring the window's surface holds the CPU back once
//! the GPU is a few frames behind. With no surface nothing does: the first offscreen run
//! (2026-12-14) queued frames until memory peaked at 4.1 GB, and the GPU timer's readback ring
//! never freed a slot, so no frame was timed. [`pace_offscreen_frames`] stands in for the
//! surface: after each submit it waits for the frame before, so at most
//! [`FRAMES_IN_FLIGHT`] frames are queued, as with a double-buffered swap chain.

use std::collections::VecDeque;
use std::time::Duration;

use bevy::camera::{CameraUpdateSystems, ImageRenderTarget, RenderTarget};
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::render_resource::TextureFormat;
use bevy::render::renderer::{RenderDevice, RenderGraph, RenderGraphSystems, RenderQueue};
use bevy::window::{PrimaryWindow, WindowRef};

/// The most frames submitted and not yet finished on the GPU (see the module docs).
pub const FRAMES_IN_FLIGHT: usize = 2;
/// The longest a frame waits for the one before it; past that the bench goes on rather than
/// hang on a lost device.
const FRAME_WAIT: Duration = Duration::from_secs(5);

/// Draws the primary window's cameras into an offscreen image ([`OffscreenTarget`]).
pub struct OffscreenPlugin;

impl Plugin for OffscreenPlugin {
    #[tracing::instrument(name = "OffscreenPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<OffscreenTarget>().add_systems(
            PostUpdate,
            aim_window_cameras_offscreen.before(CameraUpdateSystems),
        );
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.add_systems(
                RenderGraph,
                pace_offscreen_frames
                    .in_set(RenderGraphSystems::Finish)
                    .after(RenderGraphSystems::Submit),
            );
        }
    }
}

/// After the frame's submit: marks where its work ends in the queue, then waits until at most
/// [`FRAMES_IN_FLIGHT`] frames are unfinished.
fn pace_offscreen_frames(
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    mut submitted: Local<VecDeque<wgpu::SubmissionIndex>>,
) {
    // An empty submit is ordered after the frame's own, so its index marks the frame's end.
    submitted.push_back(queue.submit(std::iter::empty()));
    while let Some(oldest) = submitted
        .len()
        .checked_sub(FRAMES_IN_FLIGHT)
        .filter(|&over| over > 0)
        .and_then(|_| submitted.pop_front())
    {
        let _ = device.poll(wgpu::PollType::Wait {
            submission_index: Some(oldest),
            timeout: Some(FRAME_WAIT),
        });
    }
}

/// The image the window's cameras draw into, and its size.
#[derive(Resource, Default)]
pub struct OffscreenTarget {
    pub image: Option<Handle<Image>>,
    pub size: UVec2,
}

/// The image at `size`: a render target of the format the window's surface would have.
fn offscreen_image(size: UVec2) -> Image {
    Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None)
}

/// Whether `target` is the primary window (`primary` its entity) or the image `old` the window's
/// cameras drew into before a resize.
fn aimed_at_window(target: &RenderTarget, primary: Entity, old: Option<AssetId<Image>>) -> bool {
    match target {
        RenderTarget::Window(WindowRef::Primary) => true,
        RenderTarget::Window(WindowRef::Entity(e)) => *e == primary,
        RenderTarget::Image(i) => Some(i.handle.id()) == old,
        RenderTarget::TextureView(_) | RenderTarget::None { .. } => false,
    }
}

fn aim_window_cameras_offscreen(
    mut offscreen: ResMut<OffscreenTarget>,
    windows: Query<(Entity, &Window), With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
    mut cameras: Query<&mut RenderTarget, With<Camera>>,
) {
    let Ok((primary, window)) = windows.single() else {
        return;
    };
    let size = window.physical_size().max(UVec2::ONE);
    let mut old = None;
    if offscreen.image.is_none() || offscreen.size != size {
        let image = images.add(offscreen_image(size));
        old = offscreen.image.replace(image).map(|h| h.id());
        offscreen.size = size;
    }
    let Some(image) = offscreen.image.clone() else {
        return;
    };
    for mut target in &mut cameras {
        if aimed_at_window(&target, primary, old) {
            *target = RenderTarget::Image(ImageRenderTarget::from(image.clone()));
        }
    }
    if let Some(old) = old {
        images.remove(old);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_cameras_and_the_previous_image_are_aimed_offscreen() {
        let primary = Entity::from_raw_u32(7).unwrap();
        let other = Entity::from_raw_u32(8).unwrap();
        let mut images = Assets::<Image>::default();
        let before = images.add(offscreen_image(UVec2::new(4, 4)));
        let unrelated = images.add(offscreen_image(UVec2::new(4, 4)));
        let old = Some(before.id());
        assert!(aimed_at_window(
            &RenderTarget::Window(WindowRef::Primary),
            primary,
            None
        ));
        assert!(aimed_at_window(
            &RenderTarget::Window(WindowRef::Entity(primary)),
            primary,
            None
        ));
        assert!(!aimed_at_window(
            &RenderTarget::Window(WindowRef::Entity(other)),
            primary,
            None
        ));
        assert!(aimed_at_window(
            &RenderTarget::Image(before.clone().into()),
            primary,
            old
        ));
        // The globe's bridge cameras keep their own images.
        assert!(!aimed_at_window(
            &RenderTarget::Image(unrelated.into()),
            primary,
            old
        ));
    }

    #[test]
    fn the_image_has_the_window_size_and_can_be_drawn_into() {
        let image = offscreen_image(UVec2::new(1280, 720));
        assert_eq!(image.size(), UVec2::new(1280, 720));
        assert!(
            image
                .texture_descriptor
                .usage
                .contains(bevy::render::render_resource::TextureUsages::RENDER_ATTACHMENT)
        );
    }
}
