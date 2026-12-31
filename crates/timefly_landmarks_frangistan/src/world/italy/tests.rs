use super::*;
use crate::models::Lod;
use timefly_landmarks_kit::test_models::stopped;

fn model(site: &str, phase: &str) -> Model {
    crate::world::build(site, Some(phase), None, Lod::Full).unwrap()
}

#[test]
fn a_fly_gets_in_at_santa_sofias_door() {
    // Through the west door and between the posts, to the middle of the ring of columns.
    for phase in ["first", "baroque"] {
        let m = model("benevento-santa-sofia", phase);
        let (a, b) = (Vec3::new(-20., 2.2, 0.), Vec3::new(0., 2.2, 0.));
        assert_eq!(stopped(&m, a, b), None, "{phase}");
    }
}
