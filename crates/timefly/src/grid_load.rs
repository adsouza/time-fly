//! Checked grid transport and bounded residency. Domain owners choose shape and fallback.
use crate::{
    asset_retry::{AssetRetry, FailurePolicy, transport_failure},
    data::describe_load_error,
};
use bevy::asset::{AssetLoader, LoadContext, io::Reader};
use bevy::{
    asset::{AssetLoadError, LoadState},
    prelude::*,
};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::sync::Arc;
use timefly_core::formats::{FormatError, Grid, read_tfgrid};
use timefly_core::sha256::sha256_hex;
/// A load that has not finished after this long is abandoned, so a stalled fetch (not a 404,
/// which fails at once) never leaves "Descending..." up: a tile or the overview counts as
/// missing, the manifest as unavailable, and a frame fails the request. Measured on the
/// [`crate::clock::LoadClock`]: 20 s of running frames, so a paused or throttled page (a hidden tab, a laptop
/// asleep, a host that stops `requestAnimationFrame`) does not time out its loads.
pub use timefly_flow::navigate::LOAD_TIMEOUT_S;
use tracing::instrument;
/// The slowest transfer a large file is allowed before it times out (bytes per second, about
/// 4 Mbit/s): the 12.4 MB overview gets about 25 s, the tiles (about 100 kB) the plain
/// [`LOAD_TIMEOUT_S`].
pub const MIN_LOAD_RATE_BYTES_PER_S: f64 = 500_000.0;

/// How long a load of a `bytes`-long file may take (unknown size: [`LOAD_TIMEOUT_S`]).
pub fn load_timeout_s(bytes: Option<u64>) -> f64 {
    bytes.map_or(LOAD_TIMEOUT_S, |b| {
        LOAD_TIMEOUT_S.max(b as f64 / MIN_LOAD_RATE_BYTES_PER_S)
    })
}

/// Whether a load started at `started_s` has timed out at `now_s` ([`crate::clock::LoadClock`] seconds).
pub fn load_timed_out(started_s: f64, now_s: f64, bytes: Option<u64>) -> bool {
    now_s - started_s >= load_timeout_s(bytes)
}

/// A decoded `.tfgrid` kept on the CPU. It never becomes an [`Image`]. The region plugin takes
/// each one out of `Assets<CpuGrid>` as soon as it loads, so it holds no handle afterwards.
#[derive(Asset, TypePath, Debug)]
pub struct CpuGrid(pub Grid);

/// What a [`CpuGridLoader`] checks before decoding. Tiles and the overview pass their manifest
/// entry; the globe frames (whose manifest lists no hashes) pass nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CpuGridSettings {
    /// The expected file size.
    pub bytes: Option<u64>,
    /// The expected lowercase hex SHA-256 of the file.
    pub sha256: Option<String>,
}

/// Why a CPU grid failed to load. Messages name no file path: the caller logs the asset path.
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum CpuGridError {
    Io(String),
    /// The file's size differs from the manifest's (a truncated or partial download).
    Size {
        expected: u64,
        got: u64,
    },
    /// The file's SHA-256 differs from the manifest's.
    Sha256 {
        expected: String,
        got: String,
    },
    Format(#[source] FormatError),
}

impl fmt::Display for CpuGridError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CpuGridError::Io(e) => write!(f, "could not read: {e}"),
            CpuGridError::Size { expected, got } => {
                write!(f, "size {got} B does not match the manifest's {expected} B")
            }
            CpuGridError::Sha256 { expected, got } => write!(
                f,
                "sha256 {} does not match the manifest's {}",
                &got[..16.min(got.len())],
                &expected[..16.min(expected.len())]
            ),
            CpuGridError::Format(e) => write!(f, "{e}"),
        }
    }
}

/// Loads a `.tfgrid` as a [`CpuGrid`], checking its size and SHA-256 when the settings give
/// them.
#[derive(Default, TypePath)]
pub struct CpuGridLoader;

