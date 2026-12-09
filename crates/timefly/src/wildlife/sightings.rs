//! Rare animals on snow, ice and sand, picked ahead of the camera so they can be marked from the
//! air ([`super::marks`]) and are there when the camera lands.
//!
//! Each [`CELL_M`] cell of a lattice out to [`REACH_M`] around the camera rolls once for the rare
//! animal its place allows ([`sought`]), then looks for ground that animal can stand on at a few
//! points in the cell. The survey puts the animal on the spot when its tile comes near; a marked
//! scorpion, too small for the survey, takes a slot of its own among the dune scorpions
//! ([`super::desert`]).

use super::*;
use std::collections::HashMap;
use std::sync::Arc;
use timefly_core::fauna::colonies::colony_ground;
use timefly_core::fauna::modern::Animal;
use timefly_core::fauna::sightings::{CELL_M, REACH_M, Sight, sought};
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::REGION_SIZE_M;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::blended_water;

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

    /// The rare animal the survey puts inside the square `half` metres either side of `centre`.
    /// Scorpions are left to the dune patch.
    pub fn in_tile(&self, centre: DVec2, half: f64) -> Option<Sighting> {
        self.all()
            .find(|s| {
                s.sight != Sight::Scorpion && (s.at.xz() - centre).abs().max_element() <= half
            })
            .copied()
    }

    /// The marked scorpion within `reach` metres of `eye`, if any: its spot and heading.
    pub fn scorpion_near(&self, eye: DVec3, reach: f64) -> Option<(DVec3, f32)> {
        self.all()
            .find(|s| s.sight == Sight::Scorpion && s.at.xz().distance(eye.xz()) <= reach)
            .map(|s| (s.at, s.yaw))
    }
}

/// How each rare animal's marks look, in its own colour: cream polar bears, brown walruses and
/// tan camels as dashes along their heading (long large animals), olive turtles and amber
/// scorpions as dots. A herd of walruses or a caravan is a few marks, a bear two (a mother and
/// cub, or a pair), a turtle or scorpion one. Each swells to its animal's size and fades as the
/// animal draws: within 110 m, or 8 m for a scorpion.
pub fn look(sight: Sight) -> marks::Look {
    let (dots, floor_m, color, half_len_m, half_width_m) = match sight {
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
    if view.grid.spec.snapshot.0 > timefly_core::fauna::RECENT_MAX_YEARS {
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
    let sight = sought(v.grid.spec.snapshot, lat, lon, roll)?;
    let yaw = (roll % 628) as f32 * 0.01;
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

/// Where at `p` the animal of `sight` stands, if the ground there suits it.
fn place(v: &PlantView, sight: Sight, p: DVec2, yaw: f32) -> Option<Sighting> {
    let g = &v.grid;
    let (at, yaw) = match sight {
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
    use timefly_core::fauna::Camel;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::region::biome::BiomeClass;

    #[test]
    fn arctic_shore_cells_mark_bears_and_walruses_by_the_sea() {
        // Land rising west from a sea at x = 0, off Svalbard.
        let mut v = drinking::tests::bank(0., 0.01, false);
        Arc::get_mut(&mut v.grid).unwrap().spec.center = geo_to_render(latlon_to_geo(78.2, 15.6));
        let found: Vec<_> = (-12..12)
            .filter_map(|j| scan(&v, IVec2::new(-1, j)))
            .collect();
        assert!(found.len() >= 4, "{found:?}");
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
        let mut s = Sightings::default();
        s.cells.insert(
            IVec2::ZERO,
            Some(sighting(Sight::Shore(Animal::Polar), 30., 70.)),
        );
        s.cells
            .insert(IVec2::X, Some(sighting(Sight::Scorpion, 800., 5.)));
        s.cells.insert(IVec2::Y, None);
        assert_eq!(
            s.in_tile(DVec2::new(0., 60.), 32.).map(|s| s.sight),
            Some(Sight::Shore(Animal::Polar))
        );
        assert!(s.in_tile(DVec2::new(800., 0.), 32.).is_none());
        assert!(s.scorpion_near(DVec3::new(805., 30., 5.), 12.).is_some());
        assert!(s.scorpion_near(DVec3::new(830., 0., 5.), 12.).is_none());
        assert_eq!(s.all().count(), 2);
    }

    #[test]
    fn lone_animals_are_one_dot_and_herds_several() {
        // Every animal its own colour, none the colonies' black or the shadows' grey.
        let all = [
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
