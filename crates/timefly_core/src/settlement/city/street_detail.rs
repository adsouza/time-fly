//! Street detail at close range (Tony, 2026-12-18: bus shelters along city roads, traffic lights
//! at intersections, sidewalks and bike lanes along streets; nothing dedicated to private cars):
//! what OpenStreetMap records about the streets of the present-day street packs, which the game
//! draws at the Present stop within a few hundred metres of the camera.
//!
//! - **Furniture**: traffic signals, marked crossings and bus stops, each a point with its
//!   details and its country's street style ([`Style`]).
//! - **Sides**: each tagged street's sidewalks and cycle lanes, by its OSM way id, which the
//!   street packs carry ([`way_of_row`]).
//!
//! Both stream with the street packs (Tony, 2026-12-18: "Stream by area", not tables loaded at
//! start): each `modern-streets` pack pairs a `modern-roads` pack of the same number, frame for
//! frame with the same bounds, so a tile reads the detail of exactly the streets it draws. A frame
//! holds the sides of its road frame's ways and the furniture within its bounds (each piece in
//! one frame only); [`decode_frame`] reads one. `tools/bakers/bake_street_detail.py` writes them and
//! documents the layout. © OpenStreetMap contributors (ODbL 1.0).
//!
//! The rules for streets the map says nothing about are here too: a city street's sidewalks
//! ([`sidewalk_m`]), which the shell draws unless the street's tags rule them out.
//!
//! **Older stops and generated streets** (Tony, 2026-12-18: older years too, by era) have no
//! mapped detail, so it follows the era: kerbed pavements from [`SIDEWALKS_FROM_CE`] in cities
//! whose streets are paved, signals at the busiest junctions from [`SIGNALS_FROM_CE`], painted
//! crossings on their approaches from [`LINES_FROM_CE`] ([`crossing_markings`]), each in its
//! country's street style of the time ([`country_style`]).

use super::bike_racks::{Cycling, cycling_in};
use super::cycle_colours::{LaneColour, cycle_colours};
use crate::deep_time::YearCe;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::region::frame::FrameBasis;
use crate::table_read::Fault;

/// A street pack frame's payload (after its Zstandard inflate) starts with this.
pub const FRAME_MAGIC: &[u8; 3] = b"MS1";
const FURNITURE_BYTES: usize = 11;
const SIDES_BYTES: usize = 10;

/// A country's street style: the side its traffic keeps to, how its signal heads are mounted,
/// the colour of its cycle lanes and how much its people cycle.
#[derive(
    Copy, Clone, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub struct Style(pub u16);

/// How a country's signal heads are mounted.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Mounting {
    /// On posts at the corners, a head at eye level and one higher up (Europe and most places).
    Posts,
    /// On mast arms reaching over the lanes from the corners (North America).
    MastArms,
    /// Horizontal heads on arms over the kerb lane (Japan).
    Horizontal,
}

impl Style {
    /// Whether traffic keeps to the left.
    pub fn left_hand(self) -> bool {
        self.0 & 1 != 0
    }

    pub fn mounting(self) -> Mounting {
        match (self.0 >> 1) & 3 {
            1 => Mounting::MastArms,
            2 => Mounting::Horizontal,
            _ => Mounting::Posts,
        }
    }

    /// Whether cycle lanes and tracks are surfaced in red (the Netherlands, Belgium).
    pub fn red_lanes(self) -> bool {
        (self.0 >> 3) & 1 != 0
    }

    /// Whether cycle lanes and tracks are painted green: North America's (the US's green
    /// coloured pavement, adopted from 2011, Canada's and Mexico City's after it), Australia's
    /// and New Zealand's. The street packs mark North America by its mast-arm signals;
    /// [`country_style`] sets [`GREEN_LANES`] for all of them.
    pub fn green_lanes(self) -> bool {
        !self.red_lanes() && (self.mounting() == Mounting::MastArms || self.0 & GREEN_LANES != 0)
    }

    /// The colour its cycle lanes and tracks along streets are surfaced in, where they are: the
    /// street packs' red and green, else the city's ([`cycle_colours`]).
    pub fn lanes(self) -> Option<LaneColour> {
        if self.red_lanes() {
            Some(LaneColour::Red)
        } else if self.green_lanes() {
            Some(LaneColour::Green)
        } else {
            lane_colour(self.0 >> LANES_SHIFT)
        }
    }

    /// The colour they take across a side street, where it isn't their own ([`cycle_colours`]).
    pub fn lane_crossings(self) -> Option<LaneColour> {
        lane_colour(self.0 >> LANE_CROSSINGS_SHIFT)
    }

    /// The colour its cycle paths away from streets are surfaced in, where they are.
    pub fn cycle_paths(self) -> Option<LaneColour> {
        self.lanes().filter(|_| self.0 & COLOURED_PATHS != 0)
    }

