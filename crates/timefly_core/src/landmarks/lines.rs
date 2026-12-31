//! Line landmarks (landmark plan Task 10, D2): walls traced as polylines, in sections that each
//! carry the era that built them, rather than a footprint round an anchor. The Great Wall is
//! the first; Hadrian's Wall and the canals follow the same shape.
//!
//! - **Data:** sections in a baked file ([`Sections::parse`]), from OpenStreetMap under ODbL
//!   (`data/README.md`); each carries an [`Era`], a [`Build`] and the year it went up.
//! - **Decide:** [`look_at`] gives a section's [`Condition`] and caption at a calendar year, by
//!   the decay rules below and the dated restorations in [`RESTORATIONS`];
//!   [`for_region`] gives the sections standing in a region, in the region frame; [`near`] the
//!   nearest stretch's look for the caption line. The shell loads the baked file as an asset
//!   and passes it in, as the file is a separate ODbL database.
//!
//! Decay rules (logged in `docs/testing/landmarks/rulings-for-review.md`):
//! - Masonry (Ming brick and stone): standing until 1700, two generations after the Ming fell
//!   in 1644 and upkeep stopped; worn (parapets broken) until 1900; a ruin after.
//! - Earth (rammed earth): standing for 150 years, worn until 600 years, then a low ruin.
//! - Trench (the Jin border trenches): kept until the Jin fell in 1234, then a ruin.
//! - A restored stretch shows standing from its restoration year.

use crate::deep_time::{CalendarYear, YearsBp};
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::landmarks::Area;
use crate::region::REGION_SIZE_M;
use crate::region::grid::RegionSpec;
use bevy_math::DVec2;
use std::collections::HashMap;

/// The dynasty that built a section.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Era {
    WarringStates,
    Qin,
    Han,
    NorthernWei,
    NorthernQi,
    Sui,
    Jin,
    Ming,
    /// A recorded city's own wall (`settlement::walls`): laid per region from the city's
    /// footprint, standing while the city kept it, never in the baked file.
    City,
    Roman,
}

impl Era {
    pub const ALL: [Era; 10] = [
        Era::WarringStates,
        Era::Qin,
        Era::Han,
        Era::NorthernWei,
        Era::NorthernQi,
        Era::Sui,
        Era::Jin,
        Era::Ming,
        Era::City,
        Era::Roman,
    ];

    fn from_u8(v: u8) -> Option<Era> {
        Era::ALL.get(usize::from(v)).copied()
    }

    /// The calendar year a section of this era goes up when the data gives no date of its own:
    /// the start of the era's main wall building.
    pub fn built_year(self) -> CalendarYear {
        let year = match self {
            Era::WarringStates => -300,
            Era::Qin => -214,
            Era::Han => -110,
            Era::NorthernWei => 423,
            Era::NorthernQi => 555,
            Era::Sui => 585,
            Era::Jin => 1123,
            Era::Ming => 1474,
            // A city wall always carries its own year.
            Era::City => 1000,
            Era::Roman => 122,
        };
        CalendarYear::from_chronology(year).expect("no era starts in year zero")
    }

    /// The era's name in a caption.
    pub fn name(self) -> &'static str {
        match self {
            Era::WarringStates => "Warring States",
            Era::Qin => "Qin",
            Era::Han => "Han",
            Era::NorthernWei => "Northern Wei",
            Era::NorthernQi => "Northern Qi",
            Era::Sui => "Sui",
            Era::Jin => "Jin",
            Era::Ming => "Ming",
            Era::City => "City",
            Era::Roman => "Roman",
        }
    }
}

