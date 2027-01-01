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
//! - **Order:** the globe opens on the few tables it is drawn with ([`load_globe`]), and the others
//!   come behind it ([`load_rest`]). Until they have, no region is made: a dive waits for them
//!   ([`packed::all_in`]).
//! - **Caching:** plain HTTP caching. A table's URL carries its hash ([`table_url`]), so it stays
//!   the same until the table changes: a returning player's browser takes it from its cache without
//!   asking, and downloads only the tables that changed.
//! - **Failures:** `fetchTable` (`web_startup.js`) tries a table that can't be fetched again, with
//!   waits between, and says why it gave up; one from another deploy (the page
//!   updated while loading) is fetched again past every cache. Either way, after the
//!   last try the game stops with a message ([`TablesError::message`]).
//! - **Progress:** the loading screen counts what has arrived ([`arrivals`]), and so does the line of
//!   a dive that waits ([`rest_arrived`]).

pub mod arrivals;
#[cfg(not(target_arch = "wasm32"))]
pub mod native;

use std::sync::atomic::{AtomicU64, Ordering};

use timefly_core::packed::{
    self, GlobeTables, InstallError, InstalledTables, Table, TableBatch, verify_hashed,
};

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
    /// What came, and its SHA-256 (hex).
    Bytes {
        bytes: Vec<u8>,
        sha256: String,
    },
    Failed(String),
}

