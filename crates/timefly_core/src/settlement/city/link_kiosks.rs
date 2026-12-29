//! Manhattan's LinkNYC kiosks (Tony, 2026-12-29: "Add the LinkNYC kiosks/terminals to the
//! sidewalks of Manhattan"): the city's own list of where each stands and since when.
//!
//! `data/buildings/modern/link_kiosks.json` (`tools/bakers/bake_link_kiosks.py`) holds 1,227: 1,207
//! slabs of the first make, from the end of 2015 on, and 20 of the tall 5G towers from 2022 on.

use std::sync::LazyLock;

use bevy_math::DVec2;
use serde::Deserialize;

use crate::deep_time::CalendarYear;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::region::frame::FrameBasis;

/// What stands there.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum LinkMake {
    /// The slab of aluminium and glass with a tall screen on each side.
    Kiosk,
    /// The 5G one: the same two screens at the foot of a mast 32 ft tall.
    Tower,
    /// The mast without screens.
    BareTower,
}

impl LinkMake {
    pub const ALL: [Self; 3] = [Self::Kiosk, Self::Tower, Self::BareTower];
}

/// A row of the table: latitude and longitude (degrees), the year it went up, its make.
#[derive(Copy, Clone, Debug, Deserialize)]
struct Row(f64, f64, i32, LinkMake);

/// From south to north.
static ROWS: LazyLock<Vec<Row>> = LazyLock::new(|| {
    let table = include_str!("../../../../../data/buildings/modern/link_kiosks.json");
    serde_json::from_str(table).expect("the LinkNYC kiosks")
});

/// The kiosks that stood in `year`, where the city has them (region-local, metres east and south).
pub fn link_kiosks(
    basis: &FrameBasis,
    year: CalendarYear,
) -> impl Iterator<Item = (DVec2, LinkMake)> {
    let rows = ROWS.iter().filter(move |row| row.2 <= year.0);
    rows.filter_map(|&Row(lat, lon, _, make)| {
        let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))?;
        Some((DVec2::new(x, z), make))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::frame::RegionFrame;

    #[test]
    fn the_kiosks_stand_apart_in_manhattan_from_the_end_of_2015_on() {
        let times_square = RegionFrame {
            center: geo_to_render(latlon_to_geo(40.758, -73.9855)),
        };
        let basis = times_square.basis();
        let count = |year| link_kiosks(&basis, CalendarYear(year)).count();
        assert_eq!([1991, 2014].map(count), [0, 0]);
        assert!(count(2016) > 400 && count(2016) < count(2018));
        let now: Vec<_> = link_kiosks(&basis, CalendarYear::PRESENT).collect();
        assert_eq!(now.len(), ROWS.len());
        for (i, (p, _)) in now.iter().enumerate() {
            // From the Battery to Inwood.
            assert!(p.length() < 15_000.0, "{p}");
            let others = now[i + 1..].iter();
            assert!(others.map(|(q, _)| q.distance(*p)).all(|d| d > 3.0), "{p}");
        }
        let of = |make| now.iter().filter(|(_, m)| *m == make).count();
        assert_eq!(LinkMake::ALL.map(of), [1207, 17, 3]);
    }
}