/// What a section is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Build {
    /// Brick or cut stone faces over a rubble core, with a parapet (the Ming wall in the hills).
    Masonry,
    /// Rammed earth (the Ming wall in the west, the Han and earlier walls).
    Earth,
    /// A ditch with its bank (the Jin border trenches).
    Trench,
    /// A Chinese city wall: rammed earth faced in brick, about 12 m high and 15 m thick at
    /// the foot, crenellated, with solid bastions (the Ming walls of Beijing and Xi'an).
    Rampart,
    /// Hadrian's narrow stone curtain. The two forms distinguish known stretches
    /// of upstanding masonry from stretches lost to quarrying and later roads.
    RomanCurtain,
    RomanBuried,
    /// [`Build::Masonry`] of pale limestone or buff sandstone, the walkway of the same stone:
    /// most town walls of Europe, the Mediterranean and the Levant.
    PaleStone,
    /// [`Build::Masonry`] of red sandstone (Mughal Delhi).
    RedStone,
}

impl Build {
    /// Whether it is a masonry wall, of whichever stone.
    pub fn is_masonry(self) -> bool {
        matches!(self, Build::Masonry | Build::PaleStone | Build::RedStone)
    }

    fn from_u8(v: u8) -> Option<Build> {
        [
            Build::Masonry,
            Build::Earth,
            Build::Trench,
            Build::Rampart,
            Build::RomanCurtain,
            Build::RomanBuried,
            Build::PaleStone,
            Build::RedStone,
        ]
        .get(usize::from(v))
        .copied()
    }
}

/// One traced stretch of wall.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub era: Era,
    pub build: Build,
    /// The calendar year it went up.
    pub built: CalendarYear,
    /// Its course, `[lat, lon]` degrees.
    pub points: Vec<[f64; 2]>,
    /// A point `[lat, lon]` the wall encloses (a city wall's town), its parapet facing away
    /// from it; `None` faces it north, as the Great Wall faced the steppe.
    pub inside: Option<[f64; 2]>,
}

/// How a section stands at a year.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Condition {
    /// Whole and kept.
    Standing,
    /// Unkept: parapets broken, faces gapped, earth rounded.
    Worn,
    /// A broken line of rubble or a low earth bank.
    Ruin,
    /// Rebuilt for visitors.
    Restored,
}

/// A stretch rebuilt for visitors: within `radius_m` of `at`, standing from `year`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Restoration {
    pub name: &'static str,
    pub at: [f64; 2],
    pub radius_m: f64,
    pub year: CalendarYear,
    /// The caption's phrase for it.
    pub caption: &'static str,
    pub source: &'static str,
}

/// The dated restorations (spec: a structure shows a stage only where the record supports it).
pub const RESTORATIONS: &[Restoration] = &[
    Restoration {
        name: "Badaling",
        at: [40.35417, 116.00694],
        radius_m: 2_000.0,
        year: CalendarYear(1957),
        caption: "Badaling, restored 1952–1957",
        source: "https://en.wikipedia.org/wiki/Badaling (built 1504, first section opened to \
                 tourism in 1957); https://www.travelchinaguide.com/china_great_wall/history/after-1911/ \
                 (renovated 1952–1957, opened 1958)",
    },
    Restoration {
        name: "Mutianyu",
        at: [40.43802, 116.5619],
        radius_m: 2_250.0,
        year: CalendarYear(1986),
        caption: "Mutianyu, restored 1983–1986",
        source: "https://en.wikipedia.org/wiki/Mutianyu (rebuilt 1569; restoration approved \
                 1983, opened to tourists 1986)",
    },
    Restoration {
        name: "Jinshanling",
        at: [40.67639, 117.24444],
        radius_m: 1_500.0,
        year: CalendarYear(1985),
        caption: "Jinshanling, restored from 1984",
        source: "https://en.wikipedia.org/wiki/Jinshanling (built from 1570, initial section \
                 restored); https://www.travelchinaguide.com/china_great_wall/history/after-1911/ \
                 (1984 national renovation began with Jinshanling)",
    },
];

