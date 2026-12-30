//! Mapped courts (Tony, 2026-12-28, of New York's tennis courts: "Yes, I would - including
//! basketball (and handball) would be lovely"): the tennis, basketball and handball courts
//! OpenStreetMap maps in the present-day building surveys, painted at the Present stop with
//! their surface and lines ([`super::civic::Ground`]). The shell stands their nets, hoops, walls
//! and fences (`timefly_settlement::courts`).
//!
//! - **The data** (`data/buildings/modern/courts.bin`, `tools/bakers/bake_metro_courts.py`, which
//!   documents the layout and how it tells a court's size, direction and colours): one rectangle
//!   per block of courts side by side, sorted by latitude. © OpenStreetMap contributors
//!   (ODbL 1.0), via Overture.
//! - **Public pools** (Tony, 2026-12-30, after New York's pools had swimmers: "What about other
//!   places?") are laid the same way from a table of their own (`data/buildings/modern/pools.bin`,
//!   `tools/bakers/bake_metro_pools.py`): a pool in its deck is one more [`Layout`].
//! - A block's first axis (local `+x`) runs along its courts' length. A half court's hoop and a
//!   one-wall handball court's wall stand at its start, the `-x` end.

use std::sync::OnceLock;

use super::civic::{Ground, Marks};
use super::fabric::Surface;
use super::mapped_playgrounds::{in_band, placed};
use crate::region::frame::FrameBasis;
use crate::table_read::{Fault, ReadError, packed_rows};

const MAGIC: &str = "TCT1";
const ROW_BYTES: usize = 16;

/// What is played on a block's courts.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Layout {
    Tennis = 0,
    Basketball = 1,
    /// Half a basketball court, its one hoop at the block's start.
    HalfCourt = 2,
    /// One-wall handball, its wall at the block's start.
    Handball = 3,
    /// Two one-wall courts back to back, the wall across the block's middle.
    HandballPair = 4,
    /// Team handball, with two goals.
    TeamHandball = 5,
    /// A swimming pool in its deck ([`DECK_M`]), and one for small children.
    Pool = 6,
    PaddlingPool = 7,
}

/// How wide (m) a pool's deck is: a block's sides are the deck's outer ones.
pub const DECK_M: f64 = 2.5;
/// How far (m) a pool's water lies under its deck.
pub const FREEBOARD_M: f64 = 0.2;

impl Layout {
    pub const ALL: [Layout; 8] = [
        Layout::Tennis,
        Layout::Basketball,
        Layout::HalfCourt,
        Layout::Handball,
        Layout::HandballPair,
        Layout::TeamHandball,
        Layout::Pool,
        Layout::PaddlingPool,
    ];

    /// How deep (m) the water of a pool is; `None` of a court.
    pub fn water_m(self) -> Option<f64> {
        match self {
            Layout::Pool => Some(1.3),
            Layout::PaddlingPool => Some(0.4),
            _ => None,
        }
    }

    /// The length and width (m) of a full-size court between its outer lines. A smaller court's
    /// lines shrink with it.
    pub fn standard_m(self) -> [f64; 2] {
        match self {
            Layout::Tennis => [23.77, 10.97],
            Layout::Basketball => [28.65, 15.24],
            Layout::HalfCourt => [12.8, 15.24],
            Layout::Handball => [10.36, 6.1],
            Layout::HandballPair => [20.72, 6.1],
            Layout::TeamHandball => [40.0, 20.0],
            Layout::Pool => [25.0, 12.5],
            Layout::PaddlingPool => [8.0, 5.0],
        }
    }
}

/// The colours a court is painted in: inside its lines, and round them.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Look {
    Green = 0,
    /// Blue in green, as the US Open's.
    Blue = 1,
    GreenOnRed = 2,
    RedClay = 3,
    /// The crushed green stone American clubs and Central Park call clay.
    GreenClay = 4,
    Grass = 5,
    Asphalt = 6,
    Concrete = 7,
}

impl Look {
    pub const ALL: [Look; 8] = [
        Look::Green,
        Look::Blue,
        Look::GreenOnRed,
        Look::RedClay,
        Look::GreenClay,
        Look::Grass,
        Look::Asphalt,
        Look::Concrete,
    ];
}

