use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use timefly_core::landmarks::table::shipped;
use timefly_landmarks::guggenheim_pictures::{SHOW, TITLE_FROM};
use timefly_landmarks::models::{self, Lod};
use timefly_landmarks::paintings::{PICTURES, Painting};

use super::*;

/// The most (bytes) one building's pictures may weigh: what a visit downloads.
const BUDGET: usize = 6_000_000;
/// The most (texels, with their mips) they may take on the graphics card.
const TEXELS: usize = 28_000_000;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ledger {
    paintings: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    picture: String,
    title: String,
    #[allow(dead_code)]
    author: String,
    source: String,
    licence: String,
    edits: String,
}

const LICENCES: [&str; 6] = [
    "CC0-1.0",
    "public-domain",
    "CC-BY-2.0",
    "CC-BY-3.0",
    "CC-BY-4.0",
    "CC-BY-SA-4.0",
];

/// The buildings and tombs that have pictures on their walls.
const GALLERIES: [&str; 9] = [
    "guggenheim-new-york",
    "london-tate-britain",
    "london-tate-modern",
    "nefertari-tomb",
    "tutankhamun-tomb",
    "newyorkcity-met-arms-and-armor",
    "newyorkcity-metropolitan-museum-of-art",
    "newyorkcity-museum-of-modern-art",
    "rome-sistine-chapel",
];

/// A stage's pictures and, for a flat one, its shape (width over height, title plate and all).
type Shapes = BTreeMap<&'static str, Option<f32>>;

/// What hangs in the landmarks that `within` picks, by building and stage.
fn hung(within: impl Fn(&str) -> bool) -> BTreeMap<(&'static str, usize), Shapes> {
    let mut out = BTreeMap::new();
    for e in shipped().entries.iter().filter(|e| within(&e.id)) {
        for (k, stage) in e.stages.iter().enumerate() {
            let full = models::build(&stage.params, &Default::default(), Lod::Full);
            let pictures = full.iter().flat_map(|m| &m.paintings);
            let hung: Shapes = pictures.map(|p| (p.picture, shape(p))).collect();
            if !hung.is_empty() {
                out.insert((e.id.as_str(), k), hung);
            }
        }
    }
    out
}

/// A framed picture's width over its height. A fresco bends over a vault and has more corners, and
/// so has a picture whose title plate hangs apart. One beside a stair slants down with it, its
/// figures upright: it is as wide as it is on the level.
fn shape(p: &Painting) -> Option<f32> {
    if p.corners.len() != 4 {
        return None;
    }
    let at = |u: f32, v: f32| {
        let mut corners = p.corners.iter();
        corners.find(|c| c.uv == Vec2::new(u, v)).map(|c| c.at)
    };
    let corner = at(0., 0.)?;
    let (across, down) = (at(1., 0.)? - corner, at(0., 1.)? - corner);
    Some(across.cross(down).length() / down.length_squared())
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../timefly")
}

#[test]
fn every_picture_is_hung_shipped_credited_and_in_the_ledger() {
    let ledger = root().join("../../data/landmarks/paintings.json");
    let ledger: Ledger = serde_json::from_str(&std::fs::read_to_string(ledger).unwrap()).unwrap();
    let listed: Vec<&str> = ledger
        .paintings
        .iter()
        .map(|e| e.picture.as_str())
        .collect();
    assert_eq!(listed, PICTURES, "the ledger and the models' list differ");
    let mut on_disk: Vec<String> = std::fs::read_dir(root().join("assets/landmarks/paintings"))
        .unwrap()
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .collect();
    on_disk.sort();
    let mut files: Vec<String> = PICTURES.map(|p| format!("{p}.{EXTENSION}")).into();
    files.sort();
    assert_eq!(on_disk, files);
    for e in &ledger.paintings {
        assert!(LICENCES.contains(&e.licence.as_str()), "{}", e.licence);
        assert!(e.source.starts_with("https://"), "{}", e.source);
        assert!(!e.title.is_empty() && !e.edits.is_empty());
    }
    let all = hung(|_| true);
    let galleries: BTreeSet<&str> = all.keys().map(|(id, _)| *id).collect();
    assert_eq!(galleries, GALLERIES.into());
    let pictures: BTreeSet<&str> = all.values().flat_map(|h| h.keys().copied()).collect();
    assert_eq!(pictures, PICTURES.into());
}

/// A picture's size in bytes and in texels with its mips, and its width over its height.
type Decoded = ([usize; 2], f32);

fn decoded(name: &str) -> Decoded {
    let jpeg = std::fs::read(root().join("assets").join(path(name))).unwrap();
    let image = decode(&jpeg).unwrap();
    let (w, h) = (image.width(), image.height());
    assert!(w.max(h) <= 4096, "{name}: {w} by {h}");
    let levels = w.max(h).ilog2() + 1;
    let mips = image.texture_descriptor.mip_level_count;
    assert_eq!(mips, levels, "{name}");
    let texels: u32 = (0..levels).map(|k| (w >> k).max(1) * (h >> k).max(1)).sum();
    assert_eq!(image.data.map(|d| d.len()), Some(4 * texels as usize));
    if let Some((_, shape)) = SHOW.iter().find(|(shown, _)| *shown == name) {
        let drawn = w as f32 / (h as f32 * TITLE_FROM);
        assert!((drawn / shape - 1.0).abs() < 0.01, "{name}: {drawn}");
    }
    ([jpeg.len(), texels as usize], w as f32 / h as f32)
}

