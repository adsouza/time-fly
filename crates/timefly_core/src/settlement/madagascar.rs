//! Madagascar's villages and towns (owner's bug shot, 2026-12-16: a present-day town in the
//! Betsileo highlands near Ambositra drawn as a grid of identical flat-roofed courtyard blocks,
//! the Harappan town's, in the Southeast Asian stilt family's timber).
//!
//! The island has no courtyard-house tradition. Its houses are rectangular under a steep
//! gable, and how they were built went by region and, in the highlands, by date (Acquier 1997;
//! Nativel 2005; Kus & Raharijaona 2000; Oliver 1997):
//!
//! - **The highlands** (Imerina, the Betsileo country; [`Zone::Highlands`]): houses flush to the
//!   ground, never on piles, their long axis north–south and the door in the west wall, the
//!   north end for men and guests and the north-east corner for the ancestors. Until 1869
//!   commoners built in earth (cob or sun-dried brick, red from the laterite) under steep
//!   rice-straw thatch, often two storeys, and the nobles in timber; Andrianampoinimerina
//!   (1787–1810) forbade building in stone, brick or earth in Antananarivo. Laborde's kilns made
//!   roof tile from 1831, the LMS missionary James Cameron brick, and once Ranavalona II lifted
//!   the bans (1867, gone in 1869) the highlands rebuilt in brick: the *trano gasy*, a tall
//!   house of two storeys under a steep tiled roof with a veranda on columns along the front.
//!   Thatch held on in the poorer villages; corrugated iron spread over the twentieth century and
//!   concrete in the towns after independence (1960). [`HIGHLAND_FAMILY`] before
//!   [`BRICK_FROM`], [`BRICK_FAMILY`] after.
//! - **The east coast** (the Betsimisaraka, Antemoro, Tanala; [`Zone::East`]): low houses of one
//!   storey raised on short piles, their walls, floors and thatch all of the traveller's palm
//!   (*ravinala*), bamboo in the rainforest, raffia in the north; planks for the better houses
//!   and, in the twentieth century, timber under corrugated iron in the towns
//!   ([`EAST_FAMILY`]).
//! - **The west and south** (the Sakalava, Vezo, Bara, Mahafaly, Antandroy; [`Zone::West`],
//!   [`Zone::South`]): one room of one storey, a stick frame filled with cob or reed under
//!   thatch; in the far south's spiny thicket the Antandroy's small square houses of upright
//!   planks on low piles, behind fences of prickly pear ([`WEST_FAMILY`]).
//!
//! Every site in Madagascar lays out in [`Style::Malagasy`](super::Style::Malagasy): houses on
//! their own plots along lanes, no courtyard blocks, in the highlands all turned north–south
//! with the door to the west. [`mix`] then gives each house its way of building by the zone's
//! and the date's [`Shares`].

use super::layout::{
    Building, FORM_COURTYARD_HOUSE, FORM_HOUSE, FORM_SHELTER, Layout, MATERIAL_BAKED_BRICK,
    MATERIAL_MONUMENT, MATERIAL_MUD_BRICK, MATERIAL_REED,
};
use super::sites::seed_unit_at;
use super::{Site, SiteOrigin, Tier};
use crate::deep_time::YearsBp;
use crate::geo::{GeoDir, geo_to_latlon, render_to_geo};

/// The family the coverage table names for Madagascar: the highlands' earth and timber under
/// thatch, before [`BRICK_FROM`].
pub const HIGHLAND_FAMILY: &str = "malagasy-highland";
/// The highlands from [`BRICK_FROM`]: brick houses with verandas under tile, later iron, and
/// concrete in the towns.
pub const BRICK_FAMILY: &str = "malagasy-highland-brick";
/// The east coast's houses of traveller's palm on short piles.
pub const EAST_FAMILY: &str = "malagasy-east";
/// The west's and south's houses of cob, reed and planks under thatch.
pub const WEST_FAMILY: &str = "malagasy-west";

/// From 1869 (game years before present), when Ranavalona II's government had lifted the bans
/// on building in brick and the highlands began to rebuild in it.
pub const BRICK_FROM: f64 = 157.0;
/// From 1896, the French conquest: the first corrugated iron, on the towns' houses.
pub const IRON_FROM: f64 = 130.0;
/// From 1950: corrugated iron in the villages and concrete in the towns (the owner's other
/// rows switch to modern towns at the same date).
pub const LATER_FROM: f64 = 76.0;

