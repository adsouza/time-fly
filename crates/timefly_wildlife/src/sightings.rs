//! Rare land animals picked ahead of the camera so they can be marked from the air and are
//! there when the camera lands: what a cell of the sightings lattice holds ([`scan`]). The
//! shell's `wildlife::sightings` keeps the cells round the camera.

use crate::spinosaur::SPINOSAUR;
use crate::*;
use timefly_core::fauna::ancient::Ancient;
use timefly_core::fauna::colonies::colony_ground;
use timefly_core::fauna::modern::Animal;
use timefly_core::fauna::sightings::{CELL_M, Sight, land_at, sought, spinosaur_at};
use timefly_core::fauna::survey_shores;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::shore_walk::{SEA_TURTLE, drawn_spot};
use timefly_core::terrain::blended_water;
use timefly_core::vegetation::lattice::seed_unit;

/// A rare animal waiting at a spot: which, where (region-local m, on the ground) and its heading.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sighting {
    pub sight: Sight,
    pub at: DVec3,
    pub yaw: f32,
}

/// Points tried per side of a cell for the animal's ground.
pub const PROBES: u32 = 5;
/// Points tried per side of a cell for a spinosaur's bank: banks are narrow.
const BANKS: u32 = 14;
/// Spots tried in a cell for a herd's pasture, after the first.
const PASTURES: u32 = 10;
/// Shore turtles nest this close above the water (m); bears and walruses haul out higher.
pub const TURTLE_TOP_M: f32 = 4.0;

