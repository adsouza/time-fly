//! Pure regional kit-family and style dispatchers extracted from regional builders to break
//! the `coverage`/`styles` <-> regional modules import cycle.

pub mod africa {
    use crate::deep_time::YearsBp;
    use crate::geo::{GeoDir, geo_to_latlon};
    /// The family the coverage table names for most of Africa south of the Sahara.
    pub const ROW_FAMILY: &str = "african-round-house";
    /// Round houses of the savanna and the Great Lakes, square ones among them from
    /// [`COLONIAL_FROM`].
    pub const ROUND_FAMILY: &str = "african-homestead";
    /// The Ethiopian highlands' tukuls and stone houses.
    pub const ETHIOPIAN_FAMILY: &str = "ethiopian-highland";
    /// The forest's rectangular houses under steep thatch.
    pub const FOREST_FAMILY: &str = "african-forest";

    /// From 1900 (game years before present): square houses and corrugated iron.
    pub const COLONIAL_FROM: YearsBp = YearsBp(126.0);
    /// From 1960: a few houses of concrete block.
    pub const CONCRETE_FROM: YearsBp = YearsBp(66.0);

    /// How a homestead's houses were built. Bounded art directions, not borders.
    #[derive(Copy, Clone, Debug, PartialEq, Eq)]
    pub enum Zone {
        /// Round houses of mud or wattle and daub under conical thatch.
        Round,
        /// The Ethiopian and Eritrean highlands' tukuls, of stone in the north.
        Ethiopia,
        /// Rectangular houses under steep gabled thatch: the Congo basin's forest and its southern
        /// fringe (Kongo, Kuba, Luba), and West Africa's forest from the Kru coast to the Niger
        /// delta.
        Forest,
    }

    impl Zone {
        /// The zone at (`lat`, `lon`) in degrees.
        pub fn at(lat: f64, lon: f64) -> Zone {
            let patch = |south: f64, north: f64, west: f64, east: f64| {
                (south..=north).contains(&lat) && (west..=east).contains(&lon)
            };
            if patch(6.0, 16.0, 36.0, 40.8) || patch(7.0, 10.0, 40.8, 43.0) {
                Zone::Ethiopia
            } else if patch(-8.0, 4.5, 9.0, 27.5)
                || patch(3.2, 7.2, 8.4, 12.0)
                || patch(4.0, 6.5, -11.5, -6.5)
                || patch(4.0, 7.6, -6.5, 6.5)
                || patch(4.0, 6.8, 6.5, 9.0)
            {
                Zone::Forest
            } else {
                Zone::Round
            }
        }

        fn family(self) -> &'static str {
            match self {
                Zone::Round => ROUND_FAMILY,
                Zone::Ethiopia => ETHIOPIAN_FAMILY,
                Zone::Forest => FOREST_FAMILY,
            }
        }
    }

    /// Whether (`lat`, `lon`) lies in Africa south of the Sahara (the round-house family's rows in
    /// the Americas keep it, as does Madagascar).
    pub(crate) fn in_africa(lat: f64, lon: f64) -> bool {
        (-36.0..=21.0).contains(&lat)
            && (-18.0..=52.0).contains(&lon)
            && !(lon > 42.5 && lat < -11.0)
    }

    /// The family the coverage row `row` gives a site at `geo`: in Africa, the [`Zone`]'s for the
    /// round-house row; else the row's.
    pub fn family_for(row: &'static str, geo: GeoDir) -> &'static str {
        if row != ROW_FAMILY {
            return row;
        }
        let (lat, lon) = geo_to_latlon(geo);
        if in_africa(lat, lon) {
            Zone::at(lat, lon).family()
        } else {
            row
        }
    }
}

pub mod caribbean {
    use crate::deep_time::YearsBp;
    use crate::geo::{GeoDir, geo_to_latlon};
    use crate::settlement::Style;
    /// The coverage table's family for the Antilles, Brazil and Amazonia from 1500.
    pub const STONE_FAMILY: &str = "mediterranean-stone";
    /// The islands' timber houses, thatched cottages, iron roofs and concrete block.
    pub const TIMBER_FAMILY: &str = "caribbean-timber";
    /// The forest peoples' great houses of poles and palm thatch.
    pub const FOREST_FAMILY: &str = "lowland-longhouse";
    /// The islands' peoples' round houses of poles and thatch.
    pub const ISLAND_FAMILY: &str = "tropical-lowlands";

    /// From 1880 (game years before present): corrugated iron on the islands' roofs.
    pub const IRON_FROM: YearsBp = YearsBp(146.0);
    /// From 1960: houses of concrete block under flat roofs.
    pub const CONCRETE_FROM: YearsBp = YearsBp(66.0);

    /// Whether (`lat`, `lon`) in degrees lies in the Caribbean and Brazil this module covers.
    pub(crate) fn in_area(lat: f64, lon: f64) -> bool {
        (-26.0..=27.5).contains(&lat)
            && (-85.5..=-34.0).contains(&lon)
            && !(lat < 16.0 && lon < -81.0)
    }

    /// Whether (`lat`, `lon`) in degrees lies on the Caribbean's islands, not the mainland.
    pub fn on_islands(lat: f64, lon: f64) -> bool {
        (10.0..=27.5).contains(&lat)
            && (-85.5..=-59.4).contains(&lon)
            && !(lat < 11.5 && lon < -62.0)
            && !(lat < 16.0 && lon < -81.0)
    }

    /// Whether (`lat`, `lon`) in degrees lies where towns were built of timber: Jamaica, Haiti,
    /// the Bahamas and the Turks and Caicos, the Lesser Antilles, Trinidad and Tobago, and the
    /// Guianas.
    pub fn timber_towns(lat: f64, lon: f64) -> bool {
        let within = |la: (f64, f64), lo: (f64, f64)| {
            (la.0..=la.1).contains(&lat) && (lo.0..=lo.1).contains(&lon)
        };
        within((17.6, 18.6), (-78.5, -76.1))
            || within((17.9, 20.2), (-74.6, -71.7))
            || within((23.5, 27.3), (-80.0, -74.0))
            || within((20.9, 23.5), (-74.0, -71.0))
            || within((11.9, 18.7), (-65.2, -59.4))
            || within((10.0, 11.4), (-61.95, -60.5))
            || within((1.5, 8.6), (-61.5, -51.5))
    }

