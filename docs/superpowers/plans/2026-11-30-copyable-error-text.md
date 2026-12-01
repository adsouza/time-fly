# Copyable Error Text Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let the player copy the game's two in-game error messages, by a Copy button and by selecting the text.

**Architecture:** One small UI helper (`ui/copyable.rs`) spawns a message as Bevy 0.20's read-only editable text plus a Copy button that writes the message to `bevy_clipboard`'s `Clipboard`; the globe failure overlay and the in-game crash notice use it.

**Tech Stack:** Rust 1.100, Bevy 0.20.1 (`bevy_ui_widgets`, `bevy_text` editing, `bevy_clipboard` with `system_clipboard`).

**Spec:** `docs/superpowers/specs/2026-11-30-copyable-error-text-design.md` (approved 2026-11-30).

**Runs after** the throttle plan's final review (`docs/superpowers/plans/2026-11-30-throttle-flight-keys.md`), on the same branch.

## Global Constraints

- Scope: the globe failure message (`ui/status.rs`, `GlobeRenderStatus::Failed`) and the in-game crash notice (`diagnostics/notice.rs`). Not the web crash notice, the system dialog, the HUD or the fallback notice.
- Copy button: label `"Copy"`, then `"Copied"` for 2 seconds (`COPIED_FOR_S = 2.0`); it copies exactly the message as shown, the log path included. A refused web write leaves the label `"Copy"` and logs a warning.
- Selectable text: `EditableText` with `TextReadWriteMode::ReadOnly`; selection by drag and double-click; copy with `Cmd+C` (Mac) / `Ctrl+C` (elsewhere); never editable.
- Enable Bevy's `system_clipboard` feature in `crates/timefly/Cargo.toml`; it must build for `wasm32-unknown-unknown`.
- A drag over the message must not turn the view; `C` is bound to no flight action.
- The UI font covers every character of both messages (the existing glyph-coverage test).
- Gate before every commit: `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace` (to a file, read the tail), `cargo check --locked -p timefly --target wasm32-unknown-unknown`. Explicit paths in commits.

## Review Focus

1. **The message changes while it is shown** (the status overlay rewrites its text each time the status changes; a failure can follow a loading message): the selectable text must show the new message and Copy must copy the new one. Test: Task 1 `copy_copies_the_message_after_it_changes`.
2. **A selection in progress when the message changes**: no panic, the selection clears. Test: Task 1 `a_change_clears_the_selection`.
3. **Copy pressed twice within 2 s**: the label stays "Copied" and reverts 2 s after the last press. Test: Task 1 `copied_reverts_two_seconds_after_the_last_press`.
4. **Copy on the crash notice does not dismiss it** (only Dismiss closes it, as today), and Copy does not count as the notice's answer (it is not a `NoticeButton`). Test: Task 2 `copy_leaves_the_notice_open`.
5. **Keyboard focus**: after clicking the text, `Ctrl/Cmd+C` copies the selection, and arrow keys move the text cursor only while the text has focus; once focus leaves (a click elsewhere, `Esc`), the arrows fly again. Test: Task 1 `arrows_fly_again_once_the_text_loses_focus`.

---

### Task 1: The copyable message helper, on the globe failure message

**Files:**
- Create: `crates/timefly/src/ui/copyable.rs`
- Modify: `crates/timefly/src/ui/mod.rs` (register the plugin), `crates/timefly/src/ui/status.rs`, `crates/timefly/Cargo.toml` (`system_clipboard`), `crates/timefly/src/flight_input/mod.rs` only if a focused text must suppress flight keys (see Rules)

**Interfaces:**
- Produces:
  - `pub const COPIED_FOR_S: f32 = 2.0`.
  - `#[derive(Component)] pub struct CopyableMessage` on the read-only text entity; `pub fn copyable_text(text: &str, font: TextFont, color: TextColor) -> impl Bundle` (the read-only editable text, `TextReadWriteMode::ReadOnly`).
  - `pub fn set_copyable_text(editable: &mut EditableText, text: &str)` (replaces the content and clears any selection).
  - `pub fn copy_button(target: Entity) -> impl Bundle` — a `bevy::ui_widgets::Button` labelled `"Copy"` styled like the crash notice's buttons; on `Activate` it writes the target's current text to `Clipboard` and shows `"Copied"` for `COPIED_FOR_S`, measured on `Time<Real>`.
  - `pub struct CopyableUiPlugin` (adds `ClipboardPlugin` if absent, the label revert system, and the focus rule).
