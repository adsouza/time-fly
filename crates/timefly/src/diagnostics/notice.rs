//! The crash notice (spec §20): shown once when the previous session didn't close normally.
//!
//! - Native, crash before the first frame: a system dialog before the `App` starts.
//! - Native, otherwise (or if the dialog can't open): an in-game overlay after the first frame.
//! - Web: an HTML overlay before the `App` starts, so it doesn't depend on WebGPU.
//!
//! Any of Show log, Report problem and Dismiss marks the previous session acknowledged. The
//! in-game text can be selected, and its Copy button copies it without closing the notice or
//! acknowledging the session.

#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

use std::sync::Arc;

use super::Shared;
use super::report::{redact, report_url};
use super::session::{PreviousOutcome, PreviousSession};

/// The notice text. `saved` says where the log is, with its preposition: see [`saved_phrase`].
pub fn notice_text(saved: &str) -> String {
    format!(
        "Time Fly didn't close normally last time. A log of that session is saved {saved}. \
         Please send it to the developer so the problem can be fixed. It contains game events and \
         your OS and graphics card, and no personal information."
    )
}

/// The previous session's record, at the top of the web's downloaded log. When the page died
/// before saving any log this is all there is: when it started, which build, and how far it got.
#[cfg(any(target_arch = "wasm32", test))]
fn session_summary(
    id: &str,
    record: Option<&super::session::SessionRecord>,
    has_log: bool,
) -> String {
    use super::session::SessionStatus;
    let Some(record) = record else {
        return format!("Session:  {id} (no record saved)\n");
    };
    let status = match record.status {
        SessionStatus::Running => "running when the page stopped (no clean exit or pagehide)",
        SessionStatus::Clean => "closed normally",
        SessionStatus::Crashed { panicked: true } => "crashed (panic)",
        SessionStatus::Crashed { panicked: false } => "crashed (render or exit error)",
    };
    let frame = if record.reached_first_frame {
        "yes"
    } else {
        "no (stopped during startup)"
    };
    let log = if has_log {
        "saved"
    } else {
        "none: the page stopped before the first save (at each startup stage, then every 2 s)"
    };
    format!(
        "Session:  {id}\nStarted:  {}\nBuild:    {}\nPlatform: {}\nStatus:   {status}\n\
         First frame: {frame}\nLog:      {log}\n",
        record.started_utc,
        record.build.summary(),
        record.platform.summary(),
    )
}

/// "at <path>" for a native log file, "in <place>" for the web's browser storage.
pub fn saved_phrase(location: &str, on_web: bool) -> String {
    if on_web {
        format!("in {location}")
    } else {
        format!("at {location}")
    }
}

/// Where the previous session's log is, as shown to the player (home directory as `~`).
pub(crate) fn log_display(previous: &PreviousSession) -> String {
    #[cfg(not(target_arch = "wasm32"))]
    {
        super::session::crash_log_path(&previous.dir, previous.has_crash_report)
            .display()
            .to_string()
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = previous;
        "your browser's storage for this site (Download log saves it as a file)".to_string()
    }
}

/// How the crash notice was shown, for the session log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeRoute {
    /// The previous session didn't crash (or its crash was acknowledged).
    None,
    /// The system dialog, answered before the `App` started.
    Dialog,
    /// Skipped the dialog (a probe is running, or it couldn't open); shown in game instead.
    InGame,
    /// The web HTML overlay.
    WebOverlay,
}

/// A notice still to show in game.
#[derive(Clone, Debug)]
pub struct PendingNotice {
    pub session_id: String,
    pub platform_summary: String,
    /// The text, with the log location redacted.
    pub text: String,
    #[cfg(not(target_arch = "wasm32"))]
    pub previous_dir: PathBuf,
    #[cfg(not(target_arch = "wasm32"))]
    pub log_path: PathBuf,
}

impl PendingNotice {
    fn new(shared: &Shared, previous: &PreviousSession) -> Self {
        let record = previous.record.as_ref();
        Self {
            session_id: record.map_or_else(|| "unknown".to_string(), |r| r.id.clone()),
            platform_summary: record.map_or_else(String::new, |r| r.platform.summary()),
            text: notice_text(&saved_phrase(
                &redact(&log_display(previous), &shared.home),
                cfg!(target_arch = "wasm32"),
            )),
            #[cfg(not(target_arch = "wasm32"))]
            previous_dir: previous.dir.clone(),
            #[cfg(not(target_arch = "wasm32"))]
            log_path: super::session::crash_log_path(&previous.dir, previous.has_crash_report),
        }
    }

