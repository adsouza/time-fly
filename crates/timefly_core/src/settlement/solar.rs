//! Solar farms (Tony, 2026-12-29: "After this PR lands let's add solar farms too.").
//!
//! - **The plants** ([`plants_near`]): the outlines of today's, in two tables baked by
//!   `tools/bakers/bake_solar.py`: `solar_osm.bin` from OpenStreetMap, and `solar_sam.bin` from
//!   satellite pictures, of which only those that OpenStreetMap lacks are taken. Those of the
//!   1980s are in `solar_plants.json`, by hand from pictures of the time.
//! - **The towers** ([`towers_near`]) that the mirrors of some shine at: `solar_plants.json`.
//! - **How the rows lie** ([`Rows`]): worked out from the place alone, so that the terrain's paint
//!   (`solar_ground` in `terrain.wesl`) and the panels stood close by agree.
//!
//! Region generation files the outlines with the surveyed land ([`Cover::Solar`]), which keeps
//! trees, crops and made-up houses off them and hands them to the paint.
//!
//! [`Cover::Solar`]: crate::region::land_cover::Cover::Solar
use crate::cell_map::CellMap;
use crate::deep_time::CalendarYear;
pub use crate::region::solar_rows::{BLOCK_M, Kind, PITCHES_M, ROAD_M, Rows, in_road};
use crate::table_read::{Fault, inflated};
use serde::Deserialize;
use std::sync::LazyLock;

const MAGIC: &[u8] = b"TFSO";
const INDEX_BYTES: usize = 24;
const HEAD_BYTES: usize = 13;
/// A plant of no known date stands from this year on.
const FROM_CE: CalendarYear = CalendarYear(2012);
const E5: f64 = 1e-5;

/// A corner: latitude and longitude, in hundred-thousandths of a degree.
pub type Corner = [i32; 2];

/// A plant, or a piece of one: an outline without holes.
#[derive(Clone, Debug, PartialEq)]
pub struct Plant {
    pub kind: Kind,
    /// Which way its rows run: degrees clockwise from north, below 180.
    pub way_deg: u8,
    from: u16,
    until: u16,
    /// Whether it is one of the less exact table, over which any other goes.
    pub rough: bool,
    pub ring: Vec<Corner>,
}

impl Plant {
    fn stands(&self, year: CalendarYear) -> bool {
        let from = if self.from == 0 {
            FROM_CE
        } else {
            CalendarYear(self.from.into())
        };
        let year = year.get();
        year >= from && (self.until == 0 || year < i32::from(self.until))
    }

    /// Its south-west and north-east corners.
    fn bounds(&self) -> [Corner; 2] {
        let mut out = [[i32::MAX; 2], [i32::MIN; 2]];
        for c in &self.ring {
            for k in 0..2 {
                out[0][k] = out[0][k].min(c[k]);
                out[1][k] = out[1][k].max(c[k]);
            }
        }
        out
    }

    fn holds(&self, [y, x]: Corner) -> bool {
        let (x, y) = (i64::from(x), i64::from(y));
        let mut inside = false;
        let mut last = self.ring[self.ring.len() - 1].map(i64::from);
        for corner in &self.ring {
            let [y1, x1] = corner.map(i64::from);
            let [y0, x0] = last;
            if (y1 > y) != (y0 > y) {
                let side = (x - x1) * (y0 - y1) - (x0 - x1) * (y - y1);
                inside ^= (side < 0) == (y0 > y1);
            }
            last = [y1, x1];
        }
        inside
    }

    /// The triangles that fill its outline, as places in [`Plant::ring`].
    pub fn triangles(&self) -> Vec<[usize; 3]> {
        triangles(&self.ring)
    }
}

fn turn([y0, x0]: Corner, [y1, x1]: Corner, [y2, x2]: Corner) -> i64 {
    let d = |a: i32, b: i32| i64::from(a) - i64::from(b);
    d(x1, x0) * d(y2, y0) - d(y1, y0) * d(x2, x0)
}

