use bevy_mesh::VertexAttributeValues;
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::world_parts::WorldPart;
use timefly_settlement::meshes::{form_meshes, mesh_index};

use super::*;

const NOON: Hour = Hour {
    night: 0.0,
    gain: 1.0,
};
/// Where and when shops have open fronts.
const PLACES: [(WorldPart, [f64; 2], f64); 7] = [
    (WorldPart::MiddleEast, [32.5, 44.4], -1700.0),
    (WorldPart::Mediterranean, [41.9, 12.5], 117.0),
    (WorldPart::China, [34.3, 108.9], 750.0),
    (WorldPart::NorthernEurope, [51.5, -0.1], 1450.0),
    (WorldPart::NorthernEurope, [48.9, 2.3], 1655.0),
    (WorldPart::MiddleEast, [30.0, 31.2], 1776.0),
    (WorldPart::JapanKorea, [35.7, 139.8], 1857.0),
];

fn place((part, lat_lon, year): (WorldPart, [f64; 2], f64)) -> Place<'static> {
    Place {
        kit: "",
        form: "house",
        part,
        lat_lon,
        year: YearCe(year),
        warmth: crate::style::Warmth::Mild,
        flue: None,
    }
}

/// A front in the middle of `side` of a building of `size`.
fn front(size: Vec3, side: Side, [width, height]: [f32; 2], trade: Trade, seed: u32) -> Front {
    let half = side.normal().abs().dot(size) / 2.0;
    Front {
        at: side.at(0.0, 0.05, half + FACE_M),
        side,
        width,
        height,
        trade,
        laid_m: if seed.is_multiple_of(3) { 1.2 } else { 0.0 },
        seed: seed.wrapping_mul(0x9e37_79b9),
    }
}

fn form(name: &str) -> Mesh {
    form_meshes().swap_remove(mesh_index(name).unwrap())
}

/// Shops of `trade` with open fronts, and when each is.
pub(crate) fn opened(trade: Trade) -> impl Iterator<Item = (YearCe, Inside)> {
    let house = form("house");
    let n = Trade::ALL.iter().position(|t| *t == trade).unwrap();
    [n % 7, (n + 3) % 7].into_iter().map(move |k| {
        let size = Vec3::new(6.0, 6.5, [5.0, 6.5, 9.0][k % 3]);
        let shop = front(size, Side::Front, [5.0, 3.0], trade, (n * 7 + k) as u32);
        let made = inside((&house, size), &[shop], &place(PLACES[k]), NOON, |_| 0.0);
        (YearCe(PLACES[k].2), made.unwrap().inside)
    })
}

fn points(m: &Mesh) -> Vec<Vec3> {
    match m.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(at)) => at.iter().map(|p| Vec3::from(*p)).collect(),
        _ => panic!("no positions"),
    }
}

/// Everything stands in the room, and a fly gets in past the counter and over it, to the middle
/// of the room and out again.
#[test]
fn the_fly_goes_in_and_out_of_every_shop() {
    let house = form("house");
    for (n, trade) in Trade::ALL.into_iter().enumerate() {
        for (k, spot) in PLACES.into_iter().enumerate() {
            let (width, height) = (4.6 + 0.9 * (n % 5) as f32, [2.5, 3.0, 3.5][(n + k) % 3]);
            let deep = [4.0, 6.5, 9.0][k % 3];
            let size = Vec3::new(width + 1.0, 6.5, deep);
            let shop = front(
                size,
                Side::Front,
                [width, height],
                trade,
                (n * 7 + k) as u32,
            );
            let made = inside((&house, size), &[shop], &place(spot), NOON, |_| 0.0).unwrap();
            let made = made.inside;
            let what = format!("{trade:?} {spot:?} {width} {height} {deep}");
            let (plan, y) = made.hollow[0];
            let sill = Rect::new(
                [plan.lo.x, plan.hi.y - 0.1],
                [plan.hi.x, size.z / 2.0 + 0.1],
            );
            let mut corners = 0;
            for (s, m) in &made.meshes {
                corners += m.count_vertices();
                for p in points(m) {
                    let within = plan.grown(0.02).holds(p.xz())
                        && (y[0] - 0.03..y[1] + 0.03).contains(&p.y)
                        || sill.holds(p.xz());
                    assert!(within, "{what} {s:?} {p}");
                }
            }
            assert!((1_500..90_000).contains(&corners), "{what}: {corners}");

            let out = made.ways[0].middle(1.5);
            let head = made.ways[0].rect.hi.y;
            let open = made.ways[0].rect.size().x;
            let door = Vec3::new(open * (0.19 - 0.5), 1.5, size.z / 2.0);
            let over = |x: f32| Vec3::new(open * x, (1.35 + head) / 2.0, size.z / 2.0);
            let met = |way: Vec3| {
                let inner = way - Vec3::Z * 0.75;
                let mid = Vec3::new(-0.1 * open, 1.75, plan.hi.y - 0.8);
                [out, way, inner, mid].windows(2).find_map(|pair| {
                    let mut path = (0..=40).map(|t| pair[0].lerp(pair[1], t as f32 / 40.0));
                    path.find_map(|p| Some((p, *made.inner.iter().find(|s| s.touches(p, 0.12))?)))
                })
            };
            assert!(met(door).is_none(), "{what}: {:?}", met(door));
            // Over the counter, past whoever stands behind it.
            let past = [0.1, 0.2, 0.3, 0.4].map(|x| met(over(x)));
            assert!(past.iter().any(Option::is_none), "{what}: {past:?}");
        }
    }
}

