//! Crash reports, redaction and the report-page URL.

#[cfg(not(target_arch = "wasm32"))]
use std::backtrace::Backtrace;
use std::cell::Cell;
use std::io::{self, Write};
use std::panic::PanicHookInfo;
use std::sync::Arc;

use bevy::log::tracing_subscriber::fmt::MakeWriter;

use super::session::{BuildInfo, PlatformInfo, SessionStatus};
use super::{DiagnosticsContext, HOOK_LOCK_WAIT, Shared, recorder, try_lock_for};

/// The issue form for crash reports. `<session-id>` is replaced by [`report_url`].
pub const REPORT_URL: &str = "https://github.com/adsouza/time-fly/issues/new?template=crash_report.yml&title=Crash%20report%20<session-id>";

/// The parts of a panic that go into a report.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PanicSummary {
    pub message: String,
    pub location: Option<String>,
    pub thread: Option<String>,
    pub backtrace: String,
}

/// `crash.txt`: message, location, backtrace, build, last known game state and recent events.
pub fn format_crash_report(
    panic: &PanicSummary,
    build: &BuildInfo,
    platform: &PlatformInfo,
    context: &DiagnosticsContext,
    recent: &[String],
) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    let none = || "unknown".to_string();
    // Writing to a String cannot fail.
    let _ = writeln!(out, "Time Fly crash report");
    let _ = writeln!(out);
    let _ = writeln!(out, "Panic:    {}", panic.message);
    let _ = writeln!(
        out,
        "Location: {}",
        panic.location.clone().unwrap_or_else(none)
    );
    let _ = writeln!(
        out,
        "Thread:   {}",
        panic.thread.clone().unwrap_or_else(none)
    );
    let _ = writeln!(out, "Build:    {}", build.summary());
    let _ = writeln!(out, "Platform: {}", platform.summary());
    let _ = writeln!(out);
    let _ = writeln!(out, "Last known state:");
    for line in context.describe() {
        let _ = writeln!(out, "  {line}");
    }
    let _ = writeln!(out);
    let _ = writeln!(out, "Backtrace:");
    let _ = writeln!(out, "{}", panic.backtrace.trim_end());
    let _ = writeln!(out);
    let _ = writeln!(out, "Recent events ({}):", recent.len());
    for event in recent {
        let _ = writeln!(out, "{event}");
    }
    out
}

/// The forms of the home directory to hide from logs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Home {
    forms: Vec<String>,
}

impl Home {
    /// `raw` as the environment gives it, `canonical` as the file system resolves it.
    pub fn new(raw: &str, canonical: Option<&str>) -> Self {
        let mut forms = Vec::new();
        for form in [Some(raw), canonical].into_iter().flatten() {
            let trimmed = form.trim_end_matches(['/', '\\']);
            // An empty or root home would redact every absolute path.
            if trimmed.is_empty() || trimmed.ends_with(':') {
                continue;
            }
            forms.push(trimmed.to_string());
            // Windows paths also appear with forward slashes.
            if trimmed.contains('\\') {
                forms.push(trimmed.replace('\\', "/"));
            }
        }
        forms.sort_by_key(|f| std::cmp::Reverse(f.len()));
        forms.dedup();
        Self { forms }
    }
}

/// Writes each buffer with the home directory replaced by `~`. Log layers hand it one formatted
/// event per write, so a path is never split across buffers.
pub struct RedactingWriter<W> {
    inner: W,
    home: Home,
}

impl<W> RedactingWriter<W> {
    pub fn new(inner: W, home: Home) -> Self {
        Self { inner, home }
    }
}

impl<W: Write> Write for RedactingWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.inner
            .write_all(redact(&String::from_utf8_lossy(buf), &self.home).as_bytes())?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

/// The console log writer: stderr through [`RedactingWriter`].
pub struct RedactingStderr(pub Home);

