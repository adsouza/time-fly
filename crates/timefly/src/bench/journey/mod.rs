//! The journey bench (`--journey-bench`, web `?journey-bench`): M3 design §11.
//!
//! It plays the player's keys through every M3 transition, so the real dive, hops and climb run
//! and nothing places the fly. A run flies a set of routes ([`JOURNEY_ROUTES`] in
//! [`JOURNEY_ORDER`]: the Andes, Pangaea at 250 Ma, the Grand Canyon, Mt Fuji over a coast to a
//! cube corner, then the Andes again; owner, 2026-11-25), or one route with `--region`. Once the globe
//! is interactive and a short settle has passed, each journey sets the time to its route's age
//! and:
//!
//! 1. **Flies the globe** to above the route's region (within [`ARRIVE_DEG`]) with the turn keys
//!    and a forward cruise ([`globe_keys`]), then descends, still steering in to within
//!    [`SETTLE_DEG`], until the dive commits at `DIVE_ALTITUDE_KM`. It lets go while the dive
//!    waits in the cloud and the fly emerges.
//! 2. **Descends, then flies out** along the route's heading in the region ([`region_keys`]:
//!    north for the Andes, Pangaea and the Grand Canyon, west for Mt Fuji, east for the headless
//!    tests' Alps). The fly emerges at 230 km,
//!    above `HOP_ALTITUDE_M`, where a hop's lift would do nothing; so before the first hop it
//!    holds the descent alone, straight down in place at the fastest descent throttle (−4x, so
//!    up to 40 km/s, tapering to −1x over the last 7.5 km so a 250 ms frame cannot end under
//!    the speed cap's height: about 5.6 s; at 1x it was about 21 s), to
//!    [`CRUISE_AGL_M`] above the ground, turning to face the heading meanwhile. Then it holds the forward cruise to the
//!    edge, still at the speed cap, so the preload's lead is the worst case. The neighbour
//!    preloads, the lift raises the fly to the cloud bank and the cloud gathers, the fly holds in
//!    the cloud and the views swap; after the swap `ReturnToAgl` brings it back to the cruise, so
//!    the second hop lifts too. The cruise stays held, alone, through the whole hop: a turn could point
//!    the wish back into the field, which ends a hop from its hold. The summary's `hop lift` line
//!    reports each hop's lift (reported only).
//! 3. **Steps the time** where the route asks for it ([`JourneyRoute::time_steps`]: the Indus
//!    route, M5 Task 5): after the hops, hovering, it presses the younger key once per step
//!    (the bench sets the time as the key does), and waits while the view fades out, holds at
//!    full cover until the stop's region and its era's pass are ready, and fades back in.
//! 4. **Climbs out** with `Backspace` after [`HOPS_PER_CYCLE`] hops (and its time steps), and
//!    rests on the globe for [`LEAVE_SETTLE_SECS`] before memory is sampled.
//!
//! The script writes [`FlightIntent`] directly, never keys: [`drive_journey_intent`] runs after
//! flight input is gathered and before navigation and the fly steps read it, with a held key's
//! 1x as an axis and the leave as the intent's own flag. Measuring runs after navigation, on the
//! frame's own phase and cloud.
//!
//! **Summary and gates** (one block, in the scrub and region benches' format):
//!
//! - **`hold: <transition> <ms>`** for each of a journey's transitions ([`Transition`]: the
//!   dive, hop 1, hop 2, any time steps and the climb). The hold is the white-out the player sits through: from
//!   the first frame drawn at cloud density exactly 1 to the first frame after it drawn below 1,
//!   in real time between those frames ([`HoldClock`]). Natively each is gated at
//!   [`HOLD_LIMIT_NATIVE_MS`]; the web reports against [`HOLD_TARGET_WEB_MS`] (design §8). The
//!   headless tests judge by [`HOLD_LIMIT_HEADLESS_MS`] ([`JourneyBenchConfig::headless`]).
//! - **Flight**: every frame drawn with no cloud at all (density 0), a preload's included, under
//!   M2's region rule (R14, [`super::passes`]).
//! - **Swap worst frame**: the longest of each swap's frame and the [`SWAP_WINDOW_FRAMES`] − 1
//!   after it (the swap's first draw can land a frame later), the swap read from the phase
//!   change ([`is_swap`]). Natively gated at [`SWAP_FRAME_LIMIT_MS`]; reported only on the web.
//! - **Hop memory peak**: natively, the process footprint's peak during each hop (preload to
//!   back flying) over the flight before it, at most [`HOP_MEMORY_LIMIT_MIB`]: the baseline is
//!   the highest footprint flown on the hop's leg ([`FlightLeg`], owner 2026-11-27), not the
//!   last flying frame, which can sit in a trough where macOS has just returned freed memory.
//!   The last flying frame's figure is still logged, labelled. On the web, the wasm linear memory never shrinks, so a route
//!   larger than any before it raises it for good: a route's first visit may grow it, and no
//!   hop of a repeat visit may ([`hop_memory_gate`], [`JourneyBenchConfig::is_repeat`]).
//! - **Journey memory cycles**: memory on the globe after each journey within
//!   [`CYCLE_MEMORY_TOLERANCE`] of the same route's first journey ([`memory_cycles_pass`] per
//!   route, [`JourneyBenchConfig::by_route`]): a route is compared only with itself. On the web
//!   the growth of a route's repeat visits is judged against the memory before them
//!   ([`JourneyBenchConfig::memory_cycle_verdicts`]).
//! - **Route checks** (gated): a route's hops cross what the route is chosen for
//!   ([`Crossing`]: a coast by the neighbour's land share, a cube corner by its centre).
//! - **Sites** (reported only): the canyon's depth and Fuji's height, read from the grid of the
//!   hop's neighbour ([`read_site`]).
//! - **Continental passes and GPU frame time** (reported only): each pass that finished during
//!   the run ([`pass_lines`]), and the GPU frame times read on flight frames, per route
//!   ([`gpu_frame_line`]; a reading arrives a few frames after the frame it times).
//! - **Region generation** (reported only): each region generated during the run, with the time
//!   its prep spent in each stage ([`generated_line`]), so a slow hold shows which stage grew.
//!
//! **Stopping early.** A stop is a journey. A gate decided within one ends the run as soon as it
//! fails ([`failed_journey_gate`]): a hold or a swap frame over its native gate, a hop's memory
//! over its gate, or a route check. The summary names the stops run, the failed gate and the
//! stops skipped. The flight (one pacing for the run, from every flight frame pooled) and the
//! journey memory cycles are judged at the end. `--keep-going` flies every journey.
//!
//! A stage that does not finish within [`STAGE_TIMEOUT_SECS`] (the longest, the region's, is
//! about 5 s of descent, 15 s and 25 s of flight and two holds: about 50 s natively), a dive that comes back out over
//! the globe, or a hop that turns back fails the run with the reason. On native the run exits
//! after the summary: 0 on PASS, `FAILED_RESULT_EXIT_CODE` on FAIL, as the other benches.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::platform::time::Instant;
use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::flight::altitudes::{DIVE_ALTITUDE_KM, HOP_ALTITUDE_M};
use timefly_core::flight::globe::GlobeFlight;
use timefly_core::geo::{RenderDir, geo_to_render, latlon_to_geo};
use timefly_core::region::frame::{EARTH_RADIUS_M, RegionFrame};
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::{blended_height_m, blended_surface_m};

use super::region::{
    BENCH_REGIONS, BenchRegion, CHOSEN_REGION, CYCLE_MEMORY_TOLERANCE, Screen, cycle_memory,
    cycle_memory_kind, emit, gate_word, host_stall_line, insert_settings_lines, memory_cycles_pass,
    noise_flight_line, pacing_for, pacing_name, scale_flight_line, show_mib,
};
use super::{
    EarlyStop, MAX_MISSED_SHARE, MEDIAN_TOLERANCE, MISSED_INTERVALS, Pacing, STALL_BUDGETS,
    bench_exit, frame_budget_ms, frame_time_stats, gpu_available, gpu_frame_line, gpu_status_line,
    header_lines_titled, missed_frames, on_failure_line, pass_lines, passes, stall_count,
    stopped_early_lines,
};
use crate::args::RegionArg;
use crate::bench::banner::{DetailQuery, MainQuery, spawn_bench_banner, write_banner};
use crate::data::GlobeData;
use crate::diagnostics::SessionInfo;
use crate::diagnostics::gpu_time::{GpuBenchmarkScope, GpuFrameMeasured, GpuFrameTime};
use crate::flight_input::{CLIMB_RANGE, FlightAxes, FlightInputSystems, FlightIntent};
use crate::fly_camera::{FlyState, MAX_SPEED_MPS};
use crate::globe_flight::GlobeFlightState;
use crate::hydro::HydroPassFinished;
use crate::region::navigate::{NavPhase, Navigation, NavigationSystems, World};
use crate::region::{ActiveRegion, RegionGenerated, RegionState, RegionSystems};
use crate::scene::GlobeRenderStatus;
use crate::terrain::{NoiseQuality, NoiseTally, RenderScale, ScaleTally, TerrainOptions};
use crate::time::{GlobeTime, GlobeTimeWriter, TimeChangeCause, TimeChanged, key_step};

mod routes;
pub use routes::{
    ALPS_ROUTE, ARRIVE_DEG, COAST_LAND_SHARE, CORNER_REACH_KM, Crossing, EAST_YAW, JOURNEY_ORDER,
    JOURNEY_REGION, JOURNEY_ROUTES, JourneyRoute, NORTH_YAW, RouteFlight, SETTLE_DEG, Site,
    SiteKind, WEST_YAW, corner_km, crossing_check, flight_by_route_passes, judge_flight_by_route,
    land_share, read_site,
};

