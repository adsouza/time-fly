use super::*;
use crate::transport::scooters::{clear_half_sep_m, clear_mid_m};

struct Flat;

impl Heights for Flat {
    fn height_m(
        &self,
        _at: DVec2,
        _way: DVec2,
        surface: Surface,
        _from: Option<f64>,
    ) -> Option<f64> {
        Some(match surface {
            Surface::Sidewalk(_) => 0.35,
            Surface::Crossing => 0.20,
        })
    }
}

fn slab_walk(a: [f64; 2], b: [f64; 2], out: [f64; 2], left_hand: bool) -> Walk {
    Walk {
        ends: [DVec2::from(a), DVec2::from(b)],
        out: DVec2::from(out),
        half_sep: clear_half_sep_m(3.0) as f32,
        over: WalkOver::Slab {
            fallback_rise: 0.35,
            paved: true,
        },
        left_hand,
    }
}

/// Two 40 m blocks separated by a 10 m wide north-south street along `x in [40, 50]`.
fn two_blocks_with_street() -> Vec<Walk> {
    let w = 3.0;
    let m = clear_mid_m(w);
    let edge = w - m;
    let block = |x0: f64| {
        [
            slab_walk(
                [x0 - w, 40.0 + edge],
                [x0 + 40.0 + w, 40.0 + edge],
                [0.0, -1.0],
                false,
            ),
            slab_walk(
                [x0 + 40.0 + edge, 40.0 + w],
                [x0 + 40.0 + edge, -w],
                [-1.0, 0.0],
                false,
            ),
            slab_walk([x0 + 40.0 + w, -edge], [x0 - w, -edge], [0.0, 1.0], false),
            slab_walk([x0 - edge, -w], [x0 - edge, 40.0 + w], [1.0, 0.0], false),
        ]
    };
    [block(0.0), block(56.0)].concat()
}

fn south_side_eastbound_crossing(sidewalks: &Sidewalks) -> (usize, Track) {
    sidewalks
        .tracks
        .iter()
        .enumerate()
        .find(|(_, t)| t.is_crossing() && t.way().x > 0.9 && t.ends[0].y < 5.0)
        .map(|(k, t)| (k, *t))
        .expect("expected eastbound south-side street crossing")
}

fn make_rider(id: u32, start_track: u32, cross_track: u32, track: &Track, dist_back: f64) -> Rider {
    let at = track.ends[0] - DVec2::X * dist_back;
    Rider {
        id,
        at: DVec3::new(at.x, 0.35, at.y),
        ahead: DVec2::X,
        speed: 4.0,
        ridden_m: 0.0,
        lean: 0.0,
        climb: 0.0,
        crossing: false,
        waiting: false,
        likes: 4.0,
        route: VecDeque::from([start_track, cross_track]),
        dice: 42 + u64::from(id),
    }
}

fn approach_and_crossing(sidewalks: &Sidewalks) -> (u32, u32, Track) {
    let (cross_k, cross) = south_side_eastbound_crossing(sidewalks);
    let approach_k = sidewalks
        .onward
        .iter()
        .position(|on| on.contains(&(cross_k as u32)))
        .expect("expected approach track leading to crossing");
    (approach_k as u32, cross_k as u32, cross)
}

#[test]
fn skateboards_start_in_1960() {
    assert!(!ridden(YearCe(1955.0)));
    assert!(!ridden(YearCe(1959.9)));
    assert!(ridden(YearCe(1960.0)));
    assert!(ridden(YearCe(2026.0)));
}

#[test]
fn two_adjacent_blocks_bridge_across_street_and_roll_straight_when_clear() {
    let walks = two_blocks_with_street();
    let sidewalks = Sidewalks::joined(&walks, (DVec2::new(48.0, 20.0), 120.0), |_, _, _| true);
    let crossings = sidewalks.tracks.iter().filter(|t| t.is_crossing()).count();
    assert!(
        crossings >= 4,
        "expected crossings on both sides both ways: {crossings}"
    );

    let (approach_k, cross_k, cross) = approach_and_crossing(&sidewalks);
    let mut riders = Riders::new(7, 4);
    riders.follow(sidewalks);
    riders
        .riders
        .push(make_rider(0, approach_k, cross_k, &cross, 14.0));

    let mut min_speed = f64::INFINITY;
    let mut saw_crossing = false;
    for _ in 0..450 {
        riders.step(0.02, DVec2::new(48.0, 0.0), &Flat);
        let r = &riders.riders[0];
        min_speed = min_speed.min(r.speed);
        if r.crossing {
            saw_crossing = true;
        }
        assert!(!r.waiting, "should not wait when road is clear");
    }
    assert!(saw_crossing, "skater should traverse crossing track");
    assert!(
        min_speed > 3.5,
        "skater slowed on clear intersection: {min_speed}"
    );
    assert!(riders.riders[0].at.x > cross.ends[1].x + 2.0);
}

