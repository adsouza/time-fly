//! The game's external data tables (`data/fetched_tables.txt`, [`timefly_core::packed`]): fetched
//! from `assets/tables/` before the game starts, checked against the size and hash this build
//! was made with, and handed to the core. Desktop startup uses `native`.
//!
//! Browser behavior:
//!
//! - **Where the files come from:** the Pages workflow stages them with
//!   `packaging/stage_tables.py`. For the development runner, stage them into
//!   `crates/timefly/assets/tables/` the same way.
//! - **Caching:** plain HTTP caching. A table keeps its URL until it changes, so a returning
//!   player revalidates it (304) and downloads only the tables that changed.
//! - **Failures:** a table that can't be fetched is retried; one from another deploy (the page
//!   updated while loading) is fetched again past the browser's cache. Either way, after the
//!   last try the game stops with a message ([`TablesError::message`]).

#[cfg(not(target_arch = "wasm32"))]
pub mod native;

use timefly_core::packed::{InstallError, InstalledTables, TableBatch};

/// Where the tables are served, relative to the page.
pub const TABLES_URL: &str = "assets/tables/";
/// Tries per table before the game gives up.
pub const TABLE_TRIES: u32 = 3;

/// Why the tables could not be loaded.
#[derive(Debug, PartialEq, Eq)]
pub enum TablesError {
    /// A table couldn't be fetched (network or HTTP error).
    Fetch {
        path: String,
        detail: String,
    },
    /// The server holds a different deploy's table than this build expects.
    Stale {
        path: String,
    },
    Incomplete(InstallError),
    Interrupted,
}

impl TablesError {
    /// The message the player sees.
    pub fn message(&self) -> String {
        match self {
            Self::Incomplete(_) | Self::Interrupted => {
                "Time Fly could not finish loading its data. Reload the page.".to_owned()
            }
            Self::Fetch { .. } => "Time Fly couldn't download its data. Check your connection \
                                   and reload the page."
                .to_owned(),
            Self::Stale { .. } => "Time Fly was updated while this page loaded. Reload the \
                                   page to start the new version."
                .to_owned(),
        }
    }

    /// The detail for the log.
    pub fn detail(&self) -> String {
        match self {
            Self::Incomplete(error) => error.to_string(),
            Self::Interrupted => "table loading ended without a result".into(),
            Self::Fetch { path, detail } => format!("{path}: {detail}"),
            Self::Stale { path } => format!("{path}: size or hash differs from this build's"),
        }
    }
}

/// What one try at a table gave.
#[derive(Debug)]
pub enum TableTry {
    Bytes(Vec<u8>),
    Failed(String),
}

/// Loads every table through `fetch` (a table's path and whether to bypass the browser's
/// cache, to its bytes or an error), publishing the verified set together. Tries each table up to
/// [`TABLE_TRIES`] times; a stale table is fetched again past the cache.
pub async fn load_tables<F, Fut>(mut fetch: F) -> Result<&'static InstalledTables, TablesError>
where
    F: FnMut(&'static str, bool) -> Fut,
    Fut: std::future::Future<Output = TableTry>,
{
    // Every first try starts before any is awaited, so the downloads overlap (`fetch_table`
    // sends its request when called).
    let mut batch = TableBatch::default();
    let tables = timefly_core::packed::fetched_tables();
    let mut first: Vec<Option<Fut>> = tables.iter().map(|t| Some(fetch(t.path, false))).collect();
    for (table, first) in tables.iter().zip(&mut first) {
        let mut bypass_cache = false;
        let mut last = None;
        for _ in 0..TABLE_TRIES {
            let attempt = match first.take() {
                Some(started) => started.await,
                None => fetch(table.path, bypass_cache).await,
            };
            match attempt {
                TableTry::Bytes(bytes) => match batch.insert(table.path, bytes) {
                    Ok(()) => {
                        last = None;
                        break;
                    }
                    Err(InstallError::Mismatch { .. }) => {
                        bypass_cache = true;
                        last = Some(TablesError::Stale {
                            path: table.path.to_owned(),
                        });
                    }
                    Err(error) => return Err(TablesError::Incomplete(error)),
                },
                TableTry::Failed(detail) => {
                    last = Some(TablesError::Fetch {
                        path: table.path.to_owned(),
                        detail,
                    });
                }
            }
        }
        if let Some(error) = last {
            return Err(error);
        }
    }
    batch.publish().map_err(TablesError::Incomplete)
}

/// Fetches one table with the browser's `fetch`. The request goes out when this is called,
/// not when the future is first polled.
#[cfg(target_arch = "wasm32")]
pub fn fetch_table(
    path: &'static str,
    bypass_cache: bool,
) -> impl std::future::Future<Output = TableTry> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;

    let request = web_sys::window().map(|window| {
        let init = web_sys::RequestInit::new();
        if bypass_cache {
            init.set_cache(web_sys::RequestCache::Reload);
        }
        JsFuture::from(window.fetch_with_str_and_init(&format!("{TABLES_URL}{path}"), &init))
    });
    async move {
        let Some(request) = request else {
            return TableTry::Failed("no window".to_owned());
        };
        let response = match request.await {
            Ok(r) => r,
            Err(e) => return TableTry::Failed(format!("{e:?}")),
        };
        let Ok(response) = response.dyn_into::<web_sys::Response>() else {
            return TableTry::Failed("fetch gave no Response".to_owned());
        };
        if !response.ok() {
            return TableTry::Failed(format!("HTTP {}", response.status()));
        }
        let buffer = match response.array_buffer() {
            Ok(p) => JsFuture::from(p).await,
            Err(e) => Err(e),
        };
        match buffer {
            Ok(buffer) => TableTry::Bytes(js_sys::Uint8Array::new(&buffer).to_vec()),
            Err(e) => TableTry::Failed(format!("{e:?}")),
        }
    }
}

