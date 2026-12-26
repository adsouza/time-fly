use super::model::{Shape, balloon, flame, looks, solids};
use super::*;
use bevy::mesh::{MeshVertexAttribute, VertexAttributeValues};

fn attribute(mesh: &Mesh, id: MeshVertexAttribute) -> Vec<Vec3> {
    mesh.attribute(id)
        .and_then(VertexAttributeValues::as_float3)
        .unwrap()
        .iter()
        .map(|&p| Vec3::from(p))
        .collect()
}

#[test]
fn an_envelope_has_its_size_and_faces_out_and_the_basket_hangs_below() {
    for class in BalloonClass::ALL {
        let shape = Shape::of(class);
        assert!((16.0..45.).contains(&shape.height()), "{}", shape.height());
        for look in 0..looks(class).len() {
            let mesh = balloon(class, look);
            let positions = attribute(&mesh, Mesh::ATTRIBUTE_POSITION);
            let normals = attribute(&mesh, Mesh::ATTRIBUTE_NORMAL);
            assert!(positions.len() < 11_000, "{}", positions.len());
            assert!(positions.iter().chain(&normals).all(|p| p.is_finite()));
            let wide = positions.iter().map(|p| p.xz().length()).fold(0., f32::max);
            let net = if class.is_gas() { 0.02 } else { 0. } * shape.radius;
            assert!(
                (-0.01..net + 0.01).contains(&(wide - shape.radius)),
                "{wide}"
            );
            // A gas balloon's trail rope hangs on below its basket.
            let hung = positions.iter().map(|p| p.y);
            let low = hung
                .filter(|y| !class.is_gas() || *y > shape.floor_y() - 1.)
                .fold(f32::MAX, f32::min);
            assert!((low - shape.floor_y()).abs() < 0.02, "{low}");
            // The cloth comes first in the mesh.
            let cloth = positions.chunks(3).zip(normals.chunks(3)).take(48 * 18 * 2);
            for (tri, n) in cloth {
                let face = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
                if face.length() > 1e-4 {
                    assert!(face.dot(n[0]) > 0., "{class:?} at {} winds in", tri[0]);
                }
                assert!(n[0].xz().dot(tri[0].xz()) >= -1e-3);
            }
        }
    }
}

#[test]
fn a_flame_rises_from_the_burner_into_the_mouth() {
    for class in [BalloonClass::Sport, BalloonClass::Ride] {
        let shape = Shape::of(class);
        let ys = attribute(&flame(class), Mesh::ATTRIBUTE_POSITION);
        let (low, high) = ys
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.y), b.max(p.y)));
        assert!(
            low > shape.floor_y() + 1.5 && low >= shape.burner_y(),
            "{low}"
        );
        assert!(high > shape.burner_y() + 2. && high < 0., "{high}");
    }
}

#[test]
fn what_the_fly_hits_fills_the_envelope_and_the_basket() {
    for class in BalloonClass::ALL {
        let r = Shape::of(class).radius;
        let (envelope, (at, half)) = solids(class);
        for b in &envelope {
            assert!(b.xz().length() <= r * 0.99, "{b}");
        }
        let widest = envelope.iter().map(|b| b.x).fold(0., f32::max);
        assert!(widest > 0.9 * r);
        assert!((at.y - half.y - Shape::of(class).floor_y()).abs() < 1e-3);
    }
}

/// Over Cappadocia today: a sky full of balloons with some burners lit, none of them drawn from
/// far off, and all gone with the region.
#[test]
fn sync_draws_the_balloons_near_the_fly_and_drops_them_on_leaving() {
    use crate::fly_camera::FlyState;
    use crate::terrain::tests::scene::{region, scene_app};
    let grid = region(38.655, 34.845, 2026, |_, _| 1_100.);
    let mut app = scene_app(&grid);
    app.init_resource::<FlyState>().add_systems(Update, sync);
    let fleet = balloons(&grid.spec);
    let count = |app: &mut App| {
        app.world_mut()
            .query_filtered::<&ScatterAnchor, With<Spottable>>()
            .iter(app.world())
            .inspect(|a| assert!((1_140.0..1_700.).contains(&a.local_m.y), "{}", a.local_m))
            .count()
    };
    let fly_to = |app: &mut App, at: DVec3| {
        app.world_mut().resource_mut::<FlyState>().pos_m = at;
        for _ in 0..3 {
            app.update();
        }
        count(app)
    };
    let here = fleet[0].position(0., 1_100.);
    assert_eq!(fly_to(&mut app, here), fleet.len());
    let flames = app
        .world_mut()
        .query_filtered::<&Visibility, With<Flame>>()
        .iter(app.world())
        .filter(|v| **v != Visibility::Hidden)
        .count();
    assert!((1..fleet.len() / 2).contains(&flames), "{flames} lit");
    assert_eq!(fly_to(&mut app, here + DVec3::X * 30_000.), 0);
    assert_eq!(fly_to(&mut app, here), fleet.len());
    app.world_mut()
        .remove_resource::<crate::region::ActiveRegion>();
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(count(&mut app), 0);
}

/// Over Vincennes in 1900 the races' balloons are up, and none has a flame.
#[test]
fn gas_balloons_carry_no_flame() {
    use crate::fly_camera::FlyState;
    use crate::terrain::tests::scene::{region, scene_app};
    let grid = region(48.83, 2.415, 1900, |_, _| 50.);
    let mut app = scene_app(&grid);
    app.init_resource::<FlyState>().add_systems(Update, sync);
    let mut fleet = balloons(&grid.spec);
    // Those over Saint-Cloud are too far off to draw.
    fleet.retain(|b| b.site.id == "vincennes");
    app.world_mut().resource_mut::<FlyState>().pos_m = fleet[0].position(0., 50.);
    for _ in 0..3 {
        app.update();
    }
    let world = app.world_mut();
    let mut drawn = world.query_filtered::<(), With<Spottable>>();
    assert_eq!(drawn.iter(world).count(), fleet.len());
    let mut flames = world.query_filtered::<(), With<Flame>>();
    assert_eq!(flames.iter(world).count(), 0);
}
