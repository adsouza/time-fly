//! The globe bench (`--globe-bench`, web `?globe-bench`): Plan B step 6.
//!
//! Plan B took the dive down to 400 km, so near the fly the globe now draws level-of-detail
//! patches over the 1′ tile clipmap, per-plate deep-time geometry, the era's rivers and lakes
//! and the handoff paint. This bench times that globe where it costs most. Once the globe is
//! interactive and a short settle has passed, it visits each stop ([`GLOBE_STOPS`], or the
//! `--region` one alone):
//!
//! 1. **Arrives**: sets the stop's age and holds the fly over it at the top of the ladder until
//!    the era's water and handoff paint are on the globe (at most [`ARRIVE_WAIT_SECS`]).
//! 2. **Holds** at each altitude of [`HOLD_ALTITUDES_KM`], turning in place at
//!    [`TURN_DEG_PER_S`] from north at the hold's start, so every hold at an altitude sweeps the
//!    same headings: [`HOLD_SETTLE_SECS`] for the patches and tiles to follow, then
//!    [`HOLD_SECS`] measured.
//! 3. **Probes** the [`PROBED_ALTITUDES_KM`] again with the globe's layers off in turn
//!    ([`Probe`]): without the water, without the paint, without both, without the plates'
//!    detail, with flat gap land, and as plate ids (no shading at all), so the GPU time each
//!    costs reads off the differences.
//!
//! **Summary** (one block, in the other benches' format): per hold the frame times, the GPU
//! frame time (timestamp-query, where the device has it), the patches drawn and their
//! triangles; per probe its GPU median against the hold as drawn; memory at the first frame,
//! the run's peak and at the end.
//!
//! **Gate**: each stop's frames as drawn (no probe) under M2's rule (R14, [`super::passes`]) at
//! the target frame rate. A failed stop ends the run unless `--keep-going`. GPU times and
//! memory are reported only. Natively the run exits after the summary: 0 on PASS,
//! `FAILED_RESULT_EXIT_CODE` on FAIL, as the other benches.

use bevy::math::DQuat;
use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::flight::altitudes::CLOUD_TOP_KM;
use timefly_core::flight::globe::GlobeFlight;
use timefly_core::globe::lod::GLOBE_PATCH_QUADS;

use super::region::{Screen, cycle_memory, cycle_memory_kind, emit, gate_word, pacing_for};
use super::{
    EarlyStop, bench_exit, frame_budget_ms, frame_time_stats, gpu_available, gpu_status_line,
    header_lines_titled, missed_frames, on_failure_line, passes, stopped_early_lines,
};
use crate::application::placement::FlyPlacer;
use crate::args::RegionArg;
use crate::bench::banner::{DetailQuery, MainQuery, spawn_bench_banner, write_banner};
use crate::diagnostics::SessionInfo;
use crate::diagnostics::gpu_time::{GpuBenchmarkScope, GpuFrameMeasured, GpuFrameTime};
use crate::globe::patches::{GlobePatches, PlatePatches};
use crate::globe::{GlobeDebugView, GlobeFeatures, GlobeScene};
use crate::globe_flight::{GlobeFlightSystems, GlobeLook};
use crate::scene::GlobeRenderStatus;
use crate::time::{GlobeTime, GlobeTimeWriter, TimeChangeCause, TimeChanged, nearest_stop};

/// A place the bench holds over.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct GlobeStop {
    pub name: &'static str,
    pub region: RegionArg,
}

/// The stops (Plan B step 6): the Alps at the present (relief, the 1′ tile clipmap and the
/// recent globe's patches), the Amazon at the present (the densest rivers), the Great Plains
/// at 66 Ma (deep plates, where a dive drew 843k triangles at 18 fps) and Pangaea at 250 Ma
/// (one supercontinent, many plates meeting).
pub const GLOBE_STOPS: [GlobeStop; 4] = [
    GlobeStop {
        name: "Alps",
        region: RegionArg {
            lat_deg: 46.5,
            lon_deg: 10.0,
            years: 0.0,
        },
    },
    GlobeStop {
        name: "Amazon",
        region: RegionArg {
            lat_deg: -3.5,
            lon_deg: -60.0,
            years: 0.0,
        },
    },
    GlobeStop {
        name: "Great Plains 66 Ma",
        region: RegionArg {
            lat_deg: 40.0,
            lon_deg: -100.0,
            years: 66.0e6,
        },
    },
    GlobeStop {
        name: "Pangaea 250 Ma",
        region: RegionArg {
            lat_deg: -22.0,
            lon_deg: -18.0,
            years: 250.0e6,
        },
    },
];

