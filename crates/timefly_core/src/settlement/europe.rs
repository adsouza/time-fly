//! The town houses of Europe and of its colonies in North America and Australia from 1500
//! (Tony, 2026-12-23, on London in 1820: "most of the buildings looking like featureless boxes,
//! with nearly all the rest looking like identical low-rise blocks with central yards").
//!
//! Every European city from Rome's fall to 1850 built with the village's kit: walls of mud
//! plaster under thatch near the camera, mud-coloured cubes from 600 m and one flat box a street
//! block from 1 km; from 1850 to 1970 whitewashed blocks. Now a town there builds one of six
//! kinds of house ([`TownHouses`], by place and year), each with its own street grain
//! ([`TownHouses::grain`]), its kit family ([`TownHouses::family`]) and its mix of forms and
//! materials ([`mix`]):
//!
//! - **Jettied**: timber-framed houses, gable to the street, each storey out over the one below,
//!   under tile (thatch was banned in London from 1212 and went from the big towns' centres
//!   after their fires): the north until each country's own kind begins.
//! - **Georgian**: brick terraces, sash windows, parapets before slate roofs, more of them each
//!   decade after the Rebuilding Act of 1667 (Summerson 1945; Cruickshank & Burton 1990), stone
//!   in Scotland and the west; red brick in America.
//! - **Canal**: the Low Countries' and the Baltic ports' narrow brick houses behind stepped and
//!   necked gables.
//! - **Boulevard**: France's tall houses of pale stone and plaster under mansards, five and six
//!   storeys in Paris before Haussmann and to one cornice line after (Loyer 1988).
//! - **Rendered**: central and northern Europe's rendered houses under steep red tile, and the
//!   tenements of the later 19th century.
//! - **Southern**: Iberia's, Italy's, Provence's and Greece's rendered houses under low tile.
//!
//! A run of neighbouring houses shares a design, as a builder's terrace did, and most of a block
//! follows the block's own, so that the block's distant form ([`Layout::masses`]) keeps the
//! colour and the roof of the houses it stands in for.

use super::architecture::Design;
use super::city::Grain;
use super::layout::{
    Building, FORM_HOUSE, FORM_SHELTER, FormId, Layout, MATERIAL_BAKED_BRICK, MATERIAL_MONUMENT,
    MATERIAL_MUD_BRICK, MATERIAL_REED, MATERIAL_STONE, MaterialId,
};
use super::sites::seed_unit_at;
use super::{Site, SiteOrigin, Style, Tier};
use crate::deep_time::{YearCe, YearsBp};
use crate::geo::{GeoDir, geo_to_latlon, render_to_geo};

/// Brick terraces: stock brick, red brick and stucco under slate and tile, and dressed stone.
pub const GEORGIAN_FAMILY: &str = "georgian-brick";
/// The Low Countries' and the Baltic's brick under pantiles.
pub const CANAL_FAMILY: &str = "canal-brick";
/// The continent's stone, render and timber frame under zinc, slate and red tile.
pub const TOWN_FAMILY: &str = "european-town";

/// From this year the towns here build these houses; the medieval tradition's timber frame
/// (`architecture::medieval_europe`) before it.
pub const TOWN_HOUSES_FROM: YearCe = YearCe(1501.0);
/// London's Rebuilding Act, after which its houses are brick, and Britain's towns follow.
pub const BRICK_FROM: YearCe = YearCe(1667.0);

/// The kind of house a town builds (module docs).
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TownHouses {
    Jettied,
    Georgian,
    Canal,
    Boulevard,
    Rendered,
    Southern,
}

use TownHouses::*;

/// Whether (`lat`, `lon`) in degrees lies within `[south, north]` and `[west, east]`.
fn within(lat: f64, lon: f64, la: [f64; 2], lo: [f64; 2]) -> bool {
    (la[0]..=la[1]).contains(&lat) && (lo[0]..=lo[1]).contains(&lon)
}

/// Britain and Ireland.
fn british(lat: f64, lon: f64) -> bool {
    within(lat, lon, [49.9, 61.0], [-11.0, 1.0]) || within(lat, lon, [51.0, 61.0], [1.0, 1.8])
}

