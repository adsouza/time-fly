//! Present-day tiles for regions: the tile manifest, tile asset paths and a bounded cache of
//! decoded tiles.
//!
//! Every tile and the overview load through the asset server with the same relative path on
//! every platform (under the manifest’s generation directory for version 2). Desktop play
//! can fetch missing tiles from the web game's host. The loader checks size and SHA-256
//! against the manifest ([`FileEntry::settings`]).

use std::collections::HashMap;
use std::sync::Arc;

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext};
use bevy::prelude::*;
use serde::Deserialize;
use timefly_core::formats::Grid;
use timefly_core::region::tiles::TileSet;
pub use timefly_worldgen::tiles::{
    OVERVIEW_PATH, TILE_MANIFEST_PATH, TILE_MANIFEST_VERSION, TileManifestError, tile_path,
};
use timefly_worldgen::tiles::{TileFileEntry, TileManifestData, payload_path_for};
use tracing::instrument;

use super::frames::CpuGridSettings;

/// The cache's normal limit. A region that reads more than `TILE_CACHE_TILES −
/// TILE_CACHE_SLACK` tiles (near a pole, with moving plates) raises it to its own needs plus the
/// slack while it is current: see [`TileCache::capacity_for`].
pub const TILE_CACHE_TILES: usize = 96;
pub const TILE_CACHE_SLACK: usize = 16;

/// A file's manifest entry.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct FileEntry {
    pub bytes: u64,
    pub sha256: String,
}

impl FileEntry {
    /// The loader settings that check a download against this entry.
    pub fn settings(&self) -> CpuGridSettings {
        CpuGridSettings {
            bytes: Some(self.bytes),
            sha256: Some(self.sha256.clone()),
        }
    }
}

impl From<TileFileEntry> for FileEntry {
    fn from(entry: TileFileEntry) -> Self {
        Self {
            bytes: entry.bytes,
            sha256: entry.sha256,
        }
    }
}

/// The parsed `data/tiles/manifest.json`.
#[derive(Asset, TypePath, Clone, Debug, PartialEq)]
pub struct TileManifest {
    pub manifest_sha256: String,
    generation: Option<String>,
    pub overview: Option<FileEntry>,
    pub tiles: HashMap<(u8, u8), FileEntry>,
}

impl TileManifest {
    /// Resolve a standard tile asset path in the generation selected by this manifest.
    pub fn payload_path(&self, standard: &str) -> String {
        payload_path_for(self.generation.as_deref(), standard)
    }

    /// Parses and checks a manifest.
    #[instrument(level = "debug", skip_all, fields(len = bytes.len()), err)]
    pub fn parse(bytes: &[u8]) -> Result<TileManifest, TileManifestError> {
        let data = TileManifestData::parse(bytes)?;
        Ok(TileManifest {
            manifest_sha256: data.manifest_sha256,
            generation: data.generation,
            overview: data.overview.map(FileEntry::from),
            tiles: data
                .tiles
                .into_iter()
                .map(|(k, v)| (k, FileEntry::from(v)))
                .collect(),
        })
    }
}

#[derive(Default, TypePath)]
pub struct TileManifestLoader;

impl AssetLoader for TileManifestLoader {
    type Asset = TileManifest;
    type Settings = ();
    type Error = TileManifestError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<TileManifest, TileManifestError> {
        let mut bytes = Vec::new();
        reader
            .read_to_end(&mut bytes)
            .await
            .map_err(|e| TileManifestError::Io(e.to_string()))?;
        TileManifest::parse(&bytes)
    }

    fn extensions(&self) -> &[&str] {
        &["json"]
    }
}

#[derive(Debug)]
struct CachedTile {
    grid: Arc<Grid>,
    last_used: u64,
}

/// Decoded tiles, least recently used first out, plus the overview (which the cache keeps for
/// the session: one file, needed by every region). Holds [`TILE_CACHE_TILES`] tiles, or a
/// region's whole needed set plus [`TILE_CACHE_SLACK`] when that is larger; tiles the current
/// region needs are never evicted.
#[derive(Resource, Default, Debug)]
pub struct TileCache {
    manifest: Option<Arc<TileManifest>>,
    tiles: HashMap<(u8, u8), CachedTile>,
    pinned: Vec<(u8, u8)>,
    overview: Option<Arc<Grid>>,
    clock: u64,
}

