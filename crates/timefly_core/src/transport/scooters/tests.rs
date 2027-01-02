use super::*;

struct Flat;

impl Heights for Flat {
    fn height_m(&self, _: DVec2, _: DVec2, _: Over, _: Option<f64>) -> Option<f64> {
        Some(5.0)
    }
}

fn slab_walk(a: [f64; 2], b: [f64; 2], out: [f64; 2], left_hand: bool) -> Walk {
    Walk {
        ends: [a.into(), b.into()],
        out: out.into(),
        half_sep: 0.35,
        over: Over::Slab {
            fallback_rise: 0.38,
            paved: true,
        },
        left_hand,
    }
}

fn off(tracks: &[Track], p: DVec2) -> f64 {
    tracks
        .iter()
        .map(|t| {
            let s = (p - t.ends[0]).dot(t.way()).clamp(0.0, t.length_m());
            (t.ends[0] + t.way() * s).distance(p)
        })
        .fold(f64::INFINITY, f64::min)
}

/// Generated rectangular block `[0..40] x [0..40]` whose sidewalks extend past corners.
fn generated_block(left_hand: bool) -> Vec<Walk> {
    let w = 2.5;
    let m = clear_mid_m(w);
    let edge = w - m;
    [
        slab_walk(
            [-w, 40.0 + edge],
            [40.0 + w, 40.0 + edge],
            [0.0, -1.0],
            left_hand,
        ),
        slab_walk(
            [40.0 + edge, 40.0 + w],
            [40.0 + edge, -w],
            [-1.0, 0.0],
            left_hand,
        ),
        slab_walk([40.0 + w, -edge], [-w, -edge], [0.0, 1.0], left_hand),
        slab_walk([-edge, -w], [-edge, 40.0 + w], [1.0, 0.0], left_hand),
    ]
    .to_vec()
}

/// Surveyed 4-street block trimmed to cross-street kerbs, intersecting inside sidewalk corners.
fn surveyed_block(left_hand: bool) -> Vec<Walk> {
    [
        slab_walk([-1.0, 41.5], [41.0, 41.5], [0.0, -1.0], left_hand),
        slab_walk([41.5, 41.0], [41.5, -1.0], [-1.0, 0.0], left_hand),
        slab_walk([41.0, -1.5], [-1.0, -1.5], [0.0, 1.0], left_hand),
        slab_walk([-1.5, -1.0], [-1.5, 41.0], [1.0, 0.0], left_hand),
    ]
    .to_vec()
}

fn signed_area_loop(sidewalks: &Sidewalks, start: usize) -> (usize, f64) {
    let mut cur = start;
    let mut count = 0usize;
    let mut area = 0.0;
    loop {
        let on = &sidewalks.onward[cur];
        assert_eq!(on.len(), 1, "expected closed 1-way loop at {cur}: {on:?}");
        let t = sidewalks.tracks[cur];
        area += t.ends[0].perp_dot(t.ends[1]);
        cur = on[0] as usize;
        count += 1;
        if cur == start {
            break;
        }
        assert!(count <= 8, "loop did not close");
    }
    (count, area)
}

#[test]
fn generated_block_forms_two_closed_loops_in_both_directions() {
    let walks = generated_block(false);
    let sidewalks = Sidewalks::joined(&walks, (DVec2::splat(20.0), 1000.0));
    assert_eq!(sidewalks.tracks.len(), 8);
    let mut areas = Vec::new();
    let mut seen = [false; 8];
    for i in 0..8 {
        if seen[i] {
            continue;
        }
        let (len, area) = signed_area_loop(&sidewalks, i);
        assert_eq!(len, 4);
        areas.push(area);
        let mut cur = i;
        for _ in 0..4 {
            seen[cur] = true;
            cur = sidewalks.onward[cur][0] as usize;
        }
    }
    assert_eq!(areas.len(), 2);
    assert!(
        areas[0] * areas[1] < 0.0,
        "loops must run opposite ways: {areas:?}"
    );
    let mut riders = Riders::new(11, 8);
    riders.follow(sidewalks.clone());
    for _ in 0..2500 {
        riders.step(0.02, DVec2::splat(20.0), &Flat);
        for r in &riders.riders {
            assert!(
                off(&sidewalks.tracks, r.at.xz()) < 1.2,
                "off track: {}",
                r.at
            );
            let inner = r.at.x > 0.0 && r.at.x < 40.0 && r.at.z > 0.0 && r.at.z < 40.0;
            assert!(!inner, "cut inside building block: {}", r.at);
            let outer = r.at.x < -2.6 || r.at.x > 42.6 || r.at.z < -2.6 || r.at.z > 42.6;
            assert!(!outer, "fell off kerb: {}", r.at);
        }
    }
    assert!(!riders.riders.is_empty());
    assert!(riders.riders.iter().all(|r| r.ridden_m > 30.0));
}

