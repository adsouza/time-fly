//! Gives an installed game newer map data without a new package.
//!
//! - **Which games:** only a package made by the release workflows, which compile its commit in
//!   ([`PACKAGE`]). The `map-data` workflow publishes one [`List`] for the latest package, once that
//!   package's code has read the listed data without an error.
//! - **Looking:** once per launch, in the background. The world tables that changed are downloaded
//!   at once, a survey pack or railway tile when the fly gets near it.
//! - **Switching:** at the next launch, before anything reads a table.
//! - **Going back:** after two launches in a row that did not end well, to the data the package
//!   came with. That list is not taken again.
//! - **Tidying:** files that only replaced lists lead to are deleted from the cache. Nothing else
//!   there is touched.
use std::{
    collections::HashSet,
    io,
    path::PathBuf,
    sync::{Mutex, PoisonError},
    time::Duration,
};

use bevy::{app::AppExit, asset::io::AssetReaderError, prelude::*};
use serde::{Deserialize, Serialize};
use timefly_core::packed::Table;

use super::{RELEASES, STAND_IN};
use crate::{
    downloads::{
        self,
        map_data::{List, ListError, MapData, compiled_packs},
    },
    region::tiles::FileEntry,
    storage,
};

/// The commit of the package that this game is part of.
const PACKAGE: Option<&str> = option_env!("TIMEFLY_PACKAGE_COMMIT");
/// The release whose assets are the lists, each named after its package's commit.
const RELEASE: &str = "map-data";
/// More than a list can take.
const LIST_LIMIT: u64 = 1 << 20;
/// How long a launch is left to its own downloads before the game looks for a list.
const SETTLE: Duration = Duration::from_secs(30);
/// Launches in a row that end badly before the game goes back to its package's data.
const BAD_ENDS: u32 = 2;

