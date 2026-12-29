//! Native startup. Resolve the same table set as the browser before constructing
//! the world. Local tools and benchmarks must be reproducible without a cache.
pub mod progress;

use self::progress::{Progress, ProgressWindow};
use super::{TABLE_TRIES, TablesError};
use crate::{
    args::LaunchArgs,
    asset_retry::{RETRY_DELAYS_S, reader_failure},
    diagnostics::{self, Session},
    downloads::{self, PAGES, map_data::MapData},
    region::tiles::FileEntry,
    updates,
};
use bevy::{
    app::AppExit,
    asset::io::{AssetReaderError, file::FileAssetReader},
};
use std::{
    io::{self, Read},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
    time::Duration,
};
use timefly_core::packed::{self, InstallError, InstalledTables, Table, TableBatch, VerifiedTable};

fn local_only(args: &LaunchArgs) -> bool {
    args.hydro_check.is_some()
        || args.bake_ridged_steps.is_some()
        || args.background
        || args.any_bench()
}

struct Sources {
    data: &'static MapData,
    roots: Vec<PathBuf>,
    cache: Option<PathBuf>,
    agent: Option<ureq::Agent>,
    progress: Progress,
}

/// Reads, checks and publishes every table: from the checkout or the staged assets, else the
/// cache, else the deployed site. Fails with the first table that can't be had. A download shows
/// a small window with its progress, and closing that window stops it.
#[tracing::instrument(level = "info", skip_all, fields(local = local_only(session.args())), err)]
pub fn prepare(session: &Session) -> Result<&'static InstalledTables, TablesError> {
    let args = session.args();
    let local = local_only(args);
    // A Cargo run should see current checkout data even if an old web build
    // has left stale files in assets/tables. Never bake host paths into releases.
    let mut roots = Vec::new();
    if let Some(dir) = std::env::var_os("CARGO_MANIFEST_DIR") {
        roots.push(PathBuf::from(dir).join("../../data"));
    }
    roots.push(FileAssetReader::get_base_path().join("assets/tables"));
    let newer = |data: &'static MapData| {
        // All of it was downloaded before it was chosen.
        let sources = Sources {
            data,
            roots: roots.clone(),
            cache: cache_dir(),
            agent: None,
            progress: Progress::default(),
        };
        sources.load()
    };
    if !local && let Some(tables) = updates::data::launch(newer) {
        return Ok(tables);
    }
    let sources = Sources {
        data: MapData::built(),
        roots,
        cache: cache_dir().filter(|_| !local),
        agent: (!local && !downloads::offline()).then(downloads::table_agent),
        progress: Progress::default(),
    };
    let total = sources.bytes_to_download();
    if total == 0 {
        return sources.load();
    }
    session.eprint(&format!(
        "Time Fly is downloading {:.0} MB of world data.",
        total as f64 / 1e6
    ));
    // A player who ends the game during the wait has not seen a crash.
    session.set_waiting(true);
    let window = crate::gpu::shows_dialog(session.probe()).then(ProgressWindow::open);
    let loaded = sources.load_in_view(window, total);
    session.set_waiting(false);
    loaded
}

/// [`prepare`] for a picture tool that may use the game's cache and downloads, before it reads its
/// arguments: they are checked against the tables. The checkout that holds the `assets` folder is
/// looked in first. Without this an example reads the `data/` folder it was built beside, which
/// another machine doesn't have.
#[tracing::instrument(level = "info", err)]
pub fn prepare_for_tool(assets: &Path) -> Result<&'static InstalledTables, TablesError> {
    let sources = Sources {
        data: MapData::built(),
        roots: tool_roots(assets),
        cache: cache_dir(),
        agent: (!downloads::offline()).then(downloads::table_agent),
        progress: Progress::default(),
    };
    let megabytes = sources.bytes_to_download() / 1_000_000;
    if megabytes > 0 {
        eprintln!("downloading {megabytes} MB of world tables");
    }
    sources.load()
}

/// Where a tool given `assets` finds tables on disk: the `data/` of its checkout, then its own.
fn tool_roots(assets: &Path) -> Vec<PathBuf> {
    let app = assets.parent().unwrap_or(assets);
    vec![app.join("../../data"), assets.join("tables")]
}

fn cache_dir() -> Option<PathBuf> {
    directories::BaseDirs::new().map(|d| d.cache_dir().join("time-fly/tables"))
}

