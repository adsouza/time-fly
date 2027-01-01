//! Fire hydrants by the kerbs ([`timefly_core::settlement::city::hydrants`] has each place's
//! designs).
//!
//! One stands in a square of the city, or none: at the kerb nearest a spot that is fixed on Earth
//! ([`Squares`]), as the mailboxes do, so that it is there again when the player comes back. They
//! go out along the sides of the streets the survey keeps for trees
//! ([`crate::street_trees::Row`]), clear of all that stands there already and before the trees.
//!
//! In a hydrant's own frame its front is on the +x side, toward the carriageway.

use std::collections::{BTreeMap, HashMap};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8};

use bevy_math::{DVec2, Quat, Vec3};
use timefly_core::settlement::SiteTile;
use timefly_core::settlement::city::hydrants::{
    HYDRANTS_FROM_CE, HydrantDesign, HydrantPaint, Hydrants, hydrants,
};
use timefly_geom::Builder;

use super::bike_racks::by_railway;
use super::mailboxes::{Square, Squares, lathe};
use super::street_bins::Around;
use super::{Piece, turn, yaw};
use crate::street_signs::seat::by_square;
use crate::street_trees::{Footing, dry_and_clear, footing_y};
use crate::survey::Survey;
use crate::tile_types::SettlementSource;

/// A hydrant stands at most one to a square of this side (m): New York has some 109,000 on its
/// 780 km².
const SQUARE_M: f64 = 85.0;
/// How far (m) in from the kerb its middle is.
const IN_M: f64 = 0.55;
/// How far apart (m) the places along a kerb are that are tried.
const STEP_M: f64 = 2.0;
/// How far apart (m) two stand at least.
const APART_M: f64 = 25.0;

const SALT_HAS: u32 = 0xF19E_0001;
const SALT_TOP: u32 = 0xF19E_0002;

/// A hydrant with its foot at `at`, its front toward `facing` (yaw).
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Hydrant {
    pub at: Vec3,
    pub facing: f32,
    pub design: HydrantDesign,
    pub body: HydrantPaint,
    pub top: HydrantPaint,
}

/// A place for one: its foot, the way off the carriageway there, and what it stands on.
#[derive(Copy, Clone)]
struct Spot {
    at: DVec2,
    out: DVec2,
    footing: Footing,
}

/// Which of the `spots` have a hydrant and what it is, `look` telling a place's and `free` where
/// one may stand: for each square aimed at where it is `inside` the tile, the nearest there that
/// is free. (Tiles know the streets some way past their edges too, so what is past one's own is
/// left to the next.)
fn choose(
    spots: impl Iterator<Item = Spot>,
    squares: &Squares,
    inside: &dyn Fn(DVec2) -> bool,
    look: &mut dyn FnMut(DVec2) -> Option<Hydrants>,
    free: &mut dyn FnMut(&Spot) -> bool,
) -> Vec<(Spot, Hydrants, HydrantPaint)> {
    let mut by: BTreeMap<Square, Vec<Spot>> = BTreeMap::new();
    for spot in spots.filter(|s| inside(s.at)) {
        by.entry(squares.of(spot.at)).or_default().push(spot);
    }
    let mut chosen: Vec<(Spot, Hydrants, HydrantPaint)> = Vec::new();
    // Where those chosen stand: only the squares round one can have another too near.
    let mut taken: BTreeMap<Square, DVec2> = BTreeMap::new();
    for (square, mut spots) in by {
        let Some(aim) = squares.aim(square).filter(|aim| inside(*aim)) else {
            continue;
        };
        let Some(look) = look(aim).filter(|l| Squares::roll(square, SALT_HAS) < l.share) else {
            continue;
        };
        let off = |spot: &Spot| spot.at.distance_squared(aim);
        spots.sort_by(|a, b| off(a).total_cmp(&off(b)));
        // This row of squares and the one before it.
        let near = taken.range((square.0 - 1, i64::MIN)..).map(|(_, at)| *at);
        let near: Vec<DVec2> = near.collect();
        let apart = |spot: &Spot| near.iter().all(|at| at.distance(spot.at) >= APART_M);
        if let Some(spot) = spots.into_iter().find(|spot| apart(spot) && free(spot)) {
            taken.insert(square, spot.at);
            let top = look.top(Squares::roll(square, SALT_TOP));
            chosen.push((spot, look, top));
        }
    }
    chosen
}

