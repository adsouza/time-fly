//! Dated landing areas, the aircraft that use them and their schedules, the airships, the
//! balloons and the military aircraft.
//! All distances are metres.
pub mod airships;
pub mod balloons;
mod fleet;
mod schedule;
pub mod warplanes;
pub use fleet::{Airframe, Engines, Fleet, Gear, Model, Region, Tail, Tier, Wake, Wing};
pub use schedule::{DAY, DaySchedule, Flight, Relation, Stand, Turnaround};

use crate::{
    deep_time::CalendarYear,
    geo::{geo_to_render, latlon_to_geo},
    region::grid::{Field, RegionSpec},
};
use bevy_math::DVec2;
use std::{collections::HashMap, sync::OnceLock};

#[derive(serde::Deserialize)]
struct Record(i32, String, f64, Vec<[f64; 7]>, #[serde(default)] [f64; 2]);
fn catalog() -> &'static [Record] {
    static DATA: OnceLock<Vec<Record>> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(crate::packed::packed_text!("aviation/fields.json"))
            .expect("baked airfields")
    })
}
/// Half the region's width, beyond which a strip is not drawn or graded.
const REGION_HALF: f64 = 157000.;
#[derive(Clone, Debug, PartialEq)]
pub struct Strip {
    pub key: &'static str,
    /// The year shown.
    pub year: CalendarYear,
    /// The stop whose table row gave the strip's layout (1929, 1950, 1991 or 2026).
    pub layout: CalendarYear,
    pub a: DVec2,
    pub dir: DVec2,
    pub length: f64,
    pub width: f64,
    pub height: f64,
    pub surface: u8,
    pub primary: bool,
    /// Whether the strip carries scheduled traffic.
    pub active: bool,
}
/// One field in one year: its strips, its fleet and what its scheduler needs.
#[derive(Clone, Debug)]
pub struct Airport {
    pub key: &'static str,
    pub year: CalendarYear,
    pub daily: f64,
    pub tier: Tier,
    pub fleet: Fleet,
    /// Every strip the region's frame can place, including any past its edge.
    pub strips: Vec<Strip>,
    seed: u64,
    /// Indices of the active strips, primary first.
    runways: Vec<usize>,
    /// How each pair of active strips constrains the other.
    relation: Vec<Vec<Relation>>,
    /// The stand beside each active strip, for each direction of use.
    stands: Vec<[Stand; 2]>,
}
/// One table row's place in time: the years it is the row shown for its site, inclusive.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Window {
    from: CalendarYear,
    until: CalendarYear,
    site: usize,
}
#[derive(serde::Deserialize)]
struct Years {
    opened: HashMap<String, (i32, String)>,
    closed: HashMap<String, (i32, String)>,
    opened_after_1991: HashMap<String, (i32, String)>,
}
/// The stops the field table describes, oldest first.
const STOPS: [i32; 4] = [1929, 1950, 1991, 2026];
/// The year each stop's rows give way to the next stop's at a site that has both: the
/// midpoint, the later stop on a tie. A site with no 1950 row hands its 1929 rows straight to
/// its 1991 rows at the 1929–1991 midpoint, 1960.
const HANDOVER: [CalendarYear; 3] = [CalendarYear(1940), CalendarYear(1971), CalendarYear(2009)];
const HANDOVER_1929_1991: CalendarYear = CalendarYear(1960);
/// Within this distance (degrees of latitude, about 5 km) a 1929 field and a later one are
/// the same site, the later one its successor.
const SAME_SITE: f64 = 0.045;
fn centre(rows: &[[f64; 7]]) -> (f64, f64) {
    let r = rows[0];
    ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.)
}
/// Each row's window, in catalog order. Rows of one site hand over at [`HANDOVER`]; a site's
/// first row starts at its opening year where one is recorded and its last ends at its
/// closing, else at the handover. At the 1929, 1991 and 2026 stops the rows shown are exactly
/// that stop's rows; at 1950, a site's 1950 rows where it has them (the table lists only the
/// fields whose 1950 layout differs from the next stop's), else the rows of its stops either
/// side.
fn windows() -> &'static [Window] {
    static DATA: OnceLock<Vec<Window>> = OnceLock::new();
    DATA.get_or_init(|| {
        let years: Years =
            serde_json::from_str(include_str!("../../../../data/aviation/years.json"))
                .expect("airport years");
        let openings: HashMap<String, (i32, String)> =
            serde_json::from_str(include_str!("../../../../data/aviation/openings.json"))
                .expect("airport openings");
        let rows = catalog();
        // Sites: one per key, and each 1929 field joins the nearest later site within reach.
        let mut keys: HashMap<&str, usize> = HashMap::new();
        let mut site = vec![usize::MAX; rows.len()];
        for (i, r) in rows.iter().enumerate().filter(|(_, r)| r.0 != 1929) {
            let n = keys.len();
            site[i] = *keys.entry(r.1.as_str()).or_insert(n);
        }
        for (i, r) in rows.iter().enumerate().filter(|(_, r)| r.0 == 1929) {
            let (lat, lon) = centre(&r.3);
            let near = rows
                .iter()
                .enumerate()
                .filter(|(_, q)| q.0 != 1929)
                .map(|(j, q)| {
                    let (a, b) = centre(&q.3);
                    ((a - lat).hypot((b - lon) * lat.to_radians().cos()), j)
                })
                .filter(|&(d, _)| d < SAME_SITE)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            site[i] = match near {
                Some((_, j)) => site[j],
                None => {
                    let n = keys.len();
                    *keys.entry(r.1.as_str()).or_insert(n)
                }
            };
        }
        let mut stops = vec![[false; 4]; keys.len()];
        for (i, r) in rows.iter().enumerate() {
            stops[site[i]][STOPS.iter().position(|&s| s == r.0).expect("a stop")] = true;
        }
        let year = |table: &HashMap<String, (i32, String)>, key: &str| {
            table.get(key).map(|v| CalendarYear(v.0))
        };
        rows.iter()
            .enumerate()
            .map(|(i, r)| {
                let [y1929, y1950, y1991, y2026] = stops[site[i]];
                let key = r.1.as_str();
                let opened = || year(&years.opened, key).or(year(&openings, key));
                let (from, until) = match r.0 {
                    1929 => (
                        FIRST_AIRLINES,
                        if y1950 {
                            HANDOVER[0] - 1
                        } else if y1991 || y2026 {
                            HANDOVER_1929_1991 - 1
                        } else {
                            year(&years.closed, key)
                                .unwrap_or(HANDOVER_1929_1991 - 1)
                                .min(CalendarYear(1990))
                        },
                    ),
                    1950 => (
                        if y1929 {
                            HANDOVER[0]
                        } else {
                            opened().map_or(HANDOVER[0], |y| {
                                y.clamp(CalendarYear(1930), CalendarYear(1950))
                            })
                        },
                        match year(&years.closed, key) {
                            Some(y) if !y1991 => y.clamp(CalendarYear(1950), CalendarYear(1990)),
                            _ => HANDOVER[1] - 1,
                        },
                    ),
                    1991 => (
                        if y1950 {
                            HANDOVER[1]
                        } else if y1929 {
                            HANDOVER_1929_1991
                        } else {
                            opened().map_or(HANDOVER_1929_1991, |y| {
                                y.clamp(CalendarYear(1930), CalendarYear(1991))
                            })
                        },
                        if y2026 {
                            HANDOVER[2] - 1
                        } else {
                            year(&years.closed, key).map_or(HANDOVER[2] - 1, |y| {
                                y.clamp(CalendarYear(1991), CalendarYear(2025))
                            })
                        },
                    ),
                    _ => (
                        if y1929 || y1950 || y1991 {
                            HANDOVER[2]
                        } else {
                            year(&years.opened_after_1991, key).map_or(HANDOVER[2], |y| {
                                y.clamp(CalendarYear(1992), CalendarYear(2026))
                            })
                        },
                        CalendarYear(i32::MAX),
                    ),
                };
                Window {
                    from,
                    until,
                    site: site[i],
                }
            })
            .collect()
    })
}
/// World airline departures in millions (World Bank IS.AIR.DPRT, 1970 to 2019; earlier, and
/// the trend on to the present, estimates), the yardstick for traffic between a site's stops.
const TRAFFIC: [(i32, f64); 19] = [
    (1929, 0.35),
    (1938, 1.0),
    (1946, 2.0),
    (1950, 3.0),
    (1955, 4.6),
    (1960, 6.2),
    (1965, 8.0),
    (1970, 9.45),
    (1975, 9.24),
    (1980, 10.7),
    (1985, 11.9),
    (1991, 14.36),
    (1995, 18.0),
    (2000, 22.0),
    (2005, 24.2),
    (2010, 29.6),
    (2015, 33.4),
    (2019, 39.2),
    (2026, 40.5),
];
/// The pandemic's slump against that trend (20.5 million departures in 2020, then a
/// recovery estimated from airline counts).
const SLUMP: [(i32, f64); 5] = [
    (2020, 0.52),
    (2021, 0.62),
    (2022, 0.78),
    (2023, 0.89),
    (2024, 0.95),
];
/// No airline flew before 1919.
const FIRST_AIRLINES: CalendarYear = CalendarYear(1919);
fn traffic(year: CalendarYear) -> f64 {
    let i = TRAFFIC.partition_point(|t| CalendarYear(t.0) < year);
    if i == 0 {
        return TRAFFIC[0].1;
    }
    let Some(&(y1, v1)) = TRAFFIC.get(i) else {
        return TRAFFIC[TRAFFIC.len() - 1].1;
    };
    let (y0, v0) = TRAFFIC[i - 1];
    v0 + (v1 - v0) * f64::from(year.get() - y0) / f64::from(y1 - y0)
}
/// Movements per day at row `i` in `year`, inside its window. Between two stops of its site
/// the rate moves geometrically from one stop's to the other's (a row's part of its stop's
/// rows) as world traffic grows; beyond the site's stops it follows world traffic. 1929 fields
/// keep their 1929 rate: the bigger airports that replaced them carry the growth.
fn daily_in(i: usize, year: CalendarYear) -> f64 {
    let rows = catalog();
    let w = windows();
    let own = &rows[i];
    let own_year = CalendarYear(own.0);
    if year == own_year {
        return own.2;
    }
    let site = w[i].site;
    let total = |stop: i32| -> Option<f64> {
        let rates: Vec<f64> = (0..rows.len())
            .filter(|&j| w[j].site == site && rows[j].0 == stop)
            .map(|j| rows[j].2)
            .collect();
        (!rates.is_empty()).then(|| rates.iter().sum())
    };
    // The site's nearest stop on the year's side of the row.
    let mut later = STOPS.iter().copied().filter(|&s| s > own.0);
    let mut earlier = STOPS.iter().copied().filter(|&s| s < own.0).rev();
    let other = if year > own_year {
        later.find_map(|s| total(s).map(|d| (s, d)))
    } else {
        earlier.find_map(|s| total(s).map(|d| (s, d)))
    };
    let slump = SLUMP
        .iter()
        .find(|s| CalendarYear(s.0) == year)
        .map_or(1., |s| s.1);
    slump
        * match other {
            Some((stop, there)) if own.2 > 0. && there > 0. => {
                let part = own.2 / total(own.0).unwrap_or(own.2);
                let f = (traffic(year) / traffic(own_year)).ln()
                    / (traffic(CalendarYear(stop)) / traffic(own_year)).ln();
                own.2 * (there * part / own.2).powf(f)
            }
            _ if own.0 == 1929 && year > CalendarYear(1929) => own.2,
            _ => own.2 * traffic(year) / traffic(own_year),
        }
}
pub fn airports(spec: &RegionSpec) -> Vec<Airport> {
    let year = spec.snapshot.year();
    let basis = spec.frame().basis();
    let center_lat = crate::geo::geo_to_latlon(crate::geo::render_to_geo(spec.center)).0;
    let mut out = vec![];
    for (index, (Record(date, key, _, rows, mix), window)) in
        catalog().iter().zip(windows()).enumerate()
    {
        if !(window.from..=window.until).contains(&year) || (rows[0][0] - center_lat).abs() > 2.4 {
            continue;
        }
        let first = geo_to_render(latlon_to_geo(rows[0][0], rows[0][1]));
        if first.0.distance_squared(spec.center.0) > 0.0016 {
            continue;
        }
        let point = |x, y| {
            basis
                .dir_to_local(geo_to_render(latlon_to_geo(x, y)))
                .map(|(x, z)| DVec2::new(x, z))
        };
        // Kansai's northwestern strip opened with its second reclaimed island in 2007.
        // Filter before assigning the primary strip and scheduling or grading either runway.
        let rows_in_era = rows
            .iter()
            .filter(|r| key != "RJBB" || year >= CalendarYear(2007) || r[1].min(r[3]) > 135.215);
        let active = rows_in_era
            .clone()
            .take_while(|r| {
                (r[0] - r[2]).hypot((r[1] - r[3]) * r[0].to_radians().cos()) * 111195. > 1800.
            })
            .count()
            .max(1);
        let mut strips = vec![];
        for (i, &[lat, lon, endlat, endlon, width, height, surface]) in rows_in_era.enumerate() {
            let (Some(a), Some(b)) = (point(lat, lon), point(endlat, endlon)) else {
                continue;
            };
            let length = a.distance(b);
            if length < 400. {
                continue;
            }
            strips.push(Strip {
                key,
                year,
                layout: CalendarYear(*date),
                a,
                dir: (b - a) / length,
                length,
                width,
                height,
                surface: surface as u8,
                primary: i == 0,
                active: i < active,
            });
        }
        if !strips.iter().any(Strip::inside) {
            continue;
        }
        let seed = key
            .bytes()
            .fold(u64::from(spec.seed) ^ (year.get() as u64) << 32, |v, b| {
                (v ^ u64::from(b)).wrapping_mul(0x100000001b3)
            });
        let longest = strips
            .iter()
            .filter(|s| s.active)
            .map(|s| s.length)
            .fold(0., f64::max);
        let surface = rows[0][6] as u8;
        let daily = daily_in(index, year);
        let tier = fleet::tier(year, daily, longest, surface);
        let region = fleet::region(key, rows[0][0], rows[0][1], year);
        out.push(Airport::new(
            key,
            year,
            daily,
            tier,
            Fleet::of(key, year, region, tier, *mix),
            strips,
            seed,
        ));
    }
    out
}
/// The strips inside the region, for grading and clearances.
pub fn strips(spec: &RegionSpec) -> Vec<Strip> {
    airports(spec)
        .into_iter()
        .flat_map(|a| a.strips)
        .filter(Strip::inside)
        .collect()
}
/// How far (m) a trunk or hub airport's grounds reach past its strips' clearances: across the
/// strips, and beyond their ends. That is its fenced land (taxiways, aprons, terminals, approach
/// lights), where no village stands and no crop grows. Lattice hamlets with their fields stood
/// between Karachi's runways in 1991 and today (bug shots, 2026-12-14).
pub const GROUNDS_ACROSS_M: f64 = 1_000.;
pub const GROUNDS_ALONG_M: f64 = 300.;
/// A trunk or hub airport's grounds, region-local: a rectangle round its strips along the first
/// strip's heading ([`grounds`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grounds {
    pub centre: DVec2,
    /// Its unit heading: its first strip's, or east for a grass-era field ([`fields`]).
    pub axis: DVec2,
    /// Half its length along `axis` and its width across it.
    pub half: DVec2,
}
impl Grounds {
    /// Whether region-local `p` lies on the grounds or within `margin` (m) of them.
    pub fn contains(&self, p: DVec2, margin: f64) -> bool {
        let d = p - self.centre;
        d.dot(self.axis).abs() <= self.half.x + margin
            && d.dot(self.axis.perp()).abs() <= self.half.y + margin
    }
}
/// The grounds of the region's trunk and hub airports at its age: each airport's land strips'
/// clearances, bounded along its first strip and widened by [`GROUNDS_ALONG_M`] and
/// [`GROUNDS_ACROSS_M`]. Smaller fields keep only their strips' clearances.
pub fn grounds(spec: &RegionSpec) -> Vec<Grounds> {
    airports(spec)
        .into_iter()
        .filter(|a| matches!(a.tier, Tier::Trunk | Tier::Hub))
        .filter_map(|a| {
            let land: Vec<&Strip> = a.strips.iter().filter(|s| s.surface != 2).collect();
            let reach = DVec2::new(GROUNDS_ALONG_M, GROUNDS_ACROSS_M);
            around(&land, land.first()?.dir, Strip::clearance, reach)
        })
        .collect()
}
/// The mown fields of the region's grass-era airports at its age: a 1929 or 1950 layout with two
/// or more land strips was one cleared field round them, out to the strips' edges, square to the
/// compass as the section-line fields were. Midway's square mile had no houses between its four
/// strips and ran with the streets, not along its diagonal first strip (1950 renders,
/// 2026-12-17).
pub fn fields(spec: &RegionSpec) -> Vec<Grounds> {
    airports(spec)
        .into_iter()
        .filter_map(|a| {
            let land: Vec<&Strip> = a
                .strips
                .iter()
                .filter(|s| s.surface != 2 && s.layout.get() < 1991)
                .collect();
            if land.len() < 2 {
                return None;
            }
            around(&land, DVec2::X, |s| s.width / 2., DVec2::ZERO)
        })
        .collect()
}
/// The rectangle along unit `axis` round every one of `land`'s strips' ends `across(strip)` either
/// side of its centre line, grown by `reach` (along, across).
fn around(
    land: &[&Strip],
    axis: DVec2,
    across: impl Fn(&Strip) -> f64,
    reach: DVec2,
) -> Option<Grounds> {
    let origin = land.first()?.a;
    let mut lo = DVec2::splat(f64::INFINITY);
    let mut hi = DVec2::splat(f64::NEG_INFINITY);
    for s in land {
        for along in [0., s.length] {
            for side in [-1., 1.] {
                let d = s.point(along, side * across(s)) - origin;
                let q = DVec2::new(d.dot(axis), d.dot(axis.perp()));
                lo = lo.min(q);
                hi = hi.max(q);
            }
        }
    }
    let (lo, hi) = (lo - reach, hi + reach);
    let mid = 0.5 * (lo + hi);
    Some(Grounds {
        centre: origin + axis * mid.x + axis.perp() * mid.y,
        axis,
        half: 0.5 * (hi - lo),
    })
}
impl Strip {
    /// Whether the strip lies inside the region, where it is drawn and graded.
    pub fn inside(&self) -> bool {
        self.a.abs().max_element() <= REGION_HALF
    }
    pub fn point(&self, x: f64, z: f64) -> DVec2 {
        self.a + self.dir * x + self.dir.perp() * z
    }
    pub fn distance(&self, p: DVec2) -> f64 {
        p.distance(self.a + self.dir * (p - self.a).dot(self.dir).clamp(0., self.length))
    }
    pub fn reserve(&self, p: DVec2) -> bool {
        self.surface != 2 && self.distance(p) < self.clearance()
    }
    /// Whether the strip is Heathrow's in a layout from the 1991 table on: two parallel strips
    /// round the central area, whose taxiways, terminals and stands are drawn in the northern
    /// strip's frame ([`heathrow_blocks`]). The 1950 star of six runways, before the central
    /// area opened in 1955, is drawn as a plain field.
    pub fn heathrow_central(&self) -> bool {
        self.key == "EGLL" && self.layout.get() >= 1991
    }
    /// The half-width (m) of the ground the strip reserves round its centre line.
    pub fn clearance(&self) -> f64 {
        if self.heathrow_central() {
            800.
        } else {
            self.width.max(175.)
        }
    }
}
/// Grade one strip into `f`, the field CPU collision and GPU terrain both read; the works grade
/// ([`crate::works::grade`]) calls it for each strip of the region in turn. Rivers and open water
/// are kept, except under the two dated harbour runways. Water strips are not graded.
pub(crate) fn grade_strip(f: &mut Field, r: &Strip) {
    if r.surface == 2 {
        return;
    }
    let n = f.res() as usize;
    let step = f.size_m / (n - 1) as f64;
    let end = r.point(r.length, 0.);
    let size = f.size_m;
    let idx = |v: f64| ((v + size / 2.) / step).clamp(0., (n - 1) as f64) as usize;
    let extra = r.clearance() - 175.;
    let lo = r.a.min(end) - DVec2::splat(900. + extra);
    let hi = r.a.max(end) + DVec2::splat(900. + extra);
    for row in idx(lo.y)..=idx(hi.y) {
        for col in idx(lo.x)..=idx(hi.x) {
            let i = row * n + col;
            let (x, z) = f.local_of(row as u32, col as u32);
            let d = (r.distance(DVec2::new(x, z)) - extra).max(0.);
            if d > 850. || f.is_river(i) {
                continue;
            }
            // The historic Kai Tak runway projected into Kowloon Bay.
            // The region DEM cannot resolve the water on both sides of
            // its narrow embankment. Keep a graded strip plus a shoulder
            // of one texel, then restore the harbour along its outer end.
            if r.key == "KAI" && r.layout == CalendarYear(1991) {
                let local = DVec2::new(x, z) - r.a;
                let along = local.dot(r.dir);
                let across = local.dot(r.dir.perp());
                let outer = if across > 0. { 835. } else { 690. };
                if along > 800. && d > 360. && d < outer {
                    f.elevation_m_mut()[i] = -6.;
                    f.water_level_m_mut()[i] = 0.;
                    f.ecology_mut()[i][3] = 0;
                    f.landuse_mut()[i] = [0; 4];
                    f.surface_mut()[i][3] |= crate::region::grid::SURFACE_SHORE;
                    continue;
                }
            }
            let h = f.elevation_m()[i];
            let wet = h <= f.water_level_m()[i];
            if wet && (!matches!(r.key, "VHHH" | "KAI") || d > 360.) {
                continue;
            }
            let w = ((850. - d) / 320.).min(1.) as f32;
            f.elevation_m_mut()[i] = h + (r.height as f32 - h) * w;
            if d < 530. {
                f.ecology_mut()[i][3] = 0;
            }
            if d < 220. {
                f.landuse_mut()[i] = [0, 0, 0, 255];
            }
        }
    }
}
/// Heathrow's terminals and satellites in `year`, as simplified footprints in its northern
/// strip's frame: (x, z, length, width) in metres. Terminal 4 opened in 1986; Terminal 5 and
/// its satellites in 2008.
pub fn heathrow_blocks(year: CalendarYear) -> impl Iterator<Item = (f32, f32, f32, f32)> {
    let central = [
        (1960., 745., 115., 390.),
        (2320., 670., 165., 320.),
        (2630., 660., 70., 410.),
    ];
    let later = [
        (560., 735., 150., 640.),
        (865., 745., 60., 570.),
        (1370., 745., 55., 460.),
    ];
    central
        .into_iter()
        // Terminal 4 opened in 1986; Terminal 5 and its satellites from 2008.
        .chain(
            [(2760., 1760., 285., 90.)]
                .into_iter()
                .filter(move |_| year >= CalendarYear(1986)),
        )
        .chain(
            later
                .into_iter()
                .filter(move |_| year >= CalendarYear(2008)),
        )
}

