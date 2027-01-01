//! Dated, oriented building footprints for irregular blocks and multi-centre skylines.
use super::*;
use crate::region::frame::EARTH_RADIUS_M;
use serde::Deserialize;
use std::collections::BTreeMap;

const DISTRICT_M: i32 = 400;

// East, north, half-length, half-width, bearing north of east, height, start, exclusive end,
// and a documented tower's facing ([`Facing`] code: 0 unrecorded, 1 brick, 2 stone; left off by
// the surveys). Distances are metres. A zero end denotes a surviving building.
#[derive(Deserialize)]
struct Footprint {
    east: i32,
    north: i32,
    half_width: i32,
    half_depth: i32,
    yaw_deg: i32,
    height: i32,
    start: CalendarYear,
    end: CalendarYear,
    #[serde(default)]
    facing: Facing,
}

impl Footprint {
    fn stands(&self, year: CalendarYear) -> bool {
        year >= self.start && (self.end == CalendarYear(0) || year < self.end)
    }

    fn rect(&self) -> OrientedRect {
        OrientedRect {
            centre: [self.east.into(), -f64::from(self.north)],
            half: [self.half_width.into(), self.half_depth.into()],
            yaw: f64::from(self.yaw_deg).to_radians(),
        }
    }
}

#[derive(Deserialize)]
struct Bake {
    origin: [f64; 2],
    /// The year the survey saw every building in its bounds. A city's documented towers alone
    /// (`dated` in the plan) have none: they never claim their bounds whole.
    #[serde(default = "never_complete")]
    survey_year: CalendarYear,
    bounds: Vec<[i32; 4]>,
    buildings: Vec<Footprint>,
}

fn never_complete() -> CalendarYear {
    CalendarYear(i32::MAX)
}

struct Group {
    centre: RenderDir,
    first_year: CalendarYear,
    buildings: Vec<Footprint>,
}

struct Survey {
    frame: FrameBasis,
    bounds: Vec<[i32; 4]>,
    survey_year: CalendarYear,
    first_year: CalendarYear,
    radius_m: f64,
    max_half_diagonal: f64,
    groups: BTreeMap<[i32; 2], Group>,
}

impl Survey {
    /// Whether the point `x` metres east and `y` north of the survey's origin is in its bounds.
    fn in_bounds(&self, x: f64, y: f64) -> bool {
        self.bounds.iter().any(|&[w, s, e, n]| {
            x >= f64::from(w) && x <= f64::from(e) && y >= f64::from(s) && y <= f64::from(n)
        })
    }
}

fn surveys() -> &'static [Survey] {
    static DATA: OnceLock<Vec<Survey>> = OnceLock::new();
    DATA.get_or_init(|| {
        let manifest: serde_json::Value =
            serde_json::from_str(crate::packed::packed_text!("culture/skylines.json")).unwrap();
        manifest["surveys"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                let bake: Bake = serde_json::from_str(baked(p["id"].as_str().unwrap())).unwrap();
                let [lat, lon] = bake.origin;
                let frame = RegionFrame::at(lat, lon).basis();
                let mut groups = BTreeMap::new();
                let mut max_half_diagonal = 0.0_f64;
                let mut first_year = bake.survey_year;
                for b in bake.buildings {
                    let ij = [
                        b.east.div_euclid(DISTRICT_M),
                        b.north.div_euclid(DISTRICT_M),
                    ];
                    let g = groups.entry(ij).or_insert_with(|| Group {
                        centre: frame.local_to_dir(
                            f64::from((ij[0] * 2 + 1) * DISTRICT_M) / 2.,
                            -f64::from((ij[1] * 2 + 1) * DISTRICT_M) / 2.,
                        ),
                        first_year: b.start,
                        buildings: Vec::new(),
                    });
                    g.first_year = g.first_year.min(b.start);
                    first_year = first_year.min(b.start);
                    max_half_diagonal =
                        max_half_diagonal.max(f64::from(b.half_width).hypot(b.half_depth.into()));
                    g.buildings.push(b);
                }
                let radius_m = bake
                    .bounds
                    .iter()
                    .map(|&[x, y, u, v]| {
                        f64::from(x.abs().max(u.abs())).hypot(y.abs().max(v.abs()).into())
                    })
                    .fold(0.0_f64, f64::max);
                Survey {
                    frame,
                    bounds: bake.bounds,
                    survey_year: bake.survey_year,
                    first_year,
                    radius_m,
                    max_half_diagonal,
                    groups,
                }
            })
            .collect()
    })
}