impl TileCache {
    /// Retain decoded assets only while their checked byte count and digest still match.
    pub(crate) fn reconcile(&mut self, next: Arc<TileManifest>) -> bool {
        let Some(old) = self.manifest.replace(next.clone()) else {
            return false;
        };
        self.tiles.retain(|key, _| {
            next.tiles
                .get(key)
                .is_some_and(|entry| old.tiles.get(key) == Some(entry))
        });
        let changed = old.overview != next.overview;
        if changed {
            self.overview = None;
        }
        changed
    }

    /// Marks `keys` as pinned so unrelated writers (such as the globe stream) cannot evict them
    /// while a region job is loading.
    pub fn set_pinned(&mut self, keys: &[(u8, u8)]) {
        self.pinned.clear();
        self.pinned.extend_from_slice(keys);
    }

    /// Releases any previously pinned region-job tiles.
    pub fn clear_pinned(&mut self) {
        self.pinned.clear();
    }

    /// The limit while a region needing `needed` tiles is current.
    pub fn capacity_for(needed: usize) -> usize {
        TILE_CACHE_TILES.max(needed + TILE_CACHE_SLACK)
    }

    pub fn len(&self) -> usize {
        self.tiles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tiles.is_empty()
    }

    pub fn contains(&self, key: (u8, u8)) -> bool {
        self.tiles.contains_key(&key)
    }

    pub fn overview(&self) -> Option<&Arc<Grid>> {
        self.overview.as_ref()
    }

    /// Sets the overview after checking its shape ([`TileSet::set_overview`]).
    pub fn set_overview(
        &mut self,
        grid: Arc<Grid>,
    ) -> Result<(), timefly_core::region::tiles::TileError> {
        TileSet::new().set_overview(grid.clone())?;
        self.overview = Some(grid);
        Ok(())
    }

    /// Adds a tile after checking its shape ([`TileSet::insert`]), then evicts the least
    /// recently used tiles outside `needed` and the pinned set down to
    /// [`capacity_for`](Self::capacity_for).
    pub fn insert(
        &mut self,
        key: (u8, u8),
        grid: Arc<Grid>,
        needed: &[(u8, u8)],
    ) -> Result<(), timefly_core::region::tiles::TileError> {
        TileSet::new().insert(key.0, key.1, grid.clone())?;
        self.clock += 1;
        self.tiles.insert(
            key,
            CachedTile {
                grid,
                last_used: self.clock,
            },
        );
        self.evict(needed);
        Ok(())
    }

    fn evict(&mut self, needed: &[(u8, u8)]) {
        let protected = self
            .tiles
            .keys()
            .filter(|key| needed.contains(key) || self.pinned.contains(key))
            .count()
            .max(needed.len())
            .max(self.pinned.len());
        let capacity = Self::capacity_for(protected);
        while self.tiles.len() > capacity {
            let victim = self
                .tiles
                .iter()
                .filter(|(key, _)| !needed.contains(key) && !self.pinned.contains(key))
                .min_by_key(|(_, tile)| tile.last_used)
                .map(|(key, _)| *key);
            match victim {
                Some(key) => {
                    self.tiles.remove(&key);
                }
                None => break,
            }
        }
    }

    /// Marks those of `keys` it holds as just used: a region job that found them here counts on
    /// them, and the globe's own loads, finishing meanwhile, evict the least recently used.
    pub fn touch(&mut self, keys: &[(u8, u8)]) {
        self.clock += 1;
        for key in keys {
            if let Some(tile) = self.tiles.get_mut(key) {
                tile.last_used = self.clock;
            }
        }
    }