/// The courts of one block.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Courts {
    pub layout: Layout,
    pub look: Look,
    /// How many there are end to end (at most 7), and side by side (at most 15).
    pub count: [u8; 2],
    /// Whether the map says a fence stands round them.
    pub fenced: bool,
}

impl Courts {
    /// Whether a fence stands round them: always round tennis courts, else where the map says so.
    pub fn has_fence(&self) -> bool {
        self.fenced || self.layout == Layout::Tennis
    }
}

/// The paint code's bit that lays courts on a [`Surface::Concrete`]. The layout, the look and
/// the counts side by side and end to end stand in the bits from these shifts.
pub const COURT: u32 = 1 << 21;
pub const LAYOUT_SHIFT: u32 = 17;
pub const LOOK_SHIFT: u32 = 22;
pub const ACROSS_SHIFT: u32 = 25;
pub const ALONG_SHIFT: u32 = 29;

/// The share of a half court's or a one-wall court's spare length that lies behind its hoop or
/// its wall; the rest is before it.
pub const START_SHARE: f64 = 0.2;

impl Courts {
    /// The bits of the paint's code (above [`super::fabric::STREET_OVER`]) that lay them.
    pub fn code(&self) -> u32 {
        let [along, across] = self.count.map(u32::from);
        COURT
            | (self.layout as u32) << LAYOUT_SHIFT
            | (self.look as u32) << LOOK_SHIFT
            | across << ACROSS_SHIFT
            | along << ALONG_SHIFT
    }

    /// The length and width (m) one court has of a block of `half` extents.
    pub fn cell_m(&self, half: [f64; 2]) -> [f64; 2] {
        [0, 1].map(|k| 2.0 * half[k] / f64::from(self.count[k]))
    }

    /// How far (m) in from its block's start a half court's end line or a one-wall court's wall
    /// stands, in a block of `half` extents.
    pub fn start_m(&self, half: [f64; 2]) -> f64 {
        START_SHARE * (self.cell_m(half)[0] - self.scale(half) * self.layout.standard_m()[0])
    }

    /// The share of its full size ([`Layout::standard_m`]) a court is drawn at in a block of
    /// `half` extents: smaller only where the block is.
    pub fn scale(&self, half: [f64; 2]) -> f64 {
        let ([l, w], [a, b]) = (self.layout.standard_m(), self.cell_m(half));
        (a / l).min(b / w).min(1.0)
    }
}

/// One block as the table holds it: its centre (1e-7 degree), half extents (cm) along and across
/// its courts, their bearing (counter-clockwise from east, 1/65536 of a turn) and what they are.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MappedCourts {
    lat_e7: i32,
    lon_e7: i32,
    half_cm: [u16; 2],
    bearing: u16,
    pub courts: Courts,
}

impl MappedCourts {
    fn from_row(r: &[u8; ROW_BYTES]) -> Result<MappedCourts, Fault> {
        let i32_at = |k: usize| i32::from_le_bytes(r[k..k + 4].try_into().unwrap());
        let u16_at = |k: usize| u16::from_le_bytes(r[k..k + 2].try_into().unwrap());
        let unknown = |field, name: u8| Fault::Unknown {
            field,
            name: name.to_string(),
        };
        let count = [r[15] & 7, r[15] >> 4];
        if count.contains(&0) {
            return Err(unknown("count", r[15]));
        }
        Ok(MappedCourts {
            lat_e7: i32_at(0),
            lon_e7: i32_at(4),
            half_cm: [u16_at(8), u16_at(10)],
            bearing: u16_at(12),
            courts: Courts {
                layout: *Layout::ALL
                    .get(usize::from(r[14] & 15))
                    .ok_or(unknown("layout", r[14] & 15))?,
                look: *Look::ALL
                    .get(usize::from(r[14] >> 4))
                    .ok_or(unknown("look", r[14] >> 4))?,
                count,
                fenced: r[15] & 8 != 0,
            },
        })
    }

    /// Its centre's latitude and longitude (degrees).
    pub fn lat_lon(&self) -> (f64, f64) {
        (f64::from(self.lat_e7) * 1e-7, f64::from(self.lon_e7) * 1e-7)
    }

