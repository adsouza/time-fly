use super::*;
use crate::figure::{BONES, Bone};
use crate::swimwear::SOLE_M;
use crate::{Skins, TONE_COUNT};
use bevy_math::{Isometry3d, Vec3};
use std::collections::HashSet;
use timefly_core::deep_time::CalendarYear;

const YEARS: [CalendarYear; 5] = [
    CalendarYear(1929),
    CalendarYear(1950),
    CalendarYear(1974),
    CalendarYear(1991),
    CalendarYear::PRESENT,
];

/// Off a board this high over the water.
fn dive(high: f32, start: f32) -> Act {
    let board = Springboard { high, deck: 0.25 };
    Act::Dive { board, start }
}

/// Someone at each thing that is done, of a kind that does it.
fn everyone() -> Vec<Bather> {
    let acts = [
        (
            Act::Laps {
                long: 20.0,
                start: 0.3,
            },
            Kind::Swimmer,
        ),
        (Act::Round { radius: 1.6 }, Kind::Adult),
        (Act::Tread, Kind::Adult),
        (Act::Stand { deep: 0.8 }, Kind::Adult),
        (Act::Stand { deep: 0.4 }, Kind::Child),
        (Act::Stand { deep: 0.0 }, Kind::Adult),
        (Act::Splash { deep: 0.8 }, Kind::Child),
        (Act::Splash { deep: 0.4 }, Kind::Child),
        (Act::Float, Kind::Adult),
        (Act::Sit { high: 0.33 }, Kind::Adult),
        (Act::Sit { high: 0.33 }, Kind::Child),
        (Act::Bask, Kind::Basker),
        (Act::Watch, Kind::Guard),
        (dive(1.85, 0.0), Kind::Adult),
        (dive(3.25, 0.4), Kind::Adult),
    ];
    let one = |(act, kind), seed| Bather {
        at: Vec3::new(3.0, 1.55, -4.0),
        yaw: 0.7,
        act,
        kind,
        seed,
        since: Fashion::Fifties,
    };
    let all = acts.into_iter().enumerate();
    all.flat_map(|(k, how)| (0..6).map(move |n| one(how, (10 * k + n) as u64)))
        .collect()
}

fn crowd(year: CalendarYear) -> Crowd {
    Crowd {
        fashion: Fashion::of(year),
        skins: Skins::EVERYONE,
    }
}

/// Where someone's hands and ankles are, and their neck.
fn ends(one: &Bather, who: Design, t: f32) -> [Vec3; 5] {
    let (place, pose) = (one.place(t), one.pose(who, t));
    let end = |(at, long): (Isometry3d, f32), half: f32| at * (Vec3::X * half * long);
    let size = who.size();
    let hand = |k: usize| end(pose.arms[k][1], 0.3 * size);
    let foot = |k: usize| Vec3::from(pose.feet[k].translation);
    [hand(0), hand(1), foot(0), foot(1), pose.trunk * who.neck()].map(|at| place * at)
}

#[test]
fn limbs_keep_their_length() {
    for one in everyone() {
        let who = one.design(crowd(CalendarYear::PRESENT));
        for k in 0..60 {
            let pose = one.pose(who, 0.11 * k as f32);
            for (_, long) in (pose.arms.iter().chain(&pose.legs)).flatten() {
                assert!((long - 1.0).abs() < 0.01, "{:?} {long}", one.act);
            }
            // Each shin ends at its foot.
            for side in [0, 1] {
                let (at, long) = pose.legs[side][1];
                let shin = at * (Vec3::X * 0.41 * long * who.size());
                let foot = Vec3::from(pose.feet[side].translation);
                assert!(shin.distance(foot) < 1e-3, "{:?}", one.act);
            }
        }
    }
}

#[test]
fn nothing_jumps() {
    const DT: f32 = 0.01;
    for one in everyone() {
        let who = one.design(crowd(CalendarYear::PRESENT));
        let elbow = |t: f32| {
            let (place, pose) = (one.place(t), one.pose(who, t));
            [0, 1].map(|k| Vec3::from((place * pose.arms[k][1].0).translation))
        };
        // Whoever falls is fast.
        let most = if matches!(one.act, Act::Dive { .. }) {
            10.5
        } else {
            4.6
        };
        for k in 0..4_500 {
            let t = k as f32 * DT;
            let (a, b) = (ends(&one, who, t), ends(&one, who, t + DT));
            for (a, b) in a.iter().zip(b) {
                let mps = a.distance(b) / DT;
                assert!(mps < most, "{:?} at {t}: {mps} m/s", one.act);
            }
            for (a, b) in elbow(t).iter().zip(elbow(t + DT)) {
                let mps = a.distance(b) / DT;
                assert!(mps < most + 0.4, "{:?} elbow at {t}: {mps} m/s", one.act);
            }
        }
    }
}

