use super::*;
use bevy_math::Isometry3d;
use timefly_core::settlement::city::courts::{Courts, Look};
use timefly_core::settlement::layout::OrientedRect;
use timefly_geom::people::Skins;
use timefly_geom::people::figure::LEG_M;
use timefly_geom::people::motion::ANKLE_M;

const STEP_S: f32 = 1.0 / 60.0;

fn some() -> impl Iterator<Item = Rally> {
    (0..24).map(|seed| Rally::new(seed * 7919, Vec3::ZERO))
}

fn times(rally: &Rally) -> impl Iterator<Item = f32> + use<> {
    let n = (rally.period / STEP_S) as usize;
    (0..n).map(|k| k as f32 * STEP_S)
}

/// The time at which it is `at` within its round.
fn when(rally: &Rally, at: f32) -> f32 {
    at - rally.start
}

/// Every ball clears the net, bounces once inside the singles lines, and comes up again at a pace
/// a ball could; nobody waits long for one.
#[test]
fn nobody_ever_misses() {
    for rally in some() {
        for (k, s) in rally.shots.iter().enumerate() {
            let flies = s.bounces_at - s.at;
            let mut last = s.spot.x;
            for j in 1..=200 {
                let p = rally.ball(when(&rally, s.at + flies * j as f32 / 200.0));
                if last * p.x <= 0.0 {
                    assert!((1.15..3.2).contains(&p.y), "{k}: over the net at {p}");
                    assert!(p.z.abs() < 4.6, "{k}: {p}");
                }
                last = p.x;
                assert!(p.y >= rally::BALL_M - 1e-3, "{k}: {p}");
            }
            assert!(s.bounce.x.abs() < BASELINE_M && s.bounce.z.abs() < SIDELINE_M);
            assert!(s.bounce.x * s.spot.x < 0.0, "over the net");
            let next = rally.shots[(k + 1) % rally.shots.len()].spot;
            let down = (rally.ball(when(&rally, s.bounces_at - 0.01)).y - rally::BALL_M) / 0.01;
            let up = (rally.ball(when(&rally, s.bounces_at + 0.01)).y - rally::BALL_M) / 0.01;
            assert!((0.5..0.95).contains(&(up / down)), "{k}: {down} {up}");
            let there = rally.ball(when(&rally, s.ends_at - 1e-3));
            assert!(there.distance(next) < 0.05, "{k}: {there} {next}");
            assert!((1.2..1.9).contains(&(s.ends_at - s.at)));
        }
    }
}

/// As it is struck the ball is on the strings, whoever strikes it, and the strings are square to
/// the way it goes.
#[test]
fn the_racket_meets_the_ball() {
    for rally in some() {
        for (k, s) in rally.shots.iter().enumerate() {
            let end = k % 2;
            let pose = rally.pose(end, when(&rally, s.at));
            let (middle, face) = Moves::strings(pose.racket);
            let ball = facing(end) * s.spot;
            assert!(ball.distance(middle) < 0.055, "{k}: {middle} {ball}");
            assert!(face.x.abs() > 0.95, "{k}: {face}");
        }
    }
}

/// Nobody's arm or leg is stretched, no foot goes through the ground, and nobody runs into the
/// fence or faster than people do.
#[test]
fn players_are_people() {
    for (n, rally) in some().enumerate() {
        for end in [0, 1] {
            let size = Player::new(rally.players[end]).size();
            let mut last: Option<Vec3> = None;
            for t in times(&rally) {
                let p = rally.pose(end, t);
                for limb in p.body.arms.iter().chain(&p.body.legs) {
                    for (_, long) in limb {
                        assert!(*long < 1.05, "{n} {end} at {t}: {long}");
                    }
                }
                let hips = Vec3::from(p.body.trunk.translation);
                assert!((0.5..0.98).contains(&(hips.y / size)), "{hips}");
                assert!(hips.x < -BASELINE_M && hips.x > -BASELINE_M - ROOM_M + 0.7);
                assert!(hips.z.abs() < 4.2, "{hips}");
                for shoe in p.body.shoes {
                    let ankle = shoe.translation;
                    assert!(ankle.y > 0.9 * ANKLE_M * size, "{ankle}");
                    assert!(hips.distance(ankle.into()) < 1.05 * LEG_M * size + 0.1);
                }
                if let Some(last) = last {
                    let speed = hips.distance(last) / STEP_S;
                    assert!(speed < 7.0, "{n} {end} at {t}: {speed} m/s");
                }
                last = Some(hips);
            }
        }
    }
}

