//! The one rule for a session's asset loads: how long one may take, which failures may pass, and
//! when the file is asked for again.
//!
//! - **Time limit**: [`crate::grid_load::load_timeout_s`], by the file's size where it is known, on
//!   the load clock ([`load_step`]).
//! - **Which failures pass** ([`reader_failure`]): a dropped connection, an HTTP 408, 429 or 5xx.
//!   A missing or broken file is not asked for again.
//! - **When**: after [`RETRY_DELAYS_S`] where the game waits for the file or a fallback stands in,
//!   and on through [`PATIENT_DELAYS_S`] where nothing waits and it is welcome late (sounds,
//!   borders, the Great Wall, paintings: [`LateLoads`]).
//!
//! `tools/dev/check-architecture.py` fails a module that reads a load's failure any other way.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::asset::{Asset, AssetLoadError, AssetServer, Handle, LoadState, UntypedAssetId};

/// How long after each failure a file is asked for again (s).
pub(crate) const RETRY_DELAYS_S: [f64; 2] = [2.0, 8.0];

/// [`RETRY_DELAYS_S`], and on for a few minutes, for a file nothing waits for: a brief outage (on
/// the web, GitHub Pages sometimes answers 503) doesn't lose it for the session.
pub(crate) const PATIENT_DELAYS_S: [f64; 5] = [2.0, 8.0, 30.0, 60.0, 120.0];

#[derive(Debug)]
pub(crate) struct AssetRetry {
    delays_s: &'static [f64],
    attempts: usize,
    pub(crate) retry_at_s: Option<f64>,
}

impl Default for AssetRetry {
    fn default() -> Self {
        Self::after(&RETRY_DELAYS_S)
    }
}

impl AssetRetry {
    fn after(delays_s: &'static [f64]) -> Self {
        Self {
            delays_s,
            attempts: 0,
            retry_at_s: None,
        }
    }

    /// For a file nothing waits for ([`PATIENT_DELAYS_S`]).
    pub(crate) fn patient() -> Self {
        Self::after(&PATIENT_DELAYS_S)
    }

    pub(crate) fn due(&self, now_s: f64) -> bool {
        self.retry_at_s.is_some_and(|at| at <= now_s)
    }

    /// Whether the load has failed before, so a load in flight is a retry. Jobs never wait on a
    /// retry: until it lands they treat the input as unavailable.
    pub(crate) fn failed_before(&self) -> bool {
        self.attempts > 0
    }

    pub(crate) fn record(&mut self, retryable: bool, now_s: f64) {
        self.retry_at_s = self
            .delays_s
            .get(self.attempts)
            .filter(|_| retryable)
            .map(|delay| now_s + delay);
        self.attempts += 1;
    }
}

/// Where a load stands.
#[derive(Debug)]
pub(crate) enum LoadStep {
    Waiting,
    Loaded,
    Failed(Arc<AssetLoadError>),
    /// Not finished within its limit (s).
    TimedOut(f64),
}

/// Where the load of `handle` stands at `now_s`, asked for at `started_s`; `bytes` is its file's
/// size where that is known.
pub(crate) fn load_step<A: Asset>(
    server: &AssetServer,
    handle: &Handle<A>,
    started_s: f64,
    now_s: f64,
    bytes: Option<u64>,
) -> LoadStep {
    match server.load_state(handle.id()) {
        LoadState::Loaded => LoadStep::Loaded,
        LoadState::Failed(e) => LoadStep::Failed(e),
        _ if crate::grid_load::load_timed_out(started_s, now_s, bytes) => {
            LoadStep::TimedOut(crate::grid_load::load_timeout_s(bytes))
        }
        _ => LoadStep::Waiting,
    }
}

/// A load that something waits for: a passing failure is asked for again after [`RETRY_DELAYS_S`],
/// within the one time limit of the first try.
#[derive(Debug)]
pub(crate) struct WaitedLoad {
    pub(crate) started_s: f64,
    pub(crate) bytes: Option<u64>,
    retry: AssetRetry,
}

impl WaitedLoad {
    pub(crate) fn new(started_s: f64, bytes: Option<u64>) -> Self {
        Self {
            started_s,
            bytes,
            retry: AssetRetry::default(),
        }
    }

