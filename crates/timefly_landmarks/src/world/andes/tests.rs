use super::*;
use crate::models::{Lod, build};

fn model(site: &str, phase: &str) -> Model {
    let json =
        format!(r#"{{"model":"world_site","params":{{"site":"{site}","phase":"{phase}"}}}}"#);
    let params = serde_json::from_str(&json).unwrap();
    build(&params, &Default::default(), Lod::Full).unwrap()
}

/// The first point, a third of a metre apart from `a` to `b`, that lies in something solid.
fn stopped(m: &Model, a: Vec3, b: Vec3) -> Option<Vec3> {
    let n = (3. * (b - a).length()).ceil() as usize;
    (0..=n).map(|i| a.lerp(b, i as f32 / n as f32)).find(|p| {
        m.colliders.iter().any(|c| {
            let d = *p - c.centre;
            let flat = Vec2::from_angle(c.yaw).rotate(d.xz());
            flat.x.abs() <= c.half.x && d.y.abs() <= c.half.y && flat.y.abs() <= c.half.z
        })
    })
}

#[test]
fn a_fly_gets_into_the_gallery_the_tomb_and_the_fort() {
    for (site, phase, path) in [
        // From the round court down the passage, to the foot of the Lanzón.
        (
            "chavin-de-huantar",
            "now",
            vec![[-50., 4., -39.], [-81., 3.4, -39.], [-82., 5.8, -37.4]],
        ),
        // Down the shaft, through the door and between the pillars of the painted chamber.
        (
            "tierradentro-segovia",
            "park",
            vec![
                [-9., 9., 0.],
                [-9., 2., 0.],
                [-4., 2., 0.],
                [-4., 2., 1.6],
                [4., 2., 1.6],
            ],
        ),
        // Through a gate in the outer wall.
        (
            "chankillo-fort",
            "whole",
            vec![[125., 1.4, -11.5], [105., 1.4, -11.5]],
        ),
        // Into a round house at Gran Pajatén's edge, over its wall.
        ("gran-pajaten", "now", vec![[4., 20., 8.], [4., 11., 8.]]),
    ] {
        let m = model(site, phase);
        for leg in path.windows(2) {
            let [a, b] = [leg[0], leg[1]].map(Vec3::from_array);
            assert_eq!(stopped(&m, a, b), None, "{site} from {a} to {b}");
        }
    }
}

#[test]
fn the_tower_tops_run_nearer_level_than_their_ridge() {
    let m = model("chankillo-thirteen-towers", "whole");
    let top = |x: f32| {
        m.colliders
            .iter()
            .filter(|c| (c.centre.x - x).abs() < 5.)
            .map(|c| c.centre.y + c.half.y)
            .fold(0., f32::max)
    };
    let (north, south) = (top(97.2), top(-97.2));
    assert!(south > north, "the ridge climbs to the south");
    assert!(south - north < 32., "from {north} to {south}");
}

#[test]
fn the_landslide_shuts_the_lanzons_gallery() {
    let (a, b) = (Vec3::new(-50., 4., -39.), Vec3::new(-81., 3.4, -39.));
    assert!(stopped(&model("chavin-de-huantar", "buried"), a, b).is_some());
}