/// Everything moves on from frame to frame, also where the round begins again: no hand or foot
/// jumps, and no racket spins.
#[test]
fn nothing_jumps() {
    let parts = |p: &moves::Posed| {
        let at = |i: &Isometry3d| Vec3::from(i.translation);
        [
            at(&p.racket),
            at(&p.body.arms[0][1].0),
            at(&p.body.arms[1][1].0),
            at(&p.body.legs[0][1].0),
            at(&p.body.legs[1][1].0),
            at(&p.body.shoes[0]),
            at(&p.body.shoes[1]),
        ]
    };
    for (n, rally) in some().enumerate() {
        for end in [0, 1] {
            let fine = 1.0 / 240.0;
            let steps = (rally.period / fine) as usize + 40;
            let mut last = rally.pose(end, 0.0);
            for k in 1..steps {
                let t = k as f32 * fine;
                let now = rally.pose(end, t);
                for (i, (a, b)) in parts(&last).iter().zip(parts(&now)).enumerate() {
                    let speed = a.distance(b) / fine;
                    assert!(speed < 16.0, "{n} {end} part {i} at {t}: {speed} m/s");
                }
                let turn = last.racket.rotation.angle_between(now.racket.rotation);
                assert!(turn / fine < 45.0, "{n} {end} at {t}: {}", turn / fine);
                last = now;
            }
        }
    }
}

/// A foot stays where it was put while the other steps.
#[test]
fn planted_feet_do_not_slide() {
    let rally = Rally::new(3, Vec3::ZERO);
    for end in [0, 1] {
        let (mut planted, mut both_up) = (0, 0);
        let mut last = rally.pose(end, 0.0);
        let mut n = 0;
        for t in times(&rally).skip(1) {
            let now = rally.pose(end, t);
            let still = [0, 1].map(|k| {
                let toe = |p: &moves::Posed| {
                    let size = Player::new(rally.players[end]).size();
                    p.body.shoes[k] * (Vec3::new(0.11, -0.07, 0.0) * size)
                };
                toe(&last).distance(toe(&now)) < 1e-3
            });
            planted += usize::from(still[0] || still[1]);
            both_up += usize::from(!still[0] && !still[1]);
            n += 1;
            last = now;
        }
        assert!(planted > n * 8 / 10, "{planted} of {n}");
        assert!(both_up > 0, "they hop");
    }
}

/// Each stroke is heard once and each bounce once, where the ball is, at any frame rate.
#[test]
fn each_stroke_is_heard_once() {
    for rate in [24.0, 60.0, 144.0] {
        let rally = Rally::new(11, Vec3::ZERO);
        let n = (rally.period * rate).round() as usize;
        let mut heard = [0, 0];
        for k in 0..n {
            let [a, b] = [k, k + 1].map(|k| k as f32 * rally.period / n as f32);
            if let Some((noise, at)) = rally.noise(a, b) {
                heard[usize::from(noise == Noise::Bounce)] += 1;
                assert!(at.distance(rally.ball(b)) < 1.5);
            }
        }
        assert_eq!(heard, [rally::SHOTS; 2], "at {rate}");
    }
    let rally = Rally::new(11, Vec3::ZERO);
    assert!(
        rally.noise(4.0, 4.0).is_none(),
        "nothing while it is paused"
    );
}

fn block(layout: Layout, half: [f64; 2], count: [u8; 2]) -> PlacedCourts {
    let rect = OrientedRect {
        centre: [520.0, -310.0],
        half,
        yaw: 0.4,
    };
    let courts = Courts {
        layout,
        look: Look::GreenClay,
        count,
        fenced: true,
    };
    PlacedCourts::new(rect, courts, |_, _| 7.0, |_, _| false)
}

/// Some of a park's tennis courts are played on and some are empty; no other courts are, nor those
/// with a fence too near.
#[test]
fn some_courts_are_played_on() {
    let park = block(Layout::Tennis, [54.0, 85.0], [3, 10]);
    let playing = rallies(&park);
    assert!((10..=25).contains(&playing.len()), "{}", playing.len());
    let same: Vec<_> = rallies(&park).iter().map(|r| r.players).collect();
    assert_eq!(same, playing.iter().map(|r| r.players).collect::<Vec<_>>());
    for r in &playing {
        assert_ne!(r.players[0], r.players[1]);
        assert!(r.middle.x.abs() < 40.0 && r.middle.z.abs() < 80.0);
    }
    assert!(rallies(&block(Layout::Basketball, [54.0, 85.0], [3, 10])).is_empty());
    assert!(rallies(&block(Layout::Tennis, [36.0, 85.0], [3, 10])).is_empty());
}

/// Both hands, both backhands, skirts and shorts are all there; every shape has all its parts.
#[test]
fn players_differ() {
    let all: Vec<Player> = (0..PLAYERS).map(Player::new).collect();
    assert!(all.iter().any(|p| p.hand < 0.0) && all.iter().filter(|p| p.hand > 0.0).count() > 15);
    assert!(all.iter().any(|p| p.both_hands) && all.iter().any(|p| !p.both_hands));
    for p in all {
        p.shape(Skins::EVERYONE)
            .map(|m| assert!(m.count_vertices() > 30));
    }
    assert!(kit::tennis_ball().count_vertices() > 100);
}
