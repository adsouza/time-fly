//! Top-right readouts for frame rate, window size (and on the web the graphics API), polygon count,
//! adaptive noise reduction and the region view's render scale (M4 Task 13d).
//!
//! The rate is frames over real seconds, refreshed every [`FPS_REFRESH_S`]: steady enough to
//! read, and the text is re-laid out twice a second rather than every frame.

use bevy::camera::visibility::VisibilitySystems;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::device_tilt::is_sideways;
use crate::diagnostics::WEB_API;
use crate::scene::{ModelLodScale, PolygonCount};
use crate::terrain::NoiseQuality;
use crate::terrain::render_scale::{RenderScale, ScaledView};

use super::hud_scale::ui_scale_factor;
use super::polygons::add_polygon_count;
use super::{
    CORNER_BUTTON_PX, GUTTER_PX, HUD_READOUT_COLOR, TEXT_COLOR, hud_readout_node,
    left_of_corner_buttons,
};
use crate::scene::fonts::FontRole;

/// Seconds of real time each shown rate averages over (and how often it changes).
pub const FPS_REFRESH_S: f32 = 0.5;
/// The readout's panel: lighter than the UI panels, so it stays out of the way.
pub const FPS_PANEL_COLOR: Color = HUD_READOUT_COLOR;
const READOUT_GAP_PX: f32 = 4.0;

/// Frames per second for `frames` frames over `secs` real seconds (0 before any time passes).
pub fn fps_over(frames: u32, secs: f32) -> f32 {
    if secs > 0.0 {
        frames as f32 / secs
    } else {
        0.0
    }
}

/// The readout's text, in whole frames: `60 fps`.
pub fn fps_label(fps: f32) -> String {
    format!("{:.0} fps", fps.max(0.0))
}

/// The readout's text.
#[derive(Component)]
pub struct FpsText;

/// A line of the top-right corner, whichever.
#[derive(Component)]
pub(super) struct CornerReadout;

#[derive(Component)]
struct WindowSizeText;

#[derive(Component)]
struct PolygonText;

#[derive(Component)]
struct SimplifiedNoiseStatus;

/// The render scale readout, the row under the noise line (M4 Task 13d).
#[derive(Component)]
struct RenderScaleStatus;

/// The distant-model LOD scale readout, the row under the render scale line.
#[derive(Component)]
struct ModelLodStatus;

/// Frames and real seconds counted since the last refresh.
#[derive(Default)]
struct FpsWindow {
    frames: u32,
    secs: f32,
}

/// The frame-rate readout, in the top-right corner just left of its buttons.
pub struct FpsOverlayPlugin;

impl Plugin for FpsOverlayPlugin {
    #[tracing::instrument(name = "FpsOverlayPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        add_polygon_count(app);
        app.add_systems(Startup, spawn_fps_overlay)
            .add_systems(
                Update,
                (
                    update_fps,
                    update_window_size,
                    update_polygons,
                    place_readouts,
                ),
            )
            .add_systems(
                PostUpdate,
                (
                    update_noise_status,
                    update_render_scale_status,
                    update_model_lod_status,
                )
                    .before(VisibilitySystems::VisibilityPropagate),
            );
    }
}

/// The row of the corner a readout is on: 0 is the buttons' own, left of them.
#[derive(Component)]
struct CornerRow(u8);

/// How far row `row` is from the window's right and top edges (px). With no room for a readout
/// beside the buttons (`under`), they all are under them.
pub(super) fn readout_place(row: u8, under: bool) -> Vec2 {
    let right = if row == 0 && !under {
        left_of_corner_buttons(2)
    } else {
        GUTTER_PX
    };
    let rows = f32::from(row) + f32::from(u8::from(under));
    Vec2::new(
        right,
        GUTTER_PX + rows * (CORNER_BUTTON_PX.y + READOUT_GAP_PX),
    )
}