impl<'a> MakeWriter<'a> for RedactingStderr {
    type Writer = RedactingWriter<io::Stderr>;

    fn make_writer(&'a self) -> Self::Writer {
        RedactingWriter::new(io::stderr(), self.0.clone())
    }
}

/// Replaces the home directory with `~`.
pub fn redact(text: &str, home: &Home) -> String {
    let mut text = text.to_string();
    for form in &home.forms {
        text = replace_path_prefix(&text, form);
    }
    text
}

/// Replaces `form` with `~` where it is a whole path component: `/Users/ann/x` and
/// `/Users/ann` match `/Users/ann`, `/Users/anna` does not.
fn replace_path_prefix(text: &str, form: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(form) {
        let after = &rest[at + form.len()..];
        let continues_name = after
            .chars()
            .next()
            .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '-');
        out.push_str(&rest[..at]);
        out.push_str(if continues_name { form } else { "~" });
        rest = after;
    }
    out.push_str(rest);
    out
}

/// The crash-report form for one session, with the title, session ID and platform filled in.
pub fn report_url(session_id: &str, platform_summary: &str) -> String {
    let id = percent_encode(session_id);
    format!(
        "{}&session_id={id}&platform={}",
        REPORT_URL.replace("<session-id>", &id),
        percent_encode(platform_summary)
    )
}

/// Percent-encodes everything except RFC 3986 unreserved characters.
pub fn percent_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Short user-facing notice shown on the web when the game panics while running.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn panic_notice_text(panic: &PanicSummary, home: &Home) -> String {
    let first_line = panic
        .message
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("unexpected error");
    let summary = redact(first_line, home);
    let where_at = panic
        .location
        .as_deref()
        .map(|loc| format!(" ({})", redact(loc, home)))
        .unwrap_or_default();
    format!(
        "Time Fly stopped unexpectedly: {summary}{where_at}. \
         A log of this session is saved in your browser's storage. \
         Use Download log to save it, or Dismiss to reload the page."
    )
}

#[cfg(target_arch = "wasm32")]
fn show_web_panic_notice(
    shared: &Arc<Shared>,
    id: String,
    platform: &PlatformInfo,
    panic: &PanicSummary,
) {
    if super::session::web::mark_stopped() {
        return;
    }
    crate::web_startup::fail_startup();
    let notice = super::PendingNotice {
        session_id: id,
        platform_summary: platform.summary(),
        text: panic_notice_text(panic, &shared.home),
    };
    super::notice::show_web_notice(Arc::clone(shared), notice, || {
        if let Some(window) = web_sys::window() {
            let _ = window.location().reload();
        }
    });
}

/// Installs the panic hook: it writes the crash report synchronously, marks the session
/// crashed, shows the web crash notice overlay on wasm, then calls the previous hook (and, on
/// the web, `console_error_panic_hook`).
pub(crate) fn install_panic_hook(shared: Arc<Shared>) {
    thread_local! {
        static IN_HOOK: Cell<bool> = const { Cell::new(false) };
    }
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        // A panic inside the hook must not recurse into it.
        if !IN_HOOK.with(|f| f.replace(true)) {
            record_panic(&shared, info);
            IN_HOOK.with(|f| f.set(false));
        }
        previous(info);
        #[cfg(target_arch = "wasm32")]
        console_error_panic_hook::hook(info);
    }));
}