    /// The game age from which colonists' villages stood on the mainland at (`lat`, `lon`) in
    /// degrees, the region's [`Style::Ring`] villages becoming [`Style::Colonial`] ones; `None`
    /// for the Amazon's forest, whose peoples keep their villages:
    ///
    /// - the Caribbean coast and the llanos of Venezuela and Colombia, and Trinidad: from 1600;
    /// - the Guianas' coast: from 1700;
    /// - Brazil's settled south and centre (Minas Gerais, Goiás, São Paulo's interior, south of
    ///   14° S, or of 10° S east of 48° W, so not the upper Xingu): from 1750.
    pub fn settled_from(lat: f64, lon: f64) -> Option<f64> {
        let year = |y: i32| YearsBp::of_year(y).0;
        if lat >= 7.0 && lon <= -60.0 {
            Some(year(1600))
        } else if lat >= 5.0 && (-60.0..=-51.5).contains(&lon) {
            Some(year(1700))
        } else if (lat <= -14.0 && lon >= -56.0) || (lat <= -10.0 && lon >= -48.0) {
            Some(year(1750))
        } else {
            None
        }
    }

    /// The style of a site whose region's default is `style`, at (`lat`, `lon`) and `age`: a
    /// colonial village where colonists had settled the mainland ([`settled_from`]).
    pub fn style_for(style: Style, lat: f64, lon: f64, age: YearsBp) -> Style {
        match settled_from(lat, lon) {
            Some(from) if style == Style::Ring && age.0 <= from => Style::Colonial,
            _ => style,
        }
    }

    /// The family of a site whose coverage row gives `row`, at `geo`, in `style`, a town if
    /// `town`: the peoples' own houses round their plaza, the islands' timber, or the colonial
    /// stone.
    pub fn family_for(row: &'static str, geo: GeoDir, style: Style, town: bool) -> &'static str {
        let (lat, lon) = geo_to_latlon(geo);
        if row != STONE_FAMILY || !in_area(lat, lon) {
            return row;
        }
        let islands = on_islands(lat, lon);
        if style == Style::Ring {
            if islands {
                ISLAND_FAMILY
            } else {
                FOREST_FAMILY
            }
        } else if (islands && !town) || timber_towns(lat, lon) {
            TIMBER_FAMILY
        } else {
            STONE_FAMILY
        }
    }
}

pub mod europe {
    use crate::deep_time::{YearCe, YearsBp};
    use crate::geo::{GeoDir, geo_to_latlon};
    use crate::settlement::Style;
    /// Brick terraces: stock brick, red brick and stucco under slate and tile, and dressed stone.
    pub const GEORGIAN_FAMILY: &str = "georgian-brick";
    /// The Low Countries' and the Baltic's brick under pantiles.
    pub const CANAL_FAMILY: &str = "canal-brick";
    /// The continent's stone, render and timber frame under zinc, slate and red tile.
    pub const TOWN_FAMILY: &str = "european-town";

    /// From this year the towns here build these houses; the medieval tradition's timber frame
    /// (`architecture::medieval_europe`) before it.
    pub const TOWN_HOUSES_FROM: YearCe = YearCe(1501.0);
    /// London's Rebuilding Act, after which its houses are brick, and Britain's towns follow.
    pub const BRICK_FROM: YearCe = YearCe(1667.0);

    /// The kind of house a town builds (module docs).
    #[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    pub enum TownHouses {
        Jettied,
        Georgian,
        Canal,
        Boulevard,
        Rendered,
        Southern,
    }

    use TownHouses::*;

    /// Whether (`lat`, `lon`) in degrees lies within `[south, north]` and `[west, east]`.
    fn within(lat: f64, lon: f64, la: [f64; 2], lo: [f64; 2]) -> bool {
        (la[0]..=la[1]).contains(&lat) && (lo[0]..=lo[1]).contains(&lon)
    }

    /// Britain and Ireland.
    fn british(lat: f64, lon: f64) -> bool {
        within(lat, lon, [49.9, 61.0], [-11.0, 1.0]) || within(lat, lon, [51.0, 61.0], [1.0, 1.8])
    }

    /// The settlers' North America, east of the Rockies, and Australia and New Zealand.
    pub(crate) fn settlers(lat: f64, lon: f64) -> bool {
        within(lat, lon, [28.0, 50.0], [-100.0, -52.0])
            || within(lat, lon, [-48.0, -25.0], [113.0, 179.0])
    }

    /// The kind of house towns built at (`lat`, `lon`) in degrees and `year`, or `None` outside
    /// Europe and its settlers' lands, before [`TOWN_HOUSES_FROM`] and in the present-day towns.
    pub fn kind_at(lat: f64, lon: f64, year: YearCe) -> Option<TownHouses> {
        let metro = crate::settlement::model::METRO_FROM.date();
        if year < TOWN_HOUSES_FROM || year >= metro {
            return None;
        }
        if british(lat, lon) {
            return Some(if year < BRICK_FROM { Jettied } else { Georgian });
        }
        if settlers(lat, lon) {
            return Some(Georgian);
        }
        // North Africa, Istanbul and Anatolia, and the lands past the Dnieper keep their own
        // families.
        let africa = (lat < 36.0 && lon < -2.0) || (lat < 37.4 && (-2.0..11.5).contains(&lon));
        if !within(lat, lon, [34.5, 66.0], [-10.0, 31.0]) || africa || (lat < 42.2 && lon > 26.0) {
            return None;
        }
        let southern = (lat < 43.8 && lon < 3.3)
            || (lat < 44.6 && lon < 7.6)
            || (lat < 46.3 && (7.6..14.5).contains(&lon))
            || (lat < 44.0 && (14.5..18.0).contains(&lon))
            || lat < 42.2;
        if southern {
            return Some(Southern);
        }
        // The Low Countries, and the Hanse's ports on the North Sea and the Baltic.
        if within(lat, lon, [50.75, 53.7], [2.5, 7.1])
            || within(lat, lon, [53.0, 54.8], [7.1, 21.0])
        {
            return Some(Canal);
        }
        let (from, kind) = if lat < 51.1 && lon < 6.4 {
            (YearCe(1600.0), Boulevard)
        } else {
            (YearCe(1680.0), Rendered)
        };
        Some(if year < from { Jettied } else { kind })
    }

