use super::*;
use crate::landmarks::models::Collider;

fn brooklyn() -> Map<String, Value> {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "brooklyn-bridge")
        .expect("the Brooklyn Bridge entry")
        .stages[0]
        .params
        .clone()
}

fn bridge() -> Bridge {
    Bridge::from_params(&brooklyn()).expect("the shipped parameters make a bridge")
}

fn inside(c: &Collider, p: Vec3) -> bool {
    ((p - c.centre).abs() - c.half).max_element() <= 0.0
}

fn triangles(lod: Lod) -> Vec<[Vec3; 3]> {
    suspension_bridge(&brooklyn(), lod)
        .unwrap()
        .triangles()
        .collect()
}

#[test]
fn closer_tiers_carry_more_detail() {
    let (full, mid, far) = (
        triangles(Lod::Full).len(),
        triangles(Lod::Mid).len(),
        triangles(Lod::Far).len(),
    );
    assert!(full > 2 * mid && mid > far, "{full} {mid} {far}");
    assert!(full < 60_000, "{full} triangles at full detail");
}

#[test]
fn the_model_centres_on_its_whole_length() {
    let tris = triangles(Lod::Far);
    let xs = tris.iter().flatten().map(|p| p.x);
    let (lo, hi) = xs.fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), x| {
        (a.min(x), b.max(x))
    });
    assert!((lo + hi).abs() < 0.5, "{lo} .. {hi}");
    let br = bridge();
    let [e0, e1] = br.ends_x();
    assert!(((hi - lo) - (e1 - e0)).abs() < 0.5);
    // The table's footprint holds it.
    let entry = timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "brooklyn-bridge")
        .unwrap();
    assert!(f64::from(hi - lo) <= entry.footprint.rect[0] + 0.5);
    assert!(f64::from(br.tower.y) <= entry.footprint.rect[1]);
}

#[test]
fn the_road_clears_the_water_and_meets_the_streets() {
    let br = bridge();
    // Mid-span, the deck's underside clears the water by the published clearance.
    assert!((br.road(0.0) - DECK_DEPTH_M - br.clearance).abs() < 1e-3);
    // It falls to the towers, then to the anchorages, then to the streets at the ends.
    let [t0, t1] = br.towers_x();
    let [a0, a1] = br.anchors_x();
    let [e0, e1] = br.ends_x();
    assert!(br.road(t0) < br.road(0.0) && br.road(t1) < br.road(0.0));
    assert!(
        (br.road(a0) - br.anchorage.z).abs() < 1e-3 && (br.road(a1) - br.anchorage.z).abs() < 1e-3
    );
    assert!((br.road(e0) - br.ends[0]).abs() < 1e-3);
    assert!((br.road(e1) - br.ends[1]).abs() < 1e-3);
    // The shell's street heights take over from the table's.
    let mut p = brooklyn();
    p.insert("approach_end_m".into(), serde_json::json!([3.0, 21.0]));
    let moved = Bridge::from_params(&p).unwrap();
    assert!((moved.road(e0) - 3.0).abs() < 1e-3 && (moved.road(e1) - 21.0).abs() < 1e-3);
    // The road never jumps.
    let mut x = e0;
    while x < e1 {
        assert!((br.road(x + 1.0) - br.road(x)).abs() < 0.2, "at {x}");
        x += 1.0;
    }
}

#[test]
fn the_cables_hang_clear_of_the_trusses() {
    let br = bridge();
    let [a0, a1] = br.anchors_x();
    let mut x = a0;
    while x < a1 {
        if let Some(y) = br.cable(x) {
            let chord = br.road(x) + br.truss_at(x);
            assert!(
                y >= chord + CABLE_OVER_TRUSS_M - 1e-3 || br.truss_at(x) == 0.0,
                "cable {y} under the chord {chord} at {x}"
            );
        }
        x += 2.0;
    }
    // Over the main span the trusses stand their full height.
    let [t0, t1] = br.towers_x();
    let mut x = t0 + 5.0;
    while x < t1 - 5.0 {
        assert!((br.truss_at(x) - br.truss).abs() < 1e-3, "at {x}");
        x += 5.0;
    }
    // They rest on the towers' saddles and come down to the anchorages.
    for t in br.towers_x() {
        assert!((br.cable(t).unwrap() - br.saddle_y()).abs() < 1e-3);
    }
    let entry = br.cable(a0 + ANCHOR_ENTRY_M.x).unwrap();
    assert!((entry - (br.anchorage.z + ANCHOR_ENTRY_M.y)).abs() < 1e-3);
}

#[test]
fn the_road_runs_through_the_arches_and_the_fly_bounces_off_the_rest() {
    let br = bridge();
    let m = suspension_bridge(&brooklyn(), Lod::Full).unwrap();
    let ([c0, c1], _) = br.arches_z();
    for t in br.towers_x() {
        let x = t + br.shift;
        let road = br.road(t);
        for c in [c0, c1] {
            let through = Vec3::new(x, road + 3.0, c);
            assert!(
                !m.colliders.iter().any(|k| inside(k, through)),
                "the arch at {c} is blocked"
            );
        }
        // The middle pier and the wall over the arches are solid.
        for p in [
            Vec3::new(x, road + 3.0, 0.0),
            Vec3::new(x, br.tower_h - 3.0, 0.0),
        ] {
            assert!(m.colliders.iter().any(|k| inside(k, p)), "{p}");
        }
    }
    // The deck mid-span and a cable are solid; the air between the cables over the deck is not.
    let mid = Vec3::new(br.shift, br.road(0.0) - 0.5, 0.0);
    assert!(m.colliders.iter().any(|k| inside(k, mid)));
    let z = br.cables[0];
    let x = 100.0;
    let on_cable = Vec3::new(x + br.shift, br.cable(x).unwrap(), z);
    assert!(m.colliders.iter().any(|k| inside(k, on_cable)));
    let air = Vec3::new(x + br.shift, br.road(x) + 15.0, 0.0);
    assert!(!m.colliders.iter().any(|k| inside(k, air)));
    // A cable's boxes stay thin, so the fly bounces off the cable and not the air under it.
    let under = Vec3::new(x + br.shift, br.cable(x).unwrap() - 3.5, z);
    assert!(!m.colliders.iter().any(|k| inside(k, under)));
    assert!(m.colliders.len() < 450, "{} colliders", m.colliders.len());
}

#[test]
fn bad_parameters_build_nothing() {
    let mut p = brooklyn();
    p.insert("arch_m".into(), serde_json::json!([30.0, 35.7]));
    assert!(Bridge::from_params(&p).is_none());
    let mut p = brooklyn();
    p.remove("main_span_m");
    assert!(suspension_bridge(&p, Lod::Full).is_none());
}