/// Within this of the route's heading (degrees) the region's fly flies on: wider than a frame's
/// turn at 30 fps.
pub const YAW_TOLERANCE_DEG: f32 = 3.0;
/// The region's fly descends to this height above the ground before it flies out: under
/// `HOP_ALTITUDE_M`, so each hop's lift rises to the cloud bank and the fly returns here after
/// the swap, and from 12.5 km up `fly_speed` is at its 10 km/s cap, so the leg out is still the
/// fastest flight (the preload's worst lead).
pub const CRUISE_AGL_M: f32 = 20_000.0;
/// The turn keys rest within this of the wanted heading (degrees), so they never chatter.
const TURN_DEADBAND_DEG: f64 = 1.5;
/// Unsettled over the region, the scripted fly stops descending this far (km) above the dive.
const DIVE_HOLD_KM: f64 = 50.0;
/// Over the globe, the forward cruise flies only while the heading is within this of the region's bearing
/// (degrees): a fly facing away turns first.
const FACE_DEG: f64 = 10.0;
/// Journeys of a single-route run (`--journey-bench --region=…`).
pub const JOURNEY_CYCLES: u32 = 3;
/// Hops per journey.
pub const HOPS_PER_CYCLE: u32 = 2;
/// The time steps of a route that steps the time ([`JourneyRoute::time_steps`]): six
/// consecutive cultural stops (M5 Task 5, Step 4).
pub const TIME_STEPS_PER_LEG: u32 = 6;
/// The longest hold natively, per transition (design §11, gated).
pub const HOLD_LIMIT_NATIVE_MS: f64 = 3_000.0;
/// The longest hold in the headless tests ([`JourneyBenchConfig::headless`]), per transition, in
/// wall time ([`JourneyBenchConfig::wall_holds`]). They step time by a fixed 16.67 ms per update
/// while the region job and the continental pass run on threads in wall time, so a hold timed on
/// that clock counts updates: the faster the update loop, the longer it read, about 6x the wall
/// time on CI's runners (a dive read 62-63 s against 10.6 s of region job, 2026-12-11), and the
/// 60 s limit it had failed most runs. Timed in wall time, a hold is the job's time again, as
/// natively. The tests check the script (stops, routes, summaries), not the hold's length: this
/// is about 3x CI's slowest dive (the first, which also parses the shipped tables, all at
/// `ci-test`'s unoptimized dependencies) and 10x the native gate.
pub const HOLD_LIMIT_HEADLESS_MS: f64 = 30_000.0;
/// The headless tests' floor on the journey memory cycles' allowance (MiB): a repeat visit may
/// grow by [`CYCLE_MEMORY_TOLERANCE`] or by this much, whichever is larger
/// ([`JourneyBenchConfig::headless`]). Headless, with no renderer, the process holds about
/// 30 MiB, so 10% is about 3 MiB, and what the allocator keeps from earlier tests in the same
/// process moves it that much: one full-suite run read +3.4 MiB (29.4 → 32.8 MiB, +11.6%) on a
/// visit that passed 3 of 3 alone. 8 MiB is over twice that swing, so it is not a verdict on
/// noise, yet a repeat that kept a whole extra headless region would still fail. The game's
/// bench (about 1 GiB natively, 10% about 100 MiB) has no floor.
pub const HEADLESS_MEMORY_CYCLE_FLOOR_MIB: u64 = 8;
/// The web's hold target, per transition (design §8, reported only).
pub const HOLD_TARGET_WEB_MS: f64 = 8_000.0;
/// The longest swap frame natively (design §11, gated).
pub const SWAP_FRAME_LIMIT_MS: f32 = 100.0;
/// A swap's frames: the swap frame and the ones after it, which draw it.
pub const SWAP_WINDOW_FRAMES: u32 = 3;
/// The most a hop may add to the in-region footprint natively (design §10, gated). The owner's
/// +64 MiB of 2026-11-25, over the design's +40: measured, a hop peaks at about +22 MiB and the
/// first hop of a run at up to +37.5 MiB (the swap's upload transient plus pages malloc has no
/// freed block of the right size for); a hop after the OS reclaimed the retained pages read
/// +48.0 MiB on the route set (`docs/testing/m3/performance.md`, "Hop memory" and "Journey
/// route set").
pub const HOP_MEMORY_LIMIT_MIB: u64 = 64;
/// Seconds on the globe before the first journey.
pub const SETTLE_SECS: f64 = 1.0;
/// Seconds on the globe after a climb, before memory is sampled and the next journey starts.
pub const LEAVE_SETTLE_SECS: f64 = 1.5;
/// A stage (the globe flight to the dive, the dive, the region with its hops, the climb) that
/// has not finished in this long fails the run.
pub const STAGE_TIMEOUT_SECS: f64 = 180.0;

/// One of a journey's transitions through the cloud.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Transition {
    Dive,
    /// The `n`th hop of the journey, from 1.
    Hop(u32),
    /// The `n`th time step of the journey, from 1.
    Step(u32),
    Climb,
}

impl Transition {
    /// Its name in the summary: `dive`, `hop 1`, `hop 2`, `step 1`, `climb`.
    pub fn label(self) -> String {
        match self {
            Transition::Dive => "dive".to_string(),
            Transition::Hop(n) => format!("hop {n}"),
            Transition::Step(n) => format!("step {n}"),
            Transition::Climb => "climb".to_string(),
        }
    }
}

/// A journey's transitions, in order: the dive, `hops` hops, `steps` time steps, the climb.
pub fn cycle_transitions(hops: u32, steps: u32) -> Vec<Transition> {
    std::iter::once(Transition::Dive)
        .chain((1..=hops).map(Transition::Hop))
        .chain((1..=steps).map(Transition::Step))
        .chain(std::iter::once(Transition::Climb))
        .collect()
}

/// Times a transition's hold: from the first frame drawn at cloud density exactly 1 to the first
/// frame after it drawn below 1, in the real seconds between those frames. Later spells at full
/// cover in the same transition do not count.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct HoldClock {
    opaque_since: Option<f64>,
    hold_ms: Option<f64>,
}

impl HoldClock {
    /// One frame, at `now_s`, drawn at `density`: the hold in milliseconds if it ends on it.
    pub fn observe(&mut self, now_s: f64, density: f32) -> Option<f64> {
        if self.hold_ms.is_some() {
            return None;
        }
        if density == 1.0 {
            self.opaque_since.get_or_insert(now_s);
            return None;
        }
        let since = self.opaque_since?;
        let ms = (now_s - since) * 1000.0;
        self.hold_ms = Some(ms);
        Some(ms)
    }

    /// The hold, once it has ended.
    pub fn hold_ms(&self) -> Option<f64> {
        self.hold_ms
    }
}

/// Whether the views swapped between two frames' phases: the dive's into the region, a hop's
/// into the neighbour, the climb's onto the globe. A dive that fails (out over the globe) and a
/// hop that turns back are not swaps.
pub fn is_swap(before: &NavPhase, after: &NavPhase) -> bool {
    matches!(
        (before, after),
        (
            NavPhase::Diving { .. },
            NavPhase::Emerging {
                world: World::Region,
                ..
            }
        ) | (
            NavPhase::Hopping { swapped: false, .. },
            NavPhase::Hopping { swapped: true, .. }
        ) | (
            NavPhase::Climbing { .. },
            NavPhase::Emerging {
                world: World::Globe,
                ..
            }
        )
    )
}

/// A hold's summary line, `hold: <transition> <ms> ms (<tag>) -> <verdict>` (the tag names the
/// journey, [`JourneyBenchConfig::tag`]), and its gate: natively at most `limit_ms`
/// ([`JourneyBenchConfig::hold_limit_ms`]); on the web reported against [`HOLD_TARGET_WEB_MS`]
/// (`None`).
pub fn hold_line(
    t: Transition,
    ms: f64,
    tag: &str,
    web: bool,
    limit_ms: f64,
) -> (String, Option<bool>) {
    let head = format!("hold: {} {ms:.0} ms ({tag}) -> ", t.label());
    if web {
        (
            format!("{head}reported only (web target <= {HOLD_TARGET_WEB_MS:.0} ms)"),
            None,
        )
    } else {
        let ok = ms <= limit_ms;
        (format!("{head}{}", gate_word(ok)), Some(ok))
    }
}

/// One hop's memory samples, for [`hop_memory_gate`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct HopMemory {
    /// The baseline the hop is judged against ([`HopRecord::memory`]): natively the highest
    /// footprint of the leg's flight, on the web the last flying frame before the hop.
    pub baseline: Option<u64>,
    /// The highest sample during the hop.
    pub peak: Option<u64>,
    /// The sample once back flying.
    pub end: Option<u64>,
    /// Whether the hop is on a repeat visit of its route ([`JourneyBenchConfig::is_repeat`]).
    pub repeat: bool,
}

/// The flight before a hop (its leg): every memory sample flown since the region was entered or
/// the last hop began. Natively a hop is judged against the leg's highest sample (the owner's
/// ruling of 2026-11-27: "a hop does not raise peak memory above flight"). The last sample, the
/// old baseline, can sit in a trough: in Task 12's journey runs macOS returned about 270 MiB
/// while the fly cruised, eight seconds before the first hop, so a hop peaking 190 MiB under
/// the flight read +78 MiB over its last flying frame.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct FlightLeg {
    peak: Option<u64>,
    last: Option<u64>,
}

impl FlightLeg {
    /// Adds a flying frame's sample (`None`, no reading, adds nothing).
    pub fn observe(&mut self, sample: Option<u64>) {
        if let Some(s) = sample {
            self.last = Some(s);
            self.peak = Some(self.peak.map_or(s, |p| p.max(s)));
        }
    }

    /// The highest sample flown on the leg: the native baseline.
    pub fn peak(&self) -> Option<u64> {
        self.peak
    }

    /// The last sample flown on the leg: the web's baseline, and the native log's extra figure.
    pub fn last(&self) -> Option<u64> {
        self.last
    }
}

/// The hop memory gate. Natively (`web` false) the worst `peak − baseline` of every hop must be
/// at most [`HOP_MEMORY_LIMIT_MIB`]. On the web the wasm linear memory only grows, so a region
/// larger than any before it (the Mt Fuji route's corner lattice, 35 MiB against the Andes'
/// 14–16) raises it for good: each route's first visit may grow it, and no hop of a repeat
/// visit may (`end − baseline` at most 0). `(pass, worst bytes over the baseline)` of the
/// judged hops, or `None` with a sample missing or nothing to judge.
pub fn hop_memory_gate(hops: &[HopMemory], web: bool) -> Option<(bool, i64)> {
    let over = |base: Option<u64>, top: Option<u64>| Some(top? as i64 - base? as i64);
    if web {
        let growth: Vec<i64> = hops
            .iter()
            .filter(|h| h.repeat)
            .map(|h| over(h.baseline, h.end))
            .collect::<Option<_>>()?;
        let worst = growth.into_iter().max()?;
        Some((worst <= 0, worst))
    } else {
        let worst = hops
            .iter()
            .map(|h| over(h.baseline, h.peak))
            .collect::<Option<Vec<i64>>>()?
            .into_iter()
            .max()?;
        Some((worst <= (HOP_MEMORY_LIMIT_MIB << 20) as i64, worst))
    }
}

