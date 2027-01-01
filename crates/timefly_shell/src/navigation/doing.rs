//! The words under a long hold's line: what the region being waited for is at. The work
//! reports itself as a [`Step`] ([`crate::region::RegionDoing`]); here each gets a few words
//! that hold for any age, from the bare rock of the Precambrian to a modern city.

use timefly_core::work::{Doing, Step};

/// What `step` is called.
pub const fn step_text(step: Step) -> &'static str {
    match step {
        Step::World => "Downloading the world",
        Step::Maps => "Unrolling the maps",
        Step::Continents => "Measuring the continents",
        Step::Courses => "Tracing the great rivers",
        Step::Slopes => "Finding the way downhill",
        Step::Rain => "Letting the rain fall",
        Step::Rivers => "Gathering the streams",
        Step::LakeBeds => "Sounding the lakes",
        Step::Climate => "Checking the climate",
        Step::Hills => "Raising the hills",
        Step::Valleys => "Winding the rivers through",
        Step::Ground => "Shaping the ground",
        Step::Fields => "Laying out the land",
        Step::Finish => "Adding the finishing touches",
    }
}

/// The line for `doing`: its step, and how far along a counted one is.
pub fn doing_text(doing: Doing) -> String {
    let step = step_text(doing.step);
    match doing.percent {
        Some(percent) => format!("{step}\u{2026} {percent}%"),
        None => format!("{step}\u{2026}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_step_has_words_of_its_own() {
        let words: std::collections::HashSet<_> =
            Step::ALL.into_iter().map(|step| step_text(step)).collect();
        assert_eq!(words.len(), Step::ALL.len());
        // The line above is about 25 characters a row on a phone, so this fits one row of it.
        assert!(words.iter().all(|words| (8..=28).contains(&words.len())));
    }

    #[test]
    fn a_counted_step_says_how_far_it_is() {
        assert_eq!(doing_text(Step::Rain.into()), "Letting the rain fall…");
        assert_eq!(
            doing_text(Doing::counted(Step::Ground, 1, 2)),
            "Shaping the ground… 50%"
        );
    }
}
