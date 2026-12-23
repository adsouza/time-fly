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
fn a_fly_gets_through_doors_windows_and_arches() {
    for (site, phase, path) in [
        // In by the porch, across the court, into the chapel and up under the dome.
        (
            "hospicio-cabanas",
            "fire",
            vec![[-90., 2.5, 0.], [-23.5, 2.5, 0.], [-23.5, 27., 0.]],
        ),
        // From the garden through the great window, beside its cross of bars.
        (
            "barragan-house",
            "house",
            vec![[-1., 1.7, 1.3], [10., 1.7, 1.3]],
        ),
        // From the street into the distillery's yard.
        (
            "tequila-la-rojena",
            "now",
            vec![[0., 2., 45.], [0., 2., 22.]],
        ),
        // Under both rows of arches, over the ravine.
        (
            "tembleque-aqueduct",
            "now",
            vec![[-99.8, 5., -9.], [-99.8, 5., 9.]],
        ),
        (
            "tembleque-aqueduct",
            "now",
            vec![[-99.8, 26., -9.], [-99.8, 26., 9.]],
        ),
    ] {
        let m = model(site, phase);
        for leg in path.windows(2) {
            let [a, b] = [leg[0], leg[1]].map(Vec3::from_array);
            assert_eq!(stopped(&m, a, b), None, "{site} from {a} to {b}");
        }
    }
}

#[test]
fn the_pyramid_has_lost_the_temple_on_top() {
    let (bright, now) = (
        model("el-tajin-niches", "bright"),
        model("el-tajin-niches", "now"),
    );
    let top = |m: &Model| {
        m.colliders
            .iter()
            .map(|c| c.centre.y + c.half.y)
            .fold(0., f32::max)
    };
    assert!(top(&bright) > top(&now) + 2., "the temple on top is lost");
}

#[test]
fn the_dam_is_whole_until_the_stream_cuts_it() {
    let (a, b) = (Vec3::new(-60., 6., -63.), Vec3::new(60., 6., -63.));
    assert!(stopped(&model("purron-dam", "pyramid"), a, b).is_some());
    assert_eq!(stopped(&model("purron-dam", "now"), a, b), None);
}