/// The direction (render frame) over `arg`'s latitude and longitude.
fn region_dir(arg: &RegionArg) -> DVec3 {
    geo_to_render(latlon_to_geo(arg.lat_deg, arg.lon_deg))
        .0
        .normalize()
}

/// The axes flying the globe's fly toward `target` (a direction): turn toward its bearing,
/// fly forward while facing it, and once within [`ARRIVE_DEG`] only descend to the dive. Each
/// is a held key's 1x: forward `z = -1`, descend `y = -1`, and a turn of `-1` (left) or `+1`
/// (right), as the keyboard gives them.
pub fn globe_axes(flight: &GlobeFlight, target: DVec3) -> FlightAxes {
    let forward = Vec3::new(0.0, 0.0, -1.0);
    let down = Vec3::new(0.0, -1.0, 0.0);
    let up = flight.dir.normalize();
    let target = target.normalize();
    let arc = up.dot(target).clamp(-1.0, 1.0).acos();
    if arc <= SETTLE_DEG.to_radians() {
        return FlightAxes {
            move_local: down,
            ..default()
        };
    }
    let toward = (target - up * up.dot(target)).normalize_or_zero();
    if toward == DVec3::ZERO {
        // The antipode: every way leads there.
        return FlightAxes {
            move_local: forward,
            ..default()
        };
    }
    // Arrived: descend, still steering in until within `SETTLE_DEG`.
    let arrived = arc <= ARRIVE_DEG.to_radians();
    let h = flight.heading;
    // Positive when the bearing lies to the left (about up), as the turn's own sign.
    let err = up.dot(h.cross(toward)).atan2(h.dot(toward));
    let mut axes = FlightAxes::default();
    if err.abs() > TURN_DEADBAND_DEG.to_radians() {
        axes.turn = if err > 0.0 { -1.0 } else { 1.0 };
    }
    if err.abs() < FACE_DEG.to_radians() {
        axes.move_local += forward;
    }
    // Close to the dive it holds its height until settled: from a climb's end at the cloud top
    // there is too little height left to steer in on the way down.
    if arrived && flight.altitude_km > DIVE_ALTITUDE_KM + DIVE_HOLD_KM {
        axes.move_local += down;
    }
    axes
}

/// The descent's throttle (a negative `y` axis) at `agl_m` above the ground, above
/// [`CRUISE_AGL_M`]: [`CLIMB_RANGE`]'s fastest −4x (the 10 km/s cap is on the 1x speed, so up to
/// 40 km/s) far above it, tapering to −1x over the last stretch. One frame can be as long as
/// Bevy's 250 ms cap on `Time`, which at −4x drops 10 km: from just above the cruise height that
/// would end under the speed cap's height (`MAX_SPEED_MPS / SPEED_PER_M_AGL`, 12.5 km), where
/// the fly-out would run slower than designed. The multiple is the distance to the cruise height
/// over a quarter second of the cap's speed, between 1 and 4, so a frame ends at most 2.5 km
/// under the cruise height and the overshoot stays above the cap's height.
fn descent_throttle(agl_m: f32) -> f32 {
    let multiple = ((agl_m - CRUISE_AGL_M) / (MAX_SPEED_MPS * 0.25)).clamp(1.0, -CLIMB_RANGE.0);
    -multiple
}

/// The axes flying the region's fly, heading `yaw`, `agl_m` above the ground, in `phase`, on a
/// route heading `want` (a yaw):
/// - flying, not yet `cruising` and above [`CRUISE_AGL_M`]: descend in place at the fastest
///   descent throttle ([`descent_throttle`]: −4x, tapering to −1x near [`CRUISE_AGL_M`]),
///   turning toward `want` meanwhile;
/// - flying otherwise: turn to face `want` and fly forward within [`YAW_TOLERANCE_DEG`] of it
///   (once cruising, a valley that puts the fly higher above the ground does not stop it);
/// - through a hop, forward alone (a turn could point the wish back in, which ends a hop from
///   its hold);
/// - nothing while navigation moves the fly.
///
/// The shell sets `cruising` once the fly has been at or under [`CRUISE_AGL_M`].
pub fn region_axes(
    phase: &NavPhase,
    yaw: f32,
    agl_m: f32,
    cruising: bool,
    want: f32,
) -> FlightAxes {
    let forward = Vec3::new(0.0, 0.0, -1.0);
    match phase {
        NavPhase::Hopping { .. } => FlightAxes {
            move_local: forward,
            ..default()
        },
        NavPhase::Flying => {
            let tau = std::f32::consts::TAU;
            let err = (want - yaw + std::f32::consts::PI).rem_euclid(tau) - std::f32::consts::PI;
            let mut axes = FlightAxes::default();
            if f64::from(err.abs()) > TURN_DEADBAND_DEG.to_radians() {
                // The right arrow lowers the yaw (positive is west of north).
                axes.turn = if err > 0.0 { -1.0 } else { 1.0 };
            }
            if !cruising && agl_m > CRUISE_AGL_M {
                axes.move_local = Vec3::new(0.0, descent_throttle(agl_m), 0.0);
            } else if err.abs() <= YAW_TOLERANCE_DEG.to_radians() {
                axes.move_local = forward;
            }
            axes
        }
        _ => FlightAxes::default(),
    }
}

/// The bench's settings. Tests cut the journeys.
#[derive(Clone, Debug, PartialEq)]
pub struct JourneyBenchConfig {
    pub routes: Vec<JourneyRoute>,
    /// The journeys in order, as indices into `routes`.
    pub journeys: Vec<usize>,
    pub target_fps: u32,
    pub exit_when_done: bool,
    /// `--keep-going`: fly every journey even after a gate has failed.
    pub keep_going: bool,
    /// Each hold's native gate: [`HOLD_LIMIT_NATIVE_MS`] for the game's bench,
    /// [`HOLD_LIMIT_HEADLESS_MS`] for the headless tests ([`Self::headless`]).
    pub hold_limit_ms: f64,
    /// Whether holds are timed in wall time instead of `Time<Real>` (the headless tests, whose
    /// `Time<Real>` advances a fixed step per update: [`HOLD_LIMIT_HEADLESS_MS`]).
    pub wall_holds: bool,
    /// The journey memory cycles' absolute floor (bytes): a repeat visit passes within the
    /// larger of [`CYCLE_MEMORY_TOLERANCE`] and this. 0 for the game's bench (10% alone),
    /// [`HEADLESS_MEMORY_CYCLE_FLOOR_MIB`] for the headless tests ([`Self::headless`]).
    pub memory_cycle_floor_bytes: u64,
}

impl JourneyBenchConfig {
    /// The full route set ([`JOURNEY_ROUTES`] in [`JOURNEY_ORDER`]).
    pub fn new(target_fps: u32, exit_when_done: bool) -> Self {
        JourneyBenchConfig {
            routes: JOURNEY_ROUTES.to_vec(),
            journeys: JOURNEY_ORDER.to_vec(),
            target_fps,
            exit_when_done,
            keep_going: false,
            hold_limit_ms: HOLD_LIMIT_NATIVE_MS,
            wall_holds: false,
            memory_cycle_floor_bytes: 0,
        }
    }

    /// One route, [`JOURNEY_CYCLES`] times.
    pub fn single(target_fps: u32, exit_when_done: bool, route: JourneyRoute) -> Self {
        JourneyBenchConfig {
            routes: vec![route],
            journeys: vec![0; JOURNEY_CYCLES as usize],
            target_fps,
            exit_when_done,
            keep_going: false,
            hold_limit_ms: HOLD_LIMIT_NATIVE_MS,
            wall_holds: false,
            memory_cycle_floor_bytes: 0,
        }
    }

    /// The same run judged as the headless tests run it: holds timed in wall time and judged at
    /// [`HOLD_LIMIT_HEADLESS_MS`], the journey memory cycles within the larger of 10% and
    /// [`HEADLESS_MEMORY_CYCLE_FLOOR_MIB`], every other gate as the bench's.
    pub fn headless(self) -> Self {
        JourneyBenchConfig {
            hold_limit_ms: HOLD_LIMIT_HEADLESS_MS,
            wall_holds: true,
            memory_cycle_floor_bytes: HEADLESS_MEMORY_CYCLE_FLOOR_MIB << 20,
            ..self
        }
    }

    /// Whether a memory cycle that grew `grown` bytes over `base` passes: within
    /// [`CYCLE_MEMORY_TOLERANCE`] of `base`, or within [`Self::memory_cycle_floor_bytes`].
    fn cycle_growth_passes(&self, grown: f64, base: f64) -> bool {
        grown <= (CYCLE_MEMORY_TOLERANCE * base).max(self.memory_cycle_floor_bytes as f64)
    }

    /// The memory cycles' limit as the summary names it: `+10%`, or headless
    /// `+10% or +8 MiB, the larger`.
    pub fn memory_cycle_limit(&self) -> String {
        let pct = format!("+{:.0}%", CYCLE_MEMORY_TOLERANCE * 100.0);
        if self.memory_cycle_floor_bytes == 0 {
            pct
        } else {
            format!(
                "{pct} or +{} MiB, the larger (headless floor)",
                self.memory_cycle_floor_bytes >> 20
            )
        }
    }

    /// The bench over the region at `arg` (`--journey-bench --region=…`): one route east.
    pub fn chosen(target_fps: u32, exit_when_done: bool, arg: RegionArg) -> Self {
        JourneyBenchConfig::single(
            target_fps,
            exit_when_done,
            JourneyRoute {
                region: BenchRegion {
                    name: CHOSEN_REGION,
                    arg,
                    pan_from_previous: false,
                    flight_gated: true,
                },
                yaw: EAST_YAW,
                heading: "east",
                crosses: &[],
                site: None,
                flight_gated: true,
                time_steps: 0,
            },
        )
    }

    /// Journey `cycle`'s route.
    pub fn route(&self, cycle: u32) -> &JourneyRoute {
        &self.routes[self.journeys[cycle as usize]]
    }

