//! The region view's dynamic render scale (M4 Task 13d): the pure controller.
//!
//! The region camera draws its 3D scene at `s` × the window's size and a final pass stretches it
//! to the window (the shell's `terrain::render_scale`). [`RenderScaleController`] chooses `s` from
//! the load: the latest GPU frame time, or the frame time where the GPU timer gives none,
//! against the frame budget (16.67 ms at 60 fps).
//!
//! **Signal.** Loads are averaged over [`LOAD_WINDOW_SECS`] windows ([`LoadWindow`]), each
//! sample capped at [`SAMPLE_CAP`] × the budget and each frame's time step at one window, so one
//! hitch moves one window by a fraction of the budget and never decides a change alone.
//!
//! **Down.** A window is over budget when its mean is above [`DROP_ABOVE`] × the budget
//! ([`DROP_ABOVE_PACED`] for a display-paced frame time, whose vsync jitter sits on the budget
//! itself, and of the display's interval where that is longer: [`over_budget`]). An over-budget score of [`DROP_SECS`] drops the scale (each over-budget
//! window adds its length, each other window takes back [`OVER_DECAY`] of its length),
//! but only while the caller allows it (`may_drop`: the ladder simplifies the terrain noise
//! first). A drop on GPU readings aims the load at [`DROP_AIM`] × the budget through the pixel
//! model (cost ∝ s²): the new scale is `s · √(aim / load)` rounded up to a step, at least one
//! step and at most [`MAX_DROP_STEPS`]. A real frame has a fixed part that does not shrink with
//! the pixels, so the model under-drops and the scale reaches the budget from above, never
//! overshooting into a raise. Any other evidence takes **one step**: a paced frame time (a load
//! just over a whole number of display intervals reads the next one: 34 ms reads 50 at 60 Hz),
//! an uncapped frame time (CPU and GPU together), or GPU readings mostly at [`SAMPLE_CAP`]
//! (stalls, not pixels). Task 13d's entry overshoot to 0.60 came from those.
//!
//! **Up.** A window has room for a raise when its mean, times the next step's pixel ratio
//! `((s + step) / s)²` (the most a step can cost, with no fixed part), is under [`RAISE_AIM`] ×
//! the budget. [`RAISE_SECS`] of such windows raise the scale one step. Since a raise lands at
//! most at `RAISE_AIM` × the budget, 10 % under the drop threshold, a raise never causes the
//! next drop: the controller does not oscillate.
//!
//! **Display pacing.** A paced frame time (vsync natively, `requestAnimationFrame` on the web)
//! reads the display's interval at any load under it, so where the interval is the budget the
//! raise test never passes. There the controller probes: after [`PROBE_SECS`] at a reduced scale
//! with no over-budget window it raises one step anyway. The probe stays pending until a full
//! wait of quiet (no over-budget window) has passed after it: only then it holds and the wait
//! goes back to [`PROBE_SECS`]. Any drop while it is pending is a failed probe: one step back
//! and twice the wait (up to [`PROBE_MAX_SECS`]). So a load over budget in about half its windows
//! at the probed step, which builds the leaky score slowly, still counts as a failure rather than
//! an aimed drop: no sawtooth. Where the display is faster than the budget (the web's 30 fps
//! budget on a 60 Hz display) the ordinary raise works from the frame time alone.
//!
//! Changes are whole steps of [`RENDER_SCALE_STEP`] within `[RENDER_SCALE_MIN, 1]`, at least
//! [`MIN_CHANGE_SECS`] apart, and every sustain restarts after a change (the window that saw the
//! change is not evidence for the next one).

/// Default frame-rate targets (spec): 60 fps on desktop, 30 fps in the browser. The quality
/// ladder's frame budget and the benches both key on these.
pub const NATIVE_TARGET_FPS: u32 = 60;
pub const WEB_TARGET_FPS: u32 = 30;

