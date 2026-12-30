//! Puts up a tile's signs and awnings once its buildings and roads stand.

use bevy_math::DVec2;
use timefly_core::cell_map::CellMap;
use timefly_core::geo::{GeoDir, render_to_geo};
use timefly_core::region::frame::FrameBasis;
use timefly_core::settlement::OrientedRect;
use timefly_core::settlement::city::street_signs::{highway_signs, street_signs};

use super::canopies::{self, Canopy};
use super::walls::{Wall, WallEnd, WallEnds, each_outline};
use super::{corners, highways};
use crate::frontages::StreetFrontages;
use crate::street_detail::{CANAL_CLEAR_M, Ground};
use crate::survey::Survey;
use crate::tiles::{PlacedBuilding, SettlementSource};

/// A place's signs are looked up once for each square of this side (m).
const LOOKS_M: f64 = 1000.0;
/// How far (m) from a carriageway's edge a post stands at least.
const VERGE_M: f64 = 0.25;
/// The cosine of the most (some 30°) a wall turns from the street it is on.
const ALONG: f64 = 0.86;

/// The side of a generated block: its ends, the way out of it, its pavement's width (m).
pub(crate) type BlockEdge = (DVec2, DVec2, DVec2, f64);

fn geo(basis: &FrameBasis, p: DVec2) -> GeoDir {
    render_to_geo(basis.local_to_dir(p.x, p.y))
}

/// `look` by the place's square, each looked up once.
pub(crate) fn by_square<T: Copy>(
    basis: &FrameBasis,
    look: impl Fn(GeoDir) -> Option<T>,
) -> impl FnMut(DVec2) -> Option<T> {
    let mut known: CellMap<(i32, i32), Option<T>> = CellMap::default();
    move |p| {
        let c = (p / LOOKS_M).floor();
        *known
            .entry((c.x as i32, c.y as i32))
            .or_insert_with(|| look(geo(basis, (c + 0.5) * LOOKS_M)))
    }
}

/// Whether a post may stand at `p`: off the carriageways and the buildings, and dry.
pub(crate) fn stands(survey: &Survey, ground: &impl Ground, p: DVec2) -> bool {
    let on_street = |(a, b, half): (DVec2, DVec2, f64)| {
        let d = b - a;
        let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
        (a + d * t).distance(p) < half + VERGE_M
    };
    let foot = OrientedRect {
        centre: p.into(),
        half: [0.3, 0.3],
        yaw: 0.0,
    };
    !survey.streets.beside(p, VERGE_M).any(on_street)
        && !survey.blocks.overlaps_outline(&foot)
        && !ground.canal_within(p, CANAL_CLEAR_M)
        && !ground.escalator_at(p)
}

/// Puts up the street signs at the crossings the survey has noted and the signs over its
/// highways.
pub(crate) fn put_up(
    survey: &mut Survey,
    buildings: &[PlacedBuilding],
    source: &SettlementSource,
    ground: &impl Ground,
) {
    let crossings = std::mem::take(&mut survey.crossings);
    let spots = std::mem::take(&mut survey.highway_spots);
    let basis = source.grid.spec.frame().basis();
    let year = source.grid.spec.snapshot.date();
    let mut pieces = Vec::new();
    if !crossings.is_empty() {
        let kerbs = crossings.iter().flat_map(|c| &c.corners).map(|c| c.kerb);
        let mut walls = WallEnds::near(kerbs, corners::HOUSE_REACH_M);
        each_outline(&survey.chunks, buildings, |outline| walls.add(&outline));
        corners::place(
            &mut pieces,
            ground,
            &crossings,
            &walls,
            &|p| stands(survey, ground, p),
            &mut by_square(&basis, |at| street_signs(at, year)),
        );
    }
    highways::place(
        &mut pieces,
        ground,
        &spots,
        &survey.chunks,
        &|p| stands(survey, ground, p),
        &mut by_square(&basis, highway_signs),
    );
    for piece in pieces {
        survey.lay_street_piece(piece);
    }
}

