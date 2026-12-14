//! Recorded inputs use logical seconds. No clock, renderer, asset server or RNG is read.
use super::*;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Event {
    Requests {
        purposes: Vec<RequestPurpose>,
        busy: bool,
        active: bool,
        globe: bool,
        valid: bool,
    },
    Tile {
        purpose: RequestPurpose,
        load: TileLoad,
        timed_out: bool,
    },
    Climate {
        ready: bool,
        since_s: f64,
        max_s: f64,
        now_s: f64,
    },
    BeginRestore {
        id: RequestId,
    },
    Outcome {
        id: RequestId,
        shown: bool,
    },
    Frame {
        entered: bool,
        flying: bool,
        waited_s: f64,
    },
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub enum Decision {
    Request(Option<(usize, Admission)>),
    Tile(TileStep),
    Climate(ClimateStep),
    Restore(RestoreAction),
}

pub fn replay(events: &[Event]) -> Vec<Decision> {
    let mut stage = RestoreStage::WaitGlobe;
    let mut pending = PendingRestore::default();
    events
        .iter()
        .map(|event| {
            let input = match *event {
                Event::Requests {
                    ref purposes,
                    busy,
                    active,
                    globe,
                    valid,
                } => {
                    return Decision::Request(
                        winner(purposes.iter().copied())
                            .map(|i| (i, admit(purposes[i], busy, active, globe, valid))),
                    );
                }
                Event::Tile {
                    purpose,
                    load,
                    timed_out,
                } => return Decision::Tile(decide_tile(purpose, load, timed_out)),
                Event::Climate {
                    ready,
                    since_s,
                    max_s,
                    now_s,
                } => return Decision::Climate(climate_step(ready, since_s, max_s, now_s)),
                Event::BeginRestore { id } => {
                    stage = RestoreStage::WaitGlobe;
                    pending = PendingRestore {
                        id: Some(id),
                        shown: false,
                    };
                    Observation {
                        interactive: true,
                        wants_region: true,
                        ..Default::default()
                    }
                }
                Event::Outcome { id, shown } => Observation {
                    failed: pending.observe(id, shown),
                    ..Default::default()
                },
                Event::Frame {
                    entered,
                    flying,
                    waited_s,
                } => Observation {
                    entered: entered && pending.shown,
                    flying,
                    waited_s,
                    ..Default::default()
                },
            };
            let action = restore_step(stage, input);
            stage = action.next(stage);
            Decision::Restore(action)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replay_uses_correlated_outcomes_and_the_same_deadlines() {
        let events: Vec<Event> =
            serde_json::from_str(include_str!("../examples/recovery.json")).unwrap();
        use Decision::*;
        use RestoreAction::*;
        let expected = [
            Request(Some((1, Admission::Start))),
            Restore(RequestRegion),
            Restore(Wait),
            Restore(GiveUp),
            Restore(RequestRegion),
            Tile(TileStep::FailJob),
            Climate(ClimateStep::GiveUp),
            Restore(Wait),
            Restore(PlaceRegion),
        ];
        assert_eq!(replay(&events), expected);
        assert_eq!(replay(&events), expected);
    }
    #[test]
    fn admission_and_deadline_boundaries() {
        use RequestPurpose::*;
        assert_eq!(winner([Enter, Snapshot, Neighbour]), Some(1));
        assert_eq!(winner([Neighbour, Neighbour]), Some(1));
        assert_eq!(admit(Neighbour, true, true, true, true), Admission::Busy);
        // An approach runs on the globe, with no region yet, but never over a foreground job.
        assert_eq!(winner([Approach, Enter, Approach]), Some(1));
        assert_eq!(admit(Approach, false, false, true, true), Admission::Start);
        assert_eq!(admit(Approach, true, false, true, true), Admission::Busy);
        assert_eq!(
            decide_tile(Approach, TileLoad::Loading, true),
            TileStep::FailJob
        );
        assert_eq!(finish_step::<u8>(Approach, None), Finish::Stash);
        assert_eq!(
            admit(Enter, false, false, true, false),
            Admission::InvalidDirection
        );
        let step = |waited_s| {
            restore_step(
                RestoreStage::Requested,
                Observation {
                    waited_s,
                    ..Default::default()
                },
            )
        };
        assert_eq!(step(120.0), RestoreAction::Wait);
        assert_eq!(step(120.1), RestoreAction::GiveUp);
    }
}
