//! Dated, region-scale volcanic landforms. Positions and dimensions are in the
//! era frame, metres above modern sea level. Only the recent terrain is edited.
use super::frame::{EARTH_RADIUS_M, RegionFrame};
use super::grid::RegionSpec;
use crate::deep_time::YearsBp;
use crate::geo::{RenderDir, geo_to_render, latlon_to_geo};
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize, PartialEq, Debug)]
#[serde(rename_all = "snake_case")]
enum Form {
    Cone,
    Cinder,
    BreachNorth,
    Caldera,
    Plain,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    through_years_ago: f64,
    form: Form,
    rim_m: f64,
    radius_m: f64,
    depth_m: f64,
    lake_m: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Site {
    name: String,
    gvp: u32,
    lat: f64,
    lon: f64,
    radius_m: f64,
    base_m: f64,
    states: Vec<State>,
    event_years_ago: f64,
    caption: String,
    sources: Vec<String>,
}

struct Vent {
    site: Site,
    frame: RegionFrame,
    chord_sq: f64,
}

static VENTS: LazyLock<Vec<Vent>> = LazyLock::new(|| {
    let sites: Vec<Site> =
        serde_json::from_str(include_str!("../../../../data/volcanoes/volcanoes.json"))
            .expect("compiled volcano catalog");
    sites
        .into_iter()
        .map(|site| {
            assert!(
                !site.sources.is_empty() && !site.states.is_empty(),
                "missing provenance or states for {}",
                site.name
            );
            let center = geo_to_render(latlon_to_geo(site.lat, site.lon));
            let chord_sq = (site.radius_m / EARTH_RADIUS_M).powi(2);
            Vent {
                site,
                frame: RegionFrame { center },
                chord_sq,
            }
        })
        .collect()
});

impl Vent {
    fn state(&self, age: YearsBp) -> Option<&State> {
        self.site
            .states
            .iter()
            .find(|s| age.0 <= s.through_years_ago)
    }
    fn contains(&self, dir: RenderDir) -> bool {
        (dir.0 - self.frame.center.0).length_squared() <= self.chord_sq
    }
}

/// Events are eligible at the first existing stop after the eruption.
pub(crate) fn eruption(
    dir: RenderDir,
    age: YearsBp,
    older: YearsBp,
) -> Option<(u32, &'static str)> {
    let v = VENTS
        .iter()
        .find(|v| v.contains(dir) && (age.0..older.0).contains(&v.site.event_years_ago))?;
    Some((v.site.gvp, &v.site.caption))
}

fn ramp(lo: f64, hi: f64, x: f64) -> f64 {
    let t = ((x - lo) / (hi - lo)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) struct Stamp {
    pub height: f64,
    pub lake: Option<f64>,
    pub bare: bool,
    pub small_crater: bool,
    pub owns_water: bool,
}

/// Use the vent's own tangent plane, never the region's grid or centre.
/// Retain normal drainage at the foot. Inside the rim and upper slopes the
/// selected state owns the bed and water, even with no continental pass.
pub(super) fn stamp(
    dir: RenderDir,
    age: YearsBp,
    shift_at: impl FnOnce(RenderDir) -> f64,
    original: f64,
) -> Option<Stamp> {
    if age.0 > 100_000. || original <= 0. {
        return None;
    }
    let v = VENTS.iter().find(|v| v.contains(dir))?;
    let s = v.state(age)?;
    // Apply the same ICE-6G displacement as ETOPO. One value for the
    // whole edifice keeps a caldera lake level even across tile borders.
    let shift = shift_at(v.frame.center);
    let (x, z) = v.frame.dir_to_local(dir)?;
    let r = x.hypot(z);
    let base = v.site.radius_m;
    if r >= base {
        return None;
    }
    let d = if s.form == Form::Caldera {
        x.hypot(z * 1.25)
    } else {
        r
    };
    let flank = ((d - s.radius_m) / (base - s.radius_m)).clamp(0., 1.);
    let mut h = s.rim_m + (v.site.base_m - s.rim_m) * flank;
    if d < s.radius_m {
        let t = d / s.radius_m;
        let wall = if s.form == Form::Caldera {
            ramp(0.60, 1., t)
        } else {
            ramp(0.32, 1., t)
        };
        h = s.rim_m - s.depth_m * (1. - wall);
    } else if s.form == Form::Cone {
        // Radial erosion fades out at the summit and the foot.
        let angle = z.atan2(x);
        let groove = (17. * angle + 0.65 * (7. * angle).sin()).sin();
        h -= 55. * groove.powi(4) * 4. * flank * (1. - flank);
    }
    if s.form == Form::BreachNorth {
        let cut = ramp(0., 600., -z) * (1. - ramp(360., 970., x.abs()));
        h -= cut * (h - (s.rim_m - s.depth_m - 0.11 * (-z).max(0.))).max(0.);
    }
    let blend = ramp(0.68, 1., r / base);
    let height = (h + shift) * (1. - blend) + original * blend;
    Some(Stamp {
        height,
        lake: s.lake_m.filter(|_| d <= s.radius_m).map(|l| l + shift),
        bare: matches!(s.form, Form::Cinder | Form::BreachNorth) && r < base * 0.58,
        small_crater: s.small() && r < 900.,
        owns_water: r <= base * 0.68,
    })
}

impl State {
    fn small(&self) -> bool {
        self.radius_m > 0. && self.radius_m < 400.
    }
}

/// Fine crater parameters for the CPU and WESL ground readers. The two small
/// cones are continents apart. At most one intersects a 300 km inner field.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Crater {
    pub center_radius_rim: [f32; 4],
    pub depth_slope: [f32; 4],
}

impl Crater {
    pub(super) fn for_region(spec: RegionSpec, floor: impl Fn(RenderDir) -> Option<f64>) -> Self {
        let frame = RegionFrame {
            center: spec.center,
        };
        for v in VENTS.iter() {
            let Some(s) = v.state(spec.snapshot).filter(|s| s.small()) else {
                continue;
            };
            let Some((x, z)) = frame.dir_to_local(v.frame.center) else {
                continue;
            };
            if x.abs().max(z.abs()) > super::REGION_SIZE_M / 2. + 900. {
                continue;
            }
            let Some(bed) = floor(v.frame.center) else {
                continue;
            };
            let slope = (s.rim_m - v.site.base_m) / (v.site.radius_m - s.radius_m);
            return Self {
                center_radius_rim: [
                    x as f32,
                    z as f32,
                    s.radius_m as f32,
                    (bed + s.depth_m) as f32,
                ],
                depth_slope: [s.depth_m as f32, slope as f32, 0., 0.],
            };
        }
        Self::default()
    }

