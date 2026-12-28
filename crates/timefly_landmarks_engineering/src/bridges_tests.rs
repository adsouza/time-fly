use super::*;
use crate::models::Collider;
use crate::models::ShippedJson;
use serde_json::{Map, Value};

/// [`super::suspension_bridge`] from JSON params, `None` where they don't parse.
fn suspension_bridge(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let (t, seat) = crate::models::from_json(p)?;
    super::suspension_bridge(&t, &seat, lod)
}

fn brooklyn() -> Map<String, Value> {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "brooklyn-bridge")
        .expect("the Brooklyn Bridge entry")
        .stages[0]
        .json()
}

fn bridge() -> Bridge {
    crate::models::from_json(&brooklyn())
        .and_then(|(t, seat)| Bridge::from_params(&t, &seat))
        .expect("the shipped parameters make a bridge")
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
fn brooklyn_approaches_have_pierced_arches_without_painted_shadow_quads() {
    let br = bridge();
    let m = suspension_bridge(&brooklyn(), Lod::Full).unwrap();
    let meshes = m.meshes();
    // At full detail, neither towers nor approaches use flat painted shadow quads.
    assert!(!meshes.iter().any(|(c, _)| *c == MASONRY_SHADOW));
    // And the tall approach near the Manhattan anchorage uses varied stone blocks rather than
    // a single continuous solid wall face.
    let [a0, _] = br.anchors_x();
    let pier_stone = [
        MASONRY[0].saturating_sub(14),
        MASONRY[1].saturating_sub(14),
        MASONRY[2].saturating_sub(12),
    ];
    let has_approach_piers = meshes.iter().any(|(c, mesh)| {
        *c == pier_stone
            && mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|a| a.as_float3())
                .is_some_and(|pts| pts.iter().any(|p| p[0] < a0 + br.shift))
    });
    assert!(has_approach_piers);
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
    let moved = crate::models::from_json(&p)
        .and_then(|(t, seat)| Bridge::from_params(&t, &seat))
        .unwrap();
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
    assert!(m.colliders.len() < 800, "{} colliders", m.colliders.len());
}

#[test]
fn bad_parameters_build_nothing() {
    let mut p = brooklyn();
    p.insert("arch_m".into(), serde_json::json!([30.0, 35.7]));
    assert!(
        crate::models::from_json(&p)
            .and_then(|(t, seat)| Bridge::from_params(&t, &seat))
            .is_none()
    );
    let mut p = brooklyn();
    p.remove("main_span_m");
    assert!(suspension_bridge(&p, Lod::Full).is_none());
}

/// The Golden Gate Bridge as it is now.
fn golden_gate() -> Map<String, Value> {
    timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "golden-gate-bridge")
        .expect("the Golden Gate Bridge entry")
        .stages
        .last()
        .expect("a stage")
        .json()
}

