use bevy_math::Vec3;
use bevy_mesh::VertexAttributeValues;
use timefly_core::settlement::city::shopfronts::SHOPS;

use super::*;
use crate::patch::Surface;

const YEARS: [f64; 7] = [1857.0, 1900.0, 1929.0, 1950.0, 1974.0, 1991.0, 2026.0];

fn hour(night: f32) -> Hour {
    Hour { night, gain: 1.0 }
}

fn some(trade: Trade, year: f64, seed: u32) -> Shop {
    Shop {
        trade,
        width: 4.4 + 0.9 * (seed % 5) as f32,
        part: [
            WorldPart::NorthernEurope,
            WorldPart::China,
            WorldPart::MiddleEast,
        ][seed as usize % 3],
        lat_lon: [40.0, 0.0],
        year: YearCe(year),
        seed: seed.wrapping_mul(0x9e37_79b9),
        joke: None,
    }
}

fn points(m: &Mesh) -> Vec<Vec3> {
    match m.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(at)) => at.iter().map(|p| Vec3::from(*p)).collect(),
        _ => panic!("no positions"),
    }
}

/// Everything stands inside the room, and none of it is too fine or too plain.
#[test]
fn every_food_shops_room_holds_its_goods() {
    for trade in Trade::ALL {
        for year in YEARS {
            for seed in 0..5 {
                let shop = some(trade, year, seed);
                let room = fitted_out(&shop);
                let (deep, half) = (room.deep, shop.width / 2.0 - 0.1);
                let mut corners = 0;
                for (s, m) in &room.meshes(hour(0.0)) {
                    corners += m.count_vertices();
                    for p in points(m) {
                        let within = p.x.abs() < half + 0.02
                            && (-deep - 0.02..0.0 + 1e-3).contains(&p.z)
                            && (FLOOR_Y - 0.01..CEILING_Y + 0.01).contains(&p.y);
                        assert!(within, "{shop:?} {s:?} {p}");
                    }
                }
                assert!((2_000..80_000).contains(&corners), "{shop:?}: {corners}");
            }
        }
    }
}

/// By night the lamps leave the room bright enough to see from the street.
#[test]
fn a_shop_is_lit_after_dark() {
    for trade in Trade::ALL {
        for year in YEARS {
            let room = fitted_out(&some(trade, year, 1));
            let (mut sum, mut n) = (0.0, 0);
            for (_, m) in &room.meshes(hour(1.0)) {
                let Some(VertexAttributeValues::Float32x4(c)) = m.attribute(Mesh::ATTRIBUTE_COLOR)
                else {
                    panic!("no colours");
                };
                sum += c.iter().map(|c| f64::from(c[1])).sum::<f64>();
                n += c.len();
            }
            let mean = sum / n as f64;
            assert!((0.06..1.5).contains(&mean), "{trade:?} {year}: {mean}");
        }
    }
}

/// All the food and drink shops have a room, which is well over a third of them.
#[test]
fn the_shops_that_feed_people_have_rooms() {
    let fed = SHOPS.iter().filter(|s| Trade::of(s.prop).is_some()).count();
    assert!(fed * 3 > SHOPS.len(), "{fed} of {}", SHOPS.len());
}

/// Every joke belongs to a shop of the catalogue that has a room, and fits in it.
#[test]
fn jokes_fit_the_shops_that_make_them() {
    let mut told = Vec::new();
    for entry in SHOPS {
        let Some(joke) = Joke::of(entry.name) else {
            continue;
        };
        told.push(joke);
        let trade = Trade::of(entry.prop).unwrap();
        for seed in 0..5 {
            let year = entry.from_ce.0.max(1840.0);
            let plain = some(trade, year, seed);
            let joked = Shop {
                joke: Some(joke),
                ..plain
            };
            let [a, b] = [plain, joked].map(|s| shop_room(&s, hour(0.0)));
            let count =
                |r: &ShopRoom| -> usize { r.meshes.iter().map(|(_, m)| m.count_vertices()).sum() };
            assert!(count(&b) > count(&a), "{joke:?} is not seen");
            for p in b.meshes.iter().flat_map(|(_, m)| points(m)) {
                let within = p.x.abs() < plain.width / 2.0
                    && (-b.deep - 0.02..1e-3).contains(&p.z)
                    && (FLOOR_Y - 0.01..CEILING_Y + 0.01).contains(&p.y);
                assert!(within, "{joke:?} {p}");
            }
        }
    }
    for joke in Joke::ALL {
        assert!(told.contains(&joke), "{joke:?}");
    }
}

