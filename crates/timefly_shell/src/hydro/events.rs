//! Domain events for the continental hydrology pass and climate loads (spec §20). Registered
//! once in `HydroPlugin::build` via `add_structured_domain_event`.

use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;

use super::HydroPassFailed;

impl HydroPassFailed {
    pub(crate) fn log(&self) {
        warn!(
            event = std::any::type_name::<Self>(),
            age_years = self.age.0,
            failure_kind = self.reason.classification().kind,
            retry_at_s = self.retry_at_s,
            error = %self.reason,
            "continental pass failed"
        );
    }
}

/// Metrics emitted when a continental hydrology pass completes.
#[derive(Message, Clone, Debug)]
pub struct HydroPassMetrics {
    pub age: YearsBp,
    pub wall_ms: u32,
    pub cpu_ms: u32,
    pub sampling_ms: u32,
    pub longest_sample_step_ms: Option<f64>,
    pub slices: u32,
    pub longest_slice_ms: f64,
    pub longest_step_ms: f64,
    pub longest_step_stage: String,
    pub nodes: u32,
    pub river_nodes: u32,
    pub lakes: u32,
    pub units: u64,
    pub working_bytes: usize,
    pub result_bytes: usize,
    pub beyer_rainfall: bool,
    pub platform: &'static str,
}

impl HydroPassMetrics {
    pub(crate) fn log(&self) {
        // Keep the message text verbatim (`tests/region_loading.rs` checks for it).
        info!(
            event = std::any::type_name::<Self>(),
            age_years = self.age.0,
            wall_ms = self.wall_ms,
            cpu_ms = self.cpu_ms,
            sampling_ms = self.sampling_ms,
            longest_sample_step_ms = self.longest_sample_step_ms,
            slices = self.slices,
            longest_slice_ms = format!("{:.1}", self.longest_slice_ms),
            longest_step_ms = format!("{:.1}", self.longest_step_ms),
            longest_step_stage = self.longest_step_stage.as_str(),
            nodes = self.nodes,
            river_nodes = self.river_nodes,
            lakes = self.lakes,
            units = self.units,
            working_bytes = self.working_bytes,
            result_bytes = self.result_bytes,
            climate = if self.beyer_rainfall {
                "beyer"
            } else {
                "zonal"
            },
            platform = self.platform,
            "continental pass done"
        );
    }
}

/// Non-fatal notices and warnings from the continental pass scheduler and cache.
#[derive(Message, Clone, Debug)]
pub enum HydroPassNotice {
    StaleDroppedForRegion {
        age: YearsBp,
    },
    WaitDeadline {
        age: YearsBp,
        wait_s: f64,
    },
    RecoveredDropped {
        age: YearsBp,
    },
    RecoveredKeptForShown {
        age: YearsBp,
    },
    WorkerFallback {
        age: YearsBp,
        error: crate::region::worker::WorkerError,
    },
    ShippedRefused {
        age: YearsBp,
        error: String,
    },
    UnplacedLakeLevel {
        age: YearsBp,
        lake: String,
    },
    MissingInputs {
        age: YearsBp,
        missing: String,
    },
}

impl HydroPassNotice {
    pub(crate) fn log(&self) {
        let event = std::any::type_name::<Self>();
        match self {
            Self::StaleDroppedForRegion { age } => info!(
                event,
                age_years = age.0,
                "the era's pass did without an input that has loaded since; it runs again for \
                 this region"
            ),
            Self::WaitDeadline { age, wait_s } => warn!(
                event,
                age_years = age.0,
                wait_s,
                "the era's continental pass is taking too long; the region generates \
                 without its rivers and lakes"
            ),
            Self::RecoveredDropped { age } => info!(
                event,
                age_years = age.0,
                "an input the era's continental pass did without has loaded; the pass runs \
                 again for the era's next region"
            ),
            Self::RecoveredKeptForShown { age } => info!(
                event,
                age_years = age.0,
                "an input the era's continental pass did without has loaded; the shown \
                 region's neighbours keep the pass, and the next entry runs it again"
            ),
            Self::WorkerFallback { age, error } => warn!(
                event,
                age_years = age.0,
                error = %error,
                "the region worker could not run the era's pass; the page runs it"
            ),
            Self::ShippedRefused { age, error } => warn!(
                event,
                age_years = age.0,
                error = error.as_str(),
                "the pass shipped for the era can't be used; it was worked out"
            ),
            // Keep the message text verbatim (`tests/region_loading.rs` checks for it).
            Self::UnplacedLakeLevel { age, lake } => warn!(
                event,
                lake = lake.as_str(),
                age_years = age.0,
                "the lake level table's entry fits no depression, sits below every land node or \
                 conflicts with another; the lake keeps the pass's own level"
            ),
            Self::MissingInputs { age, missing } => info!(
                event,
                age_years = age.0,
                missing = missing.as_str(),
                "the continental pass did without inputs; it runs again once they load"
            ),
        }
    }
}

/// Fallback warnings emitted when climate manifests/grids cannot be used.
#[derive(Message, Clone, Debug)]
pub enum ClimateFallback {
    ManifestUnavailable {
        path: String,
        error: String,
        retry_at_s: Option<f64>,
    },
    TodayBiomes {
        reason: String,
    },
}

impl ClimateFallback {
    pub(crate) fn log(&self) {
        let event = std::any::type_name::<Self>();
        match self {
            // Keep the message text verbatim (`tests/region_loading.rs` checks for it).
            Self::ManifestUnavailable {
                path,
                error,
                retry_at_s,
            } => warn!(
                event,
                path = path.as_str(),
                error = error.as_str(),
                retry_at_s,
                "climate data unavailable; using fallback climate"
            ),
            Self::TodayBiomes { reason } => {
                warn!(
                    event,
                    reason = reason.as_str(),
                    "region entered with today's biomes"
                );
            }
        }
    }
}