#[derive(Debug, thiserror::Error)]
enum DataError {
    #[error("the list could not be downloaded: {0}")]
    Download(String),
    #[error("a file of the list could not be downloaded: {0}")]
    File(#[from] AssetReaderError),
    #[error(transparent)]
    List(#[from] ListError),
    #[error("the cache takes no files: {0}")]
    Disk(#[from] io::Error),
}

/// What the cache folder remembers between launches.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct State {
    /// What the package that wrote this has compiled in.
    package: Option<List>,
    /// What it draws instead.
    list: Option<List>,
    /// Downloaded, for the next launch.
    next: Option<List>,
    /// Launches with `list` since one ended well.
    bad_ends: u32,
    /// The commits of the lists that the game went back from.
    refused: Vec<String>,
    /// Lists whose files are to go, unless another list has them too.
    replaced: Vec<List>,
}

impl State {
    /// What this launch of `package` draws, if not the package's own data.
    fn launch(&mut self, package: List) -> Option<&List> {
        if self.package.as_ref() != Some(&package) {
            // Lists are made for one package's code.
            let others = [self.package.take(), self.list.take(), self.next.take()];
            self.replaced.extend(others.into_iter().flatten());
            self.refused.clear();
            self.package = Some(package);
        }
        if self.bad_ends >= BAD_ENDS
            && let Some(bad) = self.list.take()
        {
            self.refused.push(bad.commit.clone());
            self.replaced.push(bad);
        }
        if let Some(next) = self.next.take() {
            self.replaced.extend(self.list.replace(next));
            self.bad_ends = 0;
        }
        if self.list.is_none() {
            self.bad_ends = 0;
        }
        self.list.as_ref()
    }

    /// Whether `list` is news to the game.
    fn wants(&self, list: &List) -> bool {
        let coming = [&self.next, &self.list, &self.package];
        !self.refused.contains(&list.commit) && coming.into_iter().flatten().next() != Some(list)
    }
}

/// The cache folder, with the tables and packs that the game downloads, and the state.
#[derive(Clone)]
struct Store(PathBuf);

impl Store {
    fn here() -> Option<Self> {
        directories::BaseDirs::new().map(|d| Self(d.cache_dir().join("time-fly")))
    }

    fn state_file(&self) -> PathBuf {
        self.0.join("map-data.json")
    }

    /// The folders of files named by hash.
    fn files(&self) -> [PathBuf; 2] {
        ["tables", "tiles"].map(|folder| self.0.join(folder))
    }

    fn table(&self, sha256: &str) -> PathBuf {
        self.0.join("tables").join(sha256)
    }

    /// None yet, or an unreadable one, is a fresh start.
    #[tracing::instrument(level = "debug", skip_all)]
    fn state(&self) -> State {
        let text = std::fs::read(self.state_file()).unwrap_or_default();
        serde_json::from_slice(&text).unwrap_or_default()
    }

    fn save(&self, state: &State) -> io::Result<()> {
        storage::replace(&self.state_file(), &serde_json::to_vec(state)?)
    }

    fn change(&self, change: impl FnOnce(&mut State)) -> io::Result<()> {
        /// The game's end and the background thread both change it.
        static CHANGING: Mutex<()> = Mutex::new(());
        let _changing = CHANGING.lock().unwrap_or_else(PoisonError::into_inner);
        let mut state = self.state();
        let before = state.clone();
        change(&mut state);
        if state == before {
            return Ok(());
        }
        self.save(&state)
    }

    /// The file that holds a folder's pins.
    fn packs(&self, pin: &FileEntry) -> Option<Vec<u8>> {
        downloads::cached(Some(&self.table(&pin.sha256)), pin)
            .or_else(|| compiled_packs(pin).map(|text| text.as_bytes().to_vec()))
    }

    /// Chooses this launch's data and loads its tables with `load`. None if they are the package's
    /// own, which also stand in for a list whose files are gone.
    fn launch<T, E: std::fmt::Display>(
        &self,
        package: List,
        load: impl FnOnce(&'static MapData) -> Result<T, E>,
    ) -> Option<(&'static MapData, T)> {
        let mut state = self.state();
        let before = state.clone();
        let chosen = state.launch(package).cloned();
        let loaded = chosen.and_then(|list| {
            let data = MapData::listed(&list, |pin| self.packs(pin));
            let data: &'static MapData = Box::leak(Box::new(
                data.inspect_err(|error| warn!(%error, "newer map data is unusable"))
                    .ok()?,
            ));
            let tables = load(data);
            let tables = tables.inspect_err(|error| warn!(%error, "newer map data is incomplete"));
            Some((data, tables.ok()?))
        });
        if loaded.is_none() {
            // Downloaded again if it is still published.
            state.replaced.extend(state.list.take());
        }
        if state != before {
            // Logged there. The launch goes on with what it chose.
            let _ = self.save(&state);
        }
        loaded
    }

    /// Deletes the files that only replaced lists lead to.
    #[tracing::instrument(level = "debug", skip_all, err(level = "warn"))]
    fn tidy(&self) -> Result<(), DataError> {
        let state = self.state();
        // The next package can only tell which packs this one had from the files with their pins.
        for pin in state.package.iter().flat_map(|own| own.packs.values()) {
            let file = self.table(&pin.sha256);
            if let Some(text) = compiled_packs(&pin.file()).filter(|_| !file.exists()) {
                storage::cache_file(&file, text.as_bytes())?;
            }
        }
        if state.replaced.is_empty() {
            return Ok(());
        }
        let hashes = |lists: Vec<&List>| -> HashSet<String> {
            let each = lists.into_iter().map(|l| l.hashes(|pin| self.packs(pin)));
            each.flatten().collect()
        };
        let kept = [&state.package, &state.list, &state.next];
        let kept = hashes(kept.into_iter().flatten().collect());
        let mut deleted = 0;
        for hash in hashes(state.replaced.iter().collect()).difference(&kept) {
            for folder in self.files() {
                deleted += u32::from(storage::remove_file(&folder.join(hash))?);
            }
        }
        info!(deleted, "replaced map data is gone from the cache");
        let done = state.replaced;
        self.change(|state| state.replaced.retain(|list| !done.contains(list)))?;
        Ok(())
    }

    /// Downloads what `list` needs before a launch can use it.
    #[tracing::instrument(level = "debug", skip_all, fields(commit = list.commit), err(level = "warn"))]
    fn fetch(&self, list: &List, agent: &ureq::Agent) -> Result<(), DataError> {
        list.check()?;
        for (folder, pin) in &list.packs {
            let pin = pin.file();
            if compiled_packs(&pin).is_none() {
                self.fetch_file(&pin, &list.packs_url(folder), agent)?;
            }
        }
        let data = MapData::listed(list, |pin| self.packs(pin))?;
        for table in data.tables().iter().filter(|t| data.replaces_table(t)) {
            self.fetch_table(&data, table, agent)?;
        }
        Ok(())
    }

    fn fetch_table(
        &self,
        data: &MapData,
        table: &Table,
        agent: &ureq::Agent,
    ) -> Result<(), DataError> {
        let pin = FileEntry {
            bytes: table.bytes,
            sha256: table.sha256.to_owned(),
        };
        let url = data.table_url(table).expect("a list has a commit");
        self.fetch_file(&pin, &url, agent)
    }

    fn fetch_file(&self, pin: &FileEntry, url: &str, agent: &ureq::Agent) -> Result<(), DataError> {
        let file = self.table(&pin.sha256);
        let bytes = downloads::cached_or_fetch(Some(&file), pin, || {
            downloads::fetch(agent, url, pin.bytes, |_| Ok(()))
        })?;
        if !file.exists() {
            storage::cache_file(&file, &bytes)?;
        }
        Ok(())
    }

    /// Looks for a list for `package` and gets it ready for the next launch.
    fn look(&self, package: &str) -> Result<(), DataError> {
        let Some(list) = published(package)? else {
            return Ok(());
        };
        if !self.state().wants(&list) {
            return Ok(());
        }
        info!(commit = %list.commit, "downloading newer map data");
        let [agent, _] = downloads::release_agents(downloads::STAND_IN_REPOSITORIES.is_none());
        self.fetch(&list, &agent)?;
        info!(commit = %list.commit, "newer map data is ready for the next launch");
        self.change(|state| state.replaced.extend(state.next.replace(list)))?;
        Ok(())
    }
}

/// The list published for `package`, if there is one.
#[tracing::instrument(level = "debug", err(level = "warn"))]
fn published(package: &str) -> Result<Option<List>, DataError> {
    let [_, following] = downloads::release_agents(STAND_IN.is_none());
    let base = STAND_IN.unwrap_or(RELEASES);
    published_from(base, &following, package)
}

#[tracing::instrument(level = "debug", skip(agent), err(level = "warn"))]
fn published_from(
    base: &str,
    agent: &ureq::Agent,
    package: &str,
) -> Result<Option<List>, DataError> {
    let failed = |e: ureq::Error| DataError::Download(e.to_string());
    let url = format!("{base}/download/{RELEASE}/{package}.json");
    let mut answer = agent.get(&url).call().map_err(failed)?;
    match answer.status().as_u16() {
        200 => {}
        404 => return Ok(None),
        status => return Err(DataError::Download(format!("HTTP {status}"))),
    }
    let text = answer.body_mut().with_config().limit(LIST_LIMIT);
    let text = text.read_to_string().map_err(failed)?;
    let list = serde_json::from_str(&text).map_err(|e| DataError::Download(e.to_string()))?;
    Ok(Some(list))
}

/// Loads newer map data's tables with `load`, if this is a package that has some and they are all
/// here. The game then draws that data.
pub(crate) fn launch<T, E: std::fmt::Display>(
    load: impl FnOnce(&'static MapData) -> Result<T, E>,
) -> Option<T> {
    let package = List::of_build(PACKAGE?);
    let (data, tables) = Store::here()?.launch(package, load)?;
    data.put_in_use();
    Some(tables)
}

/// A game that runs on newer map data. It counts as a bad end until its world is torn down, and
/// again if [`Self::ended`] hears of an error.
pub struct Trial {
    store: Store,
    /// The bad ends in a row, with this one.
    bad_ends: u32,
}

/// Records a good end when the `App`'s world is torn down: after a quit from macOS `App::run`
/// never returns (`diagnostics::EndOnTeardown`).
#[derive(Resource)]
struct GoodEndOnTeardown(Store);

impl Drop for GoodEndOnTeardown {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = self.0.change(|state| state.bad_ends = 0);
        }
    }
}

