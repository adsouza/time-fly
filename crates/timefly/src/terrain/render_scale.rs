//! The region view's dynamic render scale (M4 Task 13d) and the quality ladder it shares with the
//! terrain noise simplification.
//!
//! **What it does.** At a scale `s` < 1 the [`RegionCamera`] draws its 3D scene into an image of
//! `s` × its target's size (its depth prepass and MSAA targets follow, being sized from that
//! image), and the [`RegionStretchCamera`], a camera with no world of its own, draws that image
//! over its whole target as a full-size UI image (bilinear) beneath the rest of the UI, which it
//! carries in the region camera's place. So the HUD, captions and the time slider stay at the
//! target's full resolution. At 1.0 none of that exists: the region camera draws to its target
//! directly, exactly as before. The stretch uses only pipelines the game already has: the UI's
//! (keyed by the view's format, the same 8-bit sRGB), the window blit's and the region camera's
//! tonemapping key (the stretch camera copies it). Every change of size makes a new image and
//! removes the old one; Bevy's texture cache drops the old size's view textures three frames
//! after their last use.
//!
//! **The ladder.** One load signal ([`LadderLoad`]: the GPU frame time where the GPU timer reads
//! one, else the frame time) and one budget ([`FrameBudget`]) drive both adaptive systems, in a
//! fixed order ([`ladder_step`]): going down, the terrain noise simplifies first and the scale
//! drops only once the noise is fully simplified (or pinned); going up, the scale restores to
//! 1.0 first and the noise only then. Each rung's sustain times and hysteresis are its own
//! (`noise_quality`, `timefly_core::render_scale`). A pinned rung (`--noise=`,
//! `--render-scale=`) is skipped: the ladder never changes it, and the other rung still adapts.
//!
//! **Window coordinates.** The scaled image is not the window, so a window position maps into
//! the region camera's viewport by the ratio of their logical sizes ([`window_to_view`]; tap-to-fly).

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{CameraUpdateSystems, RenderTarget};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::ui::UiSystems;
use bevy::window::{Monitor, OnMonitor, PresentMode, PrimaryWindow, WindowRef};
use timefly_core::render_scale::{FrameLoad, RenderScaleController, ScaleChange, ScaleInput};

use super::noise_quality::{NoiseQuality, Switch};
use super::view::REGION_CAMERA_ORDER;
use crate::diagnostics::gpu_time::{GpuFrameMeasured, GpuFrameTime};
use crate::scene::RegionCamera;

/// The stretch camera's layer: nothing is on it (it draws only the UI).
pub const STRETCH_LAYER: usize = 8;
/// The stretch camera draws after the region camera.
pub const STRETCH_CAMERA_ORDER: isize = REGION_CAMERA_ORDER + 1;
/// A GPU reading this recent is the signal; older, the frame time takes over (the GPU timer
/// reads nothing while the GPU is the bottleneck, and nothing at all without timestamps).
pub const GPU_FRESH_SECS: f64 = 0.5;
/// The format of the scaled image: the region camera's main pass format, so its pipelines are
/// the ones the window target uses (`super::warmup::WARMUP_TARGET_FORMAT`).
pub const SCALED_FORMAT: TextureFormat = TextureFormat::Rgba8UnormSrgb;

/// The frame budget both rungs of the ladder key on (ms): 1000 / the target frame rate (60
/// natively, the web's `timefly_core::render_scale::WEB_TARGET_FPS`, or `--target-fps`).
#[derive(Resource, Copy, Clone, Debug, PartialEq)]
pub struct FrameBudget {
    pub ms: f32,
}

impl FrameBudget {
    pub fn for_fps(fps: u32) -> FrameBudget {
        FrameBudget {
            ms: 1000.0 / fps.max(1) as f32,
        }
    }
}

impl Default for FrameBudget {
    fn default() -> Self {
        FrameBudget::for_fps(timefly_core::render_scale::NATIVE_TARGET_FPS)
    }
}