    /// This style with `city`'s lane colours and cycling ([`country_style`]'s bits): the street
    /// packs carry no such bits, so a present-day street takes them from the city it runs through.
    pub fn with_lanes_of(self, city: Style) -> Style {
        Style(self.0 | city.0 & (GREEN_LANES | CYCLING | CITY_COLOURS))
    }

    /// This style with the cycle lanes' colours of the city `name` in `country`.
    pub fn coloured_as(self, name: &str, country: &str) -> Style {
        let colours = cycle_colours(name, country);
        Style(
            self.0 & !CITY_COLOURS
                | colour_bits(colours.lanes) << LANES_SHIFT
                | colour_bits(colours.crossings) << LANE_CROSSINGS_SHIFT
                | if colours.paths { COLOURED_PATHS } else { 0 },
        )
    }

    /// How much people cycle here ([`country_style`]); much wherever cycle lanes are red.
    pub fn cycling(self) -> Cycling {
        match (self.0 & CYCLING) >> CYCLING_SHIFT {
            _ if self.red_lanes() => Cycling::Much,
            0 => Cycling::Little,
            1 => Cycling::Some,
            _ => Cycling::Much,
        }
    }

    /// Whether its painted crossings stay two lines ([`crossing_markings`]).
    pub(super) fn paints_two_lines(self) -> bool {
        self.0 & NORTH_AMERICA != 0
    }
}

/// What a crossing's paint looks like.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Markings {
    /// Wide bars along the street (a zebra or continental crossing).
    Zebra,
    /// Two lines across the street (or a ladder where the map says so; drawn as two lines).
    Lines,
}

/// One piece of mapped street furniture.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Kind {
    /// Traffic signals: at a junction, or facing one way along the street (`Some(true)` the
    /// way's own direction, `Some(false)` against it); `pedestrian` for a crossing's signal.
    Signal {
        facing: Option<bool>,
        pedestrian: bool,
    },
    /// A marked crossing, and whether it has its own signals.
    Crossing { markings: Markings, signals: bool },
    /// A bus stop: a shelter or just a pole and sign, and whether it has a bench.
    BusStop { shelter: bool, bench: bool },
}

/// A mapped piece of street furniture where OpenStreetMap places it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Furniture {
    pub lat: f64,
    pub lon: f64,
    pub kind: Kind,
    pub style: Style,
}

/// A piece of street furniture in a region (local metres, east and south).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Placed {
    pub at: [f64; 2],
    pub kind: Kind,
    pub style: Style,
}

fn kind(code: u8, detail: u8) -> Option<Kind> {
    Some(match code {
        1 => Kind::Signal {
            facing: match detail & 3 {
                1 => Some(true),
                2 => Some(false),
                _ => None,
            },
            pedestrian: detail & 4 != 0,
        },
        2 => Kind::Crossing {
            markings: match detail & 3 {
                1 => Markings::Zebra,
                2 => Markings::Lines,
                _ => return None,
            },
            signals: detail & 16 != 0,
        },
        3 => Kind::BusStop {
            shelter: detail & 1 != 0,
            bench: detail & 2 != 0,
        },
        _ => return None,
    })
}

/// One street pack frame's detail: its ways' tagged sides and its furniture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FrameDetail {
    pub sides: Vec<(u64, Sides)>,
    pub furniture: Vec<Furniture>,
}

/// Reads an inflated street pack frame: [`FRAME_MAGIC`], the u32 counts of its sides and its
/// furniture (little-endian), then the rows. A side row is a u64 way id and a u16 [`Sides`]
/// word; a furniture row is i32 latitude and longitude (ten-millionths of a degree), a kind code
/// and its detail byte, and a [`Style`] byte. Furniture of a kind this build does not know (or a
/// crossing without markings) is left out.
pub fn decode_frame(raw: &[u8]) -> Result<FrameDetail, Fault> {
    let body = raw
        .strip_prefix(FRAME_MAGIC)
        .ok_or(Fault::Header("street detail"))?;
    let count = |k: usize| {
        body.get(k..k + 4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize)
    };
    let (Some(sides), Some(furniture)) = (count(0), count(4)) else {
        return Err(Fault::Truncated { at: raw.len() });
    };
    let rows = &body[8..];
    let expected = sides * SIDES_BYTES + furniture * FURNITURE_BYTES;
    if rows.len() != expected {
        return Err(Fault::Length {
            found: rows.len(),
            expected,
        });
    }
    let (side_rows, furniture_rows) = rows.split_at(sides * SIDES_BYTES);
    let i32_at = |r: &[u8], k: usize| i32::from_le_bytes(r[k..k + 4].try_into().unwrap());
    Ok(FrameDetail {
        sides: side_rows
            .as_chunks::<SIDES_BYTES>()
            .0
            .iter()
            .map(|r| {
                (
                    u64::from_le_bytes(r[..8].try_into().unwrap()),
                    Sides(u16::from_le_bytes([r[8], r[9]])),
                )
            })
            .collect(),
        furniture: furniture_rows
            .as_chunks::<FURNITURE_BYTES>()
            .0
            .iter()
            .filter_map(|r| {
                Some(Furniture {
                    lat: f64::from(i32_at(r, 0)) * 1e-7,
                    lon: f64::from(i32_at(r, 4)) * 1e-7,
                    kind: kind(r[8], r[9])?,
                    style: Style(u16::from(r[10])),
                })
            })
            .collect(),
    })
}

