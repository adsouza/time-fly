//! Polar night: beyond the polar circles a region is always dark (Tony's ruling, 2026-12-28; the
//! rest of the world is always in daylight), under the moon, the stars and the auroras.
//!
//! - **How dark.** [`Night`] is the fly's share of the night by its latitude
//!   (`timefly_core::heavens::polar`): 0 by day, 1 from the circle on, with a short dusk between.
//!   `--night` ([`NightPreview`]) makes it 1 anywhere.
//! - **How it darkens.** The region camera's exposure falls ([`NIGHT_STOPS`]), so every material dims
//!   alike, those with a floor under their shade too. The region's sun becomes a full moon: the
//!   same light from the same place, bluer ([`air_light`]). The sky, the fog and the cloud have
//!   night colours of their own (`crate::sky`, `crate::cloud`).
//! - **Lit windows.** The settlements' shader tells the night by that lowered exposure and lights
//!   some of a modern facade's windows (`window_light` in settlement.wesl).
//! - **The sky.** [`night_sky`] gives the dome the auroras and the Milky Way; [`stars`] draws the stars
//!   and the constellations of the region's date.
//! - **The globe** draws the auroras' ovals in its shell of air ([`globe_aurora`]), and its sun sinks
//!   under the horizon near a dive into the night (`crate::globe::paint::dive_sun`).

pub mod stars;

use bevy::math::{DMat3, DVec2, DVec3};
use bevy::prelude::*;
use bevy::render::view::ColorGrading;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::heavens::aurora::{Ovals, over_a_region, over_the_globe};
use timefly_core::heavens::polar::night_share;
use timefly_core::heavens::stars::{Sky, sky_to_region};
use timefly_core::region::frame::{EARTH_RADIUS_M, RegionFrame};
use timefly_core::region::grid::RegionSpec;
pub use timefly_materials::aurora::{AURORA_SHADER, AuroraParams};
use timefly_materials::sky::NightSky;

use crate::application::flight::{FlyEye, GlobeFlightState};
use crate::scene::{REGION_SUN_COLOR, REGION_SUN_LUX};
use crate::terrain::TerrainScene;

/// How far (stops) the region camera's exposure falls in a whole night.
pub const NIGHT_STOPS: f32 = 1.9;
/// How much of its colour the picture keeps at night: eyes see little by moonlight.
const NIGHT_SATURATION: f32 = 0.8;
/// The moonlight's colour (linear), bluer than the moon's disc, as a painter has it.
const MOONLIGHT: Vec3 = Vec3::new(0.52, 0.74, 1.25);
/// A smaller change of the night's share than this leaves the look as it is.
const NIGHT_STEP: f32 = 1.0 / 256.0;

/// The auroras' brightness on the globe and in a region's sky (light per Earth radius of path).
const GLOBE_AURORA: f32 = 150.0;
const REGION_AURORA: f32 = 150.0;
/// The Milky Way's brightness.
const MILKY_WAY: f32 = 0.05;

/// Fixed lighting for checking the regional view at night without flying to a pole.
#[derive(Resource)]
pub struct NightPreview;

/// How much of the night there is where the fly is: 0 in daylight, 1 in a polar night.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Night(pub f32);

/// The systems that decide the night, before those that show it.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NightSystems;

/// Adds the shared aurora module (`aurora.wesl`). Idempotent, like `crate::scene::add_noise_shader`.
pub fn add_aurora_shader(shaders: &mut Assets<Shader>) {
    let aurora = Shader::from_wesl(
        include_str!("../../../timefly/assets/shaders/aurora.wesl"),
        "embedded://timefly/aurora.wesl",
    );
    let _ = shaders.insert(AURORA_SHADER.id(), aurora);
}

/// Adds [`Night`] and the system that keeps it.
pub(crate) fn add_night(app: &mut App) {
    app.init_resource::<Night>()
        .add_systems(Update, follow_night.in_set(NightSystems));
}

/// The latitude (degrees) `at_m` metres from a region's centre, in its era's frame.
pub fn latitude_deg(spec: &RegionSpec, at_m: DVec2) -> f64 {
    geo_to_latlon(render_to_geo(spec.frame().local_to_dir(at_m.x, at_m.y))).0
}