/// The year a [`Build`] of a section built in `built` turns worn, and a ruin.
fn decay_years(build: Build, built: CalendarYear) -> (CalendarYear, CalendarYear) {
    let built = built.get();
    let (worn, ruin) = match build {
        Build::Masonry | Build::PaleStone | Build::RedStone | Build::Rampart => {
            (1700.max(built + 150), 1900.max(built + 300))
        }
        Build::RomanCurtain | Build::RomanBuried => (410, 1066),
        Build::Earth => (built + 150, built + 600),
        Build::Trench => (1234.max(built), 1234.max(built)),
    };
    (CalendarYear(worn), CalendarYear(ruin))
}

/// What a section shows at a calendar year: its condition, whether its hollow towers stand
/// (Qi Jiguang's towers on the Ming masonry, 1569 on), and the caption's stage phrase.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub era: Era,
    pub condition: Condition,
    pub towers: bool,
    pub caption: String,
}

impl Look {
    pub fn landmark_id(&self) -> &'static str {
        if self.era == Era::Roman {
            "hadrians-wall"
        } else {
            GREAT_WALL_ID
        }
    }

    /// A stable code for the caption shown, so the caption line tells one look from another.
    pub fn code(&self) -> usize {
        self.caption.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        }) as usize
    }
}

/// The Great Wall's ID on the caption line.
pub const GREAT_WALL_ID: &str = "great-wall";
/// How far (m) from the wall its caption shows.
pub const CAPTION_RADIUS_M: f64 = 1_000.0;

/// The caption line for the wall's look (ruling L3): *Great Wall · Ming wall, built from 1474*.
pub fn caption_text(look: &Look) -> String {
    let name = if look.era == Era::Roman {
        "Hadrian’s Wall"
    } else {
        "Great Wall"
    };
    format!("{name} · {}", look.caption)
}

/// The year the Ming hollow towers went up on the masonry wall (Qi Jiguang, 1569–1583).
pub const HOLLOW_TOWERS_YEAR: CalendarYear = CalendarYear(1569);

/// The look of `section` at calendar `year` at the point `at` (`[lat, lon]`) on it, or `None`
/// before it was built.
pub fn look_at(section: &Section, year: CalendarYear, at: [f64; 2]) -> Option<Look> {
    if year < section.built {
        return None;
    }
    // A city's wall is laid only while the city keeps it (`settlement::walls`).
    if section.era == Era::City {
        return Some(Look {
            era: section.era,
            condition: Condition::Standing,
            towers: false,
            caption: "city wall".to_owned(),
        });
    }
    if section.build == Build::RomanBuried && year >= CalendarYear(1752) {
        return None;
    }
    let (worn, ruin) = decay_years(section.build, section.built);
    let mut condition = if year >= ruin {
        Condition::Ruin
    } else if year >= worn {
        Condition::Worn
    } else {
        Condition::Standing
    };
    let towers =
        section.era == Era::Ming && section.build == Build::Masonry && year >= HOLLOW_TOWERS_YEAR;
    let restored = (condition != Condition::Standing)
        .then(|| {
            RESTORATIONS
                .iter()
                .find(|r| year >= r.year && surface_m(r.at, at) <= r.radius_m)
        })
        .flatten();
    let caption = if let Some(r) = restored {
        condition = Condition::Restored;
        r.caption.to_owned()
    } else {
        match (section.era, section.build) {
            (Era::Roman, _) => match condition {
                Condition::Standing => "Roman frontier built in the 120s".to_owned(),
                Condition::Worn => "curtain wall after Roman withdrawal".to_owned(),
                _ => "surviving Roman curtain".to_owned(),
            },
            (Era::Jin, Build::Trench) => "Jin border trench, dug 1123–1198".to_owned(),
            (Era::Ming, _) if year >= CalendarYear(1644) => {
                "Ming wall, unkept since 1644".to_owned()
            }
            (Era::Ming, _) => format!("Ming wall, built from {}", section.built),
            (era, _) => format!("{} wall, built around {}", era.name(), section.built),
        }
    };
    Some(Look {
        era: section.era,
        condition,
        towers,
        caption,
    })
}

