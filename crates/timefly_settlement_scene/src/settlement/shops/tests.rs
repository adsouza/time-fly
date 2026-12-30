//! The rooms behind a street's shop windows, headless.

use super::*;
use std::time::Duration;
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::city::shopfronts::{PharmacyEmblem, SHOPS, ShopEra};
use timefly_settlement::reach::TileDetail;
use timefly_settlement::street_detail::model;

use crate::settlement::tiles::{SettlementTileKey, ShownTile, TileLayout};

fn front(shop_id: u16, at: Vec3, facing: f32, width: f32) -> Piece {
    Piece::Shopfront {
        at,
        facing,
        width,
        height: 3.4,
        shop_id,
        lang: None,
        era: ShopEra::Modern,
        emblem: PharmacyEmblem::GreenCross,
        wire_to: None,
        patio: false,
    }
}

fn baker() -> u16 {
    let bakes = |s: &timefly_core::settlement::city::shopfronts::ShopEntry| {
        Trade::of(s.prop) == Some(Trade::Baker)
    };
    SHOPS.iter().position(bakes).unwrap() as u16
}

/// The room's window is the shopfront's glass: its outer face, from edge to edge.
#[test]
fn a_room_looks_out_of_the_glass_that_is_drawn() {
    for width in [2.1, 4.2, 5.0, 9.6] {
        for facing in [0.0, 1.1, -2.4] {
            let piece = front(baker(), Vec3::new(3.0, 0.2, -7.0), facing, width);
            let front = Front::of(&piece).unwrap();
            let back = front.turn().inverse();
            let [middle, half] = window(width);
            let own = |p: Vec3| back * (p.as_dvec3() - front.foot()).as_vec3();
            let meshes = model(&[piece], bevy::math::DVec2::ZERO);
            let panes = meshes.iter().filter(|(_, m)| {
                let (lo, hi) = bounds(m.positions().iter().copied().map(own));
                (lo.x - (middle - half)).abs() < 2e-3
                    && (hi.x - (middle + half)).abs() < 2e-3
                    && (lo.y - WINDOW_Y[0]).abs() < 2e-3
                    && (hi.y - WINDOW_Y[1]).abs() < 2e-3
                    && hi.z.abs() < 2e-3
            });
            assert_eq!(panes.count(), 1, "{width} {facing}");
        }
    }
}

fn bounds(points: impl Iterator<Item = Vec3>) -> (Vec3, Vec3) {
    points.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), p| {
        (lo.min(p), hi.max(p))
    })
}

#[test]
fn the_shader_reads_the_look_it_is_given() {
    let wesl = include_str!("../../../../timefly/assets/shaders/shop_window.wesl");
    assert!(wesl.contains("@binding(100) var<uniform> look: WindowLook;"));
    assert!(wesl.contains("rect: vec4<f32>,"));
    let people = include_str!("../../../../timefly/assets/shaders/people.wesl");
    assert!(people.contains("@binding(103) var<uniform> glass: Glass;"));
}

/// Those in a shop are seen through the very window that the room is.
#[test]
fn people_in_a_shop_are_behind_its_glass() {
    let shop = Front::of(&front(baker(), Vec3::new(3.0, 0.2, -7.0), 0.7, 5.0)).unwrap();
    let foot = shop.foot().as_vec3();
    let at = GlobalTransform::from(Transform::from_rotation(shop.turn()).with_translation(foot));
    let [middle, half] = window(5.0);
    let glass = glass(&at, [middle, half], 30.0);
    // As the shader puts it together.
    let [x, z] = [glass.front.x, glass.front.y];
    let turn = Mat3::from_cols(Vec3::new(x, 0.0, z), Vec3::Y, Vec3::new(-z, 0.0, x));
    assert!(turn.abs_diff_eq(Mat3::from_quat(shop.turn()), 1e-6));
    let whole = turn * Vec3::X * glass.foot.w + glass.foot.truncate();
    let seen = shop.window().glass.as_vec3();
    assert!(whole.xz().distance(seen.xz()) < 1e-4);
    assert_eq!(glass.front.z, half);
    assert_eq!(glass.rect, look(30.0).rect);
}

/// Rooms are seen no farther than the nearest shop without one, and come into view by and by.
#[test]
fn rooms_come_into_view_once_they_are_made() {
    let mut materials = Assets::<ShopWindowMaterial>::default();
    let mut shops = Shops::default();
    let paint = materials.add(ShopWindowMaterial {
        base: StandardMaterial::default(),
        extension: ShopWindowExtension::default(),
    });
    shops.paints.insert(Surface::Plaster, paint.clone());
    let at = |x: f32| Front::of(&front(baker(), Vec3::X * x, 0.0, 5.0)).unwrap();
    let near = [(10.0, at(10.0)), (30.0, at(30.0))];
    let mut step = |shops: &mut Shops| {
        for _ in 0..100 {
            shops.show(&near, 0.1, &mut materials);
        }
        materials.get(&paint).unwrap().extension.look.rect.z
    };
    let mut world = World::new();
    let mut fill = |k: usize| {
        let root = world.spawn_empty().id();
        (near[k].1.key, Filled { root, night: 0.0 })
    };
    let (key, filled) = fill(0);
    shops.filled.insert(key, filled);
    assert!((step(&mut shops) - 27.5).abs() < 0.3);
    let (key, filled) = fill(1);
    shops.filled.insert(key, filled);
    assert!((step(&mut shops) - REACH_M).abs() < 0.3);
    shops.filled.clear();
    assert!((step(&mut shops) - 7.5).abs() < 0.3);
}

