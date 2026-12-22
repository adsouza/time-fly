//! Messages the player can copy (copyable-error-text plan): a message drawn as Bevy 0.20's
//! read-only editable text, and a Copy button that writes the whole message to the clipboard.
//!
//! - [`copyable_text`] is the message: `EditableText` in `TextReadWriteMode::ReadOnly`, with
//!   `bevy_ui_widgets`' `TextInput` handling (drag to select, double-click a word, `Cmd+C` on a
//!   Mac or `Ctrl+C` elsewhere; typing changes nothing). It takes keyboard focus on a click
//!   (`TabIndex`); `Esc` or a click elsewhere gives it back. While it has focus the flight keys
//!   do nothing (`flight_input::gather_intent`): Bevy's text input stops a key's
//!   `FocusedInput` bubbling, but `ButtonInput<KeyCode>` still sees every key.
//! - [`copy_button`] reads "Copy", and "Copied" for [`COPIED_FOR_S`] after a press (on
//!   `Time<Real>`, so it reverts while the game is paused). A refused write leaves "Copy" and
//!   logs a warning; on the web the write is asynchronous, so the label changes when the
//!   browser answers.
//!
//! Bevy's editable text does not size its node to its text (its height is `visible_lines`, its
//! width the space it is given), so [`fit_copyable_text`] sizes each message's node to its laid
//! out text, a frame after it changes.

use bevy::clipboard::{Clipboard, ClipboardPlugin};
use bevy::ecs::system::SystemParam;
use bevy::input::InputSystems;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::input_focus::{InputFocus, InputFocusSystems};
use bevy::prelude::*;
use bevy::text::{EditableText, EditableTextSystems, TextReadWriteMode};
use bevy::ui::UiSystems;
use bevy::ui::widget::update_editable_text_layout;
use bevy::ui_widgets::{Activate, Button, TextInput, observe};

/// How long the Copy button reads "Copied" after the last press.
pub const COPIED_FOR_S: f32 = 2.0;
/// The Copy button's label.
pub const COPY_LABEL: &str = "Copy";
/// The Copy button's label after a press.
pub const COPIED_LABEL: &str = "Copied";

/// The crash notice's button colours (`diagnostics::notice`).
const BUTTON_COLOR: Color = Color::srgb(0.24, 0.24, 0.28);
const BUTTON_TEXT_COLOR: Color = Color::srgb(0.92, 0.92, 0.92);

/// Marks a message drawn by [`copyable_text`]. While one has `InputFocus`, the flight keys do
/// nothing.
#[derive(Component)]
pub struct CopyableMessage;

/// Whether this frame's `Esc` press went to something else than the credits, whose `Esc` skips
/// it: to a focused [`CopyableMessage`] (it is how the focus is dropped; set in `PreUpdate`
/// before the focus dispatch clears it), or to a flight to a place, which it calls off
/// (`super::cancel_flight`).
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct EscapeTaken(pub bool);

/// A Copy button ([`copy_button`]): the message it copies and its label's state.
#[derive(Component)]
pub struct CopyButton {
    target: Entity,
    /// `Time<Real>` seconds when the label goes back to "Copy".
    copied_until: Option<f64>,
    /// A web write the browser has not answered yet.
    #[cfg(target_arch = "wasm32")]
    pending: Option<PendingWrite>,
}

/// The Copy button's label text.
#[derive(Component)]
struct CopyLabel;

/// The message `text` as read-only, selectable text in `font` and `color`. Its node sizes itself
/// to the text ([`fit_copyable_text`]), up to its parent's width, where it wraps.
pub fn copyable_text(text: &str, font: TextFont, color: TextColor) -> impl Bundle {
    let mut editable = EditableText::new(text);
    editable.allow_newlines = true;
    // The node's size comes from the laid-out text, not a line count.
    editable.visible_lines = None;
    (
        CopyableMessage,
        TextInput,
        editable,
        TextReadWriteMode::ReadOnly,
        // A click focuses it, so `Cmd+C` / `Ctrl+C` and the arrows reach it.
        TabIndex(0),
        font,
        color,
        Node {
            max_width: percent(100),
            ..default()
        },
    )
}

