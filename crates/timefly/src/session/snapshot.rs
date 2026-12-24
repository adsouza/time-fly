//! Flight snapshot format, capture from live state, and restoration.
use crate::application::ReplayTrace;
use crate::application::flight::lift_over_swell_m;
use crate::application::placement::{Arrival, FlyPlacements, FlyPlacer};
use crate::application::position::{FlyPlace, Place, ShotWorld};
use crate::application::view::DrawnRegion;
use crate::application::view::GlobeCameraSync;
pub use crate::application::view::{CameraShot, HeldCamera};
use crate::application::view::{GlobeCamera, GlobeRenderStatus};
use crate::args::ControlScheme;
use crate::args::NoiseMode;
use crate::args::RenderScaleArg;
use crate::clock::{LoadClock, add_load_clock};
use crate::diagnostics::SessionInfo;
use crate::diagnostics::session::UtcTime;
use crate::fly_camera::{FlyChase, FlyState, FlySystems, apply_fly};
use crate::globe_flight::{
    GlobeChase, GlobeFlightState, GlobeFlightSystems, GlobeLook, apply_globe_flight,
};
use crate::navigation::{DescentTo, NavPhase, Navigation, NavigationSystems, ResumeDescent};
use crate::region::{ActiveRegion, RegionRequested, RegionState, RegionSystems, RequestPurpose};
use crate::render_origin::RenderOrigin;
use crate::terrain::NoiseQuality;
use crate::terrain::render_scale::RenderScale;
use crate::time::{GlobeTimeWriter, TimeChangeCause, TimeChanged};
use bevy::ecs::system::SystemParam;
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::input::touch::Touches;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use timefly_flow::replay::Event as ReplayEvent;
mod validation;
pub use validation::{PoseError, plausible};
pub mod link;
mod wire;
use crate::region::{RegionOutcome, RegionProvenance, RegionResult};
use std::path::{Path, PathBuf};
use timefly_core::deep_time::YearsBp;
use timefly_core::flight::chase::globe_chase_pose;
use timefly_core::flight::globe::{GLOBE_MIN_ALTITUDE_KM, GlobeFlight};
use timefly_core::flight::position::{
    compact_latitude, compact_longitude, parse_coordinate, whole_degrees,
};
use timefly_core::flight::resume::{
    descent_pose, descent_progress, descent_target, hold_progress, resume_descent_s,
};
use timefly_core::geo::RenderDir;
use timefly_core::region::grid::RegionSpec;
use timefly_flow::{Observation, PendingRestore, RequestId, RestoreAction, restore_step};
pub use timefly_flow::{RESTORE_GIVE_UP_S, RestoreStage};
pub use wire::*;

/// The last bug shot taken: the sidecar, and where the PNG goes (for tours, tests and the shutter sound). The bug-shot
/// button writes it (`crate::ui::bug_shot`).
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct LastShot {
    pub pose: Option<ShotPose>,
    pub png: Option<PathBuf>,
    /// Whether the PNG has been written.
    pub saved: bool,
}

/// The key that saves a bug shot.
pub const SHOT_KEY: KeyCode = KeyCode::F12;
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

    /// The parts a name takes from a pose, without its time ([`place_words`] has none).
    fn of_pose(pose: &ShotPose) -> ShotName {
        ShotName {
            utc: UtcTime::from_unix_millis(0),
            lat_deg: pose.lat_deg,
            lon_deg: pose.lon_deg,
            altitude_m: pose.altitude_m,
            heading_deg: pose.heading_deg,
            look_pitch_deg: pose.look_pitch_deg,
            era_years: pose.era_years,
            world: pose.world,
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
        "timefly_{:04}{:02}{:02}-{:02}{:02}{:02}_{}.png",
        t.year,
        t.month,
        t.day,
        t.hour,
        t.minute,
        t.second,
        place_words(name),
    )
}

