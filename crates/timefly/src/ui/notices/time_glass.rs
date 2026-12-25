//! The hourglass of a time step's hold and a dive's: the older world in the upper bulb, the newer
//! below. A dive has the world it descends into in both, flowing down (owner's ask, 2026-12-25), and
//! the fly circles it (`cloud::circle`). A step forward squeezes the upper globe through the neck
//! into the lower bulb; a step back runs the flow upward. Each globe is painted live (`time_glass.wesl`) from its era's frame in the
//! globe's timeline, so a jump into deep time reshapes the continents as they pass through.
//!
//! Each hold starts with Hainan facing the viewer (owner's ask, 2026-12-15): at its present-day
//! place for recent eras, carried with its crust back to 65 Ma and held at that place for older
//! eras, so 250 Ma still shows Pangaea ([`facing`], [`FOLLOW_CRUST_MAX_MYR`]). Then the globes
//! turn slowly west to east ([`SPIN_RAD_PER_S`]).
//!
//! A hold has no known length, so the glass drains on a curve: 90 % of the world has passed when
//! the last hold of its kind would have ended ([`drained`]) and 99 % after as long again. Then the
//! last of it runs out and the trickle stops, leaving the whole globe turning (owner's ask,
//! 2026-12-24).

use std::f64::consts::LN_10;

use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat, TextureViewDescriptor,
    TextureViewDimension,
};
use bevy::shader::ShaderRef;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{RenderDir, geo_to_render, latlon_to_geo};
use timefly_core::geodynamics::CrustModel;
use timefly_core::surface::timeline::{FrameSelection, Timeline};

use super::stage::{dive_shown, picture_node};
use super::{NavigationNotices, ReconstructionMotion, show_node};
use crate::data::GlobeData;
use crate::navigation::carry_crust_position;

/// The place each globe turns toward the viewer: Hainan (19.2° N, 109.7° E).
pub const FACING_LAT_LON: (f64, f64) = (19.2, 109.7);
/// The oldest age the facing point follows Hainan's crust to (owner's ask, 2026-12-15): older
/// steps face where it lay then, so 250 Ma still shows Pangaea.
pub const FOLLOW_CRUST_MAX_MYR: f64 = 65.0;

const SHADER: Handle<Shader> = uuid_handle!("3c5d8f61-2a7e-4b19-9e0d-6f41c2b7a953");

/// The hold a first (time step, dive) is expected to take (s), before any has been timed: the
/// web's Indus steps took ~14.7 s (2026-12-14 bench), native ones a few seconds. A first dive
/// works out the era's rivers too, so it takes about twice as long.
const FIRST_EXPECTED_S: (f64, f64) = if cfg!(target_arch = "wasm32") {
    (15.0, 30.0)
} else {
    (6.0, 10.0)
};
/// The range a timed hold may set the next one's expectation to (s).
const EXPECTED_RANGE_S: (f64, f64) = (2.0, 40.0);
/// Twice the expected hold in, when 99 % has passed, the rest runs out over this (s).
const RUN_OUT_S: f64 = 0.6;
/// The glass fades in over this (s).
const FADE_IN_S: f64 = 0.3;
/// How fast the globes turn west to east from their facing point (rad/s): a full turn in about
/// 42 s, so Hainan stays in view through a step of a few seconds (owner's ask, 2026-12-15).
pub const SPIN_RAD_PER_S: f64 = 0.15;

/// What the shader draws. `flow`: (share of the world in the lower bulb, +1 flowing down or −1
/// up, how far the globes have turned east of their facing point (rad), opacity). `anomaly`: the sea-level anomaly (m) taken from the (older, newer) frame's
/// elevation, as the globe takes it. `facing`: the (latitude, longitude) in radians each globe
/// turns toward the viewer, (older, newer), in its era's frame.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub struct TimeGlassParams {
    pub flow: Vec4,
    pub anomaly: Vec4,
    pub facing: Vec4,
}

/// The glass's material: the params and each bulb's era frame (a cube of elevation, ICE-6G_C
/// frames with their ice fraction in blue).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct TimeGlassMaterial {
    #[uniform(0)]
    pub params: TimeGlassParams,
    #[texture(1, dimension = "cube")]
    #[sampler(2)]
    pub older: Handle<Image>,
    #[texture(3, dimension = "cube")]
    #[sampler(4)]
    pub newer: Handle<Image>,
}

impl UiMaterial for TimeGlassMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

/// The glass node, with what it shows this frame.
#[derive(Component, Default, Debug)]
pub(super) struct TimeGlass {
    pub params: TimeGlassParams,
    /// The (older, newer) ages in the bulbs while it shows.
    pub eras: Option<(YearsBp, YearsBp)>,
}

