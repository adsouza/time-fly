//! Summit cover, in each edifice's east/south frame. Dimensions are visual
//! estimates for the 293 m field, not surveyed flow boundaries. See data/volcanoes.
use super::{Deposit, VENTS, VolcanicSurface, YearsBp};
use crate::deep_time::YearCe;
use crate::region::grid::RegionGrid;

// Bit 7 distinguishes exposed slopes from ordinary deposits of the same colour.
// The intermediate stage allows ground plants and scrub but no canopy.
const SLOPE: u8 = 128;

impl VolcanicSurface {
    pub(crate) fn treeless(self) -> bool {
        self.0 & SLOPE != 0
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Cover {
    Natural,
    Open,
    Ash,
    Basalt,
    Snow,
}

impl Cover {
    fn apply(self, surface: &mut VolcanicSurface) {
        if surface.excluded() {
            return;
        }
        let material = match self {
            Self::Natural => return,
            Self::Open => {
                // Keep mapped young deposits with slower recovery.
                if surface.plant_factor() == 0. {
                    return;
                }
                // Keep generated farms and villages off the treeless belt, but
                // use the intermediate recovery stage for low plant density.
                *surface = VolcanicSurface(SLOPE | 32 | (1 << 3) | Deposit::Ash as u8);
                return;
            }
            Self::Ash => Deposit::Ash,
            Self::Basalt => Deposit::Lava,
            Self::Snow => Deposit::Ice,
        };
        *surface = material.pack(0., false, false);
        surface.0 |= SLOPE;
    }
}

/// A deposit or wind shadow running from the vent towards (east, south).
/// Rounded ends taper the footprint back into the surrounding slope.
fn lobe(x: f64, z: f64, east: f64, south: f64, width: f64) -> bool {
    let length = east.hypot(south);
    let along = (x * east + z * south) / length;
    let across = (x * south - z * east) / length;
    (2. * along / length - 1.).powi(2) + (across / width).powi(2) <= 1.
}

/// Offsets in km, elevation in metres. Long-lived summit and climatic bands
/// follow the dated edifice. Shorter-lived scars have their own start dates.
fn cover(id: &str, age: YearsBp, x: f64, z: f64, height: f64, rim: f64) -> Cover {
    let rule: fn(&Spot) -> Cover = match id {
        "sakurajima" => sakurajima,
        "merapi" => merapi,
        "kilauea" => kilauea,
        "popocatepetl" => popocatepetl,
        "etna" => etna,
        "stromboli" => stromboli,
        "nyiragongo" => nyiragongo,
        "erta-ale" => erta_ale,
        "erebus" => erebus,
        "yasur" => yasur,
        "santa-maria" => santa_maria,
        "fuego-acatenango" => fuego_acatenango,
        "masaya" => masaya,
        "ambrym" if age.0 <= 1900. => ambrym,
        _ => return Cover::Natural,
    };
    // Break up the margins in site coordinates, stable as the fly changes regions.
    let edge = (4.1 * x + 2.6 * z).sin() * (3.7 * z - 1.3 * x).cos();
    rule(&Spot {
        x,
        z,
        r: x.hypot(z) * (1. + 0.085 * edge),
        h: height + 38. * edge,
        year: age.date(),
        age,
        rim,
        edge,
    })
}

/// A spot on an edifice, as [`cover`]'s rules read it: offsets in km, the margin-broken radius
/// `r` and height `h` (m), the date, and the crater rim.
#[derive(Clone, Copy)]
struct Spot {
    x: f64,
    z: f64,
    r: f64,
    h: f64,
    year: YearCe,
    age: YearsBp,
    rim: f64,
    /// The margin noise.
    edge: f64,
}

impl Spot {
    /// In a deposit lobe running towards (east, south), its edge broken up.
    fn fan(&self, east: f64, south: f64, width: f64) -> bool {
        lobe(self.x, self.z, east, south, width * (1. + 0.12 * self.edge))
    }
}

use Cover::*;

fn sakurajima(s: &Spot) -> Cover {
    let Spot { r, h, year, .. } = *s;
    let fan = |east, south, width| s.fan(east, south, width);
    // The 1914 east and west flows have had a century to revegetate.
    if r < 0.58 || (year >= YearCe(1955.0) && fan(1.6, 1.6, 0.52)) {
        Ash
    } else if (YearCe(1914.0)..YearCe(1944.0)).contains(&year)
        && (fan(4.5, 1., 0.73) || fan(-4., 2., 0.6))
    {
        Basalt
    } else if h > 650. || (year >= YearCe(1946.0) && fan(4., 1.9, 0.7)) {
        Open
    } else {
        Natural
    }
}

fn merapi(s: &Spot) -> Cover {
    let Spot { r, year, .. } = *s;
    let fan = |east, south, width| s.fan(east, south, width);
    if r < 1.22
        || (year >= YearCe(2010.0) && fan(1.55, 7., 0.57))
        || (year >= YearCe(2021.0) && fan(-3., 4.3, 0.44))
    {
        Ash
    } else if r < 1.88 {
        Open
    } else {
        Natural
    }
}

fn kilauea(s: &Spot) -> Cover {
    let Spot {
        x, z, r, year, rim, ..
    } = *s;
    let fan = |east, south, width| s.fan(east, south, width);
    // Pu'u 'O'o is well outside the summit terrain stamp. Its scar
    // survives the end of fountaining in 2018.
    let (u, v) = (x - 19.09, z - 3.78);
    if year >= YearCe(1983.0) && (u.hypot(v) < 1.2 || lobe(u, v, 4., 8., 2.1)) {
        Basalt
    } else if year < YearCe(1500.0) {
        if r < rim * 0.72 { Basalt } else { Natural }
    } else if (x + 0.09).hypot((z - 0.38) * 0.81) < rim + 0.22
        || (year >= YearCe(2018.0) && (x - 0.42).hypot(z - 1.45) < 1.16)
    {
        Basalt
    } else if fan(-5.2, 6.2, 2.15) {
        Ash
    } else if fan(-6., 7., 3.9) || (x < 0. && r < 2.55) {
        Open
    } else {
        Natural
    }
}

fn popocatepetl(s: &Spot) -> Cover {
    let Spot { h, .. } = *s;
    if h >= 4500. {
        Ash
    } else if h >= 3990. {
        Open
    } else {
        Natural
    }
}

fn etna(s: &Spot) -> Cover {
    let Spot { h, age, .. } = *s;
    let fan = |east, south, width| s.fan(east, south, width);
    if age.0 <= 9300. && fan(8.4, 1.7, 2.1) {
        Basalt
    } else if h > 2800. {
        Ash
    } else if h > 2040. {
        Open
    } else {
        Natural
    }
}

fn stromboli(s: &Spot) -> Cover {
    let Spot { r, h, age, .. } = *s;
    let fan = |east, south, width| s.fan(east, south, width);
    if age.0 <= 5000. && fan(-1.62, -1.37, 0.5) {
        Basalt
    } else if h > 700. || (h > 405. && fan(1.65, 0.58, 0.52)) {
        Ash
    } else if r < 1.85 {
        Open
    } else {
        Natural
    }
}

fn nyiragongo(s: &Spot) -> Cover {
    let Spot { r, h, year, .. } = *s;
    let fan = |east, south, width| s.fan(east, south, width);
    if r < 0.88
        || (year >= YearCe(2002.0) && fan(0.3, 8.1, 0.42))
        || (year >= YearCe(2021.0) && fan(2.1, 7.75, 0.43))
    {
        Basalt
    } else if h > 3040. {
        Open
    } else {
        Natural
    }
}

fn erta_ale(s: &Spot) -> Cover {
    let Spot { r, year, .. } = *s;
    let fan = |east, south, width| s.fan(east, south, width);
    if r < 1.6 || (year >= YearCe(2017.0) && fan(5.4, 4.2, 1.12)) {
        Basalt
    } else if r < 6.8 {
        Ash
    } else {
        Open
    }
}

fn erebus(s: &Spot) -> Cover {
    let Spot { r, .. } = *s;
    let fan = |east, south, width| s.fan(east, south, width);
    if r < 0.62 {
        Basalt
    } else if r < 1.38 || fan(-2.1, 1.8, 0.6) {
        Ash
    } else {
        Snow
    }
}

fn yasur(s: &Spot) -> Cover {
    let Spot { x, z, r, age, .. } = *s;
    let fan = |east, south, width| s.fan(east, south, width);
    if r < 0.7 || (age.0 <= 800. && fan(-2., -1.04, 0.82)) {
        Ash
    } else if r < 0.98 || (age.0 <= 800. && x < -0.4 && z < 0.3) {
        Open
    } else {
        Natural
    }
}

fn santa_maria(s: &Spot) -> Cover {
    let Spot { x, z, year, .. } = *s;
    // Santa María stayed wooded away from the southwest collapse.
    if year >= YearCe(1922.0) && (x + 1.77).hypot(z - 1.75) < 0.79 {
        Basalt
    } else if year >= YearCe(1902.0) && (x + 1.4).hypot(z - 1.47) < 1.21
        || year >= YearCe(1922.0) && lobe(x + 1.7, z - 1.9, -0.8, 3.5, 0.55)
    {
        Ash
    } else {
        Natural
    }
}

fn fuego_acatenango(s: &Spot) -> Cover {
    let Spot { r, h, year, .. } = *s;
    let fan = |east, south, width| s.fan(east, south, width);
    if r < 1.04 || (year >= YearCe(2018.0) && fan(3.9, 5.6, 0.46)) {
        Ash
    } else if h > 3440. || r < 1.48 {
        Open
    } else {
        Natural
    }
}

fn masaya(s: &Spot) -> Cover {
    let Spot { x, z, r, year, .. } = *s;
    let fan = |east, south, width| s.fan(east, south, width);
    if (x - 0.04).hypot(z * 1.84) < 1.28 {
        Ash
    } else if (year >= YearCe(1852.0) && fan(-4., 1.33, 1.32)) || r < 1.48 {
        Open
    } else {
        Natural
    }
}

fn ambrym(s: &Spot) -> Cover {
    let Spot { x, z, r, year, .. } = *s;
    let fan = |east, south, width| s.fan(east, south, width);
    if (x + 1.94).hypot(z) < 0.78
        || (x - 1.35).hypot(z + 0.65) < 0.71
        || (year >= YearCe(2018.0) && fan(4.7, 1.66, 0.61))
    {
        Basalt
    } else if r < 4.42 {
        Ash
    } else if r < 5.6 {
        Open
    } else {
        Natural
    }
}

pub fn mark_landscapes(grid: &mut RegionGrid) {
    let age = grid.spec.snapshot;
    let region = grid.spec.frame().basis();
    let field = &mut grid.inner;
    let step = field.spacing_m();
    let side = field.res() as usize;
    let half = field.size_m * 0.5;
    let index = |m: f64| ((m + half) / step).round().clamp(0., (side - 1) as f64) as usize;
    for vent in VENTS.iter() {
        let Some(state) = vent.state(age) else {
            continue;
        };
        let site = &vent.site;
        if !site.activity.iter().any(|a| {
            matches!(
                a.kind,
                super::ActivityKind::LavaLake | super::ActivityKind::Plume
            )
        }) {
            continue;
        }
        let Some((cx, cz)) = region.dir_to_local(vent.frame.center) else {
            continue;
        };
        let reach = if site.id == "kilauea" {
            27000.
        } else {
            site.radius_m
        };
        if cx.abs().max(cz.abs()) > half + reach {
            continue;
        }
        let basis = vent.frame.basis();
        for row in index(cz - reach)..=index(cz + reach) {
            for col in index(cx - reach)..=index(cx + reach) {
                let i = row * side + col;
                let height = f64::from(field.elevation_m[i]);
                if height <= 0.
                    || height < f64::from(field.water_level_m[i])
                    || field.volcanic[i].excluded()
                {
                    continue;
                }
                let (u, v) = field.local_of(row as u32, col as u32);
                let Some((x, z)) = basis.dir_to_local(region.local_to_dir(u, v)) else {
                    continue;
                };
                if x.hypot(z) > reach {
                    continue;
                }
                cover(
                    &site.id,
                    age,
                    x * 0.001,
                    z * 0.001,
                    height,
                    state.radius_m * 0.001,
                )
                .apply(&mut field.volcanic[i]);
            }
        }
    }
    // Close sub-cell gaps at the active vents, including displaced rift vents.
    super::mark_active_ground(grid);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::grid::{Field, RegionSpec};

    #[test]
    fn dated_slopes_follow_the_catalog_and_leave_no_modern_mask_in_deep_time() {
        let mut sites = 0;
        for vent in VENTS.iter() {
            let Some(record) = vent.site.activity.iter().find(|a| {
                matches!(
                    a.kind,
                    super::super::ActivityKind::Plume | super::super::ActivityKind::LavaLake
                )
            }) else {
                continue;
            };
            sites += 1;
            let center = match (record.lat, record.lon) {
                (Some(lat), Some(lon)) => {
                    crate::geo::geo_to_render(crate::geo::latlon_to_geo(lat, lon))
                }
                _ => vent.frame.center,
            };
            let field = Field::dry(
                33,
                9600.,
                vec![vent.site.states[0].rim_m as f32; 1089],
                vec![[0; 4]; 1089],
            );
            for (age, active) in [((record.from + 4).age(), true), (YearsBp(30_000.), false)] {
                let mut grid = RegionGrid {
                    spec: RegionSpec::new(center, age, 7),
                    inner: field.clone(),
                    apron: field.clone(),
                    boulders: vec![],
                };
                mark_landscapes(&mut grid);
                assert_eq!(
                    grid.volcanic_at(0., 0.).excluded(),
                    active,
                    "{}",
                    vent.site.id
                );
                assert_eq!(
                    grid.inner.volcanic.iter().any(|v| v.treeless()),
                    active,
                    "{}",
                    vent.site.id
                );
            }
        }
        assert_eq!(sites, 14);
    }

    #[test]
    fn historical_scars_appear_on_the_correct_flanks() {
        use Cover::*;
        for (id, year, x, z, before, after) in [
            ("sakurajima", 1914, -2., 1., Natural, Basalt),
            ("merapi", 2010, 0.78, 3.5, Natural, Ash),
            ("kilauea", 1983, 19.09, 3.78, Natural, Basalt),
            ("kilauea", 2018, 0.42, 2.29, Open, Basalt),
            ("kilauea", 2018, 1.4, 1.8, Natural, Basalt),
            ("etna", -7274, 4.2, 0.85, Natural, Basalt),
            ("stromboli", -2974, -0.81, -0.685, Open, Basalt),
            ("nyiragongo", 2002, 0.15, 4.05, Natural, Basalt),
            ("erta-ale", 2017, 2.7, 2.1, Ash, Basalt),
            ("yasur", 1226, -1.18, -0.65, Natural, Ash),
            ("santa-maria", 1902, -1.4, 1.47, Natural, Ash),
            ("santa-maria", 1922, -1.77, 1.75, Ash, Basalt),
            ("fuego-acatenango", 2018, 1.95, 2.8, Natural, Ash),
            ("masaya", 1852, -2., 0.66, Natural, Open),
            ("ambrym", 126, 0., 0., Natural, Ash),
        ] {
            let at = |y| cover(id, YearsBp::of_year(y), x, z, 300., 1.25);
            assert_eq!((at(year - 1), at(year)), (before, after), "{id} {year}");
        }
    }

    #[test]
    fn sparse_cover_keeps_low_plants_and_respects_ice_and_burial() {
        use Cover::*;
        let at = |id, x, z, h| cover(id, YearsBp(0.), x, z, h, 1.55);
        assert_eq!(at("kilauea", 2.7, 0., 1200.), Natural);
        assert_eq!(at("kilauea", -2.6, 3.1, 1200.), Ash);
        assert_eq!(at("erebus", 3., 0., 3000.), Snow);
        assert_eq!(at("popocatepetl", 1., 0., 4800.), Ash);
        assert_eq!(at("popocatepetl", 4., 0., 4200.), Open);
        assert_eq!(at("popocatepetl", 6., 0., 3600.), Natural);
        let mut surface = VolcanicSurface::default();
        Open.apply(&mut surface);
        assert!(surface.treeless() && surface.excluded());
        assert!(surface.plant_factor() > 0. && surface.plant_factor() < 1.);
        for protected in [
            Deposit::Ice.pack(0., false, false),
            Deposit::Lahar.pack(700., true, true),
        ] {
            let mut ground = protected;
            Basalt.apply(&mut ground);
            assert_eq!(ground, protected);
        }
    }

    /// Santa María's ash runs south-west from its collapse once Santiaguito grew there, Fuego's
    /// summit is bare and its high slopes open, and Masaya's pit is ash.
    #[test]
    fn guatemalas_and_masayas_slopes_by_place_and_height() {
        use Cover::*;
        let at = |id, year, x, z, h| cover(id, YearsBp::of_year(year), x, z, h, 1.0);
        for (year, x, z, want) in [
            (1921, -2.1, 3.65, Natural),
            (1922, -2.1, 3.65, Ash),
            (2026, -2.4, 5.0, Ash),
            (2026, -2.5, 5.6, Natural),
            (2026, -1.3, 3.65, Natural),
            (2026, -3.1, 3.65, Natural),
            (2026, 2.1, 3.65, Natural),
        ] {
            assert_eq!(at("santa-maria", year, x, z, 300.), want, "{year}: {x} {z}");
        }
        for (x, h, want) in [
            (0.0, 300., Ash),
            (0.5, 3_700., Ash),
            (1.3, 300., Open),
            (5.0, 3_500., Open),
            (5.0, 3_400., Natural),
        ] {
            assert_eq!(at("fuego-acatenango", 2010, x, 0., h), want, "{x} {h}");
        }
        for (x, z, want) in [
            (0.04, 0.0, Ash),
            (1.2, 0.0, Ash),
            (0.04, 0.6, Ash),
            (0.04, 9.0, Natural),
        ] {
            assert_eq!(at("masaya", 2026, x, z, 300.), want, "{x} {z}");
        }
    }
}
