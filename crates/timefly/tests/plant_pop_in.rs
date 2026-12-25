//! Plants that pop in along the low-flight path, on the real bake (diagnostic, ignored).
//!
//! Flies the low-flight bench's path ([`LowPath`]) over Boreal Finland in real time (60 frames
//! a second, each paced to 16.7 ms of wall time) through the plant streaming alone (no renderer,
//! no terrain), natively and with the web's tier and time box, and reports every tree or shrub
//! that starts drawing while, from the previous frame's camera, it should already have been
//! clearly visible (its thinning and cap fade above one half, within its class's range): a pop.
//! Each pop is put down to its tile (placed or shown only this frame), its class's cap distance
//! (grown this frame) or the pool's set (anything else).
//!
//! A third run gives the web tier a third of its time box (`POP_DIV` to change the divisor): a
//! CPU that much slower. `POP_ONLY=<label prefix>` runs only the matching runs (`web`, `web3x`,
//! `native`). The time box is wall time, so other processes' load moves the counts between runs:
//! read several runs, or the deterministic unit test
//! (`plants::tiles::tests::a_fast_low_fly_meets_no_missing_or_late_trees`) for a gate.
//!
//! Run by hand: `cargo test -p timefly --test plant_pop_in -- --ignored --nocapture`.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use bevy::asset::AssetMetaCheck;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use timefly::bench::region::path::low_agl_m;
use timefly::bench::region::{LOW_FLIGHT_REGIONS, LowPath, SCRIPT_SECS, Segment};
use timefly::data::{GlobeDataPlugin, GlobeLoadState};
use timefly::fly_camera::flight_surface_m;
use timefly::plants::thinning::{class_end_m, plant_fade, thin_look, thin_start_m};
use timefly::plants::tiles::{PlantTiles, TileKey, web_plant_budget};
use timefly::plants::{PlantMaterial, PlantSettings, add_headless_plant_systems};
use timefly::region::launch::launch_request;
use timefly::region::{ActiveRegion, GenMode, RegionPlugin, RegionState};
use timefly::scatter::ScatterMaterial;
use timefly::scene::NO_CAP_M;
use timefly::scene::{PlantTier, PlantView};
use timefly_core::terrain::LodSettings;
use timefly_core::vegetation::kinds::SizeClass;

const WALL_LIMIT: Duration = Duration::from_secs(600);

/// A drawn instance: its tile and its seed (unique within a tile's class).
type Drawn = HashMap<(TileKey, u32), f32>;

