//! Which sides of the present-day surveys' streets are lined with shops
//! (`data/buildings/modern/shop_streets.bin`, `tools/bakers/bake_shop_streets.py`): a city's
//! avenues and high streets, and few of the side streets between them.
//!
//! - **The data:** Manhattan's come from the city's own records, and the rest from the shops
//!   Overture maps on each street.
//! - **Thin places:** Overture knows few shops for the people of some countries, such as China,
//!   India, Egypt and Nigeria. The table lists the squares where it knows enough
//!   ([`ShopStreets::known`]), and in the others the game also guesses from the width of a
//!   street on those the table leaves bare.

use std::sync::OnceLock;

use crate::deep_time::YearCe;
use crate::table_read::{Fault, ReadError, inflated};

const MAGIC: &str = "TSS1";
/// The side (degrees) of the squares the runs are filed in, and of those known or not.
const CELL: f64 = 0.02;
const BLOCK: f64 = 0.1;
/// The step (degrees) of the numbers in a run.
const UNIT: f64 = CELL / 4096.0;
/// Bytes of a run, of a cell's index row and of a known square.
const RUN_BYTES: usize = 6;
const CELL_BYTES: usize = 6;
const BLOCK_BYTES: usize = 4;
/// Metres in a degree of latitude.
const DEGREE_M: f64 = std::f64::consts::PI * 6_371_000.0 / 180.0;

/// The first year (CE) today's shopping streets stand for. New York drew its own in its zoning
/// of 1961.
const FROM_CE: YearCe = YearCe(1961.0);

/// Whether the shops of `year` stood along today's shopping streets.
pub fn covers(year: YearCe) -> bool {
    year >= FROM_CE
}

/// One side of a street with shops: its ends on the street's centreline as latitude and
/// longitude, the shops on the right as one goes from `from` to `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShopRun {
    pub from: [f64; 2],
    pub to: [f64; 2],
}

/// A square of the ground: how many of its sides it lies east of 0° and north of the equator.
type Square = (i16, i16);

fn square(lat: f64, lon: f64, side: f64) -> Square {
    ((lon / side).floor() as i16, (lat / side).floor() as i16)
}

/// The shopping streets of the surveyed cities.
pub struct ShopStreets {
    /// The squares of [`BLOCK`] where the shops are known, in order.
    known: Vec<Square>,
    /// The squares of [`CELL`] with runs, in order, and the slot after each one's last run.
    cells: Vec<(Square, usize)>,
    runs: Vec<[u8; RUN_BYTES]>,
}

impl ShopStreets {
    /// Whether the table tells where the shops are round `(lat, lon)`: a street there with no
    /// run has none.
    pub fn known(&self, lat: f64, lon: f64) -> bool {
        self.known.binary_search(&square(lat, lon, BLOCK)).is_ok()
    }

    /// The runs that come within `reach_m` north, south, east or west of `(lat, lon)`, and some
    /// a little farther off.
    pub fn near(&self, lat: f64, lon: f64, reach_m: f64) -> impl Iterator<Item = ShopRun> {
        // A run is filed where it starts, and ends at most half a square from there.
        let up = reach_m / DEGREE_M + CELL / 2.0;
        let out = reach_m / (DEGREE_M * lat.to_radians().cos()) + CELL / 2.0;
        let (x0, y0) = square(lat - up, lon - out, CELL);
        let (x1, y1) = square(lat + up, lon + out, CELL);
        (x0..=x1).flat_map(move |x| {
            let from = self.cells.partition_point(|c| c.0 < (x, y0));
            let to = self.cells.partition_point(|c| c.0 <= (x, y1));
            (from..to).flat_map(|k| self.filed(k))
        })
    }

    /// The runs of the `k`th cell.
    fn filed(&self, k: usize) -> impl Iterator<Item = ShopRun> {
        let ((x, y), to) = self.cells[k];
        let from = k.checked_sub(1).map_or(0, |k| self.cells[k].1);
        let corner = [y, x].map(|v| f64::from(v) * CELL);
        self.runs[from..to].iter().map(move |b| {
            let bits = u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], 0, 0]);
            let part = |k: usize| (bits >> (12 * k) & 0xFFF) as i32;
            let step = |k: usize| f64::from((part(k) << 20) >> 20) * UNIT;
            let from = [0, 1].map(|k| corner[k] + f64::from(part(k)) * UNIT);
            ShopRun {
                from,
                to: [from[0] + step(2), from[1] + step(3)],
            }
        })
    }
}