/// Shows `text` in a [`copyable_text`] message, dropping any selection and edit in progress.
/// The same text again changes nothing, so a selection survives a redundant rewrite.
pub fn set_copyable_text(editable: &mut EditableText, text: &str) {
    if editable.editor().raw_text() == text {
        return;
    }
    // `clear` drops queued edits and an in-flight paste and queues a caret move to the start,
    // which collapses the old selection when the edits apply (`PlainEditor::set_text` alone
    // keeps the old selection's byte range over the new text).
    editable.clear();
    editable.editor_mut().set_text(text);
}

/// A Copy button for the [`copyable_text`] message `target`, styled as the crash notice's
/// buttons.
pub fn copy_button(target: Entity) -> impl Bundle {
    (
        CopyButton {
            target,
            copied_until: None,
            #[cfg(target_arch = "wasm32")]
            pending: None,
        },
        Button,
        Node {
            padding: UiRect::axes(px(14), px(8)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(BUTTON_COLOR),
        observe(copy_on_activate),
        children![(
            CopyLabel,
            Text::new(COPY_LABEL),
            TextColor(BUTTON_TEXT_COLOR)
        )],
    )
}

/// Copyable messages: the Copy buttons' labels and the messages' sizing. (The focus rule is in
/// `flight_input::gather_intent`, which reads `InputFocus`.)
pub struct CopyableUiPlugin;

impl Plugin for CopyableUiPlugin {
    #[tracing::instrument(name = "CopyableUiPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<ClipboardPlugin>() {
            app.add_plugins(ClipboardPlugin);
        }
        #[cfg(test)]
        app.init_resource::<TestClipboard>();
        app.init_resource::<EscapeTaken>().add_systems(
            PreUpdate,
            record_escape_taken
                .after(InputSystems)
                .before(InputFocusSystems::Dispatch),
        );
        app.add_systems(Update, update_copy_labels).add_systems(
            PostUpdate,
            fit_copyable_text
                .in_set(UiSystems::PostLayout)
                .after(EditableTextSystems)
                .after(update_editable_text_layout),
        );
    }
}

/// Flight controls and the credits shortcut yield to a focused message while it is shown.
#[derive(SystemParam)]
pub(crate) struct MessageFocus<'w, 's> {
    input_focus: Option<Res<'w, InputFocus>>,
    copyable: Query<'w, 's, (), With<CopyableMessage>>,
    nodes: Query<'w, 's, (&'static Node, Option<&'static ChildOf>)>,
}

impl MessageFocus<'_, '_> {
    pub(crate) fn shown_message_has_focus(&self) -> bool {
        self.input_focus
            .as_ref()
            .and_then(|focus| focus.get())
            .is_some_and(|entity| self.copyable.contains(entity) && self.shown(entity))
    }

    /// Whether no node from `entity` up to its root is `Display::None`.
    fn shown(&self, entity: Entity) -> bool {
        let mut next = Some(entity);
        while let Some(entity) = next {
            let Ok((node, parent)) = self.nodes.get(entity) else {
                return true;
            };
            if node.display == Display::None {
                return false;
            }
            next = parent.map(ChildOf::parent);
        }
        true
    }
}

pub(super) fn record_escape_taken(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    focus: MessageFocus,
    mut taken: ResMut<EscapeTaken>,
) {
    let next =
        keys.is_some_and(|k| k.just_pressed(KeyCode::Escape)) && focus.shown_message_has_focus();
    if taken.0 != next {
        taken.0 = next;
    }
}

