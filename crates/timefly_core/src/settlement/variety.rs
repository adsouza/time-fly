//! The mix of houses in every recorded city (Tony, 2026-12-23, after London and Berlin came out
//! as one house repeated: "Could there be a general fix for this class of problem so we don't
//! need to address it individually for each city?").
//!
//! A city district's grid gives every house its style's one form and one material
//! (`city::fabric`). Europe's town houses ([`super::europe`]) and a few regions' villages mix
//! their own; every other tradition takes its mix from the one table here ([`ways`]): the
//! shares of its houses built each way, by kit family, style and year. `agreement_tests` reads
//! every recorded city at every stop and fails where one way of building is nearly all of it,
//! so a new family or style without a row shows at once.
//!
//! - A run of neighbours is often built alike, and most of a block follows the block's own way,
//!   as in [`super::europe`] ([`places`]).
//! - A block's distant form takes the way of one of its own houses, so the blocks seen from
//!   afar hold each way in the houses' own shares ([`distant`]).

use super::architecture::Design;
use super::layout::{
    Building, FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_SHELTER, FormId, Layout, MATERIAL_BAKED_BRICK,
    MATERIAL_MONUMENT, MATERIAL_MUD_BRICK, MATERIAL_REED, MATERIAL_STONE, MaterialId,
};
use super::sites::seed_unit_at;
use super::{Site, SiteOrigin, Style, Tier, europe};
use crate::deep_time::{YearCe, YearsBp};
use crate::geo::{geo_to_latlon, render_to_geo};

/// One way of building: its share of the houses, its form and material, and its height against
/// the plot's.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Way {
    pub share: f64,
    pub form: FormId,
    pub material: MaterialId,
    pub rise: f32,
}

const COURT: FormId = FORM_COURTYARD_HOUSE;
const HOUSE: FormId = FORM_HOUSE;
const SHED: FormId = FORM_SHELTER;
const BRICK: MaterialId = MATERIAL_BAKED_BRICK;
const MUD: MaterialId = MATERIAL_MUD_BRICK;
const REED: MaterialId = MATERIAL_REED;
/// A family's fifth finish: lime, paint or boards (`kits.json`'s `dressed_stone`).
const FINE: MaterialId = MATERIAL_STONE;

/// Stands in a row for the region's own house (`architecture`'s: a Hanok, a wind-towered
/// house), or its style's plain one where it has none.
const OWN: FormId = FormId(u16::MAX);

const fn way(share: f64, form: FormId, material: MaterialId, rise: f32) -> Way {
    Way {
        share,
        form,
        material,
        rise,
    }
}

/// How often brick, render and pale stone or concrete face the walls of an ordinary modern
/// building, adding up to 1.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Walls {
    pub brick: f64,
    pub render: f64,
    pub stone: f64,
}

impl Walls {
    /// The walls of the towns at (`lat`, `lon`) in degrees since 1970.
    pub fn at(lat: f64, lon: f64) -> Self {
        let walls = |brick: f64, render: f64| Self {
            brick,
            render,
            stone: 1.0 - brick - render,
        };
        let within = |la: [f64; 2], lo: [f64; 2]| {
            (la[0]..=la[1]).contains(&lat) && (lo[0]..=lo[1]).contains(&lon)
        };
        if within([49.9, 61.0], [-11.0, 1.8]) || within([50.7, 58.0], [2.5, 12.6]) {
            // Britain and Ireland, the Low Countries, the German coast and Denmark.
            walls(0.6, 0.3)
        } else if within([24.0, 60.0], [-130.0, -52.0]) || within([-48.0, -10.0], [110.0, 180.0]) {
            // Anglo-America, Australia and New Zealand.
            walls(0.62, 0.23)
        } else if within([34.0, 72.0], [-10.0, 45.0]) {
            walls(0.22, 0.6)
        } else if within([18.0, 54.0], [73.0, 146.0]) && !within([18.0, 28.0], [73.0, 97.0]) {
            // China, Korea and Japan: tile, concrete and render.
            walls(0.18, 0.5)
        } else if within([5.0, 37.0], [60.0, 97.0]) {
            walls(0.3, 0.55)
        } else if within([-56.0, 24.0], [-118.0, -34.0]) {
            walls(0.35, 0.5)
        } else {
            walls(0.2, 0.58)
        }
    }

