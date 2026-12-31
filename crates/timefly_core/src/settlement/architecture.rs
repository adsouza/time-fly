//! Regional forms occupy existing plots. Decide in the site's frame before water fitting,
//! so losing a plot cannot promote a different house in an overlapping region.
use super::layout::*;
use super::{Site, Style, Tier};
use crate::culture::Regions;
use crate::deep_time::{CalendarYear, YearCe, YearsBp};
use crate::geo::{geo_to_latlon, render_to_geo};

macro_rules! designs {
    ($($name:ident),+ $(,)?) => {
        #[derive(
            Debug, Copy, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
        )]
        #[repr(u16)]
        pub enum Design { $($name),+ }
        impl Design {
            pub const ALL: &[Self] = &[$(Self::$name),+];
            pub const fn name(self) -> &'static str {
                match self { $(Self::$name => stringify!($name)),+ }
            }
        }
    };
}
designs!(
    Minka,
    Pagoda,
    TempleHall,
    Shrine,
    Torii,
    CastleKeep,
    ChineseHouse,
    Pavilion,
    Palace,
    Gatehouse,
    Hanok,
    StonePagoda,
    PalaceGate,
    Stupa,
    Shikhara,
    Gopuram,
    Mughal,
    Khmer,
    Bagan,
    SplitGate,
    Meru,
    Borobudur,
    Pyramid,
    Pylon,
    Obelisk,
    Maya,
    Aztec,
    BallCourt,
    Kancha,
    Terrace,
    GreekTemple,
    Theatre,
    Basilica,
    Arena,
    Aqueduct,
    Pantheon,
    Iwan,
    WindTower,
    Byzantine,
    Ottoman,
    Banco,
    SahelHouse,
    Gothic,
    Romanesque,
    Castle,
    TimberFrame,
    Stave,
    Longhouse,
    Turf,
    Pueblo,
    EarthLodge,
    Mound,
    WoodlandHouse,
    RockChurch,
    RoundChurch,
    Stele,
    Enclosure,
    ConicalTower,
    Granary,
    Barn,
    Silo,
    Hayrick,
    Stockyard,
    Vimana,
    Factory,
    Brownstone,
    StripMall,
    School,
    Chapel,
    FuelStation,
    Mausoleum,
    ParkHouse,
    Helipad,
    Hospital,
    WardHospital,
    Mosque,
    Synagogue,
    FireStation,
    PoliceStation,
    WaterTower,
    RoofWaterTower,
    RoofBadgir,
    Friary,
    Greyfriars,
    TerraceHouse,
    ParapetHouse,
    GableHouse,
    JettyHouse,
    MansardHouse,
    TileHouse,
    ParishChurch,
    MarbleRowhouse,
    MayaHouse,
    MayaRange,
    EarthHouse,
    ShopHouse,
    FalseFront,
    FrontierHotel,
    Saloon,
    Livery,
    HitchingRail,
    BayHouse,
    BayPair,
    SlabFlats,
    BoardSchool,
    WoodenSchool,
    SchoolFront,
    SchoolWing,
    ChurchWall,
    ChurchHall,
    ChurchTower,
    ChurchSpire,
    ChurchDome,
);

impl Design {
    /// Whether it is a church of today's cities or one part of it (`city::building_uses`).
    pub fn is_church(self) -> bool {
        matches!(
            self,
            Self::Chapel
                | Self::ParishChurch
                | Self::ChurchWall
                | Self::ChurchHall
                | Self::ChurchTower
                | Self::ChurchSpire
                | Self::ChurchDome
        )
    }

