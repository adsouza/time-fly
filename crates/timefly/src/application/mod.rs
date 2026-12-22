//! Application state and operations shared by flight, persistence and presentation.
pub mod flight;
pub mod own_place;
pub mod placement;
pub mod position;
pub mod simulation;
pub mod snapshot;
pub mod view;

/// Optional diagnostic capture. Retain a complete prefix so dropped events cannot
/// turn a truncated history into a different scenario.
#[derive(Default, bevy::prelude::Resource)]
pub struct ReplayTrace {
    events: Vec<timefly_flow::replay::Event>,
    truncated: bool,
}

impl ReplayTrace {
    pub(crate) fn record(&mut self, event: timefly_flow::replay::Event) {
        if self.events.len() < 16384 {
            self.events.push(event);
        } else {
            self.truncated = true;
        }
    }

    pub fn events(&self) -> &[timefly_flow::replay::Event] {
        &self.events
    }
    pub fn truncated(&self) -> bool {
        self.truncated
    }
}
