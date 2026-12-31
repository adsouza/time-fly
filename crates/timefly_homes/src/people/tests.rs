//! Those at home and in the shops, over every kind of either and many seeds.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use bevy_math::{Vec3, Vec3Swizzles};
use bevy_mesh::{Mesh, VertexAttributeValues};
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::world_parts::WorldPart;
use timefly_geom::people::figure::BONES;
use timefly_geom::people::{Baby, Build, SHUT};
use timefly_wording::books::{Binding, Print};
use timefly_wording::newspapers::opens_from_right;

use super::campfire::campfire;
use super::{CUTS, Doing, Noise, Person, Prop, Shape};
use crate::build::Hour;
use crate::build_tests::{cases, made};
use crate::market::tests::opened;
use crate::shop::{FLOOR_Y, Shop, Trade, shop_room};
use crate::style::Place;

/// What is done only by those who work in a shop.
const WORK: [Doing; 6] = [
    Doing::Serve,
    Doing::Trim,
    Doing::Treat,
    Doing::Hammer,
    Doing::Chop,
    Doing::Throw,
];

struct Home {
    year: YearCe,
    people: Vec<(Person, Shape)>,
    floors: Vec<f32>,
    /// The corners of all that is drawn facing up, that has a person near it.
    tops: Vec<[Vec3; 4]>,
}

/// What `make` makes of each of `all`, in order, a thread for each: they take a while, and every
/// test waits for them.
fn side_by_side<T: Sync, R: Send>(all: &[T], make: impl Fn(usize, &T) -> Vec<R> + Sync) -> Vec<R> {
    std::thread::scope(|threads| {
        let make = &make;
        let making: Vec<_> = (all.iter().enumerate())
            .map(|(n, one)| threads.spawn(move || make(n, one)))
            .collect();
        (making.into_iter())
            .flat_map(|made| made.join().unwrap())
            .collect()
    })
}

fn homes() -> &'static [Home] {
    static HOMES: OnceLock<Vec<Home>> = OnceLock::new();
    HOMES.get_or_init(|| {
        side_by_side(&cases(), |_, case| {
            (0..5)
                .filter_map(|seed| made(case, seed * 7919 + 17))
                .map(|home| Home {
                    year: case.3.year,
                    tops: near(home.meshes.iter().map(|m| &m.1), &home.people),
                    people: home.people,
                    floors: home.spaces.iter().map(|s| s.y[0]).collect(),
                })
                .collect()
        })
    })
}

/// The shops of every trade in a few years, with who is in them.
fn shops() -> &'static [(Trade, Home)] {
    static SHOPS: OnceLock<Vec<(Trade, Home)>> = OnceLock::new();
    SHOPS.get_or_init(|| {
        side_by_side(&Trade::ALL, |n, &trade| {
            let (n, mut out) = (n as u32, Vec::new());
            for (k, year) in (0..).zip([1857.0, 1929.0, 1991.0, 2026.0]) {
                let seed = n + k;
                let shop = Shop {
                    trade,
                    width: 4.6 + 0.9 * (seed % 5) as f32,
                    part: [
                        WorldPart::NorthernEurope,
                        WorldPart::China,
                        WorldPart::MiddleEast,
                    ][seed as usize % 3],
                    lat_lon: [40.0, 0.0],
                    year: YearCe(year),
                    seed: (n * 4 + k + 1_u32).wrapping_mul(0x9e37_79b9),
                    joke: None,
                };
                let night = [0.0, 1.0][seed as usize % 2];
                let room = shop_room(&shop, Hour { night, gain: 1.0 });
                let home = Home {
                    year: shop.year,
                    tops: near(room.meshes.iter().map(|m| &m.1), &room.people),
                    people: room.people,
                    floors: vec![FLOOR_Y],
                };
                out.push((trade, home));
            }
            // Before their fronts had glass.
            let open = opened(trade);
            out.extend(open.into_iter().map(|(year, room)| {
                let home = Home {
                    year,
                    tops: near(room.meshes.iter().map(|m| &m.1), &room.people),
                    people: room.people,
                    floors: room.spaces.iter().map(|s| s.y[0]).collect(),
                };
                (trade, home)
            }));
            out
        })
    })
}

/// The camps of foragers, with who is round their fires.
fn camps() -> &'static [Home] {
    static CAMPS: OnceLock<Vec<Home>> = OnceLock::new();
    CAMPS.get_or_init(|| {
        let of = |(place, seed, shelters): (Place, u32, usize)| Home {
            year: place.year,
            people: campfire(&place, seed, shelters, &|_| 0.0).people,
            floors: vec![0.0],
            tops: Vec::new(),
        };
        super::campfire::tests::camps().map(of).collect()
    })
}