    /// The cached tiles among `keys` and the overview, without marking them used (the globe's
    /// clipmap reads the tiles its own stream loaded).
    pub fn peek_set(&self, keys: &[(u8, u8)]) -> TileSet {
        let mut set = TileSet::new();
        for key in keys {
            if let Some(tile) = self.tiles.get(key) {
                set.insert(key.0, key.1, tile.grid.clone())
                    .expect("cached tiles were checked on insert");
            }
        }
        if let Some(overview) = &self.overview {
            set.set_overview(overview.clone())
                .expect("the overview was checked on insert");
        }
        set
    }

    /// The tile set for a region: every cached tile of `needed` (marked as just used) and the
    /// overview. Tiles of `needed` that are not cached are simply absent; the caller compares
    /// with [`TileSet::missing`].
    pub fn tile_set(&mut self, needed: &[(u8, u8)]) -> TileSet {
        self.clock += 1;
        let mut set = TileSet::new();
        for key in needed {
            if let Some(tile) = self.tiles.get_mut(key) {
                tile.last_used = self.clock;
                set.insert(key.0, key.1, tile.grid.clone())
                    .expect("cached tiles were checked on insert");
            }
        }
        if let Some(overview) = &self.overview {
            set.set_overview(overview.clone())
                .expect("the overview was checked on insert");
        }
        set
    }
}

/// Single-owner writer for [`TileCache`].
#[derive(bevy::ecs::system::SystemParam)]
pub struct TileCacheWriter<'w> {
    cache: ResMut<'w, TileCache>,
}

impl std::ops::Deref for TileCacheWriter<'_> {
    type Target = TileCache;
    fn deref(&self) -> &TileCache {
        &self.cache
    }
}

impl TileCacheWriter<'_> {
    pub(crate) fn reconcile(&mut self, next: Arc<TileManifest>) -> bool {
        self.cache.reconcile(next)
    }

    pub fn pin(&mut self, keys: &[(u8, u8)]) {
        self.cache.set_pinned(keys);
    }

    pub fn clear_pins(&mut self) {
        self.cache.clear_pinned();
    }

    pub fn set_overview(
        &mut self,
        grid: Arc<Grid>,
    ) -> Result<(), timefly_core::region::tiles::TileError> {
        self.cache.set_overview(grid)
    }

    pub fn insert(
        &mut self,
        key: (u8, u8),
        grid: Arc<Grid>,
        needed: &[(u8, u8)],
    ) -> Result<(), timefly_core::region::tiles::TileError> {
        self.cache.insert(key, grid, needed)
    }

    pub fn touch(&mut self, keys: &[(u8, u8)]) {
        self.cache.touch(keys);
    }

    pub fn tile_set(&mut self, needed: &[(u8, u8)]) -> TileSet {
        self.cache.tile_set(needed)
    }
}

/// Loads any missing tiles from `keys` into the world's [`TileCache`] through its owner module.
pub fn preload_into_world(
    world: &mut World,
    keys: &[(u8, u8)],
    mut load: impl FnMut((u8, u8)) -> Option<Arc<Grid>>,
) {
    let mut cache = world.resource_mut::<TileCache>();
    for &key in keys {
        if cache.contains(key) {
            continue;
        }
        if let Some(grid) = load(key)
            && let Err(error) = cache.insert(key, grid, keys)
        {
            tracing::warn!(?key, %error, "failed to cache preloaded tile");
        }
    }
}

#[cfg(test)]
mod tests {
    use timefly_core::formats::{DType, GridKind};
    use timefly_core::region::frame::RegionFrame;

    use super::*;

    #[test]
    fn every_manifest_error_says_what_went_wrong() {
        use TileManifestError as E;
        let said = |e: E| e.to_string();
        assert_eq!(said(E::Io("gone".into())), "could not read: gone");
        assert_eq!(said(E::Json("eof".into())), "invalid tile manifest: eof");
        assert_eq!(said(E::InvalidGeneration), "invalid tile generation digest");
        assert!(said(E::Version(9)).starts_with("tile manifest version 9 is not supported"));
        assert!(
            said(E::Layout {
                tile_deg: 2.5,
                samples: 7
            })
            .starts_with("tiles of 2.5° with 7")
        );
        assert_eq!(
            said(E::BadTile { row: 3, col: 41 }),
            "tile r03c41 is outside the tile map"
        );
    }

