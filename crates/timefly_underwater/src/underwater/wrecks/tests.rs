use super::*;
use crate::application::dive::WaterHere;
use timefly_core::landmarks::wrecks::shipped;

fn states() -> impl Iterator<Item = (&'static Wreck, State)> {
    shipped()
        .iter()
        .flat_map(|w| w.stages.iter().map(move |s| (w, s.state)))
}

/// All of a wreck, built at once.
fn whole(wreck: &'static Wreck, state: State, years: f32) -> Made {
    let mut made = Made::default();
    std::thread::scope(|threads| {
        let jobs = jobs(wreck, state, years);
        let running: Vec<_> = jobs.into_iter().map(|job| threads.spawn(job)).collect();
        for job in running {
            let more = job.join().unwrap();
            made.parts.extend(more.parts);
            made.solid.extend(more.solid);
        }
    });
    made
}

fn corners(made: &Made) -> usize {
    made.parts.iter().map(|p| p.mesh.count_vertices()).sum()
}

fn spread(made: &Made) -> [Vec3; 2] {
    let points = made.parts.iter().flat_map(|part| {
        let points = part.mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let points = points.as_float3().unwrap();
        let each = part.at.iter();
        each.flat_map(move |at| points.iter().map(|p| at.transform_point(Vec3::from(*p))))
    });
    points.fold([Vec3::INFINITY, Vec3::NEG_INFINITY], |[lo, hi], p| {
        [lo.min(p), hi.max(p)]
    })
}

#[test]
fn every_wreck_has_a_model_of_its_size_that_lies_on_the_bed_in_the_nymphs_reach() {
    use timefly_core::flight::dive::MAX_DEPTH_M;
    let mut heavy = Vec::new();
    for (wreck, state) in states() {
        let name = &wreck.name;
        let settled = whole(wreck, state, 60.0);
        let [lo, hi] = spread(&settled);
        let long = (hi.x - lo.x) as f64;
        println!(
            "{name} {state:?}: {lo} to {hi}, {} plates, {} corners",
            settled.solid.len(),
            corners(&settled)
        );
        assert!(long > 0.6 * wreck.length_m, "{name}: {long} m long");
        assert!(long < 1.4 * wreck.length_m + 12.0, "{name}: {long} m long");
        assert!(hi.y > 0.5, "{name} is under the bed");
        let top_m = wreck
            .bed_m(wreck.length_m / 2.0)
            .max(wreck.bed_m(-wreck.length_m / 2.0));
        assert!(-top_m < MAX_DEPTH_M + 2.0, "{name} lies too deep");
        // Ocean Atlas bears the surface itself.
        let least_m = if wreck.ship.is_art() { 0.4 } else { 1.0 };
        assert!(
            f64::from(hi.y) - wreck.depth_m < -least_m,
            "{name} breaks the surface: {hi}"
        );
        let corners = corners(&settled);
        if corners >= 420_000 {
            heavy.push(format!("{name}: {corners} corners"));
        }
        for mesh in settled.parts.iter().map(|p| &p.mesh) {
            for a in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
                let v = mesh.attribute(a).unwrap().as_float3().unwrap();
                assert!(v.iter().flatten().all(|x| x.is_finite()), "{name}");
            }
        }
    }
    assert!(heavy.is_empty(), "{heavy:?}");
}

/// The bodies of the jars among a ship's solid parts: what hangs together, is no bigger than one and
/// is turned finely enough to be one. Each is the box round it and its triangles.
fn jars(h: &Hulk) -> Vec<([Vec3; 2], Vec<[Vec3; 3]>)> {
    let corner = |p: Vec3| (p * 5_000.0).round().as_ivec3();
    let mut found: HashMap<IVec3, usize> = HashMap::new();
    let mut lead: Vec<usize> = Vec::new();
    fn root(lead: &[usize], mut k: usize) -> usize {
        while lead[k] != k {
            k = lead[k];
        }
        k
    }
    for (k, t) in h.solid_parts().iter().enumerate() {
        lead.push(k);
        for p in t {
            let near = *found.entry(corner(*p)).or_insert(k);
            let (a, b) = (root(&lead, near), root(&lead, k));
            lead[a.max(b)] = a.min(b);
        }
    }
    let mut bodies: HashMap<usize, Vec<[Vec3; 3]>> = HashMap::new();
    for (k, t) in h.solid_parts().iter().enumerate() {
        bodies.entry(root(&lead, k)).or_default().push(*t);
    }
    bodies
        .into_values()
        .filter(|body| body.len() > 120)
        .map(|body| {
            let round = body.iter().map(|t| bounds(*t));
            let round = round.reduce(|[a, b], [c, d]| [a.min(c), b.max(d)]);
            (round.unwrap(), body)
        })
        .filter(|([lo, hi], _)| lo.distance(*hi) < 2.5)
        .collect()
}

/// Whether the line from `a` to `b` goes through the triangle.
fn pierces([a, b]: [Vec3; 2], [p, q, r]: [Vec3; 3]) -> bool {
    let side = |x: Vec3, y: Vec3, z: Vec3, w: Vec3| (y - x).cross(z - x).dot(w - x);
    let (from, to) = (side(p, q, r, a), side(p, q, r, b));
    let round = [side(a, b, p, q), side(a, b, q, r), side(a, b, r, p)];
    from * to < 0.0 && (round.iter().all(|s| *s > 0.0) || round.iter().all(|s| *s < 0.0))
}