#[test]
fn a_steel_bridge_stands_on_painted_legs_and_struts() {
    let p = golden_gate();
    let br = crate::models::from_json(&p)
        .and_then(|(t, seat)| Bridge::from_params(&t, &seat))
        .unwrap();
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = suspension_bridge(&p, lod).unwrap();
        let colours: Vec<[u8; 3]> = m.meshes().into_iter().map(|(c, _)| c).collect();
        assert!(colours.contains(&INTERNATIONAL_ORANGE) && colours.contains(&CONCRETE));
        assert!(!colours.contains(&MASONRY) && !colours.contains(&promenade::BOARDS));
        let top = m.triangles().flatten().map(|p| p.y).fold(0.0, f32::max);
        assert!((top - 227.4).abs() < 0.01, "{lod:?} {top}");
        assert!(m.colliders.len() < 650, "{} colliders", m.colliders.len());
    }
    // The road passes between the legs, under the lowest strut over it, and the fly bounces
    // off the legs and the struts.
    let m = suspension_bridge(&p, Lod::Full).unwrap();
    let x = br.towers_x()[0] + br.shift;
    let road = br.road_at_tower();
    let hit = |q: Vec3| m.colliders.iter().any(|c| inside(c, q));
    let towers: Vec<Collider> = steel_tower_boxes(&br, x)
        .into_iter()
        .map(|(lo, hi)| Collider {
            shell: None,
            yaw: 0.,
            centre: (lo + hi) / 2.0,
            half: (hi - lo) / 2.0,
        })
        .collect();
    assert!(
        !towers
            .iter()
            .any(|c| inside(c, Vec3::new(x, road + 4.0, 0.0)))
    );
    assert!(hit(Vec3::new(x, 150.0, 18.7 - 5.0)), "a leg");
    // No viaduct pier stands on Fort Point, under the arch's span.
    let fort = -1030.0 + br.shift;
    assert!(!hit(Vec3::new(fort, 20.0, 0.0)), "a pier on Fort Point");
    // The footprint holds the bridge.
    let entry = timefly_core::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "golden-gate-bridge")
        .unwrap();
    let [e0, e1] = br.ends_x();
    assert!(f64::from(e1 - e0) <= entry.footprint.rect[0] + 0.5);
    assert!(hit(Vec3::new(x, 156.0, 0.0)), "a strut");
    assert!(!hit(Vec3::new(x, 136.0, 0.0)), "between the struts");
}

/// The road runs in asphalt from street to street, over the viaducts and the anchorages as over
/// the spans, so no stretch of bare painted deck shows; and the paint is riveted steel.
#[test]
fn a_bridges_road_is_paved_from_end_to_end() {
    for p in [golden_gate(), brooklyn()] {
        let br = crate::models::from_json(&p)
            .and_then(|(t, seat)| Bridge::from_params(&t, &seat))
            .unwrap();
        for lod in [Lod::Full, Lod::Far] {
            let looks = suspension_bridge(&p, lod).unwrap().looks();
            let (_, road) = looks
                .iter()
                .find(|(l, _)| l.finish == Finish::Asphalt)
                .expect("a paved road");
            let points = road
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|a| a.as_float3())
                .unwrap();
            let [e0, e1] = br.ends_x().map(|x| x + br.shift);
            for x in samples(e0 + 0.5, e1 - 0.5, 25.0) {
                let over = points.as_chunks::<3>().0.iter().any(|t| {
                    let xs = t.map(|p| p[0]);
                    let (lo, hi) = (
                        xs.iter().copied().fold(f32::MAX, f32::min),
                        xs.iter().copied().fold(f32::MIN, f32::max),
                    );
                    let level = t
                        .iter()
                        .all(|p| (p[1] - br.road(p[0] - br.shift)).abs() < 0.05);
                    (lo..=hi).contains(&x) && level
                });
                assert!(over, "{lod:?}: no road at {x}");
            }
            if br.style == Style::Steel {
                let paint = looks.iter().filter(|(l, _)| l.colour == br.paint);
                assert!(paint.clone().count() == 1);
                assert!(paint.clone().all(|(l, _)| l.finish == Finish::PaintedSteel));
            }
        }
    }
}

#[test]
fn a_steel_bridge_hangs_its_cables_over_the_road_and_its_truss_under_it() {
    let br = crate::models::from_json(&golden_gate())
        .and_then(|(t, seat)| Bridge::from_params(&t, &seat))
        .unwrap();
    let [t0, t1] = br.towers_x();
    for x in samples(t0, t1, 5.0) {
        let gap = br.cable(x).unwrap() - br.road(x);
        assert!(gap > 1.0, "the cable meets the road at {x}: {gap}");
        assert_eq!(br.truss_at(x), 0.0);
    }
    assert!((br.road(0.0) - br.truss - br.clearance).abs() < 1e-3);
}

