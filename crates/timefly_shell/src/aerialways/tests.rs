use super::*;

fn line(id: u32) -> Line {
    lines().find(|l| l.id == id).unwrap()
}

#[test]
fn sugarloaf_span_sags_but_raises_both_ends_over_a_ridge() {
    let l = line(29189293);
    let ridge = |p: DVec2| (75. - (p.x - 300.).abs()).max(0.) as f32;
    let model::Built {
        mesh, wires: wire, ..
    } = model::build(l, &[DVec2::ZERO, DVec2::X * 600.], ridge);
    assert!(mesh.count_vertices() > 100);
    assert!(wire[wire.len() / 2][0].y < wire[0][0].y - 10.);
    for pair in &wire {
        for p in pair {
            assert!(p.y >= ridge(p.xz().as_dvec2()) + 10.);
        }
    }
}

/// The fly stops at a tower, a platform and a roof, and flies on under the roof, beside the
/// tower and through the span between.
#[test]
fn towers_and_stations_are_solid_and_the_air_between_is_not() {
    // A line with a low and a high tower between its stations.
    static POINTS: [[u8; 9]; 4] = [
        [0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 20],
        [0, 0, 0, 0, 0, 0, 0, 0, 60],
        [0, 0, 0, 0, 0, 0, 0, 0, 0],
    ];
    let l = Line {
        points: &POINTS,
        ..line(22886820)
    };
    let start = DVec2::new(1_000., -2_000.);
    let points = [0., 50., 100., 150.].map(|x| start + DVec2::X * x);
    let built = model::build(l, &points, |_| 5.);
    let hit = |x: f64, y: f64, z: f64| {
        let p = DVec3::new(start.x + x, y, start.y + z);
        built.solids.iter().any(|o| o.holds(p, 0.25))
    };
    let top = f64::from(built.wires[0][0].y);
    for (tower, x) in [(1, 50.), (2, 100.)] {
        assert!(hit(x, 6., 0.), "the foot of tower {tower}");
        assert!(hit(x, 5. + 10., 0.), "the mast of tower {tower}");
        assert!(!hit(x, 5. + 10., 4.), "beside tower {tower}");
    }
    assert!(hit(0., top - 5.8, 0.), "the platform");
    assert!(hit(0., top + 1.3, 6.), "the roof");
    assert!(!hit(0., top - 2.5, 0.), "between them");
    assert!(!hit(75., 12., 0.), "the span");
    // The solids stand on the ground the works keep clear.
    let feet: Vec<_> = l.footprints(&points).collect();
    assert_eq!(feet.len(), 4);
    for o in &built.solids {
        assert!(
            feet.iter().any(|f| {
                let d = o.xz() - f.centre;
                d.dot(f.axis).abs() <= f.half.x && d.dot(f.axis.perp()).abs() <= f.half.y
            }),
            "{o:?} stands off its footprint"
        );
    }
}

/// A cabin is solid from its roof to its floor, and slim above.
#[test]
fn a_cabins_body_is_its_hanger_and_its_box() {
    let mut boxes = Vec::new();
    for id in [22886820, 1383308360] {
        let l = line(id);
        boxes.clear();
        model::cabin_body(&model::cabin(l)).publish(
            default(),
            GlobalTransform::IDENTITY,
            0.,
            &mut boxes,
        );
        let [hanger, body] = boxes[..] else {
            panic!("{boxes:?}")
        };
        assert!(hanger.extent_m() < body.extent_m());
        assert!(
            hanger.top_m() > 0. && (-1.9..-1.7).contains(&body.top_m()),
            "{body:?}"
        );
    }
}