/// The bearing the highlands' houses keep: their long axis (the layout's x, the gable's ridge)
/// north–south, the door (the mesh's +z side) to the west. A yaw of −π/2 turns +x to +z (south)
/// and +z to −x (west); see [`super::layout::OrientedRect`].
pub const HIGHLAND_YAW: f64 = -std::f64::consts::FRAC_PI_2;

/// How Madagascar's houses were built, by region. Bounded art directions by the island's
/// ecology and peoples, not borders.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Zone {
    /// The central plateau above about 800 m: Imerina, the Vakinankaratra, the Betsileo country
    /// and the plateau's northern and southern ends.
    Highlands,
    /// The rainforest and the coast east of the escarpment, from the Masoala to Taolagnaro.
    East,
    /// The west's savanna and dry forest, and the north.
    West,
    /// The far south's spiny thicket (the Mahafaly and Antandroy country).
    South,
}

impl Zone {
    /// The zone at (`lat`, `lon`) in degrees.
    pub fn at(lat: f64, lon: f64) -> Zone {
        let patch = |south: f64, north: f64, west: f64, east: f64| {
            (south..=north).contains(&lat) && (west..=east).contains(&lon)
        };
        // The plateau: wide in Imerina and the Vakinankaratra, narrowing south through the
        // Betsileo country to Ihosy, and north toward Mandritsara.
        if patch(-20.0, -17.2, 46.1, 48.35)
            || patch(-22.3, -20.0, 46.4, 47.55)
            || patch(-17.2, -15.6, 47.6, 48.75)
        {
            return Zone::Highlands;
        }
        // The dry northern tip (the Antankarana's, Antsiranana): the west's.
        if lat > -13.6 {
            return Zone::West;
        }
        // East of the escarpment: the plateau's edge runs north–south about 48.4° E in the north
        // and nears 47.6° E in the south, and the south-east coast curves west to Taolagnaro.
        if (lat > -20.0 && lon > 48.35)
            || (lat <= -20.0 && lat > -22.3 && lon > 47.55)
            || (lat <= -22.3 && lon > 46.6)
        {
            return Zone::East;
        }
        if lat < -23.3 {
            return Zone::South;
        }
        Zone::West
    }
}

/// The share of a site's houses built each way, by [`mix`]; the rest keep the layout's
/// house: the family's plain house (earth under thatch in the highlands, palm on piles on the
/// east coast, cob under thatch in the west).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Shares {
    /// The better house: a noble's timber house before [`BRICK_FROM`]; the brick house with
    /// its veranda under tile after; planks under thatch on the coasts (on piles in the south).
    pub better: f64,
    /// Under corrugated iron, weathered grey: the brick veranda house in the highlands, timber
    /// on the coasts.
    pub iron: f64,
    /// A concrete house under a flat roof, painted (a town's after [`LATER_FROM`]).
    pub concrete: f64,
    /// A small hut of reed or palm under thatch (a granary, a kitchen, a poor family's).
    pub hut: f64,
}

impl Shares {
    /// The shares for a site of `tier` in `zone` at `age`.
    pub fn at(zone: Zone, tier: Tier, age: YearsBp) -> Shares {
        let town = tier >= Tier::MarketTown;
        let later = age.0 <= LATER_FROM;
        let s = |better, iron, concrete, hut| Shares {
            better,
            iron,
            concrete,
            hut,
        };
        let shares = match zone {
            Zone::Highlands if age.0 > BRICK_FROM => {
                if town {
                    s(0.3, 0.0, 0.0, 0.05)
                } else {
                    s(0.08, 0.0, 0.0, 0.1)
                }
            }
            // Brick and tile from 1869; thatch held on longest in the villages.
            Zone::Highlands => match (later, town) {
                (false, false) => s(0.4, 0.0, 0.0, 0.05),
                (false, true) => s(0.8, 0.05, 0.0, 0.0),
                (true, false) => s(0.3, 0.3, 0.02, 0.05),
                (true, true) => s(0.35, 0.4, 0.15, 0.0),
            },
            Zone::East | Zone::West | Zone::South => {
                let planks = if zone == Zone::South { 0.55 } else { 0.1 };
                match (later, town) {
                    (false, false) => s(planks, 0.0, 0.0, 0.1),
                    (false, true) => s(planks.max(0.35), 0.1, 0.0, 0.05),
                    (true, false) => s(planks, 0.2, 0.0, 0.1),
                    (true, true) => s(planks.min(0.2), 0.45, 0.15, 0.0),
                }
            }
        };
        // Before the iron came, its houses were the better ones.
        if age.0 > IRON_FROM {
            Shares {
                better: shares.better + shares.iron,
                iron: 0.0,
                ..shares
            }
        } else {
            shares
        }
    }
}