    /// How a summary line names journey `cycle`: `cycle 2`, or with several routes
    /// `cycle 6, Alps`.
    pub fn tag(&self, cycle: u32) -> String {
        if self.routes.len() == 1 {
            format!("cycle {}", cycle + 1)
        } else {
            format!("cycle {}, {}", cycle + 1, self.route(cycle).region.name)
        }
    }

    /// The stops' names, one per journey: `journey 2`, or with several routes
    /// `journey 2 (Mt Fuji)`.
    pub fn stop_names(&self) -> Vec<String> {
        (0..self.journeys.len())
            .map(|j| {
                if self.routes.len() == 1 {
                    format!("journey {}", j + 1)
                } else {
                    format!("journey {} ({})", j + 1, self.route(j as u32).region.name)
                }
            })
            .collect()
    }

    /// Whether journey `cycle` visits a route flown earlier in the run.
    pub fn is_repeat(&self, cycle: u32) -> bool {
        let route = self.journeys[cycle as usize];
        self.journeys[..cycle as usize].contains(&route)
    }

    /// The journey memory cycles' verdicts, `(route, visits, (pass, increase))`, for each route
    /// flown more than once with every sample it needs. Natively each route's samples on the
    /// globe ([`Self::by_route`]) go to [`memory_cycles_pass`]: its repeats against its first
    /// visit. On the web the linear memory never shrinks, so after a larger route a repeat
    /// starts higher than its first visit did; like with like is what the repeats themselves
    /// added: each repeat visit's growth over the sample before it (the journey just before),
    /// summed, against the memory before the route's first repeat. Either way a route passes
    /// within [`CYCLE_MEMORY_TOLERANCE`], or within [`Self::memory_cycle_floor_bytes`] if larger;
    /// the increase reported is the fraction either way.
    pub fn memory_cycle_verdicts(
        &self,
        on_globe: &[Option<u64>],
        web: bool,
    ) -> Vec<(usize, usize, (bool, f64))> {
        if !web {
            return self
                .by_route(on_globe)
                .into_iter()
                .filter_map(|(r, samples)| {
                    let (_, increase) = memory_cycles_pass(&samples)?;
                    let first = (samples[0]? as f64).max(1.0);
                    let ok = self.cycle_growth_passes(increase * first, first);
                    Some((r, samples.len(), (ok, increase)))
                })
                .collect();
        }
        (0..self.routes.len())
            .filter_map(|r| {
                let visits: Vec<usize> = (0..on_globe.len().min(self.journeys.len()))
                    .filter(|&j| self.journeys[j] == r)
                    .collect();
                let &first_repeat = visits.get(1)?;
                let base = on_globe[first_repeat - 1]? as f64;
                let mut grown = 0.0;
                for &j in &visits[1..] {
                    grown += on_globe[j]? as f64 - on_globe[j - 1]? as f64;
                }
                let increase = grown / base.max(1.0);
                let ok = self.cycle_growth_passes(grown, base.max(1.0));
                Some((r, visits.len(), (ok, increase)))
            })
            .collect()
    }

    /// The memory samples on the globe after each journey, by route (in route order), each in
    /// the order the route was flown: a route is compared only with itself.
    pub fn by_route<T: Copy>(&self, per_journey: &[T]) -> Vec<(usize, Vec<T>)> {
        (0..self.routes.len())
            .map(|r| {
                let samples = per_journey
                    .iter()
                    .zip(&self.journeys)
                    .filter(|&(_, &route)| route == r)
                    .map(|(&s, _)| s)
                    .collect();
                (r, samples)
            })
            .collect()
    }
}

/// Where the run is. Times are `Time<Real>` seconds; `cycle` counts from 0.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Stage {
    WaitingForGlobe,
    Settling {
        since: f64,
    },
    /// Flying the globe to above the region and down to the dive.
    Approach {
        cycle: u32,
        since: f64,
    },
    /// The dive committed: waiting in the cloud, then emerging into the region.
    Dive {
        cycle: u32,
        since: f64,
    },
    /// In the region, `hops` hops done: flying out along the route's heading and hopping; then,
    /// hovering, `steps` time steps done ([`JourneyRoute::time_steps`]).
    Region {
        cycle: u32,
        hops: u32,
        since: f64,
        /// Down at [`CRUISE_AGL_M`] once: from then on it flies out, whatever the ground does.
        cruising: bool,
        steps: u32,
        /// The stop a time step in flight goes to: done once the fly is flying in its region.
        step_to: Option<YearsBp>,
    },
    /// `Backspace` took: climbing out and emerging over the globe.
    Climb {
        cycle: u32,
        since: f64,
    },
    Resting {
        cycle: u32,
        since: f64,
    },
    Done,
}

impl Stage {
    /// The journey a stage belongs to, if it is one of the script's.
    fn cycle(self) -> Option<u32> {
        match self {
            Stage::Approach { cycle, .. }
            | Stage::Dive { cycle, .. }
            | Stage::Region { cycle, .. }
            | Stage::Climb { cycle, .. }
            | Stage::Resting { cycle, .. } => Some(cycle),
            Stage::WaitingForGlobe | Stage::Settling { .. } | Stage::Done => None,
        }
    }
}

/// One transition's hold.
#[derive(Copy, Clone, Debug)]
struct HoldRecord {
    transition: Transition,
    cycle: u32,
    clock: HoldClock,
}

/// One swap's frames.
#[derive(Copy, Clone, Debug)]
struct SwapRecord {
    transition: Transition,
    cycle: u32,
    worst_ms: f32,
    frames_left: u32,
}

/// One hop: its lift, and its memory (the in-region baseline before it, its peak, and on return
/// to flying).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HopRecord {
    /// The journey, from 0.
    pub cycle: u32,
    /// The hop's number in its journey, from 1.
    pub hop: u32,
    /// The height above the ground the lift started from (`lift_from_agl_m`), once it began.
    pub from_agl_m: Option<f32>,
    /// The fly's highest height above sea level during the hop.
    pub peak_height_m: Option<f32>,
    /// The promoted region’s centre (era frame), sampled after landing.
    pub centre: Option<RenderDir>,
    /// The share of the region's inner field above sea level once the hop is done (the
    /// neighbour's, after a swap).
    pub land_share: Option<f32>,
    /// The route's site read from the region once the hop is done ([`read_site`]).
    pub site: Option<String>,
    /// The leg's highest flying sample before the hop ([`FlightLeg::peak`]).
    pub baseline: Option<u64>,
    /// The last flying sample before the hop ([`FlightLeg::last`]).
    pub last_flying: Option<u64>,
    peak: Option<u64>,
    end: Option<u64>,
    open: bool,
}

impl HopRecord {
    /// The hop's samples for [`hop_memory_gate`]: natively against the leg's flight
    /// (`baseline`), on the web against the last flying frame (`last_flying`, M3's growth rule,
    /// unchanged).
    pub fn memory(&self, web: bool, repeat: bool) -> HopMemory {
        HopMemory {
            baseline: if web { self.last_flying } else { self.baseline },
            peak: self.peak,
            end: self.end,
            repeat,
        }
    }
}

/// The benchmark's state and measurements.
#[derive(Resource)]
pub struct JourneyBench {
    pub config: JourneyBenchConfig,
    stage: Stage,
    /// Navigation's phase in the last frame measured.
    prev_phase: NavPhase,
    /// Journey that drew the preceding frame, if it was clear.
    previous_clear_cycle: Option<u32>,
    /// Frames drawn with no cloud (density 0) during the script.
    flight_ms: Vec<f32>,
    /// The terrain noise simplification over the frames of `flight_ms`.
    noise: NoiseTally,
    /// The render scale over the frames of `flight_ms`.
    scale: ScaleTally,
    /// The journey of each of `flight_ms`.
    flight_cycle: Vec<u32>,
    /// GPU frame times read on flight frames, and the journey of each.
    gpu_ms: Vec<f32>,
    gpu_cycle: Vec<u32>,
    /// How frames were timed on the GPU, as last seen.
    gpu: Option<GpuFrameTime>,
    /// The continental passes that finished during the run, in order.
    passes: Vec<HydroPassFinished>,
    /// The regions generated during the run, in order (their prep's stages for the summary).
    generated: Vec<RegionGenerated>,
    holds: Vec<HoldRecord>,
    swaps: Vec<SwapRecord>,
    hops: Vec<HopRecord>,
    /// The memory flown on the current leg (since the region was entered or the last hop began).
    leg: FlightLeg,
    /// The memory on the globe after each journey.
    on_globe: Vec<Option<u64>>,
    /// Whether the last frame sent the leave: it is tapped, one frame in two.
    leave_sent: bool,
    summary: Option<String>,
    passed: Option<bool>,
    /// Where the run stopped at its first failed gate, if it did.
    stopped: Option<EarlyStop>,
    /// The wall clock's start, for holds timed in wall time ([`JourneyBenchConfig::wall_holds`]).
    wall_start: Option<Instant>,
}

impl JourneyBench {
    pub fn new(config: JourneyBenchConfig) -> Self {
        JourneyBench {
            config,
            stage: Stage::WaitingForGlobe,
            prev_phase: NavPhase::Globe,
            previous_clear_cycle: None,
            flight_ms: Vec::new(),
            noise: NoiseTally::default(),
            scale: ScaleTally::default(),
            flight_cycle: Vec::new(),
            gpu_ms: Vec::new(),
            gpu_cycle: Vec::new(),
            gpu: None,
            passes: Vec::new(),
            generated: Vec::new(),
            holds: Vec::new(),
            swaps: Vec::new(),
            hops: Vec::new(),
            leg: FlightLeg::default(),
            on_globe: Vec::new(),
            leave_sent: false,
            summary: None,
            passed: None,
            stopped: None,
            wall_start: None,
        }
    }

    /// The summary block, once the run has ended.
    pub fn summary(&self) -> Option<&str> {
        self.summary.as_deref()
    }

    /// The run's result, once the summary is out.
    pub fn passed(&self) -> Option<bool> {
        self.passed
    }

    /// The hops so far, in order.
    pub fn hops(&self) -> &[HopRecord] {
        &self.hops
    }

    /// Starts timing `transition`'s hold (a hop that starts again after turning back before its
    /// lift times afresh).
    fn start_hold(&mut self, transition: Transition, cycle: u32) {
        let record = HoldRecord {
            transition,
            cycle,
            clock: HoldClock::default(),
        };
        match self.holds.last_mut() {
            Some(last)
                if last.transition == transition
                    && last.cycle == cycle
                    && last.clock.hold_ms().is_none() =>
            {
                *last = record;
            }
            _ => self.holds.push(record),
        }
    }
}