/// Puts the hydrants out along the streets of the tile `rect`, once all but its trees stands
/// there.
pub(crate) fn put_out(survey: &mut Survey, source: &SettlementSource, rect: &SiteTile) {
    let year = source.grid.spec.snapshot.date();
    if year < HYDRANTS_FROM_CE {
        return;
    }
    let basis = source.grid.spec.frame().basis();
    let mut look = by_square(&basis, |at| hydrants(at, year));
    let rows: Vec<_> = survey
        .tree_rows
        .iter()
        .filter(|row| row.start().is_some_and(|p| look(p).is_some()))
        .collect();
    if rows.is_empty() {
        return;
    }
    let spots = rows.into_iter().flat_map(|row| {
        row.kerb_points(STEP_M).map(|(kerb, out)| Spot {
            at: kerb + out * IN_M,
            out,
            footing: row.footing(),
        })
    });
    let around = Around::of(survey.chunks.values());
    let rails = source.rails.as_deref();
    let mut free = |spot: &Spot| {
        around.free(spot.at)
            && !around.on_track(spot.at)
            && dry_and_clear(survey, source, spot.footing, spot.at)
            && !by_railway(survey, rails, spot.at, 0.3)
    };
    let inside = |p: DVec2| rect.contains(p.x, p.y);
    let squares = Squares::new(&basis, SQUARE_M);
    let put: Vec<_> = choose(spots, &squares, &inside, &mut look, &mut free)
        .into_iter()
        .map(|(spot, look, top)| Hydrant {
            at: super::v3(spot.at, footing_y(source, spot.footing, spot.at)),
            facing: yaw(-spot.out),
            design: look.design,
            body: look.body,
            top,
        })
        .collect();
    for hydrant in put {
        survey.lay_street_piece(Piece::Hydrant(hydrant));
    }
}

/// A hydrant of every design in every paint: all the colours they come in.
pub fn one_of_each() -> Vec<Piece> {
    let kinds = HydrantDesign::ALL
        .into_iter()
        .flat_map(|design| HydrantPaint::ALL.map(|paint| (design, paint)));
    kinds
        .map(|(design, paint)| {
            Piece::Hydrant(Hydrant {
                at: Vec3::ZERO,
                facing: 0.0,
                design,
                body: paint,
                top: paint,
            })
        })
        .collect()
}

type Out = HashMap<[u8; 3], Builder>;

const IRON: [u8; 3] = [58, 60, 62];
/// How far (m) a foot goes into the ground, for a pavement that slopes.
const FOOT_M: f32 = 0.1;
/// How many flat sides a hydrant has, and a nozzle.
const SIDES: usize = 12;
const NOZZLE_SIDES: usize = 8;

/// Adds `hydrant` at `at` to `out`.
pub(super) fn hydrant_model(out: &mut Out, hydrant: &Hydrant, at: Vec3) {
    let mut own = Out::new();
    let paints = [hydrant.body, hydrant.top].map(HydrantPaint::colour);
    match hydrant.design {
        HydrantDesign::Cased => cased(&mut own, paints),
        HydrantDesign::Barrel => barrel(&mut own, paints),
        HydrantDesign::Pillar => pillar(&mut own, paints),
    }
    let turn = turn(hydrant.facing);
    for (colour, part) in own {
        let into = out.entry(colour).or_default();
        into.append_with(&part, |p| at + turn * p);
    }
}

/// A capped nozzle `aside` (rad) of the front at height `y`, through `rings` (radius, distance
/// from the middle), with the nut that opens it.
fn nozzle(b: &mut Builder, y: f32, aside: f32, rings: &[(f32, f32)]) {
    let lie = Quat::from_rotation_y(aside) * Quat::from_rotation_z(-FRAC_PI_2);
    let put = |p: Vec3| Vec3::Y * y + lie * p;
    lathe(b, NOZZLE_SIDES, rings, put);
    let end = rings.last().map_or(0.0, |r| r.1);
    lathe(b, 5, &[(0.022, end), (0.018, end + 0.035)], put);
}

/// The nut on top that opens the valve, five-sided.
fn nut(b: &mut Builder, y: f32) {
    lathe(b, 5, &[(0.036, y), (0.028, y + 0.055)], |p| p);
}