#[test]
fn no_jar_passes_through_another() {
    for (h, least) in [
        (timber::uluburun(State::Broken), 50),
        (timber::uluburun(State::Mound), 50),
        (timber::antikythera(State::Broken), 100),
        (timber::antikythera(State::Mound), 100),
    ] {
        let jars = jars(&h);
        println!("{} jars", jars.len());
        assert!(jars.len() > least, "only {} jars", jars.len());
        for (k, (round, jar)) in jars.iter().enumerate() {
            for (other_round, other) in &jars[..k] {
                let apart = |[lo, hi]: [Vec3; 2], [from, to]: [Vec3; 2]| {
                    lo.cmpgt(to).any() || hi.cmplt(from).any()
                };
                if apart(*round, *other_round) {
                    continue;
                }
                for (one, two) in [(jar, other), (other, jar)] {
                    let edges = one
                        .iter()
                        .flat_map(|[a, b, c]| [[*a, *b], [*b, *c], [*c, *a]]);
                    for edge in edges {
                        let through = two.iter().any(|t| pierces(edge, *t));
                        assert!(!through, "two jars cross at {}", edge[0]);
                    }
                }
            }
        }
    }
}

#[test]
fn things_grow_on_a_wreck_as_the_years_pass() {
    assert!(Sea::CORAL.after(1.0).stands < 1.0);
    assert!(Sea::CORAL.after(80.0).stands > 6.5);
    let yongala = shipped().iter().find(|w| w.ship == Ship::Yongala).unwrap();
    let corners = |years| corners(&settle(yongala, State::Whole, years));
    assert!(corners(110.0) > corners(0.0));
}

#[test]
fn a_hull_stops_the_nymph_from_either_side_and_its_hatches_let_it_in() {
    use bevy::math::DVec2;
    use timefly_core::flight::dive::{Column, NYMPH_RADIUS_M, Swim, swim};
    let thistlegorm = shipped()
        .iter()
        .find(|w| w.ship == Ship::Thistlegorm)
        .unwrap();
    let settled = settle(thistlegorm, State::Broken, 80.0);
    let there = SunkenWreck {
        ship: Ship::Thistlegorm,
        spec: RegionSpec::new(
            thistlegorm.direction(),
            timefly_core::deep_time::YearsBp(0.0),
            1,
        ),
        at: DVec3::new(1_000.0, -30.0, -2_000.0),
        plates: Plates::new(settled.solid),
    };
    let sea = |_: DVec2| {
        Some(Column {
            bed_m: -30.0,
            level_m: 0.0,
        })
    };
    let swum = |from: DVec3, way: DVec3, seconds: usize| {
        let (mut at, mut motion) = (there.at + from, Swim::default());
        for _ in 0..seconds * 30 {
            let near: Vec<_> = there.obstacles(at, 3.0).collect();
            (at, motion) = swim(at, motion, way * 2.0, DVec2::ZERO, 1.0 / 30.0, sea, &near);
        }
        at - there.at
    };
    // In from the side, amidships, and out from the hold.
    let outside = swum(DVec3::new(30.0, 5.0, 16.0), DVec3::NEG_Z, 10);
    assert!(outside.z > 8.0, "stopped by the plating: {outside}");
    let inside = swum(DVec3::new(35.0, 7.5, 0.0), DVec3::Z, 10);
    assert!(inside.z < 8.9 && inside.z > 3.0, "kept in: {inside}");
    // Down through the open hatch of the second hold.
    let down = swum(DVec3::new(25.6, 14.0, 1.0), DVec3::NEG_Y, 5);
    assert!(down.y < 7.0, "in through the hatch: {down}");
    let near: Vec<_> = there.obstacles(there.at + down, 3.0).collect();
    assert!(
        near.iter()
            .all(|o| !o.holds(there.at + down, 0.9 * NYMPH_RADIUS_M))
    );
}

/// The Cedar Pride is laid under the nymph that dives to her, and taken up when it leaves.
#[test]
fn a_wreck_is_on_the_bed_while_the_nymph_is_under_the_water_near_it() {
    use crate::application::flight::FlyState;
    use crate::underwater::scene_tests::region;
    use bevy::ecs::system::RunSystemOnce;
    use timefly_core::flight::dive::{Column, Dive, Water};
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<SubmergedMaterial>()
        .insert_resource(DrawnRegion {
            grid: region(29.43087, 34.97292, 2026, |_, _| -25.0),
            camera: Entity::PLACEHOLDER,
            settings: timefly_core::terrain::LodSettings::region(),
            holds_cloud: false,
        })
        .add_systems(Update, lay_wrecks);
    let mut laid = |dive: Dive, x: f64| {
        let column = Column {
            bed_m: -25.0,
            level_m: 0.0,
        };
        app.insert_resource(DiveState {
            dive,
            water: Some(WaterHere::new(column, Water::Sea, -10.0)),
            ..default()
        });
        app.insert_resource(FlyState {
            pos_m: DVec3::new(x, -10.0, 0.0),
            ..default()
        });
        for _ in 0..2_000 {
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(2));
            let count = |wrecks: Query<&SunkenWreck>| wrecks.iter().count();
            let count = app.world_mut().run_system_once(count).unwrap();
            if (count > 0) == (x < 1_000.0 && dive != Dive::default()) {
                return count;
            }
        }
        panic!("nothing changed");
    };
    assert_eq!(laid(Dive::default(), 0.0), 0);
    assert_eq!(laid(Dive::Under { held_s: 0.0 }, 0.0), 1);
    assert_eq!(laid(Dive::Under { held_s: 0.0 }, 5_000.0), 0);
    assert_eq!(laid(Dive::Under { held_s: 0.0 }, 20.0), 1);
    assert_eq!(laid(Dive::default(), 20.0), 0);
}