/// Loads the globe's tables through `fetch` (a table and whether to bypass the caches, to its
/// bytes or an error) and publishes them. Gives the batch that [`load_rest`] goes on with.
#[tracing::instrument(level = "info", skip_all, err)]
pub async fn load_globe<F, Fut>(fetch: F) -> Result<(GlobeTables, TableBatch), TablesError>
where
    F: FnMut(&'static Table, bool) -> Fut,
    Fut: std::future::Future<Output = TableTry>,
{
    let mut batch = TableBatch::default();
    gather(&mut batch, true, fetch).await?;
    let globe = batch.publish_globe().map_err(TablesError::Incomplete)?;
    Ok((globe, batch))
}

/// Loads the tables that [`load_globe`] left out, and publishes the whole set.
#[tracing::instrument(level = "info", skip_all, err)]
pub async fn load_rest<F, Fut>(
    mut batch: TableBatch,
    fetch: F,
) -> Result<&'static InstalledTables, TablesError>
where
    F: FnMut(&'static Table, bool) -> Fut,
    Fut: std::future::Future<Output = TableTry>,
{
    gather(&mut batch, false, fetch).await?;
    batch.publish().map_err(TablesError::Incomplete)
}

/// The tables the globe opens on, or the others.
fn part(for_globe: bool) -> Vec<&'static Table> {
    let tables = packed::fetched_tables().iter();
    tables.filter(|t| t.for_globe == for_globe).collect()
}

/// Adds that part of the tables to `batch`, verified. A stale table is fetched again past the
/// caches, up to [`TABLE_TRIES`] times in all; `fetch` has done its own tries at a failed one.
async fn gather<F, Fut>(
    batch: &mut TableBatch,
    for_globe: bool,
    mut fetch: F,
) -> Result<(), TablesError>
where
    F: FnMut(&'static Table, bool) -> Fut,
    Fut: std::future::Future<Output = TableTry>,
{
    // Every first try starts before any is awaited, so the downloads overlap (`fetch_table`
    // sends its request when called).
    let tables = part(for_globe);
    let mut first: Vec<Option<Fut>> = tables.iter().map(|t| Some(fetch(t, false))).collect();
    for (table, first) in tables.into_iter().zip(&mut first) {
        let mut bypass_cache = false;
        let mut last = None;
        for _ in 0..TABLE_TRIES {
            let attempt = match first.take() {
                Some(started) => started.await,
                None => fetch(table, bypass_cache).await,
            };
            match attempt {
                TableTry::Bytes { bytes, sha256 } => match verify_hashed(table, bytes, &sha256) {
                    Ok(verified) => {
                        batch.insert_verified(verified);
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
    Ok(())
}

/// How many bytes of the tables behind the globe are here, and of how many.
static REST: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// How many bytes of the tables that [`load_rest`] brings are here, and of how many.
pub fn rest_arrived() -> (u64, u64) {
    let [done, total] = &REST;
    (done.load(Ordering::Relaxed), total.load(Ordering::Relaxed))
}

/// Fetches one table with the browser's `fetch`. The request goes out when this is called,
/// not when the future is first polled. `arrivals` hears of each piece of it. Those behind the
/// globe give way to what it still has to load.
#[cfg(target_arch = "wasm32")]
fn fetch_table(
    table: &'static Table,
    bypass_cache: bool,
    arrivals: &std::rc::Rc<arrivals::Arrivals>,
) -> impl std::future::Future<Output = TableTry> + use<> {
    let arrivals = arrivals.clone();
    let on_bytes = wasm_bindgen::closure::Closure::<dyn Fn(f64)>::new(move |bytes: f64| {
        let shown = arrivals.arrived(table, bytes as u64, js_sys::Date::now());
        if !table.for_globe {
            REST[0].store(arrivals.done(), Ordering::Relaxed);
        } else if let Some(shown) = shown {
            show(&shown);
        }
    });
    let request = wasm_bindgen_futures::JsFuture::from(crate::web_startup::fetch_table(
        &table_url(table, bypass_cache.then(|| js_sys::Date::now() as u64)),
        bypass_cache,
        if table.for_globe { "auto" } else { "low" },
        // The page's to drop: after a table that can't be had, the others still arrive.
        &on_bytes.into_js_value(),
    ));
    async move {
        match request.await {
            Ok(table) => {
                let field =
                    |name: &str| js_sys::Reflect::get(&table, &name.into()).unwrap_or_default();
                let bytes = js_sys::Uint8Array::new(&field("bytes")).to_vec();
                let sha256 = field("sha256")
                    .as_string()
                    .unwrap_or_else(|| timefly_core::sha256::sha256_hex(&bytes));
                TableTry::Bytes { bytes, sha256 }
            }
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
    outcome: futures_channel::oneshot::Receiver<Result<GlobeTables, TablesError>>,
}

/// Why the tables behind the globe won't come, for [`RestPlugin`].
#[cfg(target_arch = "wasm32")]
static REST_FAILED: std::sync::Mutex<Option<TablesError>> = std::sync::Mutex::new(None);

/// Starts loading the globe's tables now, so the downloads overlap the rest of startup, and then
/// the others.
#[cfg(target_arch = "wasm32")]
pub fn start_loading() -> TablesLoading {
    let arrivals = std::rc::Rc::new(arrivals::Arrivals::of(part(true)));
    let (sender, outcome) = futures_channel::oneshot::channel();
    let counted = arrivals.clone();
    wasm_bindgen_futures::spawn_local(async move {
        let globe = load_globe(|table, bypass| fetch_table(table, bypass, &counted)).await;
        // For the page's own count of the startup (packaging/web/usage.js).
        if let Some(performance) = web_sys::window().and_then(|window| window.performance()) {
            let _ = performance.mark("globe tables");
        }
        let (globe, rest) = globe.map_or_else(|e| (Err(e), None), |(g, rest)| (Ok(g), Some(rest)));
        let _ = sender.send(globe);
        let Some(batch) = rest else { return };
        let tables = part(false);
        REST[1].store(tables.iter().map(|t| t.bytes).sum(), Ordering::Relaxed);
        let counted = std::rc::Rc::new(arrivals::Arrivals::of(tables));
        let rest = load_rest(batch, |table, bypass| fetch_table(table, bypass, &counted)).await;
        if let (Err(error), Ok(mut failed)) = (rest, REST_FAILED.lock()) {
            *failed = Some(error);
        }
    });
    TablesLoading { arrivals, outcome }
}

#[cfg(target_arch = "wasm32")]
impl TablesLoading {
    /// Waits for the outcome, with the loading screen counting what arrives.
    pub async fn finish(self) -> Result<GlobeTables, TablesError> {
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

/// Tells the player when the tables behind the globe won't come. They have the globe, but no
/// place on it to dive to.
#[cfg(target_arch = "wasm32")]
pub struct RestPlugin;

#[cfg(target_arch = "wasm32")]
impl bevy::app::Plugin for RestPlugin {
    #[tracing::instrument(name = "RestPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(bevy::app::Update, tell_of_failed_rest);
    }
}

#[cfg(target_arch = "wasm32")]
fn tell_of_failed_rest(diagnostics: bevy::prelude::Res<crate::diagnostics::DiagnosticsHandle>) {
    let Some(error) = REST_FAILED.lock().ok().and_then(|mut failed| failed.take()) else {
        return;
    };
    let text = error.message();
    bevy::log::error!("{text} [{}]", error.detail());
    diagnostics.show_web_message(&text);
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

    fn came(bytes: Vec<u8>) -> TableTry {
        let sha256 = timefly_core::sha256::sha256_hex(&bytes);
        TableTry::Bytes { bytes, sha256 }
    }

    /// The globe's tables and then the others.
    async fn load_all<F, Fut>(mut fetch: F) -> Result<&'static InstalledTables, TablesError>
    where
        F: FnMut(&'static Table, bool) -> Fut,
        Fut: std::future::Future<Output = TableTry>,
    {
        let (_, batch) = load_globe(&mut fetch).await?;
        load_rest(batch, fetch).await
    }

    fn run<F: std::future::Future>(f: F) -> F::Output {
        bevy::tasks::block_on(f)
    }

    #[test]
    fn every_table_is_fetched_and_installed() {
        let asked = RefCell::new(Vec::new());
        let result = run(load_all(|&Table { path, .. }, bypass| {
            asked.borrow_mut().push((path, bypass));
            std::future::ready(came(source(path)))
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
        let result = run(load_all(|&Table { path, .. }, bypass| {
            tries.borrow_mut().entry(path).or_default().push(bypass);
            let mut bytes = source(path);
            if path == "culture/regions.json" && !bypass {
                bytes.push(b' ');
            }
            std::future::ready(came(bytes))
        }));
        assert!(result.is_ok());
        assert_eq!(tries.borrow()["culture/regions.json"], [false, true]);
    }

    #[test]
    fn a_table_that_never_arrives_stops_the_game_with_a_message() {
        let tries = RefCell::new(0);
        let result = run(load_all(|&Table { path, .. }, _| {
            *tries.borrow_mut() += usize::from(path == "aviation/fields.json");
            std::future::ready(if path == "aviation/fields.json" {
                TableTry::Failed("HTTP 404".to_owned())
            } else {
                came(source(path))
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
        let result = run(load_all(|&Table { path, .. }, _| {
            let mut bytes = source(path);
            if path == "landmarks/stadiums.json" {
                bytes.pop();
            }
            std::future::ready(came(bytes))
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