    /// The wall a `roll` (in 0..1) gives.
    pub fn pick(self, roll: f64) -> MaterialId {
        if roll < self.brick {
            BRICK
        } else if roll < self.brick + self.render {
            MUD
        } else {
            FINE
        }
    }
}

/// The wall of an ordinary modern building mapped at (`lat`, `lon`) in degrees, the same from
/// every region.
pub fn mapped_wall(lat: f64, lon: f64) -> MaterialId {
    // To about a metre: each building's own.
    let at = [lat, lon].map(|v| (v * 1e5).round() as i32);
    let roll = f64::from(crate::region::noise::hash3([at[0], at[1], 0], 0x3A11_5EED))
        / f64::from(u32::MAX);
    Walls::at(lat, lon).pick(roll)
}

/// The ways the cities of `family` in `style` build at (`lat`, `lon`) in degrees and `year`,
/// empty where another module has mixed them. `dense` is a crowded modern district's
/// ([`super::city::fabric::District::dense`]).
pub fn ways(family: &str, style: Style, dense: bool, year: YearCe, lat: f64, lon: f64) -> Vec<Way> {
    match family {
        "metro" | "modern" | "metro-dense" => present_day(family, style, dense, lat, lon),
        "mediterranean-stone" | "european-timber" => european(family, style, year),
        _ => regional(family, style, year),
    }
}

/// The present day's: brick, render and stone by country, or a market town's houses.
fn present_day(family: &str, style: Style, dense: bool, lat: f64, lon: f64) -> Vec<Way> {
    use Design::*;
    match family {
        _ if style == Style::Medina => earthen(),
        _ if dense => vec![
            way(0.42, HOUSE, BRICK, 1.0),
            way(0.3, HOUSE, MUD, 0.95),
            way(0.28, HOUSE, FINE, 1.12),
        ],
        "metro" => {
            let w = Walls::at(lat, lon);
            vec![
                way(0.6 * w.brick, HOUSE, BRICK, 1.0),
                way(0.4 * w.brick, ParapetHouse.form(), BRICK, 0.9),
                way(0.55 * w.render, HOUSE, MUD, 1.1),
                way(0.45 * w.render, TileHouse.form(), MUD, 0.85),
                way(w.stone, HOUSE, FINE, 1.25),
            ]
        }
        "modern" => vec![
            way(0.3, HOUSE, BRICK, 1.0),
            way(0.24, HOUSE, MUD, 1.0),
            way(0.17, TileHouse.form(), BRICK, 1.1),
            way(0.14, ParapetHouse.form(), MUD, 1.15),
            way(0.15, HOUSE, FINE, 1.0),
        ],
        _ => Vec::new(),
    }
}

