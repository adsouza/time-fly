use super::*;
use crate::people::figure::{BONES, Bone};
use crate::people::swimwear::SOLE_M;
use crate::people::{Skins, TONE_COUNT};
use bevy_math::{Isometry3d, Vec3};
use std::collections::HashSet;

const YEARS: [i32; 5] = [1929, 1950, 1974, 1991, 2026];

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

fn crowd(year: i32) -> Crowd {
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
        let who = one.design(crowd(2026));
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
        let who = one.design(crowd(2026));
        let elbow = |t: f32| {
            let pose = one.pose(who, t);
            [0, 1].map(|k| Vec3::from(pose.arms[k][1].0.translation))
        };
        for k in 0..4_500 {
            let t = k as f32 * DT;
            let (a, b) = (ends(&one, who, t), ends(&one, who, t + DT));
            for (a, b) in a.iter().zip(b) {
                let mps = a.distance(b) / DT;
                assert!(mps < 4.6, "{:?} at {t}: {mps} m/s", one.act);
            }
            for (a, b) in elbow(t).iter().zip(elbow(t + DT)) {
                let mps = a.distance(b) / DT;
                assert!(mps < 5.0, "{:?} elbow at {t}: {mps} m/s", one.act);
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
        let who = one.design(crowd(2026));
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
    use crate::people::Build;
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
            let expected = if year < 1940 { all } else { all / 2 };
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
                ..crowd(1950)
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