/// Runs `attempt` up to [`TABLE_TRIES`] times while its failure may pass, `wait`ing between the
/// tries as every other load does. `stopped` ends it early.
fn with_retries<T>(
    stopped: impl Fn() -> bool,
    wait: impl Fn(Duration),
    mut attempt: impl FnMut() -> Result<T, AssetReaderError>,
) -> Result<T, AssetReaderError> {
    let mut tries = 0;
    loop {
        let result = attempt();
        tries += 1;
        match &result {
            Err(e) if reader_failure(e).retryable && tries < TABLE_TRIES && !stopped() => {
                let last = RETRY_DELAYS_S.len() - 1;
                let delay = RETRY_DELAYS_S[(tries as usize - 1).min(last)];
                wait(Duration::from_secs_f64(delay));
            }
            _ => return result,
        }
    }
}

impl Sources {
    /// How much the next [`Self::load`] will download: the tables that are in no folder and not
    /// whole in the cache.
    fn bytes_to_download(&self) -> u64 {
        if self.agent.is_none() {
            return 0;
        }
        let here = |table: &Table| {
            let cached = self.cache.as_ref().is_some_and(|dir| {
                std::fs::metadata(dir.join(table.sha256)).is_ok_and(|m| m.len() == table.bytes)
            });
            let staged = !self.data.replaces_table(table);
            cached || staged && self.roots.iter().any(|r| r.join(table.path).exists())
        };
        self.data
            .tables()
            .iter()
            .filter(|table| !here(table))
            .map(|table| table.bytes)
            .sum()
    }

