//! The region bench's scripted flight: a pure function of the region's ground (where the coast
//! is) and its drawn surface (what the fly keeps clear of: the ground or the water over it), so
//! the same region always gives the same camera path.
//!
//! [`SCRIPT_SECS`] of flight in five segments of [`SEGMENT_SECS`] ([`Segment`]). Each pitch is
//! set by the chase look it gives ([`pitch_for_look_deg`]): the chase camera looks that far below
//! the horizontal, as M2's free camera looked at the same pitch, so flight views frame the
//! terrain as M2's did.
//!
//! 1. **Low pass** (0–15 s): from the region's start pose ([`FlyState::start`]) down to
//!    [`LOW_PASS_AGL_M`] over the first 3 s, then on toward the coast at 600 m/s, following the
//!    ground.
//! 2. **Climb** (15–30 s): on along the same heading, speeding up, to [`CLIMB_TOP_M`] above sea
//!    level, looking down more steeply.
//! 3. **Coast run** (30–45 s): down to the coast over 6 s, then 9 s along it ([`Coast`]). The
//!    coast is the nearest sea-land crossing on 36 rays from the centre, out to the apron's
//!    edge. When it lies in the apron, the run follows the field's edge toward it, higher up and
//!    looking at it; with no coast at all, it runs across the heading.
//! 4. **Apron sweep** (45–60 s): out to the field's edge in the coast's direction (or the
//!    heading's), climbing to [`SWEEP_AGL_M`] and panning ±50° across the apron's horizon.
//! 5. **High pass** (60–75 s, M3): up to [`HIGH_PASS_TOP_M`], near the region's cloud base,
//!    drifting back over the centre and looking further down, then turning half round, so the
//!    view crosses both the apron's fogged edge and the whole inner field.
//!
//! The path never leaves [`FIELD_LIMIT_M`] on either axis and never comes within [`MIN_AGL_M`]
//! of the ground under it, well above the fly camera's clearance. The limit keeps it out of the
//! hop's preload reach (M3 Task 9, ruling P5: the path is a test driver, so it was pulled in
//! from 0.92 of the half field to 0.5, and the edge segments are not strictly comparable with
//! M2's numbers): it never flies out within `PRELOAD_MIN_M` of the edge, nor within a
//! generation's flight at its speed on either platform, so the bench never hops.

//! **The low-flight path** ([`LowPath`], `--low-flight-bench`, M4 Task 13) has the same five
//! [`SEGMENT_SECS`] segments, labelled per [`PathKind`]: **descend** from [`LOW_TOP_AGL_M`] to
//! [`SKIM_AGL_M`], **skim** at [`SKIM_AGL_M`], **weave** at [`WEAVE_AGL_M`] turning ±
//! [`WEAVE_TURN_DEG`] every [`WEAVE_TURN_EVERY_S`], **treetop** at [`TREETOP_AGL_M`] and
//! **climb** back to [`LOW_TOP_AGL_M`]. Its heights are over the flight surface the fly floors on
//! (`flight_surface_m`: the drawn ground, `drawn_ground_m` at LOD 0 with its relief, or the
//! water over it), exactly, and it moves at the fly's boosted cruise for its height
//! ([`BOOST`] × [`fly_speed`]), as a player at the top cruise throttle would. The bench moves the fly
//! toward the path's point each frame through `fly_step`'s sweep ([`follow_low_path`]), so it
//! slides round a trunk or over a boulder and never passes through one. A wall is too wide to
//! slide round (M5 Task 15: the town skim pressed into the same wall until its point had passed
//! the house), so the path's point never goes below [`roof_floor_m`]: it climbs to
//! [`ROOF_CLEARANCE_M`] over each building or hull near it, at no more than [`ROOF_CLIMB_MPS`]
//! ([`roof_slope`]), and dips into the yards and streets between them that are wide enough.
//! The treetop run skims the trees' tops, not a fixed height: from its start (eased in over
//! [`LOW_EASE_S`]) and through the climb the point never goes below [`canopy_floor_m`],
//! [`CANOPY_CLEARANCE_M`] over the tops of the trees near it, so in a tall rainforest it rides
//! over the crowns instead of through them (owner 2026-12-04: the Amazon's treetop run flew
//! through the canopy).

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::{blended_height_m, blended_surface_m};

use bevy::math::{DVec2, DVec3};

use crate::application::flight::CAMERA_START_ALTITUDE_M;
use crate::flight_input::CRUISE_RANGE;
use crate::fly_camera::{
    EDGE_M, FlyBumped, FlyState, Obstacle, START_PITCH_DEG, fly_speed, pitch_for_look_deg,
    sweep_fly,
};
use crate::scene::obstacles::TreeTop;

/// Seconds of each [`Segment`].
pub const SEGMENT_SECS: f32 = 15.0;
/// Seconds of scripted flight; the bench may play it faster (its tests do).
pub const SCRIPT_SECS: f32 = 5.0 * SEGMENT_SECS;
/// The low pass's height above the ground.
pub const LOW_PASS_AGL_M: f32 = 300.0;
/// The top of the climb, above sea level.
pub const CLIMB_TOP_M: f32 = 30_000.0;
/// The coast run's height above the ground.
pub const COAST_AGL_M: f32 = 1_000.0;
/// The least height above sea level when the coast lies in the apron (seen from afar).
pub const COAST_VIEW_M: f32 = 3_000.0;
/// The apron sweep's height above the ground.
pub const SWEEP_AGL_M: f32 = 6_000.0;
/// The top of the high pass, above sea level: in the cloud base's band (within
/// `REGION_CLOUD_BAND_M` of `REGION_CLOUD_BASE_M`) and below the climb out (ruling P3:
/// `REGION_CLOUD_BASE_M − 1 km`), so the bench stays in the region.
pub const HIGH_PASS_TOP_M: f32 = 280_000.0;
/// The path's floor above the ground (the fly camera's own clearance is 150 m).
pub const MIN_AGL_M: f32 = 300.0;
/// The path stays within this of the centre on either axis: 75 km inside the edge. A fly within
/// `PRELOAD_MIN_M` of the edge, or a generation's flight at its speed, preloads a neighbour, and
/// on the web a generation is expected to take `EXPECTED_GEN_S_WEB` (8 s): at 0.6 of the half
/// field the coast run's transit (about 13 km/s) came within that reach (fix round 1).
pub const FIELD_LIMIT_M: f32 = 0.5 * EDGE_M;
/// A coast within this of the centre on both axes is run along; farther out it is viewed from
/// the field's edge.
pub const COAST_IN_FIELD_M: f32 = 0.45 * EDGE_M;
/// The low pass's speed.
const LOW_SPEED_MPS: f32 = 600.0;
/// The climb ends at this speed.
const CLIMB_END_SPEED_MPS: f32 = 4_000.0;
/// The length of the run along the coast.
const COAST_RUN_M: f32 = 13_500.0;
/// The apron sweep pans this far each side of its direction.
const SWEEP_HALF_ANGLE_DEG: f32 = 50.0;
/// The coast search: rays, step and reach (the apron's half-width, less a margin).
const COAST_RAYS: usize = 36;
const COAST_STEP_M: f32 = 2_000.0;
const COAST_REACH_M: f32 = 1_150_000.0;
/// The ground-following window: the highest ground on a 3 × 3 grid this far apart.
const FOLLOW_SPAN_M: f32 = 600.0;

/// The path's five segments, [`SEGMENT_SECS`] each.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Segment {
    LowPass,
    Climb,
    CoastRun,
    ApronSweep,
    HighPass,
}

impl Segment {
    pub const ALL: [Segment; 5] = [
        Segment::LowPass,
        Segment::Climb,
        Segment::CoastRun,
        Segment::ApronSweep,
        Segment::HighPass,
    ];

    /// The segment at `script_s` seconds into the path.
    pub fn at(script_s: f32) -> Segment {
        let q = SEGMENT_SECS;
        match script_s {
            t if t < q => Segment::LowPass,
            t if t < 2.0 * q => Segment::Climb,
            t if t < 3.0 * q => Segment::CoastRun,
            t if t < 4.0 * q => Segment::ApronSweep,
            _ => Segment::HighPass,
        }
    }

