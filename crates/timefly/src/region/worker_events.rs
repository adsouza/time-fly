//! Domain events for the region worker link (spec §20). Registered once in `RegionPlugin::build`
//! via `add_structured_domain_event` so `region/worker.rs` logs nothing by hand.

use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;

/// Lifecycle, memory, pass, and fallback events emitted by `region::worker`.
#[derive(Message, Clone, Debug)]
pub enum RegionWorkerEvent {
    Broke {
        error: String,
    },
    Ready,
    SetupFailed {
        error: String,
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
        error: String,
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
        error: String,
    },
    Starting {
        table_bytes: usize,
        setup_bytes: usize,
    },
    RegionGenerated {
        worker_ms: f64,
        wall_ms: f64,
        prep_ms: f64,
    },
    RegionFallback {
        error: String,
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
        }
    }
}