/// A piece of furniture in the region of `basis`, in its frame (east and south).
pub fn place(furniture: &Furniture, basis: &FrameBasis) -> Option<Placed> {
    let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(furniture.lat, furniture.lon)))?;
    Some(Placed {
        at: [x, z],
        kind: furniture.kind,
        style: furniture.style,
    })
}

/// A sidewalk's state on one side of a street, as tagged.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Sidewalk {
    /// Untagged: the street's class and place decide ([`sidewalk_m`]).
    Unknown,
    Yes,
    No,
    /// Mapped as its own footway, which the street packs draw as a path.
    Separate,
}

/// A cycle lane's kind on one side of a street.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Cycle {
    None,
    /// Painted on the carriageway.
    Lane,
    /// Its own kerbed strip between the carriageway and the sidewalk.
    Track,
    /// Bicycle symbols on a lane shared with traffic.
    SharedLane,
    /// A bus lane shared with cycles.
    BusLane,
    /// Mapped as its own cycleway, which the street packs draw as a path.
    Separate,
}

fn cycle(code: u16) -> Cycle {
    match code {
        1 => Cycle::Lane,
        2 => Cycle::Track,
        3 => Cycle::SharedLane,
        4 => Cycle::BusLane,
        5 => Cycle::Separate,
        _ => Cycle::None,
    }
}

fn sidewalk(code: u16) -> Sidewalk {
    match code {
        1 => Sidewalk::Yes,
        2 => Sidewalk::No,
        3 => Sidewalk::Separate,
        _ => Sidewalk::Unknown,
    }
}

/// A street's tagged sides (the bake's `TSS1` word), relative to the way's own direction.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Sides(pub u16);

impl Sides {
    /// The sidewalk on the way's left (`left`) or right side.
    pub fn sidewalk(self, left: bool) -> Sidewalk {
        sidewalk(if left { self.0 } else { self.0 >> 2 } & 3)
    }

    /// The cycle lane on the way's left (`left`) or right side, where traffic keeps left
    /// (`left_hand`) or right: a one-way street's lane tagged without a side takes the kerb side
    /// of its traffic, or the other side when it runs against it.
    pub fn cycle(self, left: bool, left_hand: bool) -> Cycle {
        let tagged = cycle(if left { self.0 >> 4 } else { self.0 >> 7 } & 7);
        if tagged != Cycle::None {
            return tagged;
        }
        let kept = (self.0 >> 12) & 15;
        if kept & 7 == 0 {
            return Cycle::None;
        }
        // Traffic runs along the way unless the street is one-way against it.
        let reversed = (self.0 >> 10) & 3 == 2;
        let contraflow = kept & 8 != 0;
        // The kerb side of the traffic's own direction, in the way's terms.
        let kerb_left = left_hand != reversed;
        if left == (kerb_left != contraflow) {
            cycle(kept & 7)
        } else {
            Cycle::None
        }
    }

    /// Whether the street is one-way.
    pub fn one_way(self) -> bool {
        (self.0 >> 10) & 3 != 0
    }
}

/// The OSM way behind a present-day street pack row's id: the packs keep the tiles' feature ids,
/// `way id × 10 + 2`, with the way's node order. Other ids (ending in 0: lines the tiles merged or
/// renumbered, which name no way) have `None`.
pub fn way_of_row(id: u64) -> Option<u64> {
    (id % 10 == 2).then_some(id / 10)
}

/// The kerb's height over the carriageway (m).
pub const KERB_M: f64 = 0.15;
/// A cycle lane's width (m), painted inside the carriageway's edge; a track's, beside it.
pub const CYCLE_LANE_M: f64 = 1.5;
pub const CYCLE_TRACK_M: f64 = 1.8;

