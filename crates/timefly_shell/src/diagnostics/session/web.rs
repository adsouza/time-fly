//! Session records and logs in the browser's `localStorage`, under a `timefly.` namespace.

use std::sync::Arc;

use bevy::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

use super::*;
use crate::diagnostics::{DiagnosticsHandle, Findings, HOOK_LOCK_WAIT, Shared, try_lock_for};

/// Web sessions kept.
const KEEP_WEB_SESSIONS: usize = 3;
/// Bytes of recorder text saved per session.
const MAX_LOG_BYTES: usize = 1024 * 1024;
const SESSIONS_KEY: &str = "timefly.sessions";

pub fn record_key(id: &str) -> String {
    format!("timefly.session.{id}")
}
pub fn log_key(id: &str) -> String {
    format!("timefly.log.{id}")
}
pub fn crash_key(id: &str) -> String {
    format!("timefly.crash.{id}")
}

thread_local! {
    static TAB_STORAGE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Set once the game can't draw any more and the player has been told.
    static STOPPED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Set once the page is on its way to start again ([`restart_page`]).
    static RESTARTING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn scope() -> crate::storage::Scope {
    if TAB_STORAGE.get() {
        crate::storage::Scope::Tab
    } else {
        crate::storage::Scope::Local
    }
}
fn storage_error(key: &str, source: crate::storage::StorageError) -> SessionError {
    SessionError::Storage {
        key: key.into(),
        source,
    }
}

pub fn get(key: &str) -> Result<Option<String>, SessionError> {
    scope().read(key).map_err(|e| storage_error(key, e))
}

pub fn set(key: &str, value: &str) -> Result<(), SessionError> {
    scope().write(key, value).map_err(|e| storage_error(key, e))
}

fn remove(key: &str) -> Result<(), SessionError> {
    scope()
        .storage()
        .and_then(|storage| {
            storage
                .remove_item(key)
                .map_err(|_| crate::storage::StorageError::WriteDenied)
        })
        .map_err(|e| storage_error(key, e))
}

fn save_json(key: &str, value: &impl serde::Serialize) -> Result<(), SessionError> {
    let json = serde_json::to_string(value).map_err(|source| SessionError::Json {
        key: key.into(),
        source,
    })?;
    set(key, &json)
}

pub(crate) fn read_record(id: &str) -> Result<Option<SessionRecord>, SessionError> {
    let key = record_key(id);
    decode_session(&key, get(&key)?)
}

pub fn save_record(record: &SessionRecord) -> Result<(), SessionError> {
    save_json(&record_key(&record.id), record)
}

pub fn acknowledge(id: &str) -> Result<(), SessionError> {
    let mut record = read_record(id)?.ok_or_else(|| SessionError::MissingRecord(id.into()))?;
    record.acknowledged = true;
    save_record(&record)
}

/// Registers this session and prunes old sessions, keeping live tabs and any pending notice.
pub fn open(record: &SessionRecord, held: Option<js_sys::Array>) -> Findings {
    // Without locks use tab-local storage. A cloned tab can inherit a running record;
    // in that case only an explicit crash status or report is evidence of a crash.
    TAB_STORAGE.set(held.is_none());
    let live: std::collections::HashSet<_> = held
        .iter()
        .flat_map(|a| a.iter())
        .filter_map(|v| v.as_string())
        .collect();
    let mut findings = Findings::default();
    if let Err(e) = register(record, held.is_some(), &live, &mut findings) {
        findings.problems.push(e.to_string());
    }
    if let Err(e) = save_record(record) {
        findings.problems.push(e.to_string());
    }
    findings
}

// Never replace an unreadable index or prune a session with unknown crash status.
fn register(
    record: &SessionRecord,
    has_locks: bool,
    live: &std::collections::HashSet<String>,
    findings: &mut Findings,
) -> Result<(), SessionError> {
    let mut ids =
        decode_session::<Vec<String>>(SESSIONS_KEY, get(SESSIONS_KEY)?)?.unwrap_or_default();
    if let Some(previous_id) = ids.last() {
        let previous = read_record(previous_id)?;
        let has_crash_report = get(&crash_key(previous_id))?.is_some();
        let live_lock = has_locks.then(|| live.contains(previous_id));
        let outcome = web_previous_outcome(previous.as_ref(), live_lock, has_crash_report);
        findings.previous = Some(PreviousSession {
            dir: PathBuf::from(previous_id),
            record: previous,
            has_crash_report,
            outcome,
        });
    }
    let pending_notice = findings
        .previous
        .as_ref()
        .filter(|previous| matches!(previous.outcome, PreviousOutcome::Crashed { .. }))
        .and_then(|previous| previous.record.as_ref())
        .map(|record| &record.id);
    ids.push(record.id.clone());
    let mut expired = Vec::new();
    while ids.len() > KEEP_WEB_SESSIONS {
        let Some(index) = ids
            .iter()
            .position(|id| id != &record.id && !live.contains(id) && Some(id) != pending_notice)
        else {
            break;
        };
        expired.push(ids.remove(index));
    }
    // Commit the new index before removing any records it used to reference.
    save_json(SESSIONS_KEY, &ids)?;
    for old in expired {
        for key in [record_key(&old), log_key(&old), crash_key(&old)] {
            if let Err(e) = remove(&key) {
                findings.problems.push(e.to_string());
            }
        }
        findings.pruned.push(old);
    }
    Ok(())
}

/// The newest `max` bytes of `text`, cut at a line start when possible.
pub fn newest_bytes(text: &str, max: usize) -> &str {
    if text.len() <= max {
        return text;
    }
    let mut start = text.len() - max;
    while !text.is_char_boundary(start) {
        start += 1;
    }
    let tail = &text[start..];
    tail.find('\n').map_or(tail, |i| &tail[i + 1..])
}

/// Saves the flight recorder (newest 1 MiB, redacted) for this session. Skips quietly when a
/// lock is busy (the next save catches up); returns storage errors.
pub fn save_log(shared: &Shared) -> Result<(), SessionError> {
    let Ok(recorder) = shared.recorder.try_lock() else {
        return Ok(());
    };
    let text = recorder.snapshot().join("\n");
    drop(recorder);
    let Some(id) = try_lock_for(&shared.record, HOOK_LOCK_WAIT).map(|r| r.id.clone()) else {
        return Ok(());
    };
    let text = crate::diagnostics::report::redact(&text, &shared.home);
    let browser = web_sys::window()
        .and_then(|w| w.navigator().user_agent().ok())
        .unwrap_or_else(|| "unknown".into());
    let limits = shared
        .adapter_limits
        .get()
        .map_or("unavailable", String::as_str);
    let header = format!(
        "Browser: {browser}\n{} adapter limits: {limits}\n\n",
        super::WEB_API
    );
    let tail = newest_bytes(&text, MAX_LOG_BYTES.saturating_sub(header.len()));
    set(&log_key(&id), &(header + tail))
}

pub(crate) fn record_adapter_limits(
    adapter: Option<Res<bevy::render::renderer::RenderAdapter>>,
    handle: Res<DiagnosticsHandle>,
) {
    if let Some(adapter) = adapter {
        let limits = adapter.limits();
        let _ = handle.0.adapter_limits.set(format!("{limits:?}"));
    }
}

/// When this tab last started the page again by itself (milliseconds since 1970).
const RESTARTED_KEY: &str = "timefly.restarted";

/// Starts the page again after a lost graphics device, unless it just did ([`restarts_by_itself`]).
/// The flight goes on where it was saved, a second ago at most. Whether it does.
///
/// Safari draws in a process of its own. When that ends, which an iPad short of memory does to it,
/// every page loses its device, and only a new page gets all of it back (#1201).
fn restart_page(shared: &Shared) -> bool {
    use crate::storage::Scope;
    let now = js_sys::Date::now();
    // Without the tab's storage nothing would end a page that starts again for ever.
    let Ok(last) = Scope::Tab.read(RESTARTED_KEY) else {
        return false;
    };
    if !restarts_by_itself(last.as_deref(), now)
        || Scope::Tab.write(RESTARTED_KEY, &now.to_string()).is_err()
    {
        return false;
    }
    shared.note_and_save(
        "timefly::page",
        "the page starts again: its graphics device was lost",
    );
    // The new page would wait for the player to dismiss a notice of a crash they haven't seen.
    shared.update_record(|record| record.acknowledged = true);
    record_crash(shared);
    web_sys::window().is_some_and(|window| window.location().reload().is_ok())
}

/// Gives the graphics memory back as the page goes away. Safari loads the next page of a tab in
/// the same process, and leaves what this one held until it next looks for rubbish (#1201).
/// WebGL's memory goes with its canvas.
pub(crate) fn free_graphics_when_left(device: Res<bevy::render::renderer::RenderDevice>) {
    let Some(window) = web_sys::window().filter(|_| !cfg!(feature = "webgl")) else {
        return;
    };
    let device = device.wgpu_device().clone();
    let callback = Closure::<dyn FnMut(web_sys::PageTransitionEvent)>::new(
        move |event: web_sys::PageTransitionEvent| {
            if event.type_() == "pagehide" {
                // The game isn't told, should the browser keep the page and show it again.
                RESTARTING.set(true);
                device.destroy();
            } else if event.persisted()
                && let Some(window) = web_sys::window()
            {
                let _ = window.location().reload();
            }
        },
    );
    for event in ["pagehide", "pageshow"] {
        let _ = window.add_event_listener_with_callback(event, callback.as_ref().unchecked_ref());
    }
    callback.forget();
}

/// The canvas may already be frozen. Use the HTML notice and save the session before exit.
pub(crate) fn report_render_error(
    error: &bevy::render::error_handler::RenderError,
    world: &mut World,
    _: &mut World,
) -> bevy::render::error_handler::RenderErrorPolicy {
    use bevy::render::error_handler::{ErrorType, RenderErrorPolicy};
    let shared = world.resource::<DiagnosticsHandle>().0.clone();
    // Until the page goes away, in a moment, the last picture stands, and this is asked every frame.
    let restarts = matches!(error.ty, ErrorType::DeviceLost)
        && !STOPPED.get()
        && (RESTARTING.get() || restart_page(&shared));
    RESTARTING.set(restarts);
    if restarts {
        return RenderErrorPolicy::StopRendering;
    }
    stop_with_notice(
        &shared,
        format!(
            "Time Fly stopped rendering ({:?}). {}",
            error.ty, error.description
        ),
        || {},
    );
    world.write_message(AppExit::error());
    RenderErrorPolicy::StopRendering
}

/// Marks this session as crashed and saves its log.
fn record_crash(shared: &Shared) {
    shared.update_record(|record| {
        record.status = finish_status(record.status, &AppExit::error());
    });
    if let Err(e) = save_log(shared) {
        shared.problem(e.to_string());
    }
}

/// Marks the page stopped and returns whether it had already been marked.
/// Shared by render/context errors and the panic hook so at most one crash notice is shown.
pub(crate) fn mark_stopped() -> bool {
    STOPPED.replace(true)
}

/// Records that the game can't draw any more, saves the log and tells the player, once.
/// `on_dismiss` runs when the player closes the notice.
fn stop_with_notice(shared: &Arc<Shared>, text: String, on_dismiss: impl FnOnce() + 'static) {
    error!("{text}");
    record_crash(shared);
    if mark_stopped() {
        return;
    }
    let notice = {
        let record = crate::diagnostics::lock(&shared.record);
        crate::diagnostics::PendingNotice {
            session_id: record.id.clone(),
            platform_summary: record.platform.summary(),
            text,
        }
    };
    crate::web_startup::stop_startup();
    crate::diagnostics::notice::show_web_notice(shared.clone(), notice, on_dismiss);
}

/// Browsers take WebGL away from a page whose drawing holds the graphics card for too long. wgpu
/// doesn't notice: every later call does nothing, and its queue grows by 45 MB a second
/// (2026-12-24). So the game stops, says so, and reloads the page when the player closes the notice.
pub(crate) fn install_lost_context_notice(shared: Arc<Shared>) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let on_lost = Closure::<dyn FnMut()>::new(move || {
        stop_with_notice(
            &shared,
            "Your browser stopped Time Fly's graphics (the WebGL context was lost). \
             Dismiss this to reload the page."
                .into(),
            || {
                if let Some(window) = web_sys::window() {
                    let _ = window.location().reload();
                }
            },
        );
    });
    // The event doesn't bubble up from the canvas, but the window sees it on its way down.
    let _ = window.add_event_listener_with_callback_and_bool(
        "webglcontextlost",
        on_lost.as_ref().unchecked_ref(),
        true,
    );
    on_lost.forget();
}

