//! The Franciscan friaries of medieval Europe, inside their towns ([`crate::landmarks::monasteries`]
//! for the table: Boranbay & Guerriero 2019).
//!
//! The friars begged and preached, so they built where the people were: a plain hall church along
//! a street, near the edge of the town where a late order could still find ground, with a small
//! cloister behind it.
//!
//! - **Towns.** Most of the towns with a friary are in none of the game's gazetteers. [`settle`] adds
//!   each of those as a documented market town ([`TOWN_HA`]) from the year its first friary opened, and
//!   gives that size to the ones a gazetteer has without one.
//! - **Plans.** [`place`] builds the friaries open at the time into a town's finished plan, in place of
//!   the houses on that ground: in a market town toward its edge, in a recorded city's fabric
//!   ([`super::city::fabric`]) in the block nearest its spot.
//! - **Dates.** The table's authors did not record when friaries closed: all but 19 of 2,979 are
//!   written as still active. [`closed`] fills in the year their country or region shut them.

use super::documented::{DocumentedSite, shipped_sites};
use super::model::Design;
use super::model::seed_unit_at;
use super::model::{Building, Layout, MATERIAL_MONUMENT, OrientedRect};
use super::recorded::{RecordedCity, shipped_cities};
use super::{Site, SiteOrigin};
use crate::deep_time::{CalendarYear, YearsBp};
use crate::geo::{EARTH_RADIUS_KM, GeoDir, geo_to_render, latlon_to_geo, render_to_geo};
use crate::landmarks::monasteries::{House, friaries};
use crate::landmarks::rects_overlap;
use crate::region::frame::RegionFrame;
use bevy_math::DVec2;
use std::sync::LazyLock;

/// A friary's ground (m): along its street and back from it.
pub const FRIARY_M: [f64; 2] = [36.0, 34.0];
/// The top of its church's bell turret (m).
pub const FRIARY_HEIGHT_M: f32 = 20.0;
/// The size (ha) of a town with a friary, where no gazetteer measured it: a small market town.
pub const TOWN_HA: f32 = 6.0;
/// Friaries this near each other (m) stand in one town, whose place is known to about a minute
/// of arc.
const SAME_TOWN_M: f64 = 1_500.0;
/// A gazetteer's town, or a recorded city, this near (m) is the friary's own.
const TOWN_REACH_M: f64 = 3_000.0;
/// The most friaries one market town's plan takes.
const MOST: usize = 3;
/// From this year the towns are drawn from modern surveys, and a friary still open is one of the
/// buildings there.
const SURVEYED_FROM: CalendarYear = CalendarYear(1900);
/// A friary stands this share of the way from the middle of a town or city to its edge.
const EDGE_SHARE: f64 = 0.65;
/// The people per hectare that give a medieval city's radius for its friaries' spots, and the
/// year its people are counted at.
const CITY_PER_HA: f64 = 150.0;
const CITY_YEAR: CalendarYear = CalendarYear(1400);
/// A friary takes the place of this many buildings at most.
const MOST_CLEARED: usize = 14;
/// A narrower path than this (m) is a house's own, and goes with the house.
const STREET_MIN_M: f64 = 2.0;
/// A circle's golden section (radians): several friaries spread round their town.
const SPREAD: f64 = 2.399_963;
const STREAM_FRIARY: u32 = 77;

/// One friary: the years it was open.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Friary {
    from: CalendarYear,
    until: CalendarYear,
}

/// A town and its friaries, in the order they opened.
#[derive(Clone, Debug)]
pub(super) struct Town {
    name: String,
    centre: GeoDir,
    /// The recorded city it is, if any.
    city: Option<&'static RecordedCity>,
    friaries: Vec<Friary>,
}

impl Town {
    fn open_at(&self, year: CalendarYear) -> usize {
        let open = |f: &&Friary| f.from <= year && year < f.until;
        self.friaries.iter().filter(open).count()
    }
}

