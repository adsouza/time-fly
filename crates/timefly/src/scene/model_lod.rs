//! Shared visible-polygon counter and adaptive distant-model LOD scale.
//!
//! When the scene's visible triangle count exceeds the tier budget, [`ModelLodScale`] pulls the
//! full- and mid-detail transition distances inward across plants, boulders, settlements,
//! landmarks, and walls so distant objects switch to their low-poly representations earlier while
//! close-up detail and outer draw distances stay intact.

use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use bevy::prelude::*;

use super::{PlantTier, RegionCamera};

const NO_SAMPLE: u64 = u64::MAX;

/// Discrete model-LOD distance multipliers. Each step shrinks high-poly disc area by ~35–44%
/// while avoiding per-frame churn.
pub const MODEL_LOD_STEPS: [f32; 6] = [1.0, 0.80, 0.65, 0.50, 0.40, 0.30];
/// Lowest allowed multiplier on model-LOD transition distances.
pub const MODEL_LOD_MIN: f32 = 0.30;

/// Visible polygon budget before native builds start pulling LOD transitions inward.
pub const NATIVE_POLYGON_BUDGET: u64 = 2_000_000;
/// Visible polygon budget before web builds start pulling LOD transitions inward.
pub const WEB_POLYGON_BUDGET: u64 = 1_000_000;
/// Visible polygon budgets on WebGL2 (desktop / mobile).
pub const WEBGL_POLYGON_BUDGET: u64 = 500_000;
pub const WEBGL_MOBILE_POLYGON_BUDGET: u64 = 250_000;
/// Starting step on mobile WebGL2 (`MODEL_LOD_STEPS[3] == 0.50`), cutting full-detail disc area 4×.
pub const WEBGL_MOBILE_LOD_START_STEP: usize = 3;

/// Assumed interval between fresh `PolygonCount` publications (matches `FPS_REFRESH_S`).
pub const SAMPLE_STEP_SECS: f32 = 0.5;
/// Share of a sample step reclaimed from the over-budget accumulator on an under-budget sample.
pub const OVER_DECAY: f32 = 0.5;
/// Accumulated over-budget time (s) before stepping down (two consecutive over-budget samples).
pub const DROP_SECS: f32 = 1.0;
/// Share of the polygon budget aimed for by the 2D area drop model.
pub const DROP_AIM: f64 = 0.80;
/// Most ladder steps taken in a single drop.
pub const MAX_DROP_STEPS: usize = 2;
/// Minimum cooldown (s) between any two scale changes.
pub const MIN_CHANGE_SECS: f32 = 1.0;

/// Area-scaled polygon ceiling (share of budget) required for a fast raise.
pub const RAISE_AIM: f64 = 0.85;
/// Seconds of fast-raise headroom before stepping up by 1.
pub const RAISE_SECS: f32 = 3.0;

/// Budget share below which a slow probe raise may accumulate.
pub const PROBE_BELOW: f64 = 0.70;
/// Initial wait (s) before a slow probe raise.
pub const PROBE_SECS: f32 = 10.0;
/// Clean confirmation window (s) after a probe raise before resetting its backoff.
pub const PROBE_CONFIRM_SECS: f32 = 6.0;
/// Maximum backoff wait (s) for repeated failed probe raises.
pub const PROBE_MAX_SECS: f32 = 60.0;

/// Returns the polygon budget for `tier`.
pub const fn polygon_budget_for_tier(tier: PlantTier) -> u64 {
    match tier {
        PlantTier::Native => NATIVE_POLYGON_BUDGET,
        PlantTier::Web => WEB_POLYGON_BUDGET,
    }
}

/// How often an entity's mesh is drawn in a frame, where it stands for several things at once.
#[derive(Component, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct DrawnCopies(pub u32);

/// Thread-safe latest visible triangle count published from the render world.
#[derive(Clone, Resource)]
pub struct PolygonCount {
    count: Arc<AtomicU64>,
    generation: Arc<AtomicU64>,
}

impl Default for PolygonCount {
    fn default() -> Self {
        PolygonCount {
            count: Arc::new(AtomicU64::new(NO_SAMPLE)),
            generation: Arc::new(AtomicU64::new(0)),
        }
    }
}

impl PolygonCount {
    /// Latest triangle count, if any sample has been published.
    pub fn sample(&self) -> Option<u64> {
        let count = self.count.load(Ordering::Acquire);
        (count != NO_SAMPLE).then_some(count)
    }