/// The sidewalk's width (m) beside a street drawn `width` m wide, by the class its width stands
/// for (the street packs estimate it by class: primary 9, secondary 8, tertiary 7, minor 6,
/// service 4): wide beside main streets, narrower beside side streets, none beside a service
/// road or alley unless tagged (`tagged`), when it takes a side street's.
pub fn sidewalk_m(width: f64, tagged: bool) -> Option<f64> {
    if width >= 8.5 {
        Some(3.5)
    } else if width >= 6.5 {
        Some(3.0)
    } else if width >= 5.5 || tagged {
        Some(2.2)
    } else {
        None
    }
}

/// How street lamps are shaped in a given era.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum LampStyle {
    /// Cast-iron post-top lantern (1850–1949).
    Lantern,
    /// Tall slender pole with cantilevered cobra-head luminaire (1950+).
    Cobra,
}

/// The year (CE) from which a paved city's streets have kerbed pavements beside them: the
/// raised, flagged footway of London's 1762 Paving Act and the Frangistan and American cities
/// after it, general by the mid-1800s (Tony, 2026-12-18: "pavements from 1850").
pub const SIDEWALKS_FROM_CE: YearCe = YearCe(1850.0);
/// The year (CE) from which kerbed city streets carry street lamps, and when tall cobra-head
/// luminaires replace cast-iron post-top lanterns.
pub const STREET_LAMPS_FROM_CE: YearCe = YearCe(1850.0);
pub const MODERN_LAMPS_FROM_CE: YearCe = YearCe(1950.0);
/// The year (CE) from which paved city streets carry cast-iron manhole covers and kerb grates.
pub const SEWERS_FROM_CE: YearCe = YearCe(1855.0);
/// The year (CE) from which urban streets carry overhead telephone and power utility poles.
pub const UTILITY_POLES_FROM_CE: YearCe = YearCe(1880.0);
/// The year from which a city's busiest junctions have traffic signals: electric signals from
/// Cleveland (1914) and Detroit (1920), Berlin's Potsdamer Platz tower (1924), London's first
/// automatic signals (1927); the 1929 stop has them at main junctions.
pub const SIGNALS_FROM_CE: YearCe = YearCe(1920.0);
/// The years from which a signalled junction's approaches have painted crossings: two lines
/// (from the 1930s), then zebra bars (Britain's 1951 zebra, continental Frangistan and Asia
/// after it; North America keeps the two lines).
pub const LINES_FROM_CE: YearCe = YearCe(1930.0);
pub const ZEBRAS_FROM_CE: YearCe = YearCe(1951.0);
/// The year from which signal heads hang from mast arms over North American junctions and
/// horizontal heads over Japan's ([`Mounting`]); posts at the corners before.
pub const OVERHEAD_SIGNALS_FROM_CE: YearCe = YearCe(1955.0);
/// The years from which pedestrian curb ramps, detectable tactile warning pads, and traffic-
/// calming curb bumpouts appear on urban streets.
pub const CURB_RAMPS_FROM_CE: YearCe = YearCe(1975.0);
pub const TACTILE_PAVING_FROM_CE: YearCe = YearCe(1990.0);
pub const BUMPOUTS_FROM_CE: YearCe = YearCe(1995.0);
/// The junctions an older stop's mapped streets signal: two of their streets at least this wide
/// (m, the street packs' width by class: primary 9, secondary 8), by year
/// ([`signal_width_m`]).
const EARLY_SIGNAL_WIDTH_M: f64 = 9.0;
const LATE_SIGNAL_WIDTH_M: f64 = 8.0;
/// The year from which signals spread from the main avenues to the secondary streets.
pub const SIGNALS_SPREAD_CE: YearCe = YearCe(1945.0);

/// Whether a paved city's streets have kerbed pavements in calendar `year`.
pub fn sidewalks_in(year: YearCe) -> bool {
    year >= SIDEWALKS_FROM_CE
}

/// The style of street lamp lining kerbed city streets in calendar `year`, if any.
pub fn lamp_style_in(year: YearCe) -> Option<LampStyle> {
    if year < STREET_LAMPS_FROM_CE {
        None
    } else if year < MODERN_LAMPS_FROM_CE {
        Some(LampStyle::Lantern)
    } else {
        Some(LampStyle::Cobra)
    }
}

/// Whether paved urban streets carry manhole covers and kerb-side storm drain grates in `year`.
pub fn sewers_in(year: YearCe) -> bool {
    year >= SEWERS_FROM_CE
}

/// Whether a kerbed street `street_width_m` wide carries overhead utility poles and wires in
/// calendar `year` under `style`: absent on the widest primary avenues, widespread before 1960,
/// and afterward kept underground in red-lane countries (Netherlands, Belgium) and limited to
/// narrower streets in Frangistan and the rest of the world than in North America, Japan,
/// Australia and New Zealand.
pub fn utility_poles_in(year: YearCe, style: Style, street_width_m: f64) -> bool {
    if year < UTILITY_POLES_FROM_CE || street_width_m >= 8.5 {
        return false;
    }
    if year < YearCe(1960.0) {
        return true;
    }
    if style.red_lanes() {
        return false;
    }
    if style.mounting() != Mounting::Posts || style.green_lanes() {
        street_width_m <= 7.5
    } else {
        street_width_m <= 6.5
    }
}

