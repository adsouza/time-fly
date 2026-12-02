//! The fly's measured speeds for the HUD's `Cruise` and `Climb` lines (journey banner and
//! measured speeds design, "Measured speeds"; owner, 2026-12-01): what the fly actually does,
//! whatever moves it (the throttles, the scroll wheel, a bench's script, a dive, a hop, an
//! emergence, a climb out), never the numbers the keys command.
//!
//! Each frame [`measure_speeds`] samples the fly in the world [`FlyPlace`] shows it in
//! ([`FlySample`]: the region's [`FlyState`] or the globe's [`GlobeFlightState`]) and
//! [`step_speeds`] turns two samples into [`MeasuredSpeeds`]: **Cruise** is the speed along the
//! heading, horizontally (signed, backward negative; strafing moves neither line), **Climb** the
//! vertical speed (signed), over `Time<Real>`, smoothed with the time constant
//! [`SPEED_SMOOTHING_S`]. A frame whose step is below [`STOPPED_BELOW_MPS`] reads zero at once:
//! a fly that stops reads `stopped` when it stops, not seconds later down an exponential tail
//! (the throttle spec's anti-goal: never show a speed that is not happening).
//!
//! **Jumps are not speeds.** A frame is skipped (the smoothed speeds hold) when:
//! - the world changes (globe to region and back: the position changes frame and units); the
//!   first step measured in the new world then takes its own speed, not a decay from the old
//!   world's ([`SpeedMeter`]);
//! - the fly was **placed** ([`FlyPlacements`]): navigation's placements (a region entered, a
//!   dive's swap into the region, a climb's or a lost region's place over the globe, a hop's
//!   swap to the neighbour, which re-bases the region coordinates by about 100 km, a snapshot
//!   change's place at the centre, a hop's turn back or place inside), the placement's lift
//!   clear of a trunk or boulder, a bug shot's repro, and the region bench's pan and poise.
//!   Every one goes through [`FlyPlacer`], which records it with the move;
//! - the region step or tangential globe step exceeds [`MAX_PLAUSIBLE_MPS`]. Radial globe
//!   travel can exceed that speed when several wheel events arrive in one frame;
//! - the frame took no time.
//!
//! The render origin's recentring does not touch the sampled position (`FlyState::pos_m` is
//! region-local; only the drawn transforms are recentred), so it needs no guard. Nor does the
//! hover bob, which is drawn only.

use bevy::math::DVec3;
use bevy::prelude::*;
use timefly_core::flight::globe::GlobeFlight;

use super::position::{FlyPlace, ShotWorld, update_fly_place};
use crate::fly_camera::{FlyState, MAX_STEP_S};
use crate::globe::EARTH_RADIUS_KM;
use crate::globe_flight::GlobeFlightState;

/// The smoothing's time constant (s): readable numbers, still following a change within a
/// second.
pub const SPEED_SMOOTHING_S: f64 = 0.3;
/// Below this (m/s) a line reads `stopped`, and a frame's step this slow reads zero at once
/// ([`step_speeds`]).
pub const STOPPED_BELOW_MPS: f64 = 0.1;
/// A step implying more than this (m/s) is a jump, not flight, and is skipped. Above the
/// fastest real flight with a margin of four: the globe's fastest descent at its top altitude
/// (4 × 0.8 × 7,553 km a second, about 24,200 km/s) with its capped cruise there (about
/// 7,300 km/s) is about 25,300 km/s; the region's fly is far slower (its placement bound,
/// 80 km/s). `the_bound_is_above_the_fastest_flight` checks it.
pub const MAX_PLAUSIBLE_MPS: f64 = 1.0e8;

/// The fly's measured speeds (m/s, signed): `cruise_mps` along its heading (backward
/// negative), `climb_mps` up (down negative). Written each frame by [`measure_speeds`]; read by
/// the HUD's lines (`super::throttle`).
#[derive(Resource, Default, Copy, Clone, Debug, PartialEq)]
pub struct MeasuredSpeeds {
    pub cruise_mps: f64,
    pub climb_mps: f64,
}

/// How many times the fly has been **placed**: put somewhere without flying there (see the
/// module docs for who places it). Each placement is recorded through [`FlyPlacer`] in the
/// frame it moves the fly, so the step across it is skipped.
#[derive(Resource, Default, Copy, Clone, Debug, PartialEq, Eq)]
pub struct FlyPlacements(pub u32);

impl FlyPlacements {
    /// Records a placement.
    pub fn record(&mut self) {
        self.0 = self.0.wrapping_add(1);
    }
}

