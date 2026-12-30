//! Africa's villages and towns south of the Sahara (the owner's ruling, 2026-12-16: fix every
//! region whose towns fell back to the default grid of Harappan courtyard blocks; from Ethiopia
//! and Buganda to Kongo and the Cape they did at every date, and their villages were laid out
//! on the same grid of plots).
//!
//! South of the Sahara people lived in homesteads, not in blocks along streets: a family's
//! houses and granaries round a swept yard, fenced with a hedge, a palisade or a mud wall, the
//! homesteads scattered along paths among their fields and gardens; a town was the same
//! homesteads closer together round the king's or chief's (Denyer 1978; Oliver 1997). They lay
//! out in [`Style::Homesteads`](super::Style::Homesteads) ([`homesteads`]). How each house was
//! built depends on the [`Zone`]:
//!
//! - **Round houses** ([`Zone::Round`]): the savanna from Senegal to the Cape and the Great
//!   Lakes, walls of mud or wattle and daub under a conical thatch (Buganda's beehive houses of
//!   grass and reed, the Zulu's of thatch over a frame of saplings).
//! - **The Ethiopian highlands** ([`Zone::Ethiopia`]): the round *tukul* of wattle and daub or
//!   stone under thatch, the better of dry stone; Gondar's and Ankober's stone halls.
//! - **The forest** ([`Zone::Forest`]): rectangular houses under steep thatch, of palm mats,
//!   bark or wattle and daub (Kongo, the Kuba, the Luba, the Bantu of the rainforest; Vansina
//!   1990), and of mud round courtyards in West Africa's forest (Asante, Benin, the Yoruba).
//!
//! From [`COLONIAL_FROM`] square and rectangular houses of mud brick or wattle and daub spread
//! among the round ones, more each decade, and corrugated iron came onto them; from 1960 a few
//! houses of concrete block. [`super::styles::REGION_ERA_STYLES`] dates the modern
//! and present-day towns.

use super::layout::{
    Building, FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_SHELTER, Layout, MATERIAL_BAKED_BRICK,
    MATERIAL_MONUMENT, MATERIAL_MUD_BRICK, MATERIAL_REED, OrientedRect, Path, fields, house_height,
};
use super::sites::seed_unit_at;
use super::{Site, SiteOrigin, Style, Tier};
use crate::deep_time::YearsBp;
use crate::geo::{GeoDir, geo_to_latlon, render_to_geo};

/// The family the coverage table names for most of Africa south of the Sahara.
pub const ROW_FAMILY: &str = "african-round-house";
/// Round houses of the savanna and the Great Lakes, square ones among them from
/// [`COLONIAL_FROM`].
pub const ROUND_FAMILY: &str = "african-homestead";
/// The Ethiopian highlands' tukuls and stone houses.
pub const ETHIOPIAN_FAMILY: &str = "ethiopian-highland";
/// The forest's rectangular houses under steep thatch.
pub const FOREST_FAMILY: &str = "african-forest";

/// From 1900 (game years before present): square houses and corrugated iron.
pub const COLONIAL_FROM: YearsBp = YearsBp(126.0);
/// From 1960: a few houses of concrete block.
pub const CONCRETE_FROM: YearsBp = YearsBp(66.0);

/// How a homestead's houses were built. Bounded art directions, not borders.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Zone {
    /// Round houses of mud or wattle and daub under conical thatch.
    Round,
    /// The Ethiopian and Eritrean highlands' tukuls, of stone in the north.
    Ethiopia,
    /// Rectangular houses under steep gabled thatch: the Congo basin's forest and its southern
    /// fringe (Kongo, Kuba, Luba), and West Africa's forest from the Kru coast to the Niger
    /// delta.
    Forest,
}

