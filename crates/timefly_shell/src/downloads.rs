//! Native tile fallback and shared verified download cache. Local files always win. Only
//! paths from compiled pins or their authenticated terrain manifest can trigger
//! a download. OSM, OpenHistoricalMap and modern packs and railway tiles come from
//! separately pinned commits of the data repository, which keeps them for as long as an installed
//! game asks: Pages has only the files of the newest build.
use crate::region::tiles::{FileEntry, OVERVIEW_PATH, TILE_MANIFEST_PATH, TileManifest, tile_path};
use bevy::{
    app::App,
    asset::{
        AssetApp,
        io::{
            AssetReader, AssetReaderError, AssetSourceBuilder, AssetSourceId, PathStream, Reader,
            VecReader, file::FileAssetReader,
        },
    },
    prelude::Resource,
};
use std::{
    collections::HashMap,
    io::{self, Read},
    path::{Path, PathBuf},
    sync::{
        Arc, LazyLock, OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use timefly_core::sha256::sha256_hex;

pub(crate) const PAGES: &str = "https://tf.adsouza.net/assets/";
pub(crate) const DATA_REVISION: Option<&str> = option_env!("TIMEFLY_DATA_REVISION");
type Index = HashMap<PathBuf, FileEntry>;

mod ahead;

static OHM_PACKS: LazyLock<Index> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../data/historical/packs.json"))
        .expect("compiled OpenHistoricalMap pins")
});

static MODERN_PACKS: LazyLock<Index> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../data/modern/packs.json"))
        .expect("compiled modern survey pins")
});

static OSM_PACKS: LazyLock<Index> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../data/osm/history/packs.json"))
        .expect("compiled OSM survey pins")
});

/// The tiles as they were baked. Pages has them compressed, for the browser.
static RAILWAY_TILES: LazyLock<Index> = LazyLock::new(|| {
    let tiles: Index = serde_json::from_str(include_str!("../../../data/railways/packs.json"))
        .expect("compiled railway pins");
    let named = |(name, pin)| (Path::new("railways").join(name), pin);
    tiles.into_iter().map(named).collect()
});

fn asset_url(name: &str) -> String {
    let base = match name.split_once('/').map(|(layer, _)| layer) {
        Some("osm-roads" | "osm-buildings") => crate::osm_assets(),
        Some(
            "modern-buildings" | "modern-roads" | "modern-piers" | "modern-streets" | "modern-golf",
        ) => crate::modern_assets(),
        Some(
            "historical-roads" | "ohm-buildings" | "ohm-industry" | "ohm-political"
            | "today-districts",
        ) => crate::ohm_assets(),
        Some("railways") => {
            crate::survey_assets(include_str!("../../../data/railways/revision.txt"))
        }
        _ => return format!("{PAGES}{name}"),
    };
    format!("{base}/{name}")
}

/// The client for the game's tiles and packs, which a region waits for only so long: a request
/// gives up after 25 s in all.
fn https_agent() -> ureq::Agent {
    agent_config()
        .timeout_global(Some(Duration::from_secs(25)))
        .build()
        .into()
}

/// The client for the world tables, which the game can't start without: a request takes as long
/// as its bytes keep coming, and gives up when none have for [`STALL_LIMIT`].
pub(crate) fn table_agent() -> ureq::Agent {
    agent_config()
        .timeout_per_read(Some(STALL_LIMIT))
        .build()
        .into()
}

/// The clients for a release of the game ([`crate::updates`]): one that shows where GitHub
/// redirects to, and one that goes there. Only a stand-in for GitHub may do without HTTPS.
pub(crate) fn release_agents(https_only: bool) -> [ureq::Agent; 2] {
    [0, 5].map(|redirects| {
        agent_config()
            .https_only(https_only)
            .max_redirects(redirects)
            .timeout_per_read(Some(STALL_LIMIT))
            .build()
            .into()
    })
}

/// How long a table's or a release's download may stand still.
const STALL_LIMIT: Duration = Duration::from_secs(25);