/// Europe's before its town houses, and the lands' that build like its south.
fn european(family: &str, style: Style, year: YearCe) -> Vec<Way> {
    use Design::*;
    let homesteads = homesteads(style);
    match family {
        "mediterranean-stone" if homesteads => vec![
            way(0.45, HOUSE, REED, 0.95),
            way(0.3, HOUSE, BRICK, 1.0),
            way(0.25, HOUSE, MUD, 1.0),
        ],
        "mediterranean-stone" if style == Style::Lagoon => vec![
            way(0.36, HOUSE, FINE, 1.1),
            way(0.34, HOUSE, BRICK, 1.0),
            way(0.3, HOUSE, MUD, 0.92),
        ],
        "mediterranean-stone" if matches!(style, Style::Castrum | Style::Hippodamian) => vec![
            way(0.32, COURT, BRICK, 1.0),
            way(0.2, COURT, MUD, 0.95),
            way(0.18, COURT, FINE, 1.05),
            way(0.16, HOUSE, BRICK, 1.3),
            way(0.14, HOUSE, MUD, 1.1),
        ],
        "mediterranean-stone" => vec![
            way(0.3, HOUSE, MUD, 1.05),
            way(0.22, HOUSE, FINE, 1.15),
            way(0.18, HOUSE, BRICK, 1.25),
            way(0.18, COURT, MUD, 0.95),
            way(0.12, COURT, FINE, 1.05),
        ],
        "european-timber" if style == Style::Castrum => vec![
            way(0.4, COURT, BRICK, 1.0),
            way(0.35, SHED, BRICK, 1.0),
            way(0.25, SHED, MUD, 0.95),
        ],
        "european-timber" => {
            // Jettied storeys spread with the towns' timber frames from the mid 13th century.
            let jetties = if year >= 1250.0 { 0.12 } else { 0.0 };
            vec![
                way(0.36 - jetties, SHED, MUD, 1.0),
                way(0.24, SHED, BRICK, 1.12),
                way(0.18, SHED, REED, 0.95),
                way(0.22 - jetties / 2.0, SHED, FINE, 1.15),
                way(jetties, JettyHouse.form(), BRICK, 1.25),
                way(jetties / 2.0, JettyHouse.form(), FINE, 1.25),
            ]
        }
        // Japan's towns before its own family: board-roofed and thatched houses.
        _ => Vec::new(),
    }
}

/// Every other tradition's.
fn regional(family: &str, style: Style, year: YearCe) -> Vec<Way> {
    let homesteads = homesteads(style);
    match family {
        "near-east-mud-brick" if homesteads => vec![
            way(0.5, HOUSE, MUD, 1.0),
            way(0.28, HOUSE, FINE, 1.15),
            way(0.22, SHED, REED, 0.9),
        ],
        "near-east-mud-brick" | "egyptian-mud-brick" => earthen(),
        "south-asian-village" => vec![
            way(0.26, COURT, MUD, 1.0),
            way(0.16, COURT, FINE, 1.15),
            way(0.2, SHED, BRICK, 1.0),
            way(0.16, SHED, REED, 0.95),
            way(0.12, HOUSE, MUD, 1.2),
            way(0.1, HOUSE, FINE, 1.45),
        ],
        "south-asian-brick" | "south-asian-brick-wet" => vec![
            way(0.2, COURT, MUD, 1.0),
            way(0.15, COURT, FINE, 1.15),
            way(0.22, SHED, BRICK, 1.1),
            way(0.12, SHED, REED, 1.0),
            way(0.09, SHED, MUD, 0.95),
            way(0.22, HOUSE, FINE, 1.6),
        ],
        "chinese-earth-timber" if style == Style::Machi => vec![
            way(0.5, OWN, BRICK, 1.0),
            way(0.3, HOUSE, MUD, 0.95),
            way(0.2, HOUSE, FINE, 1.05),
        ],
        "chinese-earth-timber" => vec![
            // A hall fills its lot under one roof, so it stands tall enough to show its walls.
            way(0.26, OWN, BRICK, 1.4),
            way(0.29, COURT, BRICK, 1.0),
            way(0.23, COURT, FINE, 0.95),
            way(0.1, HOUSE, FINE, 1.4),
            way(0.08, HOUSE, BRICK, 1.3),
            way(0.04, HOUSE, MUD, 1.0),
        ],
        "japanese-timber" => {
            // Its tile spread by date (`japan::mix`); the white storehouses with it.
            let tile = super::japan::tile_share(true, year.age());
            vec![
                way(0.55 * tile, SHED, BRICK, 1.0),
                way(0.27 * tile, SHED, FINE, 1.12),
                way(0.18 * tile, COURT, BRICK, 1.05),
                way(0.6 * (1.0 - tile), SHED, REED, 0.95),
                way(0.4 * (1.0 - tile), HOUSE, MUD, 1.0),
            ]
        }
        "ottoman-timber" => vec![
            way(0.26, HOUSE, BRICK, 1.2),
            way(0.26, HOUSE, MUD, 1.2),
            way(0.2, HOUSE, FINE, 1.3),
            way(0.18, COURT, MUD, 1.0),
            way(0.1, COURT, BRICK, 1.0),
        ],
        "american-adobe-stone" => vec![
            way(0.4, HOUSE, MUD, 1.0),
            way(0.22, COURT, FINE, 1.1),
            way(0.2, COURT, BRICK, 1.05),
            way(0.18, HOUSE, REED, 0.9),
        ],
        "steppe-yurt" => vec![
            way(0.45, HOUSE, MUD, 1.0),
            way(0.25, HOUSE, REED, 0.95),
            way(0.3, COURT, FINE, 1.1),
        ],
        "asian-stilts" if style == Style::Wards => vec![
            way(0.45, HOUSE, MUD, 1.0),
            way(0.3, HOUSE, FINE, 1.1),
            way(0.25, HOUSE, BRICK, 1.1),
        ],
        "caribbean-timber" => vec![
            way(0.3, SHED, MUD, 1.0),
            way(0.35, SHED, BRICK, 1.1),
            way(0.25, SHED, FINE, 1.15),
            way(0.1, SHED, REED, 0.9),
        ],
        "pacific-colonial" => vec![
            way(0.4, HOUSE, BRICK, 1.0),
            way(0.3, HOUSE, MUD, 1.05),
            way(0.3, HOUSE, FINE, 1.1),
        ],
        "african-homestead" | "african-forest" | "ethiopian-highland" => vec![
            way(0.46, HOUSE, MUD, 1.0),
            way(0.3, HOUSE, BRICK, 1.08),
            way(0.24, HOUSE, REED, 0.92),
        ],
        "malagasy-highland-brick" => vec![
            way(0.45, HOUSE, BRICK, 1.0),
            way(0.3, HOUSE, MUD, 0.9),
            way(0.25, HOUSE, REED, 0.95),
        ],
        "russian-izba" | "east-slavic-khata" => vec![
            way(0.4, SHED, MUD, 1.0),
            way(0.3, SHED, REED, 0.92),
            way(0.3, SHED, FINE, 1.12),
        ],
        _ => Vec::new(),
    }
}