    /// Mirrored by crater_height in terrain_cdlod.wesl.
    pub(crate) fn height(self, x: f32, z: f32, h: f32) -> f32 {
        let [cx, cz, r, rim] = self.center_radius_rim;
        if r == 0. {
            return h;
        }
        let d = ((x - cx).powi(2) + (z - cz).powi(2)).sqrt();
        if d >= r + 400. {
            return h;
        }
        let [depth, slope, ..] = self.depth_slope;
        let t = ((d / r - 0.32) / 0.68).clamp(0., 1.);
        let profile = rim - depth * (1. - t * t * (3. - 2. * t)) - slope * (d - r).max(0.);
        let a = ((d - r - 100.) / 300.).clamp(0., 1.);
        profile + (h - profile) * (a * a * (3. - 2. * a))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::{LodSettings, blended_surface_m, drawn_ground_m, nearby_height_bound_m};
    use crate::worldgen::generate::{FieldKind, RegionGenerator, RegionGrid, Texel};
    use crate::worldgen::testkit::FnField;

    fn vent(id: u32) -> &'static Vent {
        VENTS.iter().find(|v| v.site.gvp == id).unwrap()
    }

    #[test]
    fn volcano_catalog_is_ordered_and_cited() {
        for (i, v) in VENTS.iter().enumerate() {
            let site = &v.site;
            assert!(VENTS[..i].iter().all(|u| u.site.gvp != site.gvp));
            assert!(site.sources.iter().all(|url| url.starts_with("https://")));
            assert!(
                site.states
                    .windows(2)
                    .all(|p| p[0].through_years_ago < p[1].through_years_ago)
            );
            for s in &site.states {
                assert!(s.radius_m < site.radius_m * 0.68 && s.depth_m >= 0.);
                if let Some(l) = s.lake_m {
                    assert!(s.rim_m - s.depth_m < l && l < s.rim_m);
                }
            }
        }
    }

    fn sample(id: u32, age: f64, x: f64, z: f64) -> Stamp {
        let dir = vent(id).frame.local_to_dir(x, z);
        stamp(dir, YearsBp(age), |_| 0., 1600.).unwrap()
    }

