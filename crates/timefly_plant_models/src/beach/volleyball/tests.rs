use super::*;
use bevy_math::Isometry3d;
use bevy_mesh::Mesh;
use timefly_core::deep_time::CalendarYear;
use timefly_people::Skins;
use timefly_people::bathers::Fashion;
use timefly_people::figure::LEG_M;
use timefly_people::motion::ANKLE_M;

const STEP_S: f32 = 1.0 / 60.0;

fn crowd() -> Crowd {
    Crowd {
        fashion: Fashion::of(CalendarYear(2020)),
        skins: Skins::EVERYONE,
    }
}

fn games(slope: Vec2) -> impl Iterator<Item = Game> {
    (0..20).map(move |seed| Game::new(seed * 7919 + 17, crowd(), slope))
}

fn when(game: &Game, at: f32) -> f32 {
    at - game.start()
}

fn times(game: &Game) -> impl Iterator<Item = f32> + use<> {
    let n = (game.period() / STEP_S) as usize;
    (0..n).map(|k| k as f32 * STEP_S)
}

/// Every cross-net shot clears the net cleanly, every same-side shot stays on its side, the ball
/// never goes underground, arrives at the next contact spot, and all four players stay involved.
#[test]
fn nobody_ever_misses() {
    for slope in [Vec2::ZERO, Vec2::new(0.03, -0.04)] {
        for game in games(slope) {
            let mut touches = [0usize; PLAYERS];
            for (k, s) in game.shots().iter().enumerate() {
                touches[s.player] += 1;
                let next = &game.shots()[(k + 1) % game.shots().len()];
                let cross_net = s.player / 2 != next.player / 2;
                let long = s.ends_at - s.at;
                let mut last_x = s.spot.x;
                for j in 1..=100 {
                    let p = game.ball(when(&game, s.at + long * j as f32 / 100.0));
                    assert!(
                        p.y >= game.sand_y(p.x, p.z) + BALL_M - 1e-3,
                        "{k}: ball under sand at {p}"
                    );
                    if cross_net && last_x * p.x <= 0.0 {
                        assert!(p.y >= NET_TOP_M + 0.25, "{k}: clipped net at {p}");
                        assert!(p.z.abs() < HALF_WIDE_M + 0.5, "{k}: wide over net {p}");
                    }
                    if !cross_net {
                        assert!(p.x.abs() > 0.4, "{k}: too close to net {p}");
                    }
                    last_x = p.x;
                }
                let arrived = game.ball(when(&game, s.ends_at - 1e-3));
                assert!(
                    arrived.distance(next.spot) < 0.05,
                    "{k}: arrived {arrived} vs {}",
                    next.spot
                );
            }
            for (p, &count) in touches.iter().enumerate() {
                assert!(count >= 2, "player {p} touched only {count} times");
            }
        }
    }
}

/// At every contact the striking hand(s) reach the ball.
#[test]
fn hands_meet_the_ball() {
    for slope in [Vec2::ZERO, Vec2::new(0.02, 0.03)] {
        for game in games(slope) {
            for (k, s) in game.shots().iter().enumerate() {
                let end = s.player / 2;
                let pose = game.pose(s.player, when(&game, s.at));
                let left = Vec3::from(pose.arms[0][1].0.translation);
                let right = Vec3::from(pose.arms[1][1].0.translation);
                // Elbow is `arms[side][1].0.translation`; follow forearm vector to the hand.
                let hand = |side: usize| {
                    let size = game.players()[s.player].size();
                    let fore = pose.arms[side][1];
                    fore.0 * (Vec3::X * 0.5 * timefly_people::figure::ARM_M * size * fore.1)
                };
                let (hl, hr) = (hand(0), hand(1));
                let _ = (left, right);
                let ball = facing(end) * s.spot;
                let dist = match s.kind {
                    TouchKind::Bump | TouchKind::Set => hl.midpoint(hr).distance(ball),
                    TouchKind::Spike => hl.distance(ball).min(hr.distance(ball)),
                };
                assert!(
                    dist < 0.22,
                    "{k} {:?} player {}: hand {hl}/{hr} vs ball {ball} ({dist:.3} m)",
                    s.kind,
                    s.player
                );
            }
        }
    }
}