/// The glass's shader and material, where there is a renderer (the time-glass sheet example
/// adds it alone).
pub struct TimeGlassMaterialPlugin;

impl Plugin for TimeGlassMaterialPlugin {
    #[tracing::instrument(name = "TimeGlassMaterialPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        if app.get_sub_app(RenderApp).is_none() {
            return;
        }
        let shader = Shader::from_wesl(
            include_str!("../../../assets/shaders/time_glass.wesl"),
            "embedded://timefly/time_glass.wesl",
        );
        let _ = app
            .world_mut()
            .resource_mut::<Assets<Shader>>()
            .insert(SHADER.id(), shader);
        app.add_plugins(UiMaterialPlugin::<TimeGlassMaterial>::default());
    }
}

/// A one-texel cube of sea level: the bulbs' frames until the globe's data is in.
pub fn placeholder_cube() -> Image {
    let mut image = Image::new_fill(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image.sampler = ImageSampler::linear();
    image
}

/// The glass's node: hidden until a step shows it. It draws only where the material's assets
/// exist (headless tests have none).
pub(super) fn spawn(
    column: &mut ChildSpawnerCommands,
    images: Option<&mut Assets<Image>>,
    materials: Option<&mut Assets<TimeGlassMaterial>>,
) {
    let mut glass = column.spawn((
        Name::new("Time-step hourglass"),
        TimeGlass::default(),
        picture_node(),
        Pickable::IGNORE,
    ));
    if let (Some(images), Some(materials)) = (images, materials) {
        let cube = images.add(placeholder_cube());
        glass.insert(MaterialNode(materials.add(TimeGlassMaterial {
            params: TimeGlassParams::default(),
            older: cube.clone(),
            newer: cube,
        })));
    }
}

/// The (from, to) ages the glass shows: a time step's, or the one a dive descends into twice.
/// `None` for the other holds.
pub(super) fn shown(notices: &NavigationNotices) -> Option<(YearsBp, YearsBp)> {
    match (notices.age, notices.motion) {
        (Some(to), ReconstructionMotion::TimeTravelFrom(from)) if from != to => Some((from, to)),
        _ => dive_shown(notices).map(|age| (age, age)),
    }
}

/// The share of the world through the neck `elapsed_s` into a hold expected to hold for
/// `expected_s`: 90 % at the expected time, 99 % after as long again, and all of it
/// [`RUN_OUT_S`] later.
pub fn drained(elapsed_s: f64, expected_s: f64) -> f32 {
    let creeping_s = elapsed_s.clamp(0.0, 2.0 * expected_s);
    let left = (-LN_10 * creeping_s / expected_s).exp();
    let run_out = ((elapsed_s - creeping_s).max(0.0) / RUN_OUT_S).min(1.0);
    (1.0 - left * (1.0 - run_out)) as f32
}

/// The share of the world in the lower (newer) bulb: a step forward (to a smaller age) or a dive
/// fills it; a step back empties it into the upper bulb.
pub fn lower_share(from: YearsBp, to: YearsBp, drained: f32) -> f32 {
    if to.0 <= from.0 {
        drained
    } else {
        1.0 - drained
    }
}

/// The frame a bulb shows for `age`, with the sea-level anomaly to take from its elevation: the
/// heavier endpoint of the globe's own selection, so the bulb shows the era the globe shows.
pub fn era_frame(timeline: &Timeline, age: YearsBp) -> (usize, f32) {
    let deep = |d: timefly_core::surface::timeline::DeepBracket| {
        if d.frames.older_weight > 0.5 {
            (d.frames.older, d.sea_level_anomaly_m[1] as f32)
        } else {
            (d.frames.younger, d.sea_level_anomaly_m[0] as f32)
        }
    };
    match timeline.select_frames(age.myr()) {
        FrameSelection::Recent(b) if b.older_weight > 0.5 => (b.older, 0.0),
        FrameSelection::Recent(b) => (b.younger, 0.0),
        FrameSelection::Deep(d) => deep(d),
        FrameSelection::Bridge {
            recent,
            deep_weight,
            ..
        } if deep_weight <= 0.5 => (recent, 0.0),
        FrameSelection::Bridge { deep: d, .. } => deep(d),
    }
}

/// The latitude and longitude (rad) of render direction `d` (y north).
pub fn lat_lon(d: RenderDir) -> Vec2 {
    let d = d.0.normalize();
    Vec2::new(d.y.clamp(-1.0, 1.0).asin() as f32, d.x.atan2(d.z) as f32)
}

/// Where [`FACING_LAT_LON`] lies in `age`'s frame (lat, lon in rad): carried with its crust
/// from the present back to [`FOLLOW_CRUST_MAX_MYR`] and held there for older ages, or left at
/// its present-day place where no plate carries it.
pub fn facing(timeline: &Timeline, crust: &CrustModel, age: YearsBp) -> Vec2 {
    let (lat, lon) = FACING_LAT_LON;
    let today = geo_to_render(latlon_to_geo(lat, lon));
    let carried_to = YearsBp(age.0.min(YearsBp::from_myr(FOLLOW_CRUST_MAX_MYR).0));
    let era = carry_crust_position(timeline, crust, today, YearsBp(0.0), carried_to, |_| None);
    lat_lon(era.unwrap_or(today))
}

/// A step's bulbs' params beyond the flow: each era's sea-level anomaly and facing point.
pub fn era_params(globe: &GlobeData, older: YearsBp, newer: YearsBp) -> (Vec4, Vec4) {
    let (_, older_anomaly) = era_frame(&globe.timeline, older);
    let (_, newer_anomaly) = era_frame(&globe.timeline, newer);
    let older_facing = facing(&globe.timeline, &globe.crust, older);
    let newer_facing = facing(&globe.timeline, &globe.crust, newer);
    (
        Vec4::new(older_anomaly, newer_anomaly, 0.0, 0.0),
        older_facing.extend(newer_facing.x).extend(newer_facing.y),
    )
}

/// The hold being shown, with when it started, and how long the last (time step, dive) held.
pub(super) struct GlassRun {
    shown: Option<((YearsBp, YearsBp), f64)>,
    expected_s: (f64, f64),
}

impl Default for GlassRun {
    fn default() -> Self {
        Self {
            shown: None,
            expected_s: FIRST_EXPECTED_S,
        }
    }
}

impl GlassRun {
    fn expected(&mut self, (from, to): (YearsBp, YearsBp)) -> &mut f64 {
        if from == to {
            &mut self.expected_s.1
        } else {
            &mut self.expected_s.0
        }
    }

    /// Seconds into `hold` at `now`: another hold than the last one starts afresh, and the last
    /// one's length is what its kind is expected to take from then on.
    fn elapsed(&mut self, hold: Option<(YearsBp, YearsBp)>, now: f64) -> f64 {
        if let Some((last, started)) = self.shown.filter(|(last, _)| Some(*last) != hold) {
            *self.expected(last) = (now - started).clamp(EXPECTED_RANGE_S.0, EXPECTED_RANGE_S.1);
            self.shown = None;
        }
        if self.shown.is_none() {
            self.shown = hold.map(|hold| (hold, now));
        }
        self.shown.map_or(0.0, |(_, started)| now - started)
    }
}

pub(super) fn animate(
    notices: Res<NavigationNotices>,
    time: Res<Time<Real>>,
    mut run: Local<GlassRun>,
    mut glass: Single<(&mut Node, &mut TimeGlass)>,
) {
    let (node, state) = &mut *glass;
    let hold = shown(&notices);
    show_node(node, hold.is_some());
    let elapsed = run.elapsed(hold, time.elapsed_secs_f64());
    let Some((from, to)) = hold else {
        if state.eras.is_some() {
            state.eras = None;
        }
        return;
    };
    let eras = Some((YearsBp(from.0.max(to.0)), YearsBp(from.0.min(to.0))));
    if state.eras != eras {
        state.eras = eras;
    }
    let down = if to.0 <= from.0 { 1.0 } else { -1.0 };
    let flow = Vec4::new(
        lower_share(from, to, drained(elapsed, *run.expected((from, to)))),
        down,
        (elapsed * SPIN_RAD_PER_S).rem_euclid(std::f64::consts::TAU) as f32,
        (elapsed / FADE_IN_S).min(1.0) as f32,
    );
    if state.params.flow != flow {
        state.params.flow = flow;
    }
}

/// Hands the glass's params and its eras' frames to its material.
pub(super) fn bind_eras(
    glass: Query<(&TimeGlass, &MaterialNode<TimeGlassMaterial>), Changed<TimeGlass>>,
    globe: Option<Res<GlobeData>>,
    mut materials: ResMut<Assets<TimeGlassMaterial>>,
    mut bound: Local<Option<(YearsBp, YearsBp, Vec4, Vec4)>>,
) {
    let Ok((state, node)) = glass.single() else {
        return;
    };
    let Some(mut material) = materials.get_mut(&node.0) else {
        return;
    };
    let mut params = state.params;
    if let (Some(globe), Some((older, newer))) = (globe.as_deref(), state.eras) {
        // The eras' frames and facing points, worked out once a step.
        let (anomaly, facing) = match *bound {
            Some((o, n, anomaly, facing)) if (o, n) == (older, newer) => (anomaly, facing),
            _ => {
                let (anomaly, facing) = era_params(globe, older, newer);
                *bound = Some((older, newer, anomaly, facing));
                material.older = globe
                    .frame_image(era_frame(&globe.timeline, older).0)
                    .clone();
                material.newer = globe
                    .frame_image(era_frame(&globe.timeline, newer).0)
                    .clone();
                (anomaly, facing)
            }
        };
        params.anomaly = anomaly;
        params.facing = facing;
    }
    material.params = params;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::notices::NavNoticeUiPlugin;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;
    use timefly_core::surface::timeline::{FrameMeta, FrameSource};

    #[test]
    fn the_glass_drains_to_ninety_percent_by_the_expected_time_then_empties_for_good() {
        assert_eq!(drained(0.0, 6.0), 0.0);
        assert!((drained(6.0, 6.0) - 0.9).abs() < 1e-6);
        assert!((drained(3.0, 6.0) - (1.0 - 0.1f32.sqrt())).abs() < 1e-6);
        assert!((drained(12.0, 6.0) - 0.99).abs() < 1e-6);
        let shares: Vec<f32> = (0..200)
            .map(|i| drained(f64::from(i) / 10.0, 6.0))
            .collect();
        assert!(shares.is_sorted(), "{shares:?}");
        // Exactly all of it, either way up: the shader stops the trickle there.
        let (old, new) = (YearsBp(21_000.), YearsBp(0.));
        for elapsed_s in [12.0 + RUN_OUT_S, 60.0, 600.0] {
            let all = drained(elapsed_s, 6.0);
            assert_eq!(lower_share(old, new, all), 1.0);
            assert_eq!(lower_share(new, old, all), 0.0);
        }
    }

    #[test]
    fn hainan_faces_the_viewer_at_its_present_place() {
        let (lat, lon) = FACING_LAT_LON;
        let at = lat_lon(geo_to_render(latlon_to_geo(lat, lon)));
        assert!((at.x.to_degrees() - 19.2).abs() < 1e-4, "{at}");
        assert!((at.y.to_degrees() - 109.7).abs() < 1e-4, "{at}");
    }

    #[test]
    fn forward_fills_the_lower_bulb_and_back_fills_the_upper() {
        let (old, new) = (YearsBp(21_000.), YearsBp(0.));
        assert_eq!(lower_share(old, new, 0.0), 0.0);
        assert_eq!(lower_share(old, new, 0.9), 0.9);
        assert_eq!(lower_share(new, old, 0.0), 1.0);
        assert!((lower_share(new, old, 0.9) - 0.1).abs() < 1e-6);
    }

    fn timeline() -> Timeline {
        let ice = |age_myr, slot| FrameMeta {
            age_myr,
            source: FrameSource::Ice6g,
            image_slot: slot,
        };
        let deep = |age_myr, slot, rotation| FrameMeta {
            age_myr,
            source: FrameSource::PaleoDem {
                source_rotation_age_myr: rotation,
            },
            image_slot: slot,
        };
        // Present and 21 ka ICE-6G_C, then the bridge at 1 Ma and PaleoDEMs at 5 and 66 Ma.
        Timeline::new(
            vec![
                ice(0.0, 0),
                ice(0.021, 1),
                deep(1.0, 2, 0.0),
                deep(5.0, 3, 5.0),
                deep(66.0, 4, 66.0),
            ],
            vec![(0.0, 0.0), (0.021, -120.0), (1.0, -40.0)],
        )
        .unwrap()
    }

    #[test]
    fn each_bulb_shows_the_frame_the_globe_leans_on() {
        let t = timeline();
        assert_eq!(era_frame(&t, YearsBp(0.)), (0, 0.0));
        assert_eq!(era_frame(&t, YearsBp(21_000.)), (1, 0.0));
        assert_eq!(era_frame(&t, YearsBp(5_000.)), (0, 0.0));
        assert_eq!(era_frame(&t, YearsBp::from_myr(66.0)), (4, 0.0));
        assert_eq!(era_frame(&t, YearsBp::from_myr(60.0)), (4, 0.0));
        assert_eq!(era_frame(&t, YearsBp::from_myr(10.0)), (3, 0.0));
        // Near the bridge frame, its sea-level anomaly comes along.
        let (frame, anomaly) = era_frame(&t, YearsBp::from_myr(1.2));
        assert_eq!(frame, 2);
        assert_eq!(anomaly, t.sea_level_anomaly_m(1.2) as f32);
    }

    #[test]
    fn the_glass_shows_for_a_time_step_or_a_dive_and_drains_its_way() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, NavNoticeUiPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                500,
            )));
        app.update();
        let state = |app: &mut App| {
            let world = app.world_mut();
            let (display, eras, flow) = world
                .query::<(&Node, &TimeGlass)>()
                .single(world)
                .map(|(node, glass)| (node.display, glass.eras, glass.params.flow))
                .unwrap();
            (display, eras, flow)
        };
        let (old, new) = (YearsBp(21_000.), YearsBp(0.));
        for (from, to, down) in [(old, new, 1.0), (new, old, -1.0)] {
            app.insert_resource(NavigationNotices {
                motion: ReconstructionMotion::TimeTravelFrom(from),
                age: Some(to),
                ..default()
            });
            app.update();
            let (display, eras, first) = state(&mut app);
            assert_eq!((display, eras), (Display::Flex, Some((old, new))));
            assert_eq!(first.y, down);
            // Each step starts with its facing point at the centre, then the globes turn.
            assert_eq!(first.z, 0.0);
            app.update();
            let second = state(&mut app).2;
            assert!(
                (second.z - 0.5 * SPIN_RAD_PER_S as f32).abs() < 1e-6,
                "{second}"
            );
            // The world moves toward the bulb it is bound for, and the glass fades in.
            assert_eq!((second.x - first.x).signum(), down);
            assert!(second.w > first.w);
            app.insert_resource(NavigationNotices::default());
            app.update();
            assert_eq!(state(&mut app).0, Display::None);
        }
        // A dive has the world it descends into in both bulbs, flowing down, and a resumed flight
        // whose region is late runs on with the same glass.
        let dive = |age, resume_held| NavigationNotices {
            motion: ReconstructionMotion::Dive,
            age,
            resume_held,
            ..default()
        };
        app.insert_resource(dive(Some(old), None));
        app.update();
        let (display, eras, first) = state(&mut app);
        assert_eq!((display, eras), (Display::Flex, Some((old, old))));
        assert_eq!((first.x, first.y, first.z), (0.0, 1.0, 0.0));
        app.insert_resource(dive(None, Some(old)));
        app.update();
        let (display, eras, second) = state(&mut app);
        assert_eq!((display, eras), (Display::Flex, Some((old, old))));
        assert!(second.x > first.x && second.z > first.z, "{second}");
        // A step straight after it starts afresh, and a snapshot change at the same age shows
        // none.
        let step = |from| NavigationNotices {
            motion: ReconstructionMotion::TimeTravelFrom(from),
            age: Some(old),
            ..default()
        };
        app.insert_resource(step(new));
        app.update();
        let (display, eras, first) = state(&mut app);
        assert_eq!((display, eras), (Display::Flex, Some((old, new))));
        assert_eq!((first.x, first.z), (1.0, 0.0));
        app.insert_resource(step(old));
        app.update();
        assert_eq!(state(&mut app).0, Display::None);
    }

    #[test]
    fn a_timed_step_sets_how_fast_the_next_one_drains() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, NavNoticeUiPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(1)));
        app.update();
        let step = NavigationNotices {
            motion: ReconstructionMotion::TimeTravelFrom(YearsBp(21_000.)),
            age: Some(YearsBp(0.)),
            ..default()
        };
        let share = |app: &mut App| {
            let world = app.world_mut();
            world
                .query::<&TimeGlass>()
                .single(world)
                .unwrap()
                .params
                .flow
                .x
        };
        // A step shown for four 1 s frames holds 4 s (from its first frame to the one that hides
        // it); the next one's share after its first second follows that.
        app.insert_resource(NavigationNotices { ..step });
        for _ in 0..4 {
            app.update();
        }
        app.insert_resource(NavigationNotices::default());
        app.update();
        app.insert_resource(NavigationNotices { ..step });
        app.update();
        app.update();
        assert!((share(&mut app) - drained(1.0, 4.0)).abs() < 1e-6);
        // A dive goes by the last dive's length, not a step's.
        app.insert_resource(NavigationNotices {
            motion: ReconstructionMotion::Dive,
            age: Some(YearsBp(0.)),
            ..default()
        });
        app.update();
        app.update();
        assert!((share(&mut app) - drained(1.0, FIRST_EXPECTED_S.1)).abs() < 1e-6);
    }
}