/// A lap swimmer keeps to their half of the lane, swims the way they face, and gets to both ends.
#[test]
fn laps_stay_in_their_lane() {
    let one = Bather {
        at: Vec3::ZERO,
        yaw: 0.0,
        act: Act::Laps {
            long: 20.0,
            start: 0.3,
        },
        kind: Kind::Swimmer,
        seed: 3,
        since: Fashion::Fifties,
    };
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for k in 0..600 {
        let t = 0.1 * k as f32;
        let place = one.place(t);
        let at = Vec3::from(place.translation);
        (lo, hi) = (lo.min(at), hi.max(at));
        let ahead = Vec3::from(one.place(t + 0.05).translation) - at;
        assert!(
            ahead.normalize().dot(place.rotation * Vec3::X) > 0.99,
            "{t}"
        );
    }
    let most = Vec3::new(10.0, 0.0, moves::TURN_M);
    assert!(
        (hi - most).length() < 0.05 && (lo + most).length() < 0.05,
        "{lo} {hi}"
    );
}

/// Heads are over the water, and feet that stand on the floor are on it.
#[test]
fn nobody_drowns() {
    for one in everyone() {
        if matches!(one.act, Act::Dive { .. }) {
            continue;
        }
        let who = one.design(crowd(CalendarYear::PRESENT));
        let head = 0.33 * who.size();
        for k in 0..40 {
            let t = 0.17 * k as f32;
            let (place, pose) = (one.place(t), one.pose(who, t));
            let top = place * (pose.trunk * (who.neck() + pose.neck * Vec3::Y * head));
            let middle = place * (pose.trunk * (who.neck() + pose.neck * Vec3::Y * head / 2.0));
            let high = top.y.max(middle.y + head / 2.0) - one.at.y;
            assert!(high > 0.06, "{:?} {high}", one.act);
            if let Act::Stand { deep } | Act::Splash { deep } = one.act {
                for foot in pose.feet {
                    let sole = foot.translation.y - SOLE_M * who.size();
                    assert!((sole + deep).abs() < 0.02, "{:?} {sole}", one.act);
                }
            }
        }
    }
}

/// Everybody is decent: women and girls are covered up to the chest, or in two parts, and everyone
/// about the hips, in every year.
#[test]
fn everybody_wears_a_swimsuit() {
    use crate::Build;
    for year in YEARS {
        for kind in [
            Kind::Swimmer,
            Kind::Adult,
            Kind::Child,
            Kind::Basker,
            Kind::Guard,
        ] {
            let mut chests = 0;
            for k in 0..kind.count() {
                let who = Design {
                    kind,
                    k,
                    crowd: crowd(year),
                };
                let suit = who.suit();
                let covers = suit.covers();
                assert!(covers[0][0] == 0.0 && covers[0][1] > 0.1 && suit.legs() > 0.0);
                let chest = covers.iter().any(|[low, high]| *low < 0.6 && *high > 0.7);
                let look = who.look();
                assert!(chest || look.build != Build::Woman, "{who:?}");
                // In the wool of the twenties, men are too.
                chests += usize::from(chest);
            }
            let all = usize::from(kind.count());
            let expected = if year < CalendarYear(1940) {
                all
            } else {
                all / 2
            };
            assert_eq!(chests, expected, "{kind:?} {year}");
        }
    }
}

/// The suits change with the years, and the people do not.
#[test]
fn suits_follow_the_fashion() {
    let who = |year, k| Design {
        kind: Kind::Adult,
        k,
        crowd: crowd(year),
    };
    let suits = |year| (0..14).map(|k| who(year, k).suit()).collect::<Vec<_>>();
    for pair in YEARS.windows(2) {
        assert_ne!(suits(pair[0]), suits(pair[1]));
        for k in 0..14 {
            assert_eq!(who(pair[0], k).look().tone, who(pair[1], k).look().tone);
        }
    }
    assert_eq!(BONES, [Bone::Upper, Bone::Fore]);
}