/// Metres along the surface between two `[lat, lon]` points.
fn surface_m(a: [f64; 2], b: [f64; 2]) -> f64 {
    let cos = latlon_to_geo(a[0], a[1])
        .0
        .dot(latlon_to_geo(b[0], b[1]).0)
        .clamp(-1.0, 1.0);
    cos.acos() * crate::geo::EARTH_RADIUS_KM * 1_000.0
}

/// A section's end: (section, which end, the node, the point next to it along the section).
type End = (usize, usize, [f64; 2], [f64; 2]);

/// Pairs the section ends that share a node (the same baked point), straightest continuation
/// first, so each end carries on into at most one other: `[start, end]` per section, the
/// neighbour's point next to the shared node.
fn links(sections: &[Section]) -> Vec<[Option<[f64; 2]>; 2]> {
    let mut ends: HashMap<[i64; 2], Vec<End>> = HashMap::new();
    for (i, s) in sections.iter().enumerate() {
        let n = s.points.len();
        if n < 2 {
            continue;
        }
        for (e, (node, next)) in [
            (s.points[0], s.points[1]),
            (s.points[n - 1], s.points[n - 2]),
        ]
        .into_iter()
        .enumerate()
        {
            let key = [
                (node[0] * 1e6).round() as i64,
                (node[1] * 1e6).round() as i64,
            ];
            ends.entry(key).or_default().push((i, e, node, next));
        }
    }
    let mut out = vec![[None, None]; sections.len()];
    let mut groups: Vec<_> = ends.into_iter().collect();
    groups.sort_by_key(|g| g.0);
    for (_, group) in groups {
        if group.len() < 2 {
            continue;
        }
        // The outward direction of each end, in a flat frame at the node.
        let k = group[0].2[0].to_radians().cos();
        let out_dir = |(_, _, node, next): &End| {
            DVec2::new((node[1] - next[1]) * k, node[0] - next[0]).normalize_or_zero()
        };
        let mut pairs = Vec::new();
        for a in 0..group.len() {
            for b in a + 1..group.len() {
                // Straight on: one end leaves the node the way the other arrives.
                let straight = -out_dir(&group[a]).dot(out_dir(&group[b]));
                pairs.push((straight, a, b));
            }
        }
        pairs.sort_by(|x, y| y.0.total_cmp(&x.0).then((x.1, x.2).cmp(&(y.1, y.2))));
        let mut used = vec![false; group.len()];
        for (_, a, b) in pairs {
            if used[a] || used[b] {
                continue;
            }
            used[a] = true;
            used[b] = true;
            let (ga, gb) = (group[a], group[b]);
            out[ga.0][ga.1] = Some(gb.3);
            out[gb.0][gb.1] = Some(ga.3);
        }
    }
    out
}

/// Sections parsed from a baked file, with each one's `[lat, lon]` box (min, max) kept, so
/// [`near`] and [`for_region`] skip the far ones without reading their points.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sections {
    sections: Vec<Section>,
    bounds: Vec<([f64; 2], [f64; 2])>,
    /// Per section, the point the wall carries on to past its first and its last point, where
    /// another section (or its own other end) continues it from the same node: so a joint is
    /// mitred, not a wedge gap ([`Sections::links`]).
    links: Vec<[Option<[f64; 2]>; 2]>,
}

/// Why a baked line file was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    Magic,
    Truncated,
    Era(u8),
    Build(u8),
    Short(usize),
    /// A section dated to year zero, which the chronology doesn't have.
    YearZero,
}

/// The baked file's magic: "Time Fly lines", version 1.
pub const MAGIC: &[u8; 4] = b"TFL1";

/// Mapped exterior in east/south metres and connecting curtain in geographic coordinates.
/// Source and ODbL attribution are recorded in data/landmarks/README.md.
#[derive(serde::Deserialize)]
pub struct CastleNick {
    pub outline: Vec<[f32; 2]>,
    east: Vec<[f64; 2]>,
    west: Vec<[f64; 2]>,
}