- **Rules:**
  - The status overlay's text entity becomes `copyable_text(...)`; `show_status` updates it with `set_copyable_text`. The Copy button is spawned under the text only while the status is `Failed` (hidden otherwise: copying "Loading globe data..." is pointless).
  - While a `CopyableMessage` has input focus (`InputFocus`), `gather_intent` must not step throttles or turn on the arrows (Bevy's text input consumes them); when focus leaves, flight keys work again. If Bevy's `TextInput` already stops propagation so `ButtonInput<KeyCode>` never sees them, document that and add only the test.
  - The overlay's pointer blocking: a drag on the text must not reach `mouse_look` (check the overlay counts as UI for `PointerOverUi`; add `BlocksCamera` if not).

- [ ] **Step 1: Write the failing tests** (in `ui/copyable.rs`'s test module, minimal app with `MinimalPlugins`, the UI plugins the helper needs, and Bevy's in-process `Clipboard`):
  - `copy_writes_the_shown_message`: spawn `copyable_text("Time Fly could not show the globe.\n\ndata/globe/manifest.json not found\n\nThe session log has the details.", ..)` and its `copy_button`; trigger `Activate` on the button → `Clipboard` text equals that string exactly.
  - `copied_reverts_two_seconds_after_the_last_press`: after `Activate`, the label is `"Copied"`; advance `Time<Real>` 1.5 s, `Activate` again; at 3.4 s still `"Copied"`; at 3.6 s `"Copy"`.
  - `copy_copies_the_message_after_it_changes`: `set_copyable_text` to a second message, `Activate` → the clipboard holds the second.
  - `a_change_clears_the_selection`: select all (queue the select-all edit), `set_copyable_text` → no selection, no panic.
  - `the_message_is_read_only`: queue an insert edit on the entity → its text is unchanged.
  - In `ui/status.rs` tests: `the_failure_message_is_copyable` (set `GlobeRenderStatus::Failed("data/globe/manifest.json not found".into())`, run the app → the overlay holds a `CopyableMessage` whose text is `status_message(..)` and a visible Copy button; with `LoadingData` the button is hidden).
  - `a_drag_over_the_message_leaves_the_camera_still` (app test in `flight_input/tests` style: pointer over the overlay text, left press, mouse motion → `FlightIntent.look_delta == Vec2::ZERO`).
  - `arrows_fly_again_once_the_text_loses_focus` (focus the text: `→` held does not turn; clear `InputFocus`: `→` turns).
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement** per the Interfaces and Rules; enable `system_clipboard`; check `cargo check --target wasm32-unknown-unknown`.
- [ ] **Step 4: Run** `cargo test --locked --workspace`; run the font coverage test with both messages' characters.
- [ ] **Step 5: Gate and commit** `feat: the globe failure message can be selected and copied`.

### Task 2: The in-game crash notice

**Files:**
- Modify: `crates/timefly/src/diagnostics/notice.rs` (spawn the notice text with `copyable_text` and a Copy button beside the existing buttons, before them in the row), its tests; `docs/testing/m4/manual-checks.md` (a check: copy both messages natively and in Chrome, paste into a text editor).

**Interfaces:**
- Consumes: `copyable_text`, `copy_button`, `CopyableMessage`, `COPIED_FOR_S` (Task 1).
- The Copy button is not a `NoticeButton` and does not call `notice.acknowledge`; the module doc's "Any button marks the previous session acknowledged" becomes "Any of Show log, Report problem and Dismiss".

- [ ] **Step 1: Write the failing tests:** `the_notice_text_is_copyable` (spawned notice holds a `CopyableMessage` with `notice_text(saved_phrase(..))`), `copy_leaves_the_notice_open` (Activate Copy → `InGameNotice` still exists, the roots are still spawned, the clipboard holds the notice text, the session is not acknowledged).
- [ ] **Step 2: Run them to check they fail.**
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test --locked --workspace`.
- [ ] **Step 5: Gate and commit** `feat: the crash notice can be selected and copied`.

## Appendix: execution record (2026-11-30)

Run subagent-driven, cc83924..5c25c8b. Final review: ready with fixes; fix wave 95c068e (Esc no longer toggles the credits while a message has focus, and six smaller fixes); its re-review caught a startup panic (the clipboard plugin added twice), fixed in 5c25c8b with a both-orders build test.

### Rulings

- the startup panic is fixed by resuming the same fix-wave implementer for one targeted change (guarded add at the top of GameUiPlugins, a both-orders build test), not left for the owner — a game that cannot start is load-bearing and the fix is one line — cost if wrong: one extra review of a small diff.

### Deferred minors

- Task 1: minor (deferred): Esc both drops text focus and toggles credits (M1); the_message_takes_focus_on_a_click checks components only (M3); first-frame collapse of the sizing system (cosmetic); Safari may refuse writeText outside the gesture (Copy stays "Copy"); live drag anchor across a message change untested; [ ] F2 F12 still act while the text is focused.
- Task 1: minor (deferred): keys_go_to_text's visibility walk checks Display::None only (not Visibility::Hidden) — say so in its doc; wasm browser_write_text untested beyond wasm check/clippy; end-to-end hide test doesn't isolate either fix.
- Task 2: minor (deferred): no test asserts BlocksCamera on the notice root; font coverage uses a fixed ASCII log path (an unusual home path could show tofu; copy stays correct; not a regression).
- Final: minor (deferred): record_escape_taken doesn't check the message is shown (a hidden focused message swallows one Esc); notice plugin test has no RED; web clipboard stub checked in Node only.