/// Cuts the ears off a ring that doesn't cross itself.
fn triangles(ring: &[Corner]) -> Vec<[usize; 3]> {
    let twice: i64 = (1..ring.len().saturating_sub(1))
        .map(|k| turn(ring[0], ring[k], ring[k + 1]))
        .sum();
    let mut left: Vec<usize> = (0..ring.len()).collect();
    if twice < 0 {
        left.reverse();
    }
    let mut out = Vec::with_capacity(left.len());
    let mut at = 0;
    let mut passed = 0;
    while left.len() >= 3 {
        let n = left.len();
        let [a, b, c] = [at, at + 1, at + 2].map(|k| left[k % n]);
        let [p, q, r] = [a, b, c].map(|k| ring[k]);
        let bend = turn(p, q, r);
        let blocks = |k: usize| {
            let s = ring[k];
            ![p, q, r].contains(&s)
                && turn(p, q, s) >= 0
                && turn(q, r, s) >= 0
                && turn(r, p, s) >= 0
        };
        // Once round without an ear, the outline touches itself: cut it anyway.
        if passed < n && (bend < 0 || bend > 0 && left.iter().any(|&k| blocks(k))) {
            at = (at + 1) % n;
            passed += 1;
            continue;
        }
        if bend > 0 {
            out.push([a, b, c]);
        }
        left.remove((at + 1) % n);
        at %= left.len();
        passed = 0;
    }
    out
}

/// A baked table: its cells' bounds and where each one's frame lies.
struct Table {
    cells: Vec<([i32; 4], usize, usize)>,
    frames: &'static [u8],
}

impl Table {
    fn read(bytes: &'static [u8]) -> Result<Table, Fault> {
        let body = bytes
            .strip_prefix(MAGIC)
            .and_then(|b| b.split_first_chunk::<4>());
        let Some((count, body)) = body else {
            return Err(Fault::Header("TFSO"));
        };
        let index = u32::from_le_bytes(*count) as usize * INDEX_BYTES;
        let Some((index, frames)) = body.split_at_checked(index) else {
            return Err(Fault::Length {
                found: body.len(),
                expected: index,
            });
        };
        let word = |b: &[u8; INDEX_BYTES], k: usize| {
            i32::from_le_bytes([b[4 * k], b[4 * k + 1], b[4 * k + 2], b[4 * k + 3]])
        };
        let cells = index
            .as_chunks::<INDEX_BYTES>()
            .0
            .iter()
            .map(|b| {
                let [start, len] = [4, 5].map(|k| word(b, k) as u32 as usize);
                let bounds = [0, 1, 2, 3].map(|k| word(b, k));
                let end = start + len;
                (end <= frames.len())
                    .then_some((bounds, start, end))
                    .ok_or_else(|| Fault::rule("a cell past the table's end"))
            })
            .collect::<Result<_, _>>()?;
        Ok(Table { cells, frames })
    }

    fn near(&self, near: &Near) -> impl Iterator<Item = Plant> {
        let cells = self.cells.iter().filter(|(b, ..)| near.meets(*b));
        cells.flat_map(|&(_, start, end)| {
            inflated(&self.frames[start..end])
                .and_then(|raw| read_plants(&raw))
                .expect("the shipped solar plants")
        })
    }
}

fn read_plants(raw: &[u8]) -> Result<Vec<Plant>, Fault> {
    let cut = || Fault::rule("a plant cut short");
    let mut out = Vec::new();
    let mut rest = raw;
    while !rest.is_empty() {
        let (head, body) = rest.split_first_chunk::<HEAD_BYTES>().ok_or_else(cut)?;
        rest = body;
        let long = |k: usize| i32::from_le_bytes([head[k], head[k + 1], head[k + 2], head[k + 3]]);
        let kind = *Kind::ALL
            .get(usize::from(head[8]))
            .ok_or_else(|| Fault::rule(format!("kind {}", head[8])))?;
        let mut corner = [long(0), long(4)];
        let mut ring = vec![corner];
        for _ in 1..head[12] {
            for v in &mut corner {
                *v += step(&mut rest).ok_or_else(cut)?;
            }
            ring.push(corner);
        }
        if head[9] >= 180 || ring.len() < 3 {
            return Err(Fault::rule("a plant of no shape"));
        }
        out.push(Plant {
            kind,
            way_deg: head[9],
            from: u16::from_le_bytes([head[10], head[11]]),
            until: 0,
            rough: false,
            ring,
        });
    }
    Ok(out)
}

