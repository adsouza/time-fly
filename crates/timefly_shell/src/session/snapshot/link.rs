//! A shared view as a link: the pose of a bug shot packed into the page's `?view=` parameter, so
//! the same place, heading, camera and date open in another browser.
//!
//! The world needs no seed of its own from the sender. A region is a function of its centre, its
//! date and constants of the build ([`crate::region::REGION_SEED`]), so the link carries the
//! region's spec to the bit, and a tag of what the ground was generated from ([`ground_tag`]) to
//! tell when this build makes different ground there. What moves (animals, boats, trains) runs
//! on each player's own clock and is not shared.
//!
//! A code reads `<pose>~<words>`, all of it characters a URL never escapes:
//!
//! - **The pose** is base64url of little-endian fields: a version, the fields [`encode`] writes,
//!   and a CRC-32 of all of it, so a link cut short or mistyped is refused, not misread.
//! - **The words** ([`place_words`]) say where it is to whoever reads the link, as a bug shot's
//!   name does. Nothing reads them back. They come last so that a link never ends in a `-` or
//!   `_`, which chat programs drop from the end of an address.
//!
//! Links live on in messages and bug reports: a change to the fields takes a new version, and
//! [`decode`] keeps reading the old ones.
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use bevy::math::DVec3;
use timefly_core::deep_time::YearsBp;
use timefly_core::flight::altitudes::CLOUD_TOP_KM;
use timefly_core::flight::globe::GlobeFlight;

use super::{
    CameraShot, GlobeShot, NoiseShot, PoseError, RegionShot, SIDECAR_VERSION, ShotName, ShotPose,
    ShotWorld, WindowShot, place_words, plausible,
};
use crate::application::position::{globe_place, region_place};
use crate::args::NoiseMode;
use crate::region::GenerationContract;

/// The page's parameter that carries a shared view (`?view=`; natively `--view=`).
pub const VIEW_PARAM: &str = "view";
/// The web game's page, which the links made on the desktop open.
pub const WEB_GAME: &str = "https://tf.adsouza.net/";
/// The pose's format.
const VERSION: u8 = 1;
/// The world byte.
const GLOBE: u8 = 0;
const REGION: u8 = 1;
/// The trailing CRC-32.
const CHECK_BYTES: usize = 4;
/// What the text fields of a pose from a link say (a link carries no session or build line).
const FROM_LINK: &str = "shared link";