    /// Its label on the high path (the region bench's).
    pub fn label(self) -> &'static str {
        self.label_for(PathKind::High)
    }

    /// Its label on a path of `kind`.
    pub fn label_for(self, kind: PathKind) -> &'static str {
        match (kind, self) {
            (PathKind::High, Segment::LowPass) => "low pass",
            (PathKind::High, Segment::Climb) => "climb",
            (PathKind::High, Segment::CoastRun) => "coast run",
            (PathKind::High, Segment::ApronSweep) => "apron sweep",
            (PathKind::High, Segment::HighPass) => "high pass",
            (PathKind::Low, Segment::LowPass) => "descend",
            (PathKind::Low, Segment::Climb) => "skim",
            (PathKind::Low, Segment::CoastRun) => "weave",
            (PathKind::Low, Segment::ApronSweep) => "treetop",
            (PathKind::Low, Segment::HighPass) => "climb",
        }
    }

    /// Its place in the path, 0 to 4.
    pub fn index(self) -> usize {
        self as usize
    }
}

/// Which scripted path a bench flies: the region bench's high path ([`BenchPath`]) or the
/// low-flight bench's ([`LowPath`]).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum PathKind {
    #[default]
    High,
    Low,
}

impl PathKind {
    /// The bench's name in its reports' titles.
    pub fn bench_name(self) -> &'static str {
        match self {
            PathKind::High => "region bench",
            PathKind::Low => "low-flight bench",
        }
    }
}

/// The low path's top: where the descent starts and the climb ends (m above the flight
/// surface).
pub const LOW_TOP_AGL_M: f32 = 300.0;
/// The skim's height.
pub const SKIM_AGL_M: f32 = 2.0;
/// The weave's height.
pub const WEAVE_AGL_M: f32 = 5.0;
/// The weave turns this far each side of the path's heading (degrees)...
pub const WEAVE_TURN_DEG: f32 = 60.0;
/// ...turning to the other side every this many seconds.
pub const WEAVE_TURN_EVERY_S: f32 = 3.0;
/// The treetop run's height.
pub const TREETOP_AGL_M: f32 = 20.0;
/// The low path's height changes between the skim, the weave and the treetop run, and each
/// weave turn, ease over this long (s).
const LOW_EASE_S: f32 = 2.0;
/// The low path's track is integrated at this step (s).
const LOW_TRACK_DT_S: f64 = 1.0 / 240.0;
/// The low path crosses a building or a hull this far above its top (m)...
pub const ROOF_CLEARANCE_M: f64 = 1.5;
/// ...and climbs to it or sinks away from it at no more than this (m/s, owner 2026-12-04: a fly
/// can't dip into a yard at speed), so at the skim's 8 m/s it drops only into wide yards and
/// streets between roofs, and faster it rides over the rooftops...
pub const ROOF_CLIMB_MPS: f64 = 5.0;
/// ...and never steeper than this rise per metre of ground.
pub const ROOF_SLOPE_MAX: f64 = 1.5;

/// The low path's rise per metre of ground over roofs at `script_s`: [`ROOF_CLIMB_MPS`] at the
/// path's speed, at most [`ROOF_SLOPE_MAX`].
pub fn roof_slope(script_s: f32) -> f64 {
    let speed = f64::from(CRUISE_RANGE.1 * fly_speed(low_agl_m(script_s)));
    (ROOF_CLIMB_MPS / speed.max(1e-3)).min(ROOF_SLOPE_MAX)
}

/// The lowest the low path's point may be at `at` (local `(x, z)`, m) among `obstacles`: over
/// each building or hull ([`Obstacle::OrientedBox`]), [`ROOF_CLEARANCE_M`] above its top,
/// falling away at `slope` (rise per metre) with the ground distance from its footprint; `−∞`
/// with none. Trunks and boulders are left to the sweep, which slides round them.
pub fn roof_floor_m(at: DVec2, obstacles: &[Obstacle], slope: f64) -> f64 {
    obstacles
        .iter()
        .filter(|o| matches!(o, Obstacle::OrientedBox { .. }))
        .map(|o| o.top_m() + ROOF_CLEARANCE_M - slope * o.ground_distance_m(at))
        .fold(f64::NEG_INFINITY, f64::max)
}

/// The treetop run and the climb keep this far (m) above the tops of the trees near them...
pub const CANOPY_CLEARANCE_M: f64 = 4.0;
/// ...each tree's floor falling away this steeply (m per m) past its crown's reach, so the run
/// rises over a crown ahead and settles past it rather than stepping.
pub const CANOPY_SHOULDER: f64 = 1.0;

/// The canopy floor at `at` (`x, z`) under the trees `tops` near it: over each,
/// [`CANOPY_CLEARANCE_M`] above its top within its crown's reach, falling by [`CANOPY_SHOULDER`]
/// per metre past it; the highest. `−∞` with no trees.
pub fn canopy_floor_m(at: DVec2, tops: &[TreeTop]) -> f64 {
    tops.iter()
        .map(|t| {
            t.top_m + CANOPY_CLEARANCE_M
                - CANOPY_SHOULDER * (t.xz.distance(at) - t.crown_m).max(0.0)
        })
        .fold(f64::NEG_INFINITY, f64::max)
}

/// How much of the canopy floor the low path keeps to at `script_s`: none before the treetop
/// run (the skim and the weave fly under the crowns, among the trunks), eased in over its
/// first [`LOW_EASE_S`], all of it from then through the climb.
pub fn canopy_weight(script_s: f32) -> f64 {
    let u = script_s - 3.0 * SEGMENT_SECS;
    if u <= 0.0 {
        0.0
    } else {
        f64::from(smoothstep(u / LOW_EASE_S))
    }
}

/// The low-flight bench's path (module docs): a track along the ground planned once, the same
/// for every region, and heights over each region's flight surface.
#[derive(Clone, Debug, PartialEq)]
pub struct LowPath {
    /// The heading the path starts along, a unit `(x, z)`: north.
    pub heading: Vec2,
    /// `(x, z)` and yaw every [`LOW_TRACK_DT_S`] from the start.
    track: Vec<(DVec2, f32)>,
}

impl LowPath {
    /// A bench centred over a small crater drops vertically to its floor,
    /// then flies out over the north rim. Other tracks keep their run-in.
    pub(super) fn for_grid(&self, grid: &RegionGrid) -> &Self {
        static DROP: std::sync::LazyLock<LowPath> =
            std::sync::LazyLock::new(|| LowPath::plan_track(true));
        if grid.ground_features().iter().any(|c| {
            let [x, z] = c.centre;
            let r = c.half_span_m;
            r > 0. && x.abs().max(z.abs()) < 1.
        }) {
            &DROP
        } else {
            self
        }
    }

    /// Plans the track: from the centre along [`LowPath::heading`], at the boosted cruise for
    /// the path's height ([`low_agl_m`]), turning only in the weave ([`low_yaw_offset`]).
    pub fn plan() -> LowPath {
        Self::plan_track(false)
    }

    fn plan_track(drop: bool) -> LowPath {
        let heading = Vec2::NEG_Y;
        let base = yaw_of(heading);
        let steps = (f64::from(SCRIPT_SECS) / LOW_TRACK_DT_S).ceil() as usize;
        let yaw_at = |t: f64| base + low_yaw_offset(t as f32);
        let speed_at = |t: f64| f64::from(CRUISE_RANGE.1 * fly_speed(low_agl_m(t as f32)));
        let mut track = Vec::with_capacity(steps + 1);
        let mut p = DVec2::ZERO;
        track.push((p, yaw_at(0.0)));
        for i in 0..steps {
            // Midpoint rule: the direction and the speed half a step in.
            let mid = (i as f64 + 0.5) * LOW_TRACK_DT_S;
            let yaw = yaw_at(mid);
            // Looking along `yaw` (`yaw_of`'s inverse): forward is `(−sin, −cos)`.
            let dir = DVec2::new(-f64::from(yaw.sin()), -f64::from(yaw.cos()));
            if !drop || mid >= f64::from(SEGMENT_SECS) {
                p += dir * speed_at(mid) * LOW_TRACK_DT_S;
            }
            track.push((p, yaw_at((i + 1) as f64 * LOW_TRACK_DT_S)));
        }
        LowPath { heading, track }
    }