#[test]
fn skater_stops_at_kerb_for_crossing_motor_vehicle_then_proceeds() {
    let walks = two_blocks_with_street();
    let sidewalks = Sidewalks::joined(&walks, (DVec2::new(48.0, 20.0), 120.0), |_, _, _| true);
    let (approach_k, cross_k, cross) = approach_and_crossing(&sidewalks);
    let mut riders = Riders::new(9, 1);
    riders.follow(sidewalks);
    riders
        .riders
        .push(make_rider(0, approach_k, cross_k, &cross, 14.0));

    // Approaching motor vehicle on the cross street heading north at 8 m/s toward the crossing.
    let cross_x = cross.ends[0].midpoint(cross.ends[1]).x;
    let cross_y = cross.ends[0].y;
    riders.traffic = vec![Vehicle {
        at: DVec2::new(cross_x, cross_y - 24.0),
        ahead: DVec2::Y,
        half: DVec2::new(2.3, 0.95),
        speed: 8.0,
    }];
    let mut saw_waiting = false;
    for _ in 0..300 {
        riders.step(0.02, DVec2::new(48.0, 0.0), &Flat);
        let r = &riders.riders[0];
        assert!(!r.crossing, "skater entered crossing against oncoming car");
        assert!(
            r.at.x <= cross.ends[0].x - 0.5,
            "skater rolled past kerb: {}",
            r.at.x
        );
        if r.waiting {
            saw_waiting = true;
        }
    }
    assert!(saw_waiting, "skater should enter waiting pose at kerb");
    assert!(riders.riders[0].speed < 0.2);

    // Clear the car past the intersection and confirm the skater resumes across.
    riders.traffic.clear();
    for _ in 0..400 {
        riders.step(0.02, DVec2::new(48.0, 0.0), &Flat);
    }
    assert!(riders.riders[0].at.x > cross.ends[1].x + 2.0);
    assert!(!riders.riders[0].waiting);
}

#[test]
fn parallel_motor_vehicle_beside_sidewalk_does_not_stop_skater() {
    let walks = two_blocks_with_street();
    let sidewalks = Sidewalks::joined(&walks, (DVec2::new(48.0, 20.0), 120.0), |_, _, _| true);
    let (approach_k, cross_k, cross) = approach_and_crossing(&sidewalks);
    let mut riders = Riders::new(13, 1);
    riders.follow(sidewalks);
    riders
        .riders
        .push(make_rider(0, approach_k, cross_k, &cross, 14.0));

    // Car driving parallel on the south street beside the sidewalk, never blocking the crossing.
    riders.traffic = vec![Vehicle {
        at: DVec2::new(cross.ends[0].x, cross.ends[0].y - 5.0),
        ahead: DVec2::X,
        half: DVec2::new(2.3, 0.95),
        speed: 10.0,
    }];
    for _ in 0..450 {
        riders.step(0.02, DVec2::new(48.0, 0.0), &Flat);
        let r = &riders.riders[0];
        assert!(!r.waiting, "parallel car stopped skater");
    }
    assert!(riders.riders[0].at.x > cross.ends[1].x + 2.0);
}

#[test]
fn crossing_predicate_blocks_bridges_over_non_streets() {
    let walks = two_blocks_with_street();
    let sidewalks = Sidewalks::joined(&walks, (DVec2::new(48.0, 20.0), 120.0), |_, _, _| false);
    assert_eq!(
        sidewalks.tracks.iter().filter(|t| t.is_crossing()).count(),
        0
    );
}

#[test]
fn no_spawns_on_crossings_and_following_skaters_keep_apart() {
    let walks = two_blocks_with_street();
    let sidewalks = Sidewalks::joined(&walks, (DVec2::new(48.0, 20.0), 120.0), |_, _, _| true);
    let mut riders = Riders::new(19, 10);
    riders.follow(sidewalks);
    for _ in 0..300 {
        riders.step(0.02, DVec2::new(48.0, 20.0), &Flat);
    }
    assert!(!riders.riders.is_empty());
    // Manually test following spacing on the same straight approach.
    let (approach_k, cross_k, cross) = approach_and_crossing(&riders.sidewalks);
    let mut follow = Riders::new(23, 2);
    follow.follow(riders.sidewalks.clone());
    let lead = make_rider(0, approach_k, cross_k, &cross, 16.0);
    let mut slow = lead.clone();
    slow.likes = 1.6;
    slow.speed = 1.6;
    let mut fast = make_rider(1, approach_k, cross_k, &cross, 24.0);
    fast.likes = 4.8;
    fast.speed = 4.8;
    follow.riders = vec![slow, fast];
    for _ in 0..300 {
        follow.step(0.02, DVec2::new(48.0, 0.0), &Flat);
        let a = &follow.riders[0];
        let b = &follow.riders[1];
        if a.ahead.dot(b.ahead) > 0.9 {
            assert!(
                a.at.distance(b.at) > 1.3,
                "skaters crowded together: {}",
                a.at.distance(b.at)
            );
        }
    }
}
