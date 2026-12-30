//! Core Bevy runtime shell shared by `timefly` and the plugin crates (`timefly_settlement_scene`,
//! `timefly_ui`, `timefly_plants`, `timefly_underwater`, `timefly_bench`).

pub mod aerialways;
pub mod airports;
pub mod airships;
pub mod application;
pub mod args;
pub mod art;
pub mod asset_retry;
pub mod audio;
pub mod balloons;
pub mod bathers;
pub mod boulders;
pub mod build_features;
pub mod caulkers;
#[cfg(not(target_arch = "wasm32"))]
pub mod check_data;
pub mod clock;
pub mod cloud;
pub mod clusters;
pub mod creature;
pub mod data;
pub mod device_tilt;
pub mod diagnostics;
pub mod discoveries;
#[cfg(not(target_arch = "wasm32"))]
pub mod downloads;
pub mod escalators;
pub mod flight_input;
pub mod fly_camera;
pub mod geolocation;
pub mod globe;
pub mod globe_flight;
pub mod gpu;
pub mod gpu_table;
pub mod grid_load;
pub mod hydro;
pub mod idle_views;
pub mod landmarks;
pub mod landuse;
pub mod navigation;
pub mod night;
pub mod people;
pub mod railways;
pub mod region;
pub mod render_origin;
pub mod resume;
#[cfg(not(target_arch = "wasm32"))]
pub mod ridged_bake;
pub mod scatter;
pub mod scene;
pub mod session;
pub mod settings;
pub mod sky;
pub mod spotting;
pub mod storage;
pub mod subway;
pub mod swings;
pub mod tables;
pub mod tanks;
#[cfg(not(target_arch = "wasm32"))]
pub mod task_pools;
pub mod terrain;
pub mod textures;
pub mod time;
pub mod ui_bridge;
#[cfg(not(target_arch = "wasm32"))]
pub mod updates;
pub mod usage;
pub mod volcano;
pub mod voxel_bridge;
pub mod warplanes;
pub mod water;
pub mod waterfalls;
#[cfg(target_arch = "wasm32")]
pub mod web_startup;
pub mod webgl;
pub mod wildlife_bridge;
#[cfg(not(target_arch = "wasm32"))]
pub mod window_memory;
pub mod work;

pub use voxel_bridge as voxel;

pub fn osm_assets() -> String {
    survey_assets(include_str!("../../../data/osm/history/revision.txt"))
}

pub fn ohm_assets() -> String {
    survey_assets(include_str!("../../../data/historical/revision.txt"))
}

pub fn modern_assets() -> String {
    survey_assets(include_str!("../../../data/modern/revision.txt"))
}

/// The railway tiles, compressed for the browser. [`railways`] asks for them by number.
pub fn railway_assets() -> String {
    let root = survey_assets(include_str!("../../../data/railways/revision.txt"));
    format!("{root}/railways-web")
}

fn survey_assets(revision: &str) -> String {
    let revision = revision.trim();
    format!("https://raw.githubusercontent.com/adsouza/time-fly-data/{revision}")
}
