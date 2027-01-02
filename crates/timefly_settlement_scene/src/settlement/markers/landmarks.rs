//! A single set of dated destinations for both sides of the dive.
use super::{GlobeDots, Glyph, MarkerDot, view_ranges};
use crate::landmarks::models::{FULL_RANGE_M, far_range_m};
use bevy::{math::DVec2, prelude::*};
use timefly_core::{
    deep_time::YearsBp,
    falls,
    geo::{EARTH_RADIUS_KM, geo_to_latlon, geo_to_render, latlon_to_geo},
    landmarks::{canals, lines, marks, standing_at, table, wrecks},
    maritime,
    region::{REGION_SIZE_M, grid::RegionGrid},
    terrain::blended_surface_m,
};

pub(super) const GLOBE_RADIUS_MIN: f32 = 2.5;
pub(super) const GLOBE_RADIUS_MAX: f32 = 8.0;

/// Grow evenly per doubling of zoom, reaching the region star radius by the cloud top.
pub(super) fn radius_720(altitude_m: f64) -> f32 {
    GLOBE_RADIUS_MIN + (GLOBE_RADIUS_MAX - GLOBE_RADIUS_MIN) * super::globe_descent(altitude_m)
}

pub(super) fn region_style(sea_level_m: f32) -> Vec4 {
    Vec4::new(
        -GLOBE_RADIUS_MAX,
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
    /// A star for most. Rock art of any age has a small blue square, and a mine a black
    /// spade (owner's requests, 2026-12-22 and 2026-12-26). A famous wreck has a tiny ship, a
    /// boating place a tiny rowing boat, a great waterfall a blue drop, and a castle a little
    /// castle.
    glyph: Glyph,
    /// Whether it shows on the globe too, or over its region only.
    on_globe: bool,
}

/// The table's category for rock art, marked with blue squares (owner's request, 2026-12-21).
const ROCK_ART: &str = "rock art";

/// A boating place's mark starts to fade at 3.2 km, where its boats begin to tell, and is gone at
/// half that ([`Site::fade_end_m`]).
const BOATING_SIZE_M: f64 = 50.;

/// However wide a waterfall is, its drop starts to fade at 7.7 km, where its white water and mist
/// begin to tell, and is gone at half that.
const DROP_SIZE_M: f64 = 120.;

impl Site {
    fn direction(&self) -> timefly_core::geo::RenderDir {
        geo_to_render(latlon_to_geo(self.anchor[0], self.anchor[1]))
    }

    /// At this slant range the model spans about 1.8 degrees. The star starts
    /// fading at twice that range, always within the renderer's far tier.
    ///
    /// A square instead stays until the figures themselves are drawn.
    fn fade_end_m(&self) -> f32 {
        if self.glyph == Glyph::Accent {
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
        .filter(|e| !e.inhabited_cliff_dwelling_at(age))
        .filter_map(|e| {
            let stage = standing_at(e, age)?;
            let mine = timefly_landmarks::is_mine(&e.id) || timefly_landmarks::is_open_mine(stage);
            // A mine in a city has its spade as well: the city's own marker doesn't tell of it.
            // A castle in a city has its own mark too, but over the region only (owner's request,
            // 2026-12-29).
            if !(e.outside_city || mine || e.castle) {
                return None;
            }
            let [length, width] = e.footprint.rect;
            Some(Site {
                rank: e.rank,
                anchor: e.anchor,
                size_m: length.max(width),
                height_m: stage.top_m.unwrap_or(0.),
                glyph: if e.category == ROCK_ART {
                    Glyph::Accent
                } else if mine {
                    Glyph::Spade
                } else if e.castle {
                    Glyph::Castle
                } else {
                    Glyph::Plain
                },
                on_globe: e.outside_city || mine,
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
            glyph: Glyph::Plain,
            on_globe: true,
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
                glyph: Glyph::Plain,
                on_globe: true,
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
                glyph: Glyph::Plain,
                on_globe: true,
            });
        }
    }
    // The mines' and the wrecks' marks are the globe's only: over a region their own signs lead
    // the way ([`crate::landmarks::eyes`]).
    sites.extend(wrecks::lying(age).map(|(wreck, _)| Site {
        rank: 0,
        anchor: wreck.anchor,
        size_m: wreck.length_m,
        height_m: 0.,
        glyph: if wreck.ship.is_art() {
            Glyph::Statue
        } else {
            Glyph::Ship
        },
        on_globe: true,
    }));
    sites.extend(maritime::boating_places(age).map(|place| {
        let (lat, lon) = geo_to_latlon(place.at);
        Site {
            rank: 0,
            anchor: [lat, lon],
            size_m: BOATING_SIZE_M,
            height_m: 0.,
            glyph: Glyph::Rowboat,
            on_globe: place.on_globe,
        }
    }));
    sites.extend(falls::sites(age).map(|site| Site {
        rank: 0,
        anchor: site.at,
        size_m: site.width_m.min(DROP_SIZE_M),
        height_m: site.drop_m,
        glyph: Glyph::Droplet,
        on_globe: true,
    }));
    // The few squares, spades, ships, statues, drops and boats come first, then the castles: a
    // busy neighbour's star must not hide one at altitude.
    let place = |glyph| match glyph {
        Glyph::Accent => 0,
        Glyph::Spade => 1,
        Glyph::Ship | Glyph::Statue | Glyph::Rowboat | Glyph::Droplet => 2,
        Glyph::Castle => 3,
        Glyph::Plain => 4,
    };
    sites.sort_by_key(|s| (place(s.glyph), s.rank));
    sites
}

pub(super) fn globe(age: YearsBp, wall: Option<&lines::Sections>) -> GlobeDots {
    let sites = sites(age, wall);
    GlobeDots::landmarks(sites.iter().filter(|site| site.on_globe).map(|site| {
        let point = (site.direction().0 * EARTH_RADIUS_KM).as_vec3();
        (point, site.glyph)
    }))
}

/// The region's stars, squares, castles (when `show_castles`), rowing boats and drops. A mine or a wreck has none here: its own spade or ship stands
/// over it at every height and leads the way in ([`crate::landmarks::eyes`]).
pub(super) fn regional(
    grid: &RegionGrid,
    wall: Option<&lines::Sections>,
    show_castles: bool,
) -> Vec<MarkerDot> {
    let basis = grid.spec.frame().basis();
    sites(grid.spec.snapshot, wall)
        .iter()
        .filter(|site| !matches!(site.glyph, Glyph::Spade | Glyph::Ship | Glyph::Statue))
        .filter(|site| show_castles || site.glyph != Glyph::Castle)
        .filter_map(|site| {
            let (x, z) = basis.dir_to_local(site.direction())?;
            (x.abs().max(z.abs()) <= REGION_SIZE_M * 0.5).then(|| MarkerDot {
                centre: Vec3::new(x as f32, blended_surface_m(grid, x, z), z as f32),
                size: site.fade_end_m(),
                glyph: site.glyph,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::{
        flight::altitudes::{CLOUD_TOP_KM, DIVE_ALTITUDE_KM, GLOBE_START_ALTITUDE_KM},
        region::grid::{Field, RegionSpec},
    };

    #[test]
    fn grows_smoothly_to_region_star_radius_before_the_cloud() {
        let start = GLOBE_START_ALTITUDE_KM * 1000.;
        let end = CLOUD_TOP_KM * 1000.;
        assert_eq!(radius_720(start), GLOBE_RADIUS_MIN);
        assert_eq!(
            radius_720((start * end).sqrt()),
            0.5 * (GLOBE_RADIUS_MIN + GLOBE_RADIUS_MAX)
        );
        assert_eq!(radius_720(end), GLOBE_RADIUS_MAX);
        assert_eq!(radius_720(DIVE_ALTITUDE_KM * 1000.), GLOBE_RADIUS_MAX);
        assert_eq!(radius_720(end), -region_style(230_000.).x);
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
        assert!(sites(YearsBp(400_000.), None).is_empty());
        for id in [
            "denisova-cave",
            "liang-bua",
            "shanidar-cave",
            "gorhams-cave",
            "carmel-caves",
            "kaldar-cave",
        ] {
            assert!(marked(id, YearsBp(50_000.)), "{id}");
        }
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
    fn squares_mark_the_rock_art_of_any_age_at_every_later_stop() {
        let squares = |age| -> Vec<_> {
            let all = sites(age, None);
            // Squares lead, so no neighbour's star hides one on the globe.
            let count = all.iter().filter(|s| s.glyph == Glyph::Accent).count();
            assert!(all[..count].iter().all(|s| s.glyph == Glyph::Accent));
            let mut ids: Vec<_> = table::shipped()
                .entries
                .iter()
                .filter(|e| all[..count].iter().any(|s| s.anchor == e.anchor))
                .map(|e| e.id.as_str())
                .collect();
            ids.sort_unstable();
            ids
        };
        assert_eq!(
            squares(YearsBp(21_000.)),
            ["chauvet-cave", "cosquer", "fariseu-aurochs", "lascaux"]
        );
        assert_eq!(
            squares(YearsBp(11_995.)),
            [
                "chauvet-cave",
                "cosquer",
                "fariseu-aurochs",
                "jebel-misma-camels",
                "lascaux",
                "qurta-aurochs",
                "shulgan-tash-cave"
            ]
        );
        // The rocks of Lengo, which have been known since 2018, are the last to come.
        for (age, count) in [(8_745., 13), (3_645., 37), (0., 54)] {
            assert_eq!(squares(YearsBp(age)).len(), count, "{age}");
        }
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
        let dots = regional(&grid, None, true);
        assert_eq!(dots.len(), 1);
        assert!(dots[0].glyph == Glyph::Accent && dots[0].size == FULL_RANGE_M as f32);
    }

    #[test]
    fn a_spade_marks_each_mine_on_the_globe_from_the_day_it_is_dug() {
        let spades = |year| {
            let all = sites(YearsBp::of_year(year), None);
            let mines = all.iter().filter(|s| s.glyph == Glyph::Spade);
            mines.map(|s| s.rank).collect::<Vec<_>>()
        };
        assert_eq!(spades(1600), [1530, 1678, 1704, 2071, 2073]);
        assert_eq!(spades(-589), [1191, 1704]);
        assert_eq!(spades(1655), [1187, 1530, 1678, 1704, 2071, 2073]);
        assert_eq!(
            spades(1991),
            [
                82, 85, 87, 1187, 1189, 1190, 1191, 1192, 1518, 1530, 1678, 1686, 1704, 2070, 2071,
                2072, 2073, 2074, 2075
            ]
        );
        assert_eq!(
            spades(2026),
            [
                82, 85, 87, 1183, 1187, 1189, 1190, 1191, 1192, 1193, 1518, 1530, 1678, 1686, 1704,
                2070, 2071, 2072, 2073, 2074, 2075
            ]
        );
        // Over the region the mine's own spade stands, and no star beside it.
        let centre = geo_to_render(latlon_to_geo(49.98305, 20.0557));
        let field = |size| Field::dry(2, size, vec![250.; 4], vec![[0; 4]; 4]);
        let grid = RegionGrid {
            spec: RegionSpec::new(centre, YearsBp(0.), 1),
            inner: field(REGION_SIZE_M),
            apron: field(REGION_SIZE_M * 8.),
            boulders: Vec::new(),
        };
        let near = |dot: &&MarkerDot| dot.centre.xz().length() < 100.;
        assert_eq!(regional(&grid, None, true).iter().find(near), None);
    }

    #[test]
    fn a_ship_marks_each_wreck_on_the_globe_while_it_lies_there() {
        let ships = |year| {
            let all = sites(YearsBp::of_year(year), None);
            all.iter().filter(|s| s.glyph == Glyph::Ship).count()
        };
        assert_eq!([-3499, 1655, 1900, 2026].map(ships), [0, 9, 12, 19]);
        let statues = |year| {
            let all = sites(YearsBp::of_year(year), None);
            all.iter().filter(|s| s.glyph == Glyph::Statue).count()
        };
        assert_eq!([1929, 1974, 1991, 2026].map(statues), [0, 2, 2, 6]);
        let wreck = &wrecks::shipped()[9];
        let field = |size| Field::dry(2, size, vec![-30.; 4], vec![[0; 4]; 4]);
        let grid = RegionGrid {
            spec: RegionSpec::new(wreck.direction(), YearsBp(0.), 1),
            inner: field(REGION_SIZE_M),
            apron: field(REGION_SIZE_M * 8.),
            boulders: Vec::new(),
        };
        let near = |dot: &&MarkerDot| dot.centre.xz().length() < 100.;
        assert_eq!(regional(&grid, None, true).iter().find(near), None);
    }

    #[test]
    fn a_rowing_boat_marks_each_boating_place_while_boats_go_there() {
        let boats = |year| {
            let all = sites(YearsBp::of_year(year), None);
            let boats = all.into_iter().filter(|s| s.glyph == Glyph::Rowboat);
            boats.collect::<Vec<_>>()
        };
        let venice = [45.4371, 12.3345];
        let near = |s: &Site| (DVec2::from(s.anchor) - DVec2::from(venice)).length() < 1e-6;
        assert!(!boats(960).iter().any(near), "no gondola yet");
        for year in [1200, 1776, 2026] {
            assert!(boats(year).iter().any(|s| near(s) && s.on_globe), "{year}");
        }
        // Over the region it stands on the Grand Canal, and goes as the boats begin to tell.
        let age = YearsBp(0.);
        let field = |size| Field::dry(2, size, vec![1.; 4], vec![[0; 4]; 4]);
        let grid = RegionGrid {
            spec: RegionSpec::new(geo_to_render(latlon_to_geo(venice[0], venice[1])), age, 1),
            inner: field(REGION_SIZE_M),
            apron: field(REGION_SIZE_M * 8.),
            boulders: Vec::new(),
        };
        let dots = regional(&grid, None, true);
        let mark = dots.iter().find(|d| d.glyph == Glyph::Rowboat).unwrap();
        assert!(mark.centre.xz().length() < 1. && mark.size == 1_600.);
        // A place in a big city with landmarks of its own stays off the globe.
        for site in boats(2026).iter().filter(|s| !s.on_globe) {
            let point = (site.direction().0 * EARTH_RADIUS_KM).as_vec3();
            assert!(!globe(age, None).candidates().contains(&point));
        }
    }

    #[test]
    fn a_drop_marks_each_great_waterfall_on_the_globe_and_over_its_region() {
        let drops = |age| {
            let all = sites(YearsBp(age), None);
            let drops = all.into_iter().filter(|s| s.glyph == Glyph::Droplet);
            drops.collect::<Vec<_>>()
        };
        let today = drops(0.);
        assert_eq!(today.len(), falls::all().len());
        assert!(today.iter().all(|s| s.on_globe));
        // Niagara's has moved with its edge, and there was none under the ice.
        let niagara = DVec2::new(43.0776, -79.0753);
        let near = |s: &&Site| (DVec2::from(s.anchor) - niagara).length() < 0.1;
        let [now, then] = [0., 11_995.].map(|age| {
            let all = drops(age);
            DVec2::from(all.iter().find(near).unwrap().anchor)
        });
        assert!((then - now).length() > 0.03);
        assert_eq!(drops(21_000.).iter().filter(near).count(), 0);
        let field = |size| Field::dry(2, size, vec![150.; 4], vec![[0; 4]; 4]);
        let grid = RegionGrid {
            spec: RegionSpec::new(geo_to_render(latlon_to_geo(now.x, now.y)), YearsBp(0.), 1),
            inner: field(REGION_SIZE_M),
            apron: field(REGION_SIZE_M * 8.),
            boulders: Vec::new(),
        };
        let dots = regional(&grid, None, true);
        let mark = dots.iter().find(|d| d.glyph == Glyph::Droplet).unwrap();
        assert!(
            mark.centre.xz().length() < 1. && mark.size == 3_840.,
            "{mark:?}"
        );
    }

    #[test]
    fn a_castle_marks_each_castle_but_only_over_the_region_inside_a_city() {
        let all = sites(YearsBp(0.), None);
        let find = |id: &str| {
            let entry = table::shipped().entries.iter().find(|e| e.id == id);
            let anchor = entry.unwrap().anchor;
            all.iter().find(|s| s.anchor == anchor).unwrap()
        };
        let [trim, london] = ["trim-castle", "london-tower-of-london"].map(find);
        assert_eq!([trim.glyph, london.glyph], [Glyph::Castle; 2]);
        assert_eq!([trim.on_globe, london.on_globe], [true, false]);
        let shown = globe(YearsBp(0.), None);
        let on_globe = |site: &Site| {
            let point = (site.direction().0 * EARTH_RADIUS_KM).as_vec3();
            shown.candidates().contains(&point)
        };
        assert_eq!([trim, london].map(on_globe), [true, false]);
        // A palace keeps its star.
        assert_eq!(find("fontainebleau-palace").glyph, Glyph::Plain);
        let field = |size| Field::dry(2, size, vec![10.; 4], vec![[0; 4]; 4]);
        let grid = RegionGrid {
            spec: RegionSpec::new(london.direction(), YearsBp(0.), 1),
            inner: field(REGION_SIZE_M),
            apron: field(REGION_SIZE_M * 8.),
            boulders: Vec::new(),
        };
        let dots = regional(&grid, None, true);
        let mark = dots.iter().find(|d| d.glyph == Glyph::Castle).unwrap();
        assert!(mark.centre.xz().length() < 1.);
        // Castles hide below 50 m AGL, while other regional marks stay.
        let low = regional(&grid, None, false);
        assert!(
            low.iter()
                .find(|d| d.glyph == Glyph::Castle && d.centre.xz().length() < 1.)
                .is_none()
        );
        let stars = regional(&grid, None, false);
        assert!(!stars.is_empty());
    }

    #[test]
    fn mark_one_point_on_each_standing_wall_canal_or_geoglyph() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../timefly/assets")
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
        let stars = regional(&grid, None, true);
        let star = stars.iter().find(|s| s.centre.xz().length() < 1.).unwrap();
        assert_eq!(star.centre.y, 111.);
        assert_eq!(star.size, 180. * 32.);
        for site in sites(age, None) {
            assert!(site.fade_end_m() > 0.);
            assert!(2. * f64::from(site.fade_end_m()) <= far_range_m(site.size_m) + 0.01);
        }
    }
}