/// Where a view is, in the words of a shot's name: `22.870N_71.420E_8101m_h047_p15_0y_region`.
pub fn place_words(name: &ShotName) -> String {
    format!(
        "{}_{}_{}m_h{:03}_p{}_{}y_{}",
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
        generation: None,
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
    #[error(transparent)]
    Link(#[from] link::LinkError),
    #[error("a region shot without its region")]
    MissingRegion,
    #[error("invalid saved flight: {0}")]
    InvalidPose(#[from] PoseError),
}

/// Reads a sidecar file, or the view a shared link carries ([`link`]) given in its place, so
/// that a report made as a link replays as one made as a shot does.
#[tracing::instrument(level = "debug", fields(path = %path.display()), err(level = "warn"))]
pub fn load_shot(path: &Path) -> Result<ShotPose, SnapshotError> {
    if let Some(code) = path.to_str().and_then(link::code_in) {
        return Ok(link::decode(code)?.pose);
    }
    parse_shot(&std::fs::read_to_string(path)?)
}
pub fn parse_shot(text: &str) -> Result<ShotPose, SnapshotError> {
    wire::decode(text)
}

/// The repro's plugin: [`ShotRestore`] and [`HeldCamera`] (added by `crate::app` with
/// `--from-shot`, or by a tour).
pub struct ShotRestorePlugin;

impl Plugin for ShotRestorePlugin {
    #[tracing::instrument(name = "ShotRestorePlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        add_load_clock(app);
        app.add_message::<TimeChanged>()
            .init_resource::<FlyPlacements>()
            .add_message::<RegionRequested>()
            .add_message::<crate::region::RegionCancelRequested>()
            .add_message::<RegionOutcome>()
            .add_systems(
                PreUpdate,
                release_held_camera.after(bevy::input::InputSystems),
            )
            .add_systems(
                Update,
                (
                    (
                        restore_shot.run_if(resource_exists::<ShotRestore>),
                        descend_to_saved_place.run_if(resource_exists::<ResumeDescent>),
                    )
                        .chain()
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
    provenance: Option<Res<'w, crate::region::RegionProvenance>>,
    place: Res<'w, FlyPlace>,
    flight: Res<'w, GlobeFlightState>,
    look: Res<'w, GlobeLook>,
    fly: Res<'w, FlyState>,
    scene: Option<Res<'w, DrawnRegion>>,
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
        let mut pose = shot_pose(ShotInputs {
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
        });
        if place.world == ShotWorld::Region
            && let Some(source) = &self.provenance
            && pose
                .region
                .as_ref()
                .is_some_and(|r| r.spec() == source.spec)
        {
            pose.generation = Some(source.contract.clone());
        }
        Some(pose)
    }
}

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
    /// A view opened from a shared link ([`link`]): restored as a resume is, except that its
    /// camera is held over changed ground too (most updates change what a region is generated
    /// from, and few change the ground in view), unless that ground buries it.
    Link,
    /// A flight to where the player is (`super::own_place`), begun over the globe during play.
    /// It descends as a resume does, but there is no saved flight or camera: navigation puts the
    /// fly over the place as the region appears, and the fly is the player's from then on.
    OwnPlace,
}

/// What a saved pose knows of the ground it was saved on.
#[derive(Clone, Debug, PartialEq)]
pub enum SavedGround {
    /// Everything the region was generated from (a sidecar).
    Inputs(crate::region::GenerationContract),
    /// Its fingerprint ([`link::ground_tag`]), all a link has room for.
    Tag(u32),
}

impl SavedGround {
    /// Whether a region generated from `current` has the ground the pose was saved on.
    fn matches(&self, current: &crate::region::GenerationContract) -> bool {
        match self {
            Self::Inputs(saved) => saved == current,
            Self::Tag(saved) => link::ground_tag(current) == Some(*saved),
        }
    }
}

/// Only placement data crosses from the saved schema into the live restoration.
#[derive(Clone, Debug, PartialEq)]
pub struct RestorePose {
    pub ground: Option<SavedGround>,
    pub file: String,
    pub era: YearsBp,
    pub globe: GlobeFlight,
    pub look_offset_deg: f64,
    pub region: Option<(RegionSpec, Arrival)>,
    pub camera: CameraShot,
}

impl From<ShotPose> for RestorePose {
    fn from(saved: ShotPose) -> Self {
        let dir = DVec3::from_array(saved.globe.dir);
        let mut heading = DVec3::from_array(saved.globe.heading);
        // Preserve bit-exact shots, correcting only meaningful serialization drift.
        if dir.dot(heading).abs() > 1e-12 || (heading.length_squared() - 1.).abs() > 1e-12 {
            heading = heading.reject_from(dir).normalize();
        }
        let region = saved
            .region
            .filter(|_| saved.world == ShotWorld::Region)
            .map(|r| (r.spec(), Arrival::At(r.fly())));
        Self {
            ground: saved.generation.map(SavedGround::Inputs),
            file: saved.file,
            era: YearsBp(saved.era_years),
            globe: GlobeFlight {
                dir,
                heading,
                altitude_km: saved.globe.altitude_km,
            },
            look_offset_deg: saved.globe.look_offset_deg,
            region,
            camera: saved.camera,
        }
    }
}

/// A `--from-shot` repro, a resumed flight, a shared view or a flight to the player's own place:
/// the pose and its progress.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct ShotRestore {
    pub pose: RestorePose,
    pub stage: RestoreStage,
    pub kind: RestoreKind,
    /// The [`LoadClock`] when the region was asked for.
    requested_at: Option<std::time::Duration>,
    pub pending: PendingRestore,
    terrain_changed: bool,
    /// The player asked to stop ([`Self::cancel`]).
    cancel: bool,
    /// The player has given an input since the restore ended ([`Self::only_viewed`]).
    flown: bool,
}

impl ShotRestore {
    pub fn new(pose: ShotPose) -> ShotRestore {
        ShotRestore::of(RestoreKind::Repro, pose.into())
    }

    fn of(kind: RestoreKind, pose: RestorePose) -> ShotRestore {
        ShotRestore {
            pose,
            stage: RestoreStage::WaitGlobe,
            kind,
            requested_at: None,
            pending: PendingRestore::default(),
            terrain_changed: false,
            cancel: false,
            flown: false,
        }
    }

    /// Resumes the player's saved flight ([`RestoreKind::Resume`]).
    pub fn resume(pose: ShotPose) -> ShotRestore {
        ShotRestore {
            kind: RestoreKind::Resume,
            ..ShotRestore::new(pose)
        }
    }

    /// Opens a view from a shared link ([`RestoreKind::Link`]).
    pub fn shared(view: link::SharedView) -> ShotRestore {
        let mut restore = ShotRestore::new(view.pose);
        restore.kind = RestoreKind::Link;
        restore.pose.ground = view.ground.map(SavedGround::Tag);
        restore
    }

    /// Flies to the player's own place ([`RestoreKind::OwnPlace`]): over the centre of `region`,
    /// `agl_m` above its ground. `globe` is where the fly is left if the region never comes.
    pub(crate) fn to_own_place(region: RegionSpec, agl_m: f64, globe: GlobeFlight) -> ShotRestore {
        ShotRestore::of(
            RestoreKind::OwnPlace,
            RestorePose {
                ground: None,
                file: "the player's own place".to_string(),
                era: region.snapshot,
                globe,
                look_offset_deg: 0.0,
                region: Some((region, Arrival::OverCentre { agl_m })),
                // Never held.
                camera: CameraShot::of(&Transform::IDENTITY),
            },
        )
    }

    /// Whether the pose is still being restored (so the saved flight is not overwritten yet).
    pub fn restoring(&self) -> bool {
        matches!(
            self.stage,
            RestoreStage::WaitGlobe | RestoreStage::Requested
        )
    }

    /// Whether a shared view is still only looked at: it was placed, or given up on, and the
    /// player has not touched the controls since. Their own saved flight is kept until they do.
    pub fn only_viewed(&self) -> bool {
        self.kind == RestoreKind::Link && !self.flown
    }

    /// Whether the player can still call the flight off: it is on its way over the globe and its
    /// region is not in yet. (A `--from-shot` repro has no such flight.)
    pub fn can_cancel(&self) -> bool {
        self.kind != RestoreKind::Repro
            && self.stage == RestoreStage::Requested
            && !self.pending.shown
    }

    /// Calls the flight off: it stops over the globe where it has got to.
    pub fn cancel(&mut self) {
        self.cancel = true;
    }

    #[cfg(test)]
    pub fn cancel_asked(&self) -> bool {
        self.cancel
    }

    /// Whether the player called the flight off.
    pub fn cancelled(&self) -> bool {
        self.stage == RestoreStage::Cancelled
    }

    /// The prefix of the restore's log lines.
    fn label(&self) -> &'static str {
        match self.kind {
            RestoreKind::Repro => "from shot",
            RestoreKind::Resume => "resume",
            RestoreKind::Link => "shared view",
            RestoreKind::OwnPlace => "own place",
        }
    }

    /// Whether the region is generated from other inputs than the saved one was, so it may look
    /// different.
    pub fn ground_changed(&self) -> bool {
        self.terrain_changed
    }

    /// Whether the pose is restored.
    pub fn placed(&self) -> bool {
        self.stage == RestoreStage::Placed
    }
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
fn place_globe(worlds: &mut RestoreWorlds, pose: &RestorePose) -> CameraShot {
    *worlds.placer.place_on_globe() = GlobeFlight {
        altitude_km: pose.globe.altitude_km.max(GLOBE_MIN_ALTITUDE_KM),
        ..pose.globe
    };
    worlds.look.offset_deg = pose.look_offset_deg;
    worlds.globe_chase.reset();
    if pose.globe.altitude_km < GLOBE_MIN_ALTITUDE_KM {
        let chase = globe_chase_pose(worlds.placer.globe(), pose.look_offset_deg);
        CameraShot::of(
            &Transform::from_translation(chase.eye.as_vec3())
                .looking_at(chase.target.as_vec3(), chase.up.as_vec3()),
        )
    } else {
        pose.camera
    }
}

/// All the inputs to restoration after matching the frame's request outcomes.
struct RestoreFrame {
    kind: RestoreKind,
    stage: RestoreStage,
    wanted: Option<RegionSpec>,
    active: Option<RegionSpec>,
    shown: bool,
    terrain_changed: bool,
    /// The active region's ground is above the saved camera.
    camera_buried: bool,
    interactive: bool,
    state: Option<RegionState>,
    phase: Option<NavPhase>,
    failed: bool,
    cancelled: bool,
    waited_s: f64,
}

struct RestorePlan {
    observation: Observation,
    action: RestoreAction,
    set_time: bool,
    descend: bool,
    fallback_to_globe: bool,
    same_spec: bool,
    hold_region_camera: bool,
}

/// A resume or a shared view tolerates a moved snapshot. A resume releases a camera that could
/// now be underground, a shared view only one that is. A repro waits for the saved era and
/// holds the exact shot.
fn restore_plan(frame: RestoreFrame) -> RestorePlan {
    let resume = frame.kind != RestoreKind::Repro;
    let pair = frame.active.zip(frame.wanted);
    let entered = frame.shown
        && pair.is_some_and(|(active, want)| {
            same_centre(active.center, want.center) && (resume || active.snapshot == want.snapshot)
        });
    let same_spec = pair.is_some_and(|(active, want)| same_spec(&active, &want));
    let same_ground = same_spec && !frame.terrain_changed;
    let observation = Observation {
        interactive: frame.interactive,
        wants_region: frame.wanted.is_some(),
        entered,
        flying: frame.state.is_none_or(|s| s == RegionState::InRegion)
            && frame.phase.is_none_or(|p| p == NavPhase::Flying),
        failed: frame.failed,
        cancelled: frame.cancelled,
        waited_s: frame.waited_s,
    };
    let action = restore_step(frame.stage, observation);
    RestorePlan {
        observation,
        action,
        set_time: matches!(
            action,
            RestoreAction::RequestRegion | RestoreAction::PlaceGlobe
        ),
        descend: action == RestoreAction::RequestRegion && resume,
        fallback_to_globe: action == RestoreAction::GiveUp && resume && frame.active.is_none(),
        same_spec,
        hold_region_camera: action == RestoreAction::PlaceRegion
            && match frame.kind {
                RestoreKind::Repro => true,
                RestoreKind::Resume => same_ground,
                RestoreKind::Link => same_ground || !frame.camera_buried,
                RestoreKind::OwnPlace => false,
            },
    }
}

/// How far above the ground a restored camera must be: its near plane, and then some.
const CLEAR_OF_GROUND_M: f64 = 0.5;

/// Whether a saved region camera is under the ground of `grid`.
fn buried(grid: &timefly_core::region::grid::RegionGrid, camera: &CameraShot) -> bool {
    let eye = DVec3::from_array(camera.eye);
    eye.y < crate::terrain::ground_under_m(grid, eye) + CLEAR_OF_GROUND_M
}

/// Whether the region was made of other inputs than the ones `pose` was saved over.
fn terrain_changed(pose: &RestorePose, inputs: &RegionProvenance) -> bool {
    let Some(saved) = pose
        .ground
        .as_ref()
        .filter(|s| !s.matches(&inputs.contract))
    else {
        return false;
    };
    let saved_generator = match saved {
        SavedGround::Inputs(saved) => Some(saved.generator),
        SavedGround::Tag(_) => None,
    };
    warn!(
        saved_generator,
        current_generator = inputs.contract.generator,
        "saved region generation inputs differ from this build"
    );
    true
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
    mut outcomes: MessageReader<RegionOutcome>,
    mut trace: Option<ResMut<ReplayTrace>>,
    mut commands: Commands,
) {
    let restore = &mut *restore;
    let pose = &restore.pose;
    let mut failed = false;
    for event in outcomes.read() {
        let shown = matches!(event.result, RegionResult::Shown(_));
        if restore.pending.id == Some(event.id)
            && let RegionResult::Shown(inputs) = &event.result
        {
            restore.terrain_changed |= terrain_changed(pose, inputs);
        }
        if restore.stage == RestoreStage::Requested
            && let Some(trace) = trace.as_deref_mut()
        {
            trace.record(ReplayEvent::Outcome {
                id: event.id,
                shown,
            });
        }
        failed |= restore.pending.observe(event.id, shown);
    }
    let now_load = std::time::Duration::try_from_secs_f64(clock.elapsed_s).unwrap_or_default();
    let waited_s = restore
        .requested_at
        .map_or(0.0, |start| now_load.saturating_sub(start).as_secs_f64());
    let plan = restore_plan(RestoreFrame {
        kind: restore.kind,
        stage: restore.stage,
        wanted: pose.region.map(|(spec, _)| spec),
        active: region.as_ref().map(|r| r.grid.spec),
        shown: restore.pending.shown,
        terrain_changed: restore.terrain_changed,
        camera_buried: region
            .as_ref()
            .is_some_and(|r| buried(&r.grid, &pose.camera)),
        interactive: matches!(
            status.as_deref(),
            Some(GlobeRenderStatus::Interactive { .. })
        ),
        state: state.map(|s| *s.get()),
        phase: nav.map(|n| n.phase),
        failed,
        cancelled: restore.cancel && restore.can_cancel(),
        waited_s,
    });
    if restore.stage == RestoreStage::Requested
        && !failed
        && let Some(trace) = trace.as_deref_mut()
    {
        trace.record(ReplayEvent::Frame {
            entered: plan.observation.entered,
            flying: plan.observation.flying,
            waited_s,
        });
    }
    let action = plan.action;
    if plan.set_time {
        worlds.time.set(pose.era, TimeChangeCause::Restore);
    }
    let label = restore.label();
    match action {
        RestoreAction::Wait => return,
        RestoreAction::RequestRegion => {
            let (spec, arrival) = pose
                .region
                .expect("region requested only for a region pose");
            let id = requests.write(RegionRequested {
                era_dir: spec.center,
                snapshot: spec.snapshot,
                purpose: RequestPurpose::Enter,
            });
            if let Some(mut trace) = trace {
                trace.record(ReplayEvent::BeginRestore {
                    id: RequestId(id.id),
                });
            }
            restore.pending.id = Some(RequestId(id.id));
            restore.requested_at = Some(now_load);
            if plan.descend {
                // The view swings round to the saved place and descends to it while the region
                // loads (`timefly_core::flight::resume`).
                let (x, z, yaw) = arrival.ground_pose();
                let (dir, heading) = timefly_flow::navigate::fly_on_globe(&spec.frame(), x, z, yaw);
                let (from, to) = (*worlds.placer.globe(), descent_target(dir.0, heading));
                commands.insert_resource(ResumeDescent {
                    from,
                    to,
                    progress: 0.0,
                    hold: hold_progress(from, to),
                    loaded_at: None,
                    elapsed_s: 0.0,
                    arrival,
                    to_what: match restore.kind {
                        RestoreKind::Link => DescentTo::SharedView,
                        RestoreKind::OwnPlace => DescentTo::OwnPlace,
                        RestoreKind::Repro | RestoreKind::Resume => DescentTo::LastFlight,
                    },
                });
            }
            info!(
                file = pose.file,
                request_id = id.id,
                "{label}: entering its region"
            );
        }
        RestoreAction::PlaceGlobe => {
            let camera = place_globe(&mut worlds, pose);
            commands.insert_resource(HeldCamera {
                world: ShotWorld::Globe,
                camera,
            });
            info!(file = pose.file, "{label}: over the globe");
        }
        RestoreAction::GiveUp => {
            commands.remove_resource::<ResumeDescent>();
            warn!(
                file = pose.file,
                waited_s, failed, "{label}: region restoration stopped"
            );
            if let Some(id) = restore.pending.id.take() {
                commands.write_message(crate::region::RegionCancelRequested(id));
            }
            // Failure messages arrive before NextState takes effect.
            if plan.fallback_to_globe {
                place_globe(&mut worlds, pose);
                // A saved dive point at the flight floor would immediately dive again.
                let globe = worlds.placer.globe_mut();
                globe.altitude_km = globe
                    .altitude_km
                    .max(timefly_core::flight::altitudes::CLOUD_TOP_KM);
            }
        }
        RestoreAction::Cancel => {
            commands.remove_resource::<ResumeDescent>();
            if let Some(id) = restore.pending.id.take() {
                commands.write_message(crate::region::RegionCancelRequested(id));
            }
            // At the flight floor the globe's fly would dive at once.
            let globe = worlds.placer.globe_mut();
            globe.altitude_km = globe
                .altitude_km
                .max(timefly_core::flight::altitudes::CLOUD_TOP_KM);
            info!(file = pose.file, waited_s, "{label}: called off");
        }
        RestoreAction::PlaceRegion => {
            commands.remove_resource::<ResumeDescent>();
            // Over the player's own place the fly is already theirs, and may have been lifted
            // clear of what stands there.
            let mut camera = pose.camera;
            if let Some((_, Arrival::At(fly))) = pose.region {
                *worlds.placer.place_in_region() = fly;
                worlds.fly_chase.reset();
                // A view saved among the swells opens over them, as its fly does.
                if let Some(region) = &region {
                    let lift_m = lift_over_swell_m(&region.grid, fly.pos_m);
                    camera.eye[1] += lift_m;
                    camera.target[1] += lift_m;
                }
            }
            // Changed ground can bury a saved camera. Let the chase reset then.
            if plan.hold_region_camera {
                commands.insert_resource(HeldCamera {
                    world: ShotWorld::Region,
                    camera,
                });
            }
            info!(
                file = pose.file,
                same_spec = plan.same_spec,
                "{label}: in its region"
            );
        }
    }
    restore.stage = action.next(restore.stage);
}

/// Steps a resumed flight's descent to its saved place ([`ResumeDescent`]) while the view is
/// the globe's: paced to the era's pass and the region, easing on above the cloud while the
/// region is late, and through the cloud within
/// [`RESUME_FINISH_S`](timefly_core::flight::resume::RESUME_FINISH_S) once the region is in.
fn descend_to_saved_place(
    mut descent: ResMut<ResumeDescent>,
    nav: Option<Res<Navigation>>,
    state: Option<Res<State<RegionState>>>,
    real: Res<Time<Real>>,
    mut placer: FlyPlacer,
) {
    if nav.is_some_and(|n| n.phase != NavPhase::Globe) {
        return;
    }
    // A loading hitch moves the view at most a tenth of a second's worth.
    let dt_s = real.delta_secs_f64().min(0.1);
    let loaded = state.is_some_and(|s| *s.get() == RegionState::InRegion);
    if loaded && descent.loaded_at.is_none() {
        descent.loaded_at = Some(descent.progress);
    }
    descent.elapsed_s += dt_s;
    descent.progress = descent_progress(
        descent.progress,
        dt_s,
        resume_descent_s(),
        descent.hold,
        descent.loaded_at,
    );
    *placer.globe_mut() = descent_pose(descent.from, descent.to, descent.progress);
}

/// Holds the region camera at the shot's pose (saved in region-local metres, drawn in render
/// space).
fn hold_region_camera(
    held: Res<HeldCamera>,
    scene: Option<Res<DrawnRegion>>,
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

/// Keys that do nothing in the game alone (but `Shift` descends with the Minecraft controls,
/// [`plays`]), but go before the browser's or the system's own
/// shortcuts: copying the address, a screen capture or another window must not move the view.
const MODIFIER_KEYS: [KeyCode; 8] = [
    KeyCode::ShiftLeft,
    KeyCode::ShiftRight,
    KeyCode::ControlLeft,
    KeyCode::ControlRight,
    KeyCode::AltLeft,
    KeyCode::AltRight,
    KeyCode::SuperLeft,
    KeyCode::SuperRight,
];

/// Whether pressing `code` is a move in the game rather than half of a system shortcut.
fn plays(code: KeyCode, scheme: Option<&ControlScheme>) -> bool {
    let descends = scheme == Some(&ControlScheme::Minecraft)
        && matches!(code, KeyCode::ShiftLeft | KeyCode::ShiftRight);
    code != SHOT_KEY && (descends || !MODIFIER_KEYS.contains(&code))
}

/// The player's first input lets the chase camera go, and makes a shared view their flight.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn release_held_camera(
    held: Option<Res<HeldCamera>>,
    restore: Option<ResMut<ShotRestore>>,
    scheme: Option<Res<ControlScheme>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    scroll: Option<Res<AccumulatedMouseScroll>>,
    touches: Option<Res<Touches>>,
    mut commands: Commands,
) {
    let viewed = restore.filter(|r| r.only_viewed() && !r.restoring());
    if held.is_none() && viewed.is_none() {
        return;
    }
    let key = keys.is_some_and(|k| {
        k.get_just_pressed()
            .any(|code| plays(*code, scheme.as_deref()))
    });
    let button = mouse.is_some_and(|m| m.get_just_pressed().next().is_some());
    let scrolled = scroll.is_some_and(|s| s.delta != Vec2::ZERO);
    let touched = touches.is_some_and(|t| t.iter_just_pressed().next().is_some());
    if key || button || scrolled || touched {
        if held.is_some() {
            info!("the held camera is released");
            commands.remove_resource::<HeldCamera>();
        }
        if let Some(mut restore) = viewed {
            restore.flown = true;
        }
    }
}

#[cfg(test)]
mod restore_tests {
    use super::*;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};

    /// `Shift` is half of a system shortcut with the classic keys and a descent with
    /// Minecraft's, where it must let a held camera go.
    #[test]
    fn shift_plays_only_with_the_minecraft_controls() {
        let minecraft = Some(&ControlScheme::Minecraft);
        for shift in [KeyCode::ShiftLeft, KeyCode::ShiftRight] {
            assert!(plays(shift, minecraft));
            assert!(!plays(shift, Some(&ControlScheme::Classic)) && !plays(shift, None));
        }
        assert!(!plays(KeyCode::ControlLeft, minecraft));
        assert!(!plays(SHOT_KEY, minecraft));
        assert!(plays(KeyCode::KeyW, None));
    }

    #[test]
    fn streaming_restore_distinguishes_repro_from_resume() {
        let spec = RegionSpec::new(geo_to_render(latlon_to_geo(42., 3.)), YearsBp(0.), 1);
        let frame = || RestoreFrame {
            kind: RestoreKind::Resume,
            stage: RestoreStage::Requested,
            wanted: Some(spec),
            active: Some(spec),
            shown: true,
            terrain_changed: false,
            camera_buried: false,
            interactive: true,
            state: Some(RegionState::InRegion),
            phase: Some(NavPhase::Flying),
            failed: false,
            cancelled: false,
            waited_s: 1.,
        };
        let request = restore_plan(RestoreFrame {
            stage: RestoreStage::WaitGlobe,
            ..frame()
        });
        assert!(request.set_time && request.descend);
        assert!(restore_plan(frame()).hold_region_camera);
        assert!(
            !restore_plan(RestoreFrame {
                terrain_changed: true,
                ..frame()
            })
            .hold_region_camera
        );
        // A link's camera outlasts an update, unless the new ground is over it.
        let changed = |camera_buried| {
            restore_plan(RestoreFrame {
                kind: RestoreKind::Link,
                terrain_changed: true,
                camera_buried,
                ..frame()
            })
        };
        assert!(changed(false).hold_region_camera);
        assert!(!changed(true).hold_region_camera);
        assert!(
            restore_plan(RestoreFrame {
                kind: RestoreKind::Link,
                camera_buried: true,
                ..frame()
            })
            .hold_region_camera,
            "the sender's own ground"
        );
        let moved = Some(RegionSpec {
            snapshot: YearsBp(500.),
            ..spec
        });
        let resumed = restore_plan(RestoreFrame {
            active: moved,
            ..frame()
        });
        assert_eq!(resumed.action, RestoreAction::PlaceRegion);
        assert!(!resumed.hold_region_camera);
        assert_eq!(
            restore_plan(RestoreFrame {
                kind: RestoreKind::Repro,
                active: moved,
                ..frame()
            })
            .action,
            RestoreAction::Wait
        );
        assert!(
            restore_plan(RestoreFrame {
                kind: RestoreKind::Repro,
                terrain_changed: true,
                ..frame()
            })
            .hold_region_camera
        );
        assert_eq!(
            restore_plan(RestoreFrame {
                shown: false,
                ..frame()
            })
            .action,
            RestoreAction::Wait
        );
        assert!(
            restore_plan(RestoreFrame {
                active: None,
                failed: true,
                ..frame()
            })
            .fallback_to_globe
        );
        assert!(
            !restore_plan(RestoreFrame {
                failed: true,
                ..frame()
            })
            .fallback_to_globe
        );
    }
}