#[test]
fn a_steel_bridge_needs_its_legs_and_struts_in_reach() {
    for (key, value) in [
        ("leg_m", serde_json::json!(30.0)),
        ("struts_m", serde_json::json!([60.0])),
        ("struts_m", serde_json::json!([300.0])),
        ("paint", serde_json::json!("plaid")),
        ("style", serde_json::json!("glass")),
    ] {
        let mut p = golden_gate();
        p.insert(key.into(), value);
        assert!(
            crate::models::from_json(&p)
                .and_then(|(t, seat)| Bridge::from_params(&t, &seat))
                .is_none(),
            "{key}"
        );
    }
    let mut p = golden_gate();
    p.remove("leg_m");
    assert!(
        crate::models::from_json(&p)
            .and_then(|(t, seat)| Bridge::from_params(&t, &seat))
            .is_none()
    );
}

/// The streets under the Manhattan approach and the length of bridge (m from its middle) each
/// takes at its full width, from the shipped historical roads and railways: Cherry Street,
/// Pearl Street with the Third Avenue elevated's two tracks, and Vandewater Street.
const STREETS_UNDER_THE_APPROACH: [(&str, [f32; 2]); 3] = [
    ("Cherry", [-575.1, -553.3]),
    ("Pearl", [-607.0, -587.3]),
    ("Vandewater", [-753.5, -742.1]),
];

/// The wide road under the bridge ran into a pier (Tony's report, 2026-12-23): the arches were
/// spaced evenly, whatever ran below them.
#[test]
fn brooklyns_approach_opens_over_the_streets_under_it() {
    let br = bridge();
    let m = suspension_bridge(&brooklyn(), Lod::Full).unwrap();
    let (end, near, street) = br.approach_runs()[0];
    let bays = br.approach_bays(end, near, street);
    // The bays run on from one another over the whole approach.
    assert_eq!(bays[0].sides[0], end);
    assert!((bays[bays.len() - 1].sides[1] - near).abs() < 0.01);
    assert!(
        bays.windows(2)
            .all(|w| (w[0].sides[1] - w[1].sides[0]).abs() < 0.01)
    );
    for (name, [lo, hi]) in STREETS_UNDER_THE_APPROACH {
        assert!(
            bays.iter()
                .filter_map(|b| b.open)
                .any(|o| { o.edges[0] + br.shift <= lo && hi <= o.edges[1] + br.shift }),
            "{name} Street runs into a pier"
        );
        // The fly follows the street through, under the arch and not through the masonry.
        for x in [lo, (lo + hi) * 0.5, hi] {
            for z in [-br.deck_w * 0.4, 0.0, br.deck_w * 0.4] {
                let low = Vec3::new(x, street.min(3.0), z);
                assert!(
                    !m.colliders.iter().any(|c| inside(c, low)),
                    "{name} Street is blocked at {low}"
                );
            }
        }
    }
    // The masonry between two openings is solid still.
    let pier = Vec3::new(-581.1, 5.0, 0.0);
    assert!(m.colliders.iter().any(|c| inside(c, pier)));
}

#[test]
fn a_street_opening_off_the_approaches_or_across_another_builds_nothing() {
    let with = |openings: Value| {
        let mut p = brooklyn();
        p.insert("street_openings_m".into(), openings);
        suspension_bridge(&p, Lod::Full).is_some()
    };
    assert!(with(serde_json::json!([])));
    assert!(with(serde_json::json!([[700.0, 12.0]])));
    // Over the river, past the street end, and two in one place.
    assert!(!with(serde_json::json!([[0.0, 12.0]])));
    assert!(!with(serde_json::json!([[-884.0, 12.0]])));
    assert!(!with(serde_json::json!([[-629.0, 22.0], [-620.0, 12.0]])));
}

/// Whether the fly lands on the promenade's boards at `x` (before the shift) and `z`.
fn boards_under_foot(m: &Model, br: &Bridge, x: f32, z: f32) -> bool {
    let on = Vec3::new(x + br.shift, br.promenade(x) - 0.05, z);
    m.colliders.iter().any(|c| inside(c, on))
}