/// A view read from a link.
#[derive(Clone, Debug, PartialEq)]
pub struct SharedView {
    pub pose: ShotPose,
    /// What the sender's region was generated from ([`ground_tag`]); `None` over the globe or
    /// where the sender's game did not know.
    pub ground: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum LinkError {
    #[error("the link is incomplete or damaged")]
    Damaged,
    #[error("the link comes from a newer version of the game")]
    Version(u8),
    #[error("the link's view is not a place: {0}")]
    Pose(#[from] PoseError),
}

/// A fingerprint of what a region's ground was generated from. Never 0, which a link writes for
/// an unknown ground.
pub fn ground_tag(contract: &GenerationContract) -> Option<u32> {
    let json = serde_json::to_vec(contract).ok()?;
    Some(crc32fast::hash(&json).max(1))
}

/// The code for `pose`, for the page's [`VIEW_PARAM`].
pub fn encode(pose: &ShotPose) -> String {
    let mut out = Writer::default();
    out.0.push(VERSION);
    let region = pose
        .region
        .as_ref()
        .filter(|_| pose.world == ShotWorld::Region);
    out.0.push(if region.is_some() { REGION } else { GLOBE });
    out.f64s(&[pose.era_years]);
    if let Some(r) = region {
        out.f64s(&r.center);
        out.f64s(&[r.snapshot_years, r.sea_level_anomaly_m]);
        out.u32s(&[r.seed, r.inner_res, r.apron_res]);
        out.f64s(&r.fly_pos_m);
        // Both were widened from the fly's own f32.
        out.f32s(&[r.yaw_rad as f32, r.pitch_rad as f32]);
        let ground = pose.generation.as_ref().and_then(ground_tag);
        out.u32s(&[ground.unwrap_or(0)]);
    } else {
        out.f64s(&pose.globe.dir);
        out.f64s(&pose.globe.heading);
        out.f64s(&[pose.globe.altitude_km, pose.globe.look_offset_deg]);
    }
    out.f64s(&pose.camera.eye);
    // Widened from the camera's f32 rotation.
    out.f32s(&pose.camera.rotation.map(|v| v as f32));
    // For whoever looks into a report: the build, the window, and how far the terrain's quality
    // had stepped down. None of them changes what the link opens.
    out.u32s(&[build_number(&pose.build_sha)]);
    let (width, height) = pose.window.logical_size().unwrap_or((0, 0));
    out.u32s(&[width, height]);
    out.f32s(&[
        pose.noise.as_ref().map_or(0.0, |n| n.reduction),
        pose.render_scale.unwrap_or(0.0),
    ]);
    let check = crc32fast::hash(&out.0);
    out.u32s(&[check]);
    format!(
        "{}~{}",
        URL_SAFE_NO_PAD.encode(&out.0),
        place_words(&ShotName::of_pose(pose))
    )
}

/// Reads a code ([`encode`]), or a whole link that carries one.
pub fn decode(text: &str) -> Result<SharedView, LinkError> {
    let code = code_in(text).unwrap_or(text).trim();
    let packed = code.split_once('~').map_or(code, |(pose, _)| pose);
    let bytes = URL_SAFE_NO_PAD
        .decode(packed)
        .map_err(|_| LinkError::Damaged)?;
    // A later version may check itself some other way, so its number is read first.
    match bytes.first() {
        Some(&VERSION) => {}
        Some(&other) => return Err(LinkError::Version(other)),
        None => return Err(LinkError::Damaged),
    }
    let (body, check) = bytes
        .split_last_chunk::<CHECK_BYTES>()
        .ok_or(LinkError::Damaged)?;
    if crc32fast::hash(body) != u32::from_le_bytes(*check) {
        return Err(LinkError::Damaged);
    }
    let mut fields = Reader(&body[1..]);
    let view = read_v1(&mut fields).ok_or(LinkError::Damaged)?;
    if !fields.0.is_empty() {
        return Err(LinkError::Damaged);
    }
    plausible(&view.pose)?;
    Ok(place(view))
}

/// The code inside a link (`https://…/?view=CODE&…`), or `None` for text that is not one.
pub fn code_in(text: &str) -> Option<&str> {
    let (_, query) = text.split_once('?')?;
    let query = query.split('#').next()?;
    query
        .split('&')
        .find_map(|pair| pair.strip_prefix(VIEW_PARAM)?.strip_prefix('='))
}

/// The fields after the version. The place's words are left blank ([`place`] fills them once
/// the numbers are known to be sound).
fn read_v1(fields: &mut Reader) -> Option<SharedView> {
    let world = match fields.byte()? {
        GLOBE => ShotWorld::Globe,
        REGION => ShotWorld::Region,
        _ => return None,
    };
    let era_years = fields.f64()?;
    let mut ground = None;
    let mut region = None;
    let mut globe = GlobeShot {
        dir: DVec3::Z.to_array(),
        heading: DVec3::Y.to_array(),
        altitude_km: CLOUD_TOP_KM,
        look_offset_deg: 0.0,
    };
    match world {
        ShotWorld::Region => {
            let center = fields.f64s()?;
            let [snapshot_years, sea_level_anomaly_m] = fields.f64s()?;
            let [seed, inner_res, apron_res] = fields.u32s()?;
            let fly_pos_m = fields.f64s()?;
            let [yaw, pitch] = fields.f32s()?;
            let [tag] = fields.u32s()?;
            ground = (tag != 0).then_some(tag);
            region = Some(RegionShot {
                center,
                snapshot_years,
                seed,
                inner_res,
                apron_res,
                sea_level_anomaly_m,
                fly_pos_m,
                yaw_rad: f64::from(yaw),
                pitch_rad: f64::from(pitch),
            });
        }
        ShotWorld::Globe => {
            globe.dir = fields.f64s()?;
            globe.heading = fields.f64s()?;
            [globe.altitude_km, globe.look_offset_deg] = fields.f64s()?;
        }
    }
    let eye: [f64; 3] = fields.f64s()?;
    let rotation: [f32; 4] = fields.f32s()?;
    let rotation = rotation.map(f64::from);
    let turn = bevy::math::DQuat::from_array(rotation);
    let [build] = fields.u32s()?;
    let [width, height] = fields.u32s()?;
    let [reduction, render_scale] = fields.f32s()?;
    let in_region = world == ShotWorld::Region;
    let pose = ShotPose {
        version: SIDECAR_VERSION,
        generation: None,
        file: FROM_LINK.to_string(),
        utc: String::new(),
        world,
        lat_deg: 0.0,
        lon_deg: 0.0,
        altitude_m: 0.0,
        heading_deg: 0.0,
        look_pitch_deg: 0.0,
        era_years,
        fly_position: [0.0; 3],
        globe,
        region,
        camera: CameraShot {
            eye,
            target: (DVec3::from_array(eye) + turn * DVec3::NEG_Z).to_array(),
            up: (turn * DVec3::Y).to_array(),
            rotation,
        },
        build_sha: format!("{build:08x}"),
        build: FROM_LINK.to_string(),
        session_id: FROM_LINK.to_string(),
        window: WindowShot {
            width,
            height,
            scale_factor: 1.0,
        },
        noise: in_region.then(|| NoiseShot {
            mode: NoiseMode::Adaptive.name().to_string(),
            reduction: reduction.clamp(0.0, 1.0),
        }),
        render_scale: (in_region && render_scale > 0.0 && render_scale <= 1.0)
            .then_some(render_scale),
    };
    Some(SharedView { pose, ground })
}

/// Fills in what follows from a sound pose: the place in words, the fly's position, and for a
/// region the globe's fly above it (where a region that will not load leaves the player).
fn place(mut view: SharedView) -> SharedView {
    let pose = &mut view.pose;
    let place = if let Some(r) = &pose.region {
        let (spec, fly) = (r.spec(), r.fly());
        let (dir, heading) =
            timefly_flow::navigate::fly_on_globe(&spec.frame(), fly.pos_m.x, fly.pos_m.z, fly.yaw);
        pose.globe.dir = dir.0.to_array();
        pose.globe.heading = heading.to_array();
        pose.fly_position = r.fly_pos_m;
        region_place(&fly, &spec)
    } else {
        let g = &pose.globe;
        let flight = GlobeFlight {
            dir: DVec3::from_array(g.dir),
            heading: DVec3::from_array(g.heading),
            altitude_km: g.altitude_km,
        };
        pose.fly_position = flight.position_km().to_array();
        globe_place(&flight, g.look_offset_deg, YearsBp(pose.era_years))
    };
    pose.lat_deg = place.lat_deg;
    pose.lon_deg = place.lon_deg;
    pose.altitude_m = place.altitude_m;
    pose.heading_deg = place.heading_deg;
    pose.look_pitch_deg = place.look_pitch_deg;
    view
}

/// The first eight hex digits of a commit as a number; 0 for a build without one.
fn build_number(sha: &str) -> u32 {
    let hex = sha.get(..8).unwrap_or(sha);
    u32::from_str_radix(&format!("{hex:0<8}"), 16).unwrap_or(0)
}

#[derive(Default)]
struct Writer(Vec<u8>);

impl Writer {
    fn f64s(&mut self, values: &[f64]) {
        self.0.extend(values.iter().flat_map(|v| v.to_le_bytes()));
    }
    fn f32s(&mut self, values: &[f32]) {
        self.0.extend(values.iter().flat_map(|v| v.to_le_bytes()));
    }
    fn u32s(&mut self, values: &[u32]) {
        self.0.extend(values.iter().flat_map(|v| v.to_le_bytes()));
    }
}

/// The bytes not yet read; every read is `None` past the end.
struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*head)
    }
    /// `COUNT` values of `N` bytes each.
    fn values<T, const N: usize, const COUNT: usize>(
        &mut self,
        read: fn([u8; N]) -> T,
    ) -> Option<[T; COUNT]> {
        let mut values = Vec::with_capacity(COUNT);
        for _ in 0..COUNT {
            values.push(read(self.take()?));
        }
        values.try_into().ok()
    }
    fn byte(&mut self) -> Option<u8> {
        self.take::<1>().map(|[b]| b)
    }
    fn f64(&mut self) -> Option<f64> {
        self.take().map(f64::from_le_bytes)
    }
    fn f64s<const COUNT: usize>(&mut self) -> Option<[f64; COUNT]> {
        self.values(f64::from_le_bytes)
    }
    fn f32s<const COUNT: usize>(&mut self) -> Option<[f32; COUNT]> {
        self.values(f32::from_le_bytes)
    }
    fn u32s<const COUNT: usize>(&mut self) -> Option<[u32; COUNT]> {
        self.values(u32::from_le_bytes)
    }
}

#[cfg(test)]
#[path = "link_tests.rs"]
mod tests;