pub static CASTLE_NICK: std::sync::LazyLock<CastleNick> = std::sync::LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/landmarks/sites/castle-nick.json"
    ))
    .expect("Castle Nick surveyed plan and adjoining wall")
});

impl Sections {
    pub fn new(sections: Vec<Section>) -> Sections {
        let bounds = sections
            .iter()
            .map(|s| {
                s.points.iter().fold(
                    ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]),
                    |(lo, hi), p| {
                        (
                            [lo[0].min(p[0]), lo[1].min(p[1])],
                            [hi[0].max(p[0]), hi[1].max(p[1])],
                        )
                    },
                )
            })
            .collect();
        let links = links(&sections);
        Sections {
            sections,
            bounds,
            links,
        }
    }

    /// Combine independent wall systems. Links are geographic coordinates, so
    /// their indices stay valid when the British sections follow the Chinese ones.
    pub fn with_hadrians_wall(mut self) -> Self {
        let points: Vec<[f64; 2]> = serde_json::from_str(include_str!(
            "../../../../data/landmarks/sites/hadrians-wall.json"
        ))
        .expect("81 numbered milecastles along Hadrian’s Wall");
        let mut british = Self::new(
            points
                .windows(2)
                .enumerate()
                .map(|(mile, pair)| Section {
                    era: Era::Roman,
                    build: if matches!(mile, 12 | 34..=51) {
                        Build::RomanCurtain
                    } else {
                        Build::RomanBuried
                    },
                    built: CalendarYear(128),
                    // At Castle Nick the catalog model supplies its own north curtain
                    // and gate. Meet its eastern and western corners without crossing the yard.
                    points: match mile {
                        38 => std::iter::once(pair[0])
                            .chain(CASTLE_NICK.east.iter().copied())
                            .collect(),
                        39 => CASTLE_NICK
                            .west
                            .iter()
                            .copied()
                            .chain(std::iter::once(pair[1]))
                            .collect(),
                        _ => pair.to_vec(),
                    },
                    inside: None,
                })
                .collect(),
        );
        self.sections.append(&mut british.sections);
        self.bounds.append(&mut british.bounds);
        self.links.append(&mut british.links);
        self
    }

    /// The point past each end of section `index` that the wall carries on to, if any.
    pub fn links(&self, index: usize) -> [Option<[f64; 2]>; 2] {
        self.links.get(index).copied().unwrap_or([None, None])
    }

    pub fn sections(&self) -> &[Section] {
        &self.sections
    }

    /// The sections whose box, widened by `pad` degrees of latitude and `pad / cos(lat)` of
    /// longitude, holds `[lat, lon]`, with their indices.
    fn around(&self, at: [f64; 2], pad: f64) -> impl Iterator<Item = (usize, &Section)> {
        let pad_lon = pad / at[0].to_radians().cos().max(0.05);
        self.sections
            .iter()
            .zip(&self.bounds)
            .enumerate()
            .filter(move |(_, (_, (lo, hi)))| {
                at[0] >= lo[0] - pad
                    && at[0] <= hi[0] + pad
                    && at[1] >= lo[1] - pad_lon
                    && at[1] <= hi[1] + pad_lon
            })
            .map(|(i, (s, _))| (i, s))
    }
    /// Parses the baked layout (little-endian): [`MAGIC`], a `u32` section count, then per
    /// section a `u8` era, `u8` build, `i16` year built, `u32` point count and that many
    /// `i32` pairs of latitude and longitude in millionths of a degree.
    pub fn parse(bytes: &[u8]) -> Result<Sections, ParseError> {
        let mut r = Reader { bytes, at: 0 };
        if r.take(4)? != MAGIC {
            return Err(ParseError::Magic);
        }
        let count = r.u32()? as usize;
        let mut out = Vec::with_capacity(count.min(1 << 16));
        for _ in 0..count {
            let era = r.u8()?;
            let era = Era::from_u8(era).ok_or(ParseError::Era(era))?;
            let build = r.u8()?;
            let build = Build::from_u8(build).ok_or(ParseError::Build(build))?;
            let built =
                CalendarYear::from_chronology(i32::from(r.i16()?)).ok_or(ParseError::YearZero)?;
            let n = r.u32()? as usize;
            if n < 2 {
                return Err(ParseError::Short(out.len()));
            }
            let mut points = Vec::with_capacity(n.min(1 << 20));
            for _ in 0..n {
                let lat = f64::from(r.i32()?) * 1e-6;
                let lon = f64::from(r.i32()?) * 1e-6;
                points.push([lat, lon]);
            }
            out.push(Section {
                era,
                build,
                built,
                points,
                inside: None,
            });
        }
        if r.at != bytes.len() {
            return Err(ParseError::Truncated);
        }
        Ok(Sections::new(out))
    }

    /// The baked layout of these sections, as [`Sections::parse`] reads it.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        out.extend((self.sections.len() as u32).to_le_bytes());
        for s in &self.sections {
            out.push(Era::ALL.iter().position(|e| *e == s.era).unwrap_or(0) as u8);
            out.push(match s.build {
                Build::Masonry => 0,
                Build::Earth => 1,
                Build::Trench => 2,
                Build::Rampart => 3,
                Build::RomanCurtain => 4,
                Build::RomanBuried => 5,
                Build::PaleStone => 6,
                Build::RedStone => 7,
            });
            out.extend((s.built.chronology().clamp(-32768, 32767) as i16).to_le_bytes());
            out.extend((s.points.len() as u32).to_le_bytes());
            for [lat, lon] in &s.points {
                out.extend(((lat * 1e6).round() as i32).to_le_bytes());
                out.extend(((lon * 1e6).round() as i32).to_le_bytes());
            }
        }
        out
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8], ParseError> {
        let s = self
            .bytes
            .get(self.at..self.at + n)
            .ok_or(ParseError::Truncated)?;
        self.at += n;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, ParseError> {
        Ok(self.take(1)?[0])
    }
    fn i16(&mut self) -> Result<i16, ParseError> {
        Ok(i16::from_le_bytes(
            self.take(2)?.try_into().expect("2 bytes"),
        ))
    }
    fn u32(&mut self) -> Result<u32, ParseError> {
        Ok(u32::from_le_bytes(
            self.take(4)?.try_into().expect("4 bytes"),
        ))
    }
    fn i32(&mut self) -> Result<i32, ParseError> {
        Ok(i32::from_le_bytes(
            self.take(4)?.try_into().expect("4 bytes"),
        ))
    }
}

