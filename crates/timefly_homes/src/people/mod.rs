//! The people in a home: who is in, and what they are at, by what stands there and when
//! ([`household`]); what they wear ([`dress`]); and how they hold themselves and move at it
//! ([`pose`]).
//!
//! Someone's own axes are [`timefly_geom::people`]'s: x ahead, y up and z to their right.

mod dress;
mod household;
mod pose;
#[cfg(test)]
mod tests;

use bevy_math::{Vec2, Vec3};

use crate::patch::Tint;

pub(crate) use household::household;
pub use pose::{Person, Prop, Shape};

/// Somewhere at a piece of furniture for someone to be, in the piece's axes.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Perch {
    /// The floor under their hips; in a bed the top of the sheet at its head.
    pub at: Vec3,
    /// The way they face across the floor; in a bed the way to its foot.
    pub front: Vec2,
    pub to: To,
}

/// What a [`Perch`] is for, with heights over the floor and how far ahead things are (m).
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum To {
    /// A seat this high, with nothing before it.
    Sit(f32),
    Table {
        seat: f32,
        table: Table,
    },
    Desk {
        seat: f32,
        table: Table,
        /// How far ahead the keys of its computer are, if it has one.
        keys: Option<f32>,
    },
    Piano {
        seat: f32,
        keys: Vec2,
    },
    /// On the floor or a cushion this high, with their legs crossed.
    Ground {
        seat: f32,
        table: Option<Table>,
    },
    /// Likewise, before a fire this far ahead and this high.
    Fire(Vec2),
    /// On their feet before a pot, whose rim is there from between their feet.
    Stove(Vec3),
    /// Lying, under a cover of this colour that is this high over the sheet, for so long as it is.
    Bed {
        long: f32,
        cover: f32,
        colour: Tint,
    },
}

/// A table's top, and how far ahead its edge is.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Table {
    pub top: f32,
    pub edge: f32,
}

/// What someone at home is doing.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Doing {
    /// A game on the television.
    Play,
    Watch,
    Cook,
    /// Holding something over a fire.
    Roast,
    Eat,
    Read,
    Write,
    /// At a computer.
    Type,
    /// The piano.
    Music,
    Mend,
    Sleep,
    /// Awake in bed.
    Rest,
}

impl Doing {
    pub const ALL: [Doing; 12] = [
        Doing::Play,
        Doing::Watch,
        Doing::Cook,
        Doing::Roast,
        Doing::Eat,
        Doing::Read,
        Doing::Write,
        Doing::Type,
        Doing::Music,
        Doing::Mend,
        Doing::Sleep,
        Doing::Rest,
    ];

    pub fn in_bed(self) -> bool {
        matches!(self, Doing::Sleep | Doing::Rest)
    }

    /// What it is called in the picture tour.
    pub fn name(self) -> &'static str {
        match self {
            Doing::Play => "play",
            Doing::Watch => "watch",
            Doing::Cook => "cook",
            Doing::Roast => "roast",
            Doing::Eat => "eat",
            Doing::Read => "read",
            Doing::Write => "write",
            Doing::Type => "type",
            Doing::Music => "music",
            Doing::Mend => "mend",
            Doing::Sleep => "sleep",
            Doing::Rest => "rest",
        }
    }
}