/// Starts loading every table now, so the downloads overlap the rest of startup; the returned
/// future gives the outcome.
#[cfg(target_arch = "wasm32")]
pub fn start_loading()
-> impl std::future::Future<Output = Result<&'static InstalledTables, TablesError>> {
    let (sender, receiver) = futures_channel::oneshot::channel();
    wasm_bindgen_futures::spawn_local(async move {
        let _ = sender.send(load_tables(fetch_table).await);
    });
    async move { receiver.await.map_err(|_| TablesError::Interrupted)? }
}

/// The game can't start without its tables: logs why and shows the player
/// [`TablesError::message`].
#[cfg(target_arch = "wasm32")]
pub fn stop_without_tables(
    session: crate::diagnostics::Session,
    error: &TablesError,
) -> bevy::app::AppExit {
    let text = error.message();
    crate::diagnostics::log_error_without_app(&session, &format!("{text} [{}]", error.detail()));
    crate::diagnostics::show_web_message(&session, &text);
    let exit = crate::gpu::stop_exit(true);
    session.finish_clean(&exit);
    exit
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;

    fn source(path: &str) -> Vec<u8> {
        std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../data")
                .join(path),
        )
        .unwrap()
    }

    fn run<F: std::future::Future>(f: F) -> F::Output {
        bevy::tasks::block_on(f)
    }

    #[test]
    fn every_table_is_fetched_and_installed() {
        let asked = RefCell::new(Vec::new());
        let result = run(load_tables(|path, bypass| {
            asked.borrow_mut().push((path, bypass));
            std::future::ready(TableTry::Bytes(source(path)))
        }));
        let installed = result.unwrap();
        let asked = asked.into_inner();
        assert_eq!(asked.len(), timefly_core::packed::fetched_tables().len());
        assert!(asked.iter().all(|(_, bypass)| !bypass));
        for t in timefly_core::packed::fetched_tables() {
            assert_eq!(installed.get(t.path).unwrap().len() as u64, t.bytes);
        }
    }

    #[test]
    fn a_stale_table_is_fetched_again_past_the_cache() {
        let tries = RefCell::new(HashMap::<&str, Vec<bool>>::new());
        let result = run(load_tables(|path, bypass| {
            tries.borrow_mut().entry(path).or_default().push(bypass);
            let mut bytes = source(path);
            if path == "culture/regions.json" && !bypass {
                bytes.push(b' ');
            }
            std::future::ready(TableTry::Bytes(bytes))
        }));
        assert!(result.is_ok());
        assert_eq!(tries.borrow()["culture/regions.json"], [false, true]);
    }

    #[test]
    fn a_table_that_never_arrives_stops_the_game_with_a_message() {
        let tries = RefCell::new(0);
        let result = run(load_tables(|path, _| {
            *tries.borrow_mut() += usize::from(path == "aviation/fields.json");
            std::future::ready(if path == "aviation/fields.json" {
                TableTry::Failed("HTTP 404".to_owned())
            } else {
                TableTry::Bytes(source(path))
            })
        }));
        let error = result.unwrap_err();
        assert_eq!(
            error,
            TablesError::Fetch {
                path: "aviation/fields.json".to_owned(),
                detail: "HTTP 404".to_owned()
            }
        );
        assert_eq!(*tries.borrow(), TABLE_TRIES as usize);
        assert!(error.message().contains("reload the page"));
        assert_eq!(error.detail(), "aviation/fields.json: HTTP 404");
    }

    #[test]
    fn a_table_stale_on_every_try_asks_for_a_reload() {
        let result = run(load_tables(|path, _| {
            let mut bytes = source(path);
            if path == "landmarks/stadiums.json" {
                bytes.pop();
            }
            std::future::ready(TableTry::Bytes(bytes))
        }));
        let error = result.unwrap_err();
        assert_eq!(
            error,
            TablesError::Stale {
                path: "landmarks/stadiums.json".to_owned()
            }
        );
        assert!(error.message().contains("updated while this page loaded"));
    }
}