/// The promenade stopped in mid-air short of the anchorages and at the towers, on nothing
/// (Tony's report, 2026-12-27).
#[test]
fn brooklyns_promenade_runs_from_street_to_street() {
    let br = bridge();
    let m = suspension_bridge(&brooklyn(), Lod::Full).unwrap();
    let [e0, e1] = br.ends_x();
    let [a0, a1] = br.anchors_x();
    // Full height over the spans, down on the road at both streets, and never a step.
    assert!((br.promenade(0.0) - br.road(0.0) - 5.5).abs() < 1e-3);
    assert!((br.promenade(a0) - br.road(a0) - 5.5).abs() < 1e-3);
    assert!((br.promenade(a1) - br.road(a1) - 5.5).abs() < 1e-3);
    for e in [e0, e1] {
        assert!((br.promenade(e) - br.road(e)).abs() < 0.3);
    }
    let mut x = e0;
    while x < e1 - 1.0 {
        let grade = br.promenade(x + 1.0) - br.promenade(x);
        assert!(grade.abs() < 0.1, "a grade of {grade} at {x}");
        // Boards underfoot all the way: down the middle, or either side of a tower's pier.
        let zs = if br.in_tower(x, 0.0) {
            let z = br.balcony_half() - 1.0;
            [-z, z]
        } else {
            [-2.0, 2.0]
        };
        for z in zs {
            assert!(boards_under_foot(&m, &br, x, z), "no boards at {x}, {z}");
        }
        x += 1.0;
    }
}

#[test]
fn brooklyns_promenade_stands_on_beams_and_clears_the_roadways() {
    let br = bridge();
    let m = suspension_bridge(&brooklyn(), Lod::Full).unwrap();
    // Steel stands under the boards at least every 10 m wherever they are off the road.
    let mut posts: Vec<f32> = m
        .meshes()
        .into_iter()
        .filter(|(c, _)| *c == STEEL)
        .flat_map(|(_, mesh)| {
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|a| a.as_float3())
                .unwrap()
                .to_vec()
        })
        .filter(|p| {
            let x = p[0] - br.shift;
            let under = br.promenade(x) - 0.5;
            p[2].abs() < 4.8 && (p[1] - under).abs() < 0.05
        })
        .map(|p| p[0] - br.shift)
        .collect();
    posts.sort_by(f32::total_cmp);
    let [a0, a1] = br.anchors_x();
    let mut x = a0 - 100.0;
    while x < a1 + 100.0 {
        assert!(
            br.in_tower(x, 5.0) || posts.iter().any(|p| (p - x).abs() <= 5.5),
            "nothing carries the promenade at {x}"
        );
        x += 1.0;
    }
    // A bus still passes under a balcony and through the arches.
    for t in br.towers_x() {
        for x in [t - 14.0, t, t + 14.0] {
            for z in [-9.0, 9.0] {
                let bus = Vec3::new(x + br.shift, br.road(x) + 3.0, z);
                assert!(!m.colliders.iter().any(|c| inside(c, bus)), "{bus}");
            }
        }
    }
}

#[test]
fn a_steel_bridge_has_no_promenade() {
    let p = golden_gate();
    let m = suspension_bridge(&p, Lod::Full).unwrap();
    assert!(!m.meshes().iter().any(|(c, _)| *c == promenade::BOARDS));
}