/// The region view's render scale: dynamic, or pinned by `--render-scale=` (web
/// `?render-scale=`) or a bug-shot repro.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct RenderScale {
    controller: RenderScaleController,
}

impl RenderScale {
    /// Pinned at `pin` (clamped to `[RENDER_SCALE_PIN_MIN, 1]`), or dynamic.
    pub fn new(pin: Option<f32>) -> RenderScale {
        RenderScale {
            controller: match pin {
                Some(scale) => RenderScaleController::pinned(scale),
                None => RenderScaleController::dynamic(),
            },
        }
    }

    /// A dynamic scale that starts at `scale` (the step at or above it).
    #[cfg(test)]
    pub(crate) fn dynamic_at(scale: f32) -> RenderScale {
        RenderScale {
            controller: RenderScaleController::dynamic_at(scale),
        }
    }

    /// The scale now: 1.0 draws the region straight to its target.
    pub fn scale(&self) -> f32 {
        self.controller.scale()
    }

    pub fn is_pinned(&self) -> bool {
        self.controller.pin().is_some()
    }

    /// The state in words, for reports: `dynamic` or `pinned at 0.75`.
    pub fn label(&self) -> String {
        match self.controller.pin() {
            None => "dynamic".to_string(),
            Some(s) => format!("pinned at {s:.2}"),
        }
    }

    /// Whether the noise may come back: the scale is at 1.0, or pinned (not in the ladder).
    pub fn at_top(&self) -> bool {
        self.controller.at_top()
    }

    pub(crate) fn reset(&mut self) {
        self.controller.reset();
    }

    pub(crate) fn advance(&mut self, input: ScaleInput) -> Option<ScaleChange> {
        self.controller.advance(input)
    }
}

/// What a run's frames saw of the render scale: its lowest, median and highest value and how
/// many times it changed. The first frame sets the baseline, so a pinned run counts no switch.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScaleTally {
    scales: Vec<f32>,
    switches: u32,
}

impl ScaleTally {
    pub fn record(&mut self, scale: f32) {
        if self.scales.last().is_some_and(|last| *last != scale) {
            self.switches += 1;
        }
        self.scales.push(scale);
    }

    pub fn frames(&self) -> usize {
        self.scales.len()
    }

    /// The lowest, median (the lower middle of an even count) and highest scale, if any frame
    /// was recorded.
    pub fn min_median_max(&self) -> Option<(f32, f32, f32)> {
        let mut sorted = self.scales.clone();
        sorted.sort_by(f32::total_cmp);
        let (first, last) = (*sorted.first()?, *sorted.last()?);
        Some((first, sorted[(sorted.len() - 1) / 2], last))
    }

    pub fn switches(&self) -> u32 {
        self.switches
    }

    /// `min 0.75, median 0.80, max 1.00, 2 switches` (`no frames` with none).
    pub fn summary(&self) -> String {
        match self.min_median_max() {
            Some((min, median, max)) => format!(
                "min {min:.2}, median {median:.2}, max {max:.2}, {} switches",
                self.switches
            ),
            None => "no frames".to_string(),
        }
    }
}

/// This frame's load for the ladder ([`measure_frame_load`]).
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct LadderLoad {
    /// The frame's real time step (s).
    pub dt_s: f32,
    /// The frame's load, if one was read.
    pub load: Option<FrameLoad>,
    /// When the last GPU reading arrived (real seconds since startup).
    pub(crate) last_gpu_s: Option<f64>,
}