/// The lowest scale the controller chooses: a quarter of the pixels. The Amazon canopy at
/// 2560 × 1440 needs about 0.75 on an Apple M4 (5.3 ms fixed plus 16 ms per full frame of
/// pixels); the floor leaves room for slower GPUs without going soft enough to blur the HUD's
/// world.
pub const RENDER_SCALE_MIN: f32 = 0.5;
/// Lowest scale the dynamic controller may choose on mobile WebGL2: still over 1× CSS pixels on a
/// 3× DPR phone, while cutting fillrate and offscreen framebuffer memory far below 0.50.
pub const WEBGL_MOBILE_RENDER_SCALE_MIN: f32 = 0.35;
/// Target effective DPR for mobile WebGL2's initial dynamic render scale.
pub const WEBGL_MOBILE_TARGET_DPR: f32 = 1.5;
/// Highest initial dynamic render scale on mobile WebGL2.
pub const WEBGL_MOBILE_START_SCALE_MAX: f32 = 0.75;
/// The scale moves in steps of this: about 8 % of the pixels near 0.8, a little over a
/// millisecond of the canopy's cost, so the scale settles near the budget without
/// reallocating the targets every frame.
pub const RENDER_SCALE_STEP: f32 = 0.05;
/// Steps per unit of scale (`1 / RENDER_SCALE_STEP`), so scales are exact fractions.
pub const STEPS_PER_UNIT: u8 = 20;
/// Steps from 1.0 down to [`RENDER_SCALE_MIN`].
pub const SCALE_STEPS: u8 = 10;
/// The lowest scale `--render-scale=` accepts (a bench or capture may want less than the
/// controller's floor).
pub const RENDER_SCALE_PIN_MIN: f32 = 0.25;
/// Loads are averaged over windows this long (the noise simplification's sample length).
pub const LOAD_WINDOW_SECS: f32 = 0.25;
/// A sample counts at most this many budgets: a hitch moves its window, not the decision.
pub const SAMPLE_CAP: f32 = 2.0;
/// A window over this share of the budget is over budget.
pub const DROP_ABOVE: f32 = 1.0;
/// The same for a display-paced frame time: its jitter around the vsync interval is not load.
pub const DROP_ABOVE_PACED: f32 = 1.05;
/// The over-budget score (s) that drops the scale: 1.5 s of over-budget windows in a row, or
/// longer where windows under the budget come between them.
pub const DROP_SECS: f32 = 1.5;
/// A window not over budget takes back this share of its length from the over-budget score, so
/// a load that is over the budget in most windows but never for 1.5 s in a row still drops
/// (Task 13d's Amazon 100 m run sat at 16.8 ms of GPU, 0.9 scale, for 28 s with consecutive
/// windows), while one under it in most windows (the Alps at 20 m, 16.2 ms) never does.
pub const OVER_DECAY: f32 = 0.5;
/// A drop aims the load at this share of the budget (through the pixel model).
pub const DROP_AIM: f32 = 0.85;
/// The most steps one drop takes.
pub const MAX_DROP_STEPS: u8 = 4;
/// A raise needs the load, times the next step's pixel ratio, under this share of the budget.
pub const RAISE_AIM: f32 = 0.9;
/// Seconds of consecutive windows with room that raise the scale one step.
pub const RAISE_SECS: f32 = 2.0;
/// No two changes closer together than this.
pub const MIN_CHANGE_SECS: f32 = 1.0;
/// Display-paced: seconds at a reduced scale with no over-budget window before a probe raise.
pub const PROBE_SECS: f32 = 8.0;
/// The longest wait between probes, after failed ones.
pub const PROBE_MAX_SECS: f32 = 64.0;
/// How long (s) frames of twice the budget or more take to drop a hasty controller's scale
/// ([`RenderScaleController::hasty`]), and the least time between two of its drops: two frames of a second each.
pub const HASTY_DROP_SECS: f32 = 0.5;
/// A drop's aim is trusted only if at most this share of its samples sat at [`SAMPLE_CAP`].
pub const CAPPED_SHARE_MAX: f32 = 0.5;

/// The scale at `step` steps below 1.0.
pub fn scale_at_step(step: u8) -> f32 {
    f32::from(STEPS_PER_UNIT - step.min(STEPS_PER_UNIT)) / f32::from(STEPS_PER_UNIT)
}

