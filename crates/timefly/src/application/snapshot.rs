//! Flight snapshot format, capture from live state, and restoration.
use super::placement::{FlyPlacements, FlyPlacer};
use super::position::{FlyPlace, Place, ShotWorld};
use crate::args::NoiseMode;
use crate::args::RenderScaleArg;
use crate::clock::{LoadClock, add_load_clock};
use crate::diagnostics::SessionInfo;
use crate::diagnostics::session::UtcTime;
use crate::fly_camera::{FlyChase, FlyState, FlySystems, apply_fly};
use crate::globe::{GlobeCamera, GlobeCameraSync, GlobeRenderStatus};
use crate::globe_flight::{
    GlobeChase, GlobeFlightState, GlobeFlightSystems, GlobeLook, apply_globe_flight,
};
use crate::region::navigate::{NavPhase, Navigation, NavigationSystems};
use crate::region::{ActiveRegion, RegionRequested, RegionState, RegionSystems, RequestPurpose};
use crate::render_origin::RenderOrigin;
use crate::terrain::NoiseQuality;
use crate::terrain::TerrainScene;
use crate::terrain::render_scale::RenderScale;
use crate::time::{GlobeTimeWriter, TimeChangeCause, TimeChanged};
use bevy::ecs::system::SystemParam;
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::input::touch::Touches;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use serde::{Deserialize, Serialize};
use std::path::Path;
use timefly_core::deep_time::YearsBp;
use timefly_core::flight::chase::globe_chase_pose;
use timefly_core::flight::globe::{GLOBE_MIN_ALTITUDE_KM, GlobeFlight};
use timefly_core::flight::position::{
    compact_latitude, compact_longitude, parse_coordinate, whole_degrees,
};
use timefly_core::geo::RenderDir;
use timefly_core::worldgen::generate::RegionSpec;

/// The key that saves a bug shot.
pub const SHOT_KEY: KeyCode = KeyCode::F12;
/// The sidecar's format version.
pub const SIDECAR_VERSION: u32 = 1;
/// Decimal places of the name's latitude and longitude.
pub const NAME_DECIMALS: usize = 3;
/// What a shot's name says: the UTC second it was taken and the fly's place, as the name
/// rounds them.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ShotName {
    pub utc: UtcTime,
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub altitude_m: f64,
    pub heading_deg: f64,
    pub look_pitch_deg: f64,
    pub era_years: f64,
    pub world: ShotWorld,
}

impl ShotName {
    /// The name's parts for `place` at `utc`.
    pub fn of(place: &Place, utc: UtcTime) -> ShotName {
        ShotName {
            utc,
            lat_deg: place.lat_deg,
            lon_deg: place.lon_deg,
            altitude_m: place.altitude_m,
            heading_deg: place.heading_deg,
            look_pitch_deg: place.look_pitch_deg,
            era_years: place.era_years,
            world: place.world,
        }
    }
}

fn world_word(world: ShotWorld) -> &'static str {
    match world {
        ShotWorld::Globe => "globe",
        ShotWorld::Region => "region",
    }
}

/// The PNG's file name (see the module docs).
pub fn shot_name(name: &ShotName) -> String {
    let t = name.utc;
    format!(
        "timefly_{:04}{:02}{:02}-{:02}{:02}{:02}_{}_{}_{}m_h{:03}_p{}_{}y_{}.png",
        t.year,
        t.month,
        t.day,
        t.hour,
        t.minute,
        t.second,
        compact_latitude(name.lat_deg, NAME_DECIMALS),
        compact_longitude(name.lon_deg, NAME_DECIMALS),
        name.altitude_m.round() as i64,
        whole_degrees(name.heading_deg),
        name.look_pitch_deg.round() as i64,
        name.era_years.round().max(0.0) as u64,
        world_word(name.world),
    )
}

/// The sidecar's file name beside a shot's PNG.
pub fn sidecar_name(png: &str) -> String {
    format!("{}.json", png.strip_suffix(".png").unwrap_or(png))
}