/// Whether pedestrian curb ramps appear at crossings and corners in calendar `year`.
pub fn curb_ramps_in(year: YearCe) -> bool {
    year >= CURB_RAMPS_FROM_CE
}

/// Whether pedestrian curb ramps carry yellow tactile warning paving in calendar `year`.
pub fn tactile_paving_in(year: YearCe) -> bool {
    year >= TACTILE_PAVING_FROM_CE
}

/// Whether traffic-calming curb bumpouts appear beside crossings and corners in calendar `year`.
pub fn bumpouts_in(year: YearCe) -> bool {
    year >= BUMPOUTS_FROM_CE
}

/// Whether a city's busiest junctions have traffic signals in `year`.
pub fn signals_in(year: YearCe) -> bool {
    year >= SIGNALS_FROM_CE
}

/// How wide (m) two streets of a junction must both be for its signals in `year`: only the
/// main avenues' before [`SIGNALS_SPREAD_CE`], the secondary streets' too after it; none before
/// [`SIGNALS_FROM_CE`].
pub fn signal_width_m(year: YearCe) -> Option<f64> {
    if !signals_in(year) {
        None
    } else if year < SIGNALS_SPREAD_CE {
        Some(EARLY_SIGNAL_WIDTH_M)
    } else {
        Some(LATE_SIGNAL_WIDTH_M)
    }
}

/// The paint of the crossings over a signalled junction's approaches in `year`, in `style`:
/// none before [`LINES_FROM_CE`], two lines, then zebra bars outside North America.
pub fn crossing_markings(year: YearCe, style: Style) -> Option<Markings> {
    if year < LINES_FROM_CE {
        None
    } else if year >= ZEBRAS_FROM_CE && !style.paints_two_lines() {
        Some(Markings::Zebra)
    } else {
        Some(Markings::Lines)
    }
}

/// [`Style`]'s bit for a North American country (its crossings keep two lines): above the bits
/// the street packs use.
const NORTH_AMERICA: u16 = 1 << 4;
/// Its cycle lanes and tracks are painted green ([`Style::green_lanes`]).
const GREEN_LANES: u16 = 1 << 5;
/// How much its people cycle ([`Style::cycling`]): two bits, [`Cycling`] in order.
const CYCLING_SHIFT: u16 = 6;
const CYCLING: u16 = 3 << CYCLING_SHIFT;
/// The city's own lane colours ([`cycle_colours`]): two bits each for its lanes and for where they
/// cross a side street, and one for whether its paths away from streets are coloured.
const LANES_SHIFT: u16 = 8;
const LANE_CROSSINGS_SHIFT: u16 = 10;
const COLOURED_PATHS: u16 = 1 << 12;
const CITY_COLOURS: u16 = 3 << LANES_SHIFT | 3 << LANE_CROSSINGS_SHIFT | COLOURED_PATHS;

/// A lane colour's two bits in a [`Style`], and back.
fn colour_bits(colour: Option<LaneColour>) -> u16 {
    match colour {
        None => 0,
        Some(LaneColour::Red) => 1,
        Some(LaneColour::Green) => 2,
        Some(LaneColour::Blue) => 3,
    }
}

fn lane_colour(bits: u16) -> Option<LaneColour> {
    match bits & 3 {
        1 => Some(LaneColour::Red),
        2 => Some(LaneColour::Green),
        3 => Some(LaneColour::Blue),
        _ => None,
    }
}

/// The countries (as `data/culture/cities/cities.json` names them) that paint their cycle lanes
/// green.
const GREEN_LANE_COUNTRIES: &[&str] = &[
    "United States of America",
    "Canada",
    "Mexico",
    "Puerto Rico",
    "Australia",
    "New Zealand",
];

/// The countries (as `data/culture/cities/cities.json` names them) whose traffic keeps left
/// today.
const LEFT_HAND: &[&str] = &[
    "Australia",
    "Bangladesh",
    "Britain",
    "Brunei",
    "Cyprus",
    "Guyana",
    "India",
    "Indonesia",
    "Ireland",
    "Jamaica",
    "Japan",
    "Kenya",
    "Malaysia",
    "Malta",
    "Mauritius",
    "Mozambique",
    "Nepal",
    "New Zealand",
    "Pakistan",
    "Singapore",
    "South Africa",
    "Sri Lanka",
    "Suriname",
    "Tanzania",
    "Thailand",
    "Trinidad and Tobago",
    "Uganda",
    "United Kingdom",
    "Wales",
    "Zambia",
    "Zimbabwe",
];