/// Initial dynamic render scale for mobile WebGL2 given the browser's `device_pixel_ratio`.
/// Caps effective DPR near [`WEBGL_MOBILE_TARGET_DPR`] (e.g. 0.50 on a 3× phone, 0.75 on a 2×
/// phone) so high-DPR phones never allocate full-resolution 3D render targets on frame 1.
pub fn webgl_mobile_start_scale(device_pixel_ratio: f32) -> f32 {
    if !device_pixel_ratio.is_finite() || device_pixel_ratio <= 1.0 {
        return WEBGL_MOBILE_START_SCALE_MAX;
    }
    (WEBGL_MOBILE_TARGET_DPR / device_pixel_ratio)
        .clamp(WEBGL_MOBILE_RENDER_SCALE_MIN, WEBGL_MOBILE_START_SCALE_MAX)
}

/// Where a frame's load was read.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum LoadSource {
    /// The GPU frame timer: the GPU's own time, headroom included.
    Gpu,
    /// An uncapped frame time (no vsync): GPU and CPU together.
    Frame,
    /// A frame time paced by a display of this interval (vsync natively, the browser's
    /// animation frame on the web): it cannot read under the interval, and a frame just over a
    /// whole number of intervals reads the next one.
    Paced { display_ms: f32 },
}

/// One frame's load (ms) and where it was read.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct FrameLoad {
    pub ms: f32,
    pub source: LoadSource,
}

impl FrameLoad {
    pub fn gpu(ms: f32) -> FrameLoad {
        FrameLoad {
            ms,
            source: LoadSource::Gpu,
        }
    }

    pub fn frame(ms: f32) -> FrameLoad {
        FrameLoad {
            ms,
            source: LoadSource::Frame,
        }
    }

    pub fn paced(ms: f32, display_ms: f32) -> FrameLoad {
        FrameLoad {
            ms,
            source: LoadSource::Paced { display_ms },
        }
    }

    /// The pacing display's interval, for a paced frame time.
    pub fn display_ms(&self) -> Option<f32> {
        match self.source {
            LoadSource::Paced { display_ms } => Some(display_ms),
            LoadSource::Gpu | LoadSource::Frame => None,
        }
    }
}

/// A finished window's mean load.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct WindowLoad {
    /// The mean of its samples (each capped at [`SAMPLE_CAP`] × the budget), ms.
    pub mean_ms: f32,
    /// The window's length (s).
    pub secs: f32,
    /// The longest display interval among its paced samples, if any sample was paced.
    pub display_ms: Option<f32>,
    /// Whether every sample came from the GPU timer.
    pub gpu_only: bool,
    /// The share of its samples at the cap (`SAMPLE_CAP` × the budget or more).
    pub capped_share: f32,
}

impl WindowLoad {
    /// Whether any of its samples was a paced frame time.
    pub fn paced(&self) -> bool {
        self.display_ms.is_some()
    }
}

/// Whether a window's load is over the budget ([`DROP_ABOVE`], or [`DROP_ABOVE_PACED`] for a
/// paced frame time): the one test both rungs of the ladder use. A paced window is judged
/// against the slower of the budget and its display's interval: a display slower than the budget
/// (50 Hz at a 60 fps budget) reads its own interval however light the scene, and that is not
/// load (final review Minor 1: it ratcheted the scale to [`RENDER_SCALE_MIN`]).
pub fn over_budget(window: &WindowLoad, budget_ms: f32) -> bool {
    match window.display_ms {
        Some(display) => window.mean_ms > DROP_ABOVE_PACED * budget_ms.max(display),
        None => window.mean_ms > DROP_ABOVE * budget_ms,
    }
}

/// Averages frame loads over [`LOAD_WINDOW_SECS`] windows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LoadWindow {
    sum_ms: f32,
    samples: u32,
    capped: u32,
    secs: f32,
    display_ms: Option<f32>,
    not_gpu: bool,
}