/// Reads the rounded pose from a capture filename, including legacy names without a capture ID.
pub fn parse_shot_name(file: &str) -> Option<ShotName> {
    let stem = file.strip_prefix("timefly_")?.strip_suffix(".png")?;
    let stem = match stem.rsplit_once('+') {
        Some((base, id)) => {
            bevy::asset::uuid::Uuid::parse_str(id).ok()?;
            base
        }
        None => stem,
    };
    let parts: Vec<&str> = stem.split('_').collect();
    let [stamp, lat, lon, alt, heading, pitch, era, world] = parts[..] else {
        return None;
    };
    let (date, clock) = stamp.split_once('-')?;
    fn digits(s: &str) -> Option<&str> {
        s.bytes().all(|b| b.is_ascii_digit()).then_some(s)
    }
    let (date, clock) = (digits(date)?, digits(clock)?);
    if date.len() != 8 || clock.len() != 6 {
        return None;
    }
    let number = |s: &str| s.parse::<u32>().ok();
    let utc = UtcTime {
        year: date[..4].parse().ok()?,
        month: number(&date[4..6])?,
        day: number(&date[6..])?,
        hour: number(&clock[..2])?,
        minute: number(&clock[2..4])?,
        second: number(&clock[4..])?,
        millis: 0,
    };
    let world = match world {
        "globe" => ShotWorld::Globe,
        "region" => ShotWorld::Region,
        _ => return None,
    };
    Some(ShotName {
        utc,
        lat_deg: parse_coordinate(lat, ('N', 'S'))?,
        lon_deg: parse_coordinate(lon, ('E', 'W'))?,
        altitude_m: alt.strip_suffix('m')?.parse::<i64>().ok()? as f64,
        heading_deg: f64::from(heading.strip_prefix('h')?.parse::<u32>().ok()?),
        look_pitch_deg: pitch.strip_prefix('p')?.parse::<i64>().ok()? as f64,
        era_years: era.strip_suffix('y')?.parse::<u64>().ok()? as f64,
        world,
    })
}

/// The globe flight's state at the shot (in a region, as it was left).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GlobeShot {
    /// The fly's unit direction and unit tangent heading (render frame).
    pub dir: [f64; 3],
    pub heading: [f64; 3],
    pub altitude_km: f64,
    /// The view drag's offset (degrees, positive looks further down).
    pub look_offset_deg: f64,
}

/// The region on screen at the shot and the fly in it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegionShot {
    /// The spec's centre direction (era frame, render axes) and its other fields.
    pub center: [f64; 3],
    pub snapshot_years: f64,
    pub seed: u32,
    pub inner_res: u32,
    pub apron_res: u32,
    pub sea_level_anomaly_m: f64,
    /// The fly: local metres (`+x` east, `−z` north, `+y` up from sea level), the heading's
    /// yaw (0 faces the frame's north, positive turns west) and the view's pitch (its look
    /// offset: negative looks down).
    pub fly_pos_m: [f64; 3],
    pub yaw_rad: f64,
    pub pitch_rad: f64,
}

impl RegionShot {
    /// The region's spec.
    pub fn spec(&self) -> RegionSpec {
        RegionSpec {
            center: RenderDir(DVec3::from_array(self.center)),
            snapshot: YearsBp(self.snapshot_years),
            seed: self.seed,
            inner_res: self.inner_res,
            apron_res: self.apron_res,
            sea_level_anomaly_m: self.sea_level_anomaly_m,
        }
    }

    /// The fly as it was.
    pub fn fly(&self) -> FlyState {
        let [x, y, z] = self.fly_pos_m;
        FlyState {
            pos_m: DVec3::new(x, y, z),
            yaw: self.yaw_rad as f32,
            pitch: self.pitch_rad as f32,
            ..Default::default()
        }
    }
}

/// The camera on screen, in its world's frame (globe: km from the centre, render frame;
/// region: local metres, not the render space it is drawn in, `crate::render_origin`): the eye, a target one unit ahead along the view, the up vector and
/// the rotation itself (`[x, y, z, w]`), so a repro restores it exactly.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CameraShot {
    pub eye: [f64; 3],
    pub target: [f64; 3],
    pub up: [f64; 3],
    pub rotation: [f64; 4],
}