    /// [`Self::load`] with `window` showing how much of `total` has come.
    fn load_in_view(
        &self,
        window: Option<ProgressWindow>,
        total: u64,
    ) -> Result<&'static InstalledTables, TablesError> {
        let ended = AtomicBool::new(false);
        let loaded = std::thread::scope(|scope| {
            if let Some(mut window) = window {
                let ended = &ended;
                scope.spawn(move || {
                    while !ended.load(Ordering::Acquire) {
                        window.show(self.progress.done(), total);
                        if window.closed() {
                            self.progress.stop();
                            return;
                        }
                        std::thread::sleep(progress::TICK);
                    }
                });
            }
            let loaded = self.load();
            ended.store(true, Ordering::Release);
            loaded
        });
        match loaded {
            Err(_) if self.progress.stopped() => Err(TablesError::Stopped),
            loaded => loaded,
        }
    }

    fn load(&self) -> Result<&'static InstalledTables, TablesError> {
        let tables = self.data.tables();
        let next = AtomicUsize::new(0);
        let first_failed = AtomicUsize::new(usize::MAX);
        let worker_count = tables.len().min(6);
        let results: Vec<Result<Vec<VerifiedTable>, (usize, TablesError)>> =
            std::thread::scope(|scope| {
                let workers: Vec<_> = (0..worker_count)
                    .map(|_| {
                        scope.spawn(|| {
                            let mut verified = Vec::new();
                            loop {
                                let idx = next.fetch_add(1, Ordering::Relaxed);
                                if idx >= first_failed.load(Ordering::Acquire) {
                                    break;
                                }
                                let Some(table) = tables.get(idx) else {
                                    break;
                                };
                                let bytes = match self.read(table) {
                                    Ok(bytes) => bytes,
                                    Err(e) => {
                                        first_failed.fetch_min(idx, Ordering::AcqRel);
                                        return Err((
                                            idx,
                                            TablesError::Fetch {
                                                path: table.path.to_owned(),
                                                detail: e.to_string(),
                                            },
                                        ));
                                    }
                                };
                                match packed::verify(table, bytes) {
                                    Ok(item) => verified.push(item),
                                    Err(e) => {
                                        first_failed.fetch_min(idx, Ordering::AcqRel);
                                        return Err((
                                            idx,
                                            match e {
                                                InstallError::Mismatch { path } => {
                                                    TablesError::Stale { path }
                                                }
                                                other => TablesError::Incomplete(other),
                                            },
                                        ));
                                    }
                                }
                            }
                            Ok(verified)
                        })
                    })
                    .collect();
                workers
                    .into_iter()
                    .map(|worker| {
                        worker
                            .join()
                            .unwrap_or(Err((usize::MAX, TablesError::Interrupted)))
                    })
                    .collect()
            });
        let mut first_error: Option<(usize, TablesError)> = None;
        let mut batch = TableBatch::of(tables).expect("the build's tables, in its order");
        for result in results {
            match result {
                Ok(items) => {
                    if first_error.is_none() {
                        for item in items {
                            batch.insert_verified(item);
                        }
                    }
                }
                Err(err) => {
                    if first_error.as_ref().is_none_or(|(idx, _)| err.0 < *idx) {
                        first_error = Some(err);
                    }
                }
            }
        }
        if let Some((_, err)) = first_error {
            return Err(err);
        }
        batch.publish().map_err(TablesError::Incomplete)
    }

    /// `table` from the first of the folders that has it, unless theirs are of another version.
    #[tracing::instrument(level = "debug", skip_all, fields(path = table.path), err(level = "warn"))]
    fn staged(&self, table: &Table) -> io::Result<Option<Vec<u8>>> {
        if self.data.replaces_table(table) {
            return Ok(None);
        }
        for root in &self.roots {
            match std::fs::File::open(root.join(table.path)) {
                Ok(file) => {
                    // Sized up front: a growing read can reserve up to twice the table.
                    let mut bytes = Vec::with_capacity(table.bytes as usize + 1);
                    file.take(table.bytes + 1).read_to_end(&mut bytes)?;
                    return Ok(Some(bytes));
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e),
            }
        }
        Ok(None)
    }

    /// `table` from `url`, counted in the progress; the player can stop it.
    fn download(&self, table: &Table, url: &str) -> Result<Vec<u8>, AssetReaderError> {
        let agent = self
            .agent
            .as_ref()
            .ok_or_else(|| AssetReaderError::NotFound(table.path.into()))?;
        let mut got = 0;
        let fetched = downloads::fetch(agent, url, table.bytes, |bytes| {
            got += bytes;
            self.progress.add(bytes);
            if self.progress.stopped() {
                return Err(io::Error::other("the player stopped the download"));
            }
            Ok(())
        });
        if fetched.is_err() {
            self.progress.take_back(got);
        }
        fetched
    }

    #[tracing::instrument(level = "debug", skip_all, fields(path = table.path), err(level = "warn"))]
    fn read(&self, table: &Table) -> Result<Vec<u8>, AssetReaderError> {
        if let Some(bytes) = self.staged(table)? {
            return Ok(bytes);
        }
        let path = self.cache.as_ref().map(|dir| dir.join(table.sha256));
        let pin = FileEntry {
            bytes: table.bytes,
            sha256: table.sha256.to_owned(),
        };
        let load = |url: &str| {
            downloads::cached_or_fetch(path.as_deref(), &pin, || self.download(table, url))
        };
        // Pages tracks main. If the deployed table has changed, a published
        // build can still recover its exact version from the repository that keeps it.
        let attempt = || {
            let primary = load(&format!("{PAGES}tables/{}", table.path));
            match (primary, self.data.table_url(table)) {
                (Err(_), Some(url)) if self.agent.is_some() && !self.progress.stopped() => {
                    load(&url)
                }
                (result, _) => result,
            }
        };
        with_retries(|| self.progress.stopped(), std::thread::sleep, attempt)
    }
}

