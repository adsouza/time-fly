//! The large rare animals under the water, sought ahead of the camera so they can be marked from
//! the air, and under the water from beyond where the nymph sees ([`super::marks`]): manta rays,
//! manatees, swordfish and hammerheads ([`Swimmer::ROAMERS`]). They are the same that swim there when the fly dives
//! ([`crate::underwater`]).

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use bevy::math::{DVec2, DVec3, IVec2, Vec3Swizzles};
use bevy::prelude::*;
use timefly_core::fauna::swimmers::{Shoal, Swimmer, roamers};
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::grid::RegionGrid;
use timefly_core::vegetation::bed_life::Habitat;

use super::aquatic::{UNDER_WATER, unseen_tiles};
use super::marks::{self, SEA_FADE_END_M};
use crate::application::dive::Waters;
use crate::application::view::Canals;
use crate::scene::PlantView;
use crate::sky::RegionSky;

/// The tiles they are sought in (m), and how many are looked at each frame: those as far as the
/// marks show are filled within a second.
const TILE_M: f64 = 500.0;
const TILES_PER_FRAME: usize = 12;
/// A party's dash gives way to the shapes of its animals under the water between these distances
/// (m).
const NEAR_M: f64 = 250.0;
const FADE_M: f64 = 400.0;

/// The parties sought so far in the shown region, each with the level (m) of the water over it.
#[derive(Resource, Default)]
pub struct Roamers {
    grid: Option<Weak<RegionGrid>>,
    tiles: HashMap<IVec2, Vec<(Shoal, f64)>>,
}

impl Roamers {
    /// Those in the region on `grid`.
    pub fn on(&self, grid: &Arc<RegionGrid>) -> impl Iterator<Item = &(Shoal, f64)> {
        let shown = (self.grid.as_ref()).is_some_and(|g| g.ptr_eq(&Arc::downgrade(grid)));
        self.tiles.values().filter(move |_| shown).flatten()
    }
}

/// Seeks those of the tiles near the camera not yet looked at, nearest first, and forgets the tiles
/// left behind.
pub(super) fn seek(
    view: Option<Res<PlantView>>,
    sky: Option<Res<RegionSky>>,
    canals: Option<Res<Canals>>,
    mut seen: ResMut<Roamers>,
) {
    let scene = view.zip(sky).filter(|(v, s)| Arc::ptr_eq(&v.grid, &s.grid));
    let Some((view, sky)) = scene else {
        if seen.grid.is_some() {
            *seen = default();
        }
        return;
    };
    let grid = Arc::downgrade(&view.grid);
    // The canals of another year hold other water.
    let changed = canals.as_ref().is_some_and(|c| c.is_changed());
    if changed || seen.grid.as_ref().is_none_or(|g| !g.ptr_eq(&grid)) {
        seen.tiles.clear();
        seen.grid = Some(grid);
    }
    let eye = view.camera_local_m.xz();
    let spec = view.grid.spec;
    let frame = spec.frame();
    let waters = Waters::new(&view.grid, None, eye).with_canals(canals.as_deref());
    let here = |p: DVec2| {
        let (lat_deg, lon_deg) = geo_to_latlon(render_to_geo(frame.local_to_dir(p.x, p.y)));
        Habitat {
            water: waters.kind(p),
            age: spec.snapshot,
            biome: sky.biome,
            lat_deg,
            lon_deg,
            // Neither the mud of a river nor its pace keeps these away.
            clear: false,
            brisk: false,
            tidal: false,
        }
    };
    let todo = unseen_tiles(&mut seen.tiles, eye, SEA_FADE_END_M, TILE_M);
    for tile in todo.into_iter().take(TILES_PER_FRAME) {
        let corner = tile.as_dvec2() * TILE_M;
        let found = roamers(corner, TILE_M, here, |p| waters.living(p));
        let level = |s: &Shoal| waters.column(s.home).map(|c| c.level_m);
        let found = found.into_iter().filter_map(|s| Some((s, level(&s)?)));
        seen.tiles.insert(tile, found.collect());
    }
}

/// How one of a party's mark looks from the air: in its own colour, paler so that a dark back shows
/// on dark water: a ray's is nearer its white shoulders'. A ray's runs from wing tip to wing tip.
pub fn look(kind: Swimmer) -> marks::Look {
    let long = f64::from(kind.long_m());
    let (color, half_len_m, half_width_m) = match kind {
        Swimmer::MantaRay => (Srgba::new(0.64, 0.68, 0.74, 0.95), 0.69 * long, 0.27 * long),
        Swimmer::Swordfish => (Srgba::new(0.52, 0.56, 0.70, 0.95), 0.5 * long, 0.06 * long),
        Swimmer::Hammerhead => (Srgba::new(0.70, 0.69, 0.60, 0.95), 0.5 * long, 0.10 * long),
        _ => (Srgba::new(0.66, 0.61, 0.55, 0.95), 0.5 * long, 0.15 * long),
    };
    marks::Look {
        dots: 1,
        floor_m: 0.0,
        color,
        body: marks::Body {
            half_len_m,
            half_width_m,
        },
        near_m: NEAR_M,
        fade_m: FADE_M,
    }
}

/// Its shape under the water, seen from nearer than its dash.
pub fn under(kind: Swimmer) -> marks::Look {
    marks::Look {
        color: UNDER_WATER,
        near_m: 0.0,
        fade_m: marks::FAR_M,
        ..look(kind)
    }
}

/// Under the water their marks show this far (m), fading over the last stretch.
const REACH_UNDER_M: f64 = 1_000.0;
const FADE_UNDER_M: f64 = 650.0;