/// The fly's two poses (the region's [`FlyState`], the globe's [`GlobeFlightState`]) for a
/// system that may **place** the fly, as [`GlobeTimeWriter`](crate::time::GlobeTimeWriter) is
/// for the age: [`FlyPlacer::place_in_region`] and [`FlyPlacer::place_on_globe`] record the
/// placement in the same call that hands out the pose to place, so the speed meter always skips
/// the jump. [`FlyPlacer::fly_mut`] and [`FlyPlacer::globe_mut`] are for flight (an ease, a
/// lift, a bench's scripted path), which the meter reads as speed.
///
/// Without [`FlyPlacements`] (an app with no speed meter) placements are not recorded.
#[derive(bevy::ecs::system::SystemParam)]
pub struct FlyPlacer<'w> {
    fly: ResMut<'w, FlyState>,
    flight: ResMut<'w, GlobeFlightState>,
    placements: Option<ResMut<'w, FlyPlacements>>,
}

impl FlyPlacer<'_> {
    /// The region's fly.
    pub fn fly(&self) -> &FlyState {
        &self.fly
    }

    /// The globe's fly.
    pub fn globe(&self) -> &GlobeFlight {
        &self.flight.0
    }

    /// The region's fly, to fly it (not a placement).
    pub fn fly_mut(&mut self) -> &mut FlyState {
        &mut self.fly
    }

    /// The globe's fly, to fly it (not a placement).
    pub fn globe_mut(&mut self) -> &mut GlobeFlight {
        &mut self.flight.0
    }

    /// Records a placement of the region's fly and returns it to place.
    pub fn place_in_region(&mut self) -> &mut FlyState {
        self.record();
        &mut self.fly
    }

    /// Records a placement of the globe's fly and returns it to place.
    pub fn place_on_globe(&mut self) -> &mut GlobeFlight {
        self.record();
        &mut self.flight.0
    }

    fn record(&mut self) {
        if let Some(placements) = self.placements.as_mut() {
            placements.record();
        }
    }
}

/// The fly as the meter samples it in one frame.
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
            placements: placements.0,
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
            placements: placements.0,
            pos_m: up * (EARTH_RADIUS_KM + flight.altitude_km) * 1000.0,
            heading: horizontal(flight.heading, up).unwrap_or(DVec3::ZERO),
            up,
        }
    }
}

/// `v` with its part along the unit `up` removed, as a unit vector (`None` when nothing is left).
fn horizontal(v: DVec3, up: DVec3) -> Option<DVec3> {
    (v - up * v.dot(up)).try_normalize()
}

/// The smoothed speeds after a frame of `dt_s` seconds (`Time<Real>`) from `prev` to `now`
/// (see the module docs). Pure: the guards and the smoothing.
///
/// The step uses the midpoint up and the final heading transported to that midpoint. A cruise
/// over the curved globe reads level because the chord is perpendicular to the mean up. Each line moving slower than [`STOPPED_BELOW_MPS`] reads zero at once, judged on
/// the distance moved against at most [`MAX_STEP_S`] of the frame: in a longer frame (a hidden
/// tab) the fly itself steps at most that long, so a moving fly is never snapped to zero there
/// and the line reads its true average over the frame.
pub fn step_speeds(
    prev: Option<FlySample>,
    now: FlySample,
    dt_s: f64,
    smoothed: MeasuredSpeeds,
) -> MeasuredSpeeds {
    step_or_skip(prev, now, dt_s, smoothed, false).unwrap_or(smoothed)
}

/// [`step_speeds`], or `None` for a skipped frame. `fresh` takes the step's own speeds instead
/// of easing toward them from `smoothed` (the first step in a new world, [`SpeedMeter`]).
fn step_or_skip(
    prev: Option<FlySample>,
    now: FlySample,
    dt_s: f64,
    smoothed: MeasuredSpeeds,
    fresh: bool,
) -> Option<MeasuredSpeeds> {
    let prev = prev?;
    if !(dt_s.is_finite() && dt_s > 0.0)
        || prev.world != now.world
        || prev.placements != now.placements
    {
        return None;
    }
    let step = now.pos_m - prev.pos_m;
    // Wheel travel is a displacement per line, independent of frame time. On the
    // globe only the tangential travel is speed-limited; placements have their own tag.
    let bounded_distance = if now.world == ShotWorld::Globe {
        (now.up - prev.up).length() * prev.pos_m.length()
    } else {
        step.length()
    };
    if !step.is_finite() || bounded_distance > MAX_PLAUSIBLE_MPS * dt_s {
        return None;
    }
    let up = (prev.up + now.up).try_normalize().unwrap_or(now.up);
    // Both flight models turn before moving. Carry the final heading back along
    // the globe arc to the chord midpoint (the region has constant up).
    let heading = bevy::math::DQuat::from_rotation_arc(now.up, up) * now.heading;
    let climb_m = step.dot(up);
    let cruise_m = (step - up * climb_m).dot(heading);
    let still_m = STOPPED_BELOW_MPS * dt_s.min(f64::from(MAX_STEP_S));
    let ease = if fresh {
        1.0
    } else {
        1.0 - (-dt_s / SPEED_SMOOTHING_S).exp()
    };
    let line = |moved_m: f64, held: f64| {
        if moved_m.abs() < still_m {
            0.0
        } else {
            held + (moved_m / dt_s - held) * ease
        }
    };
    Some(MeasuredSpeeds {
        cruise_mps: line(cruise_m, smoothed.cruise_mps),
        climb_mps: line(climb_m, smoothed.climb_mps),
    })
}

