//! The game's external data tables (`data/fetched_tables.txt`, [`timefly_core::packed`]): fetched
//! from `assets/tables/` before the game starts, checked against the size and hash this build
//! was made with, and handed to the core. Desktop startup uses `native`. Both paths fail with a
//! [`TablesError`], and both are instrumented (spec §20): the browser's [`load_tables`], and
//! `native::prepare` with each table's read.
//!
//! Browser behavior:
//!
//! - **Where the files come from:** the Pages workflow stages them with
//!   `packaging/stage_tables.py --web`, each a zlib stream that the browser unpacks as it
//!   arrives. For the development runner, stage them into
//!   `crates/timefly/assets/tables/` the same way.
//! - **Caching:** plain HTTP caching. A table's URL carries its hash ([`table_url`]), so it stays
//!   the same until the table changes: a returning player revalidates it (304) and downloads only
//!   the tables that changed.
//! - **Failures:** `fetchTable` (`web_startup.js`) tries a table that can't be fetched again, with
//!   waits between, and says why it gave up; one from another deploy (the page
//!   updated while loading) is fetched again past every cache. Either way, after the
//!   last try the game stops with a message ([`TablesError::message`]).
//! - **Progress:** the loading screen counts what has arrived ([`arrivals`]).

pub mod arrivals;
#[cfg(not(target_arch = "wasm32"))]
pub mod native;

use timefly_core::packed::{InstallError, InstalledTables, Table, TableBatch};

/// Where the tables are served, relative to the page.
pub const TABLES_URL: &str = "assets/tables/";
/// Hash digits in a table's URL.
const URL_HASH_DIGITS: usize = 16;

/// Where the page finds `table`, compressed. The site's cache servers keep a file for ten minutes under its
/// URL, whatever the browser asks of them, so with the plain path a page that had just been
/// updated got the old tables on every try and couldn't start (#1201). The hash in the URL makes
/// a changed table a new file to them, and `past_caches`, a number not used before, makes any.
pub fn table_url(table: &Table, past_caches: Option<u64>) -> String {
    let hash = table.sha256.get(..URL_HASH_DIGITS).unwrap_or(table.sha256);
    let again = past_caches.map_or_else(String::new, |n| format!("&again={n}"));
    format!("{TABLES_URL}{}.z?v={hash}{again}", table.path)
}

/// Tries per table before the game gives up: at a stale one on the web, at any on desktop.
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
    /// The player closed the download's window (native).
    Stopped,
}

impl TablesError {
    /// The message the player sees.
    pub fn message(&self) -> String {
        match self {
            Self::Incomplete(_) | Self::Interrupted | Self::Stopped => {
                "Time Fly could not finish loading its data. Reload the page.".to_owned()
            }
            Self::Fetch { path, detail } => format!(
                "Time Fly couldn't download {path} ({detail}). Check your connection \
                                   and reload the page."
            ),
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
            Self::Stopped => "the player stopped the download".into(),
            Self::Fetch { path, detail } => format!("{path}: {detail}"),
            Self::Stale { path } => format!("{path}: size or hash differs from this build's"),
        }
    }
}

impl std::fmt::Display for TablesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.detail())
    }
}

impl std::error::Error for TablesError {}

/// What one try at a table gave.
#[derive(Debug)]
pub enum TableTry {
    Bytes(Vec<u8>),
    Failed(String),
}