/// Whether the frame rate has no room beside the buttons: on a small phone it would reach the
/// compass, or held sideways take the loudspeaker's place beside the tilt button.
pub(super) fn goes_under_the_buttons(width: f32, sideways: bool) -> bool {
    width < if sideways { 680.0 } else { 310.0 }
}

fn place_readouts(
    window: Query<&Window, With<PrimaryWindow>>,
    scale: Option<Res<UiScale>>,
    mut readouts: Query<(&mut Node, &CornerRow)>,
    mut placed: Local<bool>,
) {
    let Ok(window) = window.single() else {
        return;
    };
    let width = window.width() / ui_scale_factor(scale.as_deref());
    let under = goes_under_the_buttons(width, is_sideways(window));
    if *placed == under {
        return;
    }
    *placed = under;
    for (mut node, row) in &mut readouts {
        let place = readout_place(row.0, under);
        (node.right, node.top) = (px(place.x), px(place.y));
    }
}

fn spawn_fps_overlay(mut commands: Commands) {
    commands.spawn((Name::new("FPS readout"), FpsText, corner_readout("", 0)));
    commands.spawn((
        Name::new("Window size readout"),
        WindowSizeText,
        corner_readout("", 1),
    ));
    commands.spawn((
        Name::new("Polygon count readout"),
        PolygonText,
        corner_readout("", 2),
    ));
    commands.spawn((
        Name::new("Simplified noise status"),
        SimplifiedNoiseStatus,
        Visibility::Hidden,
        corner_readout("Simplified noise", 3),
    ));
    // Its own row under the noise line, which stays put while the noise line is hidden.
    commands.spawn((
        Name::new("Render scale status"),
        RenderScaleStatus,
        Visibility::Hidden,
        corner_readout("", 4),
    ));
    commands.spawn((
        Name::new("Model detail status"),
        ModelLodStatus,
        Visibility::Hidden,
        corner_readout("", 5),
    ));
}

/// The model detail readout's text: `Model detail 50%` (whole percent), with ` (pinned)` for a
/// pinned scale; `None` (hidden) at 100%.
pub fn model_lod_label(scale: f32, pinned: bool) -> Option<String> {
    let percent = (scale * 100.0).round() as u32;
    (percent < 100).then(|| {
        format!(
            "Model detail {percent}%{}",
            if pinned { " (pinned)" } else { "" }
        )
    })
}

