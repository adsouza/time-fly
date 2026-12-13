//! Rare land animals picked ahead of the camera so they can be marked from the
//! air ([`super::marks`]) and are there when the camera lands.
//!
//! Each [`CELL_M`] cell out to [`REACH_M`] tries a shore or dune sighting ([`sought`]) or
//! samples a shrub tile for an island endemic or a land encounter ([`land_at`]). The survey
//! puts the animal there on approach. Scorpions use the dune patch ([`super::desert`]).

use super::*;
use std::collections::HashMap;
use std::sync::Arc;
use timefly_core::fauna::colonies::colony_ground;
use timefly_core::fauna::modern::Animal;
use timefly_core::fauna::sightings::{CELL_M, REACH_M, Sight, land_at, sought};
use timefly_core::fauna::{has_land_fauna, survey_shores};
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::REGION_SIZE_M;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::blended_water;
use timefly_core::vegetation::lattice::seed_unit;

/// A rare animal waiting at a spot: which, where (region-local m, on the ground) and its heading.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sighting {
    pub sight: Sight,
    pub at: DVec3,
    pub yaw: f32,
}

/// The cells looked at so far in the current region, each with its rare animal, if any.
#[derive(Resource, Default)]
pub(crate) struct Sightings {
    grid: Option<Arc<RegionGrid>>,
    cells: HashMap<IVec2, Option<Sighting>>,
}

impl Sightings {
    pub fn all(&self) -> impl Iterator<Item = &Sighting> {
        self.cells.values().flatten()
    }

    /// The rare animal the survey puts in this shrub tile. Scorpions stay with the dune patch.
    pub(super) fn in_tile(&mut self, habitat: &herds::Habitat) -> Option<Sighting> {
        let half = class_tile_m(SizeClass::Shrub) * 0.5;
        let slot = self.cells.values_mut().find(|slot| {
            slot.is_some_and(|s| {
                s.sight != Sight::Scorpion
                    && (s.at.xz() - habitat.centre).abs().max_element() <= half
            })
        })?;
        // Trunks and settlement clearings only become available on approach. Keep the mark
        // with the animal if it has to step aside, or drop it if the whole spot is blocked.
        if let Some(s) = *slot
            && let Sight::Land(creature) = s.sight
        {
            if let Creature::Living(
                Animal::Dodo | Animal::Tortoise | Animal::MarineIguana | Animal::LandIguana,
            ) = creature
            {
                *slot = island(habitat);
                return *slot;
            }
            let axis = marks::heading(s.yaw, 0).xz();
            *slot = (0..=8).find_map(|i| {
                let p = if i == 0 {
                    s.at.xz()
                } else {
                    habitat.centre
                        + DVec2::from_angle(f64::from(i) * std::f64::consts::FRAC_PI_4) * 6.
                };
                if (habitat.cleared)(p.x, p.y)
                    || clearance(p, axis, model_index(creature), habitat.trees) < 1.6
                {
                    return None;
                }
                place(habitat.view, s.sight, p, s.yaw)
            });
        }
        *slot
    }

    /// The marked scorpion within `reach` metres of `eye`, if any: its spot and heading.
    pub fn scorpion_near(&self, eye: DVec3, reach: f64) -> Option<(DVec3, f32)> {
        self.all()
            .find(|s| s.sight == Sight::Scorpion && s.at.xz().distance(eye.xz()) <= reach)
            .map(|s| (s.at, s.yaw))
    }
}

/// Use the mesh's coat, dimensions and actual visibility range, including the sauropod's scale.
pub(super) fn model_look(kind: usize, extent: Vec3, colour: Color) -> marks::Look {
    let scale = animal_scale(kind);
    let (near, fade) = Size::Body(extent.max_element()).fade(scale);
    let half = extent.as_dvec3() * (0.5 * f64::from(scale));
    // Small or compact animals are dots. Longer bodies point along the animal's heading.
    let width = if half.x < 0.75 || half.x < 1.5 * half.z {
        half.x
    } else {
        half.z
    };
    marks::Look {
        dots: 1,
        floor_m: 0.,
        color: colour.to_srgba().with_alpha(0.95),
        body: marks::Body {
            half_len_m: half.x,
            half_width_m: width,
        },
        near_m: f64::from(near),
        fade_m: f64::from(fade),
    }
}

