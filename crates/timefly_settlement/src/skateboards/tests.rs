use super::*;
use timefly_core::transport::buses::carts::Garb;
use timefly_people::figure::ARM_M;
use timefly_people::{Hat, Skins};

const YEARS: [i32; 4] = [1965, 1978, 1995, 2026];

fn locals(garb: Garb, year: i32) -> Locals {
    Locals {
        garb,
        year: CalendarYear(year),
        skins: Skins::EVERYONE,
    }
}

fn skaters(year: i32) -> impl Iterator<Item = Skater> {
    let l = locals(Garb::Cap, year);
    (0..SKATEBOARDS).map(move |k| Skater::new(k, &l))
}

#[test]
fn arms_within_reach_and_push_cruise_wait_poses_valid() {
    for year in YEARS {
        for skater in skaters(year) {
            let size = skater.size();
            let what = format!("{year} {:?} size={size:.3}", skater.kind);
            let torso = skater.local_torso();
            for side in [-1.0, 1.0] {
                let arm = torso.shoulder(side).distance(skater.hand_target(side));
                assert!(arm <= ARM_M * size * 0.99, "{what}: arm={arm}");
            }
            let waiting = skater.pose(0.0, 0.0, true);
            assert!(
                waiting.legs.iter().all(|h| (h.1 - 1.0).abs() < 0.01),
                "{what}: waiting leg stretched"
            );
            let wait_heel = waiting.shoe * Vec3::new(-0.055 * size, -SOLE_M * size, 0.0);
            assert!(
                (-0.01..=0.02).contains(&wait_heel.y),
                "{what}: waiting foot off ground ({})",
                wait_heel.y
            );

            let mut lowest = f32::MAX;
            let mut highest = f32::MIN;
            for step in 0..75 {
                let ridden_m = f64::from(step) * 0.1;
                let p = skater.pose(ridden_m, 4.0, false);
                assert!(
                    p.legs.iter().all(|h| (h.1 - 1.0).abs() < 0.01),
                    "{what} at {ridden_m}"
                );
                let heel = p.shoe * Vec3::new(-0.055 * size, -SOLE_M * size, 0.0);
                let toe = p.shoe * Vec3::new(TOE_M * size, -SOLE_M * size, 0.0);
                let sole_min = heel.y.min(toe.y);
                lowest = lowest.min(sole_min);
                highest = highest.max(sole_min);
            }
            assert!(
                (-0.015..=0.02).contains(&lowest),
                "{what}: push sole missed ground ({lowest})"
            );
            assert!(
                highest > DECK_Y + 0.005,
                "{what}: cruise foot did not reach deck ({highest} vs {DECK_Y})"
            );

            let shape = skater.shape();
            assert!(
                (shape.head.yaw - shape.head.mind.rest.right).abs() < 1e-4,
                "{what}: skater should look forward while standing sideways"
            );
        }
    }
}

#[test]
fn both_wheel_axles_roll_forward() {
    let skater = Skater::new(0, &locals(Garb::Cap, 2026));
    let step = 0.02;
    let (a, b) = (skater.pose(0.0, 3.8, false), skater.pose(step, 3.8, false));
    for i in [0, 1] {
        let want_angle = step as f32 / WHEEL_R;
        let turned = a.wheels[i].rotation.angle_between(b.wheels[i].rotation);
        assert!(
            (turned - want_angle).abs() < 1e-3,
            "{turned} vs {want_angle}"
        );
        let up = Vec3::Y * WHEEL_R;
        let [from, to] = [a, b].map(|p| p.wheels[i] * (a.wheels[i].rotation.inverse() * up));
        assert!(to.x > from.x, "wheel rolled backward: {from} -> {to}");
    }
}

#[test]
fn board_styles_and_dress_match_era() {
    for year in [1965, 1978] {
        assert!(
            skaters(year).all(|s| s.kind == BoardKind::Cruiser),
            "{year}"
        );
        assert!(
            skaters(year).all(|s| s.dressed().worn.hat != Hat::CycleHelmet),
            "{year}"
        );
    }
    let modern_street = skaters(2026)
        .filter(|s| s.kind == BoardKind::Street)
        .count();
    assert!(modern_street > 12, "{modern_street}");
    assert!(
        skaters(2026).any(|s| s.dressed().worn.hat == Hat::CycleHelmet),
        "modern skaters should include occasional helmets"
    );
    let shape = Skater::new(3, &locals(Garb::Cap, 2026)).shape();
    assert!(shape.still.count_vertices() > 200);
}