    pub fn report_url(&self) -> String {
        report_url(&self.session_id, &self.platform_summary)
    }

    /// Marks the previous session's crash as answered. Problems go to [`Shared::problem`],
    /// which works before the log subscriber exists (the system dialog runs then).
    pub(crate) fn acknowledge(&self, shared: &Shared) {
        #[cfg(not(target_arch = "wasm32"))]
        let result = super::session::store::acknowledge(&self.previous_dir);
        #[cfg(target_arch = "wasm32")]
        let result = super::session::web::acknowledge(&self.session_id);
        if let Err(e) = result {
            shared.problem(format!(
                "could not mark the previous session acknowledged: {e}"
            ));
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn show_log(&self, shared: &Shared) {
        if let Err(e) = opener::reveal(&self.log_path) {
            shared.problem(format!("could not show the log: {e}"));
        }
    }
}

/// Prints the notice to stderr and shows the native startup dialog when available.
/// Returns the notice to show in game or on the web if it still needs to be displayed.
pub(crate) fn before_app(shared: &Arc<Shared>) -> (NoticeRoute, Option<PendingNotice>) {
    let Some(previous) = shared.findings.previous.as_ref() else {
        return (NoticeRoute::None, None);
    };
    let PreviousOutcome::Crashed { during_startup, .. } = previous.outcome else {
        return (NoticeRoute::None, None);
    };
    let pending = PendingNotice::new(shared, previous);
    shared.eprint(&pending.text);

    #[cfg(not(target_arch = "wasm32"))]
    {
        // Probes are for tests and manual checks; a blocking dialog would hang them.
        if during_startup
            && shared.args.diagnostics_probe.is_none()
            && show_dialog(shared, &pending)
        {
            return (NoticeRoute::Dialog, None);
        }
        (NoticeRoute::InGame, Some(pending))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = during_startup;
        (NoticeRoute::WebOverlay, Some(pending))
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) use web::show_web_notice;

/// The system dialog's buttons.
#[cfg(not(target_arch = "wasm32"))]
const SHOW_LOG: &str = "Show log";
#[cfg(not(target_arch = "wasm32"))]
const NOT_NOW: &str = "Not now";

/// The system dialog. Returns whether the player answered it; `false` means it couldn't open
/// and the in-game notice should be shown instead.
#[cfg(not(target_arch = "wasm32"))]
fn show_dialog(shared: &Shared, pending: &PendingNotice) -> bool {
    use rfd::{MessageButtons, MessageDialog, MessageLevel};
    let result = MessageDialog::new()
        .set_level(MessageLevel::Warning)
        .set_title("Time Fly")
        .set_description(&pending.text)
        .set_buttons(MessageButtons::OkCancelCustom(
            SHOW_LOG.into(),
            NOT_NOW.into(),
        ))
        .show();
    match dialog_answer(&result, cfg!(target_os = "linux")) {
        DialogAnswer::ShowLog => {
            pending.show_log(shared);
            pending.acknowledge(shared);
            true
        }
        DialogAnswer::Unanswered => false,
        DialogAnswer::Dismissed => {
            pending.acknowledge(shared);
            true
        }
    }
}

/// What the player did with the system dialog.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, PartialEq)]
enum DialogAnswer {
    ShowLog,
    Dismissed,
    /// It couldn't open: show the in-game notice instead.
    Unanswered,
}

/// The answer the dialog's `result` gives. On Linux (`linux`) without a portal the dialog can
/// fail and report `Cancel`; that falls through to the in-game notice.
#[cfg(not(target_arch = "wasm32"))]
fn dialog_answer(result: &rfd::MessageDialogResult, linux: bool) -> DialogAnswer {
    use rfd::MessageDialogResult;
    match result {
        MessageDialogResult::Custom(label) if label == SHOW_LOG => DialogAnswer::ShowLog,
        MessageDialogResult::Cancel if linux => DialogAnswer::Unanswered,
        _ => DialogAnswer::Dismissed,
    }
}

pub(crate) fn open_report_page(shared: &Shared, url: &str) {
    #[cfg(not(target_arch = "wasm32"))]
    let result = opener::open(url).map_err(|e| e.to_string());
    #[cfg(target_arch = "wasm32")]
    let result = web_sys::window()
        .ok_or_else(|| "no window".to_string())
        .and_then(|w| {
            w.open_with_url_and_target(url, "_blank")
                .map_err(|_| "blocked".to_string())
        })
        .map(|_| ());
    if let Err(e) = result {
        shared.problem(format!("could not open the report page: {e}"));
    }
}

/// Web: an HTML panel with `text` and no buttons, for a message instead of the game.
#[cfg(target_arch = "wasm32")]
pub(crate) fn show_message(shared: &Shared, text: &str) {
    if web::message(text).is_none() {
        shared.problem("could not show the message overlay".to_string());
    }
}

/// The HTML overlay, built with `web-sys`.
#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;
    use web_sys::{Document, Element, HtmlElement};

    use std::sync::Arc;

    use super::super::Shared;
    use super::super::session::web::{crash_key, get, log_key, read_record};
    use super::{PendingNotice, open_report_page};

    const OVERLAY_STYLE: &str = "position:fixed;inset:0;z-index:2147483647;display:flex;align-items:center;\
        justify-content:center;background:rgba(0,0,0,0.55);font:15px/1.45 system-ui,sans-serif";
    const PANEL_STYLE: &str = "max-width:560px;margin:16px;padding:20px;border-radius:8px;background:#1f1f24;color:#ebebeb";
    const ROW_STYLE: &str =
        "display:flex;gap:10px;justify-content:flex-end;margin-top:16px;flex-wrap:wrap";
    const BUTTON_STYLE: &str = "padding:8px 14px;border:0;border-radius:6px;background:#3d3d47;color:#ebebeb;\
        font:inherit;cursor:pointer;touch-action:manipulation";

    fn element(document: &Document, tag: &str, style: &str) -> Option<Element> {
        let element = document.create_element(tag).ok()?;
        element.set_attribute("style", style).ok()?;
        Some(element)
    }

    /// The previous session's log (and crash report), for **Download log**.
    fn log_text(id: &str) -> Result<String, super::super::session::SessionError> {
        let record = read_record(id)?;
        let log = get(&log_key(id))?;
        let mut text = String::new();
        if let Some(report) = get(&crash_key(id))? {
            text.push_str(&report);
            text.push_str("\n\n");
        }
        text.push_str(&super::session_summary(id, record.as_ref(), log.is_some()));
        text.push_str("\n--- session log ---\n");
        text.push_str(log.as_deref().unwrap_or(NO_LOG));
        Ok(text)
    }

    const NO_LOG: &str = "(no log saved)";

    fn download(document: &Document, filename: &str, text: &str) -> Option<()> {
        let parts = js_sys::Array::of1(&text.into());
        let options = web_sys::BlobPropertyBag::new();
        options.set_type("text/plain");
        let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options).ok()?;
        let url = web_sys::Url::create_object_url_with_blob(&blob).ok()?;
        let anchor: web_sys::HtmlAnchorElement =
            document.create_element("a").ok()?.dyn_into().ok()?;
        anchor.set_href(&url);
        anchor.set_download(filename);
        anchor.click();
        Some(())
    }

    fn button(
        document: &Document,
        label: &str,
        on_click: impl FnMut() + 'static,
    ) -> Option<Element> {
        let button = element(document, "button", BUTTON_STYLE)?;
        button.set_text_content(Some(label));
        let callback = Closure::<dyn FnMut()>::new(on_click);
        button
            .dyn_ref::<HtmlElement>()?
            .set_onclick(Some(callback.as_ref().unchecked_ref()));
        callback.forget();
        Some(button)
    }

    /// Keep the page free to handle taps until the notice is dismissed. If the overlay cannot
    /// be shown, let startup proceed without waiting for an action the player cannot take.
    pub(crate) fn show_web_notice(
        shared: Arc<Shared>,
        pending: PendingNotice,
        on_dismiss: impl FnOnce() + 'static,
    ) {
        let Some((overlay, dismiss)) = build(&shared, &pending) else {
            shared.problem("could not show the crash notice overlay".to_string());
            on_dismiss();
            return;
        };
        let button = dismiss.clone();
        let callback = Closure::once_into_js(move || {
            button.set_onclick(None);
            overlay.remove();
            pending.acknowledge(&shared);
            on_dismiss();
        });
        dismiss.set_onclick(Some(callback.unchecked_ref()));
    }

    /// A panel with `text` only.
    pub(super) fn message(text: &str) -> Option<()> {
        let document = web_sys::window()?.document()?;
        let overlay = element(&document, "div", OVERLAY_STYLE)?;
        let panel = element(&document, "div", PANEL_STYLE)?;
        let paragraph = element(&document, "p", "margin:0")?;
        paragraph.set_text_content(Some(text));
        panel.append_child(&paragraph).ok()?;
        overlay.append_child(&panel).ok()?;
        document.body()?.append_child(&overlay).ok()?;
        Some(())
    }

    fn build(shared: &Arc<Shared>, pending: &PendingNotice) -> Option<(Element, HtmlElement)> {
        let document = web_sys::window()?.document()?;
        let overlay = element(&document, "div", OVERLAY_STYLE)?;
        let panel = element(&document, "div", PANEL_STYLE)?;
        let text = element(&document, "p", "margin:0")?;
        text.set_text_content(Some(&pending.text));
        let row = element(&document, "div", ROW_STYLE)?;

        let (p, sh) = (pending.clone(), shared.clone());
        let doc = document.clone();
        let download_log = button(&document, "Download log", move || {
            p.acknowledge(&sh);
            let name = format!("timefly-{}.log", p.session_id);
            let text = match log_text(&p.session_id) {
                Ok(text) => text,
                Err(e) => return sh.problem(e.to_string()),
            };
            if download(&doc, &name, &text).is_none() {
                sh.problem("could not download the log".to_string());
            }
        })?;
        let (p, sh) = (pending.clone(), shared.clone());
        let report = button(&document, "Report problem", move || {
            p.acknowledge(&sh);
            open_report_page(&sh, &p.report_url());
        })?;
        let dismiss: HtmlElement = element(&document, "button", BUTTON_STYLE)?
            .dyn_into()
            .ok()?;
        dismiss.set_text_content(Some("Dismiss"));
        for b in [&download_log, &report, dismiss.as_ref()] {
            row.append_child(b).ok()?;
        }

        panel.append_child(&text).ok()?;
        panel.append_child(&row).ok()?;
        overlay.append_child(&panel).ok()?;
        document.body()?.append_child(&overlay).ok()?;
        Some((overlay, dismiss))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_dialogs_buttons_show_the_log_dismiss_or_fall_back_on_linux() {
        use rfd::MessageDialogResult as R;
        let show = R::Custom(SHOW_LOG.into());
        assert_eq!(dialog_answer(&show, false), DialogAnswer::ShowLog);
        assert_eq!(
            dialog_answer(&R::Custom(NOT_NOW.into()), false),
            DialogAnswer::Dismissed
        );
        assert_eq!(dialog_answer(&R::Cancel, true), DialogAnswer::Unanswered);
        assert_eq!(dialog_answer(&R::Cancel, false), DialogAnswer::Dismissed);
        assert_eq!(dialog_answer(&R::Ok, true), DialogAnswer::Dismissed);
    }

    #[test]
    fn a_session_without_a_log_still_says_when_and_how_far_it_got() {
        use super::super::session::{BuildInfo, PlatformInfo, SessionRecord, SessionStatus};
        let record = SessionRecord {
            id: "48cfe58d".into(),
            started_utc: "2026-12-12T18:05:00Z".into(),
            build: BuildInfo::current(),
            platform: PlatformInfo::current(),
            status: SessionStatus::Running,
            reached_first_frame: false,
            acknowledged: false,
        };
        let text = session_summary("48cfe58d", Some(&record), false);
        assert!(text.contains("Started:  2026-12-12T18:05:00Z"), "{text}");
        assert!(text.contains(&BuildInfo::current().summary()), "{text}");
        assert!(text.contains("running when the page stopped"), "{text}");
        assert!(text.contains("First frame: no"), "{text}");
        assert!(text.contains("Log:      none"), "{text}");

        let missing = session_summary("48cfe58d", None, false);
        assert_eq!(missing, "Session:  48cfe58d (no record saved)\n");
    }

    #[test]
    fn web_notice_says_in_browser_storage() {
        let text = notice_text(&saved_phrase("your browser's storage for this site", true));
        assert!(
            text.contains(
                "A log of that session is saved in your browser's storage for this site. Please"
            ),
            "{text}"
        );
    }

    #[test]
    fn notice_text_is_the_spec_text() {
        assert_eq!(
            notice_text(&saved_phrase("~/Library/Logs/Time Fly/x/crash.txt", false)),
            "Time Fly didn't close normally last time. A log of that session is saved at \
             ~/Library/Logs/Time Fly/x/crash.txt. Please send it to the developer so the problem can \
             be fixed. It contains game events and your OS and graphics card, and no personal information."
        );
    }
}
