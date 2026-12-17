//! A garden suburb's buildings that aren't houses (Tony, 2026-12-17: "strip malls, schools,
//! parks, playgrounds, churches, gas stations"): a few lots a district, each one building and
//! the ground round it painted over the lawns ([`Ground`]).
//!
//! - **Shops**: in North America and Australasia a strip mall, a long low row of shops set back
//!   behind its car park, the car suburb's ([`car_suburbs`]); elsewhere a parade, two storeys of
//!   shops with flats over them on the street line, parking behind.
//! - **School**: a flat-roofed L of classrooms, its playground's tarmac beside it and its
//!   playing field behind.
//! - **Church**: a gabled hall with a steeple at its front and its car park beside it.
//! - **Fuel**: a filling station's canopy over its pumps and its kiosk behind, on a concrete
//!   forecourt.
//!
//! Each [`Lot`] is laid in its own frame: local `+z` its front, toward the street. The shell
//! (`timefly_settlement::suburbs`) finds room for them in a district before its lanes and
//! houses, which keep off them; its playground's park stays as it is.
//!
//! How often: about one school and one church in a district of eight (two square kilometres,
//! [`SHARES`]), shops about as often, a filling station a little less. A district takes at
//! most [`MAX_LOTS`] of them, so it stays mostly houses.

use super::fabric::{STREET_OVER, Surface};
use crate::settlement::architecture::Design;
use crate::settlement::layout::{
    Building, MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK, MaterialId, OrientedRect,
};
use crate::settlement::sites::seed_unit_at;

/// The kinds of lot, in the order a district tries them.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    School,
    Shops,
    Church,
    Fuel,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::School, Kind::Shops, Kind::Church, Kind::Fuel];
}

/// The share of districts that lay each kind ([`Kind::ALL`]'s order).
pub const SHARES: [f64; 4] = [0.13, 0.15, 0.14, 0.11];
/// The most lots a district lays.
pub const MAX_LOTS: usize = 2;
/// The seed stream a district draws its lots from (one per kind, then their sizes).
const STREAM: u32 = 60;

/// A lot's painted ground: its rect, the surface inside it, and a band of lawn (m) along its
/// edge, a verge or the field's surround.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Ground {
    pub rect: OrientedRect,
    pub surface: Surface,
    pub verge_m: f64,
}

impl Ground {
    /// The paint's code ([`Surface::code`]): the verge's lawn as the "main street" along the
    /// edge (the paint lays it within half the main street's width), the surface within, laid
    /// over the district ([`STREET_OVER`]).
    pub fn code(&self) -> u32 {
        Surface::code(Surface::Lawn, self.surface, 2.0 * self.verge_m) | STREET_OVER
    }

    /// The same ground carried to another frame: its centre at `centre`, turned by `turn` more.
    pub fn moved(&self, centre: [f64; 2], turn: f64) -> Ground {
        Ground {
            rect: OrientedRect {
                centre,
                yaw: self.rect.yaw + turn,
                ..self.rect
            },
            ..*self
        }
    }
}

/// One lot laid out: the ground it takes (for the houses and lanes to keep off), its buildings
/// and its painted grounds.
#[derive(Clone, Debug, PartialEq)]
pub struct Lot {
    pub kind: Kind,
    pub outline: OrientedRect,
    pub buildings: Vec<Building>,
    pub grounds: Vec<Ground>,
}

/// Whether suburbs at `(lat, lon)` (degrees) are the car suburbs of North America and
/// Australasia, whose shops stand in strip malls behind their car parks; elsewhere a parade.
pub fn car_suburbs(lat: f64, lon: f64) -> bool {
    let north_america = (14.0..72.0).contains(&lat) && (-170.0..-50.0).contains(&lon);
    let australasia = (-48.0..-10.0).contains(&lat) && (110.0..180.0).contains(&lon);
    north_america || australasia
}

/// The kinds a district with `seed` lays, in order, at most [`MAX_LOTS`].
pub fn chosen(seed: u32) -> Vec<Kind> {
    Kind::ALL
        .iter()
        .zip(SHARES)
        .enumerate()
        .filter(|&(i, (_, share))| seed_unit_at(seed, STREAM + i as u32, 0) < share)
        .map(|(_, (&k, _))| k)
        .take(MAX_LOTS)
        .collect()
}