impl Zone {
    /// The zone at (`lat`, `lon`) in degrees.
    pub fn at(lat: f64, lon: f64) -> Zone {
        let patch = |south: f64, north: f64, west: f64, east: f64| {
            (south..=north).contains(&lat) && (west..=east).contains(&lon)
        };
        if patch(6.0, 16.0, 36.0, 40.8) || patch(7.0, 10.0, 40.8, 43.0) {
            Zone::Ethiopia
        } else if patch(-10.0, 4.5, 9.0, 30.0) || patch(4.0, 8.6, -13.0, 9.0) {
            Zone::Forest
        } else {
            Zone::Round
        }
    }

    fn family(self) -> &'static str {
        match self {
            Zone::Round => ROUND_FAMILY,
            Zone::Ethiopia => ETHIOPIAN_FAMILY,
            Zone::Forest => FOREST_FAMILY,
        }
    }
}

/// Whether (`lat`, `lon`) lies in Africa south of the Sahara (the round-house family's rows in
/// the Americas keep it, as does Madagascar).
fn in_africa(lat: f64, lon: f64) -> bool {
    (-36.0..=21.0).contains(&lat) && (-18.0..=52.0).contains(&lon) && !(lon > 42.5 && lat < -11.0)
}

/// The family the coverage row `row` gives a site at `geo`: in Africa, the [`Zone`]'s for the
/// round-house row; else the row's.
pub fn family_for(row: &'static str, geo: GeoDir) -> &'static str {
    if row != ROW_FAMILY {
        return row;
    }
    let (lat, lon) = geo_to_latlon(geo);
    if in_africa(lat, lon) {
        Zone::at(lat, lon).family()
    } else {
        row
    }
}

/// The share of a site's plain houses built each way.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Shares {
    /// The better house ([`MATERIAL_BAKED_BRICK`]): a chief's or a rich man's, larger and
    /// finer (of dry stone in Ethiopia, painted in the forest).
    pub better: f64,
    /// A square or rectangular house under thatch ([`FORM_SHELTER`]).
    pub square: f64,
    /// A square house under corrugated iron.
    pub iron: f64,
    /// A house of concrete block under a flat roof.
    pub concrete: f64,
}

impl Shares {
    /// The shares for a site of `tier` in `zone` at `age`.
    pub fn at(zone: Zone, tier: Tier, age: YearsBp) -> Shares {
        let town = tier >= Tier::MarketTown;
        let better = if town { 0.15 } else { 0.06 };
        if age > COLONIAL_FROM {
            return Shares {
                better,
                square: 0.0,
                iron: 0.0,
                concrete: 0.0,
            };
        }
        // How far the century since 1900 has gone, 0 to 1.
        let t = ((COLONIAL_FROM.0 - age.0) / COLONIAL_FROM.0).clamp(0.0, 1.0);
        let (square, iron) = match (zone, town) {
            // The forest's houses were rectangular already: iron comes onto them.
            (Zone::Forest, false) => (0.0, 0.15 + 0.5 * t),
            (Zone::Forest, true) => (0.0, 0.35 + 0.5 * t),
            (Zone::Ethiopia, false) => (0.05 + 0.15 * t, 0.05 + 0.3 * t),
            (Zone::Ethiopia, true) => (0.15 + 0.1 * t, 0.2 + 0.45 * t),
            (Zone::Round, false) => (0.1 + 0.2 * t, 0.05 + 0.3 * t),
            (Zone::Round, true) => (0.15 + 0.1 * t, 0.3 + 0.35 * t),
        };
        let concrete = if age <= CONCRETE_FROM {
            if town { 0.08 } else { 0.03 }
        } else {
            0.0
        };
        Shares {
            better: better * (1.0 - t),
            square,
            iron,
            concrete,
        }
    }
}

const STREAM_HOUSE: u32 = 73;
/// The golden ratio's fractional part.
const GOLDEN: f64 = 0.618_033_988_749_894_9;
/// A granary is no wider than this (m, half); [`mix`] leaves granaries alone.
const GRANARY_HALF_M: f64 = 1.2;

