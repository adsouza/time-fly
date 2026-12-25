//! The region benchmark (`--region-bench`, web `?region-bench`): M2 design §8.
//!
//! Once the globe is interactive (on the web its shaders compile first, so a region never
//! starts under a stalled render probe) and a short settle has passed, it enters each of the
//! [`BENCH_REGIONS`] in turn, as the launch argument does: it sets the globe's time to the
//! region's age and sends [`RegionRequested`]. Navigation fades in; once the player is flying
//! and a settle has passed at the start pose, the bench drives [`FlyState`] along the region's
//! scripted path ([`BenchPath`], [`SCRIPT_SECS`] of flight), then writes [`RegionLeaveRequested`] and
//! waits on the globe. A region marked `pan_from_previous` is reached by an 8 s globe pan
//! from the one before ([`pan_globe`]). It then re-enters [`CYCLE_REGION`] [`MEMORY_CYCLES`]
//! times, sampling memory on the globe after each leave.
//!
//! **Blocks.** One per region, in the scrub bench's format: frame statistics under the R14 rule
//! (M1 ruling R14, see [`super::passes`]), generation milliseconds ([`generation_ms`]: without
//! the wait for the era's continental pass, which gets its own line), tiles and bytes fetched,
//! the load window, memory, the bake revision and the flight's GPU frame times (reported only;
//! [`gpu_frame_line`]). Then a summary block with the gates:
//!
//! - **Frame rate** (R14), per region.
//! - **First-region worst frame** (ruling R11): no frame from the first request to the first
//!   path frame may exceed [`FIRST_REGION_FRAME_LIMIT_MS`]. That window holds the one-time
//!   tile manifest and overview loads, the first terrain pipelines and the entering fade. The
//!   gate applies in Chrome WebGPU, where the overview decodes on the main thread; natively the
//!   number is reported and does not decide the result.
//! - **Warm generation**, over the memory cycles' re-entries: at most
//!   [`NATIVE_GEN_TARGET_MS`] natively, [`WEB_GEN_TARGET_MS`] on the web.
//! - **First-entry generation** on the web ([`first_entry_gate`]): every region's first entry
//!   (cold tiles, the Aegean's deep coastal generation included) within [`WEB_GEN_TARGET_MS`];
//!   a region over it fails. Natively the numbers are reported only.
//! - **Memory cycles**: after each leave the memory returns within
//!   [`CYCLE_MEMORY_TOLERANCE`] of the first cycle's. Natively the process footprint; on the web
//!   the wasm linear memory (it only grows, so the check is that it stops growing).
//!
//! The summary also reports each continental pass that finished during the run ([`pass_lines`]:
//! wall and CPU time against 1,000 ms natively and 5,000 ms on the web, reported only) and how
//! frames were timed on the GPU ([`gpu_status_line`]).
//!
//! **Stopping early.** A stop is a region, or the globe pan before a panned one. A region that
//! fails a gate decided within it (its gated R14 flight, its pan, its first-entry generation and
//! R11 on the web, or a region that fails to load or is left early) ends the run after its block:
//! the summary names the stops run, the failed gate and the stops skipped (the memory cycles
//! with them). Warm generation and the memory cycles are judged at the end. `--keep-going` flies
//! every stop.
//!
//! On native the run exits after the summary: 0 on PASS, [`FAILED_RESULT_EXIT_CODE`] on FAIL
//! (a result, not a crash). The web logs each block to the console as one message.
//!
//! [`FAILED_RESULT_EXIT_CODE`]: crate::diagnostics::session::FAILED_RESULT_EXIT_CODE

pub mod banner;
pub mod path;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::window::{Monitor, PresentMode, PrimaryMonitor, PrimaryWindow};
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{RenderDir, geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use timefly_core::terrain::{blended_height_m, blended_surface_m};

use super::{
    EarlyStop, MAX_MISSED_SHARE, MEDIAN_TOLERANCE, MISSED_INTERVALS, Pacing, STALL_BUDGETS,
    bench_exit, frame_budget_ms, frame_time_stats, gpu_available, gpu_frame_line, gpu_status_line,
    header_lines_titled, memory, mib, missed_frames, on_failure_line, pacing, pass_lines, passes,
    stall_count, stopped_early_lines,
};
use crate::application::placement::FlyPlacer;
use crate::args::RegionArg;
use crate::data::GlobeData;
use crate::diagnostics::SessionInfo;
use crate::diagnostics::gpu_time::{GpuBenchmarkScope, GpuFrameMeasured, GpuFrameTime};
use crate::fly_camera::{FlySystems, flight_surface_m};
use crate::globe_flight::GlobeFlightSystems;
use crate::hydro::HydroPassFinished;
use crate::navigation::{HoldWaterRefresh, NavPhase, Navigation, NavigationSystems};
use crate::plants::{PlantMaterial, PlantSettings, PlantTiles, PlantsChanged};
use crate::region::launch::launch_request;
use crate::region::{
    ActiveRegion, RegionGenerated, RegionLeaveRequested, RegionRequested, RegionState,
    RegionSystems,
};
use crate::scatter::{ScatterMaterial, ScatterPoolStats};
use crate::scene::GlobeRenderStatus;
use crate::scene::PlantTier;
use crate::scene::RegionCamera;
use crate::scene::obstacles::{NearObstacles, NearTreeTops};
use crate::terrain::{NoiseQuality, NoiseTally, RenderScale, ScaleTally, TerrainOptions};
use crate::time::{GlobeTime, GlobeTimeWriter, TimeChangeCause, TimeChanged};
use crate::voxel::RockStats;
pub use path::{BenchPath, Coast, LowPath, PathKind, SCRIPT_SECS, Segment};
use timefly_core::flight::altitudes::GLOBE_MAX_ALTITUDE_KM;
use timefly_core::flight::globe::GlobeFlight;
use timefly_core::terrain::LodSettings;
use timefly_core::vegetation::kinds::SizeClass;

/// A bench region: a name and the launch argument that enters it. With `pan_from_previous`,
/// the bench reaches it from the previous region by a globe pan ([`pan_globe`]) instead of
/// entering it from where the globe was left.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BenchRegion {
    pub name: &'static str,
    pub arg: RegionArg,
    pub pan_from_previous: bool,
    /// Whether the region's flight frames gate the run. An ungated region's flight verdict is
    /// still computed and printed, marked reported only.
    pub flight_gated: bool,
}

/// Seconds the globe pan between two bench regions takes (eased at both ends).
pub const PAN_SECS: f64 = 8.0;
/// The fly's altitude during the globe pan: the top of globe flight, whose view (the whole disc
/// under the fly) is the nearest to M1's orbit pan (Task 4 fix round 1).
pub const PAN_ALTITUDE_KM: f64 = GLOBE_MAX_ALTITUDE_KM;

/// The globe's fly `t_s` seconds into a pan from `from` to `to` (lat, lon in degrees) at
/// `altitude_km`: along the great circle, eased in and out over [`PAN_SECS`], heading along it.
pub fn pan_globe(from: (f64, f64), to: (f64, f64), altitude_km: f64, t_s: f64) -> GlobeFlight {
    let dir = |(lat, lon): (f64, f64)| geo_to_render(latlon_to_geo(lat, lon)).0.normalize();
    let (a, b) = (dir(from), dir(to));
    let u = (t_s / PAN_SECS).clamp(0.0, 1.0);
    let s = u * u * (3.0 - 2.0 * u);
    let angle = a.dot(b).clamp(-1.0, 1.0).acos();
    let p = if angle < 1e-12 {
        a
    } else {
        (a * ((1.0 - s) * angle).sin() + b * (s * angle).sin()) / angle.sin()
    };
    let p = p.normalize();
    let (lat, lon) = geo_to_latlon(render_to_geo(RenderDir(p)));
    let start = GlobeFlight::start(lat, lon);
    // Along the arc: the great circle's normal crossed with the position.
    let heading = a
        .cross(b)
        .try_normalize()
        .map_or(start.heading, |n| n.cross(p).normalize());
    GlobeFlight {
        dir: p,
        heading,
        altitude_km,
    }
}

