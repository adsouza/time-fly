//! The ads on the LinkNYC kiosks' screens (Tony, 2026-12-29: "rotating ads for the phony companies
//! in the game (street-front establishments + Tijara Tides, Ocean Circus, Congo & Sahara)").
//!
//! The shops say what they say in the subway ([`ADS`]), but for those that joke about the train.
//! The four big lines have every third ad between them.

use super::{ADS, Ad, City, Picture, region};
use timefly_core::deep_time::CalendarYear;

/// An ad on a kiosk's screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KioskAd {
    pub name: &'static str,
    pub line: &'static str,
    pub picture: Picture,
    /// The ground and the letters (sRGB).
    pub colours: [[u8; 3]; 2],
}

/// What the shops say on the sidewalk that say something about the train below.
const UP_HERE: [(&str, &str); 6] = [
    (
        "Brewed Awakening",
        "You looked tired from across the street.",
    ),
    (
        "Knead for Speed",
        "Fresh bread, faster than the light can change.",
    ),
    ("The Molar Express", "All aboard. Rinse and spit."),
    (
        "Spoke Too Soon",
        "Bicycles for people who gave up on the bus.",
    ),
    ("Pen Pal-ace", "Write to someone. They'd never expect it."),
    ("The Pint of No Return", "Turn around. No, the other way."),
];

const CREAM: [u8; 3] = [252, 240, 214];

const fn big(
    name: &'static str,
    picture: Picture,
    line: &'static str,
    colours: [[u8; 3]; 2],
) -> KioskAd {
    KioskAd {
        name,
        line,
        picture,
        colours,
    }
}

/// The ships' lines wear their own colours: red like the big top, and the sea's green.
const CIRCUS: [[u8; 3]; 2] = [[196, 36, 44], CREAM];
const TIDES: [[u8; 3]; 2] = [[12, 84, 88], CREAM];
/// The trucks' lines have their liveries' ([`super::LIVERIES`]).
const SAHARA: [[u8; 3]; 2] = [[40, 64, 92], [240, 238, 230]];
const CONGO: [[u8; 3]; 2] = [[196, 154, 104], [34, 32, 30]];

/// The four big lines' ads, in turn.
const BIG: [KioskAd; 12] = [
    big(
        "OCEAN CIRCUS",
        Picture::Boat,
        "Run away with the circus. By sea.",
        CIRCUS,
    ),
    big(
        "sahara",
        Picture::Dune,
        "Everything arrives. Some of it is sand.",
        SAHARA,
    ),
    big(
        "TIJARA TIDES",
        Picture::Boat,
        "It's all on the ship. Probably at the bottom.",
        TIDES,
    ),
    big(
        "congo",
        Picture::Boat,
        "You will get it. It meanders.",
        CONGO,
    ),
    big(
        "OCEAN CIRCUS",
        Picture::Fish,
        "Three rings. Nine decks. One slide.",
        CIRCUS,
    ),
    big(
        "sahara",
        Picture::Box,
        "Two-day delivery. Three, by camel.",
        SAHARA,
    ),
    big(
        "TIJARA TIDES",
        Picture::Box,
        "Your other shoe is on the next boat.",
        TIDES,
    ),
    big("congo", Picture::Box, "Same river. Different box.", CONGO),
    big(
        "OCEAN CIRCUS",
        Picture::Feather,
        "The clowns can swim. We checked.",
        CIRCUS,
    ),
    big(
        "sahara",
        Picture::Coin,
        "Free returns. Bring water.",
        SAHARA,
    ),
    big(
        "TIJARA TIDES",
        Picture::Banana,
        "Moving the world, one banana at a time.",
        TIDES,
    ),
    big(
        "congo",
        Picture::Snail,
        "Tracked every bend of the way.",
        CONGO,
    ),
];

impl From<&Ad> for KioskAd {
    fn from(ad: &Ad) -> Self {
        let own = UP_HERE.iter().find(|(name, _)| *name == ad.name());
        Self {
            name: ad.name(),
            line: own.map_or(ad.line, |(_, line)| line),
            picture: ad.picture,
            colours: ad.colours(),
        }
    }
}

/// The shops' ads that run in New York in `year`.
fn shops(year: CalendarYear) -> impl Iterator<Item = &'static Ad> {
    let region = region(City::NewYork);
    let runs = move |ad: &&Ad| ad.shop().is_some() && ad.runs(year, region);
    ADS.iter().filter(runs)
}

/// The `k`th ad in turn in `year`.
pub fn kiosk_ad(k: usize, year: CalendarYear) -> KioskAd {
    if k % 3 == 1 {
        return BIG[k / 3 % BIG.len()];
    }
    let shops: Vec<_> = shops(year).collect();
    // The table has its bakers, its barbers and its bars in rows: go through it in strides.
    let nth = k - (k + 1) / 3;
    let stride = [17, 13, 11, 7, 1]
        .into_iter()
        .find(|s| shops.len() % s != 0 || *s == 1);
    shops[nth * stride.unwrap_or(1) % shops.len()].into()
}

/// Every ad that the kiosks may show in `year`.
pub fn kiosk_ads(year: CalendarYear) -> Vec<KioskAd> {
    BIG.into_iter()
        .chain(shops(year).map(KioskAd::from))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::transport::trucks::liveries::LIVERIES;

    #[test]
    fn the_big_lines_take_every_third_turn_and_every_shop_has_one() {
        let now = CalendarYear::PRESENT;
        let all = kiosk_ads(now);
        assert!(all.len() > 45, "{}", all.len());
        let turns: Vec<_> = (0..3 * all.len()).map(|k| kiosk_ad(k, now)).collect();
        for ad in &all {
            assert!(turns.contains(ad), "{}", ad.name);
        }
        let big = |ad: &KioskAd| BIG.contains(ad);
        assert!(
            turns
                .as_chunks::<3>()
                .0
                .iter()
                .all(|t| !big(&t[0]) && big(&t[1]) && !big(&t[2]))
        );
        for pair in turns.windows(2) {
            assert_ne!(pair[0].name, pair[1].name);
        }
        let names: Vec<_> = turns[..12]
            .iter()
            .filter(|a| big(a))
            .map(|a| a.name)
            .collect();
        assert_eq!(names, ["OCEAN CIRCUS", "sahara", "TIJARA TIDES", "congo"]);
    }

    #[test]
    fn nobody_up_here_talks_about_the_train() {
        for ad in kiosk_ads(CalendarYear::PRESENT) {
            assert!(
                !ad.line.contains("train") && !ad.line.contains("stop"),
                "{ad:?}"
            );
            assert!((4..=50).contains(&ad.line.len()), "{}", ad.line);
        }
        for (name, _) in UP_HERE {
            assert!(ADS.iter().any(|a| a.name() == name), "{name}");
        }
    }

    #[test]
    fn the_trucks_lines_have_their_own_colours() {
        for ad in BIG {
            if let Some(livery) = LIVERIES.iter().find(|l| l.name == ad.name) {
                assert_eq!(ad.colours, [livery.ground, livery.ink]);
            }
        }
    }
}
