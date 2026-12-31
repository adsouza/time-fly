//! Troughs to drink and feed from (Tony, 2026-12-28): two in every farm's stockyard, and, before
//! cars, some outside the buildings of towns whose horses carried people and goods.
//!
//! - **In the stockyards**: a water trough along one fence and a manger along the next
//!   ([`pen_troughs`]), as high as the animals kept there need, at every date.
//! - **On the streets**: publicans kept a trough at the door for their customers' horses long
//!   before the free ones of London's Metropolitan Drinking Fountain and Cattle Trough
//!   Association (1859 on). They stand where [`horses_carry`], up to [`STREET_TROUGHS_UNTIL_CE`].
//!
//! Where horses were used, and what troughs were made of where and when, are in
//! `data/ecology/troughs.json`. The shell places and builds them (`timefly_settlement::troughs`).
use super::farms::Livestock;
use crate::deep_time::{YearCe, YearsBp};
use crate::ranges::Area;
use serde::Deserialize;
use std::sync::LazyLock;

/// The first calendar year without troughs on the streets: cars came in from then on.
pub const STREET_TROUGHS_UNTIL_CE: YearCe = YearCe(1900.0);

/// What a trough is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, serde::Serialize)]
pub enum Make {
    /// A tree trunk hollowed out.
    Log,
    /// Cut from one block.
    Stone,
    /// Mud brick, plastered: a manger only, as it would not hold water.
    Clay,
    /// Sawn planks on trestles.
    Plank,
    /// Cast iron, painted.
    Iron,
    Concrete,
    /// A galvanised steel tank.
    Steel,
}

