use super::*;
use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::buses::carts::Garb;
use timefly_geom::people::{Hat, Skins};

const LEVELS: [Cycling; 3] = [Cycling::Little, Cycling::Some, Cycling::Much];
const YEARS: [i32; 6] = [1900, 1929, 1950, 1974, 1991, 2026];

fn of(garb: Garb, year: i32) -> Locals {
    Locals {
        garb,
        year: CalendarYear(year),
        skins: Skins::EVERYONE,
    }
}

fn today() -> Locals {
    of(Garb::Cap, 2026)
}

/// All those among `locals`, whatever a place cycles.
fn all(locals: Locals) -> impl Iterator<Item = Cyclist> {
    LEVELS
        .into_iter()
        .flat_map(move |cycling| (0..CYCLISTS).map(move |k| Cyclist::new(k, cycling, &locals)))
}

fn everyone() -> impl Iterator<Item = Cyclist> {
    YEARS.into_iter().flat_map(|year| all(of(Garb::Cap, year)))
}

/// Everyone's feet stay on the pedals all the way round, with no leg stretched or stiff, and their
/// hands reach the bars.
#[test]
fn everyone_reaches_the_pedals_and_the_bars() {
    for c in everyone() {
        let what = format!("{:?} {} tall", c.bike, c.size());
        assert!(
            (0.75..1.1).contains(&c.frame.saddle_m),
            "{what}: {}",
            c.frame.saddle_m
        );
        for side in [-1.0, 1.0] {
            let arm = c.torso().shoulder(side).distance(c.grip(side));
            assert!(arm <= ARM_M * c.size() * 1.001, "{what}: {arm} m");
        }
        let mut knees = [f32::MAX, f32::MIN];
        for k in 0..52 {
            let pose = c.pose(f64::from(k) * 0.1);
            for (side, leg) in pose.legs.iter().enumerate() {
                assert!(leg.iter().all(|half| (half.1 - 1.0).abs() < 0.01), "{what}");
                let knee = leg[1].0.translation.y;
                knees = [knees[0].min(knee), knees[1].max(knee)];
                assert!(leg[1].0.translation.x > c.hips.x, "{what}: knees ahead");
                let sole = pose.shoes[side] * Vec3::new(BALL_M * c.size(), -SOLE_M * c.size(), 0.0);
                assert!(sole.y > 0.05, "{what}: off the road");
            }
        }
        assert!(knees[1] - knees[0] > 0.2, "{what}: {knees:?}");
    }
}

/// The wheels roll on the road, and the feet go down in front.
#[test]
fn wheels_and_cranks_turn_ahead() {
    let c = Cyclist::new(0, Cycling::Much, &today());
    let (a, b) = (c.pose(0.0), c.pose(0.05));
    for i in [0, 1] {
        let up = Vec3::Y * c.frame.radii[i];
        let [from, to] = [a, b].map(|p| p.wheels[i] * (a.wheels[i].rotation.inverse() * up));
        assert!((to.x - from.x - 0.05).abs() < 2e-3, "{from} {to}");
    }
    let quarter = c.pose(TURN_M / 4.0);
    assert!(quarter.shoes[1].translation.y < a.shoes[1].translation.y - 0.1);
    assert!(quarter.shoes[0].translation.y > a.shoes[0].translation.y + 0.1);
}

/// They differ, and more wear helmets where few cycle.
#[test]
fn they_differ_by_place() {
    let helmets = |cycling| {
        (0..CYCLISTS)
            .filter(|k| Cyclist::new(*k, cycling, &today()).dressed().worn.hat == Hat::CycleHelmet)
            .count()
    };
    let [little, much] = [Cycling::Little, Cycling::Much].map(helmets);
    assert!(
        little > 2 * much && little < CYCLISTS as usize,
        "{little} {much}"
    );
    let bikes: std::collections::HashSet<_> = all(today()).map(|c| c.bike).collect();
    assert_eq!(bikes.len(), 5);
    let shape = Cyclist::new(3, Cycling::Some, &today()).shape();
    assert!(shape.still.count_vertices() > 500);
}

/// Nobody wears a helmet before there were any, only sport has them at first, and hats and suits
/// come and go.
#[test]
fn they_dress_by_land_and_year() {
    let count = |garb, year, is: &dyn Fn(&Cyclist, Hat) -> bool| {
        all(of(garb, year))
            .filter(|c| is(c, c.dressed().worn.hat))
            .count()
    };
    let helmets = YEARS.map(|year| count(Garb::Cap, year, &|_, hat| hat == Hat::CycleHelmet));
    assert_eq!(helmets[..4], [0; 4]);
    let sport = count(Garb::Cap, 1991, &|c, _| c.is_sporty());
    assert!(
        helmets[4] == sport && sport > 0 && helmets[5] > sport,
        "{helmets:?}"
    );
    let bare = YEARS.map(|year| count(Garb::Cap, year, &|_, hat| hat == Hat::Bare));
    assert!(bare[0] < 15 && bare[1] < 25 && bare[3] > 40, "{bare:?}");
    let suits = |year| {
        all(of(Garb::Gown, year))
            .filter(|c| c.dressed().clothes.shirt == c.dressed().clothes.trousers)
            .count()
    };
    assert!(suits(1974) > 40 && suits(2026) < 10);
    assert!(count(Garb::Kurta, 1950, &|_, hat| hat == Hat::Turban) > 5);
}