#[cfg(test)]
mod tests {
    #[test]
    fn heathrow_gains_terminal_4_and_terminal_5() {
        assert_eq!(heathrow_blocks(CalendarYear(1985)).count(), 3);
        assert_eq!(heathrow_blocks(CalendarYear(1991)).count(), 4);
        assert_eq!(heathrow_blocks(CalendarYear(2026)).count(), 7);
    }

    use super::*;
    use crate::deep_time::YearsBp;
    use crate::region::grid::RegionGrid;
    fn spec(year: i32, lat: f64, lon: f64) -> RegionSpec {
        RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp((2026 - year) as f64),
            7,
        )
    }
    fn local(year: i32, lat: f64, lon: f64) -> Vec<Strip> {
        strips(&spec(year, lat, lon))
    }
    fn field(year: i32, lat: f64, lon: f64, key: &str) -> Airport {
        airports(&spec(year, lat, lon))
            .into_iter()
            .find(|a| a.key == key)
            .unwrap_or_else(|| panic!("{key}"))
    }
    #[test]
    fn kansai_uses_its_first_runway_until_the_second_island_opens() {
        for (year, count) in [(1994, 1), (2006, 1), (2007, 2), (2026, 2)] {
            let a = field(year, 34.435, 135.238, "RJBB");
            assert_eq!(a.strips.len(), count, "{year}");
            assert!(a.strips[0].primary);
            assert!(a.strips.iter().all(|s| s.active));
            if count == 1 {
                assert!((a.strips[0].length - 3500.).abs() < 100.);
            }
        }
    }

    #[test]
    fn eras() {
        assert!(local(1776, 51., 0.).is_empty());
        for (year, yes, no) in [
            (1929, "CROYDON", "EGLL"),
            (1991, "EGLL", "CROYDON"),
            (2026, "EGLL", "CROYDON"),
        ] {
            let s = local(year, 51.47, -0.46);
            assert!(s.iter().any(|r| r.key == yes));
            assert!(s.iter().all(|r| r.key != no));
        }
        for (year, key) in [(1929, "KAI"), (1991, "KAI"), (2026, "VHHH")] {
            assert!(local(year, 22.3, 114.).iter().any(|r| r.key == key));
        }
    }
    fn types(a: &Airport, days: std::ops::Range<i64>) -> Vec<Model> {
        days.flat_map(|d| a.schedule(d).turnarounds)
            .map(|t| t.model)
            .collect()
    }
    #[test]
    fn us_airmail_network() {
        for (lat, lon, key, landings) in [
            (41.786, -87.752, "CHICAGO-MUNICIPAL", 45340.),
            (40.702, -74.167, "NEWARK", 28000.),
            (37.73, -122.219, "OAKLAND", 85000.),
        ] {
            let a = field(1929, lat, lon, key);
            assert!((a.daily * 365. - 2. * landings).abs() < 0.01);
            let year: u32 = (0..365).map(|d| a.schedule(d).movements()).sum();
            assert!(
                (f64::from(year) / (2. * landings) - 1.).abs() < 0.01,
                "{key} {year}"
            );
        }
        let ford = types(&field(1929, 42.30, -83.22, "FORD-DEARBORN"), 0..20);
        assert!(!ford.is_empty() && ford.iter().all(|&m| m == Model::FordTrimotor));
        let chicago = types(&field(1929, 41.786, -87.752, "CHICAGO-MUNICIPAL"), 0..2);
        assert!(chicago.contains(&Model::Boeing40) && chicago.contains(&Model::FordTrimotor));
        let crissy = types(&field(1929, 37.80, -122.46, "CRISSY"), 0..40);
        assert!(crissy.contains(&Model::RyanM1) && crissy.contains(&Model::Boeing40));
        assert_eq!(field(1929, 41.64, -91.55, "IOWA-CITY").daily, 4.);
        assert!(
            local(1929, 41.86, -87.84)
                .iter()
                .all(|r| !matches!(r.key, "MAYWOOD" | "KORD"))
        );
        assert!(
            local(1929, 40.7, -74.)
                .iter()
                .all(|r| !matches!(r.key, "KLGA" | "KJFK"))
        );
    }
    #[test]
    fn replay_does_not_depend_on_what_was_asked_before() {
        let a = field(2026, 51.47, -0.46, "EGLL");
        let days = [a.schedule(-1), a.schedule(0), a.schedule(1)];
        let refs: Vec<_> = days.iter().collect();
        let at = |t| {
            a.flights(&refs, t)
                .into_iter()
                .map(|f| (f.slot, f.position))
                .collect::<Vec<_>>()
        };
        let expected = at(401.);
        assert!(!expected.is_empty());
        let _ = at(75000.);
        assert_eq!(expected, at(401.));
        assert_eq!(a.schedule(0), days[1]);
        // The same field seen from a neighbouring region keeps its events.
        let b = field(2026, 51.2, -0.1, "EGLL");
        let ids = |s: DaySchedule| {
            s.turnarounds
                .iter()
                .map(|t| (t.id, t.model))
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(a.schedule(3)), ids(b.schedule(3)));
    }
    #[test]
    fn turnarounds_land_park_and_leave_continuously() {
        for (year, lat, lon, key) in [
            (2026, 51.47, -0.46, "EGLL"),
            (1991, 22.31, 114.2, "KAI"),
            (1929, 51.356, -0.13, "CROYDON"),
        ] {
            let a = field(year, lat, lon, key);
            let day = a.schedule(0);
            for t in day.turnarounds.iter().take(40) {
                let s = &a.strips[t.strip];
                let mut last = a.pose(t, t.land - 60.).unwrap().position;
                let mut now = t.land - 60.;
                while now < t.depart + 60. {
                    now += 0.25;
                    let p = a.pose(t, now).unwrap();
                    let step = p.position.distance(last);
                    assert!(step < 0.25 * 90., "{key} jumped {step} at {now}");
                    last = p.position;
                }
                let touch = a.pose(t, t.land).unwrap();
                assert_eq!(touch.position.y, s.height);
                // Touchdown is near the threshold the day's flow uses.
                let threshold = if t.reversed {
                    s.point(s.length, 0.)
                } else {
                    s.a
                };
                assert!(
                    DVec2::new(touch.position.x, touch.position.z).distance(threshold)
                        < s.length * 0.2
                );
                assert!(a.pose(t, t.depart + 600.).is_none());
            }
        }
    }
    fn overlaps(a: (f64, f64), b: (f64, f64)) -> bool {
        a.0 < b.1 && b.0 < a.1
    }
    /// No two movements share a runway, an intersection or a close-parallel lane.
    fn assert_separated(a: &Airport, day: &DaySchedule) {
        let pos = |strip| a.runways().iter().position(|&s| s == strip).unwrap();
        for (i, x) in day.turnarounds.iter().enumerate() {
            for y in &day.turnarounds[i + 1..] {
                let (r, q) = (pos(x.strip), pos(y.strip));
                for (k, xi) in a.occupancy(x).iter().enumerate() {
                    for (l, yi) in a.occupancy(y).iter().enumerate() {
                        let clash = match a.relation(r, q) {
                            Relation::All => true,
                            Relation::SameKind => k == l,
                            Relation::Independent => false,
                            Relation::Crossing { .. } => {
                                let w = a.crossing_window(x, k == 0, q);
                                let v = a.crossing_window(y, l == 0, r);
                                if let (Some(w), Some(v)) = (w, v) {
                                    assert!(!overlaps(w, v), "{} crossing {r} {q}", a.key);
                                }
                                false
                            }
                        };
                        assert!(!(clash && overlaps(*xi, *yi)), "{} {r} {q}", a.key);
                    }
                }
            }
        }
    }
    #[test]
    fn crossing_and_parallel_runways_keep_aircraft_apart() {
        let sfo = field(2026, 37.62, -122.38, "KSFO");
        let n = sfo.runways().len();
        let relations: Vec<_> = (0..n)
            .flat_map(|i| (0..n).filter(move |&j| j != i).map(move |j| (i, j)))
            .map(|(i, j)| sfo.relation(i, j))
            .collect();
        assert!(
            relations
                .iter()
                .any(|r| matches!(r, Relation::Crossing { .. })),
            "SFO's runways cross"
        );
        assert!(
            relations.contains(&Relation::SameKind),
            "SFO's 28L/28R are close"
        );
        let heathrow = field(2026, 51.47, -0.46, "EGLL");
        assert_eq!(heathrow.relation(0, 1), Relation::Independent);
        for (year, lat, lon, key) in [
            (2026, 37.62, -122.38, "KSFO"),
            (2026, 42.36, -71.01, "KBOS"),
            (2026, 41.98, -87.9, "KORD"),
            (1991, 41.98, -87.9, "KORD"),
            (2026, 52.31, 4.76, "EHAM"),
            (2026, 51.47, -0.46, "EGLL"),
            (2026, 36.08, -115.15, "KLAS"),
        ] {
            let a = field(year, lat, lon, key);
            for d in 0..3 {
                let day = a.schedule(d);
                assert_separated(&a, &day);
                assert!(day.movements() > 0, "{key}");
            }
        }
    }
    #[test]
    fn the_whole_field_turns_with_the_wind() {
        let a = field(2026, 51.47, -0.46, "EGLL");
        let mut seen = [false; 2];
        for d in 0..20 {
            let day = a.schedule(d);
            let flow = a.flow_reversed(d);
            seen[usize::from(flow)] = true;
            assert!(day.turnarounds.iter().all(|t| t.reversed == flow));
        }
        assert_eq!(seen, [true, true]);
    }
    #[test]
    fn heathrow_full_years_match_the_counts() {
        for (year, count) in [(1991, 362032.), (2026, 477894.)] {
            let a = field(year, 51.47, -0.46, "EGLL");
            let mut total = 0;
            let mut concorde = 0;
            for d in 0..365 {
                let day = a.schedule(d);
                assert_eq!(day.shortfall, 0, "{year} day {d}");
                assert!(day.suppressed.is_empty());
                total += day.movements();
                concorde += day
                    .turnarounds
                    .iter()
                    .filter(|t| t.model == Model::Concorde)
                    .count();
            }
            assert!(
                (f64::from(total) - count).abs() <= (count * 0.01).max(1.),
                "{year} {total}"
            );
            // About six Concorde movements a day in 1991, none today.
            let per_day = 2. * concorde as f64 / 365.;
            assert_eq!(per_day > 0., year == 1991);
            assert!(per_day < 10., "{per_day}");
        }
    }
    #[test]
    fn fleets_follow_service_windows_and_runways_worldwide() {
        let mut requested = 0;
        let mut dropped = 0;
        let mut short = vec![];
        for Record(year, key, _, rows, _) in catalog() {
            let a = field(*year, rows[0][0], rows[0][1], key);
            let day = a.schedule(0);
            for t in &day.turnarounds {
                let s = &a.strips[t.strip];
                assert!(
                    t.model.in_service(CalendarYear(*year)),
                    "{key} {:?}",
                    t.model
                );
                assert!(t.model.fits(s.length, s.surface), "{key} {:?}", t.model);
            }
            requested += day.requested;
            dropped += day.suppressed.values().sum::<u32>() + day.untyped;
            if day.shortfall > 0 {
                short.push((key.as_str(), day.shortfall));
            }
        }
        // About 1% (4,004 of 388,366 on day 0): types drawn at fields whose
        // runways are too short for them. They are dropped and counted, not swapped.
        assert!(
            f64::from(dropped) < 0.015 * f64::from(requested),
            "{dropped} of {requested}"
        );
        assert!(short.len() < 10, "{short:?}");
        for key in ["EGLL", "KAI", "VHHH", "CROYDON", "KORD"] {
            assert!(short.iter().all(|s| s.0 != key), "{key}");
        }
    }
    #[test]
    fn representative_fleets() {
        let at = |year, lat, lon, key| types(&field(year, lat, lon, key), 0..3);
        let croydon = at(1929, 51.356, -0.13, "CROYDON");
        assert!(croydon.contains(&Model::HandleyPageW10));
        let dinner = at(1929, 25.72, -80.23, "DINNER");
        assert!(dinner.iter().all(|&m| m == Model::SikorskyS38));
        let kai = at(1991, 22.31, 114.2, "KAI");
        assert!(kai.contains(&Model::B747));
        let heathrow = at(2026, 51.47, -0.46, "EGLL");
        for m in [Model::A320neo, Model::B777, Model::A350, Model::A380] {
            assert!(heathrow.contains(&m), "{m:?}");
        }
        let moscow = at(1991, 55.97, 37.41, "UUEE");
        assert!(moscow.contains(&Model::Tu154) && !moscow.contains(&Model::B727));
        let a = field(2026, 51.47, -0.46, "EGLL");
        let wide = a.parked(3, true).unwrap();
        assert!(wide.airframe().wake >= Wake::Heavy);
    }
    #[test]
    fn ground_is_graded_only_in_the_active_era() {
        use crate::region::grid::Field;
        for (age, expected) in [(0., 25.), (250., 38.)] {
            let field = || Field::dry(65, 16384., vec![38.; 65 * 65], vec![[0; 4]; 65 * 65]);
            let mut g = RegionGrid {
                spec: RegionSpec::new(
                    geo_to_render(latlon_to_geo(51.4775, -0.46)),
                    YearsBp(age),
                    7,
                ),
                inner: field(),
                apron: field(),
                boulders: vec![],
            };
            crate::works::grade(&mut g, &crate::works::texel_wet);
            assert_eq!(g.inner.elevation_m()[32 * 65 + 32], expected);
            assert_eq!(g.inner.elevation_m()[0], 38.);
        }
    }
    #[test]
    fn historical_coverage() {
        let sites: std::collections::HashSet<_> = catalog()
            .iter()
            .filter(|r| r.0 == 1991)
            .map(|r| r.1.as_str())
            .collect();
        assert!(sites.len() >= 1500);
        for (lat, lon, key, movements) in [
            (41.97, -87.91, "KORD", 658000.),
            (22.31, 114.2, "KAI", 109718.),
        ] {
            let daily = field(1991, lat, lon, key).daily;
            assert!((daily * 365. - movements).abs() < 1.);
        }
        for key in [
            "KAI",
            "TEGEL",
            "WSSS",
            "STAPLETON",
            "RIEM",
            "EGLC",
            "EGLL",
            "RJTT",
            "SBGL",
            "FAOR",
            "YSSY",
            "KJFK",
        ] {
            assert!(sites.contains(key), "{key}");
        }
        for key in ["VHHH", "KDEN", "WSAP", "EDDM", "RJGG", "LTFM"] {
            assert!(!sites.contains(key), "{key}");
        }
    }
    #[test]
    fn kai_tak_harbour_flanks_the_1991_runway() {
        use crate::region::grid::Field;
        let field = || Field::dry(129, 16384., vec![16.; 129 * 129], vec![[0; 4]; 129 * 129]);
        let mut g = RegionGrid {
            spec: RegionSpec::new(
                geo_to_render(latlon_to_geo(22.31355, 114.2055)),
                YearsBp(35.),
                7,
            ),
            inner: field(),
            apron: field(),
            boulders: vec![],
        };
        crate::works::grade(&mut g, &crate::works::texel_wet);
        let r = strips(&g.spec)
            .into_iter()
            .find(|r| r.key == "KAI")
            .unwrap();
        for offset in [-520., 0., 520.] {
            let p = r.point(1600., offset);
            let index = |x: f64| (64. + x / 128.).round() as usize;
            let i = index(p.y) * 129 + index(p.x);
            assert_eq!(
                g.inner.elevation_m()[i] > g.inner.water_level_m()[i],
                offset == 0.
            );
        }
    }
    /// A strip on made land opened after the land was: Haneda's 1997 runway stands on fill made
    /// by 2000, so its 1991 row holds the 1988 one, and East Boston's 1923 airfield has its own
    /// fill.
    #[test]
    fn no_strip_lies_on_land_not_yet_made() {
        use crate::hydrology::made_land::{shipped, unmade_m};
        for Record(year, key, _, strips, _) in catalog() {
            for [lat0, lon0, lat1, lon1, ..] in strips {
                for k in 0..=20 {
                    let t = f64::from(k) / 20.;
                    let (lat, lon) = (lat0 + (lat1 - lat0) * t, lon0 + (lon1 - lon0) * t);
                    let inside = unmade_m(shipped(), lat, lon, CalendarYear(*year));
                    assert_eq!(inside, None, "{key} {year} at {lat:.4}, {lon:.4}");
                }
            }
        }
    }
    fn keys(year: i32, lat: f64, lon: f64) -> Vec<&'static str> {
        airports(&spec(year, lat, lon))
            .iter()
            .map(|a| a.key)
            .collect()
    }
    #[test]
    fn each_stop_shows_exactly_its_own_rows() {
        let w = windows();
        let with_1950: std::collections::HashSet<usize> = catalog()
            .iter()
            .zip(w)
            .filter(|(r, _)| r.0 == 1950)
            .map(|(_, w)| w.site)
            .collect();
        for (Record(date, key, ..), w) in catalog().iter().zip(w) {
            for stop in STOPS {
                // At 1950 only the sites with 1950 rows are pinned to them.
                if stop == 1950 && !with_1950.contains(&w.site) {
                    continue;
                }
                assert_eq!(
                    (w.from..=w.until).contains(&CalendarYear(stop)),
                    stop == *date,
                    "{date} {key} {w:?}"
                );
            }
        }
    }
    /// A site's rows follow each other without a gap or an overlap from one stop to the next one
    /// it has. A stop its table leaves out is a gap: the field is on the 1929 or 1950 map and
    /// today's, not on 1991's, so it stays closed round 1991 (the stop draws exactly its own
    /// rows) and a stop added between 1960 and 2008 has to look at these.
    #[test]
    fn a_sites_rows_hand_over_the_year_after_the_last() {
        let mut sites: HashMap<usize, HashMap<i32, (i32, i32)>> = HashMap::new();
        for (Record(date, ..), w) in catalog().iter().zip(windows()) {
            let rows = sites.entry(w.site).or_default();
            rows.insert(*date, (w.from.0, w.until.0));
        }
        let (mut met, mut gaps) = (HashMap::new(), 0);
        for rows in sites.values() {
            for (a, b) in [(1929, 1950), (1929, 1991), (1950, 1991), (1991, 2026)] {
                if (a, b) == (1929, 1991) && rows.contains_key(&1950) {
                    continue;
                }
                if let (Some(old), Some(new)) = (rows.get(&a), rows.get(&b)) {
                    assert_eq!(old.1 + 1, new.0, "{a} to {b}: {rows:?}");
                    *met.entry((a, b)).or_insert(0) += 1;
                }
            }
            if let (Some(new), None) = (rows.get(&2026), rows.get(&1991))
                && let Some(old) = rows.get(&1950).or(rows.get(&1929))
            {
                assert!((old.1 + 1..new.0).contains(&1991), "{rows:?}");
                assert_eq!(CalendarYear(new.0), HANDOVER[2], "{rows:?}");
                gaps += 1;
            }
        }
        assert!(gaps > 0, "St Paul, Le Bourget and their like");
        assert_eq!(
            met.len(),
            4,
            "every kind of hand-over is in the table: {met:?}"
        );
    }
    #[test]
    fn the_1950_stop_draws_its_own_fields() {
        // Heathrow's star of six runways; the sixth (15L) was out of use by 1961.
        let heathrow = field(1950, 51.47, -0.46, "EGLL");
        assert_eq!(heathrow.strips.len(), 6);
        assert_eq!(heathrow.strips.iter().filter(|s| s.active).count(), 5);
        assert!(
            heathrow
                .strips
                .iter()
                .all(|s| s.layout == CalendarYear(1950))
        );
        assert!(!heathrow.strips.iter().any(Strip::heathrow_central));
        assert!(field(1991, 51.47, -0.46, "EGLL").strips[0].heathrow_central());
        let london = |y| keys(y, 51.5, -0.45);
        assert!(london(1950).contains(&"EGWU") && !london(1955).contains(&"EGWU"));
        assert!(!london(1991).contains(&"EGWU") && london(2026).contains(&"EGWU"));
        // Chicago flew from Midway; O'Hare took airlines from 1955.
        let chicago = |y| keys(y, 41.85, -87.8);
        assert!(chicago(1950).contains(&"KMDW") && !chicago(1950).contains(&"KORD"));
        assert!(chicago(1955).contains(&"KORD"));
        assert_eq!(field(1950, 41.785, -87.75, "KMDW").strips.len(), 4);
        // Detroit flew from Willow Run until Metropolitan took over (1958 to 1966).
        let detroit = |y| keys(y, 42.23, -83.45);
        assert!(detroit(1950).contains(&"KYIP") && !detroit(1950).contains(&"KDTW"));
        assert!(detroit(1960).contains(&"KYIP") && detroit(1960).contains(&"KDTW"));
        assert!(!detroit(1967).contains(&"KYIP"));
        // Le Bourget's 1929 grass field gives way to its 1950 runways.
        let paris = |y| keys(y, 48.97, 2.44);
        assert!(paris(1935).contains(&"BOURGET") && !paris(1950).contains(&"BOURGET"));
        assert!(paris(1950).contains(&"LFPB"));
    }

    #[test]
    fn istanbul_ataturk_airport_has_parallel_runway_in_1991_and_opens_1933() {
        assert!(!keys(1929, 40.98, 28.82).contains(&"LTBA"));
        assert!(keys(1935, 40.98, 28.82).contains(&"LTBA"));
        assert_eq!(field(1991, 40.976, 28.814, "LTBA").strips.len(), 2);
        assert_eq!(field(2026, 40.976, 28.814, "LTBA").strips.len(), 1);
    }

    #[test]
    fn delhi_airports_match_safdarjung_and_palam_1991_runways() {
        assert!(keys(1950, 28.58, 77.21).contains(&"VIDD"));
        assert!(keys(1991, 28.58, 77.21).contains(&"VIDD"));
        assert!(keys(1991, 28.71, 77.36).contains(&"VIDX"));
        let vidp_1991 = field(1991, 28.565, 77.105, "VIDP");
        assert_eq!(vidp_1991.strips.len(), 2);
        assert!(vidp_1991.strips.iter().all(|s| s.length > 2500.0));
        assert!(field(2026, 28.565, 77.105, "VIDP").strips.len() >= 3);
    }
    #[test]
    fn airports_open_and_close_in_their_years() {
        let denver = |y| keys(y, 39.8, -104.8);
        assert!(denver(1994).contains(&"STAPLETON") && !denver(1994).contains(&"KDEN"));
        assert!(denver(1996).contains(&"KDEN") && !denver(1996).contains(&"STAPLETON"));
        let hong_kong = |y| keys(y, 22.3, 114.05);
        assert!(hong_kong(1997).contains(&"KAI") && !hong_kong(1997).contains(&"VHHH"));
        assert!(hong_kong(1999).contains(&"VHHH") && !hong_kong(1999).contains(&"KAI"));
        let london = |y| keys(y, 51.42, -0.3);
        assert!(!london(1945).contains(&"EGLL") && london(1946).contains(&"EGLL"));
        assert!(london(1959).contains(&"CROYDON") && !london(1960).contains(&"CROYDON"));
        let berlin = |y| keys(y, 52.45, 13.35);
        assert!(berlin(1990).contains(&"TEMPELHOF") && berlin(2020).contains(&"TEGEL"));
        assert!(!berlin(2021).contains(&"TEGEL") && berlin(2021).contains(&"EDDB"));
        let hanoi = |y| keys(y, 21.05, 105.84);
        assert!(hanoi(1929).contains(&"BACHMAI") && !hanoi(1929).contains(&"VVGL"));
        assert!(hanoi(1950).contains(&"BACHMAI") && hanoi(1950).contains(&"VVGL"));
        assert!(hanoi(1991).contains(&"VVGL") && hanoi(1991).contains(&"VVNB"));
        assert!(!hanoi(1991).contains(&"BACHMAI"));
        // A 1929 field hands over to the airport that grew on its site: at the midpoint of
        // their stops (1940 to Midway's 1950 row, 1960 to Stapleton's 1991 row).
        let chicago = |y| keys(y, 41.85, -87.8);
        assert!(chicago(1939).contains(&"CHICAGO-MUNICIPAL") && !chicago(1939).contains(&"KMDW"));
        assert!(chicago(1940).contains(&"KMDW") && !chicago(1940).contains(&"CHICAGO-MUNICIPAL"));
        let denver = |y| keys(y, 39.77, -104.88);
        assert!(denver(1959).contains(&"DENVER-MUNICIPAL") && !denver(1959).contains(&"STAPLETON"));
        assert!(denver(1960).contains(&"STAPLETON"));
        let beijing = |y| keys(y, 39.78, 116.39);
        assert!(beijing(1929).contains(&"NANYUAN") && !beijing(1929).contains(&"ZBAA"));
        assert!(beijing(1950).contains(&"ZBNY") && !beijing(1950).contains(&"ZBAA"));
        assert!(beijing(1991).contains(&"ZBNY") && beijing(1991).contains(&"ZBAA"));
        assert!(
            !beijing(2026).contains(&"ZBNY")
                && beijing(2026).contains(&"ZBAA")
                && beijing(2026).contains(&"ZBAD")
        );
        assert!(keys(1776, 51.42, -0.3).is_empty());
    }
    #[test]
    fn lima_airfields_follow_historical_openings() {
        let lima = |y| keys(y, -12.09, -77.05);
        assert!(lima(1950).contains(&"LIMATAMBO"));
        assert!(lima(1950).contains(&"SPLP"));
        assert!(!lima(1950).contains(&"SPIM"));
        assert!(!lima(1991).contains(&"LIMATAMBO"));
        assert!(lima(1991).contains(&"SPIM"));
        assert!(lima(1991).contains(&"SPLP"));
        assert!(!lima(2026).contains(&"LIMATAMBO"));
        assert!(lima(2026).contains(&"SPIM"));
        assert!(lima(2026).contains(&"SPLP"));
    }

    /// El Alto has rows for 1991 and today only, so the 1974 stop draws it from its opening year.
    #[test]
    fn el_alto_flies_at_the_1974_stop() {
        let el_alto = field(1974, -16.51, -68.19, "SLLP");
        assert_eq!(el_alto.strips.len(), 1);
        assert!(el_alto.strips[0].length > 3900.);
        assert_eq!(el_alto.strips[0].height, 4071.);
        let week: u32 = (0..7).map(|day| el_alto.schedule(day).movements()).sum();
        assert!(week > 0, "no plane lands or leaves all week");
    }

    #[test]
    fn mexico_city_airfields_follow_historical_openings() {
        let cdmx = |y| keys(y, 19.43, -99.08);
        assert!(cdmx(1929).contains(&"BALBUENA"));
        assert!(cdmx(1950).contains(&"BALBUENA"));
        assert!(!cdmx(1991).contains(&"BALBUENA"));
        assert!(cdmx(1991).contains(&"MMMX"));
        assert!(cdmx(2026).contains(&"MMMX"));
        let aifa = |y| keys(y, 19.74, -99.01);
        assert!(!aifa(1991).contains(&"MMSM"));
        assert!(aifa(2026).contains(&"MMSM"));
        let toluca = |y| keys(y, 19.34, -99.56);
        assert!(!toluca(1980).contains(&"MMTO"));
        assert!(toluca(1991).contains(&"MMTO"));
    }
    #[test]
    fn traffic_follows_the_years_between_stops() {
        let daily = |y| field(y, 51.47, -0.46, "EGLL").daily;
        assert!(daily(1950) < daily(1975) && daily(1975) < daily(1991));
        assert!(daily(1991) < daily(2010) && daily(2010) < daily(2026));
        assert!(daily(2020) < 0.6 * daily(2019), "the 2020 slump");
        let kai = |y| field(y, 22.31, 114.2, "KAI").daily;
        assert!(kai(1960) > 10. && kai(1975) > kai(1960) && kai(1975) < kai(1991));
    }
    #[test]
    fn fleets_follow_the_years_between_stops() {
        let heathrow = |y| types(&field(y, 51.47, -0.46, "EGLL"), 0..2);
        let early = heathrow(1952);
        assert!(early.contains(&Model::Dc3) && early.contains(&Model::Dc6));
        assert!(
            !early.iter().any(|m| m.airframe().prop == 0.),
            "no jets in 1952"
        );
        let sixties = heathrow(1965);
        assert!(sixties.contains(&Model::B707) && sixties.contains(&Model::Caravelle));
        let late = heathrow(2005);
        assert!(late.contains(&Model::B777) && !late.contains(&Model::A380));
        assert!(!heathrow(2004).contains(&Model::Concorde));
        let moscow = types(&field(1965, 55.97, 37.41, "UUEE"), 0..2);
        assert!(moscow.contains(&Model::Il18) && !moscow.contains(&Model::B707));
        for year in (1930..2026).step_by(7) {
            for (lat, lon) in [(51.42, -0.3), (41.85, -87.8), (22.3, 114.05), (55.9, 37.5)] {
                for a in airports(&spec(year, lat, lon)) {
                    let day = a.schedule(0);
                    assert!(day.shortfall == 0, "{year} {}", a.key);
                    for t in &day.turnarounds {
                        assert!(
                            t.model.in_service(CalendarYear(year)),
                            "{year} {} {:?}",
                            a.key,
                            t.model
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn xian_hands_off_from_xiguan_to_xianyang_in_1991() {
        let keys = |year: i32| -> Vec<&'static str> {
            airports(&spec(year, 34.34, 108.84))
                .into_iter()
                .map(|a| a.key)
                .collect()
        };
        assert!(!keys(1910).contains(&"ZLSN"));
        assert!(keys(1929).contains(&"ZLSN"));
        assert!(keys(1950).contains(&"ZLSN"));
        assert!(!keys(1950).contains(&"ZLXY"));
        assert!(!keys(1991).contains(&"ZLSN"));
        assert!(keys(1991).contains(&"ZLXY"));
        assert!(!keys(2026).contains(&"ZLSN"));
        assert!(keys(2026).contains(&"ZLXY"));
    }

    /// The bookings and `occupancy` share their arithmetic, so this looks at the aircraft
    /// themselves, second by second: one at a time on a runway, and one at a time where two
    /// runways cross.
    #[test]
    fn no_two_aircraft_are_drawn_on_one_runway_or_one_crossing() {
        for (year, lat, lon, key) in [
            (2026, 37.62, -122.38, "KSFO"),
            (2026, 42.36, -71.01, "KBOS"),
            (1929, 51.356, -0.13, "CROYDON"),
        ] {
            let a = field(year, lat, lon, key);
            let day = a.schedule(0);
            let mut crossed = 0;
            for hour in [2., 8., 14.] {
                for s in 0..1800 {
                    let now = hour * 3600. + f64::from(s);
                    let low: Vec<(usize, DVec2)> = a
                        .flights(&[&day], now)
                        .into_iter()
                        .filter(|f| f.position.y < a.strips[f.strip].height + 60.)
                        .map(|f| (f.strip, DVec2::new(f.position.x, f.position.z)))
                        .collect();
                    // On the paved strip itself, not on the taxi loop beside it.
                    let on = |strip: usize, p: DVec2| a.strips[strip].distance(p) < 5.;
                    for (i, &(s, p)) in low.iter().enumerate() {
                        for &(t, q) in &low[i + 1..] {
                            assert!(
                                s != t || !on(s, p) || !on(t, q),
                                "{key} {now}: two on runway {s}"
                            );
                            let pos = |x| a.runways().iter().position(|&r| r == x).unwrap();
                            if s != t
                                && let Relation::Crossing { here, .. } = a.relation(pos(s), pos(t))
                            {
                                let at = a.strips[s].point(here, 0.);
                                let both = p.distance(at) < 100. && q.distance(at) < 100.;
                                assert!(!both, "{key} {now}: two where {s} and {t} cross");
                                crossed += usize::from(p.distance(at).min(q.distance(at)) < 100.);
                            }
                        }
                    }
                }
            }
            assert!(crossed > 0 || a.runways().len() == 1, "{key} never crossed");
        }
    }

    /// While an aircraft is low over its runway, or low over a crossing, its booking holds it.
    #[test]
    fn a_booking_covers_all_the_time_an_aircraft_is_on_the_runway() {
        for (lat, lon, key) in [(37.62, -122.38, "KSFO"), (42.36, -71.01, "KBOS")] {
            let a = field(2026, lat, lon, key);
            let day = a.schedule(0);
            let (mut landing, mut leaving, mut crossing) = (0, 0, 0);
            for t in &day.turnarounds[..60] {
                let s = &a.strips[t.strip];
                let [arrives, departs] = a.occupancy(t);
                let r = a.runways().iter().position(|&r| r == t.strip).unwrap();
                let crossings: Vec<_> = (0..a.runways().len())
                    .filter(|&q| q != r)
                    .filter_map(|q| match a.relation(r, q) {
                        Relation::Crossing { here, .. } => Some((q, s.point(here, 0.))),
                        _ => None,
                    })
                    .collect();
                let held = |w: Option<(f64, f64)>, now| w.is_some_and(|w| w.0 <= now && now <= w.1);
                let mut now = t.land - 60.;
                while now < t.depart + 60. {
                    now += 0.5;
                    let Some(pose) = a.pose(t, now) else { continue };
                    let p = DVec2::new(pose.position.x, pose.position.z);
                    if pose.position.y > s.height + 60. || s.distance(p) > 5. {
                        continue;
                    }
                    let (lands, leaves) = (held(Some(arrives), now), held(Some(departs), now));
                    assert!(lands || leaves, "{key} {now}: {t:?}");
                    landing += usize::from(lands);
                    leaving += usize::from(leaves);
                    for &(q, at) in crossings.iter().filter(|c| c.1.distance(p) < 100.) {
                        assert!(
                            held(a.crossing_window(t, true, q), now)
                                || held(a.crossing_window(t, false, q), now),
                            "{key} {now}: over {at} with {q}, {t:?}"
                        );
                        crossing += 1;
                    }
                }
            }
            assert!(landing > 1000 && leaving > 1000 && crossing > 100, "{key}");
        }
    }

    /// A departure starts from where it parked, faces down the runway as it rolls, leaves the
    /// ground at `depart` and climbs, nose up, with its gear going away.
    #[test]
    fn a_departure_rolls_from_its_stand_and_climbs_away() {
        let a = field(2026, 51.47, -0.46, "EGLL");
        let day = a.schedule(0);
        let t = &day.turnarounds[3];
        let s = &a.strips[t.strip];
        let along = |p: bevy_math::DVec3| {
            let x = (DVec2::new(p.x, p.z) - s.a).dot(s.dir);
            if t.reversed { s.length - x } else { x }
        };
        let at = |dt: f64| a.pose(t, t.depart + dt).unwrap();
        let off = at(0.);
        assert_eq!(off.position.y, s.height);
        assert!((off.pitch - 0.12).abs() < 1e-9, "{}", off.pitch);
        assert_eq!(at(-3.).pitch, 0.);
        assert!((at(-1.5).pitch - 0.06).abs() < 1e-9);
        // It gathers speed from rest to its flying speed, without a jump.
        let speed = |dt: f64| (along(at(dt + 0.05).position) - along(at(dt - 0.05).position)) / 0.1;
        assert!((speed(-0.1) - speed(0.1)).abs() < 1., "{}", speed(-0.1));
        assert!(speed(-10.) < speed(-5.) && speed(-5.) < speed(-0.1));
        let up = at(30.);
        assert!(up.position.y > s.height + 100. && up.gear < 1.);
        assert_eq!(up.pitch, 0.12);
        // Off the stand it swings round on the taxi loop, never crossing to the far side.
        let stand = a.stand(t.strip, t.reversed);
        let across =
            |p: bevy_math::DVec3| (DVec2::new(p.x, p.z) - s.a).dot(s.dir.perp()) * stand.side;
        let mut now = t.land;
        while now < t.depart {
            let p = a.pose(t, now).unwrap().position;
            assert!(
                (-1e-6..=2. * stand.radius + 1e-6).contains(&across(p)),
                "{now}"
            );
            now += 1.;
        }
    }
}
