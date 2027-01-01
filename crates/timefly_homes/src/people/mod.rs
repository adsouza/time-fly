//! The people in a home: who is in, and what they are at, by what stands there and when
//! ([`household`]); those who work and buy in a shop ([`staff`]); those round the fire of a camp
//! ([`campfire`]); which few have a baby ([`babies`]); what they wear ([`dress`], [`furs`]); and how they hold themselves and move at it
//! ([`pose`]).
//!
//! Someone's own axes are [`timefly_people`]'s: x ahead, y up and z to their right.

mod babies;
pub mod campfire;
mod dress;
mod furs;
mod household;
mod pose;
mod staff;
#[cfg(test)]
mod tests;

pub use crate::parts::{Perch, Table, To};

pub(crate) use household::household;
pub use pose::{CUTS, Noise, Person, Printed, Prop, Shape};
pub(crate) use staff::staff;

/// What someone in a room is doing.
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
    /// Behind a counter.
    Serve,
    /// Before it, till they are served.
    Wait,
    /// Among the goods.
    Browse,
    /// Cutting someone's hair.
    Trim,
    /// Having it cut, under a cape.
    Groomed,
    /// Seeing to someone's teeth.
    Treat,
    /// Having them seen to.
    Treated,
    /// Iron on an anvil.
    Hammer,
    /// Meat on a block.
    Chop,
    /// A pot on the wheel.
    Throw,
    /// Their palms at a fire.
    Warm,
    /// With whoever is by them.
    Talk,
    /// A tool from a stone.
    Knap,
}

impl Doing {
    pub const ALL: [Doing; 25] = [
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
        Doing::Serve,
        Doing::Wait,
        Doing::Browse,
        Doing::Trim,
        Doing::Groomed,
        Doing::Treat,
        Doing::Treated,
        Doing::Hammer,
        Doing::Chop,
        Doing::Throw,
        Doing::Warm,
        Doing::Talk,
        Doing::Knap,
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
            Doing::Serve => "serve",
            Doing::Wait => "wait",
            Doing::Browse => "browse",
            Doing::Trim => "trim",
            Doing::Groomed => "groomed",
            Doing::Treat => "treat",
            Doing::Treated => "treated",
            Doing::Hammer => "hammer",
            Doing::Chop => "chop",
            Doing::Throw => "throw",
            Doing::Warm => "warm",
            Doing::Talk => "talk",
            Doing::Knap => "knap",
        }
    }
}