/// The awnings over the doors of the tile's tall buildings.
pub(crate) fn canopies(
    survey: &Survey,
    buildings: &[PlacedBuilding],
    blocks: &[BlockEdge],
    source: &SettlementSource,
    ground: &impl Ground,
) -> Vec<Canopy> {
    let year = source.grid.spec.snapshot.date();
    if year < canopies::CANOPIES_FROM_CE {
        return Vec::new();
    }
    let basis = source.grid.spec.frame().basis();
    let pavement = |wall: &Wall| pavement_m(wall, &survey.streets, blocks);
    let mut found = Vec::new();
    each_outline(&survey.chunks, buildings, |outline| {
        let at = |p| geo(&basis, p);
        found.extend(canopies::over_door(&outline, ground, &pavement, &at, year));
    });
    // A tower of several surveyed parts would have a door in each.
    let mut doors: Vec<Canopy> = Vec::new();
    for c in found {
        if doors
            .iter()
            .all(|d| d.at.distance_squared(c.at) > 15.0 * 15.0)
        {
            doors.push(c);
        }
    }
    doors
}

/// How far (m) from the corner of a block its corner house may stand.
const CORNER_M: f64 = 3.0;

/// The walls of the houses at the ends of the `blocks`' sides, on those sides. A block may have
/// lost a corner house, or all its houses, to water or a slope.
pub(crate) fn corner_houses(
    survey: &Survey,
    buildings: &[PlacedBuilding],
    blocks: &[BlockEdge],
) -> Vec<WallEnd> {
    let ends = || {
        let both = |&(a, b, out, _): &BlockEdge| [(a, b, out), (b, a, out)];
        blocks.iter().flat_map(both)
    };
    let mut walls = WallEnds::near(ends().map(|e| e.0), CORNER_M);
    if !blocks.is_empty() {
        each_outline(&survey.chunks, buildings, |outline| walls.add(&outline));
    }
    ends()
        .filter_map(|(end, other, out)| {
            let along = (other - end).try_normalize()?;
            let on_side = |e: &&WallEnd| e.wall.out.dot(out) > ALONG && e.along.dot(along) > ALONG;
            let off = |e: &&WallEnd| e.at.distance_squared(end);
            let near = walls.round(end).filter(on_side);
            near.min_by(|a, b| off(a).total_cmp(&off(b))).copied()
        })
        .collect()
}