/// The fly was stopped in clear air between the two cables on one side of the deck (Tony's
/// report, 2026-12-27): one box spanned them both.
#[test]
fn the_fly_passes_between_two_cables_side_by_side() {
    let br = bridge();
    let m = suspension_bridge(&brooklyn(), Lod::Full).unwrap();
    // Where it was stopped, and level with the cables all along both side spans.
    let stopped = Vec3::new(-342.6, 45.46, -8.49);
    assert!(!m.colliders.iter().any(|c| c.hits(stopped, 0.1)));
    let [t0, t1] = br.towers_x();
    let [a0, a1] = br.anchors_x();
    for x in samples(a0 + 40.0, t0 - 10.0, 2.0)
        .into_iter()
        .chain(samples(t0 + 10.0, t1 - 10.0, 2.0))
        .chain(samples(t1 + 10.0, a1 - 40.0, 2.0))
    {
        let y = br.cable(x).unwrap();
        for side in [-1.0, 1.0] {
            let gap = Vec3::new(x + br.shift, y, side * 8.5);
            assert!(!m.colliders.iter().any(|c| c.hits(gap, 0.1)), "{gap}");
        }
        for z in &br.cables {
            let on = Vec3::new(x + br.shift, y, *z);
            assert!(m.colliders.iter().any(|c| inside(c, on)), "{on}");
        }
    }
}

/// The approaches were bare stone, each pier's level top a step up out of the road's slope.
#[test]
fn brooklyns_approaches_are_paved_and_have_no_steps() {
    let br = bridge();
    let [e0, e1] = br.ends_x();
    let [a0, a1] = br.anchors_x();
    let al = br.anchorage.x;
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = suspension_bridge(&brooklyn(), lod).unwrap();
        let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
        for (colour, mesh) in m.meshes() {
            let points = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|a| a.as_float3())
                .unwrap();
            for p in points {
                let x = p[0] - br.shift;
                if colour == ROAD {
                    (lo, hi) = (lo.min(x), hi.max(x));
                } else if !(a0 - al - 0.1..=a1 + al + 0.1).contains(&x)
                    && p[2].abs() > br.deck_w / 2.0 - 0.1
                {
                    assert!(
                        p[1] < br.road(x) + 0.01,
                        "{lod:?}: stone over the road at {x}"
                    );
                }
            }
        }
        assert!(
            (lo - e0).abs() < 0.1 && (hi - e1).abs() < 0.1,
            "{lod:?} {lo} {hi}"
        );
    }
}

/// The Golden Gate Bridge's stage `i`, and its measures.
fn golden_gate_stage(i: usize) -> (Map<String, Value>, Bridge) {
    let table = timefly_core::landmarks::table::shipped();
    let entry = table
        .entries
        .iter()
        .find(|e| e.id == "golden-gate-bridge")
        .expect("the Golden Gate Bridge entry");
    let p = entry.stages[i].json();
    let br = crate::models::from_json(&p)
        .and_then(|(t, seat)| Bridge::from_params(&t, &seat))
        .expect("the shipped parameters make a bridge");
    (p, br)
}

/// The points of the meshes of one colour.
fn points_of(m: &Model, colour: [u8; 3]) -> Vec<Vec3> {
    m.meshes()
        .iter()
        .filter(|(c, _)| *c == colour)
        .flat_map(|(_, mesh)| {
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|a| a.as_float3())
                .expect("positions")
                .iter()
                .map(|p| Vec3::from(*p))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Tony, 2026-12-27: the Golden Gate Bridge has a walkway along one side and a bicycle path along
/// the other. Both run from end to end, and round the outside of the towers' legs.
#[test]
fn a_path_runs_along_each_side_of_the_golden_gate_bridge() {
    let (p, br) = golden_gate_stage(1);
    let [kerb, edge] = br.path_edges().unwrap();
    let pass = br.pass().unwrap();
    let [e0, e1] = br.ends_x();
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = suspension_bridge(&p, lod).unwrap();
        let path = points_of(&m, side_paths::PATH);
        for side in [-1.0f32, 1.0] {
            let xs = path
                .iter()
                .filter(|q| q.z * side > 0.0)
                .map(|q| q.x - br.shift);
            let (lo, hi) = xs.fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)));
            assert!((lo - e0).abs() < 0.1 && (hi - e1).abs() < 0.1, "{lod:?}");
        }
        // No asphalt lies under them.
        let road = points_of(&m, ROAD);
        assert!(road.iter().all(|q| q.z.abs() <= kerb + 0.01), "{lod:?}");
    }
    let [a0, a1] = br.anchors_x();
    // The fly stands on a path all along it, and walks round each leg without meeting it.
    let m = suspension_bridge(&p, Lod::Full).unwrap();
    let stands = |x: f32, z: f32| {
        let q = Vec3::new(x + br.shift, br.path_top(x), z);
        let on = |up: f32| m.colliders.iter().any(|c| inside(c, q + Vec3::Y * up));
        // On the sloping approaches the deck's boxes carry it, in steps of a metre.
        let (under, over) = if (a0..=a1).contains(&x) {
            (0.1, 1.0)
        } else {
            (0.3, 1.2)
        };
        assert!(on(-under), "nothing to stand on at {q}");
        assert!(!on(over), "something in the way at {q}");
    };
    let legs: Vec<f32> = br.towers_x().to_vec();
    for side in [-1.0f32, 1.0] {
        for x in samples(e0 + 1.0, e1 - 1.0, 5.0) {
            if legs.iter().all(|t| (x - t).abs() > pass.near) {
                stands(x, side * (kerb + edge) / 2.0);
            }
        }
        for t in &legs {
            for along in [-1.0f32, 1.0] {
                stands(t + along * (pass.near + 1.0), side * (edge + 2.0));
            }
            for x in [-6.0, 0.0, 6.0] {
                stands(t + x, side * (pass.inner + 1.0));
            }
        }
    }
}