    /// The fly's pose on the path at `script_s` seconds (clamped to `[0, SCRIPT_SECS]`):
    /// [`low_agl_m`] above `surface(x, z)` (the flight surface), exactly.
    pub fn at(&self, script_s: f32, surface: impl Fn(f64, f64) -> f64) -> FlyState {
        let t = f64::from(script_s.clamp(0.0, SCRIPT_SECS));
        let u = t / LOW_TRACK_DT_S;
        let i = (u.floor() as usize).min(self.track.len() - 2);
        let s = (u - i as f64).clamp(0.0, 1.0);
        let ((a, ya), (b, yb)) = (self.track[i], self.track[i + 1]);
        let xz = clamp_field_f64(a.lerp(b, s));
        let y = surface(xz.x, xz.y) + f64::from(low_agl_m(t as f32));
        FlyState {
            pos_m: DVec3::new(xz.x, y, xz.y),
            yaw: ya + (yb - ya) * s as f32,
            pitch: pitch_for_look_deg(f64::from(low_look_deg(t as f32))).to_radians(),
            ..Default::default()
        }
    }
}

fn clamp_field_f64(p: DVec2) -> DVec2 {
    let limit = f64::from(FIELD_LIMIT_M);
    p.clamp(DVec2::splat(-limit), DVec2::splat(limit))
}

/// `a` to `b` geometrically (by equal ratios) at `s` in `[0, 1]`: a height whose boosted speed
/// scales with it falls or climbs at a steady pace on screen.
fn geometric(a: f32, b: f32, s: f32) -> f32 {
    if s >= 1.0 { b } else { a * (b / a).powf(s) }
}

/// The low path's height above the flight surface at `script_s` seconds (module docs): the
/// descent from [`LOW_TOP_AGL_M`] to [`SKIM_AGL_M`] and the climb back, geometric and eased;
/// the weave's and the treetop run's heights eased in over their first [`LOW_EASE_S`].
pub fn low_agl_m(script_s: f32) -> f32 {
    let t = script_s.clamp(0.0, SCRIPT_SECS);
    let q = SEGMENT_SECS;
    match Segment::at(t).index() {
        0 => geometric(LOW_TOP_AGL_M, SKIM_AGL_M, smoothstep(t / q)),
        1 => SKIM_AGL_M,
        2 => SKIM_AGL_M + (WEAVE_AGL_M - SKIM_AGL_M) * smoothstep((t - 2.0 * q) / LOW_EASE_S),
        3 => WEAVE_AGL_M + (TREETOP_AGL_M - WEAVE_AGL_M) * smoothstep((t - 3.0 * q) / LOW_EASE_S),
        _ => geometric(TREETOP_AGL_M, LOW_TOP_AGL_M, smoothstep((t - 4.0 * q) / q)),
    }
}

/// The weave's turns (radians off the path's heading, positive left as yaw is) at `script_s`:
/// in the weave, every [`WEAVE_TURN_EVERY_S`] a turn to [`WEAVE_TURN_DEG`] on the other side,
/// eased over [`LOW_EASE_S`] (left first), the last turn back to the heading; none elsewhere.
pub fn low_yaw_offset(script_s: f32) -> f32 {
    let u = script_s - 2.0 * SEGMENT_SECS;
    if !(0.0..SEGMENT_SECS).contains(&u) {
        return 0.0;
    }
    let turns = (SEGMENT_SECS / WEAVE_TURN_EVERY_S) as usize;
    let side = |k: usize| match k {
        k if k + 1 >= turns => 0.0,
        k if k % 2 == 0 => WEAVE_TURN_DEG,
        _ => -WEAVE_TURN_DEG,
    };
    let k = ((u / WEAVE_TURN_EVERY_S) as usize).min(turns - 1);
    let from = if k == 0 { 0.0 } else { side(k - 1) };
    let s = smoothstep((u - k as f32 * WEAVE_TURN_EVERY_S) / LOW_EASE_S);
    (from + (side(k) - from) * s).to_radians()
}

/// The chase look (degrees below the horizontal) along the low path: 30° high up easing to 10°
/// over the descent, 10° low down, 15° over the treetops, and back to 30° over the climb.
fn low_look_deg(script_s: f32) -> f32 {
    let t = script_s.clamp(0.0, SCRIPT_SECS);
    let q = SEGMENT_SECS;
    match Segment::at(t).index() {
        0 => 30.0 - 20.0 * smoothstep(t / q),
        1 | 2 => 10.0,
        3 => 10.0 + 5.0 * smoothstep((t - 3.0 * q) / LOW_EASE_S),
        _ => 15.0 + 15.0 * smoothstep((t - 4.0 * q) / q),
    }
}

/// One bench frame on the low path: the fly moved from `state` toward the path's point at
/// `script_s`, raised to [`roof_floor_m`], over the frame's `dt_s` through `fly_step`'s sweep
/// ([`sweep_fly`]) against `obstacles`, so it never ends inside a trunk, a boulder or a building;
/// its heading and pitch the path's. Also the bounce it started, if any.
pub fn follow_low_path(
    path: &LowPath,
    state: FlyState,
    script_s: f32,
    dt_s: f32,
    surface: impl Fn(f64, f64) -> f64,
    obstacles: &[Obstacle],
    tops: &[TreeTop],
) -> (FlyState, Option<FlyBumped>) {
    let mut want = path.at(script_s, &surface);
    let xz = DVec2::new(want.pos_m.x, want.pos_m.z);
    want.pos_m.y = want
        .pos_m
        .y
        .max(roof_floor_m(xz, obstacles, roof_slope(script_s)));
    let canopy = canopy_floor_m(xz, tops);
    if canopy > want.pos_m.y {
        want.pos_m.y += canopy_weight(script_s) * (canopy - want.pos_m.y);
    }
    let dt = dt_s.max(1e-4);
    let velocity = (want.pos_m - state.pos_m) / f64::from(dt);
    let (moved, bump) = sweep_fly(state, velocity, dt, false, surface, obstacles);
    (
        FlyState {
            yaw: want.yaw,
            pitch: want.pitch,
            ..moved
        },
        bump,
    )
}

/// The coast the path runs along. Points are local metres `(x, z)` (`+x` east, `−z` north).
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Coast {
    /// Within [`COAST_IN_FIELD_M`] on both axes: run along it.
    InField { point: Vec2, tangent: Vec2 },
    /// Farther out: viewed from the field's edge.
    InApron { point: Vec2, tangent: Vec2 },
    /// No sea-land crossing within [`COAST_REACH_M`].
    None,
}

impl Coast {
    /// One line for the bench's block.
    pub fn describe(&self) -> String {
        match self {
            Coast::InField { point, .. } => format!(
                "in the field, {:.1} km from the centre (run along it)",
                point.length() / 1000.0
            ),
            Coast::InApron { point, .. } => format!(
                "in the apron, {:.0} km from the centre (viewed from the field's edge)",
                point.length() / 1000.0
            ),
            Coast::None => format!(
                "none within {:.0} km (the run crosses the heading)",
                COAST_REACH_M / 1000.0
            ),
        }
    }
}

/// The planned path for one region.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BenchPath {
    /// The start pose's height ([`FlyState::start`]).
    pub start_y: f32,
    /// The low pass's and the climb's heading, a unit `(x, z)`.
    pub heading: Vec2,
    pub coast: Coast,
    pub run_start: Vec2,
    pub run_end: Vec2,
    /// The view's yaw along the run.
    pub run_yaw: f32,
    /// Whether the run keeps at least [`COAST_VIEW_M`] above sea level.
    pub run_high: bool,
    pub sweep_end: Vec2,
    pub sweep_yaw: f32,
}

/// The yaw (about `+y` from north, positive west) that looks along `dir` `(x, z)`.
pub fn yaw_of(dir: Vec2) -> f32 {
    (-dir.x).atan2(-dir.y)
}

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `a` to `b` by the shorter way round.
fn lerp_angle(a: f32, b: f32, t: f32) -> f32 {
    let d = (b - a + PI).rem_euclid(TAU) - PI;
    a + d * t
}