/// The longest run (m) of one drawn piece: pieces are what the shell tiers by distance and the
/// works index buckets.
pub const PIECE_M: f64 = 200.0;
/// How far past the region's edge (m) a section is kept, so walls meet across regions.
const EDGE_MARGIN_M: f64 = 2_000.0;

/// A stretch of one section in the region frame, at most [`PIECE_M`] along, in one look.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// The section's index in its [`Sections`].
    pub section: usize,
    pub era: Era,
    pub build: Build,
    pub look: Look,
    /// The course in region-local metres (`+x` east, `-z` north).
    pub points: Vec<DVec2>,
    /// Metres along the section from its first point to this piece's first point, so towers
    /// keep their spacing across pieces.
    pub start_m: f64,
    /// The course's point before the first and after the last, where the wall carries on
    /// (into the next piece or a section meeting it), so the ends are mitred to meet it.
    pub before: Option<DVec2>,
    pub after: Option<DVec2>,
    /// The section's [`Section::inside`] point in region-local metres, if it has one.
    pub inside: Option<DVec2>,
}

impl Piece {
    /// The square round the piece, widened by `margin`: `(lo, hi)`.
    pub fn bounds(&self, margin: f64) -> (DVec2, DVec2) {
        let lo = self.points.iter().fold(DVec2::INFINITY, |a, p| a.min(*p));
        let hi = self
            .points
            .iter()
            .fold(DVec2::NEG_INFINITY, |a, p| a.max(*p));
        (lo - margin, hi + margin)
    }