/// The settlers' North America, east of the Rockies, and Australia and New Zealand.
fn settlers(lat: f64, lon: f64) -> bool {
    within(lat, lon, [28.0, 50.0], [-100.0, -52.0])
        || within(lat, lon, [-48.0, -25.0], [113.0, 179.0])
}

/// The kind of house towns built at (`lat`, `lon`) in degrees and `year`, or `None` outside
/// Europe and its settlers' lands, before [`TOWN_HOUSES_FROM`] and in the present-day towns.
pub fn kind_at(lat: f64, lon: f64, year: YearCe) -> Option<TownHouses> {
    let metro = super::styles::METRO_FROM.date();
    if year < TOWN_HOUSES_FROM || year >= metro {
        return None;
    }
    if british(lat, lon) {
        return Some(if year < BRICK_FROM { Jettied } else { Georgian });
    }
    if settlers(lat, lon) {
        return Some(Georgian);
    }
    // North Africa, Istanbul and Anatolia, and the lands past the Dnieper keep their own
    // families.
    let africa = (lat < 36.0 && lon < -2.0) || (lat < 37.4 && (-2.0..11.5).contains(&lon));
    if !within(lat, lon, [34.5, 66.0], [-10.0, 31.0]) || africa || (lat < 42.2 && lon > 26.0) {
        return None;
    }
    let southern = (lat < 43.8 && lon < 3.3)
        || (lat < 44.6 && lon < 7.6)
        || (lat < 46.3 && (7.6..14.5).contains(&lon))
        || (lat < 44.0 && (14.5..18.0).contains(&lon))
        || lat < 42.2;
    if southern {
        return Some(Southern);
    }
    // The Low Countries, and the Hanse's ports on the North Sea and the Baltic.
    if within(lat, lon, [50.75, 53.7], [2.5, 7.1]) || within(lat, lon, [53.0, 54.8], [7.1, 21.0]) {
        return Some(Canal);
    }
    let (from, kind) = if lat < 51.1 && lon < 6.4 {
        (YearCe(1600.0), Boulevard)
    } else {
        (YearCe(1680.0), Rendered)
    };
    Some(if year < from { Jettied } else { kind })
}

/// The kind of house that still fills the old streets of a city at (`lat`, `lon`) in degrees
/// after [`kind_at`] ends in 1970: Europe rebuilt and kept its towns house by house, where the
/// settlers' cities cleared theirs. The new blocks among them are [`TownHouses::look`]'s.
/// Tony, 2026-12-23: "Berlin has a similar problem with all the buildings looking the same."
pub fn kept_at(lat: f64, lon: f64, year: YearCe) -> Option<TownHouses> {
    let metro = super::styles::METRO_FROM.date();
    if year < metro {
        return kind_at(lat, lon, year);
    }
    if settlers(lat, lon) && !british(lat, lon) {
        return None;
    }
    kind_at(lat, lon, LAST_OLD_YEAR)
}

/// A year whose towns are the ones [`kept_at`] keeps.
const LAST_OLD_YEAR: YearCe = YearCe(1950.0);

/// The families [`family_for`] takes over in a town: the village's timber and thatch, the
/// south's stone, and the modern blocks.
const REPLACED: [&str; 3] = ["european-timber", "mediterranean-stone", "modern"];

/// Whether `style` lays out towns of these houses.
fn builds(style: Style) -> bool {
    matches!(style, Style::Medieval | Style::Colonial | Style::Modern)
}

