//! The schools of a city's districts (Tony, 2026-12-30: "Yes" to "add schools to older
//! cities"). Until then only the garden suburbs from 1955 had them ([`super::suburbs`]), so no
//! city before had any.
//!
//! - **When**: from [`SCHOOLS_FROM_CE`], when elementary schooling became the law in one country
//!   after another (England's Elementary Education Act of 1870, Japan's Gakusei of 1872, France's
//!   Ferry laws of 1881 and 1882, Argentina's Law 1420 of 1884). Those countries
//!   ([`schooled_early`]) then have about [`SCHOOLS_PER_KM2`] of built ground; elsewhere they
//!   stay few until [`EVERYWHERE_FROM_CE`].
//! - **What**: the tall brick school of the School Board for London and its like in Europe and the
//!   Americas, three storeys with gabled ends and a cupola ([`Design::BoardSchool`]); in Japan the
//!   long two-storey timber school under tile, its porch in the middle of the front
//!   ([`Design::WoodenSchool`]); from [`MODERN_FROM_CE`] the plain slab with broad banks of
//!   windows ([`Design::SchoolFront`]). A share of the old ones stay in use
//!   ([`KEPT_SHARE`]) where they were built in numbers. The share is a guess.
//! - **Where**: a block of its own, in a paved yard (Japan's a sand one).

use super::*;
use crate::settlement::variety;

/// The first year a city's districts lay a school.
pub const SCHOOLS_FROM_CE: YearCe = YearCe(1870.0);
/// The first year they are as many in every country as in those that schooled every child early.
pub const EVERYWHERE_FROM_CE: YearCe = YearCe(1950.0);
/// The first year a new school is a plain modern slab.
pub const MODERN_FROM_CE: YearCe = YearCe(1955.0);
/// The schools to a square kilometre of built ground, about what London's 400 board schools of
/// 1870 to 1904 came to over its 303 km², and how many elsewhere before [`EVERYWHERE_FROM_CE`].
pub const SCHOOLS_PER_KM2: f64 = 1.4;
pub const EARLY_PER_KM2_ELSEWHERE: f64 = 0.4;
/// The most schools a district lays: a big city's are 2.25 km² and more.
const MOST_SCHOOLS: f64 = 12.0;
/// The share of schools since [`MODERN_FROM_CE`] still in a building from before it, in the
/// countries that built many of brick.
pub const KEPT_SHARE: f64 = 0.4;
/// The yard round a school (m), and the least of it that a tight block leaves.
pub const YARD_M: f64 = 9.0;
pub const LEAST_YARD_M: f64 = 4.0;

fn within(lat: f64, lon: f64, la: [f64; 2], lo: [f64; 2]) -> bool {
    (la[0]..=la[1]).contains(&lat) && (lo[0]..=lo[1]).contains(&lon)
}

/// Japan's main islands and Okinawa, short of Korea's coast.
fn japan(lat: f64, lon: f64) -> bool {
    within(lat, lon, [24.0, 45.6], [129.3, 146.0]) || within(lat, lon, [24.0, 28.0], [123.0, 129.3])
}

/// Whether (`lat`, `lon`) lies in a country that sent most of its children to school by 1900 or
/// soon after, and built its schools of brick: Europe, Anglo-America, Australia and New Zealand,
/// Argentina and Uruguay.
fn schooled_early(lat: f64, lon: f64) -> bool {
    within(lat, lon, [36.0, 71.0], [-11.0, 26.0])
        || within(lat, lon, [44.0, 71.0], [26.0, 60.0])
        || within(lat, lon, [29.0, 60.0], [-130.0, -52.0])
        || within(lat, lon, [24.0, 29.0], [-83.0, -79.0])
        || within(lat, lon, [-48.0, -10.0], [112.0, 179.0])
        || within(lat, lon, [-42.0, -30.0], [-70.0, -53.0])
}