impl LoadWindow {
    /// Adds a frame of `dt_s` seconds (at most one window counts) and its load, if any. Returns
    /// the window's mean once it is [`LOAD_WINDOW_SECS`] long; a window without samples ends
    /// with `None` and starts over.
    pub fn push(
        &mut self,
        dt_s: f32,
        load: Option<FrameLoad>,
        budget_ms: f32,
    ) -> Option<WindowLoad> {
        if let Some(load) = load.filter(|l| l.ms.is_finite()) {
            let cap = SAMPLE_CAP * budget_ms;
            self.sum_ms += load.ms.clamp(0.0, cap);
            self.samples += 1;
            self.capped += u32::from(load.ms >= cap);
            self.not_gpu |= load.source != LoadSource::Gpu;
            if let Some(d) = load.display_ms() {
                self.display_ms = Some(self.display_ms.map_or(d, |w| w.max(d)));
            }
        }
        self.secs += dt_s.clamp(0.0, LOAD_WINDOW_SECS);
        if self.secs < LOAD_WINDOW_SECS {
            return None;
        }
        let done = std::mem::take(self);
        (done.samples > 0).then(|| WindowLoad {
            mean_ms: done.sum_ms / done.samples as f32,
            secs: done.secs,
            display_ms: done.display_ms,
            gpu_only: !done.not_gpu,
            capped_share: done.capped as f32 / done.samples as f32,
        })
    }
}

/// One frame's input to [`RenderScaleController::advance`].
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ScaleInput {
    /// The frame's real time step (s).
    pub dt_s: f32,
    /// The frame's load, if one was read.
    pub load: Option<FrameLoad>,
    /// The frame budget (ms): 1000 / the target frame rate.
    pub budget_ms: f32,
    /// Whether the scale may drop now: the ladder's earlier rung (the terrain noise) is used
    /// up or pinned.
    pub may_drop: bool,
}

/// A change of scale, as [`RenderScaleController::advance`] reports it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ScaleChange {
    pub from: f32,
    pub to: f32,
    /// The mean load that decided it (ms).
    pub load_ms: f32,
    /// A display-paced probe raise rather than a measured one.
    pub probe: bool,
}

/// The render scale: dynamic, or pinned (`--render-scale=`, a bug-shot repro).
#[derive(Clone, Debug, PartialEq)]
pub struct RenderScaleController {
    pin: Option<f32>,
    step: u8,
    /// Deepest allowed dynamic step (`SCALE_STEPS` by default; deeper on mobile WebGL2).
    max_step: u8,
    /// Whether it drops at once where the frames take twice the budget ([`Self::hasty`]).
    hasty: bool,
    window: LoadWindow,
    /// The over-budget score (s): each over-budget window adds its length, each other window
    /// takes back [`OVER_DECAY`] of its length (while a drop is allowed); and the over-budget
    /// windows' summed `mean × secs` and length since the score was last zero, for the aim.
    over_secs: f32,
    over_load: f32,
    over_weight: f32,
    /// Whether every over-budget window behind the score was unpaced GPU evidence mostly under
    /// the cap: only then is a drop aimed.
    over_aimable: bool,
    /// Whether those windows were all mostly at the cap: twice the budget or more.
    over_far: bool,
    /// Seconds of consecutive windows with room for a raise.
    under_secs: f32,
    since_change: f32,
    /// Seconds since the last over-budget window (display-paced probing).
    quiet_secs: f32,
    probe_after: f32,
    /// A probe raise not yet held: it holds after this much quiet (the wait it was made on).
    probe_pending: Option<f32>,
}

impl Default for RenderScaleController {
    fn default() -> Self {
        RenderScaleController::dynamic()
    }
}

impl RenderScaleController {
    /// A controller at 1.0 that adapts.
    pub fn dynamic() -> Self {
        RenderScaleController {
            pin: None,
            step: 0,
            max_step: SCALE_STEPS,
            hasty: false,
            window: LoadWindow::default(),
            over_secs: 0.0,
            over_load: 0.0,
            over_weight: 0.0,
            over_aimable: true,
            over_far: true,
            under_secs: 0.0,
            since_change: 0.0,
            quiet_secs: 0.0,
            probe_after: PROBE_SECS,
            probe_pending: None,
        }
    }

