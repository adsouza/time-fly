//! Shared flight position projection for the HUD, persistence and captures: the read models
//! [`FlyPlace`] (where the fly is, as the HUD shows it) and [`FlyMotion`] (the fly as the speed
//! meter and the minimap sample it). The HUD reads these, never the flight state itself.
use crate::application::flight::{FlyState, GlobeFlightState, GlobeLook, chase_look_pitch_deg};
use crate::application::placement::FlyPlacements;
use crate::application::schedule::{FlySystems, GlobeFlightSystems};
use crate::application::view::DrawnRegion;
use crate::time::GlobeTime;
use bevy::math::DVec3;
use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::flight::chase::{globe_look_offset_range, globe_view_pitches_deg};
use timefly_core::flight::globe::GlobeFlight;
use timefly_core::flight::position::{compass_bearing_deg, region_bearing_deg};
use timefly_core::geo::{EARTH_RADIUS_KM, RenderDir, geo_to_latlon, render_to_geo};
use timefly_core::region::frame::RegionFrame;
use timefly_core::region::grid::RegionSpec;
use timefly_core::surface::GEOGRAPHIC_FRAME_MAX_YEARS;
/// The fly's altitude above sea level (and height above the drawn surface in regions), in the
/// active world's units.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Altitude {
    /// In a region: local metres above sea level (`asl_m`) and above the drawn surface (`agl_m`).
    Metres { asl_m: f32, agl_m: f32 },
    /// Under the water in a region (metres below its surface).
    Depth(f32),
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

/// The fly as the speed meter and the minimap sample it in one frame.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct FlySample {
    /// The world the position is in.
    pub world: ShotWorld,
    /// [`FlyPlacements`] when sampled: a change between two samples is a placement.
    pub placements: u32,
    /// Where the fly is (m): region-local (y up), or on the globe from its centre in the render
    /// frame (the direction times the radius plus the altitude).
    pub pos_m: DVec3,
    /// The horizontal heading: a unit vector perpendicular to `up`.
    pub heading: DVec3,
    /// Up at the fly: a unit vector.
    pub up: DVec3,
}

impl FlySample {
    /// The region's fly: its local position, facing `−z` turned by its yaw, up `+y`.
    pub fn region(fly: &FlyState, placements: FlyPlacements) -> FlySample {
        let yaw = f64::from(fly.yaw);
        FlySample {
            world: ShotWorld::Region,
            placements: placements.count(),
            pos_m: fly.pos_m,
            heading: DVec3::new(-yaw.sin(), 0.0, -yaw.cos()),
            up: DVec3::Y,
        }
    }

    /// The globe's fly: its point on the sphere at its altitude, its tangent heading, up along
    /// its direction.
    pub fn globe(flight: &GlobeFlight, placements: FlyPlacements) -> FlySample {
        let up = flight.dir.normalize();
        FlySample {
            world: ShotWorld::Globe,
            placements: placements.count(),
            pos_m: up * (EARTH_RADIUS_KM + flight.altitude_km) * 1000.0,
            heading: horizontal(flight.heading, up).unwrap_or(DVec3::ZERO),
            up,
        }
    }

    /// A region sample's yaw (radians): the turn from `−z` to its heading, as the region's fly
    /// keeps it.
    pub fn yaw(&self) -> f32 {
        (-self.heading.x).atan2(-self.heading.z) as f32
    }
}

/// `v` with its part along the unit `up` removed, as a unit vector (`None` when nothing is left).
fn horizontal(v: DVec3, up: DVec3) -> Option<DVec3> {
    (v - up * v.dot(up)).try_normalize()
}

/// The fly's sample this frame, in the world that shows it ([`FlyPlace`]'s), or `None` when
/// no world shows the fly. Written with [`FlyPlace`].
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq)]
pub struct FlyMotion(pub Option<FlySample>);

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
        look_pitch_deg: globe_view_pitches_deg(flight.altitude_km, look_offset_deg.clamp(lo, hi)).1,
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

/// Writes [`FlyPlace`] and [`FlyMotion`] from whichever world shows the fly.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub fn update_fly_place(
    altitude: Res<FlyAltitude>,
    fly: Res<FlyState>,
    scene: Option<Res<DrawnRegion>>,
    flight: Res<GlobeFlightState>,
    look: Res<GlobeLook>,
    time: Option<Res<GlobeTime>>,
    placements: Option<Res<FlyPlacements>>,
    (mut place, mut motion): (ResMut<FlyPlace>, ResMut<FlyMotion>),
) {
    let placements = placements.map_or_else(FlyPlacements::default, |p| *p);
    let next = match altitude.0 {
        Some(Altitude::Metres { .. } | Altitude::Depth(_)) => {
            scene.map(|s| region_place(&fly, &s.grid.spec))
        }
        Some(Altitude::Kilometres(_)) => Some(globe_place(
            &flight.0,
            look.offset_deg,
            time.map_or(YearsBp(0.0), |t| t.years()),
        )),
        None => None,
    };
    let sample = next.map(|p| match p.world {
        ShotWorld::Region => FlySample::region(&fly, placements),
        ShotWorld::Globe => FlySample::globe(&flight.0, placements),
    });
    if place.0 != next {
        place.0 = next;
    }
    if motion.0 != sample {
        motion.0 = sample;
    }
}

/// Install once whether requested by the game, a headless resume, or an isolated overlay.
pub fn install(app: &mut App) {
    if !app.is_plugin_added::<PositionPlugin>() {
        app.add_plugins(PositionPlugin);
    }
}
struct PositionPlugin;
impl Plugin for PositionPlugin {
    #[tracing::instrument(name = "PositionPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<FlyPlace>()
            .init_resource::<FlyAltitude>()
            .init_resource::<FlyMotion>()
            .add_systems(
                Update,
                update_fly_place
                    .after(FlySystems::Apply)
                    .after(GlobeFlightSystems::Apply),
            );
    }
}