fn update_model_lod_status(
    lod_scale: Option<Res<ModelLodScale>>,
    mut shown: Local<Option<Option<String>>>,
    mut status: Query<(&mut Visibility, &mut Text), With<ModelLodStatus>>,
) {
    let label = lod_scale
        .as_deref()
        .and_then(|s| model_lod_label(s.scale(), s.is_pinned()));
    if shown.as_ref() == Some(&label) {
        return;
    }
    for (mut visibility, mut text) in &mut status {
        visibility.set_if_neq(if label.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(label) = &label {
            text.0.clone_from(label);
        }
    }
    *shown = Some(label);
}

/// The render scale readout's text: `Render scale 75%` (whole percent), with ` (pinned)` for a
/// pinned scale; `None` (hidden) at 1.0. The readout also hides while no view is stretched
/// (natively the globe, where nothing is scaled, even with a pinned scale).
pub fn render_scale_label(scale: f32, pinned: bool) -> Option<String> {
    let percent = (scale * 100.0).round() as u32;
    (percent < 100).then(|| {
        format!(
            "Render scale {percent}%{}",
            if pinned { " (pinned)" } else { "" }
        )
    })
}

fn update_render_scale_status(
    scale: Option<Res<RenderScale>>,
    scaled: Option<Res<ScaledView>>,
    mut shown: Local<Option<Option<String>>>,
    mut status: Query<(&mut Visibility, &mut Text), With<RenderScaleStatus>>,
) {
    let label = scale
        .as_deref()
        .zip(scaled.as_deref().filter(|view| view.is_stretched()))
        .and_then(|(s, view)| render_scale_label(s.scale_of(view.world()), s.is_pinned()));
    // Only when the shown percent or the pinned state changes: a rewritten text lays out again.
    if shown.as_ref() == Some(&label) {
        return;
    }
    for (mut visibility, mut text) in &mut status {
        visibility.set_if_neq(if label.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(label) = &label {
            text.0.clone_from(label);
        }
    }
    *shown = Some(label);
}

fn corner_readout(label: &'static str, row: u8) -> impl Bundle {
    let place = readout_place(row, false);
    (
        CornerReadout,
        CornerRow(row),
        Text::new(label),
        // Mono: the digits share one width, so the right-anchored rows do not shift as they change.
        FontRole::Readout.text_font(14.0),
        TextColor(TEXT_COLOR),
        // Each row matches the bug-shot button's height and centers its text.
        Node {
            position_type: PositionType::Absolute,
            top: px(place.y),
            right: px(place.x),
            height: px(CORNER_BUTTON_PX.y),
            ..hud_readout_node()
        },
        BackgroundColor(FPS_PANEL_COLOR),
        // Above the captions, like the bench banner; never takes the pointer.
        GlobalZIndex(10),
        Pickable::IGNORE,
    )
}

/// The adaptive-noise line's text, with ` (pinned)` for a pinned reduction.
pub fn noise_label(pinned: bool) -> &'static str {
    if pinned {
        "Simplified noise (pinned)"
    } else {
        "Simplified noise"
    }
}

fn update_noise_status(
    quality: Option<Res<NoiseQuality>>,
    mut status: Query<(&mut Visibility, &mut Text), With<SimplifiedNoiseStatus>>,
) {
    let visibility = if quality
        .as_deref()
        .is_some_and(|quality| quality.reduction() > 0.0)
    {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    let label = noise_label(quality.as_deref().is_some_and(NoiseQuality::is_pinned));
    for (mut status, mut text) in &mut status {
        status.set_if_neq(visibility);
        // Only on a change: a rewritten text lays out again.
        if text.0 != label {
            text.0 = label.to_string();
        }
    }
}

/// What the window size readout names after the size: on the web, where the page picks one of two
/// builds, the API this one draws with.
const SHOWN_API: Option<&str> = if cfg!(target_arch = "wasm32") {
    Some(WEB_API)
} else {
    None
};

/// Whether the window has room for the API's name: on a phone with its text set large it would
/// reach the place's name, or held sideways the tilt button.
pub(super) fn names_the_api(width: f32, height: f32) -> bool {
    width >= if width > height { 640.0 } else { 360.0 }
}

/// The window's physical pixel dimensions, then the graphics API if it's shown: `1600 x 900 WebGL2`.
pub fn window_size_label(window: UVec2, api: Option<&str>) -> String {
    let size = format!("{} x {}", window.x, window.y);
    match api {
        Some(api) => format!("{size} {api}"),
        None => size,
    }
}

fn update_window_size(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut shown: Local<Option<(UVec2, bool)>>,
    mut text: Query<&mut Text, With<WindowSizeText>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let size = UVec2::new(window.physical_width(), window.physical_height());
    let named = names_the_api(window.width(), window.height());
    if *shown == Some((size, named)) {
        return;
    }
    *shown = Some((size, named));
    let label = window_size_label(size, SHOWN_API.filter(|_| named));
    for mut t in &mut text {
        t.0.clone_from(&label);
    }
}

fn update_fps(
    time: Res<Time<Real>>,
    mut window: Local<FpsWindow>,
    mut text: Query<&mut Text, With<FpsText>>,
) {
    // A rate is intervals over time: the first update (no time has passed yet) is no interval.
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    window.frames += 1;
    window.secs += dt;
    if window.secs < FPS_REFRESH_S {
        return;
    }
    let label = fps_label(fps_over(window.frames, window.secs));
    *window = FpsWindow::default();
    for mut t in &mut text {
        if t.0 != label {
            t.0.clone_from(&label);
        }
    }
}

/// Whether the window has room for every digit of the polygon count: on the narrowest phones it
/// would reach the lines at the top left.
pub(super) fn counts_in_full(width: f32) -> bool {
    width >= 310.0
}

/// The polygon-count readout's text: `1,234,567 polys`, or `1.2M polys` where there is no room.
pub fn polygons_label(count: u64, in_full: bool) -> String {
    if !in_full && count >= 1_000 {
        return if count >= 999_500 {
            format!("{:.1}M polys", count as f64 / 1e6)
        } else {
            format!("{:.0}K polys", count as f64 / 1e3)
        };
    }
    let mut label = count.to_string();
    let digits = label.len();
    for i in (1..digits).rev().filter(|i| (digits - i).is_multiple_of(3)) {
        label.insert(i, ',');
    }
    label.push_str(" polys");
    label
}

fn update_polygons(
    count: Res<PolygonCount>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut shown: Local<Option<(u64, bool)>>,
    mut text: Query<&mut Text, With<PolygonText>>,
) {
    let Some(count) = count.sample() else {
        return;
    };
    let in_full = windows.single().map_or(true, |w| counts_in_full(w.width()));
    if *shown == Some((count, in_full)) {
        return;
    }
    *shown = Some((count, in_full));
    let label = polygons_label(count, in_full);
    for mut text in &mut text {
        text.0.clone_from(&label);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    #[test]
    fn every_readout_row_uses_the_readout_font() {
        use crate::scene::fonts::FontRole;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, FpsOverlayPlugin));
        app.update();
        let world = app.world_mut();
        let fonts: Vec<FontSource> = world
            .query_filtered::<&TextFont, Or<(
                With<FpsText>,
                With<WindowSizeText>,
                With<PolygonText>,
                With<SimplifiedNoiseStatus>,
                With<RenderScaleStatus>,
                With<ModelLodStatus>,
            )>>()
            .iter(world)
            .map(|f| f.font.clone())
            .collect();
        assert_eq!(
            fonts,
            vec![FontSource::Handle(FontRole::Readout.handle()); 6]
        );
    }

    #[test]
    fn the_polygon_label_groups_thousands() {
        assert_eq!(polygons_label(0, true), "0 polys");
        assert_eq!(polygons_label(999, true), "999 polys");
        assert_eq!(polygons_label(1_000, true), "1,000 polys");
        assert_eq!(polygons_label(1_234_567, true), "1,234,567 polys");
        for (count, short) in [
            (999, "999 polys"),
            (45_300, "45K polys"),
            (999_499, "999K polys"),
            (1_234_567, "1.2M polys"),
        ] {
            assert_eq!(polygons_label(count, false), short);
        }
        assert_eq!(noise_label(false), "Simplified noise");
        assert_eq!(noise_label(true), "Simplified noise (pinned)");
    }

    #[test]
    fn on_a_small_screen_the_readouts_go_under_the_buttons() {
        use bevy::window::WindowResolution;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, FpsOverlayPlugin));
        let window = app
            .world_mut()
            .spawn((PrimaryWindow, Window::default()))
            .id();
        for (width, height, fps, size) in [
            (1280, 720, (80.0, 16.0), (16.0, 40.0)),
            (640, 320, (16.0, 40.0), (16.0, 64.0)),
            (275, 520, (16.0, 40.0), (16.0, 64.0)),
            (412, 780, (80.0, 16.0), (16.0, 40.0)),
        ] {
            app.world_mut()
                .get_mut::<Window>(window)
                .unwrap()
                .resolution = WindowResolution::new(width, height);
            app.update();
            let world = app.world_mut();
            let mut rows = world.query::<(&CornerRow, &Node)>();
            for (row, at) in [(0, fps), (1, size)] {
                let node = rows.iter(world).find(|(r, _)| r.0 == row).unwrap().1;
                let at = (px(at.0), px(at.1));
                assert_eq!((node.right, node.top), at, "{width}x{height}, row {row}");
            }
        }
    }

    #[test]
    fn the_window_size_names_the_web_builds_api() {
        let size = UVec2::new(1600, 900);
        assert_eq!(window_size_label(size, None), "1600 x 900");
        assert_eq!(window_size_label(size, Some("WebGL2")), "1600 x 900 WebGL2");
    }

    #[test]
    fn the_rate_is_frames_over_real_seconds() {
        assert_eq!(fps_over(30, 0.5), 60.0);
        assert_eq!(fps_over(0, 0.5), 0.0);
        // No time measured yet: no rate, not infinity.
        assert_eq!(fps_over(5, 0.0), 0.0);
    }

    #[test]
    fn the_label_rounds_to_whole_frames() {
        assert_eq!(fps_label(59.6), "60 fps");
        assert_eq!(fps_label(144.2), "144 fps");
        assert_eq!(fps_label(0.0), "0 fps");
    }

    #[test]
    fn the_overlay_shows_the_measured_rate_in_the_top_right() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, FpsOverlayPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(
                16_667,
            )));
        app.update();
        let (node, text) = {
            let world = app.world_mut();
            let mut q = world.query_filtered::<(&Node, &Text), With<FpsText>>();
            let (node, text) = q.single(world).unwrap();
            (node.clone(), text.0.clone())
        };
        // Just left of the buttons in the top-right corner, on their row, centred on them (fix
        // round 2, the owner's request): a button's height, and past the desktop's two buttons
        // and their gaps from the gutter.
        use crate::ui::{CORNER_BUTTON_PX, CORNER_GAP_PX, GUTTER_PX};
        assert_eq!(node.position_type, PositionType::Absolute);
        assert_eq!(node.top, px(GUTTER_PX));
        assert_eq!(
            node.right,
            px(GUTTER_PX + 2.0 * (CORNER_BUTTON_PX.x + CORNER_GAP_PX))
        );
        assert_eq!(node.height, px(CORNER_BUTTON_PX.y));
        assert_eq!(
            node.padding.top, node.padding.bottom,
            "the text centred on the row"
        );
        assert_eq!(text, "", "nothing measured before the first refresh");
        // Past one refresh interval at 60 updates a second.
        for _ in 0..40 {
            app.update();
        }
        let world = app.world_mut();
        let mut q = world.query_filtered::<&Text, With<FpsText>>();
        assert_eq!(q.single(world).unwrap().0, "60 fps");
    }

    #[test]
    fn the_window_size_and_polygon_count_align_with_the_screenshot_button() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, FpsOverlayPlugin));
        let window = app
            .world_mut()
            .spawn((
                PrimaryWindow,
                Window {
                    resolution: bevy::window::WindowResolution::new(1600, 900)
                        .with_scale_factor_override(2.0),
                    ..default()
                },
            ))
            .id();
        app.insert_resource(ScaledView::stretched_for_test());
        app.update();
        let world = app.world_mut();
        let mut dimensions = world.query_filtered::<(&Node, &Text), With<WindowSizeText>>();
        let (node, text) = dimensions.single(world).unwrap();
        let row_step = CORNER_BUTTON_PX.y + READOUT_GAP_PX;
        assert_eq!(
            (node.top, node.right),
            (px(GUTTER_PX + row_step), px(GUTTER_PX))
        );
        assert_eq!(text.0, "1600 x 900");

        let mut polygons = world.query_filtered::<(&Node, &Text), With<PolygonText>>();
        let (node, text) = polygons.single(world).unwrap();
        assert_eq!(
            (node.top, node.right),
            (px(GUTTER_PX + 2.0 * row_step), px(GUTTER_PX))
        );
        assert!(text.0.is_empty());

        world
            .get_mut::<Window>(window)
            .unwrap()
            .resolution
            .set_physical_resolution(1280, 720);
        world.resource::<PolygonCount>().publish(1_234_567);
        app.update();
        assert_eq!(dimensions.single(app.world()).unwrap().1.0, "1280 x 720");
        assert_eq!(polygons.single(app.world()).unwrap().1.0, "1,234,567 polys");
    }

    #[test]
    fn the_noise_status_appears_below_polygons_during_both_fades() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, FpsOverlayPlugin))
            .init_resource::<NoiseQuality>();
        app.update();
        let world = app.world_mut();
        let mut status =
            world.query_filtered::<(&Node, &Text, &Visibility), With<SimplifiedNoiseStatus>>();
        let mut polygons = world.query_filtered::<&Node, With<PolygonText>>();
        let (node, text, visibility) = status.single(world).unwrap();
        let polygons = polygons.single(world).unwrap();
        assert_eq!(node.right, polygons.right);
        assert_eq!(
            node.top,
            px(GUTTER_PX + 3.0 * (CORNER_BUTTON_PX.y + READOUT_GAP_PX))
        );
        assert_eq!(text.0, "Simplified noise");
        assert_eq!(*visibility, Visibility::Hidden);

        for (reduction, expected) in [
            (0.1, Visibility::Inherited),
            (1.0, Visibility::Inherited),
            (0.1, Visibility::Inherited),
            (0.0, Visibility::Hidden),
        ] {
            app.world_mut()
                .resource_mut::<NoiseQuality>()
                .set_reduction_for_test(reduction);
            app.update();
            let (_, text, visibility) = status.single(app.world()).unwrap();
            assert_eq!(*visibility, expected);
            assert_eq!(text.0, "Simplified noise", "adaptive at {reduction}");
        }
    }

    #[test]
    fn the_render_scale_status_sits_under_the_noise_line_and_hides_at_full() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, FpsOverlayPlugin))
            .init_resource::<NoiseQuality>()
            .init_resource::<RenderScale>()
            .insert_resource(ScaledView::stretched_for_test());
        app.update();
        let world = app.world_mut();
        let mut status =
            world.query_filtered::<(&Node, &Text, &Visibility), With<RenderScaleStatus>>();
        let mut noise = world.query_filtered::<(&Node, &Visibility), With<SimplifiedNoiseStatus>>();
        let (node, _, visibility) = status.single(world).unwrap();
        let (noise_node, noise_visibility) = noise.single(world).unwrap();
        let row_step = CORNER_BUTTON_PX.y + READOUT_GAP_PX;
        // The row under the noise line, fixed even while the noise line is hidden.
        assert_eq!(*noise_visibility, Visibility::Hidden);
        assert_eq!(node.right, noise_node.right);
        assert_eq!(node.top, px(GUTTER_PX + 4.0 * row_step));
        assert_eq!(*visibility, Visibility::Hidden);

        for (scale, expected) in [
            (RenderScale::dynamic_at(0.75), Some("Render scale 75%")),
            (RenderScale::dynamic_at(0.5), Some("Render scale 50%")),
            (RenderScale::default(), None),
        ] {
            app.insert_resource(scale);
            app.update();
            let (_, text, visibility) = status.single(app.world()).unwrap();
            match expected {
                Some(label) => {
                    assert_eq!(*visibility, Visibility::Inherited, "{label}");
                    assert_eq!(text.0, label);
                }
                None => assert_eq!(*visibility, Visibility::Hidden),
            }
        }
    }

    #[test]
    fn a_pinned_render_scale_status_says_so_and_pinned_full_shows_nothing() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, FpsOverlayPlugin))
            .insert_resource(RenderScale::new(Some(0.75)))
            .insert_resource(ScaledView::stretched_for_test());
        app.update();
        let mut status = app
            .world_mut()
            .query_filtered::<(&Text, &Visibility), With<RenderScaleStatus>>();
        let (text, visibility) = status.single(app.world()).unwrap();
        assert_eq!(text.0, "Render scale 75% (pinned)");
        assert_eq!(*visibility, Visibility::Inherited);
        app.insert_resource(RenderScale::new(Some(1.0)));
        app.update();
        assert_eq!(*status.single(app.world()).unwrap().1, Visibility::Hidden);
        assert_eq!(
            render_scale_label(0.804, false).as_deref(),
            Some("Render scale 80%")
        );
        assert_eq!(render_scale_label(0.996, true), None);
    }

    #[test]
    fn the_model_lod_status_shows_below_render_scale_and_hides_at_full() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, FpsOverlayPlugin))
            .init_resource::<ModelLodScale>();
        app.update();
        let mut status = app
            .world_mut()
            .query_filtered::<(&Node, &Text, &Visibility), With<ModelLodStatus>>();
        let (node, _, visibility) = status.single(app.world()).unwrap();
        let row_step = CORNER_BUTTON_PX.y + READOUT_GAP_PX;
        assert_eq!(node.top, px(GUTTER_PX + 5.0 * row_step));
        assert_eq!(*visibility, Visibility::Hidden);

        app.insert_resource(ModelLodScale::pinned(0.5));
        app.update();
        let (_, text, visibility) = status.single(app.world()).unwrap();
        assert_eq!(*visibility, Visibility::Inherited);
        assert_eq!(text.0, "Model detail 50% (pinned)");

        assert_eq!(
            model_lod_label(0.65, false).as_deref(),
            Some("Model detail 65%")
        );
        assert_eq!(model_lod_label(1.0, false), None);
        assert_eq!(model_lod_label(0.996, true), None);
    }

    /// Final review Minor 3 (ledger L379): the readout names what the region view draws at, so
    /// it shows only while the scaled view is stretched; a pinned 0.75 on the globe (nothing
    /// scaled there) showed `Render scale 75% (pinned)`.
    #[test]
    fn the_render_scale_status_hides_where_nothing_is_scaled() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, FpsOverlayPlugin))
            .insert_resource(RenderScale::new(Some(0.75)))
            .init_resource::<ScaledView>();
        app.update();
        let mut status = app
            .world_mut()
            .query_filtered::<(&Text, &Visibility), With<RenderScaleStatus>>();
        assert_eq!(*status.single(app.world()).unwrap().1, Visibility::Hidden);
        app.insert_resource(ScaledView::stretched_for_test());
        app.update();
        let (text, visibility) = status.single(app.world()).unwrap();
        assert_eq!(text.0, "Render scale 75% (pinned)");
        assert_eq!(*visibility, Visibility::Inherited);
        // Back on the globe: hidden again.
        app.insert_resource(ScaledView::default());
        app.update();
        assert_eq!(*status.single(app.world()).unwrap().1, Visibility::Hidden);
    }

    #[test]
    fn a_pinned_noise_status_says_so_and_pinned_full_shows_nothing() {
        use crate::args::NoiseMode;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, FpsOverlayPlugin))
            .insert_resource(NoiseQuality::new(NoiseMode::Simple));
        app.update();
        let mut status = app
            .world_mut()
            .query_filtered::<(&Text, &Visibility), With<SimplifiedNoiseStatus>>();
        let (text, visibility) = status.single(app.world()).unwrap();
        assert_eq!(text.0, "Simplified noise (pinned)");
        assert_eq!(*visibility, Visibility::Inherited);

        for (quality, shown) in [
            (NoiseQuality::new(NoiseMode::Full), false),
            (NoiseQuality::pinned_at(0.4), true),
            (NoiseQuality::default(), false),
        ] {
            let pinned = quality.is_pinned();
            app.insert_resource(quality);
            app.update();
            let (text, visibility) = status.single(app.world()).unwrap();
            assert_eq!(
                *visibility,
                if shown {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                }
            );
            assert_eq!(
                text.0,
                if pinned {
                    "Simplified noise (pinned)"
                } else {
                    "Simplified noise"
                }
            );
        }
    }
}