    /// The kind of house that still fills the old streets of a city at (`lat`, `lon`) in degrees
    /// after [`kind_at`] ends in 1970: Europe rebuilt and kept its towns house by house, where the
    /// settlers' cities cleared theirs. The new blocks among them are [`TownHouses::look`]'s.
    /// Tony, 2026-12-23: "Berlin has a similar problem with all the buildings looking the same."
    pub fn kept_at(lat: f64, lon: f64, year: YearCe) -> Option<TownHouses> {
        let metro = crate::settlement::model::METRO_FROM.date();
        if year < metro {
            return kind_at(lat, lon, year);
        }
        if settlers(lat, lon) && !british(lat, lon) {
            return None;
        }
        kind_at(lat, lon, LAST_OLD_YEAR)
    }

    /// A year whose towns are the ones [`kept_at`] keeps.
    pub(crate) const LAST_OLD_YEAR: YearCe = YearCe(1950.0);

    /// The families [`family_for`] takes over in a town: the village's timber and thatch, the
    /// south's stone, and the modern blocks.
    const REPLACED: [&str; 3] = ["european-timber", "mediterranean-stone", "modern"];

    /// Whether `style` lays out towns of these houses.
    fn builds(style: Style) -> bool {
        matches!(style, Style::Medieval | Style::Colonial | Style::Modern)
    }

    /// The family of a town whose family would be `row` at `geo` and `age` in `style`.
    pub fn family_for(row: &'static str, geo: GeoDir, age: YearsBp, style: Style) -> &'static str {
        let (lat, lon) = geo_to_latlon(geo);
        // The colonies' stone towns are Spain's: their own houses stand round their own plazas.
        let kept = !REPLACED.contains(&row) || (style == Style::Colonial && row != REPLACED[0]);
        if kept || !builds(style) {
            return row;
        }
        kind_at(lat, lon, age.date()).map_or(row, TownHouses::family)
    }
}

pub mod frontier_town {
    /// The kit family its buildings are drawn in.
    pub const FAMILY: &str = "frontier-timber";
}

pub mod madagascar {
    use crate::deep_time::YearsBp;
    use crate::geo::{GeoDir, geo_to_latlon, render_to_geo};
    use crate::settlement::Site;
    use crate::settlement::Tier;
    /// The family the coverage table names for Madagascar: the highlands' earth and timber under
    /// thatch, before [`BRICK_FROM`].
    pub const HIGHLAND_FAMILY: &str = "malagasy-highland";
    /// The highlands from [`BRICK_FROM`]: brick houses with verandas under tile, later iron, and
    /// concrete in the towns.
    pub const BRICK_FAMILY: &str = "malagasy-highland-brick";
    /// The east coast's houses of traveller's palm on short piles.
    pub const EAST_FAMILY: &str = "malagasy-east";
    /// The west's and south's houses of cob, reed and planks under thatch.
    pub const WEST_FAMILY: &str = "malagasy-west";

    /// From 1869 (game years before present), when Ranavalona II's government had lifted the bans
    /// on building in brick and the highlands began to rebuild in it.
    pub const BRICK_FROM: YearsBp = YearsBp(157.0);
    /// From 1896, the French conquest: the first corrugated iron, on the towns' houses.
    pub const IRON_FROM: YearsBp = YearsBp(130.0);
    /// From 1950: corrugated iron in the villages and concrete in the towns.
    pub const LATER_FROM: YearsBp = YearsBp(76.0);

    /// The bearing the highlands' houses keep: their long axis (the layout's x, the gable's ridge)
    /// north–south, the door (the mesh's +z side) to the west. A yaw of −π/2 turns +x to +z (south)
    /// and +z to −x (west); see [`super::layout::OrientedRect`].
    pub const HIGHLAND_YAW: f64 = -std::f64::consts::FRAC_PI_2;

    /// How Madagascar's houses were built, by region. Bounded art directions by the island's
    /// ecology and peoples, not borders.
    #[derive(Copy, Clone, Debug, PartialEq, Eq)]
    pub enum Zone {
        /// The central plateau above about 800 m: Imerina, the Vakinankaratra, the Betsileo country
        /// and the plateau's northern and southern ends.
        Highlands,
        /// The rainforest and the coast east of the escarpment, from the Masoala to Taolagnaro.
        East,
        /// The west's savanna and dry forest, and the north.
        West,
        /// The far south's spiny thicket (the Mahafaly and Antandroy country).
        South,
    }

    impl Zone {
        /// The zone at (`lat`, `lon`) in degrees.
        pub fn at(lat: f64, lon: f64) -> Zone {
            let patch = |south: f64, north: f64, west: f64, east: f64| {
                (south..=north).contains(&lat) && (west..=east).contains(&lon)
            };
            // The plateau: wide in Imerina and the Vakinankaratra, narrowing south through the
            // Betsileo country to Ihosy, and north toward Mandritsara.
            if patch(-20.0, -17.2, 46.1, 48.35)
                || patch(-22.3, -20.0, 46.4, 47.55)
                || patch(-17.2, -15.6, 47.6, 48.75)
            {
                return Zone::Highlands;
            }
            // The dry northern tip (the Antankarana's, Antsiranana): the west's.
            if lat > -13.6 {
                return Zone::West;
            }
            // East of the escarpment: the plateau's edge runs north–south about 48.4° E in the north
            // and nears 47.6° E in the south, and the south-east coast curves west to Taolagnaro.
            if (lat > -20.0 && lon > 48.35)
                || (lat <= -20.0 && lat > -22.3 && lon > 47.55)
                || (lat <= -22.3 && lon > 46.6)
            {
                return Zone::East;
            }
            if lat < -23.3 {
                return Zone::South;
            }
            Zone::West
        }
    }

    /// The share of a site's houses built each way, by [`mix`]; the rest keep the layout's
    /// house: the family's plain house (earth under thatch in the highlands, palm on piles on the
    /// east coast, cob under thatch in the west).
    #[derive(Copy, Clone, Debug, PartialEq)]
    pub struct Shares {
        /// The better house: a noble's timber house before [`BRICK_FROM`]; the brick house with
        /// its veranda under tile after; planks under thatch on the coasts (on piles in the south).
        pub better: f64,
        /// Under corrugated iron, weathered grey: the brick veranda house in the highlands, timber
        /// on the coasts.
        pub iron: f64,
        /// A concrete house under a flat roof, painted (a town's after [`LATER_FROM`]).
        pub concrete: f64,
        /// A small hut of reed or palm under thatch (a granary, a kitchen, a poor family's).
        pub hut: f64,
    }