/// The frame's load from what arrived: the mean of this frame's GPU readings if any; nothing
/// while a reading is fresh (they arrive in bursts, a few frames late); otherwise the frame
/// time, paced by a display of `display_ms` when the display paces it.
pub fn frame_load(
    gpu_ms: &[f32],
    since_gpu_s: Option<f64>,
    frame_ms: f32,
    display_ms: Option<f32>,
) -> Option<FrameLoad> {
    if !gpu_ms.is_empty() {
        return Some(FrameLoad::gpu(
            gpu_ms.iter().sum::<f32>() / gpu_ms.len() as f32,
        ));
    }
    if since_gpu_s.is_some_and(|s| s < GPU_FRESH_SECS) || frame_ms.is_nan() || frame_ms <= 0.0 {
        return None;
    }
    Some(match display_ms {
        Some(d) => FrameLoad::paced(frame_ms, d),
        None => FrameLoad::frame(frame_ms),
    })
}

/// The display interval (ms) a paced frame time waits for: the window monitor's refresh rate
/// natively where winit reports one, else 60 Hz (the web's `requestAnimationFrame` too: the
/// browser does not say, and 60 Hz is the common rate; a faster display only lowers the floor).
pub fn display_interval_ms(refresh_millihertz: Option<u32>) -> f32 {
    match refresh_millihertz.filter(|m| *m >= 1_000) {
        Some(m) if !cfg!(target_arch = "wasm32") => 1.0e6 / m as f32,
        _ => 1000.0 / 60.0,
    }
}

/// Whether frames presented this way wait for the display: vsync modes natively, and always on
/// the web (`requestAnimationFrame`).
pub fn presents_paced(mode: PresentMode) -> bool {
    cfg!(target_arch = "wasm32")
        || matches!(
            mode,
            PresentMode::AutoVsync | PresentMode::Fifo | PresentMode::FifoRelaxed
        )
}

/// What one frame of the ladder changed.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub(crate) struct LadderStep {
    pub(crate) noise: Option<Switch>,
    pub(crate) scale: Option<ScaleChange>,
}

/// One frame of the quality ladder, in its order: the noise first (it may come back only once
/// the scale is at 1.0), then the scale (it may drop only once the noise is fully simplified,
/// or pinned).
pub(crate) fn ladder_step(
    noise: &mut NoiseQuality,
    scale: &mut RenderScale,
    dt_s: f32,
    load: Option<FrameLoad>,
    budget_ms: f32,
) -> LadderStep {
    let noise_switch = noise.advance(dt_s, load, budget_ms, scale.at_top());
    let may_drop = noise.is_pinned() || noise.reduction() >= 1.0;
    let scale_change = scale.advance(ScaleInput {
        dt_s,
        load,
        budget_ms,
        may_drop,
    });
    LadderStep {
        noise: noise_switch,
        scale: scale_change,
    }
}

/// Reads this frame's load into [`LadderLoad`]. Only where the GPU frame timer is installed (the
/// game always installs it, readings or not): a headless app without it, stepping its clock by
/// hand, has no load to read, and the ladder holds.
pub(crate) fn measure_frame_load(
    real: Option<Res<Time<Real>>>,
    timer: Option<Res<GpuFrameTime>>,
    mut readings: MessageReader<GpuFrameMeasured>,
    windows: Query<(&Window, Option<&OnMonitor>), With<PrimaryWindow>>,
    monitors: Query<&Monitor>,
    mut ladder: ResMut<LadderLoad>,
) {
    let gpu: Vec<f32> = readings.read().map(|r| r.ms).collect();
    let (now, dt) = real.map_or((0.0, 0.0), |t| (t.elapsed_secs_f64(), t.delta_secs()));
    if !gpu.is_empty() {
        ladder.last_gpu_s = Some(now);
    }
    let display_ms = windows.single().ok().and_then(|(window, on_monitor)| {
        presents_paced(window.present_mode).then(|| {
            let millihertz = on_monitor
                .and_then(|link| monitors.get(link.0).ok())
                .and_then(|monitor| monitor.refresh_rate_millihertz);
            display_interval_ms(millihertz)
        })
    });
    ladder.dt_s = dt;
    if timer.is_none() {
        ladder.load = None;
        return;
    }
    ladder.load = frame_load(
        &gpu,
        ladder.last_gpu_s.map(|t| now - t),
        dt * 1000.0,
        display_ms,
    );
}