/// What the Copy buttons wrote, in tests. It intercepts only the Copy button: the text input's
/// own `Cmd+C` / `Ctrl+C` still writes the real OS clipboard in a test. With `system_clipboard`
/// on, Bevy's `Clipboard` is the OS clipboard (shared by tests running in parallel, and
/// missing on a headless CI runner), and its in-process buffer exists only without the
/// feature, so tests read the copy here.
#[cfg(test)]
#[derive(Resource, Default)]
pub(crate) struct TestClipboard(pub String);

type WriteResult = Result<(), String>;

/// A web clipboard write, answered when the browser's promise settles.
#[cfg(target_arch = "wasm32")]
type PendingWrite = std::sync::Arc<std::sync::Mutex<Option<WriteResult>>>;

/// A write to the clipboard and its outcome.
pub(super) enum Write {
    Done(WriteResult),
    #[cfg(target_arch = "wasm32")]
    Pending(PendingWrite),
}

impl Write {
    /// The outcome, once there is one. The browser's answer is taken: ask no more after it.
    pub(super) fn answer(&self) -> Option<WriteResult> {
        match self {
            Write::Done(result) => Some(result.clone()),
            #[cfg(target_arch = "wasm32")]
            Write::Pending(pending) => pending.lock().ok()?.take(),
        }
    }
}

/// The clipboard, as the Copy buttons and the shared links write it.
#[derive(SystemParam)]
pub(super) struct ClipboardWriter<'w> {
    #[cfg_attr(
        any(test, target_arch = "wasm32"),
        expect(dead_code, reason = "tests and the web write elsewhere")
    )]
    clipboard: ResMut<'w, Clipboard>,
    #[cfg(test)]
    test: ResMut<'w, TestClipboard>,
}

impl ClipboardWriter<'_> {
    /// Writes `text` to the clipboard. Native writes go through Bevy's `Clipboard` and finish at
    /// once. The web writes itself (`browser_write_text`), as Bevy's web `Clipboard::set_text`
    /// reports success before the browser answers (and only logs a refusal), and the label must
    /// stay "Copy" when refused.
    pub(super) fn write(&mut self, text: String) -> Write {
        #[cfg(test)]
        {
            self.test.0 = text;
            Write::Done(Ok(()))
        }
        #[cfg(all(not(test), target_arch = "wasm32"))]
        {
            let promise = match browser_write_text(&text) {
                Ok(promise) => promise,
                Err(error) => return Write::Done(Err(error)),
            };
            let pending = PendingWrite::default();
            let answer = pending.clone();
            wasm_bindgen_futures::spawn_local(async move {
                // A refusal rejects the promise: an `Err` here, never a JS exception.
                let result = wasm_bindgen_futures::JsFuture::from(promise)
                    .await
                    .map(|_| ())
                    .map_err(|refusal| format!("{refusal:?}"));
                if let Ok(mut answer) = answer.lock() {
                    *answer = Some(result);
                }
            });
            Write::Pending(pending)
        }
        #[cfg(all(not(test), not(target_arch = "wasm32")))]
        {
            Write::Done(self.clipboard.set_text(text).map_err(|e| e.to_string()))
        }
    }
}

/// Starts `navigator.clipboard.writeText(text)`. Each step that can be missing or throw is an
/// `Err`, not a JS exception through the observer: no window, `navigator.clipboard` undefined
/// (an insecure page: web-sys's `Navigator::clipboard` assumes it exists), or a throwing
/// `writeText` (web-sys's binding does not catch).
#[cfg(all(not(test), target_arch = "wasm32"))]
fn browser_write_text(text: &str) -> Result<js_sys::Promise, String> {
    use wasm_bindgen::{JsCast, JsValue};
    let window = web_sys::window().ok_or("no browser window")?;
    let clipboard = js_sys::Reflect::get(&window.navigator(), &JsValue::from_str("clipboard"))
        .map_err(|e| format!("reading navigator.clipboard threw: {e:?}"))?;
    if clipboard.is_undefined() || clipboard.is_null() {
        return Err("the clipboard is unavailable (navigator.clipboard is undefined)".to_string());
    }
    let write_text = js_sys::Reflect::get(&clipboard, &JsValue::from_str("writeText"))
        .map_err(|e| format!("reading navigator.clipboard.writeText threw: {e:?}"))?
        .dyn_into::<js_sys::Function>()
        .map_err(|_| "navigator.clipboard.writeText is not a function".to_string())?;
    write_text
        .call1(&clipboard, &JsValue::from_str(text))
        .map_err(|e| format!("navigator.clipboard.writeText threw: {e:?}"))?
        .dyn_into::<js_sys::Promise>()
        .map_err(|_| "navigator.clipboard.writeText returned no promise".to_string())
}