    // Reserve the low ids for the shared layout roles.
    const FIRST: u16 = 64;
    pub fn form(self) -> FormId {
        FormId(Self::FIRST + self as u16)
    }
    pub fn from_form(form: FormId) -> Option<Self> {
        Self::ALL
            .get(usize::from(form.0.checked_sub(Self::FIRST)?))
            .copied()
    }
    /// Whether this design is a house of a row whose steps come down to the street
    /// ([`brownstone_share`]).
    pub fn is_rowhouse(self) -> bool {
        matches!(self, Self::Brownstone | Self::MarbleRowhouse)
    }
    /// Whether this design is a bay-and-gable house of Toronto, or a pair of them under one roof.
    pub fn is_bay_and_gable(self) -> bool {
        matches!(self, Self::BayHouse | Self::BayPair)
    }
    /// Whether this design is a standing civic or religious landmark (never thinned out or
    /// replaced by a street-block box).
    pub fn is_civic_landmark(self) -> bool {
        matches!(
            self,
            Self::Chapel
                | Self::ParishChurch
                | Self::Mosque
                | Self::Synagogue
                | Self::TempleHall
                | Self::Shikhara
                | Self::Vimana
                | Self::FireStation
                | Self::PoliceStation
                | Self::WaterTower
                | Self::Hospital
                | Self::WardHospital
                | Self::Friary
                | Self::Greyfriars
                | Self::BoardSchool
                | Self::WoodenSchool
                | Self::SchoolFront
                | Self::SchoolWing
                | Self::ChurchWall
                | Self::ChurchHall
                | Self::ChurchTower
                | Self::ChurchSpire
                | Self::ChurchDome
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Tradition {
    civic: Design,
    companion: Option<Design>,
    house: Option<Design>,
}

/// Where and when a regional tradition stands, and what it builds. The first rule that holds
/// for a site wins ([`TRADITIONS`]).
struct Rule {
    /// The culture regions (any one; none: anywhere).
    regions: &'static [&'static str],
    /// The years it covers, inclusive (astronomical).
    years: (i32, i32),
    /// A latitude-longitude box (south, north, west, east; inclusive) it keeps to, if any.
    patch: Option<[f64; 4]>,
    pick: Pick,
}

enum Pick {
    /// A civic building with its companion, and the house, if any.
    Pair(Design, Design, Option<Design>),
    /// A civic building alone, and the house, if any.
    Single(Design, Option<Design>),
    /// A rule of its own: `None` when it does not hold, so the next rule is tried.
    By(fn(&Place) -> Option<Tradition>),
}

const EVER: i32 = i32::MAX;

const fn rule(regions: &'static [&'static str], years: (i32, i32), pick: Pick) -> Rule {
    Rule {
        regions,
        years,
        patch: None,
        pick,
    }
}

const fn within(
    regions: &'static [&'static str],
    years: (i32, i32),
    patch: [f64; 4],
    pick: Pick,
) -> Rule {
    Rule {
        regions,
        years,
        patch: Some(patch),
        pick,
    }
}

// These are deliberately bounded art directions, not political borders. Intersect the
// small subregions with the game's culture polygons. Dates use astronomical years.
use Design::*;
use Pick::{By, Pair, Single};
const TRADITIONS: &[Rule] = &[
    rule(
        &["korea"],
        (650, EVER),
        Pair(StonePagoda, PalaceGate, Some(Hanok)),
    ),
    rule(&["japan-and-korea"], (600, EVER), By(japan)),
    rule(&["china"], (-200, EVER), By(china)),
    rule(&["india"], (-250, EVER), By(india)),
    within(
        &["southeast-asia"],
        (850, 1431),
        [10., 16., 102., 106.8],
        Single(Khmer, None),
    ),
    within(
        &["southeast-asia"],
        (1050, 1300),
        [18., 23., 93., 97.],
        Single(Bagan, None),
    ),
    within(
        &["southeast-asia"],
        (1350, EVER),
        [-8.9, -8., 114.45, 115.8],
        Pair(Meru, SplitGate, None),
    ),
    within(
        &["southeast-asia"],
        (780, 950),
        [-8.5, -6., 108., 112.],
        Single(Borobudur, None),
    ),
    rule(&["egypt"], (-2650, -1650), By(pyramid)),
    rule(&["egypt"], (-1550, -30), Pair(Pylon, Obelisk, None)),
    rule(
        &["central-mexico"],
        (1325, 1521),
        Pair(Aztec, BallCourt, None),
    ),
    within(
        &["mesoamerica"],
        (250, 1500),
        [13., 22., -93., -87.],
        Pair(Maya, BallCourt, None),
    ),
    within(
        &["andes"],
        (1430, 1533),
        [-22., -3., -80., -66.],
        Single(Terrace, Some(Kancha)),
    ),
    rule(&["aegean"], (-600, -145), Pair(GreekTemple, Theatre, None)),
    rule(&["italy"], (-100, 476), By(rome)),
    rule(&["persia"], (1100, EVER), By(persia)),
    rule(&[], (540, 1452), By(byzantine)),
    rule(&[], (1453, EVER), By(ottoman)),
    within(
        &["sahel", "western-sahel"],
        (1250, EVER),
        [11., 18., -13., 15.],
        Single(Banco, Some(SahelHouse)),
    ),
    within(&["frangistan"], (800, 1350), [55., 68., 4., 24.], By(norse)),
    within(
        &["frangistan"],
        (1000, 1500),
        [44., 55., -6., 19.],
        By(medieval_europe),
    ),
    rule(&["southwest-us"], (900, 1500), Single(Pueblo, Some(Pueblo))),
    rule(&["mississippi"], (900, 1500), Single(Mound, None)),
    within(
        &["north-america"],
        (1100, 1600),
        [39., 49., -81., -73.],
        Single(WoodlandHouse, Some(WoodlandHouse)),
    ),
    within(
        &["north-america"],
        (1100, 1600),
        [39., 48., -103., -95.],
        Single(EarthLodge, Some(EarthLodge)),
    ),
    rule(&["ethiopian-highlands"], (100, 350), Single(Stele, None)),
    within(
        &["ethiopian-highlands"],
        (1150, 1450),
        [11., 13., 38., 40.],
        Single(RockChurch, None),
    ),
    rule(
        &["ethiopian-highlands"],
        (1500, EVER),
        Single(RoundChurch, None),
    ),
    within(
        &["southern-africa"],
        (1100, 1450),
        [-21.5, -18., 29., 33.],
        Pair(Enclosure, ConicalTower, None),
    ),
];