    /// A controller for a view that must come down fast: the globe in the browser, which an old
    /// tablet may draw a few times a second at its screen's full size. Frames of twice the budget
    /// or more say how far off it is even where nothing times the graphics chip, so
    /// [`HASTY_DROP_SECS`] of them drop it [`MAX_DROP_STEPS`] at once.
    pub fn hasty() -> Self {
        RenderScaleController {
            hasty: true,
            ..RenderScaleController::dynamic()
        }
    }

    /// A controller that adapts, starting at the step at or above `scale` (within
    /// `[RENDER_SCALE_MIN, 1]`; not a number reads 1): a state to start from, as a test or a
    /// readout needs one.
    pub fn dynamic_at(scale: f32) -> Self {
        RenderScaleController::dynamic().starting_at(scale)
    }

    /// Enables or disables hasty drops ([`Self::hasty`]).
    pub fn with_hasty(mut self, hasty: bool) -> Self {
        self.hasty = hasty;
        self
    }

    /// Lowers the controller's dynamic floor to the step at or above `min_scale` (clamped to
    /// `[RENDER_SCALE_PIN_MIN, RENDER_SCALE_MIN]`).
    pub fn with_min_scale(mut self, min_scale: f32) -> Self {
        let min_scale = if min_scale.is_nan() {
            RENDER_SCALE_MIN
        } else {
            min_scale.clamp(RENDER_SCALE_PIN_MIN, RENDER_SCALE_MIN)
        };
        let max_step = ((1.0 - min_scale) * f32::from(STEPS_PER_UNIT) + 1e-4).floor() as u8;
        self.max_step = max_step.clamp(SCALE_STEPS, STEPS_PER_UNIT - 1);
        self.step = self.step.min(self.max_step);
        self
    }

    /// Starts this controller at the step at or above `scale` within `[min_scale, 1.0]`.
    pub fn starting_at(mut self, scale: f32) -> Self {
        let floor = scale_at_step(self.max_step);
        let scale = if scale.is_nan() {
            1.0
        } else {
            scale.clamp(floor, 1.0)
        };
        // A hair of slack so 0.75 is step 5, not 4 by float rounding.
        let step = ((1.0 - scale) * f32::from(STEPS_PER_UNIT) + 1e-4).floor() as u8;
        self.step = step.min(self.max_step);
        self
    }

    /// Lowest scale this controller may choose dynamically.
    pub fn min_scale(&self) -> f32 {
        scale_at_step(self.max_step)
    }

    /// Whether this controller takes hasty multi-step drops on severely slow frames.
    pub fn is_hasty(&self) -> bool {
        self.hasty
    }

    /// A fixed scale, clamped to `[RENDER_SCALE_PIN_MIN, 1]` (not a number reads 1).
    pub fn pinned(scale: f32) -> Self {
        let scale = if scale.is_nan() {
            1.0
        } else {
            scale.clamp(RENDER_SCALE_PIN_MIN, 1.0)
        };
        RenderScaleController {
            pin: Some(scale),
            ..RenderScaleController::dynamic()
        }
    }

    /// The scale now.
    pub fn scale(&self) -> f32 {
        self.pin.unwrap_or_else(|| scale_at_step(self.step))
    }

    /// The pinned scale, if any.
    pub fn pin(&self) -> Option<f32> {
        self.pin
    }

    /// Whether the ladder's later rungs are all restored: the scale is at 1.0 or pinned (not
    /// part of the ladder), so the terrain noise may come back.
    pub fn at_top(&self) -> bool {
        self.pin.is_some() || self.step == 0
    }

    /// Back to the start: 1.0 (a pin survives), every sustain cleared.
    pub fn reset(&mut self) {
        *self = RenderScaleController {
            pin: self.pin,
            max_step: self.max_step,
            hasty: self.hasty,
            ..RenderScaleController::dynamic()
        };
    }