/// Gives each plain house of a lattice or documented site, or a recorded city's district, that
/// builds with one of Africa's families its way of building by [`Shares::at`]: the better
/// house, a square house under thatch or iron ([`FORM_SHELTER`], which every family draws
/// rectangular and gabled), or concrete block. Granaries and landmarks are left alone.
pub fn mix(site: &Site, age: YearsBp, out: &mut Layout) {
    if matches!(site.origin, SiteOrigin::Skyline(_)) || site.tier == Tier::Camp {
        return;
    }
    let geo = render_to_geo(site.centre);
    let family = super::coverage::family_at(geo, age, site.tier, site.style);
    if ![ROUND_FAMILY, ETHIOPIAN_FAMILY, FOREST_FAMILY].contains(&family) {
        return;
    }
    let (lat, lon) = geo_to_latlon(geo);
    let shares = Shares::at(Zone::at(lat, lon), site.tier, age);
    let start = seed_unit_at(site.seed, STREAM_HOUSE, 0);
    for (k, b) in out.buildings.iter_mut().enumerate() {
        let roll = (start + k as f64 * GOLDEN).fract();
        house(b, roll, shares);
    }
}

/// Builds the plain house `b` the way `roll` (in 0..1) falls among `s`.
fn house(b: &mut Building, roll: f64, s: Shares) {
    if b.form != FORM_HOUSE
        || b.material != MATERIAL_MUD_BRICK
        || b.footprint.half[0] <= GRANARY_HALF_M
    {
        return;
    }
    let mut edge = s.better;
    if roll < edge {
        b.material = MATERIAL_BAKED_BRICK;
        return;
    }
    edge += s.iron;
    if roll < edge {
        square(b);
        b.material = MATERIAL_REED;
        return;
    }
    edge += s.square;
    if roll < edge {
        square(b);
        return;
    }
    edge += s.concrete;
    if roll < edge {
        b.form = FORM_COURTYARD_HOUSE;
        b.material = MATERIAL_MONUMENT;
    }
}

/// Makes `b` a rectangular house on its round house's ground: as wide, a little shorter.
fn square(b: &mut Building) {
    b.form = FORM_SHELTER;
    b.footprint.half[1] *= 0.8;
}

const STREAM_CELL: u32 = 74;
const STREAM_COMPOUND: u32 = 75;
const STREAM_CORNER: u32 = 76;
/// The spacing of the homesteads (m): a village's are farther apart, among their gardens.
const VILLAGE_PITCH_M: f64 = 46.0;
const TOWN_PITCH_M: f64 = 36.0;
/// The most a street's corner wanders from the lattice (m), so the paths bend.
const CORNER_JITTER_M: f64 = 3.0;
/// A path's width (m): the streets between the homesteads, and the yard's paths.
const STREET_M: [f64; 2] = [2.5, 3.5];
const YARD_PATH_M: f64 = 1.2;
/// A round house's half width (m), and a granary's.
const HOUSE_HALF_M: [f64; 2] = [2.2, 2.8];
/// The most houses in one homestead, in a village and in a town; each has one granary.
const MOST_HOUSES: [usize; 2] = [5, 4];
const HOUSE_HEIGHT_M: [f32; 2] = [4.0, 5.5];
const GRANARY_HEIGHT_M: f32 = 2.8;
/// The share of a village's homestead lots left to gardens, and a town's.
const EMPTY_SHARE: [f64; 2] = [0.25, 0.08];