pub(crate) fn agent_config() -> ureq::config::ConfigBuilder<ureq::typestate::AgentScope> {
    ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(5)))
}

pub(crate) fn offline() -> bool {
    std::env::var_os("TIMEFLY_OFFLINE").is_some()
}

/// Where the game keeps the files it downloads, named by hash.
fn cache_dir() -> Option<PathBuf> {
    directories::BaseDirs::new().map(|d| d.cache_dir().join("time-fly/tiles"))
}

/// Play's asset reader: a file the assets folder lacks comes from the cache or its download, and
/// the packs a slim install leaves out are downloaded [`ahead`] of need.
pub fn register(app: &mut App) {
    let wanted_now = InUse::default();
    if let Some(cache) = cache_dir().filter(|_| !offline()) {
        ahead::start(app, cache, wanted_now.clone());
    }
    read_through(app, wanted_now, Lacking::default());
}

/// A capture tool's asset reader: [`register`]'s, but it downloads only what its pictures ask
/// for. The tool watches [`ToolDownloads`] to take each once its files are in.
pub fn register_for_tool(app: &mut App) {
    let downloads = ToolDownloads::default();
    app.insert_resource(downloads.clone());
    read_through(app, downloads.wanted_now, downloads.lacking);
}

fn read_through(app: &mut App, wanted_now: InUse, lacking: Lacking) {
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::platform_default("assets", None).with_reader(move || {
            Box::new(TileReader {
                wanted_now: wanted_now.clone(),
                lacking: lacking.clone(),
                ..TileReader::new(FileAssetReader::new("assets"), cache_dir(), !offline())
            })
        }),
    );
}

/// How often a pinned file could be had from neither the cache nor a download.
type Lacking = Arc<AtomicUsize>;

/// How a capture tool's downloads stand ([`register_for_tool`]).
#[derive(Resource, Clone, Default)]
pub struct ToolDownloads {
    wanted_now: InUse,
    lacking: Lacking,
}

impl ToolDownloads {
    /// Whether any is under way.
    pub fn under_way(&self) -> bool {
        self.wanted_now.any()
    }

    /// How many reads have failed so far. The game asks again for a file that a server refused.
    pub fn failed(&self) -> usize {
        self.lacking.load(Ordering::Relaxed)
    }
}

/// An assets folder read outside the asset server, by a headless tool.
pub struct AssetFolder {
    root: PathBuf,
    /// Where the files that the folder lacks come from.
    missing: Option<TileReader>,
}

impl AssetFolder {
    /// The folder at `root` and nothing else.
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.into(),
            missing: None,
        }
    }

    /// The folder at `root`, and the game's cache and downloads for what it lacks.
    pub fn with_game_cache(root: &Path) -> Self {
        Self::with_missing(root, cache_dir(), !offline())
    }

    fn with_missing(root: &Path, cache: Option<PathBuf>, online: bool) -> Self {
        let reader = TileReader::new(FileAssetReader::new(root), cache, online);
        Self {
            missing: Some(reader),
            ..Self::new(root)
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The file at `path`. The terrain grids' manifest has to be read before any grid.
    #[tracing::instrument(level = "debug", skip_all, fields(path), err(level = "debug"))]
    pub fn read(&self, path: &str) -> io::Result<Vec<u8>> {
        let local = std::fs::read(self.root.join(path));
        let Some(reader) = &self.missing else {
            return local;
        };
        let bytes = match local {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                bevy::tasks::block_on(reader.missing(Path::new(path))).map_err(io::Error::other)?
            }
            local => local?,
        };
        if path == TILE_MANIFEST_PATH {
            reader.index_terrain(&bytes);
        }
        Ok(bytes)
    }
}

/// How many downloads the game is waiting for, so that the ones [`ahead`] of need stand aside.
#[derive(Clone, Default)]
struct InUse(Arc<AtomicUsize>);

impl InUse {
    fn hold(&self) -> Held {
        self.0.fetch_add(1, Ordering::Relaxed);
        Held(self.clone())
    }

