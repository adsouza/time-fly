//! The key strip's one table: which keycap chips and word each hint shows, per input kind, world
//! and platform (key strip design, owner's wording). Pure, so a unit test per platform and world
//! lists exactly the entries the design gives.

use crate::ui::throttle::Direction;

/// One keycap chip.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Chip {
    /// One drawn arrow (the UI font has no arrow glyphs).
    Arrow(Direction),
    /// Two drawn arrows in one chip (`[↑↓]`).
    Arrows([Direction; 2]),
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

/// Which world shows the fly.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum World {
    Globe,
    Region,
}

use Chip::{Arrow, Arrows, Word, WordArrows};
use Direction::{Down, Left, Right, Up};

const fn hint(chips: &'static [Chip], word: &'static str) -> Hint {
    Hint { chips, word }
}

/// The keys (owner's wording), with the climb modifier and the leave key per platform.
const TURN: Hint = hint(&[Arrow(Left), Arrow(Right)], "Turn");
const PITCH: Hint = hint(&[Arrow(Up), Arrow(Down)], "Pitch");
const CRUISE: Hint = hint(&[Word("Shift"), Arrows([Up, Down])], "Cruise");
/// The throttle keys' altitude modifier (`crate::flight_input::altitude_modifiers`): `Alt`,
/// printed `Opt`, on a Mac.
const CLIMB_MAC: Hint = hint(&[Word("Opt"), Arrows([Up, Down])], "Climb");
const CLIMB_OTHER: Hint = hint(&[Word("Ctrl"), Arrows([Up, Down])], "Climb");
const STRAFE: Hint = hint(&[Word("Shift"), Arrows([Left, Right])], "Strafe");
const STOP: Hint = hint(&[Word("Space")], "Stop");
const LOOK: Hint = hint(&[Word("Drag")], "Look");
const FLY_TO: Hint = hint(&[Word("2×Click")], "Fly to");
const BORDERS: Hint = hint(&[Word("B")], "Borders");
const SCROLL: Hint = hint(&[Word("Scroll")], "Climb");
/// `Backspace` (`crate::region::navigate::LEAVE_KEY`), which Mac keyboards print `Delete`.
const LEAVE_MAC: Hint = hint(&[Word("Del")], "Leave");
const LEAVE_OTHER: Hint = hint(&[Word("Bksp")], "Leave");

/// The gestures (`crate::flight_input`'s touch controls).
const TOUCH: [Hint; 6] = [
    hint(&[Word("1 finger drag")], "Turn & look"),
    hint(&[Word("Spread")], "Forward"),
    hint(&[Word("Pinch")], "Back"),
    hint(&[WordArrows("2 fingers", [Up, Down])], "Climb"),
    hint(&[WordArrows("2 fingers", [Left, Right])], "Sideways"),
    hint(&[Word("Double-tap")], "Fly to"),
];

/// The strip's hints, in order, for the input kind, the world and whether this is a Mac
/// (`crate::flight_input::platform_is_mac`). `Leave` shows only in a region.
pub fn hints(kind: InputKind, world: World, mac: bool) -> Vec<Hint> {
    match kind {
        InputKind::Touch => TOUCH.to_vec(),
        InputKind::Keyboard => {
            let climb = if mac { CLIMB_MAC } else { CLIMB_OTHER };
            let mut row = vec![
                TURN, PITCH, CRUISE, climb, STRAFE, STOP, LOOK, FLY_TO, SCROLL,
            ];
            if world == World::Region {
                row.push(if mac { LEAVE_MAC } else { LEAVE_OTHER });
            } else {
                row.push(BORDERS);
            }
            row
        }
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
        let row = hints(InputKind::Keyboard, World::Globe, true);
        assert_eq!(
            words(&row),
            [
                "Turn", "Pitch", "Cruise", "Climb", "Strafe", "Stop", "Look", "Fly to", "Climb",
                "Borders"
            ]
        );
        let chips: Vec<&[Chip]> = row.iter().map(|h| h.chips).collect();
        assert_eq!(
            chips,
            [
                &[Chip::Arrow(Left), Chip::Arrow(Right)][..],
                &[Chip::Arrow(Up), Chip::Arrow(Down)],
                &[Chip::Word("Shift"), Chip::Arrows([Up, Down])],
                &[Chip::Word("Opt"), Chip::Arrows([Up, Down])],
                &[Chip::Word("Shift"), Chip::Arrows([Left, Right])],
                &[Chip::Word("Space")],
                &[Chip::Word("Drag")],
                &[Chip::Word("2×Click")],
                &[Chip::Word("Scroll")],
                &[Chip::Word("B")],
            ]
        );
    }

    #[test]
    fn the_windows_region_keyboard_row() {
        let row = hints(InputKind::Keyboard, World::Region, false);
        assert_eq!(
            words(&row),
            [
                "Turn", "Pitch", "Cruise", "Climb", "Strafe", "Stop", "Look", "Fly to", "Climb",
                "Leave"
            ]
        );
        assert_eq!(row[3].chips, [Chip::Word("Ctrl"), Chip::Arrows([Up, Down])]);
        assert_eq!(row[9].chips, [Chip::Word("Bksp")]);
        // The last hint follows the active world.
        let globe = hints(InputKind::Keyboard, World::Globe, false);
        assert_eq!(globe[..9], row[..9]);
        assert_eq!(globe[9], BORDERS);
    }

    #[test]
    fn the_mac_region_reads_del() {
        let row = hints(InputKind::Keyboard, World::Region, true);
        assert_eq!(row.len(), 10);
        assert_eq!(row[3].chips[0], Chip::Word("Opt"));
        assert_eq!(chips_of(&row, "Leave"), [&[Chip::Word("Del")][..]]);
        assert_eq!(
            row[..9],
            hints(InputKind::Keyboard, World::Globe, true)[..9]
        );
    }

    #[test]
    fn the_touch_row() {
        for world in [World::Globe, World::Region] {
            for mac in [false, true] {
                let row = hints(InputKind::Touch, world, mac);
                assert_eq!(
                    words(&row),
                    [
                        "Turn & look",
                        "Forward",
                        "Back",
                        "Climb",
                        "Sideways",
                        "Fly to"
                    ],
                    "{world:?} mac {mac}"
                );
                let chips: Vec<&[Chip]> = row.iter().map(|h| h.chips).collect();
                assert_eq!(
                    chips,
                    [
                        &[Chip::Word("1 finger drag")][..],
                        &[Chip::Word("Spread")],
                        &[Chip::Word("Pinch")],
                        &[Chip::WordArrows("2 fingers", [Up, Down])],
                        &[Chip::WordArrows("2 fingers", [Left, Right])],
                        &[Chip::Word("Double-tap")],
                    ]
                );
            }
        }
    }

    /// The chips name the keys the game reads: the throttle keys' altitude modifier and the
    /// leave key.
    #[test]
    fn the_chips_name_the_keys_the_game_reads() {
        use bevy::input::keyboard::KeyCode;

        use crate::flight_input::altitude_modifiers;
        use crate::region::navigate::LEAVE_KEY;
        for (mac, modifier, name) in [
            (true, KeyCode::AltLeft, "Opt"),
            (false, KeyCode::ControlLeft, "Ctrl"),
        ] {
            assert_eq!(altitude_modifiers(mac)[0], modifier);
            let row = hints(InputKind::Keyboard, World::Globe, mac);
            assert_eq!(row[3].chips[0], Chip::Word(name), "mac {mac}");
        }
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
                    let row = hints(kind, world, mac);
                    assert!(!row.is_empty(), "{kind:?} {world:?} mac {mac}");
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
}
