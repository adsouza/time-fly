//! The key strip's one table: which keycap chips and word each hint shows, per input kind, world
//! and platform (key strip design, owner's wording). Pure, so a unit test per platform and world
//! lists exactly the entries the design gives.

use crate::ui::throttle::Direction;

/// One keycap chip.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Chip {
    /// One drawn arrow (the UI font has no arrow glyphs).
    Arrow(Direction),
    /// Multiple drawn arrows in one chip (`[↑↓]`, `[←→↑↓]`).
    Arrows(&'static [Direction]),
    /// A key's or gesture's name.
    Word(&'static str),
    /// A gesture's name and two drawn arrows in one chip (`[2 fingers ↕]`).
    WordArrows(&'static str, [Direction; 2]),
}

/// One hint: its chips, then its word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hint {
    pub chips: &'static [Chip],
    pub word: &'static str,
}

/// The input used last, which picks the strip's variant.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum InputKind {
    Keyboard,
    Touch,
}

/// Which keys the strip names: the default Unity-style controls, or the Minecraft controls
/// (`crate::flight_input::ControlScheme`) with the mouse grabbed or free
/// (`crate::flight_input::MouseGrab`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum KeySet {
    Unity,
    Minecraft { mouse_grabbed: bool },
}

/// Which world shows the fly.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum World {
    Globe,
    Region,
    /// Right on water deep enough to dive into.
    OnWater,
    /// Under it, as a nymph.
    Underwater,
}

use Chip::{Arrows, Word, WordArrows};
use Direction::{Down, Left, Right, Up};

const fn hint(chips: &'static [Chip], word: &'static str) -> Hint {
    Hint { chips, word }
}

/// The default Unity-style controls (`crate::flight_input::unity`).
const UP_DOWN: Hint = hint(&[Word("E"), Word("Q")], "Up/down");
const FAST: Hint = hint(&[Word("Shift")], "Fast");
const PAN: Hint = hint(&[Word("Drag")], "Pan");
const RIGHT_LOOK: Hint = hint(&[Word("R-drag")], "Look");
const ORBIT_MAC: Hint = hint(&[Word("Opt"), Word("Drag")], "Orbit");
const ORBIT_OTHER: Hint = hint(&[Word("Alt"), Word("Drag")], "Orbit");
const ZOOM: Hint = hint(&[Word("Scroll")], "Zoom");
const FLY_TO: Hint = hint(&[Word("2×Click")], "Fly to");
/// What the fly has seen ([`crate::ui::tally`]).
const TALLY: Hint = hint(&[Word("T")], "Tally");
/// The controls that `C` switches to (`crate::ui::controls_key::SWITCH_KEY`).
const TO_MINECRAFT: Hint = hint(&[Word("C")], "Minecraft controls");
const TO_DEFAULT: Hint = hint(&[Word("C")], "Default controls");
/// The regional minimap, with the cities' names from high up ([`crate::ui::minimap::MAP_KEY`]).
const GUIDE: Hint = hint(&[Word("?")], "Flight guide");
const BORDERS: Hint = hint(&[Word("B")], "Borders");
const SCROLL: Hint = hint(&[Word("Scroll")], "Climb");
/// `Backspace` (`crate::flight_input::LEAVE_KEY`), which Mac keyboards print `Delete`.
const LEAVE_MAC: Hint = hint(&[Word("Del")], "Leave");
const LEAVE_OTHER: Hint = hint(&[Word("Bksp")], "Leave");