/// A room is made for the shop, drawn behind its glass, and made anew by night.
#[test]
fn a_shop_near_the_eye_has_its_room() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<ShopWindowMaterial>()
        .init_asset::<PersonMaterial>()
        .init_resource::<Shops>()
        .init_resource::<Patterns>();
    let view = PlantView {
        grid: crate::settlement::scene_tests::region(40.7, -74.0, 1991, |_, _| 10.0),
        settings: timefly_core::terrain::LodSettings::region(),
        camera_local_m: DVec3::ZERO,
        heading: bevy::math::DVec2::Y,
    };
    let near = [(
        6.0,
        Front::of(&front(baker(), Vec3::X * 6.0, 1.0, 5.0)).unwrap(),
    )];
    let mut fill = move |night: f32| {
        let view = view.clone();
        let step = move |mut commands: Commands, mut assets: Drawing, mut shops: ResMut<Shops>| {
            shops.finish(&mut commands, &mut assets);
            shops.start(&near, &view, night, &assets.patterns);
        };
        let step = app.world_mut().register_system(step);
        let lit = |app: &App| {
            let filled = app.world().resource::<Shops>().filled.get(&near[0].1.key);
            filled.map(|f| f.night)
        };
        for _ in 0..2000 {
            app.world_mut().run_system(step).unwrap();
            if lit(&app) == Some(night) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(lit(&app), Some(night));
        let world = app.world_mut();
        let windows = world.query::<&ShopWindow>().iter(world).count();
        let drawn = world.query::<&Mesh3d>().iter(world).count();
        let people: Vec<_> = (world.query::<&Behind>().iter(world))
            .flat_map(|b| &b.paints)
            .cloned()
            .collect();
        let paints = world.resource::<Assets<PersonMaterial>>();
        for paint in &people {
            assert!(paints.get(paint).unwrap().extension.glass.front.z > 0.0);
        }
        (windows, drawn, people.len())
    };
    let (windows, drawn, people) = fill(0.0);
    assert_eq!(windows, 1);
    assert!(people > 0);
    assert!(drawn >= 4, "{drawn}");
    assert_eq!(fill(1.0).0, 1);
}

/// A shop has its room though the tile that laid its street ends far short of it.
#[test]
fn a_shop_past_the_edge_of_its_streets_tile_is_near() {
    let mut app = App::new();
    let mut layout = TileLayout::default();
    layout.survey.detail = TileDetail::Street;
    let at = Vec3::new(98.0, 0.0, -30.0);
    layout.survey.lay_street_piece(front(baker(), at, 0.0, 5.0));
    // Its square ends at 0.
    let key = SettlementTileKey { ix: -1, iz: -1 };
    let tile = ShownTile::bare(app.world_mut(), key, layout);
    let mut tiles = SettlementTiles::default();
    tiles.shown.insert(key, tile);
    let seen = |x: f64| near(&tiles, DVec3::new(x, 2.0, -28.0)).len();
    assert!(key.distance_m(at.as_dvec3().xz()) > f64::from(REACH_M));
    assert_eq!((seen(104.0), seen(70.0), seen(200.0)), (1, 1, 0));
}

/// The covers of a bookshop's books are printed on their shelf's sheet, and only one shelf's
/// paint is kept.
#[test]
fn a_bookshops_covers_are_pages_to_print() {
    use timefly_core::settlement::world_parts::WorldPart;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<ShopWindowMaterial>()
        .init_asset::<PersonMaterial>()
        .init_resource::<Shops>()
        .init_resource::<Patterns>();
    let room = |part: WorldPart, lat_lon: [f64; 2]| {
        let shop = Shop {
            trade: Trade::Bookshop,
            width: 5.0,
            part,
            lat_lon,
            year: YearCe(2026.0),
            seed: 1,
            joke: None,
        };
        let hour = Hour {
            night: 0.0,
            gain: 1.0,
        };
        shop_room(&shop, hour)
    };
    let rooms = [
        room(WorldPart::NorthernEurope, [51.5, -0.1]),
        room(WorldPart::JapanKorea, [35.7, 139.7]),
    ];
    let shopfront = Front::of(&front(baker(), Vec3::X * 6.0, 1.0, 5.0)).unwrap();
    let draw = move |mut commands: Commands, mut assets: Drawing, mut shops: ResMut<Shops>| {
        for room in &rooms {
            shops.mix(&mut assets, room);
            shops.spawn(&mut commands, &mut assets, &shopfront, room.clone());
        }
    };
    let draw = app.world_mut().register_system(draw);
    app.world_mut().run_system(draw).unwrap();
    let world = app.world_mut();
    let mut pages = world.query::<(&PrintedPage, &MeshMaterial3d<ShopWindowMaterial>)>();
    let pages: Vec<_> = (pages.iter(world))
        .map(|(page, paint)| (Surface::Printed(page.0), paint.0.clone()))
        .collect();
    let [(british, _), (japanese, paint)] = &pages[..] else {
        panic!("{pages:?}");
    };
    assert_ne!(british, japanese);
    let paints = &world.resource::<Shops>().paints;
    assert!(!paints.contains_key(british));
    assert_eq!(paints.get(japanese), Some(paint));
}
