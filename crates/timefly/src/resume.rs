//! Resumes the flight where the player left off.
//!
//! A play launch saves the fly's pose about once a second while it moves, and again as the app
//! exits: natively to `resume.json` in the game's state folder (beside `window.json`, see
//! `crate::window_memory::resolve_state_dir`), on the web to `localStorage` under
//! [`RESUME_KEY`]. Saving as the fly goes, not only at exit, matters twice over: on macOS Cmd+Q
//! never returns from `App::run`, and a browser tab can close without the game hearing of it.
//!
//! The saved pose is a bug shot's sidecar ([`ShotPose`]), so the file also works as
//! `--from-shot resume.json`. The next plain launch restores it through the same steps a repro
//! takes ([`ShotRestore::resume`]): the era first, then the fly over the globe, or the region
//! entered again and the fly placed in it, every move through the `FlyPlacer`.
//!
//! - **What is saved:** where the fly is (latitude, longitude, altitude), which way it heads and
//!   looks, the camera, the era, and whether it is over the globe or in a region.
//! - **When:** only while the world on screen is settled: over the interactive globe, or flying
//!   in a region. A dive, a hop or a snapshot change keeps the last settled pose, and so does a
//!   resume still under way, so a slow start never overwrites the flight it is restoring.
//! - **Who:** plain play launches ([`saves_flight`]). The benchmarks, probes, data checks and
//!   bug-shot repros neither save nor resume; `--region` and `--new-flight` save but start
//!   where they say ([`resumes_flight`]). `TIMEFLY_LOG_DIR` moves the file with the logs, so
//!   tests and CI never touch the player's.
//! - **Falling back:** a saved flight that is missing, unreadable, from another sidecar version
//!   or implausible ([`plausible`]) is ignored and the game opens as usual. A region that this
//!   build cannot load, or that never comes, leaves the fly over the globe where it was before
//!   it went down; one generated with another spec still takes the fly, lifted clear of any new
//!   ground by the fly's own floor.

use std::path::PathBuf;

use bevy::prelude::*;
use timefly_core::worldgen::REGION_SIZE_M;
use timefly_core::{deep_time::YearsBp, geo::Coordinates};

use crate::application::position::{FlyPlace, Place, ShotWorld};
use crate::application::snapshot::{ShotPose, ShotRestore, ShotSources, parse_shot};
use crate::args::LaunchArgs;
use crate::diagnostics::session::UtcTime;
use crate::globe::GlobeRenderStatus;
use crate::region::RegionState;
use crate::region::navigate::{NavPhase, Navigation};

/// The saved flight's file inside the state folder (native).
pub const RESUME_FILE: &str = "resume.json";
/// The saved flight's `localStorage` key (web).
pub const RESUME_KEY: &str = "timefly.resume";
/// The least time between two saves while the fly moves (real seconds). A closed tab loses at
/// most this much flight.
pub const SAVE_INTERVAL_S: f64 = 1.0;
/// What the `file` field of a saved flight says (a sidecar names its PNG there; a saved flight
/// has none).
pub const RESUME_FILE_FIELD: &str = "resume";

/// The largest distance (m) from a region's centre, along either axis, that a saved fly may be:
/// the inner field reaches half its side, and a hop recentres the region well before the fly
/// leaves it.
const MAX_REGION_OFFSET_M: f64 = REGION_SIZE_M;
/// Saved heights (m above sea level in a region; km above the surface over the globe) beyond
/// these are corrupt.
const MAX_REGION_HEIGHT_M: f64 = 100_000.0;
const MAX_GLOBE_ALTITUDE_KM: f64 = 100_000.0;

/// Whether this launch saves the flight: play only, not the benchmarks, probes, data checks or
/// a bug shot's repro (which would overwrite the player's flight with the shot's).
pub fn saves_flight(args: &LaunchArgs) -> bool {
    !args.scrub_bench
        && !args.region_bench
        && !args.low_flight_bench
        && !args.journey_bench
        && args.diagnostics_probe.is_none()
        && args.check_data.is_none()
        && args.hydro_check.is_none()
        && args.bake_ridged_steps.is_none()
        && args.from_shot.is_none()
}

/// Whether this launch starts at the saved flight: a play launch that does not name its own
/// start (`--region`) or ask for the usual opening (`--new-flight`).
pub fn resumes_flight(args: &LaunchArgs) -> bool {
    saves_flight(args) && args.region.is_none() && !args.new_flight
}

/// Where the saved flight is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResumeStore {
    /// A file (native).
    File(PathBuf),
    /// The browser's `localStorage`, under [`RESUME_KEY`] (web).
    Browser,
}