/// The name of a `--region` stop.
pub const CHOSEN_STOP: &str = "chosen";

/// The altitudes held (km), from where the handoff paint begins down to just above the cloud.
pub const HOLD_ALTITUDES_KM: [f64; 5] = [2_500.0, 1_500.0, 900.0, 650.0, CLOUD_TOP_KM + 20.0];
/// The altitudes held again under each probe: where deep time misses its frames (1,500 km)
/// and where the water and paint are drawn (650 km).
pub const PROBED_ALTITUDES_KM: [f64; 2] = [1_500.0, 650.0];
/// Seconds between the first interactive frame and the first stop.
pub const SETTLE_SECS: f64 = 1.0;
/// The longest a stop waits for the era's water and paint (s); then it holds without them and
/// says so.
pub const ARRIVE_WAIT_SECS: f64 = 60.0;
/// Seconds a hold settles before it is measured...
pub const HOLD_SETTLE_SECS: f64 = 1.0;
/// ...and seconds measured.
pub const HOLD_SECS: f64 = 3.0;
/// The fly turns in place this fast (degrees per second) from north at each hold's start: a
/// probe sees the same headings as the hold as drawn it is compared with (the first run's
/// probes, turned by the run's clock, compared different views).
pub const TURN_DEG_PER_S: f64 = 15.0;

/// What a hold draws: the globe as played, or with a layer turned off.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Probe {
    AsDrawn,
    NoWater,
    /// The water's lakes without its rivers.
    NoRivers,
    NoPaint,
    NoWaterOrPaint,
    /// The plates without their continuous detail (vertices and fragments).
    NoPlateDetail,
    /// Gap land shaded flat, without gap_shade's detailed relief.
    FlatGapLand,
    /// The verification view: plates in their index colours, no lighting, water or paint.
    PlateIds,
}

impl Probe {
    /// The probes run after the hold as drawn.
    pub const OFF: [Probe; 7] = [
        Probe::NoWater,
        Probe::NoRivers,
        Probe::NoPaint,
        Probe::NoWaterOrPaint,
        Probe::NoPlateDetail,
        Probe::FlatGapLand,
        Probe::PlateIds,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Probe::AsDrawn => "as drawn",
            Probe::NoWater => "without water",
            Probe::NoRivers => "without rivers (lakes kept)",
            Probe::NoPaint => "without paint",
            Probe::NoWaterOrPaint => "without water or paint",
            Probe::NoPlateDetail => "without plate detail",
            Probe::FlatGapLand => "flat gap land",
            Probe::PlateIds => "plate ids (no shading)",
        }
    }

    /// The globe's layers under this probe.
    pub fn features(self) -> GlobeFeatures {
        // The cost probes keep the water and paint, which the plate ids leave off.
        let layers = matches!(
            self,
            Probe::AsDrawn | Probe::NoRivers | Probe::NoPlateDetail | Probe::FlatGapLand
        );
        GlobeFeatures {
            water: layers || self == Probe::NoPaint,
            paint: layers || self == Probe::NoWater,
            plate_detail: self != Probe::NoPlateDetail,
            gap_relief: self != Probe::FlatGapLand,
            rivers: self != Probe::NoRivers,
        }
    }

    pub fn debug_view(self) -> bool {
        self == Probe::PlateIds
    }
}

/// One hold of the run.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Hold {
    pub stop: usize,
    pub altitude_km: f64,
    pub probe: Probe,
}

/// Every hold of a run over `stops`, in order: each stop's altitudes as drawn, top down, then
/// its [`PROBED_ALTITUDES_KM`] under each probe.
pub fn holds(stops: usize) -> Vec<Hold> {
    let mut out = Vec::new();
    for stop in 0..stops {
        for altitude_km in HOLD_ALTITUDES_KM {
            out.push(Hold {
                stop,
                altitude_km,
                probe: Probe::AsDrawn,
            });
        }
        for altitude_km in PROBED_ALTITUDES_KM {
            for probe in Probe::OFF {
                out.push(Hold {
                    stop,
                    altitude_km,
                    probe,
                });
            }
        }
    }
    out
}