fn cased(out: &mut Out, [body, top]: [[u8; 3]; 2]) {
    // The flat of a side to the front.
    let face = |p: Vec3| Quat::from_rotation_y(FRAC_PI_8) * p;
    let b = out.entry(body).or_default();
    lathe(b, 8, &[(0.25, -FOOT_M), (0.22, 1.12)], face);
    let b = out.entry(top).or_default();
    lathe(
        b,
        8,
        &[(0.22, 1.10), (0.29, 1.12), (0.29, 1.16), (0.05, 1.32)],
        face,
    );
    let b = out.entry(IRON).or_default();
    for y in [0.22, 0.88] {
        lathe(
            b,
            8,
            &[(0.246, y), (0.244, y + 0.05), (0.2, y + 0.05)],
            face,
        );
    }
    nozzle(
        b,
        0.68,
        0.0,
        &[(0.05, 0.18), (0.05, 0.31), (0.062, 0.31), (0.062, 0.36)],
    );
    lathe(b, 6, &[(0.03, 1.30), (0.03, 1.42)], |p| p);
}

fn barrel(out: &mut Out, [body, top]: [[u8; 3]; 2]) {
    let b = out.entry(body).or_default();
    let rings = [
        (0.165, -FOOT_M),
        (0.165, 0.05),
        // The flange at the ground, then the barrel and the thicker part with the nozzles.
        (0.112, 0.07),
        (0.105, 0.36),
        (0.128, 0.40),
        (0.128, 0.64),
    ];
    lathe(b, SIDES, &rings, |p| p);
    for aside in [FRAC_PI_2, -FRAC_PI_2] {
        nozzle(
            b,
            0.52,
            aside,
            &[(0.05, 0.10), (0.05, 0.155), (0.062, 0.155), (0.062, 0.195)],
        );
    }
    nozzle(
        b,
        0.47,
        0.0,
        &[(0.08, 0.09), (0.08, 0.15), (0.098, 0.15), (0.098, 0.195)],
    );
    let bonnet = [
        (0.128, 0.625),
        (0.158, 0.635),
        (0.158, 0.685),
        (0.128, 0.69),
        (0.120, 0.74),
        (0.088, 0.79),
        (0.040, 0.815),
    ];
    let b = out.entry(top).or_default();
    lathe(b, SIDES, &bonnet, |p| p);
    nut(b, 0.812);
}

