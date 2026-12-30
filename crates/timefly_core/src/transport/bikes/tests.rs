use super::*;

/// Flat ground, its lanes as high over it as they say.
struct Flat;

impl Heights for Flat {
    fn height_m(&self, _: DVec2, _: DVec2, over: Over, _: Option<f64>) -> Option<f64> {
        assert_eq!(over, Over::Road(0.0));
        Some(5.0)
    }
}

fn lane(a: [f64; 2], b: [f64; 2]) -> Lane {
    Lane {
        ends: [a.into(), b.into()],
        over: Over::Road(0.0),
        busy: 2,
    }
}

/// A path of two directions through `points`, in pieces.
fn path(points: &[[f64; 2]]) -> Vec<Lane> {
    let mut lanes = Vec::new();
    for pair in points.windows(2) {
        let [a, b] = [pair[0], pair[1]].map(DVec2::from);
        let right = (b - a).normalize().perp() * 0.75;
        for (from, to) in [(a + right, b + right), (b - right, a - right)] {
            lanes.push(lane(from.into(), to.into()));
        }
    }
    lanes
}

fn joined(lanes: &[Lane]) -> Lanes {
    Lanes::joined(lanes, (DVec2::ZERO, 1e4))
}

fn riding(lanes: &[Lane]) -> Riders {
    let mut riders = Riders::new(7, 12);
    riders.follow(joined(lanes));
    riders.step(0.02, DVec2::ZERO, &Flat);
    riders
}

/// How far `p` is from the nearest of `lanes`.
fn off(lanes: &[Lane], p: DVec2) -> f64 {
    let far = |l: &Lane| {
        let on = l.ends[0] + l.way() * (p - l.ends[0]).dot(l.way()).clamp(0.0, l.length_m());
        on.distance(p)
    };
    lanes.iter().map(far).fold(f64::INFINITY, f64::min)
}

/// On a path that bends they keep to their side of it, and turn back at its ends.
#[test]
fn riders_keep_to_their_lane_and_turn_back_where_a_path_ends() {
    let lanes = path(&[[-80.0, 0.0], [0.0, 0.0], [40.0, 20.0], [90.0, 20.0]]);
    let mut riders = riding(&lanes);
    assert!(
        (5..=12).contains(&riders.riders.len()),
        "{}",
        riders.riders.len()
    );
    let many = riders.riders.len();
    let mut most: f64 = 0.0;
    for _ in 0..3000 {
        riders.step(0.02, DVec2::ZERO, &Flat);
        for r in &riders.riders {
            most = most.max(off(&lanes, r.at.xz()));
            assert!(r.at.is_finite() && (r.at.y - 5.0).abs() < 1e-6);
            assert!(r.speed < 6.3 && r.lean.abs() <= 0.46);
        }
    }
    // Wide of it only where they turn round.
    assert!(most < 7.0, "{most} m off");
    assert!(riders.riders.len() >= many, "nobody is lost");
    assert!(
        riders.riders.iter().all(|r| r.ridden_m > 60.0),
        "all get on"
    );
}

/// Nobody rides through the one ahead.
#[test]
fn riders_keep_behind_one_another() {
    let lanes = path(&[[-85.0, 0.0], [85.0, 0.0]]);
    let mut riders = riding(&lanes);
    for k in 0..3000 {
        riders.step(0.02, DVec2::ZERO, &Flat);
        for a in &riders.riders {
            let beside = |b: &&Rider| b.id < a.id && b.ahead.dot(a.ahead) > 0.95;
            for b in riders.riders.iter().filter(beside) {
                let apart = a.at.distance(b.at);
                assert!(apart > 1.2, "{apart} m apart at step {k}");
            }
        }
    }
}

/// A lane that stops at a junction goes on at its far side; one that leads nowhere has nobody.
#[test]
fn lanes_go_on_over_a_junction_and_blind_ones_are_left_out() {
    // Round a block, broken at its corners, and a spur off it one way.
    let block = [
        lane([10.0, 0.0], [90.0, 0.0]),
        lane([100.0, 10.0], [100.0, 90.0]),
        lane([90.0, 100.0], [10.0, 100.0]),
        lane([0.0, 90.0], [0.0, 10.0]),
    ];
    let spur = lane([110.0, 0.0], [180.0, 0.0]);
    let all: Vec<Lane> = block.iter().copied().chain([spur]).collect();
    let lanes = joined(&all);
    assert_eq!(lanes.lanes, block);
    assert!(
        lanes.onward.iter().all(|on| on.len() == 1),
        "{:?}",
        lanes.onward
    );
    // More may lie beyond the edge of what is known.
    let known = Lanes::joined(&all, (DVec2::ZERO, 150.0));
    assert_eq!(known.lanes.len(), 5);

    let mut riders = riding(&all);
    for _ in 0..3000 {
        riders.step(0.02, DVec2::ZERO, &Flat);
    }
    assert!(!riders.riders.is_empty());
    for r in &riders.riders {
        assert!(off(&block, r.at.xz()) < 8.0, "{}", r.at);
        assert!(r.ridden_m > 100.0, "it goes round");
    }
}

/// They come on out of sight once the fly is there, and are gone when it leaves; those there
/// ride on when more lanes are known.
#[test]
fn riders_come_and_go_with_the_fly() {
    let lanes = path(&[[-400.0, 0.0], [400.0, 0.0]].map(|p| p));
    let lanes: Vec<Lane> = lanes
        .iter()
        .flat_map(|l| {
            let at = |k: i32| l.ends[0].lerp(l.ends[1], f64::from(k) / 40.0);
            (0..40).map(move |k| lane(at(k).into(), at(k + 1).into()))
        })
        .collect();
    let mut riders = riding(&lanes);
    let first = riders.next;
    assert!(first > 5);
    riders.known_s = FIRST_S;
    riders.follow(joined(&lanes));
    assert_eq!(riders.riders.len(), first as usize);
    for k in 0..1500 {
        let eye = DVec2::new(f64::from(k) * 0.1, 0.0);
        let before = riders.next;
        riders.step(0.02, eye, &Flat);
        for r in riders.riders.iter().filter(|r| r.id >= before) {
            assert!(r.at.xz().distance(eye) > COME_M[0] - 1.0);
        }
    }
    assert!(riders.next > first);
    riders.step(0.02, DVec2::new(5000.0, 0.0), &Flat);
    assert!(riders.riders.is_empty());
}