/// The cell's rare animal, if its roll asks for one and the ground has a place for it.
pub fn scan(v: &Land<'_>, cell: IVec2) -> Option<Sighting> {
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
    if spinosaur_at(v.grid, mid.x, mid.y, roll)
        && let Some(s) = bank(v, corner, roll)
    {
        return Some(s);
    }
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
        let seed = herds::mix(roll);
        let creature = land_at(v.grid, p.x, p.y, seed)?;
        let found = place(v, Sight::Land(creature), p, yaw);
        if found.is_some() || !roams_in_herds(creature) {
            return found;
        }
        // A herd needs more ground than one spot: look about the cell for its pasture.
        return (0..PASTURES).find_map(|k| {
            let aside = DVec2::new(seed_unit(roll, 10 + 2 * k), seed_unit(roll, 11 + 2 * k)) - 0.5;
            let p = mid + aside * (CELL_M - 2. * tile);
            (land_at(v.grid, p.x, p.y, seed) == Some(creature))
                .then(|| place(v, Sight::Land(creature), p, yaw))?
        });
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
pub fn island(h: &herds::Habitat) -> Option<Sighting> {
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

/// A spinosaur on a bank in the cell at `corner`, if there is one.
fn bank(v: &Land<'_>, corner: DVec2, roll: u32) -> Option<Sighting> {
    let step = CELL_M / f64::from(BANKS);
    (0..BANKS * BANKS).find_map(|k| {
        let jitter = DVec2::new(seed_unit(roll, 20 + 2 * k), seed_unit(roll, 21 + 2 * k));
        let p = corner + (DVec2::new(f64::from(k % BANKS), f64::from(k / BANKS)) + jitter) * step;
        fishing(v, p)
    })
}

/// The spinosaur marked at `spot` in the tile of `h`, now that the trunks and clearings there are
/// known: as near its mark as the bank has room for it, if it has any.
pub fn on_bank(h: &herds::Habitat, spot: DVec2) -> Option<Sighting> {
    /// The spots looked at are this far apart (m), and as many each way from the middle.
    const APART_M: f64 = 4.;
    const EACH_WAY: i32 = 7;
    let mut spots: Vec<_> = (-EACH_WAY..=EACH_WAY)
        .flat_map(|i| (-EACH_WAY..=EACH_WAY).map(move |j| DVec2::new(i.into(), j.into())))
        .map(|p| h.centre + APART_M * p)
        .chain([spot])
        .collect();
    spots.sort_by(|a, b| (a.distance_squared(spot)).total_cmp(&b.distance_squared(spot)));
    spots.into_iter().find_map(|p| {
        let s = fishing(h.view, p).filter(|_| !(h.cleared)(p.x, p.y))?;
        let axis = herds::heading(s.yaw, 0).xz();
        (clearance(p, axis, SPINOSAUR, h.trees) >= 1.6).then_some(s)
    })
}

/// A spinosaur on the bank at `p`, facing water it can wade in, if there is any.
fn fishing(v: &Land<'_>, p: DVec2) -> Option<Sighting> {
    /// How far (m) from the water it stands, at the least and the most, and the ways it looks for
    /// that in.
    const NEAR_M: [u32; 2] = [6, 14];
    const WAYS: u32 = 8;
    let depth = |q: DVec2| drawn_spot(v.grid, v.settings, q).depth_m();
    // Most of the land is far from any water.
    if !near_drawn_water(v.grid, p.x, p.y) || depth(p) > 0. {
        return None;
    }
    (0..WAYS).find_map(|i| {
        let way = DVec2::from_angle(f64::from(i) * std::f64::consts::TAU / f64::from(WAYS));
        let edge = (2..=NEAR_M[1])
            .step_by(2)
            .find(|m| depth(p + way * f64::from(*m)) > 0.)
            .filter(|m| *m >= NEAR_M[0])?;
        // The water shelves, so that it can wade in.
        let shelves = [2, 5]
            .iter()
            .any(|m| (0.3..=1.2).contains(&depth(p + way * f64::from(edge + m))));
        shelves.then(|| Sighting {
            sight: Sight::Land(Creature::Ancient(Ancient::Spinosaur)),
            at: DVec3::new(p.x, drawn_spot(v.grid, v.settings, p).ground_m, p.y),
            yaw: (-way.y).atan2(way.x) as f32,
        })
    })
}

fn roams_in_herds(creature: Creature) -> bool {
    match creature {
        Creature::Living(a) => a.roams_in_herds(),
        Creature::Ancient(a) => a.roams_in_herds(),
        Creature::Fossil(_) => false,
    }
}

/// Whether a herd has room to graze about `p`: most of the ground round it dry and gentle.
fn pasture(v: &Land<'_>, p: DVec2) -> bool {
    const APART_M: f64 = 9.;
    const REACH: i32 = 4;
    let spots = (-REACH..=REACH).flat_map(|j| (-REACH..=REACH).map(move |i| (i, j)));
    let good = spots
        .filter(|&(i, j)| {
            let q = p + DVec2::new(f64::from(i), f64::from(j)) * APART_M;
            let ground = |q: DVec2| f64::from(drawn_ground_m(v.grid, v.settings, q.x, q.y, 0));
            let here = ground(q);
            let rise = [DVec2::X, DVec2::Y].map(|d| (ground(q + d * 4.) - here).abs() / 4.);
            rise[0].max(rise[1]) < 0.17 && !near_drawn_water(v.grid, q.x, q.y)
        })
        .count();
    let all = (2 * REACH + 1).pow(2) as usize;
    3 * good >= 2 * all
}

/// Where at `p` the animal of `sight` stands, if the ground there suits it.
pub fn place(v: &Land<'_>, sight: Sight, p: DVec2, yaw: f32) -> Option<Sighting> {
    let g = &v.grid;
    let (at, yaw) = match sight {
        Sight::Land(Creature::Ancient(Ancient::Spinosaur)) => return fishing(v, p),
        Sight::Land(creature) => {
            let ground = |q: DVec2| f64::from(drawn_ground_m(g, v.settings, q.x, q.y, 0));
            let h = ground(p);
            let kind = model_index(creature);
            let (rear, front, width, tolerance) = stance_bounds(kind);
            let scale = f64::from(animal_scale(kind));
            let axis = herds::heading(yaw, 0).xz();
            if roams_in_herds(creature) && !pasture(v, p) {
                return None;
            }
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
            let h = colony_ground(g, v.settings, p.x, p.y, top)?;
            let mut at = DVec3::new(p.x, f64::from(h), p.y);
            // A turtle rests near enough to the sea to go back to it.
            if animal == Animal::Turtle
                && let Some(near) = by_the_sea(v, p)
            {
                at = near;
            }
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
            let h = drawn_ground_m(g, v.settings, p.x, p.y, 0);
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

/// The dry spot [`SEA_TURTLE`]'s rest from the sea's edge that is on the way there from `p`; `None`
/// where the sea is no farther than that, or none is near.
fn by_the_sea(v: &Land<'_>, p: DVec2) -> Option<DVec3> {
    const STEP_M: f64 = 1.0;
    let yaw = f64::from(sea_heading(v.grid, p)?);
    let way = DVec2::new(yaw.cos(), -yaw.sin());
    let edge = (1..=160).map(|k| STEP_M * f64::from(k)).find(|s| {
        drawn_spot(v.grid, v.settings, p + way * *s)
            .level_m
            .is_some()
    })?;
    let rest = edge - SEA_TURTLE.ashore_m;
    (rest > 0.0).then(|| {
        let at = p + way * rest;
        let ground = drawn_spot(v.grid, v.settings, at).ground_m;
        DVec3::new(at.x, ground, at.y)
    })
}

/// The heading (as the turtle survey turns it) toward the open sea nearest `p`, if any.
pub fn sea_heading(g: &RegionGrid, p: DVec2) -> Option<f32> {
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
    use std::sync::Arc;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::region::biome::BiomeClass;
    use timefly_core::region::grid::ECOLOGY_CONTINENT;
    use timefly_core::vegetation::continent::Continent;

    /// A spinosaur is marked on the bank of an African lake, facing the water, and is still there
    /// when the fly comes near and its spot is looked at again; other animals keep off the bank.
    #[test]
    fn spinosaurs_are_marked_and_met_on_the_same_bank() {
        let mut v = crate::test_support::bank(120., 0.1, false);
        let g = Arc::get_mut(&mut v.grid).unwrap();
        g.spec.center = geo_to_render(latlon_to_geo(14., 20.));
        g.spec.snapshot = YearsBp(100e6);
        for f in [&mut g.inner, &mut g.apron] {
            for e in f.ecology_mut() {
                e[ECOLOGY_CONTINENT] = Continent::Africa as u8;
            }
            for s in f.surface_mut() {
                s[0] = BiomeClass::MonsoonSavanna as u8;
            }
        }
        let v = v.land();
        let fishers = Sight::Land(Creature::Ancient(Ancient::Spinosaur));
        let found: Vec<_> = (-12..12)
            .flat_map(|j| [IVec2::new(-1, j), IVec2::new(0, j)])
            .filter_map(|cell| scan(&v, cell))
            .collect();
        let marked: Vec<_> = found.iter().filter(|s| s.sight == fishers).collect();
        assert!(marked.len() > 4, "{found:?}");
        for s in marked {
            assert!((-16. ..0.).contains(&s.at.x), "{s:?}");
            assert!(herds::heading(s.yaw, 0).x > 0.5, "{s:?}");
            assert_eq!(place(&v, s.sight, s.at.xz(), 1.), Some(*s));
            // With a trunk on its spot it stands a little farther along the bank.
            let tile = |trees| herds::Habitat {
                view: &v,
                centre: s.at.xz(),
                forest: &[],
                trees,
                cleared: &|_, _| false,
            };
            assert_eq!(on_bank(&tile(&[]), s.at.xz()), Some(*s));
            let aside = on_bank(&tile(&[(s.at.xz(), 0.5)]), s.at.xz()).unwrap();
            assert!((2. ..45.).contains(&aside.at.distance(s.at)), "{aside:?}");
            let other = Sight::Land(Creature::Ancient(Ancient::Allosaur));
            assert_eq!(place(&v, other, s.at.xz(), s.yaw), None);
        }
    }
}