/// A site as the rules read it.
struct Place<'a> {
    site: &'a Site,
    year: crate::deep_time::CalendarYear,
    lat: f64,
    lon: f64,
    geo: crate::geo::GeoDir,
    regions: &'static Regions,
}

impl Place<'_> {
    fn within(&self, id: &str) -> bool {
        self.regions
            .id(id)
            .is_some_and(|r| self.regions.contains(r, self.geo))
    }

    fn patch(&self, [south, north, west, east]: [f64; 4]) -> bool {
        (south..=north).contains(&self.lat) && (west..=east).contains(&self.lon)
    }

    /// One of `options`, by the site's seed.
    fn choice(&self, options: &[Design]) -> Design {
        options[self.site.seed as usize % options.len()]
    }
}

impl Rule {
    fn applies(&self, at: &Place) -> Option<Tradition> {
        let holds = (CalendarYear(self.years.0)..=CalendarYear(self.years.1)).contains(&at.year)
            && (self.regions.is_empty() || self.regions.iter().any(|id| at.within(id)))
            && self.patch.is_none_or(|p| at.patch(p));
        if !holds {
            return None;
        }
        match self.pick {
            Pair(civic, companion, house) => pair(civic, companion, house),
            Single(civic, house) => single(civic, house),
            By(rule) => rule(at),
        }
    }
}

fn pair(civic: Design, companion: Design, house: Option<Design>) -> Option<Tradition> {
    Some(Tradition {
        civic,
        companion: Some(companion),
        house,
    })
}

fn single(civic: Design, house: Option<Design>) -> Option<Tradition> {
    Some(Tradition {
        civic,
        companion: None,
        house,
    })
}

/// Japan (not Korea, south of 41.5° N): a castle town now and then from the Sengoku on, shrines
/// from 900, temples otherwise. Every house is a [`Minka`] until 1500; from then on the houses
/// are the town's machiya and the village's minka of [`super::japan`], roofed by date.
fn japan(at: &Place) -> Option<Tradition> {
    if at.within("korea") || at.lat >= 41.5 {
        return None;
    }
    let site = at.site;
    let house = (!super::japan::builds_houses(site, at.year.age())).then_some(Minka);
    match site.seed % 5 {
        0 if at.year >= CalendarYear(1570)
            && site.tier >= Tier::MarketTown
            && site.buildings >= 200 =>
        {
            pair(CastleKeep, Gatehouse, house)
        }
        1 | 2 if at.year >= CalendarYear(900) => pair(Shrine, Torii, house),
        _ => pair(Pagoda, TempleHall, house),
    }
}

/// China: a palace or a pavilion under the emperor's yellow tiles where a city or a recorded town
/// stood. A made-up small town has its temple instead, red-walled behind a timber gate.
fn china(at: &Place) -> Option<Tradition> {
    if matches!(at.site.origin, super::SiteOrigin::Lattice(_)) {
        return pair(TempleHall, PalaceGate, Some(ChineseHouse));
    }
    let civic = if at.year >= CalendarYear(300) && at.site.seed.is_multiple_of(3) {
        Pavilion
    } else {
        Palace
    };
    pair(civic, Gatehouse, Some(ChineseHouse))
}

fn india(at: &Place) -> Option<Tradition> {
    let (year, lat) = (at.year, at.lat);
    if year >= CalendarYear(1193) && lat > 23. && at.lon < 89. && at.site.seed.is_multiple_of(3) {
        single(Mughal, None)
    } else if (lat < 14. || at.site.style == Style::TempleTown) && year >= CalendarYear(1100) {
        // The vimana first: a temple town's sanctum, then the gateway at its court's gate
        // (Vijayanagara's too: Hampi's Virupaksha gopura stands some 50 m).
        pair(Vimana, Gopuram, None)
    } else if lat < 16. && year >= CalendarYear(600) {
        // The Dravidian temple of the Pallavas, Chalukyas and Cholas: a square shrine under
        // a pyramid of storeys and a domed cap (Mamallapuram's Shore Temple, about 700;
        // Thanjavur, 1010), before the gateways outgrew it.
        single(Vimana, None)
    } else if year >= CalendarYear(650) {
        single(Shikhara, None)
    } else {
        single(Stupa, None)
    }
}

/// The Old and Middle Kingdoms' pyramids, north of 28° N.
fn pyramid(at: &Place) -> Option<Tradition> {
    (at.lat > 28.).then_some(())?;
    single(Pyramid, None)
}

fn rome(at: &Place) -> Option<Tradition> {
    let civic = if at.year >= CalendarYear(125) {
        at.choice(&[Basilica, Arena, Pantheon])
    } else {
        Basilica
    };
    pair(civic, Aqueduct, None)
}

/// Iran's iwans, with wind towers in the hot south.
fn persia(at: &Place) -> Option<Tradition> {
    single(Iwan, (at.lat < 34.).then_some(WindTower))
}

