//! Geometric and time bounds shared by every persisted flight pose.
use super::ShotPose;
use bevy::math::{Vec3, Vec4};
use timefly_core::{deep_time::YearsBp, geo::Coordinates, region::REGION_SIZE_M};

/// The largest distance (m) from a region's centre, along either axis, that a saved fly may be:
/// the inner field reaches half its side, and a hop recentres the region well before the fly
/// leaves it.
const MAX_REGION_OFFSET_M: f64 = REGION_SIZE_M;
/// Saved heights (m above sea level in a region; km above the surface over the globe) beyond
/// these are corrupt.
const MIN_REGION_HEIGHT_M: f64 = -100_000.0;
const MAX_GLOBE_ALTITUDE_KM: f64 = 100_000.0;

#[derive(Clone, Debug, PartialEq, thiserror::Error)]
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
            && (MIN_REGION_HEIGHT_M..=timefly_core::flight::altitudes::REGION_CLOUD_BASE_M)
                .contains(&y)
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
    let up = bevy::math::DVec3::from_array(g.dir);
    let heading = bevy::math::DVec3::from_array(g.heading);
    if up.dot(heading).abs() > 1e-3 {
        return Err(PoseError::Direction("the tangent globe heading"));
    }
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
