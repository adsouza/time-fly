use super::hall::tread;
use super::*;
use crate::doors::distance_to_rooms;
use crate::interiors::probe::{blocked, hits};

const PHASES: [&str; 4] = ["gothic", "pyramids", "santini", "rint"];

fn ossuary(phase: &str, lod: Lod) -> Model {
    super::super::build(ID, Some(phase), None, lod).expect("the ossuary")
}

/// In by the porch, down the stairs, under the chandelier to the altar, and round a pier.
fn tour() -> Vec<Vec3> {
    vec![
        v(-23., PORCH + 1.2, 0.),
        v(STAIRS[0], PORCH + 1.2, 0.),
        v(STAIRS[1], FLOOR + 1.4, 0.),
        v(8., FLOOR + 1.6, 0.),
        v(5.5, FLOOR + 1.6, 0.),
        v(0., FLOOR + 1.6, 3.2),
        v(0., FLOOR + 1.6, 4.5),
        v(0., FLOOR + 1.6, -4.5),
    ]
}

#[test]
fn the_fly_comes_down_the_stairs_and_goes_round_the_chapel() {
    for phase in PHASES {
        for lod in [Lod::Full, Lod::Mid] {
            let m = ossuary(phase, lod);
            for leg in tour().windows(2) {
                let stop = blocked(&m, leg[0], leg[1]);
                assert_eq!(stop, None, "{phase} {lod:?} {leg:?}");
            }
        }
        let far = ossuary(phase, Lod::Far);
        assert!(hits(&far.colliders, Vec3::Y * 4., 0.1), "solid from afar");
    }
}

#[test]
fn nothing_opens_the_chapel_but_its_door() {
    for phase in PHASES {
        let m = ossuary(phase, Lod::Full);
        let shut = |p: Vec3| hits(&m.colliders, p, 0.1);
        for i in 0..=60 {
            let u = (i as f32 / 30. - 1.) * (IN - 0.1);
            for k in 0..=60 {
                let w = (k as f32 / 30. - 1.) * (IN - 0.1);
                assert!(shut(v(u, LID - 0.05, w)), "{phase}: the vault at {u} {w}");
                assert!(shut(v(u, FLOOR - 0.2, w)), "{phase}: the floor at {u} {w}");
                let y = FLOOR + (LID - FLOOR) * k as f32 / 60.;
                for z in [-IN - 0.75, IN + 0.75] {
                    assert!(shut(v(u, y, z)), "{phase}: the side at {u} {y}");
                }
                assert!(shut(v(IN + 0.75, y, u)), "{phase}: the east at {u} {y}");
                if u.abs() > ARCH[0] {
                    assert!(shut(v(-IN - 0.75, y, u)), "{phase}: the west at {u} {y}");
                }
            }
        }
    }
}

#[test]
fn looking_up_shows_vault_and_no_sky() {
    let m = ossuary("rint", Lod::Full);
    let roof: Vec<[Vec3; 3]> = m
        .triangles()
        .filter(|[a, b, c]| (*b - *a).cross(*c - *a).y < -1e-6)
        .collect();
    let covered = |p: Vec3| {
        roof.iter().any(|t| {
            let q = t.map(|c| c.xz() - p.xz());
            let turns = [0, 1, 2].map(|k| q[k].perp_dot(q[(k + 1) % 3]));
            let inside = turns.iter().all(|&s| s >= -1e-5) || turns.iter().all(|&s| s <= 1e-5);
            inside && t.iter().any(|c| c.y > p.y)
        })
    };
    for i in 0..70 {
        for k in 0..70 {
            let at = |n: usize| (2. * (n as f32 + 0.37) / 70. - 1.) * IN;
            let p = v(at(i), FLOOR + 1., at(k));
            assert!(covered(p), "sky over {p}");
        }
        let x = PORCH_X + PORCH_WALL + 0.02 + 8.3 * i as f32 / 70.;
        for k in 0..20 {
            let z = (2. * (k as f32 + 0.37) / 20. - 1.) * (PORCH_Z - PORCH_WALL);
            let p = v(x, PORCH + 1., z);
            assert!(x > -IN || covered(p), "sky over {p}");
        }
    }
    // Aslant too, as the fly looks up from the porch to the altar.
    for phase in PHASES {
        let m = ossuary(phase, Lod::Full);
        for p in &tour()[1..] {
            let way = crate::interiors::probe::open_sky(&m, *p + v(0.03, 0., 0.02));
            assert!(way.is_none(), "{phase}: sky from {p} towards {way:?}");
        }
    }
}

#[test]
fn the_lamps_light_the_whole_way_from_the_doors_to_the_altar() {
    let m = ossuary("rint", Lod::Full);
    for leg in tour()[1..].windows(2) {
        for i in 0..=20 {
            let p = leg[0].lerp(leg[1], i as f32 / 20.);
            assert_eq!(distance_to_rooms(&m.lamps, p), 0., "{p}");
        }
    }
    for corner in [-1., 1.] {
        let vault = v(7.1, CROWN - 0.1, 7.1 * corner);
        assert_eq!(distance_to_rooms(&m.lamps, vault), 0.);
    }
}

/// How much bone a stage holds, in triangles of the bones' own colours.
fn bone(m: &Model) -> usize {
    m.looks()
        .iter()
        .filter(|(look, _)| bones::TONES.contains(&look.colour))
        .map(|(_, mesh)| mesh.count_vertices())
        .sum()
}

#[test]
fn the_bones_are_heaped_then_stacked_then_hung() {
    let models = PHASES.map(|p| ossuary(p, Lod::Full));
    let [heaps, stacks, santini, rint] = [0, 1, 2, 3].map(|i| bone(&models[i]));
    assert!(heaps < stacks && stacks == santini && santini < rint);
    // Six pyramids, of which Rint used up the two in the middle bays.
    let blocked = |m: &Model, z: f32| hits(&m.colliders, v(0., FLOOR + 2., z), 0.1);
    let middle = [-7.7, 7.7].map(|z| [0, 1, 2, 3].map(|i| blocked(&models[i], z)));
    assert_eq!(middle, [[false, true, true, false]; 2]);
    for m in &models[1..] {
        for (x, z) in [(-7., -7.), (-7., 7.), (7., -7.), (7., 7.)] {
            assert!(hits(&m.colliders, v(x, FLOOR + 3., z), 0.1));
        }
    }
}

#[test]
fn the_chandelier_hangs_clear_over_the_floor() {
    let m = ossuary("rint", Lod::Full);
    assert!(hits(&m.colliders, v(0., 4.2, 0.), 0.1));
    assert!(!hits(&m.colliders, v(0., 3., 0.), 0.1));
}

#[test]
fn the_stairs_come_down_from_the_porch_to_the_floor() {
    assert_eq!(tread(-15.), PORCH);
    assert!((tread(0.) - FLOOR).abs() < 1e-5);
    let m = ossuary("santini", Lod::Full);
    for i in 0..=40 {
        let x = STAIRS[0] + (STAIRS[1] - STAIRS[0]) * i as f32 / 40.;
        assert!(hits(&m.colliders, v(x, tread(x) - 0.25, 0.), 0.1), "{x}");
        assert!(!hits(&m.colliders, v(x, tread(x) + 0.35, 0.), 0.1), "{x}");
    }
}