/// The family of a town whose family would be `row` at `geo` and `age` in `style`.
pub fn family_for(row: &'static str, geo: GeoDir, age: YearsBp, style: Style) -> &'static str {
    let (lat, lon) = geo_to_latlon(geo);
    // The colonies' stone towns are Spain's: their own houses stand round their own plazas.
    let kept = !REPLACED.contains(&row) || (style == Style::Colonial && row != REPLACED[0]);
    if kept || !builds(style) {
        return row;
    }
    kind_at(lat, lon, age.date()).map_or(row, TownHouses::family)
}

/// Whether `family` is one of the town-house kits.
pub fn town_family(family: &str) -> bool {
    [GEORGIAN_FAMILY, CANAL_FAMILY, TOWN_FAMILY].contains(&family)
}

/// The share of France's tall town houses under mansards in `year`, the rest under low roofs
/// of tile or zinc.
pub fn boulevard_mansards(year: YearCe) -> f64 {
    let by = |from: f64, to: f64| ((year.0 - from) / (to - from)).clamp(0.0, 1.0);
    0.2 + 0.25 * by(1650.0, 1800.0) + 0.4 * by(1850.0, 1880.0)
}

/// How a house is drawn.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Look {
    design: Design,
    material: MaterialId,
}

/// The first of `options` (each a share and a value) at which `roll` (in 0..1) falls, the
/// shares scaled to add up to 1.
fn weighted<T: Copy>(options: &[(f64, T)], roll: f64) -> T {
    let total: f64 = options.iter().map(|o| o.0).sum();
    let mut left = roll * total;
    for &(share, value) in options {
        left -= share;
        if left < 0.0 {
            return value;
        }
    }
    options[options.len() - 1].1
}

