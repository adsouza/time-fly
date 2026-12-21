//! A single set of dated destinations for both sides of the dive.
use super::{GlobeDots, MarkerDot, view_ranges};
use crate::landmarks::models::{FULL_RANGE_M, far_range_m};
use bevy::{math::DVec2, prelude::*};
use timefly_core::{
    deep_time::{CalendarYear, YearsBp},
    flight::altitudes::{CLOUD_TOP_KM, GLOBE_START_ALTITUDE_KM},
    geo::{EARTH_RADIUS_KM, geo_to_render, latlon_to_geo},
    landmarks::{canals, lines, marks, standing_at, table},
    region::{REGION_SIZE_M, grid::RegionGrid},
    terrain::blended_surface_m,
};

/// Grow evenly per doubling of zoom. Reach full size before the dive cloud closes.
pub(super) fn diameter_px(altitude_m: f64) -> f32 {
    let km = (altitude_m / 1000.).clamp(CLOUD_TOP_KM, GLOBE_START_ALTITUDE_KM);
    let descent =
        (GLOBE_START_ALTITUDE_KM / km).ln() / (GLOBE_START_ALTITUDE_KM / CLOUD_TOP_KM).ln();
    3. + 4. * descent as f32
}

pub(super) fn region_style(sea_level_m: f32) -> Vec4 {
    Vec4::new(
        -8.,
        1.,
        (EARTH_RADIUS_KM * 1000.) as f32,
        view_ranges(sea_level_m).fog_end_m,
    )
}

struct Site {
    rank: u32,
    anchor: [f64; 2],
    size_m: f64,
    height_m: f64,
    /// Rock art made by [`EARLY_ROCK_ART`]: a small blue square in place of the star.
    early_rock_art: bool,
}

/// The table's category for rock art.
const ROCK_ART: &str = "rock art";
/// Rock art from up to here is marked with blue squares (owner's request, 2026-12-21).
const EARLY_ROCK_ART: CalendarYear = match CalendarYear::from_chronology(-7000) {
    Some(year) => year,
    None => unreachable!(),
};

fn is_early_rock_art(e: &table::Entry) -> bool {
    e.category == ROCK_ART && e.stages[0].from <= EARLY_ROCK_ART
}

impl Site {
    fn direction(&self) -> timefly_core::geo::RenderDir {
        geo_to_render(latlon_to_geo(self.anchor[0], self.anchor[1]))
    }

    /// At this slant range the model spans about 1.8 degrees. The star starts
    /// fading at twice that range, always within the renderer's far tier.
    ///
    /// A square instead stays until the figures themselves are drawn.
    fn fade_end_m(&self) -> f32 {
        if self.early_rock_art {
            return FULL_RANGE_M as f32;
        }
        (32. * self.size_m.max(self.height_m)).min(0.5 * far_range_m(self.size_m)) as f32
    }
}

