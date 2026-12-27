//! Optional deterministic checks of the decisions made during a live flight.
//! Store sampled ground values instead of retaining terrain grids across swaps.
use super::flight::{FlyBumped, FlyInput, FlyState, fly_step_reporting};
use std::cell::{Cell, RefCell};
use timefly_core::{
    deep_time::YearsBp,
    flight::globe::{GlobeFlight, GlobeInput, globe_fly_step},
    flight::obstacles::Obstacle,
};
use timefly_flow::navigate::{
    NavAction, NavInputs, NavPhase, SliderHold, WaterObservation, hold_slider, hold_terrain,
    step_nav,
};

#[derive(Default, bevy::prelude::Resource)]
pub struct SimulationTrace {
    steps: Vec<Step>,
    bytes: usize,
    pub truncated: bool,
}

struct TerrainFrame {
    before: NavPhase,
    water: WaterObservation,
    refresh: bool,
    after: NavPhase,
    hold: bool,
}

enum Step {
    Terrain(Box<TerrainFrame>),
    Globe(GlobeFlight, GlobeInput, GlobeFlight),
    Region(Box<RegionFrame>),
    Navigation(Box<(NavPhase, NavInputs, NavPhase, Vec<NavAction>)>),
    Time(bool, YearsBp, SliderHold, (YearsBp, SliderHold)),
}

struct RegionFrame {
    start: FlyState,
    input: FlyInput,
    samples: Vec<(f64, f64, f64)>,
    obstacles: Vec<Obstacle>,
    expected: (FlyState, Option<FlyBumped>),
}

impl SimulationTrace {
    fn push(&mut self, step: Step, extra: usize) {
        if self.truncated {
            return;
        }
        let size = size_of::<Step>() + extra;
        if self.bytes + size > 8 * 1024 * 1024 {
            self.truncated = true;
            return;
        }
        self.bytes += size;
        self.steps.push(step);
    }

    pub fn len(&self) -> usize {
        self.steps.len()
    }
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
    pub(crate) fn globe(&mut self, start: GlobeFlight, input: GlobeInput, next: GlobeFlight) {
        self.push(Step::Globe(start, input, next), 0);
    }
    pub(crate) fn navigation(
        &mut self,
        phase: NavPhase,
        input: NavInputs,
        next: NavPhase,
        actions: &[NavAction],
    ) {
        if self.truncated {
            return;
        }
        let frame = (phase, input, next, actions.to_vec());
        let bytes = size_of_val(&frame) + size_of_val(actions);
        self.push(Step::Navigation(Box::new(frame)), bytes);
    }
    pub(crate) fn terrain(
        &mut self,
        before: NavPhase,
        water: WaterObservation,
        refresh: bool,
        after: NavPhase,
        hold: bool,
    ) {
        self.push(
            Step::Terrain(Box::new(TerrainFrame {
                before,
                water,
                refresh,
                after,
                hold,
            })),
            size_of::<TerrainFrame>(),
        );
    }
    pub(crate) fn time(
        &mut self,
        holding: bool,
        age: YearsBp,
        hold: SliderHold,
        result: (YearsBp, SliderHold),
    ) {
        self.push(Step::Time(holding, age, hold, result), 0);
    }
    pub(crate) fn region(
        &mut self,
        start: FlyState,
        input: FlyInput,
        surface: impl Fn(f64, f64) -> f64,
        obstacles: &[Obstacle],
    ) -> (FlyState, Option<FlyBumped>) {
        if self.truncated {
            return fly_step_reporting(start, input, surface, obstacles);
        }
        let samples = RefCell::new(Vec::new());
        let expected = fly_step_reporting(
            start,
            input,
            |x, z| {
                let y = surface(x, z);
                samples.borrow_mut().push((x, z, y));
                y
            },
            obstacles,
        );
        let samples = samples.into_inner();
        let extra = size_of::<RegionFrame>()
            + samples.capacity() * size_of::<(f64, f64, f64)>()
            + size_of_val(obstacles);
        self.push(
            Step::Region(Box::new(RegionFrame {
                start,
                input,
                samples,
                obstacles: obstacles.to_vec(),
                expected,
            })),
            extra,
        );
        expected
    }

    /// Recompute each decision against its recorded external inputs, reporting the first divergence.
    pub fn first_divergence(&self) -> Option<usize> {
        self.steps.iter().position(|step| match step {
            Step::Globe(start, input, next) => globe_fly_step(*start, *input) != *next,
            Step::Time(holding, age, hold, result) => hold_slider(*holding, *age, *hold) != *result,
            Step::Terrain(f) => {
                f.water.refresh(f.before) != f.refresh || hold_terrain(f.after) != f.hold
            }
            Step::Navigation(frame) => {
                let (before, input, next, actions) = &**frame;
                let (phase, got) = step_nav(*before, input);
                phase != *next || got != *actions
            }
            Step::Region(frame) => {
                let cursor = Cell::new(0);
                let mismatch = Cell::new(false);
                let got = fly_step_reporting(
                    frame.start,
                    frame.input,
                    |x, z| {
                        let i = cursor.get();
                        cursor.set(i + 1);
                        match frame.samples.get(i) {
                            Some(&(a, b, y)) if (x, z) == (a, b) => y,
                            _ => {
                                mismatch.set(true);
                                0.0
                            }
                        }
                    },
                    &frame.obstacles,
                );
                mismatch.get() || cursor.get() != frame.samples.len() || got != frame.expected
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_checks_the_water_and_visibility_decisions() {
        let mut trace = SimulationTrace::default();
        let water = WaterObservation {
            active: None,
            generated: None,
            enabled: true,
            ready: false,
            held: false,
            time: YearsBp(0.),
        };
        let before = NavPhase::Flying;
        let after = NavPhase::Climbing {
            centre: None,
            elapsed_s: 0.,
        };
        trace.terrain(before, water.clone(), false, after, true);
        assert_eq!(trace.first_divergence(), None);
        trace.terrain(before, water, false, after, false);
        assert_eq!(trace.first_divergence(), Some(1));
    }

    #[test]
    fn replay_detects_the_first_changed_decision() {
        let mut trace = SimulationTrace::default();
        let start = GlobeFlight::start(20.0, 30.0);
        let input = GlobeInput {
            forward: 1.0,
            strafe: 0.0,
            turn_rad: 0.02,
            climb: 0.0,
            scroll_climb: 0.0,
            dt_s: 0.05,
        };
        trace.globe(start, input, globe_fly_step(start, input));
        let age = YearsBp(21000.0);
        let hold = SliderHold::default();
        trace.time(true, age, hold, hold_slider(true, age, hold));
        trace.region(
            FlyState::default(),
            FlyInput {
                dt_s: 0.01,
                ..Default::default()
            },
            |x, z| x + z,
            &[],
        );
        assert_eq!(trace.first_divergence(), None);
        trace.globe(start, input, start);
        assert_eq!(trace.first_divergence(), Some(3));
    }
}