/// Anatolia, or the Aegean east of 25° E.
fn anatolian(at: &Place) -> bool {
    at.within("anatolia") || (at.within("aegean") && at.lon > 25.)
}

/// The Marmara, Bosphorus and eastern Thrace corridor that remained under Constantinople until 1453.
fn marmara_corridor(at: &Place) -> bool {
    (40.0..=42.0).contains(&at.lat) && (26.0..=30.5).contains(&at.lon)
}

fn byzantine(at: &Place) -> Option<Tradition> {
    let active = (marmara_corridor(at) && at.year <= CalendarYear(1452))
        || (anatolian(at) && at.year <= CalendarYear(1070));
    active.then_some(())?;
    single(Byzantine, None)
}

/// The Ottomans from Constantinople's fall, west of 36° E.
fn ottoman(at: &Place) -> Option<Tradition> {
    ((anatolian(at) || marmara_corridor(at)) && at.lon < 36.).then_some(())?;
    single(Ottoman, None)
}

/// Scandinavia: longhouses, then stave churches and turf houses from 1100.
fn norse(at: &Place) -> Option<Tradition> {
    if at.year >= CalendarYear(1100) {
        single(Stave, Some(Turf))
    } else {
        single(Longhouse, Some(Longhouse))
    }
}

/// Romanesque, then Gothic churches and castles from 1150, among timber-framed houses.
fn medieval_europe(at: &Place) -> Option<Tradition> {
    let civic = if at.year < CalendarYear(1150) {
        Romanesque
    } else {
        at.choice(&[Gothic, Castle])
    };
    single(civic, Some(TimberFrame))
}

fn tradition(site: &Site, age: YearsBp) -> Option<Tradition> {
    if site.tier == Tier::Camp
        || site.city
        || matches!(
            site.style,
            Style::Modern | Style::Metro | Style::Colonial | Style::Frontier
        )
        || !(76.0..=4800.0).contains(&age.0)
    {
        return None;
    }
    let geo = render_to_geo(site.centre);
    let (lat, lon) = geo_to_latlon(geo);
    let at = Place {
        site,
        year: age.year(),
        lat,
        lon,
        geo,
        regions: Regions::shipped(),
    };
    TRADITIONS.iter().find_map(|r| r.applies(&at))
}

/// Work within the existing water, vegetation and collision budgets.
pub fn regional_layout(site: &Site, age: YearsBp) -> Layout {
    let mut out = traditional_layout(site, age);
    super::variety::mix(site, age, &mut out);
    super::friaries::place(site, age, &mut out);
    out
}

fn traditional_layout(site: &Site, age: YearsBp) -> Layout {
    if let super::SiteOrigin::Fabric(d) = site.origin
        && matches!(site.style, Style::Modern | Style::Metro)
        && age.date() >= YearCe(1840.0)
    {
        let (lat, lon) = geo_to_latlon(render_to_geo(site.centre));
        let share = brownstone_share(lat, lon, age.date());
        if share > 0. {
            let mut out = super::city::layout_with_brownstones(d, site, share);
            super::europe::mix(site, age, &mut out);
            return out;
        }
    }
    let mut out = layout(site);
    super::south_asia::mix(site, age, &mut out);
    super::madagascar::mix(site, age, &mut out);
    super::southeast_asia::mix(site, age, &mut out);
    super::africa::mix(site, age, &mut out);
    super::steppe::mix(site, age, &mut out);
    super::japan::mix(site, age, &mut out);
    super::pacific::mix(site, age, &mut out);
    super::caribbean::mix(site, age, &mut out);
    super::europe::mix(site, age, &mut out);
    modern_town_civic(site, age, &mut out);
    let Some(t) = tradition(site, age) else {
        return out;
    };
    // The distant blocks are made before the regional houses are styled.
    // Keep their roof finish across the transition from individual houses.
    if let Some(house) = t.house {
        for block in &mut out.masses {
            block.form = house.form();
        }
    }
    // A fraction of villages have a small sanctuary. Palaces, castles and
    // monumental civic complexes need a town. Hamlets only receive houses.
    let sanctuary = site.tier == Tier::Village
        && site.seed.rotate_left(13).is_multiple_of(7)
        && matches!(
            t.civic,
            Design::Shrine
                | Design::Pagoda
                | Design::StonePagoda
                | Design::Stupa
                | Design::Bagan
                | Design::Shikhara
                | Design::Vimana
                | Design::Stave
                | Design::Romanesque
                | Design::RoundChurch
        );
    // A district of a city ringed round its great temple raises no temple of its own: the
    // district that holds the great temple raises it ([`super::city::fabric::rings`]).
    let ringed_elsewhere = matches!(
        site.origin,
        super::SiteOrigin::Fabric(d) if d.temple.is_some() && !d.holds_temple()
    );
    // A district of a city whose temples open onto bazaar streets raises a temple for each one
    // standing on its ground, and none where none does ([`super::city::fabric::bazaars`]).
    let temples = match site.origin {
        super::SiteOrigin::Fabric(d) if d.bazaars != 0 => super::city::temples_held(d, site),
        // The Maya's stand on the plots of their plazas alone.
        _ if super::maya::patios(site) => usize::from(super::maya::has_plaza(&out)),
        _ => 1,
    };
    let town = (site.tier >= Tier::MarketTown || sanctuary) && !ringed_elsewhere && temples > 0;
    let civic_start = if !town {
        None
    } else if t.house == Some(ChineseHouse) && matches!(site.origin, super::SiteOrigin::Fabric(_)) {
        chinese_hall_plot(site.seed, &out.buildings)
    } else {
        Some(0)
    };
    let mut civic = std::iter::repeat_n([Some(t.civic), t.companion], temples)
        .flatten()
        .flatten();
    for (i, b) in out.buildings.iter_mut().enumerate() {
        if matches!(b.form, FORM_SPHERE | FORM_MOUND | FORM_PALISADE) {
            continue;
        }
        let feature = if civic_start.is_some_and(|start| i >= start) {
            civic.next()
        } else {
            None
        };
        let residence = if b.form == FORM_STEPPED {
            None
        } else {
            t.house
        };
        let Some(design) = feature.or(residence) else {
            continue;
        };
        if feature.is_some() {
            let width = 2. * b.footprint.half[0].min(b.footprint.half[1]) as f32;
            let ratio = match design {
                Design::Pagoda
                | Design::Pavilion
                | Design::StonePagoda
                | Design::Shikhara
                | Design::Vimana
                | Design::Gopuram
                | Design::Stele
                | Design::Obelisk
                | Design::Bagan => 1.8,
                Design::BallCourt
                | Design::Arena
                | Design::Theatre
                | Design::Enclosure
                | Design::Terrace => 0.35,
                _ => 0.85,
            };
            b.height_m = (width * ratio).clamp(3., if sanctuary { 12. } else { 42. });
            b.material = MATERIAL_MONUMENT;
        }
        b.form = design.form();
    }
    super::china::mix(site, age, &mut out);
    out
}