fn sites(age: YearsBp, wall: Option<&lines::Sections>) -> Vec<Site> {
    if age.year() < table::OLDEST_YEAR {
        return Vec::new();
    }
    let mut sites: Vec<_> = table::shipped()
        .entries
        .iter()
        .filter(|e| e.outside_city && !e.inhabited_cliff_dwelling_at(age))
        .filter_map(|e| {
            let stage = standing_at(e, age)?;
            let [length, width] = e.footprint.rect;
            Some(Site {
                rank: e.rank,
                anchor: e.anchor,
                size_m: length.max(width),
                height_m: stage.top_m.unwrap_or(0.),
                early_rock_art: is_early_rock_art(e),
            })
        })
        .collect();

    // Ranked geoglyphs are painted on the ground. Aim at an actual figure
    // rather than at the empty space between widely separated figures.
    let year = age.year();
    for site in &marks::table().sites {
        if site.rank == 0 || !site.stands(year) {
            continue;
        }
        let mut lo = DVec2::splat(f64::INFINITY);
        let mut hi = -lo;
        let mut extend = |point: &[f64; 2]| {
            let p = DVec2::from(*point);
            lo = lo.min(p);
            hi = hi.max(p);
        };
        if let Some(figure) = site.figures.first() {
            figure.points.iter().for_each(&mut extend);
        } else if let Some(field) = site.fields.first() {
            field.triangles.iter().flatten().for_each(&mut extend);
        } else {
            continue;
        }
        let mid = (lo + hi) * 0.5;
        let extent = (hi - lo) * 111_195.;
        sites.push(Site {
            rank: site.rank,
            anchor: mid.to_array(),
            height_m: 0.,
            size_m: extent.x.max(extent.y * mid.x.to_radians().cos()),
            early_rock_art: false,
        });
    }
    // The Panama Canal already has its locks. On the other ranked canals,
    // use a point on a rural reach while that reach is visible.
    for id in ["li", "suez-north"] {
        if let Some((canal, reach)) = canals::table().reach(id)
            && let Some(rank) = canal.rank
            && let Some(look) = canals::look_at(reach, year)
            && let Some(course) = crate::region::canals::courses().get(id)
        {
            sites.push(Site {
                rank,
                anchor: course.points[course.points.len() / 2],
                size_m: look.width_m,
                height_m: 0.,
                early_rock_art: false,
            });
        }
    }
    // Aim at a standing section of the Great Wall near Badaling. Before
    // the Ming pass, follow the earlier wall closest to the same point.
    if let Some(wall) = wall {
        let pass = DVec2::from(lines::RESTORATIONS[0].at);
        let distance = |at: [f64; 2]| {
            let offset = (DVec2::from(at) - pass) * DVec2::new(1., pass.x.to_radians().cos());
            offset.length_squared()
        };
        if let Some(anchor) = wall
            .sections()
            .iter()
            .filter(|s| !matches!(s.era, lines::Era::Roman | lines::Era::City) && s.built <= year)
            .flat_map(|s| &s.points)
            .copied()
            .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))
        {
            sites.push(Site {
                rank: 3,
                anchor,
                size_m: 100.,
                height_m: 0.,
                early_rock_art: false,
            });
        }
    }
    // The few squares come first: a busy neighbour's star must not hide one at altitude.
    sites.sort_by_key(|s| (!s.early_rock_art, s.rank));
    sites
}

pub(super) fn globe(age: YearsBp, wall: Option<&lines::Sections>) -> GlobeDots {
    GlobeDots::landmarks(sites(age, wall).iter().map(|site| {
        let point = (site.direction().0 * EARTH_RADIUS_KM).as_vec3();
        (point, site.early_rock_art)
    }))
}

