//! Domain events for the region worker link (spec §20). Registered once in `RegionPlugin::build`
//! via `add_structured_domain_event` so `region/worker.rs` logs nothing by hand.

use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;

use super::worker::WorkerError;

/// Lifecycle, memory, pass, and fallback events emitted by `region::worker`.
#[derive(Message, Clone, Debug)]
pub enum RegionWorkerEvent {
    Broke {
        error: WorkerError,
    },
    Ready,
    SetupFailed {
        error: WorkerError,
    },
    Memory {
        mib: u64,
        live_mib: u64,
        peak_mib: u64,
        after: String,
        grids: usize,
        eras: usize,
    },
    PassDone {
        age: YearsBp,
        worker_ms: f64,
        for_the_page: bool,
    },
    PassFailed {
        age: YearsBp,
        error: WorkerError,
    },
    PassStartedForPage {
        age: YearsBp,
        id: u32,
    },
    TimedOut {
        stage: &'static str,
    },
    MainThreadOnly {
        choice: String,
        mobile: bool,
    },
    CouldNotStart {
        error: WorkerError,
    },
    Starting {
        table_bytes: usize,
        setup_bytes: usize,
    },
    /// Another worker took a dead one's place.
    Restarted {
        restarts: u32,
    },
    /// The dead worker won't be replaced.
    GaveUp {
        restarts: u32,
    },
    RegionGenerated {
        worker_ms: f64,
        wall_ms: f64,
        prep_ms: f64,
    },
    RegionFallback {
        error: WorkerError,
    },
    /// The browser gave the worker room on disk.
    CanKeep {
        regions: u32,
    },
    /// A neighbour made ahead of need is on the worker's disk.
    RegionKept {
        worker_ms: f64,
        wall_ms: f64,
    },
    /// A kept region came back from disk.
    RegionRecalled {
        wall_ms: f64,
    },
}

