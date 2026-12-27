//! The flight recorder: an in-memory ring of the most recent detailed events (spec §20).
//!
//! [`Recorder`] is the pure ring. [`RecorderLayer`] is the tracing layer that fills it and, on
//! native, copies it into the session log at the first error.

use std::cell::Cell;
use std::collections::VecDeque;
use std::fmt::{self, Write as _};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bevy::log::tracing::field::{Field, Visit};
use bevy::log::tracing::span::{Attributes, Id};
use bevy::log::tracing::{Event, Level, Subscriber};
use bevy::log::tracing_subscriber::Layer;
use bevy::log::tracing_subscriber::layer::Context;
use bevy::platform::time::Instant;

use super::{Shared, lock};

/// At most this many events are kept.
pub const MAX_EVENTS: usize = 4096;
/// At most this many bytes of event text are kept.
pub const MAX_BYTES: usize = 2 * 1024 * 1024;

/// A ring of formatted events, capped by count and by bytes, dropping the oldest first.
#[derive(Clone, Debug)]
pub struct Recorder {
    events: VecDeque<String>,
    bytes: usize,
    /// Events ever added, the dropped ones included.
    added: u64,
    max_events: usize,
    max_bytes: usize,
}

impl Default for Recorder {
    fn default() -> Self {
        Self::with_caps(MAX_EVENTS, MAX_BYTES)
    }
}

impl Recorder {
    pub fn with_caps(max_events: usize, max_bytes: usize) -> Self {
        Self {
            events: VecDeque::new(),
            bytes: 0,
            added: 0,
            max_events: max_events.max(1),
            max_bytes: max_bytes.max(1),
        }
    }

    /// Adds an event. An event longer than the byte cap is cut to fit.
    pub fn push(&mut self, mut event: String) {
        if event.len() > self.max_bytes {
            let mut cut = self.max_bytes;
            while !event.is_char_boundary(cut) {
                cut -= 1;
            }
            event.truncate(cut);
        }
        while !self.events.is_empty()
            && (self.events.len() >= self.max_events || self.bytes + event.len() > self.max_bytes)
        {
            if let Some(old) = self.events.pop_front() {
                self.bytes -= old.len();
            }
        }
        self.bytes += event.len();
        self.added += 1;
        self.events.push_back(event);
    }

    /// The events, oldest first.
    pub fn snapshot(&self) -> Vec<String> {
        self.events.iter().cloned().collect()
    }

    /// Events ever added, the dropped ones included.
    pub fn added(&self) -> u64 {
        self.added
    }

    /// The events still held that were added after the first `seen`, oldest first.
    pub fn since(&self, seen: u64) -> Vec<String> {
        let new = usize::try_from(self.added.saturating_sub(seen)).unwrap_or(usize::MAX);
        let skip = self.events.len().saturating_sub(new);
        self.events.iter().skip(skip).cloned().collect()
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Bytes of event text held.
    pub fn bytes(&self) -> usize {
        self.bytes
    }
}

/// Marker written before the recorder's new events in the session log.
pub const CONTEXT_MARKER: &str = "--- context before error ---";
/// After the first error, the recorder's new events are copied to the session log at most this often.
const DUMP_INTERVAL: Duration = Duration::from_secs(60);

thread_local! {
    static IN_RECORDER: Cell<bool> = const { Cell::new(false) };
}

/// Whether this thread is inside the recorder layer (holding the recorder lock). The panic hook
/// checks it so a panic there can't deadlock on the lock.
pub(crate) fn in_recorder() -> bool {
    IN_RECORDER.with(Cell::get)
}

/// One recorder line: `[  12.345s] DEBUG target: message key=value`.
pub fn format_line(
    elapsed: Duration,
    level: &Level,
    target: &str,
    message: &str,
    fields: &str,
) -> String {
    format!(
        "[{:>9.3}s] {:>5} {target}: {message}{fields}",
        elapsed.as_secs_f64(),
        level.as_str()
    )
}

#[derive(Default)]
struct FieldText {
    message: String,
    fields: String,
}

impl Visit for FieldText {
    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "message" {
            self.message.push_str(value);
        } else {
            let _ = write!(self.fields, " {}={value}", field.name());
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        if field.name() == "message" {
            let _ = write!(self.message, "{value:?}");
        } else {
            let _ = write!(self.fields, " {}={value:?}", field.name());
        }
    }
}

/// Fills the [`Recorder`] and, on native, copies it into the session log at the first error,
/// then at most once a minute the events that came since the last copy.
pub(crate) struct RecorderLayer {
    shared: Arc<Shared>,
    last_dump: Mutex<Option<Dump>>,
}

/// A copy of the recorder into the session log.
#[derive(Clone, Copy)]
struct Dump {
    at: Instant,
    /// [`Recorder::added`] at the copy.
    added: u64,
}

impl RecorderLayer {
    pub fn new(shared: Arc<Shared>) -> Self {
        Self {
            shared,
            last_dump: Mutex::new(None),
        }
    }

