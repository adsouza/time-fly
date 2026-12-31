//! The pastoral frontier: pasture HYDE spreads over a whole colony before its settlers' flocks
//! reached it (the 1857 stop's renders, 2026-12-14: faint grazing round Alice Springs, fifteen
//! years before the Overland Telegraph).
//!
//! **Why.** HYDE allocates a country's grazing over its cells, so the 1850 and 1900 steps put
//! thin pasture across the Australian interior. Between them the stop reads a blend, and the
//! interior shows grazing while its own people still held it.
//!
//! **The rule.** The contact table (`data/culture/contact.json`) marks with `"herds": false` the
//! areas whose own people kept no grazing herds (Australia and New Zealand). The first such area
//! holding a place decides it: before its `native_until` year the place reads no pasture, a
//! known share becoming none and an unknown one staying unknown ([`apply`]). Cropland, built-up
//! land and population stay as HYDE has them. The table belongs to the settlements; this module
//! reads its data file, not its code.
//!
//! **Soft edges.** The boxes are rough, and a hard edge drew grazing stopping on a straight line
//! of longitude, with two overlapping regions reading different pasture beside it (the land-use
//! overlap test near 154.5°E, 2026-12-14). So the pasture is scaled by one less the held share of
//! the square [`FEATHER_DEG`] round the place ([`withheld_share`]): none held keeps it, all held
//! clears it, and across an edge it fades over twice that width.
//!
//! **Settlers' crops and stock.** Wheat and the Old World's farm animals came to the Americas
//! with the settlers, area by area, so the crop rows ([`super::crops`]) and the farms' stockyards
//! (`settlement::farms`) ask [`settled`], which reads every area of the table, whatever its
//! herds.

use crate::deep_time::{CalendarYear, YearCe};
use crate::table_read::ReadError;
use std::sync::OnceLock;

use serde::Deserialize;

use super::LandUseSample;

/// The contact table's JSON, read for its frontiers.
pub const CONTACT_JSON: &str = include_str!("../../../../data/culture/contact.json");

/// An area its settlers' herds had not yet reached.
#[derive(Clone, Debug, PartialEq)]
pub struct Frontier {
    pub id: String,
    /// `[south, west, north, east]` degrees, as the contact table has them.
    pub boxes: Vec<[f64; 4]>,
    /// The first calendar year its land can carry the settlers' pasture.
    pub until: CalendarYear,
}

#[derive(Deserialize)]
struct Area {
    id: String,
    boxes: Vec<[f64; 4]>,
    native_from: Option<CalendarYear>,
    native_until: CalendarYear,
    herds: Option<bool>,
}

/// The first year of an area that names no `native_from` (the table's notes).
const NATIVE_FROM: CalendarYear = CalendarYear(1500);

impl Area {
    fn contains(&self, lat: f64, lon: f64) -> bool {
        holds(&self.boxes, lat, lon)
    }
}

/// Whether one of the `[south, west, north, east]` boxes holds `(lat, lon)`.
fn holds(boxes: &[[f64; 4]], lat: f64, lon: f64) -> bool {
    boxes
        .iter()
        .any(|b| lat >= b[0] && lat < b[2] && lon >= b[1] && lon < b[3])
}

#[derive(Deserialize)]
struct File {
    areas: Vec<Area>,
}

impl Frontier {
    /// Whether `(lat, lon)` lies in one of its boxes.
    pub fn contains(&self, lat: f64, lon: f64) -> bool {
        holds(&self.boxes, lat, lon)
    }
}

/// Whether settlers farm at `(lat, lon)` in calendar `year`, going by the first area of the
/// contact table that holds the place and has begun: from its `native_until` year on. Where no
/// area does, the table has nothing against it, and the caller's own dates decide.
pub fn settled(lat: f64, lon: f64, year: YearCe) -> bool {
    static AREAS: OnceLock<Vec<Area>> = OnceLock::new();
    AREAS
        .get_or_init(|| {
            let file: File =
                serde_json::from_str(CONTACT_JSON).expect("the shipped contact table parses");
            file.areas
        })
        .iter()
        .find(|a| year >= a.native_from.unwrap_or(NATIVE_FROM) && a.contains(lat, lon))
        .is_none_or(|a| year >= a.native_until)
}