/// The bench's configuration.
#[derive(Clone, Debug, PartialEq)]
pub struct GlobeBenchConfig {
    pub target_fps: u32,
    pub exit_when_done: bool,
    pub keep_going: bool,
    pub stops: Vec<GlobeStop>,
}

impl GlobeBenchConfig {
    /// Every stop of [`GLOBE_STOPS`].
    pub fn new(target_fps: u32, exit_when_done: bool) -> Self {
        GlobeBenchConfig {
            target_fps,
            exit_when_done,
            keep_going: false,
            stops: GLOBE_STOPS.to_vec(),
        }
    }

    /// The `--region` place alone.
    pub fn chosen(target_fps: u32, exit_when_done: bool, region: RegionArg) -> Self {
        GlobeBenchConfig {
            stops: vec![GlobeStop {
                name: CHOSEN_STOP,
                region,
            }],
            ..GlobeBenchConfig::new(target_fps, exit_when_done)
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
enum Stage {
    WaitingForGlobe,
    Settling { since: f64 },
    Arriving { stop: usize, since: f64 },
    Holding { hold: usize, since: f64 },
    Done,
}

/// What one hold measured.
#[derive(Clone, Debug, Default)]
struct HoldRecord {
    frames_ms: Vec<f32>,
    gpu_ms: Vec<f32>,
    /// The most patches drawn on a measured frame: the recent globe's and the plates'.
    recent_patches: usize,
    plate_patches: usize,
}

/// What one stop's arrival found.
#[derive(Copy, Clone, Debug, Default)]
struct Arrival {
    secs: f64,
    water: bool,
    paint: bool,
}

/// The bench's state and measurements.
#[derive(Resource)]
pub struct GlobeBench {
    pub config: GlobeBenchConfig,
    holds: Vec<Hold>,
    stage: Stage,
    records: Vec<HoldRecord>,
    arrivals: Vec<Option<Arrival>>,
    /// Each judged stop's verdict, in order.
    verdicts: Vec<bool>,
    memory_at_interactive: Option<u64>,
    memory_peak: Option<u64>,
    stopped: Option<EarlyStop>,
    passed: Option<bool>,
    report: Option<String>,
}

impl GlobeBench {
    pub fn new(config: GlobeBenchConfig) -> Self {
        let holds = holds(config.stops.len());
        GlobeBench {
            records: vec![HoldRecord::default(); holds.len()],
            arrivals: vec![None; config.stops.len()],
            holds,
            config,
            stage: Stage::WaitingForGlobe,
            verdicts: Vec::new(),
            memory_at_interactive: None,
            memory_peak: None,
            stopped: None,
            passed: None,
            report: None,
        }
    }

    /// The summary block, once the run has ended.
    pub fn report(&self) -> Option<&str> {
        self.report.as_deref()
    }

    /// The probe the current frame draws under.
    fn probe(&self) -> Probe {
        match self.stage {
            Stage::Holding { hold, .. } => self.holds[hold].probe,
            _ => Probe::AsDrawn,
        }
    }

    /// The frames of `stop`'s holds as drawn, in order.
    fn drawn_frames(&self, stop: usize) -> Vec<f32> {
        self.holds
            .iter()
            .zip(&self.records)
            .filter(|(h, _)| h.stop == stop && h.probe == Probe::AsDrawn)
            .flat_map(|(_, r)| r.frames_ms.iter().copied())
            .collect()
    }
}

pub struct GlobeBenchPlugin(pub GlobeBenchConfig);

impl Plugin for GlobeBenchPlugin {
    #[tracing::instrument(name = "GlobeBenchPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.insert_resource(GlobeBench::new(self.0.clone()))
            // The time writer's resources, with or without the time plugin.
            .add_message::<TimeChanged>()
            .init_resource::<GlobeTime>()
            .init_resource::<GpuBenchmarkScope>()
            .add_message::<GpuFrameMeasured>()
            .init_resource::<GlobeFeatures>()
            .init_resource::<GlobeDebugView>()
            .add_systems(Startup, spawn_globe_banner)
            .add_systems(
                Update,
                (drive_globe_bench, update_globe_banner)
                    .chain()
                    .after(GlobeFlightSystems::Step)
                    .before(GlobeFlightSystems::Apply),
            );
    }
}

fn spawn_globe_banner(mut commands: Commands) {
    spawn_bench_banner(&mut commands, "Globe bench banner");
}

/// The banner's lines for the bench's state.
fn banner_lines(bench: &GlobeBench) -> (String, Option<String>) {
    match bench.stage {
        Stage::WaitingForGlobe | Stage::Settling { .. } => {
            ("Globe bench: starting".to_string(), None)
        }
        Stage::Arriving { stop, .. } => (
            format!("Globe bench: {}", bench.config.stops[stop].name),
            Some("waiting for the era's water and paint".to_string()),
        ),
        Stage::Holding { hold, .. } => {
            let h = bench.holds[hold];
            (
                format!("Globe bench: {}", bench.config.stops[h.stop].name),
                Some(format!("{:.0} km, {}", h.altitude_km, h.probe.label())),
            )
        }
        Stage::Done => (
            match bench.passed {
                Some(true) => "Globe bench passed".to_string(),
                _ => "Globe bench failed".to_string(),
            },
            None,
        ),
    }
}

fn update_globe_banner(
    bench: Res<GlobeBench>,
    mut shown: Local<Option<(String, Option<String>)>>,
    mut main: MainQuery,
    mut detail: DetailQuery,
) {
    let lines = banner_lines(&bench);
    if shown.as_ref() == Some(&lines) {
        return;
    }
    write_banner(&lines.0, lines.1.as_deref(), &mut main, &mut detail);
    *shown = Some(lines);
}

/// The fly over `stop` at `altitude_km`, heading `turn_deg` from north (positive turns left).
pub fn held_flight(stop: &GlobeStop, altitude_km: f64, turn_deg: f64) -> GlobeFlight {
    let start = GlobeFlight::start(stop.region.lat_deg, stop.region.lon_deg);
    let turn = DQuat::from_axis_angle(start.dir, turn_deg.to_radians());
    GlobeFlight {
        altitude_km,
        heading: (turn * start.heading).normalize(),
        ..start
    }
}

/// What the bench steers.
#[derive(bevy::ecs::system::SystemParam)]
struct Controls<'w> {
    placer: FlyPlacer<'w>,
    look: ResMut<'w, GlobeLook>,
    features: ResMut<'w, GlobeFeatures>,
    debug: ResMut<'w, GlobeDebugView>,
    gpu_scope: ResMut<'w, GpuBenchmarkScope>,
    exit: MessageWriter<'w, AppExit>,
}

/// What the bench reads about the game.
#[derive(bevy::ecs::system::SystemParam)]
struct Game<'w> {
    real: Res<'w, Time<Real>>,
    status: Option<Res<'w, GlobeRenderStatus>>,
    scene: Option<Res<'w, GlobeScene>>,
    recent: Option<Res<'w, GlobePatches>>,
    plates: Option<Res<'w, PlatePatches>>,
    session: Option<Res<'w, SessionInfo>>,
    gpu: Option<Res<'w, GpuFrameTime>>,
}