/// The rect `half` about the point `(x, z)` of a lot's own frame (`+z` its front) whose centre
/// is `centre` and yaw `yaw`.
fn part(centre: [f64; 2], yaw: f64, x: f64, z: f64, half: [f64; 2]) -> OrientedRect {
    // `OrientedRect::corners`' axes: local x along (cos, −sin), z along (sin, cos).
    let (s, c) = yaw.sin_cos();
    OrientedRect {
        centre: [centre[0] + x * c + z * s, centre[1] - x * s + z * c],
        half,
        yaw,
    }
}

/// Its outline's half sides (m) for a lot of `kind` whose size draw is `unit` (0..1,
/// [`size_unit`]), so the shell can look for room before laying it: a school not `deep` has no
/// playing field behind it.
pub fn half_of(kind: Kind, car: bool, deep: bool, unit: f64) -> [f64; 2] {
    match kind {
        Kind::Shops if car => [34.0 + 12.0 * unit, 36.0],
        Kind::Shops => [24.0 + 10.0 * unit, 22.0],
        Kind::School if deep => [68.0, 70.0],
        Kind::School => [40.0, 26.0],
        Kind::Church => [26.0, 24.0],
        Kind::Fuel => [20.0, 17.0],
    }
}

/// The size draw (0..1) of a lot laid with `seed` ([`half_of`]).
pub fn size_unit(seed: u32) -> f64 {
    seed_unit_at(seed, STREAM + 10, 0)
}