/// How one's mark looks to a nymph that sees `sight_m` and is `away_m` from it: a dash that swells
/// to the animal's size and goes as the animal itself comes out of the murk. `None` out of reach.
pub fn from_under(kind: Swimmer, sight_m: f64, away_m: f64) -> Option<marks::Look> {
    let far = ((REACH_UNDER_M - away_m) / (REACH_UNDER_M - FADE_UNDER_M)).clamp(0.0, 1.0) as f32;
    let look = look(kind);
    (far > 0.0).then(|| marks::Look {
        color: look.color.mix(&Srgba::WHITE, 0.4).with_alpha(0.75 * far),
        near_m: 0.55 * sight_m,
        fade_m: 0.95 * sight_m,
        ..look
    })
}

/// One animal to mark: its kind, its place, the level (m) of the water over it, and the way its
/// mark runs (radians).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marked {
    pub kind: Swimmer,
    pub at: DVec3,
    pub level_m: f64,
    pub yaw: f32,
}

/// Those of the `parties` to mark at time `t` (s) for `eye`: every animal of a party as near as its
/// shape shows, and beyond that one for each party, the nearest `most` of them.
pub fn marked<'a>(
    parties: impl IntoIterator<Item = &'a (Shoal, f64)>,
    eye: DVec3,
    t: f64,
    most: usize,
) -> Vec<Marked> {
    let mark = |shoal: &Shoal, level: f64, member: u32| {
        // They swim clear of the bed: it doesn't matter here where it lies.
        let pose = shoal.pose(member, t, None, |_| None);
        let mut way = pose.heading;
        if shoal.kind == Swimmer::MantaRay {
            way = way.perp();
        }
        Marked {
            kind: shoal.kind,
            at: pose.at,
            level_m: level,
            yaw: (-way.y).atan2(way.x) as f32,
        }
    };
    let mut near: Vec<_> = parties
        .into_iter()
        .map(|(s, level)| (s.home.extend(*level).xzy().distance(eye), s, *level))
        .filter(|(d, ..)| *d < SEA_FADE_END_M)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(most);
    near.into_iter()
        .flat_map(|(d, shoal, level)| {
            let count = if d < FADE_M { shoal.count } else { 1 };
            (0..count).map(move |member| mark(shoal, level, member))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use timefly_core::deep_time::YearsBp;
    use timefly_core::flight::dive::{Column, Water};
    use timefly_core::region::biome::BiomeClass;

    use super::*;

    /// The rays of 25 km² of a warm sea.
    fn rays() -> Vec<(Shoal, f64)> {
        let sea = Habitat {
            water: Water::Sea,
            age: YearsBp(0.0),
            biome: BiomeClass::TropicalRainforest,
            lat_deg: 5.0,
            lon_deg: 150.0,
            clear: true,
            brisk: false,
            tidal: false,
        };
        let column = Column {
            bed_m: -15.0,
            level_m: 0.0,
        };
        let found = roamers(DVec2::splat(-2_500.0), 5_000.0, |_| sea, |_| Some(column));
        let rays = found.into_iter().filter(|s| s.kind == Swimmer::MantaRay);
        rays.map(|s| (s, 0.0)).collect()
    }

    #[test]
    fn a_party_is_one_mark_from_afar_and_every_ray_from_near() {
        let rays = rays();
        assert!(rays.len() > 5);
        let party = rays.iter().find(|(s, _)| s.count > 1).expect("a party");
        let over = |high: f64| party.0.home.extend(high).xzy();
        let of = |eye| marked([party], eye, 30.0, 24).len();
        assert_eq!(of(over(2_000.0)), 1);
        assert_eq!(of(over(100.0)), party.0.count as usize);
        assert_eq!(of(over(SEA_FADE_END_M + 1.0)), 0);
        // No more than are asked for, the nearest first.
        let eye = over(1_000.0);
        let two = marked(&rays, eye, 30.0, 2);
        assert_eq!(two.len(), 2);
        assert_eq!(two[0], marked([party], eye, 30.0, 1)[0]);
    }

    #[test]
    fn a_rays_mark_lies_on_the_water_across_its_way() {
        let rays = rays();
        let party = &rays[0];
        let eye = party.0.home.extend(900.0).xzy();
        let mark = marked([party], eye, 12.0, 1)[0];
        let pose = party.0.pose(0, 12.0, None, |_| None);
        assert_eq!((mark.at, mark.level_m), (pose.at, 0.0));
        let along = marks::heading(mark.yaw, 0);
        assert!(along.xz().dot(pose.heading).abs() < 1e-5);
    }

    #[test]
    fn a_nymph_sees_the_mark_until_it_sees_the_animal() {
        for kind in Swimmer::ROAMERS {
            for sight in [5.0, 40.0] {
                let opacity = |away: f64| {
                    let look = from_under(kind, sight, away);
                    look.map_or(0.0, |l| f64::from(l.color.alpha) * marks::opacity(l, away))
                };
                assert_eq!(opacity(0.5 * sight), 0.0);
                assert!(opacity(sight) > 0.7);
                assert!(opacity(600.0) > 0.7);
                assert!(opacity(850.0) > 0.0 && opacity(850.0) < 0.5);
                assert_eq!(opacity(1_000.0), 0.0);
            }
        }
    }

    #[test]
    fn a_dash_gives_way_to_the_shape_under_the_water() {
        for kind in Swimmer::ROAMERS {
            let (far, shape) = (look(kind), under(kind));
            assert!(far.body.dash());
            assert_eq!(marks::opacity(far, 2_000.0), 1.0);
            assert_eq!(marks::opacity(far, 100.0), 0.0);
            assert_eq!(shape.body, far.body);
            assert_eq!(marks::growth(shape, 200.0), 1.0);
        }
    }
}