#[test]
fn surveyed_block_snaps_corners_and_stays_off_carriageways() {
    let walks = surveyed_block(false);
    let sidewalks = Sidewalks::joined(&walks, (DVec2::splat(20.0), 1000.0));
    assert_eq!(sidewalks.tracks.len(), 8);
    for (i, on) in sidewalks.onward.iter().enumerate() {
        assert_eq!(on.len(), 1, "{i}: {on:?}");
        let j = on[0] as usize;
        assert!(
            sidewalks.tracks[i].ends[1].distance(sidewalks.tracks[j].ends[0]) < 1e-6,
            "corner gap between {i} and {j}"
        );
    }
    let mut areas = [0.0; 2];
    areas[0] = signed_area_loop(&sidewalks, 0).1;
    areas[1] = signed_area_loop(&sidewalks, 1).1;
    assert!(areas[0] * areas[1] < 0.0, "{areas:?}");
}

#[test]
fn left_hand_traffic_flips_inner_and_outer_loops() {
    let right = Sidewalks::joined(&generated_block(false), (DVec2::splat(20.0), 1000.0));
    let left = Sidewalks::joined(&generated_block(true), (DVec2::splat(20.0), 1000.0));
    assert_eq!(left.tracks.len(), 8);
    let (_, r0) = signed_area_loop(&right, 0);
    let (_, l0) = signed_area_loop(&left, 0);
    assert!(r0.abs() > 100.0 && l0.abs() > 100.0);
    // In right-hand traffic track 0 is on the kerb side (larger area); in left-hand it is on the
    // wall side (smaller area).
    assert!(r0.abs() > l0.abs(), "{r0} vs {l0}");
}

#[test]
fn opposing_kids_pass_and_same_direction_keep_apart() {
    let walk = Walk {
        ends: [DVec2::new(-50.0, 0.0), DVec2::new(50.0, 0.0)],
        out: DVec2::Y,
        half_sep: 0.24,
        over: Over::Slab {
            fallback_rise: 0.38,
            paved: true,
        },
        left_hand: false,
    };
    let sidewalks = Sidewalks::joined(&[walk], (DVec2::ZERO, 1000.0));
    let mut riders = Riders::new(5, 6);
    riders.follow(sidewalks.clone());
    // Manually place two opposite-direction kids heading toward each other and one trailing.
    riders.riders = vec![
        Rider {
            id: 0,
            at: DVec3::new(-10.0, 5.0, 0.24),
            ahead: DVec2::X,
            speed: 3.0,
            ridden_m: 0.0,
            lean: 0.0,
            climb: 0.0,
            likes: 3.0,
            route: VecDeque::from([0]),
            dice: 1,
        },
        Rider {
            id: 1,
            at: DVec3::new(10.0, 5.0, -0.24),
            ahead: -DVec2::X,
            speed: 3.0,
            ridden_m: 0.0,
            lean: 0.0,
            climb: 0.0,
            likes: 3.0,
            route: VecDeque::from([1]),
            dice: 2,
        },
        Rider {
            id: 2,
            at: DVec3::new(-12.5, 5.0, 0.24),
            ahead: DVec2::X,
            speed: 3.6,
            ridden_m: 0.0,
            lean: 0.0,
            climb: 0.0,
            likes: 3.6,
            route: VecDeque::from([0]),
            dice: 3,
        },
    ];
    riders.most = 3;
    for _ in 0..350 {
        riders.step(0.02, DVec2::ZERO, &Flat);
        let a = riders.riders.iter().find(|r| r.id == 0).unwrap();
        let c = riders.riders.iter().find(|r| r.id == 2).unwrap();
        if a.ahead.dot(c.ahead) > 0.9 {
            assert!(
                a.at.distance(c.at) > 1.0,
                "trailing too close: {}",
                a.at.distance(c.at)
            );
        }
    }
    let a = riders.riders.iter().find(|r| r.id == 0).unwrap();
    let b = riders.riders.iter().find(|r| r.id == 1).unwrap();
    assert!(a.at.x > 5.0, "eastbound stopped: {}", a.at.x);
    assert!(b.at.x < -5.0, "westbound stopped: {}", b.at.x);
}