/// The lot of `kind` centred on `centre`, its front turned `yaw` (as [`OrientedRect::yaw`]):
/// `car` for a strip mall rather than a parade, `deep` for a school with its playing field;
/// `seed` picks its size and materials.
pub fn lay(kind: Kind, car: bool, deep: bool, centre: [f64; 2], yaw: f64, seed: u32) -> Lot {
    let unit = |stream: u32| seed_unit_at(seed, STREAM + 10 + stream, 0);
    let half = half_of(kind, car, deep, size_unit(seed));
    let at = |x, z, h| part(centre, yaw, x, z, h);
    let brick = |k: u32| -> MaterialId {
        if unit(k) < 0.5 {
            MATERIAL_BAKED_BRICK
        } else {
            MATERIAL_MUD_BRICK
        }
    };
    let building = |rect: OrientedRect, design: Design, height_m: f64, material| Building {
        footprint: rect,
        height_m: height_m as f32,
        form: design.form(),
        material,
    };
    let mut buildings = Vec::new();
    let mut grounds = Vec::new();
    match kind {
        Kind::Shops if car => {
            // The row at the back of the lot, its car park in front out to the street.
            let w = half[0] - 4.0;
            buildings.push(building(
                at(0.0, -half[1] + 10.0, [w, 9.0]),
                Design::StripMall,
                5.5 + unit(1),
                brick(2),
            ));
            grounds.push(Ground {
                rect: at(0.0, 9.5, [half[0], half[1] - 9.5]),
                surface: Surface::Asphalt,
                verge_m: 2.5,
            });
        }
        Kind::Shops => {
            // A parade on the street line, two storeys, its yard and parking behind.
            buildings.push(building(
                at(0.0, half[1] - 7.0, [half[0], 7.0]),
                Design::StripMall,
                8.5 + unit(1),
                brick(2),
            ));
            grounds.push(Ground {
                rect: at(0.0, -7.0, [half[0], half[1] - 7.0]),
                surface: Surface::Asphalt,
                verge_m: 1.0,
            });
        }
        Kind::School => {
            // The classrooms at the front, the tarmac beside them, the field behind (if deep;
            // a shallow lot's classrooms are shorter, its tarmac narrower).
            let (block, yard) = if deep {
                ([-18.0, 44.0], [46.0, 20.0])
            } else {
                ([-10.0, 28.0], [30.0, 9.0])
            };
            buildings.push(building(
                at(block[0], half[1] - 26.0, [block[1], 22.0]),
                Design::School,
                7.0 + unit(1),
                brick(2),
            ));
            grounds.push(Ground {
                rect: at(yard[0], half[1] - 24.0, [yard[1], 22.0]),
                surface: Surface::Concrete,
                verge_m: 1.0,
            });
            if deep {
                grounds.push(Ground {
                    rect: at(0.0, -half[1] + 46.0, [half[0], 46.0]),
                    surface: Surface::Pitch,
                    verge_m: 5.0,
                });
            }
        }
        Kind::Church => {
            // The church across the lot's left, its car park on the right.
            buildings.push(building(
                at(-10.0, 0.0, [9.0, 18.0]),
                Design::Chapel,
                19.0 + 6.0 * unit(1),
                if unit(2) < 0.5 {
                    MATERIAL_BAKED_BRICK
                } else {
                    MATERIAL_MUD_BRICK
                },
            ));
            grounds.push(Ground {
                rect: at(14.0, 0.0, [12.0, half[1]]),
                surface: Surface::Asphalt,
                verge_m: 1.5,
            });
        }
        Kind::Fuel => {
            // The forecourt over the whole lot, the canopy over its pumps and the kiosk behind.
            buildings.push(building(
                at(0.0, -1.0, [13.0, 13.0]),
                Design::FuelStation,
                5.5,
                MATERIAL_BAKED_BRICK,
            ));
            grounds.push(Ground {
                rect: at(0.0, 0.0, half),
                surface: Surface::Concrete,
                verge_m: 1.5,
            });
        }
    }
    Lot {
        kind,
        outline: at(0.0, 0.0, half),
        buildings,
        grounds,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settlement::city::playgrounds::overlaps;

    fn inside(outer: &OrientedRect, inner: &OrientedRect) -> bool {
        inner
            .corners()
            .iter()
            .all(|p| outer.contains(p[0], p[1], 1e-6))
    }

    /// Every lot keeps its buildings and grounds inside its outline, its buildings off each
    /// other, and its paint laid over the district.
    #[test]
    fn a_lot_keeps_its_buildings_and_grounds_inside_it() {
        for kind in Kind::ALL {
            for (car, deep) in [(false, true), (true, true), (false, false)] {
                for yaw in [0.0, 0.7, 2.0] {
                    let lot = lay(kind, car, deep, [120.0, -40.0], yaw, 7);
                    assert!(!lot.buildings.is_empty(), "{kind:?}");
                    for b in &lot.buildings {
                        assert!(inside(&lot.outline, &b.footprint), "{kind:?} {car} {yaw}");
                        assert!(Design::from_form(b.form).is_some());
                    }
                    for g in &lot.grounds {
                        assert!(inside(&lot.outline, &g.rect), "{kind:?} {car} {yaw}");
                        assert_ne!(g.code() & STREET_OVER, 0);
                    }
                }
            }
        }
    }

    /// A school's field and a strip mall's car park don't lie under their buildings.
    #[test]
    fn fields_and_car_parks_keep_off_their_buildings() {
        for (kind, car) in [
            (Kind::School, true),
            (Kind::Shops, true),
            (Kind::Shops, false),
        ] {
            let lot = lay(kind, car, true, [0.0, 0.0], 0.4, 3);
            for g in &lot.grounds {
                for b in &lot.buildings {
                    assert!(!overlaps(&g.rect, &b.footprint, -0.5), "{kind:?}");
                }
            }
        }
    }

    /// About the shares' rate of districts lay each kind, and none more than [`MAX_LOTS`].
    #[test]
    fn districts_lay_a_few_lots_at_about_the_shares() {
        let n = 20_000;
        let mut counts = [0usize; 4];
        for seed in 0..n {
            let kinds = chosen(seed * 7919 + 13);
            assert!(kinds.len() <= MAX_LOTS);
            for k in kinds {
                counts[Kind::ALL.iter().position(|&a| a == k).unwrap()] += 1;
            }
        }
        for (i, share) in SHARES.iter().enumerate() {
            let got = counts[i] as f64 / f64::from(n);
            assert!((got - share).abs() < 0.03, "{:?}: {got}", Kind::ALL[i]);
        }
    }

    /// Strip malls in Houston, Sydney and Toronto; parades in London and Paris.
    #[test]
    fn strip_malls_stand_in_the_car_suburbs() {
        for (lat, lon, car) in [
            (29.8, -95.7, true),
            (-33.9, 151.0, true),
            (43.7, -79.4, true),
            (51.4, 0.0, false),
            (48.8, 2.3, false),
        ] {
            assert_eq!(car_suburbs(lat, lon), car, "{lat} {lon}");
        }
    }
}