impl CameraShot {
    /// The camera's pose from its transform.
    pub fn of(transform: &Transform) -> CameraShot {
        Self::from_render(transform, RenderOrigin::default())
    }

    pub(crate) fn from_render(transform: &Transform, origin: RenderOrigin) -> Self {
        let eye = origin.to_local(transform.translation);
        let rotation = transform.rotation.as_dquat();
        CameraShot {
            eye: eye.to_array(),
            target: (eye + rotation * DVec3::NEG_Z).to_array(),
            up: (rotation * DVec3::Y).to_array(),
            rotation: rotation.to_array(),
        }
    }

    /// The camera's transform, exactly as it was saved.
    pub fn transform(&self) -> Transform {
        self.at_origin(RenderOrigin::default())
    }

    pub(crate) fn at_origin(&self, origin: RenderOrigin) -> Transform {
        let [x, y, z, w] = self.rotation;
        Transform {
            translation: origin.to_render(DVec3::from_array(self.eye)),
            rotation: DQuat::from_xyzw(x, y, z, w).as_quat(),
            scale: Vec3::ONE,
        }
    }
}

/// The window at the shot: physical pixels and the scale factor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowShot {
    pub width: u32,
    pub height: u32,
    pub scale_factor: f32,
}

impl WindowShot {
    /// The window's logical size (what `--window WxH` asks for: the OS scales it by the
    /// display's factor), or `None` for an unknown size. A 2560 × 1440 shot at 2× is 1280 × 720.
    pub fn logical_size(&self) -> Option<(u32, u32)> {
        let scale = f64::from(self.scale_factor);
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let logical = |px: u32| ((f64::from(px) / scale).round() as u32).max(1);
        (self.width > 0 && self.height > 0).then(|| (logical(self.width), logical(self.height)))
    }
}

/// The terrain noise state at the shot, so a report of "it looked noisy" says what was drawn.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NoiseShot {
    /// The launch mode: `adaptive`, `full` or `simple`.
    pub mode: String,
    /// The reduction drawn at the shot's frame, 0 (full detail) to 1 (simplified).
    pub reduction: f32,
}

/// The noise state to record in a sidecar.
pub fn noise_shot(quality: &NoiseQuality) -> NoiseShot {
    NoiseShot {
        mode: quality.mode().name().to_string(),
        reduction: quality.reduction(),
    }
}

/// A repro's noise state: `--noise=` wins; otherwise a region shot's exact reduction is pinned
/// so the repro looks the same, and a sidecar without the field (an older shot) or a globe shot
/// (no ladder there, even where an older sidecar recorded one) restores nothing.
pub fn repro_noise(noise: NoiseMode, pose: &ShotPose) -> NoiseQuality {
    match (noise, &pose.noise) {
        (NoiseMode::Adaptive, Some(shot)) if pose.world == ShotWorld::Region => {
            NoiseQuality::pinned_at(shot.reduction)
        }
        _ => NoiseQuality::new(noise),
    }
}

/// A repro's render scale (M4 Task 13d): `--render-scale=` wins; otherwise a region shot's
/// scale is pinned so the repro draws the same pixels, and a sidecar without the field or a
/// globe shot restores nothing (the scale adapts).
pub fn repro_render_scale(arg: Option<RenderScaleArg>, pose: &ShotPose) -> RenderScale {
    match (arg, pose.render_scale) {
        (Some(arg), _) => RenderScale::new(Some(arg.get())),
        (None, Some(shot)) if pose.world == ShotWorld::Region => RenderScale::new(Some(shot)),
        (None, _) => RenderScale::new(None),
    }
}

/// A repro's window: the shot's logical size, unless `--window` already chose one.
pub fn repro_window(args: &mut crate::args::LaunchArgs, pose: &ShotPose) {
    if args.window.is_none() {
        args.window = pose.window.logical_size();
    }
}