/// The schools a district of `style` round `at` (latitude and longitude) with `built_km2` of
/// built ground lays in `year`: their design and how many, if any.
pub fn schools(
    style: Style,
    year: YearCe,
    at: [f64; 2],
    built_km2: f64,
    seed: u32,
) -> Option<(Design, u8)> {
    let styled = matches!(
        style,
        Style::Modern | Style::Metro | Style::Grid | Style::Plain | Style::Colonial | Style::Machi
    );
    if !styled || year < SCHOOLS_FROM_CE {
        return None;
    }
    let [lat, lon] = at;
    let (japan, early) = (japan(lat, lon), schooled_early(lat, lon));
    let per_km2 = if japan || early || year >= EVERYWHERE_FROM_CE {
        SCHOOLS_PER_KM2
    } else {
        EARLY_PER_KM2_ELSEWHERE
    };
    let wanted = (per_km2 * built_km2).min(MOST_SCHOOLS);
    let count = (wanted + seed_unit_at(seed, STREAM_SCHOOL, 0)).floor() as u8;
    let kept = early && seed_unit_at(seed, STREAM_SCHOOL, 2) < KEPT_SHARE;
    let design = if year >= MODERN_FROM_CE && !kept {
        Design::SchoolFront
    } else if japan {
        Design::WoodenSchool
    } else {
        Design::BoardSchool
    };
    (count > 0).then_some((design, count))
}

/// Where the schools of `d` take their blocks: spread over its `rows` and along them, from `lo`
/// for `span` metres. Each a row and how far along it, the first row last.
pub(super) fn spots(d: District, site: &Site, rows: f64, lo: f64, span: f64) -> Vec<(u64, f64)> {
    let count = d.school.map_or(0, |(_, count)| u64::from(count));
    let unit = |k| seed_unit_at(site.seed, STREAM_SCHOOL, k);
    (0..count)
        .rev()
        .map(|n| {
            // Down the rows in turn, each a golden section further along than the last.
            let down = (n as f64 + 0.7 * unit(100 + n)) / count as f64;
            let along = (unit(1) + 0.618 * n as f64).fract();
            ((down * rows) as u64, lo + (0.05 + 0.8 * along) * span)
        })
        .collect()
}

/// A school's half length and half depth: at least and at most (m).
fn half_range(design: Design) -> [[f64; 2]; 2] {
    match design {
        Design::BoardSchool => [[17.0, 9.0], [29.0, 12.0]],
        Design::WoodenSchool => [[16.0, 5.0], [36.0, 6.5]],
        _ => [[16.0, 6.5], [34.0, 8.5]],
    }
}

/// Whether `form` is a school of a city's districts.
pub fn is_school(form: FormId) -> bool {
    [
        Design::BoardSchool,
        Design::WoodenSchool,
        Design::SchoolFront,
    ]
    .iter()
    .any(|d| d.form() == form)
}

/// The yard `margin` m wide round the school `b`: asphalt and flags in most countries, sand in
/// Japan.
pub fn yard(b: &Building, margin: f64) -> crate::settlement::city::civic::Ground {
    let surface = if b.form == Design::WoodenSchool.form() {
        Surface::Sand
    } else {
        Surface::Concrete
    };
    crate::settlement::city::civic::Ground {
        verge_m: 0.0,
        ..civic_yard(b, surface, margin)
    }
}

impl GridLay<'_> {
    /// The next school takes the first block from its row on, and from its place along the row,
    /// that holds it and its yard on built ground: true if it took this one.
    pub(super) fn place_school(&mut self, b: &GridBlock) -> bool {
        let (Some((design, _)), Some(&(row, along))) = (self.d.school, self.schools.last()) else {
            return false;
        };
        let [least, most] = half_range(design);
        // Some are half as long as others.
        let longest = most[0] * (0.6 + 0.4 * self.unit(STREAM_SCHOOL, 3_000_000 + b.k));
        let half = [
            (b.size[0] / 2.0 - YARD_M).min(longest.max(least[0])),
            (b.size[1] / 2.0 - YARD_M).min(most[1]),
        ];
        // A block too shallow for the whole yard keeps a strip of it.
        let half = [half[0], half[1].max(least[1])];
        if b.row < row
            || b.centre[0] < along
            || half[0] < least[0]
            || half[1] + LEAST_YARD_M > b.size[1] / 2.0
            || !self.built_rect(b, half)
        {
            return false;
        }
        self.schools.pop();
        let draw = self.unit(STREAM_SCHOOL, 1_000 + b.k) as f32;
        let (lat, lon) = geo_to_latlon(render_to_geo(self.site.centre));
        let (height_m, material) = match design {
            // To its cupola's top: the eaves stand half as high (three storeys of four metres).
            Design::BoardSchool => (22.5 + 3.0 * draw, MATERIAL_BAKED_BRICK),
            Design::WoodenSchool => (10.8 + 1.0 * draw, MATERIAL_MUD_BRICK),
            _ => (
                if draw < 0.6 { 12.0 } else { 16.0 },
                variety::Walls::at(lat, lon).pick(self.unit(STREAM_SCHOOL, 2_000_000 + b.k)),
            ),
        };
        self.push_civic(b, design, half, height_m, material);
        true
    }
}
