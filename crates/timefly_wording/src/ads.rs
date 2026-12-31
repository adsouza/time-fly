//! Advertisements for the game's own shops ([`SHOPS`]) and trucking companies ([`LIVERIES`]), which
//! hang in the subways ([`City`]) and shine over Times Square.
//!
//! The ads of a year go on one sheet, each in a place of its own ([`uv`]), so that all the boards
//! of a place share a texture.

mod fr;
pub mod kiosks;
mod ko;
pub mod posters;
mod zh;

use timefly_core::deep_time::{CalendarYear, YearCe};
use timefly_core::settlement::city::sign_language::SignLanguage;
use timefly_core::transport::trucks::liveries::{LIVERIES, Livery};

use crate::shopfronts::{
    SHOPS, ShopEntry, ShopRegions, active_in_region as shop_runs_in, shop_name,
};

/// What an ad has a picture of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picture {
    Fly,
    Cup,
    Bread,
    Bagel,
    Burger,
    Fish,
    Steak,
    Scissors,
    Glasses,
    Tooth,
    Pulse,
    Bicycle,
    Shoe,
    Dress,
    Hammer,
    Pencil,
    Flower,
    Coin,
    Mug,
    Music,
    Screen,
    Letter,
    Plane,
    Snail,
    Banana,
    Sock,
    Boat,
    Koala,
    Dune,
    Box,
    Feather,
    Cat,
}

/// The cities whose people the ads are for.
pub use timefly_core::transport::subway::City;

/// The language of the ads in `city`.
pub fn language(city: City) -> SignLanguage {
    match city {
        City::NewYork => SignLanguage::English,
        City::Beijing | City::Shanghai => SignLanguage::ChineseSimplified,
        City::Seoul => SignLanguage::Korean,
        City::Paris => SignLanguage::French,
    }
}

/// The region whose shops advertise in `city`.
fn region(city: City) -> ShopRegions {
    match city {
        City::NewYork => ShopRegions::NORTH_AMERICA,
        City::Beijing | City::Shanghai | City::Seoul => ShopRegions::EAST_ASIA,
        City::Paris => ShopRegions::FRANGISTAN,
    }
}

/// Who pays for an ad, by the name on the shop or on the container.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Firm {
    Shop(&'static str),
    Carrier(&'static str),
}

/// An advertisement: a firm's name, what it says, and a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ad {
    firm: Firm,
    pub line: &'static str,
    pub picture: Picture,
}

const fn shop(name: &'static str, picture: Picture, line: &'static str) -> Ad {
    Ad {
        firm: Firm::Shop(name),
        line,
        picture,
    }
}

const fn carrier(name: &'static str, picture: Picture, line: &'static str) -> Ad {
    Ad {
        firm: Firm::Carrier(name),
        line,
        picture,
    }
}

/// Containers came ashore in the first ports in 1956, and web shops' trucks later still.
const CARRIERS_FROM: CalendarYear = CalendarYear(1970);