/// The sidecar: everything needed to stand where the shot was taken.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShotPose {
    pub version: u32,
    /// The PNG's file name.
    pub file: String,
    /// When the shot was taken (RFC 3339, UTC).
    pub utc: String,
    pub world: ShotWorld,
    /// The place as the HUD read it (era-frame degrees, metres above sea level, true heading,
    /// the chase look below the horizontal) and the era shown.
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub altitude_m: f64,
    pub heading_deg: f64,
    pub look_pitch_deg: f64,
    pub era_years: f64,
    /// The fly's position in its world's frame (globe: km from the centre, render frame;
    /// region: local metres).
    pub fly_position: [f64; 3],
    pub globe: GlobeShot,
    pub region: Option<RegionShot>,
    pub camera: CameraShot,
    pub build_sha: String,
    /// The build's one-line summary (version, SHA, profile, target, features).
    pub build: String,
    pub session_id: String,
    pub window: WindowShot,
    /// The terrain noise state at the shot; `None` in an older sidecar (the field was added
    /// without a version bump, so those still load), on the globe (no ladder there), or where
    /// no state existed to read.
    #[serde(default)]
    pub noise: Option<NoiseShot>,
    /// The region view's render scale at the shot (M4 Task 13d; 1.0 draws at the window's
    /// size); `None` in an older sidecar, on the globe, or where no scale existed to read.
    #[serde(default)]
    pub render_scale: Option<f32>,
}

/// What [`shot_pose`] is built from.
pub struct ShotInputs<'a> {
    pub place: Place,
    pub globe: GlobeFlight,
    pub look_offset_deg: f64,
    /// The region on screen and its fly.
    pub region: Option<(&'a RegionSpec, FlyState)>,
    pub camera: CameraShot,
    pub utc: UtcTime,
    pub build: &'a str,
    pub session_id: &'a str,
    pub window: WindowShot,
    pub noise: Option<NoiseShot>,
    pub render_scale: Option<f32>,
}

