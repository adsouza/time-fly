//! Each hemisphere's summer sea ice through the last two centuries, from
//! `data/terrain/sea_ice.bin` (`tools/bakers/bake_sea_ice.py`): the Arctic's from ships' logs, ice
//! charts and satellites since 1850 (Walsh et al. 2019, NSIDC G10010), the Antarctic's from
//! satellites since 1979 (Fetterer et al. 2025, NSIDC G02135).
//!
//! The game has no seasons and draws its land in summer, so this is the mean of July to September
//! in the north and of January to March in the south, over a decade or two round each of the
//! table's years.

use std::sync::OnceLock;

use crate::deep_time::{YearCe, YearsBp};

const MAGIC: &[u8; 4] = b"TFSI";
/// The end of the last ice age: older ages have no year of their own here.
pub const HOLOCENE_Y: f64 = 11_700.0;

/// Which of the table's years the Arctic's ice was most like, by year, before 1850. In the last
/// fifteen centuries it reached less far before about 1200, and far from then on and through the
/// 19th century (Kinnard et al. 2011, doi:10.1038/nature10581). In the early Holocene's warm
/// summers it was at its least, and it grew again over the last 4,500 years (Stein et al. 2017,
/// doi:10.1002/jqs.2929). The years chosen are judgements.
const ARCTIC_LIKE: [(YearCe, YearCe); 7] = [
    (YearCe(-9_700.0), YearCe(1_991.0)),
    (YearCe(-7_000.0), YearCe(2_013.0)),
    (YearCe(-4_500.0), YearCe(2_013.0)),
    (YearCe(-2_500.0), YearCe(1_991.0)),
    (YearCe(0.0), YearCe(1_960.0)),
    (YearCe(1_100.0), YearCe(1_980.0)),
    (YearCe(1_300.0), YearCe(1_857.0)),
];

/// One hemisphere's maps.
struct Side {
    /// The south edge (degrees) of the first row.
    south: f64,
    rows: usize,
    cols: usize,
    years: Vec<YearCe>,
    /// The ice cover (percent) of each cell, half a degree tall and one wide, a year at a time.
    cells: Vec<u8>,
}

impl Side {
    /// Reads the side at `at`, which moves past it.
    fn read(bytes: &[u8], at: &mut usize) -> Side {
        let mut short = || {
            let value = i16::from_le_bytes(bytes[*at..*at + 2].try_into().unwrap());
            *at += 2;
            value
        };
        let south = f64::from(short());
        let [rows, cols, count] = [(); 3].map(|()| short() as usize);
        let years = (0..count).map(|_| YearCe(f64::from(short()))).collect();
        let packed = crate::region::tiled::u32_at(bytes, *at);
        *at += 4;
        let cells = crate::table_read::inflated(&bytes[*at..*at + packed])
            .unwrap_or_else(|e| panic!("the sea ice table: {e}"));
        *at += packed;
        assert_eq!(cells.len(), count * rows * cols, "the sea ice table's size");
        Side {
            south,
            rows,
            cols,
            years,
            cells,
        }
    }

    /// The ice's share of the sea at a place in map number `k`.
    fn cover(&self, k: usize, lat: f64, lon: f64) -> f64 {
        let y = ((lat - self.south) * 2.0 - 0.5).clamp(0.0, (self.rows - 1) as f64);
        let x = (lon + 180.0).rem_euclid(360.0) - 0.5;
        let (row, col) = (y.floor(), x.floor());
        let (up, right) = (y - row, x - col);
        let at = |j: usize, i: i64| {
            let i = i.rem_euclid(self.cols as i64) as usize;
            f64::from(self.cells[(k * self.rows + j.min(self.rows - 1)) * self.cols + i])
        };
        let (j, i) = (row as usize, col as i64);
        let low = at(j, i) * (1.0 - right) + at(j, i + 1) * right;
        let high = at(j + 1, i) * (1.0 - right) + at(j + 1, i + 1) * right;
        (low * (1.0 - up) + high * up) / 100.0
    }

    /// The same in `year`, between the maps' years.
    fn in_year(&self, year: YearCe, lat: f64, lon: f64) -> f64 {
        // Beyond the map on the side of the equator the sea is open.
        if lat < self.south && self.south > 0.0 || lat > self.south + self.rows as f64 / 2.0 {
            return 0.0;
        }
        let after = self.years.partition_point(|&y| y <= year);
        if after == 0 || after == self.years.len() {
            return self.cover(after.min(self.years.len() - 1), lat, lon);
        }
        let (from, to) = (self.years[after - 1], self.years[after]);
        let t = (year.0 - from.0) / (to.0 - from.0);
        self.cover(after - 1, lat, lon) * (1.0 - t) + self.cover(after, lat, lon) * t
    }
}

