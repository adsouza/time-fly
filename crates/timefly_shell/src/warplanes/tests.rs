use super::*;
use crate::fly_camera::FlyState;
use crate::terrain::tests::scene::{region, scene_app};

const PAINT: [[u8; 3]; 3] = [[200, 200, 200], [40, 60, 120], [60, 60, 60]];

#[test]
fn every_class_is_one_light_mesh_with_blades_if_it_has_no_jets() {
    let mut meshes = Assets::<Mesh>::default();
    let mut materials = Assets::<StandardMaterial>::default();
    for class in Warplane::all() {
        let m = model(class, PAINT, &mut meshes, &mut materials);
        let vertices = meshes.get(&m.mesh).unwrap().count_vertices();
        assert!((300..30_000).contains(&vertices), "{class:?}: {vertices}");
        let jet = class.frame().power == Power::Jet;
        assert_eq!(m.blades.is_empty(), jet, "{class:?}");
    }
}

#[test]
fn helicopters_beat_lower_than_aeroplanes_and_jets_carry_furthest() {
    let voice = engine_voice;
    assert!(voice(Warplane::Huey).rate < voice(Warplane::Skyraider).rate);
    assert!(voice(Warplane::Falcon).reach_m() > voice(Warplane::Skyraider).reach_m());
}

/// Over Pensacola in 1974: six Blue Angels, one of them heard, gone when the fly is far off, back
/// again near them, and gone with the region.
#[test]
fn sync_draws_a_formation_near_the_fly_and_drops_it_on_leaving() {
    let grid = region(30.35, -87.3, 1974, |_, _| 10.);
    let mut app = scene_app(&grid);
    app.init_resource::<FlyState>().add_systems(Update, sync);
    let team = warplanes::circuits(&grid.spec)
        .into_iter()
        .find(|c| c.sortie.id == "blue-angels")
        .unwrap();
    let pose = team.pose(app.world().resource::<Time<Virtual>>().elapsed_secs_f64());
    let height = team.height_m(|_| 10.);
    let drawn = |app: &mut App| {
        app.world_mut()
            .query_filtered::<(&ScatterAnchor, Has<SoundLoop>), With<Spottable>>()
            .iter(app.world())
            .map(|(a, heard)| (a.local_m, heard))
            .collect::<Vec<_>>()
    };
    let fly_to = |app: &mut App, away: f64| {
        app.world_mut().resource_mut::<FlyState>().pos_m =
            pose.position(height, DVec3::ZERO) + DVec3::X * away;
        for _ in 0..3 {
            app.update();
        }
        drawn(app)
    };
    let near = fly_to(&mut app, 200.);
    assert_eq!(near.len(), 6);
    assert_eq!(near.iter().filter(|(_, heard)| *heard).count(), 1);
    for (at, _) in &near {
        let from = at.distance(pose.position(height, DVec3::ZERO));
        assert!(from < 400., "{at}");
    }
    let beyond = drawn_within_m(Warplane::Skyhawk) + 1e3;
    assert_eq!(fly_to(&mut app, beyond).len(), 0);
    assert_eq!(fly_to(&mut app, 200.).len(), 6);
    app.world_mut()
        .remove_resource::<crate::region::ActiveRegion>();
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(drawn(&mut app).len(), 0);
}