/// Runs the ladder while the region camera is active; resets both rungs when it is not (a new
/// region starts at full detail and full scale, pins kept).
pub(crate) fn update_quality_ladder(
    mut noise: ResMut<NoiseQuality>,
    mut scale: ResMut<RenderScale>,
    ladder: Option<Res<LadderLoad>>,
    budget: Option<Res<FrameBudget>>,
    cameras: Query<&Camera, With<RegionCamera>>,
) {
    if !cameras.iter().any(|camera| camera.is_active) {
        noise.reset();
        if *scale != RenderScale::new(scale.controller.pin()) {
            scale.reset();
        }
        return;
    }
    let Some(ladder) = ladder else {
        return;
    };
    let budget_ms = budget.as_deref().copied().unwrap_or_default().ms;
    let step = ladder_step(&mut noise, &mut scale, ladder.dt_s, ladder.load, budget_ms);
    if let Some(switch) = step.noise {
        info!(
            on = switch.reduced,
            load_ms = switch.load_ms,
            budget_ms,
            "terrain noise simplification {} at {:.1} ms (budget {:.1} ms)",
            if switch.reduced { "on" } else { "off" },
            switch.load_ms,
            budget_ms
        );
    }
    if let Some(change) = step.scale {
        info!(
            from = change.from,
            to = change.to,
            load_ms = change.load_ms,
            probe = change.probe,
            budget_ms,
            "render scale {:.2} -> {:.2} at {:.1} ms (budget {:.1} ms){}",
            change.from,
            change.to,
            change.load_ms,
            budget_ms,
            if change.probe { ", probing" } else { "" }
        );
    }
}

/// Marks the camera that stretches the region's scaled image over the target and carries the UI
/// while the scale is under 1.0.
#[derive(Component, Copy, Clone, Debug, Default)]
pub struct RegionStretchCamera;

/// Marks the full-target UI image that shows the scaled region.
#[derive(Component, Copy, Clone, Debug, Default)]
pub struct RegionStretchImage;

/// The scaled view's state: the region camera's own target (what it draws to at 1.0) and, while
/// scaled, the image, its size and the stretch camera and node.
#[derive(Resource, Debug, Default)]
pub struct ScaledView {
    camera: Option<Entity>,
    final_target: Option<RenderTarget>,
    image: Option<Handle<Image>>,
    size: UVec2,
    stretch: Option<Entity>,
    node: Option<Entity>,
}

impl ScaledView {
    /// Whether the region camera draws into the scaled image now.
    pub fn is_stretched(&self) -> bool {
        self.image.is_some()
    }

    /// The scaled image's size, while scaled.
    pub fn image_size(&self) -> Option<UVec2> {
        self.image.as_ref().map(|_| self.size)
    }

    /// The scaled image, while scaled.
    pub fn image(&self) -> Option<&Handle<Image>> {
        self.image.as_ref()
    }

    /// A view that reads as stretched, for the readouts' tests.
    #[cfg(test)]
    pub(crate) fn stretched_for_test() -> ScaledView {
        ScaledView {
            image: Some(Handle::default()),
            size: UVec2::new(960, 540),
            ..ScaledView::default()
        }
    }
}

/// `full` × `scale`, rounded, at least one pixel a side.
pub fn scaled_size(full: UVec2, scale: f32) -> UVec2 {
    (full.as_vec2() * scale).round().as_uvec2().max(UVec2::ONE)
}

/// A window position (logical pixels) in a view whose logical size differs from the window's:
/// the region camera's while it draws into the scaled image.
pub fn window_to_view(position: Vec2, window_logical: Vec2, view_logical: Vec2) -> Vec2 {
    if window_logical.x <= 0.0 || window_logical.y <= 0.0 {
        return position;
    }
    position * view_logical / window_logical
}