/// When a country closed its friaries: the regions it holds for (part of either region's name;
/// none, the whole country) and the year. The first rule that fits a house holds.
///
/// England and Wales: the Greyfriars surrendered in 1538-39 (Knowles & Hadcock 1971). Scotland: the
/// Reformation Parliament, 1560. Ireland: suppressed in and round the Pale from 1540; those of the
/// Gaelic north and west lasted until the crown reached them, about 1603. The northern
/// Netherlands: 1580, during the Revolt; Brabant 1648; Limburg with the Austrian Netherlands. Germany: the
/// Reformation, by 1535 in most Lutheran lands; elsewhere the secularisation of 1803. Silesia:
/// 1810, by Prussia, as in Greater Poland and Kuyavia by 1835; Russian Poland: 1864. France: 1790.
/// The Austrian Netherlands: 1796, under France. Switzerland: Zurich, Bern, Basel and Geneva from 1525 to
/// 1536; Ticino: 1848. Hungary's great plain: 1541, when the Ottomans took Buda. Spain: 1835 (Mendizábal).
/// Portugal: 1834. Italy: 1866. The Habsburg lands closed about a third of theirs in the 1780s, but
/// the table doesn't say which, so they stay.
const CLOSED: &[(&str, &[&str], CalendarYear)] = &[
    ("united kingdom", &["SCOTLAND"], CalendarYear(1560)),
    ("united kingdom", &["NORTHERN IRELAND"], CalendarYear(1603)),
    ("united kingdom", &[], CalendarYear(1538)),
    ("ireland", &["WESTERN IRELAND"], CalendarYear(1603)),
    ("ireland", &[], CalendarYear(1540)),
    ("netherlands", &["Limburg"], CalendarYear(1796)),
    ("netherlands", &["Noord-Brabant"], CalendarYear(1648)),
    ("netherlands", &[], CalendarYear(1580)),
    ("belgium", &[], CalendarYear(1796)),
    ("france", &[], CalendarYear(1790)),
    (
        "germany",
        &[
            "THURINGEN",
            "SACHSEN|",
            "MECKLENBURG",
            "SCHLESWIG",
            "BRANDENBURG",
            "NIEDERSACHSEN",
            "HESSEN",
            "Stuttgart",
            "Tübingen",
            "Karlsruhe",
            "Mittelfranken",
        ],
        CalendarYear(1535),
    ),
    ("germany", &[], CalendarYear(1803)),
    ("switzerland", &["Ticino"], CalendarYear(1848)),
    ("switzerland", &[], CalendarYear(1530)),
    ("poland", &["WESTERN POLAND"], CalendarYear(1535)),
    (
        "poland",
        &["Dolnoslaskie", "Slaskie", "Opolskie"],
        CalendarYear(1810),
    ),
    (
        "poland",
        &["Wielkopolskie", "Pomorskie", "Mazurskie"],
        CalendarYear(1835),
    ),
    (
        "poland",
        &["EASTERN POLAND", "Lodzkie", "Swietokrzyskie"],
        CalendarYear(1864),
    ),
    (
        "hungary",
        &["Alföl", "Közép-Magyarország"],
        CalendarYear(1541),
    ),
    ("spain", &[], CalendarYear(1835)),
    ("portugal", &[], CalendarYear(1834)),
    ("italy", &[], CalendarYear(1866)),
];

/// The year a friary closed.
fn closed(h: &House) -> CalendarYear {
    // The bar ends each name, so a rule can tell Saxony from Saxony-Anhalt.
    let regions = format!("{}|{}|", h.regions[0], h.regions[1]);
    let ruled = CLOSED
        .iter()
        .find(|(country, parts, _)| {
            *country == h.country
                && (parts.is_empty() || parts.iter().any(|&p| regions.contains(p)))
        })
        .map_or(SURVEYED_FROM, |&(_, _, year)| year);
    h.until.map_or(ruled, |y| y.min(ruled))
}

fn metres(a: GeoDir, b: GeoDir) -> f64 {
    (a.0 - b.0).length() * EARTH_RADIUS_KM * 1_000.0
}

/// The towns, north to south.
static TOWNS: LazyLock<Vec<Town>> = LazyLock::new(|| {
    let mut houses: Vec<(House, CalendarYear)> = friaries()
        .into_iter()
        .map(|h| {
            let until = closed(&h);
            (h, until)
        })
        .filter(|(h, until)| h.from < *until)
        .collect();
    houses.sort_by(|(a, _), (b, _)| b.at[0].total_cmp(&a.at[0]).then(a.from.cmp(&b.from)));
    let mut towns: Vec<Town> = Vec::new();
    for (h, until) in houses {
        let centre = latlon_to_geo(h.at[0], h.at[1]);
        let friary = Friary {
            from: h.from,
            until,
        };
        // The towns before it in the list are to its north: only the last few can be near.
        let near = towns
            .iter_mut()
            .rev()
            .take_while(|t| t.centre.0.z - centre.0.z < 2.0 * SAME_TOWN_M / 6.371e6)
            .find(|t| metres(t.centre, centre) < SAME_TOWN_M);
        if let Some(town) = near {
            town.friaries.push(friary);
            continue;
        }
        towns.push(Town {
            name: h.town,
            city: shipped_cities()
                .iter()
                .filter(|c| metres(c.centre, centre) < TOWN_REACH_M)
                .min_by(|a, b| metres(a.centre, centre).total_cmp(&metres(b.centre, centre))),
            centre,
            friaries: vec![friary],
        });
    }
    for t in &mut towns {
        t.friaries.sort_by_key(|f| f.from);
    }
    towns
});