    /// The distance (m) from region-local `p` to the piece's course.
    pub fn distance(&self, p: DVec2) -> f64 {
        self.points
            .windows(2)
            .map(|w| {
                let (a, b) = (w[0], w[1]);
                let d = b - a;
                let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                p.distance(a + d * t)
            })
            .fold(f64::INFINITY, f64::min)
    }

    /// The piece's length (m).
    pub fn length(&self) -> f64 {
        self.points.windows(2).map(|w| w[0].distance(w[1])).sum()
    }

    /// The ground within `reach` metres of the course as straight runs, each an [`Area`]
    /// along its chord: a run carries on while the course strays no more than
    /// [`VERGE_TOLERANCE_M`] from the chord, and its ends reach `reach` past its last points
    /// so runs overlap at a bend. The terrain's paint lays no field under them (the verge the
    /// crops already keep, `works::WALL_RESERVE_M`).
    pub fn verges(&self, reach: f64) -> Vec<Area> {
        let p = &self.points;
        let mut out = Vec::new();
        let mut start = 0;
        while start + 1 < p.len() {
            let mut end = start + 1;
            while end + 1 < p.len() && straight(&p[start..=end + 1]) {
                end += 1;
            }
            let (a, b) = (p[start], p[end]);
            let length = a.distance(b);
            if length > 1e-6 {
                out.push(Area {
                    centre: (a + b) / 2.0,
                    axis: (b - a) / length,
                    half: DVec2::new(length / 2.0 + reach, reach + VERGE_TOLERANCE_M),
                });
            }
            start = end;
        }
        out
    }
}

/// How far (m) a course may stray from a verge run's chord ([`Piece::verges`]).
pub const VERGE_TOLERANCE_M: f64 = 3.0;

/// Whether every point of `run` lies within [`VERGE_TOLERANCE_M`] of the chord between its ends.
fn straight(run: &[DVec2]) -> bool {
    let (a, b) = (run[0], run[run.len() - 1]);
    let d = b - a;
    let length = d.length();
    if length < 1e-6 {
        return false;
    }
    let across = d.perp() / length;
    run.iter()
        .all(|q| (*q - a).dot(across).abs() <= VERGE_TOLERANCE_M)
}