/// Cleans a browser `Error.stack` string for `crash.txt`: drops a bare leading `Error` header
/// line (V8) while keeping engine frame lines (Safari/Firefox/Chrome) intact, falling back to
/// `"unavailable"` when empty.
#[cfg(any(target_arch = "wasm32", test))]
fn normalize_web_stack(raw: Option<&str>) -> String {
    let Some(raw) = raw else {
        return "unavailable".to_string();
    };
    let trimmed = raw.trim_end();
    let body = match trimmed.split_once('\n') {
        Some((first, rest)) if matches!(first.trim(), "Error" | "Error:") => rest,
        None if matches!(trimmed.trim(), "" | "Error" | "Error:") => "",
        _ => trimmed,
    };
    if body.trim().is_empty() {
        "unavailable".to_string()
    } else {
        body.to_string()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn capture_backtrace() -> String {
    Backtrace::force_capture().to_string()
}

#[cfg(target_arch = "wasm32")]
fn capture_backtrace() -> String {
    // V8 defaults `Error.stackTraceLimit` to 10, which the panic hook's own frames mostly
    // consume; Safari defaults to 100 and Firefox leaves it undefined. Temporarily raise a
    // lower numeric limit so the Wasm caller frames above `record_panic` are included.
    const MIN_STACK_FRAMES: f64 = 64.0;
    let previous = js_sys::Error::stack_trace_limit();
    let bumped = previous.as_f64().is_some_and(|n| n < MIN_STACK_FRAMES);
    if bumped {
        js_sys::Error::set_stack_trace_limit(&wasm_bindgen::JsValue::from_f64(MIN_STACK_FRAMES));
    }
    let error = js_sys::Error::new("");
    if bumped {
        js_sys::Error::set_stack_trace_limit(&previous);
    }
    let raw = js_sys::Reflect::get(&error, &wasm_bindgen::JsValue::from_str("stack"))
        .ok()
        .and_then(|value| value.as_string());
    normalize_web_stack(raw.as_deref())
}

fn record_panic(shared: &Arc<Shared>, info: &PanicHookInfo<'_>) {
    let panic = PanicSummary {
        message: info
            .payload_as_str()
            .unwrap_or("(non-string panic payload)")
            .to_string(),
        location: info.location().map(ToString::to_string),
        thread: std::thread::current().name().map(str::to_string),
        backtrace: capture_backtrace(),
    };
    // Never block on a lock the panicking thread may hold: wait briefly for other threads,
    // then fall back to what is available.
    let context = try_lock_for(&shared.context, HOOK_LOCK_WAIT)
        .map(|c| c.clone())
        .unwrap_or_default();
    let recent = if recorder::in_recorder() {
        vec!["(flight recorder unavailable: the panic happened while recording)".to_string()]
    } else {
        try_lock_for(&shared.recorder, HOOK_LOCK_WAIT).map_or_else(
            || vec!["(flight recorder unavailable: locked)".to_string()],
            |r| r.snapshot(),
        )
    };
    let (build, platform, id) = try_lock_for(&shared.record, HOOK_LOCK_WAIT).map_or_else(
        || {
            (
                BuildInfo::current(),
                PlatformInfo::current(),
                "unavailable".to_string(),
            )
        },
        |r| (r.build.clone(), r.platform.clone(), r.id.clone()),
    );
    let report = redact(
        &format_crash_report(&panic, &build, &platform, &context, &recent),
        &shared.home,
    );

    #[cfg(not(target_arch = "wasm32"))]
    if let Some(dir) = shared.session_dir() {
        match super::session::store::write_crash_report(dir, &report) {
            Ok(path) => shared.eprint(&format!(
                "Time Fly crashed. A crash report is saved at {}",
                path.display()
            )),
            Err(e) => shared.eprint(&format!(
                "Time Fly crashed, and the crash report could not be saved: {e}"
            )),
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        use super::session::web;
        // Keep the first report.
        let key = web::crash_key(&id);
        let saved = web::get(&key).and_then(|existing| match existing {
            None => web::set(&key, &report),
            Some(_) => Ok(()),
        });
        if let Err(e) = saved {
            shared.eprint(&format!(
                "Time Fly crashed, and the report could not be saved: {e}"
            ));
        }
    }

    if let Err(e) =
        shared.try_update_record(|r| r.status = SessionStatus::Crashed { panicked: true })
    {
        shared.eprint(&format!(
            "Time Fly: could not mark the session crashed: {e}"
        ));
    }
    if !recorder::in_recorder() {
        bevy::log::error!(
            session = %id,
            location = panic.location.as_deref().unwrap_or("unknown"),
            "panic: {}",
            panic.message
        );
    }
    #[cfg(target_arch = "wasm32")]
    {
        if let Err(e) = super::session::web::save_log(shared) {
            shared.eprint(&format!(
                "Time Fly crashed, and the log could not be saved: {e}"
            ));
        }
        show_web_panic_notice(shared, id, &platform, &panic);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_unix_home() {
        let home = Home::new("/Users/ann", None);
        assert_eq!(
            redact(
                "opened /Users/ann/Library/Logs/Time Fly/x and /Users/ann",
                &home
            ),
            "opened ~/Library/Logs/Time Fly/x and ~"
        );
    }

    #[test]
    fn redacts_canonical_form_too() {
        let home = Home::new("/home/ann", Some("/data/home/ann"));
        assert_eq!(
            redact("a /home/ann/x b /data/home/ann/y", &home),
            "a ~/x b ~/y"
        );
    }

    #[test]
    fn redacts_windows_home() {
        let home = Home::new(r"C:\Users\Ann", Some(r"\\?\C:\Users\Ann"));
        assert_eq!(
            redact(
                r"log at C:\Users\Ann\AppData\Local\Time Fly\logs and \\?\C:\Users\Ann\x and C:/Users/Ann/y",
                &home
            ),
            r"log at ~\AppData\Local\Time Fly\logs and ~\x and ~/y"
        );
    }

    #[test]
    fn leaves_other_text_unchanged() {
        let home = Home::new("/Users/ann", None);
        for text in ["nothing here", "/Users/anna/file", "/Users/bob/x", ""] {
            assert_eq!(redact(text, &home), text);
        }
    }

    #[test]
    fn trailing_separator_and_root_home() {
        assert_eq!(
            redact("/Users/ann/x", &Home::new("/Users/ann/", None)),
            "~/x"
        );
        // A root or empty home must not redact every path.
        assert_eq!(redact("/etc/hosts", &Home::new("/", None)), "/etc/hosts");
        assert_eq!(redact("/etc/hosts", &Home::new("", None)), "/etc/hosts");
    }

    #[test]
    fn crash_report_contents() {
        let panic = PanicSummary {
            message: "index out of bounds".into(),
            location: Some("crates/timefly/src/globe.rs:42:7".into()),
            thread: Some("main".into()),
            backtrace: "   0: timefly::globe::draw".into(),
        };
        let build = BuildInfo {
            version: "0.1.0".into(),
            git_sha: "abc1234".into(),
            profile: "release".into(),
            target: "aarch64-apple-darwin".into(),
            features: vec!["system-spans".into()],
        };
        let platform = PlatformInfo {
            os: "macos".into(),
            arch: "aarch64".into(),
            adapter: Some("Apple M2 Pro".into()),
            backend: Some("Metal".into()),
        };
        let context = DiagnosticsContext {
            game_age_years: Some(66_000_000.0),
            load_state: Some("Ready".into()),
            window_size: Some((1280, 720)),
            ..Default::default()
        };
        let recent = vec![
            "[   1.000s] DEBUG timefly: step one".to_string(),
            "[   2.000s]  INFO timefly: step two".to_string(),
        ];
        let report = format_crash_report(&panic, &build, &platform, &context, &recent);
        for needle in [
            "index out of bounds",
            "crates/timefly/src/globe.rs:42:7",
            "main",
            "timefly::globe::draw",
            "0.1.0",
            "abc1234",
            "release",
            "aarch64-apple-darwin",
            "system-spans",
            "Apple M2 Pro",
            "Metal",
            "66000000",
            "Ready",
            "1280x720",
            "step one",
            "step two",
        ] {
            assert!(report.contains(needle), "missing {needle:?} in:\n{report}");
        }
        assert!(report.find("step one") < report.find("step two"));
    }

    #[test]
    fn report_url_encodes_values() {
        let url = report_url("0123abcd", "macos aarch64 (Apple M2 Pro, Metal)");
        assert_eq!(
            url,
            "https://github.com/adsouza/time-fly/issues/new?template=crash_report.yml\
             &title=Crash%20report%200123abcd&session_id=0123abcd\
             &platform=macos%20aarch64%20%28Apple%20M2%20Pro%2C%20Metal%29"
        );
        let odd = report_url("a b&c", "x");
        assert!(
            odd.contains("title=Crash%20report%20a%20b%26c&session_id=a%20b%26c&platform=x"),
            "{odd}"
        );
    }

    #[test]
    fn percent_encoding() {
        assert_eq!(percent_encode("AZaz09-._~"), "AZaz09-._~");
        assert_eq!(percent_encode("a b(c)/é"), "a%20b%28c%29%2F%C3%A9");
    }

    #[test]
    fn panic_notice_uses_first_line_and_redacts_home() {
        let panic = PanicSummary {
            message:
                "\n  Requested resource does not exist in the `World`.\nDid you forget to add it?\n"
                    .into(),
            location: Some("/Users/ann/src/bevy_ecs/src/world/mod.rs:3922:24".into()),
            ..Default::default()
        };
        let home = Home::new("/Users/ann", None);
        let text = panic_notice_text(&panic, &home);
        assert!(
            text.contains("Requested resource does not exist in the `World`."),
            "{text}"
        );
        assert!(
            text.contains("(~/src/bevy_ecs/src/world/mod.rs:3922:24)"),
            "{text}"
        );
        assert!(text.contains("Download log"), "{text}");
        assert!(text.contains("Dismiss"), "{text}");
        assert!(!text.contains("Did you forget"), "{text}");
        assert!(!text.contains("/Users/ann"), "{text}");
    }

    #[test]
    fn panic_notice_handles_empty_message_and_missing_location() {
        let panic = PanicSummary {
            message: "   \n\t  ".into(),
            location: None,
            ..Default::default()
        };
        let text = panic_notice_text(&panic, &Home::new("/Users/ann", None));
        assert!(
            text.contains("Time Fly stopped unexpectedly: unexpected error."),
            "{text}"
        );
        assert!(!text.contains("()"), "{text}");
    }

    #[test]
    fn web_stack_keeps_safari_and_strips_v8_error_header() {
        let v8 = "Error\n    at wasm://wasm/timefly.wasm:wasm-function[70881]:0x1234\n    at wasm://wasm/timefly.wasm:wasm-function[4247]:0x5678\n";
        assert_eq!(
            normalize_web_stack(Some(v8)),
            "    at wasm://wasm/timefly.wasm:wasm-function[70881]:0x1234\n    at wasm://wasm/timefly.wasm:wasm-function[4247]:0x5678"
        );

        let v8_colon = "Error:\r\n    at foo (https://tf.adsouza.net/timefly.js:10:2)\r\n";
        assert_eq!(
            normalize_web_stack(Some(v8_colon)),
            "    at foo (https://tf.adsouza.net/timefly.js:10:2)"
        );

        let safari = "<?>.wasm-function[70881]@[wasm code]\n<?>.wasm-function[4247]@[wasm code]\n";
        assert_eq!(
            normalize_web_stack(Some(safari)),
            "<?>.wasm-function[70881]@[wasm code]\n<?>.wasm-function[4247]@[wasm code]"
        );
    }

    #[test]
    fn web_stack_falls_back_when_empty_or_missing() {
        for raw in [
            None,
            Some(""),
            Some("   \n"),
            Some("Error"),
            Some("Error:\n  "),
        ] {
            assert_eq!(normalize_web_stack(raw), "unavailable", "{raw:?}");
        }
    }
}
