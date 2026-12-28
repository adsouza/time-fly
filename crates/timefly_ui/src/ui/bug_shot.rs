//! Bug shots (M3 Task 12): `F12` ([`SHOT_KEY`]) or the desktop's camera button saves the window as
//! a PNG named by where the fly is and how it looks, so the picture serves as a visual bug
//! report, with a JSON sidecar ([`ShotPose`]) of the full pose beside it; `--from-shot <json>`
//! starts the game at that pose ([`ShotRestore`]).
//!
//! - **The name** ([`shot_name`]): `timefly_<UTC yyyymmdd-hhmmss>_<lat>_<lon>_<alt>m_h<heading>
//!   _p<look pitch>_<era>y_<globe|region>.png`, e.g.
//!   `timefly_20261126-143005_22.870N_71.420E_8101m_h047_p15_0y_region.png`: the era frame's
//!   latitude and longitude to 3 decimals with their hemispheres, the altitude above sea level
//!   in whole metres, the true compass heading and the chase camera's look below the horizontal
//!   in whole degrees, and the era in whole years. Captures append a unique ID before `.png`
//!   so consecutive shots of the same place keep distinct pairs. [`parse_shot_name`] reads both forms.
//! - **The folder** ([`shot_folder`]): the pictures folder's `Time Fly`, or without one the
//!   data folder's `shots`. On the web the PNG is a browser download, and in place of the sidecar
//!   a link that opens the same view goes to the clipboard (`super::share_link`).
//! - **Timing.** A Bevy screenshot captures a frame a few frames after its request, so the name
//!   and the sidecar are fixed at the key press; a toast names the saved file's full path once
//!   the picture is written (never before, and hidden while a shot is pending, so no toast is
//!   in a picture). A press while a shot is still pending is ignored.
//! - **The repro** ([`ShotRestore`]): over the globe it waits for the globe to turn interactive,
//!   then sets the era, the fly and the view's drag offset; in a region it asks for the region
//!   (its spec is a function of the centre and the snapshot) and, once it is entered, puts the
//!   fly where it was. Either way the camera is then held at the saved pose
//!   ([`HeldCamera`], to the bit: its translation and rotation are restored, not re-derived)
//!   until the player's first input, so the repro frame is the shot's frame while the chase's
//!   glide catches up underneath. A transition in progress (the cloud, a hop) is not restored:
//!   the repro starts in the world that was on screen.

pub use crate::session::snapshot::*;
use std::path::{Path, PathBuf};

#[cfg(test)]
use crate::args::NoiseMode;
#[cfg(test)]
use crate::terrain::NoiseQuality;
#[cfg(test)]
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
#[cfg(test)]
use timefly_core::deep_time::YearsBp;
#[cfg(test)]
use timefly_core::flight::globe::{GLOBE_MIN_ALTITUDE_KM, GlobeFlight};
#[cfg(test)]
use timefly_core::geo::RenderDir;
#[cfg(test)]
use timefly_core::region::grid::RegionSpec;

use super::key_strip::{KeyStrip, STRIP_GAP_PX};
#[cfg(test)]
use super::position::ShotWorld;
use super::{BlocksCamera, PANEL_COLOR, TEXT_COLOR};
use crate::application::position::update_fly_place;
#[cfg(test)]
use crate::clock::LoadClock;
use crate::diagnostics::session::UtcTime;
#[cfg(test)]
use crate::fly_camera::{FlyChase, FlySystems};
#[cfg(test)]
use crate::globe_flight::{GlobeFlightState, GlobeFlightSystems, GlobeLook};
#[cfg(test)]
use crate::navigation::{NavPhase, Navigation};
#[cfg(test)]
use crate::region::{ActiveRegion, RegionRequested, RegionState};
#[cfg(test)]
use crate::render_origin::RenderOrigin;
#[cfg(test)]
use crate::scene::{GlobeCamera, GlobeRenderStatus};
#[cfg(test)]
use crate::time::GlobeTime;

/// The pictures folder's subfolder for bug shots.
pub const PICTURES_SUBFOLDER: &str = "Time Fly";
/// The data folder's subfolder for bug shots, without a pictures folder.
pub const DATA_SUBFOLDER: &str = "shots";
/// How long the toast shows (seconds).
const TOAST_S: f64 = 6.0;
/// Minimum bottom clearance before the slider has been measured (logical pixels).
const TOAST_BOTTOM_PX: f32 = 110.0;
/// A shot that has not resolved after this long no longer blocks the next (seconds).
const PENDING_GIVE_UP_S: f64 = 5.0;

/// Where bug shots go: `pictures/Time Fly`, or without a pictures folder `data/shots`; `None`
/// with neither.
pub fn shot_folder(pictures: Option<PathBuf>, data: Option<PathBuf>) -> Option<PathBuf> {
    pictures
        .map(|p| p.join(PICTURES_SUBFOLDER))
        .or_else(|| data.map(|d| d.join(DATA_SUBFOLDER)))
}

/// This machine's bug-shot folder ([`shot_folder`] of the user's pictures folder and the
/// game's data folder); `None` on the web, where shots are downloads.
pub fn default_shot_folder() -> Option<PathBuf> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let pictures =
            directories::UserDirs::new().and_then(|u| u.picture_dir().map(Path::to_path_buf));
        let data =
            directories::ProjectDirs::from("", "", "Time Fly").map(|p| p.data_dir().to_path_buf());
        shot_folder(pictures, data)
    }
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
}

/// The bug-shot folder; `None` on the web (downloads) or where the machine has none.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct ShotFolder(pub Option<PathBuf>);

impl Default for ShotFolder {
    fn default() -> Self {
        ShotFolder(default_shot_folder())
    }
}

/// What a bug shot captures: the primary window, or this image (a tour's offscreen target).
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct ShotTarget(pub Option<Handle<Image>>);

/// Asks for a bug shot this frame (the HUD's button; `F12` does the same).
#[derive(Message, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct ShotRequested;

/// The toast's text and when it was shown (real seconds).
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub(super) struct ShotToast {
    /// What became of the shot's link (`ui::share_link`), on a line of its own above `text`.
    link: Option<&'static str>,
    text: String,
    shown_at: Option<f64>,
}

/// When the pending shot was requested (real seconds).
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq)]
pub(super) struct ShotPending(pub(super) Option<f64>);

impl ShotPending {
    /// Whether a shot requested at some point is still unresolved at `now_s` (real seconds).
    pub(super) fn active(&self, now_s: f64) -> bool {
        self.0.is_some_and(|at| now_s - at < PENDING_GIVE_UP_S)
    }
}

#[derive(Component)]
pub(super) struct ToastText;

/// The toast's root node.
#[derive(Component)]
pub(super) struct ToastRoot;

#[derive(Component)]
struct ShotButton;

pub(super) struct BugShotPlugin;

impl Plugin for BugShotPlugin {
    #[tracing::instrument(name = "BugShotPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<ShotFolder>()
            .init_resource::<ShotTarget>()
            .init_resource::<LastShot>()
            .add_plugins(ToastUiPlugin)
            .add_message::<ShotRequested>()
            .add_systems(Update, take_shot.after(update_fly_place));
        // The web's corner has the button that also copies a link instead (`ui::share_link`).
        if !cfg!(target_arch = "wasm32") {
            app.add_systems(Startup, spawn_button);
        }
    }
}