/// Ends the app after [`install_lost_context_notice`]'s notice.
pub(crate) fn exit_when_stopped(mut exits: MessageWriter<AppExit>) {
    if STOPPED.get() {
        exits.write(AppExit::error());
    }
}

/// Records browser shader diagnostics even if the renderer stops updating the app.
pub(crate) fn install_webgpu_capture(shared: Arc<Shared>) {
    #[wasm_bindgen::prelude::wasm_bindgen(module = "/src/diagnostics/webgpu.js")]
    extern "C" {
        #[wasm_bindgen::prelude::wasm_bindgen(js_name = installWebGpuCapture)]
        fn install_capture(report: &js_sys::Function);
    }

    let report = Closure::<dyn FnMut(String)>::new(move |details: String| {
        error!(target: "timefly::diagnostics::webgpu", "{details}");
        // A device error may already have triggered the recorder's flush and stopped rendering.
        if let Err(e) = save_log(&shared) {
            shared.eprint(&format!("Time Fly: could not save WebGPU diagnostics: {e}"));
        }
    })
    .into_js_value();
    install_capture(report.unchecked_ref());
}

/// Saves the log every 2 real seconds while running, with a line whenever the game's memory has
/// grown. Uses `Time<Real>` (not `Time<Virtual>`, clamped to 0.25 s/frame) so multi-second
/// shader-compile stalls do not hide memory growth.
pub fn save_log_periodically(
    handle: Res<DiagnosticsHandle>,
    time: Res<Time<Real>>,
    mut timer: Local<Option<Timer>>,
    mut known: Local<u64>,
) {
    let timer = timer.get_or_insert_with(|| Timer::from_seconds(2.0, TimerMode::Repeating));
    if !timer.tick(time.delta()).just_finished() {
        return;
    }
    let (_, memory) = crate::diagnostics::memory::web_memory();
    if let Some(memory) = memory.filter(|memory| *memory > *known) {
        *known = memory;
        info!(
            wasm_memory_mib = memory >> 20,
            "the game's memory has grown"
        );
    }
    if let Err(e) = save_log(&handle.0) {
        handle.0.problem(e.to_string());
    }
}