/// Loads every table through `fetch` (a table and whether to bypass the caches, to its bytes or
/// an error), publishing the verified set together. A stale table is fetched again past the
/// caches, up to [`TABLE_TRIES`] times in all; `fetch` has done its own tries at a failed one.
#[tracing::instrument(level = "info", skip_all, err)]
pub async fn load_tables<F, Fut>(mut fetch: F) -> Result<&'static InstalledTables, TablesError>
where
    F: FnMut(&'static Table, bool) -> Fut,
    Fut: std::future::Future<Output = TableTry>,
{
    // Every first try starts before any is awaited, so the downloads overlap (`fetch_table`
    // sends its request when called).
    let mut batch = TableBatch::default();
    let tables = timefly_core::packed::fetched_tables();
    let mut first: Vec<Option<Fut>> = tables.iter().map(|t| Some(fetch(t, false))).collect();
    for (table, first) in tables.iter().zip(&mut first) {
        let mut bypass_cache = false;
        let mut last = None;
        for _ in 0..TABLE_TRIES {
            let attempt = match first.take() {
                Some(started) => started.await,
                None => fetch(table, bypass_cache).await,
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
                    return Err(TablesError::Fetch {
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
/// not when the future is first polled. `arrivals` hears of each piece of it.
#[cfg(target_arch = "wasm32")]
fn fetch_table(
    table: &'static Table,
    bypass_cache: bool,
    arrivals: &std::rc::Rc<arrivals::Arrivals>,
) -> impl std::future::Future<Output = TableTry> + use<> {
    let arrivals = arrivals.clone();
    let on_bytes = wasm_bindgen::closure::Closure::<dyn Fn(f64)>::new(move |bytes: f64| {
        if let Some(shown) = arrivals.arrived(table, bytes as u64, js_sys::Date::now()) {
            show(&shown);
        }
    });
    let request = wasm_bindgen_futures::JsFuture::from(crate::web_startup::fetch_table(
        &table_url(table, bypass_cache.then(|| js_sys::Date::now() as u64)),
        bypass_cache,
        // The page's to drop: after a table that can't be had, the others still arrive.
        &on_bytes.into_js_value(),
    ));
    async move {
        match request.await {
            Ok(buffer) => TableTry::Bytes(js_sys::Uint8Array::new(&buffer).to_vec()),
            Err(e) => TableTry::Failed(match wasm_bindgen::JsCast::dyn_ref::<js_sys::Error>(&e) {
                Some(error) => error.message().into(),
                None => format!("{e:?}"),
            }),
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn show(shown: &arrivals::Shown) {
    crate::web_startup::update_globe_startup(
        &shown.message,
        shown.done as usize,
        shown.total as usize,
    );
}

/// The tables on their way ([`start_loading`]).
#[cfg(target_arch = "wasm32")]
pub struct TablesLoading {
    arrivals: std::rc::Rc<arrivals::Arrivals>,
    outcome: futures_channel::oneshot::Receiver<Result<&'static InstalledTables, TablesError>>,
}

/// Starts loading every table now, so the downloads overlap the rest of startup.
#[cfg(target_arch = "wasm32")]
pub fn start_loading() -> TablesLoading {
    let arrivals = std::rc::Rc::<arrivals::Arrivals>::default();
    let (sender, outcome) = futures_channel::oneshot::channel();
    let counted = arrivals.clone();
    wasm_bindgen_futures::spawn_local(async move {
        let tables = load_tables(|table, bypass| fetch_table(table, bypass, &counted)).await;
        let _ = sender.send(tables);
    });
    TablesLoading { arrivals, outcome }
}

#[cfg(target_arch = "wasm32")]
impl TablesLoading {
    /// Waits for the outcome, with the loading screen counting what arrives.
    pub async fn finish(self) -> Result<&'static InstalledTables, TablesError> {
        show(&self.arrivals.begin_showing());
        self.outcome.await.map_err(|_| TablesError::Interrupted)?
    }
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
        let result = run(load_tables(|&Table { path, .. }, bypass| {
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
    fn a_changed_table_has_another_url_and_a_repeated_try_its_own() {
        let table = |sha256| Table {
            path: "hydrology/course_floors.bin",
            sha256,
            ..timefly_core::packed::fetched_tables()[0]
        };
        let old = table("0123456789abcdef0123456789abcdef");
        let new = table("fedcba9876543210fedcba9876543210");
        assert_eq!(
            table_url(&old, None),
            "assets/tables/hydrology/course_floors.bin.z?v=0123456789abcdef"
        );
        assert_ne!(table_url(&old, None), table_url(&new, None));
        assert_eq!(
            table_url(&new, Some(7)),
            "assets/tables/hydrology/course_floors.bin.z?v=fedcba9876543210&again=7"
        );
    }

    #[test]
    fn a_stale_table_is_fetched_again_past_the_cache() {
        let tries = RefCell::new(HashMap::<&str, Vec<bool>>::new());
        let result = run(load_tables(|&Table { path, .. }, bypass| {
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
        let result = run(load_tables(|&Table { path, .. }, _| {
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
        assert_eq!(*tries.borrow(), 1);
        assert!(error.message().contains("(HTTP 404)"));
        assert!(error.message().contains("reload the page"));
        assert_eq!(error.detail(), "aviation/fields.json: HTTP 404");
    }

    #[test]
    fn a_table_stale_on_every_try_asks_for_a_reload() {
        let result = run(load_tables(|&Table { path, .. }, _| {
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