/// The banner's lines for a journey bench at `stage` (owner request, after a Firefox run ended
/// with its result in the log and nothing on screen): the journey (`Andes · journey 1 of 5`) and
/// the phase of it being flown, or `Waiting for the globe` before the first, or the result at
/// the end (an early stop ends on `FAIL` too: [`finish`] writes `passed` then as well).
fn journey_banner_lines(
    stage: Stage,
    routes: &[JourneyRoute],
    journeys: &[usize],
    passed: Option<bool>,
) -> (String, Option<String>) {
    let phase = match stage {
        Stage::WaitingForGlobe | Stage::Settling { .. } => {
            return ("Waiting for the globe".to_string(), None);
        }
        Stage::Done => {
            let word = if passed == Some(true) { "PASS" } else { "FAIL" };
            return (format!("Journey bench finished: {word}"), None);
        }
        Stage::Approach { .. } => "Globe flight".to_string(),
        Stage::Dive { .. } => "Dive".to_string(),
        Stage::Region {
            steps,
            step_to: Some(_),
            ..
        } => format!("Time step {}", steps + 1),
        Stage::Region { steps, .. } if steps > 0 => format!("Time step {steps}"),
        // The leg after each hop: before the first it flies out along the heading.
        Stage::Region { hops: 0, .. } => "Flying out".to_string(),
        Stage::Region { hops, .. } => format!("Hop {hops}"),
        Stage::Climb { .. } => "Climbing out".to_string(),
        Stage::Resting { .. } => "Back on the globe".to_string(),
    };
    let cycle = stage.cycle().expect("a journey stage") as usize;
    (
        format!(
            "{} · journey {} of {}",
            routes[journeys[cycle]].region.name,
            cycle + 1,
            journeys.len()
        ),
        Some(phase),
    )
}

/// Spawns the banner (the bench plugin only).
fn spawn_journey_banner(mut commands: Commands) {
    spawn_bench_banner(&mut commands, "Journey bench banner");
}

/// Writes the banner's text when what it shows changes.
fn update_journey_banner(
    bench: Res<JourneyBench>,
    mut shown: Local<Option<(String, Option<String>)>>,
    mut main: MainQuery,
    mut detail: DetailQuery,
) {
    let lines = journey_banner_lines(
        bench.stage,
        &bench.config.routes,
        &bench.config.journeys,
        bench.passed,
    );
    if shown.as_ref() == Some(&lines) {
        return;
    }
    write_banner(&lines.0, lines.1.as_deref(), &mut main, &mut detail);
    info!(banner = lines.0, "journey bench banner");
    *shown = Some(lines);
}

pub struct JourneyBenchPlugin(pub JourneyBenchConfig);

impl Plugin for JourneyBenchPlugin {
    #[tracing::instrument(name = "JourneyBenchPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.insert_resource(JourneyBench::new(self.0.clone()))
            // The time writer's resources, so the bench sets each route's age with or without
            // the time plugin (`init_resource` keeps a time the app already has).
            .add_message::<TimeChanged>()
            .init_resource::<GlobeTime>()
            // Read whether or not the pass and the GPU timer run in this app.
            .add_message::<HydroPassFinished>()
            .add_message::<RegionGenerated>()
            .init_resource::<GpuBenchmarkScope>()
            .add_message::<GpuFrameMeasured>()
            .add_systems(Startup, spawn_journey_banner)
            .add_systems(
                Update,
                (
                    measure_journey.after(NavigationSystems),
                    update_journey_banner.after(measure_journey),
                    record_generated,
                ),
            );
        add_journey_driver(app);
        trace::add_trace(app);
    }
}

/// Over the gathered devices, before navigation and the fly steps read the intent, and before
/// the region job: the frame a region is inserted, the driver sees the same `ActiveRegion` (or
/// none) on every executor, so the bench's decisions do not depend on thread timing.
fn add_journey_driver(app: &mut App) {
    app.add_systems(
        Update,
        drive_journey_intent
            .after(FlightInputSystems::Gather)
            .before(NavigationSystems)
            .before(RegionSystems),
    );
}

/// Writes the script's axes (and the leave) into this frame's flight intent, over the devices'.
/// The leave is tapped: sent on one frame, not the next, until the climb takes.
fn drive_journey_intent(
    mut bench: ResMut<JourneyBench>,
    nav: Option<Res<Navigation>>,
    flight: Option<Res<GlobeFlightState>>,
    fly: Option<Res<FlyState>>,
    region: Option<Res<ActiveRegion>>,
    intent: Option<ResMut<FlightIntent>>,
) {
    let Some(mut intent) = intent else {
        return;
    };
    let phase = nav.map_or(NavPhase::Globe, |n| n.phase);
    let mut leave = false;
    let want: Option<FlightAxes> = match bench.stage {
        Stage::Approach { .. } if phase == NavPhase::Globe => flight.map(|f| {
            globe_axes(
                &f.0,
                region_dir(&bench.config.route(cycle_of(bench.stage)).region.arg),
            )
        }),
        // The hops done, flying: the time steps hover (no axes), then the leave.
        Stage::Region {
            cycle,
            hops,
            steps,
            step_to,
            ..
        } if hops >= HOPS_PER_CYCLE && phase == NavPhase::Flying => {
            let route_steps = bench.config.route(cycle).time_steps;
            leave = steps >= route_steps && step_to.is_none() && !bench.leave_sent;
            None
        }
        Stage::Region {
            cycle,
            hops,
            since,
            cruising,
            steps,
            step_to,
        } => fly.map(|f| {
            let ground = region
                .as_deref()
                .map_or(0.0, |r| blended_surface_m(&r.grid, f.pos_m.x, f.pos_m.z));
            let agl_m = f.pos_m.y as f32 - ground;
            // Down at the cruise once (while flying): cruising from then on.
            let cruising = cruising || (phase == NavPhase::Flying && agl_m <= CRUISE_AGL_M);
            bench.stage = Stage::Region {
                cycle,
                hops,
                since,
                cruising,
                steps,
                step_to,
            };
            region_axes(
                &phase,
                f.yaw,
                agl_m,
                cruising,
                bench.config.route(cycle).yaw,
            )
        }),
        _ => None,
    };
    // Whatever the devices set is the script's to override, also with nothing: a dive, a rest
    // and the leave frame fly no stray key, touch or pre-set throttle.
    intent.movement = want.unwrap_or_default();
    intent.leave |= leave;
    bench.leave_sent = leave;
}

/// What the bench reads about the game.
#[derive(SystemParam)]
struct Game<'w> {
    real: Res<'w, Time<Real>>,
    status: Option<Res<'w, GlobeRenderStatus>>,
    region_state: Option<Res<'w, State<RegionState>>>,
    nav: Option<Res<'w, Navigation>>,
    session: Option<Res<'w, SessionInfo>>,
    globe: Option<Res<'w, GlobeData>>,
    options: Option<Res<'w, TerrainOptions>>,
    noise: Option<Res<'w, NoiseQuality>>,
    scale: Option<Res<'w, RenderScale>>,
    fly: Option<Res<'w, FlyState>>,
    region: Option<Res<'w, ActiveRegion>>,
}

/// What the bench changes.
#[derive(SystemParam)]
struct Controls<'w> {
    gpu_scope: ResMut<'w, GpuBenchmarkScope>,
    time: GlobeTimeWriter<'w>,
    exit: MessageWriter<'w, AppExit>,
}

/// Keeps each region generated, for the summary's prep lines.
fn record_generated(
    mut bench: ResMut<JourneyBench>,
    mut generated: MessageReader<RegionGenerated>,
) {
    bench.generated.extend(generated.read().copied());
}

/// A region's generation line: `region generated: <ms> ms (prep stages, ms: plan 12, ...)`,
/// to show which stage of its prep grew when a hold does.
fn generated_line(g: &RegionGenerated) -> String {
    format!(
        "region generated: {} ms (prep stages, ms: {})",
        g.millis, g.prep_ms
    )
}

