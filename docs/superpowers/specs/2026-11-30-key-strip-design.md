# Key strip: design

Owner requests and decisions, 2026-11-30.

## Intent

The player should always be able to see the controls, without a help screen or remembering them:
a translucent strip of key hints along the bottom of the window, just above the time slider. It
matters more now that flying uses throttles and modifier keys (`docs/superpowers/specs/
2026-11-30-throttle-flight-keys-design.md`).

## Goals and non-goals

- Always visible while flying, on the globe and in regions, natively and on the web.
- Concise: **one row, no wrapping, in a 1,280 px wide window** (owner).
- A touchscreen variant (owner): the same strip with gestures instead of keys.
- Not a tutorial, and no help screen. Rebinding keys is out of scope.

## Look (approach A, chosen: keycap chips)

Each hint is one or more small translucent rounded "keycap" chips followed by one word. Arrow keys
are drawn inside their chips (the UI font has no ← → ↑ ↓ ⇧ ⌥ ⌫, upstream included; reuse the
HUD's chevron drawing). Other keys are short words. The strip keeps a steady translucency (it does
not fade out like the idle slider), above the slider block, centred.

**Keyboard variant** (owner's wording):

```
[←][→] Turn  [↑][↓] Pitch  [Shift][↑↓] Cruise  [Opt][↑↓] Climb  [Shift][←→] Strafe  [Space] Stop  [Drag] Look  [2×Click] Fly to  [Scroll] Climb  [Bksp] Leave*
```

- `[Opt]` reads `[Ctrl]` on Windows and Linux (the throttle keys' own platform check,
  `platform_is_mac()`), natively and in the browser.
- `[Bksp]` reads `[Del]` on a Mac (what Mac keyboards print on that key).
- `*` context entry: **Leave** shows only in a region. Everything else always shows (scrolling
  climbs on the globe and in regions alike, owner 2026-11-30).
- Left off (owner): `Esc` credits, `F12` screenshot, and the `[` / `]` time-step keys (see the
  hint below).

**Touch variant**:

```
[1 finger drag] Turn & look  [Spread] Forward  [Pinch] Back  [2 fingers ↕] Climb  [2 fingers ↔] Sideways  [Double-tap] Fly to
```

**Which variant shows:** the one for the input used last (a key or mouse event → keyboard; a
touch → touch). It starts as keyboard, and as touch on a device that reports touch support and no
fine pointer (the web's `pointer: coarse` media query; native desktop always starts as keyboard).

## The time-key hint (owner)

The `[` / `]` keys step to the next older or younger snapshot. Instead of a chip on the strip, a
translucent hint flashes near the middle of the screen when the player drags the time slider, so
they learn the keys at the moment they need them:

```
[ [ ] Older   [ ] ] Newer
```

- Shown when a slider drag starts; fades in over 0.2 s, holds while dragging and 2 s after the
  release, fades out over 0.5 s.
- Placed above the screen's centre, so it never overlaps the centred "Reconstructing the world…"
  line a snapshot change in a region can bring.
- Not shown in the touch variant (no keys), and not again in a session once the player has
  pressed `[` or `]`.

## Constraints

- Bevy 0.20.1 UI; the strip and hint are UI nodes (no new font).
- The row's laid-out width at the default UI scale must fit 1,280 logical px minus the HUD gutters
  for the longest variant (Mac or not, globe or region); a test measures it. In narrower windows
  the strip may wrap to a second row rather than overflow.
- The strip never blocks the slider or the scene: it does not take pointer input (a drag over it
  still turns the view; a click passes through).
- Hidden whenever the HUD is hidden, and in the benches; shown in `region_tour`'s HUD shots.
- Each label comes from one table in the code (key, word, when), with a unit test per platform
  and world that lists exactly the entries above.

## Approaches considered

- **A. Keycap chips (chosen):** reads at a glance like a game's key hints; no new font; reuses the
  chevron; more layout code.
- **B. A symbol font and plain text:** narrowest and simplest layout, but adds a font file,
  licence and glyph checks, and Mac symbols (⇧ ⌥ ⌫) mean little to Windows and Linux players.

## Left to the builder

The chip size, padding, corner radius and the exact translucency (start near the slider's idle
opacity), the gap between hints, and the hint's exact vertical position.
