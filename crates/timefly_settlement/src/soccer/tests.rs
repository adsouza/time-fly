use super::*;
use bevy_math::Isometry3d;
use timefly_core::settlement::city::Surface;
use timefly_core::settlement::layout::OrientedRect;
use timefly_people::figure::LEG_M;
use timefly_people::motion::{ANKLE_M, TRUNK_M};
use timefly_people::{HEAD_M, Look, Skins};

const STEP_S: f32 = 1.0 / 60.0;

fn ground(half: [f64; 2], verge_m: f64) -> Ground {
    Ground {
        rect: OrientedRect {
            centre: [420.0, -310.0],
            half,
            yaw: 0.4,
        },
        surface: Surface::Pitch,
        verge_m,
        marks: Some(Marks::Soccer),
    }
}

fn full() -> Pitch {
    Pitch::new(&ground([52.5, 34.0], 0.0)).unwrap()
}

fn youth() -> Pitch {
    Pitch::new(&ground([36.0, 22.0], 0.0)).unwrap()
}

fn smallest_playable() -> Pitch {
    Pitch::new(&ground([32.8, 21.0], 0.0)).unwrap()
}

fn futsal() -> Pitch {
    Pitch::new(&ground([18.0, 10.0], 0.0)).unwrap()
}

/// Sample practices across full, youth, and smallest playable pitches (both adults and children).
fn some() -> Vec<(Pitch, Practice)> {
    let pitches = [full(), youth(), smallest_playable()];
    (0..6)
        .map(|k| {
            let p = pitches[k % pitches.len()];
            (p, Practice::new(k as u64 * 7919 + 13, &p))
        })
        .collect()
}

fn when(practice: &Practice, at: f32) -> f32 {
    at - practice.start
}

fn times(practice: &Practice, step: f32) -> impl Iterator<Item = f32> + use<> {
    let n = (practice.period / step) as usize + 2;
    (0..n).map(move |k| k as f32 * step)
}

#[test]
fn pitches_lie_as_they_are_painted() {
    let f = full();
    assert!(!f.small && (f.scale - 1.0).abs() < 1e-4);
    assert!((f.length_m - 104.4).abs() < 1e-2);
    assert!((f.spot_m() - 11.0).abs() < 1e-3);
    assert!((f.centre().distance(DVec2::new(420.0, -310.0))) < 1e-3);

    let y = youth();
    assert!(!y.small && y.scale >= LEAST_SCALE && y.scale < 0.75);
    assert!((y.spot_m() - 11.0 * y.scale).abs() < 1e-3);

    let school = Pitch::new(&ground([68.0, 46.0], 5.0)).unwrap();
    assert!(!school.small && (school.scale - 1.0).abs() < 1e-4);
    assert!((school.length_m - 125.4).abs() < 1e-2);

    let fut = futsal();
    assert!(fut.small);
    assert!(fut.practice().is_none());

    let bare = Ground {
        marks: None,
        ..ground([52.5, 34.0], 0.0)
    };
    assert!(Pitch::new(&bare).is_none());
    assert!(Pitch::new(&ground([6.0, 3.0], 0.0)).is_none());
}

#[test]
fn every_kick_reaches_the_keeper_and_comes_back() {
    for (n, (pitch, practice)) in some().into_iter().enumerate() {
        let (goal_hw, goal_h, _) = pitch.goal_size();
        assert_eq!(practice.players.len(), 2 + practice.players[2..].len());
        assert_eq!(practice.kicks.len(), KICKS);
        let spot = Vec3::new(practice.spot_x, kit::BALL_M, 0.0);
        for (i, k) in practice.kicks.iter().enumerate() {
            // Starts on the penalty spot.
            let t_start = when(&practice, k.kick);
            assert!(practice.ball(t_start).distance(spot) < 1e-3, "{n} {i}");

            // Kicking shoe passes close to the ball at the strike.
            let kicker_pose = practice.pose(KICKER, t_start, practice.sees(t_start));
            let shoe_d = kicker_pose
                .shoes
                .iter()
                .map(|s| Vec3::from(s.translation).distance(spot))
                .fold(f32::MAX, f32::min);
            assert!(shoe_d < 0.36, "{n} {i}: kicking shoe off {shoe_d}");

            // Target stays inside the goal frame.
            assert!(
                k.goal.z.abs() < goal_hw - 0.15 && k.goal.y < goal_h - 0.15 && k.goal.y > 0.3,
                "{n} {i}: target {:?}",
                k.goal
            );

            // Lands cleanly in the keeper's two hands at `caught`.
            let t_catch = when(&practice, k.caught);
            let gk_cradle = practice.players[KEEPER].script.cradle(k.caught);
            assert!(
                practice.ball(t_catch).distance(gk_cradle) < 0.05,
                "{n} {i}: keeper catch off"
            );

            // Return toss lands cleanly in the kicker's two hands at `back`.
            let t_back = when(&practice, k.back);
            let kr_cradle = practice.players[KICKER].script.cradle(k.back);
            assert!(
                practice.ball(t_back).distance(kr_cradle) < 0.05,
                "{n} {i}: kicker return off"
            );

            // Ball is placed back on the penalty spot by `set`.
            let t_set = when(&practice, k.set + 0.05);
            assert!(
                practice.ball(t_set).distance(spot) < 1e-3,
                "{n} {i}: not back on spot"
            );
        }
    }
}