/// The first `count` rows of `N` bytes of `body`, which moves on past them; the count stands
/// before them.
fn rows<const N: usize>(body: &mut &[u8], len: usize) -> Result<Vec<[u8; N]>, Fault> {
    let cut = Fault::Truncated {
        at: len - body.len(),
    };
    let found = body.split_first_chunk::<4>().and_then(|(count, rest)| {
        let bytes = (u32::from_le_bytes(*count) as usize).checked_mul(N)?;
        rest.split_at_checked(bytes)
    });
    let Some((rows, rest)) = found else {
        return Err(cut);
    };
    *body = rest;
    Ok(rows.as_chunks::<N>().0.to_vec())
}

/// The shopping streets of a `TSS1` table (the baker documents its layout).
pub fn parse(bytes: &[u8]) -> Result<ShopStreets, ReadError> {
    let Some(frame) = bytes.strip_prefix(MAGIC.as_bytes()) else {
        return Err(Fault::Header(MAGIC).into());
    };
    let raw = inflated(frame)?;
    let mut body = raw.as_slice();
    let known: Vec<Square> = rows::<BLOCK_BYTES>(&mut body, raw.len())?
        .iter()
        .map(|&[a, b, c, d]| (i16::from_le_bytes([a, b]), i16::from_le_bytes([c, d])))
        .collect();
    let mut end = 0;
    let cells: Vec<(Square, usize)> = rows::<CELL_BYTES>(&mut body, raw.len())?
        .iter()
        .map(|&[a, b, c, d, e, f]| {
            end += usize::from(u16::from_le_bytes([e, f]));
            let at = (i16::from_le_bytes([a, b]), i16::from_le_bytes([c, d]));
            (at, end)
        })
        .collect();
    let sorted = known.is_sorted_by(|a, b| a < b) && cells.is_sorted_by(|a, b| a.0 < b.0);
    if !sorted {
        return Err(Fault::Order("the squares").into());
    }
    if body.len() != end * RUN_BYTES {
        return Err(Fault::Length {
            found: body.len(),
            expected: end * RUN_BYTES,
        }
        .into());
    }
    let runs = (0..end).map(|i| std::array::from_fn(|k| body[k * end + i]));
    Ok(ShopStreets {
        known,
        cells,
        runs: runs.collect(),
    })
}