/// The first two plots are always at the same corner of a 500 m district.
/// Give roughly a third of districts a hall and gate, on neighbouring plots
/// in a seeded row. Keep the order of the houses intact for water fitting.
fn chinese_hall_plot(seed: u32, buildings: &[Building]) -> Option<usize> {
    use super::sites::seed_unit_at;
    if buildings.len() < 2 || seed_unit_at(seed, 76, 0) >= 1. / 3. {
        return None;
    }
    let n = buildings.len() - 1;
    let start = (seed_unit_at(seed, 76, 1) * n as f64) as usize;
    (start..n).chain(0..start).find(|&i| {
        let a = buildings[i].footprint;
        let b = buildings[i + 1].footprint;
        let [along, across] = a.to_local(b.centre[0], b.centre[1]);
        // Allow the party gap and the variation in house width, but no street.
        a.yaw == b.yaw && across.abs() < 0.01 && along.abs() <= a.half[0] + b.half[0] + 2.
    })
}

/// Picks the first eligible building at or after `start` (wrapping) not already in `used`.
fn pick_civic_slot(buildings: &[Building], start: usize, used: &[usize]) -> Option<usize> {
    let eligible = |b: &Building| {
        !matches!(
            b.form,
            FORM_STEPPED | FORM_SPHERE | FORM_MOUND | FORM_PALISADE
        ) && b.footprint.half[0].min(b.footprint.half[1]) >= 4.0
    };
    (0..buildings.len())
        .map(|d| (start + d) % buildings.len())
        .find(|i| !used.contains(i) && eligible(&buildings[*i]))
}

/// Restyles one eligible building into a regionally appropriate place of worship.
fn place_town_worship(
    site: &Site,
    lat: f64,
    lon: f64,
    year: YearCe,
    out: &mut Layout,
    used: &mut Vec<usize>,
) {
    let wants_worship = site.tier >= Tier::MarketTown
        || (site.tier == Tier::Village
            && site.buildings >= 25
            && super::sites::seed_unit_at(site.seed, 71, 0) < 0.35);
    if !wants_worship {
        return;
    }
    let Some(idx) = pick_civic_slot(&out.buildings, 0, used) else {
        return;
    };
    let design =
        super::city::worship_design(super::city::faith_at(lat, lon, year, site.seed), lat, lon);
    let b = &mut out.buildings[idx];
    if design == Design::Chapel && b.footprint.half[0] > b.footprint.half[1] {
        b.footprint.half.swap(0, 1);
        b.footprint.yaw += std::f64::consts::FRAC_PI_2;
    }
    let draw = super::sites::seed_unit_at(site.seed, 71, 1) as f32;
    b.height_m = if site.tier >= Tier::MarketTown {
        16.0 + 8.0 * draw
    } else {
        11.0 + 4.0 * draw
    };
    b.form = design.form();
    b.material = MATERIAL_MONUMENT;
    used.push(idx);
}