fn drive_globe_bench(
    mut bench: ResMut<GlobeBench>,
    game: Game,
    mut controls: Controls,
    mut time: GlobeTimeWriter,
    display: Screen,
    mut gpu_frames: MessageReader<GpuFrameMeasured>,
) {
    let bench = &mut *bench;
    for frame in gpu_frames.read() {
        if let GpuBenchmarkScope::Globe(hold) = frame.scope
            && let Some(record) = bench.records.get_mut(hold as usize)
        {
            record.gpu_ms.push(frame.ms);
        }
    }
    *controls.gpu_scope = GpuBenchmarkScope::Unmeasured;
    if bench.stage == Stage::Done {
        return;
    }
    let now = game.real.elapsed_secs_f64();
    let frame_ms = game.real.delta_secs() * 1000.0;
    if let Some(GlobeRenderStatus::Failed(reason)) = game.status.as_deref() {
        let reason = format!("the globe failed: {reason}");
        finish(bench, &game, &display, &mut controls, Some(&reason));
        return;
    }
    if !matches!(bench.stage, Stage::WaitingForGlobe) {
        let m = cycle_memory();
        bench.memory_peak = super::max_opt(bench.memory_peak, m);
    }
    match bench.stage {
        Stage::WaitingForGlobe => {
            if matches!(
                game.status.as_deref(),
                Some(GlobeRenderStatus::Interactive { .. })
            ) {
                info!("globe bench: globe interactive, settling");
                bench.memory_at_interactive = cycle_memory();
                bench.stage = Stage::Settling { since: now };
            }
        }
        Stage::Settling { since } => {
            if now - since >= SETTLE_SECS {
                arrive(bench, 0, now, &mut time);
            }
        }
        Stage::Arriving { stop, since } => {
            let age = YearsBp(bench.config.stops[stop].region.years);
            let want = Some(nearest_stop(age));
            let scene = game.scene.as_deref();
            let water = scene.is_some_and(|s| s.water_stop() == want);
            let paint = scene.is_some_and(|s| s.paint_stop() == want);
            let waited = now - since;
            if (water && paint) || waited >= ARRIVE_WAIT_SECS {
                if !(water && paint) {
                    warn!(
                        stop = bench.config.stops[stop].name,
                        water, paint, "globe bench: holding without the era's water or paint"
                    );
                }
                bench.arrivals[stop] = Some(Arrival {
                    secs: waited,
                    water,
                    paint,
                });
                let first = bench
                    .holds
                    .iter()
                    .position(|h| h.stop == stop)
                    .unwrap_or(bench.holds.len());
                bench.stage = Stage::Holding {
                    hold: first,
                    since: now,
                };
            }
        }
        Stage::Holding { hold, since } => {
            let h = bench.holds[hold];
            let elapsed = now - since;
            let settle = HOLD_SETTLE_SECS;
            if elapsed >= settle {
                let record = &mut bench.records[hold];
                record.frames_ms.push(frame_ms);
                record.recent_patches = record
                    .recent_patches
                    .max(game.recent.as_deref().map_or(0, |p| p.selected().len()));
                record.plate_patches = record
                    .plate_patches
                    .max(game.plates.as_deref().map_or(0, |p| p.selected().len()));
            }
            if elapsed >= settle + HOLD_SECS {
                let next = hold + 1;
                let stop_done = bench.holds.get(next).is_none_or(|n| n.stop != h.stop);
                if stop_done {
                    let pass = judge_stop(bench, h.stop, &display);
                    if !pass && !bench.config.keep_going {
                        bench.stopped = Some(EarlyStop {
                            stops_run: h.stop + 1,
                            gate: "its frames as drawn fail M2's rule".to_string(),
                        });
                        finish(bench, &game, &display, &mut controls, None);
                        return;
                    }
                }
                match bench.holds.get(next) {
                    None => {
                        finish(bench, &game, &display, &mut controls, None);
                        return;
                    }
                    Some(n) if n.stop != h.stop => arrive(bench, n.stop, now, &mut time),
                    Some(_) => {
                        bench.stage = Stage::Holding {
                            hold: next,
                            since: now,
                        };
                    }
                }
            } else if elapsed >= settle {
                // This frame is measured: its GPU reading arrives a few frames later.
                *controls.gpu_scope = GpuBenchmarkScope::Globe(hold as u32);
            }
        }
        Stage::Done => {}
    }
    steer(bench, now, &mut controls);
}