/// The meter between frames: the last sample, and whether the fly has changed world (or come
/// back into view) since the last step measured. Pure, so its frame-to-frame rules are tested
/// directly.
///
/// The frame across a world change is skipped (the readout holds); the first step measured in
/// the new world then takes its own speeds rather than easing from the old world's, so the
/// readout follows the new world's motion at once: a dive reaching the swap at hundreds of
/// km/s must not leave a tail of that descent over the region's tens of km/s. A placement
/// within one world keeps the smoothing (the flight goes on).
#[derive(Clone, Copy, Debug, Default)]
pub struct SpeedMeter {
    last: Option<FlySample>,
    fresh: bool,
}

impl SpeedMeter {
    /// The speeds after a frame of `dt_s` seconds ending at `now` (the fly's sample, or `None`
    /// with no world showing it), from `smoothed`. With no sample the last one is forgotten and
    /// the speeds hold; the next step measured starts afresh, as after a world change.
    pub fn step(
        &mut self,
        now: Option<FlySample>,
        dt_s: f64,
        smoothed: MeasuredSpeeds,
    ) -> MeasuredSpeeds {
        let prev = std::mem::replace(&mut self.last, now);
        let Some(now) = now else {
            return smoothed;
        };
        if prev.is_none_or(|p| p.world != now.world) {
            self.fresh = true;
        }
        match step_or_skip(prev, now, dt_s, smoothed, self.fresh) {
            Some(next) => {
                self.fresh = false;
                next
            }
            None => smoothed,
        }
    }
}

/// Samples the fly in the world the HUD shows it in and steps [`MeasuredSpeeds`] through the
/// [`SpeedMeter`].
fn measure_speeds(
    place: Res<FlyPlace>,
    fly: Res<FlyState>,
    flight: Res<GlobeFlightState>,
    placements: Res<FlyPlacements>,
    time: Res<Time<Real>>,
    mut meter: Local<SpeedMeter>,
    mut speeds: ResMut<MeasuredSpeeds>,
) {
    let now = place.0.map(|p| match p.world {
        ShotWorld::Region => FlySample::region(&fly, *placements),
        ShotWorld::Globe => FlySample::globe(&flight.0, *placements),
    });
    let next = meter.step(now, time.delta_secs_f64(), *speeds);
    if *speeds != next {
        *speeds = next;
    }
}

/// The meter: [`measure_speeds`] after the place is known.
pub(super) struct MeasuredSpeedPlugin;