/// Restyles eligible buildings into a fire station (and, in larger towns, a police station).
fn place_town_stations(site: &Site, year: YearCe, out: &mut Layout, used: &mut Vec<usize>) {
    if year < super::city::STATIONS_FROM_CE
        || !matches!(
            site.style,
            Style::Modern | Style::Metro | Style::Grid | Style::Plain
        )
        || site.tier < Tier::MarketTown
        || site.buildings < 40
    {
        return;
    }
    let len = out.buildings.len();
    if let Some(idx) = pick_civic_slot(&out.buildings, len / 4, used) {
        let b = &mut out.buildings[idx];
        if b.footprint.half[0] < b.footprint.half[1] {
            b.footprint.half.swap(0, 1);
            b.footprint.yaw += std::f64::consts::FRAC_PI_2;
        }
        let draw = super::sites::seed_unit_at(site.seed, 71, 2) as f32;
        b.height_m = 17.0 + 3.0 * draw;
        b.form = Design::FireStation.form();
        b.material = MATERIAL_BAKED_BRICK;
        used.push(idx);
    }
    if site.tier == Tier::Town
        && site.buildings >= 100
        && let Some(idx) = pick_civic_slot(&out.buildings, len / 2, used)
    {
        let b = &mut out.buildings[idx];
        let draw = super::sites::seed_unit_at(site.seed, 71, 3) as f32;
        b.height_m = 10.0 + 3.0 * draw;
        b.form = Design::PoliceStation.form();
        b.material = MATERIAL_STONE;
        used.push(idx);
    }
}

/// Restyles one eligible building into a freestanding municipal water tower where appropriate.
fn place_town_water_tower(
    site: &Site,
    lat: f64,
    lon: f64,
    year: YearCe,
    out: &mut Layout,
    used: &[usize],
) {
    if year < super::city::WATER_TOWERS_FROM_CE
        || !matches!(
            site.style,
            Style::Modern | Style::Metro | Style::Grid | Style::Plain
        )
        || site.tier < Tier::MarketTown
        || !super::city::water_tower_region(lat, lon, year)
        || super::sites::seed_unit_at(site.seed, 72, 0) >= 0.4
    {
        return;
    }
    let len = out.buildings.len();
    if let Some(idx) = pick_civic_slot(&out.buildings, (3 * len) / 4, used) {
        let b = &mut out.buildings[idx];
        let draw = super::sites::seed_unit_at(site.seed, 72, 1) as f32;
        b.footprint.half = [5.5, 5.5];
        b.height_m = 30.0 + 8.0 * draw;
        b.form = Design::WaterTower.form();
        b.material = MATERIAL_STONE;
    }
}

/// Restyles a handful of buildings in a generated lattice or documented town of the recent past
/// or present (`Modern`, `Metro`, `Colonial`, `Grid`) into a place of worship, fire station,
/// police station and/or municipal water tower.
fn modern_town_civic(site: &Site, age: YearsBp, out: &mut Layout) {
    let year = age.date();
    if !matches!(
        site.origin,
        super::SiteOrigin::Lattice(_) | super::SiteOrigin::Documented(_)
    ) || !matches!(
        site.style,
        Style::Modern | Style::Metro | Style::Colonial | Style::Grid | Style::Plain
    ) || site.tier == Tier::Camp
        || out.buildings.is_empty()
        || year < super::city::WORSHIP_FROM_CE
    {
        return;
    }
    let (lat, lon) = geo_to_latlon(render_to_geo(site.centre));
    let mut used = Vec::new();
    place_town_worship(site, lat, lon, year, out, &mut used);
    place_town_stations(site, year, out, &mut used);
    place_town_water_tower(site, lat, lon, year, out, &used);
}

/// Approximate share of residential blocks with high-stoop rowhouses. These
/// are art direction for already built districts, not a survey of addresses.
/// Neighbourhood centres (degrees), radius (km), first era and peak share.
/// See NYC LPC's Rowhouse Manual and historic district maps, Boston's South
/// End, Albany's Center Square and the Spruce Street houses in Philadelphia.
/// Baltimore's rows ([`rowhouse_at`]) are of brick, dated by style after Baltimore
/// magazine's history of the rowhome and Baltimore Heritage's anatomy of one.
///
/// Toronto's are bay-and-gable houses, from the 1870s to about 1895
/// ([Wikipedia](https://en.wikipedia.org/wiki/Bay-and-gable)); the neighbourhoods and shares are
/// estimates.
pub fn brownstone_share(lat: f64, lon: f64, year: YearCe) -> f64 {
    if in_old_toronto(lat, lon) {
        return share_of(&TORONTO, lat, lon, year);
    }
    if year < YearCe(1840.0) || !(39.2..43.).contains(&lat) || !(-76.7..-70.9).contains(&lon) {
        return 0.;
    }
    share_of(&ROWHOUSES, lat, lon, year)
}

/// A neighbourhood of rowhouses: its centre (degrees), its radius (km), the first year of them
/// and their peak share.
type Rows = (f64, f64, f64, f64, f64);