impl TownHouses {
    /// The kit family it builds with.
    pub fn family(self) -> &'static str {
        match self {
            Georgian => GEORGIAN_FAMILY,
            Canal => CANAL_FAMILY,
            Jettied | Boulevard | Rendered | Southern => TOWN_FAMILY,
        }
    }

    /// The city grain of its streets, from `base`, its style's: narrower lots and taller houses
    /// than the style's own, and a modern city's (from 1850) wider streets kept.
    pub fn grain(self, base: Grain, style: Style) -> Grain {
        let late = matches!(style, Style::Modern | Style::Metro);
        // Block, street, main street, frontage and depth, heights before 1850 and after.
        let (block_m, street_m, main_m, house_m, early_m, late_m) = match self {
            Jettied => (
                [110.0, 62.0],
                5.0,
                10.0,
                [6.5, 12.0],
                [8.5, 12.5],
                [8.5, 12.5],
            ),
            Georgian => (
                [116.0, 62.0],
                9.0,
                14.0,
                [6.2, 11.0],
                [9.5, 13.5],
                [9.0, 13.5],
            ),
            Canal => (
                [120.0, 66.0],
                8.0,
                14.0,
                [6.6, 14.0],
                [10.0, 14.5],
                [11.0, 16.0],
            ),
            Boulevard => (
                [92.0, 66.0],
                8.0,
                15.0,
                [11.0, 12.0],
                [13.0, 19.0],
                [16.5, 20.5],
            ),
            Rendered => (
                [104.0, 70.0],
                9.0,
                14.0,
                [11.0, 12.0],
                [9.5, 14.5],
                [13.5, 19.5],
            ),
            Southern => (
                [78.0, 58.0],
                5.0,
                10.0,
                [9.0, 12.0],
                [10.0, 15.5],
                [13.0, 19.0],
            ),
        };
        let (block_m, street_m, main_m) = if late || style == Style::Colonial {
            (base.block_m, base.street_m, base.main_m)
        } else {
            (block_m, street_m, main_m)
        };
        Grain {
            block_m,
            street_m,
            main_m,
            house_m,
            height_m: if late { late_m } else { early_m },
            form: FORM_HOUSE,
            material: MATERIAL_BAKED_BRICK,
            ..base
        }
    }

    /// The house a `design` roll and a `finish` roll (each in 0..1) give at (`lat`, `lon`) and
    /// `year`.
    fn look(self, lat: f64, lon: f64, year: YearCe, design: f64, finish: f64) -> Look {
        use Design::*;
        // From 0 at `from` to 1 at `to`.
        let by = |from: f64, to: f64| ((year.0 - from) / (to - from)).clamp(0.0, 1.0);
        let (design, material) = match self {
            Jettied => (
                weighted(&[(0.8, JettyHouse), (0.2, TerraceHouse)], design),
                weighted(&[(0.8, MATERIAL_REED), (0.2, MATERIAL_MUD_BRICK)], finish),
            ),
            Georgian => {
                let parapets = 0.3 + 0.45 * by(1707.0, 1800.0) - 0.3 * by(1850.0, 1890.0);
                let design = weighted(
                    &[(parapets, ParapetHouse), (1.0 - parapets, TerraceHouse)],
                    design,
                );
                let (stock, red, stucco, stone) = if settlers(lat, lon) {
                    (0.1, 0.75, 0.15, 0.0)
                } else if lat > 54.9 || (lat < 51.9 && (-3.2..-1.9).contains(&lon)) {
                    // Scotland and Northumberland; Bath, Bristol and the Cotswolds.
                    (0.0, 0.08, 0.12, 0.8)
                } else if (51.0..52.0).contains(&lat) && lon > -1.2 {
                    // London and the Thames: red brick gives way to grey and yellow stocks from
                    // the 1730s, stucco from Nash's day.
                    let stocks = by(1700.0, 1770.0);
                    let stucco = 0.02 + 0.16 * by(1770.0, 1830.0);
                    (0.15 + 0.6 * stocks, 0.83 - 0.65 * stocks, stucco, 0.0)
                } else {
                    (0.2, 0.65, 0.12, 0.08)
                };
                let material = weighted(
                    &[
                        (stock, MATERIAL_BAKED_BRICK),
                        (red, MATERIAL_MUD_BRICK),
                        (stucco, MATERIAL_REED),
                        (stone, MATERIAL_STONE),
                    ],
                    finish,
                );
                (design, material)
            }
            Canal => {
                let gables = 0.8 - 0.45 * by(1780.0, 1880.0);
                (
                    weighted(
                        &[(gables, GableHouse), (1.0 - gables, ParapetHouse)],
                        design,
                    ),
                    weighted(
                        &[
                            (0.62, MATERIAL_BAKED_BRICK),
                            (0.2, MATERIAL_MUD_BRICK),
                            (0.18, MATERIAL_REED),
                        ],
                        finish,
                    ),
                )
            }
            Boulevard => {
                let mansards = boulevard_mansards(year);
                (
                    weighted(
                        &[(mansards, MansardHouse), (1.0 - mansards, TileHouse)],
                        design,
                    ),
                    weighted(
                        &[(0.75, MATERIAL_BAKED_BRICK), (0.25, MATERIAL_STONE)],
                        finish,
                    ),
                )
            }
            Rendered => {
                let mansards = 0.12 + 0.2 * by(1850.0, 1890.0);
                (
                    weighted(
                        &[
                            (0.62, TerraceHouse),
                            (0.2, TileHouse),
                            (mansards, MansardHouse),
                        ],
                        design,
                    ),
                    weighted(&[(0.5, MATERIAL_MUD_BRICK), (0.5, MATERIAL_STONE)], finish),
                )
            }
            Southern => (
                TileHouse,
                weighted(&[(0.6, MATERIAL_MUD_BRICK), (0.4, MATERIAL_STONE)], finish),
            ),
        };
        Look { design, material }
    }

    /// [`Self::look`], and among them from 1945 the flat blocks that filled the bombed and
    /// cleared plots, in pale render: a third of the houses by 1975.
    fn look_with_new(self, lat: f64, lon: f64, year: YearCe, design: f64, finish: f64) -> Look {
        let new = NEW_SHARE * ((year.0 - 1945.0) / 30.0).clamp(0.0, 1.0);
        if design < new {
            let pale = if finish < 0.7 {
                MATERIAL_REED
            } else {
                MATERIAL_BAKED_BRICK
            };
            return Look {
                design: Design::ParapetHouse,
                material: pale,
            };
        }
        self.look(lat, lon, year, (design - new) / (1.0 - new), finish)
    }
}

const NEW_SHARE: f64 = 0.34;

/// The houses `site` builds at `age`: its district's, or a town's outside the recorded cities.
fn houses_of(site: &Site, age: YearsBp) -> Option<TownHouses> {
    match site.origin {
        SiteOrigin::Fabric(d) => d.town,
        SiteOrigin::Skyline(_) => None,
        _ if site.city || site.tier < Tier::MarketTown => None,
        _ => {
            let geo = render_to_geo(site.centre);
            let (lat, lon) = geo_to_latlon(geo);
            let kind = kind_at(lat, lon, age.date())?;
            let family = super::coverage::family_at(geo, age, site.tier, site.style);
            (family == kind.family()).then_some(kind)
        }
    }
}

