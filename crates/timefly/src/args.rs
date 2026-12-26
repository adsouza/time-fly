//! Launch arguments: one parser for native argv and the web URL query string.
//!
//! Flags: `--diagnostics-probe <mode>` (hidden), `--check-data[=DIR]` (hidden),
//! `--hydro-check[=OUT_DIR]` (hidden), `--scrub-bench`, `--region-bench`, `--low-flight-bench`,
//! `--journey-bench`, `--globe-bench`, `--offscreen`,
//! `--keep-going`, `--night`, `--no-dunes`, `--worker=0|1` (web), `--new-flight`, `--noise=full|simple`, `--render-scale=S`, `--target-fps N`,
//! `--controls=unity|minecraft`, `--ambient=on|off`,
//! `--window WxH`, `--async-threads N`,
//! `--region LAT,LON,AGE_YEARS`, `--view <link>` and `--from-shot <json>`. A value
//! may follow its flag as `--flag=value` or as the next argument; a next argument that starts
//! with `--` is the next flag, never a value.
//! `--check-data` and `--hydro-check` take their optional values only as `--flag=VALUE`.

use bevy::prelude::Resource;
use timefly_core::render_scale::RENDER_SCALE_PIN_MIN;
use timefly_core::{deep_time::YearsBp, geo::Coordinates};

/// Hidden `--diagnostics-probe` modes, for tests and the manual checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeMode {
    /// Panics before opening a window.
    Panic,
    /// Opens the window, renders a frame, then panics.
    PanicAfterFrame,
    /// Produces a WebGPU validation error on the real game device.
    #[cfg(target_arch = "wasm32")]
    RenderError,
    /// Loses the real game device, as Safari does when its graphics process ends.
    #[cfg(target_arch = "wasm32")]
    LostDevice,
    /// Calls `std::process::abort()`.
    Abort,
    /// Logs an error and exits cleanly.
    Error,
    /// Exits cleanly.
    Clean,
    /// Ends the `App` with `AppExit::Error`, as Bevy does after a render-thread panic or a
    /// wgpu error.
    ErrorExit,
}

impl ProbeMode {
    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "panic" => Self::Panic,
            "panic-after-frame" => Self::PanicAfterFrame,
            #[cfg(target_arch = "wasm32")]
            "render-error" => Self::RenderError,
            #[cfg(target_arch = "wasm32")]
            "lost-device" => Self::LostDevice,
            "abort" => Self::Abort,
            "error" => Self::Error,
            "clean" => Self::Clean,
            "error-exit" => Self::ErrorExit,
            _ => return None,
        })
    }

    /// Probes that never open a window run a headless `App`.
    pub fn is_headless(self) -> bool {
        match self {
            Self::PanicAfterFrame => false,
            #[cfg(target_arch = "wasm32")]
            Self::RenderError | Self::LostDevice => false,
            _ => true,
        }
    }
}

/// Which keys and mouse fly: the Unity-style controls (the default) or, opted into with
/// `--controls=minecraft` (web `?controls=minecraft`), Minecraft's.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum ControlScheme {
    /// Held `WASD` / `EQ` move, `Shift` boosts, Left/Middle-drag pans, Right-drag looks,
    /// `Alt`/`Option`+Left-drag orbits, scroll dollies along the view, and double-click flies to a
    /// place.
    #[default]
    Unity,
    /// Held `WASD` / `Space` / `Shift` move, `Ctrl` sprints, the grabbed mouse looks, `Esc`
    /// frees it, and a right-click flies to the place under the crosshair.
    Minecraft,
}

impl ControlScheme {
    /// The scheme that `C` switches to from this one.
    pub fn other(self) -> ControlScheme {
        match self {
            ControlScheme::Unity => ControlScheme::Minecraft,
            ControlScheme::Minecraft => ControlScheme::Unity,
        }
    }

    /// The word `--controls=` takes.
    pub fn parse(text: &str) -> Option<ControlScheme> {
        match text {
            "unity" => Some(ControlScheme::Unity),
            "minecraft" => Some(ControlScheme::Minecraft),
            _ => None,
        }
    }

    /// The scheme's name in logs and the launch flag.
    pub fn name(self) -> &'static str {
        match self {
            ControlScheme::Unity => "unity",
            ControlScheme::Minecraft => "minecraft",
        }
    }
}