/// The Minecraft controls (`crate::flight_input::minecraft`).
const MOVE: Hint = hint(&[Word("W"), Word("A"), Word("S"), Word("D")], "Move");
const UP: Hint = hint(&[Word("Space")], "Up");
const DOWN: Hint = hint(&[Word("Shift")], "Down");
const SPRINT_CTRL_E: Hint = hint(&[Word("Ctrl"), Word("E")], "Sprint");
/// Sprint on `E` alone where `Ctrl+W` closes the browser tab (a page cannot take it back): the
/// web off a Mac.
const SPRINT_E: Hint = hint(&[Word("E")], "Sprint");
/// `Alt` (`Opt` on a Mac) with the arrows turns left/right and tilts up/down.
const TURN_MAC: Hint = hint(&[Word("Opt"), Arrows(&[Left, Right, Up, Down])], "Turn");
const TURN_OTHER: Hint = hint(&[Word("Alt"), Arrows(&[Left, Right, Up, Down])], "Turn");
/// A click on the world grabs the mouse; grabbed, it looks as it moves, and `Esc` frees it.
const GRAB: Hint = hint(&[Word("Click")], "Mouse look");
const MOUSE_LOOK: Hint = hint(&[Word("Mouse")], "Look");
const FREE_MOUSE: Hint = hint(&[Word("Esc")], "Free mouse");
const RIGHT_CLICK_FLY_TO: Hint = hint(&[Word("Right-click")], "Fly to");

/// The Minecraft controls' sprint hint: `Ctrl` or `E`, or `E` alone where `Ctrl+W` closes the
/// tab.
pub fn sprint_hint(ctrl_w_closes_tab: bool) -> Hint {
    if ctrl_w_closes_tab {
        SPRINT_E
    } else {
        SPRINT_CTRL_E
    }
}

/// Whether `Ctrl+W` closes the tab here: in a browser off a Mac (a Mac's is `Cmd+W`).
pub fn ctrl_w_closes_tab(mac: bool) -> bool {
    cfg!(target_arch = "wasm32") && !mac
}

/// The gestures (`crate::flight_input`'s touch controls). To climb far there are buttons
/// (`crate::ui::climb_buttons`). Which way a pinch goes depends on the camera, so its word names
/// neither.
const TOUCH: [Hint; 6] = [
    // A finger moving down flies forward, so the arrows are in the words' order.
    hint(&[WordArrows("1 finger", [Down, Up])], "Forward/back"),
    hint(&[WordArrows("1 finger", [Left, Right])], "Turn"),
    hint(&[Word("Double-tap")], "Fly to"),
    hint(&[Word("Pinch")], "Climb"),
    hint(&[WordArrows("2 fingers", [Up, Down])], "Tilt"),
    hint(&[WordArrows("2 fingers", [Left, Right])], "Sideways"),
];

/// The strip's hints, in order, for the input kind, the world, whether this is a Mac
/// (`crate::flight_input::platform_is_mac`) and the key set. The flight guide and `Leave` show only
/// in a region. On
/// and under the water the keys that dive and come up say so.
pub fn hints(kind: InputKind, world: World, mac: bool, keys: KeySet) -> Vec<Hint> {
    let mut row = air_hints(kind, world, mac, keys);
    if world == World::Underwater {
        // Nothing to fly to from down there.
        row.retain(|h| h.word != FLY_TO.word);
    }
    for hint in &mut row {
        hint.word = match (world, hint.word) {
            (World::OnWater, "Up/down") => "Up/dive",
            (World::OnWater, "Zoom") => "Zoom/dive",
            (World::OnWater, "Climb") => "Climb/dive",
            (World::OnWater, "Down") => "Dive",
            (World::Underwater, "Up/down" | "Climb") => "Rise/sink",
            (World::Underwater, "Leave") => "Surface",
            (_, word) => word,
        };
    }
    row
}

/// The hints as they read in the air.
fn air_hints(kind: InputKind, world: World, mac: bool, keys: KeySet) -> Vec<Hint> {
    match (kind, keys) {
        (InputKind::Touch, _) => TOUCH.to_vec(),
        (InputKind::Keyboard, KeySet::Minecraft { mouse_grabbed }) => {
            let turn = if mac { TURN_MAC } else { TURN_OTHER };
            let mut row = vec![MOVE, UP, DOWN, sprint_hint(ctrl_w_closes_tab(mac)), turn];
            if mouse_grabbed {
                row.extend([MOUSE_LOOK, RIGHT_CLICK_FLY_TO, SCROLL, FREE_MOUSE]);
            } else {
                row.extend([GRAB, RIGHT_CLICK_FLY_TO, SCROLL]);
            }
            row.extend([TO_DEFAULT, TALLY]);
            row.extend(world_hints(world, mac));
            row
        }
        (InputKind::Keyboard, KeySet::Unity) => {
            let turn = if mac { TURN_MAC } else { TURN_OTHER };
            let orbit = if mac { ORBIT_MAC } else { ORBIT_OTHER };
            let mut row = vec![
                MOVE, UP_DOWN, FAST, turn, PAN, RIGHT_LOOK, orbit, ZOOM, FLY_TO,
            ];
            row.extend([TO_MINECRAFT, TALLY]);
            row.extend(world_hints(world, mac));
            row
        }
    }
}