    /// Its painted ground in the region of `basis` (local metres), or `None` off its frame.
    pub fn in_region(&self, basis: &FrameBasis) -> Option<Ground> {
        let (lat, lon) = self.lat_lon();
        let half = self.half_cm.map(|h| f64::from(h) * 0.01);
        let bearing = f64::from(self.bearing) / 65536.0 * std::f64::consts::TAU;
        Some(Ground {
            rect: placed(basis, lat, lon, half, bearing)?,
            surface: Surface::Concrete,
            verge_m: 0.0,
            marks: Some(Marks::Courts(self.courts)),
        })
    }
}

/// The blocks in a `TCT1` table (module docs), sorted by latitude.
pub fn parse(bytes: &[u8]) -> Result<Vec<MappedCourts>, ReadError> {
    let rows = packed_rows::<ROW_BYTES>(bytes, MAGIC)?
        .iter()
        .map(MappedCourts::from_row)
        .collect::<Result<Vec<_>, Fault>>()?;
    if !rows.is_sorted_by(|a, b| a.lat_e7 <= b.lat_e7) {
        return Err(Fault::Order("the rows (latitude)").into());
    }
    Ok(rows)
}

/// The shipped tables (module docs), the courts' and the pools', as one.
pub fn shipped() -> &'static [MappedCourts] {
    static ROWS: OnceLock<Vec<MappedCourts>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let mut rows = parse(crate::packed::packed_bytes!("buildings/modern/courts.bin"))
            .expect("the shipped mapped courts parse");
        rows.extend(
            parse(include_bytes!(
                "../../../../../data/buildings/modern/pools.bin"
            ))
            .expect("the shipped mapped pools parse"),
        );
        rows.sort_by_key(|r| r.lat_e7);
        rows
    })
}