/// The toast's node, state and systems (apart from taking a shot, so a test can lay it out).
pub(super) struct ToastUiPlugin;

impl Plugin for ToastUiPlugin {
    #[tracing::instrument(name = "ToastUiPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<ShotToast>()
            .init_resource::<ShotPending>()
            .add_systems(Startup, spawn_toast)
            .add_systems(PostUpdate, show_toast)
            .add_systems(PostUpdate, place_toast.before(bevy::ui::UiSystems::Prepare));
    }
}

/// A button in the window's top-right corner (Task 11c fix round 2, the owner's request), with
/// `right_of_it` more between it and the edge. The frame-rate readout is just left of them all.
pub(super) fn corner_button(right_of_it: u8) -> impl Bundle {
    (
        BlocksCamera,
        Node {
            position_type: PositionType::Absolute,
            top: px(super::GUTTER_PX),
            right: px(super::left_of_corner_buttons(right_of_it)),
            width: px(super::CORNER_BUTTON_PX.x),
            height: px(super::CORNER_BUTTON_PX.y),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(4)),
            ..default()
        },
        // Above the scene's UI, as the readout beside it.
        GlobalZIndex(10),
    )
}

/// A small camera drawn from boxes (the UI font has no camera glyph): a body, a lens and the
/// viewfinder's bump, in the [`corner_button`].
fn spawn_button(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Bug shot button"),
            ShotButton,
            corner_button(0),
            BackgroundColor(PANEL_COLOR),
        ))
        .with_children(|b| {
            b.spawn((
                Node {
                    width: px(16),
                    height: px(11),
                    margin: UiRect::top(px(2)),
                    border: UiRect::all(px(1.5)),
                    border_radius: BorderRadius::all(px(2)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BorderColor::all(TEXT_COLOR.with_alpha(0.85)),
                Pickable::IGNORE,
            ))
            .with_children(|body| {
                body.spawn((
                    Node {
                        width: px(5),
                        height: px(5),
                        border: UiRect::all(px(1.5)),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BorderColor::all(TEXT_COLOR.with_alpha(0.85)),
                    Pickable::IGNORE,
                ));
                body.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: px(-4),
                        left: px(3),
                        width: px(5),
                        height: px(3),
                        ..default()
                    },
                    BackgroundColor(TEXT_COLOR.with_alpha(0.85)),
                    Pickable::IGNORE,
                ));
            });
        })
        .observe(
            |_: On<PointerClick>, mut requests: MessageWriter<ShotRequested>| {
                requests.write(ShotRequested);
            },
        );
}

