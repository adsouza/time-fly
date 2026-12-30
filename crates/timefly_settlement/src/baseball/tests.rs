use super::*;
use timefly_core::settlement::city::Surface;
use timefly_core::settlement::city::civic::HomePlate;
use timefly_core::settlement::layout::OrientedRect;
use timefly_geom::people::figure::LEG_M;
use timefly_geom::people::motion::ANKLE_M;
use timefly_geom::people::{Logo, Look, Skins};

const STEP_S: f32 = 1.0 / 60.0;

fn field(half: [f64; 2], corner: HomePlate) -> Ground {
    Ground {
        rect: OrientedRect {
            centre: [420.0, -310.0],
            half,
            yaw: 0.4,
        },
        surface: Surface::Pitch,
        verge_m: 0.0,
        marks: Some(Marks::Ball(corner)),
    }
}

const NEAR_LEFT: HomePlate = HomePlate {
    far_end: false,
    right: false,
};

fn full() -> Diamond {
    Diamond::new(&field([48.0, 45.0], NEAR_LEFT)).unwrap()
}

fn youth() -> Diamond {
    Diamond::new(&field([28.0, 25.0], NEAR_LEFT)).unwrap()
}

/// Games on both sizes of field, of children and of grown-ups.
fn some() -> impl Iterator<Item = Game> {
    let on = [full(), youth()];
    (0..10).map(move |k| Game::new(k * 7919, &on[k as usize % 2]))
}

/// The time at which it is `at` within its round.
fn when(game: &Game, at: f32) -> f32 {
    at - game.start
}

fn times(game: &Game, step: f32) -> impl Iterator<Item = f32> + use<> {
    let n = (game.period / step) as usize + 2;
    (0..n).map(move |k| k as f32 * step)
}

/// Every pitch goes over the plate between the knees and the chest and into the catcher's glove,
/// and every one is thrown back into the pitcher's.
#[test]
fn every_pitch_is_a_strike_and_comes_back() {
    for (n, game) in some().enumerate() {
        assert_eq!(game.pitches.len(), 6);
        for (k, p) in game.pitches.iter().enumerate() {
            let flies = p.caught - p.release;
            let over = (0..=400)
                .map(|j| game.ball(when(&game, p.release + flies * j as f32 / 400.0)))
                .find(|b| b.x <= 0.0)
                .expect("it gets to the plate");
            assert!(over.z.abs() < 0.216 + kit::BALL_M, "{n} {k}: {over}");
            let high = over.y / game.size;
            assert!((0.45..1.15).contains(&high), "{n} {k}: {over}");
            let glove = |who: usize, t: f32| game.pose(who, t, Vec3::ZERO).glove;
            for (who, at) in [(CATCHER, p.caught), (PITCHER, p.back)] {
                let t = when(&game, at);
                let (ball, glove) = (game.ball(t), glove(who, t));
                let off = ball.distance(glove.translation.into());
                assert!(off < 0.13, "{n} {k} {who}: {off}");
                // Into the pocket, not the back of the glove.
                let came = (game.ball(t - 0.05) - ball).normalize();
                let faces = glove.rotation * Vec3::Z;
                assert!(came.dot(faces) > 0.7, "{n} {k} {who}: {came} {faces}");
            }
            let way = p.returns[1] - p.returns[0];
            assert!(way.x > 9.0 * game.size, "{way}");
            let speed = way.length() / (p.back - p.thrown);
            assert!((9.0..21.0).contains(&speed), "{speed} m/s");
        }
    }
}