/// Keeps [`Night`] at the fly's latitude, in a region or over the globe.
fn follow_night(
    preview: Option<Res<NightPreview>>,
    scene: Option<Res<TerrainScene>>,
    fly: FlyEye,
    globe: Option<Res<GlobeFlightState>>,
    mut night: ResMut<Night>,
) {
    let lat = match (&scene, &globe) {
        (Some(scene), _) => {
            let at = fly.spot().map_or(DVec2::ZERO, |f| f.pos_m.xz());
            Some(latitude_deg(&scene.grid.spec, at))
        }
        (None, Some(globe)) => Some(globe.0.dir.normalize().y.asin().to_degrees()),
        (None, None) => None,
    };
    let share = if preview.is_some() {
        1.0
    } else {
        lat.map_or(0.0, night_share)
    };
    let ends = share == 0.0 || share == 1.0;
    if share != night.0 && (ends || (share - night.0).abs() >= NIGHT_STEP) {
        night.0 = share;
    }
}

/// What brings a colour meant for the screen up to the camera's lowered exposure.
pub fn night_gain(night: f32) -> f32 {
    (NIGHT_STOPS * night).exp2()
}

/// The region camera's grading: the night's lowered exposure.
pub fn night_grading(night: f32) -> ColorGrading {
    let mut grading = ColorGrading::default();
    grading.global.exposure -= NIGHT_STOPS * night;
    grading.global.post_saturation *= 1.0 - (1.0 - NIGHT_SATURATION) * night;
    grading
}

/// The region's one great light in the air: the sun by day, the full moon by night. Its strength
/// (lux) and colour.
pub fn air_light(night: f32) -> (f32, Color) {
    let sun = Vec3::from_array(REGION_SUN_COLOR.to_linear().to_f32_array_no_alpha());
    let c = sun.lerp(MOONLIGHT, night);
    (REGION_SUN_LUX, Color::linear_rgb(c.x, c.y, c.z))
}

/// The turn from the era's frame to a region's own axes: x east, y up, z south.
fn into_region(frame: &RegionFrame) -> DMat3 {
    let b = frame.basis();
    DMat3::from_cols(b.east, b.center, -b.north).transpose()
}

/// `ovals` as the shader reads them.
fn aurora_params(ovals: &Ovals, turn: DMat3, brightness: f32, form: Vec4) -> AuroraParams {
    AuroraParams {
        axis: (turn * ovals.axis).as_vec3().extend(brightness),
        midnight: (turn * ovals.midnight)
            .as_vec3()
            .extend(ovals.shift.tan() as f32),
        arcs: Vec4::from_array(ovals.arcs.map(|a| a as f32)),
        form,
    }
}

/// The auroras seen from orbit at `age` under a sun toward `sun`: broad sheets, as a camera there
/// has them.
pub fn globe_aurora(age: YearsBp, sun: Vec3) -> AuroraParams {
    let ovals = over_the_globe(age, sun.as_dvec3());
    aurora_params(
        &ovals,
        DMat3::IDENTITY,
        GLOBE_AURORA,
        Vec4::new(0.0048, 0.0007, 0.45, 0.004),
    )
}

/// The auroras over a region at its date: thinner sheets with small folds and rays.
pub fn region_aurora(spec: &RegionSpec) -> AuroraParams {
    let frame = spec.frame();
    aurora_params(
        &over_a_region(spec.snapshot, frame.center),
        into_region(&frame),
        REGION_AURORA,
        Vec4::new(0.0010, 0.0011, 0.85, 0.0009),
    )
}

/// The turn from a sky's equatorial frame to the region's axes at midnight in midwinter.
pub fn sky_turn(spec: &RegionSpec) -> DMat3 {
    sky_to_region(latitude_deg(spec, DVec2::ZERO))
}