#[test]
fn the_ball_clears_the_wall() {
    let fine = 1.0 / 240.0;
    for (n, (_, practice)) in some().into_iter().enumerate() {
        for (i, k) in practice.kicks.iter().enumerate() {
            for [a, b] in [[k.kick, k.caught], [k.thrown, k.back]] {
                let steps = ((b - a) / fine).ceil() as usize;
                for s in 1..steps {
                    let at = a + (b - a) * s as f32 / steps as f32;
                    let t = when(&practice, at);
                    let ball = practice.ball(t);
                    let sees = practice.sees(t);
                    for j in 2..practice.players.len() {
                        let wsize = practice.players[j].who.size();
                        let pose = practice.pose(j, t, sees);
                        let spot = practice.spot(j, t);
                        let lo =
                            pose.shoes[0].translation.y.min(pose.shoes[1].translation.y) - 0.05;
                        let hi = pose.trunk.translation.y + (TRUNK_M + HEAD_M) * wsize;
                        if ball.y <= hi + kit::BALL_M - 0.02 && ball.y >= lo {
                            let d_xz = Vec2::new(ball.x - spot.x, ball.z - spot.y).length();
                            assert!(
                                d_xz > 0.22 * wsize + kit::BALL_M,
                                "{n} {i} wall {j} at {at}: d_xz={d_xz} ball={ball} hi={hi}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn the_ball_is_always_somewhere() {
    let fine = 1.0 / 240.0;
    for (n, (_, practice)) in some().into_iter().enumerate() {
        let mut last = practice.ball(0.0);
        for t in times(&practice, fine).skip(1) {
            let now = practice.ball(t);
            let speed = now.distance(last) / fine;
            assert!(
                speed < 32.0,
                "{n} at {}: {speed} m/s ({last} -> {now})",
                practice.within(t)
            );
            assert!(
                now.y >= kit::BALL_M - 0.03,
                "{n} at {}: {now}",
                practice.within(t)
            );
            last = now;
        }
    }
}

#[test]
fn players_are_people() {
    for (n, (_, practice)) in some().into_iter().enumerate() {
        for t in times(&practice, STEP_S) {
            let at = practice.within(t);
            let sees = practice.sees(t);
            for (k, player) in practice.players.iter().enumerate() {
                let (size, role) = (player.who.size(), player.who.role);
                let p = practice.pose(k, t, sees);
                for limb in p.arms.iter().chain(&p.legs) {
                    for (_, long) in limb {
                        assert!(*long < 1.08, "{n} {role:?} at {at}: {long}");
                    }
                }
                let hips = Vec3::from(p.trunk.translation);
                assert!(
                    (0.33..1.35).contains(&(hips.y / size)),
                    "{n} {role:?} at {at}: {hips}"
                );
                for shoe in p.shoes {
                    let ankle = Vec3::from(shoe.translation);
                    assert!(
                        ankle.y > 0.9 * ANKLE_M * size,
                        "{n} {role:?} at {at}: {ankle}"
                    );
                    assert!(hips.distance(ankle) < 1.08 * LEG_M * size + 0.1);
                }
            }
        }
    }
}

#[test]
fn nothing_jumps() {
    let fine = 1.0 / 240.0;
    let parts = |p: &Posed| {
        let at = |i: &Isometry3d| Vec3::from(i.translation);
        [
            at(&p.trunk),
            at(&p.arms[0][1].0),
            at(&p.arms[1][1].0),
            at(&p.legs[0][1].0),
            at(&p.legs[1][1].0),
            at(&p.shoes[0]),
            at(&p.shoes[1]),
        ]
    };
    for (n, (_, practice)) in some().into_iter().enumerate() {
        for (k, player) in practice.players.iter().enumerate() {
            let role = player.who.role;
            let mut last = practice.pose(k, 0.0, practice.sees(0.0));
            for t in times(&practice, fine).skip(1) {
                let now = practice.pose(k, t, practice.sees(t));
                let at = practice.within(t);
                for (i, (a, b)) in parts(&last).iter().zip(parts(&now)).enumerate() {
                    let speed = a.distance(b) / fine;
                    assert!(speed < 16.0, "{n} {role:?} part {i} at {at}: {speed} m/s");
                }
                let nods = last.neck.angle_between(now.neck) / fine;
                assert!(nods < 24.0, "{n} {role:?} at {at}: nods={nods}");
                last = now;
            }
        }
    }
}

#[test]
fn wall_jumps_for_every_kick() {
    for (n, (_, practice)) in some().into_iter().enumerate() {
        for (i, k) in practice.kicks.iter().enumerate() {
            for j in 2..practice.players.len() {
                let size = practice.players[j].who.size();
                let peak = (0..20)
                    .map(|m| {
                        let at = k.kick + 0.05 + m as f32 * 0.02;
                        let pose = practice.pose(
                            j,
                            when(&practice, at),
                            practice.sees(when(&practice, at)),
                        );
                        pose.shoes[0].translation.y.min(pose.shoes[1].translation.y) / size
                    })
                    .fold(0.0_f32, f32::max);
                assert!(peak > 0.25, "{n} {i} wall {j} peak={peak}");
                let landed = practice.pose(
                    j,
                    when(&practice, k.kick + 0.65),
                    practice.sees(when(&practice, k.kick + 0.65)),
                );
                let ankle = landed.shoes[0].translation.y / size;
                assert!(ankle < 0.14, "{n} {i} wall {j} landed={ankle}");
            }
        }
    }
}

#[test]
fn nobody_bumps_into_anybody() {
    for (n, (pitch, practice)) in some().into_iter().enumerate() {
        for t in times(&practice, 0.1) {
            let spots: Vec<Vec2> = (0..practice.players.len())
                .map(|k| practice.spot(k, t))
                .collect();
            for (i, a) in spots.iter().enumerate() {
                assert!(
                    a.x > 0.2 && a.x < pitch.length_m - 0.5 && a.y.abs() < 0.5 * pitch.width_m,
                    "{n}: player {i} out of bounds {a}"
                );
                for (j, b) in spots.iter().enumerate().skip(i + 1) {
                    let apart = a.distance(*b) / practice.size;
                    assert!(
                        apart >= 0.55,
                        "{n}: players {i} & {j} too close at {}: {apart}",
                        practice.within(t)
                    );
                }
            }
        }
    }
}

#[test]
fn each_kick_and_catch_is_heard_once() {
    let practice = Practice::new(17, &full());
    for rate in [24.0, 60.0, 144.0] {
        let n = (practice.period * rate).round() as usize;
        let mut heard = [0; 3];
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|i| i as f32 * practice.period / n as f32);
            if let Some((noise, _)) = practice.noise(a, b) {
                heard[noise as usize] += 1;
            }
        }
        assert_eq!(heard, [KICKS, KICKS, KICKS], "at {rate}");
    }
    assert!(practice.noise(4.0, 4.0).is_none());
}

#[test]
fn players_differ_and_have_all_parts() {
    let mut left_footed = 0;
    let mut children = 0;
    for k in 0..24 {
        let pitch = if k % 2 == 0 { full() } else { youth() };
        let practice = Practice::new(k as u64 * 3571 + 5, &pitch);
        if practice.size < 1.0 {
            assert!(pitch.scale < 1.0);
            children += 1;
        }
        let gk_team = practice.players[KEEPER].who.key().1;
        let kr_team = practice.players[KICKER].who.key().1;
        let wall_team = practice.players[2].who.key().1;
        assert_ne!(kr_team, wall_team);
        assert_ne!(gk_team, kr_team);
        assert_ne!(gk_team, wall_team);
        if practice.players[KICKER].who.hand < 0.0 {
            left_footed += 1;
        }
        if k < 4 {
            for player in &practice.players {
                let dark = player.who.shape(Skins::of([90, 100])).head.look;
                let shape = player.who.shape(Skins::EVERYONE);
                let tone = shape.head.look.tone;
                assert_eq!(shape.head.look, Look { tone, ..dark });
                shape.map(|m| assert!(m.count_vertices() > 30));
            }
        }
    }
    assert!(left_footed > 1 && children > 0, "{left_footed} {children}");
    assert!(kit::soccer_ball().count_vertices() > 150);
}

#[test]
fn both_goals_stand_on_the_goal_lines() {
    for pitch in [full(), youth(), futsal()] {
        let parts = goal::model(&pitch, |_| 0.0);
        assert_eq!(parts.len(), 1);
        let part = &parts[0];
        let (hw, h, d) = pitch.goal_size();
        let positions: Vec<Vec3> = part.solid.positions().to_vec();
        let min_x = positions.iter().map(|p| p.x).fold(f32::MAX, f32::min);
        let max_x = positions.iter().map(|p| p.x).fold(f32::MIN, f32::max);
        let max_y = positions.iter().map(|p| p.y).fold(f32::MIN, f32::max);
        let max_z = positions.iter().map(|p| p.z.abs()).fold(0.0_f32, f32::max);
        assert!((min_x + d).abs() < 0.08, "{min_x} {d}");
        assert!((max_x - (pitch.length_m + d)).abs() < 0.08, "{max_x}");
        assert!((max_y - h).abs() < 0.08, "{max_y} {h}");
        assert!(max_z >= hw && max_z <= hw + 0.15, "{max_z} {hw}");
        // Two goals × (2 sides + 1 roof + 1 back) = 8 netting sheets.
        assert_eq!(part.mesh.corners.len(), 8);
    }
}