/// The sidecar for a shot taken now.
pub fn shot_pose(inputs: ShotInputs) -> ShotPose {
    let place = inputs.place;
    let fly_position = match (place.world, &inputs.region) {
        (ShotWorld::Region, Some((_, fly))) => fly.pos_m,
        _ => inputs.globe.position_km(),
    };
    let base = shot_name(&ShotName::of(&place, inputs.utc));
    let stem = base.strip_suffix(".png").unwrap();
    let id = bevy::asset::uuid::Uuid::new_v4();
    ShotPose {
        version: SIDECAR_VERSION,
        file: format!("{stem}+{id}.png"),
        utc: inputs.utc.rfc3339(),
        world: place.world,
        lat_deg: place.lat_deg,
        lon_deg: place.lon_deg,
        altitude_m: place.altitude_m,
        heading_deg: place.heading_deg,
        look_pitch_deg: place.look_pitch_deg,
        era_years: place.era_years,
        fly_position: fly_position.to_array(),
        globe: GlobeShot {
            dir: inputs.globe.dir.to_array(),
            heading: inputs.globe.heading.to_array(),
            altitude_km: inputs.globe.altitude_km,
            look_offset_deg: inputs.look_offset_deg,
        },
        region: inputs.region.map(|(spec, fly)| RegionShot {
            center: spec.center.0.to_array(),
            snapshot_years: spec.snapshot.0,
            seed: spec.seed,
            inner_res: spec.inner_res,
            apron_res: spec.apron_res,
            sea_level_anomaly_m: spec.sea_level_anomaly_m,
            fly_pos_m: fly.pos_m.to_array(),
            yaw_rad: f64::from(fly.yaw),
            pitch_rad: f64::from(fly.pitch),
        }),
        camera: inputs.camera,
        build_sha: env!("TIMEFLY_GIT_SHA").to_string(),
        build: inputs.build.to_string(),
        session_id: inputs.session_id.to_string(),
        window: inputs.window,
        // The quality ladder runs only in a region: a globe shot pins neither rung in its repro.
        noise: inputs.noise.filter(|_| place.world == ShotWorld::Region),
        render_scale: inputs
            .render_scale
            .filter(|_| place.world == ShotWorld::Region),
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SnapshotError {
    #[error("cannot read the shot: {0}")]
    Read(#[from] std::io::Error),
    #[error("not a bug-shot sidecar: {0}")]
    Decode(#[from] serde_json::Error),
    #[error("sidecar version {0} (this build reads {SIDECAR_VERSION})")]
    Version(u32),
    #[error("a region shot without its region")]
    MissingRegion,
}

pub fn load_shot(path: &Path) -> Result<ShotPose, SnapshotError> {
    parse_shot(&std::fs::read_to_string(path)?)
}
pub fn parse_shot(text: &str) -> Result<ShotPose, SnapshotError> {
    let pose: ShotPose = serde_json::from_str(text)?;
    if pose.version != SIDECAR_VERSION {
        return Err(SnapshotError::Version(pose.version));
    }
    if pose.world == ShotWorld::Region && pose.region.is_none() {
        return Err(SnapshotError::MissingRegion);
    }
    Ok(pose)
}
/// The repro's plugin: [`ShotRestore`] and [`HeldCamera`] (added by `crate::app` with
/// `--from-shot`, or by a tour).
pub struct ShotRestorePlugin;

impl Plugin for ShotRestorePlugin {
    fn build(&self, app: &mut App) {
        add_load_clock(app);
        app.add_message::<TimeChanged>()
            .init_resource::<FlyPlacements>()
            .add_message::<RegionRequested>()
            .add_systems(
                PreUpdate,
                release_held_camera.after(bevy::input::InputSystems),
            )
            .add_systems(
                Update,
                (
                    restore_shot
                        .run_if(resource_exists::<ShotRestore>)
                        .after(RegionSystems)
                        .after(NavigationSystems)
                        .after(FlySystems::Step)
                        .before(FlySystems::Apply)
                        .after(GlobeFlightSystems::Step)
                        .before(GlobeFlightSystems::Apply),
                    hold_region_camera
                        .run_if(resource_exists::<HeldCamera>)
                        .in_set(FlySystems::Apply)
                        .after(apply_fly),
                    hold_globe_camera
                        .run_if(resource_exists::<HeldCamera>)
                        .in_set(GlobeFlightSystems::Apply)
                        .after(apply_globe_flight)
                        .before(GlobeCameraSync),
                ),
            );
    }
}

/// What a bug shot reads, besides the place (also what `crate::resume` saves).
#[derive(SystemParam)]
pub(crate) struct ShotSources<'w, 's> {
    place: Res<'w, FlyPlace>,
    flight: Res<'w, GlobeFlightState>,
    look: Res<'w, GlobeLook>,
    fly: Res<'w, FlyState>,
    scene: Option<Res<'w, TerrainScene>>,
    session: Option<Res<'w, SessionInfo>>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    globe_cameras: Query<'w, 's, &'static Transform, With<GlobeCamera>>,
    transforms: Query<'w, 's, &'static Transform>,
    origin: Option<Res<'w, RenderOrigin>>,
    noise: Option<Res<'w, NoiseQuality>>,
    render_scale: Option<Res<'w, RenderScale>>,
}

impl ShotSources<'_, '_> {
    /// The sidecar for a shot now, or `None` when no world shows the fly.
    pub(crate) fn pose(&self, utc: UtcTime) -> Option<ShotPose> {
        let place = self.place.0?;
        let camera = match place.world {
            ShotWorld::Region => {
                // Drawn in render space; saved in region-local metres.
                let drawn = self.transforms.get(self.scene.as_ref()?.camera).ok()?;
                let origin = self.origin.as_deref().copied().unwrap_or_default();
                CameraShot::from_render(drawn, origin)
            }
            ShotWorld::Globe => CameraShot::of(self.globe_cameras.single().ok()?),
        };
        let window = self.windows.single().map_or(
            WindowShot {
                width: 0,
                height: 0,
                scale_factor: 1.0,
            },
            |w| WindowShot {
                width: w.physical_width(),
                height: w.physical_height(),
                scale_factor: w.scale_factor(),
            },
        );
        let (session_id, build) = self.session.as_ref().map_or(("unknown", "unknown"), |s| {
            (s.id.as_str(), s.build.as_str())
        });
        Some(shot_pose(ShotInputs {
            place,
            globe: self.flight.0,
            look_offset_deg: self.look.offset_deg,
            region: self.scene.as_ref().map(|s| (&s.grid.spec, *self.fly)),
            camera,
            utc,
            build,
            session_id,
            window,
            noise: self.noise.as_deref().map(noise_shot),
            render_scale: self.render_scale.as_deref().map(RenderScale::scale),
        }))
    }
}

/// Where a `--from-shot` repro has got to.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RestoreStage {
    /// Waiting for the globe to turn interactive.
    WaitGlobe,
    /// The region is asked for; waiting to enter it.
    Requested,
    /// The pose is restored and the camera held.
    Placed,
    /// The region failed to load or never came ([`RESTORE_GIVE_UP_S`]); logged once.
    GaveUp,
}

/// How long a repro waits, after asking for its region, to be flying in it (seconds of the
/// [`LoadClock`], so a hidden tab does not count). A web first entry takes about 10 s, each load
/// may take [`crate::region::LOAD_TIMEOUT_S`] before it fails, and the descent cloud follows.
pub const RESTORE_GIVE_UP_S: f64 = 120.0;

/// The largest angle (radians) between a shot's region centre and the generated region's that
/// still counts as the same region: about 6 mm on the Earth. `spec_for` normalises the saved
/// centre again, which moves about a third of unit vectors in their last bits.
pub const SAME_CENTRE_RAD: f64 = 1e-9;

/// Whether two region centres are the same direction up to rounding. `atan2(|a × b|, a · b)`
/// resolves angles near 0; glam's `angle_between` (an `acos`) jumps from 0 to about 1.5e-8.
pub fn same_centre(a: RenderDir, b: RenderDir) -> bool {
    let (a, b) = (a.0, b.0);
    a.cross(b).length().atan2(a.dot(b)) < SAME_CENTRE_RAD
}

/// Whether a generated region's spec is a shot's: the centre up to rounding
/// ([`same_centre`]), every other field exactly.
pub fn same_spec(generated: &RegionSpec, saved: &RegionSpec) -> bool {
    same_centre(generated.center, saved.center)
        && RegionSpec {
            center: saved.center,
            ..*generated
        } == *saved
}

/// Why a pose is restored.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum RestoreKind {
    /// A `--from-shot` repro: the shot's region and camera exactly.
    #[default]
    Repro,
    /// The flight saved when the player last played (`crate::resume`). The region is entered
    /// by its centre alone (a build whose snapshots moved still resumes), the camera is held
    /// only where the region is generated as it was saved (other ground could bury it), and a
    /// region that fails or never comes leaves the fly over the globe where it was.
    Resume,
}

/// A `--from-shot` repro, or a resumed flight: the pose and its progress.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct ShotRestore {
    pub pose: ShotPose,
    pub stage: RestoreStage,
    pub kind: RestoreKind,
    /// The [`LoadClock`] when the region was asked for.
    requested_at_s: f64,
    /// Whether the region has been generating since it was asked for (so a return to the globe
    /// is a failed load, not the request still waiting to be read).
    generating_seen: bool,
}

impl ShotRestore {
    pub fn new(pose: ShotPose) -> ShotRestore {
        ShotRestore {
            pose,
            stage: RestoreStage::WaitGlobe,
            kind: RestoreKind::Repro,
            requested_at_s: 0.0,
            generating_seen: false,
        }
    }

    /// Resumes the player's saved flight ([`RestoreKind::Resume`]).
    pub fn resume(pose: ShotPose) -> ShotRestore {
        ShotRestore {
            kind: RestoreKind::Resume,
            ..ShotRestore::new(pose)
        }
    }

    /// Whether the pose is still being restored (so the saved flight is not overwritten yet).
    pub fn restoring(&self) -> bool {
        matches!(
            self.stage,
            RestoreStage::WaitGlobe | RestoreStage::Requested
        )
    }

    /// The prefix of the restore's log lines.
    fn label(&self) -> &'static str {
        match self.kind {
            RestoreKind::Repro => "from shot",
            RestoreKind::Resume => "resume",
        }
    }

    /// Whether the pose is restored.
    pub fn placed(&self) -> bool {
        self.stage == RestoreStage::Placed
    }
}