/// The image the region camera draws into at `size`: uninitialised (it is drawn over every
/// frame), sampled bilinearly by the stretch.
fn scaled_image(size: UVec2) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        SCALED_FORMAT,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage |= TextureUsages::RENDER_ATTACHMENT;
    image.sampler = ImageSampler::linear();
    image
}

fn same_target(a: &RenderTarget, b: &RenderTarget) -> bool {
    match (a, b) {
        (RenderTarget::Window(a), RenderTarget::Window(b)) => match (a, b) {
            (WindowRef::Primary, WindowRef::Primary) => true,
            (WindowRef::Entity(a), WindowRef::Entity(b)) => a == b,
            _ => false,
        },
        (RenderTarget::Image(a), RenderTarget::Image(b)) => a.handle.id() == b.handle.id(),
        (RenderTarget::TextureView(a), RenderTarget::TextureView(b)) => a == b,
        (RenderTarget::None { size: a }, RenderTarget::None { size: b }) => a == b,
        _ => false,
    }
}

/// A target's physical size, where it can be read.
fn target_size(
    target: &RenderTarget,
    windows: &Query<(Entity, &Window, Has<PrimaryWindow>)>,
    images: &Assets<Image>,
) -> Option<UVec2> {
    match target {
        RenderTarget::Window(WindowRef::Primary) => windows
            .iter()
            .find(|(_, _, primary)| *primary)
            .map(|(_, w, _)| w.physical_size()),
        RenderTarget::Window(WindowRef::Entity(e)) => {
            windows.get(*e).ok().map(|(_, w, _)| w.physical_size())
        }
        RenderTarget::Image(t) => images.get(&t.handle).map(Image::size),
        RenderTarget::TextureView(_) | RenderTarget::None { .. } => None,
    }
    .filter(|s| s.x > 0 && s.y > 0)
}