/// A firm with more than one line has an ad for each, and they hang together ([`sheet`]).
pub const ADS: [Ad; 81] = [
    shop(
        "Bodega Nights",
        Picture::Cat,
        "Everything you forgot. Always open.",
    ),
    shop(
        "Cat-on-the-Counter Deli",
        Picture::Cat,
        "The cat has approved your sandwich.",
    ),
    shop(
        "First National Bank of Nowhere",
        Picture::Coin,
        "You can take it with you.",
    ),
    shop(
        "Trust Fall Bank",
        Picture::Coin,
        "Close your eyes. Lean back. Sign here.",
    ),
    shop(
        "Compound Disinterest",
        Picture::Coin,
        "We couldn't care less about your money.",
    ),
    shop(
        "Loan Sharks & Minnows",
        Picture::Fish,
        "Small loans. Big teeth.",
    ),
    shop(
        "Brewed Awakening",
        Picture::Cup,
        "Miss your stop? Not on our coffee.",
    ),
    shop(
        "Deja Brew",
        Picture::Cup,
        "Haven't you had this cup before?",
    ),
    shop(
        "Grounds for Divorce",
        Picture::Cup,
        "Coffee worth leaving for.",
    ),
    shop(
        "Knead for Speed",
        Picture::Bread,
        "Fresh bread, faster than this train.",
    ),
    shop("Loaf Actually", Picture::Bread, "Bread is all around."),
    shop(
        "Upper Crustacean",
        Picture::Bread,
        "Rolls for people with claws.",
    ),
    shop(
        "In Crust We Trust",
        Picture::Bread,
        "One nation, under cheese.",
    ),
    shop(
        "Hot Bagels & Lox",
        Picture::Bagel,
        "The hole is free of charge.",
    ),
    shop(
        "All-Night Chrome Diner",
        Picture::Cup,
        "Breakfast is a state of mind.",
    ),
    shop(
        "Lord of the Fries",
        Picture::Burger,
        "One portion to feed them all.",
    ),
    shop("Burger Monarch", Picture::Burger, "Long may it drip."),
    shop(
        "Cluckingham Palace",
        Picture::Burger,
        "Changing of the fryer, daily at noon.",
    ),
    shop(
        "Romaine Empire",
        Picture::Flower,
        "It wasn't built in a day. Lunch was.",
    ),
    shop(
        "Pain & Gain",
        Picture::Bread,
        "You carry the baguette. We count the lifts.",
    ),
    shop("Codfather", Picture::Fish, "An offer you can't filet."),
    shop(
        "Prime Suspects",
        Picture::Steak,
        "Our steaks have no alibi.",
    ),
    shop("Curl Up & Dye", Picture::Scissors, "You'll look alive."),
    shop(
        "Shear Madness",
        Picture::Scissors,
        "Walk in. Walk out lighter.",
    ),
    shop(
        "Buzz Kill",
        Picture::Fly,
        "Haircuts, not flies. We promise.",
    ),
    shop(
        "Specs Appeal",
        Picture::Glasses,
        "If you can read this, tell a friend who can't.",
    ),
    shop(
        "20/20 Hindsight",
        Picture::Glasses,
        "You should have come in sooner.",
    ),
    shop(
        "Brace Yourself",
        Picture::Tooth,
        "Straight teeth for crooked smiles.",
    ),
    shop(
        "The Molar Express",
        Picture::Tooth,
        "All aboard. Rinse at the next stop.",
    ),
    shop(
        "Walk-In, Limp-Out",
        Picture::Pulse,
        "No appointment. No refunds.",
    ),
    shop(
        "Mildly Urgent Care",
        Picture::Pulse,
        "We'll be with you eventually.",
    ),
    shop(
        "Dr. Feel-Okay",
        Picture::Pulse,
        "Side effects may include feeling okay.",
    ),
    shop(
        "Spoke Too Soon",
        Picture::Bicycle,
        "Bicycles for people who gave up on this train.",
    ),
    shop("Two Tired", Picture::Bicycle, "Rest your wheels with us."),
    shop("Sole Mates", Picture::Shoe, "One shoe is lonely."),
    shop(
        "Faux Pas Fashion",
        Picture::Dress,
        "Last year's look, next year.",
    ),
    shop("Seam Stress", Picture::Dress, "Relax. We'll take it in."),
    shop(
        "Nailed It",
        Picture::Hammer,
        "Results may differ from the picture.",
    ),
    shop(
        "Pen Pal-ace",
        Picture::Pencil,
        "Write to someone. They have no signal either.",
    ),
    shop(
        "In Bloom & Doom",
        Picture::Flower,
        "Flowers for every mistake.",
    ),
    shop(
        "Ale Mary",
        Picture::Mug,
        "A last-minute drink, thrown from a long way out.",
    ),
    shop(
        "The Pint of No Return",
        Picture::Mug,
        "Two stops past yours.",
    ),
    shop("Carriage Return", Picture::Letter, "Typewriters. Ding!"),
    shop(
        "His Master's Noise",
        Picture::Music,
        "A gramophone your neighbours will hear.",
    ),
    shop(
        "Crank It Up",
        Picture::Music,
        "Music at the turn of a handle.",
    ),
    shop(
        "Wire You Asking?",
        Picture::Letter,
        "Telegrams. Nosy ones too.",
    ),
    shop(
        "Short & Sweet STOP",
        Picture::Letter,
        "Say less STOP Pay less STOP",
    ),
    shop(
        "Ice to Meet You",
        Picture::Box,
        "A block a day keeps the milk okay.",
    ),
    shop("Lump Sum Coal", Picture::Box, "Warm feelings, by the ton."),
    shop(
        "Resting Portrait Face",
        Picture::Glasses,
        "Hold still. Hold still. Hold still.",
    ),
    shop(
        "Rabbit Ears",
        Picture::Screen,
        "Better pictures if you stand just there.",
    ),
    shop(
        "Static Cling",
        Picture::Screen,
        "Forty hours of snow, all year round.",
    ),
    shop(
        "Soda Pressing",
        Picture::Cup,
        "Our troubles come with a straw.",
    ),
    shop("Jet Lagged", Picture::Plane, "Be there yesterday."),
    shop(
        "Broken Record",
        Picture::Music,
        "Broken Record. Broken Record. Broken Record.",
    ),
    shop("Be Kind, Rewind", Picture::Screen, ".dniweR"),
    shop(
        "Late Fee Lounge",
        Picture::Screen,
        "Take your time. Please.",
    ),
    shop(
        "Beep Boop Pagers",
        Picture::Letter,
        "Somebody wants you. Find a phone.",
    ),
    shop(
        "Dial-Up & Pray",
        Picture::Screen,
        "Get online tonight. Or tomorrow.",
    ),
    shop(
        "Floppy Drive-Thru",
        Picture::Screen,
        "Now 1.44 times bigger.",
    ),
    shop("Fax of Life", Picture::Letter, "You can't email a feeling."),
    shop(
        "Ctrl+Alt+Repair",
        Picture::Screen,
        "Have you tried turning around?",
    ),
    shop(
        "Cracked Screen Palace",
        Picture::Screen,
        "You dropped it. We won't tell.",
    ),
    shop(
        "Dongle Emporium",
        Picture::Screen,
        "For the thing that needs the other thing.",
    ),
    shop("Byte Me", Picture::Screen, "Computers that answer back."),
    shop(
        "Kale Yeah",
        Picture::Flower,
        "It's fine. Really. It's fine.",
    ),
    shop(
        "Florist Gump",
        Picture::Flower,
        "You never know what you're gonna bouquet.",
    ),
    shop(
        "Matcha Made in Heaven",
        Picture::Cup,
        "Green with envy, or just green.",
    ),
    carrier(
        "PEPPY KOALA",
        Picture::Koala,
        "No eucalyptus. That's why she's awake.",
    ),
    carrier(
        "PEPPY KOALA",
        Picture::Koala,
        "Wakes up koalas. Imagine what it does to you.",
    ),
    carrier(
        "sahara",
        Picture::Dune,
        "Everything arrives. Some of it is sand.",
    ),
    carrier("congo", Picture::Boat, "You will get it. It meanders."),
    carrier(
        "SLOW BOAT LINES",
        Picture::Boat,
        "We'll get there. Will you?",
    ),
    carrier(
        "PROBABLY BANANAS",
        Picture::Banana,
        "We didn't open the box to check.",
    ),
    carrier("STUCK SIDEWAYS SHIPPING", Picture::Boat, "Any canal now."),
    carrier(
        "OTHER SOCK EXPRESS",
        Picture::Sock,
        "We have it. We've always had it.",
    ),
    carrier(
        "THIS SIDE UP",
        Picture::Box,
        "You're holding the train wrong.",
    ),
    carrier(
        "SNAIL MAIL OVERNIGHT",
        Picture::Snail,
        "We didn't say which night.",
    ),
    carrier(
        "FLYPAPER RECALL DEPT",
        Picture::Fly,
        "Sorry. Please stick with us.",
    ),
    carrier("HEAVY FEATHERS CO", Picture::Feather, "A ton is a ton."),
    carrier(
        "BUZZ FREIGHT",
        Picture::Fly,
        "Six legs. Two wings. Same day.",
    ),
];