/// The camera held at a shot's pose until the player's first input (keys other than
/// [`SHOT_KEY`], a mouse button or the scroll wheel).
#[derive(Resource, Copy, Clone, Debug, PartialEq)]
pub struct HeldCamera {
    pub world: ShotWorld,
    pub camera: CameraShot,
}

/// The worlds a repro writes.
#[derive(SystemParam)]
struct RestoreWorlds<'w> {
    time: GlobeTimeWriter<'w>,
    /// Both flies; a repro's pose is a placement, so the HUD's speed meter skips it.
    placer: FlyPlacer<'w>,
    look: ResMut<'w, GlobeLook>,
    globe_chase: ResMut<'w, GlobeChase>,
    fly_chase: ResMut<'w, FlyChase>,
}

/// Puts the globe's fly, view drag and chase where `g` says, and returns the camera to hold: the
/// saved one, or the chase's own where the saved altitude is below the globe's floor (an old
/// shot), since the fly is lifted to the floor.
fn place_globe(worlds: &mut RestoreWorlds, g: &GlobeShot, saved: CameraShot) -> CameraShot {
    *worlds.placer.place_on_globe() = GlobeFlight {
        dir: DVec3::from_array(g.dir),
        heading: DVec3::from_array(g.heading),
        altitude_km: g.altitude_km.max(GLOBE_MIN_ALTITUDE_KM),
    };
    worlds.look.offset_deg = g.look_offset_deg;
    worlds.globe_chase.reset();
    if g.altitude_km < GLOBE_MIN_ALTITUDE_KM {
        let chase = globe_chase_pose(worlds.placer.globe(), g.look_offset_deg);
        CameraShot::of(
            &Transform::from_translation(chase.eye.as_vec3())
                .looking_at(chase.target.as_vec3(), chase.up.as_vec3()),
        )
    } else {
        saved
    }
}