/// The blocks of `rows` whose centres lie within `reach_m` of the centre of the region of
/// `basis` (east and north), in its frame.
pub fn region_courts(rows: &[MappedCourts], basis: &FrameBasis, reach_m: f64) -> Vec<Ground> {
    in_band(rows, basis, reach_m, |r| r.lat_lon().0)
        .iter()
        .filter_map(|r| r.in_region(basis))
        .filter(|g| g.rect.centre[0].abs() <= reach_m && g.rect.centre[1].abs() <= reach_m)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::fabric::STREET_OVER;
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};
    use crate::region::frame::RegionFrame;

    fn frame_at(lat: f64, lon: f64) -> FrameBasis {
        RegionFrame {
            center: geo_to_render(latlon_to_geo(lat, lon)),
        }
        .basis()
    }

    fn table(rows: &[(f64, f64, u16, u8, u8)]) -> Vec<u8> {
        let mut body = Vec::new();
        for &(lat, lon, bearing, kind, count) in rows {
            body.extend(((lat * 1e7).round() as i32).to_le_bytes());
            body.extend(((lon * 1e7).round() as i32).to_le_bytes());
            body.extend(3600u16.to_le_bytes());
            body.extend(1800u16.to_le_bytes());
            body.extend(bearing.to_le_bytes());
            body.extend([kind, count]);
        }
        let mut out = MAGIC.as_bytes().to_vec();
        out.extend((rows.len() as u32).to_le_bytes());
        out.extend(ruzstd::encoding::compress_to_vec(
            body.as_slice(),
            ruzstd::encoding::CompressionLevel::Fastest,
        ));
        out
    }

    /// How many courts of `layout` within `reach_m` of a place have each look.
    fn looks_near(lat: f64, lon: f64, reach_m: f64, layout: Layout) -> [usize; 8] {
        let mut out = [0; 8];
        for g in region_courts(shipped(), &frame_at(lat, lon), reach_m) {
            if let Some(Marks::Courts(c)) = g.marks
                && c.layout == layout
            {
                out[c.look as usize] += c.count.map(usize::from).iter().product::<usize>();
            }
        }
        out
    }

    /// A row reads back: its courts, and the whole turn of its bearing, so a wall at the south
    /// stands at the south.
    #[test]
    fn a_block_of_courts_lands_where_it_is_mapped() {
        let rows = parse(&table(&[
            (38.0, -74.0, 0, 0, 0x11),
            (40.0, -74.0, 16384, 0x73, 0x39),
        ]))
        .unwrap();
        let near = region_courts(&rows, &frame_at(40.0, -74.0), 5_000.0);
        assert_eq!(near.len(), 1, "the far row is left out");
        let g = near[0];
        let courts = Courts {
            layout: Layout::Handball,
            look: Look::Concrete,
            count: [1, 3],
            fenced: true,
        };
        assert_eq!(g.marks, Some(Marks::Courts(courts)));
        assert_eq!(g.rect.half, [36.0, 18.0]);
        assert!((g.rect.yaw - std::f64::consts::FRAC_PI_2).abs() < 0.01);
        assert_eq!(courts.cell_m(g.rect.half), [72.0, 12.0]);
        assert_eq!(courts.scale(g.rect.half), 1.0);
        assert!((courts.scale([4.0, 18.0]) - 8.0 / 10.36).abs() < 1e-9);
        assert_eq!(
            g.code(),
            Surface::code(Surface::Lawn, Surface::Concrete, 0.0)
                | STREET_OVER
                | COURT
                | 3 << LAYOUT_SHIFT
                | 7 << LOOK_SHIFT
                | 3 << ACROSS_SHIFT
                | 1 << ALONG_SHIFT
        );
    }

    #[test]
    fn a_bad_table_is_refused() {
        assert!(parse(b"TCT0\0\0\0\0").is_err());
        let sorted = [(1.0, 1.0, 0, 0, 0x11), (2.0, 1.0, 0, 0x55, 0x11)];
        assert!(parse(&table(&sorted)).is_ok());
        assert!(parse(&table(&[sorted[1], sorted[0]])).is_err());
        for (kind, count) in [(8, 0x11), (0x80, 0x11), (0, 0x10), (0, 0x01)] {
            assert!(parse(&table(&[(1.0, 1.0, 0, kind, count)])).is_err());
        }
    }

    /// The fields of the paint's code don't run into one another.
    #[test]
    fn the_largest_block_fits_its_code() {
        let most = Courts {
            layout: Layout::TeamHandball,
            look: Look::Concrete,
            count: [7, 15],
            fenced: true,
        };
        assert_eq!(most.code() >> ALONG_SHIFT, 7);
        assert_eq!(most.code() >> ACROSS_SHIFT & 15, 15);
        assert_eq!(most.code() >> LOOK_SHIFT & 7, 7);
        assert_eq!(most.code() >> LAYOUT_SHIFT & 7, 5);
        assert_eq!(most.code() & 0x1_ffff, 0);
    }

    /// New York's courts are there: Central Park's thirty, of green clay but for four, Riverside
    /// Park's ten of red clay at 96th Street, the Cage at West 4th Street, and walls to play
    /// handball against.
    #[test]
    fn new_yorks_courts_are_mapped() {
        let park = looks_near(40.7896, -73.9620, 250.0, Layout::Tennis);
        assert_eq!(park[Look::GreenClay as usize], 26, "{park:?}");
        assert_eq!(park.iter().sum::<usize>(), 30, "{park:?}");
        let riverside = looks_near(40.7969, -73.9770, 150.0, Layout::Tennis);
        assert_eq!(riverside[Look::RedClay as usize], 10, "{riverside:?}");
        let cage = region_courts(shipped(), &frame_at(40.7312, -74.0010), 30.0);
        assert!(cage.iter().any(|g| matches!(
            g.marks,
            Some(Marks::Courts(Courts {
                layout: Layout::Basketball,
                fenced: true,
                ..
            }))
        )));
        let city = |layout| {
            looks_near(40.73, -73.95, 16_000.0, layout)
                .iter()
                .sum::<usize>()
        };
        assert!(city(Layout::Tennis) > 500);
        assert!(city(Layout::Basketball) > 800);
        assert!(city(Layout::Handball) + 2 * city(Layout::HandballPair) > 300);
    }

    /// No block's courts are drawn at less than two fifths of full size.
    #[test]
    fn the_shipped_courts_are_courts() {
        assert!(shipped().len() > 60_000, "{}", shipped().len());
        for r in shipped() {
            let scale = r.courts.scale(r.half_cm.map(|h| f64::from(h) * 0.01));
            assert!(scale > 0.4, "{r:?}: {scale}");
        }
        assert_eq!(std::mem::size_of::<MappedCourts>(), 20);
    }
}