    /// Latest `(generation, triangle_count)` pair, if any sample has been published.
    pub fn latest(&self) -> Option<(u64, u64)> {
        let generation = self.generation.load(Ordering::Acquire);
        if generation == 0 {
            return None;
        }
        let count = self.count.load(Ordering::Acquire);
        (count != NO_SAMPLE).then_some((generation, count))
    }

    /// Publishes a new triangle count and advances its generation counter.
    pub fn publish(&self, count: u64) {
        self.count.store(count, Ordering::Release);
        self.generation.fetch_add(1, Ordering::Release);
    }
}

/// A transition emitted by [`ModelLodScale::observe`] when the scale changes.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ModelLodChange {
    pub from: f32,
    pub to: f32,
    pub polygons: u64,
    pub budget: u64,
    pub probe: bool,
}

/// Pure state machine deciding the adaptive model-LOD distance multiplier.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelLodController {
    budget: u64,
    pin: Option<f32>,
    start_step: usize,
    step: usize,
    last_gen: u64,
    cooldown_secs: f32,
    over_secs: f32,
    raise_secs: f32,
    probe_secs: f32,
    probe_wait_secs: f32,
    probe_confirm_secs: f32,
}

impl Default for ModelLodController {
    fn default() -> Self {
        ModelLodController::with_budget(polygon_budget_for_tier(PlantTier::current()))
    }
}

impl ModelLodController {
    /// Creates a dynamic controller targeting `budget` visible polygons.
    pub fn with_budget(budget: u64) -> Self {
        ModelLodController {
            budget: budget.max(1),
            pin: None,
            start_step: 0,
            step: 0,
            last_gen: 0,
            cooldown_secs: 0.0,
            over_secs: 0.0,
            raise_secs: 0.0,
            probe_secs: 0.0,
            probe_wait_secs: PROBE_SECS,
            probe_confirm_secs: 0.0,
        }
    }

    /// Creates a WebGL2 controller with a tighter polygon budget and, on mobile, a closer
    /// initial LOD step so dense cities switch to cheap instanced blocks earlier from frame 1.
    pub fn for_webgl(mobile: bool) -> Self {
        let (budget, start_step) = if mobile {
            (WEBGL_MOBILE_POLYGON_BUDGET, WEBGL_MOBILE_LOD_START_STEP)
        } else {
            (WEBGL_POLYGON_BUDGET, 0)
        };
        ModelLodController {
            start_step,
            step: start_step,
            ..ModelLodController::with_budget(budget)
        }
    }

    /// Creates a pinned controller that never adapts away from `scale`.
    pub fn pinned(scale: f32) -> Self {
        let clamped = if scale.is_nan() {
            1.0
        } else {
            scale.clamp(MODEL_LOD_MIN, 1.0)
        };
        ModelLodController {
            pin: Some(clamped),
            ..ModelLodController::default()
        }
    }

    /// Current distance multiplier in `[MODEL_LOD_MIN, 1.0]`.
    pub fn scale(&self) -> f32 {
        self.pin.unwrap_or(MODEL_LOD_STEPS[self.step])
    }

    /// Whether the controller is pinned rather than adaptive.
    pub fn is_pinned(&self) -> bool {
        self.pin.is_some()
    }

    /// Polygon budget driving dynamic adjustments.
    pub fn budget(&self) -> u64 {
        self.budget
    }

    /// Resets dynamic state back to its starting step while preserving any pin.
    pub fn reset(&mut self) {
        self.step = self.start_step;
        self.cooldown_secs = 0.0;
        self.over_secs = 0.0;
        self.raise_secs = 0.0;
        self.probe_secs = 0.0;
        self.probe_wait_secs = PROBE_SECS;
        self.probe_confirm_secs = 0.0;
    }

    fn clear_accumulators(&mut self) {
        self.over_secs = 0.0;
        self.raise_secs = 0.0;
        self.probe_secs = 0.0;
        self.cooldown_secs = MIN_CHANGE_SECS;
    }