/// The frontiers in `json` (the contact table's form), in table order.
pub fn parse(json: &str) -> Result<Vec<Frontier>, ReadError> {
    let file: File = serde_json::from_str(json)?;
    Ok(file
        .areas
        .into_iter()
        .filter(|a| a.herds == Some(false))
        .map(|a| Frontier {
            id: a.id,
            boxes: a.boxes,
            until: a.native_until,
        })
        .collect())
}

/// The shipped frontiers, parsed once.
pub fn shipped() -> &'static [Frontier] {
    static FRONTIERS: OnceLock<Vec<Frontier>> = OnceLock::new();
    FRONTIERS.get_or_init(|| parse(CONTACT_JSON).expect("the shipped contact table parses"))
}

/// Whether the first frontier holding `(lat, lon)` still keeps the settlers' pasture out in
/// calendar `year`.
pub fn withheld(frontiers: &[Frontier], lat: f64, lon: f64, year: YearCe) -> bool {
    frontiers
        .iter()
        .find(|f| f.contains(lat, lon))
        .is_some_and(|f| year < f.until)
}

/// Half the width (degrees) of the band across a frontier's edge over which its hold fades.
pub const FEATHER_DEG: f64 = 0.25;

/// The share of the square `[lat ± FEATHER_DEG] × [lon ± FEATHER_DEG]` (in degrees) where
/// [`withheld`] holds in calendar `year`, exactly: the boxes' edges cut the square into
/// rectangles, each decided at its centre. It is continuous in the place, so the fade it gives
/// is too.
pub fn withheld_share(frontiers: &[Frontier], lat: f64, lon: f64, year: YearCe) -> f64 {
    let h = FEATHER_DEG;
    let (south, north, west, east) = (lat - h, lat + h, lon - h, lon + h);
    let meets = |b: &[f64; 4]| b[0] < north && b[2] > south && b[1] < east && b[3] > west;
    // Only a frontier still holding can make any of the square held.
    if !frontiers
        .iter()
        .any(|f| year < f.until && f.boxes.iter().any(meets))
    {
        return 0.0;
    }
    let (mut lats, mut lons) = (vec![south, north], vec![west, east]);
    for b in frontiers.iter().flat_map(|f| &f.boxes).filter(|b| meets(b)) {
        lats.extend(
            [b[0], b[2]]
                .into_iter()
                .filter(|v| *v > south && *v < north),
        );
        lons.extend([b[1], b[3]].into_iter().filter(|v| *v > west && *v < east));
    }
    for v in [&mut lats, &mut lons] {
        v.sort_by(f64::total_cmp);
        v.dedup();
    }
    let mut held = 0.0;
    for la in lats.windows(2) {
        for lo in lons.windows(2) {
            let mid = (0.5 * (la[0] + la[1]), 0.5 * (lo[0] + lo[1]));
            if withheld(frontiers, mid.0, mid.1, year) {
                held += (la[1] - la[0]) * (lo[1] - lo[0]);
            }
        }
    }
    (held / (4.0 * h * h)).clamp(0.0, 1.0)
}