    impl Shares {
        /// The shares for a site of `tier` in `zone` at `age`.
        pub fn at(zone: Zone, tier: Tier, age: YearsBp) -> Shares {
            let town = tier >= Tier::MarketTown;
            let later = age <= LATER_FROM;
            let s = |better, iron, concrete, hut| Shares {
                better,
                iron,
                concrete,
                hut,
            };
            let shares = match zone {
                Zone::Highlands if age > BRICK_FROM => {
                    if town {
                        s(0.3, 0.0, 0.0, 0.05)
                    } else {
                        s(0.08, 0.0, 0.0, 0.1)
                    }
                }
                // Brick and tile from 1869; thatch held on longest in the villages.
                Zone::Highlands => match (later, town) {
                    (false, false) => s(0.4, 0.0, 0.0, 0.05),
                    (false, true) => s(0.8, 0.05, 0.0, 0.0),
                    (true, false) => s(0.3, 0.3, 0.02, 0.05),
                    (true, true) => s(0.35, 0.4, 0.15, 0.0),
                },
                Zone::East | Zone::West | Zone::South => {
                    let planks = if zone == Zone::South { 0.55 } else { 0.1 };
                    match (later, town) {
                        (false, false) => s(planks, 0.0, 0.0, 0.1),
                        (false, true) => s(planks.max(0.35), 0.1, 0.0, 0.05),
                        (true, false) => s(planks, 0.2, 0.0, 0.1),
                        (true, true) => s(planks.min(0.2), 0.45, 0.15, 0.0),
                    }
                }
            };
            // Before the iron came, its houses were the better ones.
            if age > IRON_FROM {
                Shares {
                    better: shares.better + shares.iron,
                    iron: 0.0,
                    ..shares
                }
            } else {
                shares
            }
        }
    }

    /// The family the coverage row `row` gives a site at `geo` and `age`: for the Madagascar rows
    /// ([`HIGHLAND_FAMILY`]) the [`Zone`]'s family, the highlands' [`BRICK_FAMILY`] from
    /// [`BRICK_FROM`]; else the row's.
    pub fn family_for(row: &'static str, geo: GeoDir, age: YearsBp) -> &'static str {
        if row != HIGHLAND_FAMILY {
            return row;
        }
        let (lat, lon) = geo_to_latlon(geo);
        match Zone::at(lat, lon) {
            Zone::Highlands if age <= BRICK_FROM => BRICK_FAMILY,
            Zone::Highlands => HIGHLAND_FAMILY,
            Zone::East => EAST_FAMILY,
            Zone::West | Zone::South => WEST_FAMILY,
        }
    }

    /// Whether `site` lies in the highlands (its houses turned north–south).
    pub fn highland(site: &Site) -> bool {
        let (lat, lon) = geo_to_latlon(render_to_geo(site.centre));
        Zone::at(lat, lon) == Zone::Highlands
    }
}

pub mod pacific {
    use crate::deep_time::YearsBp;
    pub(crate) fn in_aotearoa(lat: f64, lon: f64) -> bool {
        (-48.0..=-34.0).contains(&lat) && (165.0..=179.5).contains(&lon)
    }
    use crate::geo::{GeoDir, geo_to_latlon};
    use crate::settlement::Style;
    /// The coverage table's family for Oceania: pole-and-mat houses under thatch.
    pub const ISLANDS_FAMILY: &str = "pacific-islands";
    /// The family the coverage table falls back to in New Zealand from 1500.
    pub const TIMBER_FAMILY: &str = "european-timber";
    /// The villages' family from [`IRON_FROM`]: thatch, timber under iron, a church.
    pub const VILLAGE_FAMILY: &str = "pacific-villages";
    /// The colonial towns' family: weatherboard houses with verandas under iron.
    pub const COLONIAL_FAMILY: &str = "pacific-colonial";

    /// From 1900 (game years before present): corrugated iron on the villages' houses.
    pub const IRON_FROM: YearsBp = YearsBp(126.0);
    /// Before 1840 (game years before present): Aotearoa's sites are Māori kāinga.
    pub const AOTEAROA_SETTLEMENTS_FROM: YearsBp = YearsBp(186.0);

    /// The family of a site whose coverage row gives `row`, at `geo` and `age`, in `style`.
    pub fn family_for(row: &'static str, geo: GeoDir, age: YearsBp, style: Style) -> &'static str {
        let (lat, lon) = geo_to_latlon(geo);
        let row =
            if row == TIMBER_FAMILY && in_aotearoa(lat, lon) && age > AOTEAROA_SETTLEMENTS_FROM {
                ISLANDS_FAMILY
            } else {
                row
            };
        if row != ISLANDS_FAMILY {
            row
        } else if style == Style::Colonial {
            COLONIAL_FAMILY
        } else if age <= IRON_FROM {
            VILLAGE_FAMILY
        } else {
            row
        }
    }
}

pub mod south_asia {
    use crate::deep_time::YearsBp;
    use crate::geo::{GeoDir, geo_to_latlon};
    use crate::settlement::Tier;
    /// The kit family South Asia's villages and towns build with from [`RAJ_FROM`] in the arid
    /// north-west ([`Zone::Arid`]), where the kutcha house keeps its flat mud roof.
    pub const FAMILY: &str = "south-asian-brick";
    /// The same from [`RAJ_FROM`] wherever the rains thatch the kutcha house ([`Zone::wet`]): its
    /// mud walls go under a thatched gable, as they did before the Raj, so a Bengal or Kerala
    /// village doesn't swap its thatch for flat roofs in 1858.
    pub const WET_FAMILY: &str = "south-asian-brick-wet";
    /// The family South Asia's villages and towns build with from [`VILLAGES_FROM`] to
    /// [`RAJ_FROM`].
    pub const VILLAGE_FAMILY: &str = "south-asian-village";
    /// The family the coverage table names for South Asia (the Indus rows).
    pub const BEFORE: &str = "indus";
    /// From about 1300 BCE (game years before present), after the last Harappan towns, with the plan of
    /// `styles::REGION_DEFAULT_STYLES`: until 2026-12-28 the kit stayed Harappan to 1000 BCE, and
    /// towns from Sindh to Assam and Ceylon were courtyard houses of it. The villages of the
    /// Mahajanapadas, the Mauryas, the Guptas, the Cholas, the Sultanates and the Mughals. Thatch
    /// over mud on the Ganga plain is as old as its first farmers, and fired roof tiles are common
    /// at its early historic towns from the third century BCE (Allchin 1995; Erdosy 1988).
    pub const VILLAGES_FROM: YearsBp = YearsBp(3_300.0);
    /// From 1858 (game years before present): Crown rule, the railways and the PWD.
    pub const RAJ_FROM: YearsBp = YearsBp(168.0);
    /// From 1960 the shares after independence ([`Shares::LATER`]).
    pub const LATER_FROM: YearsBp = YearsBp(66.0);