/// Marks this running session's stored record clean while the page is away (`away`), as the
/// browser may discard it without another word, and running again when it comes back.
fn mark_away(shared: &Shared, away: bool) {
    let Ok(record) = shared.record.try_lock() else {
        return;
    };
    if record.status != SessionStatus::Running {
        return;
    }
    let id = record.id.clone();
    drop(record);
    let mut stored = match read_record(&id) {
        Ok(Some(stored)) => stored,
        Ok(None) => return,
        Err(e) => return shared.problem(e.to_string()),
    };
    let (from, to) = if away {
        (SessionStatus::Running, SessionStatus::Clean)
    } else {
        (SessionStatus::Clean, SessionStatus::Running)
    };
    if stored.status == from {
        stored.status = to;
        if let Err(e) = save_record(&stored) {
            shared.problem(e.to_string());
        }
    }
}

/// A page in the back/forward cache may be discarded without another event. Mark it
/// clean when hidden and restore its running status only if it actually resumes.
pub fn install_page_lifecycle(shared: Arc<Shared>) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let visibility_shared = shared.clone();
    let callback = Closure::<dyn FnMut(web_sys::PageTransitionEvent)>::new(
        move |event: web_sys::PageTransitionEvent| {
            let hiding = event.type_() == "pagehide";
            if hiding {
                if let Err(e) = save_log(&shared) {
                    shared.problem(e.to_string());
                }
            } else if !event.persisted() {
                return;
            }

            mark_away(&shared, hiding);
        },
    );
    for event in ["pagehide", "pageshow"] {
        let _ = window.add_event_listener_with_callback(event, callback.as_ref().unchecked_ref());
    }
    callback.forget();

    // iOS Safari often discards a background tab without a `pagehide`, so also save the log
    // when the page is hidden, with a line saying so, and mark the record clean until the page
    // shows again: a log that ends there was not a crash in the game (#516).
    let Some(document) = window.document() else {
        return;
    };
    let doc = document.clone();
    let on_visibility = Closure::<dyn FnMut()>::new(move || {
        let state = if doc.hidden() { "hidden" } else { "visible" };
        visibility_shared.note_and_save("timefly::page", &format!("page {state}"));
        mark_away(&visibility_shared, doc.hidden());
    });
    let _ = document.add_event_listener_with_callback(
        "visibilitychange",
        on_visibility.as_ref().unchecked_ref(),
    );
    on_visibility.forget();
}