/// Limbs stay unstretched, hips and ankles stay above the sand, speeds remain human, and players
/// stay inside the court and runout area.
#[test]
fn players_are_people() {
    for slope in [Vec2::ZERO, Vec2::new(0.03, -0.05)] {
        for (n, game) in games(slope).enumerate() {
            for p in 0..PLAYERS {
                let size = game.players()[p].size();
                let mut last: Option<Vec3> = None;
                for t in times(&game) {
                    let pose = game.pose(p, t);
                    for limb in pose.arms.iter().chain(&pose.legs) {
                        for (_, long) in limb {
                            assert!(*long < 1.06, "{n} p{p} at {t}: stretched {long}");
                        }
                    }
                    let hips = Vec3::from(pose.trunk.translation);
                    let world_hips = facing(p / 2) * hips;
                    let sand = game.sand_y(world_hips.x, world_hips.z);
                    let above = hips.y - sand;
                    assert!(
                        (0.48..1.75).contains(&(above / size)),
                        "{n} p{p} at {t}: hips above {above} (size {size})"
                    );
                    assert!(
                        hips.x < -0.25 && hips.x > -10.5 && hips.z.abs() < 5.5,
                        "{n} p{p} at {t}: out of bounds {hips}"
                    );
                    for shoe in pose.shoes {
                        let ankle = Vec3::from(shoe.translation);
                        let w_ankle = facing(p / 2) * ankle;
                        let a_sand = game.sand_y(w_ankle.x, w_ankle.z);
                        assert!(
                            ankle.y - a_sand > 0.85 * ANKLE_M * size,
                            "{n} p{p} at {t}: ankle {ankle} vs sand {a_sand}"
                        );
                        assert!(
                            hips.distance(ankle) < 1.06 * LEG_M * size + 0.1,
                            "{n} p{p} at {t}: leg too long"
                        );
                    }
                    if let Some(prev) = last {
                        let speed = hips.distance(prev) / STEP_S;
                        assert!(speed < 7.5, "{n} p{p} at {t}: hip speed {speed}");
                    }
                    last = Some(hips);
                }
            }
        }
    }
}

/// Smooth motion across the entire loop and wrap boundary.
#[test]
fn nothing_jumps() {
    let parts = |p: &motion::Posed| {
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
    let game = Game::new(777, crowd(), Vec2::new(0.02, -0.02));
    let fine = 1.0 / 240.0;
    let steps = (game.period() / fine) as usize + 30;
    for p in 0..PLAYERS {
        let mut last = game.pose(p, 0.0);
        for k in 1..steps {
            let t = k as f32 * fine;
            let now = game.pose(p, t);
            for (i, (a, b)) in parts(&last).iter().zip(parts(&now)).enumerate() {
                let speed = a.distance(b) / fine;
                assert!(speed < 16.0, "p{p} part {i} at {t}: {speed} m/s");
            }
            last = now;
        }
    }
}

/// Feet stay planted during ground steps, and players lift both feet off the sand on spikes.
#[test]
fn planted_feet_do_not_slide() {
    let game = Game::new(42, crowd(), Vec2::ZERO);
    let mut saw_airborne_spike = false;
    for p in 0..PLAYERS {
        let size = game.players()[p].size();
        let (mut planted, mut total) = (0usize, 0usize);
        let mut last = game.pose(p, 0.0);
        for t in times(&game).skip(1) {
            let now = game.pose(p, t);
            let still = [0, 1].map(|k| {
                let ankle = |pose: &motion::Posed| Vec3::from(pose.shoes[k].translation);
                ankle(&last).distance(ankle(&now)) < 2e-3
            });
            planted += usize::from(still[0] || still[1]);
            total += 1;
            if now.shoes[0].translation.y > ANKLE_M * size + 0.15
                && now.shoes[1].translation.y > ANKLE_M * size + 0.15
            {
                saw_airborne_spike = true;
            }
            last = now;
        }
        assert!(planted > total * 7 / 10, "p{p}: {planted} / {total}");
    }
    assert!(saw_airborne_spike, "expected at least one airborne spike");
}

/// Every shot triggers its hit sound once per loop at any frame rate, and nothing while paused.
#[test]
fn each_hit_is_heard_once() {
    let game = Game::new(19, crowd(), Vec2::ZERO);
    for rate in [24.0_f32, 60.0, 144.0] {
        let n = (game.period() * rate).round() as usize;
        let mut heard = 0;
        for k in 0..n {
            let [a, b] = [k, k + 1].map(|k| k as f32 * game.period() / n as f32);
            if let Some((_, at)) = game.noise(a, b) {
                heard += 1;
                assert!(at.distance(game.ball(b)) < 1.5);
            }
        }
        assert_eq!(heard, game.shots().len(), "at {rate} Hz");
    }
    assert!(game.noise(3.0, 3.0).is_none());
}

#[test]
fn court_and_ball_meshes_are_valid() {
    let solid = court_solid_mesh(Vec2::new(0.02, -0.02));
    assert!(solid.count_vertices() > 100);
    let net = court_net_mesh();
    assert_eq!(net.count_vertices(), 6);
    assert!(net.attribute(Mesh::ATTRIBUTE_UV_0).is_some());
    let ball = volleyball_mesh();
    assert!(ball.count_vertices() > 100);
}