/// The suspenders hang outside the paths, and none comes down where a path turns out round a
/// tower.
#[test]
fn no_suspender_stands_in_a_path() {
    let (_, br) = golden_gate_stage(1);
    let [_, edge] = br.path_edges().unwrap();
    let pass = br.pass().unwrap();
    assert!(br.cables.iter().all(|z| z.abs() > edge));
    for x in br.suspender_xs() {
        for t in br.towers_x() {
            assert!((x - t).abs() > pass.far, "a suspender at {x}, tower {t}");
        }
    }
}

/// The railings between the paths and the traffic came in 2003; the outer ones were always there.
#[test]
fn the_golden_gate_paths_gain_a_railing_beside_the_traffic() {
    let rails = |stage: usize, inner: bool| {
        let (p, br) = golden_gate_stage(stage);
        let [kerb, edge] = br.path_edges().unwrap();
        let z = if inner { kerb } else { edge };
        points_of(
            &suspension_bridge(&p, Lod::Full).unwrap(),
            INTERNATIONAL_ORANGE,
        )
        .into_iter()
        .filter(|q| {
            let up = q.y - br.path_top(q.x - br.shift);
            q.x.abs() < 300.0 && (q.z.abs() - z).abs() < 0.2 && (1.2..1.5).contains(&up)
        })
        .count()
    };
    assert_eq!(rails(0, true), 0);
    assert!(rails(0, false) > 200 && rails(1, false) > 200 && rails(1, true) > 200);
}

/// The bicycle symbols lie on the west path alone.
#[test]
fn the_bicycle_path_is_the_west_one() {
    let (p, br) = golden_gate_stage(1);
    let [kerb, edge] = br.path_edges().unwrap();
    let paint = points_of(
        &suspension_bridge(&p, Lod::Full).unwrap(),
        side_paths::PAINT,
    );
    // The model's +x is north, so west is -z.
    assert!(paint.len() > 1000);
    assert!(paint.iter().all(|q| q.z < -kerb && q.z > -edge));
}

/// A masonry bridge, or a roadway as wide as the deck, has no room for the paths.
#[test]
fn paths_that_do_not_fit_make_no_bridge() {
    let (mut p, _) = golden_gate_stage(1);
    p["side_paths"]["roadway_m"] = 27.0.into();
    assert!(suspension_bridge(&p, Lod::Far).is_none());
    let mut p = brooklyn();
    p.insert(
        "side_paths".into(),
        serde_json::json!({"roadway_m": 15.0, "at_towers_m": 2.3}),
    );
    assert!(suspension_bridge(&p, Lod::Far).is_none());
}