/// Gives every town with a friary a place among the gazetteers' `sites`.
pub(super) fn settle(sites: &mut Vec<DocumentedSite>) {
    // North to south, as the towns are.
    let mut order: Vec<usize> = (0..sites.len()).collect();
    order.sort_by(|&a, &b| sites[b].centre.0.z.total_cmp(&sites[a].centre.0.z));
    let reach = TOWN_REACH_M / 6.371e6;
    let mut added = Vec::new();
    for (k, town) in TOWNS.iter().enumerate() {
        let from = YearsBp::of_year(town.friaries[0].from.chronology());
        let z = town.centre.0.z;
        let first = order.partition_point(|&i| sites[i].centre.0.z > z + reach);
        let known = order[first..]
            .iter()
            .copied()
            .take_while(|&i| sites[i].centre.0.z >= z - reach)
            .filter(|&i| sites[i].friary_town.is_none() && sites[i].occupied(from))
            .map(|i| (metres(sites[i].centre, town.centre), i))
            .filter(|(d, _)| *d < TOWN_REACH_M)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, i)) = known {
            sites[i].friary_town = Some(k as u16);
            sites[i].area_ha.get_or_insert(TOWN_HA);
            continue;
        }
        added.push(DocumentedSite {
            name: town.name.clone(),
            centre: town.centre,
            area_ha: Some(TOWN_HA),
            ice_free_centre: false,
            pleiades_id: None,
            ohm_id: None,
            friary_town: Some(k as u16),
            names: Vec::new(),
            phases: vec![(from, YearsBp(SURVEYED_FROM.age().0.next_up()))],
            culture: String::new(),
        });
    }
    sites.extend(added);
}

/// The friaries open in `site`'s town or district at `age`: about where each stands, in the site's
/// own frame.
fn spots(site: &Site, age: YearsBp, out: &Layout) -> Vec<[f64; 2]> {
    let year = age.year();
    let around = |centre: [f64; 2], radius: f64, first: f64, k: usize| {
        let (s, c) = (first * std::f64::consts::TAU + SPREAD * k as f64).sin_cos();
        [centre[0] + radius * c, centre[1] + radius * s]
    };
    match site.origin {
        SiteOrigin::Documented(i) => {
            // A test's own list of sites has nothing to do with the shipped one.
            let here = render_to_geo(site.centre);
            let Some(town) = shipped_sites()
                .get(i)
                .filter(|s| metres(s.centre, here) < TOWN_REACH_M)
                .and_then(|s| TOWNS.get(usize::from(s.friary_town?)))
            else {
                return Vec::new();
            };
            let far = |b: &Building| b.footprint.centre[0].hypot(b.footprint.centre[1]);
            let edge = out.buildings.iter().map(far).fold(0.0, f64::max);
            let first = seed_unit_at(site.seed, STREAM_FRIARY, 0);
            (0..town.open_at(year).min(MOST))
                .map(|k| around([0.0; 2], EDGE_SHARE * edge, first, k))
                .collect()
        }
        SiteOrigin::Fabric(d) => {
            let here = render_to_geo(site.centre);
            // A city's farthest friary is well within this of its district's middle.
            let reach = 3.0 * TOWN_REACH_M / 6.371e6;
            let first = TOWNS.partition_point(|t| t.centre.0.z > here.0.z + reach);
            let frame = RegionFrame {
                center: site.centre,
            }
            .basis();
            TOWNS[first..]
                .iter()
                .take_while(|t| t.centre.0.z >= here.0.z - reach)
                .filter_map(|t| Some((t, t.city?)))
                .filter(|(t, _)| metres(t.centre, here) < 3.0 * TOWN_REACH_M)
                .flat_map(|(t, city)| {
                    let (x, z) = frame
                        .dir_to_local(geo_to_render(city.centre))
                        .expect("a city a few kilometres off");
                    let people = city.people_in(CITY_YEAR.into()).unwrap_or(10_000.0);
                    let radius = (people / CITY_PER_HA * 1e4 / std::f64::consts::PI).sqrt();
                    let turn = city.lat_deg * 7.0 + city.lon_deg * 13.0;
                    // Each keeps its spot however many others are open.
                    t.friaries
                        .iter()
                        .enumerate()
                        .filter(|(_, f)| f.from <= year && year < f.until)
                        .map(move |(k, _)| around([x, z], EDGE_SHARE * radius, turn, k))
                })
                .filter(|&p| super::model::on_square(d.turn, d.cell_m, p))
                .collect()
        }
        _ => Vec::new(),
    }
}