/// The world's own keys: `Borders` on the globe; in a region the flight guide, which only regions
/// have, and `Leave`.
fn world_hints(world: World, mac: bool) -> Vec<Hint> {
    match (world, mac) {
        (World::Globe, _) => vec![BORDERS],
        (_, true) => vec![GUIDE, LEAVE_MAC],
        (_, false) => vec![GUIDE, LEAVE_OTHER],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Direction::{Down, Left, Right, Up};

    fn words(hints: &[Hint]) -> Vec<&'static str> {
        hints.iter().map(|h| h.word).collect()
    }

    fn chips_of<'a>(hints: &'a [Hint], word: &str) -> Vec<&'a [Chip]> {
        hints
            .iter()
            .filter(|h| h.word == word)
            .map(|h| h.chips)
            .collect()
    }

    #[test]
    fn the_mac_globe_keyboard_row() {
        let row = hints(InputKind::Keyboard, World::Globe, true, KeySet::Unity);
        assert_eq!(
            words(&row),
            [
                "Move",
                "Up/down",
                "Fast",
                "Turn",
                "Pan",
                "Look",
                "Orbit",
                "Zoom",
                "Fly to",
                "Minecraft controls",
                "Tally",
                "Borders"
            ]
        );
        let chips: Vec<&[Chip]> = row.iter().map(|h| h.chips).collect();
        assert_eq!(
            chips,
            [
                &[
                    Chip::Word("W"),
                    Chip::Word("A"),
                    Chip::Word("S"),
                    Chip::Word("D")
                ][..],
                &[Chip::Word("E"), Chip::Word("Q")],
                &[Chip::Word("Shift")],
                &[Chip::Word("Opt"), Chip::Arrows(&[Left, Right, Up, Down])],
                &[Chip::Word("Drag")],
                &[Chip::Word("R-drag")],
                &[Chip::Word("Opt"), Chip::Word("Drag")],
                &[Chip::Word("Scroll")],
                &[Chip::Word("2×Click")],
                &[Chip::Word("C")],
                &[Chip::Word("T")],
                &[Chip::Word("B")],
            ]
        );
    }

    #[test]
    fn the_windows_region_keyboard_row() {
        let row = hints(InputKind::Keyboard, World::Region, false, KeySet::Unity);
        assert_eq!(
            words(&row),
            [
                "Move",
                "Up/down",
                "Fast",
                "Turn",
                "Pan",
                "Look",
                "Orbit",
                "Zoom",
                "Fly to",
                "Minecraft controls",
                "Tally",
                "Flight guide",
                "Leave"
            ]
        );
        assert_eq!(
            row[3].chips,
            [Chip::Word("Alt"), Chip::Arrows(&[Left, Right, Up, Down])]
        );
        assert_eq!(row[6].chips, [Chip::Word("Alt"), Chip::Word("Drag")]);
        assert_eq!(row[11].chips, [Chip::Word("?")]);
        assert_eq!(row[12].chips, [Chip::Word("Bksp")]);
        // The last hints follow the active world.
        let globe = hints(InputKind::Keyboard, World::Globe, false, KeySet::Unity);
        assert_eq!(globe[..11], row[..11]);
        assert_eq!(globe[11], BORDERS);
    }

    #[test]
    fn the_mac_region_reads_del() {
        let row = hints(InputKind::Keyboard, World::Region, true, KeySet::Unity);
        assert_eq!(row.len(), 13);
        assert_eq!(row[3].chips[0], Chip::Word("Opt"));
        assert_eq!(row[6].chips[0], Chip::Word("Opt"));
        assert_eq!(chips_of(&row, "Leave"), [&[Chip::Word("Del")][..]]);
        assert_eq!(
            row[..11],
            hints(InputKind::Keyboard, World::Globe, true, KeySet::Unity)[..11]
        );
    }

    #[test]
    fn the_rows_on_and_under_the_water_name_the_dive() {
        let row = |world, keys| words(&hints(InputKind::Keyboard, world, false, keys));
        let unity = row(World::OnWater, KeySet::Unity);
        assert!(unity.contains(&"Up/dive"));
        assert!(unity.contains(&"Zoom/dive"));
        let grabbed = KeySet::Minecraft {
            mouse_grabbed: true,
        };
        assert!(row(World::OnWater, grabbed).contains(&"Dive"));
        for keys in [KeySet::Unity, grabbed] {
            let under = row(World::Underwater, keys);
            assert!(!under.contains(&"Fly to") && !under.contains(&"Up/down"));
            assert!(under.contains(&"Rise/sink"));
            assert_eq!(under.last(), Some(&"Surface"));
        }
    }

    #[test]
    fn the_touch_row() {
        for world in [World::Globe, World::Region] {
            for mac in [false, true] {
                let row = hints(InputKind::Touch, world, mac, KeySet::Unity);
                assert_eq!(
                    words(&row),
                    [
                        "Forward/back",
                        "Turn",
                        "Fly to",
                        "Climb",
                        "Tilt",
                        "Sideways"
                    ],
                    "{world:?} mac {mac}"
                );
                let chips: Vec<&[Chip]> = row.iter().map(|h| h.chips).collect();
                assert_eq!(
                    chips,
                    [
                        &[Chip::WordArrows("1 finger", [Down, Up])][..],
                        &[Chip::WordArrows("1 finger", [Left, Right])],
                        &[Chip::Word("Double-tap")],
                        &[Chip::Word("Pinch")],
                        &[Chip::WordArrows("2 fingers", [Up, Down])],
                        &[Chip::WordArrows("2 fingers", [Left, Right])],
                    ]
                );
            }
        }
    }

    /// The chips name the keys the game reads: the orbit modifier and the leave key.
    #[test]
    fn the_chips_name_the_keys_the_game_reads() {
        use bevy::input::keyboard::KeyCode;

        use crate::flight_input::LEAVE_KEY;
        use crate::flight_input::unity::ORBIT_MODIFIERS;
        use crate::ui::controls_key::SWITCH_KEY;
        assert_eq!(ORBIT_MODIFIERS, [KeyCode::AltLeft, KeyCode::AltRight]);
        for (mac, name) in [(true, "Opt"), (false, "Alt")] {
            let row = hints(InputKind::Keyboard, World::Globe, mac, KeySet::Unity);
            assert_eq!(row[3].chips[0], Chip::Word(name), "mac {mac}");
            assert_eq!(row[6].chips[0], Chip::Word(name), "mac {mac}");
        }
        for switch in [TO_MINECRAFT, TO_DEFAULT] {
            assert_eq!(switch.chips, [Chip::Word("C")]);
        }
        assert_eq!(SWITCH_KEY, "c");
        assert_eq!(GUIDE.chips, [Chip::Word(crate::ui::minimap::MAP_KEY)]);
        assert_eq!(
            LEAVE_KEY,
            KeyCode::Backspace,
            "printed Bksp, and Delete on a Mac"
        );
    }

    #[test]
    fn no_left_off_keys() {
        for kind in [InputKind::Keyboard, InputKind::Touch] {
            for world in [World::Globe, World::Region] {
                for mac in [false, true] {
                    let row = hints(kind, world, mac, KeySet::Unity);
                    assert!(!row.is_empty(), "{kind:?} {world:?} mac {mac}");
                    // (The Minecraft controls name `Esc`, which frees their grabbed mouse.)
                    for chip in row.iter().flat_map(|h| h.chips) {
                        let word = match chip {
                            Chip::Word(w) | Chip::WordArrows(w, _) => *w,
                            Chip::Arrow(_) | Chip::Arrows(_) => continue,
                        };
                        for left_off in ["Esc", "F12", "[", "]"] {
                            assert!(!word.contains(left_off), "{word:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_minecraft_rows() {
        let free = KeySet::Minecraft {
            mouse_grabbed: false,
        };
        let grabbed = KeySet::Minecraft {
            mouse_grabbed: true,
        };
        let row = hints(InputKind::Keyboard, World::Globe, false, free);
        assert_eq!(
            words(&row),
            [
                "Move",
                "Up",
                "Down",
                "Sprint",
                "Turn",
                "Mouse look",
                "Fly to",
                "Climb",
                "Default controls",
                "Tally",
                "Borders"
            ]
        );
        let chips: Vec<&[Chip]> = row.iter().map(|h| h.chips).collect();
        assert_eq!(
            chips,
            [
                &[
                    Chip::Word("W"),
                    Chip::Word("A"),
                    Chip::Word("S"),
                    Chip::Word("D")
                ][..],
                &[Chip::Word("Space")],
                &[Chip::Word("Shift")],
                &[Chip::Word("Ctrl"), Chip::Word("E")],
                &[Chip::Word("Alt"), Chip::Arrows(&[Left, Right, Up, Down])],
                &[Chip::Word("Click")],
                &[Chip::Word("Right-click")],
                &[Chip::Word("Scroll")],
                &[Chip::Word("C")],
                &[Chip::Word("T")],
                &[Chip::Word("B")],
            ]
        );
        // Grabbed: the mouse looks, and `Esc` frees it.
        let row = hints(InputKind::Keyboard, World::Region, true, grabbed);
        assert_eq!(
            words(&row),
            [
                "Move",
                "Up",
                "Down",
                "Sprint",
                "Turn",
                "Look",
                "Fly to",
                "Climb",
                "Free mouse",
                "Default controls",
                "Tally",
                "Flight guide",
                "Leave"
            ]
        );
        assert_eq!(
            chips_of(&row, "Turn"),
            [&[Chip::Word("Opt"), Chip::Arrows(&[Left, Right, Up, Down])][..]]
        );
        assert_eq!(chips_of(&row, "Look"), [&[Chip::Word("Mouse")][..]]);
        assert_eq!(chips_of(&row, "Free mouse"), [&[Chip::Word("Esc")][..]]);
        assert_eq!(chips_of(&row, "Leave"), [&[Chip::Word("Del")][..]]);
        // Touch keeps the gestures.
        assert_eq!(
            hints(InputKind::Touch, World::Region, false, grabbed),
            hints(InputKind::Touch, World::Region, false, KeySet::Unity)
        );
    }

    #[test]
    fn sprint_is_e_alone_where_ctrl_w_closes_the_tab() {
        assert_eq!(
            sprint_hint(false).chips,
            [Chip::Word("Ctrl"), Chip::Word("E")]
        );
        assert_eq!(sprint_hint(true).chips, [Chip::Word("E")]);
        assert_eq!(sprint_hint(true).word, "Sprint");
        // Natively, `Ctrl+W` is the game's.
        assert!(!ctrl_w_closes_tab(false) && !ctrl_w_closes_tab(true));
    }

    /// The Minecraft chips name the keys the game reads.
    #[test]
    fn the_minecraft_chips_name_the_keys_the_game_reads() {
        use bevy::input::keyboard::KeyCode;

        use crate::flight_input::minecraft::{ALT_KEYS, SPRINT_KEYS};
        use crate::ui::credits::CREDITS_KEY;
        assert_eq!(
            SPRINT_KEYS,
            [KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::KeyE],
            "printed Ctrl and E"
        );
        assert_eq!(
            ALT_KEYS,
            [KeyCode::AltLeft, KeyCode::AltRight],
            "printed Opt on a Mac and Alt elsewhere"
        );
        for (mac, name) in [(true, "Opt"), (false, "Alt")] {
            let row = hints(
                InputKind::Keyboard,
                World::Globe,
                mac,
                KeySet::Minecraft {
                    mouse_grabbed: false,
                },
            );
            assert_eq!(chips_of(&row, "Turn")[0][0], Chip::Word(name), "mac {mac}");
        }
        assert_eq!(
            CREDITS_KEY,
            KeyCode::Escape,
            "printed Esc: it frees the mouse first"
        );
    }
}