fn copy_on_activate(
    activate: On<Activate>,
    mut buttons: Query<&mut CopyButton>,
    messages: Query<&EditableText, With<CopyableMessage>>,
    mut clipboard: ClipboardWriter,
    real: Res<Time<Real>>,
    children: Query<&Children>,
    mut labels: Query<&mut Text, With<CopyLabel>>,
) {
    let button = activate.entity;
    let Ok(mut copy) = buttons.get_mut(button) else {
        return;
    };
    let Ok(message) = messages.get(copy.target) else {
        warn!("the Copy button's message is gone");
        return;
    };
    let text = message.value().to_string();
    match clipboard.write(text) {
        Write::Done(result) => {
            let label = answer(&mut copy, result, real.elapsed_secs_f64());
            set_label(button, label, &children, &mut labels);
        }
        #[cfg(target_arch = "wasm32")]
        Write::Pending(pending) => copy.pending = Some(pending),
    }
}

/// Records a write's outcome at `now_s`; returns the label to show.
fn answer(copy: &mut CopyButton, result: WriteResult, now_s: f64) -> &'static str {
    match result {
        Ok(()) => {
            copy.copied_until = Some(now_s + f64::from(COPIED_FOR_S));
            COPIED_LABEL
        }
        Err(error) => {
            warn!("could not copy the message to the clipboard: {error}");
            copy.copied_until = None;
            COPY_LABEL
        }
    }
}

fn set_label(
    button: Entity,
    label: &str,
    children: &Query<&Children>,
    labels: &mut Query<&mut Text, With<CopyLabel>>,
) {
    for child in children.iter_descendants(button) {
        if let Ok(mut text) = labels.get_mut(child)
            && text.0 != label
        {
            label.clone_into(&mut text.0);
        }
    }
}

/// Puts "Copy" back [`COPIED_FOR_S`] after the last successful press (and, on the web, shows
/// the browser's answer to a write).
fn update_copy_labels(
    real: Res<Time<Real>>,
    mut buttons: Query<(Entity, &mut CopyButton)>,
    children: Query<&Children>,
    mut labels: Query<&mut Text, With<CopyLabel>>,
) {
    let now_s = real.elapsed_secs_f64();
    for (button, mut copy) in &mut buttons {
        #[cfg(target_arch = "wasm32")]
        if let Some(result) = copy
            .pending
            .as_ref()
            .and_then(|pending| pending.lock().ok()?.take())
        {
            copy.pending = None;
            let label = answer(&mut copy, result, now_s);
            set_label(button, label, &children, &mut labels);
        }
        if copy.copied_until.is_some_and(|until| now_s >= until) {
            copy.copied_until = None;
            set_label(button, COPY_LABEL, &children, &mut labels);
        }
    }
}