fn homesteads(style: Style) -> bool {
    matches!(style, Style::Homesteads | Style::Kampong | Style::Ring)
}

/// The families whose own modules mix their houses by date: their rows here are only for the
/// years when those give nearly every house the one look.
const MIXED_BY_DATE: [&str; 6] = [
    "african-homestead",
    "african-forest",
    "ethiopian-highland",
    "malagasy-highland-brick",
    "russian-izba",
    "east-slavic-khata",
];
/// The share of a district's houses built one way past which they look alike.
const ALIKE: f64 = 0.62;

/// The share of `out`'s ordinary houses built its commonest way.
fn alike(out: &Layout) -> f64 {
    let mut counts: Vec<((FormId, MaterialId), usize)> = Vec::new();
    let mut houses = 0;
    for b in out.buildings.iter().filter(|b| plain(b)) {
        houses += 1;
        let look = (b.form, b.material);
        match counts.iter_mut().find(|(way, _)| *way == look) {
            Some((_, n)) => *n += 1,
            None => counts.push((look, 1)),
        }
    }
    let most = counts.iter().map(|&(_, n)| n).max().unwrap_or(0);
    most as f64 / f64::from(houses.max(1))
}

/// Puts the region's `own` house into `ways`: in the row's place for it, or as a share of the
/// houses beside the row's.
fn with_own(ways: &mut Vec<Way>, own: Option<FormId>, plot: FormId) {
    let named = ways.iter().any(|w| w.form == OWN);
    for w in ways.iter_mut().filter(|w| w.form == OWN) {
        w.form = own.unwrap_or(plot);
    }
    if !named && let Some(own) = own {
        // A wind tower is the mark of a richer house.
        let share = if own == Design::WindTower.form() {
            0.35
        } else {
            0.46
        };
        for w in ways.iter_mut() {
            w.share *= 1.0 - share;
        }
        ways.push(way(share, own, MUD, 1.0));
    }
}