    fn tile_grid() -> Arc<Grid> {
        let n = timefly_core::region::tiles::TILE_SAMPLES;
        Arc::new(Grid {
            kind: GridKind::LatLon,
            dtype: DType::F16,
            channels: 2,
            width: n,
            height: n,
            data: vec![0; (n * n * 4) as usize],
        })
    }

    #[test]
    fn manifest_revision_evicts_only_changed_dependencies() {
        let entry = FileEntry {
            bytes: 9,
            sha256: "a".repeat(64),
        };
        let mut m = TileManifest {
            manifest_sha256: "first".into(),
            generation: None,
            overview: None,
            tiles: HashMap::from([((1, 1), entry.clone()), ((1, 2), entry)]),
        };
        let mut cache = TileCache::default();
        cache.reconcile(Arc::new(m.clone()));
        for key in [(1, 1), (1, 2)] {
            cache.insert(key, tile_grid(), &[]).unwrap();
        }
        m.manifest_sha256 = "second".into();
        m.tiles.get_mut(&(1, 2)).unwrap().sha256 = "b".repeat(64);
        cache.reconcile(Arc::new(m));
        assert!(cache.contains((1, 1)));
        assert!(!cache.contains((1, 2)));
    }

    #[test]
    fn tile_cache_is_bounded() {
        let grid = tile_grid();
        let mut cache = TileCache::default();
        // 30 regions around the globe, both poles and the antimeridian among them. Every needed
        // tile is fetched when it is not cached, as the region plugin does.
        let mut fetched = 0;
        for k in 0..30 {
            let (lat, lon) = match k {
                0 => (89.5, 0.0),
                1 => (-89.0, 120.0),
                2 => (0.0, 179.9),
                _ => (
                    -75.0 + 150.0 * f64::from(k) / 29.0,
                    -180.0 + 37.0 * f64::from(k),
                ),
            };
            let needed = TileSet::needed_for(&RegionFrame::at(lat, lon));
            for &key in &needed {
                if !cache.contains(key) {
                    cache.insert(key, grid.clone(), &needed).unwrap();
                    fetched += 1;
                }
            }
            let set = cache.tile_set(&needed);
            assert!(set.missing(&needed).is_empty(), "region {k} lost a tile");
            assert!(cache.len() <= TILE_CACHE_TILES, "{} tiles", cache.len());
        }
        assert!(
            fetched > TILE_CACHE_TILES,
            "the test never filled the cache"
        );
    }

    #[test]
    fn cache_evicts_least_recently_used_outside_the_needed_set() {
        let grid = tile_grid();
        let mut cache = TileCache::default();
        let first: Vec<(u8, u8)> = (0..TILE_CACHE_TILES)
            .map(|i| (10 + (i / 72) as u8, (i % 72) as u8))
            .collect();
        for &key in &first {
            cache.insert(key, grid.clone(), &first).unwrap();
        }
        assert_eq!(cache.len(), TILE_CACHE_TILES);
        // Touch the oldest tile; the next oldest goes first.
        cache.tile_set(&[first[0]]);
        let next = [(30, 0)];
        cache.insert(next[0], grid.clone(), &next).unwrap();
        assert_eq!(cache.len(), TILE_CACHE_TILES);
        assert!(cache.contains(first[0]));
        assert!(!cache.contains(first[1]));
        assert!(cache.contains(next[0]));
    }

    /// The tiles a region job found here outlive the globe's own loads.
    #[test]
    fn touched_tiles_are_evicted_last() {
        let grid = tile_grid();
        let mut cache = TileCache::default();
        let key = |i: usize| ((i / 24) as u8, (i % 24) as u8);
        for i in 0..TILE_CACHE_TILES {
            cache.insert(key(i), grid.clone(), &[]).unwrap();
        }
        cache.touch(&[key(0), key(1)]);
        for i in TILE_CACHE_TILES..TILE_CACHE_TILES + 10 {
            cache.insert(key(i), grid.clone(), &[]).unwrap();
        }
        assert!(cache.contains(key(0)) && cache.contains(key(1)));
        assert!(!cache.contains(key(2)));
    }

