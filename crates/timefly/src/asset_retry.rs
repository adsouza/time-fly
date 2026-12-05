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

/// Transport errors follow the shared retry policy. Each manifest owns its decode errors.
pub(crate) fn retryable_manifest_error<E: std::error::Error + 'static>(
    error: &bevy::asset::AssetLoadError,
    is_io: fn(&E) -> bool,
) -> bool {
    if let bevy::asset::AssetLoadError::AssetLoaderError(loader) = error {
        return loader.error().downcast_ref::<E>().is_some_and(is_io);
    }
    transport_failure(error).retryable
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct FailurePolicy {
    pub(crate) kind: &'static str,
    pub(crate) retryable: bool,
}
impl FailurePolicy {
    pub(crate) fn new(kind: &'static str, retryable: bool) -> Self {
        Self { kind, retryable }
    }
}

pub(crate) fn transport_failure(source: &bevy::asset::AssetLoadError) -> FailurePolicy {
    use bevy::asset::{AssetLoadError, io::AssetReaderError};
    match source {
        AssetLoadError::AssetReaderError(AssetReaderError::Io(e)) => {
            use std::io::ErrorKind::*;
            FailurePolicy::new(
                "frame_io",
                !matches!(
                    e.kind(),
                    PermissionDenied | InvalidInput | InvalidData | NotFound
                ),
            )
        }
        AssetLoadError::AssetReaderError(AssetReaderError::HttpError(code)) => {
            FailurePolicy::new("frame_http", matches!(code, 408 | 429 | 500..=599))
        }
        AssetLoadError::AssetReaderError(AssetReaderError::NotFound(_)) => {
            FailurePolicy::new("frame_not_found", false)
        }
        _ => FailurePolicy::new("frame_asset", false),
    }
}