/// The flat-roofed towns of North Africa and the Middle East: courtyard houses, and blocks of
/// rooms of two and three storeys on the smaller plots between them.
fn earthen() -> Vec<Way> {
    vec![
        way(0.32, COURT, MUD, 1.0),
        way(0.14, COURT, BRICK, 1.1),
        way(0.14, COURT, FINE, 1.1),
        way(0.2, HOUSE, MUD, 1.35),
        way(0.1, HOUSE, BRICK, 1.6),
        way(0.1, HOUSE, FINE, 1.45),
    ]
}

/// The way of `ways` on which `roll` (in 0..1) falls, by their shares.
fn pick(ways: &[Way], roll: f64) -> Way {
    let total: f64 = ways.iter().map(|w| w.share).sum();
    let mut left = roll * total;
    for w in ways {
        left -= w.share;
        if left < 0.0 {
            return *w;
        }
    }
    ways[ways.len() - 1]
}

/// Whether `design` is a region's own ordinary house.
fn dwelling(design: Design) -> bool {
    use Design::*;
    matches!(
        design,
        ChineseHouse
            | Hanok
            | Minka
            | TimberFrame
            | SahelHouse
            | WindTower
            | Kancha
            | Turf
            | Longhouse
            | MayaHouse
            | MayaRange
    )
}

/// Whether `b` is an ordinary dwelling of a city's grid, not a landmark.
fn plain(b: &Building) -> bool {
    b.material != MATERIAL_MONUMENT
        && (matches!(b.form, FORM_COURTYARD_HOUSE | FORM_HOUSE | FORM_SHELTER)
            || Design::from_form(b.form).is_some_and(dwelling))
}

/// How often a new run of houses built alike starts along a row: one house in this many.
const RUN_HOUSES: f64 = 5.0;

/// Where a house stands: its block among the layout's [`Layout::masses`] (`None` off them) and
/// the first house of its run.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Place {
    pub block: Option<usize>,
    /// The number that stands for its block in the seed's streams.
    pub block_key: usize,
    pub run: usize,
}

/// The place of each house of `out` that `counts`, `new_run` telling whether house `k` starts a
/// run.
pub(super) fn places(
    out: &Layout,
    counts: impl Fn(&Building) -> bool,
    new_run: impl Fn(usize) -> bool,
) -> Vec<Option<Place>> {
    let (mut run, mut in_block, mut key) = (0, None, usize::MAX);
    let place = |(k, b): (usize, &Building)| {
        if !counts(b) {
            return None;
        }
        // The houses follow their blocks' order, so the last house's block is tried first.
        let [x, z] = b.footprint.centre;
        let holds = |m: &Building| m.footprint.contains(x, z, 0.0);
        let block = in_block
            .filter(|&at: &usize| out.masses.get(at).is_some_and(holds))
            .or_else(|| out.masses.iter().position(holds));
        let block_key = block.unwrap_or(k / 8);
        if block_key != key || new_run(k) {
            run = k;
        }
        (in_block, key) = (block, block_key);
        Some(Place {
            block,
            block_key,
            run,
        })
    };
    out.buildings.iter().enumerate().map(place).collect()
}

const STREAM_BLOCK: u32 = 101;
const STREAM_RUN: u32 = 102;
const STREAM_WAY: u32 = 103;
const STREAM_ODD: u32 = 104;
const STREAM_STANDS_FOR: u32 = 105;
/// The share of runs built unlike their block.
const ODD: f64 = 0.55;