/// Starts `stop`: its age, and the fly at the top of the ladder.
fn arrive(bench: &mut GlobeBench, stop: usize, now: f64, time: &mut GlobeTimeWriter) {
    let s = bench.config.stops[stop];
    info!(stop = s.name, "globe bench: arriving");
    time.set(YearsBp(s.region.years), TimeChangeCause::Bench);
    bench.stage = Stage::Arriving { stop, since: now };
}

/// Places the fly for the current stage and sets the probe's layers.
fn steer(bench: &GlobeBench, now: f64, controls: &mut Controls) {
    let probe = bench.probe();
    let features = probe.features();
    if *controls.features != features {
        *controls.features = features;
    }
    if controls.debug.0 != probe.debug_view() {
        controls.debug.0 = probe.debug_view();
    }
    let (stop, altitude_km, since) = match bench.stage {
        Stage::Arriving { stop, since } => (stop, HOLD_ALTITUDES_KM[0], since),
        Stage::Holding { hold, since } => {
            (bench.holds[hold].stop, bench.holds[hold].altitude_km, since)
        }
        _ => return,
    };
    let turn_deg = TURN_DEG_PER_S * (now - since);
    let want = held_flight(&bench.config.stops[stop], altitude_km, turn_deg);
    let at = controls.placer.globe();
    // A new stop or altitude is a placement (the speed meter skips the jump); the turn is flight.
    if at.altitude_km != want.altitude_km || at.dir != want.dir {
        *controls.placer.place_on_globe() = want;
    } else {
        *controls.placer.globe_mut() = want;
    }
    controls.look.offset_deg = 0.0;
}