impl RegionWorkerEvent {
    pub(crate) fn log(&self) {
        let event = std::any::type_name::<Self>();
        match self {
            Self::Broke { error } => {
                warn!(event, error = %error, "region worker broke: regions go back to the main thread");
            }
            Self::Ready => info!(event, "region worker ready"),
            Self::SetupFailed { error } => {
                warn!(event, error = %error, "region worker setup failed");
            }
            Self::Memory {
                mib,
                live_mib,
                peak_mib,
                after,
                grids,
                eras,
            } => info!(
                event,
                mib,
                live_mib,
                peak_mib,
                after = after.as_str(),
                grids,
                eras,
                "region worker memory"
            ),
            Self::PassDone {
                age,
                worker_ms,
                for_the_page,
            } => info!(
                event,
                age_years = age.0,
                worker_ms = format!("{worker_ms:.0}"),
                for_the_page,
                "region worker ran the era's pass"
            ),
            Self::PassFailed { age, error } => {
                warn!(event, age_years = age.0, error = %error, "region worker pass failed");
            }
            Self::PassStartedForPage { age, id } => info!(
                event,
                age_years = age.0,
                id,
                "region worker runs the era's pass for the page"
            ),
            Self::TimedOut { stage } => {
                warn!(
                    event,
                    stage, "region worker timed out, falling back to the page"
                );
            }
            Self::MainThreadOnly { choice, mobile } => {
                info!(event, choice, mobile, "regions are made on the main thread");
            }
            Self::CouldNotStart { error } => {
                warn!(event, error = %error, "region worker could not start");
            }
            Self::Starting {
                table_bytes,
                setup_bytes,
            } => info!(event, table_bytes, setup_bytes, "region worker starting"),
            Self::Restarted { restarts } => {
                info!(
                    event,
                    restarts, "another region worker starts for the dead one"
                );
            }
            Self::GaveUp { restarts } => {
                warn!(
                    event,
                    restarts, "no further region worker: the page makes its regions"
                );
            }
            Self::RegionGenerated {
                worker_ms,
                wall_ms,
                prep_ms,
            } => info!(
                event,
                worker_ms = format!("{worker_ms:.0}"),
                wall_ms = format!("{wall_ms:.0}"),
                prep_ms = format!("{prep_ms:.0}"),
                "region generated in the worker"
            ),
            Self::RegionFallback { error } => {
                warn!(
                    event,
                    error = %error,
                    "region worker gave a region back: making it on the main thread"
                );
            }
            Self::CanKeep { regions } => {
                info!(event, regions, "region worker can keep regions on disk");
            }
            Self::RegionKept { worker_ms, wall_ms } => info!(
                event,
                worker_ms = format!("{worker_ms:.0}"),
                wall_ms = format!("{wall_ms:.0}"),
                "neighbour made early and kept on disk"
            ),
            Self::RegionRecalled { wall_ms } => info!(
                event,
                wall_ms = format!("{wall_ms:.0}"),
                "region read back from disk"
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Write;
    use std::sync::{Arc, Mutex};

    use bevy::log::tracing::field::{Field, Visit};
    use bevy::log::tracing::{self, Subscriber};
    use bevy::log::tracing_subscriber::layer::{Context, SubscriberExt};
    use bevy::log::tracing_subscriber::{Layer, Registry};

    use super::*;

    #[derive(Clone, Default)]
    struct Capture(Arc<Mutex<Vec<String>>>);

    struct Fields(String);

    impl Visit for Fields {
        fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
            let _ = write!(self.0, " {}={value:?}", field.name());
        }
    }

    impl<S: Subscriber> Layer<S> for Capture {
        fn on_event(&self, event: &tracing::Event<'_>, _ctx: Context<'_, S>) {
            let mut fields = Fields(event.metadata().level().to_string());
            event.record(&mut fields);
            self.0.lock().unwrap().push(fields.0);
        }
    }

    #[test]
    fn logs_every_region_worker_event_variant() {
        let capture = Capture::default();
        let subscriber = Registry::default().with(capture.clone());
        let events = [
            RegionWorkerEvent::Broke {
                error: WorkerError::Reported("boom".into()),
            },
            RegionWorkerEvent::Ready,
            RegionWorkerEvent::SetupFailed {
                error: WorkerError::Reported("bad setup".into()),
            },
            RegionWorkerEvent::Memory {
                mib: 64,
                live_mib: 32,
                peak_mib: 48,
                after: "gen".into(),
                grids: 3,
                eras: 2,
            },
            RegionWorkerEvent::PassDone {
                age: YearsBp(1000.0),
                worker_ms: 12.4,
                for_the_page: true,
            },
            RegionWorkerEvent::PassFailed {
                age: YearsBp(1000.0),
                error: WorkerError::Reported("no grid".into()),
            },
            RegionWorkerEvent::PassStartedForPage {
                age: YearsBp(1000.0),
                id: 7,
            },
            RegionWorkerEvent::TimedOut { stage: "prep" },
            RegionWorkerEvent::MainThreadOnly {
                choice: "off".into(),
                mobile: true,
            },
            RegionWorkerEvent::CouldNotStart {
                error: WorkerError::Reported("unsupported".into()),
            },
            RegionWorkerEvent::Starting {
                table_bytes: 1024,
                setup_bytes: 512,
            },
            RegionWorkerEvent::Restarted { restarts: 1 },
            RegionWorkerEvent::GaveUp { restarts: 5 },
            RegionWorkerEvent::RegionGenerated {
                worker_ms: 40.2,
                wall_ms: 55.8,
                prep_ms: 10.1,
            },
            RegionWorkerEvent::RegionFallback {
                error: WorkerError::Reported("missing".into()),
            },
            RegionWorkerEvent::CanKeep { regions: 13 },
            RegionWorkerEvent::RegionKept {
                worker_ms: 21_000.4,
                wall_ms: 22_000.0,
            },
            RegionWorkerEvent::RegionRecalled { wall_ms: 300.0 },
        ];
        tracing::subscriber::with_default(subscriber, || {
            for event in &events {
                event.log();
            }
        });
        let lines = capture.0.lock().unwrap().clone();
        assert_eq!(lines.len(), events.len(), "{lines:?}");
        assert!(lines[0].starts_with("WARN") && lines[0].contains("boom"));
        assert!(lines[1].starts_with("INFO") && lines[1].contains("region worker ready"));
        assert!(lines[4].contains("worker_ms=\"12\""));
        assert!(lines[13].contains("worker_ms=\"40\"") && lines[13].contains("wall_ms=\"56\""));
        assert!(lines[12].starts_with("WARN") && lines[12].contains("restarts=5"));
        assert!(lines[14].starts_with("WARN") && lines[14].contains("missing"));
        assert!(lines[15].contains("regions=13"));
        assert!(lines[16].contains("worker_ms=\"21000\""));
        assert!(lines[17].contains("wall_ms=\"300\""));
    }
}