    fn any(&self) -> bool {
        self.0.load(Ordering::Relaxed) > 0
    }
}

/// One download the game waits for. An asset dropped mid-load lets go of it too.
struct Held(InUse);

impl Drop for Held {
    fn drop(&mut self) {
        self.0.0.fetch_sub(1, Ordering::Relaxed);
    }
}

struct TileReader {
    local: FileAssetReader,
    pins: Index,
    terrain: OnceLock<Index>,
    cache: Option<PathBuf>,
    agent: Option<ureq::Agent>,
    slots: async_lock::Semaphore,
    wanted_now: InUse,
    lacking: Lacking,
}

impl TileReader {
    fn new(local: FileAssetReader, cache: Option<PathBuf>, online: bool) -> Self {
        Self {
            local,
            pins: serde_json::from_str(include_str!("../../../data/native_downloads.json"))
                .expect("compiled download pins"),
            terrain: OnceLock::new(),
            cache,
            agent: online.then(https_agent),
            slots: async_lock::Semaphore::new(6),
            wanted_now: InUse::default(),
            lacking: Lacking::default(),
        }
    }

    // The game requests the manifest before any of its grids. A locally
    // supplied manifest still goes to the normal loader, even if unpinned.
    fn index_terrain(&self, bytes: &[u8]) {
        let Ok(manifest) = TileManifest::parse(bytes) else {
            return;
        };
        if manifest.manifest_sha256 != self.pins[Path::new(TILE_MANIFEST_PATH)].sha256 {
            return;
        }
        self.terrain.get_or_init(|| {
            let mut index = Index::new();
            if let Some(entry) = &manifest.overview {
                index.insert(manifest.payload_path(OVERVIEW_PATH).into(), entry.clone());
            }
            for (&(row, col), entry) in &manifest.tiles {
                index.insert(
                    manifest.payload_path(&tile_path(row, col)).into(),
                    entry.clone(),
                );
            }
            index
        });
    }

    async fn missing(&self, path: &Path) -> Result<Vec<u8>, AssetReaderError> {
        let Some((canonical, pin)) = self
            .pins
            .get_key_value(path)
            .or_else(|| self.terrain.get()?.get_key_value(path))
            .or_else(|| OHM_PACKS.get_key_value(path))
            .or_else(|| MODERN_PACKS.get_key_value(path))
            .or_else(|| OSM_PACKS.get_key_value(path))
            .or_else(|| RAILWAY_TILES.get_key_value(path))
        else {
            return Err(AssetReaderError::NotFound(path.into()));
        };
        let cache = self.cache.as_ref().map(|dir| dir.join(&pin.sha256));
        let agent = self.agent.clone();
        let pin = pin.clone();
        let name = canonical.to_str().expect("ASCII asset path").to_owned();
        // Files on the disk don't wait behind slow downloads for a slot.
        let held = {
            let (cache, pin) = (cache.clone(), pin.clone());
            blocking::unblock(move || cached(cache.as_deref(), &pin)).await
        };
        if let Some(bytes) = held {
            return Ok(bytes);
        }
        let _held = agent.is_some().then(|| self.wanted_now.hold());
        let _slot = self.slots.acquire().await;
        // Never occupy a Bevy I/O thread waiting on a blocking HTTPS request.
        let read = blocking::unblock(move || {
            cached_or_fetch(cache.as_deref(), &pin, || {
                let agent = agent.ok_or_else(|| AssetReaderError::NotFound(name.clone().into()))?;
                let url = asset_url(&name);
                fetch(&agent, &url, pin.bytes, |_| Ok(()))
            })
        })
        .await;
        if read.is_err() {
            self.lacking.fetch_add(1, Ordering::Relaxed);
        }
        read
    }
}

fn valid(bytes: &[u8], pin: &FileEntry) -> bool {
    bytes.len() as u64 == pin.bytes && sha256_hex(bytes) == pin.sha256
}