impl ResumeStore {
    /// This machine's store: the state folder's [`RESUME_FILE`] natively (`None` without a
    /// state folder), `localStorage` on the web.
    pub fn for_this_machine() -> Option<ResumeStore> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let env = crate::diagnostics::session::store::log_root_env();
            crate::window_memory::resolve_state_dir(std::env::consts::OS, &env)
                .map(|dir| ResumeStore::File(dir.join(RESUME_FILE)))
        }
        #[cfg(target_arch = "wasm32")]
        {
            Some(ResumeStore::Browser)
        }
    }

    pub fn read(&self) -> Result<Option<String>, crate::storage::StorageError> {
        use crate::storage::{Scope, StorageError};
        match self {
            Self::File(path) => match std::fs::read_to_string(path) {
                Ok(text) => Ok(Some(text)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(StorageError::Read(e)),
            },
            Self::Browser => Scope::Local.read(RESUME_KEY),
        }
    }
    pub fn write(&self, text: &str) -> Result<(), crate::storage::StorageError> {
        use crate::storage::{Scope, StorageError};
        match self {
            Self::File(path) => {
                crate::storage::replace(path, text.as_bytes()).map_err(StorageError::Write)
            }
            Self::Browser => Scope::Local.write(RESUME_KEY, text),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ResumeError {
    #[error(transparent)]
    Storage(#[from] crate::storage::StorageError),
    #[error(transparent)]
    Snapshot(#[from] crate::application::snapshot::SnapshotError),
    #[error("invalid saved flight: {0}")]
    InvalidPose(#[from] PoseError),
}

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum PoseError {
    #[error("saved coordinates are outside the globe")]
    Coordinates,
    #[error("{0} is not finite")]
    NonFinite(&'static str),
    #[error("{0} is not a unit vector")]
    Direction(&'static str),
    #[error("the era {0} is out of range")]
    Era(f64),
    #[error("the globe altitude {0} km is out of range")]
    Altitude(f64),
    #[error("the camera rotation is not a unit quaternion")]
    Rotation,
    #[error("the region snapshot {0} is out of range")]
    Snapshot(f64),
    #[error("the region fly {0:?} is outside its region")]
    OutsideRegion([f64; 3]),
}

/// Validated values at the save boundary. Globe distances are kilometres,
/// while local positions and elevations are metres.
#[derive(Debug, PartialEq)]
struct SavedAltitudeKm(f64);
impl SavedAltitudeKm {
    fn checked(value: f64) -> Result<Self, PoseError> {
        (0.0..=MAX_GLOBE_ALTITUDE_KM)
            .contains(&value)
            .then_some(Self(value))
            .ok_or(PoseError::Altitude(value))
    }
}

#[derive(Debug, PartialEq)]
struct SavedPositionM([f64; 3]);
impl SavedPositionM {
    fn checked(position: [f64; 3]) -> Result<Self, PoseError> {
        let [x, y, z] = position;
        (x.abs().max(z.abs()) <= MAX_REGION_OFFSET_M
            && y.abs() <= MAX_REGION_HEIGHT_M
            && position.iter().all(|v| v.is_finite()))
        .then_some(Self(position))
        .ok_or(PoseError::OutsideRegion(position))
    }
}

/// Whether a saved pose can be restored: every number finite and in range, unit directions,
/// and a region's fly near its centre. Anything else is a damaged or foreign file.
pub fn plausible(pose: &ShotPose) -> Result<(), PoseError> {
    let finite = |name: &'static str, values: &[f64]| {
        values
            .iter()
            .all(|v| v.is_finite())
            .then_some(())
            .ok_or(PoseError::NonFinite(name))
    };
    let unit = |name: &'static str, v: [f64; 3]| {
        finite(name, &v)?;
        let length = Vec3::from_array(v.map(|c| c as f32)).length();
        ((length - 1.0).abs() < 1e-3)
            .then_some(())
            .ok_or(PoseError::Direction(name))
    };
    finite(
        "the place",
        &[
            pose.lat_deg,
            pose.lon_deg,
            pose.altitude_m,
            pose.heading_deg,
            pose.look_pitch_deg,
        ],
    )?;
    Coordinates::degrees(pose.lat_deg, pose.lon_deg).ok_or(PoseError::Coordinates)?;
    if YearsBp::checked(pose.era_years).is_none() {
        return Err(PoseError::Era(pose.era_years));
    }
    let g = &pose.globe;
    unit("the globe direction", g.dir)?;
    unit("the globe heading", g.heading)?;
    finite("the globe view", &[g.altitude_km, g.look_offset_deg])?;
    SavedAltitudeKm::checked(g.altitude_km)?;
    let c = &pose.camera;
    finite("the camera", &[c.eye, c.target, c.up].concat())?;
    finite("the camera rotation", &c.rotation)?;
    let q = c.rotation;
    if (Vec4::from_array(q.map(|v| v as f32)).length() - 1.0).abs() > 1e-3 {
        return Err(PoseError::Rotation);
    }
    if let Some(r) = &pose.region {
        unit("the region centre", r.center)?;
        if YearsBp::checked(r.snapshot_years).is_none() {
            return Err(PoseError::Snapshot(r.snapshot_years));
        }
        finite("the region fly", &r.fly_pos_m)?;
        finite(
            "the region view",
            &[r.yaw_rad, r.pitch_rad, r.sea_level_anomaly_m],
        )?;
        SavedPositionM::checked(r.fly_pos_m)?;
    }
    Ok(())
}

/// The saved flight in `store`: `Ok(None)` when nothing is saved, `Err` with the reason when
/// what is saved cannot be restored.
pub fn load(store: &ResumeStore) -> Result<Option<ShotPose>, ResumeError> {
    let Some(text) = store.read()? else {
        return Ok(None);
    };
    let pose = parse_shot(&text)?;
    plausible(&pose)?;
    Ok(Some(pose))
}

/// Whether the world showing the fly is settled enough to save: the interactive globe with no
/// region on the way, or flying in a region. Missing resources (a test app) count as settled.
pub fn settled(
    world: ShotWorld,
    phase: Option<&NavPhase>,
    state: Option<RegionState>,
    globe_interactive: bool,
) -> bool {
    match world {
        ShotWorld::Globe => {
            globe_interactive
                && phase.is_none_or(|p| *p == NavPhase::Globe)
                && state.is_none_or(|s| s == RegionState::Globe)
        }
        ShotWorld::Region => {
            phase.is_none_or(|p| *p == NavPhase::Flying)
                && state.is_none_or(|s| s == RegionState::InRegion)
        }
    }
}

/// Saves the flight to `store` as the player flies ([`save_flight`]).
pub struct ResumePlugin {
    pub store: ResumeStore,
}

/// The saver's state.
#[derive(Resource, Debug)]
pub struct ResumeSaver {
    pub store: ResumeStore,
    /// The place last saved, so a fly at rest is not saved again.
    last_place: Option<Place>,
    /// When a write was last attempted (real seconds), including failures.
    last_attempt_s: Option<f64>,
    /// A failed write is logged once, not every second.
    warned: bool,
}

impl ResumeSaver {
    pub fn new(store: ResumeStore) -> ResumeSaver {
        ResumeSaver {
            store,
            last_place: None,
            last_attempt_s: None,
            warned: false,
        }
    }
}

impl Plugin for ResumePlugin {
    fn build(&self, app: &mut App) {
        crate::application::position::install(app);
        app.insert_resource(ResumeSaver::new(self.store.clone()))
            .add_systems(Last, save_flight);
    }
}

/// Saves the pose at most every [`SAVE_INTERVAL_S`] while the place changes, and at once when
/// the app is asked to exit (in `Last`, after the HUD's place is updated in `Update`); never while the world is between states or a resume is restoring.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn save_flight(
    sources: ShotSources,
    place: Res<FlyPlace>,
    restore: Option<Res<ShotRestore>>,
    nav: Option<Res<Navigation>>,
    state: Option<Res<State<RegionState>>>,
    status: Option<Res<GlobeRenderStatus>>,
    time: Res<Time<Real>>,
    mut exits: MessageReader<AppExit>,
    mut saver: ResMut<ResumeSaver>,
) {
    let exiting = exits.read().count() > 0;
    let Some(now_place) = place.0 else {
        return;
    };
    if restore.is_some_and(|r| r.restoring()) {
        return;
    }
    let globe_interactive = status
        .as_deref()
        .is_none_or(|s| matches!(s, GlobeRenderStatus::Interactive { .. }));
    if !settled(
        now_place.world,
        nav.as_deref().map(|n| &n.phase),
        state.map(|s| *s.get()),
        globe_interactive,
    ) {
        return;
    }
    if saver.last_place == Some(now_place) {
        return;
    }
    let now = time.elapsed_secs_f64();
    let due = saver
        .last_attempt_s
        .is_none_or(|at| now - at >= SAVE_INTERVAL_S);
    if !(due || exiting) {
        return;
    }
    let utc = UtcTime::from_unix_millis(crate::diagnostics::now_unix_millis());
    let Some(mut pose) = sources.pose(utc) else {
        return;
    };
    pose.file = RESUME_FILE_FIELD.to_string();
    let json = match serde_json::to_string_pretty(&pose) {
        Ok(json) => json,
        Err(e) => {
            error!(error = %e, "resume: the flight did not serialise");
            return;
        }
    };
    saver.last_attempt_s = Some(now);
    match saver.store.write(&json) {
        Ok(()) => {
            saver.last_place = Some(now_place);
            saver.warned = false;
        }
        Err(e) if !saver.warned => {
            warn!(error = %e, "resume: the flight was not saved");
            saver.warned = true;
        }
        Err(_) => {}
    }
}

#[cfg(test)]
mod tests;
