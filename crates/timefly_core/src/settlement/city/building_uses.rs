//! What a present-day surveyed building in a cemetery or a park is (Tony's bug shots of
//! 2026-12-18: Green-Wood Cemetery's mausoleums stood in Brooklyn as three-storey brick
//! walk-ups). The surveys carry no building use, and a footprint without a mapped height takes
//! its neighbourhood's GHS-BUILT-H mean, so a 7 by 5 m tomb drew as a block of flats. He chose
//! stone tombs in cemeteries and a plain pavilion look in parks.
//!
//! - **The data** (`data/buildings/modern/building_uses.bin`,
//!   `tools/bakers/bake_metro_cemeteries.py`): every surveyed building (a pack row's centre, as the
//!   `modern-buildings` packs hold it) standing in a mapped cemetery (OpenStreetMap
//!   `landuse=cemetery`, `amenity=grave_yard`) or a park of 2 ha or more (`leisure=park`), via
//!   Overture's land use. A small one in a cemetery is a tomb; anything else there, or a
//!   footprint up to 2,000 m² in a park, a park building. © OpenStreetMap contributors
//!   (ODbL 1.0).
//! - **Hospitals** (Tony, 2026-12-18: "a dedicated reusable kit for hospitals"): every surveyed
//!   building or part in a mapped hospital's grounds (`amenity=hospital`, Overture land use class
//!   `hospital`) keeps its shape and height in white render with a window to each room, a tower
//!   its glass; one with a mapped helipad (`aeroway=helipad`) on its footprint carries the pad on
//!   its roof ([`helipad`]). A cemetery's use wins over a hospital's, and a hospital's over a
//!   park's.
//! - **Schools** (Tony, 2026-12-30: "Yes" to "Shall I give real schools their own look, as
//!   hospitals have"; `tools/bakers/bake_metro_schools.py`): every surveyed building or part in a
//!   mapped school's grounds (`amenity=school`, Overture land use class `school`), and every
//!   building mapped as a school (`building=school`) outside any, keeps its shape and height,
//!   walled as its country's buildings are and lit by broad banks of classroom windows. The
//!   bulkiest of each school has the entrance. No row says how a school really looks, so nothing
//!   else is added. Every other use wins over a school's but a park's.
//! - **Churches mapped in parts** (Tony, 2026-12-30: "Yes" to "fixing the split-up and too-short
//!   churches in every city"; `tools/bakers/bake_metro_church_parts.py`): Trinity on Broadway or
//!   Grace Cathedral in San Francisco stand in the survey as their parts alone. Each part keeps
//!   its shape and height, in stone, with church windows and the roof it is mapped with: a gable,
//!   a spire or a dome.

use std::sync::OnceLock;

use crate::settlement::Building;
use crate::settlement::architecture::Design;
use crate::settlement::layout::{
    MATERIAL_MONUMENT, MATERIAL_MUD_BRICK, MATERIAL_REED, MaterialId, OrientedRect,
};
use crate::settlement::variety;
use crate::table_read::{Fault, ReadError, packed_rows};

const MAGIC: &str = "TBU1";
const ROW_BYTES: usize = 9;

/// What a surveyed building in a cemetery or a park is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BuildingUse {
    /// A mausoleum or a vault in a cemetery: drawn as a temple-front tomb of pale stone.
    Tomb = 1,
    /// A park's building, or a cemetery's chapel, gatehouse or shed: drawn as a plain pavilion.
    ParkHouse = 2,
    /// A building in a hospital's grounds (`amenity=hospital`): its surveyed shape in white
    /// render with a window to each room (Tony, 2026-12-18: "a dedicated reusable kit for
    /// hospitals").
    Hospital = 3,
    /// A hospital building with a mapped helipad on its roof (`aeroway=helipad`): drawn as a
    /// [`BuildingUse::Hospital`], its pad on top ([`helipad`]).
    HospitalHelipad = 4,
    /// A mapped church, cathedral or chapel (`building=church|cathedral|chapel`).
    Church = 5,
    /// A mapped mosque (`building=mosque`).
    Mosque = 6,
    /// A mapped temple or shrine (`building=temple|shrine`).
    Temple = 7,
    /// A mapped synagogue (`building=synagogue`).
    Synagogue = 8,
    /// A mapped fire station (`building=fire_station` or `amenity=fire_station`).
    FireStation = 9,
    /// A mapped police station (`amenity=police`).
    PoliceStation = 10,
    /// A mapped municipal water tower (`man_made=water_tower`).
    WaterTower = 11,
    /// A building in a school's grounds (`amenity=school`): its surveyed shape with classroom
    /// windows ([`Design::SchoolWing`]).
    School = 12,
    /// The bulkiest building of a school, which has its entrance ([`Design::SchoolFront`]).
    SchoolFront = 13,
    /// A part of a church that is flat on top or under a higher part ([`Design::ChurchWall`]).
    ChurchWall = 14,
    /// A part of a church under a gable ([`Design::ChurchHall`]).
    ChurchHall = 15,
    /// A church's tower and its spire ([`Design::ChurchTower`]).
    ChurchTower = 16,
    /// A spire on another part ([`Design::ChurchSpire`]).
    ChurchSpire = 17,
    /// A dome on its low drum ([`Design::ChurchDome`]).
    ChurchDome = 18,
}