const ROWHOUSES: [Rows; 42] = [
    // Brooklyn, from the Heights through the western and central belts.
    (40.694, -73.996, 1.25, 1840., 0.90), // Brooklyn Heights
    (40.683, -73.995, 1.55, 1850., 0.90), // Cobble Hill / Carroll Gardens
    (40.688, -73.969, 1.70, 1850., 0.88), // Fort Greene / Clinton Hill
    (40.674, -73.966, 1.15, 1870., 0.91), // Prospect Heights
    (40.667, -73.981, 1.95, 1870., 0.96), // Park Slope
    (40.684, -73.943, 2.45, 1870., 0.94), // Bedford-Stuyvesant
    (40.674, -73.945, 1.90, 1880., 0.83), // Crown Heights
    (40.713, -73.957, 1.70, 1860., 0.45), // Williamsburg
    (40.728, -73.954, 1.10, 1870., 0.56), // Greenpoint
    (40.697, -73.922, 1.85, 1880., 0.43), // Bushwick
    (40.644, -74.008, 1.55, 1890., 0.57), // Sunset Park
    // Western Queens. More brick and mixed housing beyond Hunters Point.
    (40.747, -73.947, 1.05, 1870., 0.91),
    (40.766, -73.927, 1.85, 1880., 0.48), // Astoria
    (40.744, -73.920, 1.45, 1900., 0.37), // Sunnyside
    (40.705, -73.907, 1.85, 1890., 0.66), // Ridgewood
    (40.719, -73.906, 1.20, 1900., 0.32), // southwestern Maspeth
    // Manhattan and the Hudson waterfront.
    (40.733, -74.001, 1.25, 1840., 0.53),
    (40.745, -74.001, 1.15, 1850., 0.50),
    (40.783, -73.978, 1.65, 1880., 0.55),
    (40.806, -73.947, 1.75, 1880., 0.78),
    (40.825, -73.944, 1.15, 1890., 0.67),
    (40.742, -74.030, 1.40, 1860., 0.69), // Hoboken
    (40.722, -74.046, 1.25, 1850., 0.74), // Jersey City
    // Boston, Albany, Troy and Philadelphia.
    (42.342, -71.074, 1.35, 1850., 0.87), // South End
    (42.352, -71.081, 1.35, 1860., 0.78), // Back Bay
    (42.653, -73.764, 1.05, 1850., 0.68), // Center Square
    (42.726, -73.690, 0.85, 1860., 0.46),
    (39.948, -75.174, 1.10, 1860., 0.35), // Rittenhouse
    // Baltimore. Fells Point and Federal Hill are older than the first era here.
    (39.283, -76.593, 0.95, 1840., 0.75), // Fells Point
    (39.279, -76.612, 0.85, 1840., 0.80), // Federal Hill
    (39.298, -76.616, 0.80, 1850., 0.62), // Mount Vernon
    (39.287, -76.642, 0.95, 1850., 0.82), // Union Square
    (39.299, -76.639, 1.00, 1850., 0.80), // Franklin, Harlem and Lafayette Squares
    (39.307, -76.626, 0.90, 1860., 0.80), // Bolton Hill
    (39.281, -76.634, 0.80, 1860., 0.74), // Pigtown
    (39.282, -76.576, 0.95, 1860., 0.86), // Canton
    (39.271, -76.592, 0.75, 1860., 0.72), // Locust Point
    (39.290, -76.583, 1.00, 1870., 0.88), // Butchers Hill and Patterson Park
    (39.299, -76.591, 1.10, 1880., 0.84), // north of Patterson Park
    (39.315, -76.633, 0.80, 1880., 0.68), // Reservoir Hill
    (39.286, -76.566, 1.00, 1890., 0.86), // Highlandtown
    (39.325, -76.616, 1.10, 1890., 0.55), // Charles Village
];

/// Old Toronto's streets of bay-and-gable houses.
const TORONTO: [Rows; 13] = [
    (43.6545, -79.3600, 0.55, 1865., 0.55), // Corktown
    (43.6668, -79.3668, 0.75, 1870., 0.88), // Cabbagetown
    (43.6610, -79.3740, 0.55, 1870., 0.40), // Garden District
    (43.6548, -79.4010, 0.55, 1870., 0.78), // Kensington and Chinatown
    (43.6562, -79.4110, 0.80, 1875., 0.82), // Palmerston and Little Italy
    (43.6490, -79.4150, 0.90, 1875., 0.80), // Trinity Bellwoods
    (43.6690, -79.4060, 0.95, 1875., 0.78), // The Annex
    (43.6650, -79.4200, 0.80, 1885., 0.66), // Seaton Village and Christie Pits
    (43.6510, -79.4270, 0.90, 1880., 0.70), // Little Portugal and Brockton
    (43.6400, -79.4370, 0.90, 1880., 0.62), // Parkdale
    (43.6680, -79.3500, 0.95, 1880., 0.74), // Riverdale
    (43.6610, -79.3400, 0.95, 1885., 0.60), // Leslieville
    (43.6735, -79.3905, 0.45, 1870., 0.60), // Yorkville
];

