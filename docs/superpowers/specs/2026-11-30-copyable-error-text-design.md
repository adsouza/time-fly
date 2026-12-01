# Copyable error text: design

Owner request and decision, 2026-11-30 ("Both").

## Intent

When the game shows an error, the player should be able to copy it into a bug report or a search
box without retyping a path such as `data/globe/manifest.json`. Today the in-game messages are
plain Bevy text: nothing can be selected or copied.

## Scope

The two messages the game draws itself:

- **The globe failure message** (`ui/status.rs`, `GlobeRenderStatus::Failed`): "Time Fly could not
  show the globe. … The session log has the details."
- **The in-game crash notice** (`diagnostics/notice.rs`, native, when the system dialog was skipped):
  the notice text with the log's path.

Not in scope: the web crash notice (an HTML overlay, already selectable), the system dialog (the
OS's own), the HUD readouts and the region fallback notice (not errors to report).

## What the player gets (both, as decided)

1. **A Copy button** under each message. It copies the whole message as shown, the log path
   included, to the system clipboard, and its label reads "Copied" for 2 seconds. Native and web
   alike (the web's clipboard write is asynchronous; a refused write leaves the label "Copy" and
   logs a warning).
2. **Selectable text.** The message text is Bevy 0.20's read-only editable text
   (`EditableText` with `TextReadWriteMode::ReadOnly`): drag to select any part, double-click a
   word, and copy with `Cmd+C` on a Mac or `Ctrl+C` elsewhere. No editing.

## Constraints

- Bevy 0.20.1: enable Bevy's `system_clipboard` feature (the read-only text's copy and the button
  both write through `bevy_clipboard`'s `Clipboard` resource). Check the feature builds for
  wasm32.
- Selection must not leak into flight: these messages show when there is nothing to fly (the
  globe failed) or over the game (the crash notice, which already blocks the camera); a drag on
  the text must not turn the view, and `Ctrl+C` / `Cmd+C` must not reach a flight binding (none
  uses `C`).
- The UI font must cover every character of both messages (the glyph-coverage test).
- Tests: the button writes exactly the displayed message (Bevy's in-process clipboard in tests);
  the message entities are read-only editable text; "Copied" reverts after 2 s; a drag over the
  text leaves the camera still.

## Approaches considered

- **Selectable only:** nothing new on screen, but players must know to select.
- **Copy button only:** discoverable, one click, but no partial copy.
- **Both (chosen):** the button for the usual case, selection for copying just the path or the
  error line.

## Left to the builder

The button's exact placement and style within each overlay (match the crash notice's existing
buttons), and whether the two overlays share one copyable-message helper.
