use super::super::tests::{at, at_lod};
use super::basins::{Fill, bands, level};
use super::*;
use crate::geometry::bathers::{Act, Bather, dive};
use bevy_mesh::Mesh;

/// A pool of the landmark in the model's own frame, from the plan's.
fn placed(id: &str, x: f32, y: f32, z: f32) -> Vec3 {
    let pool = plans::POOLS.iter().find(|p| p.id == id).unwrap();
    point(Vec2::new(x, z) - pool.middle(), y)
}

fn filled(m: &Model, p: Vec3) -> bool {
    m.colliders.iter().any(|b| b.hits(p, 0.))
}

/// The faces of a mesh.
fn corners(mesh: &Mesh) -> Vec<[Vec3; 3]> {
    let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
    let at = at.as_float3().unwrap();
    at.as_chunks::<3>()
        .0
        .iter()
        .map(|t| t.map(Vec3::from))
        .collect()
}

/// How many square metres of water the model shows.
fn water(m: &Model) -> f32 {
    let area = |[a, b, c]: [Vec3; 3]| 0.5 * (b - a).cross(c - a).length();
    ponds(m).into_iter().map(area).sum()
}

#[test]
fn a_deck_is_cut_out_round_every_basin() {
    let square = |x: f32, z: f32, h: f32| {
        [[-h, -h], [h, -h], [h, h], [-h, h]]
            .map(|p| Vec2::from(p) + Vec2::new(x, z))
            .to_vec()
    };
    // Beside each other, one behind the other, and level with the outer corner.
    let holes = [
        square(-12., 0., 5.),
        square(6., 0., 5.),
        square(6., 12., 5.),
    ];
    let mut rings = vec![square(0., 0., 20.)];
    rings.extend(holes);
    let cut = bands(&rings);
    let area: f32 = cut
        .iter()
        .map(|[a, b, c, d]| 0.5 * (*c - *a).perp_dot(*d - *b).abs())
        .sum();
    assert!((area - (1600. - 300.)).abs() < 0.1, "{area}");
}

#[test]
fn main_pools_hold_the_water_the_record_gives() {
    // Feet, from the landmark reports.
    for (id, long, wide) in [
        ("newyorkcity-astoria-pool", 330., 165.),
        ("newyorkcity-mccarren-park-pool", 330., 165.),
        ("newyorkcity-crotona-pool", 330., 125.),
        ("newyorkcity-red-hook-pool", 330., 130.),
        ("newyorkcity-highbridge-pool", 228., 165.),
        ("newyorkcity-jackie-robinson-pool", 236., 82.),
    ] {
        let main = long * wide * 0.3048 * 0.3048;
        let all = water(&at_lod(id, 1950, Lod::Mid));
        assert!(all > 0.9 * main, "{id}: {all} of {main}");
    }
}

#[test]
fn mccarren_is_empty_for_a_generation() {
    let id = "newyorkcity-mccarren-park-pool";
    let [full, empty, now] = [1974, 1991, 2026].map(|year| water(&at(id, year)));
    assert!(
        empty < 1. && now > 3000. && full > 1.5 * now,
        "{full} {empty} {now}"
    );
}

#[test]
fn the_deck_is_open_and_the_fly_stays_out_of_the_water() {
    let id = "newyorkcity-jackie-robinson-pool";
    let m = at(id, 1950);
    let surface = level(Fill::Water);
    assert!(filled(&m, placed(id, 0., surface - 0.2, 0.)));
    assert!(!filled(&m, placed(id, 0., DECK_M + 1., 0.)));
    // The bathhouse stands between the pool and Bradhurst Avenue.
    assert!(filled(&m, placed(id, 0., DECK_M + 3., 24.)));
}

/// Where someone is in the frame of the pool's plan.
fn on_plan(id: &str, one: &Bather, t: f32) -> Vec3 {
    let pool = plans::POOLS.iter().find(|p| p.id == id).unwrap();
    let at = Vec3::from(one.place(t).translation);
    at + point(pool.middle(), 0.)
}

/// Every pool with water in it has a crowd of swimmers, of children and of people at its side; an
/// empty one has nobody.
#[test]
fn people_come_to_every_pool_that_is_open() {
    for pool in plans::POOLS {
        let mut open = 0;
        for year in [1950, 1974, 1991, 2026] {
            let m = at(pool.id, year);
            let count = |of: fn(Act) -> bool| m.bathers.iter().filter(|b| of(b.act)).count();
            let wet = count(Act::swims);
            let laps = count(|a| matches!(a, Act::Laps { .. }));
            let guards = count(|a| a == Act::Watch);
            let ashore = m.bathers.len() - wet - guards;
            if water(&m) < 100. {
                assert!(m.bathers.is_empty(), "{} {year}: {wet} swim", pool.id);
                continue;
            }
            open += 1;
            assert!((18..=85).contains(&wet), "{} {year}: {wet} swim", pool.id);
            assert!((3..=16).contains(&laps), "{} {year}: {laps} laps", pool.id);
            assert!(
                (1..=6).contains(&guards),
                "{} {year}: {guards} guards",
                pool.id
            );
            assert!(
                (6..=55).contains(&ashore),
                "{} {year}: {ashore} ashore",
                pool.id
            );
        }
        assert!(open >= 2, "{}", pool.id);
    }
}