/// Puts the region camera on the scaled image (or back on its own target) and keeps the stretch
/// camera and its image node in step, with the UI on whichever draws the region's frame.
#[expect(clippy::type_complexity, reason = "camera queries")]
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(crate) fn apply_render_scale(
    mut commands: Commands,
    scale: Res<RenderScale>,
    mut view: ResMut<ScaledView>,
    mut images: ResMut<Assets<Image>>,
    mut region: Query<
        (Entity, &Camera, &mut RenderTarget, Option<&Tonemapping>),
        (With<RegionCamera>, Without<RegionStretchCamera>),
    >,
    mut stretch: Query<
        (&mut Camera, &mut RenderTarget),
        (With<RegionStretchCamera>, Without<RegionCamera>),
    >,
    mut nodes: Query<&mut ImageNode, With<RegionStretchImage>>,
    windows: Query<(Entity, &Window, Has<PrimaryWindow>)>,
) {
    let Ok((camera, region_camera, mut target, tonemapping)) = region.single_mut() else {
        unstretch(&mut commands, &mut view, &mut images, None);
        view.camera = None;
        view.final_target = None;
        return;
    };
    if view.camera != Some(camera) {
        // A new region camera: whatever it targets now is its own target.
        unstretch(&mut commands, &mut view, &mut images, None);
        view.camera = Some(camera);
        view.final_target = None;
    }
    let ours = view
        .image
        .as_ref()
        .is_some_and(|image| target.as_image().is_some_and(|t| t.id() == image.id()));
    if !ours {
        // Someone else set it (the spawn, an offscreen capture): that is the target at 1.0.
        if view
            .final_target
            .as_ref()
            .is_none_or(|f| !same_target(f, &target))
        {
            view.final_target = Some(target.clone());
        }
    }
    let Some(final_target) = view.final_target.clone() else {
        return;
    };
    let s = scale.scale();
    let full = target_size(&final_target, &windows, &images);
    let wanted = match full {
        Some(full) if region_camera.is_active && s < 1.0 => Some(scaled_size(full, s)),
        _ => None,
    };
    let Some(size) = wanted else {
        if view.is_stretched() {
            unstretch(
                &mut commands,
                &mut view,
                &mut images,
                Some((camera, &mut target, region_camera.is_active)),
            );
        }
        return;
    };
    if view.image.is_none() || view.size != size || !ours {
        let image = images.add(scaled_image(size));
        *target = RenderTarget::Image(image.clone().into());
        if let Some(old) = view.image.replace(image.clone()) {
            images.remove(old.id());
        }
        view.size = size;
        for mut node in &mut nodes {
            node.image = image.clone();
        }
        debug!(
            width = size.x,
            height = size.y,
            scale = s,
            "region view scaled image"
        );
    }
    let image = view.image.clone().expect("set above");
    match view.stretch.and_then(|e| stretch.get_mut(e).ok()) {
        Some((mut stretch_camera, mut stretch_target)) => {
            if !same_target(&stretch_target, &final_target) {
                *stretch_target = final_target.clone();
            }
            if !stretch_camera.is_active {
                stretch_camera.is_active = true;
            }
        }
        None => {
            let entity = commands
                .spawn((
                    Name::new("Region stretch camera"),
                    RegionStretchCamera,
                    // A 3D camera with nothing on its layer: a 2D camera would specialise Bevy's
                    // sprite pipeline for its view, a shader variant the game never needs.
                    Camera3d::default(),
                    Camera {
                        order: STRETCH_CAMERA_ORDER,
                        ..default()
                    },
                    final_target.clone(),
                    // One sample: it draws a single image; no MSAA texture at the target's size.
                    Msaa::Off,
                    // The region camera's tonemapping key, so no new tonemapping variant is
                    // prepared (an 8-bit camera does not run the pass itself).
                    tonemapping.copied().unwrap_or(Tonemapping::None),
                    DebandDither::Enabled,
                    RenderLayers::layer(STRETCH_LAYER),
                    IsDefaultUiCamera,
                ))
                .id();
            view.stretch = Some(entity);
            commands.entity(camera).remove::<IsDefaultUiCamera>();
        }
    }
    if view.node.is_none() {
        let stretch_camera = view.stretch.expect("spawned above");
        let node = commands
            .spawn((
                Name::new("Region stretch image"),
                RegionStretchImage,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                ImageNode::new(image).with_mode(NodeImageMode::Stretch),
                UiTargetCamera(stretch_camera),
                // Under every other UI node; never takes the pointer.
                GlobalZIndex(i32::MIN),
                Pickable::IGNORE,
            ))
            .id();
        view.node = Some(node);
    }
}

/// Back to drawing the region straight to its target: the stretch camera, its node and the image
/// go, and the UI returns to the region camera if it is active.
fn unstretch(
    commands: &mut Commands,
    view: &mut ScaledView,
    images: &mut Assets<Image>,
    region: Option<(Entity, &mut RenderTarget, bool)>,
) {
    if let Some((camera, target, active)) = region {
        if let Some(final_target) = view.final_target.clone() {
            *target = final_target;
        }
        if active {
            commands.entity(camera).insert(IsDefaultUiCamera);
        }
    }
    for entity in [view.stretch.take(), view.node.take()]
        .into_iter()
        .flatten()
    {
        if let Ok(mut e) = commands.get_entity(entity) {
            e.despawn();
        }
    }
    if let Some(image) = view.image.take() {
        images.remove(image.id());
    }
    view.size = UVec2::ZERO;
}

/// Adds the ladder's and the scaled view's resources and systems (`terrain::add_terrain_systems`
/// orders them after the region view's switch).
pub(crate) fn add_render_scale(app: &mut App) {
    app.init_resource::<RenderScale>()
        .init_resource::<FrameBudget>()
        .init_resource::<LadderLoad>()
        .init_resource::<ScaledView>()
        .add_message::<GpuFrameMeasured>()
        .add_systems(
            PostUpdate,
            apply_render_scale
                .before(CameraUpdateSystems)
                .before(UiSystems::Prepare),
        );
}

#[cfg(test)]
mod tests;