impl Plugin for MeasuredSpeedPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MeasuredSpeeds>()
            .init_resource::<FlyPlacements>()
            .add_systems(Update, measure_speeds.after(update_fly_place));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight_input::{CLIMB_RANGE, CRUISE_RANGE};
    use crate::region::navigate::PLACEMENT_MPS;
    use timefly_core::flight::altitudes::GLOBE_MAX_ALTITUDE_KM;
    use timefly_core::flight::globe::globe_speed_km_s;

    /// A region sample at `pos` facing `heading` (unit, horizontal).
    fn region(pos: DVec3, heading: DVec3, placements: u32) -> FlySample {
        FlySample {
            world: ShotWorld::Region,
            placements,
            pos_m: pos,
            heading,
            up: DVec3::Y,
        }
    }

    /// Flies `velocity` (m/s) for `secs` at `fps` from `start`, facing `heading`, through
    /// [`step_speeds`]; returns the last sample and the speeds.
    fn fly(
        start: (FlySample, MeasuredSpeeds),
        velocity: DVec3,
        secs: f64,
        fps: f64,
    ) -> (FlySample, MeasuredSpeeds) {
        let (mut sample, mut speeds) = start;
        let dt = 1.0 / fps;
        for _ in 0..(secs * fps).round() as usize {
            let next = FlySample {
                pos_m: sample.pos_m + velocity * dt,
                ..sample
            };
            speeds = step_speeds(Some(sample), next, dt, speeds);
            sample = next;
        }
        (sample, speeds)
    }

    fn within(got: f64, want: f64, share: f64) -> bool {
        (got - want).abs() <= share * want.abs()
    }

    /// Facing north-east (any heading reads the same): forward, backward, up and down each
    /// read their true speed, signed, within 1 % after 2 s of steady motion, at 60 and 30 fps.
    #[test]
    fn forward_backward_up_and_down_read_signed() {
        let heading = DVec3::new(1.0, 0.0, -1.0).normalize();
        let start = region(DVec3::new(10.0, 500.0, -20.0), heading, 0);
        for fps in [60.0, 30.0] {
            for (velocity, cruise, climb) in [
                (heading * 120.0, 120.0, 0.0),
                (heading * -35.0, -35.0, 0.0),
                (DVec3::Y * 16.0, 0.0, 16.0),
                (DVec3::Y * -64.0, 0.0, -64.0),
                (heading * 2_000.0 + DVec3::Y * -800.0, 2_000.0, -800.0),
            ] {
                let (_, got) = fly((start, MeasuredSpeeds::default()), velocity, 2.0, fps);
                assert!(
                    within(got.cruise_mps, cruise, 0.01) && within(got.climb_mps, climb, 0.01),
                    "{velocity} at {fps} fps: {got:?}"
                );
            }
        }
    }

    /// Sideways motion is in neither line; flying diagonally, only the forward share cruises.
    #[test]
    fn strafing_moves_neither_line() {
        let heading = DVec3::NEG_Z;
        let right = DVec3::X;
        let start = region(DVec3::new(0.0, 300.0, 0.0), heading, 0);
        let (_, got) = fly((start, MeasuredSpeeds::default()), right * 50.0, 2.0, 60.0);
        assert_eq!(got, MeasuredSpeeds::default(), "strafing");
        let (_, got) = fly(
            (start, MeasuredSpeeds::default()),
            (right + heading) * 50.0,
            2.0,
            60.0,
        );
        assert!(within(got.cruise_mps, 50.0, 0.01), "{got:?}");
        assert_eq!(got.climb_mps, 0.0);
    }

    /// A fly left alone (its bob is drawn only) reads stopped, from rest and at once after
    /// flying: the stop is not a tail of the smoothing.
    #[test]
    fn a_hovering_fly_reads_stopped() {
        let start = region(DVec3::new(0.0, 80.0, 0.0), DVec3::NEG_Z, 0);
        let (_, got) = fly((start, MeasuredSpeeds::default()), DVec3::ZERO, 1.0, 60.0);
        assert_eq!(got, MeasuredSpeeds::default());
        let flying = MeasuredSpeeds {
            cruise_mps: 4_000.0,
            climb_mps: -250.0,
        };
        let still = step_speeds(Some(start), start, 1.0 / 60.0, flying);
        assert_eq!(still, MeasuredSpeeds::default());
        // So slow it reads stopped is stopped too.
        let (_, got) = fly((start, flying), DVec3::new(0.0, 0.05, -0.05), 0.1, 60.0);
        assert_eq!(got, MeasuredSpeeds::default());
    }

    /// The hop's swap re-bases the region's coordinates by about 100 km in one frame; the
    /// readout holds through it and goes on reading the flight.
    #[test]
    fn a_hop_swap_does_not_spike_the_readout() {
        let heading = DVec3::NEG_Z;
        let start = region(DVec3::new(0.0, 600.0, -45_000.0), heading, 3);
        let (before, speeds) = fly(
            (start, MeasuredSpeeds::default()),
            heading * 300.0,
            2.0,
            60.0,
        );
        assert!(within(speeds.cruise_mps, 300.0, 0.01), "{speeds:?}");
        // The swap: the fly now 45 km inside the neighbour's far side, 98 km back along z.
        let swapped = FlySample {
            pos_m: before.pos_m + DVec3::new(120.0, -40.0, 98_000.0),
            placements: before.placements + 1,
            ..before
        };
        for fps in [60.0, 30.0] {
            let held = step_speeds(Some(before), swapped, 1.0 / fps, speeds);
            assert_eq!(held, speeds, "at {fps} fps");
        }
        let held = step_speeds(Some(before), swapped, 1.0 / 60.0, speeds);
        let (_, after) = fly((swapped, held), heading * 300.0, 1.0, 60.0);
        assert!(within(after.cruise_mps, 300.0, 0.01), "{after:?}");
        assert!(after.climb_mps.abs() < STOPPED_BELOW_MPS, "{after:?}");
    }

    /// Diving into a region and climbing out: the frame across changes world (and units); the
    /// readout holds, then follows the new world's motion.
    #[test]
    fn a_world_change_does_not_spike_the_readout() {
        // Over the globe at 500 km, descending at 400 m/s and cruising at 90 km/s.
        let dir = DVec3::new(0.3, 0.8, -0.5).normalize();
        let east = DVec3::Y.cross(dir).normalize();
        let flight = |dir: DVec3, altitude_km: f64| FlySample {
            world: ShotWorld::Globe,
            placements: 7,
            pos_m: dir * (EARTH_RADIUS_KM + altitude_km) * 1000.0,
            heading: east,
            up: dir,
        };
        let globe = flight(dir, 500.0);
        let speeds = MeasuredSpeeds {
            cruise_mps: 90_000.0,
            climb_mps: -400.0,
        };
        // The dive's swap: the fly at a region's cloud base, region-local.
        let region_fly = FlySample {
            placements: 8,
            ..region(DVec3::new(0.0, 7_000.0, 0.0), DVec3::NEG_Z, 0)
        };
        assert_eq!(
            step_speeds(Some(globe), region_fly, 1.0 / 60.0, speeds),
            speeds
        );
        // A world change alone (the same placements) is skipped too.
        let same_count = FlySample {
            placements: 7,
            ..region_fly
        };
        assert_eq!(
            step_speeds(Some(globe), same_count, 1.0 / 60.0, speeds),
            speeds
        );
        // Then the emergence's descent at 250 m/s reads in the region.
        let (_, down) = fly((region_fly, speeds), DVec3::Y * -250.0, 2.0, 60.0);
        assert!(within(down.climb_mps, -250.0, 0.01), "{down:?}");
        assert!(down.cruise_mps.abs() < STOPPED_BELOW_MPS, "{down:?}");
        // Climbing out: back over the globe, rising at 20 km/s.
        let climb = FlySample {
            placements: 9,
            ..flight(dir, 30.0)
        };
        let held = step_speeds(Some(region_fly), climb, 1.0 / 60.0, down);
        assert_eq!(held, down);
        let mut sample = climb;
        let mut speeds = held;
        let dt = 1.0 / 60.0;
        for frame in 1..=120 {
            let next = flight(dir, 30.0 + 20.0 * dt * f64::from(frame));
            let next = FlySample {
                placements: 9,
                ..next
            };
            speeds = step_speeds(Some(sample), next, dt, speeds);
            sample = next;
        }
        assert!(within(speeds.climb_mps, 20_000.0, 0.01), "{speeds:?}");
        assert!(speeds.cruise_mps.abs() < STOPPED_BELOW_MPS, "{speeds:?}");

        // Review fix round 1: the readout follows the new world's motion from its first step,
        // not a decay from the old world's. A dive reaches the swap still descending fast (the
        // resumed dive alone is (2,500 − 2,000) km / 1.5 s, about 333 km/s); the region's
        // emergence descends about 40 km/s half a second in. The first HUD tick after the swap
        // must read the region's descent, not e^(−0.5 / 0.3) × 333 km/s of the globe's on top.
        let mut meter = SpeedMeter::default();
        let dive = |frame: f64| flight(dir, 2_100.0 - 333.0 * dt * frame);
        let mut speeds = MeasuredSpeeds::default();
        for frame in 0..=120 {
            speeds = meter.step(Some(dive(f64::from(frame))), dt, speeds);
        }
        assert!(within(speeds.climb_mps, -333_000.0, 0.01), "{speeds:?}");
        let swapped = FlySample {
            placements: 8,
            ..region(DVec3::new(0.0, 70_000.0, 0.0), DVec3::NEG_Z, 0)
        };
        let held = meter.step(Some(swapped), dt, speeds);
        assert_eq!(held, speeds, "the swap frame holds");
        let mut speeds = held;
        for frame in 1..=30 {
            let next = FlySample {
                pos_m: swapped.pos_m + DVec3::Y * -40_000.0 * dt * f64::from(frame),
                ..swapped
            };
            speeds = meter.step(Some(next), dt, speeds);
        }
        assert!(within(speeds.climb_mps, -40_000.0, 0.1), "{speeds:?}");
        assert!(speeds.cruise_mps.abs() < STOPPED_BELOW_MPS, "{speeds:?}");
    }

    #[test]
    fn turning_then_strafing_has_no_forward_speed() {
        let start = region(DVec3::ZERO, DVec3::NEG_Z, 0);
        let turned = region(DVec3::Z, DVec3::X, 0);
        assert_eq!(
            step_speeds(Some(start), turned, 0.05, MeasuredSpeeds::default()),
            MeasuredSpeeds::default()
        );

        use timefly_core::flight::globe::{GlobeInput, globe_fly_step};
        let flight = GlobeFlight::start(20.0, 0.0);
        let next = globe_fly_step(
            flight,
            GlobeInput {
                forward: 0.0,
                strafe: 1.0,
                turn_rad: 1.57,
                climb: 0.0,
                dt_s: 0.05,
            },
        );
        let sample = |f| FlySample::globe(&f, FlyPlacements(0));
        assert_eq!(
            step_speeds(
                Some(sample(flight)),
                sample(next),
                0.05,
                MeasuredSpeeds::default()
            ),
            MeasuredSpeeds::default()
        );
    }

    #[test]
    fn a_globe_wheel_burst_is_measured_even_in_a_short_frame() {
        let flight = GlobeFlight::start(20.0, 0.0);
        let dt = 1.0 / 60.0;
        let (input, _) = crate::globe_flight::globe_input(Default::default(), Vec2::ZERO, 3.4, dt);
        let next = timefly_core::flight::globe::globe_fly_step(flight, input);
        let speed = (next.altitude_km - flight.altitude_km) * 1000.0 / dt;
        assert!(speed < -MAX_PLAUSIBLE_MPS);
        let sample = |f| FlySample::globe(&f, FlyPlacements(0));
        let measured = step_or_skip(
            Some(sample(flight)),
            sample(next),
            dt,
            MeasuredSpeeds::default(),
            true,
        )
        .unwrap();
        assert!(within(measured.climb_mps, speed, 1e-9));
    }

    /// Across the globe the chord is horizontal at the midpoint: a fast cruise at a constant
    /// altitude reads no climb, and its speed along the heading.
    #[test]
    fn a_globe_cruise_reads_level() {
        let flight = GlobeFlight {
            altitude_km: 2_000.0,
            ..GlobeFlight::start(35.0, -40.0)
        };
        let placements = FlyPlacements(2);
        let mut sample = FlySample::globe(&flight, placements);
        let mut speeds = MeasuredSpeeds::default();
        let radius_m = (EARTH_RADIUS_KM + 2_000.0) * 1000.0;
        // 1,600 km/s at 2,000 km: about 11° a second, for 4 s (the smoothing settled).
        let rate = 1.6e6 / radius_m;
        let axis = flight.dir.cross(flight.heading).normalize();
        let dt = 1.0 / 60.0;
        for frame in 1..=240 {
            let turn = bevy::math::DQuat::from_axis_angle(axis, rate * dt * f64::from(frame));
            let next = FlySample::globe(
                &GlobeFlight {
                    dir: turn * flight.dir,
                    heading: turn * flight.heading,
                    altitude_km: 2_000.0,
                },
                placements,
            );
            speeds = step_speeds(Some(sample), next, dt, speeds);
            sample = next;
        }
        // The chord, a hair under the arc.
        let chord = 2.0 * radius_m * (rate * dt / 2.0).sin() / dt;
        assert!(within(speeds.cruise_mps, chord, 0.001), "{speeds:?}");
        assert_eq!(speeds.climb_mps, 0.0, "{speeds:?}");
    }

    /// A hidden tab's long frame reads the true average over it; a frame of no time (or no
    /// finite time) changes nothing; a step too fast for any flight (a tiny frame, a jump) is
    /// skipped.
    #[test]
    fn zero_and_long_frames_are_safe() {
        let heading = DVec3::NEG_Z;
        let a = region(DVec3::new(0.0, 400.0, 0.0), heading, 0);
        let speeds = MeasuredSpeeds {
            cruise_mps: 80.0,
            climb_mps: 0.0,
        };
        // Five seconds hidden, 500 m flown: 100 m/s on average.
        let b = FlySample {
            pos_m: a.pos_m + heading * 500.0,
            ..a
        };
        let long = step_speeds(Some(a), b, 5.0, speeds);
        assert!(within(long.cruise_mps, 100.0, 1e-6), "{long:?}");
        for dt in [0.0, -0.01, f64::NAN, f64::INFINITY] {
            assert_eq!(step_speeds(Some(a), b, dt, speeds), speeds, "{dt}");
        }
        // A step of a normal frame's flight over a microsecond: no division by it.
        let tiny = FlySample {
            pos_m: a.pos_m + heading * 2.0,
            ..a
        };
        assert_eq!(step_speeds(Some(a), tiny, 1e-9, speeds), speeds);
        // A jump with no placement recorded, faster than any flight.
        let jump = FlySample {
            pos_m: a.pos_m + DVec3::X * 3.0e6,
            ..a
        };
        assert_eq!(step_speeds(Some(a), jump, 1.0 / 60.0, speeds), speeds);
        // No sample last frame: nothing to measure against.
        assert_eq!(step_speeds(None, b, 1.0 / 60.0, speeds), speeds);
        // In a hidden tab the fly steps at most `MAX_STEP_S` a frame: flying 0.6 m/s, it moves
        // 0.3 m over five seconds. That is a moving fly: the long frame reads its true average
        // (0.06 m/s), not a snap to zero, while a fly that did not move at all reads zero.
        let crept = FlySample {
            pos_m: a.pos_m + heading * 0.3,
            ..a
        };
        let slow = step_speeds(Some(a), crept, 5.0, speeds);
        // (Plus the 80 m/s held before, decayed by e^(−5 / 0.3): 5e-6 m/s.)
        assert!(within(slow.cruise_mps, 0.06, 1e-3), "{slow:?}");
        assert_eq!(
            step_speeds(Some(a), a, 5.0, speeds),
            MeasuredSpeeds::default()
        );
    }

    /// A placement recorded in the region (a turn back inside the field, a lift clear of a
    /// trunk) moves the fly less than any bound could tell from flight: the record alone
    /// keeps it off the readout.
    #[test]
    fn a_recorded_placement_does_not_spike_the_readout() {
        let heading = DVec3::NEG_Z;
        let start = region(DVec3::new(0.0, 200.0, 0.0), heading, 0);
        let (before, speeds) = fly(
            (start, MeasuredSpeeds::default()),
            heading * 30.0,
            2.0,
            60.0,
        );
        // Lifted 40 m clear of a trunk and put 600 m back inside the field in one frame.
        let jump = DVec3::new(0.0, 40.0, 600.0);
        let placed = FlySample {
            pos_m: before.pos_m + jump,
            placements: before.placements + 1,
            ..before
        };
        assert_eq!(
            step_speeds(Some(before), placed, 1.0 / 60.0, speeds),
            speeds
        );
        // The fixture is a hazard: unrecorded, the same jump reads as flight.
        let unrecorded = FlySample {
            placements: before.placements,
            ..placed
        };
        let spiked = step_speeds(Some(before), unrecorded, 1.0 / 60.0, speeds);
        assert!(
            spiked.climb_mps > 50.0 && spiked.cruise_mps < -500.0,
            "{spiked:?}"
        );
        // FlyPlacements::record is what changes the tag.
        let mut placements = FlyPlacements(u32::MAX);
        placements.record();
        assert_eq!(placements, FlyPlacements(0));
    }

    /// The bound is above every real flight (with a margin): the globe's fastest descent with
    /// its fastest cruise at its top altitude, and the region's placement bound.
    #[test]
    fn the_bound_is_above_the_fastest_flight() {
        let top = GLOBE_MAX_ALTITUDE_KM;
        let climb = f64::from(-CLIMB_RANGE.0).max(f64::from(CLIMB_RANGE.1))
            * globe_speed_km_s(top, 1.0)
            * 1000.0;
        let cruise = globe_speed_km_s(top, f64::from(CRUISE_RANGE.1)) * 1000.0;
        let fastest = climb.hypot(cruise).max(f64::from(PLACEMENT_MPS));
        assert!(MAX_PLAUSIBLE_MPS >= 2.0 * fastest, "{fastest}");
    }

    /// The samples: the region faces `−z` turned by its yaw; the globe sits at its radius plus
    /// altitude, up along its direction.
    #[test]
    fn samples_face_the_fly_s_heading() {
        let fly = FlyState {
            pos_m: DVec3::new(5.0, 120.0, -7.0),
            yaw: std::f32::consts::FRAC_PI_2,
            ..default()
        };
        let s = FlySample::region(&fly, FlyPlacements(4));
        assert_eq!(
            (s.world, s.placements, s.pos_m),
            (ShotWorld::Region, 4, fly.pos_m)
        );
        assert!((s.heading - DVec3::NEG_X).length() < 1e-6, "{}", s.heading);
        assert_eq!(s.up, DVec3::Y);
        let flight = GlobeFlight {
            altitude_km: 1_000.0,
            ..GlobeFlight::start(10.0, 20.0)
        };
        let g = FlySample::globe(&flight, FlyPlacements(5));
        assert_eq!((g.world, g.placements), (ShotWorld::Globe, 5));
        let want = flight.dir * (EARTH_RADIUS_KM + 1_000.0) * 1000.0;
        assert!((g.pos_m - want).length() < 1e-6, "{}", g.pos_m);
        assert!((g.up - flight.dir).length() < 1e-12);
        assert!((g.heading - flight.heading).length() < 1e-12);
    }
}