/// Nobody swims through anybody else, or through a wall.
#[test]
fn swimmers_keep_clear_of_each_other() {
    for (id, year) in [
        ("newyorkcity-astoria-pool", 1950),
        ("newyorkcity-mccarren-park-pool", 2026),
        ("newyorkcity-jackie-robinson-pool", 1974),
        ("newyorkcity-crotona-pool", 1950),
        ("newyorkcity-thomas-jefferson-pool", 1974),
        ("newyorkcity-hamilton-fish-pool", 1974),
    ] {
        let m = at(id, year);
        for t in (0..30).map(|k| 4.3 * k as f32) {
            let all: Vec<Vec3> = m.bathers.iter().map(|b| on_plan(id, b, t)).collect();
            for (i, a) in all.iter().enumerate() {
                for (k, b) in all.iter().enumerate().skip(i + 1) {
                    let pair = [m.bathers[i].act, m.bathers[k].act];
                    assert!(a.distance(*b) > 0.7, "{id}: {pair:?} at {a} and {b}");
                }
                let dives = matches!(m.bathers[i].act, Act::Dive { .. });
                if m.bathers[i].act.swims() && !dives {
                    // Over the water, with some to spare.
                    let under = placed(id, a.x, DECK_M + 0.05, a.z);
                    let y = m.bathers[i].at.y;
                    assert!(y < DECK_M && filled(&m, under - Vec3::Y * 0.2), "{id} {a}");
                }
            }
        }
    }
}

/// The people on towels lie on the open deck: not in the water, nor in a wall or a stand.
#[test]
fn sunbathers_lie_on_the_open_deck() {
    for pool in plans::POOLS {
        let m = at(pool.id, 1950);
        let lying = m.bathers.iter().filter(|b| b.act == Act::Bask);
        for one in lying {
            for end in [-0.8, 0.8] {
                let p = one.at + Quat::from_rotation_y(one.yaw) * Vec3::X * end;
                assert!(filled(&m, p.with_y(DECK_M - 0.1)), "{}: {p}", pool.id);
                assert!(!filled(&m, p.with_y(DECK_M + 0.5)), "{}: {p}", pool.id);
            }
        }
    }
}

/// A hotel's guests swim and lie in the sun by its oval pool, clear of the hotel.
#[test]
fn the_fontainebleau_has_guests_at_its_pool() {
    let m = at("miami-fontainebleau-miami-beach", 1974);
    let count = |act: fn(Act) -> bool| m.bathers.iter().filter(|b| act(b.act)).count();
    let (wet, lying) = (count(Act::swims), count(|a| a == Act::Bask));
    assert!((15..60).contains(&wet), "{wet} swim");
    assert!((4..=20).contains(&lying), "{lying} lie in the sun");
    let from_the_middle =
        |p: Vec3| ((p.xz() - Vec2::new(10., -49.)) / Vec2::new(32.5, 18.5)).length();
    for one in &m.bathers {
        let edge = if one.act.swims() { 0.66 } else { 1. };
        assert!(from_the_middle(one.at) < edge, "{one:?}");
        assert!(
            !filled(&m, one.at.with_y(DECK_M + 0.7)),
            "{one:?} is in a wall"
        );
    }
}

/// Two people take turns at every springboard over a diving pool in 1950 and 1974. They land and
/// get out in its water, and walk round to the ladder on the open deck.
#[test]
fn people_dive_off_the_springboards() {
    for pool in plans::POOLS {
        for year in [1950, 1974] {
            let m = at(pool.id, year);
            let divers = m
                .bathers
                .iter()
                .filter(|b| matches!(b.act, Act::Dive { .. }));
            let divers: Vec<_> = divers.collect();
            let ponds = ponds(&m);
            assert!((4..=10).contains(&divers.len()), "{} {year}", pool.id);
            for one in divers {
                let Act::Dive { board, .. } = one.act else {
                    continue;
                };
                for k in 0..120 {
                    let t = board.round_s() * k as f32 / 120.;
                    let p = Vec3::from(one.place(t).translation);
                    let from = p - one.at;
                    let ahead = from.dot(Quat::from_rotation_y(one.yaw) * Vec3::X);
                    let (id, floor) = (pool.id, p.with_y(DECK_M - 0.05));
                    // The deck is solid over the water too: what is over it is not.
                    assert!(filled(&m, floor), "{id}: {p}");
                    let chest = p.with_y(p.y.max(DECK_M) + 1.);
                    assert!(!filled(&m, chest), "{id} {year}: {p} is in a wall");
                    let wet = is_under(&ponds, p);
                    let out = ahead < -dive::EDGE_M;
                    assert!(
                        wet != out || (ahead + dive::EDGE_M).abs() < 0.1,
                        "{id} {year}: {p}"
                    );
                }
            }
        }
    }
    let today = at("newyorkcity-highbridge-pool", 2026);
    assert!(
        !today
            .bathers
            .iter()
            .any(|b| matches!(b.act, Act::Dive { .. }))
    );
}

/// The faces of the water that the model shows.
fn ponds(m: &Model) -> Vec<[Vec3; 3]> {
    let ponds = m.looks().into_iter();
    let ponds = ponds.filter(|(l, _)| matches!(l.finish, Finish::Pond | Finish::Pool));
    ponds.flat_map(|(_, mesh)| corners(&mesh)).collect()
}

/// Whether one of the faces `of` lies under or over `p`.
fn is_under(of: &[[Vec3; 3]], p: Vec3) -> bool {
    of.iter().any(|t| {
        let side = |k: usize| {
            let (a, b) = (t[k].xz(), t[(k + 1) % 3].xz());
            (b - a).perp_dot(p.xz() - a)
        };
        let all = [side(0), side(1), side(2)];
        all.iter().all(|s| *s >= 0.) || all.iter().all(|s| *s <= 0.)
    })
}