    /// The events to copy into the session log now: those the last copy didn't have, or `None`
    /// while it is too recent.
    fn take_dump(&self, recorder: &Recorder) -> Option<Vec<String>> {
        let mut last = lock(&self.last_dump);
        if last.is_some_and(|dump| dump.at.elapsed() < DUMP_INTERVAL) {
            return None;
        }
        let seen = last.map_or(0, |dump| dump.added);
        *last = Some(Dump {
            at: Instant::now(),
            added: recorder.added(),
        });
        Some(recorder.since(seen))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn dump(&self, events: &[String]) {
        use std::io::Write as _;
        const CONTEXT_END: &str = "--- end of context ---";
        let Some(mut writer) = self.shared.log_writer.clone() else {
            return;
        };
        let mut text = format!("{CONTEXT_MARKER}\n");
        for event in events {
            text.push_str(event);
            text.push('\n');
        }
        text.push_str(CONTEXT_END);
        text.push('\n');
        let _ = writer.write_all(text.as_bytes());
    }

    #[cfg(target_arch = "wasm32")]
    fn dump(&self, _events: &[String]) {
        // The web saves the whole recorder to localStorage instead.
        // Not `warn!`: this runs inside a log layer.
        if let Err(e) = super::session::web::save_log(&self.shared) {
            self.shared
                .eprint(&format!("Time Fly: could not save the log: {e}"));
        }
    }

    fn record_line(&self, line: String, is_error: bool) {
        IN_RECORDER.with(|f| f.set(true));
        let dump = {
            let mut recorder = lock(&self.shared.recorder);
            recorder.push(line);
            is_error.then(|| self.take_dump(&recorder)).flatten()
        };
        IN_RECORDER.with(|f| f.set(false));
        if let Some(events) = dump {
            self.dump(&events);
        }
    }
}

impl<S: Subscriber> Layer<S> for RecorderLayer {
    fn on_new_span(&self, attrs: &Attributes<'_>, _id: &Id, _ctx: Context<'_, S>) {
        // A plugin can fail before it emits any event. Keep just its setup
        // marker, never the per-frame spans that would crowd out the log.
        let meta = attrs.metadata();
        if meta.name().ends_with("::build")
            && (meta.target().starts_with("timefly::") || meta.target().starts_with("timefly_"))
        {
            self.record_line(
                format_line(
                    self.shared.started.elapsed(),
                    meta.level(),
                    meta.target(),
                    meta.name(),
                    "",
                ),
                false,
            );
        }
    }