/// What a night of `night` adds to the dome over a region whose sky is `sky`, drawn from the
/// render origin `origin_m`.
pub fn night_sky(night: f32, spec: &RegionSpec, sky: &Sky, origin_m: DVec2) -> NightSky {
    let turn = sky_turn(spec);
    let at = |d: DVec3| (turn * d).as_vec3();
    let origin = (origin_m / EARTH_RADIUS_M).as_vec2();
    NightSky {
        state: Vec4::new(night, night_gain(night), 0.0, 0.0),
        origin: Vec4::new(origin.x, 0.0, origin.y, 0.0),
        galactic_pole: at(sky.galactic_pole).extend(MILKY_WAY),
        galactic_centre: at(sky.galactic_centre).extend(0.0),
        aurora: region_aurora(spec),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::heavens::stars::sky_at;

    fn spec(lat: f64, lon: f64) -> RegionSpec {
        RegionSpec::new(geo_to_render(latlon_to_geo(lat, lon)), YearsBp(0.0), 1)
    }

    #[test]
    fn the_night_falls_as_the_fly_crosses_the_circle() {
        // A region just south of the circle: the fly goes north through the dusk.
        let spec = spec(66.0, 25.0);
        let share =
            |north_km: f64| night_share(latitude_deg(&spec, DVec2::new(0.0, -north_km * 1e3)));
        assert_eq!((share(0.0), share(30.0)), (0.0, 0.0));
        assert!((0.1..0.9).contains(&share(48.0)), "{}", share(48.0));
        assert_eq!(share(64.0), 1.0);
    }

    #[test]
    fn a_day_changes_nothing() {
        assert_eq!(night_gain(0.0), 1.0);
        let day = ColorGrading::default();
        assert_eq!(night_grading(0.0).global.exposure, day.global.exposure);
        assert_eq!(
            night_grading(0.0).global.post_saturation,
            day.global.post_saturation
        );
        let (lux, color) = air_light(0.0);
        assert_eq!(lux, REGION_SUN_LUX);
        let off = color.to_linear().to_vec4() - REGION_SUN_COLOR.to_linear().to_vec4();
        assert!(off.length() < 1e-5);
        assert!((night_gain(1.0) * night_grading(1.0).global.exposure.exp2() - 1.0).abs() < 1e-5);
    }

    /// The shader that lights the windows works the night out from the camera's exposure.
    #[test]
    fn the_settlements_shader_knows_how_dark_a_night_is() {
        let shader = include_str!("../../../timefly/assets/shaders/settlement.wesl");
        assert!(shader.contains(&format!("const NIGHT_STOPS: f32 = {NIGHT_STOPS};")));
        for night in [0.0, 0.4, 1.0] {
            let told = -night_grading(night).global.exposure / NIGHT_STOPS;
            assert!((told - night).abs() < 1e-6);
        }
    }

    #[test]
    fn a_regions_auroras_stand_over_it() {
        for (lat, lon) in [
            (69.65, 18.96),
            (78.2, 15.6),
            (-77.85, 166.7),
            (-68.0, -67.0),
        ] {
            let a = region_aurora(&spec(lat, lon));
            let (axis, midnight) = (a.axis.truncate(), a.midnight.truncate());
            assert!((axis.length() - 1.0).abs() < 1e-5 && axis.dot(midnight).abs() < 1e-5);
            // Straight up, in the region's axes: near one of the arcs.
            let side = axis * axis.y.signum();
            let centre = (side + midnight * a.midnight.w).normalize();
            let out = centre.angle_between(Vec3::Y);
            let near = a.arcs.to_array().map(|arc| (arc - out).abs());
            assert!(near.iter().any(|d| *d < 0.02), "{lat} {lon}: {near:?}");
        }
    }

    #[test]
    fn the_pole_star_stands_over_the_regions_north() {
        let spec = spec(69.65, 18.96);
        let sky = sky_at(YearsBp(0.0));
        let night = night_sky(1.0, &spec, &sky, DVec2::new(4_687.5, 0.0));
        assert!((night.origin.x * 6_371.0 - 4.6875).abs() < 0.01);
        let pole = (sky_turn(&spec) * DVec3::Z).as_vec3();
        assert!(pole.z < -0.3 && pole.y > 0.9 && pole.x.abs() < 1e-5);
        assert!((night.galactic_pole.truncate().length() - 1.0).abs() < 1e-5);
    }
}
