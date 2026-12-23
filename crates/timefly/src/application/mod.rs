//! Application state and operations shared by flight, navigation, persistence and presentation.
//! It is the bottom of the state layer: regions, input, the flights, navigation and the session
//! import it, and it imports none of them.
pub mod dive;
pub mod flight;
pub mod navigation;
pub mod placement;
pub mod position;
pub mod schedule;
pub mod simulation;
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
