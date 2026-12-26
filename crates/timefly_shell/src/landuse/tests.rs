use std::path::PathBuf;
use std::time::Duration;

use bevy::asset::AssetMetaCheck;
use bevy::state::app::StatesPlugin;
use timefly_core::geo::latlon_to_geo;
use timefly_core::landuse::values;

use super::*;
use crate::region::frames::CpuGridLoader;

/// The tiny land-use fixture: two 16 × 8 steps (2000 BCE and 1000 BCE) with the top row unknown.
fn tiny_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../timefly/tests/assets")
}

fn manifest_json(edit: impl FnOnce(&mut serde_json::Value)) -> Vec<u8> {
    let mut v: serde_json::Value =
        serde_json::from_slice(&std::fs::read(tiny_root().join(LANDUSE_MANIFEST_PATH)).unwrap())
            .unwrap();
    edit(&mut v);
    serde_json::to_vec(&v).unwrap()
}

const OLDER: YearsBp = YearsBp(4025.0);
const YOUNGER: YearsBp = YearsBp(3025.0);

#[test]
fn the_landuse_manifest_parses() {
    let m = LandUseManifest::parse(&manifest_json(|_| {})).unwrap();
    assert_eq!(m.density_scale, 40.0);
    assert_eq!(m.steps.len(), 2);
    assert_eq!(m.steps[0].label, "2000BC");
    assert_eq!(m.steps[0].path(), "landuse/l2000BC.tfgrid");
    assert_eq!(m.steps[0].settings().bytes, Some(48));
    assert_eq!(m.empty_steps().ages(), [YOUNGER, OLDER]);
    assert_eq!(m.file_at(YOUNGER).unwrap().label, "1000BC");
    assert!(m.file_at(YearsBp(1.0)).is_none());
}

#[test]
fn bad_landuse_manifests_are_errors() {
    let bad = |edit: fn(&mut serde_json::Value), says: &str| {
        let e = LandUseManifest::parse(&manifest_json(edit)).unwrap_err();
        assert!(e.to_string().contains(says), "{e}");
    };
    bad(|v| v["version"] = 2.into(), "version 2");
    bad(|v| v["cells_per_deg"] = 12.into(), "12 cells per degree");
    bad(|v| v["channels"][2] = "pasture".into(), "channels");
    bad(|v| v["density_scale"] = 0.0.into(), "density scale");
    bad(|v| v["steps"] = serde_json::json!([]), "no steps");
    bad(|v| v["steps"][1]["age_years"] = 4025.0.into(), "distinct");
    bad(|v| v["steps"][1]["age_years"] = (-1.0).into(), "distinct");
    bad(
        |v| v["steps"][0]["file"] = "../x.tfgrid".into(),
        "plain file name",
    );
    assert!(LandUseManifest::parse(b"{").is_err());
}

/// An app that loads from the tiny fixture, its land use's manifest given.
fn app_with(manifest: LandUseManifest) -> App {
    app_at(&tiny_root(), manifest)
}

/// An app that loads from `root`, its land use's manifest given.
fn app_at(root: &std::path::Path, manifest: LandUseManifest) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin {
            file_path: root.to_string_lossy().into_owned(),
            meta_check: AssetMetaCheck::Never,
            ..default()
        },
    ))
    .init_asset::<CpuGrid>()
    .init_asset_loader::<CpuGridLoader>()
    .insert_resource(LandUse {
        steps: manifest.empty_steps(),
        state: ManifestState::Ready(Arc::new(manifest)),
        ..default()
    });
    app
}

