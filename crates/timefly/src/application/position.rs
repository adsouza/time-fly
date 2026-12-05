//! Shared flight position projection for the HUD, persistence and captures.
use crate::fly_camera::{FlyState, chase_look_pitch_deg};
use crate::globe_flight::{GlobeFlightState, GlobeLook};
use crate::region::navigate::GEOGRAPHIC_FRAME_MAX_YEARS;
use crate::terrain::TerrainScene;
use crate::time::GlobeTime;
use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::flight::chase::{globe_look_offset_range, globe_look_pitch_deg};
use timefly_core::flight::globe::GlobeFlight;
use timefly_core::flight::position::{compass_bearing_deg, region_bearing_deg};
use timefly_core::geo::{RenderDir, geo_to_latlon, render_to_geo};
use timefly_core::worldgen::frame::RegionFrame;
use timefly_core::worldgen::generate::RegionSpec;
/// The fly's altitude above sea level, in the active world's units.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Altitude {
    /// In a region (local metres above sea level).
    Metres(f32),
    /// On the globe.
    Kilometres(f64),
}

/// The fly's altitude for the overlay, written by whichever world shows the fly; `None` when
/// neither does.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq)]
pub struct FlyAltitude(pub Option<Altitude>);

/// Which world shows the fly.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShotWorld {
    Globe,
    Region,
}

/// The fly's place, as the HUD shows it and a bug shot is named.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Place {
    pub world: ShotWorld,
    /// The era frame's latitude and longitude (degrees).
    pub lat_deg: f64,
    pub lon_deg: f64,
    /// Metres above sea level.
    pub altitude_m: f64,
    /// True compass bearing of the fly's heading (degrees clockwise from north).
    pub heading_deg: f64,
    /// How far below the horizontal the chase camera looks (degrees).
    pub look_pitch_deg: f64,
    /// The era shown: the region's snapshot in a region, the globe's time on the globe.
    pub era_years: f64,
}

impl Place {
    /// Whether the era's frame differs from today's, so the readout carries a past-frame label.
    pub fn in_a_past_frame(&self) -> bool {
        self.era_years > GEOGRAPHIC_FRAME_MAX_YEARS
    }
}

/// The fly's place this frame, or `None` when no world shows the fly. Written after the
/// worlds place their cameras.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq)]
pub struct FlyPlace(pub Option<Place>);

/// The fly's place over the globe.
pub fn globe_place(flight: &GlobeFlight, look_offset_deg: f64, era: YearsBp) -> Place {
    let (lat_deg, lon_deg) = geo_to_latlon(render_to_geo(RenderDir(flight.dir)));
    let (lo, hi) = globe_look_offset_range(flight.altitude_km);
    Place {
        world: ShotWorld::Globe,
        lat_deg,
        lon_deg,
        altitude_m: flight.altitude_km * 1000.0,
        heading_deg: compass_bearing_deg(flight.dir, flight.heading),
        look_pitch_deg: globe_look_pitch_deg(flight.altitude_km) + look_offset_deg.clamp(lo, hi),
        era_years: era.0,
    }
}

/// The fly's place in the region `spec` describes.
pub fn region_place(fly: &FlyState, spec: &RegionSpec) -> Place {
    let frame = RegionFrame {
        center: spec.center,
    }
    .basis();
    let (x, z) = (fly.pos_m.x, fly.pos_m.z);
    let (lat_deg, lon_deg) = geo_to_latlon(render_to_geo(frame.local_to_dir(x, z)));
    Place {
        world: ShotWorld::Region,
        lat_deg,
        lon_deg,
        altitude_m: fly.pos_m.y,
        heading_deg: region_bearing_deg(&frame, x, z, f64::from(fly.yaw)),
        look_pitch_deg: chase_look_pitch_deg(fly.pitch),
        era_years: spec.snapshot.0,
    }
}

/// Writes [`FlyPlace`] from whichever world shows the fly.
pub(crate) fn update_fly_place(
    altitude: Res<FlyAltitude>,
    fly: Res<FlyState>,
    scene: Option<Res<TerrainScene>>,
    flight: Res<GlobeFlightState>,
    look: Res<GlobeLook>,
    time: Option<Res<GlobeTime>>,
    mut place: ResMut<FlyPlace>,
) {
    let next = match altitude.0 {
        Some(Altitude::Metres(_)) => scene.map(|s| region_place(&fly, &s.grid.spec)),
        Some(Altitude::Kilometres(_)) => Some(globe_place(
            &flight.0,
            look.offset_deg,
            time.map_or(YearsBp(0.0), |t| t.years()),
        )),
        None => None,
    };
    if place.0 != next {
        place.0 = next;
    }
}

/// Install once whether requested by the game, a headless resume, or an isolated overlay.
pub(crate) fn install(app: &mut App) {
    if !app.is_plugin_added::<PositionPlugin>() {
        app.add_plugins(PositionPlugin);
    }
}
struct PositionPlugin;
impl Plugin for PositionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FlyPlace>()
            .init_resource::<FlyAltitude>()
            .add_systems(
                Update,
                update_fly_place
                    .after(crate::fly_camera::FlySystems::Apply)
                    .after(crate::globe_flight::GlobeFlightSystems::Apply),
            );
    }
}