/// Land models have their own marks. Shore groups and caravans use clusters, while
/// nesting turtles and scorpions get one dot. Scorpions only draw within eight metres.
pub(super) fn look(sight: Sight, models: &Models) -> marks::Look {
    let (dots, floor_m, color, half_len_m, half_width_m) = match sight {
        Sight::Land(creature) => return models.land_marks[model_index(creature)],
        Sight::Shore(Animal::Walrus) => (6, 6.0, WALRUS, 1.6, 0.65),
        Sight::Shore(Animal::Turtle) => (1, 0.0, TURTLE, 0.5, 0.5),
        Sight::Shore(_) => (2, 3.0, POLAR_BEAR, 1.2, 0.5),
        Sight::Caravan(_) => (4, 10.0, CAMEL, 1.5, 0.45),
        Sight::Scorpion => (1, 0.0, SCORPION, 0.05, 0.05),
    };
    let (near_m, fade_m) = if sight == Sight::Scorpion {
        (5.5, 8.0)
    } else {
        (marks::ANIMAL_NEAR_M, marks::ANIMAL_FADE_M)
    };
    marks::Look {
        dots,
        floor_m,
        color,
        body: marks::Body {
            half_len_m,
            half_width_m,
        },
        near_m,
        fade_m,
    }
}

const POLAR_BEAR: Srgba = Srgba::new(0.95, 0.92, 0.8, 0.95);
const WALRUS: Srgba = Srgba::new(0.55, 0.36, 0.25, 0.95);
const CAMEL: Srgba = Srgba::new(0.78, 0.62, 0.4, 0.95);
const TURTLE: Srgba = Srgba::new(0.4, 0.47, 0.2, 0.95);
const SCORPION: Srgba = Srgba::new(0.88, 0.62, 0.16, 0.95);

/// How many new cells are looked at per frame, nearest first.
const CELLS_PER_FRAME: usize = 24;
/// Points tried per side of a cell for the animal's ground.
const PROBES: u32 = 5;
/// Shore turtles nest this close above the water (m); bears and walruses haul out higher.
const TURTLE_TOP_M: f32 = 4.0;

/// Looks at the nearest cells not yet seen, and forgets cells the camera has left behind.
pub(super) fn update(view: Option<Res<PlantView>>, mut sightings: ResMut<Sightings>) {
    let Some(view) = view else {
        return;
    };
    if !sightings
        .grid
        .as_ref()
        .is_some_and(|g| Arc::ptr_eq(g, &view.grid))
    {
        sightings.cells.clear();
        sightings.grid = Some(view.grid.clone());
    }
    if !has_land_fauna(view.grid.spec.snapshot) {
        return;
    }
    let eye = view.camera_local_m.xz();
    let reach = (REACH_M / CELL_M).ceil() as i32;
    let here = (eye / CELL_M).floor().as_ivec2();
    sightings
        .cells
        .retain(|c, _| (*c - here).abs().max_element() <= reach + 1);
    let edge = REGION_SIZE_M / 2.0 - CELL_M;
    let mut todo: Vec<(f64, IVec2)> = (-reach..=reach)
        .flat_map(|j| (-reach..=reach).map(move |i| here + IVec2::new(i, j)))
        .filter(|c| !sightings.cells.contains_key(c))
        .filter_map(|c| {
            let mid = (c.as_dvec2() + 0.5) * CELL_M;
            let d = mid.distance(eye);
            (d <= REACH_M && mid.abs().max_element() <= edge).then_some((d, c))
        })
        .collect();
    todo.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    for &(_, cell) in todo.iter().take(CELLS_PER_FRAME) {
        let found = scan(&view, cell);
        sightings.cells.insert(cell, found);
    }
}