fn spawn_toast(mut commands: Commands) {
    commands.spawn((
        Name::new("Bug shot toast"),
        ToastRoot,
        // Over the key strip's layer (the strip has none), so the path is never under a chip.
        GlobalZIndex(1),
        // Above the slider and the key strip (`place_toast`), clear of the HUD's column.
        Node {
            position_type: PositionType::Absolute,
            bottom: px(TOAST_BOTTOM_PX),
            left: px(0),
            right: px(0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
        children![(
            ToastText,
            Text::default(),
            TextFont::from_font_size(13.0),
            TextColor(TEXT_COLOR),
            Node {
                padding: UiRect::axes(px(10), px(5)),
                max_width: percent(70),
                ..default()
            },
            BackgroundColor(PANEL_COLOR),
            Pickable::IGNORE,
        )],
    ));
}

impl ShotToast {
    pub(super) fn show(&mut self, text: String, now_s: f64) {
        self.link = None;
        self.show_picture(text, now_s);
    }

    /// Says what became of the shot's picture, below what is said of its link.
    pub(super) fn show_picture(&mut self, text: String, now_s: f64) {
        self.text = text;
        self.shown_at = Some(now_s);
    }

    /// Says what became of the shot's link, above what is said of its picture: either can be
    /// done first.
    pub(super) fn show_link(&mut self, text: &'static str, now_s: f64) {
        self.link = Some(text);
        self.shown_at = Some(now_s);
    }

    /// Drops what was said of an earlier shot.
    pub(super) fn clear(&mut self) {
        *self = ShotToast::default();
    }

    /// The lines as drawn.
    pub(super) fn text(&self) -> String {
        match self.link {
            Some(link) if self.text.is_empty() => link.to_string(),
            Some(link) => format!("{link}\n{}", self.text),
            None => self.text.clone(),
        }
    }
}

/// Puts the toast above the key strip's laid-out top when the strip is shown, and at
/// the measured slider top plus a gap when the strip is hidden.
fn place_toast(
    slider: Query<&ComputedNode, With<super::slider::SliderRoot>>,
    strip: Query<(&Node, &ComputedNode), With<KeyStrip>>,
    mut toast: Query<&mut Node, (With<ToastRoot>, Without<KeyStrip>)>,
) {
    let Ok(mut node) = toast.single_mut() else {
        return;
    };
    let above_strip = strip.iter().next().and_then(|(strip, computed)| {
        let Val::Px(bottom) = strip.bottom else {
            return None;
        };
        let height = computed.size.y * computed.inverse_scale_factor;
        (strip.display != Display::None && height > 0.0).then_some(bottom + height + STRIP_GAP_PX)
    });
    let above_slider = slider.iter().next().map_or(TOAST_BOTTOM_PX, |node| {
        super::GUTTER_PX + node.size.y * node.inverse_scale_factor + STRIP_GAP_PX
    });
    let bottom = px(above_strip
        .unwrap_or_default()
        .max(above_slider)
        .max(TOAST_BOTTOM_PX));
    if node.bottom != bottom {
        node.bottom = bottom;
    }
}

fn show_toast(
    toast: Res<ShotToast>,
    pending: Res<ShotPending>,
    time: Res<Time<Real>>,
    mut text: Single<(&mut Text, &ChildOf), With<ToastText>>,
    mut roots: Query<&mut Visibility>,
) {
    let (text, parent) = &mut *text;
    let now = time.elapsed_secs_f64();
    // Never in a picture: hidden while a shot is pending.
    let shooting = pending.active(now);
    let shown = !shooting && toast.shown_at.is_some_and(|at| now - at < TOAST_S);
    if toast.is_changed() {
        let next = toast.text();
        if text.0 != next {
            text.0 = next;
        }
    }
    if let Ok(mut visibility) = roots.get_mut(parent.parent()) {
        visibility.set_if_neq(if shown {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
}

/// `F12` or the button: fixes the name and writes the sidecar now (on the web `super::share_link`
/// copies a link instead), and asks for the picture, which resolves a few frames later.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn take_shot(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut requests: MessageReader<ShotRequested>,
    sources: ShotSources,
    folder: Res<ShotFolder>,
    target: Res<ShotTarget>,
    time: Res<Time<Real>>,
    mut pending: ResMut<ShotPending>,
    mut toast: ResMut<ShotToast>,
    mut last: ResMut<LastShot>,
    mut commands: Commands,
) {
    let asked = requests.read().count() > 0;
    if !(asked || keys.is_some_and(|k| k.just_pressed(SHOT_KEY))) {
        return;
    }
    let now = time.elapsed_secs_f64();
    if pending.active(now) {
        return;
    }
    let utc = UtcTime::from_unix_millis(crate::diagnostics::now_unix_millis());
    let Some(pose) = sources.pose(utc) else {
        toast.show(NOTHING_TO_SHOOT_TEXT.to_string(), now);
        return;
    };
    let png = match &folder.0 {
        Some(dir) => dir.join(&pose.file),
        None => PathBuf::from(&pose.file),
    };
    // On the web the shared link carries the pose (`ui::share_link`).
    if !cfg!(target_arch = "wasm32")
        && let Err(e) = save_sidecar(&png, &pose)
    {
        toast.show(shot_not_saved_text(&e), now);
        return;
    }
    info!(file = pose.file, world = ?pose.world, "bug shot requested");
    pending.0 = Some(now);
    toast.clear();
    *last = LastShot {
        pose: Some(pose),
        png: Some(png.clone()),
        saved: false,
    };
    let screenshot = match &target.0 {
        Some(image) => Screenshot::image(image.clone()),
        None => Screenshot::primary_window(),
    };
    let mut save = save_to_disk(png.clone());
    commands.spawn(screenshot).observe(
        move |captured: On<ScreenshotCaptured>,
              time: Res<Time<Real>>,
              mut pending: ResMut<ShotPending>,
              mut toast: ResMut<ShotToast>,
              mut last: ResMut<LastShot>| {
            save(captured);
            pending.0 = None;
            let now = time.elapsed_secs_f64();
            if cfg!(target_arch = "wasm32") || png_is_whole(&png) {
                if last.png.as_ref() == Some(&png) {
                    last.saved = true;
                }
                toast.show_picture(shot_saved_text(&png, cfg!(target_arch = "wasm32")), now);
            } else {
                drop_partial_shot(&png);
                toast.show_picture(shot_not_saved_text(&png.display().to_string()), now);
            }
        },
    );
}

/// Whether the picture at `path` was written to its end: Bevy's `save_to_disk` only logs a write
/// that fails, on a full disk for one, and leaves what it wrote. A PNG ends in its `IEND` chunk.
#[tracing::instrument(level = "debug", skip_all, ret)]
fn png_is_whole(path: &Path) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    const END: [u8; 12] = *b"\0\0\0\0IEND\xAE\x42\x60\x82";
    let mut tail = [0; 12];
    std::fs::File::open(path)
        .and_then(|mut f| {
            f.seek(SeekFrom::End(-12))?;
            f.read_exact(&mut tail)
        })
        .is_ok_and(|()| tail == END)
}

/// Removes what a shot that was not saved left: neither a half-written picture nor a pose alone
/// is a shot. Either may be missing.
#[tracing::instrument(level = "debug", skip_all, fields(png = %png.display()))]
fn drop_partial_shot(png: &Path) {
    for part in [png, &sidecar_path(png)] {
        let _ = std::fs::remove_file(part);
    }
}

/// The toast when there is no pose to shoot.
pub const NOTHING_TO_SHOOT_TEXT: &str = "Nothing to shoot yet";

/// The toast for a shot that was saved (native) or downloaded (`downloaded`, web).
pub fn shot_saved_text(png: &Path, downloaded: bool) -> String {
    let done = if downloaded {
        "Screenshot downloaded"
    } else {
        "Bug shot saved"
    };
    format!("{done}: {}", png.display())
}

/// The toast for a shot that was not saved, with the reason or the file.
pub fn shot_not_saved_text(detail: &str) -> String {
    format!("Bug shot not saved: {detail}")
}

/// Writes the sidecar beside `png`, into its folder, made if missing. A failure logs here, at the
/// file seam (spec §20).
#[tracing::instrument(level = "debug", skip(json), err(level = "warn"))]
fn write_sidecar(png: &Path, json: &str) -> Result<(), String> {
    use std::io::Write;
    std::fs::create_dir_all(png.parent().unwrap_or(Path::new("."))).map_err(|e| e.to_string())?;
    std::fs::File::create_new(sidecar_path(png))
        .and_then(|mut file| file.write_all(json.as_bytes()))
        .map_err(|e| e.to_string())
}

/// Where the pose beside the picture `png` is.
fn sidecar_path(png: &Path) -> PathBuf {
    let name = sidecar_name(&png.file_name().unwrap_or_default().to_string_lossy());
    png.with_file_name(name)
}

/// Saves the pose beside the picture; `Err` with the reason when it was not saved.
fn save_sidecar(png: &Path, pose: &ShotPose) -> Result<(), String> {
    let json = serde_json::to_string_pretty(pose).map_err(|e| {
        error!(error = %e, "bug shot: the sidecar did not serialise");
        e.to_string()
    })?;
    write_sidecar(png, &json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fly_camera::FlyState;
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    use proptest::prelude::*;

    /// A picture cut short, as by a full disk, is not a saved one.
    #[test]
    fn only_a_whole_picture_counts_as_saved() {
        let dir = tempfile::tempdir().unwrap();
        let png = dir.path().join("shot.png");
        assert!(!png_is_whole(&png), "no file");
        let picture = Image::new_fill(
            Extent3d {
                width: 40,
                height: 30,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &[9, 99, 199, 255],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::MAIN_WORLD,
        );
        picture.try_into_dynamic().unwrap().save(&png).unwrap();
        assert!(png_is_whole(&png));
        let bytes = std::fs::read(&png).unwrap();
        for len in [0, 5, bytes.len() - 1] {
            std::fs::write(&png, &bytes[..len]).unwrap();
            assert!(!png_is_whole(&png), "{len} bytes");
        }
    }

    fn circular_gap(a: f64, b: f64) -> f64 {
        let d = (a - b).rem_euclid(360.0);
        d.min(360.0 - d)
    }

    proptest! {
        #[test]
        fn shot_names_parse_back_to_the_pose(
            millis in 0u64..4_102_444_800_000,
            lat in prop_oneof![-90.0f64..=90.0, Just(-0.0002), Just(90.0), Just(-90.0)],
            lon in prop_oneof![-180.0f64..=180.0, Just(180.0), Just(-179.9999)],
            altitude in prop_oneof![-500.0f64..60_000.0, 1.0e6f64..4.0e7],
            heading in prop_oneof![0.0f64..360.0, Just(359.7), Just(0.0)],
            pitch in -90.0f64..=90.0,
            era in prop_oneof![0.0f64..=540.0e6, Just(0.0), Just(21_000.4)],
            region in any::<bool>(),
        ) {
            let world = if region { ShotWorld::Region } else { ShotWorld::Globe };
            let utc = UtcTime::from_unix_millis(millis);
            let name = ShotName {
                utc,
                lat_deg: lat,
                lon_deg: lon,
                altitude_m: altitude,
                heading_deg: heading,
                look_pitch_deg: pitch,
                era_years: era,
                world,
            };
            let file = shot_name(&name);
            prop_assert!(file.ends_with(".png") && !file.contains(' ') && !file.contains('/'));
            let back = parse_shot_name(&file).expect(&file);
            let half = 0.5 * 10f64.powi(-(NAME_DECIMALS as i32)) + 1e-9;
            prop_assert!((back.lat_deg - lat).abs() <= half, "{file}");
            prop_assert!((back.lon_deg - lon).abs() <= half, "{file}");
            prop_assert!((back.altitude_m - altitude).abs() <= 0.5, "{file}");
            prop_assert!(circular_gap(back.heading_deg, heading) <= 0.5 + 1e-9, "{file}");
            prop_assert!((back.look_pitch_deg - pitch).abs() <= 0.5, "{file}");
            prop_assert!((back.era_years - era).abs() <= 0.5, "{file}");
            prop_assert_eq!(back.world, world);
            prop_assert_eq!(back.utc, UtcTime { millis: 0, ..utc });
        }
    }

    #[test]
    fn a_shot_name_reads_as_the_brief_gives_it() {
        let name = ShotName {
            utc: UtcTime::from_unix_millis(1_795_703_405_000),
            lat_deg: 22.87,
            lon_deg: 71.42,
            altitude_m: 8_100.6,
            heading_deg: 47.2,
            look_pitch_deg: 15.0,
            era_years: 0.0,
            world: ShotWorld::Region,
        };
        assert_eq!(
            shot_name(&name),
            "timefly_20261126-143005_22.870N_71.420E_8101m_h047_p15_0y_region.png"
        );
        assert_eq!(
            sidecar_name(&shot_name(&name)),
            "timefly_20261126-143005_22.870N_71.420E_8101m_h047_p15_0y_region.json"
        );
        for bad in [
            "timefly_20261126-143005_22.870N_71.420E_8101m_h047_p15_0y_moon.png",
            "timefly_20261126-143005_22.870X_71.420E_8101m_h047_p15_0y_region.png",
            "timefly_2026112-143005_22.870N_71.420E_8101m_h047_p15_0y_region.png",
            "shot_20261126-143005_22.870N_71.420E_8101m_h047_p15_0y_region.png",
            "timefly_20261126-143005_22.870N_71.420E_8101m_h047_p15_region.png",
        ] {
            assert_eq!(parse_shot_name(bad), None, "{bad}");
        }
    }

    /// A region shot's sidecar with values that need every bit of an f64.
    fn region_pose() -> ShotPose {
        let spec = RegionSpec {
            sea_level_anomaly_m: -120.123_456_789_012_34,
            ..RegionSpec::new(
                RenderDir(DVec3::new(0.1, 0.7, -0.3).normalize()),
                YearsBp(21_000.333_333_333_332),
                crate::region::REGION_SEED,
            )
        };
        let fly = FlyState {
            pos_m: DVec3::new(12_345.678, 8_100.25, -98_765.43),
            yaw: 0.123_456_7,
            pitch: -0.333_333_3,
            ..Default::default()
        };
        let place = super::super::position::region_place(&fly, &spec);
        let camera = Transform::from_xyz(12_000.1, 9_000.2, -97_000.3)
            .looking_at(Vec3::new(12_345.678, 8_100.25, -98_765.43), Vec3::Y);
        let mut globe = GlobeFlight::start(-33.912_345_678_9, 151.198_765_432_1);
        globe.altitude_km = 12_345.678_901_234;
        shot_pose(ShotInputs {
            place,
            globe,
            look_offset_deg: -std::f64::consts::PI,
            region: Some((&spec, fly)),
            camera: CameraShot::of(&camera),
            utc: UtcTime::from_unix_millis(1_795_703_405_123),
            build: "0.1.0 (abc1234, release, aarch64-apple-darwin; system-spans)",
            session_id: "0123abcd",
            noise: None,
            render_scale: None,
            window: WindowShot {
                width: 2560,
                height: 1440,
                scale_factor: 2.0,
            },
        })
    }

    #[test]
    fn region_camera_round_trip_preserves_millimetres_after_recentring() {
        let origin = RenderOrigin {
            origin_m: bevy::math::DVec2::new(150_000.0, -150_000.0),
        };
        let draw = Transform::from_xyz(0.006, 9.0, -0.004);
        let shot = CameraShot::from_render(&draw, origin);
        let saved: CameraShot =
            serde_json::from_str(&serde_json::to_string(&shot).unwrap()).unwrap();
        assert_eq!(saved.at_origin(origin), draw);
        let other = RenderOrigin {
            origin_m: origin.origin_m + bevy::math::DVec2::splat(100.0),
        };
        assert_eq!(
            saved.at_origin(other).translation,
            origin.to_render(origin.to_local(draw.translation)) - Vec3::new(100.0, 0.0, 100.0)
        );
    }

    #[test]
    fn shots_at_the_same_place_and_instant_get_distinct_file_pairs() {
        let first = region_pose();
        let second = region_pose();
        assert_ne!(first.file, second.file);
        assert_ne!(sidecar_name(&first.file), sidecar_name(&second.file));
        let name = parse_shot_name(&first.file).unwrap();
        assert_eq!(parse_shot_name(&second.file), Some(name));
    }

    #[test]
    fn the_sidecar_round_trips() {
        let pose = region_pose();
        let json = serde_json::to_string_pretty(&pose).unwrap();
        let back: ShotPose = serde_json::from_str(&json).unwrap();
        assert_eq!(back, pose);
        // It holds what the brief lists, and the name it gives agrees with it.
        let region = back.region.as_ref().unwrap();
        assert_eq!(region.spec().sea_level_anomaly_m, -120.123_456_789_012_34);
        assert_eq!(
            region.fly().pos_m,
            DVec3::new(12_345.678, 8_100.25, -98_765.43)
        );
        assert_eq!(back.fly_position, region.fly_pos_m);
        assert_eq!(back.globe.look_offset_deg, -std::f64::consts::PI);
        assert_eq!(back.build_sha, crate::diagnostics::session::BUILD_SHA);
        assert_eq!((back.window.width, back.window.height), (2560, 1440));
        assert_eq!(back.session_id, "0123abcd");
        assert_eq!(back.utc, "2026-11-26T14:30:05.123Z");
        let name = parse_shot_name(&back.file).unwrap();
        assert_eq!(name.world, ShotWorld::Region);
        assert!((name.lat_deg - back.lat_deg).abs() <= 0.0005);
        assert!((name.era_years - 21_000.0).abs() < 1e-9);
        // The camera's transform comes back to the bit.
        let camera = Transform::from_xyz(12_000.1, 9_000.2, -97_000.3)
            .looking_at(Vec3::new(12_345.678, 8_100.25, -98_765.43), Vec3::Y);
        assert_eq!(back.camera.transform(), camera);
        // A file that is not a sidecar, or a newer one, is refused.
        let dir = std::env::temp_dir().join(format!("timefly-shot-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("pose.json");
        std::fs::write(&path, &json).unwrap();
        assert_eq!(load_shot(&path).unwrap(), pose.clone());
        std::fs::write(&path, json.replace("\"version\": 1", "\"version\": 2")).unwrap();
        assert!(matches!(load_shot(&path), Err(SnapshotError::Version(2))));
        assert!(matches!(
            parse_shot(r#"{"version":42,"different_schema":true}"#),
            Err(SnapshotError::Version(42))
        ));
        let mut broken = pose.clone();
        broken.camera.rotation = [0.; 4];
        std::fs::write(&path, serde_json::to_vec(&broken).unwrap()).unwrap();
        assert!(matches!(
            load_shot(&path),
            Err(SnapshotError::InvalidPose(
                crate::session::snapshot::PoseError::Rotation
            ))
        ));
        let mut versioned = pose.clone();
        versioned.generation = Some(crate::region::GenerationContract {
            generator: crate::region::GENERATOR_VERSION,
            globe_sha256: "a".repeat(64),
            ..default()
        });
        let decoded = parse_shot(&serde_json::to_string(&versioned).unwrap()).unwrap();
        assert_eq!(decoded, versioned);
        let mut legacy = serde_json::to_value(&pose).unwrap();
        legacy.as_object_mut().unwrap().remove("noise");
        legacy.as_object_mut().unwrap().remove("render_scale");
        let migrated = RestorePose::from(parse_shot(&legacy.to_string()).unwrap());
        assert_eq!(migrated, RestorePose::from(pose.clone()));
        std::fs::write(&path, "{}").unwrap();
        assert!(load_shot(&path).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn with_noise(noise: Option<NoiseShot>) -> ShotPose {
        ShotPose {
            noise,
            ..region_pose()
        }
    }

    #[test]
    fn the_sidecar_round_trips_the_noise_state() {
        let pose = with_noise(Some(NoiseShot {
            mode: "adaptive".to_string(),
            reduction: 0.375,
        }));
        let json = serde_json::to_string_pretty(&pose).unwrap();
        let back: ShotPose = serde_json::from_str(&json).unwrap();
        assert_eq!(back, pose);
        assert_eq!(back.noise.unwrap().reduction, 0.375);
        assert_eq!(back.version, SIDECAR_VERSION);
    }

    #[test]
    fn a_shot_names_the_noise_state_it_was_taken_in() {
        let shot = |q: &NoiseQuality| {
            let n = noise_shot(q);
            (n.mode, n.reduction)
        };
        assert_eq!(
            shot(&NoiseQuality::default()),
            ("adaptive".to_string(), 0.0)
        );
        assert_eq!(
            shot(&NoiseQuality::new(NoiseMode::Simple)),
            ("simple".to_string(), 1.0)
        );
        assert_eq!(
            shot(&NoiseQuality::new(NoiseMode::Full)),
            ("full".to_string(), 0.0)
        );
    }

    #[test]
    fn an_old_sidecar_without_noise_loads_and_restores_nothing() {
        let mut value = serde_json::to_value(with_noise(None)).unwrap();
        assert!(value.as_object_mut().unwrap().remove("noise").is_some());
        let pose: ShotPose = serde_json::from_value(value).unwrap();
        assert_eq!(pose.noise, None);
        let quality = repro_noise(NoiseMode::Adaptive, &pose);
        assert_eq!(quality.label(), "adaptive");
    }

    #[test]
    fn a_repro_pins_the_shots_reduction_and_an_explicit_noise_flag_wins() {
        let pose = with_noise(Some(NoiseShot {
            mode: "adaptive".to_string(),
            reduction: 0.37,
        }));
        let restored = repro_noise(NoiseMode::Adaptive, &pose);
        assert_eq!(restored.reduction(), 0.37);
        assert_eq!(restored.label(), "pinned at 0.37");
        for (mode, want) in [(NoiseMode::Full, 0.0), (NoiseMode::Simple, 1.0)] {
            let chosen = repro_noise(mode, &pose);
            assert_eq!(chosen.reduction(), want, "{mode:?}");
            assert_eq!(chosen.mode(), mode);
        }
    }

    #[test]
    fn the_sidecar_round_trips_the_render_scale_and_an_old_one_restores_none() {
        let pose = ShotPose {
            render_scale: Some(0.75),
            ..region_pose()
        };
        let json = serde_json::to_string_pretty(&pose).unwrap();
        let back: ShotPose = serde_json::from_str(&json).unwrap();
        assert_eq!(back.render_scale, Some(0.75));
        let mut value = serde_json::to_value(&pose).unwrap();
        assert!(
            value
                .as_object_mut()
                .unwrap()
                .remove("render_scale")
                .is_some()
        );
        let old: ShotPose = serde_json::from_value(value).unwrap();
        assert_eq!(old.render_scale, None);
        assert_eq!(repro_render_scale(None, &old).label(), "dynamic");
    }

    #[test]
    fn a_repro_pins_the_shots_render_scale_and_an_explicit_flag_wins() {
        let pose = ShotPose {
            render_scale: Some(0.8),
            ..region_pose()
        };
        let restored = repro_render_scale(None, &pose);
        assert_eq!(
            (restored.scale(), restored.label().as_str()),
            (0.8, "pinned at 0.80")
        );
        let flag = crate::args::parse_launch_args(["--render-scale=0.6".to_string()]).render_scale;
        assert_eq!(repro_render_scale(flag, &pose).scale(), 0.6);
    }

    /// Final review Minor 3 (ledger L380): neither rung of the quality ladder exists on the
    /// globe, so a globe shot records no noise and no render scale (it recorded the globe's
    /// `Some(1.0)` and full detail), and a globe repro leaves both dynamic, an older globe
    /// sidecar that recorded them included. A region shot still records and pins both.
    #[test]
    fn a_globe_shot_records_and_pins_neither_rung_of_the_ladder() {
        let noise = NoiseShot {
            mode: "adaptive".to_string(),
            reduction: 0.0,
        };
        let globe = GlobeFlight::start(10.0, 20.0);
        let inputs = |world: ShotWorld| ShotInputs {
            place: match world {
                ShotWorld::Globe => super::super::position::globe_place(&globe, 0.0, YearsBp(0.0)),
                ShotWorld::Region => {
                    let mut place = super::super::position::globe_place(&globe, 0.0, YearsBp(0.0));
                    place.world = ShotWorld::Region;
                    place
                }
            },
            globe,
            look_offset_deg: 0.0,
            region: None,
            camera: CameraShot::of(&Transform::IDENTITY),
            utc: UtcTime::from_unix_millis(0),
            build: "test",
            session_id: "test",
            noise: Some(noise.clone()),
            render_scale: Some(1.0),
            window: WindowShot {
                width: 1280,
                height: 720,
                scale_factor: 1.0,
            },
        };
        let on_globe = shot_pose(inputs(ShotWorld::Globe));
        assert_eq!((&on_globe.noise, on_globe.render_scale), (&None, None));
        let in_region = shot_pose(inputs(ShotWorld::Region));
        assert_eq!(in_region.noise.as_ref(), Some(&noise));
        assert_eq!(in_region.render_scale, Some(1.0));

        // An older globe sidecar that recorded both: the repro still adapts.
        let old_globe = ShotPose {
            world: ShotWorld::Globe,
            noise: Some(noise.clone()),
            render_scale: Some(1.0),
            ..region_pose()
        };
        assert_eq!(
            repro_noise(NoiseMode::Adaptive, &old_globe).label(),
            "adaptive"
        );
        assert_eq!(repro_render_scale(None, &old_globe).label(), "dynamic");
        // Flags still pin on the globe.
        assert_eq!(repro_noise(NoiseMode::Simple, &old_globe).reduction(), 1.0);
        let flag = crate::args::parse_launch_args(["--render-scale=0.6".to_string()]).render_scale;
        assert_eq!(repro_render_scale(flag, &old_globe).scale(), 0.6);
        // A region repro pins the shot's own.
        let region = ShotPose {
            world: ShotWorld::Region,
            ..old_globe
        };
        assert_eq!(
            repro_noise(NoiseMode::Adaptive, &region).label(),
            "full (pinned)"
        );
        assert_eq!(repro_render_scale(None, &region).label(), "pinned at 1.00");
    }

    #[test]
    fn a_repro_window_is_the_shots_logical_size() {
        // A Retina shot: 2560 × 1440 physical at 2×. `--window` is logical (bevy_winit makes a
        // `LogicalSize`), so the repro asks for 1280 × 720, not 2560 × 1440.
        let pose = region_pose();
        assert_eq!(
            (
                pose.window.width,
                pose.window.height,
                pose.window.scale_factor
            ),
            (2560, 1440, 2.0)
        );
        let mut args = crate::args::LaunchArgs::default();
        repro_window(&mut args, &pose);
        assert_eq!(args.window, Some((1280, 720)));
        // `--window` wins.
        let mut args = crate::args::LaunchArgs {
            window: Some((800, 600)),
            ..Default::default()
        };
        repro_window(&mut args, &pose);
        assert_eq!(args.window, Some((800, 600)));
        // Odd sizes and fractional factors round; an unknown size or factor is safe.
        let shot = |width, height, scale_factor| WindowShot {
            width,
            height,
            scale_factor,
        };
        assert_eq!(shot(1281, 721, 1.0).logical_size(), Some((1281, 721)));
        assert_eq!(shot(3000, 2000, 1.5).logical_size(), Some((2000, 1333)));
        assert_eq!(shot(0, 0, 1.0).logical_size(), None);
        assert_eq!(shot(1280, 720, 0.0).logical_size(), Some((1280, 720)));
        assert_eq!(shot(1280, 720, f32::NAN).logical_size(), Some((1280, 720)));
    }

    #[test]
    fn the_shot_folder_falls_back_without_a_pictures_dir() {
        let pictures = PathBuf::from("/home/someone/Pictures");
        let data = PathBuf::from("/home/someone/.local/share/timefly");
        assert_eq!(
            shot_folder(Some(pictures.clone()), Some(data.clone())),
            Some(pictures.join("Time Fly"))
        );
        assert_eq!(
            shot_folder(None, Some(data.clone())),
            Some(data.join("shots"))
        );
        assert_eq!(shot_folder(None, None), None);
        // This machine has one of the two (native): the default is one of them.
        #[cfg(not(target_arch = "wasm32"))]
        {
            let folder = default_shot_folder().expect("a pictures or data folder");
            assert!(
                folder.ends_with("Time Fly") || folder.ends_with("shots"),
                "{folder:?}"
            );
        }
    }

    #[test]
    fn region_centres_match_up_to_rounding() {
        let c = DVec3::new(0.1, 0.7, -0.3).normalize();
        assert_ne!(c.normalize(), c);
        assert!(same_centre(RenderDir(c), RenderDir(c.normalize())));
        // 10 m on the Earth is another region.
        let moved = (c + c.any_orthonormal_vector() * (10.0 / 6_371_000.0)).normalize();
        assert!(!same_centre(RenderDir(c), RenderDir(moved)));
        // So is the antipode, and a spec differing in anything else.
        assert!(!same_centre(RenderDir(c), RenderDir(-c)));
        let saved = region_pose().region.unwrap().spec();
        let generated = RegionSpec {
            center: RenderDir(saved.center.0.normalize()),
            ..saved
        };
        assert!(same_spec(&generated, &saved));
        assert!(!same_spec(
            &RegionSpec {
                inner_res: saved.inner_res + 1,
                ..generated
            },
            &saved
        ));
    }

    mod apps {
        use std::sync::Arc;
        use std::time::Duration;

        use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
        use bevy::time::TimeUpdateStrategy;
        use timefly_core::flight::globe::{GlobeInput, globe_fly_step};
        use timefly_core::region::grid::{Field, RegionGrid};
        use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};

        use super::*;
        use crate::diagnostics::DiagnosticsContext;
        use crate::globe_flight::GlobeFlightPlugin;
        use crate::ui::position::FlyPlace;

        const STEP: Duration = Duration::from_micros(16_667);

        /// The globe flight and the HUD's place (`hud`: the whole HUD with bug shots), with a
        /// globe camera, at 60 fps.
        fn globe_app(hud: bool) -> (App, Entity) {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .insert_resource(TimeUpdateStrategy::ManualDuration(STEP))
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<ButtonInput<MouseButton>>()
                .init_resource::<AccumulatedMouseMotion>()
                .init_resource::<AccumulatedMouseScroll>()
                .init_resource::<DiagnosticsContext>()
                .init_resource::<GlobeTime>()
                .init_resource::<FlyState>()
                .init_resource::<FlyChase>()
                .add_plugins(GlobeFlightPlugin)
                .add_plugins(ShotRestorePlugin);
            if hud {
                app.add_plugins((
                    crate::ui::altitude::AltitudeOverlayPlugin,
                    crate::ui::position::PositionOverlayPlugin,
                    BugShotPlugin,
                ));
            } else {
                app.init_resource::<FlyPlace>()
                    .init_resource::<crate::ui::position::FlyMotion>()
                    .add_systems(
                        Update,
                        crate::ui::position::update_fly_place
                            .after(FlySystems::Apply)
                            .after(GlobeFlightSystems::Apply),
                    );
            }
            let camera = app
                .world_mut()
                .spawn((
                    GlobeCamera,
                    Camera::default(),
                    Projection::Perspective(PerspectiveProjection {
                        aspect_ratio: 16.0 / 9.0,
                        ..default()
                    }),
                    Transform::default(),
                ))
                .id();
            (app, camera)
        }

        fn camera(app: &App, entity: Entity) -> Transform {
            *app.world().get::<Transform>(entity).unwrap()
        }

        /// The button takes the window's top-right corner (fix round 2, the owner's request),
        /// above the scene's input, and keeps its click observer.
        #[test]
        fn the_shot_button_sits_in_the_top_right_corner() {
            use crate::ui::{CORNER_BUTTON_PX, GUTTER_PX};
            let (mut app, _) = globe_app(true);
            app.update();
            let world = app.world_mut();
            let mut q = world.query_filtered::<(Entity, &Node, Has<BlocksCamera>, Option<&ChildOf>), With<ShotButton>>();
            let (button, node, blocks, parent) = q.single(world).unwrap();
            assert_eq!(node.position_type, PositionType::Absolute);
            assert_eq!((node.top, node.right), (px(GUTTER_PX), px(GUTTER_PX)));
            assert_eq!(
                (node.width, node.height),
                (px(CORNER_BUTTON_PX.x), px(CORNER_BUTTON_PX.y))
            );
            assert!(blocks, "the button keeps the pointer from the camera");
            assert!(parent.is_none(), "a root node, not in the HUD's column");
            // Its click observer (it writes ShotRequested) comes with it.
            assert!(
                app.world()
                    .get::<bevy::ecs::observer::ObservedBy>(button)
                    .is_some_and(|o| !o.get().is_empty()),
                "the click observer"
            );
        }

        #[test]
        fn f12_fixes_the_name_and_the_sidecar_at_the_press() {
            let dir = std::env::temp_dir().join(format!("timefly-f12-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            let (mut app, _) = globe_app(true);
            app.insert_resource(ShotFolder(Some(dir.clone())));
            app.insert_resource(GlobeTime::at(YearsBp(66.0e6)));
            app.update();
            app.update();
            let screenshots = |app: &mut App| {
                let world = app.world_mut();
                world.query::<&Screenshot>().iter(world).count()
            };
            assert_eq!(screenshots(&mut app), 0);
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(SHOT_KEY);
            app.update();
            let last = app.world().resource::<LastShot>().clone();
            let pose = last.pose.expect("a shot was taken");
            let png = last.png.unwrap();
            assert_eq!(png, dir.join(&pose.file));
            // The sidecar is on disk already, the name agrees with the HUD's place, and the
            // picture is asked for (it resolves frames later).
            let sidecar = dir.join(sidecar_name(&pose.file));
            assert_eq!(load_shot(&sidecar).unwrap(), pose.clone());
            let place = app.world().resource::<FlyPlace>().0.unwrap();
            let name = parse_shot_name(&pose.file).unwrap();
            assert_eq!(name.world, ShotWorld::Globe);
            assert!((name.lat_deg - place.lat_deg).abs() <= 0.0005);
            assert_eq!(name.era_years, 66.0e6);
            assert_eq!(screenshots(&mut app), 1);
            // No toast until the picture is written: it would be in the picture.
            assert_eq!(app.world().resource::<ShotToast>().shown_at, None);
            // A second press while the first is pending is ignored; the button asks the same.
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .release(SHOT_KEY);
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(SHOT_KEY);
            app.world_mut().write_message(ShotRequested);
            app.update();
            assert_eq!(screenshots(&mut app), 1);
            std::fs::remove_dir_all(&dir).unwrap();
        }

        #[test]
        fn a_legacy_globe_shot_below_the_floor_restores_at_the_floor_and_waits_for_input() {
            use crate::navigation::RegionNavigationPlugin;
            use crate::region::RegionPlugin;
            use bevy::{asset::AssetPlugin, state::app::StatesPlugin};

            let (mut app, _) = globe_app(false);
            let mut pose = region_pose();
            pose.world = ShotWorld::Globe;
            pose.region = None;
            pose.globe.altitude_km = timefly_core::flight::altitudes::DIVE_ALTITUDE_KM - 1.0;
            app.add_plugins((
                StatesPlugin,
                AssetPlugin::default(),
                RegionPlugin,
                crate::time::TimePlugin,
                RegionNavigationPlugin,
            ))
            .insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 })
            .insert_resource(ShotRestore::new(pose));
            for _ in 0..10 {
                app.update();
                assert!(app.world().resource::<ShotRestore>().placed());
                assert_eq!(app.world().resource::<Navigation>().phase, NavPhase::Globe);
                assert_eq!(
                    app.world().resource::<GlobeFlightState>().0.altitude_km,
                    GLOBE_MIN_ALTITUDE_KM
                );
            }
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::ArrowRight);
            app.update();
            assert!(matches!(
                app.world().resource::<Navigation>().phase,
                NavPhase::Diving { .. }
            ));
        }

        #[test]
        fn from_shot_restores_the_pose() {
            // A shot mid-turn: the chase camera's glide still swinging, so the camera is not
            // where the chase wants it; the repro must restore the camera, not re-derive it.
            let (mut app, entity) = globe_app(false);
            app.insert_resource(GlobeTime::at(YearsBp(250.0e6)));
            let mut flight = GlobeFlight::start(-22.0, -18.0);
            flight.altitude_km = 3_000.0;
            app.world_mut().resource_mut::<GlobeFlightState>().0 = flight;
            app.world_mut().resource_mut::<GlobeLook>().offset_deg = 0.0;
            app.update();
            for _ in 0..5 {
                let mut f = app.world().resource::<GlobeFlightState>().0;
                f = globe_fly_step(
                    f,
                    GlobeInput {
                        forward: 1.0,
                        strafe: 0.0,
                        turn_rad: 0.05,
                        climb: 0.5,
                        scroll_climb: 0.0,
                        dt_s: STEP.as_secs_f64(),
                    },
                );
                app.world_mut().resource_mut::<GlobeFlightState>().0 = f;
                app.update();
            }
            let place = app
                .world()
                .resource::<FlyPlace>()
                .0
                .expect("the globe shows the fly");
            let shot_camera = camera(&app, entity);
            let wanted = timefly_core::flight::chase::globe_chase_pose(
                &app.world().resource::<GlobeFlightState>().0,
                0.0,
            );
            assert!(
                (shot_camera.translation.as_dvec3() - wanted.eye).length() > 1.0,
                "the fixture must catch the glide mid-swing"
            );
            let pose = shot_pose(ShotInputs {
                place,
                globe: app.world().resource::<GlobeFlightState>().0,
                look_offset_deg: app.world().resource::<GlobeLook>().offset_deg,
                region: None,
                camera: CameraShot::of(&shot_camera),
                utc: UtcTime::from_unix_millis(0),
                build: "test",
                session_id: "test",
                noise: None,
                render_scale: None,
                window: WindowShot {
                    width: 1280,
                    height: 720,
                    scale_factor: 1.0,
                },
            });
            // Through the file, as `--from-shot` reads it.
            let pose: ShotPose =
                serde_json::from_str(&serde_json::to_string(&pose).unwrap()).unwrap();

            // A fresh game: nothing happens until the globe is interactive.
            #[derive(Resource, Default)]
            struct Changes(Vec<crate::time::TimeChanged>);
            let (mut app, entity) = globe_app(false);
            app.insert_resource(GlobeRenderStatus::PreparingGpu)
                .insert_resource(ShotRestore::new(pose.clone()))
                .init_resource::<Changes>()
                .add_systems(
                    Last,
                    |mut seen: ResMut<Changes>, mut r: MessageReader<crate::time::TimeChanged>| {
                        seen.0.extend(r.read().copied());
                    },
                );
            app.update();
            assert!(!app.world().resource::<ShotRestore>().placed());
            assert_eq!(app.world().resource::<GlobeTime>().years(), YearsBp(0.0));
            *app.world_mut().resource_mut::<GlobeRenderStatus>() =
                GlobeRenderStatus::Interactive { first_frame: 1 };
            for _ in 0..30 {
                app.update();
                let restored = app.world().resource::<ShotRestore>().placed();
                assert!(restored);
                // Same era, same fly, same drag offset.
                assert_eq!(
                    app.world().resource::<GlobeTime>().years(),
                    YearsBp(250.0e6)
                );
                let f = app.world().resource::<GlobeFlightState>().0;
                assert_eq!(f.dir.to_array(), pose.globe.dir);
                assert_eq!(f.heading.to_array(), pose.globe.heading);
                assert_eq!(f.altitude_km, pose.globe.altitude_km);
                assert_eq!(app.world().resource::<GlobeLook>().offset_deg, 0.0);
                // The same camera, every frame while nothing is pressed.
                let c = CameraShot::of(&camera(&app, entity));
                let gap = |a: [f64; 3], b: [f64; 3]| {
                    (DVec3::from_array(a) - DVec3::from_array(b)).length()
                };
                assert!(gap(c.eye, pose.camera.eye) < 1e-6, "eye {:?}", c.eye);
                assert!(
                    gap(c.target, pose.camera.target) < 1e-6,
                    "target {:?}",
                    c.target
                );
                assert!(gap(c.up, pose.camera.up) < 1e-6);
                // And the HUD reads the same place.
                let p = app.world().resource::<FlyPlace>().0.unwrap();
                assert_eq!((p.lat_deg, p.lon_deg), (pose.lat_deg, pose.lon_deg));
                assert_eq!(p.heading_deg, pose.heading_deg);
                assert_eq!(p.look_pitch_deg, pose.look_pitch_deg);
            }
            // Through the central writer: one change, named as the restore's.
            assert_eq!(
                app.world().resource::<Changes>().0,
                [crate::time::TimeChanged {
                    from: YearsBp(0.0),
                    to: YearsBp(250.0e6),
                    cause: crate::time::TimeChangeCause::Restore,
                }]
            );
            // The first key lets the chase take over again (F12 does not).
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(SHOT_KEY);
            app.update();
            assert!(app.world().get_resource::<HeldCamera>().is_some());
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::ArrowRight);
            app.update();
            assert!(app.world().get_resource::<HeldCamera>().is_none());
        }

        /// The region pipeline's stand-in: an enter request becomes the region `spec_for` builds
        /// (it normalises the direction again), with the shot's other fields. In `Last`: test
        /// messages are read with a reader there.
        fn enter_requested(
            mut requests: MessageReader<RegionRequested>,
            restore: Res<ShotRestore>,
            mut commands: Commands,
        ) {
            let Some(saved) = restore.pose.region.as_ref() else {
                return;
            };
            for (request, id) in requests.read_with_id() {
                let spec = RegionSpec {
                    center: RenderDir(request.era_dir.0.normalize_or_zero()),
                    snapshot: request.snapshot,
                    ..saved.0
                };
                let field = |size_m| Field::dry(2, size_m, vec![0.0; 4], vec![[0; 4]; 4]);
                commands.write_message(crate::region::shown_fixture(id.id, spec));
                commands.insert_resource(ActiveRegion {
                    grid: Arc::new(RegionGrid {
                        spec,
                        inner: field(REGION_SIZE_M),
                        apron: field(APRON_SIZE_M),
                        boulders: Vec::new(),
                    }),
                    frame: spec.frame(),
                });
            }
        }

        #[test]
        fn from_shot_enters_its_region() {
            // A centre that `spec_for`'s second normalisation moves in the last bits (as about a
            // third of unit vectors do): the region it generates is still the shot's.
            let pose = region_pose();
            let saved = pose.region.clone().expect("a region shot");
            let c = DVec3::from_array(saved.center);
            assert_ne!(
                c.normalize(),
                c,
                "the fixture's centre must move when normalised again"
            );
            assert_eq!(pose.world, ShotWorld::Region);
            let (mut app, _) = globe_app(false);
            app.add_systems(Last, enter_requested)
                .insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 })
                .insert_resource(ShotRestore::new(pose.clone()));
            for _ in 0..10 {
                app.update();
            }
            let generated = app.world().resource::<ActiveRegion>().grid.spec.center.0;
            assert_ne!(generated, c, "the stand-in must generate the moved centre");
            assert!(
                app.world().resource::<ShotRestore>().placed(),
                "the repro never entered its region"
            );
            assert_eq!(*app.world().resource::<FlyState>(), saved.fly());
            assert_eq!(
                app.world().resource::<GlobeTime>().years(),
                YearsBp(pose.era_years)
            );
            let held = *app.world().resource::<HeldCamera>();
            assert_eq!(held.world, ShotWorld::Region);
            assert_eq!(held.camera, pose.camera);
        }

        #[test]
        fn from_shot_gives_up_on_a_region_that_does_not_come() {
            let stage = |app: &App| app.world().resource::<ShotRestore>().stage;
            let asked = |state: Option<RegionState>| {
                let (mut app, _) = globe_app(false);
                app.insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 })
                    .insert_resource(ShotRestore::new(region_pose()));
                if let Some(state) = state {
                    app.insert_resource(State::new(state));
                }
                app.update();
                assert_eq!(stage(&app), RestoreStage::Requested);
                app
            };
            // On the globe before the request is read: still waiting.
            let mut app = asked(Some(RegionState::Globe));
            app.update();
            assert_eq!(stage(&app), RestoreStage::Requested);
            // A stale failure cannot abort this restore. Its own rejection is immediate.
            let id = app.world().resource::<ShotRestore>().pending.id.unwrap();
            let rejected = |id| crate::region::RegionOutcome {
                id,
                purpose: crate::region::RequestPurpose::Enter,
                result: crate::region::RegionResult::Rejected(
                    crate::region::RegionJobError::InvalidDirection,
                ),
            };
            app.world_mut()
                .write_message(rejected(timefly_flow::RequestId(id.0 + 1)));
            app.update();
            assert_eq!(stage(&app), RestoreStage::Requested);
            app.world_mut().write_message(rejected(id));
            app.update();
            assert_eq!(stage(&app), RestoreStage::GaveUp);
            assert!(app.world().get_resource::<HeldCamera>().is_none());
            // No region at all: given up once the wait runs out, not before.
            let mut app = asked(None);
            let restore = app.world().resource::<ShotRestore>();
            let expired = restore.pending.id.unwrap();
            let spec = restore.pose.region.unwrap().0;
            let clock = app.world().resource::<LoadClock>().elapsed_s;
            app.world_mut().resource_mut::<LoadClock>().elapsed_s = clock + RESTORE_GIVE_UP_S - 1.0;
            app.update();
            assert_eq!(stage(&app), RestoreStage::Requested);
            app.world_mut().resource_mut::<LoadClock>().elapsed_s += 1.0;
            app.update();
            assert_eq!(stage(&app), RestoreStage::GaveUp);
            let cancellations = app
                .world()
                .resource::<Messages<crate::region::RegionCancelRequested>>();
            assert!(
                cancellations
                    .iter_current_update_messages()
                    .map(|event| event.0)
                    .eq([expired])
            );
            assert_eq!(app.world().resource::<ShotRestore>().pending.id, None);
            // A terminal message already in flight cannot revive the abandoned shot.
            app.world_mut()
                .write_message(crate::region::shown_fixture(expired.0, spec));
            app.update();
            assert_eq!(stage(&app), RestoreStage::GaveUp);
            assert!(!app.world().resource::<ShotRestore>().pending.shown);
            assert!(app.world().get_resource::<HeldCamera>().is_none());
        }
    }
}
