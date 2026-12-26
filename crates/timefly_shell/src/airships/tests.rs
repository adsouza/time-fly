use super::model::{Outline, airship, solid_stretches};
use super::*;
use bevy::mesh::VertexAttributeValues;

fn attribute(mesh: &Mesh, id: bevy::mesh::MeshVertexAttribute) -> Vec<Vec3> {
    mesh.attribute(id)
        .and_then(VertexAttributeValues::as_float3)
        .unwrap()
        .iter()
        .map(|&p| Vec3::from(p))
        .collect()
}

#[test]
fn a_model_has_its_frames_size_and_faces_out() {
    for class in AirshipClass::all() {
        let frame = class.frame();
        let (length, radius) = (frame.length as f32, frame.diameter as f32 / 2.);
        let (mesh, _) = airship(frame, Some([200, 30, 30]));
        let positions = attribute(&mesh, Mesh::ATTRIBUTE_POSITION);
        let normals = attribute(&mesh, Mesh::ATTRIBUTE_NORMAL);
        assert_eq!(positions.len(), normals.len());
        assert!(positions.len() < 40_000, "{class:?}: {}", positions.len());
        assert!(positions.iter().all(|p| p.is_finite()), "{class:?}");
        assert!(normals.iter().all(|n| (n.length() - 1.).abs() < 1e-3));
        let (nose, tail) = positions
            .iter()
            .fold((f32::MIN, f32::MAX), |(a, b), p| (a.max(p.x), b.min(p.x)));
        assert!((nose - length / 2.).abs() < 0.01, "{class:?} nose {nose}");
        // A tail engine or rudder may stand out behind.
        assert!(
            (-length / 2. - 4.5..=-length / 2. + 0.01).contains(&tail),
            "{class:?} tail {tail}"
        );
        // Fins, cars and gondolas stay close about the hull.
        let across = positions.iter().map(|p| p.yz().length()).fold(0., f32::max);
        assert!(
            (radius..radius * 1.3 + 5.).contains(&across),
            "{class:?} {across} for {radius}"
        );
        // The hull's own faces, the first in the mesh, look away from its axis, and wind the
        // way they look.
        for (tri, n) in positions.chunks(3).zip(normals.chunks(3)).take(48 * 24 * 2) {
            let face = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
            let middle = (tri[0] + tri[1] + tri[2]) / 3.;
            if face.length() > 1e-4 {
                assert!(face.dot(n[0]) > 0., "{class:?} at {middle} winds inwards");
            }
            assert!(n[0].yz().dot(middle.yz()) >= 0., "{class:?} at {middle}");
        }
    }
}

#[test]
fn each_drive_has_its_propellers_clear_of_the_hull() {
    for class in AirshipClass::all() {
        let frame = class.frame();
        let (_, hubs) = airship(frame, None);
        let count = match frame.drive {
            Drive::Keel => 1,
            Drive::Brackets => 4,
            Drive::Cars => 5,
            Drive::Gondola => 2,
            Drive::HullAndTail => 3,
            Drive::Rows => 12,
        };
        assert_eq!(hubs.len(), count, "{class:?}");
        let outline = Outline::of(frame);
        for hub in hubs {
            let t = 0.5 - hub.at.x / frame.length as f32;
            if !(0. ..1.).contains(&t) {
                continue;
            }
            let clear = hub.at.yz().length() - outline.radius(t);
            assert!(
                clear > hub.radius * 0.9,
                "{class:?} {hub:?}: {clear} m clear"
            );
        }
    }
}

#[test]
fn what_the_fly_hits_fills_the_hull_and_stays_in_it() {
    for class in AirshipClass::all() {
        let frame = class.frame();
        let outline = Outline::of(frame);
        let stretches = solid_stretches(frame);
        let long: f32 = stretches.iter().map(|(_, b)| 2. * b[0].x).sum();
        assert!((long - frame.length as f32).abs() < 0.01, "{class:?}");
        for (at, boxes) in stretches {
            let ends = [-1., 1.].map(|s| {
                let t = 0.5 - (at.x + s * boxes[0].x) / frame.length as f32;
                outline.radius(t.clamp(0., 1.))
            });
            let least = ends[0].min(ends[1]);
            for b in &boxes {
                assert!(b.yz().length() <= least.max(0.3) + 0.01, "{class:?} {b}");
            }
            let tallest = boxes.iter().map(|b| b.y).fold(0., f32::max);
            assert!(tallest >= 0.9 * least, "{class:?}");
        }
    }
}

#[test]
fn bigger_airships_drone_lower_and_electric_ones_only_hum() {
    let voice = |c: AirshipClass| engine_voice(c.frame());
    assert!(voice(AirshipClass::Lz127).rate < voice(AirshipClass::Gz20).rate);
    assert!(voice(AirshipClass::Pathfinder1).level_db < voice(AirshipClass::Gz20).level_db);
}

/// Over Lake Constance in 1929: Graf Zeppelin aloft with its engines and hull to hit, gone when
/// the fly is far off, back again near it, and gone with the region.
#[test]
fn sync_draws_an_airship_near_the_fly_and_drops_it_on_leaving() {
    use crate::fly_camera::FlyState;
    use crate::terrain::tests::scene::{region, scene_app};
    let grid = region(47.65, 9.48, 1929, |_, _| 400.);
    let mut app = scene_app(&grid);
    app.init_resource::<FlyState>().add_systems(Update, sync);
    let round = airships::rounds(&grid.spec).remove(0);
    let pose = round.pose(app.world().resource::<Time<Virtual>>().elapsed_secs_f64());
    let height = round.height_m(|_| 400.);
    let ships = |app: &mut App| {
        app.world_mut()
            .query_filtered::<(&ScatterAnchor, &Children), With<Spottable>>()
            .iter(app.world())
            .map(|(a, c)| (a.local_m, c.len()))
            .collect::<Vec<_>>()
    };
    let fly_to = |app: &mut App, away: f64| {
        app.world_mut().resource_mut::<FlyState>().pos_m = pose.position(height) + DVec3::X * away;
        for _ in 0..3 {
            app.update();
        }
        ships(app)
    };
    let near = fly_to(&mut app, 200.);
    assert_eq!(near.len(), 1);
    let (at, parts) = near[0];
    assert!(at.distance(pose.position(height)) < 200., "{at}");
    let frame = AirshipClass::Lz127.frame();
    assert_eq!(parts, 5 + solid_stretches(frame).len());
    assert_eq!(fly_to(&mut app, DRAWN_MAX_M + 1e3), []);
    assert_eq!(fly_to(&mut app, 200.).len(), 1);
    app.world_mut()
        .remove_resource::<crate::region::ActiveRegion>();
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(ships(&mut app), []);
}