/// A homestead layout ([`Style::Homesteads`](super::Style::Homesteads)): the site's buildings
/// in homesteads of up to five round houses and a granary round a swept yard, its gate toward
/// the street; the homesteads on a loose lattice of lots, some lots left to gardens, with
/// paths that wander a little between them. The lattice is turned along the site's axis and
/// stretched along it.
pub fn homesteads(site: &Site) -> Layout {
    use std::f64::consts::TAU;
    let n = site.buildings.max(1) as usize;
    let town = usize::from(site.tier >= Tier::MarketTown);
    let unit = |stream: u32, k: u64| seed_unit_at(site.seed, stream, k);
    let pitch = [VILLAGE_PITCH_M, TOWN_PITCH_M][town];
    let pu = pitch * site.setting.stretch.max(1.0).sqrt();
    let turn = site
        .setting
        .axis_yaw
        .unwrap_or_else(|| TAU * unit(STREAM_CELL, 0));
    let (c, s) = (turn.cos(), turn.sin());
    let to_site = |u: f64, v: f64| [u * c - v * s, u * s + v * c];
    let corner = |i: i64, j: i64| {
        let k = (((i + 4096) as u64) << 16) | (j + 4096) as u64;
        let d = |a: u64| CORNER_JITTER_M * (2.0 * unit(STREAM_CORNER, 2 * k + a) - 1.0);
        let (u, v) = (
            (i as f64 - 0.5) * pu + d(0),
            (j as f64 - 0.5) * pitch + d(1),
        );
        to_site(u, v)
    };
    let most = MOST_HOUSES[town];
    let room = yard_room(town);
    let mut out = Layout::default();
    let mut placed = 0;
    let mut extent: f64 = 0.0;
    for (k, (i, j)) in spiral().enumerate() {
        if placed >= n {
            break;
        }
        let kk = k as u64;
        // The streets on the lot's south and west sides.
        let (nw, sw, se) = (corner(i, j), corner(i, j + 1), corner(i + 1, j + 1));
        for points in [vec![nw, sw], vec![sw, se]] {
            out.paths.push(Path {
                points,
                width_m: STREET_M[town],
            });
        }
        extent = extent.max(pu.max(pitch) * (i.abs().max(j.abs()) as f64 + 1.0));
        if k > 0 && unit(STREAM_CELL, 1 + kk) < EMPTY_SHARE[town] {
            continue;
        }
        let jitter = |a: u64| room * (2.0 * unit(STREAM_COMPOUND, 8 * kk + a) - 1.0);
        let yard = to_site(i as f64 * pu + jitter(0), j as f64 * pitch + jitter(1));
        let gate_at = [(sw[0] + se[0]) / 2.0, (sw[1] + se[1]) / 2.0];
        let houses = (1 + (unit(STREAM_COMPOUND, 8 * kk + 2) * most as f64) as usize)
            .min(most)
            .min(n - placed);
        let granary = usize::from(placed + houses < n);
        compound(site, &mut out, kk, yard, gate_at, houses, granary);
        placed += houses + granary;
    }
    if site.farming {
        out.fields = fields(site, extent + 20.0);
    }
    out
}

/// The yard's radius that keeps the most houses of a village's (`town` 0) or a town's (1)
/// homestead and their granary apart, a slot left for the gate.
fn yard_radius(town: usize) -> f64 {
    let hmax = HOUSE_HALF_M[1];
    let slots_most = MOST_HOUSES[town] + 2;
    (2.0 * hmax * std::f64::consts::SQRT_2 + 1.0)
        / (2.0 * (std::f64::consts::PI / slots_most as f64).sin())
}

/// The room (m) a homestead's yard may wander from its lot's middle, clear of the lot's
/// streets.
fn yard_room(town: usize) -> f64 {
    let reach = yard_radius(town) + HOUSE_HALF_M[1] * std::f64::consts::SQRT_2;
    let pitch = [VILLAGE_PITCH_M, TOWN_PITCH_M][town];
    (pitch / 2.0 - CORNER_JITTER_M - STREET_M[town] / 2.0 - 0.5 - reach).max(0.0)
}

/// The radius of a homestead's ring of `slots` slots (its buildings and the gate) in a village
/// (`town` 0) or a town (1).
fn ring_radius(slots: usize, town: usize) -> f64 {
    use std::f64::consts::SQRT_2;
    let hmax = HOUSE_HALF_M[1];
    ((2.0 * hmax * SQRT_2 + 1.0) / (2.0 * (std::f64::consts::PI / slots as f64).sin()))
        .max(hmax * SQRT_2 + 2.0)
        .min(yard_radius(town))
}