#[derive(Default)]
struct Pops {
    /// (script s, class, horizontal distance m, ahead of the heading, cause)
    list: Vec<(f32, SizeClass, f32, bool, &'static str, f32)>,
}

#[test]
#[ignore = "needs the real bake and tiles"]
fn low_path_plant_pop_in() {
    let root = std::env::var_os("TIMEFLY_REAL_ASSETS")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets"));
    assert!(
        root.join("data/tiles/manifest.json").exists(),
        "no real bake under {}",
        root.display()
    );
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin {
            file_path: root.to_string_lossy().into_owned(),
            meta_check: AssetMetaCheck::Never,
            ..default()
        },
        ImagePlugin::default(),
        StatesPlugin,
        GlobeDataPlugin::default(),
        RegionPlugin,
    ));
    let deadline = Instant::now() + WALL_LIMIT;
    while *app.world().resource::<State<GlobeLoadState>>().get() != GlobeLoadState::Ready {
        app.update();
        assert!(Instant::now() < deadline, "the globe data did not load");
        std::thread::sleep(Duration::from_millis(1));
    }
    let boreal = LOW_FLIGHT_REGIONS[0];
    app.world_mut().write_message(launch_request(&boreal.arg));
    loop {
        app.update();
        if *app.world().resource::<State<RegionState>>().get() == RegionState::InRegion {
            break;
        }
        assert!(Instant::now() < deadline, "the region did not generate");
        std::thread::sleep(Duration::from_millis(1));
    }
    let grid = app.world().resource::<ActiveRegion>().grid.clone();
    let lod = LodSettings::region();
    let surface = |x: f64, z: f64| flight_surface_m(&grid, &lod, x, z);
    let path = LowPath::plan();

    let natively = PlantSettings::default();
    let web_like = PlantSettings {
        tier: PlantTier::Web,
        mode: GenMode::Budgeted {
            budget: web_plant_budget(),
        },
        caps: PlantTier::Web.caps(),
        crowds: false,
    };
    let slow_web = PlantSettings {
        mode: GenMode::Budgeted {
            budget: web_plant_budget()
                / std::env::var("POP_DIV")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(3),
        },
        ..web_like.clone()
    };
    let only = std::env::var("POP_ONLY").ok();
    for (label, settings) in [
        ("native", natively),
        ("web tier, time-boxed (native CPU)", web_like),
        (
            "web3x: web tier, a third of the time box (a 3x slower CPU)",
            slow_web,
        ),
    ] {
        if only.as_deref().is_some_and(|o| !label.starts_with(o)) {
            continue;
        }
        let mut plants = App::new();
        plants
            .add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<PlantMaterial>()
            .init_asset::<ScatterMaterial>();
        add_headless_plant_systems(&mut plants);
        plants
            .world_mut()
            .resource_mut::<PlantTiles>()
            .record_placement_times();
        plants.insert_resource(settings.clone());
        let frame = Duration::from_micros(16_667);
        let frames = (SCRIPT_SECS * 60.0) as u32;
        let mut prev: Drawn = HashMap::new();
        let mut prev_camera = DVec3::NAN;
        let mut prev_cap = [f32::NAN; 4];
        let mut prev_tiles: HashMap<TileKey, bool> = HashMap::new();
        let mut pops = Pops::default();
        let mut log_frames = Vec::new();
        // Poised at the start as the bench is (it waits a fixed time): until settled, at most
        // 20 s.
        let poised = Instant::now();
        let fly0 = path.at(0.0, surface);
        loop {
            let start = Instant::now();
            plants.insert_resource(PlantView {
                grid: grid.clone(),
                settings: lod,
                camera_local_m: fly0.pos_m,
                heading: DVec2::NEG_Y,
            });
            plants.update();
            if plants.world().resource::<PlantTiles>().settled()
                || poised.elapsed() > Duration::from_secs(20)
            {
                break;
            }
            if let Some(rest) = frame.checked_sub(start.elapsed()) {
                std::thread::sleep(rest);
            }
        }
        log_frames.push(format!(
            "poised {:.1} s, settled {}",
            poised.elapsed().as_secs_f64(),
            plants.world().resource::<PlantTiles>().settled()
        ));
        for f in 0..frames {
            let start = Instant::now();
            let t = f as f32 / 60.0;
            let fly = path.at(t, surface);
            let heading = DVec2::new(-f64::from(fly.yaw.sin()), -f64::from(fly.yaw.cos()));
            // The chase eye sits a little behind and above the fly; the fly itself is close
            // enough for distances of tens of metres.
            let camera = fly.pos_m;
            plants.insert_resource(PlantView {
                grid: grid.clone(),
                settings: lod,
                camera_local_m: camera,
                heading,
            });
            plants.update();
            let tiles = plants.world().resource::<PlantTiles>();
            let cap = [
                tiles.cap_m(SizeClass::Tree),
                tiles.cap_m(SizeClass::Shrub),
                tiles.cap_m(SizeClass::Ground),
                tiles.cap_m(SizeClass::Boulder),
            ];
            let mut now: Drawn = HashMap::new();
            let mut shown_now: HashMap<TileKey, bool> = HashMap::new();
            for tile in tiles.placed() {
                shown_now.insert(tile.key, tile.shown);
                let class = tile.key.class;
                if !tile.shown || !matches!(class, SizeClass::Tree | SizeClass::Shrub) {
                    continue;
                }
                let thin = thin_look(thin_start_m(settings.tier, class), cap[class as usize]);
                let r = tile.key.rect();
                let anchor = DVec3::new(r.min_m[0], 0.0, r.min_m[1]);
                for pool in &tile.pools {
                    for inst in pool.set.iter() {
                        let at = anchor + inst.translation.as_dvec3();
                        let along = DVec2::new(at.x - camera.x, at.z - camera.z).length() as f32;
                        let d3 = at.distance(camera) as f32;
                        let [lo, hi] = pool.lod_m;
                        if d3 < lo || d3 > hi {
                            continue;
                        }
                        let seed = inst.tag & 0xFF_FFFF;
                        let fade = plant_fade(seed, along, thin);
                        if fade > 0.0 {
                            now.insert((tile.key, seed), fade);
                        }
                    }
                }
            }
            if prev_camera.is_finite() {
                for (&(key, seed), _) in now.iter().filter(|(k, _)| !prev.contains_key(k)) {
                    let class = key.class;
                    let tile = tiles.placed().find(|t| t.key == key).unwrap();
                    let plant = tile
                        .plants
                        .iter()
                        .find(|p| p.seed & 0xFF_FFFF == seed)
                        .unwrap();
                    let at = plant.local_m;
                    let then =
                        DVec2::new(at.x - prev_camera.x, at.z - prev_camera.z).length() as f32;
                    let end = class_end_m(settings.tier, class);
                    let prev_cap_c = if prev_cap[class as usize].is_nan() {
                        NO_CAP_M
                    } else {
                        prev_cap[class as usize]
                    };
                    let would = plant_fade(
                        seed,
                        then,
                        thin_look(thin_start_m(settings.tier, class), prev_cap_c),
                    );
                    if would <= 0.5 || then > 0.85 * end {
                        continue;
                    }
                    // Inside the solid part of one of its LOD ranges (3D) a frame earlier, not
                    // in a dithered LOD band.
                    let d3_then = at.distance(prev_camera) as f32;
                    let margin = 0.2 * timefly::scene::full_mesh_range_m(class).unwrap_or(end);
                    let solid = tile.pools.iter().any(|p| {
                        let [lo, hi] = p.lod_m;
                        let lo = if lo > 0.0 { lo + margin } else { 0.0 };
                        p.instances.iter().any(|i| i.tag & 0xFF_FFFF == seed)
                            && d3_then > lo
                            && d3_then < hi - margin
                    });
                    if !solid {
                        continue;
                    }
                    let cause = match prev_tiles.get(&key) {
                        None => "tile placed this frame",
                        Some(false) => "tile shown this frame",
                        Some(true) if cap[class as usize] > prev_cap_c + 0.01 => "cap grew",
                        Some(true) => "set",
                    };
                    let to = DVec2::new(at.x - camera.x, at.z - camera.z);
                    let along = to.length() as f32;
                    let ahead = to.dot(heading) > 0.5 * to.length();
                    pops.list
                        .push((t, class, along, ahead, cause, (at - camera).length() as f32));
                }
            }
            if f % 180 == 0 {
                log_frames.push(format!(
                    "t {t:4.0} s {:?} agl {:5.1} m: {} tiles placed, {} in flight, cap tree {:.0} shrub {:.0}, drawn tree {} shrub {}",
                    Segment::at(t),
                    low_agl_m(t),
                    tiles.placed().count(),
                    tiles.in_flight(),
                    cap[0],
                    cap[1],
                    tiles.drawn(SizeClass::Tree),
                    tiles.drawn(SizeClass::Shrub),
                ));
            }
            prev = now;
            prev_camera = camera;
            prev_cap = cap;
            prev_tiles = shown_now;
            if let Some(rest) = frame.checked_sub(start.elapsed()) {
                std::thread::sleep(rest);
            }
        }
        println!("=== {label} ===");
        for l in &log_frames {
            println!("  {l}");
        }
        let tiles = plants.world().resource::<PlantTiles>();
        for class in SizeClass::ALL {
            let mut ms = tiles.tile_place_ms(class).to_vec();
            if ms.is_empty() {
                continue;
            }
            ms.sort_by(f32::total_cmp);
            println!(
                "  {class:?} tiles placed {}: median {:.1} ms, max {:.1} ms, total {:.0} ms",
                ms.len(),
                ms[ms.len() / 2],
                ms[ms.len() - 1],
                ms.iter().sum::<f32>()
            );
        }
        let mut by: HashMap<(String, u8, &str), Vec<f32>> = HashMap::new();
        for &(t, class, d, ahead, cause, _) in &pops.list {
            if ahead && d < 300.0 {
                by.entry((format!("{:?}", Segment::at(t)), class as u8, cause))
                    .or_default()
                    .push(d);
            }
        }
        let mut keys: Vec<_> = by.keys().cloned().collect();
        keys.sort();
        println!(
            "  pops ahead of the heading within 300 m (fade > 0.5 a frame earlier), by segment, class, cause:"
        );
        for k in keys {
            let mut d = by[&k].clone();
            d.sort_by(f32::total_cmp);
            let q = |p: f64| d[((d.len() - 1) as f64 * p) as usize];
            println!(
                "    {:>10} {:?} {:<24} n {:6}  distance min {:6.1}  p10 {:6.1}  median {:6.1}  max {:6.1}",
                k.0,
                SizeClass::ALL[usize::from(k.1)],
                k.2,
                d.len(),
                d[0],
                q(0.1),
                q(0.5),
                d[d.len() - 1]
            );
        }
        for seg in ["LowPass", "HighPass"] {
            let d: Vec<f32> = pops
                .list
                .iter()
                .filter(|p| {
                    p.3 && format!("{:?}", Segment::at(p.0)) == seg && p.1 == SizeClass::Tree
                })
                .map(|p| p.5)
                .collect();
            let within = |x: f32| d.iter().filter(|&&v| v < x).count();
            println!(
                "  EVAL3D {seg} trees ahead: <50 m {}, <100 m {}, <200 m {}, <300 m {}",
                within(50.0),
                within(100.0),
                within(200.0),
                within(300.0)
            );
        }
        let behind = pops.list.iter().filter(|p| !p.3).count();
        let seen: HashSet<_> = pops.list.iter().map(|p| p.4).collect();
        println!("  ({} pops behind or beside; causes seen {seen:?})", behind);
    }
}
