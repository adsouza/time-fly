use super::*;
use timefly_core::transport::buses::carts::Garb;
use timefly_people::{Hat, Skins};

const YEARS: [i32; 5] = [1929, 1950, 1974, 1991, 2026];

fn locals(garb: Garb, year: i32) -> Locals {
    Locals {
        garb,
        year: CalendarYear(year),
        skins: Skins::EVERYONE,
    }
}

fn kids(year: i32) -> impl Iterator<Item = Kid> {
    let l = locals(Garb::Cap, year);
    (0..SCOOTERS).map(move |k| Kid::new(k, &l))
}

/// Across every kid and era: hands reach the bars, the kicking leg never over-stretches through
/// the push-and-glide cycle or while stopped, the shoe meets the sidewalk while pushing, and lifts
/// cleanly above the deck while gliding.
#[test]
fn kids_reach_bars_and_kick_cycle_touches_ground_and_deck() {
    for year in YEARS {
        for kid in kids(year) {
            let what = format!("{year} {:?} size={:.3}", kid.kind, kid.size());
            for side in [-1.0, 1.0] {
                let arm = kid.torso().shoulder(side).distance(kid.grip(side));
                assert!(arm <= ARM_M * kid.size() * 1.001, "{what}: arm={arm}");
            }
            let stopped = kid.pose(0.0, 0.0);
            assert!(
                stopped.legs.iter().all(|h| (h.1 - 1.0).abs() < 0.01),
                "{what}: stopped"
            );
            let mut lowest = f32::MAX;
            let mut highest = f32::MIN;
            for step in 0..54 {
                let ridden_m = f64::from(step) * 0.1;
                let p = kid.pose(ridden_m, 2.8);
                assert!(
                    p.legs.iter().all(|h| (h.1 - 1.0).abs() < 0.01),
                    "{what} at {ridden_m}"
                );
                let heel = p.shoe * Vec3::new(-0.055 * kid.size(), -SOLE_M * kid.size(), 0.0);
                let toe = p.shoe * Vec3::new(TOE_M * kid.size(), -SOLE_M * kid.size(), 0.0);
                let sole_min = heel.y.min(toe.y);
                lowest = lowest.min(sole_min);
                highest = highest.max(sole_min);
            }
            assert!(
                (-0.01..=0.02).contains(&lowest),
                "{what}: push sole missed ground ({lowest})"
            );
            assert!(
                highest > kid.spec().deck_y + 0.01,
                "{what}: glide foot did not clear deck ({highest} vs {})",
                kid.spec().deck_y
            );
        }
    }
}

#[test]
fn both_wheels_roll_forward() {
    let kid = Kid::new(0, &locals(Garb::Cap, 2026));
    let step = 0.02;
    let (a, b) = (kid.pose(0.0, 2.5), kid.pose(step, 2.5));
    let r = kid.spec().radii[0];
    for i in [0, 1] {
        let want_angle = step as f32 / r;
        let turned = a.wheels[i].rotation.angle_between(b.wheels[i].rotation);
        assert!(
            (turned - want_angle).abs() < 1e-3,
            "{turned} vs {want_angle}"
        );
        let up = Vec3::Y * r;
        let [from, to] = [a, b].map(|p| p.wheels[i] * (a.wheels[i].rotation.inverse() * up));
        assert!(to.x > from.x, "wheel rolled backward: {from} -> {to}");
    }
}

#[test]
fn scooter_styles_and_helmets_match_their_era() {
    for year in [1929, 1950, 1974, 1991] {
        assert!(kids(year).all(|k| k.kind == ScooterKind::Classic), "{year}");
    }
    let modern_folding = kids(2026)
        .filter(|k| k.kind == ScooterKind::Folding)
        .count();
    assert!(modern_folding > 12, "{modern_folding}");

    let helmets = |year| {
        kids(year)
            .filter(|k| k.dressed().worn.hat == Hat::CycleHelmet)
            .count()
    };
    assert_eq!(helmets(1929), 0);
    assert_eq!(helmets(1950), 0);
    assert_eq!(helmets(1974), 0);
    assert!(helmets(2026) > 4, "{}", helmets(2026));

    let shape = Kid::new(3, &locals(Garb::Cap, 2026)).shape();
    assert!(shape.still.count_vertices() > 200);
}