    fn drop_target_step(&self, polys: u64) -> usize {
        let current = MODEL_LOD_STEPS[self.step];
        let aim = DROP_AIM * self.budget as f64;
        let ratio = (aim / polys.max(1) as f64).sqrt() as f32;
        let target_scale = current * ratio;
        let last = MODEL_LOD_STEPS.len() - 1;
        let desired = MODEL_LOD_STEPS
            .iter()
            .position(|&s| s <= target_scale)
            .unwrap_or(last);
        desired.clamp(self.step + 1, (self.step + MAX_DROP_STEPS).min(last))
    }

    fn apply_step(&mut self, next: usize, polys: u64, probe: bool) -> ModelLodChange {
        let from = MODEL_LOD_STEPS[self.step];
        let to = MODEL_LOD_STEPS[next];
        if next > self.step && self.probe_confirm_secs > 0.0 {
            self.probe_wait_secs = (self.probe_wait_secs * 2.0).min(PROBE_MAX_SECS);
            self.probe_confirm_secs = 0.0;
        }
        if probe {
            self.probe_confirm_secs = PROBE_CONFIRM_SECS;
        }
        self.step = next;
        self.clear_accumulators();
        ModelLodChange {
            from,
            to,
            polygons: polys,
            budget: self.budget,
            probe,
        }
    }

    fn tick_timers(&mut self, dt_s: f32) {
        if !dt_s.is_finite() || dt_s <= 0.0 {
            return;
        }
        let dt = dt_s.min(SAMPLE_STEP_SECS);
        self.cooldown_secs = (self.cooldown_secs - dt).max(0.0);
        if self.probe_confirm_secs > 0.0 {
            self.probe_confirm_secs = (self.probe_confirm_secs - dt).max(0.0);
            if self.probe_confirm_secs == 0.0 {
                self.probe_wait_secs = PROBE_SECS;
            }
        }
    }

    fn handle_under_budget(&mut self, polys: u64) -> Option<ModelLodChange> {
        self.over_secs = (self.over_secs - OVER_DECAY * SAMPLE_STEP_SECS).max(0.0);
        if self.step == 0 {
            self.raise_secs = 0.0;
            self.probe_secs = 0.0;
            return None;
        }
        let s = MODEL_LOD_STEPS[self.step];
        let s_next = MODEL_LOD_STEPS[self.step - 1];
        let ratio_sq = (s_next / s) * (s_next / s);
        let budget = self.budget as f64;
        if (polys as f64) * f64::from(ratio_sq) <= RAISE_AIM * budget {
            self.raise_secs += SAMPLE_STEP_SECS;
        } else {
            self.raise_secs = 0.0;
        }
        if (polys as f64) <= PROBE_BELOW * budget {
            self.probe_secs += SAMPLE_STEP_SECS;
        } else {
            self.probe_secs = 0.0;
        }
        if self.cooldown_secs > 0.0 {
            return None;
        }
        if self.raise_secs >= RAISE_SECS {
            return Some(self.apply_step(self.step - 1, polys, false));
        }
        if self.probe_secs >= self.probe_wait_secs {
            return Some(self.apply_step(self.step - 1, polys, true));
        }
        None
    }

    /// Advances timers by `dt_s` and processes `sample` when it carries a new generation.
    pub fn observe(&mut self, dt_s: f32, sample: Option<(u64, u64)>) -> Option<ModelLodChange> {
        if self.pin.is_some() {
            return None;
        }
        self.tick_timers(dt_s);
        let (generation, polys) = sample?;
        if generation == self.last_gen {
            return None;
        }
        self.last_gen = generation;
        if polys > self.budget {
            self.over_secs += SAMPLE_STEP_SECS;
            self.raise_secs = 0.0;
            self.probe_secs = 0.0;
            if self.cooldown_secs <= 0.0
                && self.over_secs >= DROP_SECS
                && self.step + 1 < MODEL_LOD_STEPS.len()
            {
                let next = self.drop_target_step(polys);
                return Some(self.apply_step(next, polys, false));
            }
            return None;
        }
        self.handle_under_budget(polys)
    }
}

/// Resource controlling the adaptive distant-model LOD transition scale.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct ModelLodScale {
    controller: ModelLodController,
}

impl ModelLodScale {
    /// Creates a dynamic scale controller with `budget`.
    pub fn with_budget(budget: u64) -> Self {
        ModelLodScale {
            controller: ModelLodController::with_budget(budget),
        }
    }

    /// Creates a WebGL2 adaptive scale controller (tighter budget; mobile starts at 0.50).
    pub fn for_webgl(mobile: bool) -> Self {
        ModelLodScale {
            controller: ModelLodController::for_webgl(mobile),
        }
    }