#[test]
fn trams_reverse_in_pairs_and_gondolas_turn_without_jumping() {
    let wires = vec![
        [Vec3::new(-3., 0., 0.), Vec3::new(3., 0., 0.)],
        [Vec3::new(-3., 60., 80.), Vec3::new(3., 60., 80.)],
    ];
    let mut l = line(22886820);
    l.id = 0;
    l.speed = 5.;
    let cars = Run::cars(wires.clone(), l);
    assert_eq!(cars.len(), 2);
    for (t, z) in [(0., 0.), (16., 40.), (32., 80.), (48., 40.), (64., 0.)] {
        let a = cars[0].pose(t);
        let b = cars[1].pose(t);
        assert!((a.translation.z - z).abs() < 0.01);
        assert!((b.translation.z - (80. - z)).abs() < 0.01);
        assert_eq!(a.translation.x, -3.);
        assert_eq!(b.translation.x, 3.);
        assert_eq!(a.rotation * Vec3::Y, Vec3::Y);
    }
    l.tram = false;
    let cars = Run::cars(wires, l);
    let mut prev = cars[0].pose(0.).translation;
    let mut returned = false;
    for i in 1..=500 {
        let p = cars[0].pose(i as f64 * 0.1).translation;
        assert!(p.distance(prev) <= 0.501);
        returned |= p.x > 2.99 && p.z < 20.;
        prev = p;
    }
    assert!(returned);
}

/// Rio in a headless app: the Sugarloaf line is built near the fly, kept across small moves,
/// and taken down when the fly leaves or the region predates the ropeways.
#[test]
fn sync_builds_lines_near_the_fly_and_takes_them_down() {
    use crate::fly_camera::FlyState;
    use crate::terrain::tests::scene::{enter, region, scene_app};
    let sugarloaf = line(29189293);
    let degrees = |b: &[u8]| f64::from(i32::from_le_bytes(b.try_into().unwrap())) * 1e-7;
    let (lat, lon) = (
        degrees(&sugarloaf.points[0][..4]),
        degrees(&sugarloaf.points[0][4..8]),
    );
    let grid = region(lat, lon, 2026, |_, _| 20.);
    let mut app = scene_app(&grid);
    app.init_asset::<StandardMaterial>()
        .add_systems(Update, (sync, move_cabins).chain());
    app.update();
    let roots = |app: &mut App| {
        app.world_mut()
            .query_filtered::<Entity, With<ScatterAnchor>>()
            .iter(app.world())
            .collect::<Vec<_>>()
    };
    let cabins = |app: &mut App| app.world_mut().query::<&Cabin>().iter(app.world()).count();
    // No fly, no lines.
    assert!(roots(&mut app).is_empty());
    let start =
        timefly_core::transport::local(&grid.spec.frame().basis(), &sugarloaf.points[0]).unwrap();
    app.init_resource::<FlyState>();
    let fly_to = |app: &mut App, x: f64, z: f64| {
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(x, 300., z);
        app.update();
    };
    fly_to(&mut app, start.x, start.y);
    let built = roots(&mut app);
    assert!(!built.is_empty());
    assert!(cabins(&mut app) >= 2, "the line's cabins ride with it");
    let world = app.world_mut();
    let solid = world
        .query::<(&Cabin, &crate::scene::obstacles::mobile::Body)>()
        .iter(world)
        .count();
    assert_eq!(solid, cabins(&mut app), "every cabin is solid");
    let near = |&e: &Entity| app.world().get::<SurveyObstacles>(e).unwrap().near(start);
    assert!(
        built.iter().any(near),
        "the station the line starts at is solid"
    );
    // A short move keeps the lines as they are; a longer one keeps the ones still near.
    fly_to(&mut app, start.x + 100., start.y);
    assert_eq!(roots(&mut app), built);
    fly_to(&mut app, start.x + 500., start.y);
    assert!(roots(&mut app).contains(&built[0]));
    // Far from every line, nothing is drawn.
    fly_to(&mut app, start.x + 60_000., start.y);
    assert!(roots(&mut app).is_empty());
    // Back near the line, then into the same place before the first ropeway: taken down.
    fly_to(&mut app, start.x, start.y);
    assert!(!roots(&mut app).is_empty());
    let old = region(lat, lon, 1800, |_, _| 20.);
    enter(&mut app, &old);
    app.update();
    assert!(roots(&mut app).is_empty());
}