/// The room (m) between a wall and the carriageway of the street it faces: a mapped street, or
/// the one along a generated block.
pub(crate) fn pavement_m(
    wall: &Wall,
    streets: &StreetFrontages,
    blocks: &[BlockEdge],
) -> Option<f64> {
    /// The farthest (m) a building with a door on the street stands from its kerb.
    const FRONT_M: f64 = 9.0;
    let middle = (wall.a + wall.b) * 0.5;
    let axis = (wall.b - wall.a).try_normalize()?;
    let beside = |a: DVec2, b: DVec2| {
        let d = (b - a).try_normalize()?;
        let t = (middle - a).dot(d);
        let on = (0.0..=a.distance(b)).contains(&t) && d.dot(axis).abs() > ALONG;
        on.then(|| (a + d * t - middle).dot(wall.out))
    };
    let mapped = streets
        .beside(middle, FRONT_M)
        .filter_map(|(a, b, half)| beside(a, b).map(|gap| gap - half))
        .filter(|room| (0.0..=FRONT_M).contains(room))
        .min_by(f64::total_cmp);
    mapped.or_else(|| {
        blocks
            .iter()
            .filter(|(.., out, _)| out.dot(wall.out) > ALONG)
            .filter_map(|&(a, b, _, walk)| beside(a, b).map(|gap| (gap, gap + walk)))
            .find(|(gap, _)| (-0.5..=2.5).contains(gap))
            .map(|(_, room)| room)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dry;
    impl Ground for Dry {
        fn ground(&self, _: DVec2) -> f32 {
            0.0
        }
    }

    #[test]
    fn a_blocks_corner_houses_are_found_where_they_stand() {
        use timefly_core::settlement::layout::{Building, FORM_HOUSE, MATERIAL_BAKED_BRICK};
        let house = |x: f64| PlacedBuilding {
            building: Building {
                footprint: OrientedRect {
                    centre: [x, -5.5],
                    half: [4.0, 5.0],
                    yaw: 0.0,
                },
                height_m: 7.0,
                form: FORM_HOUSE,
                material: MATERIAL_BAKED_BRICK,
            },
            band: crate::tiles::Band::CityHouse,
            ground_m: 0.0,
            seed: 1,
            kit: timefly_core::settlement::KitId(0),
            mesh: 0,
            platform_base_m: None,
            platform: Default::default(),
            temperate: true,
            block_offset: [0.0; 3],
            chimney: None,
        };
        // A side 40 m long whose east end has lost its house.
        let side = (DVec2::ZERO, DVec2::X * 40.0, DVec2::Y, 1.4);
        let found = corner_houses(&Survey::default(), &[house(4.6), house(14.0)], &[side]);
        assert_eq!(found.len(), 1);
        let end = found[0];
        assert!(end.at.distance(DVec2::new(0.6, -0.5)) < 1e-9, "{end:?}");
        assert!(end.along.distance(DVec2::X) < 1e-9 && end.wall.out.distance(DVec2::Y) < 1e-9);
        assert!(corner_houses(&Survey::default(), &[], &[side]).is_empty());
    }

    #[test]
    fn a_wall_finds_the_pavement_in_front_of_it() {
        let wall = Wall {
            a: DVec2::new(0.0, 0.0),
            b: DVec2::new(20.0, 0.0),
            out: DVec2::Y,
            base_y: 0.0,
            height: 30.0,
        };
        let back = Wall {
            out: -DVec2::Y,
            ..wall
        };
        let mut streets = StreetFrontages::default();
        let line = |y: f64| [DVec2::new(-50.0, y), DVec2::new(80.0, y)];
        let [a, b] = line(9.0);
        streets.insert(1, a, b, 5.0);
        assert_eq!(pavement_m(&wall, &streets, &[]), Some(4.0));
        assert_eq!(pavement_m(&back, &streets, &[]), None);
        let none = StreetFrontages::default();
        let [a, b] = line(0.5);
        let blocks = [(a, b, DVec2::Y, 3.0)];
        assert_eq!(pavement_m(&wall, &none, &blocks), Some(3.5));
        assert_eq!(pavement_m(&back, &none, &blocks), None);
    }

    #[test]
    fn a_places_looks_are_found_once() {
        let source = crate::test_support::flat_source_at(40.75, -73.99, 10.);
        let basis = source.grid.spec.frame().basis();
        let count = std::cell::Cell::new(0);
        let mut look = by_square(&basis, |_| {
            count.set(count.get() + 1);
            Some(count.get())
        });
        assert_eq!(look(DVec2::new(10.0, 10.0)), Some(1));
        assert_eq!(look(DVec2::new(900.0, 700.0)), Some(1));
        assert_eq!(look(DVec2::new(-10.0, 10.0)), Some(2));
    }

    #[test]
    fn a_post_keeps_off_roads_and_houses_but_not_the_ground_between_them() {
        let mut survey = Survey::default();
        let streets = std::sync::Arc::make_mut(&mut survey.streets);
        streets.insert(1, DVec2::new(-50.0, 0.0), DVec2::new(50.0, 0.0), 4.0);
        let blocks = std::sync::Arc::make_mut(&mut survey.blocks);
        let house = |x: f64, z: f64| {
            [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]
                .map(|(dx, dz)| DVec2::new(x + dx, z + dz))
        };
        // Four houses round a crossing: the block index counts the ground between them as built.
        for (x, z) in [(-14.0, 6.0), (4.0, 6.0), (-14.0, -16.0), (4.0, -16.0)] {
            blocks.insert_outline(&house(x, z));
        }
        let corner = DVec2::new(3.0, 5.0);
        assert!(survey.blocks.contains(corner));
        let stands = |x: f64, z: f64| stands(&survey, &Dry, DVec2::new(x, z));
        assert!(stands(corner.x, corner.y));
        assert!(!stands(3.0, 4.1), "on the kerb");
        assert!(!stands(8.0, 8.0), "in a house");
    }
}