/// Fetches until the land use for `age` settles (or 10 s pass).
fn fetch_until_settled(app: &mut App, age: YearsBp) -> LandUseFetch {
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    loop {
        app.update();
        let world = app.world_mut();
        let server = world.resource::<AssetServer>().clone();
        let fetched = world.resource_scope(|world, mut landuse: Mut<LandUse>| {
            let mut grids = world.resource_mut::<Assets<CpuGrid>>();
            landuse.fetch(age, &server, &mut grids, 0.0)
        });
        if !matches!(fetched, LandUseFetch::Pending) {
            return fetched;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "land use still loading"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn the_steps_an_age_reads_load_and_interpolate() {
    let mut app = app_with(LandUseManifest::parse(&manifest_json(|_| {})).unwrap());
    let mid = YearsBp(3525.0);
    let LandUseFetch::Ready(steps) = fetch_until_settled(&mut app, mid) else {
        panic!("the fixture's two steps load");
    };
    assert!(steps.ready(mid) && steps.loaded(YOUNGER) && steps.loaded(OLDER));
    let s = values(&steps, latlon_to_geo(10.0, 70.0), mid);
    // Cropland 127 and 254 bytes, halfway: 0.75; grazing 50 → 0 bytes.
    assert!((s.cropland.unwrap() - 0.75).abs() < 1e-3, "{s:?}");
    assert!((s.pasture.unwrap() - 25.0 / 254.0).abs() < 1e-3, "{s:?}");
    // The unknown top row stays unknown, never zero.
    assert_eq!(values(&steps, latlon_to_geo(85.0, 0.0), mid).cropland, None);
    // The session's steps serve readers that can't wait, at that age only.
    let landuse = app.world().resource::<LandUse>();
    assert!(landuse.steps_for(mid).ready(mid));
    assert!(
        !landuse
            .steps_for(YearsBp(12_000.0))
            .ready(YearsBp(12_000.0))
    );
}

#[test]
fn an_age_older_than_hyde_or_without_a_manifest_is_unavailable() {
    let mut app = app_with(LandUseManifest::parse(&manifest_json(|_| {})).unwrap());
    assert!(matches!(
        fetch_until_settled(&mut app, YearsBp(12_000.0)),
        LandUseFetch::Unavailable
    ));
    let mut app = app_with(LandUseManifest::parse(&manifest_json(|_| {})).unwrap());
    app.world_mut().resource_mut::<LandUse>().state = ManifestState::Failed;
    assert!(matches!(
        fetch_until_settled(&mut app, OLDER),
        LandUseFetch::Unavailable
    ));
}

/// A step whose file is missing leaves the regions that read it natural, and isn't loaded again
/// until its retry is due (the missing file is a permanent error, so never).
#[test]
fn a_missing_step_is_unavailable_and_not_reloaded() {
    let manifest = LandUseManifest::parse(&manifest_json(|v| {
        v["steps"][1]["file"] = "lmissing.tfgrid".into();
    }))
    .unwrap();
    let mut app = app_with(manifest);
    assert!(matches!(
        fetch_until_settled(&mut app, YOUNGER),
        LandUseFetch::Unavailable
    ));
    let landuse = app.world().resource::<LandUse>();
    assert!(landuse.loading.is_empty());
    assert_eq!(landuse.failures.len(), 1);
    assert!(
        landuse.failures["landuse/lmissing.tfgrid"]
            .retry_at_s
            .is_none()
    );
    assert!(matches!(
        fetch_until_settled(&mut app, YOUNGER),
        LandUseFetch::Unavailable
    ));
    assert!(app.world().resource::<LandUse>().loading.is_empty());
    // The other step still loads.
    assert!(matches!(
        fetch_until_settled(&mut app, OLDER),
        LandUseFetch::Ready(_)
    ));
}

/// A file that doesn't match its manifest entry is refused, not used.
#[test]
fn a_step_that_fails_its_hash_is_unavailable() {
    let manifest = LandUseManifest::parse(&manifest_json(|v| {
        v["steps"][0]["sha256"] = "00".repeat(32).into();
    }))
    .unwrap();
    let mut app = app_with(manifest);
    assert!(matches!(
        fetch_until_settled(&mut app, OLDER),
        LandUseFetch::Unavailable
    ));
}

#[test]
fn the_gate_settles_once_and_works_without_the_plugin() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<CpuGrid>();
    let server = app.world().resource::<AssetServer>().clone();
    let mut grids = Assets::default();
    let world = app.world_mut();
    let mut params = bevy::ecs::system::SystemState::<LandUseGate>::new(world);
    let mut gate = params.get_mut(world).unwrap();
    let mut wait = LandUseWait::default();
    assert!(matches!(
        gate.region_landuse(OLDER, &mut wait, &server, &mut grids, 0.0),
        Some(None)
    ));
    let mut given_up = LandUseWait::default();
    gate.give_up(&mut given_up, "hold");
    assert!(matches!(given_up.settled, Some(None)));
    assert_eq!(given_up.fallback, timefly_flow::Fallback::Deadline);
}

/// Through the plugin: the manifest loads once the globe data is ready, and the steps follow.
#[test]
fn the_plugin_loads_the_manifest_after_the_globe() {
    use crate::data::{GlobeDataPlugin, GlobeLoadState};
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin {
            file_path: tiny_root().to_string_lossy().into_owned(),
            meta_check: AssetMetaCheck::Never,
            ..default()
        },
        ImagePlugin::default(),
        StatesPlugin,
        GlobeDataPlugin::default(),
    ))
    .init_asset::<CpuGrid>()
    .init_asset_loader::<CpuGridLoader>()
    .add_plugins(LandUsePlugin);
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while app.world().resource::<LandUse>().manifest().is_none() {
        app.update();
        assert!(
            *app.world().resource::<State<GlobeLoadState>>().get() != GlobeLoadState::Failed,
            "the tiny bake failed to load"
        );
        assert!(
            std::time::Instant::now() < deadline,
            "the land-use manifest is still loading"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(matches!(
        fetch_until_settled(&mut app, OLDER),
        LandUseFetch::Ready(_)
    ));
}

/// The cache keeps the last [`LANDUSE_CACHE_STEPS`] steps fetched, and never drops a needed one.
#[test]
fn the_cache_drops_the_least_recent_steps() {
    // Six steps (ages 1000 to 6000 years), each a copy of one fixture step in a scratch root.
    let root = std::env::temp_dir().join(format!("timefly-landuse-cache-{}", std::process::id()));
    std::fs::create_dir_all(root.join("landuse")).unwrap();
    let bytes = std::fs::read(tiny_root().join("landuse/l2000BC.tfgrid")).unwrap();
    for k in 1..=6 {
        std::fs::write(root.join(format!("landuse/l{k}.tfgrid")), &bytes).unwrap();
    }
    let manifest = LandUseManifest::parse(&manifest_json(|v| {
        let step = v["steps"][0].clone();
        v["steps"] = (1..=6)
            .map(|k| {
                let mut s = step.clone();
                s["age_years"] = (f64::from(k) * 1000.0).into();
                s["file"] = format!("l{k}.tfgrid").into();
                s
            })
            .collect();
    }))
    .unwrap();
    let mut app = app_at(&root, manifest);
    for age in [1000.0, 2000.0, 3000.0, 4000.0, 5000.0, 6000.0] {
        assert!(matches!(
            fetch_until_settled(&mut app, YearsBp(age)),
            LandUseFetch::Ready(_)
        ));
    }
    let landuse = app.world().resource::<LandUse>();
    let loaded: Vec<f64> = landuse
        .steps
        .ages()
        .iter()
        .filter(|a| landuse.steps.loaded(**a))
        .map(|a| a.0)
        .collect();
    assert_eq!(loaded, [3000.0, 4000.0, 5000.0, 6000.0]);
    // Between two steps, both stay.
    assert!(matches!(
        fetch_until_settled(&mut app, YearsBp(1500.0)),
        LandUseFetch::Ready(s) if s.ready(YearsBp(1500.0))
    ));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn abandoned_interpolation_releases_both_handles() {
    let mut app = app_with(LandUseManifest::parse(&manifest_json(|_| {})).unwrap());
    app.add_systems(Last, release_abandoned_steps);
    let world = app.world_mut();
    let server = world.resource::<AssetServer>().clone();
    world.resource_scope(|world, mut landuse: Mut<LandUse>| {
        let mut grids = world.resource_mut::<Assets<CpuGrid>>();
        assert!(matches!(
            landuse.fetch(YearsBp(3525.0), &server, &mut grids, 0.0),
            LandUseFetch::Pending
        ));
    });
    app.update();
    assert_eq!(app.world().resource::<LandUse>().loading.len(), 2);
    app.update();
    assert!(app.world().resource::<LandUse>().loading.is_empty());
    assert!(matches!(
        fetch_until_settled(&mut app, YOUNGER),
        LandUseFetch::Ready(_)
    ));
}

#[test]
fn a_completed_bracket_is_accounted_for_when_its_partner_fails() {
    let mut app = app_with(LandUseManifest::parse(&manifest_json(|_| {})).unwrap());
    let server = app.world().resource::<AssetServer>().clone();
    let handle = app
        .world_mut()
        .resource_scope(|world, mut landuse: Mut<LandUse>| {
            let mut grids = world.resource_mut::<Assets<CpuGrid>>();
            assert!(matches!(
                landuse.fetch(YOUNGER, &server, &mut grids, 0.0),
                LandUseFetch::Pending
            ));
            landuse
                .failures
                .entry("landuse/l2000BC.tfgrid".into())
                .or_default()
                .record(false, 0.0);
            landuse.loading[0].handle.clone()
        });
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while !server.is_loaded(&handle) {
        assert!(std::time::Instant::now() < deadline);
        app.update();
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(matches!(
        fetch_until_settled(&mut app, YearsBp(3525.0)),
        LandUseFetch::Unavailable
    ));
    let landuse = app.world().resource::<LandUse>();
    assert!(landuse.steps.loaded(YOUNGER));
    assert_eq!(landuse.recent, [YOUNGER]);
    assert!(landuse.loading.is_empty());
}