/// The next variable-length number, whose lowest bit is its sign.
fn step(rest: &mut &[u8]) -> Option<i32> {
    let mut value = 0u32;
    for shift in (0..32).step_by(7) {
        let (&byte, left) = rest.split_first()?;
        *rest = left;
        value |= u32::from(byte & 127) << shift;
        if byte < 128 {
            let size = (value >> 1) as i32;
            return Some(if value & 1 == 1 { -size } else { size });
        }
    }
    None
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ByHand {
    #[serde(rename = "about")]
    _about: String,
    plants: Vec<HandPlant>,
    towers: Vec<Tower>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HandPlant {
    name: String,
    kind: Kind,
    from: u16,
    /// The first year that it no longer stands, 0 if it still does.
    until: u16,
    bearing: u8,
    outline: Vec<[f64; 2]>,
}

/// The tower that a plant's mirrors shine at.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tower {
    pub name: String,
    /// Latitude and longitude (degrees).
    pub at: [f64; 2],
    /// To its top (m).
    pub height: f32,
    from: u16,
    until: u16,
}

struct Shipped {
    osm: Table,
    sam: Table,
    old: Vec<Plant>,
    towers: Vec<Tower>,
}

static SHIPPED: LazyLock<Shipped> = LazyLock::new(|| {
    const NAME: &str = "data/industry/solar_plants.json";
    let by_hand: ByHand =
        serde_json::from_str(include_str!("../../../../data/industry/solar_plants.json"))
            .unwrap_or_else(|e| panic!("{NAME}: {e}"));
    let old = by_hand.plants.into_iter().map(|p| {
        assert!(
            p.outline.len() >= 3 && p.bearing < 180 && p.from >= 1950,
            "{NAME}, {}: an outline, a way below 180° and a year",
            p.name
        );
        let corner = |c: [f64; 2]| c.map(|v| (v / E5).round() as i32);
        Plant {
            kind: p.kind,
            way_deg: p.bearing,
            from: p.from,
            until: p.until,
            rough: false,
            ring: p.outline.into_iter().map(corner).collect(),
        }
    });
    let table = |bytes| Table::read(bytes).expect("a shipped solar table");
    Shipped {
        osm: table(crate::packed::packed_bytes!("industry/solar_osm.bin")),
        sam: table(crate::packed::packed_bytes!("industry/solar_sam.bin")),
        old: old.collect(),
        towers: by_hand.towers,
    }
});

/// About a place, as far as a reach (degrees of latitude).
struct Near {
    lat: f64,
    lon: f64,
    up: f64,
    across: f64,
}

impl Near {
    fn new((lat, lon): (f64, f64), up: f64) -> Near {
        let across = up / (lat.abs() + up).min(89.).to_radians().cos();
        Near {
            lat,
            lon,
            up,
            across: across.min(180.),
        }
    }

    /// Whether a box (west, south, east, north; 1e-5 degrees) comes near.
    fn meets(&self, bounds: [i32; 4]) -> bool {
        let [west, south, east, north] = bounds.map(|v| f64::from(v) * E5);
        south <= self.lat + self.up
            && north >= self.lat - self.up
            && [-360., 0., 360.].into_iter().any(|off| {
                west <= self.lon + off + self.across && east >= self.lon + off - self.across
            })
    }
}

/// The plants that stand in `year` within `reach_deg` (degrees of latitude) of `place` (latitude
/// and longitude), and some that are further.
pub fn plants_near(place: (f64, f64), reach_deg: f64, year: CalendarYear) -> Vec<Plant> {
    let shipped = &*SHIPPED;
    let near = Near::new(place, reach_deg);
    let comes = |p: &Plant| {
        let [[south, west], [north, east]] = p.bounds();
        p.stands(year) && near.meets([west, south, east, north])
    };
    let mut out: Vec<Plant> = shipped.old.iter().filter(|p| comes(p)).cloned().collect();
    // Hardly any of today's stood before.
    if year.get() < 2000 {
        return out;
    }
    out.extend(shipped.osm.near(&near).filter(comes));
    let known = Filed::new(&out);
    let more: Vec<Plant> = shipped
        .sam
        .near(&near)
        .filter(|p| comes(p) && !known.has(p))
        .map(|p| Plant { rough: true, ..p })
        .collect();
    out.extend(more);
    out
}

/// Plants filed by the squares that they reach.
struct Filed<'a> {
    squares: CellMap<(i32, i32), Vec<&'a Plant>>,
}