fn shape(r: &OrientedRect) -> (DVec2, DVec2, DVec2) {
    let (s, c) = r.yaw.sin_cos();
    (r.centre.into(), DVec2::new(c, -s), r.half.into())
}

/// A friary's ground at the middle of the front of `plot`, a house's or a whole block's rectangle,
/// reaching back over it from its low side across (`side` -1) or its high one (1). The church's
/// street front is the mesh's `+z`.
fn ground(plot: &OrientedRect, side: f64) -> OrientedRect {
    let [_, half] = plot.half;
    let v = side * (half - 0.5 * FRIARY_M[1]);
    let (s, c) = plot.yaw.sin_cos();
    OrientedRect {
        centre: [plot.centre[0] + v * s, plot.centre[1] + v * c],
        half: FRIARY_M.map(|m| 0.5 * m),
        yaw: if side > 0.0 {
            plot.yaw
        } else {
            plot.yaw + std::f64::consts::PI
        },
    }
}

/// Whether a street of `out` crosses `r`.
fn crossed(out: &Layout, r: &OrientedRect) -> bool {
    out.paths
        .iter()
        .filter(|p| p.width_m >= STREET_MIN_M)
        .any(|p| {
            p.points.windows(2).any(|w| {
                crate::works::segment_meets_rect(
                    w[0].into(),
                    w[1].into(),
                    shape(r),
                    0.5 * p.width_m - 0.5,
                )
            })
        })
}

/// Builds the friaries open at `age` into `site`'s plan, each in place of the houses on its ground. A
/// spot where none fits clear of the streets and the town's great buildings keeps its houses.
pub fn place(site: &Site, age: YearsBp, out: &mut Layout) {
    let (lat, _) = crate::geo::geo_to_latlon(render_to_geo(site.centre));
    // Limewash under clay tiles in the south, bare stone and slate north of the Alps and the Loire.
    let design = if lat < 46.5 {
        Design::Friary
    } else {
        Design::Greyfriars
    };
    for spot in spots(site, age, out) {
        let monument = |b: &Building| b.material == MATERIAL_MONUMENT;
        // A city's streets run between its blocks; a town's houses front its streets.
        let mut plots: Vec<OrientedRect> = if out.masses.is_empty() {
            let houses = out.buildings.iter().filter(|b| !monument(b));
            houses.map(|b| b.footprint).collect()
        } else {
            out.masses.iter().map(|b| b.footprint).collect()
        };
        let off = |r: &OrientedRect| (r.centre[0] - spot[0]).hypot(r.centre[1] - spot[1]);
        plots.sort_by(|a, b| off(a).total_cmp(&off(b)));
        let whole_blocks = !out.masses.is_empty();
        let fits = |r: &OrientedRect| {
            let on_it = |b: &&Building| rects_overlap(shape(&b.footprint), shape(r));
            let taken: Vec<&Building> = out.buildings.iter().filter(on_it).collect();
            taken.len() <= MOST_CLEARED
                && !taken.into_iter().any(monument)
                && (whole_blocks || !crossed(out, r))
        };
        let found = plots
            .iter()
            .filter(|p| {
                !whole_blocks || (p.half[0] >= 0.5 * FRIARY_M[0] && p.half[1] >= 0.5 * FRIARY_M[1])
            })
            .flat_map(|p| [-1.0, 1.0].map(|side| ground(p, side)))
            .find(fits);
        let Some(found) = found else { continue };
        out.buildings
            .retain(|b| !rects_overlap(shape(&b.footprint), shape(&found)));
        out.buildings.push(Building {
            footprint: found,
            height_m: FRIARY_HEIGHT_M,
            form: design.form(),
            material: MATERIAL_MONUMENT,
        });
    }
}

#[cfg(test)]
#[path = "friaries_tests.rs"]
mod tests;
