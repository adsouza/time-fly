//! Those at home, over every kind of home and many seeds.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use bevy_math::Vec3;
use bevy_mesh::Mesh;
use timefly_core::deep_time::YearCe;
use timefly_geom::people::figure::BONES;
use timefly_geom::people::{Build, SHUT};

use super::{Doing, Person, Shape};
use crate::build_tests::{cases, made};

struct Home {
    year: YearCe,
    people: Vec<(Person, Shape)>,
    floors: Vec<f32>,
    /// The corners of all that is drawn facing up, that has a person near it.
    tops: Vec<[Vec3; 4]>,
}

fn homes() -> &'static [Home] {
    static HOMES: OnceLock<Vec<Home>> = OnceLock::new();
    HOMES.get_or_init(|| {
        let mut out = Vec::new();
        for case in cases() {
            for seed in 0..5 {
                let Some(home) = made(&case, seed * 7919 + 17) else {
                    continue;
                };
                let near = |at: Vec3| {
                    let close =
                        |p: &(Person, Shape)| Vec3::from(p.0.at.translation).distance(at) < 1.5;
                    home.people.iter().any(close)
                };
                let tops = (home.meshes.iter())
                    .flat_map(|(_, m)| tops(m))
                    .filter(|c| near(c.iter().sum::<Vec3>() / 4.0))
                    .collect();
                out.push(Home {
                    year: case.3.year,
                    tops,
                    people: home.people,
                    floors: home.spaces.iter().map(|s| s.y[0]).collect(),
                });
            }
        }
        out
    })
}

fn everyone() -> impl Iterator<Item = (&'static Home, &'static Person, &'static Shape)> {
    (homes().iter()).flat_map(|h| h.people.iter().map(move |(p, s)| (h, p, s)))
}

/// Moments (s) to look at them in.
fn moments() -> impl Iterator<Item = f32> {
    (0..90).map(|k| k as f32 * 0.37)
}

fn points(mesh: &Mesh) -> Vec<Vec3> {
    let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
    let at = at.as_float3().unwrap();
    at.iter().map(|p| Vec3::from(*p)).collect()
}

/// The faces with four corners that face up.
fn tops(mesh: &Mesh) -> Vec<[Vec3; 4]> {
    let at = points(mesh);
    let up = mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap();
    let up = up.as_float3().unwrap();
    (at.as_chunks::<4>().0.iter())
        .zip(up.iter().step_by(4))
        .filter(|(_, n)| n[1] > 0.9)
        .map(|(c, _)| *c)
        .collect()
}

#[test]
fn some_buildings_have_people_in_and_they_do_everything_there_is_to_do() {
    let lived_in = homes().iter().filter(|h| !h.people.is_empty()).count();
    let share = lived_in as f32 / homes().len() as f32;
    assert!((0.35..0.95).contains(&share), "{share}");
    let done: BTreeSet<Doing> = everyone().map(|(_, p, _)| p.doing).collect();
    let missing: Vec<Doing> = (Doing::ALL.into_iter())
        .filter(|d| !done.contains(d))
        .collect();
    // Few homes of these have a piano, or a set from before there were games.
    let rare = [Doing::Music, Doing::Watch];
    assert!(missing.iter().all(|d| rare.contains(d)), "{missing:?}");
}

/// Games came to television in the 1970s, and computers to homes in the 1980s.
#[test]
fn nobody_does_what_there_is_not_yet() {
    for (home, one, _) in everyone() {
        let since = match one.doing {
            Doing::Play => 1965.0,
            Doing::Type => 1984.0,
            Doing::Watch => 1930.0,
            Doing::Read => 1700.0,
            _ => continue,
        };
        assert!(
            home.year >= YearCe(since),
            "{:?} in {:?}",
            one.doing,
            home.year
        );
    }
}

#[test]
fn players_look_at_the_set() {
    for (_, one, _) in everyone().filter(|p| p.1.doing == Doing::Play) {
        let gaze = one.head.mind.rest;
        assert!(gaze.right.abs() < 0.6 && gaze.up.abs() < 0.5, "{gaze:?}");
    }
}

/// Arms are as long as arms are, and hands stay over the floor, before them.
#[test]
fn everyone_reaches_what_they_are_at() {
    for (_, one, _) in everyone() {
        for t in moments() {
            for (side, hand) in one.hands(t).into_iter().enumerate() {
                let way = [-1.0, 1.0][side];
                assert!(hand.x > 0.0 && hand.y > 0.0, "{:?} {hand}", one.doing);
                assert!(hand.z * way > -0.24, "{:?} {hand}", one.doing);
                for bone in BONES {
                    let (_, long) = one.arm(t, side, bone);
                    assert!((0.99..1.06).contains(&long), "{:?} {long}", one.doing);
                }
            }
        }
    }
}