impl Ad {
    fn shop(&self) -> Option<(u16, &'static ShopEntry)> {
        let Firm::Shop(name) = self.firm else {
            return None;
        };
        let id = SHOPS.iter().position(|s| s.name == name)?;
        Some((id as u16, &SHOPS[id]))
    }

    fn carrier(&self) -> Option<&'static Livery> {
        let Firm::Carrier(name) = self.firm else {
            return None;
        };
        LIVERIES.iter().find(|l| l.name == name)
    }

    pub fn name(&self) -> &'static str {
        match self.firm {
            Firm::Shop(name) | Firm::Carrier(name) => name,
        }
    }

    /// The firm's ads, in the table's order.
    fn of_firm(&self) -> impl Iterator<Item = &'static Ad> {
        let firm = self.firm;
        ADS.iter().filter(move |ad| ad.firm == firm)
    }

    /// Which of its firm's ads this is, from 0.
    fn nth(&self) -> usize {
        self.of_firm().take_while(|ad| *ad != self).count()
    }

    /// The firm's name and what the ad says, as they are printed in `city`.
    pub fn words(&self, city: City) -> [&'static str; 2] {
        let lines: &[(&str, &'static str)] = match city {
            City::NewYork => return [self.name(), self.line],
            City::Beijing | City::Shanghai => &zh::LINES,
            City::Seoul => &ko::LINES,
            City::Paris => &fr::LINES,
        };
        let shop = self.shop().map(|(id, _)| shop_name(id, language(city)));
        let mut own = lines.iter().filter(|(name, _)| *name == self.name());
        let line = own.nth(self.nth());
        [
            shop.unwrap_or(self.name()),
            line.map_or(self.line, |(_, line)| line),
        ]
    }

    /// The firm's own colours (sRGB): its sign's ground and its letters.
    pub fn colours(&self) -> [[u8; 3]; 2] {
        let shop = self.shop().map(|(_, s)| [s.sign_bg, s.sign_fg]);
        let carrier = || self.carrier().map(|l| [l.ground, l.ink]);
        shop.or_else(carrier).expect("a firm of the tables")
    }

    fn runs(&self, year: CalendarYear, region: ShopRegions) -> bool {
        match self.shop() {
            Some((id, _)) => shop_runs_in(id, YearCe(year.get().into()), region),
            None => year >= CARRIERS_FROM,
        }
    }

    /// Whether its firm belongs to a time: it wasn't there yet in 1900, or has closed since.
    fn dated(&self) -> bool {
        self.shop()
            .is_none_or(|(_, s)| s.from_ce > YearCe(1900.0) || s.until_ce.0.is_finite())
    }
}

