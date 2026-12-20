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
    match source {
        bevy::asset::AssetLoadError::AssetReaderError(e) => reader_failure(e),
        _ => FailurePolicy::new("frame_asset", false),
    }
}

/// A file read's failure: a dropped connection or a server's passing trouble (an HTTP timeout,
/// rate limit or 5xx) may go away; a missing or unreadable file won't.
pub(crate) fn reader_failure(source: &bevy::asset::io::AssetReaderError) -> FailurePolicy {
    use bevy::asset::io::AssetReaderError;
    match source {
        AssetReaderError::Io(e) => {
            use std::io::ErrorKind::*;
            FailurePolicy::new(
                "frame_io",
                !matches!(
                    e.kind(),
                    PermissionDenied | InvalidInput | InvalidData | NotFound
                ),
            )
        }
        AssetReaderError::HttpError(code) => {
            FailurePolicy::new("frame_http", matches!(code, 408 | 429 | 500..=599))
        }
        AssetReaderError::NotFound(_) => FailurePolicy::new("frame_not_found", false),
    }
}

/// Once a scenery input is omitted, ignore late arrivals until eviction. A
/// partially placed neighbourhood must keep the same reservations throughout.
pub(crate) struct SceneryLoad<A: bevy::asset::Asset> {
    handle: Option<bevy::asset::Handle<A>>,
    started_s: f64,
}

impl<A: bevy::asset::Asset> SceneryLoad<A> {
    pub(crate) fn new(handle: bevy::asset::Handle<A>, started_s: f64) -> Self {
        Self {
            handle: Some(handle),
            started_s,
        }
    }

    pub(crate) fn get<'a>(&self, assets: &'a bevy::asset::Assets<A>) -> Option<&'a A> {
        assets.get(self.handle.as_ref()?.id())
    }

    /// Whether this scenery input has already been omitted until eviction.
    pub(crate) fn is_omitted(&self) -> bool {
        self.handle.is_none()
    }

    pub(crate) fn settled(
        &mut self,
        server: &bevy::asset::AssetServer,
        assets: &bevy::asset::Assets<A>,
        now_s: f64,
    ) -> bool {
        let Some(handle) = self.handle.as_ref() else {
            return true;
        };
        if assets.contains(handle.id()) {
            return true;
        }
        if matches!(
            server.get_load_state(handle.id()),
            Some(bevy::asset::LoadState::Failed(_))
        ) || crate::grid_load::load_timed_out(self.started_s, now_s, None)
        {
            tracing::warn!(path = ?handle.path(), "omitting unavailable scenery until eviction");
            self.handle = None;
            return true;
        }
        false
    }
}

#[cfg(test)]
#[test]
fn missing_scenery_stops_blocking_and_ignores_late_assets() {
    use bevy::prelude::*;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>();
    let mut meshes = Assets::<Mesh>::default();
    let h = meshes.reserve_handle();
    let mut load = SceneryLoad::new(h.clone(), 0.);
    let server = app.world().resource::<AssetServer>();
    assert!(!load.settled(server, &meshes, 0.));
    assert!(load.settled(server, &meshes, crate::grid_load::LOAD_TIMEOUT_S));
    meshes
        .insert(h.id(), Mesh::from(Cuboid::default()))
        .unwrap();
    assert!(load.get(&meshes).is_none());
}