/// The wall is cut open the width of the front's opening and no more.
#[test]
fn a_front_with_a_room_has_no_wall_in_it() {
    let house = form("house");
    let size = Vec3::new(12.0, 7.0, 9.0);
    for side in Side::ALL {
        let shop = front(size, side, [5.2, 3.2], Trade::Baker, 3);
        let row = inside((&house, size), &[shop], &place(PLACES[1]), NOON, |_| 0.0).unwrap();
        let [whole, cut] = [&house, &row.inside.cut].map(|m| surfaces(m, size));
        let wall = |all: &[[Vec3; 3]], across: f32, up: f32| {
            let from = side.at(across, up, side.normal().abs().dot(size) / 2.0 + 0.5);
            let into = -side.normal();
            all.iter()
                .filter_map(|t| meets(t, from, into))
                .any(|(t, _)| t < 0.8)
        };
        for (across, up, open) in [
            (0.0, 1.5, true),
            (2.2, 0.4, true),
            (-2.2, 2.4, true),
            (2.5, 1.5, false),
            (0.0, 2.8, false),
        ] {
            assert!(wall(&whole, across, up));
            assert_eq!(wall(&cut, across, up), !open, "{side:?} {across} {up}");
        }
    }
}

/// A shop under the eaves of a gabled house or the jetty of a timbered one, whose walls stand
/// back from its front or end short of it, has a room too, closed off from the street on every
/// side; one with no building behind it has none.
#[test]
fn a_shop_under_the_eaves_has_a_room() {
    let gabled = Vec3::new(14.3, 12.0, 14.9);
    let hall = Vec3::new(76.0, 13.0, 76.0);
    for (name, size, side, along) in [
        ("gabled_house", gabled, Side::Left, 0.0),
        ("gabled_house", gabled, Side::Left, 3.6),
        ("gabled_house", gabled, Side::Front, -3.4),
        ("gabled_house", hall, Side::Back, 5.0),
        ("JettyHouse", Vec3::new(6.6, 10.0, 12.0), Side::Front, 0.0),
    ] {
        let what = format!("{name} {size} {side:?} {along}");
        let house = form(name);
        let mut shop = front(size, side, [6.0, 3.5], Trade::Baker, 3);
        shop.at += side.at(along, 0.0, 0.0);
        let row = inside((&house, size), &[shop], &place(PLACES[1]), NOON, |_| 0.0);
        let row = row.unwrap_or_else(|| panic!("{what} is shut")).inside;
        let [whole, walls] = [&house, &row.cut].map(|m| surfaces(m, size));
        let stand = shop.stand(0.0);
        let deep = row.hollow[0].0.size();
        let deep = deep.x.min(deep.y) + WALL_M;
        for x in [-2.4, 0.0, 2.4] {
            let from = stand.place(Vec3::new(x, 1.5, 0.4));
            let mut met = walls.iter().filter_map(|t| meets(t, from, -side.normal()));
            assert!(met.all(|(t, _)| t > deep), "{what} {x}");
        }
        // Whoever comes from beside or behind meets the building or what closes the room off.
        let shut = |p: Vec3, to: Vec3| {
            let solid = (0..=20).any(|k| {
                let p = p + to * (0.05 * k as f32);
                row.inner.iter().any(|s| s.touches(p, 0.03))
            });
            solid
                || walls
                    .iter()
                    .any(|t| meets(t, p, to).is_some_and(|(t, _)| t < 1.0))
        };
        for z in [-0.5, -deep + 0.4] {
            for x in [-1.0_f32, 1.0] {
                let p = stand.place(Vec3::new(x * 3.4, 1.5, z));
                let to = stand.turn(Vec3::new(-x, 0.0, 0.0));
                // Nothing is to be closed in the building's own body, where the first wall that
                // way is its far side.
                let mut met: Vec<_> = whole.iter().filter_map(|t| meets(t, p, to)).collect();
                met.sort_by(|a, b| a.0.total_cmp(&b.0));
                let within = met.first().is_some_and(|(_, way)| *way < 0);
                assert!(within || shut(p, to), "{what} {x} {z}");
            }
        }
    }
    let far = Front {
        at: Vec3::new(0.0, 0.0, 14.0),
        ..front(gabled, Side::Front, [6.0, 3.5], Trade::Baker, 3)
    };
    let form = form("gabled_house");
    let none = inside((&form, gabled), &[far], &place(PLACES[1]), NOON, |_| 0.0);
    assert!(none.is_none());
}

/// Shops round a corner share the ground floor, and one with no room behind it stays shut, as
/// does one that the ground climbs behind.
#[test]
fn rooms_do_not_run_into_each_other_or_into_a_court() {
    let size = Vec3::new(11.0, 7.0, 11.0);
    let all: Vec<Front> = (Side::ALL.into_iter())
        .flat_map(|side| {
            [-2.6, 2.6].map(|x| {
                let mut f = front(size, side, [5.0, 3.1], Trade::Draper, 1);
                f.at = side.at(x, 0.0, 5.5 + FACE_M);
                f
            })
        })
        .collect();
    for name in ["house", "courtyard_house"] {
        let row = inside((&form(name), size), &all, &place(PLACES[1]), NOON, |_| 0.0).unwrap();
        let rooms = &row.inside.hollow;
        assert_eq!(rooms.len(), row.open.len());
        assert!((2..=8).contains(&rooms.len()), "{name}: {}", rooms.len());
        for (k, (a, _)) in rooms.iter().enumerate() {
            assert!(rooms[..k].iter().all(|(b, _)| !a.meets(b)), "{name}");
            let court = Rect::around(Vec2::ZERO, Vec2::splat(1.0));
            assert!(name == "house" || !a.meets(&court), "{a:?}");
        }
    }
    let steep = inside(
        (&form("house"), size),
        &all,
        &place(PLACES[1]),
        NOON,
        |_| 0.9,
    );
    assert!(steep.is_none());
}