/// How far (m) from its yard's middle a homestead of `buildings` reaches.
fn compound_reach(buildings: usize, town: usize) -> f64 {
    ring_radius(buildings + 1, town) + HOUSE_HALF_M[1] * std::f64::consts::SQRT_2
}

/// Lays one homestead of lot `kk` round its swept `yard` (site frame): `houses` round houses
/// and `granary` (0 or 1) granaries in a ring, a slot left for the gate toward `gate_at`; the
/// path from the gate and one from the yard to each door.
fn compound(
    site: &Site,
    out: &mut Layout,
    kk: u64,
    yard: [f64; 2],
    gate_at: [f64; 2],
    houses: usize,
    granary: usize,
) {
    use std::f64::consts::TAU;
    let unit = |stream: u32, k: u64| seed_unit_at(site.seed, stream, k);
    let town = usize::from(site.tier >= Tier::MarketTown);
    let hmax = HOUSE_HALF_M[1];
    let gate = (gate_at[1] - yard[1]).atan2(gate_at[0] - yard[0]);
    out.paths.push(Path {
        points: vec![yard, gate_at],
        width_m: YARD_PATH_M,
    });
    let slots = houses + granary + 1;
    let r = ring_radius(slots, town);
    for slot in 1..slots {
        let a = gate + slot as f64 * TAU / slots as f64;
        let draw = |b: u64| unit(STREAM_COMPOUND, 8 * kk + 3 + b + 16 * slot as u64);
        let is_granary = slot == slots - 1 && granary == 1;
        let half = if is_granary {
            GRANARY_HALF_M
        } else {
            HOUSE_HALF_M[0] + (hmax - HOUSE_HALF_M[0]) * draw(0)
        };
        let (dc, ds) = (a.cos(), a.sin());
        out.buildings.push(Building {
            footprint: OrientedRect {
                centre: [yard[0] + r * dc, yard[1] + r * ds],
                half: [half, half],
                yaw: -a,
            },
            height_m: if is_granary {
                GRANARY_HEIGHT_M
            } else {
                house_height(HOUSE_HEIGHT_M, draw(1))
            },
            form: FORM_HOUSE,
            material: MATERIAL_MUD_BRICK,
        });
        out.paths.push(Path {
            points: vec![yard, [yard[0] + (r - half) * dc, yard[1] + (r - half) * ds]],
            width_m: YARD_PATH_M,
        });
    }
}

/// The mean buildings of a town's homestead: one to [`MOST_HOUSES`] houses and a granary.
const TOWN_COMPOUND_MEAN: f64 = 3.5;

/// Whether a recorded city's district of `style` at `geo` and `age` is laid as homesteads
/// ([`homestead_district`]) rather than as streets of blocks: a homestead or ring style in
/// Africa south of the Sahara (Great Zimbabwe, Axum, Oyo, Benin, Ibadan, Kumasi, Kano), before
/// [`COLONIAL_FROM`]. From then the colonial towns' streets stand (Johannesburg, Nairobi and
/// Lagos in 1929).
pub fn lays_compounds(style: Style, geo: GeoDir, age: YearsBp) -> bool {
    let (lat, lon) = geo_to_latlon(geo);
    matches!(style, Style::Homesteads | Style::Ring) && in_africa(lat, lon) && age > COLONIAL_FROM
}