/// The family the coverage row `row` gives a site at `geo` and `age`: for the Madagascar rows
/// ([`HIGHLAND_FAMILY`]) the [`Zone`]'s family, the highlands' [`BRICK_FAMILY`] from
/// [`BRICK_FROM`]; else the row's.
pub fn family_for(row: &'static str, geo: GeoDir, age: YearsBp) -> &'static str {
    if row != HIGHLAND_FAMILY {
        return row;
    }
    let (lat, lon) = geo_to_latlon(geo);
    match Zone::at(lat, lon) {
        Zone::Highlands if age.0 <= BRICK_FROM => BRICK_FAMILY,
        Zone::Highlands => HIGHLAND_FAMILY,
        Zone::East => EAST_FAMILY,
        Zone::West | Zone::South => WEST_FAMILY,
    }
}

/// Whether `site` lies in the highlands (its houses turned north–south).
pub fn highland(site: &Site) -> bool {
    let (lat, lon) = geo_to_latlon(render_to_geo(site.centre));
    Zone::at(lat, lon) == Zone::Highlands
}

const STREAM_HOUSE: u32 = 67;
/// The golden ratio's fractional part.
const GOLDEN: f64 = 0.618_033_988_749_894_9;
/// A hut's footprint against its plot's house.
const HUT_SCALE: f64 = 0.6;
/// A hut's height (m).
const HUT_HEIGHT_M: f32 = 3.2;

/// Gives each plain house of a lattice or documented site, or of a recorded city's district
/// (Antananarivo), that builds with one of Madagascar's families its material and form by
/// [`Shares::at`]. Landmarks and buildings already built another way are left alone.
pub fn mix(site: &Site, age: YearsBp, out: &mut Layout) {
    if matches!(site.origin, SiteOrigin::Skyline(_)) || site.tier == Tier::Camp {
        return;
    }
    let geo = render_to_geo(site.centre);
    let family = super::coverage::family_at(geo, age, site.tier, site.style);
    if ![HIGHLAND_FAMILY, BRICK_FAMILY, EAST_FAMILY, WEST_FAMILY].contains(&family) {
        return;
    }
    let (lat, lon) = geo_to_latlon(geo);
    let zone = Zone::at(lat, lon);
    let shares = Shares::at(zone, site.tier, age);
    let better_form = if zone == Zone::South {
        FORM_SHELTER
    } else {
        FORM_HOUSE
    };
    // The concrete houses and shops stand in the town's centre, round the market.
    concrete_centre(out, shares.concrete);
    let rest = Shares {
        concrete: 0.0,
        ..shares
    };
    // A golden-ratio sequence from a random start: every share holds in a small village too,
    // and the ways of building never fall in a regular pattern along the lane.
    let start = seed_unit_at(site.seed, STREAM_HOUSE, 0);
    for (k, b) in out.buildings.iter_mut().enumerate() {
        let roll = (start + k as f64 * GOLDEN).fract();
        house(b, roll, rest, better_form);
    }
}

/// Builds the `share` of `out`'s plain houses nearest the site's centre in concrete:
/// [`MATERIAL_MONUMENT`] on [`FORM_COURTYARD_HOUSE`] (the owner's card, 2026-12-16: "a few
/// concrete blocks near the centre").
fn concrete_centre(out: &mut Layout, share: f64) {
    let mut plain: Vec<(f64, usize)> = out
        .buildings
        .iter()
        .enumerate()
        .filter(|(_, b)| b.form == FORM_HOUSE && b.material == MATERIAL_MUD_BRICK)
        .map(|(k, b)| (b.footprint.centre[0].hypot(b.footprint.centre[1]), k))
        .collect();
    plain.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let n = (plain.len() as f64 * share).round() as usize;
    for &(_, k) in &plain[..n] {
        out.buildings[k].form = FORM_COURTYARD_HOUSE;
        out.buildings[k].material = MATERIAL_MONUMENT;
    }
}

/// Builds the plain house `b` the way `roll` (in 0..1) falls among `s`, the better house on
/// `better_form`. Each family draws the pairs its own way (`data/culture/kits.json`):
///
/// - the better house: [`MATERIAL_BAKED_BRICK`] (the noble's timber house, the brick veranda
///   house, planks on the coasts), on [`FORM_HOUSE`], or in the far south on [`FORM_SHELTER`]
///   (the Antandroy's plank houses on low piles);
/// - under iron: [`MATERIAL_REED`] on [`FORM_HOUSE`];
/// - concrete: [`MATERIAL_MONUMENT`] on [`FORM_COURTYARD_HOUSE`], which every Malagasy family
///   but the oldest draws as a flat-roofed block;
/// - a hut: [`MATERIAL_MUD_BRICK`] on [`FORM_SHELTER`], smaller and lower.
fn house(b: &mut Building, roll: f64, s: Shares, better_form: super::layout::FormId) {
    if b.form != FORM_HOUSE || b.material != MATERIAL_MUD_BRICK {
        return;
    }
    let mut edge = s.better;
    if roll < edge {
        b.form = better_form;
        b.material = MATERIAL_BAKED_BRICK;
        return;
    }
    edge += s.iron;
    if roll < edge {
        b.material = MATERIAL_REED;
        return;
    }
    edge += s.concrete;
    if roll < edge {
        b.form = FORM_COURTYARD_HOUSE;
        b.material = MATERIAL_MONUMENT;
        return;
    }
    edge += s.hut;
    if roll < edge {
        b.form = FORM_SHELTER;
        b.material = MATERIAL_MUD_BRICK;
        b.footprint.half = b.footprint.half.map(|h| h * HUT_SCALE);
        b.height_m = b.height_m.min(HUT_HEIGHT_M);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;

    #[test]
    fn the_zones_follow_the_plateau_and_the_coasts() {
        for (lat, lon, zone) in [
            (-20.411, 47.181, Zone::Highlands), // the owner's shot, near Ambositra
            (-18.91, 47.52, Zone::Highlands),   // Antananarivo
            (-18.76, 47.56, Zone::Highlands),   // Ambohimanga
            (-19.87, 47.03, Zone::Highlands),   // Antsirabe
            (-21.45, 47.09, Zone::Highlands),   // Fianarantsoa
            (-20.53, 47.24, Zone::Highlands),   // Ambositra
            (-18.15, 49.40, Zone::East),        // Toamasina
            (-22.15, 48.00, Zone::East),        // Manakara
            (-25.03, 46.98, Zone::East),        // Taolagnaro
            (-15.27, 50.48, Zone::East),        // Antalaha
            (-15.72, 46.32, Zone::West),        // Mahajanga
            (-20.28, 44.28, Zone::West),        // Morondava
            (-12.28, 49.29, Zone::West),        // Antsiranana
            (-22.40, 46.12, Zone::West),        // Ihosy, the Bara country
            (-23.35, 43.67, Zone::South),       // Toliara
            (-25.17, 46.09, Zone::South),       // Ambovombe, the Antandroy country
        ] {
            assert_eq!(Zone::at(lat, lon), zone, "{lat},{lon}");
        }
    }

    #[test]
    fn the_highlands_build_in_brick_from_1869() {
        let tana = latlon_to_geo(-18.91, 47.52);
        assert_eq!(
            family_for(HIGHLAND_FAMILY, tana, YearsBp::of_year(1857)),
            HIGHLAND_FAMILY
        );
        for year in [1869, 1929, 2026] {
            assert_eq!(
                family_for(HIGHLAND_FAMILY, tana, YearsBp::of_year(year)),
                BRICK_FAMILY,
                "{year}"
            );
        }
        let toamasina = latlon_to_geo(-18.15, 49.40);
        let toliara = latlon_to_geo(-23.35, 43.67);
        for year in [800, 1857, 2026] {
            let age = YearsBp::of_year(year);
            assert_eq!(family_for(HIGHLAND_FAMILY, toamasina, age), EAST_FAMILY);
            assert_eq!(family_for(HIGHLAND_FAMILY, toliara, age), WEST_FAMILY);
        }
        assert_eq!(
            family_for("asian-stilts", tana, YearsBp(0.0)),
            "asian-stilts"
        );
    }

    fn plain() -> Building {
        Building {
            footprint: super::super::layout::OrientedRect {
                centre: [0.0, 0.0],
                half: [5.0, 3.0],
                yaw: HIGHLAND_YAW,
            },
            height_m: 8.0,
            form: FORM_HOUSE,
            material: MATERIAL_MUD_BRICK,
        }
    }

    #[test]
    fn each_roll_builds_one_way() {
        let s = Shares {
            better: 0.25,
            iron: 0.25,
            concrete: 0.25,
            hut: 0.125,
        };
        let built = |roll| {
            let mut b = plain();
            house(&mut b, roll, s, FORM_HOUSE);
            b
        };
        assert_eq!(built(0.1).material, MATERIAL_BAKED_BRICK);
        let mut planks = plain();
        house(&mut planks, 0.1, s, FORM_SHELTER);
        assert_eq!(
            (planks.form, planks.material),
            (FORM_SHELTER, MATERIAL_BAKED_BRICK)
        );
        assert_eq!(built(0.3).material, MATERIAL_REED);
        let concrete = built(0.6);
        assert_eq!(
            (concrete.form, concrete.material),
            (FORM_COURTYARD_HOUSE, MATERIAL_MONUMENT)
        );
        let hut = built(0.8);
        assert_eq!((hut.form, hut.material), (FORM_SHELTER, MATERIAL_MUD_BRICK));
        assert!(hut.footprint.half[0] < 5.0 && hut.height_m <= HUT_HEIGHT_M);
        assert_eq!(built(0.95), plain());
        // A landmark or a building another rule already built is left alone.
        let mut b = plain();
        b.material = MATERIAL_MONUMENT;
        house(&mut b, 0.1, s, FORM_HOUSE);
        assert_eq!(b.material, MATERIAL_MONUMENT);
    }

    #[test]
    fn the_shares_follow_the_brick_and_the_iron() {
        let plain = |s: Shares| 1.0 - s.better - s.iron - s.concrete - s.hut;
        let towns = [Tier::MarketTown, Tier::Town];
        let all = [Tier::Hamlet, Tier::Village, Tier::MarketTown, Tier::Town];
        let zones = [Zone::Highlands, Zone::East, Zone::West, Zone::South];
        for zone in zones {
            for tier in all {
                for year in [800, 1776, 1857, 1929, 1991, 2026] {
                    let s = Shares::at(zone, tier, YearsBp::of_year(year));
                    assert!(plain(s) > -1e-9, "{zone:?} {tier:?} {year}: {s:?}");
                    // No iron before the French, nor concrete before independence's towns.
                    if year < 1896 {
                        assert_eq!(s.iron + s.concrete, 0.0, "{zone:?} {tier:?} {year}");
                    }
                }
            }
        }
        // Earth under thatch is most of a highland village until brick; brick most of a town
        // after; concrete only in present-day towns.
        let at = |zone, tier, year| Shares::at(zone, tier, YearsBp::of_year(year));
        assert!(plain(at(Zone::Highlands, Tier::Village, 1857)) > 0.75);
        for tier in towns {
            assert!(at(Zone::Highlands, tier, 1929).better > 0.7);
            assert!(at(Zone::Highlands, tier, 2026).concrete > 0.0);
            assert!(at(Zone::Highlands, tier, 2026).iron > 0.3);
        }
        assert_eq!(at(Zone::Highlands, Tier::Village, 1929).iron, 0.0);
        // Planks on piles are most of an Antandroy village.
        assert!(at(Zone::South, Tier::Village, 1857).better > 0.5);
    }
}