/// Every electronics shop of 1991 has a Pear in its window, with its sign and a screen that is on.
#[test]
fn a_pear_stands_in_every_electronics_window_of_1991() {
    use crate::broadcast::Programme::{Files, Table};
    let mut shown = [0, 0];
    for seed in 0..30 {
        let room = shop_room(&some(Trade::Electronics, 1991.0, seed), hour(0.0));
        let of = |s: Surface| room.meshes.iter().filter(move |m| m.0 == s).count();
        assert_eq!(of(Surface::Pear), 1, "{seed}");
        let on = [of(Surface::OnAir(Files)), of(Surface::OnAir(Table))];
        assert_eq!(on[0] + on[1], 1, "{seed}");
        shown = [shown[0] + on[0], shown[1] + on[1]];
        // It is near the glass, in the window's middle.
        let sign = room.meshes.iter().find(|m| m.0 == Surface::Pear).unwrap();
        for p in points(&sign.1) {
            assert!(p.z > -0.8 && (p.x - WINDOW_X).abs() < 0.55, "{p}");
        }
    }
    assert!(shown.iter().all(|n| *n > 5), "{shown:?}");
    for (trade, year) in [
        (Trade::Electronics, 1974.0),
        (Trade::Electronics, 2026.0),
        (Trade::Music, 1991.0),
    ] {
        let room = shop_room(&some(trade, year, 1), hour(0.0));
        assert!(
            room.meshes.iter().all(|m| m.0 != Surface::Pear),
            "{trade:?} {year}"
        );
    }
}

/// Every bookshop lays out its region's own books, bound as they were in its year, each cover
/// whole and the right way up, and never two of the same side by side.
#[test]
fn bookshops_lay_out_the_books_of_their_region() {
    use timefly_core::settlement::city::books::{Binding, Print, SHEET};
    use timefly_core::settlement::city::street_signs::StreetVoice as V;
    let places = [
        (WorldPart::NorthernEurope, [51.5, -0.1], V::BritishEnglish),
        (WorldPart::JapanKorea, [35.7, 139.7], V::Japanese),
    ];
    for (part, lat_lon, voice) in places {
        for (year, binding) in [(1900.0, Binding::Cloth), (2026.0, Binding::Colour)] {
            for seed in 0..4 {
                let shop = Shop {
                    part,
                    lat_lon,
                    ..some(Trade::Bookshop, year, seed)
                };
                let room = shop_room(&shop, hour(0.0));
                let printed = |s: &Surface| matches!(s, Surface::Printed(_));
                let mut printed = room.meshes.iter().filter(|m| printed(&m.0));
                let (surface, mesh) = printed.next().unwrap();
                let print = Print::Covers(voice, binding);
                assert_eq!(*surface, Surface::Printed(print));
                assert!(printed.next().is_none());
                let Some(VertexAttributeValues::Float32x2(uv)) =
                    mesh.attribute(Mesh::ATTRIBUTE_UV_0)
                else {
                    panic!("no coordinates");
                };
                let at = points(mesh);
                let covers: Vec<(&[Vec3], u8)> = (at.chunks(4).zip(uv.chunks(4)))
                    .map(|(at, uv)| {
                        let cell = (uv[3][0] * f32::from(SHEET.cols as u16)).round() as u8;
                        assert_eq!(uv, {
                            let [a, b, c, d] = timefly_core::settlement::city::books::corners(cell);
                            [d, c, b, a]
                        });
                        (at, cell)
                    })
                    .collect();
                assert!(covers.len() >= 10, "{}", covers.len());
                let standing = |at: &[Vec3]| at[3].y > at[0].y + 0.2;
                for (at, cell) in &covers {
                    let up = at[3] - at[0];
                    assert!(up.y > 0.23 || up.z < -0.2, "{up}");
                    let beside = covers.iter().filter(|(other, _)| {
                        let apart = other[0] - at[0];
                        standing(other) == standing(at)
                            && apart.length() < 0.23
                            && apart.x.abs() > 0.1
                    });
                    for (_, other) in beside {
                        assert_ne!(cell, other);
                    }
                }
                let stand = covers.iter().filter(|(at, _)| standing(at)).count();
                assert!(stand > 3 && stand < covers.len(), "{stand}");
            }
        }
    }
}