/// Gives the houses of a recorded city's district `site` their mix at `age` (module docs).
pub fn mix(site: &Site, age: YearsBp, out: &mut Layout) {
    let SiteOrigin::Fabric(d) = site.origin else {
        return;
    };
    // Europe's town houses and the Maya's patio groups have mixed their own.
    if d.town.is_some() || super::maya::patios(site) {
        return;
    }
    let geo = render_to_geo(site.centre);
    let (lat, lon) = geo_to_latlon(geo);
    let family = super::coverage::family_at(geo, age, Tier::Town, site.style);
    let mut ways = ways(
        family,
        site.style,
        d.dense(site.style),
        age.date(),
        lat,
        lon,
    );
    if MIXED_BY_DATE.contains(&family) && alike(out) <= ALIKE {
        ways.clear();
    }
    let houses = || out.buildings.iter().filter(|b| plain(b));
    let own = houses()
        .map(|b| b.form)
        .find(|&form| Design::from_form(form).is_some());
    if let Some(plot) = houses().next().map(|b| b.form)
        && !ways.is_empty()
    {
        with_own(&mut ways, own, plot);
    }
    let unit = |stream: u32, k: usize| seed_unit_at(site.seed, stream, k as u64);
    let places = places(out, plain, |k| unit(STREAM_RUN, k) < 1.0 / RUN_HOUSES);
    if !ways.is_empty() {
        let (houses, masses) = (&mut out.buildings, &out.masses);
        for (b, at) in houses.iter_mut().zip(&places) {
            let Some(at) = at else { continue };
            let own = unit(STREAM_ODD, at.run) < ODD;
            let way = pick(
                &ways,
                if own {
                    unit(STREAM_WAY, at.run)
                } else {
                    unit(STREAM_BLOCK, at.block_key)
                },
            );
            b.form = way.form;
            b.material = way.material;
            b.height_m *= way.rise;
            if europe::town_house(way.form)
                && let Some(block) = at.block
            {
                face_street(b, &masses[block]);
            }
        }
    }
    distant(&places, unit, out);
}

/// Turns `b` so its front (+z) looks away from the middle of its `block`.
fn face_street(b: &mut Building, block: &Building) {
    let [x, z] = block.footprint.centre;
    let [_, inward] = b.footprint.to_local(x, z);
    if inward > 0.0 {
        b.footprint.yaw += std::f64::consts::PI;
    }
}

/// Gives each block's distant form the way of one of its houses, and their new mean height.
fn distant(places: &[Option<Place>], unit: impl Fn(u32, usize) -> f64, out: &mut Layout) {
    let mut held: Vec<Vec<usize>> = vec![Vec::new(); out.masses.len()];
    for (k, at) in places.iter().enumerate() {
        if let Some(block) = at.and_then(|at| at.block) {
            held[block].push(k);
        }
    }
    for (j, (m, held)) in out.masses.iter_mut().zip(&held).enumerate() {
        if held.is_empty() || !plain(m) {
            continue;
        }
        let one = (unit(STREAM_STANDS_FOR, j) * held.len() as f64) as usize;
        let b = &out.buildings[held[one.min(held.len() - 1)]];
        m.form = b.form;
        m.material = b.material;
        let sum: f32 = held.iter().map(|&k| out.buildings[k].height_m).sum();
        m.height_m = sum / held.len() as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_add_up_and_follow_their_shares() {
        for (lat, lon) in [(51.5, -0.1), (52.5, 13.4), (40.7, -74.0), (35.7, 139.7)] {
            let w = Walls::at(lat, lon);
            assert!(w.stone > 0.0 && w.brick > 0.0 && w.render > 0.0);
            assert_eq!(w.pick(0.0), BRICK);
            assert_eq!(w.pick(w.brick + 0.5 * w.render), MUD);
            assert_eq!(w.pick(0.999), FINE);
        }
        // Berlin renders most of its walls, and one building always has the same one.
        let at = |k: i32| mapped_wall(52.5 + f64::from(k) * 1.3e-4, 13.4 + f64::from(k % 7) * 2e-4);
        let render = (0..2000).filter(|&k| at(k) == MUD).count();
        assert!((1000..1400).contains(&render), "{render}");
        assert_eq!(at(5), at(5));
    }

    #[test]
    fn a_pick_follows_the_shares() {
        let ways = earthen();
        let n = 1000;
        let courts = (0..n)
            .filter(|&k| pick(&ways, (f64::from(k) + 0.5) / f64::from(n)).form == COURT)
            .count();
        assert!((590..=610).contains(&courts), "{courts}");
    }
}