pub(super) fn districts(
    basis: &FrameBasis,
    tile: TileRect,
    age: YearsBp,
    mut add: impl FnMut(District, [i32; 2], usize, RenderDir),
) {
    let year = age.year();
    let [x, z] = tile.min_m;
    let half = tile.size_m / 2.;
    let tile_centre = basis.local_to_dir(x + half, z + half);
    for (p, s) in surveys()
        .iter()
        .enumerate()
        .filter(|(_, s)| year >= s.first_year)
    {
        // District centres can sit up to half a district diagonal outside the footprint bounds.
        let reach = (s.radius_m + f64::from(DISTRICT_M) + half.hypot(half)) / EARTH_RADIUS_M;
        if (tile_centre.0 - s.frame.center).length_squared() > reach * reach {
            continue;
        }
        for (&ij, g) in &s.groups {
            if year >= g.first_year && g.buildings.iter().any(|b| b.stands(year)) {
                add(
                    District::Survey {
                        plan: p as u16,
                        ij,
                        year,
                    },
                    ij,
                    p + shipped().len(),
                    g.centre,
                );
            }
        }
    }
}

/// Whether `d` lies in the bounds of a survey that by `age` had seen every building in them.
pub(super) fn surveyed_whole(d: RenderDir, age: YearsBp) -> bool {
    let year = age.year();
    surveys().iter().any(|s| {
        let reach = s.radius_m / EARTH_RADIUS_M;
        year >= s.survey_year
            && (d.0 - s.frame.center).length_squared() <= reach * reach
            && s.frame
                .dir_to_local(d)
                .is_some_and(|(x, z)| s.in_bounds(x, -z))
    })
}

pub(super) fn claims(d: RenderDir, age: YearsBp, margin: f64) -> bool {
    let year = age.year();
    surveys().iter().any(|s| {
        let reach = (s.radius_m + s.max_half_diagonal + margin) / EARTH_RADIUS_M;
        if year < s.first_year || (d.0 - s.frame.center).length_squared() > reach * reach {
            return false;
        }
        let Some((x, z)) = s.frame.dir_to_local(d) else {
            return false;
        };
        let y = -z;
        if year >= s.survey_year && s.in_bounds(x, y) {
            return true;
        }
        // Earlier surveys are incomplete. Let historical fabric reach the dated buildings.
        let r = margin + s.max_half_diagonal;
        let bin = |m: f64| (m / f64::from(DISTRICT_M)).floor() as i32;
        (bin(x - r)..=bin(x + r)).any(|i| {
            (bin(y - r)..=bin(y + r)).any(|j| {
                s.groups.get(&[i, j]).is_some_and(|g| {
                    year >= g.first_year
                        && g.buildings
                            .iter()
                            .any(|b| b.stands(year) && b.rect().contains(x, z, margin))
                })
            })
        })
    })
}