    /// Creates a pinned scale controller at `scale` (clamped to `[MODEL_LOD_MIN, 1.0]`).
    pub fn pinned(scale: f32) -> Self {
        ModelLodScale {
            controller: ModelLodController::pinned(scale),
        }
    }

    /// Current distance multiplier in `[MODEL_LOD_MIN, 1.0]`.
    pub fn scale(&self) -> f32 {
        self.controller.scale()
    }

    /// Whether the scale is pinned rather than adaptive.
    pub fn is_pinned(&self) -> bool {
        self.controller.is_pinned()
    }

    /// Whether the dynamic controller is at its starting step.
    pub fn at_start(&self) -> bool {
        self.controller.step == self.controller.start_step
    }

    /// Resets dynamic state to its starting step while keeping any pin.
    pub fn reset(&mut self) {
        self.controller.reset();
    }

    /// Advances the controller with a frame delta and optional `(generation, polygons)` sample.
    pub fn observe(&mut self, dt_s: f32, sample: Option<(u64, u64)>) -> Option<ModelLodChange> {
        self.controller.observe(dt_s, sample)
    }
}

/// System set running [`update_model_lod_scale`] in `Update`.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ModelLodSystems;

/// Registers [`PolygonCount`], [`ModelLodScale`], and the adaptive update system.
pub struct ModelLodPlugin;

impl Plugin for ModelLodPlugin {
    #[tracing::instrument(name = "ModelLodPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<PolygonCount>()
            .init_resource::<ModelLodScale>()
            .add_systems(Update, update_model_lod_scale.in_set(ModelLodSystems));
    }
}