/// The meter's rules over generated samples (the examples above pin particular flights).
#[cfg(test)]
mod properties {
    use super::*;
    use proptest::prelude::*;

    /// A region sample anywhere in the field, heading anywhere.
    fn region(placements: u32) -> impl Strategy<Value = FlySample> {
        (
            (-2.0e5f64..2.0e5, -100.0f64..1.0e5, -2.0e5f64..2.0e5),
            -10.0f32..10.0,
        )
            .prop_map(move |((x, y, z), yaw)| {
                FlySample::region(
                    &FlyState {
                        pos_m: DVec3::new(x, y, z),
                        yaw,
                        ..default()
                    },
                    FlyPlacements(placements),
                )
            })
    }

    fn speeds() -> impl Strategy<Value = MeasuredSpeeds> {
        (-1.0e4f64..1.0e4, -1.0e4f64..1.0e4).prop_map(|(cruise_mps, climb_mps)| MeasuredSpeeds {
            cruise_mps,
            climb_mps,
        })
    }

    fn dt() -> impl Strategy<Value = f64> {
        prop_oneof![
            8 => 1.0e-4f64..0.5,
            1 => Just(0.0),
            1 => Just(-0.1),
            1 => Just(f64::NAN),
        ]
    }

    proptest! {
        /// A placement, however far it moves the fly, never reads as speed: the smoothed
        /// speeds hold. So does a frame that took no time.
        #[test]
        fn a_placement_never_reads_as_speed(
            prev in region(3),
            now in region(4),
            dt_s in dt(),
            held in speeds(),
        ) {
            prop_assert_eq!(step_speeds(Some(prev), now, dt_s, held), held);
            let mut same = now;
            same.placements = prev.placements;
            if !(dt_s.is_finite() && dt_s > 0.0) {
                prop_assert_eq!(step_speeds(Some(prev), same, dt_s, held), held);
            }
        }

        /// A world change never reads as speed either.
        #[test]
        fn a_world_change_never_reads_as_speed(
            prev in region(0),
            dir in (-1.0f64..1.0, -1.0f64..1.0, -1.0f64..1.0)
                .prop_filter_map("a direction", |(x, y, z)| DVec3::new(x, y, z).try_normalize()),
            altitude_km in 0.0f64..8_000.0,
            dt_s in 1.0e-4f64..0.5,
            held in speeds(),
        ) {
            let flight = GlobeFlight { dir, heading: dir.any_orthonormal_vector(), altitude_km };
            let now = FlySample::globe(&flight, FlyPlacements(0));
            prop_assert_eq!(step_speeds(Some(prev), now, dt_s, held), held);
        }

        /// In flight each line eases from what it held toward the step's own speed (or reads
        /// zero for a step too small to see), so it never leaves that range and never shows a
        /// speed above `MAX_PLAUSIBLE_MPS` it did not already hold.
        #[test]
        fn flight_eases_between_the_held_and_the_measured_speed(
            prev in region(0),
            step in (-1.0e3f64..1.0e3, -1.0e3f64..1.0e3, -1.0e3f64..1.0e3),
            yaw in -10.0f32..10.0,
            dt_s in 1.0e-4f64..0.5,
            held in speeds(),
        ) {
            let fly = FlyState {
                pos_m: prev.pos_m + DVec3::new(step.0, step.1, step.2),
                yaw,
                ..default()
            };
            let now = FlySample::region(&fly, FlyPlacements(0));
            let out = step_speeds(Some(prev), now, dt_s, held);
            let moved = now.pos_m - prev.pos_m;
            let climb = moved.y / dt_s;
            let cruise = moved.with_y(0.0).dot(now.heading) / dt_s;
            for (got, held, measured) in [
                (out.cruise_mps, held.cruise_mps, cruise),
                (out.climb_mps, held.climb_mps, climb),
            ] {
                let (lo, hi) = (held.min(measured), held.max(measured));
                let tol = 1e-9 * (1.0 + hi.abs() + lo.abs());
                prop_assert!(
                    got == 0.0 || (lo - tol..=hi + tol).contains(&got),
                    "{got} outside {lo}..{hi}"
                );
                prop_assert!(got.abs() <= held.abs().max(MAX_PLAUSIBLE_MPS));
            }
        }
    }
}