/// The shipped table.
pub fn shipped() -> &'static ShopStreets {
    static TABLE: OnceLock<ShopStreets> = OnceLock::new();
    TABLE.get_or_init(|| {
        parse(crate::packed::packed_bytes!(
            "buildings/modern/shop_streets.bin"
        ))
        .expect("the shipped shopping streets parse")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Metres east and north of `at`.
    fn metres(at: [f64; 2], p: [f64; 2]) -> [f64; 2] {
        let east = DEGREE_M * at[0].to_radians().cos();
        [(p[1] - at[1]) * east, (p[0] - at[0]) * DEGREE_M]
    }

    /// The share of both sides of the street through `from` and `to`, between them, that has
    /// shops.
    fn lined(from: [f64; 2], to: [f64; 2]) -> f64 {
        let [dx, dy] = metres(from, to);
        let len = dx.hypot(dy);
        let (e, n) = (dx / len, dy / len);
        let along = |p| {
            let [x, y] = metres(from, p);
            let (along, across): (f64, f64) = (x * e + y * n, x * n - y * e);
            (across.abs() < 25.0).then_some(along.clamp(0.0, len))
        };
        let shops: f64 = shipped()
            .near(from[0], from[1], len)
            .filter_map(|r| Some((along(r.from)? - along(r.to)?).abs()))
            .sum();
        shops / (2.0 * len)
    }

    #[test]
    fn shopping_streets_have_shops_and_side_streets_hardly_any() {
        for (name, from, to) in [
            ("Broadway", [40.79258, -73.97330], [40.79572, -73.97100]),
            ("Third Avenue", [40.77343, -73.95770], [40.77657, -73.95540]),
            ("Oxford Street", [51.51441, -0.14904], [51.51520, -0.14270]),
            ("Rue de Rivoli", [48.85693, 2.35400], [48.85854, 2.34823]),
        ] {
            // Both sides, less the streets that cross.
            let share = lined(from, to);
            assert!(share > 0.4, "{name}: {share}");
        }
        for (name, from, to) in [
            (
                "West 91st Street",
                [40.79417, -73.97768],
                [40.79243, -73.97352],
            ),
            ("Lansdowne Road", [51.51342, -0.20711], [51.51113, -0.20818]),
        ] {
            let share = lined(from, to);
            assert!(share < 0.1, "{name}: {share}");
        }
    }

    #[test]
    fn shops_are_known_where_overture_maps_them() {
        for (name, lat, lon) in [
            ("Manhattan", 40.7580, -73.9855),
            ("London", 51.5150, -0.1400),
            ("Tokyo", 35.6900, 139.7000),
            ("São Paulo", -23.5500, -46.6300),
            ("Hong Kong", 22.3190, 114.1690),
        ] {
            assert!(shipped().known(lat, lon), "{name}");
        }
        for (name, lat, lon) in [
            ("Beijing", 39.9100, 116.4000),
            ("Cairo", 30.0500, 31.2400),
            ("Delhi", 28.6300, 77.2200),
            ("Tehran", 35.6900, 51.4200),
            ("Kano", 12.0000, 8.5200),
            ("the Atlantic", 30.0000, -40.0000),
        ] {
            assert!(!shipped().known(lat, lon), "{name}");
        }
        assert!(covers(YearCe(1974.0)) && !covers(YearCe(1929.0)));
    }

    #[test]
    fn every_run_is_a_stretch_of_one_street() {
        let table = shipped();
        let runs = (0..table.cells.len()).flat_map(|k| table.filed(k));
        let (mut count, mut most) = (0, 0.0f64);
        for r in runs {
            let [x, y] = metres(r.from, r.to);
            assert!(x.hypot(y) > 2.0, "{r:?}");
            most = most.max(x.hypot(y));
            count += 1;
        }
        assert!(count > 500_000 && most < 1_600.0, "{count} runs, {most} m");
    }

    /// A table with one known square and one run, 0.004° north and 0.006° west of the middle of
    /// the square at 10° south, 20° east.
    fn table(cell_count: u16) -> Vec<u8> {
        let mut body = 1u32.to_le_bytes().to_vec();
        body.extend([200i16, -100].map(i16::to_le_bytes).concat());
        body.extend(1u32.to_le_bytes());
        body.extend([1000i16, -500].map(i16::to_le_bytes).concat());
        body.extend(cell_count.to_le_bytes());
        let [north, west] = [0.004, -0.006].map(|d| (d / UNIT).round() as i64 as u64 & 0xFFF);
        let bits: u64 = 2048 | 2048 << 12 | north << 24 | west << 36;
        body.extend(&bits.to_le_bytes()[..RUN_BYTES]);
        let frame = ruzstd::encoding::compress_to_vec(
            body.as_slice(),
            ruzstd::encoding::CompressionLevel::Fastest,
        );
        [MAGIC.as_bytes(), &frame].concat()
    }

    #[test]
    fn a_table_reads_back() {
        let read = parse(&table(1)).unwrap();
        assert!(read.known(-9.95, 20.05) && !read.known(-10.05, 20.05));
        let found: Vec<_> = read.near(-9.986, 20.004, 100.0).collect();
        assert_eq!(found.len(), 1);
        for (p, q) in [
            (found[0].from, [-9.99, 20.01]),
            (found[0].to, [-9.986, 20.004]),
        ] {
            let [x, y] = metres(p, q);
            assert!(x.hypot(y) < 1.0, "{p:?} is not {q:?}");
        }
        assert_eq!(read.near(-9.90, 20.01, 100.0).count(), 0);
    }

    #[test]
    fn a_bad_table_is_refused() {
        assert!(parse(b"TSS0").is_err());
        assert!(parse(&table(2)).is_err());
        let cut = ruzstd::encoding::compress_to_vec(
            [1u8, 0, 0, 0, 7].as_slice(),
            ruzstd::encoding::CompressionLevel::Fastest,
        );
        assert!(parse(&[MAGIC.as_bytes(), &cut].concat()).is_err());
    }
}