fn pillar(out: &mut Out, [body, top]: [[u8; 3]; 2]) {
    let b = out.entry(body).or_default();
    let rings = [
        (0.15, -FOOT_M),
        (0.15, 0.04),
        (0.085, 0.07),
        (0.080, 0.58),
        (0.110, 0.63),
        (0.110, 0.86),
        (0.095, 0.88),
    ];
    lathe(b, SIDES, &rings, |p| p);
    let b = out.entry(top).or_default();
    let cap = [(0.128, 0.87), (0.128, 0.91), (0.105, 0.97), (0.05, 1.0)];
    lathe(b, SIDES, &cap, |p| p);
    nut(b, 0.998);
    let b = out.entry(IRON).or_default();
    for aside in [FRAC_PI_4, -FRAC_PI_4] {
        nozzle(
            b,
            0.74,
            aside,
            &[(0.045, 0.09), (0.045, 0.15), (0.058, 0.15), (0.058, 0.195)],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_math::Vec3Swizzles;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::region::frame::{FrameBasis, RegionFrame};

    const LOOK: Hydrants = Hydrants {
        design: HydrantDesign::Barrel,
        body: HydrantPaint::Black,
        tops: &[HydrantPaint::Silver],
        share: 1.0,
    };

    fn basis(lat: f64, lon: f64) -> FrameBasis {
        let center = geo_to_render(latlon_to_geo(lat, lon));
        RegionFrame { center }.basis()
    }

    /// The places along the north sides of streets that run west to east 80 m apart, `n` each way.
    fn town(n: i32) -> Vec<Spot> {
        (-n..=n)
            .flat_map(|row| {
                (-n * 40..=n * 40).map(move |k| Spot {
                    at: DVec2::new(f64::from(k) * STEP_M, f64::from(row) * 80.0),
                    out: -DVec2::Y,
                    footing: Footing::Sidewalk,
                })
            })
            .collect()
    }

    fn put(
        basis: &FrameBasis,
        spots: Vec<Spot>,
        inside: &dyn Fn(DVec2) -> bool,
        free: &mut dyn FnMut(&Spot) -> bool,
        look: Hydrants,
    ) -> Vec<DVec2> {
        let squares = Squares::new(basis, SQUARE_M);
        choose(
            spots.into_iter(),
            &squares,
            inside,
            &mut |_| Some(look),
            free,
        )
        .into_iter()
        .map(|(spot, ..)| spot.at)
        .collect()
    }

    #[test]
    fn a_square_of_the_city_has_one_where_it_is_free() {
        let basis = basis(40.75, -73.98);
        let all = put(&basis, town(4), &|_| true, &mut |_| true, LOOK);
        // 640 m a side: some 57 squares and those its edges cut.
        assert!((45..=90).contains(&all.len()), "{}", all.len());
        for p in &all {
            let others = all.iter().filter(|q| *q != p);
            assert!(others.map(|q| q.distance(*p)).all(|d| d >= APART_M), "{p}");
        }
        let east = put(&basis, town(4), &|_| true, &mut |s| s.at.x > 0.0, LOOK);
        assert!(!east.is_empty() && east.iter().all(|p| p.x > 0.0));
        let few = Hydrants { share: 0.3, ..LOOK };
        let fewer = put(&basis, town(4), &|_| true, &mut |_| true, few).len();
        assert!((1..all.len() / 2).contains(&fewer), "{fewer}");
    }

    #[test]
    fn they_stand_in_the_same_places_in_a_region_dived_into_elsewhere() {
        let (here, there) = (basis(40.75, -73.98), basis(40.77, -74.01));
        let carry = |from: &FrameBasis, to: &FrameBasis, p: DVec2| {
            DVec2::from(to.dir_to_local(from.local_to_dir(p.x, p.y)).unwrap())
        };
        let first = put(&here, town(3), &|_| true, &mut |_| true, LOOK);
        let mut moved = town(3);
        for spot in &mut moved {
            spot.at = carry(&here, &there, spot.at);
        }
        let again = put(&there, moved, &|_| true, &mut |_| true, LOOK);
        assert_eq!(first.len(), again.len());
        for p in again {
            let back = carry(&there, &here, p);
            let near = first.iter().map(|q| q.distance(back));
            assert!(near.fold(f64::MAX, f64::min) < STEP_M + 0.1);
        }
    }

    #[test]
    fn a_square_on_a_tiles_edge_is_one_tiles_alone() {
        let basis = basis(40.75, -73.98);
        let whole = put(&basis, town(4), &|_| true, &mut |_| true, LOOK).len();
        let (west, east): (Vec<_>, Vec<_>) = town(4).into_iter().partition(|s| s.at.x < 10.0);
        let halves = put(&basis, west, &|p| p.x < 10.0, &mut |_| true, LOOK).len()
            + put(&basis, east, &|p| p.x >= 10.0, &mut |_| true, LOOK).len();
        assert!(
            halves <= whole && halves + 6 >= whole,
            "{halves} of {whole}"
        );
    }

    #[test]
    fn a_street_that_two_tiles_know_has_each_of_its_hydrants_once() {
        let basis = basis(40.75, -73.98);
        let west = put(&basis, town(4), &|p| p.x < 10.0, &mut |_| true, LOOK);
        let east = put(&basis, town(4), &|p| p.x >= 10.0, &mut |_| true, LOOK);
        assert!(!west.is_empty() && !east.is_empty());
        assert!(west.iter().all(|p| p.x < 10.0) && east.iter().all(|p| p.x >= 10.0));
        let squares = Squares::new(&basis, SQUARE_M);
        for p in &west {
            assert!(east.iter().all(|q| squares.of(*q) != squares.of(*p)), "{p}");
        }
    }

    #[test]
    fn every_hydrant_stands_within_its_foot_and_faces_the_street() {
        for piece in one_of_each() {
            let Piece::Hydrant(h) = piece else {
                panic!("a hydrant");
            };
            let mut out = Out::new();
            hydrant_model(&mut out, &h, Vec3::ZERO);
            assert!(!out[&h.body.colour()].is_empty(), "{h:?}");
            let points = || out.values().flat_map(|b| b.positions());
            assert!(points().all(|p| p.y > -FOOT_M - 0.01 && p.xz().length() < 0.42));
            let reach = |sign: f32| points().map(|p| p.x * sign).fold(0.0, f32::max);
            assert!(reach(1.0) > reach(-1.0) + 0.02, "its front is out: {h:?}");
            let top = points().map(|p| p.y).fold(0.0, f32::max);
            assert!((0.8..1.45).contains(&top), "{h:?} is {top} m high");
            let faces: usize = out.values().map(|b| b.faces().count()).sum();
            assert!(faces < 520, "{:?}: {faces}", h.design);
        }
    }

    #[test]
    fn a_nozzles_faces_look_outward() {
        let mut b = Builder::default();
        nozzle(&mut b, 0.5, FRAC_PI_2, &[(0.05, 0.1), (0.05, 0.2)]);
        let middle = Vec3::new(0.0, 0.5, -0.15);
        for [p, q, r] in b.faces() {
            let off = (p + q + r) / 3.0 - middle;
            assert!((q - p).cross(r - p).dot(off) > 0.0, "{p} {q} {r}");
        }
    }
}