/// Records this frame (after navigation decided it) and moves the script on.
fn measure_journey(
    mut bench: ResMut<JourneyBench>,
    game: Game,
    mut controls: Controls,
    display: Screen,
    mut passes: MessageReader<HydroPassFinished>,
    mut gpu_frames: MessageReader<GpuFrameMeasured>,
    gpu: Option<Res<GpuFrameTime>>,
) {
    let bench = &mut *bench;
    bench.passes.extend(passes.read().copied());
    bench.gpu = gpu.as_deref().cloned();
    *controls.gpu_scope = GpuBenchmarkScope::Unmeasured;
    for frame in gpu_frames.read() {
        if let GpuBenchmarkScope::Journey(cycle) = frame.scope {
            bench.gpu_cycle.push(cycle);
            bench.gpu_ms.push(frame.ms);
        }
    }
    let now = game.real.elapsed_secs_f64();
    let frame_ms = game.real.delta_secs() * 1000.0;
    let phase = game.nav.as_ref().map_or(NavPhase::Globe, |n| n.phase);
    let density = game.nav.as_ref().map_or(0.0, |n| n.density);
    let state = game
        .region_state
        .as_ref()
        .map_or(RegionState::Globe, |s| *s.get());
    let before = bench.prev_phase;
    bench.prev_phase = phase;
    if bench.stage == Stage::WaitingForGlobe && bench.config.journeys.is_empty() {
        finish(
            bench,
            &game,
            &display,
            &mut controls,
            Some("no journeys configured"),
        );
        return;
    }
    if bench.stage != Stage::Done
        && let Some(GlobeRenderStatus::Failed(reason)) = game.status.as_deref()
    {
        let reason = format!("the globe failed: {reason}");
        finish(bench, &game, &display, &mut controls, Some(&reason));
        return;
    }
    let swapped = is_swap(&before, &phase);
    if let Some(cycle) = bench.stage.cycle()
        && density == 0.0
    {
        *controls.gpu_scope = GpuBenchmarkScope::Journey(cycle);
    }
    if let Some(cycle) = bench.stage.cycle() {
        let frame = Frame {
            before,
            phase,
            density,
            frame_ms,
            now,
            swapped,
            height_m: game.fly.as_ref().map_or(0.0, |f| f.pos_m.y as f32),
            // Sampled only where the gates read it: flying in a region and through a hop.
            memory: matches!(phase, NavPhase::Flying | NavPhase::Hopping { .. })
                .then(cycle_memory)
                .flatten(),
            noise: game.noise.as_deref().map_or(0.0, NoiseQuality::reduction),
            scale: game.scale.as_deref().map_or(1.0, RenderScale::scale),
        };
        record_frame(bench, cycle, frame, game.region.as_deref());
        if !bench.config.keep_going
            && let Some(gate) = failed_journey_gate(bench, cfg!(target_arch = "wasm32"))
        {
            warn!(
                cycle = cycle + 1,
                gate, "journey bench: a gate failed, stopping early"
            );
            bench.stopped = Some(EarlyStop {
                stops_run: cycle as usize + 1,
                gate,
            });
            finish(bench, &game, &display, &mut controls, None);
            return;
        }
    }
    let timed_out = |since: f64| now - since > STAGE_TIMEOUT_SECS;
    let fail = match bench.stage {
        Stage::WaitingForGlobe => {
            if matches!(
                game.status.as_deref(),
                Some(GlobeRenderStatus::Interactive { .. })
            ) {
                info!("journey bench: globe interactive, settling");
                bench.stage = Stage::Settling { since: now };
            }
            None
        }
        Stage::Settling { since } => {
            if now - since >= SETTLE_SECS {
                start_journey(bench, 0, now, &mut controls);
            }
            None
        }
        Stage::Approach { cycle, since } => {
            if matches!(phase, NavPhase::Diving { .. }) {
                info!(cycle = cycle + 1, "journey bench: the dive committed");
                bench.stage = Stage::Dive { cycle, since: now };
                None
            } else if timed_out(since) {
                Some("the fly did not reach the dive in time".to_string())
            } else {
                None
            }
        }
        Stage::Dive { cycle, since } => match phase {
            NavPhase::Flying => {
                info!(
                    cycle = cycle + 1,
                    heading = bench.config.route(cycle).heading,
                    "journey bench: in the region, flying out"
                );
                bench.stage = Stage::Region {
                    cycle,
                    hops: 0,
                    since: now,
                    cruising: false,
                    steps: 0,
                    step_to: None,
                };
                None
            }
            NavPhase::Diving { .. }
            | NavPhase::Emerging {
                world: World::Region,
                ..
            } if !timed_out(since) => None,
            NavPhase::Diving { .. }
            | NavPhase::Emerging {
                world: World::Region,
                ..
            } => Some("the dive did not reach the region in time".to_string()),
            _ => Some("the dive came back out over the globe (see the log)".to_string()),
        },
        Stage::Region {
            cycle,
            hops,
            since,
            cruising,
            mut steps,
            mut step_to,
        } => {
            let hops = hops + u32::from(swapped);
            if swapped {
                info!(cycle = cycle + 1, hop = hops, "journey bench: hopped");
            }
            let route_steps = bench.config.route(cycle).time_steps;
            let shown = game.region.as_deref().map(|r| r.grid.spec.snapshot);
            let mut step_fail = None;
            if phase == NavPhase::Flying && hops >= HOPS_PER_CYCLE {
                match step_to {
                    // The step's region shows: it is done.
                    Some(to) if shown == Some(to) => {
                        steps += 1;
                        step_to = None;
                        info!(
                            cycle = cycle + 1,
                            step = steps,
                            years = to.0,
                            "journey bench: stepped the time"
                        );
                    }
                    Some(_) => {}
                    None if steps < route_steps => {
                        // The younger key's step, as `step_time_on_keys` takes it.
                        let from = controls.time.years();
                        match key_step(from, false, true) {
                            Some(to) => {
                                controls.time.set(to, TimeChangeCause::Key);
                                step_to = Some(to);
                            }
                            None => {
                                step_fail = Some(format!(
                                    "time step {} found no younger stop than {} years",
                                    steps + 1,
                                    from.0
                                ));
                            }
                        }
                    }
                    None => {}
                }
            }
            bench.stage = Stage::Region {
                cycle,
                hops,
                since,
                cruising,
                steps,
                step_to,
            };
            let done = hops >= HOPS_PER_CYCLE && steps >= route_steps && step_to.is_none();
            match phase {
                _ if step_fail.is_some() => step_fail,
                NavPhase::Hopping {
                    turned_back: true, ..
                } => Some(format!(
                    "hop {} turned back (the neighbour failed or the hold ran out)",
                    hops + 1
                )),
                NavPhase::Climbing { .. } if done => {
                    info!(cycle = cycle + 1, "journey bench: climbing out");
                    bench.stage = Stage::Climb { cycle, since: now };
                    None
                }
                NavPhase::Climbing { .. } => Some(format!(
                    "the fly climbed out after {hops} of {HOPS_PER_CYCLE} hops and {steps} of \
                     {route_steps} time steps"
                )),
                _ if state == RegionState::Globe => {
                    Some("the region was left before its hops (see the log)".to_string())
                }
                _ if timed_out(since) => Some(format!(
                    "the hops were not done in time ({hops} of {HOPS_PER_CYCLE}; time steps \
                     {steps} of {route_steps})"
                )),
                _ => None,
            }
        }
        Stage::Climb { cycle, since } => {
            if phase == NavPhase::Globe && state == RegionState::Globe {
                bench.stage = Stage::Resting { cycle, since: now };
                None
            } else if timed_out(since) {
                Some("the climb did not reach the globe in time".to_string())
            } else {
                None
            }
        }
        Stage::Resting { cycle, since } => {
            if now - since >= LEAVE_SETTLE_SECS {
                let sample = cycle_memory();
                info!(cycle = cycle + 1, memory = ?sample, "journey bench: journey done");
                bench.on_globe.push(sample);
                if (cycle as usize) + 1 < bench.config.journeys.len() {
                    start_journey(bench, cycle + 1, now, &mut controls);
                } else {
                    finish(bench, &game, &display, &mut controls, None);
                }
            }
            None
        }
        Stage::Done => None,
    };
    if let Some(reason) = fail {
        warn!(reason, "journey bench: failed");
        finish(bench, &game, &display, &mut controls, Some(&reason));
    }
}

/// Starts journey `cycle` on the globe: the time goes to its route's age, then the fly heads
/// for the route's region.
fn start_journey(bench: &mut JourneyBench, cycle: u32, now: f64, controls: &mut Controls) {
    let region = bench.config.route(cycle).region;
    controls
        .time
        .set(YearsBp(region.arg.years), TimeChangeCause::Bench);
    info!(
        cycle = cycle + 1,
        region = region.name,
        "journey bench: flying the globe to the dive"
    );
    bench.stage = Stage::Approach { cycle, since: now };
}

/// The journey a stage belongs to, or the first.
fn cycle_of(stage: Stage) -> u32 {
    stage.cycle().unwrap_or(0)
}

/// One frame's readings, after navigation.
#[derive(Copy, Clone, Debug)]
struct Frame {
    /// Navigation's phase last frame and this one.
    before: NavPhase,
    phase: NavPhase,
    density: f32,
    frame_ms: f32,
    now: f64,
    swapped: bool,
    /// The region fly's height above sea level.
    height_m: f32,
    /// The process memory, sampled where the gates read it (flying in a region and through a
    /// hop), else `None`.
    memory: Option<u64>,
    /// The terrain noise reduction drawn.
    noise: f32,
    /// The region view's render scale drawn.
    scale: f32,
}

/// One frame of the script: its flight time, holds, swaps, hops and memory.
fn record_frame(bench: &mut JourneyBench, cycle: u32, frame: Frame, region: Option<&ActiveRegion>) {
    let Frame {
        before,
        phase,
        density,
        frame_ms,
        now,
        swapped,
        height_m,
        memory,
        noise,
        scale,
    } = frame;
    if let Some(previous) = bench.previous_clear_cycle {
        bench.flight_ms.push(frame_ms);
        bench.noise.record(noise);
        bench.scale.record(scale);
        bench.flight_cycle.push(previous);
    }
    bench.previous_clear_cycle = (density == 0.0).then_some(cycle);
    // Transitions start on the phase change into them.
    let (hops_done, steps_done) = match bench.stage {
        Stage::Region { hops, steps, .. } => (hops, steps),
        _ => (0, 0),
    };
    let entered = std::mem::discriminant(&phase) != std::mem::discriminant(&before);
    match phase {
        NavPhase::Diving { .. } if entered => {
            bench.leg = FlightLeg::default();
            bench.start_hold(Transition::Dive, cycle);
        }
        NavPhase::Hopping { .. } if entered => {
            let hop = hops_done + 1;
            bench.start_hold(Transition::Hop(hop), cycle);
            match bench.hops.last_mut() {
                // Started again after turning back before its lift: the same hop, keyed as its
                // hold is, its baseline kept.
                Some(last) if last.cycle == cycle && last.hop == hop => last.open = true,
                _ => {
                    bench.hops.push(HopRecord {
                        cycle,
                        hop,
                        baseline: bench.leg.peak(),
                        last_flying: bench.leg.last(),
                        peak: memory,
                        open: true,
                        ..default()
                    });
                    bench.leg = FlightLeg::default();
                }
            }
        }
        NavPhase::ChangingSnapshot { .. } if entered => {
            bench.start_hold(Transition::Step(steps_done + 1), cycle);
        }
        NavPhase::Climbing { .. } if entered => bench.start_hold(Transition::Climb, cycle),
        _ => {}
    }
    // Natively `Time<Real>` is the wall; the headless tests step it a fixed amount per update.
    let hold_now = if bench.config.wall_holds {
        bench
            .wall_start
            .get_or_insert_with(Instant::now)
            .elapsed()
            .as_secs_f64()
    } else {
        now
    };
    if let Some(hold) = bench.holds.last_mut() {
        hold.clock.observe(hold_now, density);
    }
    // Swaps: the swap frame and the frames after it.
    for swap in bench.swaps.iter_mut().filter(|s| s.frames_left > 0) {
        swap.worst_ms = swap.worst_ms.max(frame_ms);
        swap.frames_left -= 1;
    }
    if swapped && let Some(hold) = bench.holds.last() {
        bench.swaps.push(SwapRecord {
            transition: hold.transition,
            cycle: hold.cycle,
            worst_ms: frame_ms,
            frames_left: SWAP_WINDOW_FRAMES - 1,
        });
    }
    // Memory: the leg's flight while flying, the peak through a hop.
    match phase {
        NavPhase::Flying => {
            bench.leg.observe(memory);
            if let Some(hop) = bench.hops.last_mut().filter(|h| h.open) {
                if matches!(before, NavPhase::Hopping { swapped: true, .. })
                    && let Some(destination) = region
                {
                    hop.centre = Some(destination.frame.center);
                    hop.land_share = Some(land_share(&destination.grid));
                    hop.site = bench
                        .config
                        .route(cycle)
                        .site
                        .filter(|site| site.hop == hop.hop)
                        .and_then(|site| read_site(&site, &destination.grid, &destination.frame));
                }
                hop.end = memory;
                hop.open = false;
            }
        }
        NavPhase::Hopping {
            lift,
            lift_from_agl_m,
            swapped,
            ..
        } => {
            if let Some(hop) = bench.hops.last_mut().filter(|h| h.open) {
                hop.peak = super::max_opt(hop.peak, memory);
                hop.peak_height_m = Some(hop.peak_height_m.map_or(height_m, |p| p.max(height_m)));
                // Frozen once the lift begins; the return after the swap may move it.
                if !swapped && lift > 0.0 {
                    hop.from_agl_m = Some(lift_from_agl_m);
                }
            }
        }
        _ => {
            if let Some(hop) = bench.hops.last_mut().filter(|h| h.open) {
                hop.open = false;
            }
        }
    }
}