pub(super) fn layout(plan: u16, ij: [i32; 2], year: CalendarYear, centre: RenderDir) -> Layout {
    let s = &surveys()[usize::from(plan)];
    let group = &s.groups[&ij];
    let local = RegionFrame { center: centre }.basis();
    let mut out = Layout::default();
    for b in group.buildings.iter().filter(|b| b.stands(year)) {
        let mut footprint = b.rect();
        let [x, z] = footprint.centre;
        let project = |x| local.dir_to_local(s.frame.local_to_dir(x, z)).unwrap();
        let (u, v) = project(x);
        let (e, n) = project(x + 10.);
        footprint.centre = [u, v];
        footprint.yaw += (v - n).atan2(e - u);
        out.buildings.push(dated_building(
            footprint,
            b.height as f32,
            b.start,
            masonry(b.facing, [b.east, b.north]),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};

    // Go through site enumeration and the shared layout entry point so the dates, projection,
    // district boundaries and metre-scale heights are all checked as the renderer sees them.
    fn nearby(lat: f64, lon: f64, year: i32, radius: f64) -> Vec<f32> {
        nearby_buildings(lat, lon, year, radius)
            .iter()
            .map(|b| b.height_m)
            .collect()
    }

    fn nearby_buildings(lat: f64, lon: f64, year: i32, radius: f64) -> Vec<Building> {
        let centre = geo_to_render(latlon_to_geo(lat, lon));
        let basis = RegionFrame { center: centre }.basis();
        let tile = TileRect {
            min_m: [-800.; 2],
            size_m: 1600.,
        };
        let mut heights = Vec::new();
        for site in crate::settlement::city::skyline::sites_in(
            &Kits::single(),
            &basis,
            tile,
            YearsBp::of_year(year),
        ) {
            let SiteOrigin::Skyline(d) = site.origin else {
                unreachable!()
            };
            let local = RegionFrame {
                center: site.centre,
            }
            .basis();
            for b in crate::settlement::city::skyline::layout(d, site.centre).buildings {
                let [x, z] = b.footprint.centre;
                let (x, z) = basis.dir_to_local(local.local_to_dir(x, z)).unwrap();
                if x.hypot(z) <= radius {
                    heights.push(b);
                }
            }
        }
        heights
    }

    #[test]
    fn shenzhen_towers_follow_their_own_centres_and_dates() {
        for (lat, lon, height, year) in [
            (22.53664, 114.05036, 599., 2017),
            (22.54534, 114.10552, 384., 1996),
            (22.54571, 114.10158, 442., 2011),
            (22.54321, 114.11466, 160., 1985),
        ] {
            assert!(!nearby(lat, lon, year - 1, 75.).contains(&height));
            assert!(nearby(lat, lon, year, 75.).contains(&height));
            assert!(nearby(lat, lon, 2026, 75.).contains(&height));
        }
        assert!(nearby(22.54321, 114.11466, 1929, 700.).is_empty());
        assert!(nearby(22.541, 114.079, 2026, 250.).len() > 10);
    }

    #[test]
    fn pudong_survey_preserves_the_height_scale_and_dates() {
        let near_taiping = |year| nearby(31.236098, 121.498918, year, 30.);
        assert!(near_taiping(2026).contains(&238.));
        assert!(near_taiping(1991).is_empty());
        assert!(nearby(31.238837, 121.502518, 1991, 30.).contains(&9.));
        // The Oriental Pearl is rendered by its dated landmark model.
        assert!(nearby(31.2418925, 121.4952605, 2026, 15.).is_empty());
    }

    #[test]
    fn chicago_succeeding_towers_keep_their_occupations() {
        let at_morrison = |year| nearby(41.8816, -87.6307, year, 120.);
        assert!(at_morrison(1929).contains(&160.));
        assert!(!at_morrison(1965).contains(&160.));
        assert!(at_morrison(1991).contains(&260.));
        assert!(!nearby(41.8781, -87.6359, 1929, 100.).contains(&442.));
        assert!(nearby(41.8781, -87.6359, 1991, 100.).contains(&442.));
    }

    #[test]
    fn documented_towers_rise_in_their_own_years() {
        for (lat, lon, height, year) in [
            (48.8421, 2.322, 210., 1973),       // Tour Montparnasse
            (51.51528, -0.08389, 183., 1980),   // Tower 42
            (35.68972, 139.69222, 243., 1991),  // Tokyo Metropolitan Government
            (22.2793, 114.1617, 367., 1990),    // Bank of China Tower
            (55.74722, 37.64278, 176., 1952),   // Kotelnicheskaya Embankment
            (43.64884, -79.38176, 298., 1975),  // First Canadian Place
            (-33.86520, 151.20766, 170., 1967), // Australia Square
        ] {
            assert!(
                !nearby(lat, lon, year - 1, 75.).contains(&height),
                "{lat} {lon}"
            );
            assert!(nearby(lat, lon, year, 75.).contains(&height), "{lat} {lon}");
            assert!(nearby(lat, lon, 1991, 75.).contains(&height), "{lat} {lon}");
            // The Present's surveyed metro buildings take over.
            assert!(
                !nearby(lat, lon, 2026, 75.).contains(&height),
                "{lat} {lon}"
            );
        }
    }

    #[test]
    fn the_1950_stop_shows_the_few_towers_standing_then() {
        for (lat, lon, height) in [
            (31.23560, 121.46700, 84.),   // Park Hotel, Shanghai
            (-23.54583, -46.63389, 161.), // Altino Arantes, São Paulo
            (43.64613, -79.38156, 124.),  // Royal York, Toronto
            (22.28, 114.1594, 70.),       // HSBC's 1935 building, Hong Kong
        ] {
            assert!(nearby(lat, lon, 1950, 75.).contains(&height), "{lat} {lon}");
        }
        // Demolished towers leave in their years.
        assert!(!nearby(22.28, 114.1594, 1991, 75.).contains(&70.));
        assert!(nearby(51.5158, -0.087, 1991, 75.).contains(&100.));
        assert!(!nearby(51.5158, -0.087, 2010, 75.).contains(&100.));
        // No dated tower stood in London or Paris at 1950.
        assert!(nearby(51.5145, -0.105, 1950, 800.).is_empty());
        assert!(nearby(48.8919, 2.2437, 1950, 800.).is_empty());
    }

    /// Towers built before glass curtain walls stand in pale stone or brick (Tony, 2026-12-17:
    /// "pale limestone instead of brick for early stone towers like the Royal York").
    #[test]
    fn towers_before_curtain_walls_are_masonry() {
        use crate::settlement::layout::{MATERIAL_BAKED_BRICK, MATERIAL_MONUMENT, MATERIAL_STONE};
        let tower = |lat, lon, year, height| {
            nearby_buildings(lat, lon, year, 75.)
                .into_iter()
                .find(|b| b.height_m == height)
                .unwrap_or_else(|| panic!("{lat} {lon}"))
                .material
        };
        // Documented facings: the Royal York (1929) and Kotelnicheskaya (1952) in pale stone,
        // Shanghai's Park Hotel (1934) in dark brick.
        assert_eq!(tower(43.64613, -79.38156, 1950, 124.), MATERIAL_STONE);
        assert_eq!(tower(55.74722, 37.64278, 1991, 176.), MATERIAL_STONE);
        assert_eq!(tower(31.23560, 121.46700, 1950, 84.), MATERIAL_BAKED_BRICK);
        // A surveyed city's early tower (the Chicago Temple, 1924) is one or the other.
        let temple = tower(41.88286, -87.63061, 1991, 173.);
        assert!(temple == MATERIAL_STONE || temple == MATERIAL_BAKED_BRICK);
        // First Canadian Place (1975) and Tour Montparnasse (1973) are glass.
        assert_eq!(tower(43.64884, -79.38176, 1991, 298.), MATERIAL_MONUMENT);
        assert_eq!(tower(48.8421, 2.322, 1991, 210.), MATERIAL_MONUMENT);
    }

    #[test]
    fn documented_towers_claim_only_their_own_footprints() {
        // Between La Défense's towers and in the City's streets the fabric stays.
        for (lat, lon) in [(48.8790, 2.2700), (51.5120, -0.0950), (22.2820, 114.1700)] {
            let d = geo_to_render(latlon_to_geo(lat, lon));
            for year in [1950, 1991, 2026] {
                assert!(
                    !claims(d, YearsBp::of_year(year), 30.),
                    "{lat} {lon} {year}"
                );
            }
        }
        let tower = geo_to_render(latlon_to_geo(48.8421, 2.322));
        assert!(claims(tower, YearsBp::of_year(1991), 0.));
        assert!(!claims(tower, YearsBp::of_year(1950), 0.));
    }

    /// Montreal's towers of 1991 stand among its houses, which keep off their outlines one by one;
    /// Chicago's, all of them surveyed, are their city.
    #[test]
    fn the_citys_houses_run_up_to_its_documented_towers() {
        let fabric = |lat, lon, year| {
            let d = geo_to_render(latlon_to_geo(lat, lon));
            !super::super::claims_fabric(d, YearsBp::of_year(year), 100.)
        };
        for (lat, lon) in [
            (45.5015, -73.5695),
            (45.5000, -73.5680),
            (53.5430, -113.4930),
        ] {
            assert!(
                fabric(lat, lon, 1974) && fabric(lat, lon, 1991),
                "{lat} {lon}"
            );
        }
        assert!(!fabric(41.8827, -87.6300, 2026));
    }

    #[test]
    fn survey_keeps_open_ground_and_the_outer_fabric() {
        for (lat, lon) in [
            (41.8827, -87.6217),
            (41.8883, -87.6265),
            (22.5427, 114.0543),
        ] {
            let d = geo_to_render(latlon_to_geo(lat, lon));
            assert!(claims(d, YearsBp(0.), 0.));
            assert!(nearby(lat, lon, 2026, 24.).is_empty(), "{lat} {lon}");
        }
        assert!(!claims(
            geo_to_render(latlon_to_geo(22.56, 114.096)),
            YearsBp(0.),
            30.
        ));
        assert!(!claims(
            geo_to_render(latlon_to_geo(22.53664, 114.05036)),
            YearsBp::of_year(1991),
            30.
        ));
    }

    #[test]
    fn istanbul_towers_appear_by_completion_year() {
        let sabanci = geo_to_render(latlon_to_geo(41.0789, 29.0092));
        let isbank = geo_to_render(latlon_to_geo(41.0825, 29.0124));
        let cbrt = geo_to_render(latlon_to_geo(40.9985, 29.1105));
        assert!(!claims(sabanci, YearsBp::of_year(1929), 0.));
        assert!(!claims(sabanci, YearsBp::of_year(1991), 0.));
        assert!(claims(sabanci, YearsBp::of_year(2005), 0.));
        assert!(claims(isbank, YearsBp::of_year(2005), 0.));
        assert!(!claims(cbrt, YearsBp::of_year(2020), 0.));
        assert!(claims(cbrt, YearsBp::of_year(2025), 0.));
        assert!(claims(cbrt, YearsBp::of_year(2026), 0.));
    }

    #[test]
    fn delhi_towers_appear_by_completion_year() {
        let civic = geo_to_render(latlon_to_geo(28.6426, 77.2268));
        let supernova = geo_to_render(latlon_to_geo(28.5458, 77.3198));
        assert!(!claims(civic, YearsBp::of_year(1991), 0.));
        assert!(claims(civic, YearsBp::of_year(2015), 0.));
        assert!(!claims(supernova, YearsBp::of_year(2020), 0.));
        assert!(claims(supernova, YearsBp::of_year(2025), 0.));
    }

    #[test]
    fn beijing_cbd_towers_rise_progressively_by_era() {
        assert!(nearby(39.9116, 116.4606, 1950, 800.).is_empty());
        assert!(nearby(39.9211, 116.4557, 1991, 100.).contains(&208.));
        assert!(!nearby(39.9095, 116.4555, 1991, 100.).contains(&330.));
        assert!(nearby(39.9095, 116.4555, 2010, 100.).contains(&330.));
        assert!(!nearby(39.9116, 116.4606, 2017, 100.).contains(&528.));
        assert!(nearby(39.9116, 116.4606, 2018, 100.).contains(&528.));
        assert!(nearby(39.9116, 116.4606, 2026, 100.).contains(&528.));
    }

    #[test]
    fn beijing_districts_survey_covers_outer_centres_without_claiming_inner_city() {
        for (name, lat, lon) in [
            ("CBD", 39.915, 116.450),
            ("Financial Street", 39.916, 116.355),
            ("Zhongguancun", 39.982, 116.316),
            ("Wangjing", 39.997, 116.474),
            ("Lize", 39.866, 116.323),
        ] {
            let modern = nearby(lat, lon, 2026, 200.);
            assert!(
                modern.len() > 5,
                "{name} expected >5 buildings at 2026, got {}",
                modern.len()
            );
            assert!(
                modern.iter().any(|&h| h >= 20.0),
                "{name} expected GHSL/reported heights >= 20 m, got max {:?}",
                modern.iter().copied().fold(0.0_f32, f32::max)
            );
            assert!(
                nearby(lat, lon, 1991, 200.).is_empty(),
                "{name} should not contain 2026 survey buildings in 1991"
            );
        }
        // Forbidden City / Inner City remains unclaimed for beijing-1 / historical fabric.
        assert!(!claims(
            geo_to_render(latlon_to_geo(39.916, 116.391)),
            YearsBp::of_year(2026),
            30.
        ));
        // CCTV HQ footprint stays cleared of surveyed boxes.
        assert!(nearby(39.91347, 116.45805, 2026, 30.).is_empty());
    }

    #[test]
    fn hanoi_towers_rise_progressively_by_era() {
        assert!(nearby(21.0169, 105.7840, 1991, 800.).is_empty());
        assert!(nearby(21.0269, 105.8568, 2002, 100.).contains(&130.));
        assert!(!nearby(21.0169, 105.7840, 2010, 100.).contains(&329.));
        assert!(nearby(21.0169, 105.7840, 2011, 100.).contains(&329.));
        assert!(!nearby(21.0319, 105.8126, 2013, 100.).contains(&272.));
        assert!(nearby(21.0319, 105.8126, 2014, 100.).contains(&272.));
        assert!(nearby(20.9912, 105.9465, 2026, 100.).contains(&226.));
    }

    #[test]
    fn xian_towers_rise_progressively_by_era() {
        let zhongxin = geo_to_render(latlon_to_geo(34.2652, 108.9522));
        let greenland = geo_to_render(latlon_to_geo(34.1972, 108.8672));
        let glory = geo_to_render(latlon_to_geo(34.1924, 108.8634));
        assert!(!claims(zhongxin, YearsBp::of_year(1991), 0.));
        assert!(claims(zhongxin, YearsBp::of_year(2005), 0.));
        assert!(!claims(greenland, YearsBp::of_year(2010), 0.));
        assert!(claims(greenland, YearsBp::of_year(2016), 0.));
        assert!(!claims(glory, YearsBp::of_year(2020), 0.));
        assert!(claims(glory, YearsBp::of_year(2025), 0.));
        assert!(claims(glory, YearsBp::of_year(2026), 0.));
    }

    #[test]
    fn expanded_global_tower_surveys_rise_and_fall_by_era() {
        use crate::settlement::layout::{MATERIAL_BAKED_BRICK, MATERIAL_STONE};
        assert_eq!(surveys().len(), 46);

        // Pre-1958 iconic masonry towers stand with stone or brick facing.
        for (name, lat, lon, height, year, expected_mat) in [
            (
                "Custom House Tower",
                42.35905,
                -71.05357,
                151.,
                1915,
                MATERIAL_STONE,
            ),
            (
                "Smith Tower",
                47.60198,
                -122.33173,
                149.,
                1914,
                MATERIAL_STONE,
            ),
            (
                "Marine Building",
                49.28751,
                -123.11710,
                98.,
                1930,
                MATERIAL_BAKED_BRICK,
            ),
            (
                "Barolo Palace",
                -34.60966,
                -58.38573,
                100.,
                1923,
                MATERIAL_STONE,
            ),
            (
                "Edificio A Noite",
                -22.89727,
                -43.18111,
                102.,
                1929,
                MATERIAL_STONE,
            ),
            (
                "Ansteys Building",
                -26.20334,
                28.04415,
                74.,
                1937,
                MATERIAL_STONE,
            ),
            (
                "Seattle Tower",
                47.607688,
                -122.335457,
                107.,
                1929,
                MATERIAL_BAKED_BRICK,
            ),
        ] {
            assert!(!nearby(lat, lon, year - 1, 75.).contains(&height), "{name}");
            let match_b = nearby_buildings(lat, lon, year, 75.)
                .into_iter()
                .find(|b| b.height_m == height)
                .unwrap_or_else(|| panic!("{name} missing in {year}"));
            assert_eq!(match_b.material, expected_mat, "{name} material");
        }

        // Demolished towers stand during their lifetimes and vanish at until_year.
        for (name, lat, lon, height, from_y, until_y) in [
            ("One Meridian Plaza", 39.95139, -75.16472, 150., 1972, 1999),
            (
                "Empire Landmark Hotel",
                49.28810,
                -123.13100,
                120.,
                1973,
                2018,
            ),
            ("AfE-Turm", 50.11610, 8.65083, 116., 1972, 2014),
            ("Richfield Tower", 34.05070, -118.25520, 113., 1929, 1969),
            ("Escom House", -26.20440, 28.04220, 72., 1937, 1983),
        ] {
            assert!(
                !nearby(lat, lon, from_y - 1, 75.).contains(&height),
                "{name} pre"
            );
            assert!(
                nearby(lat, lon, from_y, 75.).contains(&height),
                "{name} built"
            );
            assert!(
                nearby(lat, lon, until_y - 1, 75.).contains(&height),
                "{name} last"
            );
            assert!(
                !nearby(lat, lon, until_y, 75.).contains(&height),
                "{name} gone"
            );
        }

        // Representative modern towers across the new global cities (until_year=2026 yields to modern packs; until_year=0 stays at 2026).
        for (name, lat, lon, height, year, persists_2026) in [
            ("Lotte World Tower", 37.51254, 127.10266, 555., 2017, false),
            (
                "Ciel Vignette Collection",
                25.08738,
                55.14470,
                377.,
                2025,
                false,
            ),
            ("Guoco Tower", 1.27702, 103.84547, 290., 2016, false),
            ("Affin Bank TRX", 3.14181, 101.71869, 233., 2021, false),
            (
                "Three Sixty West Tower B",
                19.01098,
                72.82264,
                361.,
                2023,
                true,
            ),
            ("Swanston Central", -37.80613, 144.96195, 237., 2020, false),
            ("Kollhoff-Tower", 52.50910, 13.37440, 103., 1999, true),
            (
                "Edge East Side Tower",
                52.50602,
                13.44856,
                142.,
                2023,
                false,
            ),
            (
                "King Power MahaNakhon",
                13.72346,
                100.52820,
                314.,
                2016,
                false,
            ),
            ("Autograph Tower", -6.19898, 106.82235, 383., 2022, true),
            ("Century Spire", 14.566339, 121.028159, 245., 2022, false),
            ("Torre de Cristal", 40.47821, -3.68751, 249., 2008, false),
            ("Unicredit Tower A", 45.48386, 9.18991, 218., 2012, false),
            (
                "JPMorgan Chase Tower",
                29.76040,
                -95.36401,
                305.,
                1982,
                false,
            ),
            (
                "Bank of America Plaza",
                32.78001,
                -96.80390,
                281.,
                1985,
                false,
            ),
            ("Panorama Tower", 25.76304, -80.19036, 265., 2017, false),
            ("Barolo Palace (u0)", -34.60966, -58.38573, 100., 1923, true),
            (
                "Ansteys Building (u0)",
                -26.20334,
                28.04415,
                74.,
                1937,
                true,
            ),
        ] {
            assert!(
                !nearby(lat, lon, year - 1, 75.).contains(&height),
                "{name} pre"
            );
            assert!(
                nearby(lat, lon, year, 75.).contains(&height),
                "{name} built"
            );
            assert_eq!(
                nearby(lat, lon, 2026, 75.).contains(&height),
                persists_2026,
                "{name} 2026 persistence"
            );
        }
    }
}