/// Sizes each message's node to its laid-out text: the widest line unwrapped (the node's
/// `max_width` wraps it in a narrower parent) and the height of the lines as wrapped. Bevy sizes
/// an editable text's node by `visible_lines` and the space it is given, not by its text.
fn fit_copyable_text(mut messages: Query<(&EditableText, &mut Node), With<CopyableMessage>>) {
    for (editable, mut node) in &mut messages {
        let editor = editable.editor();
        let Some(layout) = editor.try_layout() else {
            continue;
        };
        // The layout is in physical pixels; the node in logical ones. The caret's width keeps
        // a caret at the end of the widest line from scrolling the text.
        let scale = editor.get_scale().max(f32::EPSILON);
        let caret = editable.cursor_width * editor.get_font_size();
        let width = px((layout.calculate_content_widths().max / scale + caret).ceil());
        let height = px((layout.height() / scale).ceil());
        if node.width != width || node.height != height {
            node.width = width;
            node.height = height;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use bevy::asset::AssetPlugin;
    use bevy::input::ButtonState;
    use bevy::input::InputPlugin;
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::input_focus::{InputDispatchPlugin, InputFocus, InputFocusPlugin};
    use bevy::picking::events::{PointerRelease, PointerState};
    use bevy::text::{TextEdit, TextPlugin, load_font_assets_into_font_collection};
    use bevy::time::TimeUpdateStrategy;
    use bevy::ui::widget::update_editable_text_styles;
    use bevy::ui_widgets::TextInputPlugin;
    use bevy::window::{Ime, PrimaryWindow};

    use super::*;

    const FAILURE: &str = "Time Fly could not show the globe.\n\ndata/globe/manifest.json not found\n\nThe session log has the details.";
    const SECOND: &str = "Time Fly could not show the globe.\n\nNo suitable graphics adapter.\n\nThe session log has the details.";

    struct Fixture {
        app: App,
        start: Instant,
        window: Entity,
        text: Entity,
        button: Entity,
    }

    impl Fixture {
        fn new(message: &str) -> Self {
            let start = Instant::now();
            let mut app = App::new();
            app.add_plugins((
                MinimalPlugins,
                AssetPlugin::default(),
                TextPlugin,
                InputPlugin,
                InputFocusPlugin,
                InputDispatchPlugin,
                TextInputPlugin,
                CopyableUiPlugin,
            ))
            // What `TextInputPlugin`'s systems read from the window and picking plugins.
            .add_message::<Ime>()
            .add_message::<PointerRelease>()
            .init_resource::<PointerState>()
            .init_resource::<UiScale>()
            // `UiPlugin`'s font sync, so the editor lays out in a real font and selections
            // (which move by lines) work.
            .add_systems(
                PostUpdate,
                update_editable_text_styles
                    .after(load_font_assets_into_font_collection)
                    .before(EditableTextSystems),
            )
            .insert_resource(TimeUpdateStrategy::ManualInstant(start));
            let window = app
                .world_mut()
                .spawn((Window::default(), PrimaryWindow))
                .id();
            let text = app
                .world_mut()
                .spawn(copyable_text(
                    message,
                    TextFont::from_font_size(22.0),
                    TextColor(Color::WHITE),
                ))
                .id();
            let button = app.world_mut().spawn(copy_button(text)).id();
            app.update();
            Self {
                app,
                start,
                window,
                text,
                button,
            }
        }

        /// Runs a frame at `secs` of real time after the first.
        fn at(&mut self, secs: f32) {
            self.app.insert_resource(TimeUpdateStrategy::ManualInstant(
                self.start + Duration::from_secs_f32(secs),
            ));
            self.app.update();
        }

        fn press_copy(&mut self) {
            let entity = self.button;
            self.app.world_mut().trigger(Activate { entity });
        }

        fn copied(&self) -> String {
            self.app.world().resource::<TestClipboard>().0.clone()
        }

        fn label(&mut self) -> String {
            let world = self.app.world_mut();
            let mut labels = world.query_filtered::<(&Text, &ChildOf), With<CopyLabel>>();
            let found: Vec<String> = labels
                .iter(world)
                .filter(|(_, parent)| parent.parent() == self.button)
                .map(|(text, _)| text.0.clone())
                .collect();
            assert_eq!(found.len(), 1, "one label under the button");
            found[0].clone()
        }

        fn editable(&mut self) -> Mut<'_, EditableText> {
            self.app
                .world_mut()
                .get_mut::<EditableText>(self.text)
                .unwrap()
        }

        fn value(&self) -> String {
            self.app
                .world()
                .get::<EditableText>(self.text)
                .unwrap()
                .value()
                .to_string()
        }

        fn selection(&self) -> Option<String> {
            self.app
                .world()
                .get::<EditableText>(self.text)
                .unwrap()
                .editor()
                .selected_text()
                .map(str::to_string)
        }

        /// Presses (and releases) `key` with the message focused.
        fn key(&mut self, key_code: KeyCode, logical_key: Key, text: Option<&str>) {
            let window = self.window;
            for state in [ButtonState::Pressed, ButtonState::Released] {
                self.app.world_mut().write_message(KeyboardInput {
                    key_code,
                    logical_key: logical_key.clone(),
                    state,
                    text: text
                        .filter(|_| state == ButtonState::Pressed)
                        .map(Into::into),
                    repeat: false,
                    window,
                });
            }
        }
    }

    #[test]
    fn copy_writes_the_shown_message() {
        let mut f = Fixture::new(FAILURE);
        assert_eq!(f.label(), COPY_LABEL);
        f.press_copy();
        assert_eq!(f.copied(), FAILURE);
    }

    #[test]
    fn copied_reverts_two_seconds_after_the_last_press() {
        let mut f = Fixture::new(FAILURE);
        f.press_copy();
        assert_eq!(f.label(), COPIED_LABEL);
        f.at(1.5);
        assert_eq!(f.label(), COPIED_LABEL);
        f.press_copy();
        f.at(3.4);
        assert_eq!(
            f.label(),
            COPIED_LABEL,
            "2 s after the second press, not the first"
        );
        f.at(3.6);
        assert_eq!(f.label(), COPY_LABEL);
    }

    #[test]
    fn copy_copies_the_message_after_it_changes() {
        let mut f = Fixture::new("Loading Earth's history...");
        set_copyable_text(&mut f.editable(), SECOND);
        f.at(0.1);
        assert_eq!(f.value(), SECOND);
        f.press_copy();
        assert_eq!(f.copied(), SECOND);
    }

    #[test]
    fn a_change_clears_the_selection() {
        let mut f = Fixture::new(FAILURE);
        f.editable().queue_edit(TextEdit::SelectAll);
        f.at(0.1);
        assert_eq!(
            f.selection().as_deref(),
            Some(FAILURE),
            "the fixture selects"
        );
        set_copyable_text(&mut f.editable(), SECOND);
        f.at(0.2);
        assert_eq!(f.value(), SECOND);
        assert_eq!(f.selection(), None);
    }

    /// Typing into the focused message changes nothing, while the keys still reach it: a
    /// `Shift+←` selects the last character.
    #[test]
    fn the_message_is_read_only() {
        let mut f = Fixture::new(FAILURE);
        let text = f.text;
        f.app.insert_resource(InputFocus::from_entity(text));
        // Not "x" then Backspace: an editable text would end where it started.
        f.key(KeyCode::Backspace, Key::Backspace, None);
        f.key(KeyCode::KeyX, Key::Character("x".into()), Some("x"));
        f.at(0.1);
        assert_eq!(f.value(), FAILURE);

        let window = f.window;
        f.app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::ShiftLeft,
            logical_key: Key::Shift,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window,
        });
        f.key(KeyCode::ArrowLeft, Key::ArrowLeft, None);
        f.at(0.2);
        assert_eq!(
            f.selection().as_deref(),
            Some("."),
            "the keys reach the message"
        );
        assert_eq!(f.value(), FAILURE);
    }

    /// The node takes the text's size (Bevy would give an editable text one line), and follows a
    /// new message.
    #[test]
    fn the_node_fits_the_text() {
        let mut f = Fixture::new(FAILURE);
        f.at(0.1);
        let size = |f: &Fixture| {
            let node = f.app.world().get::<Node>(f.text).unwrap();
            match (node.width, node.height) {
                (Val::Px(w), Val::Px(h)) => Vec2::new(w, h),
                other => panic!("the node is not sized: {other:?}"),
            }
        };
        let five_lines = size(&f);
        // Five lines (two empty) of 22 px text.
        assert!(
            (5.0 * 22.0..=5.0 * 30.0).contains(&five_lines.y),
            "{five_lines}"
        );
        set_copyable_text(&mut f.editable(), "Loading Earth's history...");
        f.at(0.2);
        let one_line = size(&f);
        assert!((22.0..=30.0).contains(&one_line.y), "{one_line}");
        assert!(
            one_line.x > 100.0 && one_line.x < five_lines.x,
            "{one_line} vs {five_lines}"
        );
    }

    /// A refused write shows "Copy" and ends an earlier "Copied".
    #[test]
    fn a_refused_write_leaves_copy() {
        let mut copy = CopyButton {
            target: Entity::PLACEHOLDER,
            copied_until: Some(5.0),
        };
        assert_eq!(answer(&mut copy, Err("refused".into()), 4.0), COPY_LABEL);
        assert_eq!(copy.copied_until, None);
        assert_eq!(answer(&mut copy, Ok(()), 4.0), COPIED_LABEL);
        assert_eq!(copy.copied_until, Some(4.0 + f64::from(COPIED_FOR_S)));
    }

    /// `Esc` gives the focus back (and the flight keys with it, `flight_input::gather_intent`).
    #[test]
    fn escape_gives_the_focus_back() {
        let mut f = Fixture::new(FAILURE);
        let text = f.text;
        f.app.insert_resource(InputFocus::from_entity(text));
        f.at(0.1);
        assert_eq!(f.app.world().resource::<InputFocus>().get(), Some(text));
        f.key(KeyCode::Escape, Key::Escape, None);
        f.at(0.2);
        assert_eq!(f.app.world().resource::<InputFocus>().get(), None);
    }

    /// `Esc` that drops the focus from a message is not the credits' `Esc`: the credits stay
    /// shut. With nothing focused, the same `Esc` opens them.
    #[test]
    fn escape_from_the_message_does_not_open_the_credits() {
        use crate::ui::credits::{CreditsOpen, CreditsPlugin};
        let mut f = Fixture::new(FAILURE);
        f.app.add_plugins(CreditsPlugin);
        let text = f.text;
        f.app.insert_resource(InputFocus::from_entity(text));
        f.at(0.1);
        f.key(KeyCode::Escape, Key::Escape, None);
        f.at(0.2);
        assert_eq!(f.app.world().resource::<InputFocus>().get(), None);
        assert!(!f.app.world().resource::<CreditsOpen>().0, "focus dropped");
        f.key(KeyCode::Escape, Key::Escape, None);
        f.at(0.3);
        assert!(f.app.world().resource::<CreditsOpen>().0, "nothing focused");
    }

    #[test]
    fn escape_opens_credits_when_the_focused_message_is_hidden() {
        use crate::ui::credits::{CreditsOpen, CreditsPlugin};
        let mut f = Fixture::new(FAILURE);
        f.app.add_plugins(CreditsPlugin);
        f.app.insert_resource(InputFocus::from_entity(f.text));
        f.app.world_mut().get_mut::<Node>(f.text).unwrap().display = Display::None;
        f.at(0.1);
        f.key(KeyCode::Escape, Key::Escape, None);
        f.at(0.2);
        assert!(f.app.world().resource::<CreditsOpen>().0);
    }

    #[test]
    fn the_message_takes_focus_on_a_click() {
        let f = Fixture::new(FAILURE);
        let world = f.app.world();
        assert!(world.get::<TabIndex>(f.text).is_some());
        assert_eq!(
            world.get::<TextReadWriteMode>(f.text),
            Some(&TextReadWriteMode::ReadOnly)
        );
        assert!(world.get::<CopyableMessage>(f.text).is_some());
    }
}
