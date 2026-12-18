//! Street detail at close range (Tony, 2026-12-18: bus shelters along city roads, traffic lights
//! at intersections, sidewalks and bike lanes along streets; nothing dedicated to private cars):
//! what OpenStreetMap records about the streets of the present-day street packs, which the game
//! draws at the Present stop within a few hundred metres of the camera.
//!
//! - **Furniture** (`data/roads/modern/street-furniture.bin`): traffic signals, marked crossings
//!   and bus stops, each a point with its details and its country's street style ([`Style`]).
//! - **Sides** (`data/roads/modern/street-sides.bin`): each tagged street's sidewalks and cycle
//!   lanes, by its OSM way id, which the street packs carry ([`way_of_row`]).
//!
//! Both come from `packaging/bake_street_detail.py`, which documents the layouts. © OpenStreetMap
//! contributors (ODbL 1.0).
//!
//! The rules for streets the map says nothing about are here too: a city street's sidewalks
//! ([`sidewalk_m`]), which the shell draws unless the street's tags rule them out.

use std::io::Read;
use std::sync::OnceLock;

use super::mapped_playgrounds::in_band;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::region::frame::FrameBasis;

const FURNITURE_MAGIC: &[u8; 4] = b"TSF1";
const SIDES_MAGIC: &[u8; 4] = b"TSS1";
const FURNITURE_BYTES: usize = 11;
const SIDES_BYTES: usize = 10;

/// A country's street style: the side its traffic keeps to, how its signal heads are mounted
/// and the colour of its cycle lanes.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Style(pub u8);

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

fn decompress(bytes: &[u8], magic: &[u8; 4], row: usize, what: &str) -> Result<Vec<u8>, String> {
    let bad = |why: &str| format!("{what}: {why}");
    if bytes.len() < 8 || &bytes[..4] != magic {
        return Err(bad("wrong magic"));
    }
    let count = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let mut raw = Vec::with_capacity(count * row);
    ruzstd::decoding::StreamingDecoder::new(&bytes[8..])
        .map_err(|e| bad(&e.to_string()))?
        .read_to_end(&mut raw)
        .map_err(|e| bad(&e.to_string()))?;
    if raw.len() != count * row {
        return Err(bad("row count disagrees with the body"));
    }
    Ok(raw)
}

/// The furniture in a `TSF1` table, sorted by latitude.
pub fn parse_furniture(bytes: &[u8]) -> Result<Vec<Furniture>, String> {
    let raw = decompress(bytes, FURNITURE_MAGIC, FURNITURE_BYTES, "street furniture")?;
    let i32_at = |r: &[u8], k: usize| i32::from_le_bytes(r[k..k + 4].try_into().unwrap());
    let rows: Vec<_> = raw
        .as_chunks::<FURNITURE_BYTES>()
        .0
        .iter()
        .filter_map(|r| {
            Some(Furniture {
                lat: f64::from(i32_at(r, 0)) * 1e-7,
                lon: f64::from(i32_at(r, 4)) * 1e-7,
                kind: kind(r[8], r[9])?,
                style: Style(r[10]),
            })
        })
        .collect();
    if !rows.is_sorted_by(|a, b| a.lat <= b.lat) {
        return Err("street furniture: rows not sorted by latitude".into());
    }
    Ok(rows)
}

/// The shipped furniture (module docs).
pub fn shipped_furniture() -> &'static [Furniture] {
    static ROWS: OnceLock<Vec<Furniture>> = OnceLock::new();
    ROWS.get_or_init(|| {
        parse_furniture(crate::packed::packed_bytes!(
            "roads/modern/street-furniture.bin"
        ))
        .expect("the shipped street furniture parses")
    })
}

/// The furniture of `rows` within `reach_m` of the centre of the region of `basis` (east and
/// north), in its frame.
pub fn region_furniture(rows: &[Furniture], basis: &FrameBasis, reach_m: f64) -> Vec<Placed> {
    in_band(rows, basis, reach_m, |r| r.lat)
        .iter()
        .filter_map(|r| {
            let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(r.lat, r.lon)))?;
            (x.abs() <= reach_m && z.abs() <= reach_m).then_some(Placed {
                at: [x, z],
                kind: r.kind,
                style: r.style,
            })
        })
        .collect()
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

/// The streets' tagged sides in a `TSS1` table, sorted by way id.
pub fn parse_sides(bytes: &[u8]) -> Result<Vec<(u64, Sides)>, String> {
    let raw = decompress(bytes, SIDES_MAGIC, SIDES_BYTES, "street sides")?;
    let rows: Vec<_> = raw
        .as_chunks::<SIDES_BYTES>()
        .0
        .iter()
        .map(|r| {
            (
                u64::from_le_bytes(r[..8].try_into().unwrap()),
                Sides(u16::from_le_bytes([r[8], r[9]])),
            )
        })
        .collect();
    if !rows.is_sorted_by(|a, b| a.0 < b.0) {
        return Err("street sides: rows not sorted by way id".into());
    }
    Ok(rows)
}

/// The shipped sides (module docs).
pub fn shipped_sides() -> &'static [(u64, Sides)] {
    static ROWS: OnceLock<Vec<(u64, Sides)>> = OnceLock::new();
    ROWS.get_or_init(|| {
        parse_sides(crate::packed::packed_bytes!(
            "roads/modern/street-sides.bin"
        ))
        .expect("the shipped street sides parse")
    })
}

/// The OSM way behind a present-day street pack row's id: the packs keep the tiles' feature ids,
/// `way id × 10 + 2`, with the way's node order. Other ids (ending in 0: lines the tiles merged or
/// renumbered, which name no way) have `None`.
pub fn way_of_row(id: u64) -> Option<u64> {
    (id % 10 == 2).then_some(id / 10)
}

/// The tagged sides of the street pack row `id` in `rows` (untagged: [`Sides::default`]).
pub fn sides_of(rows: &[(u64, Sides)], id: u64) -> Sides {
    way_of_row(id)
        .and_then(|way| rows.binary_search_by_key(&way, |r| r.0).ok())
        .map_or(Sides::default(), |i| rows[i].1)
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
        let rows = vec![(34_080_508, Sides(5))];
        assert_eq!(sides_of(&rows, 340_805_082), Sides(5));
        assert_eq!(sides_of(&rows, 13), Sides::default());
    }

    #[test]
    fn furniture_rows_decode_by_kind() {
        let mut body = Vec::new();
        for (lat, kind, detail) in [(1, 1u8, 1u8), (2, 2, 1 | 16), (3, 3, 3), (4, 2, 0)] {
            body.extend_from_slice(&(lat * 10_000_000i32).to_le_bytes());
            body.extend_from_slice(&0i32.to_le_bytes());
            body.extend_from_slice(&[kind, detail, 1 | 2 << 1]);
        }
        let mut bytes = b"TSF1".to_vec();
        bytes.extend_from_slice(&4u32.to_le_bytes());
        bytes.extend_from_slice(&zstd_frame(&body));
        let rows = parse_furniture(&bytes).unwrap();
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

    fn zstd_frame(body: &[u8]) -> Vec<u8> {
        ruzstd::encoding::compress_to_vec(body, ruzstd::encoding::CompressionLevel::Fastest)
    }

    #[test]
    fn sidewalks_follow_the_streets_class_width() {
        assert_eq!(sidewalk_m(9.0, false), Some(3.5));
        assert_eq!(sidewalk_m(6.0, false), Some(2.2));
        assert_eq!(sidewalk_m(4.0, false), None);
        assert_eq!(sidewalk_m(4.0, true), Some(2.2));
    }
}