impl BuildingUse {
    /// Whether it is one part of a church that is mapped in parts.
    pub fn is_church_part(self) -> bool {
        (Self::ChurchWall as u8..=Self::ChurchDome as u8).contains(&(self as u8))
    }

    fn from_byte(b: u8) -> Option<BuildingUse> {
        match b {
            1 => Some(BuildingUse::Tomb),
            2 => Some(BuildingUse::ParkHouse),
            3 => Some(BuildingUse::Hospital),
            4 => Some(BuildingUse::HospitalHelipad),
            5 => Some(BuildingUse::Church),
            6 => Some(BuildingUse::Mosque),
            7 => Some(BuildingUse::Temple),
            8 => Some(BuildingUse::Synagogue),
            9 => Some(BuildingUse::FireStation),
            10 => Some(BuildingUse::PoliceStation),
            11 => Some(BuildingUse::WaterTower),
            12 => Some(BuildingUse::School),
            13 => Some(BuildingUse::SchoolFront),
            14 => Some(BuildingUse::ChurchWall),
            15 => Some(BuildingUse::ChurchHall),
            16 => Some(BuildingUse::ChurchTower),
            17 => Some(BuildingUse::ChurchSpire),
            18 => Some(BuildingUse::ChurchDome),
            _ => None,
        }
    }

    /// The height (m) it is drawn at, from its surveyed height: a tomb within what Green-Wood's
    /// mausoleums stand at (2.5 to 6 m to the pediment's top), a pavilion one tall storey under
    /// its roof or two. Most of these have no mapped height and carry their neighbourhood's
    /// mean (Brooklyn's walk-ups: 8 to 14 m).
    pub fn height_m(self, surveyed_m: f32) -> f32 {
        match self {
            BuildingUse::Tomb => surveyed_m.clamp(2.5, 6.0),
            BuildingUse::ParkHouse => surveyed_m.clamp(4.0, 9.0),
            BuildingUse::Hospital
            | BuildingUse::HospitalHelipad
            | BuildingUse::School
            | BuildingUse::SchoolFront
            | BuildingUse::ChurchWall
            | BuildingUse::ChurchHall
            | BuildingUse::ChurchTower
            | BuildingUse::ChurchSpire
            | BuildingUse::ChurchDome => surveyed_m,
            BuildingUse::Church => surveyed_m.clamp(14.0, CHAPEL_M),
            BuildingUse::Mosque => surveyed_m.clamp(14.0, 45.0),
            BuildingUse::Temple => surveyed_m.clamp(10.0, 38.0),
            BuildingUse::Synagogue => surveyed_m.clamp(11.0, 26.0),
            BuildingUse::FireStation => (surveyed_m * 1.6).clamp(16.0, 24.0),
            BuildingUse::PoliceStation => surveyed_m.clamp(9.0, 20.0),
            BuildingUse::WaterTower => surveyed_m.clamp(24.0, 48.0),
        }
    }
}

