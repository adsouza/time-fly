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
    retry: AssetRetry,
}

impl<A: bevy::asset::Asset> SceneryLoad<A> {
    pub(crate) fn new(handle: bevy::asset::Handle<A>, started_s: f64) -> Self {
        Self {
            handle: Some(handle),
            started_s,
            retry: AssetRetry::default(),
        }
    }

    pub(crate) fn get<'a>(&self, assets: &'a bevy::asset::Assets<A>) -> Option<&'a A> {
        assets.get(self.handle.as_ref()?.id())
    }

    /// Whether this scenery input has already been omitted until eviction.
    pub(crate) fn is_omitted(&self) -> bool {
        self.handle.is_none()
    }

    /// Whether the input has loaded or been omitted. A passing failure is loaded again after
    /// [`RETRY_DELAYS_S`], within the one time limit of the first try.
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
        let timed_out = crate::grid_load::load_timed_out(self.started_s, now_s, None);
        if !timed_out && self.retry.retry_at_s.is_some() {
            if self.retry.due(now_s)
                && let Some(path) = handle.path()
            {
                self.retry.retry_at_s = None;
                self.handle = Some(server.load(path.clone()));
            }
            return false;
        }
        let failed = match server.get_load_state(handle.id()) {
            Some(bevy::asset::LoadState::Failed(error)) => {
                self.retry
                    .record(transport_failure(&error).retryable, now_s);
                true
            }
            _ => false,
        };
        if failed && !timed_out && self.retry.retry_at_s.is_some() {
            return false;
        }
        if failed || timed_out {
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

/// A pack that a busy server refused is loaded again after the shared delays, and one that is
/// not there is omitted at once.
#[cfg(test)]
#[test]
fn scenery_retries_a_passing_failure_and_omits_a_lasting_one() {
    use bevy::asset::io::{
        AssetReader, AssetReaderError, AssetSourceBuilder, AssetSourceId, PathStream, Reader,
        VecReader,
    };
    use bevy::prelude::*;
    use std::path::Path;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[derive(Asset, TypePath)]
    struct Bytes;
    #[derive(Default, TypePath)]
    struct BytesLoader;
    impl bevy::asset::AssetLoader for BytesLoader {
        type Asset = Bytes;
        type Settings = ();
        type Error = std::io::Error;
        async fn load(
            &self,
            _: &mut dyn Reader,
            _: &(),
            _: &mut bevy::asset::LoadContext<'_>,
        ) -> Result<Bytes, std::io::Error> {
            Ok(Bytes)
        }
        fn extensions(&self) -> &[&str] {
            &["bytes"]
        }
    }
    /// Refuses `busy.bytes` twice, then serves it. Has nothing else.
    struct Server(Arc<AtomicU32>);
    impl AssetReader for Server {
        async fn read<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
            if path != Path::new("busy.bytes") {
                return Err(AssetReaderError::NotFound(path.into()));
            }
            if self.0.fetch_add(1, Ordering::SeqCst) < 2 {
                return Err(AssetReaderError::HttpError(503));
            }
            Ok(VecReader::new(vec![1]))
        }
        async fn read_meta<'a>(
            &'a self,
            path: &'a Path,
        ) -> Result<impl Reader + 'a, AssetReaderError> {
            Err::<VecReader, _>(AssetReaderError::NotFound(path.into()))
        }
        async fn read_directory<'a>(
            &'a self,
            path: &'a Path,
        ) -> Result<Box<PathStream>, AssetReaderError> {
            Err(AssetReaderError::NotFound(path.into()))
        }
        async fn is_directory<'a>(&'a self, _: &'a Path) -> Result<bool, AssetReaderError> {
            Ok(false)
        }
    }

    let tries = Arc::new(AtomicU32::new(0));
    let served = tries.clone();
    let mut app = App::new();
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(move || Box::new(Server(served.clone()))),
    )
    .add_plugins((MinimalPlugins, AssetPlugin::default()))
    .init_asset::<Bytes>()
    .init_asset_loader::<BytesLoader>();
    // Runs the app until the load at `path` settles or `now_s` is over.
    let wait = |app: &mut App, load: &mut SceneryLoad<Bytes>, now_s: f64, until: u32| {
        for _ in 0..2_000 {
            app.update();
            let world = app.world();
            let server = world.resource::<AssetServer>();
            if load.settled(server, world.resource::<Assets<Bytes>>(), now_s) {
                return true;
            }
            if load.retry.attempts as u32 >= until && load.retry.retry_at_s.is_some() {
                return false;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        panic!("the load never answered");
    };
    let start = |app: &App, path: &'static str| {
        SceneryLoad::<Bytes>::new(app.world().resource::<AssetServer>().load(path), 0.)
    };
    let mut busy = start(&app, "busy.bytes");
    assert!(!wait(&mut app, &mut busy, 0., 1));
    assert!(!wait(&mut app, &mut busy, 1.9, 1), "too early to ask again");
    assert_eq!(tries.load(Ordering::SeqCst), 1);
    assert!(!wait(&mut app, &mut busy, 2., 2));
    assert!(wait(&mut app, &mut busy, 10., 3) && !busy.is_omitted());
    assert_eq!(tries.load(Ordering::SeqCst), 3);

    let mut missing = start(&app, "missing.bytes");
    assert!(wait(&mut app, &mut missing, 0., 1) && missing.is_omitted());
}