    #[test]
    fn a_large_needed_set_raises_the_limit_and_is_never_evicted() {
        let grid = tile_grid();
        let mut cache = TileCache::default();
        let old: Vec<(u8, u8)> = (0..72).map(|c| (20, c)).collect();
        for &key in &old {
            cache.insert(key, grid.clone(), &old).unwrap();
        }
        // A polar region with moving plates: two full rows.
        let needed: Vec<(u8, u8)> = (0..72).flat_map(|c| [(0, c), (1, c)]).collect();
        for &key in &needed {
            cache.insert(key, grid.clone(), &needed).unwrap();
        }
        assert_eq!(cache.len(), needed.len() + TILE_CACHE_SLACK);
        assert!(needed.iter().all(|&k| cache.contains(k)));
        assert_eq!(TileCache::capacity_for(10), TILE_CACHE_TILES);
        assert_eq!(TileCache::capacity_for(144), 160);
    }

    #[test]
    fn cache_rejects_bad_shapes() {
        let mut cache = TileCache::default();
        let mut bad = (*tile_grid()).clone();
        bad.channels = 1;
        assert!(cache.insert((0, 0), Arc::new(bad), &[]).is_err());
        assert!(cache.is_empty());
        assert!(cache.set_overview(tile_grid()).is_err());
        assert!(cache.overview().is_none());
    }

    #[test]
    fn manifest_parses_and_checks_layout() {
        let json = br#"{"version":1,"tile_deg":5,"samples":301,
            "sources":{"etopo":"a","koppen":"b"},
            "overview":{"bytes":10,"sha256":"ab"},
            "tiles":[{"row":17,"col":35,"bytes":5,"sha256":"cd"}]}"#;
        let m = TileManifest::parse(json).unwrap();
        assert_eq!(
            m.overview,
            Some(FileEntry {
                bytes: 10,
                sha256: "ab".into()
            })
        );
        assert_eq!(m.tiles[&(17, 35)].bytes, 5);
        assert_eq!(m.tiles[&(17, 35)].settings().sha256.as_deref(), Some("cd"));
        assert_eq!(tile_path(3, 7), "data/tiles/r03c07.tfgrid");

        let unsupported = br#"{"version":3,"tile_deg":5,"samples":301,"tiles":[]}"#;
        assert_eq!(
            TileManifest::parse(unsupported).unwrap_err(),
            TileManifestError::Version(3)
        );
        let layout = br#"{"version":1,"tile_deg":1,"samples":61,"tiles":[]}"#;
        assert!(matches!(
            TileManifest::parse(layout),
            Err(TileManifestError::Layout { .. })
        ));
        let off_map = br#"{"version":1,"tile_deg":5,"samples":301,
            "tiles":[{"row":36,"col":0,"bytes":5,"sha256":"cd"}]}"#;
        assert_eq!(
            TileManifest::parse(off_map).unwrap_err(),
            TileManifestError::BadTile { row: 36, col: 0 }
        );
        assert!(matches!(
            TileManifest::parse(b"{"),
            Err(TileManifestError::Json(_))
        ));
    }

    #[test]
    fn pinned_tiles_survive_small_writer_eviction() {
        let mut cache = TileCache::default();
        let grid = tile_grid();
        let pinned: Vec<(u8, u8)> = (0..110u8).map(|i| (i / 36, i % 36)).collect();
        cache.set_pinned(&pinned);
        for &key in &pinned {
            cache.insert(key, grid.clone(), &pinned).unwrap();
        }
        let small_globe_wants: Vec<(u8, u8)> = (0..12u8).map(|i| (10, i)).collect();
        cache.insert((20, 0), grid, &small_globe_wants).unwrap();
        assert!(pinned.iter().all(|&k| cache.contains(k)));
        assert!(cache.contains((20, 0)));
    }
}