/// What the game was asked to do at launch.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LaunchArgs {
    /// Requested historical map name language (web: `?map-language=de`).
    pub map_language: Option<String>,
    /// Hidden `--diagnostics-probe=<mode>` (web: `?diagnostics-probe=<mode>`).
    pub diagnostics_probe: Option<ProbeMode>,
    /// `--scrub-bench` (web: `?scrub-bench`): run the automated scrub benchmark and report.
    pub scrub_bench: bool,
    /// `--region-bench` (web: `?region-bench`): fly the scripted path in the eleven bench regions,
    /// then the enter/leave memory cycles, and report. It takes precedence over `--scrub-bench`.
    /// With `--region` it benches only that region: one flight, no globe pan or memory cycles.
    pub region_bench: bool,
    /// `--low-flight-bench` (web: `?low-flight-bench`, M4 Task 13): the region bench's stages
    /// and gates over the low path (descend, skim, weave, treetop, climb) in the eight low-flight
    /// regions. A bare flag. It takes precedence over the journey and scrub benches, the region
    /// bench over it; with `--region` it flies only that region.
    pub low_flight_bench: bool,
    /// `--journey-bench` (web: `?journey-bench`): from the globe, dive into a region, hop twice
    /// to its neighbours and climb back out, several times, and report. A bare flag. It takes
    /// precedence over the scrub bench, and the region bench over it.
    pub journey_bench: bool,
    /// `--globe-bench` (web: `?globe-bench`): hold the globe's fly over a few places at a ladder
    /// of altitudes down to the cloud and report the globe's frame and GPU times, patches and
    /// memory (`crate::bench::globe`). A bare flag. The region, low-flight and journey benches
    /// take precedence over it; it takes precedence over the scrub bench.
    pub globe_bench: bool,
    /// `--offscreen` (native only): draw into an image, not the window, which opens hidden
    /// ([`LaunchArgs::background`]), so a bench measures real frames with the screen locked or
    /// the window covered (`crate::bench::offscreen`). A bare flag.
    pub offscreen: bool,
    /// `--keep-going` (web: `?keep-going`): the benches run every stop even after a gate has
    /// failed, instead of stopping at the first failed gate. A bare flag.
    pub keep_going: bool,
    /// `--no-dunes` (web: `?no-dunes`): skip the terrain's dune shading, for slower machines.
    /// A bare flag: `--no-dunes=VALUE` is not it and goes to `unknown`.
    pub no_dunes: bool,
    /// Fixed regional night lighting for flight inspection (web: `?night`).
    pub night: bool,
    /// Web: `?worker=0` makes regions on the page's main thread, `?worker=1` in the region
    /// worker on any device (`region::worker`); unset, computers and devices with room for it do.
    pub worker: Option<bool>,
    /// `--new-flight` (web: `?new-flight`): start at the usual opening instead of where the
    /// player last left off (`crate::resume`). The saved flight is kept until this one saves
    /// over it. A bare flag.
    pub new_flight: bool,
    /// `--noise=full|simple` (web: `?noise=full|simple`): pin the terrain's adaptive noise
    /// simplification at full detail or fully simplified; absent, it adapts to the frame rate.
    /// A bad or missing value goes to `unknown`.
    pub noise: NoiseMode,
    /// `--render-scale=S` (web: `?render-scale=S`, M4 Task 13d): draw the region's 3D scene at a
    /// fixed `S` × the window's size, from `RENDER_SCALE_PIN_MIN` (0.25) to 1; absent, the scale
    /// adapts to the load. A bad or missing value goes to `unknown`.
    pub render_scale: Option<RenderScaleArg>,
    /// `--controls=unity|minecraft` (web: `?controls=minecraft`): which keys and mouse fly
    /// ([`ControlScheme`]); absent, the player's settings choose (`crate::settings`), else the
    /// Unity-style controls. A bad or missing value goes to `unknown`.
    pub controls: Option<ControlScheme>,
    /// `--ambient=on|off` (web: `?ambient=off`): whether the ambient sound beds (wind, water,
    /// the land's life, towns) and the music play this launch; absent, the player's settings choose
    /// (`"sound": {"ambient": …}`), else on. Not saved: `N` in play changes the remembered
    /// setting. A bad or missing value goes to `unknown`.
    pub ambient: Option<bool>,
    /// `--target-fps N`: the frame rate the benchmarks check their frames against.
    pub target_fps: Option<u32>,
    /// `--window WxH`: the window's size in logical pixels (native only): on a 2× display a
    /// 1280x720 window is 2560 × 1440 physical pixels.
    pub window: Option<(u32, u32)>,
    /// `--async-threads N`: the async compute pool's threads, from 1 to 64 (native only), in
    /// place of [`crate::task_pools`]' share of the cores; for comparing pool sizes.
    pub async_threads: Option<usize>,
    /// Hidden `--check-data[=DIR]` (native only): load the globe data headlessly and exit.
    pub check_data: Option<DataCheck>,
    /// Hidden `--hydro-check[=OUT_DIR]` (native only): the rivers' reality check, headless
    /// ([`crate::hydro_check`]).
    pub hydro_check: Option<HydroCheck>,
    /// Hidden `--bake-ridged-steps[=OUT_FILE]` (native only): bake the ridged steps from the
    /// region tiles ([`crate::ridged_bake`]).
    pub bake_ridged_steps: Option<RidgedBake>,
    /// `--region=LAT,LON,AGE_YEARS` (web: `?region=LAT,LON,AGE_YEARS`): enter the region centred
    /// there once the globe data is ready.
    pub region: Option<RegionArg>,
    /// `--view=CODE` (web: `?view=CODE`): open the view a shared link carries
    /// (`crate::session::snapshot::link`); natively the whole link will do. It takes
    /// precedence over `--region`, and `--from-shot` and the benches over it.
    pub view: Option<String>,
    /// `--from-shot <json>` (native only): start at a bug shot's pose, read from its sidecar
    /// (`crate::ui::bug_shot`) or from a shared link; it takes precedence over `--view` and
    /// `--region`, the benches over it.
    pub from_shot: Option<String>,
    /// Set by the capture tours, not a flag: open the window hidden and unfocused, so a tour
    /// that renders offscreen never shows a window or takes the focus (macOS: the app is not
    /// activated either). Native only.
    pub background: bool,
    /// Set by the capture tours, not a flag: make no sound and leave the audio device closed
    /// (`crate::audio`).
    pub silent: bool,
    /// Unrecognized arguments. Diagnostics log only their count because URL query
    /// values and command-line arguments can contain private data.
    pub unknown: Vec<String>,
}

/// How the terrain's paint noise is simplified (`--noise`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum NoiseMode {
    /// Fade the detail out under a sustained low frame rate and back in (the default).
    #[default]
    Adaptive,
    /// Always full detail.
    Full,
    /// Always simplified.
    Simple,
}

impl NoiseMode {
    /// The word `--noise=` takes for a pinned mode.
    fn parse(text: &str) -> Option<NoiseMode> {
        match text {
            "full" => Some(NoiseMode::Full),
            "simple" => Some(NoiseMode::Simple),
            _ => None,
        }
    }

    /// The mode's name in reports and sidecars.
    pub fn name(self) -> &'static str {
        match self {
            NoiseMode::Adaptive => "adaptive",
            NoiseMode::Full => "full",
            NoiseMode::Simple => "simple",
        }
    }
}

/// A fixed render scale (`--render-scale=`): finite, within `[RENDER_SCALE_PIN_MIN, 1]`.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RenderScaleArg(f32);

// `RenderScaleArg::parse` only builds finite values, so equality is reflexive.
impl Eq for RenderScaleArg {}

impl RenderScaleArg {
    fn parse(text: &str) -> Option<RenderScaleArg> {
        let s = text.trim().parse::<f32>().ok()?;
        (s.is_finite() && (RENDER_SCALE_PIN_MIN..=1.0).contains(&s)).then_some(RenderScaleArg(s))
    }

    /// The scale.
    pub fn get(self) -> f32 {
        self.0
    }
}

/// What `--check-data[=DIR]` checks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DataCheck {
    /// The bake's output folder (the one holding `manifest.json`), relative to the working
    /// directory; `None` checks the game's own `assets/data/globe`.
    pub dir: Option<String>,
}

/// What `--bake-ridged-steps[=OUT_FILE]` asks for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RidgedBake {
    /// Where the file goes, relative to the working directory; `None` for the source tree's
    /// `data/hydrology/ridged_steps.bin`.
    pub out: Option<String>,
}

/// What `--hydro-check[=OUT_DIR]` asks for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HydroCheck {
    /// Where the SVGs go, relative to the working directory; `None` for the working directory.
    pub out_dir: Option<String>,
}

const CHECK_DATA_FLAG: &str = "--check-data";
const HYDRO_CHECK_FLAG: &str = "--hydro-check";
const BAKE_RIDGED_FLAG: &str = "--bake-ridged-steps";
const PROBE_FLAG: &str = "--diagnostics-probe";
const BENCH_FLAG: &str = "--scrub-bench";
const REGION_BENCH_FLAG: &str = "--region-bench";
const LOW_FLIGHT_BENCH_FLAG: &str = "--low-flight-bench";
const JOURNEY_BENCH_FLAG: &str = "--journey-bench";
const GLOBE_BENCH_FLAG: &str = "--globe-bench";
const KEEP_GOING_FLAG: &str = "--keep-going";
const OFFSCREEN_FLAG: &str = "--offscreen";
const NO_DUNES_FLAG: &str = "--no-dunes";
const NEW_FLIGHT_FLAG: &str = "--new-flight";
const MAP_LANGUAGE_FLAG: &str = "--map-language";
const NOISE_FLAG: &str = "--noise";
const CONTROLS_FLAG: &str = "--controls";
const AMBIENT_FLAG: &str = "--ambient";
const RENDER_SCALE_FLAG: &str = "--render-scale";
const TARGET_FPS_FLAG: &str = "--target-fps";
const WINDOW_FLAG: &str = "--window";
const ASYNC_THREADS_FLAG: &str = "--async-threads";
const REGION_FLAG: &str = "--region";
const VIEW_FLAG: &str = "--view";
const FROM_SHOT_FLAG: &str = "--from-shot";

/// Where `--region` asks to go: an era-frame latitude and longitude (degrees, as the globe shows
/// them at that age) and an age in years before present.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RegionArg {
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub years: f64,
}