/// The ball is never on the bat: a batter swings over it or under it, and does so at the third
/// strike at the latest.
#[test]
fn batters_miss() {
    let (mut swung, mut taken) = (0, 0);
    for (n, game) in some().enumerate() {
        for p in &game.pitches {
            let batter = game.players.len() - BATTERS + p.batter;
            assert_eq!(game.players[batter].who.role, Role::Batter);
            let mut fastest: f32 = 0.0;
            let mut last: Option<Vec3> = None;
            for j in 0..200 {
                let t = when(&game, p.release + (p.caught - p.release) * j as f32 / 200.0);
                let (ball, bat) = (game.ball(t), game.pose(batter, t, Vec3::ZERO).bat);
                let local = bat.inverse() * ball;
                let long = 0.72 * game.size;
                let off = local.distance(Vec3::X * local.x.clamp(-0.2, long));
                assert!(off > 0.085, "{n} {}: {off} at {ball}", p.strike);
                let tip = bat * (Vec3::X * long);
                if let Some(last) = last {
                    let speed = tip.distance(last) / (p.caught - p.release) * 200.0;
                    fastest = fastest.max(speed);
                }
                last = Some(tip);
            }
            if p.swing.is_some() {
                assert!((9.0..45.0).contains(&fastest), "{n}: {fastest} m/s");
                swung += 1;
            } else {
                assert!(fastest < 6.0 && p.strike < 2, "{n}: {fastest} m/s");
                taken += 1;
            }
        }
    }
    assert!(swung > taken && taken > 5, "{swung} {taken}");
}

/// The ball never jumps, nor goes through the ground.
#[test]
fn the_ball_is_always_somewhere() {
    let fine = 1.0 / 240.0;
    for (n, game) in some().enumerate() {
        let mut last = game.ball(0.0);
        for t in times(&game, fine).skip(1) {
            let now = game.ball(t);
            let speed = now.distance(last) / fine;
            assert!(
                speed < 40.0,
                "{n} at {}: {speed} m/s, {last} {now}",
                game.within(t)
            );
            assert!(now.y > 0.2 * game.size, "{n} at {}: {now}", game.within(t));
            last = now;
        }
    }
}

/// Nobody's arm or leg is stretched and no foot goes through the ground.
#[test]
fn players_are_people() {
    for (n, game) in some().enumerate() {
        for t in times(&game, STEP_S) {
            let at = game.within(t);
            let sees = game.sees(t);
            for (k, player) in game.players.iter().enumerate() {
                let (size, role) = (player.who.size(), player.who.role);
                let p = game.pose(k, t, sees).body;
                for limb in p.arms.iter().chain(&p.legs) {
                    for (_, long) in limb {
                        assert!(*long < 1.08, "{n} {role:?} at {at}: {long}");
                    }
                }
                let hips = Vec3::from(p.trunk.translation);
                assert!((0.33..0.98).contains(&(hips.y / size)), "{role:?} {hips}");
                for shoe in p.shoes {
                    let ankle = Vec3::from(shoe.translation);
                    assert!(ankle.y > 0.9 * ANKLE_M * size, "{role:?} {ankle}");
                    assert!(hips.distance(ankle) < 1.05 * LEG_M * size + 0.1);
                }
            }
        }
    }
}

/// Everything moves on from frame to frame, also where the round begins again.
#[test]
fn nothing_jumps() {
    let fine = 1.0 / 240.0;
    let parts = |h: &Held| {
        let p = &h.body;
        let at = |i: &Isometry3d| Vec3::from(i.translation);
        [
            at(&p.trunk),
            at(&p.arms[0][1].0),
            at(&p.arms[1][1].0),
            at(&p.legs[0][1].0),
            at(&p.legs[1][1].0),
            at(&p.shoes[0]),
            at(&p.shoes[1]),
            at(&h.glove),
            at(&h.bat),
        ]
    };
    for (n, game) in some().take(6).enumerate() {
        for (k, player) in game.players.iter().enumerate() {
            let role = player.who.role;
            let mut last = game.pose(k, 0.0, game.sees(0.0));
            for t in times(&game, fine).skip(1) {
                let now = game.pose(k, t, game.sees(t));
                let at = game.within(t);
                for (i, (a, b)) in parts(&last).iter().zip(parts(&now)).enumerate() {
                    let speed = a.distance(b) / fine;
                    let most = if i < 7 { 13.0 } else { 17.0 };
                    assert!(speed < most, "{n} {role:?} part {i} at {at}: {speed} m/s");
                }
                let turn =
                    |a: Isometry3d, b: Isometry3d| a.rotation.angle_between(b.rotation) / fine;
                if player.who.role == Role::Pitcher || player.who.role == Role::Fielder {
                    assert!(
                        turn(last.glove, now.glove) < 30.0,
                        "{n} {role:?} glove at {at}"
                    );
                }
                let nods = last.body.neck.angle_between(now.body.neck) / fine;
                assert!(nods < 24.0, "{n} {role:?} at {at}: {nods}");
                last = now;
            }
        }
    }
}