/// The faces of `meshes` that face up near someone.
fn near<'a>(meshes: impl Iterator<Item = &'a Mesh>, people: &[(Person, Shape)]) -> Vec<[Vec3; 4]> {
    let close = |c: &[Vec3; 4]| {
        let at = c.iter().sum::<Vec3>() / 4.0;
        let near = |p: &(Person, Shape)| Vec3::from(p.0.at.translation).distance(at) < 1.5;
        people.iter().any(near)
    };
    meshes.flat_map(tops).filter(close).collect()
}

fn everyone() -> impl Iterator<Item = (&'static Home, &'static Person, &'static Shape)> {
    (homes().iter())
        .chain(shops().iter().map(|s| &s.1))
        .chain(camps())
        .flat_map(|h| h.people.iter().map(move |(p, s)| (h, p, s)))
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
fn some_homes_have_people_in_and_with_the_camps_they_do_everything_there_is_to_do() {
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
        let hips = one.hips;
        if one.doing.in_bed() || hips.y < 0.3 || hips.y > 0.7 {
            continue;
        }
        sitting += 1;
        // As they see it: in line with the seat, whichever way that is turned.
        let own = one.at.inverse();
        let seats: Vec<_> = (home.tops.iter())
            .map(|c| c.map(|p| own * p))
            .filter(|c| (hips.y - 0.25..hips.y).contains(&c[0].y))
            .map(|c| (c.map(|p| p.xz()), c[0].y))
            .collect();
        for p in (points(&shape.still).into_iter()).filter(|p| p.x > hips.x + 0.12) {
            for (c, top) in &seats {
                let lo = c.iter().fold(c[0], |a, b| a.min(*b));
                let hi = c.iter().fold(c[0], |a, b| a.max(*b));
                let over = lo.x < p.x && p.x < hi.x && lo.y < p.z && p.z < hi.y;
                let deep = top - p.y;
                if over && deep > worst.0 {
                    let what = (one.doing, one.head.look.build, home.year);
                    worst = (deep, Some((what, hips.y, lo, hi, *top)));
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
        assert!(!(child && WORK.contains(&one.doing)), "{:?}", one.doing);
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

/// Each shop has someone who works there, as its trade has it, and most have customers.
#[test]
fn shops_have_people_at_their_work() {
    let (mut bought, mut idle) = (0, Vec::new());
    for (trade, shop) in shops() {
        let does = |doings: &[Doing]| (shop.people.iter()).any(|p| doings.contains(&p.0.doing));
        let works = [WORK.as_slice(), &[Doing::Cook, Doing::Type, Doing::Write]].concat();
        if !does(&works) {
            idle.push((trade, shop.year.0 as i32));
        }
        bought += usize::from(does(&[
            Doing::Wait,
            Doing::Browse,
            Doing::Eat,
            Doing::Groomed,
        ]));
        for (doing, by) in [
            (Doing::Trim, Trade::Barber),
            (Doing::Treat, Trade::Surgery),
            (Doing::Throw, Trade::Potter),
        ] {
            assert!(!does(&[doing]) || *trade == by, "{doing:?} at {trade:?}");
        }
        // Whoever sits in the big chair is seen to, and the other way about.
        assert_eq!(does(&[Doing::Trim]), does(&[Doing::Groomed]));
        assert_eq!(does(&[Doing::Treat]), does(&[Doing::Treated]));
        let room = |k: usize| Vec3::from(shop.people[k].0.at.translation).with_y(0.0);
        for a in 0..shop.people.len() {
            for b in 0..a {
                assert!(room(a).distance(room(b)) > 0.4, "{trade:?}");
            }
        }
    }
    assert!(idle.len() * 20 < shops().len(), "{idle:?}");
    assert!(bought * 2 > shops().len(), "{bought} of {}", shops().len());
}

/// The scissors go round the head in the chair, and never into it.
#[test]
fn barbers_cut_hair_and_not_heads() {
    let mut cuts = 0;
    for (_, shop) in shops() {
        let who = |doing| shop.people.iter().find(|p| p.0.doing == doing);
        let (Some((by, _)), Some((of, _))) = (who(Doing::Trim), who(Doing::Groomed)) else {
            continue;
        };
        cuts += 1;
        assert_ne!(of.head.look.build, Build::Woman);
        let head = of.at * (of.hips + of.head.neck) + Vec3::Y * 0.13;
        for t in moments() {
            let hand = by.at * by.hands(t)[1];
            let off = hand.distance(head);
            assert!((0.13..0.42).contains(&off), "{off} {t}");
        }
    }
    assert!(cuts > 2, "{cuts}");
}

#[test]
fn smiths_hammer_the_iron_and_not_themselves() {
    let mut smiths = 0;
    let all = shops().iter().flat_map(|(_, shop)| &shop.people);
    for (by, shape) in all.filter(|p| p.0.doing == Doing::Hammer) {
        smiths += 1;
        let hammer = points(shape.held.as_ref().unwrap());
        // Its head is the far end of it.
        let far: Vec<Vec3> = hammer.into_iter().filter(|p| p.x > 0.2).collect();
        let face = by.hips + by.head.neck + Vec3::Y * 0.13;
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for t in (0..400).map(|k| 0.03 * k as f32) {
            let held = by.held_at(t);
            let foot = far.iter().map(|p| held * *p);
            let foot = foot.min_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
            (low, high) = (low.min(foot.y), high.max(foot.y));
            let clear = far.iter().map(|p| (held * *p).distance(face));
            assert!(clear.fold(f32::MAX, f32::min) > 0.14, "{t}");
        }
        // The iron lies on the anvil, whose top is at 0.76 m.
        let gap = low - 0.76;
        assert!((0.0..0.06).contains(&gap), "{gap}");
        assert!(high - low > 0.4, "{low} to {high}");
    }
    assert!(smiths > 0);
}

#[test]
fn work_is_heard_when_the_blow_lands() {
    let step = 1.0 / 60.0;
    let mut heard = [0; 3];
    for (_, shop) in shops() {
        for (one, _) in &shop.people {
            let hand = |t: f32| one.hands(t)[1].y;
            for k in 1..1_800 {
                let t = 5.0 + k as f32 * step;
                let Some(noise) = one.noise(t - step, t) else {
                    continue;
                };
                heard[noise as usize] += 1;
                let of = match noise {
                    Noise::Anvil => Doing::Hammer,
                    Noise::Cleaver => Doing::Chop,
                    Noise::Snip => Doing::Trim,
                };
                assert_eq!(one.doing, of);
                if noise != Noise::Snip {
                    // Down now, and well up a moment ago.
                    assert!(hand(t) - hand(t + 0.1) < 0.02, "{noise:?} {t}");
                    assert!(hand(t - 0.18) - hand(t) > 0.1, "{noise:?} {t}");
                }
            }
        }
    }
    assert!(heard.iter().all(|n| *n > 20), "{heard:?}");
}

#[test]
fn butchers_dice_joints_and_take_the_next_from_the_pile() {
    const STEP_S: f32 = 1.0 / 30.0;
    let mut butchers = 0;
    for (_, shop) in shops() {
        for (one, shape) in &shop.people {
            assert_eq!(shape.joint.is_some(), one.doing == Doing::Chop);
            if shape.joint.is_none() {
                continue;
            }
            butchers += 1;
            let (mut fresh, mut blows, mut most) = (0, 0, 0);
            // Twice through, and then some.
            for k in 1..1_650 {
                let t = k as f32 * STEP_S;
                let ((was, _), (is, size)) = (one.joint_at(t - STEP_S), one.joint_at(t));
                let step = was.translation.distance(is.translation);
                let turn = was.rotation.angle_between(is.rotation);
                let cuts = (0..CUTS).filter_map(|k| one.cut_at(t, k));
                let cuts: Vec<Vec3> = cuts.map(|(at, _)| at.translation.into()).collect();
                most = most.max(cuts.len());
                let [left, right] = one.hands(t);
                if step > 0.04 {
                    // The one on the tray is gone in the heap, and this one was on the pile.
                    fresh += 1;
                    assert!(cuts.is_empty() && size == 1.0, "{t}");
                    continue;
                }
                assert!(turn < 0.12, "{t}: {turn}");
                if step > 1e-4 {
                    // It never moves by itself.
                    assert!(left.distance(is * Vec3::ZERO) < 0.22, "{t}: {left}");
                }
                if one.noise(t - STEP_S, t).is_none() {
                    continue;
                }
                blows += 1;
                assert!(step < 1e-4 && turn < 5e-3, "{t}: it moves as it is cut");
                let held = one.held_at(t);
                let across = held.rotation * Vec3::Z;
                assert!(
                    (right - left).dot(across) > 0.04,
                    "{t}: the hand is in the way"
                );
                let off = |cut: &Vec3| (*cut - right).dot(across).abs();
                let under = cuts.iter().filter(|cut| off(cut) < 0.002).count();
                assert!(under > 0, "{t}: no cut under the blade");
            }
            assert!(fresh >= 2 && blows >= 28, "{fresh} {blows}");
            assert_eq!(most, CUTS);
        }
    }
    assert!(butchers > 0);
}

/// Newspapers are read by grown-ups, once their region has them, and books still are.
#[test]
fn some_read_newspapers_where_there_are_any() {
    let (mut papers, mut books, mut front) = (0, 0, BTreeSet::new());
    for (home, one, shape) in everyone().filter(|p| p.1.doing == Doing::Read) {
        let words = shape.words.as_ref();
        let Some(words) = words.filter(|w| matches!(w.print, Print::News(_))) else {
            assert_eq!(one.held, Some(Prop::Book));
            books += 1;
            continue;
        };
        papers += 1;
        assert_eq!(one.held, Some(Prop::Newspaper));
        assert!(home.year >= YearCe(1750.0), "{:?}", home.year);
        assert_ne!(one.head.look.build, Build::Child);
        // Its name, its headline and the one inside, each on two triangles.
        let at = points(&words.mesh);
        assert_eq!(at.len(), 12);
        let normals = words.mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap();
        let ahead = (normals.as_float3().unwrap().iter())
            .filter(|n| n[0] > 0.5)
            .count();
        assert_eq!(ahead, 8, "two are for others to read");
        let Some(VertexAttributeValues::Float32x2(uv)) = words.mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("no place on the sheet");
        };
        front.insert(uv.iter().map(|uv| (uv[0] * 8.0) as u32).sum::<u32>());
        // Both hands are on it, whatever they do.
        for t in moments() {
            let held = one.held_at(t);
            let spread = at.iter().map(|p| held * *p);
            let [lo, hi] = spread.fold([Vec3::INFINITY, Vec3::NEG_INFINITY], |[lo, hi], p| {
                [lo.min(p), hi.max(p)]
            });
            for hand in one.hands(t) {
                assert!(hand.y > lo.y - 0.3 && hand.y < hi.y, "{hand} {lo} {hi}");
                assert!(hand.z.abs() < 0.36, "{hand}");
            }
        }
    }
    assert!(papers > 5 && books > 5, "{papers} papers, {books} books");
    assert!(front.len() > 2, "{front:?}");
}

/// A few of those who buy, rest and are at home have a baby on them or are with child: in the
/// present before the chest, in the past on a woman's back, and nobody at their work.
#[test]
fn a_few_have_babies_but_nobody_at_work() {
    let (mut grown, mut with) = (0, [0; 3]);
    for (home, one, _) in everyone() {
        let build = one.head.look.build;
        grown += usize::from(build != Build::Child);
        let present = home.year >= YearCe(2005.0);
        let Some(baby) = one.baby else {
            continue;
        };
        let doing = one.doing;
        assert!(!WORK.contains(&doing) && !doing.in_bed(), "{doing:?}");
        let (kind, fine) = match baby {
            Baby::Expected => (0, build == Build::Woman),
            Baby::Front(_) => (1, present && build != Build::Child),
            Baby::Back(_) => (2, !present && build == Build::Woman),
        };
        assert!(fine, "{baby:?} {:?}", home.year);
        with[kind] += 1;
    }
    let share = with.iter().sum::<usize>() as f32 / grown as f32;
    println!("{with:?} of {grown}");
    assert!((0.01..0.12).contains(&share), "{with:?} of {grown}");
    assert!(with[0] > 0 && with[2] > 0, "{with:?}");
}

/// The front of a book is towards others and has a title of its reader's region in the binding of
/// the time.
#[test]
fn books_show_their_covers_to_others() {
    let (mut bindings, mut seen) = (BTreeSet::new(), BTreeSet::new());
    let everyone = (homes().iter()).flat_map(|h| h.people.iter().map(move |(p, s)| (h, p, s)));
    for (home, _, shape) in everyone.filter(|p| p.1.held == Some(Prop::Book)) {
        let Some(cover) = &shape.words else {
            continue;
        };
        let Print::Covers(shelf, binding) = cover.print else {
            panic!("a book has headlines: {:?}", cover.print);
        };
        assert_eq!(binding, Binding::of(home.year));
        bindings.insert(binding);
        let at = points(&cover.mesh);
        assert_eq!(at.len(), 4);
        let normals = cover.mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap();
        for n in normals.as_float3().unwrap() {
            assert!(n[0] > 0.5, "it faces the reader: {n:?}");
        }
        let Some(VertexAttributeValues::Float32x2(uv)) = cover.mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("no place on the sheet");
        };
        // Upright, and read from the left: others' left is the reader's right.
        for (a, b) in (0..4).flat_map(|a| (0..4).map(move |b| (a, b))) {
            assert_eq!(uv[a][1] < uv[b][1], at[a].y > at[b].y + 0.05);
            if uv[a][0] < uv[b][0] {
                assert!(at[a].z > at[b].z + 0.05, "{shelf:?} is mirrored");
            }
        }
        // On the left hand's half, but where books open from the right.
        let middle = at.iter().map(|p| p.z).sum::<f32>() / 4.0;
        assert_eq!(middle > 0.0, opens_from_right(shelf), "{shelf:?} {middle}");
        seen.insert(uv.iter().map(|uv| (uv[0] * 8.0) as u32).min());
    }
    assert!(
        bindings.len() > 2 && seen.len() > 3,
        "{bindings:?} {seen:?}"
    );
}