#[test]
fn dead_end_sidewalk_turns_kids_back() {
    let walk = slab_walk([-25.0, 0.0], [25.0, 0.0], [0.0, 1.0], false);
    let sidewalks = Sidewalks::joined(&[walk], (DVec2::ZERO, 1000.0));
    assert_eq!(sidewalks.tracks.len(), 2);
    assert_eq!(sidewalks.onward[0], vec![1]);
    assert_eq!(sidewalks.onward[1], vec![0]);
    let mut riders = Riders::new(3, 2);
    riders.follow(sidewalks);
    riders.step(0.02, DVec2::ZERO, &Flat);
    let start_dir = riders.riders[0].ahead;
    let mut flipped = false;
    for _ in 0..1800 {
        riders.step(0.02, DVec2::ZERO, &Flat);
        if riders.riders[0].ahead.dot(start_dir) < -0.8 {
            flipped = true;
            break;
        }
    }
    assert!(flipped, "rider never turned back at dead end");
}

#[test]
fn scooters_start_in_1920() {
    assert!(!ridden(YearCe(1910.0)));
    assert!(!ridden(YearCe(1919.9)));
    assert!(ridden(YearCe(1920.0)));
    assert!(ridden(YearCe::PRESENT));
}

#[test]
fn merge_collinear_joins_unique_touching_tracks_and_inherits_wall() {
    let over = Over::Slab {
        fallback_rise: 0.38,
        paved: true,
    };
    let tracks = vec![
        Track {
            ends: [DVec2::new(0.0, 0.0), DVec2::new(10.0, 0.0)],
            out: DVec2::ZERO,
            on_wall: false,
            over,
        },
        Track {
            ends: [DVec2::new(10.0, 0.0), DVec2::new(25.0, 0.0)],
            out: DVec2::Y,
            on_wall: true,
            over,
        },
    ];
    let merged = merge_collinear(tracks);
    assert_eq!(merged.len(), 1);
    assert_eq!(
        merged[0].ends,
        [DVec2::new(0.0, 0.0), DVec2::new(25.0, 0.0)]
    );
    assert_eq!(merged[0].out, DVec2::Y);
    assert!(merged[0].on_wall);
}

#[test]
fn merge_collinear_skips_ambiguous_long_and_two_cycle_tracks() {
    let over = Over::Slab {
        fallback_rise: 0.38,
        paved: true,
    };
    // Ambiguous continuation at x=10.
    let ambiguous = vec![
        Track {
            ends: [DVec2::new(0.0, 0.0), DVec2::new(10.0, 0.0)],
            out: DVec2::Y,
            on_wall: true,
            over,
        },
        Track {
            ends: [DVec2::new(10.0, 0.0), DVec2::new(20.0, 0.0)],
            out: DVec2::Y,
            on_wall: true,
            over,
        },
        Track {
            ends: [DVec2::new(10.0, 0.0), DVec2::new(25.0, 0.0)],
            out: DVec2::Y,
            on_wall: true,
            over,
        },
    ];
    assert_eq!(merge_collinear(ambiguous).len(), 3);

    // Combined length over MAX_MERGE_M.
    let too_long = vec![
        Track {
            ends: [DVec2::new(0.0, 0.0), DVec2::new(MAX_MERGE_M * 0.6, 0.0)],
            out: DVec2::Y,
            on_wall: false,
            over,
        },
        Track {
            ends: [
                DVec2::new(MAX_MERGE_M * 0.6, 0.0),
                DVec2::new(MAX_MERGE_M * 1.2, 0.0),
            ],
            out: DVec2::Y,
            on_wall: false,
            over,
        },
    ];
    assert_eq!(merge_collinear(too_long).len(), 2);

    // Two-cycle where both ends meet within MERGE_GAP_M (0.05 m).
    let cycle = vec![
        Track {
            ends: [DVec2::new(0.0, 0.0), DVec2::new(0.02, 0.0)],
            out: DVec2::ZERO,
            on_wall: false,
            over,
        },
        Track {
            ends: [DVec2::new(0.02, 0.0), DVec2::new(0.04, 0.0)],
            out: DVec2::ZERO,
            on_wall: false,
            over,
        },
    ];
    assert_eq!(merge_collinear(cycle).len(), 2);
}