/// The cell's rare animal, if its roll asks for one and the ground has a place for it.
fn scan(v: &PlantView, cell: IVec2) -> Option<Sighting> {
    let roll = herds::mix(
        0x5167_4a3b
            ^ (cell.x as u32).wrapping_mul(0x9e37_79b9)
            ^ (cell.y as u32).wrapping_mul(0x85eb_ca6b),
    );
    let corner = cell.as_dvec2() * CELL_M;
    let mid = corner + DVec2::splat(CELL_M / 2.0);
    let (lat, lon) = geo_to_latlon(render_to_geo(
        v.grid.spec.frame().local_to_dir(mid.x, mid.y),
    ));
    let yaw = (roll % 628) as f32 * 0.01;
    let Some(sight) = sought(v.grid.spec.snapshot, lat, lon, roll) else {
        // Sample one shrub tile well inside the cell, leaving space around its centre
        // to avoid trunks when the forest streams in. Keep the shore and dune rolls intact.
        let tile = class_tile_m(SizeClass::Shrub);
        let jitter = DVec2::new(seed_unit(roll, 0), seed_unit(roll, 1)) - 0.5;
        let p = (((mid + jitter * (CELL_M - 2. * tile)) / tile).floor() + 0.5) * tile;
        if survey_shores(v.grid.spec.snapshot)
            && seed_unit(roll, 9) < 0.25
            && let Some(s) = island(&herds::Habitat {
                view: v,
                centre: p,
                forest: &[],
                trees: &[],
                cleared: &|_, _| false,
            })
        {
            return Some(s);
        }
        let creature = land_at(&v.grid, p.x, p.y, herds::mix(roll))?;
        return place(v, Sight::Land(creature), p, yaw);
    };
    let step = CELL_M / f64::from(PROBES);
    (0..PROBES * PROBES).find_map(|k| {
        let jitter = herds::mix(roll.wrapping_add(k));
        let p = corner
            + DVec2::new(
                (f64::from(k % PROBES) + 0.2 + (jitter % 600) as f64 * 0.001) * step,
                (f64::from(k / PROBES) + 0.2 + ((jitter >> 12) % 600) as f64 * 0.001) * step,
            );
        place(v, sight, p, yaw)
    })
}

/// Reuse the island survey's dates, altitude bands and coastal ground checks, including
/// marine iguanas right at the water's edge. The seed stays fixed when trunks stream in.
fn island(h: &herds::Habitat) -> Option<Sighting> {
    let seed = herds::mix(h.centre.x as i32 as u32 ^ (h.centre.y as i32 as u32).rotate_left(16));
    let (animal, at, yaw) = fauna::special(h, seed)?;
    if animal == Animal::Turtle {
        return None; // Nesting turtles already have their own shore survey.
    }
    Some(Sighting {
        sight: Sight::Land(Creature::Living(animal)),
        at,
        yaw,
    })
}

/// Where at `p` the animal of `sight` stands, if the ground there suits it.
fn place(v: &PlantView, sight: Sight, p: DVec2, yaw: f32) -> Option<Sighting> {
    let g = &v.grid;
    let (at, yaw) = match sight {
        Sight::Land(creature) => {
            let ground = |q: DVec2| f64::from(drawn_ground_m(g, &v.settings, q.x, q.y, 0));
            let h = ground(p);
            let kind = model_index(creature);
            let (rear, front, width, tolerance) = stance_bounds(kind);
            let scale = f64::from(animal_scale(kind));
            let axis = marks::heading(yaw, 0).xz();
            if near_drawn_water(g, p.x, p.y)
                || [rear, front].into_iter().any(|x| {
                    [-width, width].into_iter().any(|z| {
                        let foot = p + (axis * f64::from(x) + axis.perp() * f64::from(z)) * scale;
                        (ground(foot) - h).abs() > tolerance
                    })
                })
            {
                return None;
            }
            (DVec3::new(p.x, h, p.y), yaw)
        }
        Sight::Shore(animal) => {
            let top = if animal == Animal::Turtle {
                TURTLE_TOP_M
            } else {
                modern::shore_top_m(animal)
            };
            // The sloping shore a colony accepts: steep Arctic coasts leave few level spots.
            let h = colony_ground(g, &v.settings, p.x, p.y, top)?;
            let at = DVec3::new(p.x, f64::from(h), p.y);
            // Turtles face the sea they came out of.
            let yaw = if animal == Animal::Turtle {
                sea_heading(g, p).unwrap_or(yaw)
            } else {
                yaw
            };
            (at, yaw)
        }
        Sight::Caravan(_) => {
            if !desert::dunes(g, p) {
                return None;
            }
            let h = drawn_ground_m(g, &v.settings, p.x, p.y, 0);
            (DVec3::new(p.x, f64::from(h), p.y), yaw)
        }
        Sight::Scorpion => {
            if !desert::dunes(g, p) {
                return None;
            }
            let (at, _, _) = desert::scorpion_pose(v, p, yaw)?;
            (at, yaw)
        }
    };
    Some(Sighting { sight, at, yaw })
}

