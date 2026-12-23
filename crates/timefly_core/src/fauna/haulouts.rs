//! Walrus haulouts: the beaches of the Bering, Chukchi, East Siberian and Beaufort seas where
//! walruses are known to come ashore, from the USGS record of 1852 to 2016
//! (`data/ecology/walrus_haulouts.json`).
//!
//! Each haulout takes the shore nearest its charted place, as a penguin colony does
//! ([`super::colonies`]), and its herd spreads along that shore in groups. The largest herd ever
//! reported there sets how many groups gather. A haulout is shown from [`SHOWN_SINCE`] to the
//! present unless its record dates it more closely.

use std::sync::LazyLock;

use bevy_math::{DVec2, DVec3, Vec3Swizzles};
use serde::Deserialize;

use super::colonies::{colony_ground, nearest_ground, searchable};
use crate::deep_time::YearsBp;
use crate::region::grid::RegionGrid;
use crate::terrain::LodSettings;

/// Haulouts are shown from this long ago, when the seas had risen to about today's shores. People
/// hunted walruses at Round Island almost that long ago. Before that, walruses keep to
/// `animals.json`'s boxes.
pub const SHOWN_SINCE: YearsBp = YearsBp(6_000.);
/// How far from a haulout's charted place its walruses may lie (m): farther than penguins, for
/// spits and islets the drawn coast lacks beside a shore it has.
pub const HAULOUT_SEARCH_M: f64 = 12_000.0;
/// The least distance between two groups' leaders (m).
pub const GROUP_GAP_M: f64 = 13.0;

/// The largest herd reported at a haulout, in powers of ten.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Herd {
    /// No count, or fewer than ten.
    Few,
    Tens,
    Hundreds,
    Thousands,
    TensOfThousands,
}

impl Herd {
    pub const ALL: [Herd; 5] = [
        Herd::Few,
        Herd::Tens,
        Herd::Hundreds,
        Herd::Thousands,
        Herd::TensOfThousands,
    ];

    /// How many groups of 5 to 12 walruses gather: more for a larger herd, but far fewer than the
    /// thousands reported, which would be too many to draw.
    pub fn groups(self) -> usize {
        [1, 3, 8, 16, 28][self as usize]
    }

    /// How far from the haulout's spot its groups may lie (m).
    pub fn reach_m(self) -> f64 {
        [0., 45., 100., 170., 260.][self as usize]
    }
}

/// A charted haulout (present-day degrees).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Haulout {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    pub herd: Herd,
    /// The first calendar year of use, where the record shows the haulout is new.
    #[serde(default)]
    pub since_ce: Option<f64>,
    /// The last calendar year of use, where walruses no longer come.
    #[serde(default)]
    pub until_ce: Option<f64>,
    /// Free text for reviewers.
    #[serde(default)]
    pub note: Option<String>,
}