impl Trial {
    /// None for a game that draws its package's own data.
    pub fn start() -> Option<Self> {
        MapData::in_use().commit()?;
        Some(Self::of(Store::here()?))
    }

    fn of(store: Store) -> Self {
        let bad_ends = store.state().bad_ends + 1;
        // Logged there. The game can still be played.
        let _ = store.change(|state| state.bad_ends = bad_ends);
        Self { store, bad_ends }
    }

    /// Has `app` record a good end.
    pub fn watch(&self, app: &mut App) {
        app.insert_resource(GoodEndOnTeardown(self.store.clone()));
    }

    pub fn ended(self, exit: &AppExit) {
        if exit.is_error() {
            let _ = self.store.change(|state| state.bad_ends = self.bad_ends);
        }
    }
}

/// The day of the newer map data that the game draws. Without it, the package's own is drawn.
#[derive(Resource)]
pub struct MapDataDate(pub String);

/// Tidies the cache and looks for newer map data while the game runs.
pub struct MapDataPlugin;

fn register_map_data(app: &mut App, data: &MapData, store: &Store) {
    // Chosen before there was a log.
    if let Some(commit) = data.commit() {
        info!(commit, "drawing newer map data than the package's");
    }
    if let Some(date) = data.date() {
        app.insert_resource(MapDataDate(date.to_owned()));
    }
    for commit in store.state().refused {
        info!(commit, "went back from newer map data that didn't work");
    }
}

fn background_sync(store: Store, package: &'static str) {
    std::thread::sleep(SETTLE);
    // Failures are logged where they happen. The next launch tries again.
    // Tidied last, so that a list whose files were partly lost finds the rest of them.
    if !downloads::offline() && store.look(package).is_ok() {
        let _ = store.tidy();
    }
}

impl Plugin for MapDataPlugin {
    #[tracing::instrument(name = "MapDataPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let (Some(package), Some(store)) = (PACKAGE, Store::here()) else {
            return;
        };
        register_map_data(app, MapData::in_use(), &store);
        std::thread::spawn(move || background_sync(store, package));
    }
}

#[cfg(test)]
mod tests;