/// The bench regions, in order (M2 design §8; owner decisions, rulings R24–R26):
/// - **Pangaea interior** (era frame, 250 Ma): inland hot desert, no tiles. First, so it holds
///   R11's first-region window (overview load and first pipelines; no tile fetch).
/// - **Red Sea** (0 ka, the Sudanese coast): a present-day coast at sea level 0 and Köppen BWh
///   desert (ruling R30).
/// - **Himalayas** (0 ka, Everest's area): the highest relief; the memory cycles' region
///   ([`CYCLE_REGION`]).
/// - **Indus tributaries** (0 ka, the Jhelum and the Chenab leaving the mountains; rivers and
///   lakes Task 10): rivers drawn over the region, and a rapids region (boulders).
/// - **Sundaland** (21 ka): the exposed tropical shelf and its 21 ka coast.
/// - **Japan** (era frame, 1 Ma): mountains and both coasts, the close-coast case.
/// - **Beringia** (21 ka): land below today's sea level and its 21 ka coast.
/// - a globe pan to the **Rockies ice margin** (21 ka): ice edge and the glacial snowline.
/// - **Panama** (era frame, 3 Ma): the closing isthmus where plate pieces meet.
/// - **Indus at Mohenjo-daro, Mature Harappan** (2260 BCE, M5 Task 15): the Indus, its boats and
///   the Harappan settlements, Mohenjo-daro's 7,200 buildings at the centre. Flight-gated.
/// - **Harappa on the Ravi, Mature Harappan** (2260 BCE): the second city and its river,
///   reported only (the plan gates the Mohenjo-daro region alone).
/// - **New Orleans harbour, 1929** (M5 Task 21, ruling R47): the harbour pose, the Mississippi's
///   steamboats on 364 km of drawn river and 88 boats moored at 34 tiles' villages and towns.
///   Reported only.
/// - **Strait of Dover** (today, M5 Task 21): the open-sea route, the container ships, the
///   Dover-Calais ferries and the North Sea cargo lane through the strait. Reported only.
pub const BENCH_REGIONS: [BenchRegion; 13] = [
    BenchRegion {
        name: "Pangaea interior",
        arg: RegionArg {
            lat_deg: -22.0,
            lon_deg: -18.0,
            years: 250.0e6,
        },
        pan_from_previous: false,
        flight_gated: false,
    },
    BenchRegion {
        name: "Red Sea",
        arg: RegionArg {
            lat_deg: 20.0,
            lon_deg: 37.5,
            years: 0.0,
        },
        pan_from_previous: false,
        flight_gated: false,
    },
    BenchRegion {
        name: "Himalayas",
        arg: RegionArg {
            lat_deg: 28.0,
            lon_deg: 86.9,
            years: 0.0,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
    BenchRegion {
        name: "Indus tributaries",
        arg: RegionArg {
            lat_deg: 32.5,
            lon_deg: 74.5,
            years: 0.0,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
    BenchRegion {
        name: "Sundaland",
        arg: RegionArg {
            lat_deg: 5.0,
            lon_deg: 107.0,
            years: 21_000.0,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
    BenchRegion {
        name: "Japan",
        arg: RegionArg {
            lat_deg: 36.0,
            lon_deg: 138.5,
            years: 1.0e6,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
    BenchRegion {
        name: "Beringia",
        arg: RegionArg {
            lat_deg: 62.0,
            lon_deg: -175.0,
            years: 21_000.0,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
    BenchRegion {
        name: "Rockies ice margin",
        arg: RegionArg {
            lat_deg: 48.5,
            lon_deg: -113.5,
            years: 21_000.0,
        },
        pan_from_previous: true,
        flight_gated: true,
    },
    BenchRegion {
        name: "Panama",
        arg: RegionArg {
            lat_deg: 9.0,
            lon_deg: -79.5,
            years: 3.0e6,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
    BenchRegion {
        name: "Indus at Mohenjo-daro, Mature Harappan",
        arg: RegionArg {
            lat_deg: 27.33,
            lon_deg: 68.14,
            years: 4_285.0,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
    BenchRegion {
        name: "Harappa on the Ravi, Mature Harappan",
        arg: RegionArg {
            lat_deg: 30.63,
            lon_deg: 72.86,
            years: 4_285.0,
        },
        pan_from_previous: false,
        flight_gated: false,
    },
    BenchRegion {
        name: "New Orleans harbour, 1929",
        arg: RegionArg {
            lat_deg: 29.95,
            lon_deg: -90.07,
            years: 97.0,
        },
        pan_from_previous: false,
        flight_gated: false,
    },
    BenchRegion {
        name: "Strait of Dover",
        arg: RegionArg {
            lat_deg: 51.0,
            lon_deg: 1.4,
            years: 0.0,
        },
        pan_from_previous: false,
        flight_gated: false,
    },
];

/// The low-flight bench's regions (`--low-flight-bench`, M4 Task 13), every flight gated but
/// M5 Task 21's two:
/// - **Boreal Finland** (0 ka): dense conifer forest and lakes; the memory cycles' region
///   ([`LOW_CYCLE_REGION`]).
/// - **Amazon** (0 ka): the densest trees, rainforest.
/// - **Sonoran** (0 ka): hot desert, cacti and the densest boulder fields.
/// - **Alps scree** (0 ka): alpine ground, scree and boulders on steep slopes.
/// - **Carboniferous swamp** (310 Ma, era frame): Task 9's coal-swamp point (the plan's 40° N
///   83° W was open ocean then; ruling R9-3 moved it to land at −13°, −48°).
/// - **Ice-age Europe** (21 ka): the climate biome's glacial steppe and tundra (Task 4).
/// - **Village near Mohenjo-daro** (2260 BCE, M5 Task 15): the skim and the 5 m weave pass
///   through a 58-house lattice village 6 km west of Mohenjo-daro (27.33598° N, 68.07729° E).
///   The low path runs north from the centre and is about 4 km out at the weave
///   ([`LowPath`]), so the region is centred 3.95 km south of the village.
/// - **Mohenjo-daro town** (2260 BCE): the same through the densest documented town in reach,
///   Mohenjo-daro (240 ha, 7,200 buildings).
/// - **Ganges town near Patna** (today, M5 Task 18): the densest town pose worldwide, the
///   town pose for the budgets: a 237-building market town at 25.72242° N, 85.09301° E with
///   5,080 buildings within 2 km (the Ganges plain, Dhaka, the Nile delta, Kanto, Java, the
///   Netherlands, Sichuan, Henan and Kerala compared). The region is centred 3.95 km south of
///   it, as Mohenjo-daro's is.
/// - **New Orleans harbour, 1929** and **Strait of Dover** (M5 Task 21, ruling R47): the harbour
///   pose and the open-sea route at creature scale, reported only. New Orleans is centred
///   3.95 km south of the riverfront at 29.95° N, so the skim and the weave cross the
///   Mississippi and its moorings.
/// - **Fuji crater** and **Crater Lake** (today) test a vertical descent into a small
///   summit crater and a low pass over a caldera lake.
///
/// The Indus poses come from `tests/region_loading.rs`'s `indus_bench_poses`, the Ganges one from
/// its `dense_town_poses`, on the real data.
pub const LOW_FLIGHT_REGIONS: [BenchRegion; 13] = [
    BenchRegion {
        name: "Boreal Finland",
        arg: RegionArg {
            lat_deg: 62.0,
            lon_deg: 27.0,
            years: 0.0,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
    BenchRegion {
        name: "Amazon",
        arg: RegionArg {
            lat_deg: -3.5,
            lon_deg: -62.0,
            years: 0.0,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
    BenchRegion {
        name: "Sonoran",
        arg: RegionArg {
            lat_deg: 32.0,
            lon_deg: -112.5,
            years: 0.0,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
    BenchRegion {
        name: "Alps scree",
        arg: RegionArg {
            lat_deg: 46.5,
            lon_deg: 8.0,
            years: 0.0,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
    BenchRegion {
        name: "Carboniferous swamp",
        arg: RegionArg {
            lat_deg: -13.0,
            lon_deg: -48.0,
            years: 310.0e6,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
    BenchRegion {
        name: "Ice-age Europe",
        arg: RegionArg {
            lat_deg: 50.0,
            lon_deg: 15.0,
            years: 21_000.0,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
    BenchRegion {
        name: "Village near Mohenjo-daro",
        arg: RegionArg {
            lat_deg: 27.30046,
            lon_deg: 68.07729,
            years: 4_285.0,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
    BenchRegion {
        name: "Mohenjo-daro town",
        arg: RegionArg {
            lat_deg: 27.29365,
            lon_deg: 68.13889,
            years: 4_285.0,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
    BenchRegion {
        name: "Ganges town near Patna",
        arg: RegionArg {
            lat_deg: 25.68683,
            lon_deg: 85.09301,
            years: 0.0,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
    BenchRegion {
        name: "New Orleans harbour, 1929",
        arg: RegionArg {
            lat_deg: 29.91442,
            lon_deg: -90.07,
            years: 97.0,
        },
        pan_from_previous: false,
        flight_gated: false,
    },
    BenchRegion {
        name: "Strait of Dover",
        arg: RegionArg {
            lat_deg: 51.0,
            lon_deg: 1.4,
            years: 0.0,
        },
        pan_from_previous: false,
        flight_gated: false,
    },
    BenchRegion {
        name: "Fuji crater",
        arg: RegionArg {
            lat_deg: 35.361,
            lon_deg: 138.728,
            years: 0.,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
    BenchRegion {
        name: "Crater Lake",
        arg: RegionArg {
            lat_deg: 42.942,
            lon_deg: -122.107,
            years: 0.,
        },
        pan_from_previous: false,
        flight_gated: true,
    },
];

/// The region the low-flight bench's memory cycles and warm-generation gate re-enter: its
/// first, a dense forest, so each cycle places (and must free) its trees.
pub const LOW_CYCLE_REGION: &str = "Boreal Finland";

/// The region the memory cycles and the warm-generation gate re-enter (owner decision, R26):
/// it fetches tiles, so re-entries exercise the tile cache's eviction and refetch.
pub const CYCLE_REGION: &str = "Himalayas";

/// [`CYCLE_REGION`]'s index in `regions`, if it is there (a single-region run has none).
pub fn cycle_region(regions: &[BenchRegion]) -> Option<usize> {
    cycle_region_named(regions, CYCLE_REGION)
}

/// The index of the region called `name` in `regions`, if it is there.
fn cycle_region_named(regions: &[BenchRegion], name: &str) -> Option<usize> {
    regions.iter().position(|r| r.name == name)
}

/// The region a bench flying `path` re-enters for its memory cycles: [`CYCLE_REGION`] for the
/// region bench, [`LOW_CYCLE_REGION`] for the low-flight bench.
pub fn cycle_region_name(path: PathKind) -> &'static str {
    match path {
        PathKind::High => CYCLE_REGION,
        PathKind::Low => LOW_CYCLE_REGION,
    }
}

/// Bench stops: the regions plus the globe pans before panned regions.
pub fn stop_count(regions: &[BenchRegion]) -> usize {
    regions.len() + regions.iter().filter(|r| r.pan_from_previous).count()
}

/// The stops' names, in order ([`stop_count`] of them): each region, after the globe pan into
/// it if it has one (`globe pan Beringia -> Rockies ice margin`).
pub fn stop_names(regions: &[BenchRegion]) -> Vec<String> {
    let mut names = Vec::with_capacity(stop_count(regions));
    for (i, r) in regions.iter().enumerate() {
        if r.pan_from_previous {
            let from = regions[i.saturating_sub(1)].name;
            names.push(format!("globe pan {from} -> {}", r.name));
        }
        names.push(r.name.to_string());
    }
    names
}

/// The name a single-region run gives the region it was asked to bench.
pub const CHOSEN_REGION: &str = "Chosen region";

/// Enter/leave cycles after the regions, re-entering the first region.
pub const MEMORY_CYCLES: u32 = 10;
/// After each leave, memory stays within this share above the first cycle's.
pub const CYCLE_MEMORY_TOLERANCE: f64 = 0.10;
/// Ruling R11: the longest frame allowed while the first region loads.
pub const FIRST_REGION_FRAME_LIMIT_MS: f32 = 250.0;
/// Warm generation targets (spec §15).
pub const NATIVE_GEN_TARGET_MS: u32 = 3_000;
pub const WEB_GEN_TARGET_MS: u32 = 8_000;
/// Seconds on the globe before the first region, and at a region's start pose before its path.
pub const SETTLE_SECS: f64 = 1.0;
/// Seconds on the globe after a leave, before memory is sampled and the next region starts.
pub const LEAVE_SETTLE_SECS: f64 = 1.5;
/// A region that is not flying this long after its request fails.
pub const REGION_TIMEOUT_SECS: f64 = 180.0;

/// The bench's settings. Tests shorten the path and the cycles.
#[derive(Clone, Debug, PartialEq)]
pub struct RegionBenchConfig {
    pub target_fps: u32,
    pub exit_when_done: bool,
    /// Real seconds the [`SCRIPT_SECS`] path takes.
    pub path_secs: f32,
    pub cycles: u32,
    pub timeout_secs: f64,
    /// The regions to fly, in order: [`BENCH_REGIONS`] for the full bench, or one
    /// [`CHOSEN_REGION`] for `--region-bench --region=…`.
    pub regions: Vec<BenchRegion>,
    /// `--keep-going`: run every stop even after a gate has failed.
    pub keep_going: bool,
    /// The path flown in each region: the region bench's high path or the low-flight bench's.
    pub path: PathKind,
}

impl RegionBenchConfig {
    pub fn new(target_fps: u32, exit_when_done: bool) -> Self {
        RegionBenchConfig {
            target_fps,
            exit_when_done,
            path_secs: SCRIPT_SECS,
            cycles: MEMORY_CYCLES,
            timeout_secs: REGION_TIMEOUT_SECS,
            regions: BENCH_REGIONS.to_vec(),
            keep_going: false,
            path: PathKind::High,
        }
    }

    /// The low-flight bench (`--low-flight-bench`, M4 Task 13): the low path in each of the
    /// [`LOW_FLIGHT_REGIONS`], then the memory cycles over [`LOW_CYCLE_REGION`].
    pub fn low_flight(target_fps: u32, exit_when_done: bool) -> Self {
        RegionBenchConfig {
            regions: LOW_FLIGHT_REGIONS.to_vec(),
            path: PathKind::Low,
            ..RegionBenchConfig::new(target_fps, exit_when_done)
        }
    }

    /// The low-flight bench over one region (`--low-flight-bench --region=…`).
    pub fn low_flight_single(target_fps: u32, exit_when_done: bool, arg: RegionArg) -> Self {
        RegionBenchConfig {
            path: PathKind::Low,
            ..RegionBenchConfig::single(target_fps, exit_when_done, arg)
        }
    }

    /// The bench over one region (`--region-bench --region=…`): its flight only, with no globe
    /// pan and no memory cycles. The region is the first, so R11 applies to it.
    pub fn single(target_fps: u32, exit_when_done: bool, arg: RegionArg) -> Self {
        RegionBenchConfig {
            cycles: 0,
            regions: vec![BenchRegion {
                name: CHOSEN_REGION,
                arg,
                pan_from_previous: false,
                flight_gated: true,
            }],
            ..RegionBenchConfig::new(target_fps, exit_when_done)
        }
    }

    /// The region a single-region run benches, if this is one.
    pub fn single_region(&self) -> Option<RegionArg> {
        match self.regions.as_slice() {
            [only] if only.name == CHOSEN_REGION => Some(only.arg),
            _ => None,
        }
    }
}

/// `dunes: on` or `dunes: off` (`--no-dunes`), so a run with the dunes off is never read as one
/// with them on.
pub fn dunes_line(dunes: bool) -> String {
    format!("dunes: {}", if dunes { "on" } else { "off" })
}

/// `noise: adaptive`, `noise: full (pinned)`, `noise: simple (pinned)` (`--noise=`) or
/// `noise: pinned at 0.37` (a bug-shot repro), so a timed run is never read as the other state.
pub fn noise_line(quality: &NoiseQuality) -> String {
    format!("noise: {}", quality.label())
}

/// The per-region line over the flight frames: how much of the flight the terrain noise was
/// simplified (reduction above zero), the mean reduction and the number of switches.
pub fn noise_flight_line(tally: &NoiseTally) -> String {
    format!(
        "  noise simplification: on for {:.0}% of flight frames, mean {:.2}, {} switches",
        tally.simplified_percent(),
        tally.mean_reduction(),
        tally.switches()
    )
}

/// `render scale: dynamic` or `render scale: pinned at 0.75` (`--render-scale=`, a bug-shot
/// repro), so a timed run is never read as the other state (M4 Task 13d).
pub fn render_scale_line(scale: &RenderScale) -> String {
    format!("render scale: {}", scale.label())
}

/// The per-region line over the flight frames: the render scale's lowest, median and highest
/// value and its switches.
pub fn scale_flight_line(tally: &ScaleTally) -> String {
    format!("  render scale over flight frames: {}", tally.summary())
}

/// Inserts `line` right after the header's `system spans:` line (the last-inserted line of
/// several comes first).
pub(crate) fn insert_after_spans(out: &mut Vec<String>, line: String) {
    let at = out
        .iter()
        .position(|l| l.starts_with("system spans: "))
        .map_or(out.len(), |i| i + 1);
    out.insert(at, line);
}

/// Puts [`dunes_line`], then [`noise_line`], right after the header's `system spans:` line.
fn push_dunes_line(out: &mut Vec<String>, game: &Game) {
    let dunes = game.options.as_deref().is_none_or(|o| o.dunes);
    let noise = game.noise.as_deref().cloned().unwrap_or_default();
    let scale = game.scale.as_deref().cloned().unwrap_or_default();
    insert_settings_lines(out, dunes, &noise, &scale);
}

/// The run-settings header lines, `dunes:`, `noise:` then `render scale:`, right after
/// `system spans:`; the region and journey benches' blocks all use it.
pub(crate) fn insert_settings_lines(
    out: &mut Vec<String>,
    dunes: bool,
    noise: &NoiseQuality,
    scale: &RenderScale,
) {
    insert_after_spans(out, render_scale_line(scale));
    insert_after_spans(out, noise_line(noise));
    insert_after_spans(out, dunes_line(dunes));
}

/// The summary's line naming what was benched: `regions: all 11` or
/// `regions: single (LAT, LON at AGE years)`.
pub fn regions_line(config: &RegionBenchConfig) -> String {
    let low = config.path == PathKind::Low;
    match config.single_region() {
        Some(a) => format!(
            "regions: single ({}, {} at {} years){}",
            a.lat_deg,
            a.lon_deg,
            a.years,
            if low { ", low-flight" } else { "" }
        ),
        None if !low && config.regions.as_slice() == BENCH_REGIONS => {
            format!("regions: all {}", BENCH_REGIONS.len())
        }
        None if low && config.regions.as_slice() == LOW_FLIGHT_REGIONS => {
            format!("regions: all {} (low-flight)", LOW_FLIGHT_REGIONS.len())
        }
        None => format!(
            "regions: {} chosen{}",
            config.regions.len(),
            if low { ", low-flight" } else { "" }
        ),
    }
}

pub struct RegionBenchPlugin(pub RegionBenchConfig);

impl Plugin for RegionBenchPlugin {
    #[tracing::instrument(name = "RegionBenchPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        // The time writer's resources, so the bench sets each region's age with or without
        // the time plugin (`init_resource` keeps a time the app already has).
        app.add_message::<TimeChanged>()
            .init_resource::<GlobeTime>()
            .insert_resource(RegionBench::new(self.0.clone()))
            .init_resource::<HoldWaterRefresh>()
            .add_systems(
                Update,
                release_water_hold.run_if(resource_exists::<HoldWaterRefresh>),
            )
            .add_systems(
                Startup,
                |tiles: Option<ResMut<PlantTiles>>, rock: Option<ResMut<RockStats>>| {
                    if let Some(mut tiles) = tiles {
                        tiles.record_placement_times();
                    }
                    if let Some(mut rock) = rock {
                        rock.measure = true;
                    }
                },
            )
            // The low path sweeps its own obstacles and advances the bounce in fly().
            .configure_sets(
                Update,
                FlySystems::Step.run_if(|bench: Res<RegionBench>| {
                    !(bench.low.is_some() && matches!(bench.stage, Stage::Flying { .. }))
                }),
            )
            // Read whether or not the pass and the GPU timer run in this app.
            .add_message::<HydroPassFinished>()
            .add_message::<PlantsChanged>()
            .init_resource::<GpuBenchmarkScope>()
            .add_message::<GpuFrameMeasured>()
            .add_systems(Startup, banner::spawn_banner)
            .add_systems(
                Update,
                (
                    drive_region_bench
                        .after(RegionSystems)
                        .after(NavigationSystems)
                        .after(FlySystems::Step)
                        .before(FlySystems::Apply)
                        .after(GlobeFlightSystems::Step)
                        .before(GlobeFlightSystems::Apply),
                    banner::update_banner.after(drive_region_bench),
                ),
            );
    }
}

/// What follows a leave.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Next {
    Region(usize),
    Cycle(u32),
    Summary,
}

/// Where the run is. Times are `Time<Real>` seconds.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Stage {
    WaitingForGlobe,
    Settling {
        since: f64,
    },
    /// A bench region was requested; waiting until the player flies (the load window).
    Loading {
        region: usize,
        since: f64,
        started: bool,
    },
    /// At the start pose, settling (still the load window).
    Poised {
        region: usize,
        since: f64,
    },
    Flying {
        region: usize,
        since: f64,
    },
    /// Panning the globe from the previous region toward `region` ([`pan_globe`]), then
    /// entering it.
    Panning {
        region: usize,
        since: f64,
        from: (f64, f64),
    },
    /// [`RegionLeaveRequested`] was written; waiting for the globe. `cycle` is the cycle that left.
    Leaving {
        next: Next,
        cycle: Option<u32>,
        since: f64,
    },
    Resting {
        next: Next,
        cycle: Option<u32>,
        since: f64,
    },
    CycleLoading {
        cycle: u32,
        since: f64,
        started: bool,
    },
    CyclePoised {
        cycle: u32,
        since: f64,
    },
    Done,
}

/// One bench region's measurements.
#[derive(Clone, Debug, Default)]
struct RegionRun {
    requested_at: f64,
    /// Frames from the request to the first path frame.
    load_ms: Vec<f32>,
    load_secs: Option<f64>,
    generated: Option<RegionGenerated>,
    path: Option<BenchPath>,
    flight_ms: Vec<f32>,
    /// The terrain noise simplification over the flight frames.
    noise: NoiseTally,
    /// The render scale over the flight frames.
    scale: ScaleTally,
    /// GPU frame times read while flying the path (each arrives a few frames late).
    gpu_ms: Vec<f32>,
    segment_ms: [Vec<f32>; 5],
    /// The globe pan that led here, if any.
    pan_ms: Vec<f32>,
    memory_before: Option<u64>,
    memory_peak: Option<u64>,
    failure: Option<String>,
    /// The flight's own verdict (whether or not it gates the region).
    flight_pass: Option<bool>,
    pass: bool,
    /// The gates the region failed, as the summary's `stopped early` line names them (R11 on the
    /// web included for the first region): any ends the run unless `--keep-going`.
    failed_gates: Vec<String>,
    /// The plants while flying the path.
    plants: PlantRun,
    /// The low path: bounces off trunks, boulders and buildings, and the lowest height above the flight
    /// surface the fly was at.
    bumps: u32,
    lowest_agl_m: Option<f64>,
}

/// What the plants did while a region's path was flown (M4 Task 13; reported, not gated).
#[derive(Clone, Debug, Default)]
struct PlantRun {
    /// Whether the app streams plants at all.
    streamed: bool,
    tiles_peak: usize,
    drawn_peak: [usize; 4],
    caps_hit: [bool; 4],
    /// Each flight frame's main-thread placement ([`PlantTiles::place_ms`]) and whole
    /// streaming ([`PlantTiles::stream_ms`]) times, and the last frame's pool writes (plants'
    /// and boulders' [`ScatterPoolStats`]), ms.
    place_ms: Vec<f32>,
    stream_ms: Vec<f32>,
    pool_ms: Vec<f32>,
    /// The most slots the pools wrote in one frame, and that frame's time (ms).
    slots_peak: usize,
    slots_peak_frame_ms: f32,
    /// [`PlantsChanged`] during the path: how many, the first's time into the path (s) and the
    /// last.
    settles: u32,
    first_settle_s: Option<f64>,
    last_settle: Option<PlantsChanged>,
    /// Each class's tile placement times (ms), read at the path's end.
    tile_ms: [Vec<f32>; 4],
    /// The rock on top (voxel tier) while the path was flown.
    rock: RockRun,
}

/// What the rock streaming did while a region's path was flown (voxel tier Task 5; reported,
/// not gated): its peaks, each flight frame's streaming time and each feature's meshing time.
#[derive(Clone, Debug, Default)]
struct RockRun {
    streamed: bool,
    tiles_peak: usize,
    features_peak: usize,
    triangles_peak: usize,
    stream_ms: Vec<f32>,
    mesh_ms: Vec<f32>,
}

/// One enter/leave cycle.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
struct CycleRun {
    generation_ms: Option<u32>,
    in_region: Option<u64>,
    on_globe: Option<u64>,
    failed: bool,
}

/// The benchmark's state and measurements.
#[derive(Resource)]
pub struct RegionBench {
    pub config: RegionBenchConfig,
    stage: Stage,
    runs: Vec<RegionRun>,
    cycles: Vec<CycleRun>,
    /// Web: the JS heap's peak over the run, where the browser reports it.
    js_heap_peak: Option<u64>,
    /// The continental passes that finished during the run, in order.
    passes: Vec<HydroPassFinished>,
    reports: Vec<String>,
    summary: Option<String>,
    /// The summary's result, once it is out.
    passed: Option<bool>,
    /// The path segment being flown (for the banner).
    segment: Segment,
    /// Where the run stopped at its first failed gate, if it did.
    stopped: Option<EarlyStop>,
    /// The low-flight bench's path (the same in every region), if this run flies it.
    low: Option<LowPath>,
}

impl RegionBench {
    pub fn new(config: RegionBenchConfig) -> Self {
        RegionBench {
            low: (config.path == PathKind::Low).then(LowPath::plan),
            runs: vec![RegionRun::default(); config.regions.len()],
            config,
            stage: Stage::WaitingForGlobe,
            cycles: Vec::new(),
            js_heap_peak: None,
            passes: Vec::new(),
            reports: Vec::new(),
            summary: None,
            passed: None,
            segment: Segment::LowPass,
            stopped: None,
        }
    }

    /// The regions this run flies.
    pub fn regions(&self) -> &[BenchRegion] {
        &self.config.regions
    }

    /// Stops in this run: its regions plus the globe pans before panned regions.
    pub fn stop_count(&self) -> usize {
        stop_count(&self.config.regions)
    }

    /// The memory cycles' region in this run, if it has one.
    pub fn cycle_region(&self) -> Option<usize> {
        cycle_region_named(&self.config.regions, self.cycle_region_name())
    }

    /// The name of the region the memory cycles re-enter ([`cycle_region_name`]).
    pub fn cycle_region_name(&self) -> &'static str {
        cycle_region_name(self.config.path)
    }

    /// The bench's name in its titles: `region bench` or `low-flight bench`.
    pub fn name(&self) -> &'static str {
        self.config.path.bench_name()
    }

    /// The per-region blocks logged so far.
    pub fn reports(&self) -> &[String] {
        &self.reports
    }

    /// The summary block, once the run has ended.
    pub fn summary(&self) -> Option<&str> {
        self.summary.as_deref()
    }
}

/// The memory the cycles compare: the process footprint natively, the wasm linear memory on the
/// web.
pub(crate) fn cycle_memory() -> Option<u64> {
    #[cfg(target_arch = "wasm32")]
    return memory::web_memory().1;
    #[cfg(not(target_arch = "wasm32"))]
    memory::footprint_now()
}

/// What [`cycle_memory`] measures.
pub(crate) fn cycle_memory_kind() -> &'static str {
    if cfg!(target_arch = "wasm32") {
        "wasm linear memory, which grows but never shrinks"
    } else {
        memory::FOOTPRINT_KIND
    }
}

/// Logs a block as one message (the browser console shows it whole) and prints it on native.
pub(crate) fn emit(report: &str) {
    info!("{report}");
    #[cfg(not(target_arch = "wasm32"))]
    println!("{report}");
}

/// Whether the cycles' memory came back: the largest after-leave sample of cycles 2.. against
/// the first cycle's, as `(pass, increase)`; `None` when there are fewer than two samples.
pub fn memory_cycles_pass(on_globe: &[Option<u64>]) -> Option<(bool, f64)> {
    let first = (*on_globe.first()?)? as f64;
    let rest: Vec<u64> = on_globe.iter().skip(1).copied().collect::<Option<_>>()?;
    let worst = *rest.iter().max()? as f64;
    let increase = (worst - first) / first.max(1.0);
    Some((increase <= CYCLE_MEMORY_TOLERANCE, increase))
}

/// The display the run is measured on.
#[derive(SystemParam)]
pub(crate) struct Screen<'w, 's> {
    pub(crate) adapter: Option<Res<'w, RenderAdapterInfo>>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    monitors: Query<'w, 's, &'static Monitor, With<PrimaryMonitor>>,
}

impl Screen<'_, '_> {
    pub(crate) fn info(&self) -> DisplayInfo {
        let window = self.windows.single().ok();
        DisplayInfo {
            size: window.map(|w| UVec2::new(w.physical_width(), w.physical_height())),
            present_mode: window.map(|w| w.present_mode),
            refresh_hz: self
                .monitors
                .iter()
                .next()
                .and_then(|m| m.refresh_rate_millihertz)
                .map(|mhz| mhz as f32 / 1000.0),
        }
    }
}

pub(crate) struct DisplayInfo {
    pub(crate) size: Option<UVec2>,
    pub(crate) present_mode: Option<PresentMode>,
    pub(crate) refresh_hz: Option<f32>,
}

/// What the bench reads about the game.
#[derive(SystemParam)]
struct Game<'w, 's> {
    real: Res<'w, Time<Real>>,
    status: Option<Res<'w, GlobeRenderStatus>>,
    region_state: Option<Res<'w, State<RegionState>>>,
    nav: Option<Res<'w, Navigation>>,
    region: Option<Res<'w, ActiveRegion>>,
    session: Option<Res<'w, SessionInfo>>,
    globe: Option<Res<'w, GlobeData>>,
    options: Option<Res<'w, TerrainOptions>>,
    noise: Option<Res<'w, NoiseQuality>>,
    scale: Option<Res<'w, RenderScale>>,
    generated: MessageReader<'w, 's, RegionGenerated>,
    passes: MessageReader<'w, 's, HydroPassFinished>,
    gpu_frames: MessageReader<'w, 's, GpuFrameMeasured>,
    gpu: Option<Res<'w, GpuFrameTime>>,
    plants: Plants<'w, 's>,
}

/// What the bench reads about the plants and the low flight (M4 Task 13).
#[derive(SystemParam)]
struct Plants<'w, 's> {
    tiles: Option<Res<'w, PlantTiles>>,
    settings: Option<Res<'w, PlantSettings>>,
    plant_pools: Option<Res<'w, ScatterPoolStats<PlantMaterial>>>,
    boulder_pools: Option<Res<'w, ScatterPoolStats<ScatterMaterial>>>,
    changed: MessageReader<'w, 's, PlantsChanged>,
    near: Option<Res<'w, NearObstacles>>,
    tops: Option<Res<'w, NearTreeTops>>,
    rock: Option<Res<'w, RockStats>>,
    msaa: Query<'w, 's, &'static Msaa, With<RegionCamera>>,
}

impl Game<'_, '_> {
    fn state(&self) -> RegionState {
        self.region_state
            .as_ref()
            .map_or(RegionState::Globe, |s| *s.get())
    }

    /// In a region and flying (or, without navigation, in a region). A hop still preloading
    /// counts ([`NavPhase::is_flying`]): the path never comes within the preload reach at its
    /// own speed (ruling P5), but a test that plays it faster may.
    fn flying(&self) -> bool {
        self.state() == RegionState::InRegion
            && self.nav.as_ref().is_none_or(|n| n.phase.is_flying())
    }

    /// Back on the globe, navigation included.
    fn on_globe(&self) -> bool {
        self.state() == RegionState::Globe
            && self.nav.as_ref().is_none_or(|n| n.phase == NavPhase::Globe)
    }
}

/// What the bench changes.
#[derive(SystemParam)]
struct Controls<'w> {
    time: GlobeTimeWriter<'w>,
    /// Both flies, when the app has them; the pan's lift and the poise are placements.
    placer: Option<FlyPlacer<'w>>,
    requests: MessageWriter<'w, RegionRequested>,
    leave: MessageWriter<'w, RegionLeaveRequested>,
    exit: MessageWriter<'w, AppExit>,
}

impl Controls<'_> {
    fn enter(&mut self, region: &BenchRegion) {
        let request = launch_request(&region.arg);
        self.time
            .set(YearsBp(region.arg.years), TimeChangeCause::Bench);
        info!(
            region = region.name,
            lat_deg = region.arg.lat_deg,
            lon_deg = region.arg.lon_deg,
            years = region.arg.years,
            "region bench: entering"
        );
        self.requests.write(request);
    }
}

fn drive_region_bench(
    mut scope: ResMut<GpuBenchmarkScope>,
    mut bench: ResMut<RegionBench>,
    mut game: Game,
    mut controls: Controls,
    display: Screen,
) {
    let now = game.real.elapsed_secs_f64();
    let frame_ms = game.real.delta_secs() * 1000.0;
    let generated: Vec<RegionGenerated> = game.generated.read().copied().collect();
    let settled: Vec<PlantsChanged> = game.plants.changed.read().copied().collect();
    *scope = GpuBenchmarkScope::Unmeasured;
    for frame in game.gpu_frames.read() {
        if let GpuBenchmarkScope::Region(region) = frame.scope {
            bench.runs[region].gpu_ms.push(frame.ms);
        }
    }
    let bench = &mut *bench;
    bench.passes.extend(game.passes.read().copied());
    #[cfg(target_arch = "wasm32")]
    {
        bench.js_heap_peak = super::max_opt(bench.js_heap_peak, memory::web_memory().0);
    }
    if bench.stage != Stage::Done
        && let Some(GlobeRenderStatus::Failed(reason)) = game.status.as_deref()
    {
        let reason = format!("the globe failed: {reason}");
        finish(bench, &game, &display, &mut controls, Some(&reason));
        return;
    }
    let timeout = bench.config.timeout_secs;
    match bench.stage {
        Stage::WaitingForGlobe => {
            if matches!(
                game.status.as_deref(),
                Some(GlobeRenderStatus::Interactive { .. })
            ) {
                info!("region bench: globe interactive, settling");
                bench.stage = Stage::Settling { since: now };
            }
        }
        Stage::Settling { since } => {
            if now - since >= SETTLE_SECS {
                start_region(bench, 0, now, &mut controls);
            }
        }
        Stage::Loading {
            region,
            since,
            started,
        } => {
            let run = &mut bench.runs[region];
            run.load_ms.push(frame_ms);
            run.memory_peak = super::max_opt(run.memory_peak, cycle_memory());
            if let Some(g) = generated.last() {
                run.generated = Some(*g);
            }
            let started = started || game.state() != RegionState::Globe;
            if game.flying()
                && let Some(active) = game.region.as_deref()
            {
                if bench.config.path == PathKind::High {
                    run.path = Some(BenchPath::for_grid(&active.grid));
                }
                bench.stage = Stage::Poised { region, since: now };
                poise(bench, &game, &mut controls);
            } else if started && game.state() == RegionState::Globe {
                fail_region(
                    bench,
                    region,
                    "the region did not load (see the log)",
                    now,
                    &game,
                    &display,
                    &mut controls,
                );
            } else if now - since > timeout {
                fail_region(
                    bench,
                    region,
                    "the region was not ready in time",
                    now,
                    &game,
                    &display,
                    &mut controls,
                );
            } else {
                bench.stage = Stage::Loading {
                    region,
                    since,
                    started,
                };
            }
        }
        Stage::Poised { region, since } => {
            let run = &mut bench.runs[region];
            run.load_ms.push(frame_ms);
            run.memory_peak = super::max_opt(run.memory_peak, cycle_memory());
            if !game.flying() {
                fail_region(
                    bench,
                    region,
                    "the region was left before its path",
                    now,
                    &game,
                    &display,
                    &mut controls,
                );
            } else if now - since >= SETTLE_SECS {
                run.load_secs = Some(now - run.requested_at);
                info!(
                    region = bench.config.regions[region].name,
                    "region bench: flying the path"
                );
                bench.stage = Stage::Flying { region, since: now };
                fly(bench, region, 0.0, 0.0, &game, &mut controls);
            } else {
                poise(bench, &game, &mut controls);
            }
        }
        Stage::Flying { region, since } => {
            let script = ((now - since) as f32) * SCRIPT_SECS / bench.config.path_secs.max(1e-3);
            bench.segment = banner::segment_at(script);
            let run = &mut bench.runs[region];
            run.flight_ms.push(frame_ms);
            run.noise
                .record(game.noise.as_deref().map_or(0.0, NoiseQuality::reduction));
            run.scale
                .record(game.scale.as_deref().map_or(1.0, RenderScale::scale));
            let segment = Segment::ALL
                .iter()
                .position(|s| *s == Segment::at(script.min(SCRIPT_SECS)))
                .unwrap_or(0);
            run.segment_ms[segment].push(frame_ms);
            run.memory_peak = super::max_opt(run.memory_peak, cycle_memory());
            record_plants(
                &mut run.plants,
                &game.plants,
                &settled,
                frame_ms,
                now - since,
            );
            if !game.flying() {
                fail_region(
                    bench,
                    region,
                    "the region was left during its path",
                    now,
                    &game,
                    &display,
                    &mut controls,
                );
            } else if script >= SCRIPT_SECS {
                if let Some(tiles) = game.plants.tiles.as_deref() {
                    bench.runs[region].plants.tile_ms =
                        SizeClass::ALL.map(|c| tiles.tile_place_ms(c).to_vec());
                }
                let block = region_block(bench, region, &game, &display);
                emit(&block);
                bench.reports.push(block);
                controls.leave.write(RegionLeaveRequested);
                after_stop(bench, region, now, &game, &display, &mut controls);
            } else {
                let dt = game.real.delta_secs();
                fly(bench, region, script, dt, &game, &mut controls);
            }
        }
        Stage::Leaving { next, cycle, since } => {
            if game.on_globe() {
                bench.stage = Stage::Resting {
                    next,
                    cycle,
                    since: now,
                };
            } else if now - since > timeout {
                let reason = "the region did not leave in time";
                finish(bench, &game, &display, &mut controls, Some(reason));
            }
        }
        Stage::Resting { next, cycle, since } => {
            if now - since < LEAVE_SETTLE_SECS {
                return;
            }
            if let Some(c) = cycle
                && let Some(record) = bench.cycles.get_mut(c as usize)
            {
                record.on_globe = cycle_memory();
                info!(cycle = c + 1, on_globe = ?record.on_globe, "region bench: cycle left");
            }
            match next {
                Next::Region(region) if bench.config.regions[region].pan_from_previous => {
                    let prev = bench.config.regions[region - 1].arg;
                    info!(
                        from = bench.config.regions[region - 1].name,
                        to = bench.config.regions[region].name,
                        "region bench: panning the globe"
                    );
                    bench.stage = Stage::Panning {
                        region,
                        since: now,
                        from: (prev.lat_deg, prev.lon_deg),
                    };
                }
                Next::Region(region) => start_region(bench, region, now, &mut controls),
                Next::Cycle(c) => {
                    bench.cycles.push(CycleRun::default());
                    let cycled = bench.config.regions[bench.cycle_region().unwrap_or(0)];
                    controls.enter(&cycled);
                    bench.stage = Stage::CycleLoading {
                        cycle: c,
                        since: now,
                        started: false,
                    };
                }
                Next::Summary => finish(bench, &game, &display, &mut controls, None),
            }
        }
        Stage::Panning {
            region,
            since,
            from,
        } => {
            // The first frame lifts the globe fly (up to thousands of km) to the pan altitude:
            // a placement, so the HUD's meter skips it instead of reading a speed.
            let first = bench.runs[region].pan_ms.is_empty();
            bench.runs[region].pan_ms.push(frame_ms);
            let to = (
                bench.config.regions[region].arg.lat_deg,
                bench.config.regions[region].arg.lon_deg,
            );
            let t = now - since;
            if let Some(placer) = controls.placer.as_mut() {
                let next = pan_globe(from, to, PAN_ALTITUDE_KM, t);
                if *placer.globe() != next {
                    if first {
                        *placer.place_on_globe() = next;
                    } else {
                        *placer.globe_mut() = next;
                    }
                }
            }
            if t >= PAN_SECS {
                start_region(bench, region, now, &mut controls);
            }
        }
        Stage::CycleLoading {
            cycle,
            since,
            started,
        } => {
            if let Some(g) = generated.last()
                && let Some(record) = bench.cycles.get_mut(cycle as usize)
            {
                record.generation_ms = Some(generation_ms(g));
            }
            let started = started || game.state() != RegionState::Globe;
            let failed = (started && game.state() == RegionState::Globe) || now - since > timeout;
            if game.flying() {
                bench.stage = Stage::CyclePoised { cycle, since: now };
                poise(bench, &game, &mut controls);
            } else if failed {
                if let Some(record) = bench.cycles.get_mut(cycle as usize) {
                    record.failed = true;
                }
                let reason = "a memory cycle's region did not load";
                finish(bench, &game, &display, &mut controls, Some(reason));
            } else {
                bench.stage = Stage::CycleLoading {
                    cycle,
                    since,
                    started,
                };
            }
        }
        Stage::CyclePoised { cycle, since } => {
            poise(bench, &game, &mut controls);
            if now - since >= SETTLE_SECS {
                if let Some(record) = bench.cycles.get_mut(cycle as usize) {
                    record.in_region = cycle_memory();
                }
                controls.leave.write(RegionLeaveRequested);
                let next = if cycle + 1 < bench.config.cycles {
                    Next::Cycle(cycle + 1)
                } else {
                    Next::Summary
                };
                bench.stage = Stage::Leaving {
                    next,
                    cycle: Some(cycle),
                    since: now,
                };
            }
        }
        Stage::Done => {}
    }
    if let Stage::Flying { region, .. } = bench.stage {
        *scope = GpuBenchmarkScope::Region(region);
    }
}

/// What follows region `region`.
fn after_region(region: usize, regions: usize, cycles: u32) -> Next {
    if region + 1 < regions {
        Next::Region(region + 1)
    } else if cycles > 0 {
        Next::Cycle(0)
    } else {
        Next::Summary
    }
}

fn start_region(bench: &mut RegionBench, region: usize, now: f64, controls: &mut Controls) {
    let spec = bench.config.regions[region];
    let run = &mut bench.runs[region];
    run.requested_at = now;
    run.memory_before = cycle_memory();
    controls.enter(&spec);
    bench.stage = Stage::Loading {
        region,
        since: now,
        started: false,
    };
}

/// Puts the fly at the path's pose at `script` seconds: on the high path there; on the low path
/// moved toward it over the frame's `dt` seconds through `fly_step`'s sweep, against the trunks
/// and boulders near it, over the tree tops near it in the treetop run ([`path::follow_low_path`]).
fn fly(
    bench: &mut RegionBench,
    region: usize,
    script: f32,
    dt: f32,
    game: &Game,
    controls: &mut Controls,
) {
    let (Some(active), Some(fly)) = (
        game.region.as_deref(),
        controls.placer.as_mut().map(|p| p.fly_mut()),
    ) else {
        return;
    };
    let grid = &active.grid;
    if let Some(low) = bench.low.as_ref() {
        let low = low.for_grid(grid);
        let settings = LodSettings::region();
        let surface = |x: f64, z: f64| flight_surface_m(grid, &settings, x, z);
        let near = game.plants.near.as_deref().map_or(&[][..], |n| &n.0);
        let tops = game.plants.tops.as_deref().map_or(&[][..], |t| &t.0);
        let (next, bump) = if script <= 0.0 {
            (low.at(0.0, surface), None)
        } else {
            path::follow_low_path(low, *fly, script, dt, surface, near, tops)
        };
        let run = &mut bench.runs[region];
        run.bumps += u32::from(bump.is_some());
        let agl = next.pos_m.y - surface(next.pos_m.x, next.pos_m.z);
        run.lowest_agl_m = Some(run.lowest_agl_m.map_or(agl, |l| l.min(agl)));
        *fly = next;
        return;
    }
    let Some(path) = bench.runs[region].path.as_ref() else {
        return;
    };
    *fly = path.at(script, |x, z| {
        blended_surface_m(grid, f64::from(x), f64::from(z))
    });
}

/// On the low path, holds the fly at the path's start (its top, over the region's centre) while
/// the bench settles in a region or a memory cycle; the high path starts from the region's own
/// start pose, so nothing is done.
fn poise(bench: &RegionBench, game: &Game, controls: &mut Controls) {
    let (Some(low), Some(active), Some(placer)) = (
        bench.low.as_ref(),
        game.region.as_deref(),
        controls.placer.as_mut(),
    ) else {
        return;
    };
    let settings = LodSettings::region();
    let start = low.at(0.0, |x, z| flight_surface_m(&active.grid, &settings, x, z));
    if *placer.fly() != start {
        *placer.place_in_region() = start;
    }
}

/// One flight frame's plant figures into `run` (`since_s` seconds into the path).
fn record_plants(
    run: &mut PlantRun,
    plants: &Plants,
    settled: &[PlantsChanged],
    frame_ms: f32,
    since_s: f64,
) {
    if let Some(rock) = plants.rock.as_deref() {
        let r = &mut run.rock;
        r.streamed = true;
        r.tiles_peak = r.tiles_peak.max(rock.tiles);
        r.features_peak = r.features_peak.max(rock.features);
        r.triangles_peak = r.triangles_peak.max(rock.triangles);
        r.stream_ms.push(rock.stream_ms as f32);
        if rock.mesh_ms.len() != r.mesh_ms.len() {
            r.mesh_ms.clone_from(&rock.mesh_ms);
        }
    }
    let Some(tiles) = plants.tiles.as_deref() else {
        return;
    };
    run.streamed = true;
    run.tiles_peak = run
        .tiles_peak
        .max(tiles.placed().filter(|t| t.shown).count());
    for class in SizeClass::ALL {
        let i = class as usize;
        run.drawn_peak[i] = run.drawn_peak[i].max(tiles.drawn(class));
        run.caps_hit[i] |= tiles.cap_reached(class);
    }
    run.place_ms.push(tiles.place_ms() as f32);
    run.stream_ms.push(tiles.stream_ms() as f32);
    let (mut ms, mut slots) = (0.0, 0);
    if let Some(p) = plants.plant_pools.as_deref() {
        ms += p.ms;
        slots += p.slots_visited;
    }
    if let Some(p) = plants.boulder_pools.as_deref() {
        ms += p.ms;
        slots += p.slots_visited;
    }
    run.pool_ms.push(ms as f32);
    // The pools' stats are last frame's, and this frame's delta is last frame's length.
    if slots > run.slots_peak {
        run.slots_peak = slots;
        run.slots_peak_frame_ms = frame_ms;
    }
    for m in settled {
        run.settles += 1;
        run.first_settle_s.get_or_insert(since_s);
        run.last_settle = Some(*m);
    }
}

/// Ends a region with a FAIL block and moves on (leaving first if a region is up).
fn fail_region(
    bench: &mut RegionBench,
    region: usize,
    reason: &str,
    now: f64,
    game: &Game,
    display: &Screen,
    controls: &mut Controls,
) {
    warn!(
        region = bench.config.regions[region].name,
        reason, "region bench: region failed"
    );
    bench.runs[region].failure = Some(reason.to_string());
    let block = region_block(bench, region, game, display);
    emit(&block);
    bench.reports.push(block);
    if game.state() != RegionState::Globe {
        controls.leave.write(RegionLeaveRequested);
    }
    after_stop(bench, region, now, game, display, controls);
}

/// After region `region`'s block (its leave already written): the summary if it failed a gate
/// (unless `--keep-going`), else on to what follows it.
fn after_stop(
    bench: &mut RegionBench,
    region: usize,
    now: f64,
    game: &Game,
    display: &Screen,
    controls: &mut Controls,
) {
    let failed = &bench.runs[region].failed_gates;
    if !bench.config.keep_going && !failed.is_empty() {
        let gate = failed.join(", ");
        warn!(
            region = bench.config.regions[region].name,
            gate, "region bench: a gate failed, stopping early"
        );
        bench.stopped = Some(EarlyStop {
            stops_run: banner::stop_number(region, &bench.config.regions),
            gate,
        });
        finish(bench, game, display, controls, None);
    } else {
        bench.stage = Stage::Leaving {
            next: after_region(region, bench.config.regions.len(), bench.config.cycles),
            cycle: None,
            since: now,
        };
    }
}

fn secs(v: Option<f64>) -> String {
    v.map_or("unknown".to_string(), |s| format!("{s:.2} s"))
}

pub(crate) fn show_mib(v: Option<u64>) -> String {
    v.map_or("n/a".to_string(), mib)
}

fn stat_line(name: &str, frames: &[f32]) -> String {
    let s = frame_time_stats(frames);
    format!(
        "{name}: frames {}, median {:.2} ms, worst {:.2} ms",
        s.frames, s.median_ms, s.worst_ms
    )
}

/// The pacing in effect for a series of frames on this display.
pub(crate) fn pacing_for(display: &DisplayInfo, frames: &[f32]) -> Pacing {
    let uncapped_requested = matches!(
        display.present_mode,
        Some(PresentMode::AutoNoVsync | PresentMode::Immediate | PresentMode::Mailbox)
    );
    pacing(
        cfg!(target_arch = "wasm32"),
        uncapped_requested,
        display.refresh_hz,
        frame_time_stats(frames).median_ms,
    )
}

pub(crate) fn pacing_name(pacing: Pacing) -> &'static str {
    match pacing {
        Pacing::DisplayPaced => "display-paced",
        Pacing::Uncapped => "uncapped",
    }
}

/// A frame longer than this is reported as a host stall: the page was paused or throttled (a
/// browser pane can stop `requestAnimationFrame` for tens of seconds), not a game hitch.
/// Reporting only: no pass rule reads it.
pub const HOST_STALL_MS: f32 = 1_000.0;

/// The host stalls among `frames` (ms): their count and the longest (0 without any).
pub fn host_stalls(frames: &[f32]) -> (usize, f32) {
    frames
        .iter()
        .filter(|&&ms| ms > HOST_STALL_MS)
        .fold((0, 0.0), |(n, longest), &ms| (n + 1, f32::max(longest, ms)))
}

pub(crate) fn host_stall_line(window: &str, frames: &[f32]) -> String {
    let (count, longest) = host_stalls(frames);
    format!(
        "  host stalls in the {window} (frames > {HOST_STALL_MS:.0} ms; page paused or throttled?): {count}{}",
        if count > 0 {
            format!(", longest {longest:.0} ms")
        } else {
            String::new()
        }
    )
}

/// A region's generation time (ms) without its wait for the era's continental pass, which the
/// block reports on its own line (`RegionGenerated::hydro_wait_ms`) and the summary on its pass
/// lines. The region job already takes the wait out of `RegionGenerated::millis` (rivers and
/// lakes Task 4), so this is `millis`; the warm-generation and first-entry gates read it here.
/// The report's line naming the inputs a region was generated from.
fn sources_line(g: &RegionGenerated) -> String {
    format!(
        "  sources: apron from the {}; biomes from {} climate",
        if g.apron_uses_overview {
            "terrain overview"
        } else {
            "globe frames"
        },
        if g.historical_biomes {
            "the era's"
        } else {
            "today's"
        }
    )
}

pub fn generation_ms(g: &RegionGenerated) -> u32 {
    g.millis
}

/// A region's first-entry generation (`millis`) against the web's [`WEB_GEN_TARGET_MS`]: `None`
/// natively (reported only), else whether it is within the target (no region generated fails).
pub fn first_entry_gate(millis: Option<u32>, web: bool) -> Option<bool> {
    web.then(|| millis.is_some_and(|m| m <= WEB_GEN_TARGET_MS))
}

pub(crate) fn gate_word(pass: bool) -> &'static str {
    if pass { "PASS" } else { "FAIL" }
}

/// A flight's verdict word: an ungated region's is marked reported only.
fn flight_verdict_word(pass: bool, gated: bool) -> String {
    if gated {
        gate_word(pass).to_string()
    } else {
        format!("{} (reported only)", gate_word(pass))
    }
}

/// Whether a region passes: no failure, its flight (unless ungated), its pan and the first-entry
/// gate.
fn region_passes(
    failed: bool,
    flight_pass: bool,
    flight_gated: bool,
    pan_pass: bool,
    gen_gate: Option<bool>,
) -> bool {
    !failed && (flight_pass || !flight_gated) && pan_pass && gen_gate.unwrap_or(true)
}

/// A region's entry in the summary's `regions (R14 frame rate)` line.
fn region_summary_entry(
    name: &str,
    measured: bool,
    pass: bool,
    flight_gated: bool,
    flight_pass: Option<bool>,
) -> String {
    let word = match (measured, pass) {
        (false, _) => return format!("{name} not run"),
        (true, true) => "PASS",
        (true, false) => "FAIL",
    };
    match (flight_gated, flight_pass) {
        (false, Some(flight)) => {
            format!(
                "{name} {word} (flight {}, reported only)",
                gate_word(flight)
            )
        }
        _ => format!("{name} {word}"),
    }
}

/// The first-region worst frame against the R11 limit.
fn first_region_gate(bench: &RegionBench) -> Option<(f32, bool)> {
    let first = &bench.runs[0];
    (!first.load_ms.is_empty()).then(|| {
        let worst = frame_time_stats(&first.load_ms).worst_ms;
        (worst, worst <= FIRST_REGION_FRAME_LIMIT_MS)
    })
}

fn r11_line(bench: &RegionBench) -> String {
    let scope = if cfg!(target_arch = "wasm32") {
        "decides the result"
    } else {
        "native: reported only, the gate applies in Chrome WebGPU"
    };
    match first_region_gate(bench) {
        Some((worst, ok)) => format!(
            "first-region worst frame (R11 gate <= {FIRST_REGION_FRAME_LIMIT_MS:.0} ms, request to first path frame, overview decode included): {worst:.2} ms -> {} ({scope})",
            if ok { "PASS" } else { "FAIL" }
        ),
        None => format!("first-region worst frame (R11): not measured ({scope})"),
    }
}

/// The cycle region's load-window worst frame (its tiles fetched cold), reported only beside
/// the R11 gate on the first region.
fn cycle_region_load_line(bench: &RegionBench) -> String {
    let name = bench.cycle_region_name();
    let Some(cycled) = bench.cycle_region() else {
        return format!("{name} load-window worst frame (cold tiles): not in this run");
    };
    let run = &bench.runs[cycled];
    if run.load_ms.is_empty() {
        return format!("{name} load-window worst frame (cold tiles): not measured");
    }
    format!(
        "{name} load-window worst frame (cold tiles; reported only): {:.2} ms",
        frame_time_stats(&run.load_ms).worst_ms
    )
}

/// The block's line naming the low path's segments.
fn low_path_line() -> String {
    use path::{
        LOW_TOP_AGL_M, SKIM_AGL_M, TREETOP_AGL_M, WEAVE_AGL_M, WEAVE_TURN_DEG, WEAVE_TURN_EVERY_S,
    };
    format!(
        "path: low (descend {LOW_TOP_AGL_M:.0} -> {SKIM_AGL_M:.0} m, skim {SKIM_AGL_M:.0} m, weave {WEAVE_AGL_M:.0} m turning +/-{WEAVE_TURN_DEG:.0} deg every {WEAVE_TURN_EVERY_S:.0} s, treetop {TREETOP_AGL_M:.0} m, climb {TREETOP_AGL_M:.0} -> {LOW_TOP_AGL_M:.0} m; over the flight surface, at the boosted cruise, through fly_step's sweep)"
    )
}

/// The region camera's multisampling: the plants' foliage coverage is dithered over
/// `PLANT_SAMPLES` (4) samples, so with fewer its fade and card edges coarsen (M4 Task 13).
fn msaa_line(msaa: Option<Msaa>) -> String {
    match msaa {
        Some(m) => format!(
            "msaa: {} sample{} (the plants' sample-mask dither assumes 4)",
            m.samples(),
            if m.samples() == 1 { "" } else { "s" }
        ),
        None => "msaa: no region camera (the plants' sample-mask dither assumes 4)".to_string(),
    }
}

fn ms_stats(frames: &[f32]) -> (f32, f32, f32) {
    if frames.is_empty() {
        return (0.0, 0.0, 0.0);
    }
    let mut sorted = frames.to_vec();
    sorted.sort_by(f32::total_cmp);
    let at = |q: f32| sorted[((sorted.len() - 1) as f32 * q).round() as usize];
    (at(0.5), at(0.95), sorted[sorted.len() - 1])
}

/// The block's `rock` line (voxel tier Task 5, reported): the window, the tiles, features and
/// triangles shown at their peak, the main thread's streaming time over the flight's frames and
/// each feature's meshing time.
fn rock_line(run: &RockRun) -> String {
    if !run.streamed {
        return "rock: not streamed in this app".to_string();
    }
    let (s_med, s_p95, s_worst) = ms_stats(&run.stream_ms);
    let (m_med, _, m_worst) = ms_stats(&run.mesh_ms);
    format!(
        "rock (window {:.0} m): tiles shown peak {}; features peak {}; triangles peak {}; streaming (main thread) median {s_med:.3} ms, p95 {s_p95:.3} ms, worst {s_worst:.3} ms; meshing {} features, median {m_med:.2} ms, worst {m_worst:.2} ms",
        timefly_core::voxel::ROCK_WINDOW_M,
        run.tiles_peak,
        run.features_peak,
        run.triangles_peak,
        run.mesh_ms.len(),
    )
}

/// The block's plant lines (M4 Task 13, reported): the `plants` line (the tier's ranges and
/// caps, the tiles shown and each class's instances drawn at their peak, the caps hit and the
/// main thread's placement time over the flight's frames), then the streaming's and the pools'
/// times, each class's tile placement times, and when the tiles settled.
fn plants_lines(run: &PlantRun, settings: Option<&PlantSettings>) -> Vec<String> {
    let (true, Some(settings)) = (run.streamed, settings) else {
        return vec!["plants: not streamed in this app".to_string()];
    };
    let tier = settings.tier;
    let names = SizeClass::ALL.map(|c| match c {
        SizeClass::Tree => "tree",
        SizeClass::Shrub => "shrub",
        SizeClass::Ground => "ground",
        SizeClass::Boulder => "boulder",
    });
    let per_class = |f: &dyn Fn(usize) -> String| {
        (0..4)
            .map(|i| format!("{} {}", names[i], f(i)))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let caps_hit: Vec<&str> = (0..4)
        .filter(|&i| run.caps_hit[i])
        .map(|i| names[i])
        .collect();
    let (place_med, _, place_worst) = ms_stats(&run.place_ms);
    let mut out = vec![format!(
        "plants ({} tier: ranges {} m; caps {}): tiles shown peak {}; instances drawn peak {}; caps hit: {}; placement (main thread) median {place_med:.3} ms, worst {place_worst:.3} ms",
        match tier {
            PlantTier::Native => "native",
            PlantTier::Web => "web",
        },
        per_class(&|i| format!("{:.0}", tier.range_m(SizeClass::ALL[i]))),
        per_class(&|i| settings.caps[i].to_string()),
        run.tiles_peak,
        per_class(&|i| run.drawn_peak[i].to_string()),
        if caps_hit.is_empty() {
            "none".to_string()
        } else {
            caps_hit.join(", ")
        },
    )];
    let (s_med, s_p95, s_worst) = ms_stats(&run.stream_ms);
    out.push(format!(
        "  plant streaming (main thread, every flight frame): median {s_med:.3} ms, p95 {s_p95:.3} ms, worst {s_worst:.3} ms"
    ));
    let (p_med, p_p95, p_worst) = ms_stats(&run.pool_ms);
    out.push(format!(
        "  pool writes (plants and boulders): median {p_med:.3} ms, p95 {p_p95:.3} ms, worst {p_worst:.3} ms; most slots written in one frame {} (that frame {:.2} ms)",
        run.slots_peak, run.slots_peak_frame_ms
    ));
    let place = match settings.mode {
        crate::region::GenMode::Budgeted { .. } => "time-boxed steps on the main thread",
        _ if cfg!(target_arch = "wasm32") => "time-boxed steps on the main thread",
        _ => "worker tasks, off the main thread",
    };
    out.push(format!(
        "  tile placement ({place}): {}",
        per_class(&|i| {
            let (med, _, worst) = ms_stats(&run.tile_ms[i]);
            format!(
                "{} tiles median {med:.2} ms worst {worst:.2} ms",
                run.tile_ms[i].len()
            )
        })
    ));
    out.push(match (run.first_settle_s, run.last_settle) {
        (Some(first), Some(last)) => format!(
            "  plant tiles settled {} times during the path; first {first:.2} s in; last {} tiles, {} instances",
            run.settles, last.tiles, last.instances
        ),
        _ => "  plant tiles settled 0 times during the path".to_string(),
    });
    out
}

/// One region's block; also records whether it passed.
fn region_block(bench: &mut RegionBench, region: usize, game: &Game, display: &Screen) -> String {
    let fps = bench.config.target_fps;
    let spec = bench.config.regions[region];
    let info = display.info();
    let r = &bench.runs[region];
    let kind = bench.config.path;
    let title = format!(
        "===== Time Fly {}: {} ({}, {} at {} years) =====",
        bench.name(),
        spec.name,
        spec.arg.lat_deg,
        spec.arg.lon_deg,
        spec.arg.years
    );
    let mut out = header_lines_titled(&title, game.session.as_deref(), display.adapter.as_deref());
    push_dunes_line(&mut out, game);
    if let Some(size) = info.size {
        out.push(format!("render resolution: {}x{}", size.x, size.y));
    }
    out.push(msaa_line(game.plants.msaa.iter().next().copied()));
    if let Some(globe) = game.globe.as_deref() {
        out.push(format!("bake: {}", globe.revision.summary()));
    }
    match &r.generated {
        Some(g) => {
            out.push(format!(
                "generation: {} ms; tiles fetched {} ({} bytes); frames fetched {}; fallback {}",
                generation_ms(g),
                g.tiles_fetched,
                g.bytes_fetched,
                g.frames_fetched,
                if g.fallback {
                    "yes (a tile is missing)"
                } else {
                    "no"
                }
            ));
            out.push(format!(
                "  continental pass wait: {} ms (not in the generation; {})",
                g.hydro_wait_ms,
                if g.hydrology {
                    "generated with the era's rivers and lakes"
                } else {
                    "generated without hydrology"
                }
            ));
            out.push(sources_line(g));
            out.push(format!("  prep stages (ms): {}", g.prep_ms));
        }
        None => out.push("generation: no region generated".to_string()),
    }
    let web = cfg!(target_arch = "wasm32");
    let millis = r.generated.as_ref().map(generation_ms);
    let gen_gate = first_entry_gate(millis, web);
    out.push(match gen_gate {
        Some(ok) => format!(
            "first-entry generation (web gate <= {WEB_GEN_TARGET_MS} ms): {} -> {}",
            millis.map_or("none".to_string(), |m| format!("{m} ms")),
            gate_word(ok)
        ),
        None => format!(
            "first-entry generation: reported only natively (the web gates it at <= {WEB_GEN_TARGET_MS} ms)"
        ),
    });
    let load = frame_time_stats(&r.load_ms);
    out.push(format!(
        "load (request to first path frame, {SETTLE_SECS:.0} s settle included): {}, frames {}, worst {:.2} ms",
        secs(r.load_secs),
        load.frames,
        load.worst_ms
    ));
    out.push(host_stall_line("load window", &r.load_ms));
    if region == 0 {
        out.push(r11_line(bench));
    }
    if bench.cycle_region() == Some(region) && region != 0 {
        out.push(cycle_region_load_line(bench));
    }
    if kind == PathKind::Low {
        out.push(low_path_line());
        out.push(format!(
            "  bounces off obstacles (trunks, boulders, buildings): {}; lowest height above the flight surface: {}",
            r.bumps,
            r.lowest_agl_m
                .map_or("not flown".to_string(), |m| format!("{m:.2} m"))
        ));
    }
    if let Some(path) = &r.path {
        out.push(format!("coast: {}", path.coast.describe()));
        if let (Some(active), Coast::InField { .. }) = (game.region.as_deref(), path.coast) {
            let grid = &active.grid;
            let ground = |x: f32, z: f32| blended_height_m(grid, f64::from(x), f64::from(z));
            out.push(match path::coast_run_distance(path, ground) {
                Some(m) => format!(
                    "  the run stays within {:.1} km of the coastline",
                    m / 1000.0
                ),
                None => "  the run strays over 20 km from the coastline".to_string(),
            });
        }
    }
    out.push(format!(
        "memory ({}): before entering {}, peak in region {}, lifetime peak {}",
        cycle_memory_kind(),
        show_mib(r.memory_before),
        show_mib(r.memory_peak),
        show_mib(memory::footprint_peak()),
    ));
    if cfg!(target_arch = "wasm32") {
        out.push(format!(
            "JS heap (performance.memory, Chrome only): peak so far {}",
            show_mib(bench.js_heap_peak)
        ));
    }
    let pan_pass = if r.pan_ms.is_empty() {
        true
    } else {
        let pan_pacing = pacing_for(&info, &r.pan_ms);
        let p = frame_time_stats(&r.pan_ms);
        let ok = passes(&r.pan_ms, fps, pan_pacing);
        out.push(format!(
            "globe pan from {} ({PAN_SECS:.0} s, great circle): frames {}, median {:.2} ms, p95 {:.2} ms, worst {:.2} ms -> {} ({} rule)",
            bench.config.regions[region.saturating_sub(1)].name,
            p.frames,
            p.median_ms,
            p.p95_ms,
            p.worst_ms,
            if ok { "PASS" } else { "FAIL" },
            pacing_name(pan_pacing)
        ));
        out.push(host_stall_line("pan", &r.pan_ms));
        ok
    };
    let pacing = pacing_for(&info, &r.flight_ms);
    let interval = frame_budget_ms(fps);
    out.push(format!(
        "present mode: {} requested{}; display refresh {}; median {:.2} ms -> {}",
        info.present_mode
            .map_or("unknown".to_string(), |m| format!("{m:?}")),
        if cfg!(target_arch = "wasm32") {
            " (browser requestAnimationFrame)"
        } else {
            ""
        },
        info.refresh_hz
            .map_or("unknown".to_string(), |hz| format!("{hz:.1} Hz")),
        frame_time_stats(&r.flight_ms).median_ms,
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
    let s = frame_time_stats(&r.flight_ms);
    let flight_pass = passes(&r.flight_ms, fps, pacing);
    let missed = missed_frames(&r.flight_ms, fps);
    let share = if s.frames > 0 {
        100.0 * missed as f64 / s.frames as f64
    } else {
        0.0
    };
    out.push(format!(
        "flight ({SCRIPT_SECS:.0} s path): frames {}, median {:.2} ms, p95 {:.2} ms, worst {:.2} ms, stalls (>{:.1} ms = {STALL_BUDGETS}x interval) {} -> {}",
        s.frames,
        s.median_ms,
        s.p95_ms,
        s.worst_ms,
        STALL_BUDGETS * interval,
        stall_count(&r.flight_ms, fps),
        flight_verdict_word(flight_pass, spec.flight_gated)
    ));
    out.push(format!(
        "  missed frames (>{:.1} ms = {MISSED_INTERVALS}x interval): {missed} ({share:.2}%)",
        MISSED_INTERVALS * interval,
    ));
    out.push(host_stall_line("flight", &r.flight_ms));
    out.push(noise_flight_line(&r.noise));
    out.push(scale_flight_line(&r.scale));
    for (segment, frames) in Segment::ALL.iter().zip(&r.segment_ms) {
        out.push(format!("  {}", stat_line(segment.label_for(kind), frames)));
    }
    let tier = game.plants.settings.as_deref();
    out.extend(plants_lines(&r.plants, tier));
    out.push(rock_line(&r.plants.rock));
    out.push(gpu_frame_line(
        spec.name,
        &r.gpu_ms,
        gpu_available(game.gpu.as_deref()),
    ));
    let pass = region_passes(
        r.failure.is_some(),
        flight_pass,
        spec.flight_gated,
        pan_pass,
        gen_gate,
    );
    out.push(match &r.failure {
        Some(reason) => format!("result: FAIL ({reason})"),
        None => format!(
            "result: {} ({}{})",
            if pass { "PASS" } else { "FAIL" },
            match (spec.flight_gated, pacing) {
                (false, _) => "decided without the flight, which is reported only".to_string(),
                (true, Pacing::DisplayPaced) => {
                    "decided by the display-paced missed-frame rule".to_string()
                }
                (true, Pacing::Uncapped) => "decided by the uncapped p95 rule".to_string(),
            },
            if gen_gate.is_some() {
                " and the first-entry generation gate"
            } else {
                ""
            }
        ),
    });
    out.push(format!("===== end {} =====", bench.name()));
    let mut failed_gates = Vec::new();
    match &r.failure {
        Some(reason) => failed_gates.push(reason.clone()),
        None => {
            if spec.flight_gated && !flight_pass {
                failed_gates.push(format!(
                    "R14 flight frame rate ({} rule) FAIL",
                    pacing_name(pacing)
                ));
            }
            if !pan_pass {
                failed_gates.push("globe pan frame rate FAIL".to_string());
            }
            if gen_gate == Some(false) {
                failed_gates.push(format!(
                    "first-entry generation (web gate <= {WEB_GEN_TARGET_MS} ms) FAIL"
                ));
            }
        }
    }
    // R11 decides the result on the web only.
    if web && region == 0 && first_region_gate(bench).is_some_and(|(_, ok)| !ok) {
        failed_gates.push(format!(
            "R11 first-region worst frame (<= {FIRST_REGION_FRAME_LIMIT_MS:.0} ms) FAIL"
        ));
    }
    let run = &mut bench.runs[region];
    run.pass = pass;
    run.flight_pass = Some(flight_pass);
    run.failed_gates = failed_gates;
    out.join("\n")
}

/// The summary block, then the exit.
/// Once the run has its summary, navigation may rebuild a region for recovered water again.
fn release_water_hold(bench: Res<RegionBench>, mut commands: Commands) {
    if bench.summary().is_some() {
        commands.remove_resource::<HoldWaterRefresh>();
    }
}

fn finish(
    bench: &mut RegionBench,
    game: &Game,
    display: &Screen,
    controls: &mut Controls,
    failure: Option<&str>,
) {
    bench.stage = Stage::Done;
    let web = cfg!(target_arch = "wasm32");
    let mut out = header_lines_titled(
        &format!("===== Time Fly {} summary =====", bench.name()),
        game.session.as_deref(),
        display.adapter.as_deref(),
    );
    push_dunes_line(&mut out, game);
    out.push(regions_line(&bench.config));
    out.push(on_failure_line(bench.config.keep_going));
    let mut pass = failure.is_none() && bench.stopped.is_none();
    let regions: Vec<String> = bench
        .config
        .regions
        .iter()
        .zip(&bench.runs)
        .map(|(spec, run)| {
            let measured = run.failure.is_some() || !run.flight_ms.is_empty();
            region_summary_entry(
                spec.name,
                measured,
                run.pass,
                spec.flight_gated,
                run.flight_pass,
            )
        })
        .collect();
    pass &= bench.runs.iter().all(|r| r.pass);
    out.push(format!("regions (R14 frame rate): {}", regions.join(", ")));
    for (spec, run) in bench.config.regions.iter().zip(&bench.runs) {
        out.push(gpu_frame_line(
            spec.name,
            &run.gpu_ms,
            gpu_available(game.gpu.as_deref()),
        ));
    }
    out.push(r11_line(bench));
    if bench.cycle_region().is_some() {
        out.push(cycle_region_load_line(bench));
    }
    if web {
        pass &= first_region_gate(bench).is_some_and(|(_, ok)| ok);
    }

    let target = if web {
        WEB_GEN_TARGET_MS
    } else {
        NATIVE_GEN_TARGET_MS
    };
    let warm: Vec<u32> = bench
        .cycles
        .iter()
        .filter_map(|c| c.generation_ms)
        .collect();
    let skipped = if bench.config.single_region().is_some() {
        " (single-region run)"
    } else {
        ""
    };
    if warm.is_empty() {
        out.push(format!(
            "warm generation (target <= {target} ms): not measured{skipped}"
        ));
    } else {
        let mut sorted = warm.clone();
        sorted.sort_unstable();
        let max = *sorted.last().unwrap_or(&0);
        let ok = max <= target;
        pass &= ok;
        out.push(format!(
            "warm generation ({} re-entries of {}, target <= {target} ms): median {} ms, max {} ms -> {}",
            warm.len(),
            bench.config.regions[bench.cycle_region().unwrap_or(0)].name,
            sorted[(sorted.len() - 1) / 2],
            max,
            if ok { "PASS" } else { "FAIL" }
        ));
    }
    let mut cold_pass = true;
    let cold: Vec<String> = bench
        .config
        .regions
        .iter()
        .zip(&bench.runs)
        .filter(|(_, run)| run.generated.is_some() || run.failure.is_some())
        .map(|(spec, run)| {
            let millis = run.generated.as_ref().map(generation_ms);
            let shown = millis.map_or("none".to_string(), |m| format!("{m} ms"));
            match first_entry_gate(millis, web) {
                Some(ok) => {
                    cold_pass &= ok;
                    format!("{} {shown} {}", spec.name, gate_word(ok))
                }
                None => format!("{} {shown}", spec.name),
            }
        })
        .collect();
    if web {
        pass &= cold_pass;
        out.push(format!(
            "first entries (cold tiles, web gate <= {WEB_GEN_TARGET_MS} ms each): {} -> {}",
            cold.join(", "),
            gate_word(cold_pass)
        ));
    } else {
        out.push(format!(
            "first entries (cold tiles; reported only natively): {}",
            cold.join(", ")
        ));
    }

    let on_globe: Vec<Option<u64>> = bench.cycles.iter().map(|c| c.on_globe).collect();
    let listed = |pick: fn(&CycleRun) -> Option<u64>| {
        bench
            .cycles
            .iter()
            .enumerate()
            .map(|(i, c)| format!("{}: {}", i + 1, show_mib(pick(c))))
            .collect::<Vec<_>>()
            .join(", ")
    };
    match memory_cycles_pass(&on_globe) {
        Some((ok, increase)) => {
            pass &= ok;
            out.push(format!(
                "memory cycles ({}, on the globe after each leave): {}; worst of cycles 2-{} is {:+.1}% of cycle 1 (limit +{:.0}%) -> {}",
                cycle_memory_kind(),
                listed(|c| c.on_globe),
                bench.cycles.len(),
                increase * 100.0,
                CYCLE_MEMORY_TOLERANCE * 100.0,
                if ok { "PASS" } else { "FAIL" }
            ));
            out.push(format!("  in the region: {}", listed(|c| c.in_region)));
        }
        None if !skipped.is_empty() => {
            out.push(format!("memory cycles: not measured{skipped}"));
        }
        None => out.push(format!(
            "memory cycles: not measured ({} cycles, memory {})",
            bench.cycles.len(),
            if cycle_memory().is_some() {
                "available"
            } else {
                "not reported here"
            }
        )),
    }
    if bench.cycles.iter().any(|c| c.failed) {
        pass = false;
    }
    out.extend(pass_lines(&bench.passes));
    out.push(gpu_status_line(game.gpu.as_deref()));
    if let Some(stop) = &bench.stopped {
        let cycles = bench.config.cycles;
        let then = (cycles > 0).then(|| {
            format!(
                "the {cycles} memory cycle{}",
                if cycles == 1 { "" } else { "s" }
            )
        });
        out.extend(stopped_early_lines(
            stop,
            &stop_names(&bench.config.regions),
            then.as_deref(),
        ));
    }
    out.push(match failure {
        Some(reason) => format!("result: FAIL ({reason})"),
        None => format!("result: {}", if pass { "PASS" } else { "FAIL" }),
    });
    out.push(format!("===== end {} summary =====", bench.name()));
    let summary = out.join("\n");
    emit(&summary);
    bench.summary = Some(summary);
    bench.passed = Some(pass && failure.is_none());
    if bench.config.exit_when_done {
        controls.exit.write(bench_exit(pass));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::placement::FlyPlacements;
    use crate::fly_camera::FlyState;
    use crate::globe_flight::GlobeFlightState;

    /// The report says which inputs the region was generated from, so a bench run shows a
    /// degraded region (the review of #37: the fields reached only the tests).
    #[test]
    fn the_report_names_the_regions_sources() {
        let g = |apron_uses_overview, historical_biomes| RegionGenerated {
            spec: timefly_core::region::grid::RegionSpec {
                center: timefly_core::geo::RenderDir(bevy::math::DVec3::Z),
                snapshot: timefly_core::deep_time::YearsBp(21.0e3),
                seed: 1,
                inner_res: 9,
                apron_res: 5,
                sea_level_anomaly_m: 0.0,
            },
            millis: 1,
            tiles_fetched: 0,
            bytes_fetched: 0,
            frames_fetched: 0,
            fallback: false,
            hydro_wait_ms: 0,
            hydrology: true,
            apron_uses_overview,
            historical_biomes,
            prep_ms: Default::default(),
        };
        assert_eq!(
            sources_line(&g(true, true)),
            "  sources: apron from the terrain overview; biomes from the era's climate"
        );
        assert_eq!(
            sources_line(&g(false, false)),
            "  sources: apron from the globe frames; biomes from today's climate"
        );
    }

    /// The bench sets each region's age through the time writer, and brings the writer's
    /// resources itself: run without the time plugin, it once skipped the write and benched the
    /// region at the present (the review of #33).
    #[test]
    fn the_bench_sets_the_regions_age_without_the_time_plugin() {
        let mut app = App::new();
        app.init_resource::<Time<Real>>()
            .add_message::<RegionGenerated>()
            .add_message::<RegionRequested>()
            .add_message::<RegionLeaveRequested>()
            .add_plugins(RegionBenchPlugin(RegionBenchConfig::new(60, false)));
        app.world_mut().resource_mut::<RegionBench>().stage = Stage::Settling {
            since: -SETTLE_SECS,
        };
        app.update();
        let first = YearsBp(
            app.world().resource::<RegionBench>().config.regions[0]
                .arg
                .years,
        );
        assert_ne!(
            first,
            YearsBp(0.0),
            "the first region is not at the present"
        );
        assert_eq!(app.world().resource::<GlobeTime>().years(), first);
        let changes: Vec<_> = app
            .world()
            .resource::<Messages<TimeChanged>>()
            .iter_current_update_messages()
            .map(|c| (c.to, c.cause))
            .collect();
        assert_eq!(changes, [(first, TimeChangeCause::Bench)]);
    }

    #[test]
    fn delayed_flight_gpu_readings_reach_their_region_after_leaving() {
        let mut app = App::new();
        app.insert_resource(RegionBench::new(RegionBenchConfig::new(60, false)))
            .init_resource::<Time<Real>>()
            .init_resource::<GpuBenchmarkScope>()
            .add_message::<RegionGenerated>()
            .add_message::<HydroPassFinished>()
            .add_message::<GpuFrameMeasured>()
            .add_message::<RegionRequested>()
            .add_message::<RegionLeaveRequested>()
            .add_message::<PlantsChanged>()
            .add_message::<TimeChanged>()
            .init_resource::<GlobeTime>()
            .add_systems(Update, drive_region_bench);
        for (frame, scope) in [
            GpuBenchmarkScope::Region(1),
            GpuBenchmarkScope::Unmeasured,
            GpuBenchmarkScope::Region(0),
        ]
        .into_iter()
        .enumerate()
        {
            app.world_mut().write_message(GpuFrameMeasured {
                frame: frame as u64,
                scope,
                ms: frame as f32 + 5.0,
            });
        }
        app.update();
        let bench = app.world().resource::<RegionBench>();
        assert_eq!(bench.runs[0].gpu_ms, [7.0]);
        assert_eq!(bench.runs[1].gpu_ms, [5.0]);
    }

    #[test]
    fn the_pan_records_a_placement_on_its_first_frame_only() {
        use std::time::Duration;
        let mut app = App::new();
        let config = RegionBenchConfig::new(60, false);
        let mut bench = RegionBench::new(config);
        bench.stage = Stage::Panning {
            region: 1,
            since: 0.0,
            from: (0.0, 0.0),
        };
        app.insert_resource(bench)
            .init_resource::<Time<Real>>()
            .init_resource::<GpuBenchmarkScope>()
            .init_resource::<FlyPlacements>()
            .init_resource::<FlyState>()
            // The globe's fly starts at the first region's low altitude, not the pan's.
            .insert_resource(GlobeFlightState(GlobeFlight::start(0.0, 0.0)))
            .add_message::<RegionGenerated>()
            .add_message::<HydroPassFinished>()
            .add_message::<GpuFrameMeasured>()
            .add_message::<RegionRequested>()
            .add_message::<RegionLeaveRequested>()
            .add_message::<PlantsChanged>()
            .add_message::<TimeChanged>()
            .init_resource::<GlobeTime>()
            .add_systems(Update, drive_region_bench);
        let frame = |app: &mut App| {
            app.world_mut()
                .resource_mut::<Time<Real>>()
                .advance_by(Duration::from_millis(100));
            app.update();
            app.world().resource::<FlyPlacements>().count()
        };
        // The pan's first frame lifts the globe fly to the pan altitude: a placement, so the
        // HUD's meter skips that frame instead of reading the jump as a speed.
        assert_eq!(frame(&mut app), 1);
        let lifted = app.world().resource::<GlobeFlightState>().0.altitude_km;
        assert_eq!(lifted, PAN_ALTITUDE_KM);
        // The frames after it are real motion along the pan, not placements.
        assert_eq!(frame(&mut app), 1);
        assert_eq!(frame(&mut app), 1);
    }

    #[test]
    fn bench_cli_flags() {
        let parsed = crate::args::parse_launch_args(
            [
                "--region-bench",
                "--target-fps",
                "60",
                "--window",
                "2560x1440",
            ]
            .map(String::from),
        );
        assert!(parsed.region_bench);
        assert!(!parsed.scrub_bench);
        assert_eq!(parsed.target_fps, Some(60));
        assert_eq!(parsed.window, Some((2560, 1440)));
        assert!(parsed.unknown.is_empty(), "{:?}", parsed.unknown);
        let web = crate::args::parse_query_args("?region-bench&target-fps=30");
        assert!(web.region_bench);
        assert_eq!(web.target_fps, Some(30));
        assert!(web.unknown.is_empty(), "{:?}", web.unknown);
        // Not a prefix match.
        let other = crate::args::parse_launch_args(["--region-benchmark".to_string()]);
        assert!(!other.region_bench);
        assert_eq!(other.unknown, vec!["--region-benchmark".to_string()]);
        // The region bench turns vsync off on native, as the scrub bench does.
        #[cfg(not(target_arch = "wasm32"))]
        assert_eq!(
            crate::primary_window(&parsed).present_mode,
            PresentMode::AutoNoVsync
        );
    }

    #[test]
    fn memory_cycles_return_within_ten_percent() {
        let mib = |m: u64| Some(m << 20);
        let ok = [mib(800), mib(830), mib(860), mib(870)];
        let (pass, increase) = memory_cycles_pass(&ok).unwrap();
        assert!(pass);
        assert!((increase - 70.0 / 800.0).abs() < 1e-9);
        // Dropping below the first is fine; growing past +10% is not.
        assert!(memory_cycles_pass(&[mib(800), mib(700)]).unwrap().0);
        assert!(
            !memory_cycles_pass(&[mib(800), mib(830), mib(881)])
                .unwrap()
                .0
        );
        assert!(
            memory_cycles_pass(&[mib(800), mib(880)]).unwrap().0,
            "exactly +10%"
        );
        // Too few or missing samples are not judged.
        assert_eq!(memory_cycles_pass(&[mib(800)]), None);
        assert_eq!(memory_cycles_pass(&[]), None);
        assert_eq!(memory_cycles_pass(&[mib(800), None]), None);
        assert_eq!(memory_cycles_pass(&[None, mib(800)]), None);
    }

    #[test]
    fn host_stalls_are_frames_over_a_second() {
        assert_eq!(host_stalls(&[]), (0, 0.0));
        assert_eq!(host_stalls(&[16.7, 999.0, 250.0]), (0, 0.0));
        assert_eq!(host_stalls(&[16.7, 1_000.5, 24_000.0, 33.0]), (2, 24_000.0));
        let line = host_stall_line("flight", &[16.7, 45_000.0]);
        assert!(
            line.contains("page paused or throttled?): 1, longest 45000 ms"),
            "{line}"
        );
    }

    #[test]
    fn first_entries_are_gated_on_the_web_only() {
        assert_eq!(first_entry_gate(Some(683), true), Some(true));
        assert_eq!(first_entry_gate(Some(WEB_GEN_TARGET_MS), true), Some(true));
        assert_eq!(
            first_entry_gate(Some(WEB_GEN_TARGET_MS + 1), true),
            Some(false)
        );
        assert_eq!(first_entry_gate(None, true), Some(false));
        assert_eq!(first_entry_gate(Some(9_000), false), None);
        assert_eq!(first_entry_gate(None, false), None);
    }

    #[test]
    fn the_bench_regions_are_pinned() {
        let names: Vec<_> = BENCH_REGIONS.iter().map(|r| r.name).collect();
        assert_eq!(
            names,
            [
                "Pangaea interior",
                "Red Sea",
                "Himalayas",
                "Indus tributaries",
                "Sundaland",
                "Japan",
                "Beringia",
                "Rockies ice margin",
                "Panama",
                "Indus at Mohenjo-daro, Mature Harappan",
                "Harappa on the Ravi, Mature Harappan",
                "New Orleans harbour, 1929",
                "Strait of Dover",
            ]
        );
        let arg = |lat_deg, lon_deg, years| RegionArg {
            lat_deg,
            lon_deg,
            years,
        };
        let args: Vec<_> = BENCH_REGIONS.iter().map(|r| r.arg).collect();
        assert_eq!(
            args,
            [
                arg(-22.0, -18.0, 250.0e6),
                // Ruling R30: a present-day coast at sea level 0 and BWh desert.
                arg(20.0, 37.5, 0.0),
                // Ruling R24: Everest (27.99, 86.93) is in the inner field.
                arg(28.0, 86.9, 0.0),
                // Rivers and lakes Task 10: the Jhelum and the Chenab out of the mountains.
                arg(32.5, 74.5, 0.0),
                // Ruling R26: 21 ka anomaly land and coast on the tropical shelf.
                arg(5.0, 107.0, 21_000.0),
                arg(36.0, 138.5, 1.0e6),
                // Ruling R25: 21 ka anomaly land and its coast; the ice margin under mountains.
                arg(62.0, -175.0, 21_000.0),
                arg(48.5, -113.5, 21_000.0),
                arg(9.0, -79.5, 3.0e6),
                // M5 Task 15: the Mature Harappan towns on the Indus and the Ravi (2260 BCE).
                arg(27.33, 68.14, 4_285.0),
                arg(30.63, 72.86, 4_285.0),
                // M5 Task 21: the harbour pose and the open-sea route.
                arg(29.95, -90.07, 97.0),
                arg(51.0, 1.4, 0.0),
            ]
        );
        // Only the Rockies are reached by a pan, from Beringia at the same snapshot.
        let pans: Vec<_> = BENCH_REGIONS.iter().map(|r| r.pan_from_previous).collect();
        assert_eq!(
            pans,
            [
                false, false, false, false, false, false, false, true, false, false, false, false,
                false
            ]
        );
        assert_eq!(BENCH_REGIONS[6].arg.years, BENCH_REGIONS[7].arg.years);
        assert_eq!(stop_count(&BENCH_REGIONS), 14);
        assert_eq!(after_region(0, 9, 10), Next::Region(1));
        assert_eq!(after_region(7, 9, 10), Next::Region(8));
        assert_eq!(after_region(8, 9, 10), Next::Cycle(0));
        assert_eq!(after_region(8, 9, 0), Next::Summary);
        assert_eq!(after_region(10, 11, 10), Next::Cycle(0));
        // A single-region run goes from its one region straight to the summary.
        assert_eq!(after_region(0, 1, 0), Next::Summary);
    }

    #[test]
    fn bench_regions_include_the_indus_tributaries() {
        let i = BENCH_REGIONS
            .iter()
            .position(|r| r.name == "Indus tributaries")
            .expect("the Indus tributaries are a bench region");
        assert_eq!(BENCH_REGIONS[i - 1].name, "Himalayas", "right after them");
        let indus = BENCH_REGIONS[i];
        assert_eq!(
            indus.arg,
            RegionArg {
                lat_deg: 32.5,
                lon_deg: 74.5,
                years: 0.0
            }
        );
        assert!(!indus.pan_from_previous);
        assert!(indus.flight_gated);
    }

    #[test]
    fn generation_excludes_the_pass_wait() {
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::region::grid::RegionSpec;
        // The region job already takes the wait out of `millis` (Task 4): the Red Sea's first
        // entry in a release session read `millis: 517, hydro_wait_ms: 1000`, so subtracting
        // the wait again reported 0 ms.
        let g = RegionGenerated {
            spec: RegionSpec::new(geo_to_render(latlon_to_geo(20.0, 37.5)), YearsBp(0.0), 1),
            millis: 517,
            tiles_fetched: 6,
            bytes_fetched: 733_137,
            frames_fetched: 1,
            fallback: false,
            hydro_wait_ms: 1_000,
            hydrology: true,
            apron_uses_overview: false,
            historical_biomes: false,
            prep_ms: Default::default(),
        };
        assert_eq!(generation_ms(&g), 517);
        // The wait never changes the figure.
        for hydro_wait_ms in [0, 400, 5_000] {
            assert_eq!(generation_ms(&RegionGenerated { hydro_wait_ms, ..g }), 517);
        }
    }

    #[test]
    fn only_the_red_sea_pangaea_harappa_and_the_boats_have_an_ungated_flight() {
        // Owner, 2026-11-25: their uncapped p95 is the terrain's cost (Red Sea 18.15 ms,
        // Pangaea 20.06 ms at 2560 x 1440); M5 Task 15: Harappa's flight is reported only;
        // M5 Task 21 (R47): so are the harbour and open-sea poses.
        // Every other region's flight gates.
        let gated: Vec<(&str, bool)> = BENCH_REGIONS
            .iter()
            .map(|r| (r.name, r.flight_gated))
            .collect();
        assert_eq!(
            gated,
            [
                ("Pangaea interior", false),
                ("Red Sea", false),
                ("Himalayas", true),
                ("Indus tributaries", true),
                ("Sundaland", true),
                ("Japan", true),
                ("Beringia", true),
                ("Rockies ice margin", true),
                ("Panama", true),
                // M5 Task 15: Mohenjo-daro's town gates; Harappa's flight is reported only.
                ("Indus at Mohenjo-daro, Mature Harappan", true),
                ("Harappa on the Ravi, Mature Harappan", false),
                // M5 Task 21 (R47): the harbour and open-sea poses are reported only.
                ("New Orleans harbour, 1929", false),
                ("Strait of Dover", false),
            ]
        );
        // A region picked with --region keeps its flight gated, even at the Red Sea's place.
        let red_sea = BENCH_REGIONS[1].arg;
        let single = RegionBenchConfig::single(60, true, red_sea);
        assert_eq!(single.regions.len(), 1);
        assert!(single.regions[0].flight_gated);
    }

    #[test]
    fn an_ungated_regions_flight_failure_does_not_fail_it() {
        // Ungated: a failing flight passes the region; the other gates still count.
        assert!(region_passes(false, false, false, true, None));
        assert!(!region_passes(false, false, false, false, None), "pan");
        assert!(
            !region_passes(false, false, false, true, Some(false)),
            "first entry on the web"
        );
        assert!(!region_passes(true, true, false, true, None), "failure");
        // Gated: a failing flight fails the region.
        assert!(!region_passes(false, false, true, true, None));
        assert!(region_passes(false, true, true, true, Some(true)));
        // The flight line says so.
        assert_eq!(flight_verdict_word(false, false), "FAIL (reported only)");
        assert_eq!(flight_verdict_word(true, false), "PASS (reported only)");
        assert_eq!(flight_verdict_word(false, true), "FAIL");
        assert_eq!(flight_verdict_word(true, true), "PASS");
    }

    #[test]
    fn the_summary_marks_an_ungated_flight_reported_only() {
        let entry = |measured, pass, gated, flight| {
            region_summary_entry("Red Sea", measured, pass, gated, flight)
        };
        // The region passes, its flight failed: the summary shows both.
        assert_eq!(
            entry(true, true, false, Some(false)),
            "Red Sea PASS (flight FAIL, reported only)"
        );
        assert_eq!(
            entry(true, true, false, Some(true)),
            "Red Sea PASS (flight PASS, reported only)"
        );
        // A gated region reads as before.
        assert_eq!(entry(true, true, true, Some(true)), "Red Sea PASS");
        assert_eq!(entry(true, false, true, Some(false)), "Red Sea FAIL");
        // Not run: nothing to mark.
        assert_eq!(entry(false, false, false, None), "Red Sea not run");
    }

    #[test]
    fn a_stopped_run_names_its_stops_the_pan_included() {
        let names = stop_names(&BENCH_REGIONS);
        assert_eq!(names.len(), stop_count(&BENCH_REGIONS));
        assert_eq!(names[6], "Beringia");
        assert_eq!(names[7], "globe pan Beringia -> Rockies ice margin");
        assert_eq!(names[8], "Rockies ice margin");
        // Stopped by the pan's region: the pan counts as a run stop.
        let stop = EarlyStop {
            stops_run: banner::stop_number(7, &BENCH_REGIONS),
            gate: "globe pan frame rate FAIL".to_string(),
        };
        let [at, run, skipped] = stopped_early_lines(&stop, &names, Some("the 10 memory cycles"));
        assert_eq!(
            at,
            "stopped early at stop 9 of 14, Rockies ice margin: globe pan frame rate FAIL; --keep-going runs every stop"
        );
        assert!(
            run.starts_with("stops run: 9 of 14: Pangaea interior, ")
                && run.ends_with(", Rockies ice margin"),
            "{run}"
        );
        assert_eq!(
            skipped,
            "stops skipped: 5: Panama, Indus at Mohenjo-daro, Mature Harappan, Harappa on the Ravi, Mature Harappan, New Orleans harbour, 1929, Strait of Dover; and the 10 memory cycles"
        );
        // The last stop: nothing skipped.
        let last = EarlyStop {
            stops_run: 14,
            gate: "x".to_string(),
        };
        assert_eq!(
            stopped_early_lines(&last, &names, None)[2],
            "stops skipped: 0: none"
        );
    }

    #[test]
    fn reports_say_whether_dunes_were_drawn() {
        assert_eq!(dunes_line(true), "dunes: on");
        assert_eq!(dunes_line(false), "dunes: off");
    }

    #[test]
    fn reports_say_which_noise_mode_was_drawn() {
        use crate::args::NoiseMode;
        let line = |q: NoiseQuality| noise_line(&q);
        assert_eq!(line(NoiseQuality::default()), "noise: adaptive");
        assert_eq!(
            line(NoiseQuality::new(NoiseMode::Full)),
            "noise: full (pinned)"
        );
        assert_eq!(
            line(NoiseQuality::new(NoiseMode::Simple)),
            "noise: simple (pinned)"
        );
        assert_eq!(line(NoiseQuality::pinned_at(0.0)), "noise: full (pinned)");
        assert_eq!(line(NoiseQuality::pinned_at(1.0)), "noise: simple (pinned)");
        assert_eq!(
            line(NoiseQuality::pinned_at(0.373)),
            "noise: pinned at 0.37"
        );
    }

    #[test]
    fn the_noise_header_line_follows_the_dunes_line() {
        use crate::args::NoiseMode;
        let mut out = vec!["system spans: x".to_string(), "other".to_string()];
        insert_settings_lines(
            &mut out,
            true,
            &NoiseQuality::new(NoiseMode::Full),
            &RenderScale::default(),
        );
        assert_eq!(
            out,
            [
                "system spans: x",
                "dunes: on",
                "noise: full (pinned)",
                "render scale: dynamic",
                "other"
            ]
        );
        let mut tally = ScaleTally::default();
        for s in [1.0, 0.9, 0.85, 0.85] {
            tally.record(s);
        }
        assert_eq!(
            scale_flight_line(&tally),
            "  render scale over flight frames: min 0.85, median 0.85, max 1.00, 2 switches"
        );
        assert_eq!(
            render_scale_line(&RenderScale::new(Some(0.5))),
            "render scale: pinned at 0.50"
        );
    }

    #[test]
    fn the_noise_flight_line_reports_share_mean_and_switches() {
        let mut tally = NoiseTally::default();
        for reduction in [0.0, 0.0, 0.5, 1.0, 1.0, 0.25, 0.0, 0.0] {
            tally.record(reduction);
        }
        assert_eq!(
            noise_flight_line(&tally),
            "  noise simplification: on for 50% of flight frames, mean 0.34, 2 switches"
        );
        assert_eq!(
            noise_flight_line(&NoiseTally::default()),
            "  noise simplification: on for 0% of flight frames, mean 0.00, 0 switches"
        );
    }

    #[test]
    fn single_config_flies_one_region_without_cycles() {
        let arg = RegionArg {
            lat_deg: 20.0,
            lon_deg: 37.5,
            years: 0.0,
        };
        let c = RegionBenchConfig::single(30, true, arg);
        assert_eq!(c.regions.len(), 1);
        assert_eq!(c.regions[0].name, "Chosen region");
        assert_eq!(c.regions[0].arg, arg);
        assert!(!c.regions[0].pan_from_previous);
        assert_eq!(c.cycles, 0);
        let bench = RegionBench::new(c.clone());
        assert_eq!(bench.stop_count(), 1);
        assert_eq!(bench.cycle_region(), None);
        assert_eq!(regions_line(&c), "regions: single (20, 37.5 at 0 years)");
        assert_eq!(
            regions_line(&RegionBenchConfig::new(30, true)),
            "regions: all 13"
        );
        // The full bench is unchanged.
        let full = RegionBench::new(RegionBenchConfig::new(30, true));
        assert_eq!(full.stop_count(), 14);
        assert_eq!(full.config.regions, BENCH_REGIONS.to_vec());
    }

    #[test]
    fn the_memory_cycles_re_enter_the_himalayas_by_name() {
        assert_eq!(CYCLE_REGION, "Himalayas");
        let cycled = cycle_region(&BENCH_REGIONS).unwrap();
        assert_eq!(BENCH_REGIONS[cycled].name, CYCLE_REGION);
        // Not the first region: the cycles must not depend on the order.
        assert_ne!(cycled, 0);
        assert!(BENCH_REGIONS[cycled].arg.years == 0.0);
    }

    /// M4 Task 13: the low-flight regions, pinned (plan values; the Carboniferous swamp at Task
    /// 9's land point), every flight gated but M5 Task 21's two, no pans, the cycles over the
    /// boreal forest.
    #[test]
    fn the_low_flight_regions_are_pinned() {
        let arg = |lat_deg, lon_deg, years| RegionArg {
            lat_deg,
            lon_deg,
            years,
        };
        let got: Vec<_> = LOW_FLIGHT_REGIONS
            .iter()
            .map(|r| (r.name, r.arg, r.flight_gated, r.pan_from_previous))
            .collect();
        assert_eq!(
            got,
            [
                ("Boreal Finland", arg(62.0, 27.0, 0.0), true, false),
                ("Amazon", arg(-3.5, -62.0, 0.0), true, false),
                ("Sonoran", arg(32.0, -112.5, 0.0), true, false),
                ("Alps scree", arg(46.5, 8.0, 0.0), true, false),
                (
                    "Carboniferous swamp",
                    arg(-13.0, -48.0, 310.0e6),
                    true,
                    false
                ),
                ("Ice-age Europe", arg(50.0, 15.0, 21_000.0), true, false),
                // M5 Task 15: the skims over a Mature Harappan village and Mohenjo-daro.
                (
                    "Village near Mohenjo-daro",
                    arg(27.30046, 68.07729, 4_285.0),
                    true,
                    false
                ),
                (
                    "Mohenjo-daro town",
                    arg(27.29365, 68.13889, 4_285.0),
                    true,
                    false
                ),
                // M5 Task 18: the densest town pose worldwide.
                (
                    "Ganges town near Patna",
                    arg(25.68683, 85.09301, 0.0),
                    true,
                    false
                ),
                // M5 Task 21 (R47): the harbour pose and the open-sea route, reported only.
                (
                    "New Orleans harbour, 1929",
                    arg(29.91442, -90.07, 97.0),
                    false,
                    false
                ),
                ("Strait of Dover", arg(51.0, 1.4, 0.0), false, false),
                ("Fuji crater", arg(35.361, 138.728, 0.), true, false),
                ("Crater Lake", arg(42.942, -122.107, 0.), true, false),
            ]
        );
        let config = RegionBenchConfig::low_flight(60, true);
        let bench = RegionBench::new(config.clone());
        assert_eq!(bench.cycle_region(), Some(0));
        assert_eq!(bench.cycle_region_name(), "Boreal Finland");
        assert_eq!(bench.name(), "low-flight bench");
        assert_eq!(bench.stop_count(), 13);
        assert!(bench.low.is_some());
        assert_eq!(regions_line(&config), "regions: all 13 (low-flight)");
        let single = RegionBenchConfig::low_flight_single(60, true, LOW_FLIGHT_REGIONS[2].arg);
        assert_eq!(single.path, PathKind::Low);
        assert_eq!(
            regions_line(&single),
            "regions: single (32, -112.5 at 0 years), low-flight"
        );
        // The region bench is unchanged.
        let high = RegionBench::new(RegionBenchConfig::new(60, true));
        assert_eq!(
            (high.name(), high.cycle_region_name()),
            ("region bench", "Himalayas")
        );
        assert!(high.low.is_none());
    }

    /// The `plants` line names the tier's ranges and caps: the web tier's in a Chrome run, so
    /// the owner can see its caps were active (M4 Task 13).
    #[test]
    fn the_plants_line_names_the_tier_and_its_caps() {
        let run = PlantRun {
            streamed: true,
            tiles_peak: 41,
            drawn_peak: [5_200, 2_100, 9_800, 340],
            caps_hit: [true, false, false, false],
            place_ms: vec![0.2, 0.4, 1.4],
            ..default()
        };
        let web = PlantSettings {
            tier: PlantTier::Web,
            mode: crate::region::GenMode::Budgeted {
                budget: crate::plants::tiles::web_plant_budget(),
            },
            caps: PlantTier::Web.caps(),
            crowds: false,
        };
        let lines = plants_lines(&run, Some(&web));
        assert_eq!(
            lines[0],
            "plants (web tier: ranges tree 700, shrub 150, ground 20, boulder 250 m; caps tree 6000, shrub 6000, ground 12000, boulder 3000): tiles shown peak 41; instances drawn peak tree 5200, shrub 2100, ground 9800, boulder 340; caps hit: tree; placement (main thread) median 0.400 ms, worst 1.400 ms"
        );
        assert!(lines[3].starts_with("  tile placement (time-boxed steps on the main thread): "));
        let native = PlantSettings {
            tier: PlantTier::Native,
            mode: crate::region::GenMode::Parallel,
            caps: PlantTier::Native.caps(),
            crowds: false,
        };
        let lines = plants_lines(&run, Some(&native));
        assert!(lines[0].starts_with("plants (native tier: ranges tree 1200, shrub 250, ground 35, boulder 400 m; caps tree 12000, shrub 12000, ground 30000, boulder 6000): "));
        assert!(lines[3].starts_with("  tile placement (worker tasks, off the main thread): "));
        assert_eq!(
            plants_lines(&PlantRun::default(), Some(&native)),
            ["plants: not streamed in this app"]
        );
        assert_eq!(
            msaa_line(Some(Msaa::Sample4)),
            "msaa: 4 samples (the plants' sample-mask dither assumes 4)"
        );
        assert_eq!(
            msaa_line(Some(Msaa::Off)),
            "msaa: 1 sample (the plants' sample-mask dither assumes 4)"
        );
    }

    /// The rock line shows its peaks, its streaming and its meshing, or says it isn't streamed
    /// (voxel tier Task 5).
    #[test]
    fn the_rock_line_shows_its_peaks_and_times() {
        let run = RockRun {
            streamed: true,
            tiles_peak: 9,
            features_peak: 14,
            triangles_peak: 21_000,
            stream_ms: vec![0.1, 0.3, 2.0],
            mesh_ms: vec![1.5, 4.0, 2.5],
        };
        assert_eq!(
            rock_line(&run),
            "rock (window 256 m): tiles shown peak 9; features peak 14; triangles peak 21000; streaming (main thread) median 0.300 ms, p95 2.000 ms, worst 2.000 ms; meshing 3 features, median 2.50 ms, worst 4.00 ms"
        );
        assert_eq!(
            rock_line(&RockRun::default()),
            "rock: not streamed in this app"
        );
    }

    #[test]
    fn the_pan_follows_the_great_circle_eased() {
        // The bench pans at the top of globe flight, the view nearest M1's orbit pan.
        assert_eq!(PAN_ALTITUDE_KM, GLOBE_MAX_ALTITUDE_KM);
        let from = (62.0, -175.0);
        let to = (48.5, -113.5);
        let dir = |f: GlobeFlight| f.dir;
        let (a, b) = (
            geo_to_render(latlon_to_geo(from.0, from.1)).0,
            geo_to_render(latlon_to_geo(to.0, to.1)).0,
        );
        let start = pan_globe(from, to, 955.0, 0.0);
        assert!((dir(start) - a).length() < 1e-9);
        assert_eq!(start.altitude_km, 955.0);
        let end = pan_globe(from, to, 955.0, PAN_SECS);
        assert!((dir(end) - b).length() < 1e-9);
        assert_eq!(pan_globe(from, to, 955.0, PAN_SECS + 3.0), end);
        // Heading along the arc, a unit tangent, all the way.
        for k in 0..=8 {
            let f = pan_globe(from, to, 955.0, PAN_SECS * f64::from(k) / 8.0);
            assert!((f.heading.length() - 1.0).abs() < 1e-9 && f.heading.dot(f.dir).abs() < 1e-9);
            let later = pan_globe(from, to, 955.0, PAN_SECS * (f64::from(k) + 0.5) / 8.0);
            if k < 8 {
                assert!((later.dir - f.dir).dot(f.heading) > 0.0, "{k}");
            }
        }
        // Halfway in time is halfway along the arc (the ease is symmetric).
        let mid = dir(pan_globe(from, to, 955.0, PAN_SECS / 2.0));
        assert!((mid.dot(a) - mid.dot(b)).abs() < 1e-9);
        assert!(
            (mid.normalize().dot(a.cross(b).normalize())).abs() < 1e-9,
            "on the great circle"
        );
        // Eased: the first tenth of the time covers under a tenth of the arc.
        let early = dir(pan_globe(from, to, 955.0, PAN_SECS / 10.0));
        let total = a.dot(b).acos();
        assert!(early.dot(a).clamp(-1.0, 1.0).acos() < 0.1 * total);
    }
}