/// Draws the surveyed building `b` as what it is: a tomb as a temple-front mausoleum, a park
/// building as a pavilion ([`Design::Mausoleum`], [`Design::ParkHouse`]; their finishes give
/// their stone and render), a place of worship, a fire or police station, or a municipal water
/// tower, at the height [`BuildingUse::height_m`] gives. Their material is the kits' shed
/// material, whose present-day facade lays no rows of flats' windows on the far block tier's box
/// (the surveyed brick's and dressed stone's do).
///
/// A hospital keeps its surveyed shape and height, in the present-day kits' rendered material
/// (white render, a window to each room); a hospital tower keeps its glass. A school too keeps
/// its shape and height, and a school tower its glass ([`Design::SchoolWing`],
/// [`Design::SchoolFront`]); its walls are its country's ([`variety::mapped_wall`]).
pub fn restyle(b: &mut Building, kind: BuildingUse, lat: f64, lon: f64) {
    let design = match kind {
        BuildingUse::Tomb => Design::Mausoleum,
        BuildingUse::ParkHouse => Design::ParkHouse,
        BuildingUse::Hospital | BuildingUse::HospitalHelipad => {
            if b.material != MATERIAL_MONUMENT {
                b.material = MATERIAL_MUD_BRICK;
            }
            return;
        }
        BuildingUse::School | BuildingUse::SchoolFront => {
            restyle_school(b, kind, variety::mapped_wall(lat, lon));
            return;
        }
        BuildingUse::Church => {
            restyle_church(b);
            return;
        }
        BuildingUse::ChurchWall => Design::ChurchWall,
        BuildingUse::ChurchHall => Design::ChurchHall,
        BuildingUse::ChurchTower => Design::ChurchTower,
        BuildingUse::ChurchSpire => Design::ChurchSpire,
        BuildingUse::ChurchDome => Design::ChurchDome,
        BuildingUse::Mosque => Design::Mosque,
        BuildingUse::Temple => super::worship::temple_design(lat, lon),
        BuildingUse::Synagogue => Design::Synagogue,
        BuildingUse::FireStation => Design::FireStation,
        BuildingUse::PoliceStation => Design::PoliceStation,
        BuildingUse::WaterTower => Design::WaterTower,
    };
    if design == Design::ChurchHall && b.footprint.half[0] > b.footprint.half[1] {
        quarter_turn(b);
    } else if kind == BuildingUse::WaterTower {
        let r = b.footprint.half[0].min(b.footprint.half[1]).clamp(4.0, 8.0);
        b.footprint.half = [r, r];
    }
    b.form = design.form();
    b.material = MATERIAL_REED;
    b.height_m = kind.height_m(b.height_m);
}

/// Turns `b` a quarter on the same ground.
fn quarter_turn(b: &mut Building) {
    b.footprint.half.swap(0, 1);
    b.footprint.yaw += std::f64::consts::FRAC_PI_2;
}

/// The tallest a [`Design::Chapel`] is drawn (m): its nave is a third of its steeple's height, so
/// a higher one would be a barn.
const CHAPEL_M: f32 = 48.0;
/// No church is taller (m; Ulm Minster's 161.5).
const TALLEST_CHURCH_M: f32 = 165.0;
/// A tower standing alone is no longer than this (m), and at least twice as tall as long.
const LONE_TOWER_M: f32 = 16.0;

/// Draws the surveyed `b` as a church of its mapped height: a chapel up to [`CHAPEL_M`], a great
/// church with a tower and a spire ([`Design::ParishChurch`]) above it, and a slim one as a tower
/// alone. A church many times as tall as it is long has the height of the skyscraper over it (St.
/// Peter's, under New York's Citigroup Center: 284 m), so it stands as tall as its length.
fn restyle_church(b: &mut Building) {
    let long = 2.0 * b.footprint.half[0].max(b.footprint.half[1]) as f32;
    let tall = b.height_m;
    let design = if long <= LONE_TOWER_M && (2.0 * long..=TALLEST_CHURCH_M).contains(&tall) {
        Design::ChurchTower
    } else if (CHAPEL_M..=TALLEST_CHURCH_M.min(2.4 * long)).contains(&tall) {
        if b.footprint.half[0] < b.footprint.half[1] {
            quarter_turn(b);
        }
        Design::ParishChurch
    } else {
        if b.footprint.half[0] > b.footprint.half[1] {
            quarter_turn(b);
        }
        let likely = if tall > CHAPEL_M { long } else { tall };
        b.height_m = BuildingUse::Church.height_m(likely);
        Design::Chapel
    };
    b.form = design.form();
    b.material = MATERIAL_REED;
}