/// Judges `stop`'s frames as drawn, records the verdict and returns it.
fn judge_stop(bench: &mut GlobeBench, stop: usize, display: &Screen) -> bool {
    let frames = bench.drawn_frames(stop);
    let pacing = pacing_for(&display.info(), &frames);
    let pass = passes(&frames, bench.config.target_fps, pacing);
    info!(
        stop = bench.config.stops[stop].name,
        pass, "globe bench: stop judged"
    );
    bench.verdicts.push(pass);
    pass
}

/// Ends the run: the summary, the banner and (natively, when asked) the exit.
fn finish(
    bench: &mut GlobeBench,
    game: &Game,
    display: &Screen,
    controls: &mut Controls,
    failure: Option<&str>,
) {
    let pass = failure.is_none()
        && bench.stopped.is_none()
        && bench.verdicts.len() == bench.config.stops.len()
        && bench.verdicts.iter().all(|&v| v);
    let report = report_block(bench, game, display, failure, pass);
    emit(&report);
    super::record_summary("globe_bench", &report);
    bench.report = Some(report);
    bench.passed = Some(pass);
    bench.stage = Stage::Done;
    *controls.features = GlobeFeatures::default();
    controls.debug.0 = false;
    if bench.config.exit_when_done {
        controls.exit.write(bench_exit(pass));
    }
}

/// Triangles in `patches` patches.
pub fn patch_triangles(patches: usize) -> u64 {
    patches as u64 * u64::from(GLOBE_PATCH_QUADS * GLOBE_PATCH_QUADS) * 2
}