/// They keep out of each other's way, and stay on the field.
#[test]
fn nobody_bumps_into_anybody() {
    for (n, game) in some().enumerate() {
        let diamond = [full(), youth()][n % 2];
        for t in times(&game, 0.1) {
            let spots: Vec<Vec2> = (0..game.players.len()).map(|k| game.spot(k, t)).collect();
            for (i, a) in spots.iter().enumerate() {
                let [first, third] = [a.x + a.y, a.x - a.y].map(|m| m * FRAC_1_SQRT_2);
                for (on, side) in [first, third].into_iter().zip(diamond.sides_m) {
                    assert!(on > 0.6 - diamond.behind_m && on < side - 1.0, "{n}: {a}");
                }
                for (j, b) in spots.iter().enumerate().skip(i + 1) {
                    let roles = [i, j].map(|k| game.players[k].who.role);
                    let apart = a.distance(*b) / game.size;
                    assert!(apart > 0.8, "{n} {roles:?} at {}: {apart}", game.within(t));
                }
            }
        }
    }
}

/// Each sound is heard once a round, at any frame rate.
#[test]
fn each_catch_is_heard_once() {
    let game = Game::new(11, &full());
    let swings = game.pitches.iter().filter(|p| p.swing.is_some()).count();
    for rate in [24.0, 60.0, 144.0] {
        let n = (game.period * rate).round() as usize;
        let mut heard = [0; 3];
        for k in 0..n {
            let [a, b] = [k, k + 1].map(|k| k as f32 * game.period / n as f32);
            if let Some((noise, _)) = game.noise(a, b) {
                heard[noise as usize] += 1;
            }
        }
        assert_eq!(heard, [6, 6, swings], "at {rate}");
    }
    assert!(game.noise(4.0, 4.0).is_none(), "nothing while it is paused");
}

/// Home plate is where the paint has it, in from its own corner, with the mound toward the middle
/// of the field and first base on the right.
#[test]
fn diamonds_lie_as_they_are_painted() {
    for (far_end, right) in [(false, false), (true, false), (false, true), (true, true)] {
        let ground = field([48.0, 45.0], HomePlate { far_end, right });
        let d = Diamond::new(&ground).unwrap();
        assert_eq!(d.scale, 1.0);
        let local = |p: Vec2| ground.rect.to_local(d.in_region(p).x, d.in_region(p).y);
        let sign = |far: bool| if far { 1.0 } else { -1.0 };
        let [u, v] = local(Vec2::ZERO);
        assert!((u - sign(far_end) * 42.0).abs() < 1e-3 && (v - sign(right) * 39.0).abs() < 1e-3);
        let [u, v] = local(Diamond::at(10.0, 10.0));
        assert!((u - sign(far_end) * 32.0).abs() < 1e-3 && (v - sign(right) * 29.0).abs() < 1e-3);
        // First base is along a side, to the right of the mound, as far as the field goes on.
        let first = local(Diamond::at(d.sides_m[0], 0.0));
        let third = local(Diamond::at(0.0, d.sides_m[1]));
        let on_edge =
            |p: [f64; 2]| (p[0].abs() - 48.0).abs() < 1e-2 || (p[1].abs() - 45.0).abs() < 1e-2;
        assert!(on_edge(first) && on_edge(third), "{first:?} {third:?}");
        let at = |p: Vec2| d.in_region(p) - d.home;
        let (ahead, right) = (at(Vec2::X), at(Vec2::Y));
        assert!(
            (ahead.perp_dot(right) - 1.0).abs() < 1e-6,
            "right of ahead, seen from above"
        );
    }
    assert_eq!(youth().scale, YOUTH);
    let bare = Ground {
        marks: None,
        ..field([48.0, 45.0], NEAR_LEFT)
    };
    assert!(Diamond::new(&bare).is_none());
}