pub fn stop(session: Session, error: &TablesError) -> AppExit {
    if *error == TablesError::Stopped {
        session.eprint("The download was stopped. The files that finished are kept.");
        session.finish_clean(&AppExit::Success);
        return AppExit::Success;
    }
    let text = format!(
        "Time Fly couldn't load its world data.\n{}\n\nCheck your connection or install the matching full package.",
        error.detail()
    );
    diagnostics::log_error_without_app(&session, &text);
    session.eprint(&text);
    if !local_only(session.args()) && crate::gpu::shows_dialog(session.probe()) {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Time Fly")
            .set_description(&text)
            .show();
    }
    let exit = AppExit::error();
    session.finish_clean(&exit);
    exit
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn a_tool_finds_the_tables_of_the_checkout_its_assets_are_in() {
        let app = Path::new(env!("CARGO_MANIFEST_DIR")).join("../timefly");
        let sources = Sources {
            data: MapData::built(),
            roots: tool_roots(&app.join("assets")),
            cache: None,
            agent: None,
            progress: Progress::default(),
        };
        assert_eq!(sources.bytes_to_download(), 0);
    }

    #[test]
    fn full_install_loads_without_a_cache_and_rejects_an_incomplete_or_wrong_set() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let sources = Sources {
            data: MapData::built(),
            roots: vec![data],
            cache: None,
            agent: None,
            progress: Progress::default(),
        };
        assert_eq!(sources.bytes_to_download(), 0);
        let installed = sources.load().unwrap();
        for t in packed::fetched_tables() {
            assert_eq!(installed.get(t.path).unwrap().len() as u64, t.bytes);
        }
        let tmp = tempfile::tempdir().unwrap();
        let first = packed::fetched_tables()[0];
        let partial = Sources {
            data: MapData::built(),
            roots: vec![tmp.path().into()],
            cache: None,
            agent: None,
            progress: Progress::default(),
        };
        assert!(matches!(
            partial.load().unwrap_err(),
            TablesError::Fetch { path, .. } if path == first.path
        ));
        let stale = tmp.path().join(first.path);
        fs::create_dir_all(stale.parent().unwrap()).unwrap();
        fs::write(stale, b"another bake").unwrap();
        assert_eq!(
            partial.load().unwrap_err(),
            TablesError::Stale {
                path: first.path.to_owned()
            }
        );
    }

    #[test]
    fn a_table_is_read_from_a_folder_or_whole_from_the_cache() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let tmp = tempfile::tempdir().unwrap();
        let sources = |roots: Vec<PathBuf>| Sources {
            data: MapData::built(),
            roots,
            cache: Some(tmp.path().into()),
            agent: None,
            progress: Progress::default(),
        };
        let table = &packed::fetched_tables()[0];
        let whole = fs::read(data.join(table.path)).unwrap();
        // The first folder lacks it.
        let staged = sources(vec![tmp.path().join("none"), data]);
        assert_eq!(staged.read(table).unwrap(), whole);
        // Neither staged nor cached, and offline.
        let offline = sources(Vec::new());
        let missing = offline.read(table).unwrap_err();
        assert!(
            matches!(missing, AssetReaderError::NotFound(_)),
            "{missing}"
        );
        let cached = tmp.path().join(table.sha256);
        fs::write(&cached, &whole[1..]).unwrap();
        assert!(offline.read(table).is_err(), "half a file is no table");
        fs::write(&cached, &whole).unwrap();
        assert_eq!(offline.read(table).unwrap(), whole);
        assert_eq!(offline.progress.done(), 0);
    }

    #[test]
    fn newer_map_data_passes_over_the_packages_own_tables() {
        use downloads::map_data::tests::{CHANGED_TABLE, data, lists};
        let tmp = tempfile::tempdir().unwrap();
        let (_, newer, [bytes, _], pins) = lists();
        let sources = Sources {
            data: data(&newer, &pins),
            roots: vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")],
            cache: Some(tmp.path().into()),
            agent: None,
            progress: Progress::default(),
        };
        let mut tables = sources.data.tables().iter();
        let changed = tables.find(|t| t.path == CHANGED_TABLE).unwrap();
        assert!(sources.read(changed).is_err());
        fs::write(tmp.path().join(changed.sha256), bytes).unwrap();
        assert_eq!(sources.read(changed).unwrap(), bytes);
        let kept = tables
            .find(|t| t.path == "culture/chronology.json")
            .unwrap();
        assert_eq!(sources.read(kept).unwrap().len() as u64, kept.bytes);
    }

    /// A load that fails after the player closed the window was stopped, not broken.
    #[test]
    fn a_stopped_load_is_told_from_a_failed_one() {
        let sources = Sources {
            data: MapData::built(),
            roots: Vec::new(),
            cache: None,
            agent: None,
            progress: Progress::default(),
        };
        let failed = sources.load_in_view(None, 1).unwrap_err();
        assert!(matches!(failed, TablesError::Fetch { .. }), "{failed:?}");
        sources.progress.stop();
        let stopped = sources.load_in_view(None, 1).unwrap_err();
        assert_eq!(stopped, TablesError::Stopped);
    }

    #[test]
    fn only_tables_that_are_nowhere_count_as_a_download() {
        let tmp = tempfile::tempdir().unwrap();
        let (root, cache) = (tmp.path().join("root"), tmp.path().join("cache"));
        let sources = Sources {
            data: MapData::built(),
            roots: vec![root.clone()],
            cache: Some(cache.clone()),
            agent: Some(downloads::table_agent()),
            progress: Progress::default(),
        };
        let tables = packed::fetched_tables();
        let all: u64 = tables.iter().map(|t| t.bytes).sum();
        assert_eq!(sources.bytes_to_download(), all);
        let staged = root.join(tables[0].path);
        fs::create_dir_all(staged.parent().unwrap()).unwrap();
        fs::write(staged, b"any").unwrap();
        // Half a file in the cache is downloaded again; a whole one is not.
        fs::create_dir_all(&cache).unwrap();
        fs::write(cache.join(tables[1].sha256), b"half").unwrap();
        fs::write(
            cache.join(tables[2].sha256),
            vec![0; tables[2].bytes as usize],
        )
        .unwrap();
        assert_eq!(
            sources.bytes_to_download(),
            all - tables[0].bytes - tables[2].bytes
        );
    }

    #[test]
    fn a_changed_table_is_found_in_the_repository_that_keeps_it() {
        let url = |path: &str| {
            let table = packed::fetched_tables().iter().find(|t| t.path == path);
            MapData::built().table_url(table.unwrap())
        };
        assert_eq!(
            url("hydrology/islands.bin").unwrap(),
            format!(
                "https://raw.githubusercontent.com/adsouza/time-fly-data/{}/tables/hydrology/islands.bin",
                packed::TABLES_REVISION
            )
        );
        if let Some(url) = url("culture/regions.json") {
            assert!(url.starts_with("https://raw.githubusercontent.com/adsouza/time-fly/"));
            assert!(url.ends_with("/data/culture/regions.json"));
        }
    }

    #[test]
    #[ignore = "downloads the tables kept in Time Fly Data from its pinned commit"]
    fn the_data_repository_has_every_table_it_keeps() {
        let agent = downloads::table_agent();
        for table in packed::fetched_tables().iter().filter(|t| t.data_repo) {
            let bytes = downloads::fetch(
                &agent,
                &MapData::built().table_url(table).unwrap(),
                table.bytes,
                |_| Ok(()),
            )
            .unwrap();
            assert_eq!(timefly_core::sha256::sha256_hex(&bytes), table.sha256);
        }
    }

    #[test]
    fn a_passing_failure_is_tried_again_and_a_lasting_one_is_not() {
        let run = |code: u16, good_at: u32, stopped: bool| {
            let mut tries = 0;
            let waited = std::cell::RefCell::new(Vec::new());
            let result = with_retries(
                || stopped,
                |d| waited.borrow_mut().push(d.as_secs_f64()),
                || {
                    tries += 1;
                    if tries == good_at {
                        Ok(())
                    } else {
                        Err(AssetReaderError::HttpError(code))
                    }
                },
            );
            (result.is_ok(), tries, waited.into_inner())
        };
        assert_eq!(run(503, 3, false), (true, 3, vec![2., 8.]));
        assert_eq!(run(503, 9, false), (false, TABLE_TRIES, vec![2., 8.]));
        assert_eq!(run(403, 2, false), (false, 1, vec![]));
        assert_eq!(run(503, 2, true), (false, 1, vec![]));
    }

    #[test]
    fn tools_and_benchmarks_are_local_only() {
        assert!(!local_only(&LaunchArgs::default()));
        for flag in [
            "--hydro-check",
            "--bake-ridged-steps",
            "--scrub-bench",
            "--journey-bench",
            "--region-bench",
            "--low-flight-bench",
        ] {
            assert!(
                local_only(&crate::args::parse_launch_args([flag.to_owned()])),
                "{flag}"
            );
        }
    }

    #[test]
    #[ignore = "downloads the deployed world tables into an empty temporary cache"]
    fn cold_start_then_offline() {
        let tmp = tempfile::tempdir().unwrap();
        let mut sources = Sources {
            data: MapData::built(),
            roots: vec![],
            cache: Some(tmp.path().into()),
            agent: Some(downloads::table_agent()),
            progress: Progress::default(),
        };
        sources.load().unwrap();
        sources.agent = None;
        sources.load().unwrap();
        let table = packed::fetched_tables()[0];
        let entry = tmp.path().join(table.sha256);
        fs::write(&entry, b"corrupt").unwrap();
        assert!(sources.load().unwrap_err().detail().contains(table.path));
        sources.agent = Some(downloads::table_agent());
        sources.load().unwrap();
        assert_eq!(fs::metadata(entry).unwrap().len(), table.bytes);
    }
}