/// Steps a repro: the globe pose once the globe is interactive; or the region asked for, and
/// the fly placed once it is entered. A region that fails to load, or is not flown in within
/// [`RESTORE_GIVE_UP_S`], ends the repro with a warning (a resume then flies on over the globe
/// where the fly was before it went down).
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn restore_shot(
    mut restore: ResMut<ShotRestore>,
    clock: Res<LoadClock>,
    status: Option<Res<GlobeRenderStatus>>,
    region: Option<Res<ActiveRegion>>,
    state: Option<Res<State<RegionState>>>,
    nav: Option<Res<Navigation>>,
    mut worlds: RestoreWorlds,
    mut requests: MessageWriter<RegionRequested>,
    mut commands: Commands,
) {
    let label = restore.label();
    let resume = restore.kind == RestoreKind::Resume;
    let pose = &restore.pose;
    let mut held = HeldCamera {
        world: pose.world,
        camera: pose.camera,
    };
    match restore.stage {
        RestoreStage::WaitGlobe => {
            if !matches!(
                status.as_deref(),
                Some(GlobeRenderStatus::Interactive { .. })
            ) {
                return;
            }
            worlds
                .time
                .set(YearsBp(pose.era_years), TimeChangeCause::Restore);
            match (pose.world, &pose.region) {
                (ShotWorld::Region, Some(region)) => {
                    let spec = region.spec();
                    info!(file = pose.file, "{label}: entering its region");
                    requests.write(RegionRequested {
                        era_dir: spec.center,
                        snapshot: spec.snapshot,
                        purpose: RequestPurpose::Enter,
                    });
                    restore.stage = RestoreStage::Requested;
                    restore.requested_at_s = clock.elapsed_s;
                    restore.generating_seen = false;
                }
                _ => {
                    held.camera = place_globe(&mut worlds, &pose.globe, pose.camera);
                    commands.insert_resource(held);
                    info!(file = pose.file, "{label}: over the globe");
                    restore.stage = RestoreStage::Placed;
                }
            }
        }
        RestoreStage::Requested => {
            let Some(saved) = &pose.region else {
                return;
            };
            let want = saved.spec();
            // By angle: `spec_for` normalises the saved centre again (see `same_centre`). A
            // resume takes the region at its centre whatever snapshot this build gives it.
            let entered = region.as_ref().is_some_and(|r| {
                same_centre(r.grid.spec.center, want.center)
                    && (resume || r.grid.spec.snapshot == want.snapshot)
            });
            let now = state.map(|s| *s.get());
            let flying = now.is_none_or(|s| s == RegionState::InRegion)
                && nav.is_none_or(|n| n.phase == NavPhase::Flying);
            if !(entered && flying) {
                let generating_seen =
                    restore.generating_seen || now == Some(RegionState::Generating);
                // Generating, then the globe again: the load failed (`job::fail`).
                let failed = generating_seen && now == Some(RegionState::Globe);
                let waited_s = clock.elapsed_s - restore.requested_at_s;
                if failed || waited_s > RESTORE_GIVE_UP_S {
                    warn!(
                        file = pose.file,
                        saved = ?want,
                        generated = ?region.as_ref().map(|r| r.grid.spec),
                        waited_s,
                        "{label}: giving up; {}",
                        if failed {
                            "the region failed to load"
                        } else {
                            "the region never came"
                        }
                    );
                    // A resume still flies on from where the fly was over the globe.
                    if resume && now.is_none_or(|s| s == RegionState::Globe) {
                        let g = pose.globe.clone();
                        place_globe(&mut worlds, &g, pose.camera);
                    }
                    restore.stage = RestoreStage::GaveUp;
                }
                restore.generating_seen = generating_seen;
                return;
            }
            let same = region
                .as_ref()
                .is_none_or(|r| same_spec(&r.grid.spec, &want));
            if !same {
                warn!(
                    saved = ?want,
                    generated = ?region.as_ref().map(|r| r.grid.spec),
                    "{label}: this build generates the region with another spec"
                );
            }
            *worlds.placer.place_in_region() = saved.fly();
            worlds.fly_chase.reset();
            // Another spec may raise the ground through the saved camera: a resume lets the
            // chase place it instead (the fly's own floor lifts the fly on its first step).
            if same || !resume {
                commands.insert_resource(held);
            }
            info!(file = pose.file, "{label}: in its region");
            restore.stage = RestoreStage::Placed;
        }
        RestoreStage::Placed | RestoreStage::GaveUp => {}
    }
}

