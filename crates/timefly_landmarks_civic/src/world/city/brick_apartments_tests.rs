use super::*;
use crate::interiors::probe::hits;
use timefly_core::landmarks::city_buildings::shipped;
use timefly_core::landmarks::params::Params;

fn corner(lod: Lod) -> Model {
    let e = &shipped().entries[0];
    let Params::WorldSite(site) = &e.stages[0].params else {
        panic!("a world site");
    };
    crate::world::build(&site.site, None, None, lod).expect("the corner building")
}

/// Whether something solid stands at `(x, y, z)`.
fn solid(m: &Model, x: f32, y: f32, z: f32) -> bool {
    hits(&m.colliders, Vec3::new(x, y, z), 0.05)
}

#[test]
fn the_building_fits_its_footprint_and_simplifies_with_distance() {
    let e = &shipped().entries[0];
    let [l, w] = e.footprint.rect.map(|v| v as f32 / 2.);
    let mut previous = 45_000;
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = corner(lod);
        let mut top = 0_f32;
        for p in m.triangles().flatten() {
            assert!(p.x.abs() <= l && p.z.abs() <= w, "{lod:?} {p}");
            top = top.max(p.y);
        }
        assert!((top - e.stages[0].top_m.unwrap() as f32).abs() < 0.5);
        let n = m.triangles().count();
        assert!(n < previous, "{lod:?}: {n} triangles");
        previous = n;
    }
    let n = corner(Lod::Full).colliders.len();
    assert!(n < 1_200, "{n} colliders");
}

#[test]
fn the_tower_stands_behind_a_lower_wing_along_broadway() {
    let m = corner(Lod::Full);
    // The tower over 96th Street, the wing at both ends of the block, the garage between.
    assert!(solid(&m, -10., 86., 17.));
    for z in [-30., 0., 25.] {
        assert!(solid(&m, 23., 37., z) && !solid(&m, 23., 40., z), "{z}");
    }
    assert!(solid(&m, -10., 5., -20.) && !solid(&m, -10., 12., -20.));
}

#[test]
fn balconies_jut_out_and_change_sides_at_the_corners() {
    let m = corner(Lod::Full);
    let slab = |k: usize| floor_m(k) - 0.1;
    // A metre out of the wall: at the south-west corner, over 96th Street or to the west.
    let south = |k| solid(&m, -26., slab(k), 28.3);
    let west = |k| solid(&m, -29., slab(k), 25.);
    for k in 1..TOWER_FLOORS {
        assert_eq!((south(k), west(k)), (k % 2 == 1, k % 2 == 0), "floor {k}");
    }
    // The middle stack is there on every floor, and reaches farther on every other high one.
    let middle = |k, x: f32| solid(&m, x, slab(k), 28.3);
    for k in 8..TOWER_FLOORS {
        assert!(middle(k, -9.), "floor {k}");
        assert_eq!(middle(k, -13.), k % 2 == 0, "floor {k}");
    }
}

#[test]
fn every_wall_is_the_same_sandy_brick() {
    let m = corner(Lod::Full);
    let brick: Vec<_> = m
        .looks()
        .into_iter()
        .filter(|(look, _)| look.finish == Finish::Brick)
        .map(|(look, _)| look.colour)
        .collect();
    assert!(!brick.is_empty() && brick.iter().all(|c| *c == SANDY));
    // Yellow: more red than green, and far more green than blue.
    let [r, g, b] = SANDY.map(i32::from);
    assert!(r > g && g - b > 40);
}
