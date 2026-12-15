//! Native startup. Resolve the same table set as the browser before constructing
//! the world. Local tools and benchmarks must be reproducible without a cache.
use super::TablesError;
use crate::{
    args::LaunchArgs,
    diagnostics::{self, Session},
    downloads::{self, PAGES},
    region::tiles::FileEntry,
};
use bevy::{
    app::AppExit,
    asset::io::{AssetReaderError, file::FileAssetReader},
};
use std::{
    io::{self, Read},
    path::PathBuf,
};
use timefly_core::packed::{self, InstallError, InstalledTables, Table, TableBatch};

fn local_only(args: &LaunchArgs) -> bool {
    args.hydro_check.is_some()
        || args.bake_ridged_steps.is_some()
        || args.background
        || args.any_bench()
}

struct Sources {
    roots: Vec<PathBuf>,
    cache: Option<PathBuf>,
    agent: Option<ureq::Agent>,
}

/// Reads, checks and publishes every table: from the checkout or the staged assets, else the
/// cache, else the deployed site. Fails with the first table that can't be had.
#[tracing::instrument(level = "info", skip_all, fields(local = local_only(args)), err)]
pub fn prepare(args: &LaunchArgs) -> Result<&'static InstalledTables, TablesError> {
    let local = local_only(args);
    // A Cargo run should see current checkout data even if an old web build
    // has left stale files in assets/tables. Never bake host paths into releases.
    let mut roots = Vec::new();
    if let Some(dir) = std::env::var_os("CARGO_MANIFEST_DIR") {
        roots.push(PathBuf::from(dir).join("../../data"));
    }
    roots.push(FileAssetReader::get_base_path().join("assets/tables"));
    let cache = directories::BaseDirs::new()
        .filter(|_| !local)
        .map(|d| d.cache_dir().join("time-fly/tables"));
    Sources {
        roots,
        cache,
        agent: (!local && !downloads::offline()).then(downloads::https_agent),
    }
    .load()
}

impl Sources {
    fn load(&self) -> Result<&'static InstalledTables, TablesError> {
        let mut batch = TableBatch::default();
        // Bound simultaneous connections and transient file buffers. All workers
        // finish before the next chunk, even on failure.
        for chunk in packed::fetched_tables().chunks(6) {
            std::thread::scope(|scope| {
                let workers: Vec<_> = chunk
                    .iter()
                    .map(|table| (table, scope.spawn(move || self.read(table))))
                    .collect();
                for (table, worker) in workers {
                    let bytes = worker
                        .join()
                        .map_err(|_| TablesError::Interrupted)?
                        .map_err(|e| TablesError::Fetch {
                            path: table.path.to_owned(),
                            detail: e.to_string(),
                        })?;
                    batch.insert(table.path, bytes).map_err(|e| match e {
                        InstallError::Mismatch { path } => TablesError::Stale { path },
                        other => TablesError::Incomplete(other),
                    })?;
                }
                Ok::<_, TablesError>(())
            })?;
        }
        batch.publish().map_err(TablesError::Incomplete)
    }

    #[tracing::instrument(level = "debug", skip_all, fields(path = table.path), err(level = "warn"))]
    fn read(&self, table: &Table) -> Result<Vec<u8>, AssetReaderError> {
        for root in &self.roots {
            match std::fs::File::open(root.join(table.path)) {
                Ok(file) => {
                    // Sized up front: a growing read can reserve up to twice the table.
                    let mut bytes = Vec::with_capacity(table.bytes as usize + 1);
                    file.take(table.bytes + 1).read_to_end(&mut bytes)?;
                    return Ok(bytes);
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e.into()),
            }
        }
        let path = self.cache.as_ref().map(|dir| dir.join(table.sha256));
        let pin = FileEntry {
            bytes: table.bytes,
            sha256: table.sha256.to_owned(),
        };
        let get = |url: &str| {
            let agent = self
                .agent
                .as_ref()
                .ok_or_else(|| AssetReaderError::NotFound(table.path.into()))?;
            downloads::fetch(agent, url, table.bytes)
        };
        let load = |url: &str| downloads::cached_or_fetch(path.as_deref(), &pin, || get(url));
        // Pages tracks main. If the deployed table has changed, a published
        // build can still recover its exact version from the source repository.
        let primary = load(&format!("{PAGES}tables/{}", table.path));
        match (primary, downloads::DATA_REVISION) {
            (Err(_), Some(revision)) if self.agent.is_some() => load(&format!(
                "https://raw.githubusercontent.com/adsouza/time-fly/{revision}/data/{}",
                table.path
            )),
            (result, _) => result,
        }
    }
}

pub fn stop(session: Session, error: &TablesError) -> AppExit {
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
    use std::{fs, path::Path};

    #[test]
    fn full_install_loads_without_a_cache_and_rejects_an_incomplete_or_wrong_set() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let sources = Sources {
            roots: vec![data],
            cache: None,
            agent: None,
        };
        let installed = sources.load().unwrap();
        for t in packed::fetched_tables() {
            assert_eq!(installed.get(t.path).unwrap().len() as u64, t.bytes);
        }
        let tmp = tempfile::tempdir().unwrap();
        let first = packed::fetched_tables()[0];
        let partial = Sources {
            roots: vec![tmp.path().into()],
            cache: None,
            agent: None,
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
            roots: vec![],
            cache: Some(tmp.path().into()),
            agent: Some(downloads::https_agent()),
        };
        sources.load().unwrap();
        sources.agent = None;
        sources.load().unwrap();
        let table = packed::fetched_tables()[0];
        let entry = tmp.path().join(table.sha256);
        fs::write(&entry, b"corrupt").unwrap();
        assert!(sources.load().unwrap_err().detail().contains(table.path));
        sources.agent = Some(downloads::https_agent());
        sources.load().unwrap();
        assert_eq!(fs::metadata(entry).unwrap().len(), table.bytes);
    }
}