/// A recorded city's district laid as homesteads (owner, 2026-12-21: Great Zimbabwe in 1350
/// drew blocks of square houses and street-block boxes, where its people lived in daga round
/// houses round swept yards, the homesteads packed between and below the stone enclosures;
/// Huffman 1996, Pikirayi 2001): a town's homesteads ([`homesteads`]) on a lattice of lots
/// over the district's built ground, `n` buildings in all, the lots thinned evenly; no street
/// blocks and no block boxes. The district's square is `half_m` either side of its middle;
/// `built_at(u, v)` says whether its local point is built, and `to_site` turns it into the
/// site's frame.
pub fn homestead_district(
    site: &Site,
    n: usize,
    half_m: f64,
    built_at: impl Fn(f64, f64) -> bool,
    to_site: impl Fn(f64, f64) -> [f64; 2],
) -> Layout {
    use std::f64::consts::TAU;
    const TOWN: usize = 1;
    let unit = |stream: u32, k: u64| seed_unit_at(site.seed, stream, k);
    // The lots fill the district edge to edge, so no strip is left between districts; every
    // other row is set off by a quarter lot each way, so the homesteads don't line up.
    let lots = (2.0 * half_m / TOWN_PITCH_M).floor().max(1.0) as i64;
    let pitch = 2.0 * half_m / lots as f64;
    let middle = |i: i64, j: i64| {
        let shift = if j % 2 == 0 { -0.25 } else { 0.25 };
        [
            -half_m + (i as f64 + 0.5 + shift) * pitch,
            -half_m + (j as f64 + 0.5) * pitch,
        ]
    };
    let lots_built: Vec<(i64, i64)> = (0..lots)
        .flat_map(|j| (0..lots).map(move |i| (i, j)))
        .filter(|&(i, j)| {
            let [u, v] = middle(i, j);
            built_at(u, v)
        })
        .collect();
    let keep = (n as f64 / (TOWN_COMPOUND_MEAN * lots_built.len().max(1) as f64))
        .min(1.0 - EMPTY_SHARE[TOWN]);
    let mut out = Layout::default();
    let mut placed = 0;
    for (i, j) in lots_built {
        let kk = (i * lots + j) as u64;
        if placed >= n || unit(STREAM_CELL, 1 + kk) >= keep {
            continue;
        }
        let houses = (1 + (unit(STREAM_COMPOUND, 8 * kk + 2) * MOST_HOUSES[TOWN] as f64) as usize)
            .min(MOST_HOUSES[TOWN])
            .min(n - placed);
        let granary = usize::from(placed + houses < n);
        // The yard wanders as far in its lot as its own ring of houses leaves room for, half a
        // metre clear of the lot's edge, so neighbours never meet.
        let reach = compound_reach(houses + granary, TOWN);
        let room = (pitch / 2.0 - 0.5 - reach).max(0.0);
        let jitter = |a: u64| room * (2.0 * unit(STREAM_COMPOUND, 8 * kk + a) - 1.0);
        let [mu, mv] = middle(i, j);
        let (yu, yv) = (mu + jitter(0), mv + jitter(1));
        // Only on built ground, all of it.
        let clear = reach + 0.5;
        if ![(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)]
            .iter()
            .all(|&(a, b)| built_at(yu + a * clear, yv + b * clear))
        {
            continue;
        }
        let gate = TAU * unit(STREAM_COMPOUND, 8 * kk + 7);
        let (gs, gc) = gate.sin_cos();
        let out_m = reach + 1.0;
        compound(
            site,
            &mut out,
            kk,
            to_site(yu, yv),
            to_site(yu + out_m * gc, yv + out_m * gs),
            houses,
            granary,
        );
        placed += houses + granary;
    }
    out
}

