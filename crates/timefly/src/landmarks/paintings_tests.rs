use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use timefly_core::landmarks::table::shipped;
use timefly_landmarks::guggenheim_pictures::{SHOW, TITLE_FROM};
use timefly_landmarks::models::{self, Lod};
use timefly_landmarks::paintings::PICTURES;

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

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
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
    let credits = crate::ui::credits::CREDITS_TEXT;
    for e in &ledger.paintings {
        assert!(LICENCES.contains(&e.licence.as_str()), "{}", e.licence);
        assert!(e.source.starts_with("https://"), "{}", e.source);
        assert!(!e.title.is_empty() && !e.edits.is_empty());
        if e.licence.starts_with("CC-BY") {
            assert!(credits.contains(&e.author), "{} is not credited", e.author);
        }
    }
    let mut hung = BTreeSet::new();
    for e in &shipped().entries {
        for stage in &e.stages {
            let full = models::build(&stage.params, &Default::default(), Lod::Full);
            hung.extend(full.iter().flat_map(|m| &m.paintings).map(|p| p.picture));
        }
    }
    assert_eq!(hung, PICTURES.into_iter().collect());
}

#[test]
fn the_pictures_decode_with_their_mips_within_the_budget() {
    let shapes = BTreeMap::from(SHOW);
    let mut buildings: BTreeMap<&str, [usize; 2]> = BTreeMap::new();
    for name in PICTURES {
        let jpeg = std::fs::read(root().join("assets").join(path(name))).unwrap();
        let image = decode(&jpeg).unwrap();
        let (w, h) = (image.width(), image.height());
        assert!(w.max(h) <= 4096, "{name}: {w} by {h}");
        assert_eq!(
            image.texture_descriptor.mip_level_count,
            w.max(h).ilog2() + 1,
            "{name}"
        );
        let texels: u32 = (0..=w.max(h).ilog2())
            .map(|k| (w >> k).max(1) * (h >> k).max(1))
            .sum();
        assert_eq!(image.data.map(|d| d.len()), Some(4 * texels as usize));
        if let Some(shape) = shapes.get(name) {
            let drawn = w as f32 / (h as f32 * TITLE_FROM);
            assert!((drawn / shape - 1.0).abs() < 0.01, "{name}: {drawn}");
        }
        let building = name.split_once('-').expect("the show's name comes first").0;
        let [weight, area] = buildings.entry(building).or_default();
        *weight += jpeg.len();
        *area += texels as usize;
    }
    for (building, [weight, area]) in buildings {
        assert!(weight <= BUDGET, "{building}: {weight} bytes of pictures");
        assert!(area <= TEXELS, "{building}: {area} texels");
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
        .add(material(None, &[]));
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
    let m = material(Some(picture.clone()), &[]);
    assert_eq!(m.base.base_color, Color::srgb_u8(TONE, TONE, TONE));
    assert_eq!(m.base.base_color_texture, Some(picture.clone()));
    assert_eq!(m.base.emissive_texture, Some(picture));
    assert_ne!(m.base.emissive, LinearRgba::BLACK);
}