/// The first gate decided within a journey that has failed, as the summary's lines name it
/// (`hold: hop 1 3500 ms (cycle 1) -> FAIL`): a hold over its native gate once it has ended, a
/// swap frame over its native gate once its window has closed, a hop's memory over its gate
/// ([`hop_memory_gate`] on that hop alone) once the hop is over, or a route check once its hop
/// is over and the region it left was read. Each is final when it fails, so the run has failed.
/// Holds and swaps are reported only on the web (`web`), so never stop a run there.
fn failed_journey_gate(bench: &JourneyBench, web: bool) -> Option<String> {
    let config = &bench.config;
    if !web {
        for hold in &bench.holds {
            if let Some(ms) = hold.clock.hold_ms()
                && ms > config.hold_limit_ms
            {
                let tag = config.tag(hold.cycle);
                return Some(hold_line(hold.transition, ms, &tag, web, config.hold_limit_ms).0);
            }
        }
        for s in &bench.swaps {
            if s.frames_left == 0 && s.worst_ms > SWAP_FRAME_LIMIT_MS {
                return Some(format!(
                    "swap worst frame: {} {:.2} ms ({}) -> FAIL",
                    s.transition.label(),
                    s.worst_ms,
                    config.tag(s.cycle)
                ));
            }
        }
    }
    for h in bench.hops.iter().filter(|h| !h.open) {
        let sample = h.memory(web, config.is_repeat(h.cycle));
        if let Some((false, worst)) = hop_memory_gate(&[sample], web) {
            return Some(format!(
                "hop memory peak: hop {} {} ({}) -> FAIL",
                h.hop,
                signed_mib(worst),
                config.tag(h.cycle)
            ));
        }
        if h.land_share.is_none() {
            continue;
        }
        for &(hop, c) in config.route(h.cycle).crosses {
            if hop != h.hop {
                continue;
            }
            let (ok, text) = crossing_check(c, h);
            if !ok {
                return Some(format!(
                    "route check: hop {hop} ({}): {text} FAIL",
                    config.tag(h.cycle)
                ));
            }
        }
    }
    None
}

/// `+1.5 MiB` or `-0.3 MiB`.
fn signed_mib(bytes: i64) -> String {
    let mib = bytes as f64 / (1024.0 * 1024.0);
    format!("{mib:+.1} MiB")
}