    /// The share of a site's houses built each way (the rest kutcha, mud under a flat roof).
    #[derive(Copy, Clone, Debug, PartialEq)]
    pub struct Shares {
        /// Under a tiled gable: brick under the Raj, mud under country tile before.
        pub tile: f64,
        /// Brick under lime plaster, a flat roof terrace.
        pub plastered: f64,
        /// The family's reed material on a gable: corrugated iron under the Raj, thatch before.
        pub reed: f64,
    }

    impl Shares {
        /// A village or hamlet under the Raj: most houses still kutcha.
        pub const RAJ_VILLAGE: Shares = Shares {
            tile: 0.22,
            plastered: 0.06,
            reed: 0.12,
        };
        /// A town under the Raj: brick and lime round the bazaar.
        pub const RAJ_TOWN: Shares = Shares {
            tile: 0.2,
            plastered: 0.35,
            reed: 0.1,
        };
        /// A village from 1960: pucca houses of brick and concrete the most.
        pub const LATER_VILLAGE: Shares = Shares {
            tile: 0.2,
            plastered: 0.35,
            reed: 0.15,
        };
        /// A town from 1960.
        pub const LATER_TOWN: Shares = Shares {
            tile: 0.2,
            plastered: 0.55,
            reed: 0.1,
        };

        /// A village before the Raj, by the rains: most of the arid north-west's houses mud under
        /// flat roofs, most of the rest's mud under thatch.
        pub const fn village(zone: Zone) -> Shares {
            match zone {
                Zone::Arid => Shares {
                    tile: 0.0,
                    plastered: 0.04,
                    reed: 0.1,
                },
                Zone::Plains => Shares {
                    tile: 0.15,
                    plastered: 0.05,
                    reed: 0.55,
                },
                Zone::East => Shares {
                    tile: 0.05,
                    plastered: 0.05,
                    reed: 0.9,
                },
                Zone::WestCoast => Shares {
                    tile: 0.35,
                    plastered: 0.05,
                    reed: 0.6,
                },
            }
        }

        /// A market town or town before the Raj: brick and lime round the bazaar.
        pub const fn town(zone: Zone) -> Shares {
            match zone {
                Zone::Arid => Shares {
                    tile: 0.0,
                    plastered: 0.35,
                    reed: 0.05,
                },
                Zone::Plains => Shares {
                    tile: 0.2,
                    plastered: 0.3,
                    reed: 0.3,
                },
                Zone::East => Shares {
                    tile: 0.1,
                    plastered: 0.25,
                    reed: 0.65,
                },
                Zone::WestCoast => Shares {
                    tile: 0.45,
                    plastered: 0.15,
                    reed: 0.4,
                },
            }
        }

        /// The shares for a site of `tier` under the Raj or after, at `age`.
        pub fn at(tier: Tier, age: YearsBp) -> Shares {
            let town = tier >= Tier::MarketTown;
            match (age <= LATER_FROM, town) {
                (false, false) => Shares::RAJ_VILLAGE,
                (false, true) => Shares::RAJ_TOWN,
                (true, false) => Shares::LATER_VILLAGE,
                (true, true) => Shares::LATER_TOWN,
            }
        }
    }

    /// How the rains shape South Asia's roofs before the Raj. These are bounded art directions by
    /// the monsoon's reach, not borders.
    #[derive(Copy, Clone, Debug, PartialEq, Eq)]
    pub enum Zone {
        /// The arid north-west (Sindh, Balochistan, the Punjab, Rajasthan, Kutch): flat roofs of
        /// beams, reed and mud.
        Arid,
        /// The Ganga plain, central India, the Deccan and the Tamil country: thatch over mud, the
        /// better houses under country tile.
        Plains,
        /// Bengal, Assam and the east: thatch over mud and bamboo.
        East,
        /// The wet coast west of the Ghats (Konkan, Goa, Kanara, Malabar): steep tile or thatch.
        WestCoast,
    }

    impl Zone {
        /// Whether its kutcha houses are thatched (all but the arid north-west).
        pub fn wet(self) -> bool {
            self != Zone::Arid
        }

        /// The share of a small town's lots built round a court. The haveli stood along the bazaars
        /// of the dry north-west; elsewhere the court was a landlord's or a Brahmin's, and the
        /// town lived under thatch and tile (its lots were nearly all courts until 2026-12-28).
        pub fn courts(self) -> f64 {
            if self.wet() { 0.12 } else { 0.35 }
        }

        /// The zone at (`lat`, `lon`) in degrees.
        pub fn at(lat: f64, lon: f64) -> Zone {
            let patch = |south: f64, north: f64, west: f64, east: f64| {
                (south..=north).contains(&lat) && (west..=east).contains(&lon)
            };
            // West of the Ghats' crest, which nears the sea northward.
            if patch(6.0, 10.0, 70.0, 77.2)
                || patch(10.0, 12.5, 70.0, 76.0)
                || patch(12.5, 15.0, 70.0, 75.0)
                || patch(15.0, 17.0, 70.0, 74.0)
                || patch(17.0, 21.0, 70.0, 73.4)
            {
                return Zone::WestCoast;
            }
            if patch(23.5, 32.5, 55.0, 76.5) || patch(22.6, 24.8, 55.0, 71.3) {
                return Zone::Arid;
            }
            if patch(20.0, 30.0, 86.0, 98.0) {
                return Zone::East;
            }
            Zone::Plains
        }
    }

    pub(crate) const STREAM_HOUSE: u32 = 61;
    pub(crate) const STREAM_COURT: u32 = 62;
    /// The golden ratio's fractional part.
    pub(crate) const GOLDEN: f64 = 0.618_033_988_749_894_9;
    /// The step of a second even sequence, which never keeps time with [`GOLDEN`]'s: √2's
    /// fractional part.
    pub(crate) const SILVER: f64 = std::f64::consts::SQRT_2 - 1.0;