    #[test]
    fn volcano_birth_breach_and_collapse_follow_existing_stops() {
        assert_eq!(sample(341060, 100., 200., 0.).height, 2385.);
        assert!((sample(341060, 0., 200., 0.).height - 2809.).abs() < 0.01);
        assert_eq!(sample(321050, 100., 0., 0.).height, 2950.);
        let north = sample(321050, 0., 0., -970.);
        let south = sample(321050, 0., 0., 970.);
        assert!(north.height < 1900. && (south.height - 2549.).abs() < 0.01);
        let past = sample(322160, 8000., 0., 0.);
        assert_eq!((past.height, past.lake), (3700., None));
        let today = sample(322160, 0., 0., 0.);
        assert_eq!((today.height, today.lake), (1289., Some(1883.)));
        assert!(sample(322160, 0., 0., 4100.).lake.is_none());
    }

    #[test]
    fn volcano_keeps_coasts_deep_time_and_the_foot_unchanged() {
        for v in VENTS.iter() {
            assert!(stamp(v.frame.center, YearsBp(0.), |_| 0., -20.).is_none());
            assert!(stamp(v.frame.center, YearsBp(1e6), |_| 0., 1500.).is_none());
            assert!(
                stamp(
                    v.frame.local_to_dir(v.site.radius_m + 1., 0.),
                    YearsBp(0.),
                    |_| 0.,
                    1500.
                )
                .is_none()
            );
            let foot = stamp(
                v.frame.local_to_dir(v.site.radius_m - 0.1, 0.),
                YearsBp(0.),
                |_| 0.,
                1500.,
            )
            .unwrap();
            assert!((foot.height - 1500.).abs() < 0.01);
        }
    }

    fn terrain() -> FnField<impl Fn(RenderDir) -> f64 + Sync> {
        FnField {
            f: |_| 1700.,
            spacing_m: 18000.,
            koppen: None,
        }
    }

    fn spec(center: RenderDir, age: f64) -> RegionSpec {
        RegionSpec {
            inner_res: 33,
            apron_res: 17,
            ..RegionSpec::new(center, YearsBp(age), 7)
        }
    }

    #[test]
    fn volcano_summit_detail_does_not_lift_ocean() {
        let ocean = FnField {
            f: |_| -200.,
            spacing_m: 18000.,
            koppen: None,
        };
        let g = RegionGenerator::new(spec(vent(283030).frame.center, 0.), &ocean, None).finish();
        assert_eq!(g.crater(), Crater::default());
        assert!(blended_surface_m(&g, 0., 0.) <= 0.);
    }

    #[test]
    fn volcano_overlaps_agree_and_the_lake_disappears() {
        let v = vent(322160);
        let field = terrain();
        let at = |offset, age| -> Texel {
            RegionGenerator::new(spec(v.frame.local_to_dir(offset, 0.), age), &field, None)
                .sample_texel_in(FieldKind::Inner, v.frame.center)
        };
        let lake = at(0., 0.);
        assert_eq!(lake, at(60000., 0.));
        assert_eq!((lake.h, lake.water_level_m), (1289., 1883.));
        let cone = at(0., 8000.);
        assert_eq!(cone.h, 3700.);
        assert!(cone.water_level_m < cone.h);
    }

    fn grid(id: u32, age: f64) -> RegionGrid {
        RegionGenerator::new(spec(vent(id).frame.center, age), &terrain(), None).finish()
    }

    #[test]
    fn volcano_flight_reaches_floor_between_texels_and_skims_lake() {
        let settings = LodSettings::region();
        for (id, rim, radius, depth) in [(283030, 3776., 250., 250.), (341060, 2809., 200., 100.)] {
            let g = grid(id, 0.);
            let ground = |x| drawn_ground_m(&g, &settings, x, 0., 0);
            assert!((ground(radius) - rim).abs() < 3.);
            assert!((ground(0.) - (rim - depth)).abs() < 3.);
            assert!((blended_surface_m(&g, 0., 0.) - (rim - depth)).abs() < 1.);
            assert!(nearby_height_bound_m(&g, radius, 0., 10.) >= rim);
        }
        assert_eq!(grid(341060, 100.).crater(), Crater::default());
        assert_eq!(blended_surface_m(&grid(322160, 0.), 0., 0.), 1883.);
    }
}