/// They stand and sit on the floors of the home.
#[test]
fn nobody_sinks_into_the_floor_or_hovers() {
    for (home, one, shape) in everyone().filter(|p| !p.1.doing.in_bed()) {
        let lowest = (points(&shape.still).iter())
            .map(|p| (one.at * *p).y)
            .fold(f32::INFINITY, f32::min);
        let off = (home.floors.iter())
            .map(|y| lowest - y)
            .min_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap();
        // On the benches of a kang or a great stove their feet are off it.
        let low = points(&shape.still)
            .into_iter()
            .min_by(|a, b| a.y.total_cmp(&b.y));
        assert!(
            (-0.03..0.65).contains(&off),
            "{:?} {off} {low:?} {:?} {:?}",
            one.doing,
            one.at,
            one.head.look
        );
        let high = one.crown().y - lowest;
        assert!((0.6..2.0).contains(&high), "{:?} {high}", one.doing);
    }
}

/// Their legs lie on the seat and hang before it, and are not inside it.
#[test]
fn who_sits_has_their_legs_out_of_the_seat() {
    let mut sitting = 0;
    let mut worst = (0.0, None);
    for (home, one, shape) in everyone() {
        let hips = one.at * one.hips;
        if one.doing.in_bed() || one.hips.y < 0.3 || one.hips.y > 0.7 {
            continue;
        }
        sitting += 1;
        let under = |c: &&[Vec3; 4]| (hips.y - 0.25..hips.y).contains(&c[0].y);
        let seats: Vec<_> = home.tops.iter().filter(under).collect();
        let knees = (points(&shape.still).into_iter()).filter(|p| p.x > one.hips.x + 0.12);
        for p in knees.map(|p| one.at * p) {
            for c in &seats {
                let lo = c.iter().fold(c[0], |a, b| a.min(*b));
                let hi = c.iter().fold(c[0], |a, b| a.max(*b));
                let over = lo.x < p.x && p.x < hi.x && lo.z < p.z && p.z < hi.z;
                let deep = c[0].y - p.y;
                if over && deep > worst.0 {
                    let seat = (one.hips.y, one.at.inverse() * lo, one.at.inverse() * hi);
                    worst = (
                        deep,
                        Some((one.doing, one.head.look.build, home.year, seat)),
                    );
                }
            }
        }
    }
    assert!(sitting > 30, "{sitting}");
    assert!(worst.0 < 0.03, "{worst:?}");
}

#[test]
fn who_sleeps_has_shut_eyes_and_minds_no_fly() {
    let mut children = 0;
    for (_, one, _) in everyone() {
        let asleep = one.doing == Doing::Sleep;
        assert_eq!(one.head.look.lids == SHUT, asleep);
        if one.doing.in_bed() {
            // On their back, their crown level with their hips.
            let up = one.at.rotation * Vec3::X;
            assert!(up.y > 0.999);
            assert!((one.crown().y - (one.at * one.hips).y).abs() < 0.2);
        }
        if asleep {
            assert_eq!(one.head.mind.notices_m, 0.0);
        }
        let child = one.head.look.build == Build::Child;
        children += usize::from(child);
        assert!(!(child && matches!(one.doing, Doing::Cook | Doing::Roast)));
    }
    assert!(children > 3, "{children}");
}

/// What they eat goes from the bowl to the mouth and back.
#[test]
fn who_eats_gets_it_to_the_mouth() {
    let mut seen = 0;
    for (_, one, _) in everyone().filter(|p| p.1.doing == Doing::Eat) {
        seen += 1;
        let mouth = one.hips + one.head.neck + Vec3::new(0.12, 0.09, 0.0);
        let [mut near, mut far] = [f32::INFINITY, 0.0_f32];
        for t in moments() {
            let away = one.hands(t)[1].distance(mouth);
            near = near.min(away);
            far = far.max(away);
        }
        assert!(near < 0.16 && far > near + 0.03, "{near} {far}");
    }
    assert!(seen > 3, "{seen}");
}

/// They move, and in time with nobody else.
#[test]
fn everyone_moves() {
    for (_, one, _) in everyone() {
        let still = one.hands(0.0);
        let most = moments()
            .map(|t| one.hands(t)[1].distance(still[1]))
            .fold(0.0, f32::max);
        assert!(most > 0.004, "{:?} {most}", one.doing);
        // Never by leaps.
        for t in moments() {
            let [a, b] = [t, t + 1.0 / 60.0].map(|t| one.hands(t)[1]);
            assert!(a.distance(b) < 0.06, "{:?}", one.doing);
        }
    }
}