/// The heading (as the turtle survey turns it) toward the open sea nearest `p`, if any.
fn sea_heading(g: &RegionGrid, p: DVec2) -> Option<f32> {
    (0..8).find_map(|i| {
        let dir = DVec2::from_angle(f64::from(i) * std::f64::consts::FRAC_PI_4);
        let q = p + dir * 160.0;
        let w = blended_water(g, q.x, q.y);
        (w.level_m.abs() < 0.01 && w.thickness_m > 0.1).then(|| (-dir.y).atan2(dir.x) as f32)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::fauna::{Camel, ancient::Ancient, cenozoic::Species};
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::region::biome::BiomeClass;
    use timefly_core::region::grid::ECOLOGY_CONTINENT;
    use timefly_core::vegetation::continent::Continent;

    const MODERN: Creature = Creature::Living(Animal::Rhino);
    const WOOLLY: Creature = Creature::Fossil(Species::Rhino);

    fn wildlife_app() -> App {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<coat::CoatMaterial>>()
            .init_resource::<Sightings>()
            .add_systems(Startup, setup)
            .add_systems(Update, update);
        app.update();
        app
    }

    fn plain(age: f64, continent: Continent, biome: BiomeClass) -> PlantView {
        let mut v = drinking::tests::bank(120., 0., false);
        let g = Arc::get_mut(&mut v.grid).unwrap();
        g.spec.snapshot = YearsBp(age);
        if continent == Continent::Eurasia {
            g.spec.center = geo_to_render(latlon_to_geo(55., 85.));
        }
        for f in [&mut g.inner, &mut g.apron] {
            f.water_level_m_mut().fill(56.);
            for s in f.surface_mut() {
                s[0] = biome as u8;
            }
            for e in f.ecology_mut() {
                e[ECOLOGY_CONTINENT] = continent as u8;
            }
        }
        v.camera_local_m.y = 5000.;
        v
    }

    fn habitat(view: &PlantView, centre: DVec2) -> herds::Habitat<'_> {
        herds::Habitat {
            view,
            centre,
            forest: &[],
            trees: &[],
            cleared: &|_, _| false,
        }
    }

    #[test]
    fn marks_lead_to_the_right_animal_across_eras() {
        let mut app = wildlife_app();
        use BiomeClass::*;
        use Continent::*;
        for (age, continent, biome, creature) in [
            (0., Africa, MonsoonSavanna, MODERN),
            (21000., Africa, Steppe, MODERN),
            (21000., Eurasia, Steppe, WOOLLY),
            (100000., Eurasia, Tundra, WOOLLY),
            (5e6, Africa, Steppe, Creature::Fossil(Species::Deinotherium)),
            (
                150e6,
                Africa,
                TemperateBroadleaf,
                Creature::Ancient(Ancient::Plated),
            ),
            (
                150e6,
                Africa,
                TemperateBroadleaf,
                Creature::Ancient(Ancient::Browser),
            ),
            (
                250e6,
                Africa,
                TemperateBroadleaf,
                Creature::Ancient(Ancient::Lystrosaurus),
            ),
            (
                300e6,
                Africa,
                TemperateBroadleaf,
                Creature::Ancient(Ancient::Meganeura),
            ),
        ] {
            app.insert_resource(plain(age, continent, biome));
            for _ in 0..36 {
                app.update();
            }
            let v = app.world().resource::<PlantView>();
            let sights = app.world().resource::<Sightings>();
            let s = *sights
                .all()
                .find(|s| s.sight == Sight::Land(creature))
                .unwrap_or_else(|| panic!("missing {creature:?} at {age}"));
            let models = app.world().resource::<Models>();
            let shape = look(s.sight, models);
            let (strokes, opacity) =
                marks::strokes(s.at, v.camera_local_m, shape, s.yaw, |_, _| s.at.y);
            assert!(!strokes.is_empty());
            if matches!(
                creature,
                MODERN | WOOLLY | Creature::Ancient(Ancient::Browser)
            ) {
                assert!(matches!(strokes.as_slice(), [marks::Stroke::Line { .. }]));
            }
            assert_eq!(opacity, 1.);
            let kind = model_index(creature);
            let (near, far) = models.parts[kind][0].size.fade(animal_scale(kind));
            assert_eq!(marks::opacity(shape, near.into()), 0.);
            assert_eq!(marks::opacity(shape, far.into()), 1.);
            app.world_mut().resource_mut::<PlantView>().camera_local_m = s.at + DVec3::Y * 50.;
            app.update();
            app.world_mut()
                .resource_scope(|world, mut sightings: Mut<Sightings>| {
                    let h = habitat(world.resource::<PlantView>(), s.at.xz());
                    assert_eq!(sightings.in_tile(&h), Some(s));
                });
        }
    }

    fn cover_with_snow(grid: &mut RegionGrid) {
        for field in [&mut grid.inner, &mut grid.apron] {
            for surface in field.surface_mut() {
                surface[2] = 255;
            }
        }
    }

    #[test]
    fn snow_leopard_dash_leads_to_the_same_cat_on_descent() {
        let mut app = wildlife_app();
        let mut v = plain(0., Continent::Eurasia, BiomeClass::Alpine);
        let grid = Arc::get_mut(&mut v.grid).unwrap();
        grid.spec.center = geo_to_render(latlon_to_geo(28., 86.9));
        cover_with_snow(grid);
        for field in [&mut grid.inner, &mut grid.apron] {
            field.elevation_m_mut().fill(5100.);
        }
        v.camera_local_m.y = 10_000.;
        app.insert_resource(v);
        for _ in 0..36 {
            app.update();
        }
        let cat = Sight::Land(Creature::Living(Animal::SnowLeopard));
        let sight = *app
            .world()
            .resource::<Sightings>()
            .all()
            .find(|s| s.sight == cat)
            .expect("a snow leopard near Everest");
        let shape = look(cat, app.world().resource::<Models>());
        let eye = app.world().resource::<PlantView>().camera_local_m;
        let (strokes, opacity) = marks::strokes(sight.at, eye, shape, sight.yaw, |_, _| sight.at.y);
        assert!(matches!(strokes.as_slice(), [marks::Stroke::Line { .. }]));
        assert_eq!(opacity, 1.);
        // Warm against blue-white snow, with room for the grey shadow below it.
        assert!(shape.color.red > shape.color.blue);
        assert!((0.65..0.85).contains(&shape.color.green));
        app.world_mut().resource_mut::<PlantView>().camera_local_m = sight.at + DVec3::Y * 50.;
        app.update();
        assert_eq!(marks::opacity(shape, 50.), 0.);
        app.world_mut()
            .resource_scope(|world, mut sightings: Mut<Sightings>| {
                let h = habitat(world.resource::<PlantView>(), sight.at.xz());
                assert_eq!(sightings.in_tile(&h), Some(sight));
            });
    }

    #[test]
    fn rhinos_keep_to_their_habitat_and_avoid_obstacles() {
        let mut snowy = plain(0., Continent::Africa, BiomeClass::Steppe);
        cover_with_snow(Arc::get_mut(&mut snowy.grid).unwrap());
        for v in [
            snowy,
            plain(0., Continent::Eurasia, BiomeClass::Steppe),
            plain(50000., Continent::Africa, BiomeClass::Steppe),
            plain(50000., Continent::Eurasia, BiomeClass::TemperateRainforest),
            plain(0., Continent::Africa, BiomeClass::TropicalRainforest),
        ] {
            assert!((0..1000).all(|i| !matches!(
                land_at(&v.grid, 0., 0., herds::mix(i)),
                Some(MODERN | WOOLLY)
            )));
        }
        let v = plain(0., Continent::Africa, BiomeClass::Steppe);
        let mut sights = Sightings::default();
        let s = place(&v, Sight::Land(MODERN), DVec2::ZERO, 0.).unwrap();
        sights.cells.insert(IVec2::ZERO, Some(s));
        let mut h = habitat(&v, DVec2::ZERO);
        h.trees = &[(DVec2::ZERO, 1.)];
        let moved = sights.in_tile(&h).unwrap();
        assert_ne!(moved.at, s.at);
        assert_eq!(sights.all().next(), Some(&moved));
        h.cleared = &|_, _| true;
        assert!(sights.in_tile(&h).is_none());
        assert!(sights.all().next().is_none());
        let wet = drinking::tests::bank(0., 0.01, false);
        assert!(place(&wet, s.sight, DVec2::ZERO, 0.).is_none());
    }

    #[test]
    fn island_sightings_follow_the_dodos_dates_and_the_iguanas_shore() {
        use Animal::*;
        let mut v = drinking::tests::bank(0., 0.024, false);
        let found = |v: &PlantView, x: f64, animal: Animal| {
            (0..80).find_map(|i| {
                let p = DVec2::new(x, f64::from(i) * 64. + 32.);
                let s = island(&habitat(v, p))?;
                (s.sight == Sight::Land(Creature::Living(animal))).then_some(s)
            })
        };
        Arc::get_mut(&mut v.grid).unwrap().spec.center =
            geo_to_render(latlon_to_geo(-0.63, -90.35));
        for (x, animal) in [
            (-32., MarineIguana),
            (-1504., LandIguana),
            (-1504., Tortoise),
        ] {
            let s = found(&v, x, animal).unwrap_or_else(|| panic!("missing {animal:?}"));
            let mut sightings = Sightings::default();
            sightings.cells.insert(IVec2::ZERO, Some(s));
            assert_eq!(sightings.in_tile(&habitat(&v, s.at.xz())), Some(s));
        }
        let spec = &mut Arc::get_mut(&mut v.grid).unwrap().spec;
        spec.center = geo_to_render(latlon_to_geo(-20.24, 57.55));
        spec.snapshot = YearsBp::of_year(1699);
        let has_dodo = |v: &PlantView| {
            (-10..0).any(|i| {
                (-10..10).any(|j| {
                    scan(v, IVec2::new(i, j))
                        .is_some_and(|s| s.sight == Sight::Land(Creature::Living(Dodo)))
                })
            })
        };
        assert!(has_dodo(&v));
        Arc::get_mut(&mut v.grid).unwrap().spec.snapshot = YearsBp::of_year(1700);
        assert!(!has_dodo(&v));
    }

    #[test]
    fn arctic_shore_cells_mark_bears_and_walruses_by_the_sea() {
        // Snow-covered land rising west from a sea at x = 0, off Svalbard.
        let mut v = drinking::tests::bank(0., 0.01, false);
        let grid = Arc::get_mut(&mut v.grid).unwrap();
        grid.spec.center = geo_to_render(latlon_to_geo(78.2, 15.6));
        cover_with_snow(grid);
        let found: Vec<_> = (-12..12)
            .filter_map(|j| scan(&v, IVec2::new(-1, j)))
            .collect();
        assert!(found.len() >= 4, "{found:?}");
        assert!(found.iter().any(|s| s.sight == Sight::Shore(Animal::Polar)));
        for s in &found {
            assert!(matches!(
                s.sight,
                Sight::Shore(Animal::Polar | Animal::Walrus)
            ));
            assert!((-160.0..0.0).contains(&s.at.x), "{s:?}");
        }
        // Inland cells, far from the sea, have none.
        assert!((-12..12).all(|j| scan(&v, IVec2::new(-4, j)).is_none()));
    }

    #[test]
    fn dune_cells_mark_caravans_and_scorpions_on_the_sand() {
        let mut v = drinking::tests::bank(120., 0., false);
        let g = Arc::get_mut(&mut v.grid).unwrap();
        g.spec.center = geo_to_render(latlon_to_geo(24., 15.));
        for f in [&mut g.inner, &mut g.apron] {
            f.water_level_m_mut().fill(56.);
            for s in f.surface_mut() {
                s[0] = BiomeClass::HotDesert as u8;
            }
        }
        let found: Vec<_> = (-60..60)
            .flat_map(|i| (-2..2).map(move |j| IVec2::new(i, j)))
            .filter_map(|c| scan(&v, c))
            .collect();
        let caravan = found
            .iter()
            .find(|s| s.sight == Sight::Caravan(Camel::Dromedary))
            .expect("a caravan");
        assert!(found.iter().any(|s| s.sight == Sight::Scorpion));
        assert!(found.iter().all(|s| desert::dunes(&v.grid, s.at.xz())));
        // The survey's caravan stands where it was marked.
        let h = herds::Habitat {
            view: &v,
            centre: caravan.at.xz(),
            forest: &[],
            trees: &[],
            cleared: &|_, _| false,
        };
        let camels = desert::caravan_at(&h, caravan.at.xz(), 7, Camel::Dromedary);
        assert!(!camels.is_empty());
        assert!(
            camels
                .iter()
                .all(|c| c.1.xz().distance(caravan.at.xz()) < 25.)
        );
    }

    fn sighting(sight: Sight, x: f64, z: f64) -> Sighting {
        Sighting {
            sight,
            at: DVec3::new(x, 1., z),
            yaw: 0.,
        }
    }

    #[test]
    fn the_survey_takes_big_animals_and_the_dunes_keep_scorpions() {
        let v = drinking::tests::bank(0., 0., false);
        let mut s = Sightings::default();
        s.cells.insert(
            IVec2::ZERO,
            Some(sighting(Sight::Shore(Animal::Polar), 30., 70.)),
        );
        s.cells
            .insert(IVec2::X, Some(sighting(Sight::Scorpion, 800., 5.)));
        s.cells.insert(IVec2::Y, None);
        assert_eq!(
            s.in_tile(&habitat(&v, DVec2::new(0., 60.)))
                .map(|s| s.sight),
            Some(Sight::Shore(Animal::Polar))
        );
        assert!(s.in_tile(&habitat(&v, DVec2::new(800., 0.))).is_none());
        assert!(s.scorpion_near(DVec3::new(805., 30., 5.), 12.).is_some());
        assert!(s.scorpion_near(DVec3::new(830., 0., 5.), 12.).is_none());
        assert_eq!(s.all().count(), 2);
    }

    #[test]
    fn lone_animals_are_one_dot_and_herds_several() {
        let app = wildlife_app();
        let look = |s| super::look(s, app.world().resource::<Models>());
        // Every animal its own colour, none the colonies' black or the shadows' grey.
        let all = [
            Sight::Land(MODERN),
            Sight::Land(WOOLLY),
            Sight::Shore(Animal::Polar),
            Sight::Shore(Animal::Walrus),
            Sight::Shore(Animal::Turtle),
            Sight::Caravan(timefly_core::fauna::Camel::Bactrian),
            Sight::Scorpion,
        ];
        for (i, a) in all.iter().enumerate() {
            assert_ne!(look(*a).color, marks::COLONY.color);
            assert_ne!(look(*a).color, marks::SHADOW);
            for b in &all[i + 1..] {
                assert_ne!(look(*a).color, look(*b).color, "{a:?} {b:?}");
            }
        }
        // Long large animals are dashes; small ones dots.
        assert!(
            look(Sight::Caravan(timefly_core::fauna::Camel::Dromedary))
                .body
                .dash()
        );
        assert!(look(Sight::Shore(Animal::Walrus)).body.dash());
        assert!(
            !look(Sight::Scorpion).body.dash() && !look(Sight::Shore(Animal::Turtle)).body.dash()
        );
        assert_eq!(look(Sight::Scorpion).dots, 1);
        assert_eq!(look(Sight::Shore(Animal::Turtle)).dots, 1);
        assert!(look(Sight::Shore(Animal::Walrus)).dots > look(Sight::Shore(Animal::Polar)).dots);
        assert!(look(Sight::Scorpion).fade_m <= 8.0);
        for sight in [
            Sight::Shore(Animal::Polar),
            Sight::Shore(Animal::Walrus),
            Sight::Caravan(timefly_core::fauna::Camel::Dromedary),
        ] {
            assert_eq!(look(sight).fade_m, marks::ANIMAL_FADE_M, "{sight:?}");
        }
    }
}