    /// One frame. Returns the change it made, if any.
    pub fn advance(&mut self, input: ScaleInput) -> Option<ScaleChange> {
        let budget = input.budget_ms;
        if self.pin.is_some() || input.dt_s <= 0.0 || !(budget.is_finite() && budget > 0.0) {
            return None;
        }
        // The window counts at most one window of a long frame.
        self.since_change += input.dt_s.min(LOAD_WINDOW_SECS);
        let window = self.window.push(input.dt_s, input.load, budget)?;
        let over = over_budget(&window, budget);
        let room = self.step > 0 && window.mean_ms * raise_ratio(self.step) < RAISE_AIM * budget;
        self.quiet_secs = if over {
            0.0
        } else {
            self.quiet_secs + window.secs
        };
        if !input.may_drop {
            self.clear_over();
        } else if over {
            self.over_secs += window.secs;
            self.over_load += window.mean_ms * window.secs;
            self.over_weight += window.secs;
            self.over_aimable &= window.gpu_only && window.capped_share <= CAPPED_SHARE_MAX;
            self.over_far &= window.capped_share > CAPPED_SHARE_MAX;
        } else {
            self.over_secs -= OVER_DECAY * window.secs;
            if self.over_secs <= 0.0 {
                self.clear_over();
            }
        }
        self.under_secs = if room {
            self.under_secs + window.secs
        } else {
            0.0
        };
        if self
            .probe_pending
            .is_some_and(|wait| self.quiet_secs >= wait)
        {
            // A full wait of quiet since the probe: it held.
            self.probe_pending = None;
            self.probe_after = PROBE_SECS;
        }
        let rushed = self.hasty && self.over_far;
        let (least_change, drop_after) = if rushed && self.over_secs > 0.0 {
            (HASTY_DROP_SECS, HASTY_DROP_SECS)
        } else {
            (MIN_CHANGE_SECS, DROP_SECS)
        };
        if self.since_change < least_change {
            return None;
        }
        let from = self.scale();
        if self.over_secs >= drop_after && self.step < self.max_step {
            let load = self.over_load / self.over_weight;
            let aim = from * (DROP_AIM * budget / load).sqrt();
            // The step at or above the aim: a drop never overshoots it (Task 13d's first Amazon
            // runs, rounding to the nearest, dropped 0.80 -> 0.65 on a settle-time frame and
            // raised back twice).
            let aimed = ((1.0 - aim) * f32::from(STEPS_PER_UNIT)).floor();
            let mut steps = if self.over_aimable {
                (aimed - f32::from(self.step)).clamp(1.0, f32::from(MAX_DROP_STEPS)) as u8
            } else if rushed {
                MAX_DROP_STEPS
            } else {
                // Paced, frame-time or capped evidence says over, not how far: one step.
                1
            };
            if self.probe_pending.take().is_some() {
                // A failed probe: back to where it was, and wait twice as long next time.
                steps = 1;
                self.probe_after = (self.probe_after * 2.0).min(PROBE_MAX_SECS);
            }
            return Some(self.change((self.step + steps).min(self.max_step), from, load, false));
        }
        if self.under_secs >= RAISE_SECS {
            return Some(self.change(self.step - 1, from, window.mean_ms, false));
        }
        if window.paced() && self.step > 0 && self.quiet_secs >= self.probe_after {
            let wait = self.probe_after;
            let change = self.change(self.step - 1, from, window.mean_ms, true);
            self.probe_pending = Some(wait);
            return Some(change);
        }
        None
    }

    fn change(&mut self, step: u8, from: f32, load_ms: f32, probe: bool) -> ScaleChange {
        self.step = step;
        self.clear_over();
        self.under_secs = 0.0;
        self.quiet_secs = 0.0;
        self.since_change = 0.0;
        ScaleChange {
            from,
            to: self.scale(),
            load_ms,
            probe,
        }
    }
}

impl RenderScaleController {
    fn clear_over(&mut self) {
        self.over_secs = 0.0;
        self.over_load = 0.0;
        self.over_weight = 0.0;
        self.over_aimable = true;
        self.over_far = true;
    }
}

/// The pixel ratio of a raise from `step` to the step above: the most it can cost.
fn raise_ratio(step: u8) -> f32 {
    let s = scale_at_step(step);
    let up = scale_at_step(step.saturating_sub(1));
    (up / s).powi(2)
}

#[cfg(test)]
mod tests;
