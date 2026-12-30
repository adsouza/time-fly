//! The colours that countries and cities surface their cycle lanes in (Tony, 2026-12-30: "the real
//! colors for more countries"), beside the ones the street packs tell ([`Style`]: red in the
//! Netherlands and Belgium, green in North America).
//!
//! Most are from F. Autelitano and F. Giuliani, "Colored bicycle lanes and intersection
//! treatments: International overview and best practices" (J. Traffic and Transportation
//! Engineering 8(3), 2021), with its national codes; the rest say theirs. Few countries colour
//! every lane, and the maps don't tell which have it, so a country's lanes all take its usual
//! colour. A country with no usual one has none here: England leaves it to each council (Active
//! Travel England), and China's differ by city.
//!
//! [`Style`]: super::street_detail::Style

/// A cycle lane's colour.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LaneColour {
    Red,
    Green,
    Blue,
}

/// Where a place's cycle lanes are coloured, and how.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct CycleColours {
    /// Its lanes and tracks along streets.
    pub lanes: Option<LaneColour>,
    /// Where they run on across a side street, if not as the lane does.
    pub crossings: Option<LaneColour>,
    /// Whether its paths away from streets take the lanes' colour too.
    pub paths: bool,
}

impl CycleColours {
    const PLAIN: Self = Self {
        lanes: None,
        crossings: None,
        paths: false,
    };

    const fn lanes(colour: LaneColour) -> Self {
        Self {
            lanes: Some(colour),
            ..Self::PLAIN
        }
    }

    const fn crossings(self, colour: LaneColour) -> Self {
        Self {
            crossings: Some(colour),
            ..self
        }
    }

    const fn paths(self) -> Self {
        Self {
            paths: true,
            ..self
        }
    }
}

const RED: CycleColours = CycleColours::lanes(LaneColour::Red);
const GREEN: CycleColours = CycleColours::lanes(LaneColour::Green);
const BLUE: CycleColours = CycleColours::lanes(LaneColour::Blue);
const BLUE_CROSSINGS: CycleColours = CycleColours::PLAIN.crossings(LaneColour::Blue);

/// The cities (with their country, as `data/culture/cities/cities.json` names both) that differ
/// from their country.
pub(super) const CITIES: &[(&str, &str, CycleColours)] = &[
    // Green lanes since 2018, red where cars cross them (Senate of Berlin; Munich's report of
    // its own red lanes says so of Berlin).
    ("Berlin", "Germany", GREEN.crossings(LaneColour::Red)),
    ("Vienna", "Austria", GREEN.crossings(LaneColour::Red)),
    ("Malmo", "Sweden", BLUE_CROSSINGS),
    // Andalusia's and Zaragoza's are green, most of Spain's red.
    ("Cadiz", "Spain", GREEN),
    ("Seville", "Spain", GREEN),
    ("Zaragoza", "Spain", GREEN),
    // Paris leaves its asphalt as it is; Toulouse's turn brick red (Toulouse Métropole).
    ("Paris", "France", CycleColours::PLAIN),
    ("Toulouse", "France", RED),
];

/// The countries' (as `data/culture/cities/cities.json` names them).
const COUNTRIES: &[(&str, CycleColours)] = &[
    ("Argentina", GREEN),
    ("Austria", RED),
    ("Brazil", RED.paths()),
    ("Chile", BLUE),
    ("Colombia", RED.paths()),
    // Grey tracks, blue across the junctions since Copenhagen's first of 1981 (Trafitec).
    ("Denmark", BLUE_CROSSINGS),
    ("France", GREEN),
    ("Germany", RED),
    // The National Transport Authority's red asphalt for off-road urban cycleways (2023).
    ("Ireland", RED.paths()),
    ("Italy", RED),
    // Blue lanes in the national guideline (Ministry of Land, Infrastructure and Transport).
    ("Japan", BLUE),
    ("Netherlands", RED.paths()),
    ("Norway", RED),
    ("Philippines", GREEN),
    // Preferably red, on paths and at crossings alike (Warsaw's standards of 2016).
    ("Poland", RED.paths()),
    ("Republic of Korea", RED),
    // The Land Transport Authority coats its cycling paths red.
    ("Singapore", RED.paths()),
    ("Slovakia", GREEN),
    ("Spain", RED),
    ("Sweden", RED),
    // Red only where it is dangerous.
    (
        "Switzerland",
        CycleColours::PLAIN.crossings(LaneColour::Red),
    ),
    // Blue at crossings by the regulation of 2019, and wherever else a lane is painted.
    ("Turkey", BLUE),
];

/// The colours of the cycle lanes of the city `name` in `country` today.
pub fn cycle_colours(name: &str, country: &str) -> CycleColours {
    let city = CITIES.iter().find(|&&(n, c, _)| n == name && c == country);
    city.map(|c| c.2)
        .or_else(|| COUNTRIES.iter().find(|c| c.0 == country).map(|c| c.1))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settlement::recorded::shipped_cities;

    #[test]
    fn every_place_listed_is_in_the_city_table() {
        for (name, country, _) in CITIES {
            let found = |c: &crate::settlement::recorded::RecordedCity| {
                c.name == *name && c.country == *country
            };
            assert!(shipped_cities().iter().any(found), "{name}, {country}");
        }
        for (country, _) in COUNTRIES {
            let found = shipped_cities().iter().any(|c| c.country == *country);
            assert!(found, "{country}");
        }
    }

    #[test]
    fn a_city_can_differ_from_its_country() {
        assert_eq!(
            cycle_colours("Munich", "Germany").lanes,
            Some(LaneColour::Red)
        );
        let berlin = cycle_colours("Berlin", "Germany");
        assert_eq!(berlin.lanes, Some(LaneColour::Green));
        assert_eq!(berlin.crossings, Some(LaneColour::Red));
        assert_eq!(cycle_colours("Paris", "France").lanes, None);
        assert_eq!(
            cycle_colours("London", "United Kingdom"),
            CycleColours::default()
        );
    }
}