/// Holds the region camera at the shot's pose (saved in region-local metres, drawn in render
/// space).
fn hold_region_camera(
    held: Res<HeldCamera>,
    scene: Option<Res<TerrainScene>>,
    origin: Option<Res<RenderOrigin>>,
    mut transforms: Query<&mut Transform>,
) {
    if held.world != ShotWorld::Region {
        return;
    }
    if let Some(scene) = scene
        && let Ok(mut camera) = transforms.get_mut(scene.camera)
    {
        let origin = origin.as_deref().copied().unwrap_or_default();
        camera.set_if_neq(held.camera.at_origin(origin));
    }
}

fn hold_globe_camera(held: Res<HeldCamera>, mut cameras: Query<&mut Transform, With<GlobeCamera>>) {
    if held.world != ShotWorld::Globe {
        return;
    }
    for mut camera in &mut cameras {
        camera.set_if_neq(held.camera.transform());
    }
}

/// The player's first input lets the chase camera go.
fn release_held_camera(
    held: Option<Res<HeldCamera>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    scroll: Option<Res<AccumulatedMouseScroll>>,
    touches: Option<Res<Touches>>,
    mut commands: Commands,
) {
    if held.is_none() {
        return;
    }
    let key = keys.is_some_and(|k| k.get_just_pressed().any(|&code| code != SHOT_KEY));
    let button = mouse.is_some_and(|m| m.get_just_pressed().next().is_some());
    let scrolled = scroll.is_some_and(|s| s.delta != Vec2::ZERO);
    let touched = touches.is_some_and(|t| t.iter_just_pressed().next().is_some());
    if key || button || scrolled || touched {
        info!("the held camera is released");
        commands.remove_resource::<HeldCamera>();
    }
}