    /// The family the coverage row `row` gives a site at `geo` and `age`: for the Indus rows
    /// [`VILLAGE_FAMILY`] from [`VILLAGES_FROM`] and from [`RAJ_FROM`] [`FAMILY`] (or
    /// [`WET_FAMILY`] where the [`Zone`] is wet), else the row's.
    pub fn family_for(row: &'static str, geo: GeoDir, age: YearsBp) -> &'static str {
        if row != BEFORE {
            row
        } else if age <= RAJ_FROM {
            let (lat, lon) = geo_to_latlon(geo);
            if Zone::at(lat, lon).wet() {
                WET_FAMILY
            } else {
                FAMILY
            }
        } else if age <= VILLAGES_FROM {
            VILLAGE_FAMILY
        } else {
            row
        }
    }
}

pub mod southeast_asia {
    use crate::deep_time::YearsBp;
    use crate::geo::{GeoDir, geo_to_latlon};
    /// The family the coverage table names for Southeast Asia: houses on piles.
    pub const PILES_FAMILY: &str = "asian-stilts";
    /// Vietnam's and Java's houses on the ground, before [`SHOPHOUSE_FROM`].
    pub const GROUND_FAMILY: &str = "southeast-asian-ground";
    /// From [`SHOPHOUSE_FROM`]: houses on piles, shophouses in the towns.
    pub const TOWN_FAMILY: &str = "southeast-asian-town";
    /// From [`SHOPHOUSE_FROM`]: houses on the ground, shophouses in the towns.
    pub const GROUND_TOWN_FAMILY: &str = "southeast-asian-town-ground";

    /// From 1300 (game years before present): Majapahit's houses on brick footings at Trowulan and
    /// Dai Viet's under the Tran stand on the ground; before, the [`Zone::Ground`] lands build on
    /// piles like the rest.
    pub const GROUND_FROM: YearsBp = YearsBp(726.0);
    /// From 1010 CE (Lý Thái Tổ founding Thăng Long): the Red River Delta builds brick-and-timber
    /// houses on the ground rather than on piles.
    pub const RED_RIVER_GROUND_FROM: YearsBp = YearsBp(1016.0);
    /// From 1850: the shophouse towns of the Straits Settlements,
    /// Bangkok after the Bowring Treaty (1855), Saigon and Batavia.
    pub const SHOPHOUSE_FROM: YearsBp = YearsBp(176.0);
    /// From 1900: corrugated iron on the houses.
    pub const IRON_FROM: YearsBp = YearsBp(126.0);
    /// The share of a town's houses, nearest its centre, that are shophouses.
    pub const SHOPHOUSE_SHARE: f64 = 0.45;

    /// How Southeast Asia's houses stood. Bounded art directions, not borders.
    #[derive(Copy, Clone, Debug, PartialEq, Eq)]
    pub enum Zone {
        /// Raised on piles: the mainland but Vietnam's lowlands, and the islands but Java's.
        Piles,
        /// On the ground: the Kinh lowlands of Vietnam; Java, Madura, Bali and Lombok.
        Ground,
    }

    impl Zone {
        /// The zone at (`lat`, `lon`) in degrees.
        pub fn at(lat: f64, lon: f64) -> Zone {
            let patch = |south: f64, north: f64, west: f64, east: f64| {
                (south..=north).contains(&lat) && (west..=east).contains(&lon)
            };
            // The Red River delta and the north-central coast, the central coast east of the
            // Annamite crest, and the Mekong delta; Java to Lombok.
            if patch(18.0, 22.0, 105.2, 108.0)
                || patch(15.5, 18.0, 105.8, 108.8)
                || patch(11.0, 15.5, 108.2, 109.6)
                || patch(8.5, 11.0, 104.8, 107.3)
                || patch(-9.0, -5.8, 105.1, 116.8)
            {
                Zone::Ground
            } else {
                Zone::Piles
            }
        }
    }

    /// Whether (`lat`, `lon`) lies in Southeast Asia (not Taiwan, whose rows share the piles
    /// family).
    pub(crate) fn in_southeast_asia(lat: f64, lon: f64) -> bool {
        (-11.0..=29.0).contains(&lat)
            && (92.0..=141.0).contains(&lon)
            && !(lat > 21.8 && lon > 119.8)
    }

    /// The family the coverage row `row` gives a site at `geo` and `age`: for the piles family in
    /// Southeast Asia the [`Zone`]'s family, the town families from [`SHOPHOUSE_FROM`]; else the
    /// row's.
    pub fn family_for(row: &'static str, geo: GeoDir, age: YearsBp) -> &'static str {
        if row != PILES_FAMILY {
            return row;
        }
        let (lat, lon) = geo_to_latlon(geo);
        if !in_southeast_asia(lat, lon) {
            return row;
        }
        let red_river_delta = (20.0..=22.0).contains(&lat) && (105.0..=107.0).contains(&lon);
        let zone = if age <= GROUND_FROM || (red_river_delta && age <= RED_RIVER_GROUND_FROM) {
            Zone::at(lat, lon)
        } else {
            Zone::Piles
        };
        match (zone, age <= SHOPHOUSE_FROM) {
            (Zone::Piles, false) => PILES_FAMILY,
            (Zone::Ground, false) => GROUND_FAMILY,
            (Zone::Piles, true) => TOWN_FAMILY,
            (Zone::Ground, true) => GROUND_TOWN_FAMILY,
        }
    }
}

pub mod steppe {
    use crate::deep_time::YearsBp;
    use crate::geo::{GeoDir, geo_to_latlon};
    use crate::settlement::Style;
    /// The steppe's coverage family.
    pub const YURT_FAMILY: &str = "steppe-yurt";
    /// Northern Europe's timber family, which the Rus' lands and the taiga's Russian towns take.
    pub const TIMBER_FAMILY: &str = "european-timber";
    /// Log houses: the forest zone.
    pub const IZBA_FAMILY: &str = "russian-izba";
    /// Whitewashed houses: the forest-steppe and the steppe.
    pub const KHATA_FAMILY: &str = "east-slavic-khata";