/// Scales `s`'s known pasture by the share the frontier leaves free round the place (module
/// notes); an unknown share stays unknown.
pub fn apply(s: &mut LandUseSample, frontiers: &[Frontier], lat: f64, lon: f64, year: YearCe) {
    let Some(pasture) = s.pasture else {
        return;
    };
    let held = withheld_share(frontiers, lat, lon, year);
    if held > 0.0 {
        // A wholly held square clears to exactly none, whatever the sum's rounding.
        let free = if held > 1.0 - 1e-9 { 0.0 } else { 1.0 - held };
        s.pasture = Some(pasture * free as f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(lat: f64, lon: f64, year: f64) -> bool {
        withheld(shipped(), lat, lon, YearCe(year))
    }

    #[test]
    fn the_shipped_frontiers_are_australia_and_new_zealand() {
        let ids: Vec<_> = shipped().iter().map(|f| f.id.as_str()).collect();
        assert!(
            ids.contains(&"australia") && ids.contains(&"south-island"),
            "{ids:?}"
        );
        assert!(
            !ids.contains(&"andes") && !ids.contains(&"plains"),
            "{ids:?}"
        );
    }

    #[test]
    fn the_interior_carries_no_pasture_until_the_settlers_reach_it() {
        // Alice Springs, Melbourne, Bathurst and the Waikato at the 1857 stop.
        assert!(held(-23.70, 133.88, 1857.0));
        assert!(!held(-37.81, 144.96, 1857.0));
        assert!(!held(-33.42, 149.58, 1857.0));
        assert!(held(-37.79, 175.28, 1857.0));
        // The interior by 1929; Canterbury's runs from 1840; the Andes' llamas always.
        assert!(!held(-23.70, 133.88, 1929.0));
        assert!(!held(-43.53, 172.64, 1857.0));
        assert!(!held(-13.53, -71.97, 1500.0));
    }

    #[test]
    fn settlers_farm_an_area_from_its_own_date() {
        for (place, lat, lon, from) in [
            ("Jamestown", 37.2, -76.8, 1607.0),
            ("Philadelphia", 39.95, -75.17, 1638.0),
            ("Columbus, Ohio", 40.0, -83.0, 1790.0),
            ("Omaha", 41.26, -95.94, 1854.0),
            ("Wichita", 37.69, -97.34, 1870.0),
            ("Los Angeles", 34.05, -118.24, 1769.0),
            ("Cusco", -13.53, -71.97, 1533.0),
        ] {
            assert!(!settled(lat, lon, YearCe(from - 1.0)), "{place}");
            assert!(settled(lat, lon, YearCe(from)), "{place}");
        }
        // Europe is in no area.
        assert!(settled(48.86, 2.35, YearCe(1600.0)));
    }

    #[test]
    fn only_known_pasture_is_cleared() {
        let mut s = LandUseSample {
            pasture: Some(0.07),
            cropland: Some(0.01),
            ..LandUseSample::default()
        };
        apply(&mut s, shipped(), -23.70, 133.88, YearCe(1857.0));
        assert_eq!((s.pasture, s.cropland), (Some(0.0), Some(0.01)));
        let mut unknown = LandUseSample::default();
        apply(&mut unknown, shipped(), -23.70, 133.88, YearCe(1857.0));
        assert_eq!(unknown.pasture, None);
        let mut later = LandUseSample {
            pasture: Some(0.3),
            ..LandUseSample::default()
        };
        apply(&mut later, shipped(), -23.70, 133.88, YearCe(1900.0));
        assert_eq!(later.pasture, Some(0.3));
    }

    /// Across a held edge the share fades steadily from all to none over twice
    /// [`FEATHER_DEG`], half held on the edge itself (Australia's east edge, 154.5°E, at 650 CE:
    /// the overlap test's failing place).
    #[test]
    fn the_hold_fades_across_an_edge() {
        let share = |lon| withheld_share(shipped(), -11.71, lon, YearCe(650.0));
        assert_eq!(share(154.5 - FEATHER_DEG - 0.01), 1.0);
        assert_eq!(share(154.5 + FEATHER_DEG + 0.01), 0.0);
        assert!((share(154.5) - 0.5).abs() < 1e-9, "{}", share(154.5));
        let mut last = 1.0;
        for i in 0..=100 {
            let lon = 154.5 - FEATHER_DEG + 2.0 * FEATHER_DEG * f64::from(i) / 100.0;
            let now = share(lon);
            assert!(
                now <= last && last - now <= 0.0101,
                "{lon}: {last} to {now}"
            );
            last = now;
        }
    }

    /// Two neighbouring frontiers both free leave no held seam between them, though a held one
    /// encloses both (New South Wales' coast and slopes meet at 148°E inside Australia's box,
    /// which still holds in 1857).
    #[test]
    fn free_neighbours_leave_no_seam() {
        for lat in [-35.0, -31.0] {
            for lon in [147.9, 148.0, 148.1] {
                assert_eq!(
                    withheld_share(shipped(), lat, lon, YearCe(1857.0)),
                    0.0,
                    "{lat}, {lon}"
                );
            }
        }
        // Where the slopes meet the held interior (144°E) the share fades as usual.
        assert!((withheld_share(shipped(), -33.0, 144.0, YearCe(1857.0)) - 0.5).abs() < 1e-9);
    }
}