fn sides() -> &'static [Side; 2] {
    static SIDES: OnceLock<[Side; 2]> = OnceLock::new();
    SIDES.get_or_init(|| {
        let bytes = crate::packed::packed_bytes!("terrain/sea_ice.bin");
        assert_eq!(&bytes[..4], MAGIC, "the sea ice table's magic");
        let mut at = 4;
        let sides = [Side::read(bytes, &mut at), Side::read(bytes, &mut at)];
        assert_eq!(at, bytes.len(), "the sea ice table's length");
        sides
    })
}

/// The year of the table whose ice the Arctic had at `age`.
fn arctic_year(age: YearsBp) -> YearCe {
    let year = age.date();
    let after = ARCTIC_LIKE.partition_point(|row| row.0 <= year);
    let Some(last) = after.checked_sub(1).map(|i| ARCTIC_LIKE[i]) else {
        return ARCTIC_LIKE[0].1;
    };
    let Some(next) = ARCTIC_LIKE.get(after) else {
        return YearCe(year.0.max(last.1.0));
    };
    let t = (year.0 - last.0.0) / (next.0.0 - last.0.0);
    YearCe(last.1.0 + (next.1.0 - last.1.0) * t)
}

/// The share of the sea under ice in summer at a present-day latitude and longitude (degrees) at
/// `age`, which an ice age's own cold adds to. The Antarctic's is the first satellites' until 1979:
/// the ships of 1897 to 1917 met summer ice about where it lies now (Edinburgh & Day 2016,
/// doi:10.5194/tc-10-2721-2016).
pub fn cover(age: YearsBp, lat: f64, lon: f64) -> f64 {
    let [north, south] = sides();
    if lat < 0.0 {
        south.in_year(age.date(), lat, lon)
    } else {
        north.in_year(arctic_year(age), lat, lon)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn in_year(year: i32, lat: f64, lon: f64) -> f64 {
        cover(YearsBp::of_year(year), lat, lon)
    }

    #[test]
    fn the_arctics_ice_draws_back_from_its_old_edges() {
        for (sea, lat, lon) in [
            ("the Kara Sea", 76.0, 70.0),
            ("the Beaufort Sea", 72.5, -140.0),
            ("the East Siberian Sea", 73.0, 165.0),
            ("the East Greenland ice", 72.0, -18.0),
        ] {
            let [old, late, now] = [1857, 1991, 2026].map(|y| in_year(y, lat, lon));
            assert!(old > now + 0.15 && late > now, "{sea}: {old} {late} {now}");
        }
        for year in [1526, 1857, 1929, 1991, 2026] {
            assert!(in_year(year, 86.0, 0.0) > 0.7, "the pole in {year}");
            for (sea, lat, lon) in [
                ("the North Sea", 56.0, 3.0),
                ("the Norwegian coast", 70.0, 15.0),
                ("the Baltic", 58.0, 20.0),
                ("the Gulf of Alaska", 57.0, -145.0),
                ("Cape Horn", -56.5, -67.0),
                ("the Drake Passage", -59.0, -62.0),
            ] {
                assert_eq!(in_year(year, lat, lon), 0.0, "{sea} in {year}");
            }
        }
    }

    #[test]
    fn the_weddell_sea_keeps_its_summer_ice_and_the_ross_sea_opens() {
        for year in [1776, 1929, 1991, 2026] {
            let (weddell, ross) = (in_year(year, -70.0, -50.0), in_year(year, -76.0, 178.0));
            assert!(weddell > 0.6 && ross < 0.5, "{year}: {weddell} {ross}");
        }
        assert_eq!(in_year(1526, -66.0, 40.0), in_year(1929, -66.0, 40.0));
    }

    #[test]
    fn ice_follows_the_holocenes_warmth_without_a_jump() {
        let at = |age: f64| cover(YearsBp(age), 76.0, 70.0);
        assert!(at(7_500.0) < at(400.0) && at(926.0) < at(400.0));
        let mut last = at(170.0);
        for k in 18..1_170 {
            let next = at(f64::from(k) * 10.0);
            assert!((next - last).abs() < 0.12, "{} years ago", k * 10);
            last = next;
        }
    }

    #[test]
    fn the_date_line_is_no_seam() {
        for lat in [72.0, -72.0] {
            let [west, east] = [179.99, -179.99].map(|lon| in_year(1991, lat, lon));
            assert!((west - east).abs() < 0.02, "{west} {east}");
        }
    }
}