fn clamp_field(p: Vec2) -> Vec2 {
    p.clamp(Vec2::splat(-FIELD_LIMIT_M), Vec2::splat(FIELD_LIMIT_M))
}

/// `dir` scaled until its larger component reaches `limit`.
fn to_square(dir: Vec2, limit: f32) -> Vec2 {
    dir * (limit / dir.x.abs().max(dir.y.abs()).max(1e-6))
}

fn perp(v: Vec2) -> Vec2 {
    Vec2::new(-v.y, v.x)
}

/// The highest `surface` (the drawn one: the ground or the water over it) on a 3 × 3 grid
/// [`FOLLOW_SPAN_M`] apart around `p`.
fn surface_around(surface: &impl Fn(f32, f32) -> f32, p: Vec2) -> f32 {
    let mut top = f32::MIN;
    for i in -1..=1 {
        for j in -1..=1 {
            let q = p + Vec2::new(i as f32, j as f32) * FOLLOW_SPAN_M;
            top = top.max(surface(q.x, q.y));
        }
    }
    top
}

/// The nearest sea-land crossing on [`COAST_RAYS`] rays from the centre (ties to the first ray,
/// north, then clockwise), refined by bisection.
pub fn find_coast(ground: &impl Fn(f32, f32) -> f32) -> Coast {
    let land = |p: Vec2| ground(p.x, p.y) > 0.0;
    let centre_land = land(Vec2::ZERO);
    let mut best: Option<(f32, Vec2)> = None;
    for k in 0..COAST_RAYS {
        let a = k as f32 * TAU / COAST_RAYS as f32;
        let dir = Vec2::new(a.sin(), -a.cos());
        let steps = (COAST_REACH_M / COAST_STEP_M) as u32;
        let Some(i) = (1..=steps).find(|&i| land(dir * i as f32 * COAST_STEP_M) != centre_land)
        else {
            continue;
        };
        if best.is_some_and(|(r, _)| r <= (i - 1) as f32 * COAST_STEP_M) {
            continue;
        }
        let (mut lo, mut hi) = ((i - 1) as f32 * COAST_STEP_M, i as f32 * COAST_STEP_M);
        for _ in 0..12 {
            let mid = 0.5 * (lo + hi);
            if land(dir * mid) == centre_land {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let r = 0.5 * (lo + hi);
        if best.is_none_or(|(b, _)| r < b) {
            best = Some((r, dir));
        }
    }
    let Some((r, dir)) = best else {
        return Coast::None;
    };
    let point = dir * r;
    let h = 500.0;
    let g = |p: Vec2| ground(p.x, p.y);
    let gradient = Vec2::new(
        g(point + Vec2::X * h) - g(point - Vec2::X * h),
        g(point + Vec2::Y * h) - g(point - Vec2::Y * h),
    );
    let mut tangent = if gradient.length() > 1e-3 {
        perp(gradient).normalize()
    } else {
        perp(dir)
    };
    if tangent.dot(perp(dir)) < 0.0 {
        tangent = -tangent;
    }
    if point.x.abs().max(point.y.abs()) <= COAST_IN_FIELD_M {
        Coast::InField { point, tangent }
    } else {
        Coast::InApron { point, tangent }
    }
}

/// Rings and rays of [`distance_to_coast`]'s search.
const COAST_RING_STEP_M: f32 = 250.0;
const COAST_RING_RAYS: usize = 32;

/// How far `p` is from the nearest sea-land crossing, searched on [`COAST_RING_RAYS`] rays in
/// rings [`COAST_RING_STEP_M`] apart out to `reach` (so within one ring step); `None` when the
/// ground keeps `p`'s side throughout.
pub fn distance_to_coast(ground: &impl Fn(f32, f32) -> f32, p: Vec2, reach: f32) -> Option<f32> {
    let land = |q: Vec2| ground(q.x, q.y) > 0.0;
    let here = land(p);
    let rings = (reach / COAST_RING_STEP_M).ceil() as u32;
    (1..=rings)
        .map(|i| i as f32 * COAST_RING_STEP_M)
        .find(|&r| {
            (0..COAST_RING_RAYS).any(|k| {
                let a = k as f32 * TAU / COAST_RING_RAYS as f32;
                land(p + Vec2::new(a.sin(), -a.cos()) * r) != here
            })
        })
}

/// The farthest the run along the coast (the coast run's last 9 s) gets from a coastline, for a
/// coast in the inner field; `None` for a coast in the apron, no coast, or a run point with no
/// coast within 20 km.
pub fn coast_run_distance(path: &BenchPath, ground: impl Fn(f32, f32) -> f32) -> Option<f32> {
    if !matches!(path.coast, Coast::InField { .. }) {
        return None;
    }
    let mut worst = 0.0f32;
    for i in 0..=36 {
        let p = path.run_start.lerp(path.run_end, i as f32 / 36.0);
        worst = worst.max(distance_to_coast(&ground, p, 20_000.0)?);
    }
    Some(worst)
}

/// Distance along the heading at `t` (0–30 s): 600 m/s, then speeding up to 4,000 m/s.
fn along(t: f32) -> f32 {
    let quarter = SEGMENT_SECS;
    if t <= quarter {
        LOW_SPEED_MPS * t
    } else {
        let tau = (t - quarter).min(quarter);
        let accel = (CLIMB_END_SPEED_MPS - LOW_SPEED_MPS) / quarter;
        LOW_SPEED_MPS * quarter + LOW_SPEED_MPS * tau + 0.5 * accel * tau * tau
    }
}

impl BenchPath {
    /// Plans the path over `ground(x, z)` (metres, sea level 0: the coast is where it crosses
    /// 0) and the drawn `surface(x, z)` (the ground or the water over it, which the fly keeps
    /// clear of), e.g. [`BenchPath::for_grid`].
    pub fn plan(ground: impl Fn(f32, f32) -> f32, surface: impl Fn(f32, f32) -> f32) -> BenchPath {
        let start_y = surface(0.0, 0.0) + CAMERA_START_ALTITUDE_M;
        let coast = find_coast(&ground);
        let climb_end_d = along(2.0 * SEGMENT_SECS);
        let (run_start, run_end, run_yaw, run_high, toward) = match coast {
            Coast::InField { point, tangent } => {
                let half = tangent * (COAST_RUN_M / 2.0);
                let toward = point.try_normalize();
                (
                    clamp_field(point - half),
                    clamp_field(point + half),
                    yaw_of(tangent),
                    false,
                    toward,
                )
            }
            Coast::InApron { point, tangent } => {
                let dir = point.normalize();
                let edge = to_square(dir, COAST_IN_FIELD_M);
                let half = tangent * (COAST_RUN_M / 2.0);
                (
                    clamp_field(edge - half),
                    clamp_field(edge + half),
                    yaw_of(dir),
                    true,
                    Some(dir),
                )
            }
            Coast::None => (Vec2::ZERO, Vec2::ZERO, 0.0, false, None),
        };
        let heading = match coast {
            Coast::None => Vec2::NEG_Y,
            _ => run_start.try_normalize().unwrap_or(Vec2::NEG_Y),
        };
        let (run_start, run_end, run_yaw) = match coast {
            Coast::None => {
                let from = clamp_field(heading * climb_end_d);
                let across = perp(heading);
                (
                    from,
                    clamp_field(from + across * COAST_RUN_M),
                    yaw_of(across),
                )
            }
            _ => (run_start, run_end, run_yaw),
        };
        let sweep_dir = toward.unwrap_or(heading);
        BenchPath {
            start_y,
            heading,
            coast,
            run_start,
            run_end,
            run_yaw,
            run_high,
            sweep_end: to_square(sweep_dir, FIELD_LIMIT_M),
            sweep_yaw: yaw_of(sweep_dir),
        }
    }

    /// The path over a region's blended ground and drawn surface.
    pub fn for_grid(grid: &RegionGrid) -> BenchPath {
        BenchPath::plan(
            |x, z| blended_height_m(grid, f64::from(x), f64::from(z)),
            |x, z| blended_surface_m(grid, f64::from(x), f64::from(z)),
        )
    }

    /// The camera at `script_s` seconds (clamped to `[0, SCRIPT_SECS]`), over the same
    /// `surface` the path was planned on.
    pub fn at(&self, script_s: f32, surface: impl Fn(f32, f32) -> f32) -> FlyState {
        let t = script_s.clamp(0.0, SCRIPT_SECS);
        let q = SEGMENT_SECS;
        let follow = |p: Vec2, agl: f32| surface_around(&surface, p) + agl;
        let heading_yaw = yaw_of(self.heading);
        let start_pitch = -START_PITCH_DEG.to_radians();
        // M2's pitches (6°, 30°, 10° and 3° down) as chase looks (Task 3 changed what a pitch
        // means: M2's −3° now looks 2° up).
        let look = |deg: f64| pitch_for_look_deg(deg).to_radians();
        let low_pitch = look(6.0);
        let climb_pitch = look(30.0);
        let run_pitch = look(10.0);
        let sweep_pitch = look(3.0);
        let high_pitch = look(25.0);
        let run_y = |p: Vec2| {
            let y = follow(p, COAST_AGL_M);
            if self.run_high {
                y.max(COAST_VIEW_M)
            } else {
                y
            }
        };
        let on_heading = |t: f32| clamp_field(self.heading * along(t));

        let (pos, y, yaw, pitch) = match Segment::at(t) {
            Segment::LowPass => {
                let p = on_heading(t);
                let s = smoothstep(t / 3.0);
                (
                    p,
                    self.start_y + (follow(p, LOW_PASS_AGL_M) - self.start_y) * s,
                    lerp_angle(0.0, heading_yaw, s),
                    start_pitch + (low_pitch - start_pitch) * s,
                )
            }
            Segment::Climb => {
                let p = on_heading(t);
                let s = smoothstep((t - q) / q);
                let low = follow(p, LOW_PASS_AGL_M);
                (
                    p,
                    low + (CLIMB_TOP_M - low) * s,
                    heading_yaw,
                    low_pitch + (climb_pitch - low_pitch) * s,
                )
            }
            Segment::CoastRun => {
                let transit = 0.4 * SEGMENT_SECS;
                let u = t - 2.0 * q;
                if u < transit {
                    let s = smoothstep(u / transit);
                    let from = on_heading(2.0 * q);
                    let p = from.lerp(self.run_start, s);
                    (
                        p,
                        CLIMB_TOP_M + (run_y(self.run_start) - CLIMB_TOP_M) * s,
                        lerp_angle(heading_yaw, self.run_yaw, s),
                        climb_pitch + (run_pitch - climb_pitch) * s,
                    )
                } else {
                    let s = (u - transit) / (q - transit);
                    let p = self.run_start.lerp(self.run_end, s);
                    (p, run_y(p), self.run_yaw, run_pitch)
                }
            }
            Segment::HighPass => {
                let u = (t - 4.0 * q) / q;
                // Where the sweep ends: its yaw by the same expression, so nothing jumps.
                let y0 = follow(self.sweep_end, SWEEP_AGL_M);
                let yaw0 = lerp_angle(self.run_yaw, self.sweep_yaw, 1.0);
                let climb = smoothstep(u / 0.7);
                (
                    self.sweep_end.lerp(Vec2::ZERO, smoothstep(u)),
                    y0 + (HIGH_PASS_TOP_M - y0) * climb,
                    yaw0 + PI * smoothstep((u - 0.5) / 0.5),
                    sweep_pitch + (high_pitch - sweep_pitch) * climb,
                )
            }
            Segment::ApronSweep => {
                let u = (t - 3.0 * q) / q;
                let p = self.run_end.lerp(self.sweep_end, smoothstep(u));
                let turn = smoothstep(u * 3.0);
                let y0 = run_y(self.run_end);
                let pan = SWEEP_HALF_ANGLE_DEG.to_radians() * (TAU * u).sin() * turn;
                (
                    p,
                    y0 + (follow(p, SWEEP_AGL_M) - y0) * smoothstep(u * 2.0),
                    lerp_angle(self.run_yaw, self.sweep_yaw, turn) + pan,
                    run_pitch + (sweep_pitch - run_pitch) * turn,
                )
            }
        };
        let y = y.max(follow(pos, MIN_AGL_M));
        FlyState {
            pos_m: Vec3::new(pos.x, y, pos.y).as_dvec3(),
            yaw,
            pitch,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fly_camera::{CAMERA_CEILING_M, MAX_PITCH_DEG, MIN_PITCH_DEG};
    use crate::navigation::NAV_FLOOR_M;

    /// Hills over a plane that falls to the east: the coast runs north-south near x = 20 km.
    fn coastal(x: f32, z: f32) -> f32 {
        400.0 - x / 50.0 + 150.0 * (x / 7_000.0).sin() * (z / 9_000.0).cos()
    }

    /// Mountains everywhere, no sea within reach.
    fn inland(x: f32, z: f32) -> f32 {
        2_500.0 + 1_800.0 * (x / 11_000.0).sin() * (z / 13_000.0).cos()
    }

    /// Land within 400 km to the south-west only.
    fn far_coast(x: f32, z: f32) -> f32 {
        if (x + 300_000.0).hypot(z - 280_000.0) < 120_000.0 {
            -500.0
        } else {
            900.0
        }
    }

    /// The drawn surface over `ground`: the sea where it is below 0.
    fn sea(ground: fn(f32, f32) -> f32) -> impl Fn(f32, f32) -> f32 + Copy {
        move |x, z| ground(x, z).max(0.0)
    }

    /// The path over `ground` with the sea over it.
    fn plan(ground: fn(f32, f32) -> f32) -> BenchPath {
        BenchPath::plan(ground, sea(ground))
    }

    fn samples(path: &BenchPath, ground: fn(f32, f32) -> f32) -> Vec<FlyState> {
        (0..=(SCRIPT_SECS * 60.0) as u32)
            .map(|i| path.at(i as f32 / 60.0, sea(ground)))
            .collect()
    }

    #[test]
    fn region_bench_script_is_deterministic() {
        for ground in [coastal as fn(f32, f32) -> f32, inland, far_coast] {
            let a = plan(ground);
            let b = plan(ground);
            assert_eq!(a, b);
            assert_eq!(samples(&a, ground), samples(&b, ground));
        }
        // A different region gives a different path.
        assert_ne!(plan(coastal), plan(inland));
    }

    #[test]
    fn the_coast_is_found_and_classified() {
        match find_coast(&coastal) {
            Coast::InField { point, tangent } => {
                assert!((coastal(point.x, point.y)).abs() < 5.0, "{point}");
                assert!(point.x > 0.0, "the sea is to the east: {point}");
                // The coast runs roughly north-south.
                assert!(tangent.y.abs() > 0.7, "{tangent}");
                assert!((tangent.length() - 1.0).abs() < 1e-4);
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(find_coast(&inland), Coast::None);
        match find_coast(&far_coast) {
            Coast::InApron { point, .. } => {
                assert!(point.x < 0.0 && point.y > 0.0, "south-west: {point}");
                let expected = 280_000f32.hypot(300_000.0) - 120_000.0;
                assert!((point.length() - expected).abs() < 3_000.0, "{point}");
            }
            other => panic!("{other:?}"),
        }
    }

    /// The Himalayas (ruling R24): ridges to 8.8 km over a 4–5 km plateau, every peak steep.
    fn himalaya(x: f32, z: f32) -> f32 {
        let ridges = (x / 9_000.0).sin().abs() * (z / 13_000.0).cos().abs();
        4_200.0 + 4_600.0 * ridges.powi(3) + 300.0 * (x / 2_100.0 + z / 1_700.0).sin()
    }

    /// Every frame of the path, over each kind of region: inside the field, clear of the
    /// ground, under the ceiling, a sane pitch, and no jumps between frames.
    #[test]
    fn the_path_stays_in_the_field_and_above_the_ground() {
        let top = (0..400)
            .flat_map(|i| (0..400).map(move |k| (i, k)))
            .map(|(i, k)| himalaya(i as f32 * 750.0 - 150_000.0, k as f32 * 750.0 - 150_000.0))
            .fold(f32::MIN, f32::max);
        assert!(top > 8_700.0, "the himalaya ground reaches 8.7 km: {top}");
        for ground in [coastal as fn(f32, f32) -> f32, inland, far_coast, himalaya] {
            let path = plan(ground);
            let frames = samples(&path, ground);
            for (i, f) in frames.iter().enumerate() {
                let p = f.pos_m.as_vec3();
                assert!(p.is_finite() && f.yaw.is_finite() && f.pitch.is_finite());
                assert!(
                    p.x.abs() <= FIELD_LIMIT_M && p.z.abs() <= FIELD_LIMIT_M,
                    "{i}: {p}"
                );
                let floor = sea(ground)(p.x, p.z);
                assert!(p.y >= floor + MIN_AGL_M - 1e-3, "{i}: {p} over {floor}");
                assert!(p.y >= floor + NAV_FLOOR_M);
                assert!(p.y <= CAMERA_CEILING_M);
                assert!((MIN_PITCH_DEG..=MAX_PITCH_DEG).contains(&f.pitch.to_degrees()));
            }
            for (i, w) in frames.windows(2).enumerate() {
                let (a, b) = (w[0].pos_m.as_vec3(), w[1].pos_m.as_vec3());
                let horizontal = Vec2::new(b.x - a.x, b.z - a.z).length();
                assert!(horizontal <= 1_500.0, "{i}: {horizontal} m in a frame");
                assert!((b.y - a.y).abs() <= 1_000.0, "{i}: {a} -> {b}");
            }
        }
    }

    #[test]
    fn the_path_starts_at_the_start_pose_and_follows_its_script() {
        let path = plan(coastal);
        let start = path.at(0.0, sea(coastal));
        let pose = FlyState {
            pos_m: Vec3::new(0.0, coastal(0.0, 0.0) + CAMERA_START_ALTITUDE_M, 0.0).as_dvec3(),
            ..default()
        };
        assert!(start.pos_m.abs_diff_eq(pose.pos_m, 1e-3), "{start:?}");
        assert!((start.yaw - pose.yaw).abs() < 1e-6 && (start.pitch - pose.pitch).abs() < 1e-6);
        // The low pass holds 300 m over the highest ground around it.
        for t in [4.0, 8.0, 14.9] {
            let f = path.at(t, sea(coastal));
            let p = f.pos_m.as_vec3();
            let around = surface_around(&sea(coastal), Vec2::new(p.x, p.z));
            assert!((p.y - around - LOW_PASS_AGL_M).abs() < 1e-2, "{t}: {f:?}");
        }
        // The climb tops out at 30 km.
        assert!((path.at(29.999, sea(coastal)).pos_m.y as f32 - CLIMB_TOP_M).abs() < 1.0);
        // The run follows the coast: the ground under it stays near sea level.
        for t in [37.0, 40.0, 44.9] {
            let p = path.at(t, sea(coastal)).pos_m.as_vec3();
            assert!(coastal(p.x, p.z).abs() < 400.0, "{t}: {p}");
        }
        // The sweep ends at the field's edge in the coast's direction (east).
        let end = path
            .at(4.0 * SEGMENT_SECS - 1e-3, sea(coastal))
            .pos_m
            .as_vec3();
        assert!((end.x - FIELD_LIMIT_M).abs() < 1.0, "{end}");
        assert_eq!(Segment::at(0.0), Segment::LowPass);
        assert_eq!(Segment::at(15.0), Segment::Climb);
        assert_eq!(Segment::at(44.99), Segment::CoastRun);
        assert_eq!(Segment::at(59.99), Segment::ApronSweep);
        assert_eq!(Segment::at(60.0), Segment::HighPass);
        assert_eq!(Segment::at(SCRIPT_SECS), Segment::HighPass);
    }

    /// Islands and inlets everywhere, like the Aegean: the coast run stays near a real coast.
    fn archipelago(x: f32, z: f32) -> f32 {
        -60.0 + 400.0 * (x / 9_000.0 + 0.7).sin() * (z / 12_000.0 + 0.3).cos()
    }

    #[test]
    fn the_coast_run_follows_a_coast_in_the_field() {
        for ground in [coastal as fn(f32, f32) -> f32, archipelago] {
            let path = plan(ground);
            assert!(
                matches!(path.coast, Coast::InField { .. }),
                "{:?}",
                path.coast
            );
            let worst = coast_run_distance(&path, ground).expect("a coast near the run");
            assert!(worst <= 10_000.0, "{worst} m from the coast");
        }
        // No coast in the field: nothing to measure.
        assert_eq!(coast_run_distance(&plan(inland), inland), None);
        assert_eq!(coast_run_distance(&plan(far_coast), far_coast), None);
        // The distance search itself.
        assert!(distance_to_coast(&coastal, Vec2::ZERO, 50_000.0).is_some());
        assert_eq!(distance_to_coast(&inland, Vec2::ZERO, 50_000.0), None);
        let d = distance_to_coast(&far_coast, Vec2::ZERO, 400_000.0).unwrap();
        assert!(
            (d - (280_000f32.hypot(300_000.0) - 120_000.0)).abs() < 4_000.0,
            "{d}"
        );
    }

    /// The high pass climbs into the cloud base's band (at least 250 km) and stays below the
    /// climb-out trigger (`REGION_CLOUD_BASE_M − 1 km`, ruling P3), so the bench never leaves
    /// the region through the cloud.
    #[test]
    fn the_bench_path_reaches_the_cloud_base_band() {
        use timefly_core::flight::altitudes::REGION_CLOUD_BASE_M;
        let trigger = (REGION_CLOUD_BASE_M - 1_000.0) as f32;
        for ground in [coastal as fn(f32, f32) -> f32, inland, far_coast, himalaya] {
            let path = plan(ground);
            let high: Vec<FlyState> = samples(&path, ground)
                .into_iter()
                .enumerate()
                .filter(|(i, _)| Segment::at(*i as f32 / 60.0) == Segment::HighPass)
                .map(|(_, f)| f)
                .collect();
            let top = high
                .iter()
                .map(|f| f.pos_m.y as f32)
                .fold(f32::MIN, f32::max);
            assert!(top >= 250_000.0, "the high pass tops out at {top} m");
            assert!(
                high.iter().all(|f| (f.pos_m.y as f32) < trigger),
                "{top} m reaches the climb-out trigger"
            );
        }
    }

    /// The flight surface over `ground` with relief like the drawn ground's: metre-scale bumps
    /// every few metres (the detail relief), over the ground or the sea's surface.
    fn bumpy(ground: fn(f32, f32) -> f32) -> impl Fn(f64, f64) -> f64 + Copy {
        move |x, z| {
            let relief = 0.8 * (x / 7.3).sin() * (z / 5.9).cos() + 0.3 * (x / 1.7 + z / 2.3).sin();
            f64::from(ground(x as f32, z as f32).max(0.0)) + relief
        }
    }

    fn low_segment(t: f32) -> usize {
        Segment::at(t.min(SCRIPT_SECS)).index()
    }

    #[test]
    fn volcano_drop_reaches_the_crater_floor_before_flying_out() {
        let path = LowPath::plan_track(true);
        let floor = |_: f64, z: f64| if z.abs() < 100. { 3526. } else { 3776. };
        let bottom = path.at(SEGMENT_SECS, floor);
        assert!(bottom.pos_m.z.abs() < 1.);
        assert!((bottom.pos_m.y - 3526. - f64::from(SKIM_AGL_M)).abs() < 0.01);
        // At 8 m/s the skim covers 120 m, still inside the 250 m rim.
        assert!((path.at(2. * SEGMENT_SECS, floor).pos_m.z + 120.).abs() < 0.1);
        assert!(path.at(4. * SEGMENT_SECS, floor).pos_m.z < -250.);
    }

    /// The low path over every kind of ground: in the field, finite, a sane pitch, and between
    /// the skim's 2 m and the treetop run's 20 m above the flight surface everywhere but the
    /// descent and the climb (which stay between 2 m and the 300 m top), exactly on the
    /// surface's heights; never jumping between frames.
    #[test]
    fn the_low_path_stays_between_two_and_twenty_metres_except_descents() {
        use crate::fly_camera::{MAX_PITCH_DEG, MIN_PITCH_DEG};
        let path = LowPath::plan();
        assert_eq!(path, LowPath::plan(), "deterministic");
        for ground in [coastal as fn(f32, f32) -> f32, inland, far_coast, himalaya] {
            let surface = bumpy(ground);
            let frames: Vec<(f32, FlyState)> = (0..=(SCRIPT_SECS * 60.0) as u32)
                .map(|i| i as f32 / 60.0)
                .map(|t| (t, path.at(t, surface)))
                .collect();
            for (t, f) in &frames {
                let p = f.pos_m;
                assert!(p.is_finite() && f.yaw.is_finite() && f.pitch.is_finite());
                assert!(
                    p.x.abs() <= f64::from(FIELD_LIMIT_M) && p.z.abs() <= f64::from(FIELD_LIMIT_M),
                    "{t}: {p}"
                );
                assert!((MIN_PITCH_DEG..=MAX_PITCH_DEG).contains(&f.pitch.to_degrees()));
                let agl = p.y - surface(p.x, p.z);
                assert!(
                    (agl - f64::from(low_agl_m(*t))).abs() < 1e-6,
                    "{t}: {agl} m over the surface"
                );
                let (lo, hi) = match low_segment(*t) {
                    0 | 4 => (SKIM_AGL_M, LOW_TOP_AGL_M),
                    _ => (SKIM_AGL_M, TREETOP_AGL_M),
                };
                assert!(
                    agl >= f64::from(lo) - 1e-6 && agl <= f64::from(hi) + 1e-6,
                    "{t} s ({}): {agl} m",
                    Segment::at(t.min(SCRIPT_SECS)).label_for(PathKind::Low)
                );
            }
            for w in frames.windows(2) {
                let ((t, a), (_, b)) = (w[0], w[1]);
                let step = (b.pos_m.xz() - a.pos_m.xz()).length();
                // The boosted cruise at the 300 m top is 1,200 m/s: 20 m a frame.
                assert!(step <= 21.0, "{t}: {step} m in a frame");
            }
        }
        // The script's heights and turns.
        assert_eq!(low_agl_m(0.0), LOW_TOP_AGL_M);
        assert!((low_agl_m(SEGMENT_SECS - 1e-3) - SKIM_AGL_M).abs() < 1e-3);
        for t in [16.0, 22.0, 29.9] {
            assert_eq!(low_agl_m(t), SKIM_AGL_M, "skim at {t}");
        }
        for t in [33.0, 44.9] {
            assert_eq!(low_agl_m(t), WEAVE_AGL_M, "weave at {t}");
        }
        for t in [48.0, 59.9] {
            assert_eq!(low_agl_m(t), TREETOP_AGL_M, "treetop at {t}");
        }
        assert_eq!(low_agl_m(SCRIPT_SECS), LOW_TOP_AGL_M);
        let flat = |_: f64, _: f64| 0.0;
        let yaw = |t: f32| path.at(t, flat).yaw.to_degrees();
        // Straight before and after the weave; ±60° in it, the side changing every 3 s.
        assert!(yaw(10.0).abs() < 1e-3 && yaw(25.0).abs() < 1e-3 && yaw(50.0).abs() < 1e-3);
        for k in 0..4 {
            let t = 2.0 * SEGMENT_SECS + k as f32 * WEAVE_TURN_EVERY_S + WEAVE_TURN_EVERY_S - 0.1;
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            assert!(
                (yaw(t) - side * WEAVE_TURN_DEG).abs() < 1e-2,
                "{t}: {}",
                yaw(t)
            );
        }
        // The skim moves at the boosted 2 m cruise (8 m/s).
        let skim = (path.at(29.0, flat).pos_m - path.at(19.0, flat).pos_m).length();
        assert!((skim - 80.0).abs() < 0.5, "{skim} m in 10 s");
    }

    /// A forest on bumpy ground: trunks every few metres and boulders between them, over and
    /// along the whole low path near the ground.
    fn forest(path: &LowPath, surface: impl Fn(f64, f64) -> f64) -> Vec<Obstacle> {
        let mut out = Vec::new();
        let track: Vec<DVec2> = (0..=(SCRIPT_SECS * 4.0) as u32)
            .map(|i| path.at(i as f32 / 4.0, &surface).pos_m.xz())
            .collect();
        let (lo, hi) = track.iter().fold((DVec2::MAX, DVec2::MIN), |(lo, hi), p| {
            (lo.min(*p), hi.max(*p))
        });
        let (lo, hi) = ((lo - 30.0).floor(), (hi + 30.0).ceil());
        let mut i = 0u32;
        let mut z = lo.y;
        while z <= hi.y {
            let mut x = lo.x;
            while x <= hi.x {
                i += 1;
                let jitter =
                    |k: u32| (f64::from((i.wrapping_mul(2_654_435_761) >> k) & 255) + 0.5) / 256.0;
                let at = DVec2::new(x + 3.0 * jitter(3), z + 3.0 * jitter(11));
                // Only near the path, where it is low (the descent's and climb's high parts
                // need none).
                if track.iter().any(|p| p.distance(at) < 25.0) {
                    let ground = surface(at.x, at.y);
                    out.push(if i.is_multiple_of(4) {
                        let r = 0.35 + 2.5 * jitter(19);
                        Obstacle::Sphere {
                            centre_m: DVec3::new(at.x, ground + r, at.y),
                            radius_m: r as f32,
                        }
                    } else {
                        Obstacle::Capsule {
                            base_m: DVec3::new(at.x, ground - 0.5, at.y),
                            height_m: (8.0 + 25.0 * jitter(23)) as f32,
                            radius_m: (0.1 + 0.4 * jitter(27)) as f32,
                        }
                    });
                }
                x += 6.0;
            }
            z += 6.0;
        }
        out
    }

    /// The bench's frames on the low path through a forest, at a steady and an uneven frame
    /// rate: the swept fly never ends inside a trunk or a boulder, though the path itself runs
    /// through many (the fixture's hazard), and it is back on the path once past them.
    #[test]
    fn the_low_path_never_enters_an_obstacle() {
        use crate::fly_camera::FLY_RADIUS_M;
        let r = f64::from(FLY_RADIUS_M);
        let path = LowPath::plan();
        let surface = bumpy(inland);
        let trees = forest(&path, surface);
        assert!(trees.len() > 500, "{} obstacles", trees.len());
        for frame_s in [[1.0 / 60.0; 2], [1.0 / 30.0, 1.0 / 144.0]] {
            let mut state = path.at(0.0, surface);
            let (mut t, mut k) = (0.0f32, 0usize);
            let (mut hazards, mut bumps, mut held) = (0usize, 0usize, 0usize);
            while t < SCRIPT_SECS {
                let dt = frame_s[k % 2];
                k += 1;
                t = (t + dt).min(SCRIPT_SECS);
                let want = path.at(t, surface).pos_m;
                // The near obstacles, as `NearObstacles` keeps them (within 50 m).
                let near: Vec<Obstacle> = trees
                    .iter()
                    .copied()
                    .filter(|o| o.xz().distance(state.pos_m.xz()) <= 50.0)
                    .collect();
                hazards += usize::from(near.iter().any(|o| o.holds(want, r)));
                let (next, bump) = follow_low_path(&path, state, t, dt, surface, &near, &[]);
                bumps += usize::from(bump.is_some());
                for o in &near {
                    assert!(
                        !o.holds(next.pos_m, r),
                        "{t} s: {} inside {o:?}",
                        next.pos_m
                    );
                }
                assert!(next.pos_m.y >= surface(next.pos_m.x, next.pos_m.z) + 0.5 - 1e-9);
                held += usize::from((next.pos_m - want).length() > 1.0);
                state = next;
            }
            println!("{frame_s:?}: {hazards} hazard frames, {bumps} bumps, {held} held of {k}");
            assert!(
                hazards > 20,
                "the path runs through obstacles in {hazards} frames"
            );
            assert!(bumps > 0, "no bounce off any obstacle");
            // Pushed off the path only around obstacles, a small share of the frames.
            assert!(held * 5 < k, "{held} of {k} frames over 1 m off the path");
            let end = path.at(SCRIPT_SECS, surface).pos_m;
            assert!(
                (state.pos_m - end).length() < 1e-6,
                "back on the path: {}",
                state.pos_m
            );
        }
    }

    /// M5 Task 15 (the owner saw the town skim slam into a wall again and again): a row of
    /// 6 m houses across the skim, 4 m streets between them and one 30 m yard. The fly hops the
    /// roofs without a bounce, never sinks or climbs faster than [`ROOF_CLIMB_MPS`], stays over
    /// the roofs across a narrow street and drops back to the skim in the wide yard.
    #[test]
    fn the_low_path_hops_roofs_and_dips_only_into_wide_yards() {
        use crate::fly_camera::FLY_RADIUS_M;
        let r = f64::from(FLY_RADIUS_M);
        let path = LowPath::plan();
        let flat = |_: f64, _: f64| 0.0;
        let origin = path.at(15.5, flat).pos_m.xz();
        let north = DVec2::NEG_Y;
        // House centres along the skim (m from `origin`), 8 m deep: 4 m streets, and a 30 m
        // yard between the houses at 36 and 74 m.
        let along = [0.0, 12.0, 24.0, 36.0, 74.0, 86.0, 98.0];
        let houses: Vec<Obstacle> = along
            .iter()
            .map(|s| {
                let c = origin + north * *s;
                Obstacle::OrientedBox {
                    centre_m: DVec3::new(c.x, 3.0, c.y),
                    half_m: Vec3::new(6.0, 3.0, 4.0),
                    yaw: 0.0,
                }
            })
            .collect();
        assert!(houses.iter().all(|h| h.top_m() == 6.0));
        let dt = 1.0 / 60.0;
        let mut state = path.at(0.0, flat);
        let mut t = 0.0f32;
        let (mut bumps, mut fastest, mut samples) = (0usize, 0.0f64, Vec::new());
        while t < 2.0 * SEGMENT_SECS {
            t += dt;
            let (next, bump) = follow_low_path(&path, state, t, dt, flat, &houses, &[]);
            bumps += usize::from(bump.is_some());
            for h in &houses {
                assert!(
                    !h.holds(next.pos_m, r),
                    "{t} s: {} inside {h:?}",
                    next.pos_m
                );
            }
            if t > SEGMENT_SECS + 1.0 {
                fastest = fastest.max((next.pos_m.y - state.pos_m.y).abs() / f64::from(dt));
                samples.push(((next.pos_m.xz() - origin).dot(north), next.pos_m.y));
            }
            state = next;
        }
        assert_eq!(bumps, 0, "no bounce off a wall");
        assert!(
            fastest <= ROOF_CLIMB_MPS + 0.05,
            "climbs or sinks at {fastest} m/s"
        );
        let height_at = |s: f64| {
            samples
                .iter()
                .min_by(|a, b| (a.0 - s).abs().total_cmp(&(b.0 - s).abs()))
                .unwrap()
                .1
        };
        // Over a roof, and over the 4 m street between two.
        assert!(height_at(12.0) >= 6.0 + ROOF_CLEARANCE_M - 1e-6);
        assert!(height_at(6.0) > 6.0, "{} m in the street", height_at(6.0));
        // Down to the skim in the middle of the yard.
        let yard = height_at(55.0);
        assert!(
            (yard - f64::from(SKIM_AGL_M)).abs() < 0.05,
            "{yard} m in the yard"
        );
        // Faster, the path dips less: the weave's slope is gentler than the skim's.
        assert!(roof_slope(2.5 * SEGMENT_SECS) < roof_slope(1.5 * SEGMENT_SECS));
        assert!(roof_slope(1.5 * SEGMENT_SECS) <= ROOF_SLOPE_MAX);
        // Trunks and boulders don't raise it.
        let trunk = Obstacle::Capsule {
            base_m: DVec3::ZERO,
            height_m: 20.0,
            radius_m: 0.5,
        };
        assert_eq!(roof_floor_m(DVec2::ZERO, &[trunk], 1.0), f64::NEG_INFINITY);
    }

    /// A rainforest of 30-45 m trees along the path (owner 2026-12-04: the Amazon's treetop run
    /// flew through the crowns): the skim and the weave stay among the trunks, under the
    /// canopy; the treetop run, once eased in, and the climb keep over every crown near them.
    #[test]
    fn the_treetop_run_rides_over_a_tall_canopy() {
        let path = LowPath::plan();
        let surface = bumpy(inland);
        let track: Vec<DVec2> = (0..=3000)
            .map(|k| path.at(SCRIPT_SECS * k as f32 / 3000.0, surface).pos_m.xz())
            .collect();
        let jitter = |i: u64, salt: u64| {
            let v = ((i * 0x9E37) ^ salt) as u32;
            let state = v.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
            let word = ((state >> ((state >> 28) + 4)) ^ state).wrapping_mul(277_803_737);
            (((word >> 22) ^ word) >> 8) as f64 / 16_777_216.0
        };
        // Trees every 12 m near the track.
        let mut trees: Vec<TreeTop> = Vec::new();
        let (lo, hi) = track.iter().fold((DVec2::MAX, DVec2::MIN), |(lo, hi), p| {
            (lo.min(*p), hi.max(*p))
        });
        let mut i = 0u64;
        let mut z = lo.y - 60.0;
        while z < hi.y + 60.0 {
            let mut x = lo.x - 60.0;
            while x < hi.x + 60.0 {
                i += 1;
                let at = DVec2::new(x + 4.0 * jitter(i, 3), z + 4.0 * jitter(i, 7));
                if track.iter().any(|p| p.distance(at) < 60.0) {
                    let h = 30.0 + 15.0 * jitter(i, 11);
                    trees.push(TreeTop {
                        xz: at,
                        top_m: surface(at.x, at.y) + h,
                        crown_m: 0.3 * h,
                    });
                }
                x += 12.0;
            }
            z += 12.0;
        }
        assert!(trees.len() > 500, "{} trees", trees.len());
        let dt = 1.0 / 60.0;
        let mut state = path.at(0.0, surface);
        let mut t = 0.0f32;
        let (mut under, mut over) = (0usize, 0usize);
        while t < SCRIPT_SECS {
            t = (t + dt).min(SCRIPT_SECS);
            let tops: Vec<TreeTop> = trees
                .iter()
                .copied()
                .filter(|o| o.xz.distance(state.pos_m.xz()) <= 50.0)
                .collect();
            let (next, _) = follow_low_path(&path, state, t, dt, surface, &[], &tops);
            let p = next.pos_m;
            let crowns = canopy_floor_m(p.xz(), &tops) - CANOPY_CLEARANCE_M;
            match low_segment(t) {
                // Among the trunks, under the canopy's crowns.
                1 | 2 => {
                    assert!(p.y < crowns, "{t} s: {p} over the crowns at {crowns}");
                    under += 1;
                }
                // Over every crown once the run has eased in, and through the climb.
                3 | 4 if t >= 3.0 * SEGMENT_SECS + LOW_EASE_S + 0.5 => {
                    assert!(p.y >= crowns + 1.0, "{t} s: {p} in the crowns at {crowns}");
                    over += 1;
                }
                _ => {}
            }
            state = next;
        }
        assert!(under > 1000 && over > 1000, "{under} {over}");
        // No trees, no floor; no floor before the treetop run.
        assert_eq!(canopy_floor_m(DVec2::ZERO, &[]), f64::NEG_INFINITY);
        assert_eq!(canopy_weight(2.9 * SEGMENT_SECS), 0.0);
        assert_eq!(canopy_weight(3.0 * SEGMENT_SECS + LOW_EASE_S), 1.0);
        assert_eq!(canopy_weight(4.5 * SEGMENT_SECS), 1.0);
    }

    #[test]
    fn yaw_looks_along_the_direction() {
        for dir in [Vec2::NEG_Y, Vec2::X, Vec2::new(-1.0, 1.0).normalize()] {
            let state = FlyState {
                pos_m: bevy::math::DVec3::ZERO,
                yaw: yaw_of(dir),
                pitch: 0.0,
                ..Default::default()
            };
            let forward = state.rotation() * Vec3::NEG_Z;
            assert!(
                Vec2::new(forward.x, forward.z).abs_diff_eq(dir, 1e-5),
                "{dir}"
            );
        }
    }
}