/// The lattice's lots from the centre outwards, ring by ring of the square spiral, each ring
/// in order round from its east side, so every lot after the first touches the one before.
fn spiral() -> impl Iterator<Item = (i64, i64)> {
    std::iter::once((0, 0)).chain((1i64..).flat_map(|r| {
        let mut ring: Vec<(i64, i64)> = (-r..=r)
            .flat_map(|i| (-r..=r).map(move |j| (i, j)))
            .filter(|&(i, j)| i.abs().max(j.abs()) == r)
            .collect();
        let angle =
            |&(i, j): &(i64, i64)| (j as f64).atan2(i as f64).rem_euclid(std::f64::consts::TAU);
        ring.sort_by(|a, b| angle(a).total_cmp(&angle(b)));
        ring
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;

    #[test]
    fn the_zones_follow_how_houses_were_built() {
        for (lat, lon, zone) in [
            (9.03, 38.74, Zone::Ethiopia),  // Addis Ababa
            (12.61, 37.47, Zone::Ethiopia), // Gondar
            (14.13, 38.72, Zone::Ethiopia), // Aksum
            (9.31, 42.12, Zone::Ethiopia),  // Harar
            (0.31, 32.58, Zone::Round),     // Kampala
            (-1.29, 36.82, Zone::Round),    // Nairobi
            (-28.5, 31.0, Zone::Round),     // Zululand
            (-20.27, 30.93, Zone::Round),   // Great Zimbabwe
            (12.0, 8.5, Zone::Round),       // Kano
            (-6.27, 14.25, Zone::Forest),   // Mbanza Kongo
            (-4.33, 15.31, Zone::Forest),   // Kinshasa
            (6.69, -1.62, Zone::Forest),    // Kumasi
            (6.34, 5.63, Zone::Forest),     // Benin City
            (7.38, 3.94, Zone::Forest),     // Ibadan
        ] {
            assert_eq!(Zone::at(lat, lon), zone, "{lat},{lon}");
        }
    }

    #[test]
    fn only_africa_takes_the_zones_families() {
        assert_eq!(
            family_for(ROW_FAMILY, latlon_to_geo(0.31, 32.58)),
            ROUND_FAMILY
        );
        assert_eq!(
            family_for(ROW_FAMILY, latlon_to_geo(9.03, 38.74)),
            ETHIOPIAN_FAMILY
        );
        assert_eq!(
            family_for(ROW_FAMILY, latlon_to_geo(-6.27, 14.25)),
            FOREST_FAMILY
        );
        // The Isthmus's early rows and Madagascar keep theirs.
        assert_eq!(
            family_for(ROW_FAMILY, latlon_to_geo(8.5, -80.0)),
            ROW_FAMILY
        );
        assert_eq!(
            family_for(ROW_FAMILY, latlon_to_geo(-18.9, 47.5)),
            ROW_FAMILY
        );
        assert_eq!(family_for("camps", latlon_to_geo(0.31, 32.58)), "camps");
    }

    #[test]
    fn square_houses_and_iron_come_in_the_twentieth_century() {
        for zone in [Zone::Round, Zone::Ethiopia, Zone::Forest] {
            for tier in [Tier::Hamlet, Tier::Village, Tier::Town] {
                for year in [1026, 1526, 1857, 1929, 1991, 2026] {
                    let s = Shares::at(zone, tier, YearsBp::of_year(year));
                    let sum = s.better + s.square + s.iron + s.concrete;
                    assert!(sum < 1.0, "{zone:?} {tier:?} {year}");
                    assert_eq!(s.iron > 0.0, year >= 1900, "{zone:?} {tier:?} {year}");
                    assert_eq!(s.concrete > 0.0, year >= 1960, "{zone:?} {tier:?} {year}");
                }
                let iron = |y| Shares::at(zone, tier, YearsBp::of_year(y)).iron;
                assert!(iron(2026) > iron(1929));
            }
        }
    }

    #[test]
    fn the_spiral_walks_from_lot_to_neighbouring_lot() {
        let lots: Vec<_> = spiral().take(200).collect();
        assert_eq!(lots[0], (0, 0));
        let mut seen = std::collections::HashSet::new();
        for w in lots.windows(2) {
            assert!(seen.insert(w[1]), "{:?} twice", w[1]);
            // Each lot shares a side, so a street corner, with one already laid.
            let touches = lots
                .iter()
                .take_while(|&&l| l != w[1])
                .any(|&(i, j)| (i - w[1].0).abs() + (j - w[1].1).abs() == 1);
            assert!(touches, "{:?}", w[1]);
        }
    }
}