fn update_model_lod_scale(
    time: Res<Time<Real>>,
    cameras: Query<&Camera, With<RegionCamera>>,
    polygon_count: Res<PolygonCount>,
    mut lod_scale: ResMut<ModelLodScale>,
) {
    if !cameras.iter().any(|camera| camera.is_active) {
        if !lod_scale.is_pinned() && !lod_scale.at_start() {
            lod_scale.reset();
        }
        return;
    }
    if let Some(change) = lod_scale.observe(time.delta_secs(), polygon_count.latest()) {
        debug!(
            from = format!("{:.2}", change.from),
            to = format!("{:.2}", change.to),
            polygons = change.polygons,
            budget = change.budget,
            probe = change.probe,
            "model LOD scale adjusted"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step_sample(
        c: &mut ModelLodController,
        generation: &mut u64,
        polys: u64,
    ) -> Option<ModelLodChange> {
        *generation += 1;
        // Tick past cooldown or accumulate real time equivalent to one sample step.
        c.observe(SAMPLE_STEP_SECS, Some((*generation, polys)))
    }

    #[test]
    fn polygon_count_tracks_generation_and_value() {
        let count = PolygonCount::default();
        assert_eq!(count.sample(), None);
        assert_eq!(count.latest(), None);

        count.publish(123_456);
        assert_eq!(count.sample(), Some(123_456));
        assert_eq!(count.latest(), Some((1, 123_456)));

        count.publish(654_321);
        assert_eq!(count.sample(), Some(654_321));
        assert_eq!(count.latest(), Some((2, 654_321)));
    }

    #[test]
    fn duplicate_generations_do_not_accelerate_drops() {
        let mut c = ModelLodController::with_budget(1_000_000);
        for _ in 0..100 {
            assert_eq!(c.observe(0.016, Some((1, 3_000_000))), None);
        }
        assert_eq!(c.scale(), 1.0);
    }

    #[test]
    fn single_spike_does_not_drop_two_consecutive_samples_do() {
        let mut c = ModelLodController::with_budget(1_000_000);
        let mut generation = 0;

        assert_eq!(step_sample(&mut c, &mut generation, 2_500_000), None);
        assert_eq!(step_sample(&mut c, &mut generation, 500_000), None);
        assert_eq!(c.scale(), 1.0);

        // Two over-budget samples trigger a drop (area-aimed, capped at MAX_DROP_STEPS).
        assert_eq!(step_sample(&mut c, &mut generation, 2_500_000), None);
        let change = step_sample(&mut c, &mut generation, 2_500_000).expect("second spike drops");
        assert_eq!(change.from, 1.0);
        assert_eq!(change.to, MODEL_LOD_STEPS[2]);
        assert!(!change.probe);
        assert_eq!(c.scale(), MODEL_LOD_STEPS[2]);
    }

    #[test]
    fn drops_respect_cooldown_and_floor() {
        let mut c = ModelLodController::with_budget(1_000_000);
        let mut generation = 0;

        let mut changes = 0;
        for _ in 0..40 {
            if step_sample(&mut c, &mut generation, 10_000_000).is_some() {
                changes += 1;
            }
        }
        assert!(changes >= 2);
        assert_eq!(c.scale(), MODEL_LOD_MIN);
        assert_eq!(step_sample(&mut c, &mut generation, 10_000_000), None);
    }

    #[test]
    fn fast_raise_restores_detail_when_headroom_is_sustained() {
        let mut c = ModelLodController::with_budget(1_000_000);
        let mut generation = 0;

        assert_eq!(step_sample(&mut c, &mut generation, 1_400_000), None);
        let drop = step_sample(&mut c, &mut generation, 1_400_000).expect("drop");
        assert_eq!(drop.to, 0.65);

        let mut raised = None;
        for _ in 0..10 {
            if let Some(ch) = step_sample(&mut c, &mut generation, 300_000) {
                raised = Some(ch);
                break;
            }
        }
        let raised = raised.expect("fast raise after sustained headroom");
        assert_eq!(raised.from, 0.65);
        assert_eq!(raised.to, 0.80);
        assert!(!raised.probe);
    }

    #[test]
    fn probe_raise_fires_and_backs_off_on_immediate_drop() {
        let mut c = ModelLodController::with_budget(1_000_000);
        let mut generation = 0;

        // Drop one step from 1.0 -> 0.80 (target ~0.85 so 1 step).
        let _ = step_sample(&mut c, &mut generation, 1_100_000);
        let drop = step_sample(&mut c, &mut generation, 1_100_000).expect("drop");
        assert_eq!(drop.to, 0.80);

        // At 650k, polys * (1.0/0.8)^2 = 1.015M > 850k (no fast raise), but 650k <= 700k (probe).
        let mut probed = false;
        for _ in 0..25 {
            if let Some(ch) = step_sample(&mut c, &mut generation, 650_000) {
                assert!(ch.probe);
                assert_eq!(ch.to, 1.0);
                probed = true;
                break;
            }
        }
        assert!(probed, "expected slow probe raise");

        // Drop immediately inside confirmation window -> doubles probe wait.
        let _ = step_sample(&mut c, &mut generation, 1_100_000);
        let failed = step_sample(&mut c, &mut generation, 1_100_000).expect("failed probe drops");
        assert_eq!(failed.to, 0.80);
        assert_eq!(c.probe_wait_secs, PROBE_SECS * 2.0);
    }

    #[test]
    fn pinned_and_reset_behave_as_documented() {
        let mut pinned = ModelLodScale::pinned(0.5);
        assert!(pinned.is_pinned());
        assert_eq!(pinned.scale(), 0.5);
        assert_eq!(pinned.observe(1.0, Some((1, 50_000_000))), None);
        pinned.reset();
        assert_eq!(pinned.scale(), 0.5);

        let clamped = ModelLodScale::pinned(0.05);
        assert_eq!(clamped.scale(), MODEL_LOD_MIN);

        let mut dynamic = ModelLodScale::with_budget(1_000_000);
        assert_eq!(dynamic.observe(0.5, Some((1, 2_000_000))), None);
        assert!(dynamic.observe(0.5, Some((2, 2_000_000))).is_some());
        assert!(dynamic.scale() < 1.0);
        dynamic.reset();
        assert_eq!(dynamic.scale(), 1.0);

        let mut mobile = ModelLodScale::for_webgl(true);
        assert_eq!(mobile.scale(), 0.50);
        assert_eq!(mobile.controller.budget(), WEBGL_MOBILE_POLYGON_BUDGET);
        mobile.observe(0.5, Some((1, 1_000_000)));
        mobile.observe(0.5, Some((2, 1_000_000)));
        assert!(mobile.scale() < 0.50);
        mobile.reset();
        assert_eq!(mobile.scale(), 0.50);

        let desktop = ModelLodScale::for_webgl(false);
        assert_eq!(desktop.scale(), 1.0);
        assert_eq!(desktop.controller.budget(), WEBGL_POLYGON_BUDGET);
    }
}
