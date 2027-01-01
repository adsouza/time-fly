//! Sea ice and icebergs at a region's snapshot: which grid cells hold a floe or a berg, how big,
//! and how it turns. Since the last ice age the pack is the charted one ([`charted`]); in the ice
//! ages before it is stylised, with discharge pulses of bergs; older icehouses use
//! reconstructed coastlines and a stage-scale temperature proxy ([`ancient`]). The shell draws
//! the floes (`boulders::ice`) and steers ships round them (`timefly_ships::ice`).

pub mod ancient;
mod charted;
mod phanda;

use crate::deep_time::YearsBp;
use crate::geo::{geo_to_latlon, render_to_geo};
pub use crate::hash::mix as hash;
use crate::maritime::lanes::standing_depth_at;
use crate::region::frame::FrameBasis;
use crate::region::grid::RegionGrid;
use crate::terrain::blended_water;
use bevy_math::{DVec2, IVec2};
use std::collections::HashMap;

/// The oldest age (years BP) the recent reconstruction covers; older ages use [`ancient`].
pub const LIMIT: f64 = 798_000.;
/// The ice lattice's spacing (m).
pub const STEP: f64 = 320.;

/// A floe or berg in one lattice cell.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Floe {
    /// Region-local position (m): `x` east, `y` the local `z`.
    pub at: DVec2,
    /// Outline radius (m).
    pub radius: f64,
    /// Turn about up (radians).
    pub yaw: f64,
    /// The shape: 0–3 pack floes, 4–5 tabular southern bergs, 6–7 northern bergs.
    pub variant: u32,
    /// The cell's hash, for the drawn tag's other bits.
    pub seed: u32,
    /// The cell's pack-ice share, for steering.
    pub pack: f64,
}

/// The world's mean surface temperature (°C) at `age`, from PhanDA's reconstruction (today's before
/// its youngest and its oldest beyond its end).
pub fn global_temperature_c(age: YearsBp) -> f64 {
    phanda::temperature(age.myr())
}

// Stylised probabilities per cell. Broad discharge pulses, not measured densities.
// Heinrich 1 (Hodell et al., doi:10.1002/2016PA003028) and Antarctic
// meltwater pulse 1A (Weber et al., doi:10.1038/nature13397).
/// Pack-ice and berg shares at `lat`, `lon` and `age`, with the sea-level anomaly
/// `sea` (m) and the recent rise `rise` ([`rise_m`]).
pub fn coverage(lat: f64, lon: f64, YearsBp(age): YearsBp, sea: f64, rise: f64) -> (f64, f64) {
    if age > LIMIT {
        return (0., 0.);
    }
    let pulse = |peak: f64, width: f64| (1. - (age - peak).abs() / width).max(0.);
    let atlantic = (42.0..=70.).contains(&lat) && (-65.0..=-10.).contains(&lon);
    let discharge = if age > 26_000. && (atlantic || lat <= -54.) {
        // A global proxy only. Sea-level rise does not identify a source ice sheet.
        ((rise - 15.) / 60.).clamp(0., 1.)
    } else if atlantic {
        pulse(16_200., 1500.)
    } else if lat <= -54. {
        pulse(14_600., 1000.)
    } else {
        0.
    };
    // Lower glacial sea level is a proxy for a colder background climate.
    let cold = (-sea / 120.).clamp(0., 1.);

    let greenland = (59.0..=84.).contains(&lat) && (-65.0..=-10.).contains(&lon);
    let mut pack = charted::cover(YearsBp(age), lat, lon);
    if age > charted::HOLOCENE_Y {
        let glacial = if lat < 0. {
            (-lat - 59.) / 11.
        } else if greenland {
            (lat - 61.) / 15.
        } else {
            (lat - 72.) / 9.
        };
        // All of it from a quarter of the last ice age's cold on.
        let share = (4. * cold).min(1.);
        pack = pack.max(share * (glacial + 0.45 * cold));
    }
    let base = if greenland || lat <= -59. { 0.025 } else { 0. };
    (pack.clamp(0., 0.94), base + 0.06 * discharge)
}

/// Rise toward the present over eight millennia, smoothing short fluctuations
/// in the Spratt & Lisiecki stack. Keep both endpoints inside the record.
/// `sea(myr)` is the sea-level anomaly (m) at an age in millions of years.
pub fn rise_m(YearsBp(age): YearsBp, sea: impl Fn(f64) -> f64) -> f64 {
    let older = (age + 4000.).min(LIMIT);
    sea((older - 8000.) / 1e6) - sea(older / 1e6)
}

/// Whether the grid's region can hold ice at all: a recent age or an ancient icehouse, and a
/// centre poleward of 39°.
pub fn region_has_ice(g: &RegionGrid) -> bool {
    (g.spec.snapshot.0 <= LIMIT || ancient::climate(g.spec.snapshot.myr()).is_some())
        && geo_to_latlon(render_to_geo(g.spec.center)).0.abs() > 39.
}