/// Nine in the field on a large one; a small one has no far outfield to stand in.
#[test]
fn nine_are_in_the_field() {
    let count = |d: &Diamond| Game::new(5, d).players.len();
    assert_eq!(count(&full()), 9 + BATTERS + 1);
    let small = Diamond::new(&field([17.0, 16.5], NEAR_LEFT)).unwrap();
    assert!((8..=10).contains(&count(&small)), "{}", count(&small));
    let played = (0..200)
        .filter(|k| {
            Diamond {
                home: DVec2::new(f64::from(*k) * 91.0, 12.0),
                ..full()
            }
            .game()
            .is_some()
        })
        .count();
    assert!((95..145).contains(&played), "{played} of 200");
}

/// In a stadium the one team has Tijara Tides' logo on its shirts and the other Megawatt Mogul's,
/// once there are such shirts, and either may be in the field.
#[test]
fn companies_play_in_stadiums() {
    let on = |k: i32| Diamond {
        home: DVec2::new(f64::from(k) * 91.0, 12.0),
        scale: 0.8,
        ..full()
    };
    let mut in_the_field = [0; 2];
    for k in 0..20 {
        assert!(on(k).stadium_game(YearCe(1929.0)).is_none());
        let game = on(k).stadium_game(YearCe(1974.0)).unwrap();
        assert_eq!(game.size, 1.0);
        let logos = |at_bat: bool| {
            let team = game.players.iter().filter(move |p| match p.who.role {
                Role::Umpire => false,
                role => (role == Role::Batter) == at_bat,
            });
            team.map(|p| p.who.logo().unwrap()).collect::<Vec<_>>()
        };
        let (field, bat) = (logos(false), logos(true));
        assert_eq!((field.len(), bat.len()), (9, BATTERS));
        assert!(field.iter().all(|l| *l == field[0]) && bat.iter().all(|l| *l == bat[0]));
        let tides = usize::from(field[0] == Logo::TijaraTides);
        let other = [Logo::TijaraTides, Logo::MegawattMogul][tides];
        assert_eq!(
            (field[0], bat[0]),
            ([Logo::MegawattMogul, Logo::TijaraTides][tides], other)
        );
        in_the_field[tides] += 1;
    }
    assert!(in_the_field.iter().all(|n| *n > 3), "{in_the_field:?}");
    // The others have none.
    for player in some().flat_map(|g| g.players) {
        assert_eq!(player.who.logo(), None);
    }
}

/// Every shape has all its parts; there are left-handers, and children on youth fields only.
#[test]
fn players_differ() {
    let mut left = 0;
    let mut children = 0;
    for (n, game) in some().enumerate() {
        children += usize::from(game.size < 1.0);
        assert!(game.size == 1.0 || n % 2 == 1);
        for player in &game.players {
            left += usize::from(player.who.hand < 0.0);
            // Of another people they are the same but for their skin.
            let dark = player.who.shape(Skins::of([90, 100])).head.look;
            assert!(dark.tone >= 14, "{}", dark.tone);
            let shape = player.who.shape(Skins::EVERYONE);
            let tone = shape.head.look.tone;
            assert_eq!(shape.head.look, Look { tone, ..dark });
            assert_eq!(shape.bat.is_some(), player.who.role == Role::Batter);
            shape.map(|m| assert!(m.count_vertices() > 30));
        }
    }
    assert!(left > 5 && children > 0, "{left} {children}");
    assert!(kit::baseball().count_vertices() > 100);
}

/// The backstop stands behind the umpire and inside the field, higher than a tall man's reach.
#[test]
fn the_backstop_is_behind_home() {
    for d in [full(), youth()] {
        let parts = backstop::model(&d, |_| 0.0);
        let all = parts
            .iter()
            .flat_map(|p| p.solid.positions().iter().copied());
        let mut top = 0.0_f32;
        for p in all {
            let [first, third] = [p.x + p.z, p.x - p.z].map(|m| m * FRAC_1_SQRT_2);
            assert!(first.min(third) > 0.1 - d.behind_m, "{p}");
            top = top.max(p.y);
        }
        assert!((3.0..5.0).contains(&top), "{top}");
        assert!(parts.iter().any(|p| p.mesh.corners.len() > 6));
    }
}
