//! A limit on what one lookup may examine.
//!
//! The game asks "what stands near this spot?" for every plant, boulder and house it places,
//! millions of times a region, so a lookup must read the few items filed under the squares round
//! the spot and never a region's whole list. One that did (whether a spot lies in a landmark's
//! precinct) read some 4,900 items a time round Turin, nearly all of them the Alps' ropeway
//! towers, and took up most of a seven-minute test (2026-12-23).
//!
//! Time says little on a busy test runner, so [`examined`] counts. Every such lookup walks its
//! items through it, and wherever debug assertions are on (every test build), one that examines
//! more than [`MOST_EXAMINED`] panics with its name.

/// The most items one lookup may examine. The most any test's lookup needed was some 340, among
/// a dense city's surveyed outlines (2026-12-23).
pub const MOST_EXAMINED: usize = 1_000;

/// `items`, which the lookup `name` walks through to answer once: panics past
/// [`MOST_EXAMINED`] of them where debug assertions are on, and is `items` itself elsewhere.
#[cfg(debug_assertions)]
pub fn examined<I: IntoIterator>(name: &'static str, items: I) -> impl Iterator<Item = I::Item> {
    items.into_iter().enumerate().map(move |(k, item)| {
        assert!(
            k < MOST_EXAMINED,
            "the lookup `{name}` examines more than {MOST_EXAMINED} items for one answer: \
             file them under squares of the ground and read only those round the spot"
        );
        item
    })
}

/// `items` itself: only builds with debug assertions count.
#[cfg(not(debug_assertions))]
pub fn examined<I: IntoIterator>(_: &'static str, items: I) -> impl Iterator<Item = I::Item> {
    items.into_iter()
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;

    #[test]
    fn a_lookup_may_examine_up_to_the_limit() {
        assert_eq!(examined("all", 0..MOST_EXAMINED).count(), MOST_EXAMINED);
        // One that finds its answer early examines only what it read.
        assert!(examined("first", 0..).any(|k| k == 3));
    }

    #[test]
    #[should_panic(expected = "the lookup `whole region` examines more than")]
    fn a_lookup_past_the_limit_panics_with_its_name() {
        examined("whole region", 0..=MOST_EXAMINED).for_each(drop);
    }
}