/// Countries whose traffic kept left until it changed over in the year given (Sweden's Dagen H,
/// the Austrian, Czechoslovak and Hungarian changes under German occupation, China, Korea and
/// the Philippines after the war, the River Plate countries in 1945, West Africa in the 1970s).
const LEFT_UNTIL: &[(&str, f64)] = &[
    ("Argentina", 1945.5),
    ("Austria", 1938.3),
    ("China", 1946.0),
    ("Czech Republic", 1939.2),
    ("Dem. People's Republic of Korea", 1946.0),
    ("Ethiopia", 1964.0),
    ("Ghana", 1974.6),
    ("Hungary", 1941.6),
    ("Italy", 1926.0),
    ("Myanmar", 1970.9),
    ("Nigeria", 1972.3),
    ("Panama", 1943.0),
    ("Paraguay", 1945.0),
    ("Philippines", 1946.0),
    ("Portugal", 1928.5),
    ("Republic of Korea", 1946.0),
    ("Sierra Leone", 1971.0),
    ("Slovakia", 1939.2),
    ("Spain", 1924.0),
    ("Sudan", 1973.0),
    ("Sweden", 1967.7),
    ("Taiwan", 1946.0),
    ("Uraguay", 1945.0),
];

/// The street style of the city `name` in `country` (`data/culture/cities/cities.json`) in
/// calendar `year`: the side its traffic keeps to then, its signals' mounting (overhead in North
/// America and Japan from [`OVERHEAD_SIGNALS_FROM_CE`], posts before and elsewhere), how much its
/// people cycle and its cycle lanes' colours ([`cycle_colours`]). The street packs' furniture carries its own present-day style.
pub fn country_style(name: &str, country: &str, year: YearCe) -> Style {
    let left = match name {
        // Kept left under Britain and Portugal and since; Gibraltar keeps right from 1929.
        "Hong Kong" | "Macao" => true,
        "Gibraltar" => year < YearCe(1929.0),
        _ => {
            LEFT_HAND.contains(&country)
                || LEFT_UNTIL
                    .iter()
                    .any(|&(c, until)| c == country && year < YearCe(until))
        }
    };
    let american = matches!(
        country,
        "United States of America" | "Canada" | "Mexico" | "Puerto Rico"
    );
    let mounting = match country {
        _ if year < OVERHEAD_SIGNALS_FROM_CE => 0,
        _ if american => 1,
        "Japan" => 2,
        _ => 0,
    };
    let green = GREEN_LANE_COUNTRIES.contains(&country);
    Style(
        u16::from(left)
            | mounting << 1
            | if american { NORTH_AMERICA } else { 0 }
            | if green { GREEN_LANES } else { 0 }
            | (cycling_in(country, year) as u16) << CYCLING_SHIFT,
    )
    .coloured_as(name, country)
}

