//! Version 1 on disk. Fields added to this version are optional for older saves.
use super::{ShotWorld, SnapshotError};
use serde::{Deserialize, Serialize};

/// The sidecar's format version.
pub const SIDECAR_VERSION: u32 = 1;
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

/// The window at the shot: physical pixels and the scale factor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowShot {
    pub width: u32,
    pub height: u32,
    pub scale_factor: f32,
}

/// The terrain noise state at the shot, so a report of "it looked noisy" says what was drawn.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NoiseShot {
    /// The launch mode: `adaptive`, `full` or `simple`.
    pub mode: String,
    /// The reduction drawn at the shot's frame, 0 (full detail) to 1 (simplified).
    pub reduction: f32,
}

/// The sidecar: everything needed to stand where the shot was taken.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShotPose {
    pub version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generation: Option<crate::region::GenerationContract>,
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

#[derive(Deserialize)]
struct Header {
    version: u32,
}

/// Dispatch before decoding the body so a changed schema reports its actual version.
pub(super) fn decode(text: &str) -> Result<ShotPose, SnapshotError> {
    let header: Header = serde_json::from_str(text)?;
    match header.version {
        1 => decode_v1(text),
        other => Err(SnapshotError::Version(other)),
    }
}

fn decode_v1(text: &str) -> Result<ShotPose, SnapshotError> {
    let pose: ShotPose = serde_json::from_str(text)?;
    if pose.world == ShotWorld::Region && pose.region.is_none() {
        return Err(SnapshotError::MissingRegion);
    }
    super::plausible(&pose)?;
    Ok(pose)
}