/// Draws the surveyed `b` as a school building faced with `wall`, its entrance on a long side.
fn restyle_school(b: &mut Building, kind: BuildingUse, wall: MaterialId) {
    if b.material == MATERIAL_MONUMENT {
        return;
    }
    b.material = wall;
    b.form = if kind == BuildingUse::SchoolFront {
        if b.footprint.half[0] < b.footprint.half[1] {
            quarter_turn(b);
        }
        Design::SchoolFront.form()
    } else {
        Design::SchoolWing.form()
    };
}

/// The helipad on the roof of the hospital building `b` (after [`restyle`]): a square pad as
/// wide as the roof allows, up to an air ambulance's 20 m touchdown area and no less than 12 m,
/// centred on the roof, its `H` along the building's length; `None` on a roof too small for one.
/// It stands as one of the building's parts: its height is its top above the ground, its base
/// `b`'s roof.
pub fn helipad(b: &Building) -> Option<Building> {
    let side = (2.0 * b.footprint.half[0].min(b.footprint.half[1]) - 2.0).min(HELIPAD_M);
    (side >= MIN_HELIPAD_M).then(|| Building {
        footprint: OrientedRect {
            half: [0.5 * side; 2],
            ..b.footprint
        },
        height_m: b.height_m + HELIPAD_DECK_M,
        form: Design::Helipad.form(),
        material: MATERIAL_REED,
    })
}

/// A hospital helipad's side (m): a twin-engined air ambulance's touchdown and lift-off area.
pub const HELIPAD_M: f64 = 20.0;
/// The smallest pad drawn (m).
pub const MIN_HELIPAD_M: f64 = 12.0;
/// The pad's deck above the roof (m).
pub const HELIPAD_DECK_M: f32 = 0.6;

/// The uses in a `TBU1` table (module docs), keyed by the building's centre (1e-7 degree,
/// latitude then longitude), sorted.
pub fn parse(bytes: &[u8]) -> Result<Vec<([i32; 2], BuildingUse)>, ReadError> {
    let raw = packed_rows::<ROW_BYTES>(bytes, MAGIC)?;
    let i32_at = |r: &[u8], k: usize| i32::from_le_bytes(r[k..k + 4].try_into().unwrap());
    let rows = raw
        .iter()
        .map(|r| {
            let kind = BuildingUse::from_byte(r[8]).ok_or(Fault::Unknown {
                field: "use",
                name: r[8].to_string(),
            })?;
            Ok(([i32_at(r, 0), i32_at(r, 4)], kind))
        })
        .collect::<Result<Vec<_>, Fault>>()?;
    if !rows.is_sorted_by(|a, b| a.0 < b.0) {
        return Err(Fault::Order("the rows (latitude, then longitude, once each)").into());
    }
    Ok(rows)
}

/// The shipped table (module docs).
pub fn shipped() -> &'static [([i32; 2], BuildingUse)] {
    static ROWS: OnceLock<Vec<([i32; 2], BuildingUse)>> = OnceLock::new();
    ROWS.get_or_init(|| {
        parse(crate::packed::packed_bytes!(
            "buildings/modern/building_uses.bin"
        ))
        .expect("the shipped building uses parse")
    })
}