const STREAM_BLOCK_DESIGN: u32 = 91;
const STREAM_BLOCK_FINISH: u32 = 92;
const STREAM_RUN: u32 = 93;
const STREAM_DESIGN: u32 = 94;
const STREAM_FINISH: u32 = 95;
const STREAM_ODD: u32 = 96;
/// How often a new terrace starts along a row: one house in this many.
const RUN_HOUSES: f64 = 5.0;
/// The share of runs built unlike their block.
const ODD_DESIGN: f64 = 0.4;
const ODD_FINISH: f64 = 0.3;
/// A town outside the recorded cities lays villages' plots: its houses stand at least this tall
/// (m), and grow by this share for their storeys of brick.
const SMALL_TOWN_LEAST_M: f32 = 6.5;
const SMALL_TOWN_RISE: f32 = 1.3;

/// Whether `b` is a plain dwelling, not a landmark or another module's form.
fn plain(b: &Building) -> bool {
    matches!(b.form, FORM_HOUSE | FORM_SHELTER) && b.material != MATERIAL_MONUMENT
}

/// Gives `site`'s plain houses their design and material, and each block's distant form the
/// block's own (module docs).
pub fn mix(site: &Site, age: YearsBp, out: &mut Layout) {
    let Some(kind) = houses_of(site, age) else {
        return;
    };
    let year = age.date();
    let (lat, lon) = geo_to_latlon(render_to_geo(site.centre));
    let unit = |stream: u32, k: usize| seed_unit_at(site.seed, stream, k as u64);
    let of_block = |k: usize| {
        let rolls = [STREAM_BLOCK_DESIGN, STREAM_BLOCK_FINISH].map(|s| unit(s, k));
        kind.look_with_new(lat, lon, year, rolls[0], rolls[1])
    };
    let small = !matches!(site.origin, SiteOrigin::Fabric(_));
    let places = super::variety::places(out, plain, |k| unit(STREAM_RUN, k) < 1.0 / RUN_HOUSES);
    for (b, at) in out.buildings.iter_mut().zip(places) {
        let Some(super::variety::Place { block_key, run, .. }) = at else {
            continue;
        };
        let mut look = of_block(block_key);
        let own = kind.look_with_new(
            lat,
            lon,
            year,
            unit(STREAM_DESIGN, run),
            unit(STREAM_FINISH, run),
        );
        if unit(STREAM_ODD, 2 * run) < ODD_DESIGN {
            look.design = own.design;
        }
        if unit(STREAM_ODD, 2 * run + 1) < ODD_FINISH {
            look.material = own.material;
        }
        b.form = look.design.form();
        b.material = look.material;
        if small {
            b.height_m = (b.height_m * SMALL_TOWN_RISE).max(SMALL_TOWN_LEAST_M);
        }
    }
    for (k, m) in out.masses.iter_mut().enumerate() {
        if plain(m) {
            let look = of_block(k);
            m.form = look.design.form();
            m.material = look.material;
        }
    }
}