impl Haulout {
    /// Whether walruses come here at `age`.
    pub fn used(&self, age: YearsBp) -> bool {
        (0.0..=SHOWN_SINCE.0).contains(&age.0)
            && self.since_ce.is_none_or(|y| age.date() >= y)
            && self.until_ce.is_none_or(|y| age.date() <= y)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    #[serde(rename = "about")]
    _about: String,
    haulouts: Vec<Haulout>,
}

/// Every charted haulout, of any date.
pub static HAULOUTS: LazyLock<Vec<Haulout>> = LazyLock::new(|| {
    let table: Table = serde_json::from_str(include_str!(
        "../../../../data/ecology/walrus_haulouts.json"
    ))
    .unwrap_or_else(|e| panic!("data/ecology/walrus_haulouts.json: {e}"));
    table.haulouts
});

/// A haulout on the drawn shore: where each group's leader lies (region-local m), the first at
/// the spot nearest the charted place.
#[derive(Clone, Debug, PartialEq)]
pub struct HauledOut {
    pub herd: Herd,
    pub groups: Vec<DVec3>,
}

/// Whether `haulout` is in use in the region of `grid`, so [`hauled_out`] will search its shore.
pub fn charted(grid: &RegionGrid, haulout: &Haulout) -> bool {
    haulout.used(grid.spec.snapshot)
        && searchable(grid, (haulout.lat, haulout.lon), HAULOUT_SEARCH_M).is_some()
}

/// Where `haulout`'s walruses lie in the region of `grid`, on ground no higher than `top_m`:
/// groups on the nearest suitable shore and along it, nearest the spot first. `None` when it is
/// out of use at the region's date, outside the region, or has no such shore near enough.
pub fn hauled_out(
    grid: &RegionGrid,
    settings: &LodSettings,
    haulout: &Haulout,
    top_m: f32,
) -> Option<HauledOut> {
    if !charted(grid, haulout) {
        return None;
    }
    let spot = nearest_ground(
        grid,
        settings,
        (haulout.lat, haulout.lon),
        HAULOUT_SEARCH_M,
        top_m,
    )?;
    let mut groups = vec![spot];
    let mut r = GROUP_GAP_M;
    while r <= haulout.herd.reach_m() && groups.len() < haulout.herd.groups() {
        let n = (std::f64::consts::TAU * r / GROUP_GAP_M).floor() as u32;
        for k in 0..n {
            let turn = f64::from(k) / f64::from(n) * std::f64::consts::TAU;
            let p = spot.xz() + DVec2::from_angle(turn) * r;
            if groups.len() < haulout.herd.groups()
                && groups
                    .iter()
                    .all(|g| g.xz().distance(p) >= GROUP_GAP_M - 1e-6)
                && let Some(h) = colony_ground(grid, settings, p.x, p.y, top_m)
            {
                groups.push(DVec3::new(p.x, f64::from(h), p.y));
            }
        }
        r += GROUP_GAP_M;
    }
    Some(HauledOut {
        herd: haulout.herd,
        groups,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fauna::ranges::RANGES;
    use crate::ranges::any;

    fn used(name: &str, year: f64) -> Vec<Herd> {
        HAULOUTS
            .iter()
            .filter(|h| h.name == name && h.used(YearsBp::of_date(year)))
            .map(|h| h.herd)
            .collect()
    }

    #[test]
    fn haulouts_are_charted_round_the_pacific_arctic() {
        assert!(HAULOUTS.len() >= 130);
        for h in HAULOUTS.iter() {
            assert!(!h.name.is_empty());
            assert!((52. ..=72.).contains(&h.lat), "{}: {}", h.name, h.lat);
            // Kamchatka and the East Siberian Sea east to the Beaufort Sea.
            assert!(
                (158. ..=180.).contains(&h.lon) || (-180. ..=-147.).contains(&h.lon),
                "{}: {}",
                h.name,
                h.lon
            );
            assert!(h.since_ce.zip(h.until_ce).is_none_or(|(a, b)| a <= b));
        }
    }

    #[test]
    fn haulouts_are_used_in_their_time() {
        let great = vec![Herd::TensOfThousands];
        assert_eq!(used("Round Island", 2026.), great);
        assert_eq!(used("Round Island", -3500.), great);
        assert!(used("Round Island", -8000.).is_empty());
        // The Pribilofs were hunted out by 1805.
        assert_eq!(used("Saint Paul Island", 1728.), vec![Herd::Hundreds]);
        assert!(used("Saint Paul Island", 1857.).is_empty());
        // Great herds only gather at Point Lay since the summer ice went.
        assert_eq!(used("Point Lay Barrier Island", 1991.), vec![Herd::Tens]);
        assert_eq!(used("Point Lay Barrier Island", 2026.), great);
        // The Punuk Islands stood empty in the 1920s.
        assert_eq!(used("Punuk Islands", 1857.), great);
        assert!(used("Punuk Islands", 1929.).is_empty());
        assert_eq!(used("Punuk Islands", 1950.), great);
    }

    #[test]
    fn haulouts_take_over_from_the_pacific_boxes() {
        let boxed = |age: f64| any(&RANGES.walrus, YearsBp(age), 70., -165.);
        assert!(boxed(10_000.) && !boxed(SHOWN_SINCE.0) && !boxed(0.));
        // The Atlantic's walruses still turn up on any shore in their box.
        assert!(any(&RANGES.walrus, YearsBp(0.), 78., 15.));
    }

    #[test]
    fn larger_herds_have_more_groups_and_room_for_them() {
        for pair in Herd::ALL.windows(2) {
            assert!(pair[0].groups() < pair[1].groups() && pair[0].reach_m() < pair[1].reach_m());
        }
    }
}