    fn on_event(&self, event: &Event<'_>, _ctx: Context<'_, S>) {
        let meta = event.metadata();
        let mut text = FieldText::default();
        event.record(&mut text);
        let line = format_line(
            self.shared.started.elapsed(),
            meta.level(),
            meta.target(),
            &text.message,
            &text.fields,
        );
        self.record_line(line, *meta.level() == Level::ERROR);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn architecture_recorder_keeps_plugin_setup_but_skips_frame_spans() {
        use bevy::log::tracing_subscriber::{Registry, prelude::*};
        let shared = crate::diagnostics::tests::test_shared();
        let subscriber = Registry::default().with(RecorderLayer::new(shared.clone()));
        tracing::subscriber::with_default(subscriber, || {
            let mut app = bevy::prelude::App::new();
            app.add_plugins(crate::time::TimePlugin);
            let _span = tracing::debug_span!("draw_frame").entered();
        });
        let lines = lock(&shared.recorder).snapshot();
        assert_eq!(
            lines
                .iter()
                .filter(|s| s.contains("TimePlugin::build"))
                .count(),
            1
        );
        assert!(!lines.iter().any(|s| s.contains("draw_frame")));
    }

    #[test]
    fn a_later_copy_holds_only_the_events_since_the_last() {
        let layer = RecorderLayer::new(crate::diagnostics::tests::test_shared());
        let mut r = Recorder::with_caps(4, MAX_BYTES);
        r.push("a".into());
        r.push("b".into());
        assert_eq!(layer.take_dump(&r), Some(vec!["a".into(), "b".into()]));
        r.push("c".into());
        assert_eq!(layer.take_dump(&r), None, "a minute has not passed");
        let age = |layer: &RecorderLayer| {
            if let Some(dump) = lock(&layer.last_dump).as_mut() {
                dump.at = Instant::now().checked_sub(DUMP_INTERVAL).unwrap();
            }
        };
        age(&layer);
        assert_eq!(layer.take_dump(&r), Some(vec!["c".into()]));
        // More new events than the ring holds: all that is left of them, once.
        for i in 0..6 {
            r.push(format!("e{i}"));
        }
        age(&layer);
        assert_eq!(
            layer.take_dump(&r),
            Some(vec!["e2".into(), "e3".into(), "e4".into(), "e5".into()])
        );
    }

    #[test]
    fn keeps_order_oldest_first() {
        let mut r = Recorder::default();
        for i in 0..5 {
            r.push(format!("e{i}"));
        }
        assert_eq!(r.snapshot(), vec!["e0", "e1", "e2", "e3", "e4"]);
    }

    #[test]
    fn count_cap_drops_oldest() {
        let mut r = Recorder::with_caps(3, MAX_BYTES);
        for i in 0..5 {
            r.push(format!("e{i}"));
        }
        assert_eq!(r.snapshot(), vec!["e2", "e3", "e4"]);
        assert_eq!(r.bytes(), 6);
    }

    #[test]
    fn default_caps_are_the_spec_values() {
        let mut r = Recorder::default();
        for i in 0..(MAX_EVENTS + 10) {
            r.push(format!("{i}"));
        }
        assert_eq!(r.len(), 4096);
        assert_eq!(r.snapshot().first().map(String::as_str), Some("10"));
        assert_eq!(MAX_BYTES, 2 * 1024 * 1024);
    }

    #[test]
    fn byte_cap_drops_oldest() {
        let mut r = Recorder::with_caps(100, 10);
        r.push("aaaa".into());
        r.push("bbbb".into());
        r.push("cccc".into());
        assert_eq!(r.snapshot(), vec!["bbbb", "cccc"]);
        assert!(r.bytes() <= 10);
    }

    #[test]
    fn line_format() {
        let line = format_line(
            Duration::from_millis(12_345),
            &Level::DEBUG,
            "timefly::probe",
            "probe step 2",
            " step=2",
        );
        assert_eq!(
            line,
            "[   12.345s] DEBUG timefly::probe: probe step 2 step=2"
        );
    }

    #[test]
    fn oversized_event_is_cut_to_the_cap() {
        let mut r = Recorder::with_caps(100, 8);
        r.push("old".into());
        r.push("é123456789".into());
        let events = r.snapshot();
        assert_eq!(events.len(), 1);
        assert!(events[0].len() <= 8);
        assert!(events[0].starts_with("é12"));
    }
}