impl AssetLoader for CpuGridLoader {
    type Asset = CpuGrid;
    type Settings = CpuGridSettings;
    type Error = CpuGridError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        settings: &CpuGridSettings,
        load_context: &mut LoadContext<'_>,
    ) -> Result<CpuGrid, CpuGridError> {
        let mut bytes = Vec::new();
        reader
            .read_to_end(&mut bytes)
            .await
            .map_err(|e| CpuGridError::Io(e.to_string()))?;
        decode_cpu_grid(&bytes, settings, &load_context.path().to_string())
    }

    fn extensions(&self) -> &[&str] {
        &["tfgrid"]
    }
}

/// Checks `bytes` against `settings` and decodes them.
#[instrument(level = "debug", skip_all, fields(path = %path, len = bytes.len()), err)]
pub fn decode_cpu_grid(
    bytes: &[u8],
    settings: &CpuGridSettings,
    path: &str,
) -> Result<CpuGrid, CpuGridError> {
    if let Some(expected) = settings.bytes {
        let got = bytes.len() as u64;
        if got != expected {
            return Err(CpuGridError::Size { expected, got });
        }
    }
    if let Some(expected) = &settings.sha256 {
        let got = sha256_hex(bytes);
        if !got.eq_ignore_ascii_case(expected) {
            return Err(CpuGridError::Sha256 {
                expected: expected.clone(),
                got,
            });
        }
    }
    read_tfgrid(bytes)
        .map(CpuGrid)
        .map_err(CpuGridError::Format)
}

/// Takes a loaded CPU grid out of the asset storage (dropping the caller's handle afterwards
/// leaves no copy behind).
pub(crate) fn take_grid(
    grids: &mut Assets<CpuGrid>,
    handle: &Handle<CpuGrid>,
) -> Option<Arc<Grid>> {
    grids.remove(handle).map(|CpuGrid(grid)| Arc::new(grid))
}