fn in_old_toronto(lat: f64, lon: f64) -> bool {
    (43.62..43.69).contains(&lat) && (-79.46..-79.32).contains(&lon)
}

/// The largest share at `lat`, `lon` of the `neighbourhoods` built by `year`.
fn share_of(neighbourhoods: &[Rows], lat: f64, lon: f64, year: YearCe) -> f64 {
    let east = 111.2 * lat.to_radians().cos();
    let mut share: f64 = 0.;
    for &(y, x, radius, start, peak) in neighbourhoods {
        let distance = ((lat - y) * 111.2).hypot((lon - x) * east);
        if year >= YearCe(start) && distance < radius {
            // Let the mix taper over the outer third of each neighbourhood.
            share = share.max(peak * (3. * (1. - distance / radius)).min(1.));
        }
    }
    share
}

/// Which rowhouse the neighbourhoods of [`brownstone_share`] built at `lat`, `lon`: Baltimore's
/// stand at the pavement's edge in red brick, over a few steps of white marble. The cities
/// north of it set theirs behind high stoops. Old Toronto built houses with a tall bay under a
/// gable beside the door.
pub fn rowhouse_at(lat: f64, lon: f64) -> Design {
    if in_old_toronto(lat, lon) {
        Design::BayHouse
    } else if lat < 39.6 {
        Design::MarbleRowhouse
    } else {
        Design::Brownstone
    }
}

#[cfg(test)]
mod tradition_tests {
    use super::*;

    /// The table names regions by id: each must be a shipped region, and each rule's years and
    /// box must be the right way round, or the rule could never hold.
    #[test]
    fn every_rule_can_hold() {
        let regions = Regions::shipped();
        for (n, rule) in TRADITIONS.iter().enumerate() {
            for id in rule.regions {
                assert!(regions.id(id).is_some(), "rule {n}: no region {id}");
            }
            assert!(
                rule.years.0 <= rule.years.1,
                "rule {n}: years {:?}",
                rule.years
            );
            if let Some([south, north, west, east]) = rule.patch {
                assert!(
                    south < north && west < east,
                    "rule {n}: box {:?}",
                    rule.patch
                );
            }
        }
    }

    #[test]
    fn bosphorus_switches_from_byzantine_to_ottoman_in_1453() {
        use crate::deep_time::CalendarYear;
        let pick = |lat: f64, lon: f64, year: i32| {
            let g = crate::geo::latlon_to_geo(lat, lon);
            let site = Site {
                origin: crate::settlement::SiteOrigin::Documented(0),
                tier: Tier::Town,
                kit: crate::settlement::KitId(0),
                centre: crate::geo::geo_to_render(g),
                seed: 1,
                buildings: 200,
                city: false,
                farming: false,
                platform_top_m: None,
                setting: crate::settlement::Setting::OPEN,
                style: Style::Castrum,
                room_m: None,
            };
            let p = Place {
                site: &site,
                year: CalendarYear(year),
                lat,
                lon,
                geo: g,
                regions: Regions::shipped(),
            };
            TRADITIONS
                .iter()
                .find_map(|r| r.applies(&p))
                .map(|t| t.civic)
        };
        // Bosphorus coastal town stays Byzantine until 1452, then Ottoman from 1453.
        assert_eq!(pick(41.02, 29.01, 1200), Some(Byzantine));
        assert_eq!(pick(41.02, 29.01, 1452), Some(Byzantine));
        assert_eq!(pick(41.02, 29.01, 1453), Some(Ottoman));
        // Interior Anatolia still ends Byzantine civic tradition after Manzikert (1070).
        assert_eq!(pick(38.73, 35.48, 1070), Some(Byzantine));
        assert_eq!(pick(38.73, 35.48, 1200), None);
        assert_eq!(pick(38.73, 35.48, 1453), Some(Ottoman));
    }

    #[test]
    fn delhi_includes_indo_islamic_civic_architecture_from_1193() {
        use crate::deep_time::CalendarYear;
        let pick = |year: i32, seed: u32| {
            let g = crate::geo::latlon_to_geo(28.61, 77.21);
            let site = Site {
                origin: crate::settlement::SiteOrigin::Documented(0),
                tier: Tier::Town,
                kit: crate::settlement::KitId(0),
                centre: crate::geo::geo_to_render(g),
                seed,
                buildings: 200,
                city: false,
                farming: false,
                platform_top_m: None,
                setting: crate::settlement::Setting::OPEN,
                style: Style::Medina,
                room_m: None,
            };
            let p = Place {
                site: &site,
                year: CalendarYear(year),
                lat: 28.61,
                lon: 77.21,
                geo: g,
                regions: Regions::shipped(),
            };
            india(&p).map(|t| t.civic)
        };
        assert_eq!(pick(1100, 3), Some(Shikhara));
        assert_eq!(pick(1250, 3), Some(Mughal));
        assert_eq!(pick(1250, 1), Some(Shikhara));
        assert_eq!(pick(1650, 6), Some(Mughal));
    }
}