    /// From 1900 (game years before present): corrugated and sheet iron on the roofs.
    pub const IRON_FROM: YearsBp = YearsBp(126.0);
    /// From 1960: a few houses and shops of concrete or brick under flat roofs.
    pub const CONCRETE_FROM: YearsBp = YearsBp(66.0);

    /// The way of building where houses were built: log or whitewashed.
    #[derive(Copy, Clone, Debug, PartialEq, Eq)]
    pub enum Zone {
        Izba,
        Khata,
    }

    /// Where (`lat`, `lon`) in degrees had villages of houses, from what game age, and how they
    /// were built; `None` for the herders' steppe (Mongolia, the Kazakh steppe before 1900), the
    /// Caucasus and the lands west of the Rus'.
    ///
    /// - North of 52° and west of the Urals: the East Slavs' and the Volga peoples' log villages
    ///   from 900 (the Rus', Volga Bulgaria).
    /// - The forest-steppe south of 52° and north of 48° west of the Volga (Kyiv, Poltava,
    ///   Kursk): whitewashed houses from 900.
    /// - The open steppe south of 48° (Zaporozhia, the Don, the Kuban, the lower Volga):
    ///   Cossack and settler villages from 1700.
    /// - The southern Urals (Orenburg, Bashkiria) south of 52°: from 1750.
    /// - Siberia's forest-steppe and taiga (north of 53°, or 51.5° east of 88°): log villages
    ///   from 1650 (Tobolsk 1587, Tomsk 1604, Irkutsk 1661, Omsk 1716).
    /// - The Kazakh steppe (south of the Siberian line, west of 88°): settled villages from 1900.
    pub fn settled_from(lat: f64, lon: f64) -> Option<(Zone, f64)> {
        if !(44.0..=72.0).contains(&lat) || lon < 26.0 {
            return None;
        }
        let siberia = lon >= 60.0 && lat < 64.0 && (lat >= 53.0 || (lon >= 88.0 && lat >= 51.5));
        let year = |y: f64| YearsBp::of_year(y as i32).0;
        if lon < 60.0 {
            if lat >= 52.0 {
                Some((Zone::Izba, year(900.0)))
            } else if lon >= 50.0 {
                Some((Zone::Khata, year(1750.0)))
            } else if lat >= 48.0 && lon < 40.0 {
                Some((Zone::Khata, year(900.0)))
            } else if lat >= 45.0 || lon < 40.0 {
                Some((Zone::Khata, year(1700.0)))
            } else {
                // The Caucasus's foothills: their own peoples' rules.
                None
            }
        } else if siberia {
            Some((Zone::Izba, year(1650.0)))
        } else if lon < 88.0 {
            Some((Zone::Khata, year(1900.0)))
        } else {
            None
        }
    }

    /// Russian forts and towns on ground whose villages were other peoples', or came later: name,
    /// latitude, longitude, the year the town stood, and its houses.
    const TOWNS: [(&str, f64, f64, i32, Zone); 6] = [
        ("Astrakhan", 46.37, 48.08, 1558, Zone::Khata),
        ("Grozny", 43.30, 45.67, 1818, Zone::Khata),
        ("Almaty (Verny)", 43.28, 76.90, 1854, Zone::Khata),
        ("Maykop", 44.60, 40.08, 1857, Zone::Khata),
        ("Khabarovsk", 48.48, 135.08, 1858, Zone::Izba),
        ("Vladivostok", 43.11, 131.87, 1860, Zone::Izba),
    ];
    /// How far from its centre (degrees) such a town's houses reach.
    const TOWN_REACH_DEG: f64 = 0.2;

    fn town(lat: f64, lon: f64, age: YearsBp) -> Option<Zone> {
        TOWNS
            .iter()
            .find(|&&(_, la, lo, year, _)| {
                (lat - la).abs() <= TOWN_REACH_DEG
                    && (lon - lo).abs() <= TOWN_REACH_DEG
                    && age.0 <= YearsBp::of_year(year).0
            })
            .map(|&(.., zone)| zone)
    }

    /// The zone where (`lat`, `lon`) had villages of houses by `age`.
    pub(crate) fn settled(lat: f64, lon: f64, age: YearsBp) -> Option<Zone> {
        town(lat, lon, age).or_else(|| village(lat, lon, age))
    }

    fn village(lat: f64, lon: f64, age: YearsBp) -> Option<Zone> {
        settled_from(lat, lon).and_then(|(zone, from)| (age.0 <= from).then_some(zone))
    }

    /// The style of a site of the steppe or the taiga at (`lat`, `lon`) whose region's default is
    /// `style`: a street village or wooden town where houses were built by `age`, else `style`
    /// (the herders' and the taiga peoples' camps in a ring).
    pub fn style_for(style: Style, lat: f64, lon: f64, age: YearsBp) -> Style {
        if settled(lat, lon, age).is_some() {
            Style::Medieval
        } else {
            style
        }
    }

    /// The family the coverage row `row` gives a site at `geo` and `age`: for the yurt or the
    /// timber family where houses were built by `age`, the zone's; for unsettled Siberia and
    /// Arctic tundra east of 48° E under the northern-eurasia timber fallback, `northern-arctic`;
    /// else the row's.
    pub fn family_for(row: &'static str, geo: GeoDir, age: YearsBp) -> &'static str {
        let (lat, lon) = geo_to_latlon(geo);
        // The Volga and Oka's Rus towns stand in the taiga's own row before 1500 (Vladimir, Nizhny
        // Novgorod); its sod houses belong to the Arctic coast.
        let rus = row == "northern-arctic" && lon < 50.0 && lat < 60.0;
        if row != YURT_FAMILY && row != TIMBER_FAMILY && !rus {
            return row;
        }
        match settled(lat, lon, age) {
            Some(Zone::Izba) => IZBA_FAMILY,
            Some(Zone::Khata) => KHATA_FAMILY,
            None if row == TIMBER_FAMILY
                && lat >= 44.0
                && (lon >= 60.0 || (lat >= 65.0 && lon >= 48.0)) =>
            {
                "northern-arctic"
            }
            None => row,
        }
    }
}

pub mod variety {
    use crate::settlement::model::{
        Design, FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_SHELTER, FormId, MATERIAL_BAKED_BRICK,
        MATERIAL_MUD_BRICK, MATERIAL_REED, MATERIAL_STONE, MaterialId,
    };
    /// One way of building: its share of the houses, its form and material, and its height against
    /// the plot's.
    #[derive(Copy, Clone, Debug, PartialEq)]
    pub struct Way {
        pub share: f64,
        pub form: FormId,
        pub material: MaterialId,
        pub rise: f32,
    }