/// The pinned file as the disk holds it at `cache`, if it does and it is whole.
#[tracing::instrument(level = "trace", skip_all, fields(cache = ?cache, bytes = pin.bytes))]
fn cached(cache: Option<&Path>, pin: &FileEntry) -> Option<Vec<u8>> {
    let file = std::fs::File::open(cache?).ok()?;
    let mut bytes = Vec::with_capacity(pin.bytes as usize + 1);
    file.take(pin.bytes + 1).read_to_end(&mut bytes).ok()?;
    valid(&bytes, pin).then_some(bytes)
}

#[tracing::instrument(level = "debug", skip_all, fields(cache = ?cache, bytes = pin.bytes), err(level = "warn"))]
pub(crate) fn cached_or_fetch(
    cache: Option<&Path>,
    pin: &FileEntry,
    download: impl FnOnce() -> Result<Vec<u8>, AssetReaderError>,
) -> Result<Vec<u8>, AssetReaderError> {
    if let Some(bytes) = cached(cache, pin) {
        return Ok(bytes);
    }
    let bytes = download()?;
    if !valid(&bytes, pin) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "download differs from pinned bake",
        )
        .into());
    }
    if let Some(path) = cache {
        // Cache failures are logged by storage. Read-only disks can still play.
        let _ = crate::storage::cache_file(path, &bytes);
    }
    Ok(bytes)
}

/// The `size` bytes at `url`. `received` hears of each piece as it arrives and can stop the
/// download with an error.
#[tracing::instrument(level = "debug", skip(agent, received), err(level = "warn"))]
pub(crate) fn fetch(
    agent: &ureq::Agent,
    url: &str,
    size: u64,
    received: impl FnMut(u64) -> io::Result<()>,
) -> Result<Vec<u8>, AssetReaderError> {
    let response = agent.get(url).call().map_err(io::Error::other)?;
    read_response(response, url, size, received)
}

/// How much of a body is read between two calls of `received`.
const PIECE_BYTES: u64 = 256 * 1024;

/// The body of `url`'s `response`, read up to one byte past its expected `size` (so a longer
/// body shows as a mismatch), or why there is none.
fn read_response(
    mut response: ureq::http::Response<ureq::Body>,
    url: &str,
    size: u64,
    mut received: impl FnMut(u64) -> io::Result<()>,
) -> Result<Vec<u8>, AssetReaderError> {
    match response.status().as_u16() {
        200 => {
            let mut body = response.body_mut().as_reader().take(size + 1);
            let mut bytes = Vec::with_capacity(size as usize + 1);
            loop {
                let got = body.by_ref().take(PIECE_BYTES).read_to_end(&mut bytes)?;
                if got == 0 {
                    return Ok(bytes);
                }
                received(got as u64)?;
            }
        }
        404 => Err(AssetReaderError::NotFound(url.into())),
        status => Err(AssetReaderError::HttpError(status)),
    }
}

impl AssetReader for TileReader {
    async fn read<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        let manifest = path == Path::new(TILE_MANIFEST_PATH);
        let bytes = match self.local.read(path).await {
            Ok(reader) if !manifest => return Ok(Box::new(reader) as Box<dyn Reader>),
            Ok(mut reader) => {
                let mut bytes = Vec::new();
                reader.read_to_end(&mut bytes).await?;
                bytes
            }
            Err(AssetReaderError::NotFound(_)) => self.missing(path).await?,
            Err(error) => return Err(error),
        };
        if manifest {
            self.index_terrain(&bytes);
        }
        Ok(Box::new(VecReader::new(bytes)))
    }

    async fn read_meta<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        self.local.read_meta(path).await
    }

    async fn read_directory<'a>(
        &'a self,
        path: &'a Path,
    ) -> Result<Box<PathStream>, AssetReaderError> {
        self.local.read_directory(path).await
    }

    async fn is_directory<'a>(&'a self, path: &'a Path) -> Result<bool, AssetReaderError> {
        self.local.is_directory(path).await
    }
}

#[cfg(test)]
mod tests;
