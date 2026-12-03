//! Bounded retries for session asset loads, measured on the load clock.

pub(crate) const RETRY_DELAYS_S: [f64; 2] = [2.0, 8.0];

#[derive(Default, Debug)]
pub(crate) struct AssetRetry {
    attempts: usize,
    pub(crate) retry_at_s: Option<f64>,
}

impl AssetRetry {
    pub(crate) fn due(&self, now_s: f64) -> bool {
        self.retry_at_s.is_some_and(|at| at <= now_s)
    }

    /// Whether the load has failed before, so a load in flight is a retry. Jobs never wait on a
    /// retry: until it lands they treat the input as unavailable.
    pub(crate) fn failed_before(&self) -> bool {
        self.attempts > 0
    }

    pub(crate) fn record(&mut self, retryable: bool, now_s: f64) {
        self.retry_at_s = RETRY_DELAYS_S
            .get(self.attempts)
            .filter(|_| retryable)
            .map(|delay| now_s + delay);
        self.attempts += 1;
    }
}

/// Diagnostic kind and retry policy for the checked grid loader shared by frames and climate.
pub(crate) fn classify_grid_load_error(
    source: &bevy::asset::AssetLoadError,
) -> (&'static str, bool) {
    use crate::region::frames::CpuGridError;
    use bevy::asset::{AssetLoadError, io::AssetReaderError};
    match source {
        AssetLoadError::AssetReaderError(AssetReaderError::Io(e)) => {
            use std::io::ErrorKind::*;
            (
                "frame_io",
                !matches!(
                    e.kind(),
                    PermissionDenied | InvalidInput | InvalidData | NotFound
                ),
            )
        }
        AssetLoadError::AssetReaderError(AssetReaderError::HttpError(code)) => {
            ("frame_http", matches!(code, 408 | 429 | 500..=599))
        }
        AssetLoadError::AssetReaderError(AssetReaderError::NotFound(_)) => {
            ("frame_not_found", false)
        }
        AssetLoadError::AssetLoaderError(e) => match e.error().downcast_ref::<CpuGridError>() {
            Some(CpuGridError::Io(_)) => ("frame_io", true),
            Some(CpuGridError::Format(_)) => ("frame_format", false),
            Some(CpuGridError::Size { .. } | CpuGridError::Sha256 { .. }) => {
                ("frame_integrity", false)
            }
            None => ("frame_asset", false),
        },
        _ => ("frame_asset", false),
    }
}

pub(crate) fn retryable_asset_error(error: &bevy::asset::AssetLoadError) -> bool {
    use crate::hydro::climate::ClimateManifestLoadError;
    use crate::landuse::LandUseManifestLoadError;
    use crate::region::tiles::TileManifestError;
    if let bevy::asset::AssetLoadError::AssetLoaderError(loader) = error {
        let cause = loader.error();
        if matches!(
            cause.downcast_ref::<TileManifestError>(),
            Some(TileManifestError::Io(_))
        ) || matches!(
            cause.downcast_ref::<ClimateManifestLoadError>(),
            Some(ClimateManifestLoadError::Io(_))
        ) || matches!(
            cause.downcast_ref::<LandUseManifestLoadError>(),
            Some(LandUseManifestLoadError::Io(_))
        ) {
            return true;
        }
    }
    classify_grid_load_error(error).1
}