impl Make {
    pub const ALL: [Make; 7] = [
        Make::Log,
        Make::Stone,
        Make::Clay,
        Make::Plank,
        Make::Iron,
        Make::Concrete,
        Make::Steel,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Holds {
    Water,
    /// Hay, straw or grain.
    Feed,
}

/// A trough's length, width and height over the ground (m).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Size {
    pub length: f32,
    pub width: f32,
    pub height: f32,
}

/// A horse's trough on a street.
pub const STREET_SIZE: Size = Size {
    length: 2.4,
    width: 0.6,
    height: 0.62,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    #[serde(rename = "about")]
    _about: String,
    horses: Vec<HorseRow>,
    makes: Vec<MakeRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HorseRow {
    region: String,
    /// No horses here at any date.
    #[serde(default)]
    never: bool,
    /// Only once settlers live there (`landuse::frontier::settled`).
    #[serde(default)]
    settlers: bool,
    areas: Vec<Area>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MakeRow {
    region: String,
    makes: Vec<Make>,
    areas: Vec<Area>,
}

static TABLE: LazyLock<Table> = LazyLock::new(|| {
    let table: Table = serde_json::from_str(include_str!("../../../../data/ecology/troughs.json"))
        .unwrap_or_else(|e| panic!("data/ecology/troughs.json: {e}"));
    let rows = (table.horses.iter().map(|r| (&r.region, &r.areas)))
        .chain(table.makes.iter().map(|r| (&r.region, &r.areas)));
    for (region, areas) in rows {
        if let Some(e) = areas.iter().find_map(|a| a.check().err()) {
            panic!("data/ecology/troughs.json, {region}: {e}");
        }
    }
    table
});

/// Whether horses carry people and goods in the towns at a present-day `lat`, `lon` (degrees) at
/// `age`, and cars don't yet: there, troughs stand outside some buildings.
pub fn horses_carry(lat: f64, lon: f64, age: YearsBp) -> bool {
    let year: YearCe = age.date();
    if year >= STREET_TROUGHS_UNTIL_CE {
        return false;
    }
    TABLE
        .horses
        .iter()
        .find(|r| r.areas.iter().any(|a| a.covers(lat, lon)))
        .is_some_and(|r| {
            !r.never
                && r.areas.iter().any(|a| a.contains(age, lat, lon))
                && (!r.settlers || crate::landuse::frontier::settled(lat, lon, year))
        })
}

/// What a trough at a present-day `lat`, `lon` (degrees) and `age` is made of, by its `seed`.
pub fn make_at(lat: f64, lon: f64, age: YearsBp, holds: Holds, seed: u32) -> Make {
    let make = TABLE
        .makes
        .iter()
        .find(|r| r.areas.iter().any(|a| a.contains(age, lat, lon)))
        .map_or(Make::Log, |r| r.makes[seed as usize % r.makes.len()]);
    match (make, holds) {
        (Make::Clay, Holds::Water) => Make::Stone,
        _ => make,
    }
}

/// A trough in a stockyard: its centre and yaw in the pen's own axes (m from its middle).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PenTrough {
    pub at: [f64; 2],
    /// Its long side's turn from the pen's `+x`. The animals stand on its own `+z` side.
    pub yaw: f64,
    pub size: Size,
    pub holds: Holds,
}

/// The pen's fence stands this share of its half size from its middle.
const FENCE: f64 = 0.96;
/// The gap between the fence and a trough (m).
const FENCE_GAP_M: f64 = 0.2;

/// A trough's size for `kind`: low enough for a sheep or a pig to reach into, a dish for hens.
pub fn size_for(kind: Livestock) -> Size {
    use Livestock::*;
    let [length, width, height] = match kind {
        Cattle | Zebu | Buffalo | Horse => [2.8, 0.62, 0.58],
        Llama => [2.4, 0.5, 0.5],
        Sheep | Goat => [2.2, 0.42, 0.36],
        Pig => [2.2, 0.45, 0.25],
        Chicken => [1.2, 0.24, 0.1],
    };
    Size {
        length,
        width,
        height,
    }
}

/// How far (m) behind a trough's middle an animal of `kind` stands to reach into it, from the
/// middle of its body to its muzzle with the head down (the shell's models are tested against
/// it), and how much of the trough's length it takes up. None for the hens, which peck about
/// their dish.
pub fn standing_room(kind: Livestock) -> Option<[f64; 2]> {
    use Livestock::*;
    match kind {
        Cattle | Zebu => Some([1.36, 1.1]),
        Buffalo => Some([1.36, 1.2]),
        Horse => Some([1.5, 1.0]),
        Llama => Some([1.26, 0.8]),
        Sheep => Some([0.76, 0.7]),
        Goat => Some([0.76, 0.6]),
        Pig => Some([0.65, 0.7]),
        Chicken => None,
    }
}

/// Where up to `count` animals of `kind` stand side by side at a trough `length` m long: each
/// one's place along the trough and out from its middle (m), on its `+z` side and facing it.
pub fn places(kind: Livestock, length: f64, count: usize) -> Vec<[f64; 2]> {
    let Some([back, abreast]) = standing_room(kind) else {
        return Vec::new();
    };
    let count = count.min((length / abreast) as usize);
    (0..count)
        .map(|i| [(i as f64 - (count as f64 - 1.) / 2.) * abreast, back])
        .collect()
}

/// The troughs of a pen of half size `half` (m) that keeps `kind`: water along its `−x` fence,
/// feed along its `+z` one, both just inside.
pub fn pen_troughs(kind: Livestock, half: [f64; 2]) -> [PenTrough; 2] {
    let size = size_for(kind);
    let inset = FENCE_GAP_M + f64::from(size.width) / 2.0;
    [
        PenTrough {
            at: [-(half[0] * FENCE - inset), 0.0],
            yaw: std::f64::consts::FRAC_PI_2,
            size,
            holds: Holds::Water,
        },
        PenTrough {
            at: [half[0] * 0.2, half[1] * FENCE - inset],
            yaw: std::f64::consts::PI,
            size,
            holds: Holds::Feed,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn carry(lat: f64, lon: f64, year: i32) -> bool {
        horses_carry(lat, lon, YearsBp::of_year(year))
    }

    #[test]
    fn the_table_is_well_formed_and_covers_the_world() {
        assert!(TABLE.makes.iter().all(|r| !r.makes.is_empty()));
        for areas in [
            &TABLE.horses.last().unwrap().areas,
            &TABLE.makes.last().unwrap().areas,
        ] {
            assert!(areas[0].covers(-89., -179.) && areas[0].covers(89., 179.));
        }
    }

    #[test]
    fn towns_have_horse_troughs_until_cars_come() {
        for (lat, lon) in [(51.51, -0.12), (48.86, 2.35), (40.71, -74.0), (39.9, 116.4)] {
            assert!(carry(lat, lon, 1857), "{lat}, {lon}");
            assert!(carry(lat, lon, 1899), "{lat}, {lon}");
            assert!(!carry(lat, lon, 1900), "{lat}, {lon}");
            assert!(!carry(lat, lon, 1991), "{lat}, {lon}");
        }
        assert!(carry(41.9, 12.5, 117), "Rome");
        assert!(carry(35.68, 139.77, 1776), "Edo");
        assert!(!carry(51.51, -0.12, -3000));
    }

    #[test]
    fn places_without_horses_have_no_street_troughs() {
        assert!(!carry(45.437, 12.335, 1776), "Venice went by boat");
        assert!(carry(45.41, 11.88, 1776), "Padua did not");
        assert!(!carry(19.43, -99.13, 1450), "Tenochtitlan");
        assert!(carry(19.43, -99.13, 1600), "Mexico City");
        assert!(!carry(-13.52, -71.97, 1450), "Cusco under the Inca");
        assert!(!carry(6.34, 5.62, 1600), "Benin City, in the tsetse belt");
        assert!(carry(12.0, 8.52, 1600), "Kano, north of it");
        assert!(
            !carry(-33.87, 151.21, 1776) && carry(-33.87, 151.21, 1857),
            "Sydney"
        );
        assert!(!carry(-6.0, 147.0, 1857), "New Guinea");
        assert!(
            !carry(21.3, -157.86, 1776) && carry(21.3, -157.86, 1857),
            "Honolulu"
        );
        assert!(carry(14.6, 120.98, 1600), "Manila");
    }

    #[test]
    fn troughs_are_made_of_their_place_and_time() {
        let makes = |lat, lon, year, holds| {
            (0..12)
                .map(|seed| make_at(lat, lon, YearsBp::of_year(year), holds, seed))
                .collect::<std::collections::HashSet<_>>()
        };
        let iron = |m: &std::collections::HashSet<Make>| m.contains(&Make::Iron);
        assert!(iron(&makes(51.5, -0.1, 1857, Holds::Water)));
        assert!(!iron(&makes(51.5, -0.1, 1776, Holds::Water)));
        assert!(makes(40., -90., 1929, Holds::Water).contains(&Make::Steel));
        assert!(!makes(25., 80., 1929, Holds::Water).contains(&Make::Steel));
        // Mud brick holds feed and no water.
        assert!(makes(33., 44., -2000, Holds::Feed).contains(&Make::Clay));
        assert!(!makes(33., 44., -2000, Holds::Water).contains(&Make::Clay));
        assert!(makes(50., 10., -5000, Holds::Water).contains(&Make::Log));
        // Every make is used somewhere.
        let mut seen = std::collections::HashSet::new();
        for (lat, lon) in [(51.5, -0.1), (33., 44.), (25., 80.), (40., -90.)] {
            for year in [-2000, 1500, 1857, 1991] {
                seen.extend(makes(lat, lon, year, Holds::Feed));
            }
        }
        assert_eq!(seen.len(), Make::ALL.len());
    }

    #[test]
    fn animals_stand_side_by_side_at_a_trough() {
        for kind in Livestock::ALL {
            let length = f64::from(size_for(kind).length);
            let two = places(kind, length, 2);
            assert_eq!(two.len(), if kind == Livestock::Chicken { 0 } else { 2 });
            for [along, back] in &two {
                assert!(along.abs() < length / 2. && *back > 0.5, "{kind:?}");
            }
        }
        assert_eq!(
            places(Livestock::Horse, 2.4, 9).len(),
            2,
            "no room for more"
        );
        assert_eq!(places(Livestock::Horse, 1.3, 2), [[0., 1.5]]);
        assert!(places(Livestock::Horse, 2.4, 0).is_empty());
    }

    #[test]
    fn a_pens_troughs_stand_inside_its_fence_and_apart() {
        let half = [9., 7.];
        for kind in Livestock::ALL {
            let [water, feed] = pen_troughs(kind, half);
            assert_eq!((water.holds, feed.holds), (Holds::Water, Holds::Feed));
            for t in [water, feed] {
                let r = crate::settlement::OrientedRect {
                    centre: t.at,
                    half: [f64::from(t.size.length) / 2., f64::from(t.size.width) / 2.],
                    yaw: t.yaw,
                };
                for [x, z] in r.corners() {
                    assert!(x.abs() < half[0] * FENCE && z.abs() < half[1] * FENCE);
                }
            }
            let apart = (water.at[0] - feed.at[0]).hypot(water.at[1] - feed.at[1]);
            assert!(apart > 6., "{kind:?}: {apart}");
        }
    }
}