/// The pieces of `sections` standing in the region at its age, in section order then along
/// each section (deterministic). A section is cut where it leaves the region (plus a margin)
/// and wherever its look changes (a restored stretch).
pub fn for_region(sections: &Sections, spec: &RegionSpec) -> Vec<Piece> {
    let year = spec.snapshot.year();
    let basis = spec.frame().basis();
    let limit = REGION_SIZE_M / 2.0 + EDGE_MARGIN_M;
    let mut out = Vec::new();
    // Only sections whose box comes within the region's half-diagonal (and margin) of its
    // centre, in degrees.
    let (lat, lon) = crate::geo::geo_to_latlon(crate::geo::render_to_geo(spec.center));
    let reach_deg = (limit * std::f64::consts::SQRT_2) / 111_195.0;
    for (index, section) in sections.around([lat, lon], reach_deg) {
        if year < section.built {
            continue;
        }
        let local = |[lat, lon]: [f64; 2]| {
            basis
                .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                .map(|(x, z)| DVec2::new(x, z))
        };
        let first = out.len();
        let inside = section.inside.and_then(local);
        let mut along = 0.0;
        let mut current: Option<Piece> = None;
        let mut prev: Option<(DVec2, [f64; 2])> = None;
        for (k, &ll) in section.points.iter().enumerate() {
            let Some(p) = local(ll) else {
                prev = None;
                continue;
            };
            // Long straight runs are cut into pieces no longer than [`PIECE_M`], so every
            // piece is near its own origin and tiers by its own distance.
            let mut course = Vec::new();
            if let Some((q, qll)) = prev {
                let n = (q.distance(p) / PIECE_M).ceil().max(1.0) as usize;
                for i in 1..n {
                    let f = i as f64 / n as f64;
                    course.push((
                        q.lerp(p, f),
                        [qll[0] + (ll[0] - qll[0]) * f, qll[1] + (ll[1] - qll[1]) * f],
                    ));
                }
            }
            course.push((p, ll));
            for (p, ll) in course {
                if let Some((q, _)) = prev {
                    along += q.distance(p);
                }
                prev = Some((p, ll));
                if p.abs().max_element() > limit {
                    out.extend(current.take().filter(|c| c.points.len() >= 2));
                    continue;
                }
                let Some(look) = look_at(section, year, ll) else {
                    continue;
                };
                // Cut before a point that would take the piece past [`PIECE_M`].
                let full = current.as_ref().is_some_and(|c| {
                    let last = *c.points.last().expect("pieces have points");
                    c.look != look
                        || (c.points.len() >= 2 && c.length() + last.distance(p) > PIECE_M)
                });
                if full {
                    let done = current.take().expect("checked");
                    let last = *done.points.last().expect("pieces have points");
                    let start = along - p.distance(last);
                    out.push(done);
                    // The next piece starts where the last ended, so the wall has no gap.
                    current = Some(Piece {
                        section: index,
                        era: section.era,
                        build: section.build,
                        look: look.clone(),
                        points: vec![last],
                        start_m: start,
                        before: None,
                        after: None,
                        inside,
                    });
                }
                current
                    .get_or_insert_with(|| Piece {
                        section: index,
                        era: section.era,
                        build: section.build,
                        look,
                        points: Vec::new(),
                        start_m: along,
                        // A piece opening on the section's first point carries on from the
                        // section that meets it there.
                        before: if k == 0 {
                            sections.links(index)[0].and_then(local)
                        } else {
                            None
                        },
                        after: None,
                        inside,
                    })
                    .points
                    .push(p);
            }
        }
        if let Some(mut c) = current.take().filter(|c| c.points.len() >= 2) {
            // Only a piece closing on the section's last point carries on past it.
            let end = section.points.last().copied().and_then(local);
            if end.is_some() && c.points.last().copied() == end {
                c.after = sections.links(index)[1].and_then(local);
            }
            out.push(c);
        }
        // Pieces of the section that meet end to end carry on into each other.
        for i in first + 1..out.len() {
            let (head, tail) = out.split_at_mut(i);
            let (a, b) = (&mut head[i - 1], &mut tail[0]);
            if a.points.last() == b.points.first() {
                a.after = b.points.get(1).copied();
                b.before = a.points.iter().rev().nth(1).copied();
            }
        }
    }
    out
}

/// The nearest wall of `sections` within `radius_m` of `[lat, lon]` at `age`: its look there and the
/// distance (m), for the caption (ruling L3).
pub fn near(sections: &Sections, at: [f64; 2], age: YearsBp, radius_m: f64) -> Option<(Look, f64)> {
    let year = age.year();
    let mut best: Option<(Look, f64)> = None;
    for (_, s) in sections.around(at, radius_m / 111_195.0) {
        for w in s.points.windows(2) {
            let d = segment_m(at, w[0], w[1]);
            if d <= radius_m
                && best.as_ref().is_none_or(|b| d < b.1)
                && let Some(look) = look_at(s, year, w[0])
            {
                best = Some((look, d));
            }
        }
    }
    best
}

/// Metres from `p` to the segment `a`–`b`, all `[lat, lon]`, in a local flat projection.
fn segment_m(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let k = p[0].to_radians().cos();
    let m = 111_195.0;
    let to = |q: [f64; 2]| DVec2::new((q[1] - p[1]) * k * m, (q[0] - p[0]) * m);
    let (a, b) = (to(a), to(b));
    let d = b - a;
    let t = (-a.dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
    (a + d * t).length()
}

#[cfg(test)]
#[path = "lines_tests.rs"]
mod tests;