#[test]
fn the_pictures_decode_with_their_mips_within_the_budget() {
    // More than a hundred pictures, so four threads share them.
    let files: BTreeMap<&str, Decoded> = std::thread::scope(|threads| {
        let shares: Vec<_> = PICTURES
            .chunks(PICTURES.len().div_ceil(4))
            .map(|share| threads.spawn(|| share.iter().map(|p| (*p, decoded(p))).collect()))
            .collect();
        let shares = shares.into_iter().map(|t| t.join().unwrap());
        shares.flat_map(|s: Vec<_>| s).collect()
    });
    for ((building, stage), hung) in hung(|id| GALLERIES.contains(&id)) {
        let mut total = [0; 2];
        for (name, shape) in hung {
            let (cost, drawn) = files[name];
            total = [total[0] + cost[0], total[1] + cost[1]];
            if let Some(shape) = shape.filter(|_| !name.starts_with("sistine")) {
                let off = (drawn / shape - 1.0).abs();
                assert!(
                    off < 0.01,
                    "{building} {stage}: {name} is {drawn}, hung as {shape}"
                );
            }
        }
        let [weight, area] = total;
        assert!(
            weight <= BUDGET,
            "{building} {stage}: {weight} bytes of pictures"
        );
        assert!(area <= TEXELS, "{building} {stage}: {area} texels");
    }
}

#[test]
fn pictures_are_asked_for_while_the_lamps_burn_and_let_go_after() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<LampMaterial>()
        .init_resource::<Lights>()
        .add_systems(Update, ask);
    let world = app.world_mut();
    let bare = world
        .resource_mut::<Assets<LampMaterial>>()
        .add(material(None, &[], None));
    let gallery = vec![(Handle::default(), PICTURES[0], bare.clone())];
    let parent = world.spawn_empty().id();
    spawn(&mut world.commands(), parent, 3, Some(&gallery));
    world.flush();
    let e = world
        .query_filtered::<Entity, With<Canvas>>()
        .single(world)
        .unwrap();
    let asked = |app: &mut App, level: f32| {
        app.world_mut().resource_mut::<Lights>().0.insert(3, level);
        app.update();
        let materials = app.world().resource::<Assets<LampMaterial>>();
        let textured = materials
            .get(&bare)
            .unwrap()
            .base
            .base_color_texture
            .is_some();
        assert_eq!(textured, app.world().get::<Hung>(e).is_some());
        textured
    };
    assert!(!asked(&mut app, 0.0), "from afar");
    assert!(asked(&mut app, 0.2), "as the lamps come on");
    *app.world_mut().get_mut::<Visibility>(e).unwrap() = Visibility::Inherited;
    assert!(!asked(&mut app, 0.0), "once they are out");
    assert_eq!(app.world().get::<Visibility>(e), Some(&Visibility::Hidden));
    assert!(asked(&mut app, 1.0), "on the way back");
}

#[test]
fn a_mip_is_the_mean_of_the_light_under_it() {
    let texel = |v: u8| [v, v, v, 255];
    let base = [texel(255), texel(0), texel(0), texel(255)].concat();
    let (data, levels) = mips(base, [2, 2]);
    assert_eq!(levels, 2);
    assert_eq!(
        data[16..],
        texel(188),
        "half the light is 188 of 255 in sRGB"
    );
    let (data, levels) = mips([texel(40); 3].concat(), [3, 1]);
    assert_eq!((levels, data.len()), (2, 16));
    assert_eq!(data[12..], texel(40));
}

#[test]
fn a_painting_shows_once_its_picture_is_there() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .add_systems(Update, unveil);
    let pictures = app.world().resource::<Assets<Image>>();
    let picture = pictures.reserve_handle();
    let e = app
        .world_mut()
        .spawn((Hung(picture.clone()), Visibility::Hidden))
        .id();
    app.update();
    assert_eq!(app.world().get::<Visibility>(e), Some(&Visibility::Hidden));
    let mut pictures = app.world_mut().resource_mut::<Assets<Image>>();
    pictures.insert(&picture, Image::default()).unwrap();
    app.update();
    assert_eq!(
        app.world().get::<Visibility>(e),
        Some(&Visibility::Inherited)
    );
    assert!(app.world().get::<Hung>(e).is_none());
}

#[test]
fn a_painting_takes_the_lamps_light_and_the_shade_floor_by_its_picture() {
    let picture = Handle::<Image>::default();
    let m = material(Some(picture.clone()), &[], None);
    assert_eq!(m.base.base_color, Color::srgb_u8(TONE, TONE, TONE));
    assert_eq!(m.base.base_color_texture, Some(picture.clone()));
    assert_eq!(m.base.emissive_texture, Some(picture));
    assert_ne!(m.base.emissive, LinearRgba::BLACK);
}