/// They are of the peoples of their place, from the lightest to the darkest of them.
#[test]
fn skins_go_by_the_place() {
    let tones = |skins| -> HashSet<u8> {
        let at = |k| Design {
            kind: Kind::Adult,
            crowd: Crowd {
                skins,
                ..crowd(CalendarYear(1950))
            },
            k,
        };
        (0..Kind::Adult.count())
            .map(|k| at(k).look().tone)
            .collect()
    };
    let all = tones(Skins::EVERYONE);
    assert!(all.len() > 9 && all.iter().any(|t| *t < 2), "{all:?}");
    assert!(all.iter().any(|t| *t >= TONE_COUNT - 2), "{all:?}");
    let few = tones(Skins::of([70, 100]));
    assert!(few.len() > 2 && few.iter().all(|t| *t >= 10), "{few:?}");
    // Two peoples, and nobody between them.
    let two = tones(Skins([([0, 20], 1), ([80, 100], 1), ([0, 100], 0)]));
    assert!(two.iter().any(|t| *t < 4) && two.iter().any(|t| *t > 11));
    assert!(two.iter().all(|t| !(4..12).contains(t)), "{two:?}");
}

/// Ten divers at each height of board that the city's pools have.
fn divers() -> impl Iterator<Item = (Bather, Springboard)> {
    [1.65, 1.85, 3.25].into_iter().flat_map(|high| {
        (0..10).map(move |seed| {
            let board = Springboard { high, deck: 0.25 };
            let one = Bather {
                at: Vec3::ZERO,
                yaw: 0.0,
                act: Act::Dive { board, start: 0.0 },
                kind: Kind::Adult,
                seed,
                since: Fashion::Fifties,
            };
            (one, board)
        })
    })
}

/// They only fall as fast as anybody does, and never leap from one part of the round to the next.
#[test]
fn divers_move_like_people() {
    const DT: f32 = 0.01;
    for (one, board) in divers() {
        let who = one.design(crowd(CalendarYear(1950)));
        let fall = (3.2_f32.powi(2) + 2.0 * 9.81 * (board.high + 0.9)).sqrt();
        let round = board.round_s();
        assert!((20.0..40.0).contains(&round), "{round} s");
        for k in 0..(round / DT) as usize + 5 {
            let t = k as f32 * DT;
            let near_the_leap = (t - board.splash_s()).abs() < 2.4;
            let most = if near_the_leap { fall + 5.0 } else { 4.6 };
            for (n, (a, b)) in ends(&one, who, t)
                .iter()
                .zip(ends(&one, who, t + DT))
                .enumerate()
            {
                let mps = a.distance(b) / DT;
                assert!(mps < most, "{one:?} {n} at {t} of {round}: {mps} m/s");
            }
        }
    }
}

/// They walk on the deck and on the board, not in them, and go in head or feet first where the
/// splash is.
#[test]
fn divers_stay_on_the_board_until_they_leap() {
    for (one, board) in divers() {
        let who = one.design(crowd(CalendarYear(1974)));
        let leap = board.splash_s() - 1.0;
        for k in 0..400 {
            let t = leap * k as f32 / 400.0;
            let at = Vec3::from(one.place(t).translation);
            let floor = if at.x > -dive::BACK_M && at.z.abs() < 0.3 {
                board.high
            } else {
                board.deck
            };
            for foot in one.pose(who, t).feet {
                let sole = (one.place(t) * foot).translation;
                let over = sole.y - SOLE_M * who.size() - floor;
                let climbing =
                    at.y > board.deck + 0.01 && (at.y < board.high - 0.01 || at.x < -dive::BACK_M);
                assert!(over > -0.03 || climbing, "{one:?} {over} at {t}");
                assert!(over < 1.0 || climbing, "{one:?} {over} at {t}");
            }
        }
        let t = board.splash_s();
        let lowest = |t: f32| {
            let low = ends(&one, who, t).map(|p| p.y);
            low.into_iter().fold(f32::MAX, f32::min)
        };
        assert!(lowest(t - 0.1) > 0.0 && lowest(t + 0.1) < 0.0, "{one:?}");
        let wet = one.pose(who, t + 0.2).drops;
        let at = one.place(t + 0.2) * wet.0;
        assert!((at.x - board.splash_x()).abs() < 0.01 && at.y > 0.1, "{at}");
        assert!(wet.1 > 1.0 && one.pose(who, t - 0.2).drops.1 == 0.0);
    }
}