    pub(crate) const COURT: FormId = FORM_COURTYARD_HOUSE;
    pub(crate) const HOUSE: FormId = FORM_HOUSE;
    pub(crate) const SHED: FormId = FORM_SHELTER;
    pub(crate) const BRICK: MaterialId = MATERIAL_BAKED_BRICK;
    pub(crate) const MUD: MaterialId = MATERIAL_MUD_BRICK;
    pub(crate) const REED: MaterialId = MATERIAL_REED;
    /// A family's fifth finish: lime, paint or boards (`kits.json`'s `dressed_stone`).
    pub(crate) const FINE: MaterialId = MATERIAL_STONE;

    /// Stands in a row for the region's own house (`architecture`'s: a Hanok, a wind-towered
    /// house), or its style's plain one where it has none.
    pub(crate) const OWN: FormId = FormId(u16::MAX);
    pub(crate) const fn way(share: f64, form: FormId, material: MaterialId, rise: f32) -> Way {
        Way {
            share,
            form,
            material,
            rise,
        }
    }

    /// How often brick, render and pale stone or concrete face the walls of an ordinary modern
    /// building, adding up to 1.
    #[derive(Copy, Clone, Debug, PartialEq)]
    pub struct Walls {
        pub brick: f64,
        pub render: f64,
        pub stone: f64,
    }

    impl Walls {
        /// The walls of the towns at (`lat`, `lon`) in degrees since 1970.
        pub fn at(lat: f64, lon: f64) -> Self {
            let walls = |brick: f64, render: f64| Self {
                brick,
                render,
                stone: 1.0 - brick - render,
            };
            let within = |la: [f64; 2], lo: [f64; 2]| {
                (la[0]..=la[1]).contains(&lat) && (lo[0]..=lo[1]).contains(&lon)
            };
            if within([49.9, 61.0], [-11.0, 1.8]) || within([50.7, 58.0], [2.5, 12.6]) {
                // Britain and Ireland, the Low Countries, the German coast and Denmark.
                walls(0.6, 0.3)
            } else if within([24.0, 60.0], [-130.0, -52.0])
                || within([-48.0, -10.0], [110.0, 180.0])
            {
                // Anglo-America, Australia and New Zealand.
                walls(0.62, 0.23)
            } else if within([34.0, 72.0], [-10.0, 45.0]) {
                walls(0.22, 0.6)
            } else if within([18.0, 54.0], [73.0, 146.0]) && !within([18.0, 28.0], [73.0, 97.0]) {
                // China, Korea and Japan: tile, concrete and render.
                walls(0.18, 0.5)
            } else if within([5.0, 37.0], [60.0, 97.0]) {
                walls(0.3, 0.55)
            } else if within([-56.0, 24.0], [-118.0, -34.0]) {
                walls(0.35, 0.5)
            } else {
                walls(0.2, 0.58)
            }
        }

        /// The wall a `roll` (in 0..1) gives.
        pub fn pick(self, roll: f64) -> MaterialId {
            if roll < self.brick {
                BRICK
            } else if roll < self.brick + self.render {
                MUD
            } else {
                FINE
            }
        }
    }

    /// The wall of an ordinary modern building mapped at (`lat`, `lon`) in degrees, the same from
    /// every region.
    pub fn mapped_wall(lat: f64, lon: f64) -> MaterialId {
        // To about a metre: each building's own.
        let at = [lat, lon].map(|v| (v * 1e5).round() as i32);
        let roll = f64::from(crate::region::noise::hash3([at[0], at[1], 0], 0x3A11_5EED))
            / f64::from(u32::MAX);
        Walls::at(lat, lon).pick(roll)
    }
    /// Whether a town's shops at (`lat`, `lon`) in degrees since 1970 stand under pitched roofs or
    /// behind parapets, as Europe's, Anglo-America's and Australasia's do; elsewhere most are plain
    /// flat-roofed blocks of concrete and block.
    fn roofed_shops(lat: f64, lon: f64) -> bool {
        let within = |la: [f64; 2], lo: [f64; 2]| {
            (la[0]..=la[1]).contains(&lat) && (lo[0]..=lo[1]).contains(&lon)
        };
        within([37.5, 72.0], [-25.0, 60.0])
            || within([30.0, 72.0], [-170.0, -50.0])
            || within([-48.0, -10.0], [112.0, 180.0])
    }

    /// The ways the main street of a small present-day town at (`lat`, `lon`) in degrees is built:
    /// two- and three-storey shops with flats over them, in the country's own walls ([`Walls`]), and
    /// a few plain flat-roofed blocks among them. No courtyards: every small town's centre was the
    /// Harappan courtyard house in glass (Tony, 2026-12-28, near Baltimore).
    pub(crate) fn main_street(lat: f64, lon: f64) -> [Way; 6] {
        use Design::*;
        let w = Walls::at(lat, lon);
        // How many stand under a roof of their own, and how many of those rendered are tiled.
        let (roofed, tiled) = match (roofed_shops(lat, lon), lon < -50.0 || lon > 110.0) {
            (true, true) => (0.8, 0.1),
            (true, false) => (0.8, 0.75),
            (false, _) => (0.35, 0.3),
        };
        let flat = 1.0 - roofed;
        [
            way(roofed * w.brick, ParapetHouse.form(), BRICK, 1.0),
            way(roofed * w.render * tiled, TileHouse.form(), MUD, 1.0),
            way(
                roofed * (w.render * (1.0 - tiled) + w.stone),
                ParapetHouse.form(),
                FINE,
                1.0,
            ),
            way(flat * w.brick, HOUSE, BRICK, 1.0),
            way(flat * w.render, HOUSE, MUD, 1.0),
            way(flat * w.stone, HOUSE, FINE, 1.0),
        ]
    }
    /// The way of `ways` on which `roll` (in 0..1) falls, by their shares.
    pub(crate) fn pick(ways: &[Way], roll: f64) -> Way {
        let total: f64 = ways.iter().map(|w| w.share).sum();
        let mut left = roll * total;
        for w in ways {
            left -= w.share;
            if left < 0.0 {
                return *w;
            }
        }
        ways[ways.len() - 1]
    }
}