/// Whether `form` is one of these town houses, which stand wall to wall along their street.
pub fn town_house(form: FormId) -> bool {
    use Design::*;
    matches!(
        Design::from_form(form),
        Some(
            TerraceHouse
                | ParapetHouse
                | GableHouse
                | JettyHouse
                | MansardHouse
                | TileHouse
                | BayHouse
                | BayPair
        )
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};
    use crate::settlement::city::{self, FabricDistrict as District, Surface};
    use crate::settlement::{KitId, Setting};
    use std::collections::BTreeMap;

    const LONDON: (f64, f64) = (51.51, -0.10);

    fn kind(at: (f64, f64), year: f64) -> Option<TownHouses> {
        kind_at(at.0, at.1, YearCe(year))
    }

    /// A district of `at` in `year`, all of it built, `core` of 255 from the edge.
    fn district(at: (f64, f64), year: f64, style: Style, core: u8, seed: u32) -> Site {
        let d = District {
            mask: (1 << 25) - 1,
            core,
            cell_m: 100.0,
            turn: 0.3,
            per_ha: 200.0,
            main: Surface::Setts,
            lanes: Surface::Cobbles,
            temple: None,
            bazaars: 0,
            port: false,
            carthage: false,
            atlas: None,
            play: None,
            hospital: None,
            school: None,
            worship: None,
            station: None,
            water_tower: false,
            homesteads: false,
            compact: false,
            town: kind(at, year),
        };
        Site {
            origin: SiteOrigin::Fabric(d),
            tier: Tier::Town,
            kit: KitId(0),
            centre: geo_to_render(latlon_to_geo(at.0, at.1)),
            seed,
            buildings: 600,
            city: false,
            farming: false,
            platform_top_m: None,
            setting: Setting::OPEN,
            style,
            room_m: None,
        }
    }

    fn lay(at: (f64, f64), year: i32, style: Style, core: u8, seed: u32) -> Layout {
        let site = district(at, f64::from(year), style, core, seed);
        crate::settlement::architecture::regional_layout(&site, YearsBp::of_year(year))
    }

    #[test]
    fn each_country_builds_its_own_houses_from_its_own_date() {
        let (paris, amsterdam) = ((48.86, 2.35), (52.37, 4.90));
        for (at, year, want) in [
            (LONDON, 1450.0, None),
            (LONDON, 1526.0, Some(Jettied)),
            (LONDON, 1666.0, Some(Jettied)),
            (LONDON, 1728.0, Some(Georgian)),
            (LONDON, 1929.0, Some(Georgian)),
            (LONDON, 1974.0, None),
            ((55.95, -3.19), 1820.0, Some(Georgian)),
            ((53.35, -6.26), 1820.0, Some(Georgian)),
            ((42.36, -71.06), 1776.0, Some(Georgian)),
            ((-33.87, 151.21), 1820.0, Some(Georgian)),
            (paris, 1526.0, Some(Jettied)),
            (paris, 1820.0, Some(Boulevard)),
            (amsterdam, 1526.0, Some(Canal)),
            (amsterdam, 1857.0, Some(Canal)),
            ((54.35, 18.65), 1776.0, Some(Canal)),
            ((48.21, 16.37), 1820.0, Some(Rendered)),
            ((52.52, 13.40), 1900.0, Some(Rendered)),
            ((41.90, 12.48), 1820.0, Some(Southern)),
            ((38.72, -9.14), 1776.0, Some(Southern)),
            ((40.42, -3.70), 1820.0, Some(Southern)),
            ((41.01, 28.98), 1820.0, None),
            ((36.80, 10.18), 1820.0, None),
            ((30.04, 31.24), 1820.0, None),
            ((35.68, 139.77), 1820.0, None),
            ((19.43, -99.13), 1820.0, None),
        ] {
            assert_eq!(kind(at, year), want, "{at:?} {year}");
        }
    }

    /// Tony, 2026-12-23: London in 1820 was boxes and identical blocks. No house of a district
    /// is a plain one, no design or material is all of them, and the blocks' distant forms are
    /// town houses' of more than one material and many sizes and heights.
    /// Europe's cities keep their old houses among the new blocks after 1970; the settlers' do
    /// not.
    #[test]
    fn europes_cities_keep_their_town_houses() {
        for (lat, lon) in [(52.52, 13.4), (48.86, 2.35), (51.51, -0.12), (41.9, 12.5)] {
            for year in [1974.0, 2026.0] {
                let kept = kept_at(lat, lon, YearCe(year));
                assert!(kept.is_some(), "{lat} {lon}");
                assert_eq!(kept, kind_at(lat, lon, LAST_OLD_YEAR));
                assert_eq!(kind_at(lat, lon, YearCe(year)), None);
            }
        }
        for (lat, lon) in [(41.88, -87.63), (-33.87, 151.2), (35.68, 139.7)] {
            assert_eq!(kept_at(lat, lon, YearCe(1974.0)), None);
        }
    }

    #[test]
    fn london_in_1820_is_terraces_of_many_kinds() {
        for seed in 0..12 {
            let out = lay(LONDON, 1820, Style::Medieval, 180, seed);
            let mut designs = BTreeMap::new();
            let mut materials = BTreeMap::new();
            for b in &out.buildings {
                let church = b.form == Design::ParishChurch.form();
                assert!(town_house(b.form) || church, "{:?}", b.form);
                if !church {
                    *designs.entry(b.form.0).or_insert(0usize) += 1;
                    *materials.entry(b.material.0).or_insert(0usize) += 1;
                }
            }
            let houses: usize = designs.values().sum();
            assert!(houses > 400, "{houses}");
            for shares in [&designs, &materials] {
                assert!(shares.len() >= 2, "{shares:?}");
                assert!(
                    shares.values().all(|&n| n * 100 < houses * 92),
                    "{shares:?}"
                );
            }
            assert!(out.masses.iter().all(|m| town_house(m.form)));
            let spread = |of: fn(&Building) -> f64| {
                let all = out.masses.iter().map(of);
                let (lo, hi) = all.fold((f64::MAX, 0.0), |(a, b): (f64, f64), v| {
                    (a.min(v), b.max(v))
                });
                hi / lo
            };
            assert!(spread(|m| m.footprint.half[0] * m.footprint.half[1]) > 2.5);
            assert!(spread(|m| f64::from(m.height_m)) > 1.15);
        }
    }

    /// Most of a block's houses share the design and the material of its distant form, so it
    /// keeps its look as the camera draws away.
    #[test]
    fn a_blocks_distant_form_looks_like_most_of_its_houses() {
        let (mut same, mut all) = ([0, 0], 0);
        for seed in 0..12 {
            let out = lay(LONDON, 1820, Style::Medieval, 150, seed);
            for m in &out.masses {
                for b in &out.buildings {
                    let [x, z] = b.footprint.centre;
                    if town_house(b.form) && m.footprint.contains(x, z, 0.0) {
                        all += 1;
                        same[0] += usize::from(b.form == m.form);
                        same[1] += usize::from(b.material == m.material);
                    }
                }
            }
        }
        assert!(same.iter().all(|&n| n * 10 > all * 6), "{same:?} of {all}");
    }

    /// Terraces stand unbroken: a house's party walls meet its neighbour's, its front faces the
    /// street, and none overlap.
    #[test]
    fn terraces_are_unbroken_and_face_their_streets() {
        for (at, core) in [(LONDON, 30), (LONDON, 230), ((48.86, 2.35), 200)] {
            let out = lay(at, 1820, Style::Medieval, core, 3);
            let houses: Vec<_> = out
                .buildings
                .iter()
                .filter(|b| town_house(b.form))
                .collect();
            let (mut joined, mut behind) = (0, 0);
            for b in &houses {
                let f = &b.footprint;
                let m = out
                    .masses
                    .iter()
                    .find(|m| m.footprint.contains(f.centre[0], f.centre[1], 0.0))
                    .expect("a block");
                // Its front (+z) lies on the block's edge: the block's own size that way.
                let (s, c) = f.yaw.sin_cos();
                let front = [
                    f.centre[0] + (f.half[1] + 0.5) * s,
                    f.centre[1] + (f.half[1] + 0.5) * c,
                ];
                // The ranges in the yards stand within their block, lower than its houses.
                if m.footprint.contains(front[0], front[1], 0.0) {
                    assert!(b.height_m < m.height_m);
                    behind += 1;
                }
                let next = houses.iter().any(|n| {
                    let [x, z] = f.to_local(n.footprint.centre[0], n.footprint.centre[1]);
                    let gap = x.abs() - f.half[0] - n.footprint.half[0];
                    z.abs() < 0.1 && (0.0..0.1).contains(&gap)
                });
                joined += usize::from(next);
            }
            assert!((1..houses.len() * 2 / 5).contains(&behind), "{behind}");
            assert!(
                joined * 100 > houses.len() * 97,
                "{joined} of {}",
                houses.len()
            );
        }
    }

    /// The heart of a big town has a church in nearly every district, its spire over the roofs.
    #[test]
    fn churches_stand_over_the_roofs() {
        let mut churches = 0;
        for seed in 0..60 {
            let out = lay(LONDON, 1820, Style::Medieval, 230, seed);
            let tallest = out
                .buildings
                .iter()
                .filter(|b| town_house(b.form))
                .fold(0.0f32, |h, b| h.max(b.height_m));
            for b in &out.buildings {
                if b.form == Design::ParishChurch.form() {
                    churches += 1;
                    assert!(b.height_m > 1.4 * tallest, "{} {tallest}", b.height_m);
                }
            }
        }
        assert!((36..=60).contains(&churches), "{churches}");
    }

    /// The edge of the city keeps rows with gardens behind them, not gaps in every terrace; its
    /// centre is built up and its blocks cut by alleys.
    #[test]
    fn the_edge_is_open_and_the_centre_is_cut_by_alleys() {
        let mean = |core: u8, of: fn(&Layout) -> usize| {
            (0..16)
                .map(|seed| of(&lay(LONDON, 1820, Style::Medieval, core, seed)))
                .sum::<usize>() as f64
                / 16.0
        };
        let houses = |l: &Layout| l.buildings.len();
        assert!(mean(230, houses) > 1.3 * mean(20, houses));
        let blocks = |l: &Layout| l.masses.len();
        assert!(mean(230, blocks) > 1.5 * mean(20, blocks));
    }

    #[test]
    fn paris_grows_taller_and_takes_mansards_after_1850() {
        let look = |year, style| {
            let (mut mansards, mut height, mut n) = (0, 0.0, 0);
            for seed in 0..8 {
                for b in lay((48.86, 2.35), year, style, 128, seed).buildings {
                    if town_house(b.form) {
                        n += 1;
                        height += b.height_m;
                        mansards += usize::from(b.form == Design::MansardHouse.form());
                    }
                }
            }
            (mansards as f32 / n as f32, height / n as f32)
        };
        let (before, after) = (look(1820, Style::Medieval), look(1900, Style::Modern));
        assert!((0.25..0.65).contains(&before.0), "{before:?}");
        assert!(
            after.0 > 0.7 && after.1 > before.1 + 1.5,
            "{after:?} {before:?}"
        );
    }

    /// The families follow the kinds, only in towns and only where the region's own family was
    /// one of those replaced.
    #[test]
    fn towns_take_their_kinds_family_and_villages_keep_theirs() {
        use crate::settlement::coverage::family_at;
        let at = |(lat, lon): (f64, f64), year, tier, style| {
            family_at(latlon_to_geo(lat, lon), YearsBp::of_year(year), tier, style)
        };
        let london = |year, tier, style| at(LONDON, year, tier, style);
        assert_eq!(london(1820, Tier::Town, Style::Medieval), GEORGIAN_FAMILY);
        assert_eq!(london(1929, Tier::Town, Style::Modern), GEORGIAN_FAMILY);
        assert_eq!(london(1600, Tier::Town, Style::Medieval), TOWN_FAMILY);
        assert_eq!(london(1450, Tier::Town, Style::Medieval), "european-timber");
        assert_eq!(
            london(1820, Tier::Village, Style::Medieval),
            "european-timber"
        );
        assert_eq!(london(2026, Tier::Town, Style::Metro), "metro");
        let mexico = (19.43, -99.13);
        assert_eq!(
            at(mexico, 1820, Tier::Town, Style::Colonial),
            "mediterranean-stone"
        );
    }

    /// Every other district is laid as before: only a European town house district reads this
    /// module.
    #[test]
    fn other_cities_keep_their_houses() {
        for (at, style) in [
            ((35.68, 139.77), Style::Machi),
            ((41.01, 28.98), Style::Medina),
            ((19.43, -99.13), Style::Colonial),
        ] {
            let site = district(at, 1820.0, style, 150, 5);
            let before = city::layout(&site).expect("a city district");
            let mut after = before.clone();
            mix(&site, YearsBp::of_year(1820), &mut after);
            assert_eq!(before.buildings, after.buildings);
            assert_eq!(before.masses, after.masses);
        }
    }
}