/// The summary block, then the exit.
fn finish(
    bench: &mut JourneyBench,
    game: &Game,
    display: &Screen,
    controls: &mut Controls,
    failure: Option<&str>,
) {
    bench.stage = Stage::Done;
    let web = cfg!(target_arch = "wasm32");
    let fps = bench.config.target_fps;
    let info = display.info();
    let mut out = header_lines_titled(
        "===== Time Fly journey bench summary =====",
        game.session.as_deref(),
        display.adapter.as_deref(),
    );
    let dunes = game.options.as_deref().is_none_or(|o| o.dunes);
    insert_settings_lines(
        &mut out,
        dunes,
        &game.noise.as_deref().cloned().unwrap_or_default(),
        &game.scale.as_deref().cloned().unwrap_or_default(),
    );
    if let Some(size) = info.size {
        out.push(format!("render resolution: {}x{}", size.x, size.y));
    }
    if let Some(globe) = game.globe.as_deref() {
        out.push(format!("bake: {}", globe.revision.summary()));
    }
    let config = &bench.config;
    let cycles = config.journeys.len();
    let place = |r: &JourneyRoute| {
        let steps = if r.time_steps > 0 {
            format!(", then {} time steps younger", r.time_steps)
        } else {
            String::new()
        };
        format!(
            "{} ({}, {} at {} years{steps})",
            r.region.name, r.region.arg.lat_deg, r.region.arg.lon_deg, r.region.arg.years
        )
    };
    if let [route] = config.routes.as_slice() {
        out.push(format!(
            "region: {}, {cycles} cycle{} of a dive, {HOPS_PER_CYCLE} hops and a climb",
            place(route),
            if cycles == 1 { "" } else { "s" }
        ));
    } else {
        let routes: Vec<String> = config
            .routes
            .iter()
            .map(|r| format!("{} {}", place(r), r.heading))
            .collect();
        let order: Vec<&str> = config
            .journeys
            .iter()
            .map(|&i| config.routes[i].region.name)
            .collect();
        out.push(format!(
            "routes: {}; {cycles} journeys of a dive, {HOPS_PER_CYCLE} hops and a climb: {}",
            routes.join(", "),
            order.join(", ")
        ));
    }
    out.push(on_failure_line(config.keep_going));
    let mut pass = failure.is_none() && bench.stopped.is_none();

    // Holds.
    out.push(format!(
        "hold (from the first frame drawn at cloud density exactly 1 to the first frame after it drawn below 1): {}",
        if web {
            format!("web reported only, target <= {HOLD_TARGET_WEB_MS:.0} ms each")
        } else if config.hold_limit_ms == HOLD_LIMIT_NATIVE_MS {
            format!("native gate <= {HOLD_LIMIT_NATIVE_MS:.0} ms each")
        } else {
            format!(
                "headless gate <= {:.0} ms each (wall time in a fixed-step test; the native gate is {HOLD_LIMIT_NATIVE_MS:.0} ms)",
                config.hold_limit_ms
            )
        }
    ));
    for hold in &bench.holds {
        match hold.clock.hold_ms() {
            Some(ms) => {
                let tag = config.tag(hold.cycle);
                let (line, gate) = hold_line(hold.transition, ms, &tag, web, config.hold_limit_ms);
                pass &= gate.unwrap_or(true);
                out.push(line);
            }
            None => {
                pass = false;
                out.push(format!(
                    "hold: {} not measured ({}) -> FAIL",
                    hold.transition.label(),
                    config.tag(hold.cycle)
                ));
            }
        }
    }

    // Flight outside the cloud.
    let flight = &bench.flight_ms;
    let pacing = pacing_for(&info, flight);
    let interval = frame_budget_ms(fps);
    let s = frame_time_stats(flight);
    out.push(format!(
        "present mode: {} requested{}; display refresh {}; median {:.2} ms -> {}",
        info.present_mode
            .map_or("unknown".to_string(), |m| format!("{m:?}")),
        if web {
            " (browser requestAnimationFrame)"
        } else {
            ""
        },
        info.refresh_hz
            .map_or("unknown".to_string(), |hz| format!("{hz:.1} Hz")),
        s.median_ms,
        pacing_name(pacing)
    ));
    out.push(format!("target: {fps} fps (interval {interval:.2} ms)"));
    out.push(match pacing {
        Pacing::DisplayPaced => format!(
            "pass rule (display-paced): missed frames (>{:.1} ms) <= {:.0}% and median <= {:.2} ms (interval +{:.0}%)",
            MISSED_INTERVALS * interval,
            MAX_MISSED_SHARE * 100.0,
            (1.0 + MEDIAN_TOLERANCE) * interval,
            MEDIAN_TOLERANCE * 100.0
        ),
        Pacing::Uncapped => format!("pass rule (uncapped): p95 <= {interval:.2} ms"),
    });
    // With several routes each is judged on its own frames (as the region bench judges each
    // region, R14), all under the run's one pacing (the pooled frames'): routes render very
    // differently (Pangaea's dunes run near the interval at 2560 x 1440, Fuji's sea far under
    // it), so pooled frames would mix them. Pangaea's verdict is reported only (owner,
    // 2026-11-25).
    let several = config.routes.len() > 1;
    let pooled_pass = passes(flight, fps, pacing);
    let mut route_lines = Vec::new();
    let flight_pass;
    if several {
        let verdicts = judge_flight_by_route(
            config,
            &bench.flight_ms,
            &bench.flight_cycle,
            fps,
            |frames| pacing_for(&info, frames),
        );
        flight_pass = flight_by_route_passes(&verdicts);
        for v in &verdicts {
            let rs = frame_time_stats(&v.frames);
            route_lines.push(format!(
                "  flight, {}: frames {}, median {:.2} ms, p95 {:.2} ms, worst {:.2} ms, missed (>{:.1} ms) {} -> {} rule -> {}",
                config.routes[v.route].region.name,
                rs.frames,
                rs.median_ms,
                rs.p95_ms,
                rs.worst_ms,
                MISSED_INTERVALS * interval,
                missed_frames(&v.frames, fps),
                pacing_name(v.pacing),
                if v.gated {
                    gate_word(v.pass).to_string()
                } else {
                    format!("{} (reported only)", gate_word(v.pass))
                }
            ));
        }
    } else {
        flight_pass = pooled_pass;
    }
    pass &= flight_pass;
    let missed = missed_frames(flight, fps);
    let share = if s.frames > 0 {
        100.0 * missed as f64 / s.frames as f64
    } else {
        0.0
    };
    out.push(format!(
        "flight (outside the cloud): frames {}, median {:.2} ms, p95 {:.2} ms, worst {:.2} ms, stalls (>{:.1} ms = {STALL_BUDGETS}x interval) {} -> {}",
        s.frames,
        s.median_ms,
        s.p95_ms,
        s.worst_ms,
        STALL_BUDGETS * interval,
        stall_count(flight, fps),
        if several {
            format!(
                "{} pooled; judged per route below",
                if pooled_pass { "pass" } else { "over" }
            )
        } else {
            gate_word(flight_pass).to_string()
        }
    ));
    out.push(format!(
        "  missed frames (>{:.1} ms = {MISSED_INTERVALS}x interval): {missed} ({share:.2}%)",
        MISSED_INTERVALS * interval,
    ));
    out.push(host_stall_line("flight", flight));
    out.push(noise_flight_line(&bench.noise));
    out.push(scale_flight_line(&bench.scale));
    if several {
        out.extend(route_lines);
        out.push(format!(
            "flight by route (the run's {} rule for every route; ungated routes reported only) -> {}",
            pacing_name(pacing),
            gate_word(flight_pass)
        ));
    }
    // GPU frame times on the flight frames (reported only), per route.
    let gpu_on = gpu_available(bench.gpu.as_ref());
    for (r, route) in config.routes.iter().enumerate() {
        let frames: Vec<f32> = bench
            .gpu_ms
            .iter()
            .zip(&bench.gpu_cycle)
            .filter(|&(_, &c)| config.journeys.get(c as usize) == Some(&r))
            .map(|(&ms, _)| ms)
            .collect();
        let line = gpu_frame_line(route.region.name, &frames, gpu_on);
        if !gpu_on {
            out.push(line);
            break;
        }
        out.push(if several { format!("  {line}") } else { line });
    }

    // Swaps.
    let scope = format!(
        "{}; the swap frame and the {} after it",
        if web {
            format!("web reported only, native gate <= {SWAP_FRAME_LIMIT_MS:.0} ms")
        } else {
            format!("native gate <= {SWAP_FRAME_LIMIT_MS:.0} ms")
        },
        SWAP_WINDOW_FRAMES - 1
    );
    if bench.swaps.is_empty() {
        out.push(format!("swap worst frame ({scope}): no swap"));
    } else {
        let worst = bench.swaps.iter().map(|s| s.worst_ms).fold(0.0, f32::max);
        let each: Vec<String> = bench
            .swaps
            .iter()
            .map(|s| {
                format!(
                    "{} {:.2} ms ({})",
                    s.transition.label(),
                    s.worst_ms,
                    config.tag(s.cycle)
                )
            })
            .collect();
        let ok = worst <= SWAP_FRAME_LIMIT_MS;
        let verdict = if web {
            "reported only".to_string()
        } else {
            pass &= ok;
            gate_word(ok).to_string()
        };
        out.push(format!(
            "swap worst frame ({scope}): {worst:.2} ms; {} -> {verdict}",
            each.join(", ")
        ));
    }

    // Hop lift (reported only): the lift's start and the hop's highest height.
    let lifts: Vec<String> = bench
        .hops
        .iter()
        .map(|h| {
            let km =
                |m: Option<f32>| m.map_or("n/a".to_string(), |m| format!("{:.1} km", m / 1000.0));
            format!(
                "hop {} {} -> {} ({})",
                h.hop,
                km(h.from_agl_m),
                km(h.peak_height_m),
                config.tag(h.cycle)
            )
        })
        .collect();
    out.push(format!(
        "hop lift (reported only; from the height above the ground before the lift to the hop's highest height above sea level, the lift rising to {:.0} km): {}",
        HOP_ALTITUDE_M / 1000.0,
        if lifts.is_empty() {
            "no hop".to_string()
        } else {
            lifts.join(", ")
        }
    ));

    // Hop memory.
    let samples: Vec<HopMemory> = bench
        .hops
        .iter()
        .map(|h| h.memory(web, config.is_repeat(h.cycle)))
        .collect();
    let hop_scope = if web {
        "wasm linear memory, which grows but never shrinks; gate: no growth in any hop of a route's repeat visit (a route's first visit may grow it)".to_string()
    } else {
        format!(
            "{}; gate: peak <= the flight before the hop (its leg's highest) +{HOP_MEMORY_LIMIT_MIB} MiB; in brackets, over the last flying frame (the old baseline, reported only)",
            cycle_memory_kind()
        )
    };
    let each: Vec<String> = bench
        .hops
        .iter()
        .map(|h| {
            let m = h.memory(web, false);
            let top = if web { m.end } else { m.peak };
            let over = |base: Option<u64>| match (base, top) {
                (Some(b), Some(t)) => signed_mib(t as i64 - b as i64),
                _ => "n/a".to_string(),
            };
            let old = if web {
                String::new()
            } else {
                format!(" [{}]", over(h.last_flying))
            };
            format!(
                "hop {} {}{old} ({})",
                h.hop,
                over(m.baseline),
                config.tag(h.cycle)
            )
        })
        .collect();
    match hop_memory_gate(&samples, web) {
        Some((ok, worst)) => {
            pass &= ok;
            out.push(format!(
                "hop memory peak ({hop_scope}): worst {} over the baseline; {} -> {}",
                signed_mib(worst),
                each.join(", "),
                gate_word(ok)
            ));
        }
        None => out.push(format!(
            "hop memory peak ({hop_scope}): not measured ({} hops, memory {})",
            bench.hops.len(),
            if cycle_memory().is_some() {
                "available"
            } else {
                "not reported here"
            }
        )),
    }

    // Route checks (gated): each route's hops cross what the route is chosen for.
    let mut checks = Vec::new();
    let mut checks_pass = true;
    for h in &bench.hops {
        for &(hop, c) in config.route(h.cycle).crosses {
            if hop != h.hop {
                continue;
            }
            let (ok, text) = crossing_check(c, h);
            checks_pass &= ok;
            checks.push(format!(
                "hop {hop} ({}): {text} {}",
                config.tag(h.cycle),
                gate_word(ok)
            ));
        }
    }
    let wanted_checks: usize = config
        .journeys
        .iter()
        .map(|&r| config.routes[r].crosses.len())
        .sum();
    let wanted = config
        .journeys
        .iter()
        .filter(|&&r| !config.routes[r].crosses.is_empty())
        .count();
    if wanted > 0 {
        // Every check measured: a hop that never happened fails its route's check.
        let ok = checks_pass && checks.len() == wanted_checks;
        pass &= ok;
        out.push(format!(
            "route checks (each route's hops cross what they are chosen for): {} -> {}",
            if checks.is_empty() {
                "none measured".to_string()
            } else {
                checks.join("; ")
            },
            gate_word(ok)
        ));
    }
    // Sites (reported only): the landform a route's hop lands on.
    let sites: Vec<String> = bench
        .hops
        .iter()
        .filter_map(|h| {
            let site = config.route(h.cycle).site.filter(|s| s.hop == h.hop)?;
            Some(format!(
                "{} ({:.2}, {:.2}) in hop {}'s region ({}): {}",
                site.name,
                site.lat_deg,
                site.lon_deg,
                site.hop,
                config.tag(h.cycle),
                h.site
                    .as_deref()
                    .unwrap_or("not read (outside the inner field?)")
            ))
        })
        .collect();
    if !sites.is_empty() {
        out.push(format!("sites (reported only): {}", sites.join("; ")));
    }

    // Journey memory cycles: each route against its own first journey.
    let mut listed = Vec::new();
    for (r, samples) in config.by_route(&bench.on_globe) {
        if samples.is_empty() {
            continue;
        }
        let each = samples
            .iter()
            .enumerate()
            .map(|(i, m)| format!("{}: {}", i + 1, show_mib(*m)))
            .collect::<Vec<_>>()
            .join(", ");
        listed.push(if config.routes.len() == 1 {
            each
        } else {
            format!("{} {each}", config.routes[r].region.name)
        });
    }
    let judged: Vec<_> = config
        .memory_cycle_verdicts(&bench.on_globe, web)
        .into_iter()
        .map(|(r, n, result)| (config.routes[r].region.name, n, result))
        .collect();
    let listed = listed.join("; ");
    if judged.is_empty() {
        out.push(format!(
            "journey memory cycles: not measured ({} cycle{} done{})",
            bench.on_globe.len(),
            if bench.on_globe.len() == 1 { "" } else { "s" },
            if listed.is_empty() {
                String::new()
            } else {
                format!("; {listed}")
            }
        ));
    } else {
        let ok = judged.iter().all(|(_, _, (ok, _))| *ok);
        pass &= ok;
        let worst = judged
            .iter()
            .map(|(name, n, (_, increase))| {
                if web {
                    // What the repeats themselves added, against the memory before them.
                    let whose = if config.routes.len() == 1 {
                        String::new()
                    } else {
                        format!("{name}: ")
                    };
                    format!(
                        "{whose}visits 2-{n} grew {:+.1}% over the memory before them",
                        increase * 100.0
                    )
                } else if config.routes.len() == 1 {
                    format!(
                        "worst of cycles 2-{n} is {:+.1}% of cycle 1",
                        increase * 100.0
                    )
                } else {
                    format!(
                        "{name}: worst of visits 2-{n} is {:+.1}% of its first",
                        increase * 100.0
                    )
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        out.push(format!(
            "journey memory cycles ({}, on the globe after each climb{}): {listed}; {worst} (limit {}) -> {}",
            cycle_memory_kind(),
            if web {
                "; each repeat visit's own growth, as the memory only grows"
            } else if config.routes.len() == 1 {
                ""
            } else {
                "; each route against its own first visit"
            },
            config.memory_cycle_limit(),
            gate_word(ok)
        ));
    }
    out.extend(pass_lines(&bench.passes));
    out.extend(bench.generated.iter().map(generated_line));
    if gpu_on {
        out.push(gpu_status_line(bench.gpu.as_ref()));
    }
    if let Some(stop) = &bench.stopped {
        out.extend(stopped_early_lines(stop, &config.stop_names(), None));
    }
    out.push(match failure {
        Some(reason) => format!("result: FAIL ({reason})"),
        None => format!("result: {}", gate_word(pass)),
    });
    out.push("===== end journey bench summary =====".to_string());
    let summary = out.join("\n");
    emit(&summary);
    bench.summary = Some(summary);
    bench.passed = Some(pass);
    if bench.config.exit_when_done {
        controls.exit.write(bench_exit(pass));
    }
}

pub mod trace;

#[cfg(test)]
mod tests;