/// The floes in the 57 × 57 cells round `cell`, with the recent rise `rise` ([`rise_m`]).
pub fn field(g: &RegionGrid, cell: IVec2, rise: f64) -> Vec<Floe> {
    let basis = g.spec.frame().basis();
    let old = if g.spec.snapshot.0 > LIMIT {
        let Some(c) = ancient::climate(g.spec.snapshot.myr()) else {
            return Vec::new();
        };
        Some(c)
    } else {
        None
    };
    let mut sources = HashMap::new();
    let mut out = Vec::new();
    for z in cell.y - 28..=cell.y + 28 {
        for x in cell.x - 28..=cell.x + 28 {
            if let Some(floe) = cell_ice(g, basis, x, z, rise, old.as_ref(), &mut sources) {
                out.push(floe);
            }
        }
    }
    out
}

// Ships only sail in the historical part of the recent reconstruction.
// At these ages coverage is independent of the older sea-level rise proxy.
/// The floe in cell `(x, z)` at a historical age, for steering.
pub fn historical_cell(g: &RegionGrid, x: i32, z: i32) -> Option<Floe> {
    cell_ice(
        g,
        g.spec.frame().basis(),
        x,
        z,
        0.,
        None,
        &mut HashMap::new(),
    )
}

fn cell_ice(
    g: &RegionGrid,
    basis: FrameBasis,
    x: i32,
    z: i32,
    rise: f64,
    old: Option<&ancient::Climate>,
    sources: &mut HashMap<IVec2, f64>,
) -> Option<Floe> {
    let seed = hash((x as u32).wrapping_mul(0x9e3779b9) ^ hash(z as u32) ^ g.spec.seed);
    let unit = |shift: u32| f64::from((seed >> shift) & 255) / 256.;
    let p =
        (DVec2::new(x as f64, z as f64) + DVec2::new(unit(0), unit(8)) * 0.46 + DVec2::splat(0.27))
            * STEP;
    let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(p.x, p.y)));
    let (pack, bergs) = if let Some(c) = &old {
        // Stable 16 km source patches, independent of the camera's streaming cell.
        let tile = (p / 16_000.).round().as_ivec2();
        let source = sources
            .entry(tile)
            .or_insert_with(|| c.source(g, tile.as_dvec2() * 16_000.));
        c.coverage(lat, *source)
    } else {
        coverage(lat, lon, g.spec.snapshot, g.spec.sea_level_anomaly_m, rise)
    };
    let berg = unit(16) < bergs;
    if !berg && unit(16) >= pack {
        return None;
    }
    let radius = if berg {
        38. + 78. * unit(24)
    } else {
        54. + 66. * unit(24)
    };
    // Keep each irregular outline inside its cell even at maximum jitter.
    let radius = radius.min(STEP * (0.5 - 0.46 * (unit(0) - 0.5).abs().max((unit(8) - 0.5).abs())));
    let draft = if berg { radius * 1.5 } else { 3. };
    if ![DVec2::ZERO, DVec2::X, DVec2::NEG_X, DVec2::Y, DVec2::NEG_Y]
        .into_iter()
        .all(|d| {
            let q = p + d * radius;
            standing_depth_at(g, q).is_some_and(|v| v >= draft)
                && blended_water(g, q.x, q.y).level_m.abs() < 0.05
        })
    {
        return None;
    }
    // Shape selection uses bits 12..14. Southern bergs are tabular.
    let variant = if !berg {
        seed % 4
    } else if lat < 0. {
        4 + seed % 2
    } else {
        6 + seed % 2
    };
    Some(Floe {
        at: p,
        radius,
        yaw: unit(8) * std::f64::consts::TAU,
        variant,
        seed,
        pack,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polar_ice_discharge_is_regional_and_distinct_from_pack() {
        let coverage = |lat, lon, age, sea| coverage(lat, lon, YearsBp(age), sea, 0.);
        assert!(coverage(50., -45., 16200., -100.).1 > coverage(50., -45., 0., 0.).1);
        assert_eq!(coverage(50., -45., 16200., -100.).0, 0.);
        assert!(coverage(-65., 40., 14600., -80.).1 > coverage(-65., 40., 0., 0.).1);
        assert!(coverage(66., -40., 21000., -120.).0 > coverage(66., -40., 0., 0.).0);
        assert_eq!(coverage(-70., 0., 1e6, 0.), (0., 0.));
    }

    #[test]
    fn polar_ice_older_terminations_follow_rising_seas() {
        let rise = rise_m(YearsBp(134_000.), |myr| -10_000. * (myr - 0.13));
        assert!((rise - 80.).abs() < 1e-8);
        let at = |r| coverage(52., -40., YearsBp(134_000.), -65., r);
        assert!(at(rise).1 > at(-rise).1);
        assert_eq!(at(rise).0, at(-rise).0);
        assert_eq!(coverage(52., 120., YearsBp(134_000.), -65., rise).1, 0.);
    }

    /// Deep, still sea everywhere in a region at `(lat, lon)` `years` ago.
    fn sea(lat: f64, lon: f64, years: f64) -> RegionGrid {
        use crate::deep_time::YearsBp;
        use crate::geo::{geo_to_render, latlon_to_geo};
        use crate::region::grid::{Field, RegionSpec};
        use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
        let mut spec = RegionSpec::new(geo_to_render(latlon_to_geo(lat, lon)), YearsBp(years), 7);
        spec.inner_res = 33;
        spec.apron_res = 33;
        let field = |width| {
            let mut f = Field::dry(33, width, vec![-2_000.; 33 * 33], vec![[0; 4]; 33 * 33]);
            f.water_level_m_mut().fill(0.);
            f
        };
        RegionGrid {
            spec,
            inner: field(REGION_SIZE_M),
            apron: field(APRON_SIZE_M),
            boulders: vec![],
        }
    }

    /// The floes round a cell fill the pack's share of a square 28 cells each way, one a cell,
    /// whole inside it, spread over their cells, and the same whoever asks.
    #[test]
    fn floes_fill_their_share_of_the_cells() {
        let g = sea(-70., -50., 0.);
        let cell = IVec2::new(90, -60);
        let floes = field(&g, cell, 0.);
        let cell_of = |f: &Floe| (f.at / STEP).floor().as_ivec2();
        let (pack, bergs) = coverage(-70., -50., YearsBp(0.), 0., 0.);
        assert!(pack > 0.5 && bergs > 0.);
        let share = floes.len() as f64 / (57. * 57.);
        assert!(
            (share - pack).abs() < 0.05,
            "{share} of the cells for {pack}"
        );
        let (mut lo, mut hi) = (IVec2::MAX, IVec2::MIN);
        let mut seen = std::collections::HashSet::new();
        let (mut least, mut most) = (DVec2::ONE, DVec2::ZERO);
        let mut middle = DVec2::ZERO;
        for f in &floes {
            let c = cell_of(f);
            assert!(seen.insert(c), "two floes in {c}");
            (lo, hi) = (lo.min(c), hi.max(c));
            let within = f.at / STEP - c.as_dvec2();
            (least, most) = (least.min(within), most.max(within));
            middle += within / floes.len() as f64;
            let edge = within.min(DVec2::ONE - within).min_element() * STEP;
            assert!(
                f.radius > 10. && f.radius <= edge + 1e-9,
                "{f:?} leaves its cell"
            );
            assert_eq!(historical_cell(&g, c.x, c.y), Some(*f));
        }
        assert_eq!((lo, hi), (cell - 28, cell + 28));
        assert!(least.max_element() < 0.29 && most.min_element() > 0.71);
        assert!((middle - 0.5).abs().max_element() < 0.03, "{middle}");
        assert!(field(&sea(20., 40., 0.), cell, 0.).is_empty());
    }

    /// Bergs stand out of a warm sea where the discharge brings them, with no pack between: the
    /// north's of its own shapes, the south's tabular.
    #[test]
    fn bergs_come_with_the_discharge_and_by_hemisphere() {
        let count = |lat, years, shapes: std::ops::RangeInclusive<u32>| {
            let floes: Vec<Floe> = (0..4)
                .flat_map(|k| field(&sea(lat, -45., years), IVec2::new(60 * k, 0), 0.))
                .collect();
            assert!(floes.iter().all(|f| shapes.contains(&f.variant)));
            floes.len() as f64 / (4. * 57. * 57.)
        };
        let at = |lat, years| coverage(lat, -45., years, 0., 0.);
        for (lat, years, shapes) in [(50., 16_200., 6..=7), (-57., 14_600., 4..=5)] {
            let (pack, bergs) = at(lat, YearsBp(years));
            assert!(pack == 0. && bergs > 0.02, "{pack} {bergs}");
            let share = count(lat, years, shapes.clone());
            assert!((share - bergs).abs() < 0.015, "{lat}: {share} for {bergs}");
            assert_eq!(count(lat, 0., shapes), 0.);
        }
    }

    /// An older icehouse's floes drift from the same sources whichever cell the camera is over.
    #[test]
    fn an_ancient_seas_floes_do_not_depend_on_the_camera() {
        let g = sea(-75., 40., 300e6);
        assert!(ancient::climate(g.spec.snapshot.myr()).is_some());
        let here = field(&g, IVec2::ZERO, 0.);
        let beside = field(&g, IVec2::new(30, 12), 0.);
        assert!(!here.is_empty());
        let shared = |f: &&Floe| {
            let c = (f.at / STEP).floor().as_ivec2();
            (2..=28).contains(&c.x) && (-16..=28).contains(&c.y)
        };
        let of = |floes: &[Floe]| floes.iter().filter(shared).copied().collect::<Vec<_>>();
        assert!(!of(&here).is_empty());
        assert_eq!(of(&here), of(&beside));
    }
}