pub(super) fn regional(grid: &RegionGrid, wall: Option<&lines::Sections>) -> Vec<MarkerDot> {
    let basis = grid.spec.frame().basis();
    sites(grid.spec.snapshot, wall)
        .iter()
        .filter_map(|site| {
            let (x, z) = basis.dir_to_local(site.direction())?;
            (x.abs().max(z.abs()) <= REGION_SIZE_M * 0.5).then(|| MarkerDot {
                centre: Vec3::new(x as f32, blended_surface_m(grid, x, z), z as f32),
                size: site.fade_end_m(),
                accent: site.early_rock_art,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::{
        flight::altitudes::DIVE_ALTITUDE_KM,
        region::grid::{Field, RegionSpec},
    };

    #[test]
    fn grows_from_an_x_to_an_asterisk_before_the_cloud() {
        let start = GLOBE_START_ALTITUDE_KM * 1000.;
        let end = CLOUD_TOP_KM * 1000.;
        assert_eq!(diameter_px(start), 3.);
        assert_eq!(diameter_px((start * end).sqrt()), 5.);
        assert_eq!(diameter_px(end), 7.);
        assert_eq!(diameter_px(DIVE_ALTITUDE_KM * 1000.), 7.);
    }

    #[test]
    fn markers_follow_the_catalog_across_the_settlement_cutoff_and_relocations() {
        let marked = |id: &str, age| {
            let entry = table::shipped()
                .entries
                .iter()
                .find(|e| e.id == id)
                .unwrap();
            sites(age, None).iter().any(|s| s.anchor == entry.anchor)
        };
        assert!(sites(YearsBp(50_000.), None).is_empty());
        for year in [1800, 1820, 2026] {
            assert!(marked("stonehenge", YearsBp::of_year(year)));
        }
        assert!(!marked("cliff-palace", YearsBp::of_year(1200)));
        assert!(marked("cliff-palace", YearsBp::of_year(1280)));
        assert!(!marked("eiffel-tower", YearsBp(0.)));
        assert!(!marked("central-park", YearsBp(0.)));
        assert!(marked("millpu", YearsBp(0.)));
        for id in ["pink-terrace", "white-terrace"] {
            assert!(marked(id, YearsBp::of_year(1885)));
            assert!(!marked(id, YearsBp::of_year(1886)));
        }
        assert!(!marked("machu-picchu", YearsBp::of_year(1449)));
        assert!(marked("machu-picchu", YearsBp::of_year(1450)));
        assert!(marked("abu-simbel-original", YearsBp::of_year(1963)));
        assert!(!marked("abu-simbel-original", YearsBp::of_year(1964)));
        assert!(!marked("abu-simbel", YearsBp::of_year(1967)));
        assert!(marked("abu-simbel", YearsBp::of_year(1968)));
    }

    #[test]
    fn squares_mark_the_rock_art_made_by_7000_bce_at_every_later_stop() {
        let squares = |age| -> Vec<_> {
            let all = sites(age, None);
            // Squares lead, so no neighbour's star hides one on the globe.
            let count = all.iter().filter(|s| s.early_rock_art).count();
            assert!(all[..count].iter().all(|s| s.early_rock_art));
            let mut ids: Vec<_> = table::shipped()
                .entries
                .iter()
                .filter(|e| all[..count].iter().any(|s| s.anchor == e.anchor))
                .map(|e| e.id.as_str())
                .collect();
            ids.sort_unstable();
            ids
        };
        let early = [
            "cueva-de-las-manos",
            "fariseu-aurochs",
            "jebel-misma-camels",
            "qurta-aurochs",
            "sefar-great-god",
        ];
        assert_eq!(squares(YearsBp(21_000.)), ["fariseu-aurochs"]);
        assert_eq!(
            squares(YearsBp(11_995.)),
            ["fariseu-aurochs", "jebel-misma-camels", "qurta-aurochs"]
        );
        for age in [8_745., 3_645., 0.] {
            assert_eq!(squares(YearsBp(age)), early);
        }
        // Younger art keeps the landmarks' star.
        let now = sites(YearsBp(0.), None);
        let giraffes = now.iter().find(|s| s.anchor == [18.03028, 7.58056]);
        assert!(giraffes.is_some_and(|s| !s.early_rock_art));
    }

    #[test]
    fn a_square_stays_until_the_figures_are_drawn_and_carries_its_mark() {
        let age = YearsBp(21_000.);
        let site = &sites(age, None)[0];
        assert_eq!(f64::from(site.fade_end_m()), FULL_RANGE_M);
        let centre = site.direction();
        let field = |size| Field::dry(2, size, vec![140.; 4], vec![[0; 4]; 4]);
        let grid = RegionGrid {
            spec: RegionSpec::new(centre, age, 1),
            inner: field(REGION_SIZE_M),
            apron: field(REGION_SIZE_M * 8.),
            boulders: Vec::new(),
        };
        let dots = regional(&grid, None);
        assert_eq!(dots.len(), 1);
        assert!(dots[0].accent && dots[0].size == FULL_RANGE_M as f32);
    }

    #[test]
    fn mark_one_point_on_each_standing_wall_canal_or_geoglyph() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(crate::landmarks::wall_scene::WALL_PATH);
        let wall = lines::Sections::parse(&std::fs::read(path).unwrap()).unwrap();
        let now = sites(YearsBp(0.), Some(&wall));
        for rank in [3, 4, 7, 25, 63, 107] {
            assert_eq!(
                now.iter().filter(|s| s.rank == rank).count(),
                1,
                "rank {rank}"
            );
        }
        let before = sites(YearsBp::of_year(1800), Some(&wall));
        assert!(!before.iter().any(|s| s.rank == 25));
        assert!(before.iter().any(|s| s.rank == 3));
    }

    #[test]
    fn stars_target_the_same_ground_as_globe_markers_and_fade_within_draw_range() {
        let age = YearsBp(0.);
        let centre = geo_to_render(latlon_to_geo(51.178844, -1.826189));
        let field = |size| Field::dry(2, size, vec![111.; 4], vec![[0; 4]; 4]);
        let grid = RegionGrid {
            spec: RegionSpec::new(centre, age, 1),
            inner: field(REGION_SIZE_M),
            apron: field(REGION_SIZE_M * 8.),
            boulders: Vec::new(),
        };
        assert!(
            globe(age, None)
                .candidates()
                .contains(&(centre.0 * EARTH_RADIUS_KM).as_vec3())
        );
        let stars = regional(&grid, None);
        let star = stars.iter().find(|s| s.centre.xz().length() < 1.).unwrap();
        assert_eq!(star.centre.y, 111.);
        assert_eq!(star.size, 180. * 32.);
        for site in sites(age, None) {
            assert!(site.fade_end_m() > 0.);
            assert!(2. * f64::from(site.fade_end_m()) <= far_range_m(site.size_m) + 0.01);
        }
    }
}