/// A square's side (1e-5 degrees).
const SQUARE_E5: i32 = 2_000;
/// A plant that the better table covers this share of is left out.
const COVERED: f64 = 0.35;

impl<'a> Filed<'a> {
    fn new(plants: &'a [Plant]) -> Filed<'a> {
        let mut squares = CellMap::<_, Vec<_>>::default();
        for plant in plants {
            for square in Self::squares(plant) {
                squares.entry(square).or_default().push(plant);
            }
        }
        Filed { squares }
    }

    fn squares(plant: &Plant) -> impl Iterator<Item = (i32, i32)> + use<> {
        let [lo, hi] = plant.bounds().map(|c| c.map(|v| v.div_euclid(SQUARE_E5)));
        (lo[0]..=hi[0]).flat_map(move |y| (lo[1]..=hi[1]).map(move |x| (y, x)))
    }

    fn holds(&self, corner: Corner) -> bool {
        let square = corner.map(|v| v.div_euclid(SQUARE_E5));
        let filed = self.squares.get(&(square[0], square[1])).into_iter();
        filed.flatten().any(|known| known.holds(corner))
    }

    /// Whether they cover much of `plant`, as far as its corners and its triangles' middles tell.
    fn has(&self, plant: &Plant) -> bool {
        let middle = |f: [usize; 3]| {
            let sum = |k: usize| f.iter().map(|&c| i64::from(plant.ring[c][k])).sum::<i64>();
            [0, 1].map(|k| (sum(k) / 3) as i32)
        };
        let points = plant.ring.iter().copied();
        let points: Vec<Corner> = points
            .chain(plant.triangles().into_iter().map(middle))
            .collect();
        let held = points.iter().filter(|c| self.holds(**c)).count();
        held as f64 >= COVERED * points.len() as f64
    }
}

/// The towers that stand in `year` within `reach_deg` of `place`, as [`plants_near`].
pub fn towers_near(
    place: (f64, f64),
    reach_deg: f64,
    year: CalendarYear,
) -> impl Iterator<Item = &'static Tower> {
    let near = Near::new(place, reach_deg);
    let year = year.get();
    SHIPPED.towers.iter().filter(move |t| {
        let [y, x] = t.at.map(|v| (v / E5) as i32);
        near.meets([x, y, x, y])
            && year >= i32::from(t.from)
            && (t.until == 0 || year < i32::from(t.until))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearsBp;

    fn near(lat: f64, lon: f64, year: i32) -> Vec<Plant> {
        plants_near((lat, lon), 0.05, YearsBp::of_year(year).year())
    }

    fn at(plants: &[Plant], lat: f64, lon: f64) -> Vec<Kind> {
        let c = [lat, lon].map(|v| (v / E5) as i32);
        let there = plants.iter().filter(|p| p.holds(c));
        there.map(|p| p.kind).collect()
    }

    fn twice_area(ring: &[Corner], faces: &[[usize; 3]]) -> i64 {
        faces
            .iter()
            .map(|f| turn(ring[f[0]], ring[f[1]], ring[f[2]]).abs())
            .sum()
    }

    #[test]
    fn an_outline_is_filled_once() {
        let square = [[0, 0], [0, 10], [10, 10], [10, 0]];
        assert_eq!(twice_area(&square, &triangles(&square)), 200);
        // A U, both ways round.
        let mut bay = vec![
            [0, 0],
            [0, 30],
            [30, 30],
            [30, 20],
            [10, 20],
            [10, 10],
            [30, 10],
            [30, 0],
        ];
        for _ in 0..2 {
            let faces = triangles(&bay);
            assert_eq!(twice_area(&bay, &faces), 1_400, "{faces:?}");
            bay.reverse();
        }
        // A corner in the middle of a side is no trouble.
        let straight = [[0, 0], [0, 5], [0, 10], [10, 10], [10, 0]];
        assert_eq!(twice_area(&straight, &triangles(&straight)), 200);
    }

    #[test]
    fn every_shipped_outline_is_filled() {
        let everywhere = Near::new((0., 0.), 90.);
        for (table, least) in [(&SHIPPED.osm, 90_000), (&SHIPPED.sam, 100_000)] {
            let (mut count, mut bad) = (0, 0);
            for plant in table.near(&everywhere) {
                count += 1;
                let whole: i64 = (1..plant.ring.len() - 1)
                    .map(|k| turn(plant.ring[0], plant.ring[k], plant.ring[k + 1]))
                    .sum();
                let filled = twice_area(&plant.ring, &plant.triangles());
                bad += usize::from((filled - whole.abs()).abs() > whole.abs() / 100);
            }
            assert!(count > least, "{count}");
            assert!(bad * 1_000 < count, "{bad} of {count}");
        }
    }

    #[test]
    fn the_great_plants_of_today_are_there() {
        // Topaz in California and Bhadla in Rajasthan; the mirrors of Ivanpah, Noor III and
        // Gemasolar; the troughs of Solana and Andasol.
        for (lat, lon, kinds) in [
            (35.383, -120.068, [Kind::Fixed, Kind::Tracked]),
            (27.52, 71.93, [Kind::Fixed, Kind::Tracked]),
            (35.54, -115.4516, [Kind::Mirrors; 2]),
            (31.066, -6.87, [Kind::Mirrors; 2]),
            (37.5635, -5.3317, [Kind::Mirrors; 2]),
            (32.925, -112.97, [Kind::Troughs; 2]),
            (37.2288, -3.0513, [Kind::Troughs; 2]),
        ] {
            let there = at(&near(lat, lon, 2026), lat, lon);
            assert!(
                there.iter().any(|k| kinds.contains(k)),
                "{lat} {lon}: {there:?}"
            );
            assert_eq!(at(&near(lat, lon, 1991), lat, lon), []);
        }
    }

    #[test]
    fn the_mojaves_first_plants_stand_in_1991() {
        let daggett = near(34.866, -116.83, 1991);
        assert_eq!(at(&daggett, 34.8745, -116.834), [Kind::Mirrors]);
        assert_eq!(at(&daggett, 34.868, -116.826), [Kind::Troughs]);
        assert_eq!(
            at(&near(35.0145, -117.56, 1991), 35.012, -117.5555),
            [Kind::Troughs]
        );
        assert_eq!(near(34.866, -116.83, 1974), []);
        let names = |year| {
            let towers = towers_near((34.87, -116.83), 0.1, YearsBp::of_year(year).year());
            towers.map(|t| t.name.as_str()).collect::<Vec<_>>()
        };
        assert_eq!(names(1991), ["Solar One, Daggett"]);
        assert!(names(2026).is_empty());
    }

    #[test]
    fn a_plant_that_both_tables_have_is_taken_once() {
        for (lat, lon) in [
            (35.383, -120.068),
            (27.52, 71.93),
            (36.13, 100.56),
            (48.4, 12.0),
        ] {
            let all = near(lat, lon, 2026);
            let (rough, exact): (Vec<_>, Vec<_>) = all.into_iter().partition(|p| p.rough);
            assert!(!exact.is_empty(), "{lat} {lon}");
            let known = Filed::new(&exact);
            for plant in &rough {
                assert!(!known.has(plant), "{lat} {lon}: {:?}", plant.ring[0]);
            }
        }
    }

    #[test]
    fn broken_tables_are_refused() {
        assert!(Table::read(b"TFSX").is_err());
        assert!(Table::read(b"TFSO\x02\0\0\0").is_err());
        let mut plant = vec![0; HEAD_BYTES];
        plant[12] = 3;
        assert!(read_plants(&plant).is_err());
        plant.extend([2, 0, 0, 2]);
        assert_eq!(
            read_plants(&plant).unwrap()[0].ring,
            [[0, 0], [1, 0], [1, 1]]
        );
        plant[8] = 9;
        assert!(read_plants(&plant).is_err());
    }
}