/// The use of the surveyed building centred at `lat_e7`, `lon_e7` (1e-7 degree, exactly as its
/// pack holds it) in `rows`, if it stands in a cemetery or a park.
pub fn use_at(rows: &[([i32; 2], BuildingUse)], lat_e7: i32, lon_e7: i32) -> Option<BuildingUse> {
    rows.binary_search_by(|(at, _)| at.cmp(&[lat_e7, lon_e7]))
        .ok()
        .map(|i| rows[i].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(rows: &[(i32, i32, u8)]) -> Vec<u8> {
        let mut body = Vec::new();
        for &(lat, lon, kind) in rows {
            body.extend(lat.to_le_bytes());
            body.extend(lon.to_le_bytes());
            body.push(kind);
        }
        let mut out = MAGIC.as_bytes().to_vec();
        out.extend((rows.len() as u32).to_le_bytes());
        out.extend(ruzstd::encoding::compress_to_vec(
            body.as_slice(),
            ruzstd::encoding::CompressionLevel::Fastest,
        ));
        out
    }

    #[test]
    fn a_table_reads_back_and_finds_its_buildings_exactly() {
        let rows = parse(&table(&[(10, 5, 1), (10, 7, 2), (11, 0, 1)])).unwrap();
        assert_eq!(use_at(&rows, 10, 7), Some(BuildingUse::ParkHouse));
        assert_eq!(use_at(&rows, 11, 0), Some(BuildingUse::Tomb));
        assert_eq!(use_at(&rows, 10, 6), None);
    }

    #[test]
    fn a_bad_table_is_refused() {
        assert!(parse(b"TBU0\0\0\0\0").is_err());
        assert!(parse(&table(&[(1, 1, 99)])).is_err());
        assert!(parse(&table(&[(2, 1, 1), (1, 1, 1)])).is_err());
        assert!(parse(&table(&[(1, 1, 1), (1, 1, 2)])).is_err());
        let mut t = table(&[(1, 1, 1)]);
        t[4] = 2;
        assert!(parse(&t).is_err());
    }

    #[test]
    fn tombs_stand_lower_than_the_walk_ups_round_them() {
        assert_eq!(BuildingUse::Tomb.height_m(8.6), 6.0);
        assert_eq!(BuildingUse::Tomb.height_m(1.0), 2.5);
        assert_eq!(BuildingUse::ParkHouse.height_m(14.0), 9.0);
    }

    /// The shipped table holds Green-Wood Cemetery's mausoleums (Brooklyn; the 7.6 by 5.4 m
    /// tomb of Tony's first shot, `modern-buildings` pack 1054) and park buildings in Central
    /// Park and Prospect Park.
    #[test]
    fn the_shipped_table_has_green_woods_tombs() {
        let rows = shipped();
        assert!(rows.len() > 10_000, "{}", rows.len());
        let within = |s: f64, n: f64, w: f64, e: f64, kind: BuildingUse| {
            rows.iter()
                .filter(|([lat, lon], k)| {
                    let (lat, lon) = (f64::from(*lat) * 1e-7, f64::from(*lon) * 1e-7);
                    *k == kind && lat > s && lat < n && lon > w && lon < e
                })
                .count()
        };
        assert!(within(40.645, 40.660, -74.002, -73.982, BuildingUse::Tomb) > 40);
        assert!(within(40.764, 40.800, -73.982, -73.949, BuildingUse::ParkHouse) > 5);
        assert!(within(40.650, 40.673, -73.982, -73.959, BuildingUse::ParkHouse) > 3);
        // Houston's Texas Medical Center, and helipads on hospital roofs somewhere.
        assert!(within(29.70, 29.72, -95.41, -95.39, BuildingUse::Hospital) > 20);
        assert!(
            rows.iter()
                .filter(|(_, k)| *k == BuildingUse::HospitalHelipad)
                .count()
                > 100
        );
        // Civic and religious buildings from `tools/bakers/bake_metro_civic.py`.
        assert!(within(40.68, 40.80, -74.02, -73.93, BuildingUse::Church) > 50);
        assert!(within(40.99, 41.06, 28.93, 29.02, BuildingUse::Mosque) > 50);
        assert!(within(34.97, 35.04, 135.73, 135.80, BuildingUse::Temple) > 50);
        assert!(within(40.68, 40.80, -74.02, -73.93, BuildingUse::Synagogue) > 5);
        assert!(within(40.68, 40.80, -74.02, -73.93, BuildingUse::FireStation) > 10);
        // Schools from `tools/bakers/bake_metro_schools.py`, each with one entrance.
        let wings = within(40.68, 40.80, -74.02, -73.93, BuildingUse::School);
        let fronts = within(40.68, 40.80, -74.02, -73.93, BuildingUse::SchoolFront);
        assert!(wings > 20 && fronts > 50, "{wings} {fronts}");
        assert!(within(51.45, 51.56, -0.25, 0.05, BuildingUse::SchoolFront) > 50);
        assert!(within(35.62, 35.75, 139.65, 139.85, BuildingUse::SchoolFront) > 50);
        // The parts of Grace Cathedral and of Christ Church in Philadelphia, from
        // `tools/bakers/bake_metro_church_parts.py`.
        assert!(
            within(
                37.7914,
                37.7922,
                -122.4138,
                -122.4128,
                BuildingUse::ChurchHall
            ) > 0
        );
        assert!(
            within(
                39.9507,
                39.9511,
                -75.1441,
                -75.1435,
                BuildingUse::ChurchTower
            ) > 0
        );
        assert!(within(35.0, 70.0, -10.0, 45.0, BuildingUse::ChurchDome) > 500);
        assert!(
            rows.iter()
                .filter(|(_, k)| *k == BuildingUse::PoliceStation)
                .count()
                > 50
        );
        assert!(
            rows.iter()
                .filter(|(_, k)| *k == BuildingUse::WaterTower)
                .count()
                > 10
        );
    }

    #[test]
    fn civic_and_worship_restyle_shapes_orientations_and_heights() {
        let base = Building {
            footprint: OrientedRect {
                centre: [0.0, 0.0],
                half: [20.0, 10.0],
                yaw: 0.25,
            },
            height_m: 10.0,
            form: crate::settlement::layout::FORM_HOUSE,
            material: crate::settlement::layout::MATERIAL_BAKED_BRICK,
        };
        let mut church = base;
        restyle(&mut church, BuildingUse::Church, 40.73, -73.96);
        assert_eq!(church.form, Design::Chapel.form());
        assert_eq!(church.footprint.half, [10.0, 20.0]);
        assert!((church.footprint.yaw - (0.25 + std::f64::consts::FRAC_PI_2)).abs() < 1e-9);
        assert_eq!(church.height_m, 14.0);
        assert_eq!(church.material, MATERIAL_REED);

        let mut wt = base;
        restyle(&mut wt, BuildingUse::WaterTower, 40.73, -73.96);
        assert_eq!(wt.form, Design::WaterTower.form());
        assert_eq!(wt.footprint.half, [8.0, 8.0]);
        assert_eq!(wt.height_m, 24.0);

        let mut fire = base;
        fire.height_m = 11.0;
        restyle(&mut fire, BuildingUse::FireStation, 40.73, -73.96);
        assert_eq!(fire.form, Design::FireStation.form());
        assert!((fire.height_m - 17.6).abs() < 1e-4);

        let mut kyoto = base;
        restyle(&mut kyoto, BuildingUse::Temple, 35.01, 135.76);
        assert_eq!(kyoto.form, Design::TempleHall.form());
        let mut delhi = base;
        restyle(&mut delhi, BuildingUse::Temple, 28.61, 77.21);
        assert_eq!(delhi.form, Design::Shikhara.form());
        let mut chennai = base;
        restyle(&mut chennai, BuildingUse::Temple, 13.08, 80.27);
        assert_eq!(chennai.form, Design::Vimana.form());
    }

    /// A church stands as tall as it is mapped, unless that is the height of what stands over it.
    #[test]
    fn a_tall_church_keeps_its_height_and_a_skyscrapers_does_not_become_one() {
        let church = |half: [f64; 2], height_m: f32| {
            let mut b = Building {
                footprint: OrientedRect {
                    centre: [0.0, 0.0],
                    half,
                    yaw: 0.25,
                },
                height_m,
                form: crate::settlement::layout::FORM_HOUSE,
                material: crate::settlement::layout::MATERIAL_BAKED_BRICK,
            };
            restyle(&mut b, BuildingUse::Church, 40.73, -73.96);
            (
                Design::from_form(b.form).unwrap(),
                b.height_m,
                b.footprint.half,
            )
        };
        // Berlin's cathedral, and a church surveyed with its short side first.
        let berlin = church([38.6, 33.0], 98.0);
        assert_eq!(berlin, (Design::ParishChurch, 98.0, [38.6, 33.0]));
        let turned = church([12.0, 20.0], 60.0);
        assert_eq!(turned, (Design::ParishChurch, 60.0, [20.0, 12.0]));
        // A bell tower on its own.
        assert_eq!(church([3.3, 3.3], 83.0).0, Design::ChurchTower);
        assert_eq!(church([3.3, 3.3], 83.0).1, 83.0);
        // St. Peter's in New York and a church among Los Angeles's towers.
        assert_eq!(church([19.9, 12.8], 283.8).0, Design::Chapel);
        assert!((church([19.9, 12.8], 283.8).1 - 39.8).abs() < 1e-3);
        assert_eq!(church([34.3, 19.0], 212.7).1, 48.0);
        assert_eq!(church([20.0, 10.0], 30.0).1, 30.0);
    }

    /// The parts of a church keep their shapes and heights under the roofs they are mapped with.
    #[test]
    fn a_churchs_parts_keep_their_shapes() {
        let base = Building {
            footprint: OrientedRect {
                centre: [5.0, -3.0],
                half: [20.0, 7.0],
                yaw: 0.4,
            },
            height_m: 25.0,
            form: crate::settlement::layout::FORM_HOUSE,
            material: MATERIAL_MONUMENT,
        };
        for (kind, design) in [
            (BuildingUse::ChurchWall, Design::ChurchWall),
            (BuildingUse::ChurchHall, Design::ChurchHall),
            (BuildingUse::ChurchTower, Design::ChurchTower),
            (BuildingUse::ChurchSpire, Design::ChurchSpire),
            (BuildingUse::ChurchDome, Design::ChurchDome),
        ] {
            let mut b = base;
            restyle(&mut b, kind, 40.7, -74.0);
            assert_eq!((b.form, b.height_m), (design.form(), 25.0));
            // The hall's ridge runs along it.
            assert_eq!(
                b.footprint.half[0] < b.footprint.half[1],
                design == Design::ChurchHall
            );
            for p in b.footprint.corners() {
                assert!(base.footprint.contains(p[0], p[1], 1e-6));
            }
        }
    }

    /// A school keeps its shape and height (a tower its glass), walled as its country's buildings
    /// are; the one with the entrance turns it to a long side, on the same ground.
    #[test]
    fn a_school_keeps_its_shape_and_has_one_entrance() {
        let base = Building {
            footprint: OrientedRect {
                centre: [5.0, -3.0],
                half: [9.0, 30.0],
                yaw: 0.4,
            },
            height_m: 12.0,
            form: crate::settlement::layout::FORM_HOUSE,
            material: crate::settlement::layout::MATERIAL_BAKED_BRICK,
        };
        let (lat, lon) = (51.5, -0.1);
        let mut wing = base;
        restyle(&mut wing, BuildingUse::School, lat, lon);
        assert_eq!(wing.form, Design::SchoolWing.form());
        assert_eq!((wing.footprint, wing.height_m), (base.footprint, 12.0));
        assert_eq!(wing.material, variety::mapped_wall(lat, lon));
        let mut front = base;
        restyle(&mut front, BuildingUse::SchoolFront, lat, lon);
        assert_eq!(front.form, Design::SchoolFront.form());
        assert_eq!(front.footprint.half, [30.0, 9.0]);
        for p in front.footprint.corners() {
            assert!(base.footprint.contains(p[0], p[1], 1e-6));
        }
        assert_eq!(front.height_m, 12.0);
        let mut tower = Building {
            material: MATERIAL_MONUMENT,
            ..base
        };
        let before = tower;
        restyle(&mut tower, BuildingUse::SchoolFront, lat, lon);
        assert_eq!(tower, before);
    }

    /// A hospital keeps its shape and height in white render (a tower its glass); its rooftop
    /// pad is centred on its roof, square, as wide as the roof allows up to an air ambulance's
    /// 20 m, and stands on the roof as a part; a roof too narrow has none.
    #[test]
    fn a_hospital_keeps_its_shape_and_carries_its_pad_on_its_roof() {
        let mut b = Building {
            footprint: OrientedRect {
                centre: [5.0, -3.0],
                half: [40.0, 15.0],
                yaw: 0.4,
            },
            height_m: 28.0,
            form: crate::settlement::layout::FORM_HOUSE,
            material: crate::settlement::layout::MATERIAL_BAKED_BRICK,
        };
        let before = b;
        restyle(&mut b, BuildingUse::HospitalHelipad, 29.71, -95.40);
        assert_eq!(
            (b.footprint, b.height_m, b.form),
            (before.footprint, 28.0, before.form)
        );
        assert_eq!(b.material, MATERIAL_MUD_BRICK);
        let pad = helipad(&b).unwrap();
        assert_eq!(pad.footprint.centre, b.footprint.centre);
        assert_eq!(pad.footprint.yaw, b.footprint.yaw);
        assert_eq!(pad.footprint.half, [0.5 * HELIPAD_M; 2]);
        assert_eq!(pad.height_m, 28.0 + HELIPAD_DECK_M);
        assert_eq!(pad.form, Design::Helipad.form());
        b.footprint.half[1] = 7.0;
        assert_eq!(helipad(&b).unwrap().footprint.half, [6.0; 2]);
        b.footprint.half[1] = 5.0;
        assert!(helipad(&b).is_none());
        let mut tower = Building {
            material: MATERIAL_MONUMENT,
            ..before
        };
        restyle(&mut tower, BuildingUse::Hospital, 29.71, -95.40);
        assert_eq!(tower.material, MATERIAL_MONUMENT);
    }
}