/// A count with thousands separators.
fn grouped(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The median of `values` (0 for none).
fn median(values: &[f32]) -> f32 {
    frame_time_stats(values).median_ms
}

/// A hold as drawn: its frame times, GPU times and patches.
pub fn hold_line(
    altitude_km: f64,
    frames_ms: &[f32],
    gpu_ms: &[f32],
    gpu: bool,
    recent: usize,
    plates: usize,
) -> String {
    let f = frame_time_stats(frames_ms);
    let g = frame_time_stats(gpu_ms);
    let gpu_part = if !gpu {
        "gpu n/a".to_string()
    } else if g.frames == 0 {
        "gpu no readings".to_string()
    } else {
        format!("gpu median {:.2} / p95 {:.2} ms", g.median_ms, g.p95_ms)
    };
    format!(
        "  {altitude_km:.0} km: frames {}, median {:.2} / p95 {:.2} / worst {:.2} ms; {gpu_part}; patches {recent} recent + {plates} plate ({} triangles)",
        f.frames,
        f.median_ms,
        f.p95_ms,
        f.worst_ms,
        grouped(patch_triangles(recent + plates)),
    )
}

/// A probe's GPU median against the same altitude as drawn.
pub fn probe_line(altitude_km: f64, probe: Probe, gpu_ms: &[f32], drawn_gpu_ms: &[f32]) -> String {
    let g = median(gpu_ms);
    let d = median(drawn_gpu_ms);
    if gpu_ms.is_empty() || drawn_gpu_ms.is_empty() {
        return format!("  {altitude_km:.0} km {}: gpu no readings", probe.label());
    }
    format!(
        "  {altitude_km:.0} km {}: gpu median {g:.2} ms ({:+.2} ms, {:+.0}%)",
        probe.label(),
        g - d,
        100.0 * (g - d) / d.max(1e-3),
    )
}

fn show_bytes(v: Option<u64>) -> String {
    v.map_or("n/a".to_string(), super::mib)
}

fn report_block(
    bench: &GlobeBench,
    game: &Game,
    display: &Screen,
    failure: Option<&str>,
    pass: bool,
) -> String {
    let fps = bench.config.target_fps;
    let info = display.info();
    let gpu = gpu_available(game.gpu.as_deref());
    let mut out = header_lines_titled(
        "===== Time Fly globe bench =====",
        game.session.as_deref(),
        display.adapter.as_deref(),
    );
    if let Some(size) = info.size {
        out.push(format!("render resolution: {}x{}", size.x, size.y));
    }
    out.push(format!(
        "target: {fps} fps ({:.2} ms); holds {HOLD_SECS:.0} s after {HOLD_SETTLE_SECS:.0} s, turning {TURN_DEG_PER_S:.0} deg/s",
        frame_budget_ms(fps)
    ));
    out.push(gpu_status_line(game.gpu.as_deref()));
    out.push(on_failure_line(bench.config.keep_going));
    for (i, stop) in bench.config.stops.iter().enumerate() {
        let Some(arrival) = bench.arrivals[i] else {
            continue;
        };
        out.push(format!(
            "stop {} ({}, {} at {} years): water {}, paint {} after {:.1} s",
            stop.name,
            stop.region.lat_deg,
            stop.region.lon_deg,
            stop.region.years,
            if arrival.water { "on" } else { "missing" },
            if arrival.paint { "on" } else { "missing" },
            arrival.secs,
        ));
        let drawn = |alt: f64| {
            bench
                .holds
                .iter()
                .position(|h| h.stop == i && h.altitude_km == alt && h.probe == Probe::AsDrawn)
                .map(|k| &bench.records[k])
        };
        for (h, r) in bench.holds.iter().zip(&bench.records) {
            if h.stop != i || r.frames_ms.is_empty() {
                continue;
            }
            if h.probe == Probe::AsDrawn {
                out.push(hold_line(
                    h.altitude_km,
                    &r.frames_ms,
                    &r.gpu_ms,
                    gpu,
                    r.recent_patches,
                    r.plate_patches,
                ));
            } else if gpu {
                let base = drawn(h.altitude_km).map_or(&[][..], |d| &d.gpu_ms[..]);
                out.push(probe_line(h.altitude_km, h.probe, &r.gpu_ms, base));
            }
        }
        let frames = bench.drawn_frames(i);
        if let Some(&verdict) = bench.verdicts.get(i) {
            let s = frame_time_stats(&frames);
            let pacing = pacing_for(&info, &frames);
            out.push(format!(
                "  as drawn ({} frames, {}): median {:.2} ms, p95 {:.2} ms, missed (>{:.1} ms) {} -> {}",
                s.frames,
                super::region::pacing_name(pacing),
                s.median_ms,
                s.p95_ms,
                super::MISSED_INTERVALS * frame_budget_ms(fps),
                missed_frames(&frames, fps),
                gate_word(verdict),
            ));
        }
    }
    out.push(format!(
        "memory ({}): at first frame {}, run peak {}, at the end {}",
        cycle_memory_kind(),
        show_bytes(bench.memory_at_interactive),
        show_bytes(bench.memory_peak),
        show_bytes(cycle_memory()),
    ));
    if let Some(stop) = &bench.stopped {
        let names: Vec<String> = bench
            .config
            .stops
            .iter()
            .map(|s| s.name.to_string())
            .collect();
        out.extend(stopped_early_lines(stop, &names, None));
    }
    out.push(match failure {
        Some(reason) => format!("result: FAIL ({reason})"),
        None => format!("result: {}", gate_word(pass)),
    });
    out.push("===== end globe bench =====".to_string());
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_stop_holds_its_ladder_then_probes_its_probed_altitudes() {
        let h = holds(2);
        let per_stop = HOLD_ALTITUDES_KM.len() + PROBED_ALTITUDES_KM.len() * Probe::OFF.len();
        assert_eq!(h.len(), 2 * per_stop);
        // Top down as drawn first, then the probes.
        let first: Vec<f64> = h[..HOLD_ALTITUDES_KM.len()]
            .iter()
            .map(|h| h.altitude_km)
            .collect();
        assert_eq!(first, HOLD_ALTITUDES_KM.to_vec());
        assert!(h[..per_stop].iter().all(|h| h.stop == 0));
        assert!(h[per_stop..].iter().all(|h| h.stop == 1));
        let probed: Vec<&Hold> = h[..per_stop]
            .iter()
            .filter(|h| h.probe != Probe::AsDrawn)
            .collect();
        assert_eq!(probed.len(), PROBED_ALTITUDES_KM.len() * Probe::OFF.len());
        assert!(
            probed
                .iter()
                .all(|h| PROBED_ALTITUDES_KM.contains(&h.altitude_km))
        );
        // Each probed altitude is one the ladder holds as drawn, to compare against.
        assert!(
            PROBED_ALTITUDES_KM
                .iter()
                .all(|a| HOLD_ALTITUDES_KM.contains(a))
        );
    }

    #[test]
    fn the_lowest_hold_stays_above_the_cloud_and_the_dive() {
        let lowest = HOLD_ALTITUDES_KM.iter().copied().fold(f64::MAX, f64::min);
        assert!(lowest > CLOUD_TOP_KM);
        assert!(lowest > timefly_core::flight::altitudes::DIVE_ALTITUDE_KM);
        assert!(HOLD_ALTITUDES_KM.windows(2).all(|w| w[0] > w[1]));
    }

    #[test]
    fn probes_turn_off_what_they_name() {
        assert_eq!(Probe::AsDrawn.features(), GlobeFeatures::default());
        assert!(!Probe::NoWater.features().water && Probe::NoWater.features().paint);
        assert!(Probe::NoPaint.features().water && !Probe::NoPaint.features().paint);
        let bare = Probe::NoWaterOrPaint.features();
        assert!(!bare.water && !bare.paint);
        assert!(bare.plate_detail && bare.gap_relief);
        let flat = Probe::NoPlateDetail.features();
        assert!(!flat.plate_detail && flat.water && flat.paint && flat.gap_relief);
        let gap = Probe::FlatGapLand.features();
        assert!(!gap.gap_relief && gap.water && gap.paint && gap.plate_detail);
        let lakes = Probe::NoRivers.features();
        assert!(!lakes.rivers && lakes.water && lakes.paint && lakes.gap_relief);
        assert_eq!(lakes.probe_bits(), crate::globe::material::PROBE_NO_RIVERS);
        assert!(Probe::PlateIds.debug_view() && !Probe::AsDrawn.debug_view());
    }

    #[test]
    fn a_held_fly_sits_over_its_stop_and_turns_about_its_up() {
        let stop = GLOBE_STOPS[0];
        let start = GlobeFlight::start(stop.region.lat_deg, stop.region.lon_deg);
        let f = held_flight(&stop, 900.0, 90.0);
        assert_eq!(f.altitude_km, 900.0);
        assert!((f.dir - start.dir).length() < 1e-12);
        // A quarter turn: perpendicular to north, still tangent.
        assert!(f.heading.dot(start.heading).abs() < 1e-9);
        assert!(f.heading.dot(f.dir).abs() < 1e-9);
        assert!((f.heading.length() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn report_lines_name_patches_triangles_and_probe_differences() {
        assert_eq!(patch_triangles(412), 843_776);
        let line = hold_line(
            520.0,
            &[10.0, 12.0, 14.0],
            &[8.0, 9.0, 10.0],
            true,
            100,
            312,
        );
        assert!(
            line.starts_with("  520 km: frames 3, median 12.00"),
            "{line}"
        );
        assert!(line.contains("gpu median 9.00"), "{line}");
        assert!(
            line.contains("100 recent + 312 plate (843,776 triangles)"),
            "{line}"
        );
        let no_gpu = hold_line(520.0, &[10.0], &[], false, 1, 0);
        assert!(no_gpu.contains("gpu n/a"), "{no_gpu}");
        let p = probe_line(520.0, Probe::NoWater, &[6.0, 6.0, 6.0], &[8.0, 9.0, 10.0]);
        assert_eq!(
            p,
            "  520 km without water: gpu median 6.00 ms (-3.00 ms, -33%)"
        );
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1_000), "1,000");
        assert_eq!(grouped(12_345_678), "12,345,678");
    }
}