    /// Where the load of `handle` stands: [`LoadStep::Failed`] only once it won't be asked for
    /// again. `passing` tells the failures that may pass; `again` asks for the file.
    pub(crate) fn step<A: Asset>(
        &mut self,
        server: &AssetServer,
        handle: &mut Handle<A>,
        now_s: f64,
        passing: impl Fn(&AssetLoadError) -> bool,
        again: impl FnOnce() -> Handle<A>,
    ) -> LoadStep {
        if crate::grid_load::load_timed_out(self.started_s, now_s, self.bytes) {
            self.retry.retry_at_s = None;
            return load_step(server, handle, self.started_s, now_s, self.bytes);
        }
        if self.retry.retry_at_s.is_some() {
            if self.retry.due(now_s) {
                self.retry.retry_at_s = None;
                *handle = again();
            }
            return LoadStep::Waiting;
        }
        let step = load_step(server, handle, self.started_s, now_s, self.bytes);
        if let LoadStep::Failed(e) = &step {
            self.retry.record(passing(e), now_s);
            if self.retry.retry_at_s.is_some() {
                return LoadStep::Waiting;
            }
        }
        step
    }
}

/// Files nothing waits for, asked for again after [`PATIENT_DELAYS_S`] where they failed for a
/// passing reason. Keyed by asset: a failed path loads anew under the same id, so every holder of
/// the handle gets it.
#[derive(Default)]
pub(crate) struct LateLoads(HashMap<UntypedAssetId, Late>);

struct Late {
    /// Its time is `None` while the file loads.
    retry: AssetRetry,
    given_up: bool,
}

impl LateLoads {
    /// Whether this file won't be asked for again.
    pub(crate) fn given_up<A: Asset>(&self, handle: &Handle<A>) -> bool {
        self.0
            .get(&handle.id().untyped())
            .is_some_and(|late| late.given_up)
    }

    /// Takes in the failures among `handles`, and asks again for those whose wait is over.
    pub(crate) fn retry<'a, A: Asset>(
        &mut self,
        server: &AssetServer,
        handles: impl Iterator<Item = &'a Handle<A>>,
        now_s: f64,
    ) {
        for handle in handles {
            let Some(LoadState::Failed(error)) = server.get_load_state(handle.id()) else {
                continue;
            };
            let late = self.0.entry(handle.id().untyped()).or_insert_with(|| Late {
                retry: AssetRetry::patient(),
                given_up: false,
            });
            if late.given_up {
                continue;
            }
            if late.retry.retry_at_s.is_none() {
                late.retry
                    .record(transport_failure(&error).retryable, now_s);
                late.given_up = late.retry.retry_at_s.is_none();
                if late.given_up {
                    tracing::warn!(path = ?handle.path(), %error, "not loaded, left out");
                    continue;
                }
            }
            if late.retry.due(now_s) {
                late.retry.retry_at_s = None;
                if let Some(path) = handle.path() {
                    tracing::info!(%path, attempt = late.retry.attempts, "asking again");
                    let _ = server.load::<A>(path.clone());
                }
            }
        }
    }

    /// How often `handle`'s file has failed.
    #[cfg(test)]
    pub(crate) fn failures<A: Asset>(&self, handle: &Handle<A>) -> usize {
        self.0
            .get(&handle.id().untyped())
            .map_or(0, |late| late.retry.attempts)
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
    load: WaitedLoad,
}

impl<A: bevy::asset::Asset> SceneryLoad<A> {
    pub(crate) fn new(handle: bevy::asset::Handle<A>, started_s: f64) -> Self {
        Self {
            handle: Some(handle),
            load: WaitedLoad::new(started_s, None),
        }
    }

    pub(crate) fn get<'a>(&self, assets: &'a bevy::asset::Assets<A>) -> Option<&'a A> {
        assets.get(self.handle.as_ref()?.id())
    }

    /// Whether this scenery input has already been omitted until eviction.
    pub(crate) fn is_omitted(&self) -> bool {
        self.handle.is_none()
    }

    /// Whether the input has loaded or been omitted ([`WaitedLoad`]).
    pub(crate) fn settled(
        &mut self,
        server: &bevy::asset::AssetServer,
        assets: &bevy::asset::Assets<A>,
        now_s: f64,
    ) -> bool {
        let Some(handle) = self.handle.as_mut() else {
            return true;
        };
        if assets.contains(handle.id()) {
            return true;
        }
        let path = handle.path().cloned();
        let step = self.load.step(
            server,
            handle,
            now_s,
            |e| transport_failure(e).retryable,
            || {
                path.clone()
                    .map_or_else(Handle::default, |p| server.load(p))
            },
        );
        match step {
            LoadStep::Waiting | LoadStep::Loaded => false,
            LoadStep::Failed(_) | LoadStep::TimedOut(_) => {
                tracing::warn!(?path, "omitting unavailable scenery until eviction");
                self.handle = None;
                true
            }
        }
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
            if load.load.retry.attempts as u32 >= until && load.load.retry.retry_at_s.is_some() {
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