/// The ads on a sheet: its size and an ad's (texels). The ads fill it row by row.
pub const SHEET: [u32; 2] = [2048, 1536];
pub const CELL: [u32; 2] = [512, 256];
pub const PLACES: usize = (SHEET[0] / CELL[0] * (SHEET[1] / CELL[1])) as usize;

/// The top left texel of a place on the sheet.
pub fn origin(place: usize) -> [u32; 2] {
    let columns = SHEET[0] / CELL[0];
    let k = place as u32;
    [k % columns * CELL[0], k / columns * CELL[1]]
}

/// The corners of a place on the sheet's texture, half a texel in from its edges: the top left
/// and the bottom right.
pub fn uv(place: usize) -> [[f32; 2]; 2] {
    let at = origin(place % PLACES);
    [0, 1].map(|end| {
        [0, 1].map(|k| {
            let inset = if end == 0 { 0.5 } else { CELL[k] as f32 - 0.5 };
            (at[k] as f32 + inset) / SHEET[k] as f32
        })
    })
}

/// The ads that hang in `city` in `year`, in their places: those of the time first, and the
/// others taking turns from year to year. A firm's further ads hang wherever its first one does.
/// Where there are too few, some hang in two places.
pub fn sheet(year: CalendarYear, city: City) -> Vec<&'static Ad> {
    let region = region(city);
    let firsts = ADS.iter().filter(|ad| ad.nth() == 0);
    let mut found: Vec<_> = firsts.filter(|ad| ad.runs(year, region)).collect();
    let turn = |k: usize| {
        (k as u32 ^ year.get() as u32)
            .wrapping_mul(0x9e37_79b1)
            .rotate_left(13)
    };
    let mut order: Vec<_> = (0..found.len()).collect();
    order.sort_by_key(|&k| turn(k));
    let shuffled: Vec<_> = order.iter().map(|&k| found[k]).collect();
    // At most two thirds are of the time.
    let of_time = shuffled.iter().filter(|a| a.dated()).take(PLACES * 2 / 3);
    let others = shuffled.iter().filter(|a| !a.dated());
    found = of_time.chain(others).copied().take(PLACES).collect();
    let further: Vec<_> = found.iter().flat_map(|ad| ad.of_firm().skip(1)).collect();
    found.truncate(PLACES - further.len());
    found.extend(further);
    found.sort_by_key(|ad| turn(ad.line.len() * 31 + ad.name().len()));
    found.iter().copied().cycle().take(PLACES).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const STOPS: [i32; 5] = [1920, 1929, 1950, 1991, 2026];

    #[test]
    fn every_ad_is_for_a_firm_of_the_game() {
        for (k, ad) in ADS.iter().enumerate() {
            assert!(ad.shop().is_some() || ad.carrier().is_some(), "{ad:?}");
            assert!((4..=50).contains(&ad.line.len()), "{}", ad.line);
            assert!(ADS[..k].iter().all(|a| a.line != ad.line), "{ad:?}");
        }
        let firsts = ADS.iter().filter(|a| a.nth() == 0);
        let carriers = firsts.filter(|a| a.carrier().is_some());
        assert_eq!(carriers.count(), LIVERIES.len());
    }

    #[test]
    fn a_sheet_is_full_of_different_ads_of_its_time() {
        for year in STOPS.map(CalendarYear) {
            let ads = sheet(year, City::NewYork);
            assert_eq!(ads.len(), PLACES, "{year:?}");
            for (k, ad) in ads.iter().enumerate() {
                assert!(ad.runs(year, ShopRegions::NORTH_AMERICA));
                assert!(!ads[..k].contains(ad));
            }
        }
        let has = |year, name| {
            let ads = sheet(CalendarYear(year), City::NewYork);
            ads.iter().any(|a| a.name() == name)
        };
        assert!(has(1929, "Short & Sweet STOP") && !has(2026, "Short & Sweet STOP"));
        let trucks = |year| {
            let ads = sheet(CalendarYear(year), City::NewYork);
            ads.iter().filter(|a| a.carrier().is_some()).count()
        };
        assert!(trucks(1950) == 0 && trucks(2026) >= 4);
    }

    #[test]
    fn a_firms_two_lines_hang_together_in_every_language() {
        let mut sheets = 0;
        for city in [City::NewYork, City::Paris, City::Beijing, City::Seoul] {
            for year in 1970..=2026 {
                let ads = sheet(CalendarYear(year), city);
                let koalas = ads.iter().filter(|a| a.name() == "PEPPY KOALA");
                let lines: Vec<_> = koalas.map(|a| a.words(city)[1]).collect();
                if let [first, second, ..] = lines[..] {
                    assert_ne!(first, second, "{city:?} {year}");
                    sheets += 1;
                } else {
                    assert!(lines.is_empty(), "{city:?} {year}: {lines:?}");
                }
            }
        }
        assert!(sheets > 50, "{sheets}");
    }

    #[test]
    fn beijings_ads_are_in_chinese() {
        for (name, _) in zh::LINES {
            assert!(ADS.iter().any(|a| a.name() == name), "{name}");
        }
        for ad in &ADS {
            let [name, line] = ad.words(City::Beijing);
            assert!(!line.is_ascii() && line.chars().count() <= 16, "{line}");
            assert!(ad.shop().is_none() || !name.is_ascii(), "{name}");
            assert_eq!(ad.words(City::NewYork), [ad.name(), ad.line]);
        }
        for year in [1991, 2026].map(CalendarYear) {
            let ads = sheet(year, City::Beijing);
            assert_eq!(ads.len(), PLACES);
            let mut names: Vec<_> = ads.iter().map(|a| a.name()).collect();
            names.sort_unstable();
            names.dedup();
            assert!(names.len() >= 16, "{year:?}: {}", names.len());
        }
    }

    #[test]
    fn paris_has_ads_in_french_since_1900() {
        for (name, _) in fr::LINES {
            assert!(ADS.iter().any(|a| a.name() == name), "{name}");
        }
        for ad in &ADS {
            let [_, line] = ad.words(City::Paris);
            assert!((4..=52).contains(&line.chars().count()), "{line}");
            assert_ne!(line, ad.line);
        }
        for year in [1900, 1950, 1974, 1991, 2026].map(CalendarYear) {
            let ads = sheet(year, City::Paris);
            let mut names: Vec<_> = ads.iter().map(|a| a.name()).collect();
            names.sort_unstable();
            names.dedup();
            assert!(names.len() >= 12, "{year:?}: {}", names.len());
        }
    }

    #[test]
    fn seouls_ads_are_in_korean() {
        for (name, _) in ko::LINES {
            assert!(ADS.iter().any(|a| a.name() == name), "{name}");
        }
        let hangul = |s: &str| s.chars().any(|c| ('가'..='힣').contains(&c));
        for ad in &ADS {
            let [_, line] = ad.words(City::Seoul);
            assert!(hangul(line) && line.chars().count() <= 22, "{line}");
        }
        for year in [1974, 1991, 2026].map(CalendarYear) {
            assert_eq!(sheet(year, City::Seoul).len(), PLACES);
        }
    }

    #[test]
    fn the_places_do_not_overlap() {
        for k in 0..PLACES {
            let [x, y] = origin(k);
            assert!(x + CELL[0] <= SHEET[0] && y + CELL[1] <= SHEET[1]);
            let [[u0, v0], [u1, v1]] = uv(k);
            assert!(0.0 < u0 && u0 < u1 && u1 < 1.0 && 0.0 < v0 && v0 < v1 && v1 < 1.0);
            assert!((0..k).all(|j| origin(j) != [x, y]));
        }
    }
}