pub(crate) fn load_checked(
    server: &AssetServer,
    path: &str,
    settings: CpuGridSettings,
) -> Handle<CpuGrid> {
    server
        .load_builder()
        .with_settings(move |s: &mut CpuGridSettings| *s = settings.clone())
        .load::<CpuGrid>(path.to_string())
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum GridFailure {
    #[error("{}",describe_load_error(path, source).trim_end())]
    Asset {
        path: String,
        source: Arc<AssetLoadError>,
    },
    #[error("the grid vanished after loading")]
    Vanished,
    #[error("the load timed out after {0:.0} s")]
    Timeout(f64),
    #[error("{0}")]
    Shape(&'static str),
}
/// The response to a missing optional grid. The data owner applies this fallback.
#[derive(Clone, Copy, Debug)]
pub(crate) enum GridFallback {
    Natural,
    Today,
    GlobeFrames,
}

impl GridFallback {
    fn message(self) -> &'static str {
        match self {
            Self::Natural => "land-use step unavailable; regions that read it stay natural",
            Self::Today => "climate data unavailable for this grid",
            Self::GlobeFrames => "terrain overview unavailable; region aprons use the globe frames",
        }
    }
}

impl GridFailure {
    fn policy(&self) -> FailurePolicy {
        match self {
            Self::Asset { source, .. } => classify_grid_load_error(source),
            Self::Vanished => FailurePolicy::new("grid_vanished", true),
            Self::Timeout(_) => FailurePolicy::new("grid_timeout", true),
            Self::Shape(_) => FailurePolicy::new("grid_shape", false),
        }
    }

    pub(crate) fn recover(
        &self,
        path: &str,
        fallback: GridFallback,
        retry: &mut AssetRetry,
        now: f64,
    ) {
        let policy = self.policy();
        retry.record(policy.retryable, now);
        warn!(path, error = %self, failure_kind = policy.kind, retry_at_s = retry.retry_at_s,
              ?fallback, "{}", fallback.message());
    }
}
pub(crate) fn classify_grid_load_error(source: &AssetLoadError) -> FailurePolicy {
    match source {
        AssetLoadError::AssetLoaderError(e) => match e.error().downcast_ref::<CpuGridError>() {
            Some(CpuGridError::Io(_)) => FailurePolicy::new("frame_io", true),
            Some(CpuGridError::Format(_)) => FailurePolicy::new("frame_format", false),
            Some(CpuGridError::Size { .. } | CpuGridError::Sha256 { .. }) => {
                FailurePolicy::new("frame_integrity", false)
            }
            None => FailurePolicy::new("frame_asset", false),
        },
        _ => transport_failure(source),
    }
}

pub(crate) struct GridLoad<K> {
    pub(crate) key: K,
    pub(crate) path: String,
    pub(crate) handle: Handle<CpuGrid>,
    bytes: Option<u64>,
    started_s: f64,
    claimed: bool,
}
impl<K> GridLoad<K> {
    pub(crate) fn start(
        server: &AssetServer,
        key: K,
        path: String,
        settings: CpuGridSettings,
        started_s: f64,
    ) -> Self {
        Self {
            key,
            bytes: settings.bytes,
            handle: load_checked(server, &path, settings),
            path,
            started_s,
            claimed: false,
        }
    }
    /// Run in Last after all consumers have had a chance to share the handle.
    pub(crate) fn release_abandoned(loads: &mut Vec<Self>) {
        loads.retain_mut(|load| std::mem::take(&mut load.claimed));
    }

    pub(crate) fn poll_validated(
        &mut self,
        server: &AssetServer,
        grids: &mut Assets<CpuGrid>,
        now: f64,
        valid: fn(&Grid) -> bool,
        shape: &'static str,
    ) -> Result<Option<Arc<Grid>>, GridFailure> {
        self.claimed = true;
        let grid = self.poll(server, grids, now)?;
        if grid.as_deref().is_some_and(|g| !valid(g)) {
            return Err(GridFailure::Shape(shape));
        }
        Ok(grid)
    }
    pub(crate) fn poll(
        &self,
        server: &AssetServer,
        grids: &mut Assets<CpuGrid>,
        now: f64,
    ) -> Result<Option<Arc<Grid>>, GridFailure> {
        match server.load_state(&self.handle) {
            LoadState::Loaded => match take_grid(grids, &self.handle) {
                Some(grid) => Ok(Some(grid)),
                None => Err(GridFailure::Vanished),
            },
            LoadState::Failed(source) => Err(GridFailure::Asset {
                path: self.path.clone(),
                source,
            }),
            _ if load_timed_out(self.started_s, now, self.bytes) => {
                Err(GridFailure::Timeout(load_timeout_s(self.bytes)))
            }
            _ => Ok(None),
        }
    }
}

/// Insert a new or promoted entry at the recent end, returning any eviction to its owner.
pub(crate) fn admit<T, const N: usize>(entries: &mut Vec<T>, entry: T) -> Option<T> {
    const {
        assert!(N > 0);
    }
    entries.push(entry);
    (entries.len() > N).then(|| entries.remove(0))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_loads_polled_this_frame_survive_cleanup() {
        let load = |claimed| GridLoad {
            key: (),
            path: String::new(),
            handle: Handle::default(),
            bytes: None,
            started_s: 0.0,
            claimed,
        };
        let mut loads = vec![load(true), load(false)];
        GridLoad::release_abandoned(&mut loads);
        assert_eq!(loads.len(), 1);
        GridLoad::release_abandoned(&mut loads);
        assert!(loads.is_empty());
    }

    #[test]
    fn evicts_oldest_after_promotion() {
        let mut entries = vec![1, 2];
        let touched = entries.remove(0);
        assert_eq!(admit::<_, 2>(&mut entries, touched), None);
        assert_eq!(admit::<_, 2>(&mut entries, 3), Some(2));
        assert_eq!(entries, [1, 3]);
    }
}