// `parse_region` only builds finite values, so equality is reflexive.
impl Eq for RegionArg {}

/// `LAT,LON,AGE_YEARS` with latitude in [−90, 90], longitude in [−180, 180] and the age in
/// [0, 540 Ma]; every value finite, whitespace around each allowed.
pub fn parse_region(text: &str) -> Option<RegionArg> {
    let values: Vec<f64> = text
        .split(',')
        .map(|v| v.trim().parse::<f64>().ok().filter(|v| v.is_finite()))
        .collect::<Option<_>>()?;
    let [lat_deg, lon_deg, years] = values[..] else {
        return None;
    };
    let (lat_deg, lon_deg) = Coordinates::degrees(lat_deg, lon_deg)?.lat_lon();
    Some(RegionArg {
        lat_deg,
        lon_deg,
        years: YearsBp::checked(years)?.0,
    })
}

/// `WxH` with both sides at least 1, e.g. `2560x1440`.
pub fn parse_window_size(text: &str) -> Option<(u32, u32)> {
    let (w, h) = text.split_once(['x', 'X'])?;
    let (w, h) = (w.parse::<u32>().ok()?, h.parse::<u32>().ok()?);
    (w > 0 && h > 0).then_some((w, h))
}

/// `on` or `off`.
fn parse_on_off(text: &str) -> Option<bool> {
    match text {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}

/// A frame rate from 1 to 1000.
fn parse_fps(text: &str) -> Option<u32> {
    text.parse::<u32>().ok().filter(|f| (1..=1000).contains(f))
}

/// A thread count from 1 to 64.
fn parse_threads(text: &str) -> Option<usize> {
    text.parse::<usize>().ok().filter(|n| (1..=64).contains(n))
}

impl LaunchArgs {
    /// Whether the launch runs one of the benchmarks (each turns vsync off natively and saves
    /// neither the window nor the flight).
    pub fn any_bench(&self) -> bool {
        self.scrub_bench
            || self.region_bench
            || self.low_flight_bench
            || self.journey_bench
            || self.globe_bench
    }
}

/// Parses native arguments, without the program name (`std::env::args().skip(1)`).
///
/// Anything this build does not understand, including a flag with a missing or malformed value
/// (an unknown probe mode, `--window 2560`), lands in [`LaunchArgs::unknown`] and changes nothing.
pub fn parse_launch_args<I: IntoIterator<Item = String>>(args: I) -> LaunchArgs {
    let mut parsed = LaunchArgs::default();
    let mut args = args.into_iter().peekable();
    while let Some(arg) = args.next() {
        if parsed.switch(&arg) || parsed.output_path(&arg) {
            continue;
        }
        let Some(flag) = VALUE_FLAGS
            .into_iter()
            .find(|f| arg == *f || arg.strip_prefix(f).is_some_and(|r| r.starts_with('=')))
        else {
            parsed.unknown.push(arg);
            continue;
        };
        let value = match arg.strip_prefix(flag).and_then(|v| v.strip_prefix('=')) {
            Some(value) => Some(value.to_string()),
            None => args.next_if(|next| !next.starts_with("--")),
        };
        if !value.as_deref().is_some_and(|v| parsed.set_value(flag, v)) {
            parsed.unknown.push(match value {
                Some(value) => format!("{flag}={value}"),
                None => arg,
            });
        }
    }
    parsed
}

/// The flags that take a value, as `--flag=value` or `--flag value`.
const VALUE_FLAGS: [&str; 12] = [
    PROBE_FLAG,
    NOISE_FLAG,
    CONTROLS_FLAG,
    AMBIENT_FLAG,
    MAP_LANGUAGE_FLAG,
    RENDER_SCALE_FLAG,
    TARGET_FPS_FLAG,
    WINDOW_FLAG,
    ASYNC_THREADS_FLAG,
    REGION_FLAG,
    VIEW_FLAG,
    FROM_SHOT_FLAG,
];

/// What an on-off flag sets.
type Switch = fn(&mut LaunchArgs);

/// The on-off flags, each with what it sets.
const SWITCHES: [(&str, Switch); 14] = [
    (BENCH_FLAG, |p| p.scrub_bench = true),
    (REGION_BENCH_FLAG, |p| p.region_bench = true),
    (JOURNEY_BENCH_FLAG, |p| p.journey_bench = true),
    (GLOBE_BENCH_FLAG, |p| p.globe_bench = true),
    (LOW_FLIGHT_BENCH_FLAG, |p| p.low_flight_bench = true),
    (KEEP_GOING_FLAG, |p| p.keep_going = true),
    (OFFSCREEN_FLAG, |p| {
        p.offscreen = true;
        p.background = true;
    }),
    ("--night", |p| p.night = true),
    (NO_DUNES_FLAG, |p| p.no_dunes = true),
    (NEW_FLIGHT_FLAG, |p| p.new_flight = true),
    (CHECK_DATA_FLAG, |p| {
        p.check_data = Some(DataCheck::default())
    }),
    (HYDRO_CHECK_FLAG, |p| {
        p.hydro_check = Some(HydroCheck::default())
    }),
    (BAKE_RIDGED_FLAG, |p| {
        p.bake_ridged_steps = Some(RidgedBake::default())
    }),
    ("--worker=0", |p| p.worker = Some(false)),
];

impl LaunchArgs {
    /// Sets an on-off flag (or `--worker=0`/`--worker=1`); whether `arg` was one. A malformed
    /// `--worker=` value is noted as unknown.
    fn switch(&mut self, arg: &str) -> bool {
        if let Some((_, set)) = SWITCHES.iter().find(|(flag, _)| *flag == arg) {
            set(self);
            return true;
        }
        let Some(value) = arg.strip_prefix("--worker=") else {
            return false;
        };
        match value {
            "1" => self.worker = Some(true),
            _ => self.unknown.push(arg.to_owned()),
        }
        true
    }

    /// Sets a tool's output path (`--bake-ridged=out`, `--hydro-check=dir`,
    /// `--check-data=dir`); whether `arg` was one. An empty path is noted as unknown.
    fn output_path(&mut self, arg: &str) -> bool {
        let path = |flag: &str| {
            arg.strip_prefix(flag)
                .and_then(|r| r.strip_prefix('='))
                .map(str::to_string)
        };
        let set = if let Some(out) = path(BAKE_RIDGED_FLAG) {
            (!out.is_empty()).then(|| {
                self.bake_ridged_steps = Some(RidgedBake { out: Some(out) });
            })
        } else if let Some(dir) = path(HYDRO_CHECK_FLAG) {
            (!dir.is_empty()).then(|| {
                self.hydro_check = Some(HydroCheck { out_dir: Some(dir) });
            })
        } else if let Some(dir) = path(CHECK_DATA_FLAG) {
            (!dir.is_empty()).then(|| {
                self.check_data = Some(DataCheck { dir: Some(dir) });
            })
        } else {
            return false;
        };
        if set.is_none() {
            self.unknown.push(arg.to_owned());
        }
        true
    }

    /// Sets the value `v` of `flag` (one of [`VALUE_FLAGS`]); whether it was a valid one.
    fn set_value(&mut self, flag: &str, v: &str) -> bool {
        match flag {
            PROBE_FLAG => ProbeMode::parse(v).map(|m| self.diagnostics_probe = Some(m)),
            MAP_LANGUAGE_FLAG => {
                valid_language_tag(v).then(|| self.map_language = Some(v.to_owned()))
            }
            NOISE_FLAG => NoiseMode::parse(v).map(|m| self.noise = m),
            CONTROLS_FLAG => ControlScheme::parse(v).map(|c| self.controls = Some(c)),
            AMBIENT_FLAG => parse_on_off(v).map(|on| self.ambient = Some(on)),
            RENDER_SCALE_FLAG => RenderScaleArg::parse(v).map(|s| self.render_scale = Some(s)),
            TARGET_FPS_FLAG => parse_fps(v).map(|f| self.target_fps = Some(f)),
            ASYNC_THREADS_FLAG => parse_threads(v).map(|n| self.async_threads = Some(n)),
            REGION_FLAG => parse_region(v).map(|r| self.region = Some(r)),
            VIEW_FLAG => (!v.is_empty()).then(|| self.view = Some(v.to_string())),
            FROM_SHOT_FLAG => (!v.is_empty()).then(|| self.from_shot = Some(v.to_string())),
            _ => parse_window_size(v).map(|s| self.window = Some(s)),
        }
        .is_some()
    }
}

/// A BCP 47-like language tag: alphanumeric parts joined by `-`, at most 35 bytes.
fn valid_language_tag(v: &str) -> bool {
    !v.is_empty()
        && v.len() <= 35
        && v.split('-')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// Builds [`LaunchArgs`] from a web URL query string (`location.search`, with or without the
/// leading `?`). `key=value` becomes `--key=value` and a bare `key` becomes `--key`; keys and
/// values are percent-decoded (`+` is a space). Two are the page's own: `graphics`, by which it has
/// picked this build (`packaging/web/index.html`), and `edges` (`smoothsEdgesAfter` in
/// `web_startup.js`).
pub fn parse_query_args(query: &str) -> LaunchArgs {
    let query = query.strip_prefix('?').unwrap_or(query);
    parse_launch_args(
        query
            .split('&')
            .filter(|pair| !pair.is_empty())
            .filter(|pair| {
                !["graphics=", "edges="]
                    .iter()
                    .any(|own| pair.starts_with(own))
            })
            .map(|pair| match pair.split_once('=') {
                Some((key, value)) => {
                    format!("--{}={}", percent_decode(key), percent_decode(value))
                }
                None => format!("--{}", percent_decode(pair)),
            }),
    )
}

/// Decodes `%XX` escapes and `+` (form encoding for a space). Malformed escapes are kept as
/// written; invalid UTF-8 is replaced.
pub fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let hex = |b: u8| char::from(b).to_digit(16).map(|d| d as u8);
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if let (Some(&h), Some(&l)) = (bytes.get(i + 1), bytes.get(i + 2))
                && let (Some(h), Some(l)) = (hex(h), hex(l)) =>
            {
                out.push(h * 16 + l);
                i += 3;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {

    #[test]
    fn historical_name_language_on_native_and_web() {
        assert_eq!(
            parse_launch_args(args(&["--map-language=zh-Hant"]))
                .map_language
                .as_deref(),
            Some("zh-Hant")
        );
        assert_eq!(
            parse_query_args("?map-language=ru").map_language.as_deref(),
            Some("ru")
        );
        assert!(parse_query_args("?map-language=").map_language.is_none());
    }

    #[test]
    fn night_preview_is_opt_in_on_native_and_web() {
        assert!(!parse_launch_args(args(&[])).night);
        assert!(parse_launch_args(args(&["--night"])).night);
        assert!(parse_query_args("?region=-8.058,114.242,0&night").night);
        assert!(!parse_query_args("?night=0").night);
    }

    #[test]
    fn the_region_worker_can_be_switched_on_the_web() {
        assert_eq!(parse_query_args("?worker=0").worker, Some(false));
        assert_eq!(parse_query_args("?worker=1").worker, Some(true));
        assert_eq!(parse_query_args("?night").worker, None);
        let bad = parse_query_args("?worker=yes");
        assert_eq!(bad.worker, None);
        assert_eq!(bad.unknown, vec!["--worker=yes".to_owned()]);
    }

    #[test]
    fn no_dunes_is_a_bare_flag() {
        assert!(parse_launch_args(args(&["--no-dunes"])).no_dunes);
        assert!(!parse_launch_args(args(&[])).no_dunes);
        let valued = parse_launch_args(args(&["--no-dunes=1"]));
        assert!(!valued.no_dunes);
        assert_eq!(valued.unknown, args(&["--no-dunes=1"]));
    }

    #[test]
    fn minecraft_controls_are_opt_in_on_native_and_web() {
        assert_eq!(parse_launch_args(args(&[])).controls, None);
        for list in [
            &["--controls=minecraft"][..],
            &["--controls", "minecraft"],
            &["--no-dunes", "--controls=minecraft"],
        ] {
            let parsed = parse_launch_args(args(list));
            assert_eq!(parsed.controls, Some(ControlScheme::Minecraft), "{list:?}");
            assert!(parsed.unknown.is_empty(), "{list:?}");
        }
        assert_eq!(
            parse_launch_args(args(&["--controls=unity"])).controls,
            Some(ControlScheme::Unity)
        );
        for q in ["?controls=minecraft", "?new-flight&controls=minecraft"] {
            assert_eq!(
                parse_query_args(q).controls,
                Some(ControlScheme::Minecraft),
                "{q}"
            );
        }
    }

    #[test]
    fn the_ambient_flag_turns_the_beds_on_or_off_on_native_and_web() {
        assert_eq!(parse_launch_args(args(&[])).ambient, None);
        for list in [&["--ambient=off"][..], &["--ambient", "off"]] {
            assert_eq!(
                parse_launch_args(args(list)).ambient,
                Some(false),
                "{list:?}"
            );
        }
        assert_eq!(
            parse_launch_args(args(&["--ambient=on"])).ambient,
            Some(true)
        );
        assert_eq!(parse_query_args("?ambient=off").ambient, Some(false));
        for list in [&["--ambient"][..], &["--ambient=quiet"], &["--ambient="]] {
            let parsed = parse_launch_args(args(list));
            assert_eq!(parsed.ambient, None, "{list:?}");
            assert_eq!(parsed.unknown.len(), 1, "{list:?}");
        }
    }

    #[test]
    fn a_bad_or_missing_controls_value_goes_to_unknown() {
        for list in [
            &["--controls=creative"][..],
            &["--controls"],
            &["--controls="],
        ] {
            let parsed = parse_launch_args(args(list));
            assert_eq!(parsed.controls, None, "{list:?}");
            assert_eq!(parsed.unknown.len(), 1, "{list:?}");
        }
        assert_eq!(parse_query_args("?controls").unknown.len(), 1);
        assert_eq!(parse_query_args("?controls=Minecraft").controls, None);
    }

    #[test]
    fn noise_mode_parses_natively() {
        assert_eq!(parse_launch_args(args(&[])).noise, NoiseMode::Adaptive);
        for (value, want) in [("full", NoiseMode::Full), ("simple", NoiseMode::Simple)] {
            let eq = parse_launch_args(args(&[&format!("--noise={value}")]));
            assert_eq!(eq.noise, want, "{value}");
            let next = parse_launch_args(args(&["--noise", value]));
            assert_eq!(next.noise, want, "{value}");
            assert!(eq.unknown.is_empty() && next.unknown.is_empty());
        }
    }

    #[test]
    fn a_render_scale_parses_natively_and_on_the_web() {
        assert_eq!(parse_launch_args(args(&[])).render_scale, None);
        for list in [
            &["--render-scale=0.75"][..],
            &["--render-scale", "0.75"][..],
        ] {
            let parsed = parse_launch_args(args(list));
            assert_eq!(parsed.render_scale.map(RenderScaleArg::get), Some(0.75));
            assert!(parsed.unknown.is_empty(), "{list:?}");
        }
        for q in [
            "?render-scale=0.5&region-bench",
            "?region-bench&render-scale=0.5",
        ] {
            let parsed = parse_query_args(q);
            assert_eq!(
                parsed.render_scale.map(RenderScaleArg::get),
                Some(0.5),
                "{q}"
            );
            assert!(parsed.region_bench, "{q}");
        }
        assert_eq!(
            parse_launch_args(args(&["--render-scale=1"]))
                .render_scale
                .map(RenderScaleArg::get),
            Some(1.0)
        );
        assert_eq!(
            parse_launch_args(args(&["--render-scale=0.25"]))
                .render_scale
                .map(RenderScaleArg::get),
            Some(0.25)
        );
    }

    #[test]
    fn a_bad_or_missing_render_scale_goes_to_unknown() {
        for (list, unknown) in [
            (&["--render-scale=0.2"][..], "--render-scale=0.2"),
            (&["--render-scale=1.5"][..], "--render-scale=1.5"),
            (&["--render-scale=NaN"][..], "--render-scale=NaN"),
            (&["--render-scale=big"][..], "--render-scale=big"),
            (&["--render-scale="][..], "--render-scale="),
            (&["--render-scale"][..], "--render-scale"),
        ] {
            let parsed = parse_launch_args(args(list));
            assert_eq!(parsed.render_scale, None, "{list:?}");
            assert_eq!(parsed.unknown, args(&[unknown]), "{list:?}");
        }
    }

    #[test]
    fn noise_mode_on_the_web_in_any_order() {
        for q in ["?region-bench&noise=full", "?noise=full&region-bench"] {
            let parsed = parse_query_args(q);
            assert!(
                parsed.region_bench && parsed.noise == NoiseMode::Full,
                "{q}"
            );
        }
        assert_eq!(parse_query_args("?noise=simple").noise, NoiseMode::Simple);
    }

    #[test]
    fn a_bad_or_missing_noise_value_goes_to_unknown() {
        for (list, unknown) in [
            (&["--noise=medium"][..], "--noise=medium"),
            (&["--noise="][..], "--noise="),
            (&["--noise"][..], "--noise"),
            (&["--noise", "Full"][..], "--noise=Full"),
        ] {
            let parsed = parse_launch_args(args(list));
            assert_eq!(parsed.noise, NoiseMode::Adaptive, "{list:?}");
            assert_eq!(parsed.unknown, args(&[unknown]), "{list:?}");
        }
        let web = parse_query_args("?noise=bogus");
        assert_eq!(web.noise, NoiseMode::Adaptive);
        assert_eq!(web.unknown, args(&["--noise=bogus"]));
    }

    #[test]
    fn new_flight_is_a_bare_flag_on_both_platforms() {
        assert!(parse_launch_args(args(&["--new-flight"])).new_flight);
        assert!(!parse_launch_args(args(&[])).new_flight);
        let valued = parse_launch_args(args(&["--new-flight=1"]));
        assert!(!valued.new_flight);
        assert_eq!(valued.unknown, args(&["--new-flight=1"]));
        assert!(parse_query_args("?new-flight").new_flight);
        assert!(parse_query_args("?no-dunes&new-flight").new_flight);
        assert!(!parse_query_args("?new-flight=true").new_flight);
    }

    #[test]
    fn no_dunes_on_the_web_in_any_order() {
        for q in ["?region-bench&no-dunes", "?no-dunes&region-bench"] {
            let parsed = parse_query_args(q);
            assert!(parsed.no_dunes && parsed.region_bench, "{q}");
        }
        assert!(!parse_query_args("?no-dunes=true").no_dunes);
    }

    #[test]
    fn keep_going_is_a_bare_flag_on_both_platforms() {
        let parsed = parse_launch_args(args(&["--region-bench", "--keep-going"]));
        assert!(parsed.keep_going && parsed.region_bench);
        assert!(parsed.unknown.is_empty(), "{:?}", parsed.unknown);
        assert!(!parse_launch_args(args(&["--region-bench"])).keep_going);
        let valued = parse_launch_args(args(&["--keep-going=1"]));
        assert!(!valued.keep_going);
        assert_eq!(valued.unknown, args(&["--keep-going=1"]));
        for q in ["?journey-bench&keep-going", "?keep-going&journey-bench"] {
            let parsed = parse_query_args(q);
            assert!(parsed.keep_going && parsed.journey_bench, "{q}");
        }
        assert!(!parse_query_args("?journey-bench").keep_going);
    }

    #[test]
    fn offscreen_is_a_bare_native_flag_that_hides_the_window() {
        let parsed = parse_launch_args(args(&["--globe-bench", "--offscreen"]));
        assert!(parsed.offscreen && parsed.background && parsed.globe_bench);
        let valued = parse_launch_args(args(&["--offscreen=1"]));
        assert!(!valued.offscreen && !valued.background);
        assert_eq!(valued.unknown, args(&["--offscreen=1"]));
    }

    #[test]
    fn globe_bench_is_a_bare_flag_on_both_platforms() {
        let parsed = parse_launch_args(args(&["--globe-bench"]));
        assert!(parsed.globe_bench && parsed.any_bench());
        assert!(!parsed.journey_bench && !parsed.scrub_bench);
        assert!(parsed.unknown.is_empty(), "{:?}", parsed.unknown);
        assert!(!parse_launch_args(args(&[])).any_bench());
        let valued = parse_launch_args(args(&["--globe-bench=1"]));
        assert!(!valued.globe_bench);
        assert_eq!(valued.unknown, args(&["--globe-bench=1"]));
        for q in ["?globe-bench&keep-going", "?keep-going&globe-bench"] {
            let parsed = parse_query_args(q);
            assert!(parsed.keep_going && parsed.globe_bench, "{q}");
        }
    }

    #[test]
    fn journey_bench_is_a_bare_flag() {
        let parsed = parse_launch_args(args(&["--journey-bench"]));
        assert!(parsed.journey_bench);
        assert!(!parsed.region_bench && !parsed.scrub_bench);
        assert!(parsed.unknown.is_empty(), "{:?}", parsed.unknown);
        assert!(!parse_launch_args(args(&[])).journey_bench);
        let valued = parse_launch_args(args(&["--journey-bench=1"]));
        assert!(!valued.journey_bench);
        assert_eq!(valued.unknown, args(&["--journey-bench=1"]));
        // Not a prefix match.
        let longer = parse_launch_args(args(&["--journey-benchmark"]));
        assert!(!longer.journey_bench);
        assert_eq!(longer.unknown, args(&["--journey-benchmark"]));
        // Vsync off on native, as the other benches, so frame times show the real cost.
        #[cfg(not(target_arch = "wasm32"))]
        assert_eq!(
            crate::primary_window(&parsed).present_mode,
            bevy::window::PresentMode::AutoNoVsync
        );
    }

    #[test]
    fn low_flight_bench_is_a_bare_flag_natively_and_on_the_web() {
        let parsed = parse_launch_args(args(&["--low-flight-bench", "--target-fps", "60"]));
        assert!(parsed.low_flight_bench);
        assert!(!parsed.region_bench && !parsed.journey_bench && !parsed.scrub_bench);
        assert!(parsed.unknown.is_empty(), "{:?}", parsed.unknown);
        assert!(!parse_launch_args(args(&[])).low_flight_bench);
        let valued = parse_launch_args(args(&["--low-flight-bench=1"]));
        assert!(!valued.low_flight_bench);
        assert_eq!(valued.unknown, args(&["--low-flight-bench=1"]));
        for q in [
            "?low-flight-bench&keep-going",
            "?keep-going&low-flight-bench",
        ] {
            let web = parse_query_args(q);
            assert!(web.low_flight_bench && web.keep_going, "{q}");
            assert!(web.unknown.is_empty(), "{q}: {:?}", web.unknown);
        }
        // Vsync off on native, as the other benches.
        #[cfg(not(target_arch = "wasm32"))]
        assert_eq!(
            crate::primary_window(&parsed).present_mode,
            bevy::window::PresentMode::AutoNoVsync
        );
    }

    #[test]
    fn journey_bench_on_the_web_in_any_order() {
        for q in [
            "?journey-bench&target-fps=30",
            "?target-fps=30&journey-bench",
        ] {
            let parsed = parse_query_args(q);
            assert!(parsed.journey_bench, "{q}");
            assert_eq!(parsed.target_fps, Some(30), "{q}");
            assert!(parsed.unknown.is_empty(), "{q}: {:?}", parsed.unknown);
        }
        assert!(!parse_query_args("?journey-bench=true").journey_bench);
    }

    #[test]
    fn region_bench_with_a_region_in_either_order() {
        for q in [
            "?region=20,37.5,0&region-bench",
            "?region-bench&region=20,37.5,0",
        ] {
            let p = parse_query_args(q);
            assert!(p.region_bench && p.region.is_some(), "{q}");
        }
        let bad = parse_launch_args(["--region-bench", "--region=200,0,0"].map(String::from));
        assert!(bad.region_bench && bad.region.is_none());
        assert_eq!(bad.unknown, vec!["--region=200,0,0".to_string()]);
    }

    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn no_args_is_default() {
        assert_eq!(parse_launch_args(args(&[])), LaunchArgs::default());
    }

    #[test]
    fn probe_with_equals() {
        let parsed = parse_launch_args(args(&["--diagnostics-probe=panic-after-frame"]));
        assert_eq!(parsed.diagnostics_probe, Some(ProbeMode::PanicAfterFrame));
        assert!(parsed.unknown.is_empty());
    }

    #[test]
    fn probe_with_separate_value() {
        let parsed = parse_launch_args(args(&["--diagnostics-probe", "abort"]));
        assert_eq!(parsed.diagnostics_probe, Some(ProbeMode::Abort));
    }

    #[test]
    fn every_probe_mode_parses() {
        for (text, mode) in [
            ("panic", ProbeMode::Panic),
            ("panic-after-frame", ProbeMode::PanicAfterFrame),
            ("abort", ProbeMode::Abort),
            ("error", ProbeMode::Error),
            ("clean", ProbeMode::Clean),
            ("error-exit", ProbeMode::ErrorExit),
        ] {
            let parsed = parse_launch_args(args(&[&format!("--diagnostics-probe={text}")]));
            assert_eq!(parsed.diagnostics_probe, Some(mode), "{text}");
        }
    }

    #[test]
    fn unknown_args_are_kept_for_a_warning() {
        let parsed = parse_launch_args(args(&[
            "--frobnicate",
            "-psn_0_123",
            "--diagnostics-probe=boom",
        ]));
        assert_eq!(parsed.diagnostics_probe, None);
        assert_eq!(
            parsed.unknown,
            args(&["--frobnicate", "-psn_0_123", "--diagnostics-probe=boom"])
        );
    }

    #[test]
    fn probe_flag_without_value_is_unknown() {
        let parsed = parse_launch_args(args(&["--diagnostics-probe"]));
        assert_eq!(parsed.diagnostics_probe, None);
        assert_eq!(parsed.unknown, args(&["--diagnostics-probe"]));
    }

    #[test]
    fn web_query_matches_native() {
        assert_eq!(
            parse_query_args("?diagnostics-probe=panic"),
            parse_launch_args(args(&["--diagnostics-probe=panic"]))
        );
        assert_eq!(parse_query_args(""), LaunchArgs::default());
        assert_eq!(
            parse_query_args("?graphics=webgl&edges=4x"),
            LaunchArgs::default()
        );
        assert_eq!(parse_query_args("?"), LaunchArgs::default());
    }

    #[test]
    fn probe_flag_does_not_swallow_the_next_flag() {
        let parsed = parse_launch_args(args(&["--diagnostics-probe", "--target-fps=30"]));
        assert_eq!(parsed.diagnostics_probe, None);
        assert_eq!(parsed.target_fps, Some(30));
        assert_eq!(parsed.unknown, args(&["--diagnostics-probe"]));
        let parsed = parse_launch_args(args(&["--diagnostics-probe", "clean", "--window"]));
        assert_eq!(parsed.diagnostics_probe, Some(ProbeMode::Clean));
        assert_eq!(parsed.unknown, args(&["--window"]));
    }

    #[test]
    fn web_query_values_are_percent_decoded() {
        assert_eq!(
            parse_query_args("?diagnostics-probe=panic%2Dafter%2Dframe").diagnostics_probe,
            Some(ProbeMode::PanicAfterFrame)
        );
        assert_eq!(
            parse_query_args("note=a+b%20c").unknown,
            args(&["--note=a b c"])
        );
    }

    #[test]
    fn percent_decoding() {
        assert_eq!(percent_decode("a%20b+c%2Fd%C3%A9"), "a b c/dé");
        // Malformed escapes stay as written.
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("%zz%4"), "%zz%4");
    }

    #[test]
    fn scrub_bench_flags() {
        let parsed = parse_launch_args(args(&[
            "--scrub-bench",
            "--target-fps",
            "60",
            "--window",
            "2560x1440",
        ]));
        assert!(parsed.scrub_bench);
        assert_eq!(parsed.target_fps, Some(60));
        assert_eq!(parsed.window, Some((2560, 1440)));
        assert!(parsed.unknown.is_empty(), "{:?}", parsed.unknown);

        let parsed = parse_launch_args(args(&["--window=1280x720", "--target-fps=30"]));
        assert_eq!(parsed.window, Some((1280, 720)));
        assert_eq!(parsed.target_fps, Some(30));
    }

    #[test]
    fn malformed_window_and_fps_are_rejected() {
        for bad in [
            "2560",
            "2560x",
            "x1440",
            "0x1440",
            "2560x-1",
            "axb",
            "2560x1440x2",
        ] {
            let parsed = parse_launch_args(args(&["--window", bad]));
            assert_eq!(parsed.window, None, "{bad}");
            assert_eq!(parsed.unknown, vec![format!("--window={bad}")], "{bad}");
        }
        let parsed = parse_launch_args(args(&["--target-fps=0", "--target-fps", "fast"]));
        assert_eq!(parsed.target_fps, None);
        assert_eq!(
            parsed.unknown,
            args(&["--target-fps=0", "--target-fps=fast"])
        );
        // A missing value: the next flag is not swallowed.
        let parsed = parse_launch_args(args(&["--window", "--scrub-bench"]));
        assert_eq!(parsed.window, None);
        assert!(parsed.scrub_bench);
        assert_eq!(parsed.unknown, args(&["--window"]));
    }

    #[test]
    fn async_threads_flag() {
        let parsed = parse_launch_args(args(&["--async-threads", "6", "--journey-bench"]));
        assert_eq!(parsed.async_threads, Some(6));
        assert!(parsed.journey_bench);
        assert!(parsed.unknown.is_empty(), "{:?}", parsed.unknown);
        let parsed = parse_launch_args(args(&["--async-threads=0", "--async-threads=65"]));
        assert_eq!(parsed.async_threads, None);
        assert_eq!(
            parsed.unknown,
            args(&["--async-threads=0", "--async-threads=65"])
        );
    }

    #[test]
    fn web_query_scrub_bench() {
        let parsed = parse_query_args("?scrub-bench&target-fps=30");
        assert!(parsed.scrub_bench);
        assert_eq!(parsed.target_fps, Some(30));
        assert!(parsed.unknown.is_empty());
    }

    #[test]
    fn hydro_check_flag() {
        let parsed = parse_launch_args(args(&["--hydro-check"]));
        assert_eq!(parsed.hydro_check, Some(HydroCheck { out_dir: None }));
        assert!(parsed.unknown.is_empty());
        let parsed = parse_launch_args(args(&["--hydro-check=/tmp/rc"]));
        assert_eq!(
            parsed.hydro_check,
            Some(HydroCheck {
                out_dir: Some("/tmp/rc".into())
            })
        );
        // The value only follows an `=`: a next argument is never taken.
        let parsed = parse_launch_args(args(&["--hydro-check", "out"]));
        assert_eq!(parsed.hydro_check, Some(HydroCheck { out_dir: None }));
        assert_eq!(parsed.unknown, args(&["out"]));
        for bad in ["--hydro-check=", "--hydro-checks"] {
            let parsed = parse_launch_args(args(&[bad]));
            assert_eq!(parsed.hydro_check, None);
            assert_eq!(parsed.unknown, args(&[bad]));
        }
    }

    #[test]
    fn bake_ridged_steps_flag() {
        let parsed = parse_launch_args(args(&["--bake-ridged-steps"]));
        assert_eq!(parsed.bake_ridged_steps, Some(RidgedBake { out: None }));
        assert!(parsed.unknown.is_empty());
        let parsed = parse_launch_args(args(&["--bake-ridged-steps=/tmp/r.bin"]));
        assert_eq!(
            parsed.bake_ridged_steps,
            Some(RidgedBake {
                out: Some("/tmp/r.bin".into())
            })
        );
        for bad in ["--bake-ridged-steps=", "--bake-ridged-stepss"] {
            let parsed = parse_launch_args(args(&[bad]));
            assert_eq!(parsed.bake_ridged_steps, None);
            assert_eq!(parsed.unknown, args(&[bad]));
        }
    }

    #[test]
    fn check_data_flag() {
        let parsed = parse_launch_args(args(&["--check-data"]));
        assert_eq!(parsed.check_data, Some(DataCheck { dir: None }));
        assert!(parsed.unknown.is_empty());
        let parsed = parse_launch_args(args(&["--check-data=crates/timefly/assets/data/globe"]));
        assert_eq!(
            parsed.check_data,
            Some(DataCheck {
                dir: Some("crates/timefly/assets/data/globe".to_string())
            })
        );
        // The value only comes with `=`: a following argument is not swallowed.
        let parsed = parse_launch_args(args(&["--check-data", "--scrub-bench"]));
        assert_eq!(parsed.check_data, Some(DataCheck { dir: None }));
        assert!(parsed.scrub_bench);
        let parsed = parse_launch_args(args(&["--check-data="]));
        assert_eq!(parsed.check_data, None);
        assert_eq!(parsed.unknown, args(&["--check-data="]));
        let parsed = parse_launch_args(args(&["--check-database"]));
        assert_eq!(parsed.check_data, None);
        assert_eq!(parsed.unknown, args(&["--check-database"]));
    }

    #[test]
    fn region_flag() {
        let want = Some(RegionArg {
            lat_deg: 46.5,
            lon_deg: 10.0,
            years: 0.0,
        });
        assert_eq!(
            parse_launch_args(args(&["--region=46.5,10,0"])).region,
            want
        );
        let parsed = parse_launch_args(args(&["--region", "46.5,10,0"]));
        assert_eq!(parsed.region, want);
        assert!(parsed.unknown.is_empty(), "{:?}", parsed.unknown);
        // Negative values are values, not flags; whitespace around a number is allowed.
        let parsed = parse_launch_args(args(&["--region", "-33.9, -151.25 ,2.5e8"]));
        assert_eq!(
            parsed.region,
            Some(RegionArg {
                lat_deg: -33.9,
                lon_deg: -151.25,
                years: 2.5e8,
            })
        );
        // The edges of each range are accepted.
        assert!(parse_region("90,180,540000000").is_some());
        assert!(parse_region("-90,-180,0").is_some());
    }

    #[test]
    fn from_shot_flag() {
        let path = "/Users/me/Pictures/Time Fly/timefly_20261126-143005_22.870N_71.420E.json";
        for argv in [
            vec![format!("--from-shot={path}")],
            vec!["--from-shot".into(), path.into()],
        ] {
            let parsed = parse_launch_args(argv);
            assert_eq!(parsed.from_shot.as_deref(), Some(path));
            assert!(parsed.unknown.is_empty(), "{:?}", parsed.unknown);
        }
        // With no value it is unknown and does nothing; the next flag is never its value.
        let parsed = parse_launch_args(args(&["--from-shot", "--no-dunes"]));
        assert_eq!(parsed.from_shot, None);
        assert!(parsed.no_dunes);
        assert_eq!(parsed.unknown, args(&["--from-shot"]));
        assert_eq!(parse_launch_args(args(&["--from-shot="])).from_shot, None);
    }

    #[test]
    fn a_shared_view_opens_on_native_and_web() {
        for parsed in [
            parse_launch_args(args(&["--view=AbC-_9~22.870N_h047"])),
            parse_launch_args(args(&["--view", "AbC-_9~22.870N_h047"])),
            parse_query_args("?night&view=AbC-_9~22.870N_h047"),
            // A chat program that escapes the tilde.
            parse_query_args("?view=AbC-_9%7E22.870N_h047"),
        ] {
            assert_eq!(parsed.view.as_deref(), Some("AbC-_9~22.870N_h047"));
            assert!(parsed.unknown.is_empty(), "{:?}", parsed.unknown);
        }
        assert_eq!(parse_query_args("?view=").view, None);
        assert_eq!(parse_query_args("?view").view, None);
    }

    #[test]
    fn malformed_region_is_rejected() {
        for bad in [
            "46.5,10",
            "46.5,10,0,1",
            "a,b,c",
            "46.5,,0",
            "",
            "90.5,0,0",
            "0,180.5,0",
            "0,0,-1",
            "0,0,540000001",
            "NaN,0,0",
            "0,inf,0",
        ] {
            let parsed = parse_launch_args(args(&[&format!("--region={bad}")]));
            assert_eq!(parsed.region, None, "{bad}");
            assert_eq!(parsed.unknown, vec![format!("--region={bad}")], "{bad}");
        }
        // A missing value: the next flag is not swallowed.
        let parsed = parse_launch_args(args(&["--region", "--scrub-bench"]));
        assert_eq!(parsed.region, None);
        assert!(parsed.scrub_bench);
        assert_eq!(parsed.unknown, args(&["--region"]));
    }

    #[test]
    fn web_query_region() {
        let want = parse_launch_args(args(&["--region=46.5,10,21000"])).region;
        assert!(want.is_some());
        assert_eq!(parse_query_args("?region=46.5,10,21000").region, want);
        assert_eq!(parse_query_args("?region=46.5%2C10%2C21000").region, want);
        let parsed = parse_query_args("?region=north");
        assert_eq!(parsed.region, None);
        assert_eq!(parsed.unknown, args(&["--region=north"]));
    }

    /// `--region` and `?region=` start directly in a region; a malformed value is ignored and
    /// lands in `unknown`, which the session start-up logs as a `warn` (by count only).
    #[test]
    fn region_arg_parses() {
        let want = Some(RegionArg {
            lat_deg: -22.0,
            lon_deg: -18.0,
            years: 250e6,
        });
        for native in [
            args(&["--region=-22,-18,250000000"]),
            args(&["--region", "-22,-18,2.5e8"]),
            args(&["--scrub-bench", "--region= -22 , -18 , 250000000 "]),
        ] {
            let parsed = parse_launch_args(native.clone());
            assert_eq!(parsed.region, want, "{native:?}");
            assert!(parsed.unknown.is_empty(), "{native:?}");
        }
        for web in [
            "?region=-22,-18,250000000",
            "region=-22%2C-18%2C2.5e8",
            "?scrub-bench&region=-22,-18,250000000",
        ] {
            assert_eq!(parse_query_args(web).region, want, "{web}");
        }
        for bad in ["--region=-22,-18", "--region=north", "--region=0,0,6e8"] {
            let parsed = parse_launch_args(args(&[bad]));
            assert_eq!(parsed.region, None, "{bad}");
            assert_eq!(parsed.unknown, args(&[bad]), "{bad}");
        }
        let parsed = parse_query_args("?region=0,200,0");
        assert_eq!(parsed.region, None);
        assert_eq!(parsed.unknown, args(&["--region=0,200,0"]));
    }

    #[test]
    fn web_query_unknown_keys() {
        let parsed = parse_query_args("utm_source=x&diagnostics-probe=clean&debug");
        assert_eq!(parsed.diagnostics_probe, Some(ProbeMode::Clean));
        assert_eq!(parsed.unknown, args(&["--utm_source=x", "--debug"]));
    }
}

/// The parser's rules over generated command lines (the examples above pin particular ones).
#[cfg(test)]
mod properties {
    use super::*;
    use proptest::prelude::*;

    /// Every flag this build knows, without its `--`.
    const KEYS: [&str; 18] = [
        "check-data",
        "hydro-check",
        "bake-ridged-steps",
        "diagnostics-probe",
        "scrub-bench",
        "region-bench",
        "low-flight-bench",
        "journey-bench",
        "globe-bench",
        "keep-going",
        "no-dunes",
        "noise",
        "render-scale",
        "target-fps",
        "window",
        "region",
        "view",
        "from-shot",
    ];

    /// A flag's key: mostly a known one, sometimes a near miss or anything at all.
    fn key() -> impl Strategy<Value = String> {
        prop_oneof![
            6 => prop::sample::select(KEYS.to_vec()).prop_map(str::to_string),
            1 => prop::sample::select(KEYS.to_vec()).prop_map(|k| format!("{k}x")),
            1 => "[a-z_-]{1,12}",
        ]
    }

    /// A value: often one some flag accepts, sometimes empty or any text (`&`, `=`, `%`, `+`
    /// and non-ASCII included).
    fn value() -> impl Strategy<Value = String> {
        prop_oneof![
            prop::sample::select(vec![
                "panic",
                "clean",
                "error",
                "full",
                "simple",
                "adaptive",
                "0.75",
                "1",
                "0.1",
                "60",
                "0",
                "1001",
                "2560x1440",
                "0x10",
                "10,20,1000",
                "91,0,0",
                "-5,180,5e8",
                "shot.json",
                "out/dir",
            ])
            .prop_map(str::to_string),
            Just(String::new()),
            any::<String>(),
        ]
    }

    /// A flag, bare or with a value.
    fn flag() -> impl Strategy<Value = (String, Option<String>)> {
        (key(), prop::option::of(value()))
    }

    /// The flag as one native argument (`--key` or `--key=value`).
    fn native((key, value): &(String, Option<String>)) -> String {
        match value {
            Some(v) => format!("--{key}={v}"),
            None => format!("--{key}"),
        }
    }

    /// Escapes everything but unreserved characters, as a browser's `URLSearchParams` would.
    fn percent_encode(text: &str) -> String {
        text.bytes()
            .map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    char::from(b).to_string()
                }
                _ => format!("%{b:02X}"),
            })
            .collect()
    }

    /// The flags as a web query string.
    fn query(flags: &[(String, Option<String>)]) -> String {
        let pairs: Vec<String> = flags
            .iter()
            .map(|(key, value)| match value {
                Some(v) => format!("{}={}", percent_encode(key), percent_encode(v)),
                None => percent_encode(key),
            })
            .collect();
        format!("?{}", pairs.join("&"))
    }

    /// `parsed` with its unknown arguments sorted, so two orders of the same flags compare.
    fn sorted(mut parsed: LaunchArgs) -> LaunchArgs {
        parsed.unknown.sort();
        parsed
    }

    proptest! {
        /// The web reads a query string exactly as the native build reads the same flags.
        #[test]
        fn the_web_query_parses_as_the_native_arguments(
            flags in prop::collection::vec(flag(), 0..8),
        ) {
            prop_assert_eq!(
                parse_query_args(&query(&flags)),
                parse_launch_args(flags.iter().map(native))
            );
        }

        /// Distinct flags mean the same in any order.
        #[test]
        fn distinct_flags_parse_the_same_in_any_order(
            (flags, shuffled) in prop::collection::btree_map(key(), prop::option::of(value()), 0..8)
                .prop_flat_map(|m| {
                    let flags: Vec<_> = m.into_iter().collect();
                    (Just(flags.clone()), Just(flags).prop_shuffle())
                }),
        ) {
            prop_assert_eq!(
                sorted(parse_launch_args(flags.iter().map(native))),
                sorted(parse_launch_args(shuffled.iter().map(native)))
            );
        }

        /// Decoding undoes a browser's encoding of any text.
        #[test]
        fn percent_decoding_undoes_encoding(text in any::<String>()) {
            prop_assert_eq!(percent_decode(&percent_encode(&text)), text);
        }

        /// Nothing a user or a URL passes makes the parsers panic.
        #[test]
        fn any_input_parses_without_panicking(
            argv in prop::collection::vec(any::<String>(), 0..8),
            query in any::<String>(),
        ) {
            let _ = parse_launch_args(argv);
            let _ = parse_query_args(&query);
            let _ = percent_decode(&query);
        }
    }
}