/// The sidewalk's width (m) on each side of a generated city's street `gap_m` wide from block
/// to block (its whole width, unlike [`sidewalk_m`]'s carriageway): a fifth of it, between
/// 1.2 m and 3.5 m; none in a lane under 5 m.
pub fn gap_sidewalk_m(gap_m: f64) -> Option<f64> {
    (gap_m >= 5.0).then(|| (gap_m / 5.0).clamp(1.2, 3.5))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(left: u16, right: u16, cl: u16, cr: u16, oneway: u16, kept: u16) -> Sides {
        Sides(left | right << 2 | cl << 4 | cr << 7 | oneway << 10 | kept << 12)
    }

    #[test]
    fn tagged_sides_read_as_tagged() {
        let s = word(1, 3, 1, 2, 0, 0);
        assert_eq!(s.sidewalk(true), Sidewalk::Yes);
        assert_eq!(s.sidewalk(false), Sidewalk::Separate);
        assert_eq!(s.cycle(true, false), Cycle::Lane);
        assert_eq!(s.cycle(false, true), Cycle::Track);
        assert_eq!(Sides::default().sidewalk(true), Sidewalk::Unknown);
    }

    /// `cycleway=lane` on a one-way street lies on its traffic's kerb side: the right where
    /// traffic keeps right, the left in Britain or Japan; a contraflow lane on the other side;
    /// and a street one-way against its way flips both.
    #[test]
    fn a_one_way_streets_untagged_lane_takes_its_traffics_kerb() {
        let lane = word(0, 0, 0, 0, 1, 1);
        assert_eq!(
            [lane.cycle(true, false), lane.cycle(false, false)],
            [Cycle::None, Cycle::Lane]
        );
        assert_eq!(
            [lane.cycle(true, true), lane.cycle(false, true)],
            [Cycle::Lane, Cycle::None]
        );
        let contra = word(0, 0, 0, 0, 1, 1 | 8);
        assert_eq!(contra.cycle(true, false), Cycle::Lane);
        let backward = word(0, 0, 0, 0, 2, 2);
        assert_eq!(backward.cycle(true, false), Cycle::Track);
        assert!(backward.one_way());
    }

    #[test]
    fn rows_map_to_ways_only_from_openmaptiles_ids() {
        // Fifth Avenue's southbound way 34080508 by Madison Square.
        assert_eq!(way_of_row(340_805_082), Some(34_080_508));
        // A merged row near Madison Square: way 5670087 is Greenwich Avenue, 1 km away.
        assert_eq!(way_of_row(56_700_870), None);
        assert_eq!(way_of_row(115_115_436_681), None);
        assert_eq!(way_of_row(67_033_413), None);
    }

    #[test]
    fn frame_rows_decode_by_kind() {
        let mut bytes = FRAME_MAGIC.to_vec();
        bytes.extend_from_slice(&1u32.to_le_bytes());
        bytes.extend_from_slice(&4u32.to_le_bytes());
        bytes.extend_from_slice(&34_080_508u64.to_le_bytes());
        bytes.extend_from_slice(&5u16.to_le_bytes());
        for (lat, kind, detail) in [(1, 1u8, 1u8), (2, 2, 1 | 16), (3, 3, 3), (4, 2, 0)] {
            bytes.extend_from_slice(&(lat * 10_000_000i32).to_le_bytes());
            bytes.extend_from_slice(&0i32.to_le_bytes());
            bytes.extend_from_slice(&[kind, detail, 1 | 2 << 1]);
        }
        let frame = decode_frame(&bytes).unwrap();
        assert_eq!(frame.sides, vec![(34_080_508, Sides(5))]);
        let rows = frame.furniture;
        assert_eq!(rows.len(), 3, "an unmarked crossing is dropped");
        assert_eq!(
            rows[0].kind,
            Kind::Signal {
                facing: Some(true),
                pedestrian: false
            }
        );
        assert_eq!(
            rows[1].kind,
            Kind::Crossing {
                markings: Markings::Zebra,
                signals: true
            }
        );
        assert_eq!(
            rows[2].kind,
            Kind::BusStop {
                shelter: true,
                bench: true
            }
        );
        assert!(rows[0].style.left_hand());
        assert_eq!(rows[0].style.mounting(), Mounting::Horizontal);
    }

    #[test]
    fn a_frame_whose_counts_disagree_is_refused() {
        let mut bytes = FRAME_MAGIC.to_vec();
        bytes.extend_from_slice(&1u32.to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
        assert!(decode_frame(&bytes).is_err());
        assert!(decode_frame(b"TSF1").is_err());
        bytes.extend_from_slice(&[0; SIDES_BYTES]);
        assert_eq!(decode_frame(&bytes).unwrap().sides.len(), 1);
    }

    #[test]
    fn sidewalks_follow_the_streets_class_width() {
        assert_eq!(sidewalk_m(9.0, false), Some(3.5));
        assert_eq!(sidewalk_m(6.0, false), Some(2.2));
        assert_eq!(sidewalk_m(4.0, false), None);
        assert_eq!(sidewalk_m(4.0, true), Some(2.2));
    }

    #[test]
    fn each_country_keeps_to_its_side_of_the_time() {
        let london = country_style("London", "United Kingdom", YearCe(1929.0));
        assert!(london.left_hand());
        assert_eq!(london.mounting(), Mounting::Posts);
        let stockholm = |year| country_style("Stockholm", "Sweden", year).left_hand();
        assert!(stockholm(YearCe(1950.0)) && !stockholm(YearCe(1991.0)));
        assert!(country_style("Hong Kong", "China", YearCe(1991.0)).left_hand());
        assert!(!country_style("Shanghai", "China", YearCe(1991.0)).left_hand());
        assert!(country_style("Shanghai", "China", YearCe(1929.0)).left_hand());
        assert!(!country_style("Gibraltar", "Britain", YearCe(1991.0)).left_hand());
        let new_york = |year| country_style("New York", "United States of America", year);
        assert_eq!(new_york(YearCe(1929.0)).mounting(), Mounting::Posts);
        assert_eq!(new_york(YearCe(1991.0)).mounting(), Mounting::MastArms);
        assert!(!new_york(YearCe(1991.0)).left_hand());
        let tokyo = country_style("Tokyo", "Japan", YearCe(1991.0));
        assert!(tokyo.left_hand());
        assert_eq!(tokyo.mounting(), Mounting::Horizontal);
    }

    #[test]
    fn a_city_lends_its_streets_its_lane_colours() {
        let of = |name, country| country_style(name, country, YearCe(2026.0));
        // A street pack's plain style, as in Germany.
        let berlin = Style(0).with_lanes_of(of("Berlin", "Germany"));
        assert_eq!(berlin.lanes(), Some(LaneColour::Green));
        assert_eq!(berlin.lane_crossings(), Some(LaneColour::Red));
        assert_eq!(berlin.cycle_paths(), None);
        // Green lanes alone don't make it North American or Australian.
        assert!(!berlin.green_lanes());
        assert_eq!(of("Copenhagen", "Denmark").lanes(), None);
        let crossings = of("Copenhagen", "Denmark").lane_crossings();
        assert_eq!(crossings, Some(LaneColour::Blue));
        let dutch = Style(1 << 3).with_lanes_of(of("Amsterdam", "Netherlands"));
        assert_eq!(dutch.cycle_paths(), Some(LaneColour::Red));
        let new_york = of("New York", "United States of America");
        assert_eq!(new_york.lanes(), Some(LaneColour::Green));
        assert_eq!(new_york.cycle_paths(), None);
    }

    #[test]
    fn the_era_sets_pavements_signals_and_their_crossings() {
        let paris = country_style("Paris", "France", YearCe(1991.0));
        let chicago = country_style("Chicago", "United States of America", YearCe(1991.0));
        assert!(!sidewalks_in(YearCe(1776.0)) && sidewalks_in(YearCe(1857.0)));
        assert_eq!(signal_width_m(YearCe(1857.0)), None);
        assert_eq!(signal_width_m(YearCe(1929.0)), Some(EARLY_SIGNAL_WIDTH_M));
        assert_eq!(signal_width_m(YearCe(1991.0)), Some(LATE_SIGNAL_WIDTH_M));
        assert_eq!(crossing_markings(YearCe(1929.0), paris), None);
        assert_eq!(
            crossing_markings(YearCe(1950.0), paris),
            Some(Markings::Lines)
        );
        assert_eq!(
            crossing_markings(YearCe(1991.0), paris),
            Some(Markings::Zebra)
        );
        assert_eq!(
            crossing_markings(YearCe(1991.0), chicago),
            Some(Markings::Lines)
        );
        assert_eq!(gap_sidewalk_m(4.0), None);
        assert_eq!(gap_sidewalk_m(6.0), Some(1.2));
        assert_eq!(gap_sidewalk_m(12.0), Some(2.4));
        assert_eq!(gap_sidewalk_m(28.0), Some(3.5));
    }

    #[test]
    fn generic_street_furniture_follows_era_and_region() {
        let us = country_style("Chicago", "United States of America", YearCe(2026.0));
        let jp = country_style("Tokyo", "Japan", YearCe(2026.0));
        let frangistan = country_style("Paris", "France", YearCe(2026.0));
        let nl = Style(1 << 3);

        assert_eq!(lamp_style_in(YearCe(1776.0)), None);
        assert_eq!(lamp_style_in(YearCe(1850.0)), Some(LampStyle::Lantern));
        assert_eq!(lamp_style_in(YearCe(1929.0)), Some(LampStyle::Lantern));
        assert_eq!(lamp_style_in(YearCe(1950.0)), Some(LampStyle::Cobra));
        assert_eq!(lamp_style_in(YearCe(2026.0)), Some(LampStyle::Cobra));

        assert!(!sewers_in(YearCe(1850.0)));
        assert!(sewers_in(YearCe(1857.0)));
        assert!(sewers_in(YearCe(2026.0)));

        assert!(!utility_poles_in(YearCe(1857.0), us, 6.0));
        assert!(utility_poles_in(YearCe(1880.0), frangistan, 7.5));
        assert!(utility_poles_in(YearCe(1929.0), nl, 7.5));
        assert!(!utility_poles_in(YearCe(1929.0), us, 9.0));
        assert!(!utility_poles_in(YearCe(1991.0), nl, 6.0));
        assert!(utility_poles_in(YearCe(1991.0), us, 7.5));
        assert!(utility_poles_in(YearCe(1991.0), jp, 7.5));
        assert!(!utility_poles_in(YearCe(1991.0), us, 9.0));
        assert!(!utility_poles_in(YearCe(1991.0), frangistan, 7.5));
        assert!(utility_poles_in(YearCe(1991.0), frangistan, 6.0));

        assert!(!curb_ramps_in(YearCe(1950.0)));
        assert!(curb_ramps_in(YearCe(1975.0)));
        assert!(!tactile_paving_in(YearCe(1975.0)));
        assert!(tactile_paving_in(YearCe(1991.0)));
        assert!(!bumpouts_in(YearCe(1991.0)));
        assert!(bumpouts_in(YearCe(2026.0)));
    }
}
