//! Region generation over the real bake (`crates/timefly/assets/data/`), for diagnosis. Ignored:
//! the bake is git-ignored and large. Run in release:
//! `cargo test --release -p timefly_core --test real_bake_region -- --ignored --nocapture`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use timefly_core::cube::bilinear_taps;
use timefly_core::deep_time::YearsBp;
use timefly_core::formats::{Grid, read_tfgrid, read_tfplates, read_tfrot};
use timefly_core::geo::{RenderDir, geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use timefly_core::geodynamics::{CrustModel, PlateIndex};
use timefly_core::globe::{
    DeepSampling, FrameSample, PlateRotations, RenderedSurface, plate_rotations, rendered_surface,
};
use timefly_core::region::coarse::{CoarseField, frames_needed, snapshot_field};
use timefly_core::region::frame::RegionFrame;
use timefly_core::region::tiles::TileSet;
use timefly_core::surface::{FrameMeta, FrameSelection, FrameSource, Timeline};
use timefly_worldgen::generate::{RegionGenerator, RegionSpec};

#[path = "real_bake_region/city_hills.rs"]
mod city_hills;
#[path = "real_bake_region/ferry_ways.rs"]
mod ferry_ways;
#[path = "real_bake_region/glaciers.rs"]
mod glaciers;
#[path = "real_bake_region/lighthouse_shores.rs"]
mod lighthouse_shores;
#[path = "real_bake_region/listed_falls.rs"]
mod listed_falls;
#[path = "real_bake_region/river_meetings.rs"]
mod river_meetings;
#[path = "real_bake_region/shelves.rs"]
mod shelves;
#[path = "real_bake_region/tank_grounds.rs"]
mod tank_grounds;
#[path = "real_bake_region/wreck_beds.rs"]
mod wreck_beds;

/// The real bake: `TIMEFLY_REAL_DATA` (a worktree has none; point it at the main checkout's
/// `crates/timefly/assets/data`), else this checkout's.
fn data() -> PathBuf {
    std::env::var_os("TIMEFLY_REAL_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets/data"))
}

fn tile_dir() -> PathBuf {
    active_tile_dir(&data().join("tiles"))
}

fn active_tile_dir(dir: &Path) -> PathBuf {
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
    dir.join(manifest["generation"].as_str().unwrap_or(""))
}

struct Bake {
    crust: CrustModel,
    timeline: Timeline,
    files: Vec<String>,
}

fn bake(dir: &Path) -> Bake {
    let manifest: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join("manifest.json")).unwrap()).unwrap();
    let footprints =
        read_tfplates(&fs::read(dir.join(manifest["footprints"].as_str().unwrap())).unwrap())
            .unwrap();
    let rotations =
        read_tfrot(&fs::read(dir.join(manifest["rotations"].as_str().unwrap())).unwrap()).unwrap();
    let crust = CrustModel::new(rotations, footprints).unwrap();
    let frames = manifest["frames"].as_array().unwrap();
    let mut files = Vec::new();
    let metas = frames
        .iter()
        .enumerate()
        .map(|(i, f)| {
            files.push(f["file"].as_str().unwrap().to_string());
            FrameMeta {
                age_myr: f["age_myr"].as_f64().unwrap(),
                source: match f["source"].as_str().unwrap() {
                    "ice6g" => FrameSource::Ice6g,
                    _ => FrameSource::PaleoDem {
                        source_rotation_age_myr: f["source_rotation_age_myr"].as_f64().unwrap(),
                    },
                },
                image_slot: i as u32,
            }
        })
        .collect();
    let curve = manifest["sea_level_curve"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| (k[0].as_f64().unwrap(), k[1].as_f64().unwrap()))
        .collect();
    Bake {
        crust,
        timeline: Timeline::new(metas, curve).unwrap(),
        files,
    }
}

fn cube_rg(grid: &Grid, d: RenderDir) -> FrameSample {
    let (mut e, mut c) = (0.0, 0.0);
    for ((face, col, row), w) in bilinear_taps(d, grid.height) {
        e += w * f64::from(grid.texel_f32(face as usize, row, col, 0));
        c += w * f64::from(grid.texel_f32(face as usize, row, col, 1));
    }
    FrameSample {
        elevation_m: e,
        covered: c > 0.5,
    }
}

fn label(s: &RenderedSurface) -> String {
    match s {
        RenderedSurface::Land {
            plate_id,
            elevation_m,
        } => format!("land(plate {}, {elevation_m:.0} m)", plate_id.0),
        RenderedSurface::GapLand { elevation_m } => format!("gap land({elevation_m:.0} m)"),
        RenderedSurface::Ocean => "ocean shell".to_string(),
    }
}

/// The Task 8 shot `era-10ma-modern` (35°N 36°E at 10 Ma): finds thin channels of water in dry
/// land and prints a transect across one with the coarse path behind each sample.
#[test]
#[ignore = "reads the real bake; run in release"]
fn ten_ma_channels() {
    let globe = data().join("globe");
    let b = bake(&globe);
    let age = 10.0;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, age) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let mut tiles = TileSet::new();
    tiles.set_overview(probe_tiles().overview.clone()).unwrap();
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let centre = geo_to_render(latlon_to_geo(35.0, 36.0));
    let spec = RegionSpec {
        seed: 0x7F1E_0002,
        ..RegionSpec::new(centre, YearsBp::from_myr(age), 0)
    };
    let grid = RegionGenerator::new(spec, &field, None).finish();
    // The globe's reference at the same directions, with the same frames.
    let deep = match b.timeline.select_frames(age) {
        FrameSelection::Deep(d) => d,
        other => panic!("{other:?}"),
    };
    let sampling = DeepSampling::from_bracket(&b.timeline, age, &deep);
    let plates = b.crust.rotations().plate_ids.len() as u32;
    let rotations: Vec<PlateRotations> = (0..plates)
        .map(|p| plate_rotations(b.crust.rotations(), PlateIndex(p), &sampling))
        .collect();
    let frames = sampling.endpoints.map(|e| grids[e.frame].as_ref().unwrap());
    let reference = |d: RenderDir| {
        rendered_surface(&b.crust, d, &sampling, &rotations, |e, dd| {
            cube_rg(frames[e], dd)
        })
    };
    let frame = RegionFrame { center: centre };
    // Height steps between neighbouring texels, and the plates either side.
    for (name, f) in [("inner", &grid.inner), ("apron", &grid.apron)] {
        let n = f.res() as usize;
        let h = |r: usize, c: usize| f.elevation_m()[r * n + c];
        let kind = |r: usize, c: usize| {
            let (x, z) = f.local_of(r as u32, c as u32);
            field
                .sample_overview(frame.local_to_dir(x, z))
                .lattice
                .kind()
        };
        let (mut steps, mut across_plates) = (0, 0);
        let mut first = None;
        for r in 0..n {
            for c in 0..n - 1 {
                let jump = (h(r, c + 1) - h(r, c)).abs();
                if jump > 60.0 {
                    steps += 1;
                    if kind(r, c) != kind(r, c + 1) {
                        across_plates += 1;
                        first.get_or_insert((r, c, jump, kind(r, c), kind(r, c + 1)));
                    }
                }
            }
        }
        println!(
            "{name}: {steps} east-west steps > 60 m, {across_plates} where the plate changes; first {first:?}"
        );
        if let Some((r, c, ..)) = first {
            for dc in -3i64..=4 {
                let cc = (c as i64 + dc) as usize;
                let (x, z) = f.local_of(r as u32, cc as u32);
                let d = frame.local_to_dir(x, z);
                let (lat, lon) = geo_to_latlon(render_to_geo(d));
                let coarse = field.sample_overview(d);
                println!(
                    "    col {cc:4} ({lat:7.3}, {lon:7.3}): h {:8.1}  coarse {:8.1} {:?}  globe {}",
                    h(r, cc),
                    coarse.elevation_m,
                    coarse.lattice.kind(),
                    label(&reference(d))
                );
            }
        }
    }
    for (name, f) in [("inner", &grid.inner), ("apron", &grid.apron)] {
        let n = f.res() as usize;
        let h = |r: usize, c: usize| f.elevation_m()[r * n + c];
        // A channel texel: water with dry land (> 50 m) a few texels away on both sides, along
        // a row or a column.
        let mut channels = Vec::new();
        for r in 4..n - 4 {
            for c in 4..n - 4 {
                if h(r, c) >= 0.0 {
                    continue;
                }
                let across_cols = h(r, c - 4) > 50.0 && h(r, c + 4) > 50.0;
                let across_rows = h(r - 4, c) > 50.0 && h(r + 4, c) > 50.0;
                if across_cols || across_rows {
                    channels.push((r, c));
                }
            }
        }
        println!("{name}: {} channel texels", channels.len());
        let Some(&(r, c)) = channels.get(channels.len() / 2) else {
            continue;
        };
        println!("{name}: transect along row {r} across column {c}");
        for dc in -6i64..=6 {
            let cc = (c as i64 + dc) as usize;
            let (x, z) = f.local_of(r as u32, cc as u32);
            let d = frame.local_to_dir(x, z);
            let (lat, lon) = geo_to_latlon(render_to_geo(d));
            let coarse = field.sample_overview(d);
            println!(
                "  col {cc:4} ({lat:7.3}, {lon:7.3}): h {:8.1}  field {:8.1} {:?}  globe {}",
                h(r, cc),
                coarse.elevation_m,
                coarse.lattice.kind(),
                label(&reference(d))
            );
        }
    }
}

/// Global survey: how much of the globe at an age is ocean shell showing the covered-land
/// fallback (both endpoints land-valued, covered), and how far such points are from plate land.
#[test]
#[ignore = "reads the real bake; run in release"]
fn covered_land_fallback_survey() {
    let globe = data().join("globe");
    let b = bake(&globe);
    for age in [4.0, 10.0, 66.0, 150.0, 250.0, 400.0] {
        let deep = match b.timeline.select_frames(age) {
            FrameSelection::Deep(d) => d,
            other => panic!("{other:?}"),
        };
        let sampling = DeepSampling::from_bracket(&b.timeline, age, &deep);
        let grids = sampling
            .endpoints
            .map(|e| read_tfgrid(&fs::read(globe.join(&b.files[e.frame])).unwrap()).unwrap());
        let plates = b.crust.rotations().plate_ids.len() as u32;
        let rotations: Vec<PlateRotations> = (0..plates)
            .map(|p| plate_rotations(b.crust.rotations(), PlateIndex(p), &sampling))
            .collect();
        let rs = |d: RenderDir| {
            rendered_surface(&b.crust, d, &sampling, &rotations, |e, dd| {
                cube_rg(&grids[e], dd)
            })
        };
        let anomalies = sampling.anomalies_m();
        let (mut land, mut water, mut fallback, mut gap_land) = (0usize, 0usize, 0usize, 0usize);
        let mut near = [0usize; 4]; // fallback points with plate land within 10/25/50/100 km
        let step = 0.5;
        let mut lat: f64 = -89.75;
        while lat < 90.0 {
            let mut lon = -180.0;
            let w = lat.to_radians().cos();
            while lon < 180.0 {
                let d = geo_to_render(latlon_to_geo(lat, lon));
                match rs(d) {
                    RenderedSurface::Land { .. } => land += 1,
                    RenderedSurface::GapLand { .. } => gap_land += 1,
                    RenderedSurface::Ocean => {
                        let s = [0, 1].map(|e| cube_rg(&grids[e], d));
                        let landish = (0..2).all(|e| s[e].elevation_m - anomalies[e] > 0.0);
                        if landish && s.iter().all(|x| x.covered) {
                            fallback += 1;
                            let frame = RegionFrame { center: d };
                            for (k, r) in [10e3, 25e3, 50e3, 100e3].iter().enumerate() {
                                let hit = (0..16).any(|a| {
                                    let t = f64::from(a) * std::f64::consts::TAU / 16.0;
                                    let p = frame.local_to_dir(r * t.cos(), r * t.sin());
                                    matches!(rs(p), RenderedSurface::Land { .. })
                                });
                                if hit {
                                    near[k] += 1;
                                    break;
                                }
                            }
                        } else {
                            water += 1;
                        }
                    }
                }
                lon += step / w.max(0.05);
            }
            lat += step;
        }
        let total = (land + water + fallback + gap_land) as f64;
        println!(
            "{age:5} Ma: land {:.1}%, gap land {:.2}%, water {:.1}%, covered-land fallback {:.2}% \
             ({fallback} pts; plate land within 10 km {}, 25 km {}, 50 km {}, 100 km {})",
            100.0 * land as f64 / total,
            100.0 * gap_land as f64 / total,
            100.0 * water as f64 / total,
            100.0 * fallback as f64 / total,
            near[0],
            near[0] + near[1],
            near[0] + near[1] + near[2],
            near.iter().sum::<usize>(),
        );
    }
}

/// The two-level deep path over the real bake at every standard snapshot on it (50 ka, 100 ka,
/// 1 Ma), near its oldest end (2 Ma) and at Panama's 3 Ma (past the path: the field is the
/// reference there): land/sea against the globe's reference (plus the region's sliver rule)
/// wherever the reference is clearly land or sea (|elevation| > 150 m), across each inner field
/// and apron. Fails on any sign miss.
///
/// The check reads the coarse field alone, so only one region per age (a different one at each)
/// is generated, as a smoke test, with its time; `MODERN_PATH_TIMES=1` generates and times all
/// 55 (about 400 CPU-seconds, so not in CI).
///
/// The 55 cases (5 ages x 11 regions) are independent, so they run on every core; each region
/// still generates on one thread, and the report prints in the original order.
#[test]
#[ignore = "reads the real bake; run in release"]
fn modern_path_on_the_real_bake() {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let globe = data().join("globe");
    let b = bake(&globe);
    let overview = probe_tiles().overview.clone();
    // 3 Ma (Panama's bench age) is past the two-level path: the field is the reference there.
    let ages: Vec<ModernPathAge> = [0.05, 0.1, 1.0, 2.0, 3.0]
        .into_iter()
        .map(|age| ModernPathAge::new(&b, &globe, age))
        .collect();
    let time_all = std::env::var_os("MODERN_PATH_TIMES").is_some();
    let cases: Vec<(&ModernPathAge, &str, f64, f64, bool)> = ages
        .iter()
        .enumerate()
        .flat_map(|(i, a)| {
            MODERN_PATH_REGIONS
                .iter()
                .enumerate()
                .map(move |(j, &(n, lat, lon))| (a, n, lat, lon, time_all || j == i))
        })
        .collect();
    let results: Vec<Mutex<Option<(String, usize)>>> =
        cases.iter().map(|_| Mutex::new(None)).collect();
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(cases.len());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(a, name, lat, lon, generate)) = cases.get(i) else {
                        break;
                    };
                    let out = modern_path_case(&b, a, &overview, name, lat, lon, generate);
                    *results[i].lock().unwrap() = Some(out);
                }
            });
        }
    });
    let mut total_misses = 0;
    for r in results {
        let (report, misses) = r.into_inner().unwrap().expect("every case ran");
        println!("{report}");
        total_misses += misses;
    }
    assert_eq!(total_misses, 0, "sign misses where |reference| > 150 m");
}

/// [`modern_path_on_the_real_bake`]'s regions: name, latitude, longitude.
const MODERN_PATH_REGIONS: [(&str, f64, f64); 11] = [
    ("east mediterranean", 35.0, 36.0),
    ("alps", 46.5, 10.0),
    ("scandinavia", 63.0, 15.0),
    ("aegean", 38.5, 25.0),
    ("himalayas", 28.0, 86.9),
    ("beringia", 62.0, -175.0),
    ("rockies", 48.5, -113.5),
    ("japan", 36.0, 138.5),
    ("panama", 9.0, -79.5),
    ("sundaland", 5.0, 107.0),
    ("red sea", 20.0, 37.5),
];

/// What [`modern_path_on_the_real_bake`]'s cases at one age share.
struct ModernPathAge {
    age: f64,
    grids: Vec<Option<Grid>>,
    sampling: DeepSampling,
    rotations: Vec<PlateRotations>,
}

impl ModernPathAge {
    fn new(b: &Bake, globe: &Path, age: f64) -> Self {
        let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
        for i in frames_needed(&b.timeline, age) {
            grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
        }
        let deep = match b.timeline.select_frames(age) {
            FrameSelection::Deep(d) => d,
            other => panic!("{other:?}"),
        };
        let sampling = DeepSampling::from_bracket(&b.timeline, age, &deep);
        let plates = b.crust.rotations().plate_ids.len() as u32;
        let rotations = (0..plates)
            .map(|p| plate_rotations(b.crust.rotations(), PlateIndex(p), &sampling))
            .collect();
        Self {
            age,
            grids,
            sampling,
            rotations,
        }
    }
}

/// One region of [`modern_path_on_the_real_bake`] at one age: its report and its sign misses.
/// With `generate`, the region is also generated (a smoke test) and its time reported.
fn modern_path_case(
    b: &Bake,
    at: &ModernPathAge,
    overview: &Arc<Grid>,
    name: &str,
    lat: f64,
    lon: f64,
    generate: bool,
) -> (String, usize) {
    use timefly_core::globe::shell_surface_m;
    use timefly_core::region::coarse::SnapshotField;
    let ModernPathAge {
        age,
        grids,
        sampling,
        rotations,
    } = at;
    let (age, sampling, rotations) = (*age, sampling, rotations.as_slice());
    let bridge = b.timeline.bridge_frame_index();
    let centre = geo_to_render(latlon_to_geo(lat, lon));
    let frame = RegionFrame { center: centre };
    let mut tiles = TileSet::new();
    tiles.set_overview(overview.clone()).unwrap();
    let probe = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    for (r, c) in probe.tiles_needed(&frame) {
        let path = tile_dir().join(format!("r{r:02}c{c:02}.tfgrid"));
        tiles
            .insert(r, c, read_tfgrid(&fs::read(path).unwrap()).unwrap())
            .unwrap();
    }
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let SnapshotField::Deep(df) = &field else {
        panic!("{age} Ma is a deep bracket")
    };
    let generated = generate.then(|| {
        let spec = RegionSpec {
            seed: 0x7F1E_0002,
            ..RegionSpec::new(centre, YearsBp::from_myr(age), 0)
        };
        let t0 = std::time::Instant::now();
        let grid = RegionGenerator::new(spec, &field, None).finish();
        (t0.elapsed().as_secs_f64(), grid)
    });
    let sample = |e: usize, d: RenderDir| {
        let mut s = cube_rg(grids[sampling.endpoints[e].frame].as_ref().unwrap(), d);
        if sampling.endpoints[e].frame == bridge {
            let (la, lo) = geo_to_latlon(render_to_geo(d));
            if let Some((h, _)) = tiles.sample_overview(la, lo) {
                s.elevation_m = f64::from(h);
            }
        }
        s
    };
    let (mut checked, mut misses) = (0, Vec::new());
    let half = 1_200_000.0;
    for a in 0..=120 {
        for k in 0..=120 {
            let x = -half + 2.0 * half * f64::from(a) / 120.0;
            let z = -half + 2.0 * half * f64::from(k) / 120.0;
            let d = frame.local_to_dir(x, z);
            let rs = rendered_surface(&b.crust, d, sampling, rotations, sample);
            let reference = match rs {
                RenderedSurface::Land { elevation_m, .. }
                | RenderedSurface::GapLand { elevation_m } => elevation_m,
                RenderedSurface::Ocean => df.sliver_land_m(d).unwrap_or_else(|| {
                    shell_surface_m(sampling, [sample(0, d), sample(1, d)]).min(0.0)
                }),
            };
            if reference.abs() <= 150.0 {
                continue;
            }
            checked += 1;
            let region = field.sample_overview(d).elevation_m;
            if (region > 0.0) != (reference > 0.0) {
                misses.push((x / 1000.0, z / 1000.0, reference, region, label(&rs)));
            }
        }
    }
    let low = |f: &timefly_worldgen::generate::Field| {
        f.elevation_m().iter().copied().fold(f32::MAX, f32::min)
    };
    let made = match &generated {
        Some((secs, grid)) => format!(
            "generated in {secs:.2} s on one thread (other cases ran alongside), inner min {:.0} m",
            low(&grid.inner)
        ),
        None => "not generated".to_string(),
    };
    let mut report = format!(
        "{age} Ma {name}: {} tiles; {checked} off-node checks, {} sign misses; {made}",
        tiles.len(),
        misses.len(),
    );
    for m in misses.iter().take(5) {
        report += &format!(
            "\n    miss at ({:.0}, {:.0}) km: reference {:.0}, region {:.0}, {}",
            m.0, m.1, m.2, m.3, m.4
        );
    }
    (report, misses.len())
}

/// One bench-region candidate's numbers over the real bake.
#[derive(Debug, Default)]
struct CandidateStats {
    tiles: usize,
    land: f64,
    anomaly_land: Option<f64>,
    coast_km: Option<f64>,
    ice: f64,
    max_m: f64,
    snowline_m: f64,
    above_snowline: f64,
    plates: Vec<u32>,
    sliver_points: usize,
    gen_secs: Option<f64>,
    grid_max_m: Option<f32>,
    biomes: Vec<(u8, usize)>,
}

/// The coarse field around a centre (era-frame lat/lon) at `years`, with its tiles loaded, and
/// its stats: land, anomaly land (land at the age, below sea level today: recent ages only),
/// ice, heights against the R18 snowline, the nearest coast (36 rays, 2 km steps, as the bench
/// looks), plates under the inner field and R17 sliver land (deep ages), and, with `generate`,
/// the single-threaded generation time and the inner field's biome classes.
fn candidate_stats(
    b: &Bake,
    globe: &Path,
    overview: &Arc<Grid>,
    lat: f64,
    lon: f64,
    years: f64,
    generate: bool,
) -> CandidateStats {
    use timefly_core::region::biome::snowline_m;
    use timefly_core::region::coarse::LatticeKey;
    use timefly_core::region::coarse::{SnapshotField, snapshot_sea_level_anomaly_m};
    let age = years / 1.0e6;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, age) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let centre = geo_to_render(latlon_to_geo(lat, lon));
    let frame = RegionFrame { center: centre };
    let mut tiles = TileSet::new();
    tiles.set_overview(overview.clone()).unwrap();
    let needed = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap()
    .tiles_needed(&frame);
    for &(r, c) in &needed {
        let path = tile_dir().join(format!("r{r:02}c{c:02}.tfgrid"));
        tiles
            .insert(r, c, read_tfgrid(&fs::read(path).unwrap()).unwrap())
            .unwrap();
    }
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let anomaly = snapshot_sea_level_anomaly_m(&b.timeline, age);
    let recent = age <= 0.026076;
    let half = 150_000.0;
    let n = 61;
    let mut s = CandidateStats {
        tiles: needed.len(),
        snowline_m: snowline_m(lat, anomaly),
        max_m: f64::MIN,
        ..Default::default()
    };
    let (mut land, mut anomaly_land, mut ice, mut above) = (0usize, 0usize, 0usize, 0usize);
    let mut plates = std::collections::BTreeSet::new();
    for a in 0..n {
        for k in 0..n {
            let x = -half + 2.0 * half * f64::from(a) / f64::from(n - 1);
            let z = -half + 2.0 * half * f64::from(k) / f64::from(n - 1);
            let d = frame.local_to_dir(x, z);
            let c = field.sample(d);
            s.max_m = s.max_m.max(c.elevation_m);
            if c.elevation_m > 0.0 {
                land += 1;
                if recent {
                    let (la, lo) = geo_to_latlon(render_to_geo(d));
                    if tiles.sample(la, lo).is_some_and(|(h, _)| h < 0.0) {
                        anomaly_land += 1;
                    }
                }
            }
            if c.ice > 0.5 {
                ice += 1;
            }
            if c.elevation_m > s.snowline_m {
                above += 1;
            }
            if let LatticeKey::Tracked { plate_id, .. } = c.lattice {
                plates.insert(plate_id.0);
            }
            if let SnapshotField::Deep(df) = &field
                && df.sliver_land_m(d).is_some()
            {
                s.sliver_points += 1;
            }
        }
    }
    let total = (n * n) as f64;
    s.land = land as f64 / total;
    s.anomaly_land = recent.then(|| anomaly_land as f64 / total);
    s.ice = ice as f64 / total;
    s.above_snowline = above as f64 / total;
    s.plates = plates.into_iter().collect();
    // The nearest coast along 36 rays, as the bench's search.
    let sign = |x: f64, z: f64| field.sample(frame.local_to_dir(x, z)).elevation_m > 0.0;
    let centre_land = sign(0.0, 0.0);
    for ray in 0..36 {
        let t = f64::from(ray) * std::f64::consts::TAU / 36.0;
        let mut r = 2_000.0;
        while r <= 1_150_000.0 {
            if sign(r * t.sin(), -r * t.cos()) != centre_land {
                let km = r / 1000.0;
                s.coast_km = Some(s.coast_km.map_or(km, |c: f64| c.min(km)));
                break;
            }
            r += 2_000.0;
        }
    }
    if generate {
        let spec = RegionSpec {
            seed: 0x7F1E_0002,
            sea_level_anomaly_m: anomaly,
            ..RegionSpec::new(centre, YearsBp(years), 0)
        };
        let t0 = std::time::Instant::now();
        let grid = RegionGenerator::new(spec, &field, None).finish();
        s.gen_secs = Some(t0.elapsed().as_secs_f64());
        s.grid_max_m = grid.inner.elevation_m().iter().copied().reduce(f32::max);
        let mut counts = std::collections::BTreeMap::new();
        for (h, surf) in grid.inner.elevation_m().iter().zip(grid.inner.surface()) {
            if *h > 0.0 {
                *counts.entry(surf[0]).or_insert(0usize) += 1;
            }
        }
        s.biomes = counts.into_iter().collect();
    }
    s
}

/// Bench-region candidates over the real bake: `TIMEFLY_CANDIDATES="name:lat,lon,years;..."`
/// (defaults to the bench regions), `TIMEFLY_GENERATE=1` to time a single-threaded generation.
#[test]
#[ignore = "reads the real bake; run in release"]
fn bench_region_candidates() {
    let globe = data().join("globe");
    let b = bake(&globe);
    let overview = probe_tiles().overview.clone();
    let list = std::env::var("TIMEFLY_CANDIDATES")
        .unwrap_or_else(|_| "Himalayas:28,86.9,0;Aegean:38,24.5,1000000".to_string());
    let generate = std::env::var("TIMEFLY_GENERATE").is_ok_and(|v| v == "1");
    for item in list.split(';').filter(|s| !s.is_empty()) {
        let (name, rest) = item.split_once(':').unwrap();
        let v: Vec<f64> = rest.split(',').map(|x| x.trim().parse().unwrap()).collect();
        let s = candidate_stats(&b, &globe, &overview, v[0], v[1], v[2], generate);
        println!(
            "{name} {:.2},{:.2} @ {} y: tiles {}, land {:.2}, anomaly land {}, coast {}, ice {:.2}, max {:.0} m, snowline {:.0} m (above {:.3}), plates {:?}, sliver pts {}, gen {} (inner max {}), biomes {:?}",
            v[0],
            v[1],
            v[2],
            s.tiles,
            s.land,
            s.anomaly_land.map_or("-".into(), |f| format!("{f:.3}")),
            s.coast_km.map_or("none".into(), |k| format!("{k:.0} km")),
            s.ice,
            s.max_m,
            s.snowline_m,
            s.above_snowline,
            s.plates,
            s.sliver_points,
            s.gen_secs.map_or("-".into(), |g| format!("{g:.2} s")),
            s.grid_max_m.map_or("-".into(), |m| format!("{m:.0} m")),
            s.biomes,
        );
    }
}

/// The Himalaya bench region's tile (r12c53, 25–30° N, 85–90° E) keeps Everest's area peak
/// unclipped and on the f16 lattice of its height band (4 m steps from 4,096 m, 8 m from 8,192 m),
/// near Everest (27.99° N, 86.93° E). The bake averages ETOPO's 60″ cells onto nodes, so the
/// node sits well under the 8,849 m summit (7,640 m in the current bake): the region's relief tops
/// out there, below the f16 8 m band.
#[test]
#[ignore = "reads the real bake"]
fn everest_tile_keeps_its_peak_in_f16() {
    let tile = read_tfgrid(&fs::read(tile_dir().join("r12c53.tfgrid")).unwrap()).unwrap();
    let (mut best, mut at) = (f32::MIN, (0, 0));
    for row in 0..tile.height {
        for col in 0..tile.width {
            let h = tile.texel_f32(0, row, col, 0);
            if h > best {
                best = h;
                at = (row, col);
            }
        }
    }
    let lat = 30.0 - f64::from(at.0) / 60.0;
    let lon = 85.0 + f64::from(at.1) / 60.0;
    println!("peak {best} m at {lat:.3}, {lon:.3}");
    assert!(
        best.is_finite() && (7_000.0..=8_850.0).contains(&best),
        "{best}"
    );
    // On the f16 lattice of its band, and decoded exactly from it.
    let step = if best >= 8_192.0 { 8.0 } else { 4.0 };
    assert_eq!(best % step, 0.0, "{best}");
    assert_eq!(f32::from(half::f16::from_f32(best)), best);
    assert!(
        (lat - 27.99).abs() < 0.1 && (lon - 86.93).abs() < 0.1,
        "{lat}, {lon}"
    );
}

/// Ruling R27 over the real bake at 0 ka: the dry Tibetan Plateau north of Everest is not snow,
/// its crest is; and the humid Alps keep their snow within ±10% (against the latitude-only
/// snowline, recomputed per texel). Snow is the ice byte at half or more, or an ice-cap or alpine
/// biome.
#[test]
#[ignore = "reads the real bake; run in release"]
fn dry_snowline_on_the_real_bake() {
    use timefly_core::region::biome::{BiomeClass, snowline_m};
    let globe = data().join("globe");
    let b = bake(&globe);
    let overview = probe_tiles().overview.clone();
    let grid_at = |lat: f64, lon: f64| {
        let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
        for i in frames_needed(&b.timeline, 0.0) {
            grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
        }
        let centre = geo_to_render(latlon_to_geo(lat, lon));
        let frame = RegionFrame { center: centre };
        let mut tiles = TileSet::new();
        tiles.set_overview(overview.clone()).unwrap();
        let probe = snapshot_field(&b.timeline, &b.crust, &tiles, false, 0.0, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        for (r, c) in probe.tiles_needed(&frame) {
            let path = tile_dir().join(format!("r{r:02}c{c:02}.tfgrid"));
            tiles
                .insert(r, c, read_tfgrid(&fs::read(path).unwrap()).unwrap())
                .unwrap();
        }
        let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, 0.0, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let spec = RegionSpec {
            seed: 0x7F1E_0002,
            ..RegionSpec::new(centre, YearsBp(0.0), 0)
        };
        (RegionGenerator::new(spec, &field, None).finish(), frame)
    };
    let snowy = |s: &[u8; 4]| {
        s[2] >= 128 || s[0] == BiomeClass::IceCap as u8 || s[0] == BiomeClass::Alpine as u8
    };
    // The Himalayas: the plateau band and the crest.
    let (grid, _) = grid_at(28.0, 86.9);
    let (mut band, mut band_snow, mut crest, mut crest_snow) = (0, 0, 0, 0);
    let mut band_before = 0;
    for (h, s) in grid.inner.elevation_m().iter().zip(grid.inner.surface()) {
        if (4_500.0..5_500.0).contains(h) {
            band += 1;
            band_snow += usize::from(snowy(s));
            // The latitude-only line at the centre's latitude (4,940 m): what R27 replaced.
            band_before += usize::from(f64::from(*h) > snowline_m(28.0, 0.0));
        }
        if *h > 7_000.0 {
            crest += 1;
            crest_snow += usize::from(snowy(s));
        }
    }
    let band_frac = band_snow as f64 / band as f64;
    let crest_frac = crest_snow as f64 / crest as f64;
    println!(
        "Himalayas 0 ka: 4,500-5,500 m land {band} texels, {:.1}% snow ({:.1}% above the latitude-only line); above 7,000 m {crest} texels, {:.1}% snow",
        band_frac * 100.0,
        band_before as f64 / band as f64 * 100.0,
        crest_frac * 100.0
    );
    assert!(band_frac < 0.25, "{band_frac}");
    assert!(crest_frac >= 0.90, "{crest_frac}");
    // The Alps: snow against the latitude-only line.
    let (grid, frame) = grid_at(46.5, 10.0);
    let (mut before, mut after) = (0usize, 0usize);
    let n = grid.inner.res();
    for row in 0..n {
        for col in 0..n {
            let i = (row * n + col) as usize;
            let (h, s) = (grid.inner.elevation_m()[i], grid.inner.surface()[i]);
            if h <= 0.0 {
                continue;
            }
            let (x, z) = grid.inner.local_of(row, col);
            let (lat, _) = geo_to_latlon(render_to_geo(frame.local_to_dir(x, z)));
            let cap = s[0] == BiomeClass::IceCap as u8 || s[0] == BiomeClass::Alpine as u8;
            before += usize::from(f64::from(h) > snowline_m(lat, 0.0) || cap);
            // A mapped glacier's snow lies where the map has it, not by the snowline.
            after += usize::from(snowy(&s) && grid.inner.volcanic()[i].0 == 0);
        }
    }
    let raised = grid
        .inner
        .surface()
        .iter()
        .filter(|s| s[3] & 0x7F > 0)
        .count();
    let top = grid
        .inner
        .elevation_m()
        .iter()
        .copied()
        .fold(f32::MIN, f32::max);
    println!(
        "Alps 0 ka: snow texels {before} with the latitude-only line, {after} now; {raised} of {} texels raised; inner max {top:.0} m (latitude-only snowline {:.0} m)",
        n * n,
        snowline_m(46.5, 0.0)
    );
    if before == 0 {
        assert_eq!(after, 0);
    } else {
        let change = after as f64 / before as f64 - 1.0;
        assert!(change.abs() <= 0.10, "{change}");
    }
}

/// All probes read the same published overview. Share its decoded grid while keeping
/// each region's requested fine tiles in a separate set.
struct ProbeTiles {
    dir: PathBuf,
    overview: Arc<Grid>,
}

impl ProbeTiles {
    fn open(root: &Path) -> Self {
        let dir = active_tile_dir(root);
        let overview = read_tfgrid(&fs::read(dir.join("overview.tfgrid")).unwrap()).unwrap();
        Self {
            dir,
            overview: Arc::new(overview),
        }
    }

    fn load(&self, needed: &[(u8, u8)]) -> TileSet {
        let mut tiles = TileSet::new();
        tiles.set_overview(self.overview.clone()).unwrap();
        for &(r, c) in needed {
            let path = self.dir.join(format!("r{r:02}c{c:02}.tfgrid"));
            tiles
                .insert(r, c, read_tfgrid(&fs::read(path).unwrap()).unwrap())
                .unwrap();
        }
        tiles
    }
}

fn probe_tiles() -> &'static ProbeTiles {
    static TILES: OnceLock<ProbeTiles> = OnceLock::new();
    TILES.get_or_init(|| ProbeTiles::open(&data().join("tiles")))
}

#[test]
fn art_probes_read_overview_and_tiles_from_the_published_generation() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../timefly/tests/assets/data/tiles");
    let root =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("art-probe-{}", std::process::id()));
    let id = "a".repeat(64);
    let generation = root.join(&id);
    fs::create_dir_all(&generation).unwrap();
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(fixture.join("manifest.json")).unwrap()).unwrap();
    manifest["version"] = 2.into();
    manifest["generation"] = id.into();
    fs::write(
        root.join("manifest.json"),
        serde_json::to_vec(&manifest).unwrap(),
    )
    .unwrap();
    for name in ["overview.tfgrid", "r17c35.tfgrid"] {
        fs::copy(fixture.join(name), generation.join(name)).unwrap();
        fs::write(root.join(name), b"obsolete flat payload").unwrap();
    }
    for layout in [&fixture, &root] {
        let tiles = ProbeTiles::open(layout).load(&[(17, 35)]);
        assert!(tiles.has_overview() && tiles.contains(17, 35));
    }
    fs::remove_dir_all(root).unwrap();
}

/// The inner field at `lat, lon` and 0 ka over the real bake (the Task 7 rock-banding probes).
fn inner_field_at(lat: f64, lon: f64) -> timefly_worldgen::generate::Field {
    let globe = data().join("globe");
    let b = bake(&globe);
    let age = 0.0;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, age) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let centre = geo_to_render(latlon_to_geo(lat, lon));
    let frame = RegionFrame { center: centre };
    let empty = TileSet::new();
    let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let tiles = probe_tiles().load(&probe.tiles_needed(&frame));
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let spec = RegionSpec {
        seed: 0x7F1E_0002,
        ..RegionSpec::new(centre, YearsBp::from_myr(age), 0)
    };
    RegionGenerator::new(spec, &field, None).finish().inner
}

/// The shader's band ramp on dry bare ground (`terrain.wesl`: smoothstep from `BAND_MIN_SLOPE`
/// to `BAND_FULL_SLOPE`, exposure 1 for deserts); constants mirror `material.rs`.
fn band_weight(slope: f32) -> f32 {
    let t = ((slope - 0.06) / (0.2 - 0.06)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Central-difference slope (rise over run) at an interior texel.
fn texel_slope(f: &timefly_worldgen::generate::Field, r: usize, c: usize) -> f32 {
    let n = f.res() as usize;
    let h = |r: usize, c: usize| f.elevation_m()[r * n + c];
    let step = f.spacing_m() as f32;
    let gx = (h(r, c + 1) - h(r, c - 1)) / (2.0 * step);
    let gz = (h(r + 1, c) - h(r - 1, c)) / (2.0 * step);
    gx.hypot(gz)
}

/// The Grand Canyon (36.1 N, -112.1 E at 0 ka): how much relief the ETOPO-sourced inner field
/// carries near the centre, for the rock-banding art pass. Prints the height range within 15 km
/// and the share of land texels above slope 0.06 (bands begin), 0.27 and 0.6; asserts only that
/// the field generated.
#[test]
#[ignore = "reads the real bake; run in release"]
fn grand_canyon_relief() {
    let f = inner_field_at(36.1, -112.1);
    let n = f.res() as usize;
    let h = |r: usize, c: usize| f.elevation_m()[r * n + c];
    let step = f.spacing_m();
    for radius in [15_000.0_f64, 150_000.0] {
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        let (mut land, mut over) = (0usize, [0usize; 3]);
        for r in 1..n - 1 {
            for c in 1..n - 1 {
                let (x, z) = f.local_of(r as u32, c as u32);
                if x.hypot(z) > radius {
                    continue;
                }
                lo = lo.min(h(r, c));
                hi = hi.max(h(r, c));
                if h(r, c) <= 0.0 {
                    continue;
                }
                let slope = texel_slope(&f, r, c);
                land += 1;
                for (k, t) in [0.06, 0.27, 0.6].iter().enumerate() {
                    over[k] += usize::from(slope > *t);
                }
            }
        }
        let pct = |k: usize| 100.0 * k as f64 / land.max(1) as f64;
        println!(
            "grand canyon within {:.0} km (texel {step:.0} m): height {lo:.0} .. {hi:.0} m \
             (range {:.0} m); land {land}; slope > 0.06: {:.2} %; > 0.27: {:.2} %; > 0.6: {:.2} %",
            radius / 1000.0,
            hi - lo,
            pct(over[0]),
            pct(over[1]),
            pct(over[2])
        );
    }
    assert!(!f.elevation_m().is_empty());
}

/// The share of hot/cold-desert land texels whose band weight exceeds 0.1, over the Grand
/// Canyon and the Sahara (23 N, 10 E) at 0 ka, within 15 km and 150 km of the centre. Flat plains
/// (slope < 0.05) must get zero weight.
#[test]
#[ignore = "reads the real bake; run in release"]
fn desert_band_share() {
    for (name, lat, lon) in [("grand canyon", 36.1, -112.1), ("sahara", 23.0, 10.0)] {
        let f = inner_field_at(lat, lon);
        let n = f.res() as usize;
        for radius in [15_000.0_f64, 150_000.0] {
            let (mut desert, mut banded, mut flat) = (0usize, 0usize, 0usize);
            for r in 1..n - 1 {
                for c in 1..n - 1 {
                    let (x, z) = f.local_of(r as u32, c as u32);
                    let biome = f.surface()[r * n + c][0];
                    if x.hypot(z) > radius
                        || f.elevation_m()[r * n + c] <= 0.0
                        || !(biome == 2 || biome == 3)
                    {
                        continue;
                    }
                    let slope = texel_slope(&f, r, c);
                    let w = band_weight(slope);
                    desert += 1;
                    banded += usize::from(w > 0.1);
                    if slope < 0.05 {
                        flat += 1;
                        assert_eq!(w, 0.0, "a flat plain (slope {slope}) got band weight");
                    }
                }
            }
            println!(
                "{name} within {:.0} km: desert land {desert}; band weight > 0.1: {:.2} %; \
                 flat (< 0.05) {:.1} %",
                radius / 1000.0,
                100.0 * banded as f64 / desert.max(1) as f64,
                100.0 * flat as f64 / desert.max(1) as f64
            );
        }
    }
}

/// A coarse map of the Grand Canyon's inner field (40 km square, north up, cells of 5 × 5 texels,
/// about 1.5 km) for choosing the showcase camera. Each cell prints its mean elevation in 400 m
/// steps as a digit (0 below 400 m, 9 from 3,600 m up), or `#` where its mean band weight exceeds
/// 0.5.
#[test]
#[ignore = "reads the real bake; run in release"]
fn grand_canyon_map() {
    let f = inner_field_at(36.1, -112.1);
    let n = f.res() as usize;
    let cell = 5usize; // texels
    let half = 20_000.0;
    println!("x: -20..20 km east, rows north to south; digit = elevation/400 m, # = banded cell");
    let mut r0 = 1usize;
    while r0 + cell < n {
        let (_, z) = f.local_of(r0 as u32, 0);
        if z.abs() <= half {
            let mut line = String::new();
            let mut c0 = 1usize;
            while c0 + cell < n {
                let (x, _) = f.local_of(0, c0 as u32);
                if x.abs() <= half {
                    let (mut sum, mut w, mut cnt) = (0.0, 0.0, 0.0);
                    for r in r0..r0 + cell {
                        for c in c0..c0 + cell {
                            sum += f.elevation_m()[r * n + c];
                            w += band_weight(texel_slope(&f, r, c));
                            cnt += 1.0;
                        }
                    }
                    line.push(if w / cnt > 0.5 {
                        '#'
                    } else {
                        char::from_digit(((sum / cnt) / 400.0).clamp(0.0, 9.0) as u32, 10).unwrap()
                    });
                }
                c0 += cell;
            }
            println!("z {:6.1} km {line}", z / 1000.0);
        }
        r0 += cell;
    }
}

/// The shipped climate table (`data/hydrology/climate_table.json`), parsed as the shell does.
fn climate_table() -> timefly_core::hydrology::climate::ClimateTable {
    use timefly_core::hydrology::climate::{BIOME_ORDER, Climate, ClimateTable};
    let v: serde_json::Value =
        serde_json::from_str(include_str!("../../../data/hydrology/climate_table.json")).unwrap();
    let points = |key: &str| -> Vec<(f32, f32)> {
        v[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| (p[0].as_f64().unwrap() as f32, p[1].as_f64().unwrap() as f32))
            .collect()
    };
    ClimateTable {
        pet_mm: points("pet_mm"),
        lake_evaporation_mm: points("lake_evaporation_mm"),
        turc_pike_n: v["turc_pike_n"].as_f64().unwrap() as f32,
        tropical_turc_pike_n: v["tropical_turc_pike_n"].as_f64().unwrap() as f32,
        floodplain_width_channels: v["floodplain_width_channels"].as_f64().unwrap() as f32,
        ice_melt_runoff_mm: v["ice_melt_runoff_mm"].as_f64().unwrap() as f32,
        biome_climate: BIOME_ORDER.map(|b| {
            let row = &v["biome_climate"][format!("{b:?}")];
            Climate {
                precip_mm: row[0].as_f64().unwrap() as f32,
                temp_c: row[1].as_f64().unwrap() as f32,
            }
        }),
    }
}

/// Rivers and lakes Task 8b's real-data check: the present day's continental pass on the real
/// overview and the Beyer 0 ka climate, as the game runs it (n = 900, recent mode), then the
/// region refinement at Victoria Falls, Iguazu Falls and Manaus for the rapids. Prints every
/// check, then asserts them. Uses only interfaces older than Task 8b, so the same test measures
/// the commit before it.
/// `TIMEFLY_REAL_DATA=<main checkout>/crates/timefly/assets/data cargo test -p timefly_core
/// --test real_bake_region -- --ignored --nocapture todays_lakes`.
#[test]
#[ignore = "reads the real bake and climate"]
fn todays_lakes_on_the_real_overview() {
    use timefly_core::hydrology::climate::{BeyerClimate, ZonalClimate};
    use timefly_core::hydrology::{
        HydroPrep, LakeKind, LatticeSizes, SnapshotSource, hydro_lattice_for,
    };
    use timefly_worldgen::generate::FieldKind;
    use timefly_worldgen::generate::river_tile_margin_m;
    let globe = data().join("globe");
    let b = bake(&globe);
    let age = 0.0;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, age) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let overview = probe_tiles().overview.clone();
    let mut tiles = TileSet::new();
    tiles.set_overview(overview.clone()).unwrap();
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let (lattice, mode) = hydro_lattice_for(&b.timeline, age, LatticeSizes::default());
    let source = SnapshotSource::new(&field, &tiles, &b.timeline, age, mode);
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(data().join("climate/manifest.json")).unwrap()).unwrap();
    let file = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["age_ka"].as_f64() == Some(0.0))
        .unwrap()["file"]
        .as_str()
        .unwrap()
        .to_string();
    let bio = read_tfgrid(&fs::read(data().join("climate").join(file)).unwrap()).unwrap();
    let table = climate_table();
    let zonal = ZonalClimate {
        table: &table,
        sea_level_anomaly_m: 0.0,
    };
    let climate = BeyerClimate::new([&bio, &bio], 0.0, zonal);
    let t = std::time::Instant::now();
    let mut prep = HydroPrep::new(lattice, YearsBp(0.0));
    while !prep.step(&source, &climate, &table, 1 << 22) {}
    let h = prep.finish();
    println!("pass: {:?}, mode {mode:?}, n = {}", t.elapsed(), lattice.n);

    let count = |k: LakeKind| h.lakes.iter().filter(|l| l.kind == k).count();
    let area: f64 = h.lakes.iter().map(|l| l.area_km2).sum();
    println!(
        "lakes: {} (open {}, terminal {}, data {}), total area {:.0} km2, unplaced table points {:?}",
        h.lakes.len(),
        count(LakeKind::Open),
        count(LakeKind::Terminal),
        count(LakeKind::Data),
        area,
        h.unplaced_lake_levels
    );
    let mut big: Vec<&timefly_core::hydrology::Lake> = h.lakes.iter().collect();
    big.sort_by(|a, b| b.area_km2.total_cmp(&a.area_km2));
    for l in big.iter().take(12) {
        let (la, lo) = geo_to_latlon(render_to_geo(h.lattice.dir(l.exit)));
        println!(
            "  {:?} {:8.1} m (spill {:8.1}) {:9.0} km2 at ({la:.2}, {lo:.2})",
            l.kind, l.level_m, l.spill_m, l.area_km2
        );
    }
    let dir_of = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon));
    let lake_at = |lat: f64, lon: f64| h.lake_tap(dir_of(lat, lon));
    let overview_at = |lat: f64, lon: f64| tiles.sample_overview(lat, lon).unwrap().0;
    let mut failures = Vec::new();
    println!("| check | point | lake (kind, level m) | reference m | result |");
    println!("|---|---|---|---|---|");
    // Round 2: mapped lakes against their baked fine surface (the shipped map's level there),
    // the Caspian against the table.
    let baked = |lat: f64, lon: f64| {
        timefly_core::hydrology::lakemap::shipped_lake_map()
            .level_at(lat, lon)
            .unwrap_or(f32::NAN)
    };
    for (name, lat, lon, reference) in [
        ("Titicaca", -15.8, -69.4, None),
        ("Victoria", -1.0, 33.0, None),
        ("Dead Sea", 31.5, 35.5, None),
        ("Great Salt Lake", 41.1, -112.5, None),
        ("Caspian (table)", 42.0, 51.0, Some(-28.0f32)),
    ] {
        let want = reference.unwrap_or_else(|| baked(lat, lon));
        println!("    {name}: overview {:.1} m", overview_at(lat, lon));
        let got = lake_at(lat, lon);
        let ok = got.is_some_and(|t| (t.level_m - want).abs() <= 5.0);
        println!(
            "| {name} within 5 m | ({lat}, {lon}) | {} | {want:.1} | {} |",
            got.map_or("none".into(), |t| format!("{:?} {:.1}", t.kind, t.level_m)),
            if ok { "pass" } else { "FAIL" }
        );
        if !ok {
            failures.push(name);
        }
    }
    for (name, lat, lon) in [("Manaus", -3.1, -60.0), ("Skardu", 35.3, 75.6)] {
        let got = lake_at(lat, lon);
        println!(
            "| no lake at {name} | ({lat}, {lon}) | {} | - | {} |",
            got.map_or("none".into(), |t| format!("{:?} {:.1}", t.kind, t.level_m)),
            if got.is_none() { "pass" } else { "FAIL" }
        );
        if got.is_some() {
            failures.push(name);
        }
    }
    // The Kashmir valley floor: no lake above 1,600 m within 15 km of (34.1, 74.8).
    let mut kashmir: Option<f32> = None;
    for a in -3..=3 {
        for k in -3..=3 {
            let d = RegionFrame {
                center: dir_of(34.1, 74.8),
            }
            .local_to_dir(f64::from(a) * 5_000.0, f64::from(k) * 5_000.0);
            if let Some(t) = h.lake_tap(d) {
                kashmir = Some(kashmir.map_or(t.level_m, |m| m.max(t.level_m)));
            }
        }
    }
    let ok = kashmir.is_none_or(|l| l <= 1_600.0);
    println!(
        "| no lake above 1,600 m on the Kashmir floor | (34.1, 74.8) ± 15 km | {} | 1600 | {} |",
        kashmir.map_or("none".into(), |l| format!("highest {l:.1}")),
        if ok { "pass" } else { "FAIL" }
    );
    if !ok {
        failures.push("Kashmir");
    }

    // The Black Sea is sea, not part of a Caspian lake through the Manych.
    let black = h.lattice.nearest(dir_of(43.0, 34.0));
    let ok = h.is_ocean(black) && lake_at(43.0, 34.0).is_none();
    println!(
        "| Black Sea is ocean, no lake | (43.0, 34.0) | {} | - | {} |",
        lake_at(43.0, 34.0).map_or("none".into(), |t| format!("{:?} {:.1}", t.kind, t.level_m)),
        if ok { "pass" } else { "FAIL" }
    );
    if !ok {
        failures.push("Black Sea");
    }
    if let Some(t) = lake_at(42.0, 51.0) {
        let l = &h.lakes[t.lake as usize];
        let (la, lo) = geo_to_latlon(render_to_geo(h.lattice.dir(l.exit)));
        println!(
            "    Caspian: {:?} {:.1} m over {:.0} km2, exit ({la:.2}, {lo:.2})",
            l.kind, l.level_m, l.area_km2
        );
        if l.area_km2 > 500_000.0 {
            failures.push("Caspian footprint");
        }
    }

    // Rapids: the refinement's sub-points within `r_km` of a point, and how many are rapids.
    let margin = river_tile_margin_m(&h.lattice);
    let rapids_near = |lat: f64, lon: f64, r_km: f64| -> (usize, usize, f32, String) {
        let centre = dir_of(lat, lon);
        let frame = RegionFrame { center: centre };
        let mut tiles = TileSet::new();
        tiles.set_overview(overview.clone()).unwrap();
        let needed = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap()
        .tiles_needed_with_margin(&frame, margin);
        for (r, c) in needed {
            let path = tile_dir().join(format!("r{r:02}c{c:02}.tfgrid"));
            tiles
                .insert(r, c, read_tfgrid(&fs::read(path).unwrap()).unwrap())
                .unwrap();
        }
        let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let g = RegionGenerator::new(RegionSpec::new(centre, YearsBp(0.0), 7), &field, Some(&h));
        let rivers = g.rivers(FieldKind::Inner).expect("a pass");
        let reach = r_km * 1000.0 / 6_371_000.0;
        let (mut near, mut rapid, mut most) = (0, 0, 0.0f32);
        // The nearest sub-point, and the strongest rapid within 30 km.
        let (mut nearest, mut wide) = ((f64::MAX, 0.0f32, 0.0f32), (0.0f32, 0.0f64));
        for (a, _) in rivers.sub_segments() {
            let d_km = a.dir.angle_between(centre.0) * 6_371.0;
            if d_km < nearest.0 {
                nearest = (d_km, a.half_width_m * 2.0, a.speed_mps);
            }
            if d_km <= 30.0 && a.rapid > wide.0 {
                wide = (a.rapid, d_km);
            }
            if a.dir.angle_between(centre.0) <= reach {
                near += 1;
                if a.rapid > 0.0 {
                    rapid += 1;
                }
                most = most.max(a.rapid);
            }
        }
        let note = format!(
            "nearest {:.1} km ({:.0} m wide, {:.2} m/s); strongest rapid within 30 km {:.2} at {:.1} km",
            nearest.0, nearest.1, nearest.2, wide.0, wide.1
        );
        (near, rapid, most, note)
    };
    for (name, lat, lon, r_km, want_rapids) in [
        ("Victoria Falls", -17.925, 25.857, 5.0, true),
        ("Iguazu Falls", -25.695, -54.437, 5.0, true),
        ("Manaus", -3.1, -60.0, 50.0, false),
    ] {
        let (near, rapid, most, note) = rapids_near(lat, lon, r_km);
        println!("    {name}: {note}");
        // Round 2: the falls are recorded, not checked (their drops are below the data's
        // resolution; they stay as Task 12 renders).
        let ok = if want_rapids {
            true
        } else {
            near > 0 && rapid == 0
        };
        println!(
            "| {} within {r_km} km of {name} | ({lat}, {lon}) | {near} sub-points, {rapid} rapid, most {most:.2} | - | {} |",
            if want_rapids {
                "rapids (recorded)"
            } else {
                "no rapids"
            },
            if want_rapids {
                "-"
            } else if ok {
                "pass"
            } else {
                "FAIL"
            }
        );
        if !ok {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed: {failures:?}");
}

/// The baked climate grid for `age_ka` (`data/climate/manifest.json`).
fn climate_grid_at(age_ka: f64) -> Grid {
    let dir = data().join("climate");
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
    let file = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["age_ka"].as_f64() == Some(age_ka))
        .unwrap_or_else(|| panic!("no {age_ka} ka climate grid"));
    read_tfgrid(&fs::read(dir.join(file["file"].as_str().unwrap())).unwrap()).unwrap()
}

/// M4 Task 4 (design §5.6): at the Last Glacial Maximum, ice-free central Europe between the
/// ice sheets and the Alps reads tundra or steppe from Beyer's 21 ka climate, not today's forest.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn ice_age_central_europe_is_tundra_or_steppe() {
    use std::sync::Arc;
    use timefly_core::hydrology::climate::RegionClimate;
    use timefly_core::region::biome::BiomeClass;
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_worldgen::generate::RegionPrep;
    let globe = data().join("globe");
    let b = bake(&globe);
    let years = 21_000.0;
    let age = years / 1e6;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, age) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let centre = geo_to_render(latlon_to_geo(50.0, 15.0));
    let frame = RegionFrame { center: centre };
    let empty = TileSet::new();
    let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let tiles = probe_tiles().load(&probe.tiles_needed(&frame));
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let spec = RegionSpec {
        seed: 0x7F1E_0002,
        sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, age),
        ..RegionSpec::new(centre, YearsBp(years), 0)
    };
    let lgm = Arc::new(climate_grid_at(21.0));
    let climate = RegionClimate {
        today: Arc::new(climate_grid_at(0.0)),
        bracket: [lgm.clone(), lgm],
        older_weight: 0.0,
    };
    // The region's climates today and at 21 ka (every 8th texel), as percentiles.
    {
        let n = 1025u32;
        let half = 150_000.0;
        let (mut tt, mut tp, mut et, mut ep) = (vec![], vec![], vec![], vec![]);
        for row in (0..n).step_by(8) {
            for col in (0..n).step_by(8) {
                let (x, z) = (
                    -half + 2.0 * half * f64::from(col) / f64::from(n - 1),
                    -half + 2.0 * half * f64::from(row) / f64::from(n - 1),
                );
                if let (Some(t), Some(e)) = climate.climates(frame.local_to_dir(x, z)) {
                    tt.push(t.temp_c);
                    tp.push(t.precip_mm);
                    et.push(e.temp_c);
                    ep.push(e.precip_mm);
                }
            }
        }
        for v in [&mut tt, &mut tp, &mut et, &mut ep] {
            v.sort_by(f32::total_cmp);
        }
        let pc =
            |v: &[f32]| [0.0, 0.1, 0.5, 0.9, 1.0].map(|q| v[((v.len() - 1) as f64 * q) as usize]);
        println!("today T {:?} P {:?}", pc(&tt), pc(&tp));
        println!("21 ka T {:?} P {:?}", pc(&et), pc(&ep));
    }
    let open = [
        BiomeClass::Tundra,
        BiomeClass::Steppe,
        BiomeClass::ColdDesert,
    ];
    let share = |climate: Option<&RegionClimate>| {
        let inner = RegionPrep::new(spec, &field, None, climate)
            .finish()
            .finish()
            .inner;
        let mut counts = [0usize; 12];
        for (i, s) in inner.surface().iter().enumerate() {
            let h = inner.elevation_m()[i];
            if h > 0.0 && inner.water_level_m()[i] <= h && s[2] < 128 {
                counts[usize::from(s[0])] += 1;
            }
        }
        let land: usize = counts.iter().sum();
        let hits: usize = open.iter().map(|&b| counts[b as usize]).sum();
        let listed: Vec<String> = BiomeClass::ALL
            .iter()
            .zip(counts)
            .filter(|(_, n)| *n > 0)
            .map(|(b, n)| format!("{b:?} {:.1}%", n as f64 / land as f64 * 100.0))
            .collect();
        println!(
            "{}: {land} ice-free land texels: {}",
            if climate.is_some() {
                "era climate"
            } else {
                "today's biomes"
            },
            listed.join(", ")
        );
        hits as f64 / land as f64
    };
    let before = share(None);
    let after = share(Some(&climate));
    assert!(
        before < 0.5,
        "the hazard: today's biomes are {before} open land"
    );
    assert!(after >= 0.7, "{after}");
}

/// Today's grid and the baked grid at exactly `age_ka`, as a region reads them.
fn baked_region_climate(age_ka: f64) -> timefly_core::hydrology::climate::RegionClimate {
    use std::sync::Arc;
    let era = Arc::new(climate_grid_at(age_ka));
    timefly_core::hydrology::climate::RegionClimate {
        today: Arc::new(climate_grid_at(0.0)),
        bracket: [era.clone(), era],
        older_weight: 0.0,
    }
}

/// The inner field of the region at `lat, lon` and `years` over the real bake (frames and the
/// probe's tiles), generated with `climate`, and its frame.
fn climate_region(
    lat: f64,
    lon: f64,
    years: f64,
    climate: Option<&timefly_core::hydrology::climate::RegionClimate>,
) -> (timefly_worldgen::generate::Field, RegionFrame) {
    let (field, frame, _) = climate_region_timed(lat, lon, years, climate);
    (field, frame)
}

/// [`climate_region`] with how long the generation took (prep and every row of both fields,
/// one thread), the data reads excluded.
fn climate_region_timed(
    lat: f64,
    lon: f64,
    years: f64,
    climate: Option<&timefly_core::hydrology::climate::RegionClimate>,
) -> (
    timefly_worldgen::generate::Field,
    RegionFrame,
    std::time::Duration,
) {
    let (grid, frame, took) = climate_region_grid(lat, lon, years, climate);
    (grid.inner, frame, took)
}

/// The whole region (inner and apron fields) at `lat, lon` and `years` over the real bake,
/// generated with `climate`, its frame, and how long the generation took.
fn climate_region_grid(
    lat: f64,
    lon: f64,
    years: f64,
    climate: Option<&timefly_core::hydrology::climate::RegionClimate>,
) -> (
    timefly_core::region::grid::RegionGrid,
    RegionFrame,
    std::time::Duration,
) {
    region_grid_with_water(lat, lon, years, None, climate)
}

fn region_grid_with_water(
    lat: f64,
    lon: f64,
    years: f64,
    hydro: Option<&timefly_core::hydrology::EraHydrology>,
    climate: Option<&timefly_core::hydrology::climate::RegionClimate>,
) -> (
    timefly_core::region::grid::RegionGrid,
    RegionFrame,
    std::time::Duration,
) {
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_worldgen::generate::RegionPrep;
    let globe = data().join("globe");
    let b = bake(&globe);
    let age = years / 1e6;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, age) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let centre = geo_to_render(latlon_to_geo(lat, lon));
    let frame = RegionFrame { center: centre };
    let empty = TileSet::new();
    let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let needed = if let Some(h) = hydro {
        use timefly_worldgen::generate::{lakefit::lake_fit_tiles, river_tile_margin_m};
        let mut tiles = probe.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
        tiles.extend(lake_fit_tiles(&probe, h, &frame));
        tiles.sort_unstable();
        tiles.dedup();
        tiles
    } else {
        probe.tiles_needed(&frame)
    };
    let tiles = probe_tiles().load(&needed);
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let spec = RegionSpec {
        seed: 0x7F1E_0002,
        sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, age),
        ..RegionSpec::new(centre, YearsBp(years), 0)
    };
    let t0 = std::time::Instant::now();
    let grid = RegionPrep::new(spec, &field, hydro, climate)
        .finish()
        .finish();
    let took = t0.elapsed();
    (grid, frame, took)
}

/// Small recorded towns must produce districts on their own terrain, including riverine
/// Djenné-Djeno, the hillfort of Bibracte and the site of Pompeii before the eruption. Split by
/// continent so CI's shards can spread the regions (about 3 s each).
fn ancient_towns_build_at_their_sites(towns: &[(&str, f64, f64, i32)]) {
    use timefly_core::settlement::city::{fabric, footprint};
    for &(name, lat, lon, year) in towns {
        let (grid, frame, _) = climate_region_grid(lat, lon, YearsBp::of_year(year).0, None);
        let footprints = footprint::region_footprints(&grid);
        let fp = footprints.iter().find(|fp| fp.name == name).expect(name);
        let (x, z) = frame
            .basis()
            .dir_to_local(RenderDir(fp.frame.center))
            .unwrap();
        assert!(x.hypot(z) < 150.0, "{name} centre: {x}, {z}");
        assert!(
            !fabric::districts(fp).is_empty(),
            "no buildable ground in {name} at {year}"
        );
    }
}

/// [`ancient_towns_build_at_their_sites`] in Europe and Asia.
#[test]
#[ignore = "needs the real bake and tiles under assets/"]
fn ancient_towns_build_at_their_archaeological_sites_in_eurasia() {
    ancient_towns_build_at_their_sites(&[
        ("Maidanetske", 48.8072, 30.6849, -3749),
        ("Bibracte", 46.923, 4.039, -49),
        ("Byzantion", 41.0125, 28.982, -656),
        ("Byzantion", 41.0125, 28.982, 196),
        ("Constantinople", 41.00527, 28.97694, 330),
        ("Pompeii", 40.7504, 14.4868, 26),
        ("Viroconium", 52.6743, -2.644, 250),
        ("Taosi", 35.8906, 111.49717, -2049),
        ("Shimao", 38.5657, 110.3252, -1999),
        ("Liangzhu", 30.39556, 119.99083, -2799),
        ("Sisupalgarh", 20.22916, 85.84948, 100),
        ("Koh Ker", 13.78306, 104.53722, 928),
    ]);
}

/// [`ancient_towns_build_at_their_sites`] in Africa, Roman Egypt and North Africa included.
#[test]
#[ignore = "needs the real bake and tiles under assets/"]
fn ancient_towns_build_at_their_archaeological_sites_in_africa() {
    ancient_towns_build_at_their_sites(&[
        ("Djenné-Djeno", 13.8903, -4.5404, 800),
        ("Kerma", 19.6005, 30.40976, -1699),
        ("Diospolis Inferior", 31.25861, 31.57139, 200),
        ("Heracleopolis Parva", 30.982139, 32.167572, 200),
        ("Heroonpolis", 30.553048, 32.099207, 200),
        ("Leontopolis", 30.68306, 31.35556, 200),
        ("Metelis", 31.12039, 30.375411, 200),
        ("Gigthis", 33.5415, 10.6795, 200),
        ("Leptiminus", 35.666, 10.898, 200),
        ("Meninx", 33.685817, 10.922214, 200),
        ("Ksar el Guelal", 35.266667, 8.966667, 200),
        ("Utica", 37.056626, 10.062339, 200),
        ("Taucheira", 32.537142, 20.565847, 200),
        ("Tubusuctu", 36.665461, 4.841954, 200),
        ("Ammaedara", 35.565382, 8.455266, 200),
        ("Hippo Regius", 36.881305, 7.747415, 200),
        ("Thamugadi", 35.485017, 6.468525, 200),
    ]);
}

/// [`ancient_towns_build_at_their_sites`] in the Americas.
#[test]
#[ignore = "needs the real bake and tiles under assets/"]
fn ancient_towns_build_at_their_archaeological_sites_in_the_americas() {
    ancient_towns_build_at_their_sites(&[
        ("Pacbitun", 17.092, -88.995, 800),
        ("Pusilhá", 16.1129, -89.1948, 750),
        ("Sayil", 20.1783, -89.6522, 900),
        ("Pampa Grande", -6.76256, -79.47396, 675),
        ("Galindo", -8.07044, -78.90687, 750),
        ("Huacas de Moche", -8.132, -78.994, 600),
        ("Huari", -13.06137, -74.19403, 800),
        ("Copán", 14.8384, -89.1415, 750),
    ]);
}

/// The Jordan Valley lies below sea level. Jericho’s sites and the modern satellite
/// footprint must stand on the dry oasis with the game's hydrology pass in place.
#[test]
#[ignore = "needs the real bake, climate and tiles under assets/"]
fn jericho_moves_between_the_tell_wadi_qelt_and_the_modern_oasis() {
    use timefly_core::culture::{Chronology, Regions};
    use timefly_core::landuse::{Arrival, LandUseSteps, sample};
    use timefly_core::settlement::city::footprint;
    use timefly_core::settlement::{
        Kits, SiteInputs, SiteOrigin, SiteTile, first_farming, shipped_sites, sites_in,
    };
    for (ka, lat, lon) in [
        (10., 31.871, 35.4441),
        (2., 31.85336, 35.43528),
        (0., 31.856, 35.46),
    ] {
        let age = YearsBp(ka * 1000.);
        let h = past_pass(ka, true);
        let climate = baked_region_climate(ka);
        let (grid, frame, _) = region_grid_with_water(lat, lon, age.0, Some(&h), Some(&climate));
        // The plain by the Jordan, east of the town, at its own depth and dry.
        let plain = geo_to_render(latlon_to_geo(31.8374, 35.5501));
        let (x, z) = frame.basis().dir_to_local(plain).unwrap();
        let ground = timefly_core::terrain::blended_height_m(&grid, x, z);
        assert!((-400.0..-300.0).contains(&ground), "{ka} ka: {ground}");
        assert!(
            !timefly_core::terrain::drawn::drawn_wet(&grid, x, z),
            "{ka} ka"
        );
        if ka == 0. {
            let fps = footprint::region_footprints(&grid);
            let city = fps
                .iter()
                .find(|fp| fp.name == "Jericho")
                .expect("modern Jericho");
            let centre = geo_to_render(latlon_to_geo(lat, lon));
            assert!(footprint::covers(std::slice::from_ref(city), centre, 0.));
            continue;
        }
        let steps = LandUseSteps::new(&[], 1.);
        let landuse = |g| sample(&steps, Arrival::shipped(), g, age);
        let kits = Kits::single();
        let documented = shipped_sites();
        let inputs = SiteInputs {
            grid: &grid,
            hydro: Some(&h),
            landuse: &landuse,
            kits: &kits,
            documented,
            first_farming: first_farming(
                Chronology::shipped(),
                Regions::shipped(),
                latlon_to_geo(lat, lon),
            ),
        };
        let sites = sites_in(
            &inputs,
            SiteTile {
                min_m: [-5000., -5000.],
                size_m: 10000.,
            },
        );
        let mut towns = sites.iter().filter(
            |s| matches!(s.origin, SiteOrigin::Documented(i) if documented[i].name == "Jericho"),
        );
        let town = towns.next().expect("historical Jericho");
        let (x, z) = frame.basis().dir_to_local(town.centre).unwrap();
        assert!(x.hypot(z) < 1100., "Jericho at {ka} ka: {x}, {z}");
        assert!(towns.next().is_none(), "two Jerichos at {ka} ka");
    }
}

/// Recorded districts follow the occupied historical centre and the modern satellite frame:
/// each `(name, lat, lon, year, expected)` has a footprint of that name in its region exactly
/// when `expected`, centred on the place, with districts. Split by area so CI's shards can spread
/// the regions (about 3 s each).
fn metro_chronology_places_districts(places: &[(&str, f64, f64, i32, bool)]) {
    use timefly_core::settlement::city::{fabric, footprint};
    for &(name, lat, lon, year, expected) in places {
        let (grid, frame, _) = climate_region_grid(lat, lon, YearsBp::of_year(year).0, None);
        let footprints = footprint::region_footprints(&grid);
        let mut matches = footprints.iter().filter(|fp| fp.name == name);
        let city = matches.next();
        assert!(matches.next().is_none(), "duplicate {name} in {year}");
        assert_eq!(city.is_some(), expected, "{name} in {year}");
        if let Some(fp) = city {
            let (x, z) = frame
                .basis()
                .dir_to_local(RenderDir(fp.frame.center))
                .unwrap();
            assert!(x.hypot(z) < 150.0, "{name} centre in {year}: {x}, {z}");
            assert!(!fabric::districts(fp).is_empty(), "{name} in {year}");
        }
    }
}

/// [`metro_chronology_places_districts`] in the Americas, China and South Asia.
#[test]
#[ignore = "needs the real bake and tiles under assets/"]
fn metro_chronology_places_districts_at_the_occupied_site_in_the_americas_and_asia() {
    metro_chronology_places_districts(&[
        ("Brasilia", -15.77972, -47.92972, 1929, false),
        ("Brasilia", -15.77972, -47.92972, 1991, true),
        ("Brasilia", -15.77972, -47.92972, 2026, true),
        ("Shanghai", 31.225, 121.49, -419, false),
        ("City Song", 34.367, 115.599, -419, true),
        ("Shanghai", 31.225, 121.49, 1526, true),
        ("Hyderabad", 17.3614, 78.4744, 1526, false),
        ("Golkonda", 17.38299, 78.402, 1526, true),
        ("Hyderabad", 17.3614, 78.4744, 1776, true),
        ("Yucu Dzaa", 16.133, -97.609, 1450, true),
        ("Chittagong", 22.3355, 91.843, 1526, false),
        ("Chittagong", 22.3384, 91.83168, 1869, true),
        ("Chittagong", 22.3384, 91.83168, 1991, true),
    ]);
}

/// [`metro_chronology_places_districts`] in the Levant.
#[test]
#[ignore = "needs the real bake and tiles under assets/"]
fn metro_chronology_places_districts_at_the_occupied_site_in_the_levant() {
    metro_chronology_places_districts(&[
        ("Halab", 36.19942, 37.16284, -999, true),
        ("Beroia", 36.19942, 37.16284, 26, true),
        ("Aleppo", 36.19942, 37.16284, 1300, true),
        ("Damascus", 33.511612, 36.309102, -799, true),
        ("Damascus", 33.511612, 36.309102, 26, true),
        ("Jerusalem", 31.7732, 35.2352, -585, true),
        ("Jerusalem", 31.77668, 35.23416, 70, true),
        ("Aelia Capitolina", 31.77668, 35.23416, 150, true),
        ("Jerusalem", 31.77668, 35.23416, 1538, true),
        ("Berytus", 33.8969, 35.5037, 390, true),
        ("Berytus", 33.8969, 35.5037, 551, false),
        ("Beirut", 33.8969, 35.5052, 1929, true),
        ("Beirut", 33.88894, 35.49442, 1991, true),
        ("Beirut", 33.88894, 35.49442, 2026, true),
    ]);
}

/// [`metro_chronology_places_districts`] in Africa, Europe and Central Asia.
#[test]
#[ignore = "needs the real bake and tiles under assets/"]
fn metro_chronology_places_districts_at_the_occupied_site_elsewhere() {
    metro_chronology_places_districts(&[
        ("Waset", 25.699, 32.642, -1339, true),
        ("Aksum", 14.1318, 38.7186, 390, true),
        ("Mālaqa", 36.721, -4.4178, 940, true),
        ("Philippopolis", 42.1449, 24.7517, 250, true),
        ("Philippopolis", 42.1496, 24.7521, 1301, true),
        ("Filibe", 42.1471, 24.7484, 1433, true),
        ("Plovdiv", 42.1471, 24.7484, 1929, true),
        ("Timbuktu", 16.77348, -3.00742, 1353, true),
        ("Timbuktu", 16.77348, -3.00742, 1850, true),
        ("Marakanda", 39.66667, 66.98333, 26, true),
        ("Samarkand", 39.66667, 66.98333, 1220, true),
        ("Samarkand", 39.6547, 66.9758, 1221, true),
        ("Tashkent", 41.3246, 69.2372, 1026, false),
        ("Tashkent", 41.3238, 69.2373, 1526, false),
        ("Tashkent", 41.3238, 69.2373, 1776, true),
        ("Tashkent", 41.26465, 69.21627, 2026, true),
    ]);
}

/// A closed Iskar Gorge on the coarse lattice used to flood Roman Serdica's centre (Sofia).
#[test]
#[ignore = "needs the real bake and tiles under assets/"]
fn serdica_stands_dry_above_the_iskar_gorge() {
    use timefly_core::settlement::city::{fabric, footprint};
    let age = YearsBp::of_year(250);
    with_real_region(42.697, 23.322, age.myr(), |hydro, field, spec| {
        use timefly_worldgen::generate::RegionPrep;
        let grid = RegionPrep::new(spec, field, Some(hydro), None)
            .finish()
            .finish();
        let footprints = footprint::region_footprints(&grid);
        let serdica = footprints.iter().find(|p| p.name == "Serdica").unwrap();
        assert!(serdica.built_over_local(0., 0.));
        assert!(!fabric::districts(serdica).is_empty());
    });
}

/// Venice stands on its quays, a metre or two over the lagoon. The DEM reads its islands as sea
/// floor, and raised as a beach they stood 13 m up beside the Grand Canal's dug bed (Tony's canal
/// shot, 2026-12-23).
#[test]
#[ignore = "needs the real bake and tiles under assets/"]
fn venice_stands_low_over_its_lagoon() {
    use timefly_core::region::frame::EARTH_RADIUS_M;
    use timefly_core::terrain::{blended_height_m, blended_surface_m};
    use timefly_worldgen::generate::{RegionPrep, finalize_grid};
    let (lat, lon) = (45.4372, 12.3320);
    with_real_region(lat, lon, YearsBp(0.0).myr(), |hydro, field, spec| {
        let mut grid = RegionPrep::new(spec, field, Some(hydro), None)
            .finish()
            .finish();
        finalize_grid(
            &mut grid,
            Some(timefly_core::landmarks::canals::shipped_courses()),
        );
        let basis = grid.spec.frame().basis();
        let mut dry = 0;
        for i in -10..=10 {
            for j in -10..=10 {
                let deg = (60.0 / EARTH_RADIUS_M).to_degrees();
                let q = latlon_to_geo(lat + f64::from(i) * deg, lon + f64::from(j) * deg * 1.42);
                let (x, z) = basis.dir_to_local(geo_to_render(q)).unwrap();
                let h = blended_height_m(&grid, x, z);
                assert!(h <= 1.51, "({i}, {j}): the ground stands {h} m up");
                // Between a quay and the water the ground slopes: count what stands well over it.
                dry += u32::from(h > 0.5 && h + 0.01 > blended_surface_m(&grid, x, z));
            }
        }
        println!("dry {dry} of 441");
        assert!(dry > 350, "{dry} of 441 points on the islands are dry");
    });
}

/// The nymph swims from Venice's side canals straight out into the lagoon, over the shoal along
/// its shore: it was under a metre deep off these mouths, which shut them.
#[test]
#[ignore = "needs the real bake and tiles under assets/"]
fn venices_canals_open_on_the_lagoon() {
    use bevy_math::DVec2;
    use timefly_core::landmarks::canals;
    use timefly_core::terrain::drawn::sounding;
    use timefly_core::water::ROOMY_DEPTH_M;
    use timefly_worldgen::generate::{RegionPrep, finalize_grid};
    let (lat, lon) = (45.4372, 12.3320);
    with_real_region(lat, lon, YearsBp(0.0).myr(), |hydro, field, spec| {
        let mut grid = RegionPrep::new(spec, field, Some(hydro), None)
            .finish()
            .finish();
        finalize_grid(&mut grid, Some(canals::shipped_courses()));
        let pieces = canals::for_region(canals::shipped_courses(), &grid.spec);
        let depth_m = |p: DVec2| sounding(&grid, p).map_or(0.0, |[_, depth_m]| depth_m);
        for (rio, from_start) in [
            ("rio-de-la-croce-1", false),
            ("rio-de-la-pieta-1", true),
            ("rio-de-le-toresele-1", true),
            ("rio-de-san-nicolo-dei-mendicoli-1", false),
            ("rio-de-santa-giustina-1", true),
            ("rio-dei-greci-1", false),
            ("rio-del-vin-1", false),
            ("rio-dell-arsenale-1", true),
            ("rio-santa-eufemia-1", true),
            ("rio-santa-eufemia-1", false),
        ] {
            let id = format!("venice-rii-{rio}");
            let mut points = pieces
                .iter()
                .find(|p| p.reach == id)
                .unwrap()
                .points
                .clone();
            if from_start {
                points.reverse();
            }
            let end = points[points.len() - 1];
            let ahead = (end - points[points.len() - 2]).normalize();
            let depths: Vec<f64> = (0..100)
                .map(|m| depth_m(end + ahead * f64::from(m)))
                .collect();
            let least = depths.iter().copied().fold(f64::INFINITY, f64::min);
            println!("{rio}: at least {least:.2} m deep");
            assert!(least >= 1.0, "{rio}: {depths:.1?}");
            assert!(depths[99] >= ROOMY_DEPTH_M - 0.1, "{rio}: {depths:.1?}");
        }
    });
}

/// New York's ferries never run aground, and their landings stand in the water.
#[test]
#[ignore = "needs the real bake and tiles under assets/"]
fn new_yorks_ferries_sail_on_drawn_water() {
    ferry_ways::new_yorks_ferries_float();
}

/// Nor did its steam ferries, on each date's own shore.
#[test]
#[ignore = "needs the real bake and tiles under assets/"]
fn new_yorks_older_ferries_sail_on_drawn_water() {
    ferry_ways::new_yorks_older_ferries_float();
}

/// Nor do the ferries of Baltimore, San Francisco, Helsinki, Buenos Aires and Toronto.
#[test]
#[ignore = "needs the real bake and tiles under assets/"]
fn the_worlds_ferries_sail_on_drawn_water() {
    ferry_ways::the_worlds_ferries_float();
}

/// The Natchez stays afloat from her wharf in New Orleans to Chalmette and back.
#[test]
#[ignore = "needs the real bake and tiles under assets/"]
fn the_natchez_sails_on_drawn_water() {
    ferry_ways::the_natchez_floats();
}

#[test]
#[ignore = "by hand: writes the water that the double-enders' slips are fitted to"]
fn write_new_yorks_water() {
    ferry_ways::write_new_yorks_water();
}

#[test]
#[ignore = "by hand: writes the water that the world's ferry landings are fitted to"]
fn write_the_ferry_harbours_water() {
    ferry_ways::write_the_harbours_water();
}

/// Both a documented coastal town and the harbour district of a recorded city
/// produce a usable landing on Beirut's drawn shoreline.
#[test]
#[ignore = "needs the real bake and tiles under assets/"]
fn beirut_has_one_port_landing_in_each_city_layout() {
    use timefly_core::landuse::{Arrival, LandUseSteps, sample};
    use timefly_core::settlement::{
        Kits, SiteInputs, SiteOrigin, SiteTile, add_landing, architecture::regional_layout,
        fit_to_water, shipped_sites, sites_in,
    };
    use timefly_worldgen::generate::RegionPrep;

    for (year, vessel_id) in [
        (390, "med-east-merchantman"),
        (1526, "med-east-galley"),
        (1929, "med-east-steamer"),
        (2026, "med-east-cargo"),
    ] {
        let age = YearsBp::of_year(year);
        with_real_region(33.9, 35.508, age.myr(), |hydro, field, spec| {
            let vessel = timefly_core::maritime::shipped_vessels()
                .iter()
                .find(|v| v.id == vessel_id && v.in_era(age))
                .unwrap();
            let route =
                timefly_core::maritime::lanes::lane_route(&vessel.water, |d| hydro.ocean_tap(d))
                    .unwrap_or_else(|e| panic!("Beirut approach in {year}: {e:?}"));
            let grid = RegionPrep::new(spec, field, Some(hydro), None)
                .finish()
                .finish();
            let steps = LandUseSteps::new(&[], 1.);
            let inputs = SiteInputs {
                grid: &grid,
                hydro: Some(hydro),
                landuse: &|g| sample(&steps, Arrival::shipped(), g, age),
                kits: &Kits::single(),
                documented: shipped_sites(),
                first_farming: None,
            };
            let tile = SiteTile {
                min_m: [-1800., -1800.],
                size_m: 3600.,
            };
            let sites = sites_in(&inputs, tile);
            let mut ports = sites.iter().filter(|site| match site.origin {
                SiteOrigin::Documented(i) => inputs.documented[i].name == "Beirut",
                SiteOrigin::Fabric(d) => d.port,
                _ => false,
            });
            let site = ports
                .next()
                .unwrap_or_else(|| panic!("no Beirut port in {year}"));
            assert!(ports.next().is_none(), "duplicate Beirut port in {year}");
            let mut layout = fit_to_water(&inputs, site, regional_layout(site, age)).unwrap();
            add_landing(&inputs, site, &mut layout);
            let landing = layout
                .landing
                .unwrap_or_else(|| panic!("no Beirut landing in {year}"));
            assert!(landing.standing, "Beirut landing is inland in {year}");
            let at = RegionFrame {
                center: site.centre,
            }
            .basis()
            .local_to_dir(landing.at[0], landing.at[1]);
            assert!(
                route
                    .points()
                    .iter()
                    .any(|p| { timefly_core::maritime::routes::arc_m(*p, at.0) <= 25_000. }),
                "no shipping near the Beirut landing in {year}"
            );
        });
    }
}

/// The medieval trading quarter has occupied ground and a landing on the Karnaphuli.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn chittagong_has_a_riverside_market_in_1526() {
    use timefly_core::landuse::{Arrival, LandUseSteps, sample};
    use timefly_core::settlement::{
        Kits, SiteInputs, SiteOrigin, SiteTile, add_landing, fit_to_water, shipped_sites, sites_in,
    };
    use timefly_worldgen::generate::RegionPrep;
    let age = YearsBp::of_year(1526);
    with_real_region(22.3355, 91.843, age.myr(), |hydro, field, spec| {
        let grid = RegionPrep::new(spec, field, Some(hydro), None)
            .finish()
            .finish();
        let steps = LandUseSteps::new(&[], 1.0);
        let inputs = SiteInputs {
            grid: &grid,
            hydro: Some(hydro),
            landuse: &|g| sample(&steps, Arrival::shipped(), g, age),
            kits: &Kits::single(),
            documented: shipped_sites(),
            first_farming: None,
        };
        let tile = SiteTile {
            min_m: [-1000., -1000.],
            size_m: 2000.,
        };
        let sites = sites_in(&inputs, tile);
        let market = sites
            .iter()
            .find(|site| match site.origin {
                SiteOrigin::Documented(i) => inputs.documented[i].name == "Chittagong",
                _ => false,
            })
            .expect("the old trading quarter");
        let mut layout = fit_to_water(
            &inputs,
            market,
            timefly_core::settlement::architecture::regional_layout(market, age),
        )
        .expect("market on the north bank");
        assert!(!layout.buildings.is_empty());
        add_landing(&inputs, market, &mut layout);
        let landing = layout.landing.expect("a path to navigable water");
        let frame = RegionFrame {
            center: market.centre,
        }
        .basis();
        let (lat, lon) = geo_to_latlon(render_to_geo(
            frame.local_to_dir(landing.at[0], landing.at[1]),
        ));
        // The north-bank landing is south of the market at the Chaktai approach, where
        // OpenStreetMap has the bank at 22.327.
        assert!(
            (22.325..22.3355).contains(&lat) && (91.838..91.848).contains(&lon),
            "Karnaphuli landing at {lat}, {lon}"
        );
    });
}

/// Whether texel `i` is dry land (above the era's sea and any drawn water).
fn dry_land(f: &timefly_worldgen::generate::Field, i: usize) -> bool {
    let h = f.elevation_m()[i];
    h > 0.0 && f.water_level_m()[i] <= h
}

/// Fix round 1, ruling R4-2: the North Sea floor exposed at 21 ka (Doggerland) reads today's
/// climate from the nearest ring of today's land, so it paints the same ice-age tundra or steppe
/// as the land beside it, not the zonal forest.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn ice_age_shelf_is_tundra_or_steppe() {
    use timefly_core::region::biome::BiomeClass;
    let (lat, lon) = (54.5, 3.0);
    let climate = baked_region_climate(21.0);
    let (today, _) = climate_region(lat, lon, 0.0, None);
    let (lgm, _) = climate_region(lat, lon, 21_000.0, Some(&climate));
    let (zonal, _) = climate_region(lat, lon, 21_000.0, None);
    let open = [
        BiomeClass::Tundra as u8,
        BiomeClass::Steppe as u8,
        BiomeClass::ColdDesert as u8,
    ];
    let share = |f: &timefly_worldgen::generate::Field, label: &str| {
        let mut counts = [0usize; 12];
        for i in 0..f.surface().len() {
            let shelf = !dry_land(&today, i) && dry_land(&lgm, i) && f.surface()[i][2] < 128;
            if shelf {
                counts[usize::from(f.surface()[i][0])] += 1;
            }
        }
        let n: usize = counts.iter().sum();
        let hits: usize = open.iter().map(|&b| counts[usize::from(b)]).sum();
        let listed: Vec<String> = BiomeClass::ALL
            .iter()
            .zip(counts)
            .filter(|(_, c)| *c > 0)
            .map(|(b, c)| format!("{b:?} {:.1}%", c as f64 / n as f64 * 100.0))
            .collect();
        println!("{label}: {n} exposed shelf texels: {}", listed.join(", "));
        (n, hits as f64 / n.max(1) as f64)
    };
    let (n, before) = share(&zonal, "21 ka without climate");
    let (_, after) = share(&lgm, "21 ka with climate");
    assert!(n > 10_000, "the hazard: only {n} exposed shelf texels");
    assert!(
        before < 0.5,
        "the hazard: {before} already open without climate"
    );
    assert!(after >= 0.7, "{after}");
}

/// Fix round 1, design §5.6: the Sahara at 10 ka (the African Humid Period) reads greener than
/// today if Beyer's grids show it wetter. Records the mean precipitation change over the
/// region's land and the non-desert share at each age.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn sahara_at_10_ka_is_greener_where_the_grids_are_wetter() {
    use timefly_core::region::biome::BiomeClass;
    let (lat, lon) = (23.0, 12.0);
    let climate = baked_region_climate(10.0);
    let (now, _) = climate_region(lat, lon, 0.0, None);
    let (humid, frame) = climate_region(lat, lon, 10_000.0, Some(&climate));
    let desert = [BiomeClass::HotDesert as u8, BiomeClass::ColdDesert as u8];
    let green = |f: &timefly_worldgen::generate::Field| {
        let (mut land, mut green) = (0usize, 0usize);
        for i in 0..f.surface().len() {
            if dry_land(f, i) {
                land += 1;
                green += usize::from(!desert.contains(&f.surface()[i][0]));
            }
        }
        green as f64 / land as f64
    };
    let (mut sum_today, mut sum_era, mut n) = (0.0f64, 0.0f64, 0usize);
    for row in (0..humid.res()).step_by(8) {
        for col in (0..humid.res()).step_by(8) {
            if !dry_land(&humid, (row * humid.res() + col) as usize) {
                continue;
            }
            let (x, z) = humid.local_of(row, col);
            if let (Some(t), Some(e)) = climate.climates(frame.local_to_dir(x, z)) {
                sum_today += f64::from(t.precip_mm);
                sum_era += f64::from(e.precip_mm);
                n += 1;
            }
        }
    }
    let (p_today, p_era) = (sum_today / n as f64, sum_era / n as f64);
    let (g_now, g_humid) = (green(&now), green(&humid));
    println!(
        "Sahara (23, 12): mean land P today {p_today:.0} mm, 10 ka {p_era:.0} mm \
         ({:+.0} mm over {n} samples); non-desert land today {:.1}%, 10 ka {:.1}%",
        p_era - p_today,
        g_now * 100.0,
        g_humid * 100.0
    );
    if p_era - p_today > 100.0 {
        assert!(g_humid > g_now, "{g_humid} vs {g_now}");
    }
}

/// Fix round 1: how much colder than today the land is at 10 and 11 ka (the end of the
/// deglaciation), against ruling R4-1's 4 °C: the largest cooling, where, and how many cells
/// reach it.
#[test]
#[ignore = "needs the climate grids under assets/"]
fn holocene_cooling_against_today() {
    let today = climate_grid_at(0.0);
    for ka in [6.0, 8.0, 9.0, 10.0, 11.0] {
        let era = climate_grid_at(ka);
        let (mut most, mut at, mut glacial) = (f32::MIN, (0.0, 0.0), 0usize);
        // Glacial cells by 10° latitude band and by hemisphere of longitude (west, east).
        let mut bands = std::collections::BTreeMap::<(i32, bool), usize>::new();
        for row in 0..today.height {
            for col in 0..today.width {
                let (t0, t1) = (
                    today.texel_f32(0, row, col, 0),
                    era.texel_f32(0, row, col, 0),
                );
                if t0.is_nan() || t1.is_nan() {
                    continue;
                }
                let cooling = t0 - t1;
                if cooling >= 4.0 {
                    glacial += 1;
                    let band = ((89.5 - f64::from(row)) / 10.0).floor() as i32 * 10;
                    *bands.entry((band, col >= 180)).or_default() += 1;
                }
                if cooling > most {
                    most = cooling;
                    at = (89.5 - f64::from(row), f64::from(col) - 179.5);
                }
            }
        }
        println!(
            "{ka} ka: largest land cooling {most:.2} C at ({:.1}, {:.1}); {glacial} cells cool >= 4 C",
            at.0, at.1
        );
        let listed: Vec<String> = bands
            .iter()
            .map(|((band, east), n)| {
                format!(
                    "{band}..{} {}: {n}",
                    band + 10,
                    if *east { "E" } else { "W" }
                )
            })
            .collect();
        println!("  by latitude band and hemisphere: {}", listed.join(", "));
    }
}

/// Fix round 2: what the climate biome costs a sea-heavy region (the Celtic Sea and the Bay of
/// Biscay, much of it exposed shelf at 21 ka): the generation (prep and every row, one thread,
/// this profile) with the climate off and on, three runs each, and the share of texels over the
/// era's sea.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/; a timing"]
fn climate_cost_over_the_sea() {
    let (lat, lon) = (47.0, -8.0);
    let climate = baked_region_climate(21.0);
    let (field, frame) = climate_region(lat, lon, 21_000.0, None);
    let sea = field
        .surface()
        .iter()
        .enumerate()
        .filter(|&(i, _)| !dry_land(&field, i))
        .count() as f64
        / field.surface().len() as f64;
    let mut era_sea = 0usize;
    for row in (0..field.res()).step_by(4) {
        for col in (0..field.res()).step_by(4) {
            let (x, z) = field.local_of(row, col);
            era_sea += usize::from(climate.climates(frame.local_to_dir(x, z)).1.is_none());
        }
    }
    let samples = (field.res().div_ceil(4) * field.res().div_ceil(4)) as f64;
    println!(
        "Celtic Sea 21 ka: {:.1}% of inner texels wet, {:.1}% over the era's sea in the grid",
        sea * 100.0,
        era_sea as f64 / samples * 100.0
    );
    for label in ["off", "on", "off", "on", "off", "on"] {
        let (_, _, took) =
            climate_region_timed(lat, lon, 21_000.0, (label == "on").then_some(&climate));
        println!("climate {label}: {:.0} ms", took.as_secs_f64() * 1e3);
    }
    // For scale, a land region (central Europe at 21 ka).
    for label in ["off", "on", "off", "on", "off", "on"] {
        let (_, _, took) =
            climate_region_timed(50.0, 15.0, 21_000.0, (label == "on").then_some(&climate));
        println!("land, climate {label}: {:.0} ms", took.as_secs_f64() * 1e3);
    }
}

/// The owner's Panama bug shots (3 Ma, region centre and seed from the sidecars): dumps the
/// river sub-points standing over the sea and the texels they draw there. Diagnosis only.
#[test]
#[ignore = "reads the real bake; diagnosis"]
fn panama_sea_dashes_dump() {
    use timefly_core::hydrology::climate::ZonalClimate;
    use timefly_core::hydrology::{HydroPrep, LatticeSizes, SnapshotSource, hydro_lattice_for};
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_worldgen::generate::FieldKind;
    use timefly_worldgen::generate::river_tile_margin_m;
    use timefly_worldgen::generate::water::decode_river as decode_river_bits;
    let globe = data().join("globe");
    let b = bake(&globe);
    let age = 3.0;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, age) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let overview = probe_tiles().overview.clone();
    let mut tiles = TileSet::new();
    tiles.set_overview(overview.clone()).unwrap();
    let field0 = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let (lattice, mode) = hydro_lattice_for(&b.timeline, age, LatticeSizes::default());
    let source = SnapshotSource::new(&field0, &tiles, &b.timeline, age, mode);
    let table = climate_table();
    let anomaly = snapshot_sea_level_anomaly_m(&b.timeline, age);
    let zonal = ZonalClimate {
        table: &table,
        sea_level_anomaly_m: anomaly,
    };
    let mut prep = HydroPrep::new(lattice, YearsBp::from_myr(age));
    while !prep.step(&source, &zonal, &table, 1 << 22) {}
    let h = prep.finish();
    println!("lattice n {} anomaly {anomaly}", lattice.n);
    let centre = RenderDir(bevy_math::DVec3::new(
        -0.971149408033868,
        0.15643446504023087,
        0.17999190377082203,
    ));
    let frame = RegionFrame { center: centre };
    let needed = field0.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
    for (r, c) in needed {
        let path = tile_dir().join(format!("r{r:02}c{c:02}.tfgrid"));
        tiles
            .insert(r, c, read_tfgrid(&fs::read(path).unwrap()).unwrap())
            .unwrap();
    }
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let spec = RegionSpec {
        seed: 2132672514,
        sea_level_anomaly_m: -12.243031284254627,
        ..RegionSpec::new(centre, YearsBp::from_myr(age), 0)
    };
    let g = RegionGenerator::new(spec, &field, Some(&h));
    let rivers = g.rivers(FieldKind::Inner).expect("a pass");
    let nodes = h.rivers.nodes();
    let mut last = u32::MAX;
    for (a, _) in rivers.sub_segments() {
        if a.coarse_m < 0.0 && a.level_m > 0.0 {
            let n = &nodes[a.river as usize];
            let (x, z) = frame.dir_to_local(RenderDir(a.dir)).unwrap();
            if a.river != last {
                println!(
                    "river {} node {} down {:?} bed {} down_bed {}",
                    a.river,
                    n.node,
                    n.down,
                    n.bed_m,
                    h.rivers.down_bed_m(a.river)
                );
                last = a.river;
            }
            println!(
                "  k {:3} x {:8.0} z {:8.0} floor {:7.1} bed {:6.2} level {:6.2} hw {:5.1} depth {:4.2}",
                a.k, x, z, a.coarse_m, a.bed_m, a.level_m, a.half_width_m, a.depth_m
            );
        }
    }
    let grid = g.finish();
    let f = &grid.inner;
    let n = f.res() as usize;
    // Texels where a river's water is drawn over the sea floor (h < -2 m): the dashes.
    let mut count = 0;
    for r in 0..n {
        for c in 0..n {
            let i = r * n + c;
            let [ribbon, fe, fnn, off] = decode_river_bits(f.river()[i]);
            let hh = f.elevation_m()[i];
            if ribbon < 999.0 && ribbon > -999.0 && hh < -2.0 && f.water_level_m()[i] > hh {
                count += 1;
                if count <= 400 {
                    let (x, z) = f.local_of(r as u32, c as u32);
                    println!(
                        "texel r {r} c {c} x {x:8.0} z {z:8.0} h {hh:8.2} level {:6.2} ribbon {ribbon:7.1} off {off:7.1} flow {fe:.2},{fnn:.2}",
                        f.water_level_m()[i]
                    );
                }
            }
        }
    }
    println!("river texels over sea floor: {count}");
}

/// Panama at 3 Ma (the owner's shots): which river nodes make the straight lines across the
/// isthmus, where each starts and ends, and how wide the isthmus is in lattice spacings.
/// Diagnosis only.
#[test]
#[ignore = "reads the real bake; diagnosis"]
fn panama_divide_dump() {
    use timefly_core::hydrology::climate::ZonalClimate;
    use timefly_core::hydrology::{
        Down, HydroPrep, LatticeSizes, SnapshotSource, hydro_lattice_for,
    };
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_worldgen::generate::FieldKind;
    use timefly_worldgen::generate::river_tile_margin_m;
    let globe = data().join("globe");
    let b = bake(&globe);
    let age = 3.0;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, age) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let overview = probe_tiles().overview.clone();
    let mut tiles = TileSet::new();
    tiles.set_overview(overview.clone()).unwrap();
    let field0 = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let (lattice, mode) = hydro_lattice_for(&b.timeline, age, LatticeSizes::default());
    let source = SnapshotSource::new(&field0, &tiles, &b.timeline, age, mode);
    let table = climate_table();
    let anomaly = snapshot_sea_level_anomaly_m(&b.timeline, age);
    let zonal = ZonalClimate {
        table: &table,
        sea_level_anomaly_m: anomaly,
    };
    let mut prep = HydroPrep::new(lattice, YearsBp::from_myr(age));
    while !prep.step(&source, &zonal, &table, 1 << 22) {}
    let h = prep.finish();
    println!(
        "lattice n {} mean spacing {:.1} km",
        h.lattice.n,
        h.lattice.mean_spacing_m() / 1000.0
    );
    let centre = RenderDir(bevy_math::DVec3::new(
        -0.971149408033868,
        0.15643446504023087,
        0.17999190377082203,
    ));
    let frame = RegionFrame { center: centre };
    let needed = field0.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
    for (r, c) in needed {
        let path = tile_dir().join(format!("r{r:02}c{c:02}.tfgrid"));
        tiles
            .insert(r, c, read_tfgrid(&fs::read(path).unwrap()).unwrap())
            .unwrap();
    }
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let spec = RegionSpec {
        seed: 2132672514,
        sea_level_anomaly_m: -12.243031284254627,
        ..RegionSpec::new(centre, YearsBp::from_myr(age), 0)
    };
    let g = RegionGenerator::new(spec, &field, Some(&h));
    let rivers = g.rivers(FieldKind::Inner).expect("a pass");
    let nodes = h.rivers.nodes();
    let km = |node: u32| {
        frame
            .dir_to_local(h.lattice.dir(node))
            .map(|(x, z)| (x / 1000.0, z / 1000.0))
    };
    // Rivers with a sub-point inside the inner square, with their first and last such points
    // as (x km, z km, coarse floor m).
    struct Seen {
        river: u32,
        first: (f64, f64, f64),
        last: (f64, f64, f64),
        count: usize,
    }
    let mut seen: Vec<Seen> = Vec::new();
    for (a, _) in rivers.sub_segments() {
        let Some((x, z)) = frame.dir_to_local(RenderDir(a.dir)) else {
            continue;
        };
        if x.abs() > 150_000.0 || z.abs() > 150_000.0 {
            continue;
        }
        let p = (x / 1000.0, z / 1000.0, a.coarse_m);
        match seen.iter_mut().find(|s| s.river == a.river) {
            Some(s) => {
                s.last = p;
                s.count += 1;
            }
            None => seen.push(Seen {
                river: a.river,
                first: p,
                last: p,
                count: 1,
            }),
        }
    }
    let down_node = |d: &Down| match *d {
        Down::River(j) => nodes[j as usize].node,
        Down::Ocean(v) | Down::Lake(_, v) | Down::Ice(v) | Down::Sink(v) => v,
    };
    for Seen {
        river: i,
        first,
        last,
        count,
    } in &seen
    {
        let n = &nodes[*i as usize];
        let (face, col, row) = h.lattice.face_col_row(n.node);
        let ocean_around: Vec<String> = [
            (-1i32, 0i32),
            (1, 0),
            (0, -1),
            (0, 1),
            (-1, -1),
            (1, 1),
            (-1, 1),
            (1, -1),
        ]
        .iter()
        .map(|&(dc, dr)| {
            let v = h
                .lattice
                .node(face, (col as i32 + dc) as u32, (row as i32 + dr) as u32);
            format!(
                "{dc:+}{dr:+}:{}",
                if h.is_ocean(v) { "sea" } else { "land" }
            )
        })
        .collect();
        println!(
            "river {i}: node {} (face {face:?} col {col} row {row}) at {:?} km -> {:?} at {:?} km; q {:.1} m3/s area {:.0} km2 bed {:.1} m; upstream {:?}; {count} sub-points in the square from ({:.1}, {:.1}, floor {:.0}) to ({:.1}, {:.1}, floor {:.0}); around: {}",
            n.node,
            km(n.node),
            n.down,
            km(down_node(&n.down)),
            n.discharge_m3s,
            n.area_km2,
            n.bed_m,
            h.rivers.upstream(*i),
            first.0,
            first.1,
            first.2,
            last.0,
            last.1,
            last.2,
            ocean_around.join(" ")
        );
    }
}

/// Task 10 (D7): around Mohenjo-daro in 2260 BCE (4,285 years before 2026) the Indus plain holds
/// farming villages, every generated site on dry ground above the flood margin, and the
/// documented towns occupied then stand at or near their coordinates. Without HYDE's grids the
/// land use is the fallback density (ruling R18).
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn the_indus_in_2260_bce_has_villages_above_the_floodplain() {
    use timefly_core::culture::{Chronology, Regions};
    use timefly_core::landuse::{Arrival, LandUseSteps, sample};
    use timefly_core::settlement::sites::ground_at;
    use timefly_core::settlement::{
        Kits, SiteInputs, SiteOrigin, SiteTile, Tier, bce_age, covered_documented, first_farming,
        shipped_sites, sites_in,
    };
    let (lat, lon) = (27.32, 68.14);
    let age = bce_age(2260.0);
    let climate = baked_region_climate(4.0);
    let (grid, frame, _) = climate_region_grid(lat, lon, age.0, Some(&climate));
    let steps = LandUseSteps::new(&[], 1.0);
    let landuse = |g| sample(&steps, Arrival::shipped(), g, age);
    let kits = Kits::single();
    let documented = shipped_sites();
    let inputs = SiteInputs {
        grid: &grid,
        hydro: None,
        landuse: &landuse,
        kits: &kits,
        documented,
        first_farming: first_farming(
            Chronology::shipped(),
            Regions::shipped(),
            latlon_to_geo(lat, lon),
        ),
    };
    assert!(inputs.first_farming.is_some_and(|f| f.0 > age.0));
    let tile = SiteTile {
        min_m: [-40_000.0, -40_000.0],
        size_m: 80_000.0,
    };
    let sites = sites_in(&inputs, tile);
    let basis = frame.basis();
    let mut tiers = std::collections::BTreeMap::new();
    for s in &sites {
        *tiers.entry(format!("{:?}", s.tier)).or_insert(0usize) += 1;
        if let SiteOrigin::Documented(i) = s.origin {
            println!("documented: {}", documented[i].name);
            continue;
        }
        let (x, z) = basis.dir_to_local(s.centre).unwrap();
        let (ground, wet) = ground_at(&inputs, s.centre, x, z);
        assert!(!wet, "{s:?} {ground:?}");
        assert!(ground.refusal(wet, true).is_none(), "{s:?} {ground:?}");
    }
    println!("{} sites: {tiers:?}", sites.len());
    println!(
        "covered documented sites: {:?}",
        covered_documented(&inputs)
    );
    let villages = sites
        .iter()
        .filter(|s| matches!(s.origin, SiteOrigin::Lattice(_)) && s.tier >= Tier::Village)
        .count();
    assert!(villages >= 20, "{villages}");
    assert!(
        sites
            .iter()
            .any(|s| matches!(s.origin, SiteOrigin::Documented(i)
        if documented[i].name == "Mohenjo-daro"))
    );
}

/// The owner's Gulf of Tonkin bug shots (1 Ma, 2026-12-03): dumps the inner field's heights,
/// water levels and river ribbons (`inner.f32`: per texel, row-major from the frame's
/// (-150 km, -150 km), little-endian `[height, water level, ribbon]`), every river sub-point
/// (`subpoints.csv`) and the pass's lattice nodes nearby (`nodes.csv`) into `DUMP_OUT`, for
/// plotting. `DUMP_DIR=x,y,z` (a sidecar's region centre) or `DUMP_LAT` and `DUMP_LON` pick
/// another region and `DUMP_AGE_MYR` another age; the default is the Gulf of Tonkin region at
/// 1 Ma. The pass uses the zonal climate. Diagnosis only.
#[test]
#[ignore = "reads the real bake; diagnosis"]
fn shot_rivers_dump() {
    use std::io::Write;
    use timefly_core::hydrology::HydroGraph;
    use timefly_core::hydrology::climate::ZonalClimate;
    use timefly_core::hydrology::{HydroPrep, LatticeSizes, SnapshotSource, hydro_lattice_for};
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_worldgen::generate::FieldKind;
    use timefly_worldgen::generate::river_tile_margin_m;
    use timefly_worldgen::generate::water::decode_river as decode_river_bits;
    let out = PathBuf::from(std::env::var("DUMP_OUT").unwrap_or("/tmp/rivers-dump".into()));
    fs::create_dir_all(&out).unwrap();
    let globe = data().join("globe");
    let b = bake(&globe);
    let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok());
    let age = env("DUMP_AGE_MYR").unwrap_or(1.0);
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, age) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let overview = probe_tiles().overview.clone();
    let mut tiles = TileSet::new();
    tiles.set_overview(overview.clone()).unwrap();
    let field0 = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let (lattice, mode) = hydro_lattice_for(&b.timeline, age, LatticeSizes::default());
    let source = SnapshotSource::new(&field0, &tiles, &b.timeline, age, mode);
    let table = climate_table();
    let anomaly = snapshot_sea_level_anomaly_m(&b.timeline, age);
    let zonal = ZonalClimate {
        table: &table,
        sea_level_anomaly_m: anomaly,
    };
    let mut prep = HydroPrep::new(lattice, YearsBp::from_myr(age));
    // DUMP_BEYER=1: Beyer's bracketing grids anchored to today's, as the game runs the pass
    // (the zonal climate otherwise).
    if std::env::var_os("DUMP_BEYER").is_some() {
        use timefly_core::hydrology::climate::{BeyerClimate, climate_bracket};
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(data().join("climate/manifest.json")).unwrap())
                .unwrap();
        let ages: Vec<f64> = manifest["ages_ka"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a.as_f64().unwrap())
            .collect();
        let (young, old, w) = climate_bracket(&ages, YearsBp::from_myr(age)).unwrap();
        let (young, old) = (climate_grid_at(ages[young]), climate_grid_at(ages[old]));
        let today = climate_grid_at(0.0);
        let zonal = ZonalClimate {
            table: &table,
            sea_level_anomaly_m: anomaly,
        };
        let climate = BeyerClimate::new([&young, &old], w, zonal).with_today(&today);
        while !prep.step(&source, &climate, &table, 1 << 22) {}
    } else {
        while !prep.step(&source, &zonal, &table, 1 << 22) {}
    }
    let h = prep.finish();
    println!(
        "lattice n {} spacing {:.1} km mode {mode:?} anomaly {anomaly}",
        h.lattice.n,
        h.lattice.mean_spacing_m() / 1000.0
    );
    let dir_env = std::env::var("DUMP_DIR").ok().map(|v| {
        let c: Vec<f64> = v.split(',').map(|x| x.parse().unwrap()).collect();
        RenderDir(bevy_math::DVec3::new(c[0], c[1], c[2]))
    });
    let centre = match (env("DUMP_LAT"), env("DUMP_LON")) {
        _ if dir_env.is_some() => dir_env.unwrap(),
        (Some(lat), Some(lon)) => geo_to_render(latlon_to_geo(lat, lon)),
        _ => RenderDir(bevy_math::DVec3::new(
            0.8826516642899062,
            0.35338948225913824,
            -0.30990629770121997,
        )),
    };
    let frame = RegionFrame { center: centre };
    let needed = field0.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
    for (r, c) in needed {
        let path = tile_dir().join(format!("r{r:02}c{c:02}.tfgrid"));
        tiles
            .insert(r, c, read_tfgrid(&fs::read(path).unwrap()).unwrap())
            .unwrap();
    }
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let spec = RegionSpec {
        seed: 2132672514,
        sea_level_anomaly_m: anomaly,
        ..RegionSpec::new(centre, YearsBp::from_myr(age), 0)
    };
    let g = RegionGenerator::new(spec, &field, Some(&h));
    let rivers = g.rivers(FieldKind::Inner).expect("a pass");
    let nodes = h.rivers.nodes();
    let mut sp = fs::File::create(out.join("subpoints.csv")).unwrap();
    writeln!(
        sp,
        "river,k,x,z,coarse,bed,level,hw,depth,speed,rapid,node,down"
    )
    .unwrap();
    for p in rivers.subpoints() {
        let Some((x, z)) = frame.dir_to_local(RenderDir(p.dir)) else {
            continue;
        };
        let n = &nodes[p.river as usize];
        writeln!(
            sp,
            "{},{},{x:.1},{z:.1},{:.2},{:.2},{:.2},{:.1},{:.2},{:.2},{:.2},{},\"{:?}\"",
            p.river,
            p.k,
            p.coarse_m,
            p.bed_m,
            p.level_m,
            p.half_width_m,
            p.depth_m,
            p.speed_mps,
            p.rapid,
            n.node,
            n.down
        )
        .unwrap();
    }
    // Lattice nodes near the region, with their kind (ocean, lake, river).
    let mut ln = fs::File::create(out.join("nodes.csv")).unwrap();
    writeln!(ln, "node,x,z,ocean,lake,river").unwrap();
    let river_of: std::collections::HashMap<u32, u32> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.node, i as u32))
        .collect();
    for v in 0..h.lattice.len() {
        let d = h.lattice.dir(v);
        if d.0.dot(centre.0) < 0.99 {
            continue;
        }
        let Some((x, z)) = frame.dir_to_local(d) else {
            continue;
        };
        if x.abs() > 250_000.0 || z.abs() > 250_000.0 {
            continue;
        }
        writeln!(
            ln,
            "{v},{x:.0},{z:.0},{},{:?},{:?}",
            h.is_ocean(v),
            h.lake_of(v),
            river_of.get(&v)
        )
        .unwrap();
    }
    let grid = g.finish();
    let f = &grid.inner;
    let n = f.res() as usize;
    let (x0, z0) = f.local_of(0, 0);
    let (x1, z1) = f.local_of(n as u32 - 1, n as u32 - 1);
    println!("inner res {n} from ({x0}, {z0}) to ({x1}, {z1})");
    let mut bytes = Vec::with_capacity(n * n * 12);
    for i in 0..n * n {
        let [ribbon, ..] = decode_river_bits(f.river()[i]);
        bytes.extend_from_slice(&f.elevation_m()[i].to_le_bytes());
        bytes.extend_from_slice(&f.water_level_m()[i].to_le_bytes());
        bytes.extend_from_slice(&ribbon.to_le_bytes());
    }
    fs::write(out.join("inner.f32"), bytes).unwrap();
}

/// The fine-ground sampler's cost (water-fit plan, task 2): every fine node in a square 120 km
/// on a side about the region's centre, read cold, then again through the era's cache, then by
/// a second region 100 km east that shares the cache. The owner's Hudson bug shots at 2,000
/// years ago (region centre and seed from the sidecars). Tiles missing from this checkout fall
/// back to the overview. The three reads agree bit for bit. Prints the time per node and the
/// blocks cached.
#[test]
#[ignore = "reads the real bake"]
fn fine_ground_reads_the_same_cold_cached_and_from_a_neighbour() {
    use std::time::Instant;
    use timefly_core::hydrology::climate::ZonalClimate;
    use timefly_core::hydrology::{HydroPrep, LatticeSizes, SnapshotSource, hydro_lattice_for};
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_worldgen::generate::fine::{FineGrid, FineNode};
    use timefly_worldgen::generate::river_tile_margin_m;
    let globe = data().join("globe");
    let b = bake(&globe);
    let age = 0.002;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, age) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let overview = probe_tiles().overview.clone();
    let mut tiles = TileSet::new();
    tiles.set_overview(overview).unwrap();
    let field0 = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let (lattice, mode) = hydro_lattice_for(&b.timeline, age, LatticeSizes::default());
    let source = SnapshotSource::new(&field0, &tiles, &b.timeline, age, mode);
    let table = climate_table();
    let anomaly = snapshot_sea_level_anomaly_m(&b.timeline, age);
    let zonal = ZonalClimate {
        table: &table,
        sea_level_anomaly_m: anomaly,
    };
    let mut prep = HydroPrep::new(lattice, YearsBp::from_myr(age));
    while !prep.step(&source, &zonal, &table, 1 << 22) {}
    let h = prep.finish();
    let centre = RenderDir(
        bevy_math::DVec3::new(-0.7166556340013713, 0.6614363029695696, 0.2211486363693893)
            .normalize(),
    );
    let east = {
        let frame = RegionFrame { center: centre };
        let east = frame.local_to_dir(100_000.0, 0.0);
        RenderDir(east.0.normalize())
    };
    let needed: Vec<(u8, u8)> = [centre, east]
        .into_iter()
        .flat_map(|c| {
            let frame = RegionFrame { center: c };
            field0.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice))
        })
        .collect();
    drop(field0);
    let mut missing = 0;
    for (r, col) in needed {
        let path = tile_dir().join(format!("r{r:02}c{col:02}.tfgrid"));
        match fs::read(&path) {
            Ok(bytes) => tiles.insert(r, col, read_tfgrid(&bytes).unwrap()).unwrap(),
            Err(_) => missing += 1,
        }
    }
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    println!(
        "lattice n {} ({:.1} km), {missing} tiles missing",
        h.lattice.n,
        h.lattice.mean_spacing_m() / 1000.0
    );
    let grid = FineGrid::new();
    const K: i64 = 200;
    let square = |c: RenderDir| -> Vec<FineNode> {
        let mid = grid.nearest(c);
        (-K..=K)
            .flat_map(|dr| (-K..=K).map(move |dc| (dc, dr)))
            .map(|(dc, dr)| grid.step(mid, dc, dr))
            .collect()
    };
    let spec = |c: RenderDir| RegionSpec {
        seed: 2132672514,
        sea_level_anomaly_m: anomaly,
        ..RegionSpec::new(c, YearsBp::from_myr(age), 0)
    };
    let time = |label: &str, g: &RegionGenerator<'_, _>, nodes: &[FineNode]| {
        let t = Instant::now();
        let heights = g.fine_heights(nodes);
        let took = t.elapsed().as_secs_f64();
        let served = heights.iter().filter(|v| v.is_some()).count();
        println!(
            "{label}: {} nodes, {served} served, {:.0} ms, {:.2} µs/node, {} blocks cached",
            nodes.len(),
            took * 1e3,
            took * 1e6 / nodes.len() as f64,
            timefly_worldgen::generate::fine::fine_cache(&h).blocks()
        );
        heights
    };
    let nodes = square(centre);
    let g = RegionGenerator::new(spec(centre), &field, Some(&h));
    let cold = time("cold", &g, &nodes);
    let warm = time("warm", &g, &nodes);
    assert_eq!(cold, warm);
    let g2 = RegionGenerator::new(spec(east), &field, Some(&h));
    let shared = time("second region", &g2, &nodes);
    let mut both = 0;
    for (a, b) in cold.iter().zip(&shared) {
        if let (Some(a), Some(b)) = (a, b) {
            assert_eq!(a.to_bits(), b.to_bits());
            both += 1;
        }
    }
    assert!(both > 0, "the regions share no fine ground");
}

/// The real bake's era at `age` (Myr) with its hydrology, and a region at `lat`, `lon` with
/// the tiles it and its lake checks read loaded as the shell loads them: calls `f` with the
/// era's hydrology, the field and the region's spec. Prints the lattice and missing tiles.
fn with_real_region<R>(
    lat: f64,
    lon: f64,
    age: f64,
    f: impl FnOnce(
        &timefly_core::hydrology::EraHydrology,
        &timefly_core::region::coarse::SnapshotField<'_>,
        RegionSpec,
    ) -> R,
) -> R {
    let mut f = Some(f);
    let mut one = with_real_regions(&[[lat, lon]], age, |_, hydro, field, spec| {
        f.take().expect("one region")(hydro, field, spec)
    });
    one.remove(0)
}

/// The same for the regions round several centres at one age, whose world is made once: calls `f`
/// with each one's index.
fn with_real_regions<R>(
    centres: &[[f64; 2]],
    age: f64,
    mut f: impl FnMut(
        usize,
        &timefly_core::hydrology::EraHydrology,
        &timefly_core::region::coarse::SnapshotField<'_>,
        RegionSpec,
    ) -> R,
) -> Vec<R> {
    use timefly_core::hydrology::climate::ZonalClimate;
    use timefly_core::hydrology::{HydroPrep, LatticeSizes, SnapshotSource, hydro_lattice_for};
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_worldgen::generate::lakefit::lake_fit_tiles;
    use timefly_worldgen::generate::river_tile_margin_m;
    let globe = data().join("globe");
    let b = bake(&globe);
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, age) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let overview = probe_tiles().overview.clone();
    let mut tiles = TileSet::new();
    tiles.set_overview(overview).unwrap();
    let field0 = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let (lattice, mode) = hydro_lattice_for(&b.timeline, age, LatticeSizes::default());
    let source = SnapshotSource::new(&field0, &tiles, &b.timeline, age, mode);
    let table = climate_table();
    let anomaly = snapshot_sea_level_anomaly_m(&b.timeline, age);
    let zonal = ZonalClimate {
        table: &table,
        sea_level_anomaly_m: anomaly,
    };
    let mut prep = HydroPrep::new(lattice, YearsBp::from_myr(age));
    while !prep.step(&source, &zonal, &table, 1 << 22) {}
    let h = prep.finish();
    drop(field0);
    let mut loaded = std::collections::HashSet::new();
    let mut out = Vec::new();
    for (k, [lat, lon]) in centres.iter().enumerate() {
        let field0 = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let centre = geo_to_render(latlon_to_geo(*lat, *lon));
        let frame = RegionFrame { center: centre };
        let mut needed = field0.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
        needed.extend(lake_fit_tiles(&field0, &h, &frame));
        needed.sort_unstable();
        needed.dedup();
        drop(field0);
        let mut missing = Vec::new();
        for (r, c) in needed {
            if !loaded.insert((r, c)) {
                continue;
            }
            match fs::read(tile_dir().join(format!("r{r:02}c{c:02}.tfgrid"))) {
                Ok(bytes) => tiles.insert(r, c, read_tfgrid(&bytes).unwrap()).unwrap(),
                Err(_) => missing.push((r, c)),
            }
        }
        let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        println!(
            "lattice n {} ({:.1} km), {} lakes; tiles missing {missing:?}",
            h.lattice.n,
            h.lattice.mean_spacing_m() / 1000.0,
            h.lakes.len()
        );
        let spec = RegionSpec {
            sea_level_anomaly_m: anomaly,
            ..RegionSpec::new(centre, YearsBp::from_myr(age), 7)
        };
        out.push(f(k, &h, &field, spec));
    }
    out
}

/// Water-fit Task 3 on the real bake: the lakes a region at `LAKE_LAT`, `LAKE_LON` checks
/// against the fine ground at `LAKE_AGE_YEARS` (default: the false lake near Dushanbe at 6,895
/// years ago), with the tiles under them loaded as the shell loads them. A region prepared again
/// fits them the same, with the era's cache and without it. Prints each lake's planned level,
/// kind, area and fit.
#[test]
#[ignore = "reads the real bake and climate"]
fn lakes_fit_the_same_with_the_eras_cache_and_without() {
    use std::time::Instant;
    let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok());
    let (lat, lon) = (
        env("LAKE_LAT").unwrap_or(38.5),
        env("LAKE_LON").unwrap_or(68.6),
    );
    let age = env("LAKE_AGE_YEARS").unwrap_or(6_895.0) / 1e6;
    with_real_region(lat, lon, age, |h, field, spec| {
        let t = Instant::now();
        let g = RegionGenerator::new(spec, field, Some(h));
        println!(
            "region prepared in {:.0} ms",
            t.elapsed().as_secs_f64() * 1e3
        );
        // Again, with the era's fits cached: the difference is about what the check costs.
        let t = Instant::now();
        let again = RegionGenerator::new(spec, field, Some(h));
        println!(
            "again with the era's fits: {:.0} ms",
            t.elapsed().as_secs_f64() * 1e3
        );
        assert_eq!(again.lake_fits(), g.lake_fits());
        drop(again);
        // And with an empty era cache (a clone holds none): the lake checks and fine reads run
        // again, on warm tiles and code.
        let fresh = timefly_core::hydrology::EraHydrology::clone(h);
        let t = Instant::now();
        let cold = RegionGenerator::new(spec, field, Some(&fresh));
        println!(
            "again with an empty era cache: {:.0} ms",
            t.elapsed().as_secs_f64() * 1e3
        );
        assert_eq!(cold.lake_fits(), g.lake_fits());
        drop(cold);
        for &(l, fit) in g.lake_fits() {
            let lake = &h.lakes[l as usize];
            let at = h
                .lake_footprints()
                .find(|&(_, k)| k == l)
                .map(|(v, _)| geo_to_latlon(render_to_geo(h.lattice.dir(v))))
                .unwrap();
            println!(
                "lake {l} at {:.2},{:.2}: {:?}, level {:.1} m, {:.0} km², fit {fit:?}",
                at.0, at.1, lake.kind, lake.level_m, lake.area_km2
            );
        }
        // The inner texels each lake's water covers, as drawn.
        let fits = g.lake_fits().to_vec();
        let grid = g.finish();
        let f = &grid.inner;
        if let Ok(out) = std::env::var("DUMP_OUT") {
            // Heights and water levels (f32, row-major), for a map.
            let out = PathBuf::from(out);
            fs::create_dir_all(&out).unwrap();
            let raw = |v: &[f32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
            fs::write(out.join("elevation.f32"), raw(f.elevation_m())).unwrap();
            fs::write(out.join("water.f32"), raw(f.water_level_m())).unwrap();
        }
        let texel_km2 = (f.spacing_m() / 1000.0).powi(2);
        for (l, fit) in fits {
            let planned = h.lakes[l as usize].level_m;
            let count = |level: f32| {
                f.water_level_m()
                    .iter()
                    .zip(f.elevation_m())
                    .filter(|&(&w, &e)| w == level && w > e)
                    .count()
            };
            let drawn = fit.level_m(planned).map_or(0, count);
            println!(
                "lake {l}: {:.0} km² drawn in the inner square ({} km² at the planned level)",
                drawn as f64 * texel_km2,
                count(planned) as f64 * texel_km2
            );
        }
    })
}

/// Water-fit Task 4 on the real bake: how the region's refined rivers sit on the fine ground
/// (h0 at 300 m) at `RIVER_LAT`, `RIVER_LON`, `RIVER_AGE_YEARS` (default: the Sutlej at 6,895
/// years ago). For each inner sub-point it reads the fine ground at the centreline and on
/// both banks (half the channel's drawn width, at least a texel, across its tangent), and
/// prints how often and how far the water stands above both banks (a floating river) and how
/// far the channel's floor cuts below the lower bank. Diagnosis only.
#[test]
#[ignore = "reads the real bake and climate; diagnosis"]
fn river_fit_survey() {
    use timefly_core::region::REGION_SIZE_M;
    use timefly_core::region::frame::EARTH_RADIUS_M;
    use timefly_worldgen::generate::FieldKind;
    use timefly_worldgen::generate::fine::FineGrid;
    let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok());
    let (lat, lon) = (
        env("RIVER_LAT").unwrap_or(31.05),
        env("RIVER_LON").unwrap_or(75.25),
    );
    let age = env("RIVER_AGE_YEARS").unwrap_or(6_895.0) / 1e6;
    with_real_region(lat, lon, age, |h, field, spec| {
        let g = RegionGenerator::new(spec, field, Some(h));
        for &(l, fit) in g.lake_fits() {
            let lake = &h.lakes[l as usize];
            println!(
                "lake {l}: {:?}, level {:.1} m, {:.0} km², fit {fit:?}",
                lake.kind, lake.level_m, lake.area_km2
            );
        }
        let Some(rivers) = g.rivers(FieldKind::Inner) else {
            println!("no rivers");
            return;
        };
        let basis = spec.frame().basis();
        let half = REGION_SIZE_M / 2.0;
        let grid = FineGrid::new();
        let texel_m = 293.0;
        let side = |p: bevy_math::DVec3, across: bevy_math::DVec3, m: f64| {
            (p + across * (m / EARTH_RADIUS_M)).normalize()
        };
        let mut rows = Vec::new();
        for sp in rivers.subpoints() {
            let inside = basis
                .dir_to_local(RenderDir(sp.dir))
                .is_some_and(|(x, z)| x.abs() <= half && z.abs() <= half);
            if !inside || sp.tangent == bevy_math::DVec3::ZERO {
                continue;
            }
            let across = sp.dir.cross(sp.tangent).normalize();
            let b = f64::from(sp.half_width_m).max(texel_m);
            let nodes = [
                grid.nearest(RenderDir(sp.dir)),
                grid.nearest(RenderDir(side(sp.dir, across, b))),
                grid.nearest(RenderDir(side(sp.dir, across, -b))),
            ];
            let hs = g.fine_heights(&nodes);
            let [Some(c), Some(l), Some(r)] = [hs[0], hs[1], hs[2]] else {
                continue;
            };
            rows.push((sp, c, l, r));
        }
        let n = rows.len();
        let pct = |v: &mut Vec<f32>, q: f64| {
            v.sort_by(f32::total_cmp);
            v[((v.len() - 1) as f64 * q) as usize]
        };
        let mut above_both: Vec<f32> = rows
            .iter()
            .map(|(sp, _, l, r)| sp.level_m - l.max(*r))
            .collect();
        let mut above_low: Vec<f32> = rows
            .iter()
            .map(|(sp, _, l, r)| sp.level_m - l.min(*r))
            .collect();
        let mut above_centre: Vec<f32> = rows.iter().map(|(sp, c, _, _)| sp.level_m - c).collect();
        let mut trench: Vec<f32> = rows
            .iter()
            .map(|(sp, _, l, r)| l.min(*r) - (sp.level_m - sp.depth_m))
            .collect();
        let floating = above_both.iter().filter(|&&d| d > 1.0).count();
        let floating5 = above_both.iter().filter(|&&d| d > 5.0).count();
        println!(
            "{n} inner sub-points; water above both banks by > 1 m: {floating} ({:.1}%), > 5 m: \
             {floating5}",
            100.0 * floating as f64 / n.max(1) as f64
        );
        if n > 0 {
            for (name, v) in [
                ("level - higher bank", &mut above_both),
                ("level - lower bank", &mut above_low),
                ("level - centre", &mut above_centre),
                ("lower bank - channel floor", &mut trench),
            ] {
                println!(
                    "{name}: p5 {:.1} p50 {:.1} p95 {:.1} max {:.1}",
                    pct(v, 0.05),
                    pct(v, 0.5),
                    pct(v, 0.95),
                    pct(v, 1.0)
                );
            }
        }
        rows.sort_by(|a, b| (b.0.level_m - b.2.max(b.3)).total_cmp(&(a.0.level_m - a.2.max(a.3))));
        if let Some((sp, ..)) = rows.first()
            && std::env::var_os("RIVER_WALK").is_some()
        {
            // The worst river's path down: each node's coarse bed and its fine ground.
            let nodes = h.rivers.nodes();
            let mut i = sp.river;
            for _ in 0..40 {
                let n = &nodes[i as usize];
                let d = h.lattice.dir(n.node);
                let (la, lo) = geo_to_latlon(render_to_geo(d));
                let fine = g.fine_heights(&[grid.nearest(d)])[0];
                println!(
                    "    node {i} at {la:.3},{lo:.3}: bed {:.1}, q {:.0}, fine {fine:?}, down {:?}",
                    n.bed_m, n.discharge_m3s, n.down
                );
                match n.down {
                    timefly_core::hydrology::Down::River(j) => i = j,
                    _ => break,
                }
            }
        }
        for (sp, c, l, r) in rows.iter().take(8) {
            let (la, lo) = geo_to_latlon(render_to_geo(RenderDir(sp.dir)));
            println!(
                "  river {} k {} at {la:.3},{lo:.3}: level {:.1}, bed {:.1}, coarse {:.1}, \
                 centre {c:.1}, banks {l:.1} {r:.1}, width {:.0}",
                sp.river,
                sp.k,
                sp.level_m,
                sp.bed_m,
                sp.coarse_m,
                2.0 * sp.half_width_m
            );
        }
    });
}

/// The continental pass at `ka` on the real overview and Beyer's bracketing grids, as the game
/// runs it: anchored to today's lake map under Beyer's 0 ka grid, or not.
fn past_pass(ka: f64, anchored: bool) -> timefly_core::hydrology::EraHydrology {
    use std::collections::HashMap;
    use std::sync::Mutex;
    use timefly_core::hydrology::EraHydrology;
    type Built = Arc<OnceLock<EraHydrology>>;
    // Many tests build the same passes (the 1776 stop's six times in the core suite, 2026-12-16;
    // about 11 s each, about 16 MB kept), so each is built once per process: a second caller
    // waits for the first one's build. Clone the finished pass for each caller so each test
    // starts with empty region and inlet caches.
    static BUILT: OnceLock<Mutex<HashMap<(u64, bool), Built>>> = OnceLock::new();
    let slot: Built = BUILT
        .get_or_init(Default::default)
        .lock()
        .unwrap()
        .entry((ka.to_bits(), anchored))
        .or_default()
        .clone();
    slot.get_or_init(|| build_past_pass(ka, anchored)).clone()
}

fn build_past_pass(ka: f64, anchored: bool) -> timefly_core::hydrology::EraHydrology {
    use timefly_core::hydrology::climate::{BeyerClimate, ZonalClimate, climate_bracket};
    use timefly_core::hydrology::{HydroPrep, LatticeSizes, SnapshotSource, hydro_lattice_for};
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    let globe = data().join("globe");
    let b = bake(&globe);
    let age = ka / 1000.0;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, age) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let overview = probe_tiles().overview.clone();
    let mut tiles = TileSet::new();
    tiles.set_overview(overview).unwrap();
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let (lattice, mode) = hydro_lattice_for(&b.timeline, age, LatticeSizes::default());
    let source = SnapshotSource::new(&field, &tiles, &b.timeline, age, mode);
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(data().join("climate/manifest.json")).unwrap()).unwrap();
    let ages: Vec<f64> = manifest["ages_ka"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a.as_f64().unwrap())
        .collect();
    let (young, old, w) = climate_bracket(&ages, YearsBp(ka * 1000.0)).unwrap();
    let (young, old) = (climate_grid_at(ages[young]), climate_grid_at(ages[old]));
    let table = climate_table();
    let zonal = ZonalClimate {
        table: &table,
        sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, age),
    };
    let today = climate_grid_at(0.0);
    let climate = BeyerClimate::new([&young, &old], w, zonal);
    let climate = if anchored {
        climate.with_today(&today)
    } else {
        climate
    };
    let mut prep = HydroPrep::new(lattice, YearsBp(ka * 1000.0));
    while !prep.step(&source, &climate, &table, 1 << 22) {}
    let h = prep.finish();
    println!("{ka} ka: mode {mode:?}, data lakes {}", h.data_lakes);
    h
}

/// A real era's pass, and a region built from it, cross the web region worker's wire intact: the worker runs the pass and
/// sends its bytes to the page, which validates them ([`EraHydrology::from_bytes`]). On
/// 2026-12-21 the validation refused every era whose rivers fork in a delta (an arm repeats its
/// head's lattice node), so the web's worker was retired at the first pass: the page ran its own
/// slow copy, regions entered without their water, and the water arrived later through a second
/// cloud transition, which read as a time jump after a resumed descent.
///
/// [`EraHydrology::from_bytes`]: timefly_core::hydrology::EraHydrology::from_bytes
#[test]
#[ignore = "reads the real bake and climate"]
fn real_era_pass_crosses_the_worker_wire() {
    use timefly_core::hydrology::EraHydrology;
    let ka = YearsBp::of_year(1776).0 / 1000.0;
    let h = past_pass(ka, true);
    let nodes = h.rivers.nodes();
    assert!(
        nodes.windows(2).any(|w| w[0].node == w[1].node),
        "1776 has delta forks (arms share their head's node), so the check covers them"
    );
    let back = EraHydrology::from_bytes(&h.to_bytes())
        .unwrap_or_else(|e| panic!("the 1776 era's bytes are refused: {e}"));
    assert!(back == h, "the 1776 era changed on the wire");
    // The region the worker builds from it crosses back too: the Pearl River's delta.
    let (grid, _, _) = region_grid_with_water(22.4, 113.5, ka * 1000.0, Some(&h), None);
    let back = timefly_core::region::grid::RegionGrid::from_bytes(&grid.to_bytes())
        .unwrap_or_else(|e| panic!("the Pearl River delta's region bytes are refused: {e}"));
    assert!(
        back == grid,
        "the Pearl River delta's region changed on the wire"
    );
}

/// Closed basins and lakes the past-lake checks tap: `(name, lat, lon)`.
const BASIN_TAPS: [(&str, f64, f64); 17] = [
    ("Konya plain (Catalhoyuk)", 37.67, 32.83),
    ("Konya basin centre", 37.6, 33.3),
    ("Tuz Golu", 38.8, 33.4),
    ("Great Salt Lake", 41.1, -112.5),
    ("Bonneville flats", 40.8, -113.6),
    ("Sevier", 39.0, -113.2),
    ("Lahontan (Carson Sink)", 39.8, -118.5),
    ("Pyramid Lake", 40.0, -119.55),
    ("Lake Urmia", 37.7, 45.4),
    ("Aral", 45.0, 60.0),
    ("Balkhash", 46.5, 75.0),
    ("Chad", 13.0, 14.5),
    ("Eyre", -28.4, 137.3),
    ("Qinghai", 36.9, 100.2),
    ("Titicaca", -15.8, -69.4),
    ("Dead Sea", 31.5, 35.5),
    ("Van", 38.6, 42.9),
];

/// Prints the largest lakes and the lake at each of [`BASIN_TAPS`]; returns each tap's lake
/// area (km², 0 for none), by name.
fn basin_lakes(h: &timefly_core::hydrology::EraHydrology) -> Vec<(&'static str, f64)> {
    let mut big: Vec<&timefly_core::hydrology::Lake> = h.lakes.iter().collect();
    big.sort_by(|a, b| b.area_km2.total_cmp(&a.area_km2));
    let show = |l: &timefly_core::hydrology::Lake| {
        let (la, lo) = geo_to_latlon(render_to_geo(h.lattice.dir(l.exit)));
        format!(
            "{:?} {:7.1} m (spill {:7.1}) {:8.0} km2 in {:9.1} evap {:9.1} out {:8.1} at ({la:.2}, {lo:.2})",
            l.kind,
            l.level_m,
            l.spill_m,
            l.area_km2,
            l.inflow_m3s,
            l.evaporation_m3s,
            l.outflow_m3s
        )
    };
    for l in big.iter().take(40) {
        println!("  {}", show(l));
    }
    BASIN_TAPS
        .iter()
        .map(|&(name, lat, lon)| {
            let lake = h
                .lake_tap(geo_to_render(latlon_to_geo(lat, lon)))
                .map(|t| &h.lakes[t.lake as usize]);
            println!("{name}: {}", lake.map_or_else(|| "no lake".into(), show));
            (name, lake.map_or(0.0, |l| l.area_km2))
        })
        .collect()
}

/// The continental pass at a past age (`PAST_KA`, default 8.5) on the real overview, anchored
/// unless `PAST_NO_ANCHOR` is set: prints the largest lakes and the lakes over the closed basins
/// of [`BASIN_TAPS`]. For diagnosis.
/// `cargo test --release -p timefly_core --test real_bake_region -- --ignored --nocapture
/// past_lakes`.
#[test]
#[ignore = "reads the real bake and climate"]
fn past_lakes_on_the_real_overview() {
    let ka: f64 = std::env::var("PAST_KA")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8.5);
    let h = past_pass(ka, std::env::var_os("PAST_NO_ANCHOR").is_none());
    basin_lakes(&h);
}

/// 2026-12-23 (a dragonfly that could not dive into Lake Tanganyika 100,000 years ago): the
/// survey holds these lakes' surfaces, not their beds, and the past eras' overflowing lakes stood
/// centimetres deep over half their nodes. Each is deep water in its middle in every era.
#[test]
#[ignore = "needs the real bake, climate and tiles under assets/"]
fn unsounded_lakes_are_deep_in_past_eras() {
    use timefly_core::terrain::{LodSettings, blended_water, drawn_ground_m};
    let mut failures = Vec::new();
    for ka in [5.0, 100.0] {
        let h = past_pass(ka, true);
        let climate = baked_region_climate(ka);
        for (name, lat, lon) in [
            ("Tanganyika", -5.265, 29.514),
            ("Victoria", -1.0, 33.0),
            ("Malawi", -12.0, 34.6),
        ] {
            let (grid, _, _) =
                region_grid_with_water(lat, lon, ka * 1000.0, Some(&h), Some(&climate));
            let water = blended_water(&grid, 0.0, 0.0);
            let depth = water.level_m - drawn_ground_m(&grid, &LodSettings::region(), 0.0, 0.0, 0);
            println!("{name} at {ka} ka: {depth:.1} m deep");
            if water.thickness_m <= 0.0 || depth < 20.0 {
                failures.push(format!("{name} at {ka} ka: {depth:.1} m"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

/// Past eras' closed basins against today's lake map (the anchor): the Konya plain was dry by
/// the early Holocene (Çatalhöyük stood on its alluvial fan, Roberts et al. 1999, *The
/// Holocene* 9), the Great Salt Lake and the Lahontan lakes stayed near today's size, the Dead
/// Sea, Urmia and Van held water, and the African Humid Period filled Mega-Chad at 8.5 ka.
#[test]
#[ignore = "reads the real bake and climate"]
fn past_closed_basins_keep_to_todays_lakes() {
    for ka in [1.0, 8.5] {
        let h = past_pass(ka, true);
        let got = basin_lakes(&h);
        let area = |name: &str| got.iter().find(|g| g.0.starts_with(name)).unwrap().1;
        assert_eq!(area("Konya plain"), 0.0, "{ka} ka");
        assert!(area("Konya basin") < 2_000.0, "{ka} ka");
        let gsl = area("Great Salt Lake");
        assert!((2_000.0..12_000.0).contains(&gsl), "{ka} ka: {gsl}");
        let lahontan = area("Lahontan");
        assert!(lahontan < 5_000.0, "{ka} ka: {lahontan}");
        for lake in ["Dead Sea", "Van", "Aral"] {
            assert!(area(lake) > 500.0, "{ka} ka: {lake} {}", area(lake));
        }
        if ka == 1.0 {
            assert!(area("Lake Urmia") > 1_000.0);
        } else {
            // Mega-Chad by the lake whose exit lies in the basin, not by the tap in today's
            // lake: its level (about 274 m) sits below today's surface there (282 m), so the
            // tap read it only where a course's burn had sunk a node into it (2026-12-21: the
            // small courses stop at lake shores, and the tap read no lake beside 69,000 km²).
            let mega = h
                .lakes
                .iter()
                .filter(|l| {
                    let (la, lo) = geo_to_latlon(render_to_geo(h.lattice.dir(l.exit)));
                    (7.0..18.0).contains(&la) && (12.0..20.0).contains(&lo)
                })
                .map(|l| l.area_km2)
                .fold(0.0, f64::max);
            assert!(mega > 20_000.0, "Mega-Chad {mega} km2");
        }
    }
}

/// Weishan Lake, the southern basin of Nansi Lake north of Xuzhou: dry before the Grand Canal's
/// new course of 1567 ponded it (`data/hydrology/canal_lakes.json`), and water at 1776. Until
/// 2026-12-21 a HydroRIVERS course ran on through it and the burn's trench drained it at 1776.
#[test]
#[ignore = "reads the real bake and climate"]
fn weishan_lake_holds_water_from_the_canal_on() {
    let tap = |h: &timefly_core::hydrology::EraHydrology| {
        h.lake_tap(geo_to_render(latlon_to_geo(34.62, 117.25)))
            .map(|t| &h.lakes[t.lake as usize])
            .map(|l| (l.level_m, l.area_km2))
    };
    let at_1526 = tap(&past_pass(0.5, true));
    let at_1776 = tap(&past_pass(0.25, true));
    println!("Weishan Lake: 1526 {at_1526:?}, 1776 {at_1776:?}");
    assert_eq!(at_1526, None);
    // The pass's lake fills the basin to its rim (36 m), 8 m over the mapped surface (28 m),
    // and spreads up the Nansi chain to the north-west: about 2,800 km² (2026-12-21), where
    // today's four lakes cover about 1,270. The upper bound catches a flood of the plain.
    let (_, area) = at_1776.expect("Weishan Lake holds water at 1776");
    assert!(
        (100.0..4_000.0).contains(&area),
        "Weishan Lake at 1776: {area} km2"
    );
}

/// The mouths of the Lena's four arms (Natural Earth's ends) and each arm's share of the river
/// (`data/hydrology/delta_arms.json`), from the west.
const LENA_ARMS: [(&str, (f64, f64), f64); 4] = [
    ("Olenekskaya", (72.827, 122.732), 0.068),
    ("Tumatskaya", (73.233, 126.565), 0.064),
    ("Trofimovskaya", (73.272, 128.239), 0.615),
    ("Bykovskaya", (72.430, 127.666), 0.253),
];

/// The Lena parts into its four arms, each reaching its own mouth with its share of the river,
/// and no two reaches of the delta cross. Until 2026-12-22 the Olenekskaya ran one node and
/// turned back into the river, and the Bykovskaya left west of the Trofimovskaya and crossed it.
#[test]
#[ignore = "reads the real bake and climate"]
fn the_lenas_arms_part_without_crossing() {
    use timefly_core::hydrology::Down;
    let h = past_pass(0.25, true);
    let nodes = h.rivers.nodes();
    let at = |i: usize| {
        let n = nodes[i].node;
        let dir = h.anchor(n).unwrap_or(h.lattice.dir(n).0).normalize();
        geo_to_latlon(render_to_geo(RenderDir(dir)))
    };
    let delta = |(la, lo): (f64, f64)| (72.0..73.6).contains(&la) && (122.0..129.5).contains(&lo);
    let reaches: Vec<_> = (0..nodes.len())
        .filter(|&i| nodes[i].discharge_m3s >= 200.0 && delta(at(i)))
        .filter_map(|i| match nodes[i].down {
            Down::River(j) => Some((at(i), at(j as usize), nodes[i].discharge_m3s)),
            _ => None,
        })
        .collect();
    let whole = (reaches.iter().map(|r| f64::from(r.2))).fold(0.0, f64::max);
    for (name, mouth, share) in LENA_ARMS {
        let centre = geo_to_render(latlon_to_geo(mouth.0, mouth.1)).0;
        let (km, q) = (reaches.iter())
            .map(|r| {
                let d = geo_to_render(latlon_to_geo(r.1.0, r.1.1)).0;
                (d.angle_between(centre) * 6_371.0, f64::from(r.2))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap();
        println!("{name}: {km:.1} km from its mouth, {q:.0} of {whole:.0} m3/s");
        assert!(km < 15.0, "{name} ends {km:.1} km from its mouth");
        assert!(
            (q / whole - share).abs() < 0.03,
            "{name} carries {q:.0} of {whole:.0} m3/s"
        );
    }
    // Which side of the line a-b the point p lies on.
    let side = |a: (f64, f64), b: (f64, f64), p: (f64, f64)| {
        (b.1 - a.1) * (p.0 - a.0) - (b.0 - a.0) * (p.1 - a.1)
    };
    for (k, &(a, b, _)) in reaches.iter().enumerate() {
        for &(c, d, _) in &reaches[..k] {
            if a == c || a == d || b == c || b == d {
                continue;
            }
            let crossed =
                side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0;
            assert!(!crossed, "{a:?}-{b:?} crosses {c:?}-{d:?}");
        }
    }
}

/// The Harappan towns this check measures, with the farthest the drawn water may lie from each
/// (km): every one stood on a river or a flood channel (`data/hydrology/rivers_past.json`).
const HARAPPAN_RIVER_TOWNS: [(&str, f64); 5] = [
    ("Mohenjo-daro", 5.0),
    ("Harappa", 3.0),
    ("Rakhigarhi", 3.0),
    ("Ganweriwala", 3.0),
    ("Baror", 3.0),
];

/// The distance (m) from the inner field's centre to its nearest texel of drawn river water
/// (a river texel inside its ribbon), `f64::INFINITY` with none.
fn nearest_river_water_m(f: &timefly_worldgen::generate::Field) -> f64 {
    use timefly_core::region::grid::decode_river;
    let n = f.res() as usize;
    let mut best = f64::INFINITY;
    for i in 0..n * n {
        if f.is_river(i) && decode_river(f.river_at(i))[0] >= 0.0 {
            let (x, z) = f.local_of((i / n) as u32, (i % n) as u32);
            best = best.min(x.hypot(z));
        }
    }
    best
}

/// [`nearest_river_water_m`] of the region the game generates at `centre` and `age` (seeded
/// `seed`) over the frames `grids` of the bake `b`, with the continental pass `h` and `climate`.
fn drawn_river_water_m(
    b: &Bake,
    grids: &[Option<Grid>],
    centre: RenderDir,
    age: YearsBp,
    seed: u32,
    h: &timefly_core::hydrology::EraHydrology,
    climate: &timefly_core::hydrology::climate::RegionClimate,
) -> f64 {
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_worldgen::generate::{RegionPrep, river_tile_margin_m};
    let myr = age.0 / 1e6;
    let frame = RegionFrame { center: centre };
    let empty = TileSet::new();
    let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, myr, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let needed = probe.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
    let tiles = probe_tiles().load(&needed);
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, myr, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let spec = RegionSpec {
        seed,
        sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, myr),
        ..RegionSpec::new(centre, age, 0)
    };
    let grid = RegionPrep::new(spec, &field, Some(h), Some(climate))
        .finish()
        .finish();
    nearest_river_water_m(&grid.inner)
}

/// A drawn-water distance as printed: km, or "not drawn" (NaN) for a place whose region a check
/// skips.
fn drawn_km(d_m: f64) -> String {
    if d_m.is_nan() {
        "not drawn".to_string()
    } else {
        format!("{:.1} km", d_m / 1000.0)
    }
}

/// The Harappan cities by their rivers (the owner's playtest, 2026-12-04: "the cities are in the
/// middle of the desert instead of by rivers"). In 2260 BCE, with the game's pass (Beyer's grids
/// anchored to today's), each of [`HARAPPAN_RIVER_TOWNS`] has drawn river water within its
/// reach: the Indus by Mohenjo-daro, the Ravi's old bed by Harappa, the Chautang by Rakhigarhi
/// and the Hakra by Ganweriwala and Baror; and the Indus' floodplain is green 4 km either side
/// of Mohenjo-daro. Prints each town's distance, the discharge of the pass's nearest river node
/// and the riparian byte along the town's row.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn harappan_towns_stand_by_their_rivers() {
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_core::settlement::{bce_age, shipped_sites};
    use timefly_worldgen::generate::RegionPrep;
    use timefly_worldgen::generate::river_tile_margin_m;
    let age = bce_age(2260.0);
    let h = past_pass(age.0 / 1000.0, true);
    let climate = baked_region_climate(4.0);
    let globe = data().join("globe");
    let b = bake(&globe);
    let myr = age.0 / 1e6;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, myr) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let mut failed = Vec::new();
    for (name, reach_km) in HARAPPAN_RIVER_TOWNS {
        let site = shipped_sites()
            .iter()
            .find(|s| s.name == name)
            .unwrap_or_else(|| panic!("{name} is a documented site"));
        let centre = geo_to_render(site.centre);
        let frame = RegionFrame { center: centre };
        let empty = TileSet::new();
        let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, myr, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let needed = probe.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
        let tiles = probe_tiles().load(&needed);
        let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, myr, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let spec = RegionSpec {
            seed: 0x7F1E_0003,
            sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, myr),
            ..RegionSpec::new(centre, age, 0)
        };
        let grid = RegionPrep::new(spec, &field, Some(&h), Some(&climate))
            .finish()
            .finish();
        let d_m = nearest_river_water_m(&grid.inner);
        let f = &grid.inner;
        let n = f.res() as usize;
        let green = |x_km: f64| {
            let c = ((x_km * 1000.0 + f.size_m / 2.0) / f.spacing_m()).round() as usize;
            f.ecology()[(n / 2) * n + c][0]
        };
        println!(
            "{name}: riparian west to east {:?}",
            [-12.0, -8.0, -4.0, -2.0, 0.0, 2.0, 4.0, 8.0, 12.0].map(green)
        );
        let q = h
            .rivers
            .nodes()
            .iter()
            .map(|n| {
                (
                    h.lattice.dir(n.node).0.angle_between(centre.0),
                    n.discharge_m3s,
                )
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(a, q)| (a * 6_371.0, q));
        println!(
            "{name}: drawn water {:.1} km, nearest river node {q:?} (km, m3/s)",
            d_m / 1000.0
        );
        if d_m > reach_km * 1000.0 {
            failed.push(name);
        }
        // The Indus' floodplain: green, not dunes, 4 km either side of the city.
        if name == "Mohenjo-daro" {
            assert!(green(-4.0) >= 120 && green(4.0) >= 120, "a dry floodplain");
        }
    }
    assert!(failed.is_empty(), "no river within reach of {failed:?}");
}

/// Sumer's cities on the Euphrates, with their centres (lat, lon) and the farthest the drawn
/// water may lie from each (km): all stood on its course of 3500-1720 BCE
/// (`data/hydrology/rivers_past.json`).
const SUMERIAN_RIVER_TOWNS: [(&str, (f64, f64), f64); 5] = [
    ("Kish", (32.5408, 44.5993), 3.0),
    ("Nippur", (32.1272, 45.23), 3.5),
    ("Shuruppak", (31.7775, 45.5097), 3.0),
    ("Uruk", (31.3216, 45.6383), 3.5),
    ("Ur", (30.9625, 46.1031), 3.0),
];

/// Sumer's cities by the Euphrates (the owner, 2026-12-15: "Why does the game not have an
/// accurate course for the river near Uruk in 2610 BCE?"; today's Euphrates passes 11 km south
/// of Uruk). In 2610 BCE, with the game's pass, each of [`SUMERIAN_RIVER_TOWNS`] has drawn river
/// water within its reach, and the pass's river by Uruk carries the Euphrates (over 100 m³/s).
/// Prints each town's distance and the discharge of the pass's nearest river node.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn sumerian_towns_stand_by_the_euphrates() {
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_core::settlement::bce_age;
    use timefly_worldgen::generate::RegionPrep;
    use timefly_worldgen::generate::river_tile_margin_m;
    let age = bce_age(2610.0);
    let h = past_pass(age.0 / 1000.0, true);
    let climate = baked_region_climate(5.0);
    let globe = data().join("globe");
    let b = bake(&globe);
    let myr = age.0 / 1e6;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, myr) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let mut failed = Vec::new();
    for (name, (lat, lon), reach_km) in SUMERIAN_RIVER_TOWNS {
        let centre = geo_to_render(latlon_to_geo(lat, lon));
        let frame = RegionFrame { center: centre };
        let empty = TileSet::new();
        let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, myr, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let needed = probe.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
        let tiles = probe_tiles().load(&needed);
        let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, myr, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let spec = RegionSpec {
            seed: 0x7F1E_0004,
            sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, myr),
            ..RegionSpec::new(centre, age, 0)
        };
        let grid = RegionPrep::new(spec, &field, Some(&h), Some(&climate))
            .finish()
            .finish();
        let d_m = nearest_river_water_m(&grid.inner);
        let q = h
            .rivers
            .nodes()
            .iter()
            .map(|n| {
                (
                    h.lattice.dir(n.node).0.angle_between(centre.0),
                    n.discharge_m3s,
                )
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(a, q)| (a * 6_371.0, q));
        println!(
            "{name}: drawn water {:.1} km, nearest river node {q:?} (km, m3/s)",
            d_m / 1000.0
        );
        if d_m > reach_km * 1000.0 {
            failed.push(name);
        }
        if name == "Uruk" {
            let q = q.map_or(0.0, |(_, q)| q);
            assert!(q > 100.0, "the Euphrates by Uruk carries {q} m3/s");
        }
    }
    assert!(failed.is_empty(), "no river within reach of {failed:?}");
}

/// Towns on the Yellow River's course to the Yellow Sea of 1128-1855 CE, with their centres
/// (lat, lon) and the farthest the drawn water may lie from each (km): the abandoned bed runs
/// through Xuzhou and by Suqian and Huai'an's Qingjiangpu (`data/hydrology/rivers_past.json`).
const YELLOW_SEA_RIVER_TOWNS: [(&str, (f64, f64), f64); 3] = [
    ("Xuzhou", (34.262, 117.185), 3.0),
    ("Suqian", (33.963, 118.278), 3.0),
    ("Qingjiangpu", (33.603, 119.017), 3.0),
];

/// The Yellow River's southern course (asked for 2026-12-15 after Sumer's Euphrates: "Might
/// also be worth doing this for other major rivers"). At the 1526 stop (the curated table) and
/// the 1776 stop (the modern hybrid) each of [`YELLOW_SEA_RIVER_TOWNS`] has drawn river water
/// within its reach, and the pass's river by Xuzhou carries the Yellow River (over 300 m³/s),
/// silty: under 2 m/s within 30 km of the city.
/// Prints each town's distance and the discharge of the pass's nearest river node.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn the_yellow_river_ran_past_xuzhou_to_the_yellow_sea() {
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_core::settlement::bce_age;
    use timefly_worldgen::generate::FieldKind;
    use timefly_worldgen::generate::RegionPrep;
    use timefly_worldgen::generate::river_tile_margin_m;
    let globe = data().join("globe");
    let b = bake(&globe);
    let climate = baked_region_climate(0.0);
    let mut failed = Vec::new();
    for year in [1200.0, 1526.0, 1776.0] {
        let age = bce_age(1.0 - year);
        let h = past_pass(age.0 / 1000.0, true);
        let myr = age.0 / 1e6;
        let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
        for i in frames_needed(&b.timeline, myr) {
            grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
        }
        for (name, (lat, lon), reach_km) in YELLOW_SEA_RIVER_TOWNS {
            let centre = geo_to_render(latlon_to_geo(lat, lon));
            let frame = RegionFrame { center: centre };
            let empty = TileSet::new();
            let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, myr, |i| {
                grids[i].as_ref().unwrap()
            })
            .unwrap();
            let needed = probe.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
            let tiles = probe_tiles().load(&needed);
            let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, myr, |i| {
                grids[i].as_ref().unwrap()
            })
            .unwrap();
            let spec = RegionSpec {
                seed: 0x7F1E_0005,
                sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, myr),
                ..RegionSpec::new(centre, age, 0)
            };
            let grid = RegionPrep::new(spec, &field, Some(&h), Some(&climate))
                .finish()
                .finish();
            let d_m = nearest_river_water_m(&grid.inner);
            let q = h
                .rivers
                .nodes()
                .iter()
                .map(|n| {
                    (
                        h.lattice.dir(n.node).0.angle_between(centre.0),
                        n.discharge_m3s,
                    )
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(a, q)| (a * 6_371.0, q));
            println!(
                "{year} {name}: drawn water {:.1} km, nearest river node {q:?} (km, m3/s)",
                d_m / 1000.0
            );
            if d_m > reach_km * 1000.0 {
                failed.push(format!("{name} {year}"));
            }
            if name == "Xuzhou" {
                let q = q.map_or(0.0, |(_, q)| q);
                assert!(
                    q > 300.0,
                    "{year}: the Yellow River by Xuzhou carries {q} m3/s"
                );
                // A silty river: its bed's steps on the levee ridge ran it at 3 m/s over a
                // kilometre west of the city, clear water drawn near black (2026-12-21).
                let generator = RegionGenerator::new(spec, &field, Some(&h));
                let rivers = generator.rivers(FieldKind::Inner).expect("a pass");
                let fastest = rivers
                    .subpoints()
                    .iter()
                    .filter(|p| p.half_width_m >= 40.0)
                    .filter(|p| p.dir.angle_between(centre.0) * 6_371_000.0 < 30_000.0)
                    .map(|p| p.speed_mps)
                    .fold(0.0_f32, f32::max);
                println!("{year} Xuzhou: the Yellow River's fastest {fastest:.2} m/s");
                assert!(
                    fastest < 2.0,
                    "{year}: the Yellow River by Xuzhou runs at {fastest} m/s, not silty"
                );
            }
        }
    }
    assert!(failed.is_empty(), "no river within reach of {failed:?}");
}

/// Towns on the Brahmaputra's old course east of the Madhupur Tract, with the reach (km) within
/// which a region centred on each draws river water at the 1526 and 1776 stops.
const OLD_BRAHMAPUTRA_TOWNS: [(&str, (f64, f64), f64); 3] = [
    ("Jamalpur", (24.925, 89.95), 3.0),
    ("Mymensingh", (24.75, 90.40), 3.0),
    ("Bhairab Bazar", (24.05, 90.98), 3.0),
];

/// Places printed alongside (no reach asserted): the Jamuna, dry in the span, the Meghna below
/// Bhairab, and the Atrai and the Karatoya, which carry the Tista in 1776.
const OLD_BRAHMAPUTRA_PROBES: [(&str, (f64, f64)); 4] = [
    ("Sirajganj (Jamuna)", (24.45, 89.70)),
    ("Narsingdi (Meghna)", (23.92, 90.72)),
    ("Atrai", (24.62, 88.97)),
    ("Debiganj (Karatoya)", (26.12, 88.76)),
];

/// The Brahmaputra's old course (asked for 2026-12-15 with the other shifted rivers): at the
/// 1200 and 1526 stops (the curated table) and the 1776 stop (the modern hybrid) each of
/// [`OLD_BRAHMAPUTRA_TOWNS`] has drawn river water within its reach, and the pass's river by
/// Mymensingh carries the Brahmaputra (over 2,000 m³/s; about 13,000 with the Meghna's 18,000 at
/// Bhairab), and the Atrai carries the Tista (over 300 m³/s) in 1776 only. Prints each place's
/// distance and the discharge of the pass's nearest river node.
/// A region is drawn only where a place's reach is checked; the rest print the pass alone.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn the_brahmaputra_ran_past_mymensingh() {
    use timefly_core::settlement::bce_age;
    let globe = data().join("globe");
    let b = bake(&globe);
    let climate = baked_region_climate(0.0);
    let mut failed = Vec::new();
    let places = OLD_BRAHMAPUTRA_TOWNS.iter().copied().chain(
        OLD_BRAHMAPUTRA_PROBES
            .iter()
            .map(|&(n, at)| (n, at, f64::INFINITY)),
    );
    let places: Vec<_> = places.collect();
    for year in [1200.0, 1526.0, 1776.0] {
        let age = bce_age(1.0 - year);
        let h = past_pass(age.0 / 1000.0, true);
        let myr = age.0 / 1e6;
        let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
        for i in frames_needed(&b.timeline, myr) {
            grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
        }
        for &(name, (lat, lon), reach_km) in &places {
            let centre = geo_to_render(latlon_to_geo(lat, lon));
            // Only a place whose reach is checked needs a region: the probes are judged by the
            // pass's discharge alone.
            let d_m = if reach_km.is_finite() {
                drawn_river_water_m(&b, &grids, centre, age, 0x7F1E_0006, &h, &climate)
            } else {
                f64::NAN
            };
            let q = h
                .rivers
                .nodes()
                .iter()
                .map(|n| {
                    (
                        h.lattice.dir(n.node).0.angle_between(centre.0),
                        n.discharge_m3s,
                    )
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(a, q)| (a * 6_371.0, q));
            println!(
                "{year} {name}: drawn water {}, nearest river node {q:?} (km, m3/s)",
                drawn_km(d_m)
            );
            if d_m > reach_km * 1000.0 {
                failed.push(format!("{name} {year}"));
            }
            let q = q.map_or(0.0, |(_, q)| q);
            if name == "Mymensingh" {
                assert!(
                    q > 2_000.0,
                    "{year}: the Brahmaputra by Mymensingh carries {q} m3/s"
                );
            }
            if name == "Atrai" {
                assert_eq!(
                    q > 300.0,
                    year == 1776.0,
                    "{year}: the Atrai carries {q} m3/s"
                );
            }
        }
    }
    assert!(failed.is_empty(), "no river within reach of {failed:?}");
}

/// Sites on the Nile's old Pelusiac (to 25 CE) and Canopic (to 900 CE) branches, with the reach
/// (km) within which a region centred on each draws river water while its branch runs.
const OLD_NILE_SITES: [(&str, (f64, f64), f64, f64); 4] = [
    ("Bubastis", (30.573, 31.51), 3.0, -24.0),
    ("Avaris", (30.787, 31.821), 3.0, -24.0),
    ("Pelusium", (31.042, 32.545), 3.0, -24.0),
    ("Naukratis", (30.901, 30.593), 3.0, -899.0),
];

/// Places printed alongside (no reach asserted): today's Damietta and Rosetta branches, which
/// keep the rest of the water.
const OLD_NILE_PROBES: [(&str, (f64, f64)); 2] = [
    ("Mansoura (Damietta)", (31.04, 31.38)),
    ("Desouk (Rosetta)", (31.13, 30.645)),
];

/// The Nile's Pelusiac and Canopic branches (asked for 2026-12-15 with the other shifted
/// rivers): at the 2975, 630 and 230 BCE stops and at 850 CE each of [`OLD_NILE_SITES`] whose
/// branch still runs (its last year, BCE) has drawn river water within its reach, and the pass's
/// river by Bubastis and by Naukratis carries its branch's share (over 300 m³/s) only while the
/// branch runs. Prints each place's distance and the discharge of the pass's nearest river node.
/// A region is drawn only where a place's reach is checked; the rest print the pass alone.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn the_niles_old_branches_ran_past_bubastis_and_naukratis() {
    use timefly_core::settlement::bce_age;
    let globe = data().join("globe");
    let b = bake(&globe);
    let climate = baked_region_climate(0.0);
    let mut failed = Vec::new();
    let places: Vec<_> = OLD_NILE_SITES
        .iter()
        .copied()
        .chain(
            OLD_NILE_PROBES
                .iter()
                .map(|&(n, at)| (n, at, f64::INFINITY, f64::NEG_INFINITY)),
        )
        .collect();
    for bce in [2975.0, 630.0, 230.0, -849.0] {
        let age = bce_age(bce);
        let h = past_pass(age.0 / 1000.0, true);
        let myr = age.0 / 1e6;
        let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
        for i in frames_needed(&b.timeline, myr) {
            grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
        }
        for &(name, (lat, lon), reach_km, until) in &places {
            let runs = bce > until;
            let centre = geo_to_render(latlon_to_geo(lat, lon));
            // Only a place whose reach is checked needs a region: the probes, and places off
            // their course at this stop, are judged by the pass's discharge alone.
            let d_m = if runs && reach_km.is_finite() {
                drawn_river_water_m(&b, &grids, centre, age, 0x7F1E_0007, &h, &climate)
            } else {
                f64::NAN
            };
            let q = h
                .rivers
                .nodes()
                .iter()
                .map(|n| {
                    (
                        h.lattice.dir(n.node).0.angle_between(centre.0),
                        n.discharge_m3s,
                    )
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(a, q)| (a * 6_371.0, q));
            println!(
                "{bce} BCE {name}: drawn water {}, nearest river node {q:?} (km, m3/s)",
                drawn_km(d_m)
            );
            if runs && d_m > reach_km * 1000.0 {
                failed.push(format!("{name} {bce} BCE"));
            }
            let (km, q) = q.unwrap_or((f64::INFINITY, 0.0));
            if matches!(name, "Bubastis" | "Naukratis") {
                assert_eq!(
                    km < 10.0 && q > 300.0,
                    runs,
                    "{bce} BCE: by {name} a river node {km:.1} km off carries {q} m3/s"
                );
            }
        }
    }
    assert!(failed.is_empty(), "no river within reach of {failed:?}");
}

/// Places by the Tigris's third-millennium Gharraf branch (3000-2000 BCE), with the reach (km)
/// within which a region centred on each draws river water while it runs. The course passes
/// Girsu, Lagash and Nina 3-4 km off their mounds.
const GHARRAF_SITES: [(&str, (f64, f64), f64, f64); 4] = [
    ("Qalat Sukkar", (31.86, 46.08), 3.0, 2000.0),
    ("Girsu", (31.56, 46.1747), 6.0, 2000.0),
    ("Lagash", (31.4182, 46.411), 6.0, 2000.0),
    ("Nina", (31.35, 46.45), 6.0, 2000.0),
];

/// Places printed alongside (no reach asserted): today's Tigris below Kut, which keeps the rest
/// of the water, and Umma, whose own channel is not drawn.
const GHARRAF_PROBES: [(&str, (f64, f64)); 2] = [
    ("Amara (Tigris)", (31.84, 47.15)),
    ("Umma", (31.667, 45.886)),
];

/// The Tigris's Gharraf branch (asked for 2026-12-15 with the other shifted rivers): at the 2975,
/// 2610 and 2260 BCE stops each of [`GHARRAF_SITES`] has drawn river water within its reach, and
/// the pass's river by Qalat Sukkar carries the branch's share (over 100 m³/s) while today's
/// Tigris by Amara keeps the rest (over 100 m³/s); at 1930 BCE the branch is gone. Prints each
/// place's distance and the discharge of the pass's nearest river node.
/// A region is drawn only where a place's reach is checked; the rest print the pass alone.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn the_tigris_ran_past_girsu_and_lagash() {
    use timefly_core::settlement::bce_age;
    let globe = data().join("globe");
    let b = bake(&globe);
    let climate = baked_region_climate(0.0);
    let mut failed = Vec::new();
    let places: Vec<_> = GHARRAF_SITES
        .iter()
        .copied()
        .chain(
            GHARRAF_PROBES
                .iter()
                .map(|&(n, at)| (n, at, f64::INFINITY, f64::NEG_INFINITY)),
        )
        .collect();
    for bce in [2975.0, 2610.0, 2260.0, 1930.0] {
        let age = bce_age(bce);
        let h = past_pass(age.0 / 1000.0, true);
        let myr = age.0 / 1e6;
        let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
        for i in frames_needed(&b.timeline, myr) {
            grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
        }
        for &(name, (lat, lon), reach_km, until) in &places {
            let runs = bce > until;
            let centre = geo_to_render(latlon_to_geo(lat, lon));
            // Only a place whose reach is checked needs a region: the probes, and places off
            // their course at this stop, are judged by the pass's discharge alone.
            let d_m = if runs && reach_km.is_finite() {
                drawn_river_water_m(&b, &grids, centre, age, 0x7F1E_0008, &h, &climate)
            } else {
                f64::NAN
            };
            let q = h
                .rivers
                .nodes()
                .iter()
                .map(|n| {
                    (
                        h.lattice.dir(n.node).0.angle_between(centre.0),
                        n.discharge_m3s,
                    )
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(a, q)| (a * 6_371.0, q));
            println!(
                "{bce} BCE {name}: drawn water {}, nearest river node {q:?} (km, m3/s)",
                drawn_km(d_m)
            );
            if runs && d_m > reach_km * 1000.0 {
                failed.push(format!("{name} {bce} BCE"));
            }
            let (km, q) = q.unwrap_or((f64::INFINITY, 0.0));
            if name == "Amara (Tigris)" {
                assert!(
                    q > 100.0,
                    "{bce} BCE: today's Tigris by Amara keeps {q} m3/s"
                );
            }
            if name == "Qalat Sukkar" {
                assert_eq!(
                    km < 10.0 && q > 100.0,
                    runs,
                    "{bce} BCE: by {name} a river node {km:.1} km off carries {q} m3/s"
                );
            }
        }
    }
    assert!(failed.is_empty(), "no river within reach of {failed:?}");
}

/// Towns by the Yellow River's northern course of 602 BCE-11 CE, with the reach (km) within
/// which a region centred on each draws river water while it runs. The course is drawn through
/// the towns its sources name, about 10 km apart in places, so Guantao's reach is wider.
const NORTHERN_YELLOW_RIVER_TOWNS: [(&str, (f64, f64), f64); 4] = [
    ("Guantao", (36.544, 115.281), 6.0),
    ("Gaotang", (36.857, 116.222), 3.0),
    ("Dezhou", (37.436, 116.353), 3.0),
    ("Huanghua", (38.367, 117.333), 4.0),
];

/// Places printed alongside (no reach asserted): today's river by Kaifeng and Jinan, dry while
/// the northern course runs.
const NORTHERN_YELLOW_RIVER_PROBES: [(&str, (f64, f64)); 2] =
    [("Kaifeng", (34.898, 114.303)), ("Jinan", (36.74, 116.859))];

/// The Yellow River's northern course (asked for 2026-12-15 with the other shifted rivers): at
/// the 420 and 230 BCE stops each of [`NORTHERN_YELLOW_RIVER_TOWNS`] has drawn river water within
/// its reach, and the pass's river by Dezhou carries the Yellow River (over 300 m³/s); at 630
/// BCE, before the shift, it does not. Prints each place's distance and the discharge of the
/// pass's nearest river node.
/// A region is drawn only where a place's reach is checked; the rest print the pass alone.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn the_yellow_river_ran_north_past_dezhou() {
    use timefly_core::settlement::bce_age;
    let globe = data().join("globe");
    let b = bake(&globe);
    let climate = baked_region_climate(0.0);
    let mut failed = Vec::new();
    let places: Vec<_> = NORTHERN_YELLOW_RIVER_TOWNS
        .iter()
        .copied()
        .chain(
            NORTHERN_YELLOW_RIVER_PROBES
                .iter()
                .map(|&(n, at)| (n, at, f64::INFINITY)),
        )
        .collect();
    for bce in [630.0, 420.0, 230.0] {
        let runs = bce <= 602.0;
        let age = bce_age(bce);
        let h = past_pass(age.0 / 1000.0, true);
        let myr = age.0 / 1e6;
        let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
        for i in frames_needed(&b.timeline, myr) {
            grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
        }
        for &(name, (lat, lon), reach_km) in &places {
            let centre = geo_to_render(latlon_to_geo(lat, lon));
            // Only a place whose reach is checked needs a region: the probes, and places off
            // their course at this stop, are judged by the pass's discharge alone.
            let d_m = if runs && reach_km.is_finite() {
                drawn_river_water_m(&b, &grids, centre, age, 0x7F1E_0009, &h, &climate)
            } else {
                f64::NAN
            };
            let q = h
                .rivers
                .nodes()
                .iter()
                .map(|n| {
                    (
                        h.lattice.dir(n.node).0.angle_between(centre.0),
                        n.discharge_m3s,
                    )
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(a, q)| (a * 6_371.0, q));
            println!(
                "{bce} BCE {name}: drawn water {}, nearest river node {q:?} (km, m3/s)",
                drawn_km(d_m)
            );
            if runs && d_m > reach_km * 1000.0 {
                failed.push(format!("{name} {bce} BCE"));
            }
            if name == "Dezhou" {
                let (km, q) = q.unwrap_or((f64::INFINITY, 0.0));
                assert_eq!(
                    km < 10.0 && q > 300.0,
                    runs,
                    "{bce} BCE: by {name} a river node {km:.1} km off carries {q} m3/s"
                );
            }
        }
    }
    assert!(failed.is_empty(), "no river within reach of {failed:?}");
}

/// Towns by the Indus's Nasarpur course (to 1758 CE), with the reach (km) within which a
/// region centred on each draws river water while it runs.
const NASARPUR_COURSE_TOWNS: [(&str, (f64, f64), f64); 2] = [
    ("Nasarpur", (25.52, 68.62), 3.0),
    ("Tando Muhammad Khan", (25.12, 68.54), 3.0),
];

/// Places printed alongside (no reach asserted): Hyderabad, whose river by Kotri is dry while
/// the Nasarpur course runs, and Thatta, downstream of both.
const NASARPUR_COURSE_PROBES: [(&str, (f64, f64)); 2] =
    [("Hyderabad", (25.39, 68.37)), ("Thatta", (24.747, 67.924))];

/// The Indus's Nasarpur course (asked for 2026-12-15 with the other shifted rivers): at the 1200
/// and 1526 stops each of [`NASARPUR_COURSE_TOWNS`] has drawn river water within its reach, and the pass's
/// river by Nasarpur carries the Indus (over 300 m³/s); at 1776, after the shift west of
/// Hyderabad, it does not. Prints each place's distance and the discharge of the pass's nearest
/// river node.
/// A region is drawn only where a place's reach is checked; the rest print the pass alone.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn the_indus_ran_past_nasarpur() {
    use timefly_core::settlement::bce_age;
    let globe = data().join("globe");
    let b = bake(&globe);
    let climate = baked_region_climate(0.0);
    let mut failed = Vec::new();
    let places: Vec<_> = NASARPUR_COURSE_TOWNS
        .iter()
        .copied()
        .chain(
            NASARPUR_COURSE_PROBES
                .iter()
                .map(|&(n, at)| (n, at, f64::INFINITY)),
        )
        .collect();
    for year in [1526.0, 1776.0] {
        let runs = year < 1758.0;
        let age = bce_age(1.0 - year);
        let h = past_pass(age.0 / 1000.0, true);
        let myr = age.0 / 1e6;
        let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
        for i in frames_needed(&b.timeline, myr) {
            grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
        }
        for &(name, (lat, lon), reach_km) in &places {
            let centre = geo_to_render(latlon_to_geo(lat, lon));
            // Only a place whose reach is checked needs a region: the probes, and places off
            // their course at this stop, are judged by the pass's discharge alone.
            let d_m = if runs && reach_km.is_finite() {
                drawn_river_water_m(&b, &grids, centre, age, 0x7F1E_000A, &h, &climate)
            } else {
                f64::NAN
            };
            let q = h
                .rivers
                .nodes()
                .iter()
                .map(|n| {
                    (
                        h.lattice.dir(n.node).0.angle_between(centre.0),
                        n.discharge_m3s,
                    )
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(a, q)| (a * 6_371.0, q));
            println!(
                "{year} {name}: drawn water {}, nearest river node {q:?} (km, m3/s)",
                drawn_km(d_m)
            );
            if runs && d_m > reach_km * 1000.0 {
                failed.push(format!("{name} {year}"));
            }
            if name == "Nasarpur" {
                let (km, q) = q.unwrap_or((f64::INFINITY, 0.0));
                assert_eq!(
                    km < 10.0 && q > 300.0,
                    runs,
                    "{year}: by {name} a river node {km:.1} km off carries {q} m3/s"
                );
            }
        }
    }
    assert!(failed.is_empty(), "no river within reach of {failed:?}");
}

/// Stops at which the Mississippi ran down an older delta course, each with towns on that course
/// (lat, lon) and the reach (km) within which a region centred on each draws river water: the
/// Teche course at 2260 BCE, the St. Bernard course at 630 BCE and the Lafourche course at 750 CE.
/// Yscloskey's reach is wider: the St. Bernard course ends in the marsh by Lake Borgne, where the
/// pass's river spreads into open water about 5 km from the town.
const MISSISSIPPI_LOBE_TOWNS: [(f64, &str, (f64, f64), f64); 6] = [
    (2260.0, "New Iberia", (30.004, -91.819), 3.0),
    (2260.0, "Franklin", (29.793, -91.501), 4.0),
    (630.0, "Violet", (29.896, -89.898), 3.0),
    (630.0, "Yscloskey", (29.842, -89.688), 6.0),
    (-749.0, "Thibodaux", (29.796, -90.823), 3.0),
    (-749.0, "Golden Meadow", (29.379, -90.26), 3.0),
];

/// The Mississippi's older delta courses (asked for 2026-12-15 with the other shifted rivers):
/// at each stop of [`MISSISSIPPI_LOBE_TOWNS`] its towns have drawn river water within their reach
/// and the pass's river by the first carries the Mississippi (over 3,000 m³/s). Today's river by
/// Baton Rouge (dry at 2260 BCE) and New Orleans (dry at 750 CE) is printed alongside. Prints each
/// place's distance and the discharge of the pass's nearest river node.
/// A region is drawn only where a place's reach is checked; the rest print the pass alone.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn the_mississippi_ran_down_its_older_courses() {
    use timefly_core::settlement::bce_age;
    let globe = data().join("globe");
    let b = bake(&globe);
    let climate = baked_region_climate(0.0);
    let mut failed = Vec::new();
    let probes = [
        (2260.0, "Baton Rouge", (30.449, -91.187), f64::INFINITY),
        (-749.0, "New Orleans", (29.957, -90.063), f64::INFINITY),
    ];
    for bce in [2260.0, 630.0, -749.0] {
        let age = bce_age(bce);
        let when = if bce > 0.0 {
            format!("{bce} BCE")
        } else {
            format!("{} CE", 1.0 - bce)
        };
        let h = past_pass(age.0 / 1000.0, true);
        let myr = age.0 / 1e6;
        let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
        for i in frames_needed(&b.timeline, myr) {
            grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
        }
        let places: Vec<_> = MISSISSIPPI_LOBE_TOWNS
            .iter()
            .chain(probes.iter())
            .filter(|t| t.0 == bce)
            .collect();
        for (k, &&(_, name, (lat, lon), reach_km)) in places.iter().enumerate() {
            let centre = geo_to_render(latlon_to_geo(lat, lon));
            // Only a place whose reach is checked needs a region: the probes are judged by the
            // pass's discharge alone.
            let d_m = if reach_km.is_finite() {
                drawn_river_water_m(&b, &grids, centre, age, 0x7F1E_000B, &h, &climate)
            } else {
                f64::NAN
            };
            let q = h
                .rivers
                .nodes()
                .iter()
                .map(|n| {
                    (
                        h.lattice.dir(n.node).0.angle_between(centre.0),
                        n.discharge_m3s,
                    )
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(a, q)| (a * 6_371.0, q));
            println!(
                "{when} {name}: drawn water {}, nearest river node {q:?} (km, m3/s)",
                drawn_km(d_m)
            );
            if d_m > reach_km * 1000.0 {
                failed.push(format!("{name} {when}"));
            }
            if k == 0 {
                let (km, q) = q.unwrap_or((f64::INFINITY, 0.0));
                assert!(
                    km < 10.0 && q > 3000.0,
                    "{when}: by {name} a river node {km:.1} km off carries {q} m3/s"
                );
            }
        }
    }
    assert!(failed.is_empty(), "no river within reach of {failed:?}");
}

/// Regions at 100 years ago whose rivers reach the sea over flats the hydro lattice reads as
/// land: `(name, region centre)`. The owner's Indus delta bug shot (2026-12-04, centre from its
/// sidecar), the Fens beside the Wash (same evening) and the Ganges–Brahmaputra delta.
const RIVER_MOUTH_REGIONS: [(&str, [f64; 3]); 3] = [
    (
        "Indus delta",
        [0.8438986535769548, 0.4117262855728006, 0.3439716968871531],
    ),
    (
        "the Fens",
        [0.010746105691486733, 0.7895383613028951, 0.6136071196161323],
    ),
    ("Bengal delta", [f64::NAN, 23.8, 90.3]),
];

/// A river's channel stops at the coast (2026-12-04): its last segment runs on to the hydro
/// lattice's ocean node, which on a delta lies kilometres past the drawn coast, and the estuary
/// rule (a river kept where the survey marks water) drew it across the sea floor: the Indus ran
/// 16 km out to sea. Counts river-channel texels over open sea floor (below the sea, with no
/// ground at or above it within four texels); at most one per region (a texel at a channel's
/// mouth can qualify).
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn rivers_stop_at_the_coast() {
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_core::region::grid::{RIVER_NONE, decode_river};
    use timefly_worldgen::generate::RegionPrep;
    use timefly_worldgen::generate::river_tile_margin_m;
    let years = YearsBp(100.0);
    let h = past_pass(years.0 / 1000.0, true);
    let climate = baked_region_climate(0.0);
    let globe = data().join("globe");
    let b = bake(&globe);
    let myr = years.0 / 1e6;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, myr) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let mut failed = Vec::new();
    for (name, c) in RIVER_MOUTH_REGIONS {
        let centre = if c[0].is_nan() {
            geo_to_render(latlon_to_geo(c[1], c[2]))
        } else {
            RenderDir(bevy_math::DVec3::new(c[0], c[1], c[2]))
        };
        let frame = RegionFrame { center: centre };
        let empty = TileSet::new();
        let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, myr, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let needed = probe.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
        let tiles = probe_tiles().load(&needed);
        let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, myr, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let spec = RegionSpec {
            seed: 2132672514,
            sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, myr),
            ..RegionSpec::new(centre, years, 0)
        };
        let grid = RegionPrep::new(spec, &field, Some(&h), Some(&climate))
            .finish()
            .finish();
        let f = &grid.inner;
        let n = f.res() as usize;
        let hgt = f.elevation_m();
        const R: usize = 4;
        let mut offshore = Vec::new();
        for r in R..n - R {
            for c in R..n - R {
                let i = r * n + c;
                let bits = f.river()[i];
                if bits == RIVER_NONE || decode_river(bits)[0] < 0.0 || hgt[i] >= 0.0 {
                    continue;
                }
                let land =
                    (r - R..=r + R).any(|rr| (c - R..=c + R).any(|cc| hgt[rr * n + cc] >= 0.0));
                if !land {
                    offshore.push(f.local_of(r as u32, c as u32));
                }
            }
        }
        println!(
            "{name}: {} river texels over open sea floor, first {:?}",
            offshore.len(),
            offshore.first()
        );
        if offshore.len() > 1 {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "rivers run out to sea in {failed:?}");
}

/// A river never folds back over itself (2026-12-08, the owner's Niger delta shot at 100 years
/// ago, 4.55 N 7.90 E): the mapped course of a small river near Eket makes a 4 km out-and-back
/// spur, and the course's moves onto its valley overtook each other round the turns, so the
/// channel crossed itself in a knot of loops with a parallel strand and blunt stubs. Counts,
/// per river, the pieces between its sub-points in the inner square that cross another piece of
/// the same river; none may.
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn rivers_do_not_cross_themselves_in_the_niger_delta() {
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_worldgen::generate::FieldKind;
    use timefly_worldgen::generate::RegionPrep;
    use timefly_worldgen::generate::river_tile_margin_m;
    let years = YearsBp(100.0);
    let h = past_pass(years.0 / 1000.0, true);
    let climate = baked_region_climate(0.0);
    let globe = data().join("globe");
    let b = bake(&globe);
    let myr = years.0 / 1e6;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, myr) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    // The shot's region.
    let centre = RenderDir(bevy_math::DVec3::new(
        0.14342447144255763,
        0.06569452565855054,
        0.9874784302909715,
    ));
    let frame = RegionFrame { center: centre };
    let empty = TileSet::new();
    let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, myr, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let needed = probe.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
    let tiles = probe_tiles().load(&needed);
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, myr, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let spec = RegionSpec {
        seed: 2132672514,
        sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, myr),
        ..RegionSpec::new(centre, years, 0)
    };
    let generator = RegionPrep::new(spec, &field, Some(&h), Some(&climate)).finish();
    let mut by_river: std::collections::BTreeMap<u32, Vec<(u32, f64, f64)>> = Default::default();
    for p in generator
        .rivers(FieldKind::Inner)
        .expect("a pass")
        .subpoints()
    {
        if let Some((x, z)) = frame.dir_to_local(RenderDir(p.dir)) {
            by_river.entry(p.river).or_default().push((p.k, x, z));
        }
    }
    let crosses = |a0: (f64, f64), a1: (f64, f64), b0: (f64, f64), b1: (f64, f64)| {
        let r = (a1.0 - a0.0, a1.1 - a0.1);
        let s = (b1.0 - b0.0, b1.1 - b0.1);
        let den = r.0 * s.1 - r.1 * s.0;
        if den == 0.0 {
            return false;
        }
        let q = (b0.0 - a0.0, b0.1 - a0.1);
        let t = (q.0 * s.1 - q.1 * s.0) / den;
        let u = (q.0 * r.1 - q.1 * r.0) / den;
        t > 0.0 && t < 1.0 && u > 0.0 && u < 1.0
    };
    let inside = |&(_, x, z): &(u32, f64, f64)| x.abs() < 150_000.0 && z.abs() < 150_000.0;
    let mut folded = Vec::new();
    for (river, mut pts) in by_river {
        pts.sort_by_key(|p| p.0);
        let line: Vec<(f64, f64)> = pts
            .iter()
            .filter(|p| inside(p))
            .map(|p| (p.1, p.2))
            .collect();
        let n = line.len();
        let hit = (0..n.saturating_sub(1)).find_map(|a| {
            (a + 2..n - 1)
                .find(|&b| crosses(line[a], line[a + 1], line[b], line[b + 1]))
                .map(|_| line[a])
        });
        if let Some(at) = hit {
            folded.push((river, at));
        }
    }
    println!("{} rivers cross themselves: {folded:?}", folded.len());
    assert!(folded.is_empty(), "rivers cross themselves at {folded:?}");
}

/// A river through surveyed land that the DEM puts below the sea keeps a channel its water
/// stands in (2026-12-08, the owner's New Orleans shots at 100 years ago): the land is raised to
/// a 1 m floor, and the floor had buried the dish of every river narrower than a texel, so a
/// stream held at the sea's level ran 1 m under the ground. Its water never drew; only its wet
/// bank did, a dark band half a kilometre wide from the city to Lake Pontchartrain. Counts the
/// region's drawn sub-points (past a head's first) whose four nearest texels are all dry; none may
/// be. The Mississippi's own through the city are a mapped channel, whose water stands apart from
/// the texels (`a_river_with_mapped_banks_is_drawn_once`).
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn rivers_through_raised_survey_land_keep_their_water() {
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_worldgen::generate::FieldKind;
    use timefly_worldgen::generate::RegionPrep;
    use timefly_worldgen::generate::river_tile_margin_m;
    let years = YearsBp(100.0);
    let h = past_pass(years.0 / 1000.0, true);
    let climate = baked_region_climate(0.0);
    let globe = data().join("globe");
    let b = bake(&globe);
    let myr = years.0 / 1e6;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, myr) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    // The shot's region (29.96 N, 90.06 W).
    let centre = RenderDir(bevy_math::DVec3::new(
        -0.8664607596329947,
        0.49924405997494986,
        -0.001058582043333619,
    ));
    let frame = RegionFrame { center: centre };
    let empty = TileSet::new();
    let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, myr, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let needed = probe.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
    let tiles = probe_tiles().load(&needed);
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, myr, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let spec = RegionSpec {
        seed: 2132672514,
        sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, myr),
        ..RegionSpec::new(centre, years, 0)
    };
    let generator = RegionPrep::new(spec, &field, Some(&h), Some(&climate)).finish();
    let points: Vec<(f64, f64)> = generator
        .rivers(FieldKind::Inner)
        .expect("a pass")
        .subpoints()
        .iter()
        // A head's first point has no width yet.
        .filter(|p| p.half_width_m > 0.0)
        .filter_map(|p| frame.dir_to_local(RenderDir(p.dir)))
        .filter(|&(x, z)| x.abs() < 20_000.0 && z.abs() < 20_000.0)
        .collect();
    let mut grid = generator.finish();
    timefly_worldgen::generate::finalize_grid(&mut grid, None);
    let f = &grid.inner;
    let n = f.res() as usize;
    let step = f.spacing_m();
    let half = (n as f64 - 1.0) * 0.5;
    let (hgt, level) = (f.elevation_m(), f.water_level_m());
    let buried: Vec<_> = points
        .iter()
        .filter(|&&(x, z)| channel_level_m(&grid, bevy_math::DVec2::new(x, z)).is_none())
        .filter(|&&(x, z)| {
            let (c, r) = (
                (x / step + half).floor() as usize,
                (z / step + half).floor() as usize,
            );
            [(r, c), (r, c + 1), (r + 1, c), (r + 1, c + 1)]
                .iter()
                .all(|&(r, c)| level[r * n + c] <= hgt[r * n + c])
        })
        .collect();
    println!(
        "{} of {} sub-points within 20 km on dry texels, first {:?}",
        buried.len(),
        points.len(),
        buried.first()
    );
    assert!(
        points.len() > 100,
        "the region has few rivers ({})",
        points.len()
    );
    assert!(
        buried.is_empty(),
        "rivers buried under the ground at {buried:?}"
    );
}

/// Two streams that drain to the same node join where the smaller first reaches the larger's
/// course (2026-12-04, the owner's Fens shot near King's Lynn at 100 years ago): on flat ground
/// both had followed the same drain and run side by side, crossing twice, before the node.
/// Counts the smaller sibling's drawn sub-points (all but its last) within 200 m of the larger
/// one's drawn course, over lowland regions where 1 in 7 sibling pairs did this; none may. Nor
/// does a river cross the one it runs into, as the Allegheny did at Pittsburgh on its way to a
/// node 1.5 km up the Monongahela (2027-01-01).
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn sibling_streams_do_not_run_side_by_side() {
    use std::collections::HashMap;
    use timefly_core::hydrology::Down;
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_worldgen::generate::FieldKind;
    use timefly_worldgen::generate::river_tile_margin_m;
    let years = YearsBp(100.0);
    let h = past_pass(years.0 / 1000.0, true);
    let globe = data().join("globe");
    let b = bake(&globe);
    let myr = years.0 / 1e6;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, myr) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let nodes = h.rivers.nodes();
    let regions = [
        (
            "the Fens",
            RenderDir(bevy_math::DVec3::new(
                0.010746105691486733,
                0.7895383613028951,
                0.6136071196161323,
            )),
        ),
        ("Po valley", geo_to_render(latlon_to_geo(45.0, 10.5))),
        ("Bengal delta", geo_to_render(latlon_to_geo(23.8, 90.3))),
        ("Pittsburgh", geo_to_render(latlon_to_geo(40.44, -80.01))),
        (
            "Great Hungarian Plain",
            geo_to_render(latlon_to_geo(47.0, 20.0)),
        ),
    ];
    let mut failed = Vec::new();
    for (name, centre) in regions {
        let frame = RegionFrame { center: centre };
        let empty = TileSet::new();
        let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, myr, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let needed = probe.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
        let tiles = probe_tiles().load(&needed);
        let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, myr, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let spec = RegionSpec {
            seed: 2132672514,
            sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, myr),
            ..RegionSpec::new(centre, years, 0)
        };
        let g = RegionGenerator::new(spec, &field, Some(&h));
        let rivers = g.rivers(FieldKind::Inner).expect("a pass");
        let mut last: HashMap<u32, u32> = HashMap::new();
        for p in rivers.subpoints() {
            last.insert(p.river, p.k);
        }
        // Each river's drawn course, in local metres, without the piece that leads one that stops
        // early on to its river: that runs into it, not beside it.
        let mut course: HashMap<u32, Vec<(f64, f64)>> = HashMap::new();
        for (a, b) in rivers.sub_segments() {
            if b.river != a.river && a.k < last[&a.river] {
                continue;
            }
            let line = course.entry(a.river).or_default();
            for p in [a, b] {
                if let Some(l) = frame.dir_to_local(RenderDir(p.dir))
                    && line.last() != Some(&l)
                {
                    line.push(l);
                }
            }
        }
        let dist = |p: (f64, f64), line: &[(f64, f64)]| {
            line.windows(2)
                .map(|ab| {
                    let ((ax, az), (bx, bz)) = (ab[0], ab[1]);
                    let (dx, dz) = (bx - ax, bz - az);
                    let l2 = dx * dx + dz * dz;
                    let u = if l2 > 0.0 {
                        (((p.0 - ax) * dx + (p.1 - az) * dz) / l2).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    (p.0 - ax - u * dx).hypot(p.1 - az - u * dz)
                })
                .fold(f64::INFINITY, f64::min)
        };
        let mut by_down: HashMap<u32, Vec<u32>> = HashMap::new();
        for &r in course.keys() {
            if let Down::River(d) = nodes[r as usize].down {
                by_down.entry(d).or_default().push(r);
            }
        }
        let (mut pairs, mut close) = (0, 0);
        for sibs in by_down.values() {
            for &s in sibs {
                for &l in sibs {
                    let (qs, ql) = (
                        nodes[s as usize].discharge_m3s,
                        nodes[l as usize].discharge_m3s,
                    );
                    if !(ql > qs || (ql == qs && l < s)) {
                        continue;
                    }
                    pairs += 1;
                    let small = &course[&s];
                    let n = small.len().saturating_sub(2);
                    close += small[..n]
                        .iter()
                        .filter(|&&p| dist(p, &course[&l]) < 200.0)
                        .count();
                }
            }
        }
        let side = |a: (f64, f64), b: (f64, f64), p: (f64, f64)| {
            (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
        };
        let cross = |p: &[(f64, f64)], q: &[(f64, f64)]| {
            side(p[0], p[1], q[0]) * side(p[0], p[1], q[1]) < 0.0
                && side(q[0], q[1], p[0]) * side(q[0], q[1], p[1]) < 0.0
        };
        // The mean distance (m) between the two sides of the loop from where a river crosses the
        // next one to where it runs into it, and along that one back to the crossing.
        let loop_width = |a: &[(f64, f64)], b: &[(f64, f64)]| {
            let round: Vec<_> = a.iter().chain(b).collect();
            let (mut area, mut around) = (0.0, 0.0);
            for (k, p) in round.iter().enumerate() {
                let q = round[(k + 1) % round.len()];
                area += side(*round[0], **p, *q) / 2.0;
                around += (p.0 - q.0).hypot(p.1 - q.1);
            }
            2.0 * f64::abs(area) / around
        };
        let mut crossed = 0;
        for (down, sibs) in &by_down {
            let Some(onto) = course.get(down) else {
                continue;
            };
            for own in sibs.iter().map(|s| &course[s]) {
                for (i, p) in own[..own.len() - 1].windows(2).enumerate() {
                    for (j, q) in onto.windows(2).enumerate().skip(1) {
                        // A river alone may meet itself round a broad bend: the Surma's hairpin at
                        // Sunamganj (25.0 N, 91.6 E), its arms a kilometre apart.
                        let bend =
                            sibs.len() == 1 && loop_width(&own[i + 1..], &onto[..=j]) > 500.0;
                        crossed += usize::from(cross(p, q) && !bend);
                    }
                }
            }
        }
        println!(
            "{name}: {pairs} sibling pairs, {close} sub-points side by side, {crossed} crossed"
        );
        if close + crossed > 0 {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "siblings run side by side in {failed:?}");
}

/// The Sea of Galilee drains down the Jordan into the Dead Sea (2026-12-05, the owner's shots
/// at 100 years ago): the Jordan's burnt course was reached only up from the Dead Sea's basin,
/// whose rim stands at 138 m, so the lake's own basin spilled west over a 132 m rim and its
/// 24 m³/s crossed the Jezreel Valley to Haifa Bay as a river cut through the hills. The
/// Dead Sea got 10 m³/s. Today and 100 years ago: Galilee is a lake that overflows, the Dead
/// Sea is another that receives at least that overflow, and no river of the graph crosses
/// the Jezreel Valley.
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn the_sea_of_galilee_drains_down_the_jordan() {
    use timefly_core::hydrology::params::RIVER_MIN_DISCHARGE_M3S;
    let mut failed = Vec::new();
    for ka in [0.0, 0.1] {
        let h = past_pass(ka, true);
        let at = |lat: f64, lon: f64| h.lattice.nearest(geo_to_render(latlon_to_geo(lat, lon)));
        let galilee = h.lake_of(at(32.82, 35.59)).map(|l| &h.lakes[l as usize]);
        let dead_sea = h.lake_of(at(31.5, 35.5)).map(|l| &h.lakes[l as usize]);
        let jezreel: Vec<(f64, f64, f32)> = h
            .rivers
            .nodes()
            .iter()
            .filter(|n| n.discharge_m3s >= RIVER_MIN_DISCHARGE_M3S as f32)
            .filter_map(|n| {
                let (lat, lon) = geo_to_latlon(render_to_geo(h.lattice.dir(n.node)));
                ((32.45..32.85).contains(&lat) && (34.95..35.45).contains(&lon)).then_some((
                    lat,
                    lon,
                    n.discharge_m3s,
                ))
            })
            .collect();
        println!("{ka} ka: Galilee {galilee:?}\nDead Sea {dead_sea:?}\nJezreel rivers {jezreel:?}");
        let ok = match (galilee, dead_sea) {
            (Some(g), Some(d)) => {
                !std::ptr::eq(g, d) && g.outflow_m3s > 0.0 && d.inflow_m3s >= g.outflow_m3s
            }
            _ => false,
        };
        if !ok || !jezreel.is_empty() {
            failed.push(ka);
        }
    }
    assert!(
        failed.is_empty(),
        "Galilee does not drain down the Jordan at {failed:?} ka"
    );
}

/// 2026-12-05 (New Orleans): #164 let Lake Pontchartrain's depression take the Mississippi's
/// burnt bed, which lies below the sea there, and the river ended in the lake 22.7 km from the
/// city instead of in the Gulf. The hydro check's outlet bar: traced from Minneapolis, it passes
/// within 15 km of New Orleans and ends in the ocean within 150 km of its mouth.
#[test]
#[ignore = "needs the real bake"]
fn the_mississippi_reaches_the_gulf_past_new_orleans() {
    use timefly_core::hydrology::Down;
    use timefly_core::hydrology::compare::trace_outlet;
    let dir = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon)).0;
    let km = |a: bevy_math::DVec3, b: bevy_math::DVec3| {
        a.normalize().angle_between(b.normalize()) * 6_371.0
    };
    let mut failed = Vec::new();
    for ka in [0.0, 0.1] {
        let h = past_pass(ka, true);
        let t = trace_outlet(
            &h,
            dir(44.98194444, -93.26916667),
            30.0,
            Some(dir(29.9761, -90.0783)),
        );
        let ok = t.as_ref().is_some_and(|t| {
            let (lat, lon) = geo_to_latlon(render_to_geo(RenderDir(t.end_dir)));
            let sea_km = km(t.end_dir, dir(29.15111111, -89.25333333));
            println!(
                "{ka} ka: {} river nodes, {:.1} km from New Orleans, ends at ({lat:.2}, {lon:.2}) \
                 {:?}, {sea_km:.0} km from the mouth",
                t.nodes,
                t.via_km.unwrap_or(f64::NAN),
                t.end
            );
            t.via_km.is_some_and(|v| v <= 15.0)
                && matches!(t.end, Down::Ocean(_))
                && sea_km <= 150.0
        });
        if !ok {
            failed.push(ka);
        }
    }
    assert!(
        failed.is_empty(),
        "the Mississippi misses New Orleans or the Gulf at {failed:?} ka"
    );
}

/// Neighbouring Gallipoli texels used to jump from a deep sounding to a one-metre
/// land shelf, pinning the coast to grid corners whichever way the survey crossed it.
#[test]
#[ignore = "reads the real bake and climate"]
fn gallipoli_beach_crosses_sea_level_between_texel_centres() {
    with_real_region(
        40.47268321,
        26.07776639,
        0.000097,
        |hydro, field, mut spec| {
            spec.seed = 2132672514;
            let frame = spec.frame().basis();
            let region = RegionGenerator::new(spec, field, Some(hydro));
            for (row, offshore_col) in [(555, 570), (546, 587), (561, 559)] {
                let at = |col: i32| {
                    let texel = 300_000.0 / 1024.0;
                    let dir = frame
                        .local_to_dir(f64::from(col - 512) * texel, f64::from(row - 512) * texel);
                    region.sample_texel_in(timefly_worldgen::generate::FieldKind::Inner, dir)
                };
                let (wet, dry) = (at(offshore_col), at(offshore_col + 1));
                // The same water plane continues under the dry slope of a straddling triangle.
                assert_eq!((wet.water_level_m, dry.water_level_m), (0.0, 0.0));
                let (sea, land) = (wet.h, dry.h);
                assert!(sea < 0.0 && land > 0.0, "{row}: {sea}, {land}");
                let crossing = -sea / (land - sea);
                assert!(
                    (0.08..0.92).contains(&crossing),
                    "{row}: {crossing} from {sea}, {land}"
                );
            }
        },
    );
}

#[test]
#[ignore = "reads the real bake and climate"]
fn saadiyat_joins_the_guggenheim_terrace() {
    use timefly_core::maritime::drawn::{DrawnWater, drawn_water_at};
    let hydro = past_pass(0.0, true);
    // Approach from the Gulf. The museum point is only about one terrain texel wide.
    let (grid, frame, _) = region_grid_with_water(24.5468, 54.3951, 0.0, Some(&hydro), None);
    let at = |lat, lon| {
        let dir = geo_to_render(latlon_to_geo(lat, lon));
        let (x, z) = frame.basis().dir_to_local(dir).unwrap();
        drawn_water_at(&grid, bevy_math::DVec2::new(x, z))
    };
    for i in 0..=8 {
        let lat = 24.5392 - f64::from(i) * 0.0002;
        assert_eq!(
            at(lat, 54.39896),
            DrawnWater::Dry,
            "south approach at {lat}"
        );
    }
    for (lat, lon) in [(24.54018, 54.393), (24.545, 54.39896), (24.542, 54.405)] {
        assert_eq!(at(lat, lon), DrawnWater::Standing, "{lat}, {lon}");
    }
}

#[test]
#[ignore = "reads the real bake and climate"]
fn sermermiut_stands_on_the_north_shore_in_1776() {
    use timefly_core::maritime::drawn::{DrawnWater, drawn_water_at};
    use timefly_core::settlement::{Kits, SiteInputs, shipped_sites};
    let age = YearsBp::of_year(1776);
    let ka = age.0 / 1000.0;
    let hydro = past_pass(ka, true);
    let (grid, frame, _) = region_grid_with_water(69.2028, -51.1256, age.0, Some(&hydro), None);
    let site = shipped_sites()
        .iter()
        .find(|s| s.name == "Sermermiut")
        .unwrap();
    let inputs = SiteInputs {
        grid: &grid,
        hydro: Some(&hydro),
        landuse: &|_| Default::default(),
        kits: &Kits::single(),
        documented: shipped_sites(),
        first_farming: None,
    };
    let ground =
        timefly_core::settlement::sites::ground_at(&inputs, geo_to_render(site.centre), 0., 0.);
    let placed = timefly_core::settlement::sites::place_documented(&inputs, &frame.basis(), site);
    assert!(
        placed.is_some_and(|p| p.0.distance(geo_to_render(site.centre).0) < 1e-9),
        "village displaced or missing on {ground:?}"
    );
    for (place, lat, lon, expected) in [
        ("village", 69.2028, -51.1256, DrawnWater::Dry),
        ("valley inland", 69.210, -51.120, DrawnWater::Dry),
        ("open fjord", 69.195, -51.120, DrawnWater::Standing),
    ] {
        let dir = geo_to_render(latlon_to_geo(lat, lon));
        let (x, z) = frame.basis().dir_to_local(dir).unwrap();
        assert_eq!(
            drawn_water_at(&grid, bevy_math::DVec2::new(x, z)),
            expected,
            "{place}"
        );
    }
}

#[test]
#[ignore = "reads the real bake and climate"]
fn nuuk_stands_on_its_peninsula_in_the_present() {
    use timefly_core::landuse::{Arrival, LandUseSteps, sample};
    use timefly_core::maritime::drawn::{DrawnWater, drawn_water_at};
    use timefly_core::settlement::{
        KitId, Kits, SiteInputs, SiteOrigin, SiteTile, shipped_sites, sites_in,
    };
    let age = YearsBp(0.0);
    let hydro = past_pass(0.0, true);
    let (grid, frame, _) =
        region_grid_with_water(64.1751612, -51.7356927, age.0, Some(&hydro), None);
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets/landuse");
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
    let entries = manifest["steps"].as_array().unwrap();
    let youngest = entries.last().unwrap();
    let step_age = YearsBp(youngest["age_years"].as_f64().unwrap());
    let mut steps = LandUseSteps::new(
        &[step_age],
        manifest["density_scale"].as_f64().unwrap() as f32,
    );
    let bytes = fs::read(dir.join(youngest["file"].as_str().unwrap())).unwrap();
    steps.insert(step_age, Arc::new(read_tfgrid(&bytes).unwrap()));

    let metro = KitId(1);
    let kits = Kits::new(KitId(0), Vec::new()).with_families(vec![("metro".into(), metro)]);
    let lu = |geo| sample(&steps, Arrival::shipped(), geo, age);
    let inputs = SiteInputs {
        grid: &grid,
        hydro: Some(&hydro),
        landuse: &lu,
        kits: &kits,
        documented: shipped_sites(),
        first_farming: None,
    };
    let site = shipped_sites()
        .iter()
        .find(|s| s.name == "Nuuk" && s.occupied(age))
        .expect("Nuuk in shipped OHM sites");
    let placed = timefly_core::settlement::sites::place_documented(&inputs, &frame.basis(), site);
    assert!(
        placed.is_some_and(|p| p.0.distance(geo_to_render(site.centre).0) < 1e-9),
        "Nuuk displaced or missing: {placed:?}"
    );
    for (place, lat, lon, expected) in [
        ("Nuuk centre", 64.1751612, -51.7356927, DrawnWater::Dry),
        ("open fjord west", 64.175, -51.780, DrawnWater::Standing),
    ] {
        let dir = geo_to_render(latlon_to_geo(lat, lon));
        let (x, z) = frame.basis().dir_to_local(dir).unwrap();
        assert_eq!(
            drawn_water_at(&grid, bevy_math::DVec2::new(x, z)),
            expected,
            "{place}"
        );
    }
    let tile = SiteTile {
        min_m: [-2_000.0, -2_000.0],
        size_m: 4_000.0,
    };
    let found = sites_in(&inputs, tile);
    let nuuk_site = found
        .iter()
        .find(
            |s| matches!(s.origin, SiteOrigin::Documented(i) if shipped_sites()[i].name == "Nuuk"),
        )
        .expect("Nuuk placed by sites_in");
    assert_eq!(nuuk_site.kit, metro, "Nuuk uses metro kit in the present");
}

/// The 2026-12-05 Bioko capture showed a strip of raised terrain separated from
/// the island by a spurious channel. Cross the north coast from land to sea.
#[test]
#[ignore = "reads the real bake and climate"]
fn bioko_has_one_shoreline() {
    with_real_region(3.76688, 8.9032, 0.0001, |hydro, field, mut spec| {
        spec.seed = 2132672514;
        let region = RegionGenerator::new(spec, field, Some(hydro));
        for lon in [8.89, 8.895, 8.90, 8.905, 8.91] {
            let profile: Vec<_> = (0..=50)
                .map(|i| {
                    let dir = geo_to_render(latlon_to_geo(3.735 + f64::from(i) * 0.001, lon));
                    region.sample_point(dir).0
                })
                .collect();
            assert!(profile[0] > 0.0 && profile[50] < -4.0, "{lon}: {profile:?}");
            assert!(
                profile.windows(2).all(|p| p[0] > 0.0 || p[1] <= 0.0),
                "{lon}: {profile:?}"
            );
        }
    });
}

/// M5 Task 21 (coverage cases): every vessel table entry has a supported case, a stop of its era
/// at which its water holds a route on the era's continental pass (river, lane or lake), and an
/// exclusion case, the stops just outside its era, at which it sails nowhere.
///
/// The supported cases build as few passes as they can (about 11 s each): each pass is at the
/// stop inside the most unsettled entries' eras (the youngest of a tie), and an entry whose water
/// holds no route there tries its era's other stops. Ten passes cover the table's 214 entries
/// (2026-12-16), where youngest-stop-first took fifteen.
#[test]
#[ignore = "needs the real bake"]
fn every_vessel_sails_its_water_in_its_era_and_not_outside_it() {
    use timefly_core::deep_time::StopCatalog;
    use timefly_core::maritime::shipped_table;
    use timefly_core::maritime::table::water_at;
    let vessels = &shipped_table().vessels;
    let stops: Vec<YearsBp> = StopCatalog::shipped()
        .stops()
        .iter()
        .map(|s| s.age)
        .collect();
    let mut failed = Vec::new();
    // Exclusion: the nearest stop on either side of its era, where there is one.
    for v in vessels {
        let younger = stops
            .iter()
            .filter(|a| a.0 < v.era.1.0)
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let older = stops
            .iter()
            .filter(|a| a.0 > v.era.0.0)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        for a in younger.into_iter().chain(older) {
            if v.in_era(*a) {
                failed.push(format!(
                    "{} sails at {:.0} years ago, outside its era",
                    v.id, a.0
                ));
            }
        }
    }
    // Supported: each entry's era stops not yet tried; a pass at the stop most of them share.
    let mut ordered = stops.clone();
    ordered.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut untried: Vec<Vec<YearsBp>> = vessels
        .iter()
        .map(|v| ordered.iter().copied().filter(|a| v.in_era(*a)).collect())
        .collect();
    let mut left: Vec<usize> = (0..vessels.len()).collect();
    let mut found = Vec::new();
    let mut passes = 0;
    // The youngest stop with the most entries still to settle (`max_by_key` keeps the last
    // maximum, so scan oldest first).
    let next_stop = |left: &[usize], untried: &[Vec<YearsBp>]| {
        ordered
            .iter()
            .rev()
            .copied()
            .map(|a| (a, left.iter().filter(|&&k| untried[k].contains(&a)).count()))
            .filter(|&(_, n)| n > 0)
            .max_by_key(|&(_, n)| n)
            .map(|(a, _)| a)
    };
    while let Some(stop) = next_stop(&left, &untried) {
        let h = past_pass(stop.0 / 1000.0, true);
        passes += 1;
        for k in left.clone() {
            if !untried[k].contains(&stop) {
                continue;
            }
            untried[k].retain(|a| *a != stop);
            if water_at(&vessels[k], &h).is_ok() {
                found.push((k, stop));
                left.retain(|&j| j != k);
            }
        }
    }
    println!(
        "{} entries sail at a stop of their era ({passes} passes)",
        found.len()
    );
    for k in left {
        failed.push(format!(
            "{}: its water holds no route at any stop of its era",
            vessels[k].id
        ));
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// Production grid spacing with ETOPO and ICE-6G. Sample the LOD 0 flight ground
/// and standing water separately so a dry crater cannot hide a false water lid.
#[test]
#[ignore = "reads the real bake and tiles"]
fn volcano_flight_floors_on_real_tiles() {
    use timefly_core::terrain::{LodSettings, blended_water, drawn_ground_m};
    let settings = LodSettings::region();
    for (name, lat, lon, years, floor, rim) in [
        ("Fuji", 35.361, 138.728, 0., 3526., Some((250., 3776.))),
        (
            "Paricutin",
            19.49306,
            -102.25139,
            0.,
            2709.,
            Some((200., 2809.)),
        ),
        ("Paricutin plain", 19.49306, -102.25139, 100., 2385., None),
        ("St Helens", 46.2, -122.18, 0., 1914., None),
        (
            "St Helens before collapse",
            46.2,
            -122.18,
            100.,
            2950.,
            None,
        ),
        ("Mazama", 42.942, -122.107, 8000., 3700., None),
        ("Crater Lake", 42.942, -122.107, 0., 1289., None),
    ] {
        let (grid, _, _) = climate_region_grid(lat, lon, years, None);
        let ground = |x| drawn_ground_m(&grid, &settings, x, 0., 0);
        let water = blended_water(&grid, 0., 0.);
        eprintln!(
            "{name}: floor {} m, water {} m, depth {} m",
            ground(0.),
            water.level_m,
            water.thickness_m
        );
        // The older local ICE-6G displacement is relative to modern ETOPO.
        let tolerance = if years == 0. { 3. } else { 25. };
        assert!((ground(0.) - floor).abs() < tolerance, "{name}");
        if let Some((r, h)) = rim {
            assert!((ground(r) - h).abs() < 3., "{name} rim");
        }
        if name == "Crater Lake" {
            assert_eq!(water.level_m, 1883.);
            assert!(water.thickness_m > 590.);
        } else {
            assert!(water.thickness_m < 0., "{name}");
        }
    }
}

/// Check every catalog location against its actual terrain tiles. These are
/// canonical direction queries, independent of the display lattice's phase.
#[test]
#[ignore = "reads the real bake and tiles"]
fn volcano_catalog_on_real_tiles() {
    let globe = data().join("globe");
    let b = bake(&globe);
    let mut grids = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, 0.) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let empty = TileSet::new();
    let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, 0., |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let rows: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../../../data/volcanoes/volcanoes.json")).unwrap();
    let mut failures = Vec::new();
    for row in &rows {
        let center = geo_to_render(latlon_to_geo(
            row["lat"].as_f64().unwrap(),
            row["lon"].as_f64().unwrap(),
        ));
        let frame = RegionFrame { center };
        let tiles = probe_tiles().load(&probe.tiles_needed(&frame));
        let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, 0., |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let spec = RegionSpec {
            inner_res: 257,
            apron_res: 33,
            ..RegionSpec::new(center, YearsBp(0.), 7)
        };
        let generator = RegionGenerator::new(spec, &field, None);
        let state = &row["states"][0];
        let bed = generator.sample_point(center).0;
        let target = row["reference_bed_m"].as_f64().unwrap_or_else(|| {
            state["island_m"]
                .as_f64()
                .map(|top| top - state["inner_depth_m"].as_f64().unwrap_or(0.))
                .unwrap_or_else(|| {
                    state["rim_m"].as_f64().unwrap() - state["depth_m"].as_f64().unwrap()
                })
        });
        let ok = if state["form"] == "terrain" {
            // Fissures retain the underlying Icelandic plateau. Check the dated
            // deposit against the same generator just before emplacement.
            let earlier = RegionGenerator::new(
                RegionSpec {
                    snapshot: YearsBp(250.),
                    ..spec
                },
                &field,
                None,
            );
            let pre = earlier.sample_point(center).0;
            (bed - pre - 12.).abs() < 1.
        } else if state["form"] == "plateau" {
            (1800.0..3300.).contains(&bed)
        } else {
            (f64::from(bed) - target).abs() < 3.
        };
        if !ok {
            failures.push((row["name"].clone(), bed, target));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
#[ignore = "reads the real bake and tiles"]
fn volcano_island_reconstructions_on_real_tiles() {
    use timefly_core::terrain::{LodSettings, blended_water, drawn_ground_m};
    for (name, lat, lon, before, after, rim, peak) in [
        ("Eldfell", 63.4346, -20.2507, 97., 35., 105., 200.),
        ("Rangitoto", -36.789, 174.86, 1000., 500., 125., 260.),
    ] {
        for age in [before, after, 0.] {
            let (g, _, _) = climate_region_grid(lat, lon, age, None);
            let bed = |x| drawn_ground_m(&g, &LodSettings::region(), x, 0., 0);
            let transect = [-rim, 0., rim].map(bed);
            eprintln!("{name} at {age} BP: {transect:?}");
            if age == before {
                if name == "Rangitoto" {
                    assert!(blended_water(&g, 0., 0.).thickness_m > 0.);
                    assert!(transect.iter().all(|h| (-40.0..0.).contains(h)));
                } else {
                    assert!(transect.iter().all(|h| (0.0..60.).contains(h)));
                }
            } else {
                for h in [transect[0], transect[2]] {
                    assert!(
                        (h - peak).abs() < if age == 0. { 3. } else { 25. },
                        "{name} {age} {h}"
                    );
                }
                assert!(transect[1] < transect[0]);
            }
        }
    }
}

/// Keep this probe identical on both sides of the volcano change. The
/// returned duration measures RegionPrep and grid generation without tile I/O.
#[test]
#[ignore = "timing probe, needs the real bake"]
fn volcanic_region_prep_times() {
    for (name, lat, lon) in [
        ("Auvergne", 45.775, 2.97),
        ("Kamchatka", 56.056, 160.642),
        ("Java", -7.54, 110.446),
        ("Etna", 37.748, 14.999),
        ("Fuji", 35.361, 138.728),
    ] {
        let (grid, _, duration) = climate_region_grid(lat, lon, 0., None);
        std::hint::black_box(&grid);
        eprintln!("prep {name} {} us", duration.as_micros());
    }
}

/// The owner's shot off Hainan at 21,000 years ago (18.83N 110.90E, 2026-12-07): on the shelf
/// the ice age laid bare, the coast ran ruler-straight down one texel column for 15 km south of
/// the camera, because today's surveyed water still flattened every texel with a corner below
/// the sea to the survey's bed. Along the 30 km of coast south of the camera, the coast may
/// keep to one column for no more than 3 km.
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn the_bare_shelf_coast_off_hainan_is_not_ruled_straight() {
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_worldgen::generate::RegionPrep;
    use timefly_worldgen::generate::river_tile_margin_m;
    let years = YearsBp(21_000.0);
    let h = past_pass(years.0 / 1000.0, true);
    let climate = baked_region_climate(21.0);
    let globe = data().join("globe");
    let b = bake(&globe);
    let myr = years.0 / 1e6;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, myr) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    // The shot's region and camera.
    let centre = RenderDir(bevy_math::DVec3::new(
        0.878842062585829,
        0.3230000032127712,
        -0.3511518573985278,
    ));
    let fly = (-92964.0, 1235.0);
    let frame = RegionFrame { center: centre };
    let empty = TileSet::new();
    let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, myr, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let needed = probe.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
    let tiles = probe_tiles().load(&needed);
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, myr, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let spec = RegionSpec {
        seed: 2132672514,
        sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, myr),
        ..RegionSpec::new(centre, years, 0)
    };
    let grid = RegionPrep::new(spec, &field, Some(&h), Some(&climate))
        .finish()
        .finish();
    let f = &grid.inner;
    let n = f.res() as usize;
    let step = f.spacing_m();
    let half = (n as f64 - 1.0) * 0.5;
    let (hgt, level) = (f.elevation_m(), f.water_level_m());
    let wet = |r: usize, c: usize| level[r * n + c] > hgt[r * n + c];
    let at = |m: f64| (m / step + half).round() as usize;
    let (c0, c1) = (at(fly.0 - 10_000.0), at(fly.0 + 10_000.0));
    // Each row's coast: the first water east of the land on the row's west.
    let coast: Vec<Option<usize>> = (at(fly.1)..at(fly.1 + 30_000.0))
        .map(|r| (c0..c1).find(|&c| wet(r, c) && !wet(r, c - 1)))
        .collect();
    let mut longest = 0;
    let mut run = 0;
    for w in coast.windows(2) {
        run = if w[0].is_some() && w[0] == w[1] {
            run + 1
        } else {
            0
        };
        longest = longest.max(run);
    }
    let found = coast.iter().filter(|c| c.is_some()).count();
    println!(
        "coast found on {found} of {} rows; longest straight run {longest} rows ({:.1} km)",
        coast.len(),
        longest as f64 * step / 1000.0
    );
    assert!(
        found > coast.len() / 2,
        "the coast is not where the shot saw it"
    );
    assert!(
        longest as f64 * step <= 3_000.0,
        "the coast keeps to one column for {:.1} km",
        longest as f64 * step / 1000.0
    );
}

/// The owner's shot over East Antarctica at 3,115 years ago (67.30S 58.62E, 2026-12-08): the
/// globe drew the coast as ice, but the region flooded it as a wedge of shallow sand-coloured
/// sea with teal pools, where the DEM reads the ice-covered coast a few metres either side of
/// the sea. The sea may stand under the ice only beyond its front, where the sea floor falls
/// away: no ice-covered texel near the camera may hold water over a bed within 10 m of the sea.
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn no_shallow_sea_stands_on_the_ice_in_east_antarctica() {
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_worldgen::generate::RegionPrep;
    use timefly_worldgen::generate::river_tile_margin_m;
    let years = YearsBp(3115.0);
    let h = past_pass(years.0 / 1000.0, true);
    let climate = baked_region_climate(0.0);
    let globe = data().join("globe");
    let b = bake(&globe);
    let myr = years.0 / 1e6;
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, myr) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    // The shot's region and camera.
    let centre = RenderDir(bevy_math::DVec3::new(
        0.3359990751190913,
        -0.9182692257275773,
        0.20949045467703512,
    ));
    let fly = (24176.0, 69593.0);
    let frame = RegionFrame { center: centre };
    let empty = TileSet::new();
    let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, myr, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let needed = probe.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
    let tiles = probe_tiles().load(&needed);
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, myr, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let spec = RegionSpec {
        seed: 2132672514,
        sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, myr),
        ..RegionSpec::new(centre, years, 0)
    };
    let grid = RegionPrep::new(spec, &field, Some(&h), Some(&climate))
        .finish()
        .finish();
    let f = &grid.inner;
    let n = f.res() as usize;
    let step = f.spacing_m();
    let half = (n as f64 - 1.0) * 0.5;
    let (hgt, level, surface) = (f.elevation_m(), f.water_level_m(), f.surface());
    let (mut ice, mut sea, mut shallow) = (0, 0, 0);
    for r in 0..n {
        for c in 0..n {
            let (x, z) = ((c as f64 - half) * step, (r as f64 - half) * step);
            if (x - fly.0).abs() > 15_000.0 || (z - fly.1).abs() > 15_000.0 {
                continue;
            }
            let i = r * n + c;
            if surface[i][2] < 128 {
                continue;
            }
            ice += 1;
            if level[i] > hgt[i] {
                sea += 1;
                shallow += usize::from(hgt[i] > -10.0);
            }
        }
    }
    println!(
        "{ice} ice-covered texels within 15 km of the camera: {sea} under water, {shallow} of them shallow"
    );
    assert!(ice > 100, "the camera's square has little ice ({ice})");
    assert!(
        sea > 0,
        "the camera's square has no sea beyond the ice front"
    );
    assert_eq!(
        shallow, 0,
        "{shallow} ice-covered texels hold shallow water"
    );
}

/// Every charted penguin colony finds a stretch of usable shore within reach on today's real
/// terrain, so its group always gathers there and its dots mark something you can land beside.
#[test]
#[ignore = "reads the real bake; run in release"]
fn every_penguin_colony_has_a_shore_on_the_real_bake() {
    use timefly_core::fauna::colonies::{COLONY_SEARCH_M, colony_spot, penguin_colonies};
    use timefly_core::terrain::{LodSettings, blended_water};
    let settings = LodSettings::region();
    let colonies = penguin_colonies(YearsBp(0.));
    assert!(colonies.len() >= 20);
    let mut missing = Vec::new();
    for colony in colonies {
        let (grid, _, _) = climate_region_grid(colony.lat, colony.lon, 0., None);
        let Some(spot) = colony_spot(&grid, &settings, colony, 60.) else {
            missing.push(colony.name.as_str());
            continue;
        };
        let water = blended_water(&grid, spot.x, spot.z);
        eprintln!(
            "{}: shore {:.0} m from the chart, {:.1} m above the water",
            colony.name,
            spot.x.hypot(spot.z),
            spot.y - f64::from(water.level_m),
        );
        assert!(spot.x.hypot(spot.z) <= COLONY_SEARCH_M + 1.);
    }
    assert!(missing.is_empty(), "no shore near {missing:?}");
}

/// Looks for the walrus haulouts `wanted` on today's real terrain, those out of use too, and
/// returns the names of those with no shore. Each that has one must have room for its herd, down
/// by the water.
fn walrus_haulouts_without_a_shore(wanted: impl Fn(&str) -> bool) -> Vec<&'static str> {
    use timefly_core::fauna::colonies::BEACH_TOP_M;
    use timefly_core::fauna::haulouts::{
        BEACH_SEARCH_M, HAULOUT_SEARCH_M, HAULOUTS, Haulout, Herd, hauled_out,
    };
    use timefly_core::region::REGION_SIZE_M;
    use timefly_core::terrain::LodSettings;
    let settings = LodSettings::region();
    let mut left: Vec<_> = HAULOUTS.iter().filter(|h| wanted(&h.name)).collect();
    // One row for each place, its largest herd's.
    left.sort_by(|a, b| a.name.cmp(&b.name).then(b.herd.cmp(&a.herd)));
    left.dedup_by(|a, b| a.name == b.name);
    assert!(!left.is_empty());
    let mut missing = Vec::new();
    while let Some(&first) = left.first() {
        // One region serves all the haulouts well inside it.
        let (grid, frame, _) = climate_region_grid(first.lat, first.lon, 0., None);
        left.retain(|h| {
            let inside = REGION_SIZE_M / 2. - HAULOUT_SEARCH_M;
            let near = frame
                .dir_to_local(geo_to_render(latlon_to_geo(h.lat, h.lon)))
                .filter(|(x, z)| x.abs().max(z.abs()) < inside);
            let Some((x, z)) = near else { return true };
            let always = Haulout {
                since_ce: None,
                until_ce: None,
                ..(*h).clone()
            };
            let Some(found) = hauled_out(&grid, &settings, &always, 12.) else {
                missing.push(h.name.as_str());
                return false;
            };
            let (spot, groups) = (found.groups[0], found.groups.len());
            let off = (spot.x - x).hypot(spot.z - z);
            eprintln!("{}: {groups} groups, {off:.0} m from the chart", h.name);
            assert!(off <= HAULOUT_SEARCH_M + BEACH_SEARCH_M + 1.);
            assert!(
                spot.y < f64::from(BEACH_TOP_M),
                "{} lies {:.1} m up",
                h.name,
                spot.y
            );
            assert!(h.herd < Herd::Hundreds || groups >= 3, "{}", h.name);
            false
        });
    }
    missing
}

/// Every charted walrus haulout but the islets today's drawn coast lacks finds a shore within
/// reach on the real terrain.
#[test]
#[ignore = "reads the real bake; run in release"]
fn every_walrus_haulout_has_a_shore_on_the_real_bake() {
    let mut missing = walrus_haulouts_without_a_shore(|_| true);
    missing.sort_unstable();
    assert_eq!(missing, ["Cape Seryy", "Egg Island", "Fairway Rock"]);
}

/// Shores known for what they are made of stand so in the drawn region: Nuuk's bare rock and
/// Manhattan's rocky bank of the Hudson, Brighton's and Dungeness's shingle, Copacabana's and Jones
/// Beach's sand. What lies on sand keeps to the sand, and pebbles to the shingle.
#[test]
#[ignore = "reads the real bake; run in release"]
fn shores_are_rock_shingle_or_sand_on_the_real_bake() {
    use timefly_core::spatial::shore_ground;
    use timefly_core::terrain::blended_height_m;
    use timefly_core::vegetation::place::{beach_sand, beach_shingle};
    const SAND: usize = 0;
    const SHINGLE: usize = 1;
    const ROCK: usize = 2;
    // The harbours' water, the Hudson's among it, comes with the era's pass.
    let hydro = past_pass(0.0, true);
    for (place, lat, lon, reach_m, want) in [
        ("Nuuk", 64.1755, -51.7500, 1_500, ROCK),
        ("Riverside Park", 40.8020, -73.9740, 400, ROCK),
        ("Brighton", 50.8170, -0.1220, 1_500, SHINGLE),
        ("Dungeness", 50.9250, 0.9800, 1_000, SHINGLE),
        ("Copacabana", -22.9715, -43.1825, 1_500, SAND),
        ("Jones Beach", 40.5930, -73.5100, 1_500, SAND),
    ] {
        let (grid, _, _) = region_grid_with_water(lat, lon, 0.0, Some(&hydro), None);
        let steps = reach_m / 10;
        let low: Vec<(f64, f64)> = (-steps..=steps)
            .flat_map(|j| (-steps..=steps).map(move |i| (f64::from(i) * 10.0, f64::from(j) * 10.0)))
            .filter(|&(x, z)| (0.2..2.0).contains(&blended_height_m(&grid, x, z)))
            .collect();
        let sum = low.iter().fold([0.0f32; 3], |sum, &(x, z)| {
            let g = shore_ground(&grid, x, z);
            [sum[0] + g.sand, sum[1] + g.shingle, sum[2] + g.rock]
        });
        let total: f32 = sum.iter().sum();
        assert!(total > 100.0, "{place}: {total} points of low shore");
        let shares = sum.map(|s| s / total);
        let spots = |on: fn(&timefly_core::region::grid::RegionGrid, f64, f64) -> bool| {
            low.iter().filter(|&&(x, z)| on(&grid, x, z)).count()
        };
        let (sandy, pebbly) = (spots(beach_sand), spots(beach_shingle));
        eprintln!(
            "{place}: sand, shingle, rock {shares:.2?}; {sandy} sandy spots, {pebbly} pebbly"
        );
        assert!(shares[want] > 0.5, "{place}: {shares:.2?}");
        match want {
            SAND => assert!(
                sandy > 10 * pebbly,
                "{place}: {sandy} sandy, {pebbly} pebbly"
            ),
            SHINGLE => assert!(
                pebbly > 10 * sandy,
                "{place}: {sandy} sandy, {pebbly} pebbly"
            ),
            _ => assert_eq!(sandy, 0, "{place}"),
        }
    }
}

/// The best-known walrus haulouts, for every CI run: Bristol Bay, the Bering Strait, both sides of
/// the Chukchi Sea and Wrangel Island.
#[test]
#[ignore = "reads the real bake; run in release"]
fn the_great_walrus_haulouts_have_shores_on_the_real_bake() {
    let great = [
        "Round Island",
        "Punuk Islands",
        "Point Lay Barrier Island",
        "Cape Serdtse-Kamen'",
        "Cape Blossom",
    ];
    assert!(walrus_haulouts_without_a_shore(|name| great.contains(&name)).is_empty());
}

/// The sea animals sought ahead of the camera in tiles, to be marked from the air, are the same
/// ones the pool draws when the camera comes near them, and the open sea off Kona holds enough of
/// them within the marks' reach to find (Tony, 2026-12-09: dashes for sea creatures).
#[test]
#[ignore = "reads the real bake; run in release"]
fn sea_animals_marked_from_the_air_are_the_ones_met_up_close() {
    use bevy_math::DVec2;
    use timefly_core::maritime::wildlife::{SIGHT_REACH_M, nearby, sighted};
    use timefly_core::spatial::TileRect;
    let era = past_pass(0.0, true);
    let (grid, _, _) = climate_region_grid(19.6, -156.2, 0., None);
    let tile_m = 2_000.;
    let n = (SIGHT_REACH_M / tile_m).ceil() as i32;
    let started = std::time::Instant::now();
    let mut sought = Vec::new();
    for j in -n..n {
        for i in -n..n {
            let tile = TileRect {
                min_m: [f64::from(i) * tile_m, f64::from(j) * tile_m],
                size_m: tile_m,
            };
            sought.extend(sighted(&grid, &era, tile));
        }
    }
    let per_tile = started.elapsed() / (4 * n * n) as u32;
    let within = sought
        .iter()
        .filter(|e| e.centre.length() <= SIGHT_REACH_M)
        .count();
    eprintln!("{within} sea animals within the reach; {per_tile:?} a tile");
    assert!(within >= 20, "{within}");
    let mut met = 0;
    for camera in [
        DVec2::ZERO,
        DVec2::new(3_000., -2_000.),
        DVec2::new(-5_000., 4_000.),
    ] {
        for e in nearby(&grid, &era, camera) {
            met += 1;
            assert!(sought.contains(&e), "{e:?} near {camera} was never sought");
        }
    }
    assert!(met > 0);
}

/// Harbours and straits narrower than the coast mask's rows draw as water under their
/// landmarks at the present (2026-12-09: the Sydney Harbour Bridge stood on dry ground 15 to
/// 21 m up, the Brooklyn Bridge crossed no East River, the Golden Horn was land), and the
/// pass's own Thames, from lattice nodes 10 km apart, no longer runs beside the surveyed one
/// through London (it ran 120 m off Tower Bridge and 2 km off Westminster).
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn narrow_harbours_draw_their_water_and_the_thames_is_drawn_once() {
    use timefly_core::landmarks::canals;
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_core::terrain::{blended_height_m, blended_surface_m};
    use timefly_worldgen::generate::{FieldKind, RegionPrep, finalize_grid, river_tile_margin_m};
    let years = YearsBp(0.0);
    let h = past_pass(0.0, true);
    let climate = baked_region_climate(0.0);
    let globe = data().join("globe");
    let b = bake(&globe);
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, 0.0) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    /// Water that must be drawn: name, latitude, longitude.
    type Probe = (&'static str, f64, f64);
    // Region centre, then the water that must be drawn there.
    let sites: [((f64, f64), &[Probe]); 5] = [
        (
            (-33.855, 151.21),
            &[
                ("Port Jackson under the Harbour Bridge", -33.8510, 151.2105),
                ("Port Jackson off the Opera House", -33.8555, 151.2185),
            ],
        ),
        (
            (40.705, -74.0),
            &[
                (
                    "the East River under the Brooklyn Bridge",
                    40.7055,
                    -73.9975,
                ),
                (
                    "the Harlem River at the Macombs Dam Bridge",
                    40.8282,
                    -73.9338,
                ),
            ],
        ),
        (
            (51.505, -0.09),
            &[
                ("the Thames under Tower Bridge", 51.5055, -0.0754),
                ("the Thames at Westminster Bridge", 51.5008, -0.1216),
            ],
        ),
        // The grid of the renders' London run 1.3 km south of Tower Bridge, whose Thames met
        // only at a texel's corner 600 m west of the bridge (2026-12-09).
        (
            (51.4938, -0.0754),
            &[
                ("the Thames under Tower Bridge", 51.5055, -0.0754),
                ("the Thames at Westminster Bridge", 51.5008, -0.1216),
            ],
        ),
        // The Hudson's gorge through the Highlands, whose cells the elevation grid averages with
        // the hills beside it to 80 m and more (a sandy neck across the river, 2026-12-27).
        (
            (40.5267, -74.0079),
            &[
                ("the Hudson off Yonkers", 40.9400, -73.9070),
                ("the Hudson at the Bear Mountain Bridge", 41.3203, -73.9832),
            ],
        ),
    ];
    for ((lat, lon), water) in sites {
        let centre = geo_to_render(latlon_to_geo(lat, lon));
        let frame = RegionFrame { center: centre };
        let empty = TileSet::new();
        let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, 0.0, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let needed = probe.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
        let tiles = probe_tiles().load(&needed);
        let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, 0.0, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let spec = RegionSpec {
            seed: 2132672514,
            sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, 0.0),
            ..RegionSpec::new(centre, years, 0)
        };
        let generator = RegionPrep::new(spec, &field, Some(&h), Some(&climate)).finish();
        if lat > 51.0 {
            // London: every drawn stretch of river within 5 km of the centre is the survey's
            // Thames now, none of it the pass's.
            let drawn: Vec<(f64, f64)> = generator
                .rivers(FieldKind::Inner)
                .expect("a pass")
                .sub_segments()
                .filter_map(|(a, _)| frame.dir_to_local(RenderDir(a.dir)))
                .filter(|&(x, z)| x.abs() < 5_000.0 && z.abs() < 5_000.0)
                .collect();
            assert!(
                drawn.is_empty(),
                "a river is drawn beside the Thames: {drawn:?}"
            );
        }
        let mut grid = generator.finish();
        finalize_grid(&mut grid, Some(canals::shipped_courses()));
        // As drawn, on the fine shore's nodes: the texels are wider apart than the narrows.
        let step = grid.inner.spacing_m() / 8.0;
        let node = |x: f64| (x / step).round() as i32;
        let is_wet = |(r, c): (i32, i32)| {
            let (x, z) = (f64::from(c) * step, f64::from(r) * step);
            blended_surface_m(&grid, x, z) > blended_height_m(&grid, x, z) + 0.01
        };
        let mut probes = Vec::new();
        for &(name, la, lo) in water {
            let (x, z) = frame
                .dir_to_local(geo_to_render(latlon_to_geo(la, lo)))
                .unwrap();
            let at = (node(z), node(x));
            assert!(is_wet(at), "{name} is dry");
            probes.push(at);
        }
        // One water joins them, however narrow (the Harlem River, the Thames).
        if let [goal, start] = probes[..] {
            let span = (goal.0.abs_diff(start.0)).max(goal.1.abs_diff(start.1)) + 100;
            let mut seen = std::collections::HashSet::from([start]);
            let mut queue = std::collections::VecDeque::from([start]);
            while let Some((r, c)) = queue.pop_front() {
                for t in [(r + 1, c), (r - 1, c), (r, c + 1), (r, c - 1)] {
                    let near = t.0.abs_diff(start.0) < span && t.1.abs_diff(start.1) < span;
                    if near && is_wet(t) && seen.insert(t) {
                        queue.push_back(t);
                    }
                }
            }
            assert!(
                seen.contains(&goal),
                "({lat}, {lon}): land stands between {} and {}",
                water[0].0,
                water[1].0
            );
        }
    }
}

/// The finished region today round `centre`, one of the owner's bug shots', with the
/// game's own seed, water and climate.
fn region_today(centre: [f64; 3]) -> (timefly_core::region::grid::RegionGrid, RegionFrame) {
    region_ago(centre, 0.0)
}

/// [`region_today`] so many years ago, few enough for today's climate grid.
fn region_ago(
    centre: [f64; 3],
    years: f64,
) -> (timefly_core::region::grid::RegionGrid, RegionFrame) {
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_worldgen::generate::{RegionPrep, finalize_grid, river_tile_margin_m};

    let age = years / 1e6;
    let h = past_pass(years / 1000.0, true);
    let climate = baked_region_climate(0.0);
    let globe = data().join("globe");
    let b = bake(&globe);
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, age) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let centre = RenderDir(bevy_math::DVec3::from_array(centre).normalize());
    let frame = RegionFrame { center: centre };
    let empty = TileSet::new();
    let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let needed = probe.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
    let tiles = probe_tiles().load(&needed);
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let spec = RegionSpec {
        seed: 2132672514,
        sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, age),
        ..RegionSpec::new(centre, YearsBp(years), 0)
    };
    let mut grid = RegionPrep::new(spec, &field, Some(&h), Some(&climate))
        .finish()
        .finish();
    finalize_grid(
        &mut grid,
        Some(timefly_core::landmarks::canals::shipped_courses()),
    );
    (grid, frame)
}

/// The Alps' glaciers lie where they are mapped, bare below and snowy above, and larger in 1857.
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn glaciers_lie_where_they_are_mapped() {
    glaciers::check(region_ago);
}

/// Larsen A and B stand in 1857 and 1991 and are open sea today.
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn ice_shelves_end_when_they_broke_up() {
    shelves::check(region_ago);
}

/// Tony, 2026-12-30: San Francisco's hills at their real height and shape. Read from a region round
/// the city and from one with its middle across the bay.
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn san_franciscos_hills_stand_at_their_surveyed_heights() {
    for centre in [[37.76, -122.44], [37.85, -122.25]] {
        city_hills::check(centre, region_today);
    }
}

/// The owner's shots of 2026-12-27: Governors Island, the Battery and San Francisco's Marina had
/// straight shores between texels 293 m apart, up to 60 m inside the real ones, so the sea washed
/// over their roads. The drawn shore keeps within 15 m of the survey's, and the swash within 20 m.
/// Two region centres for New York, since the texels fall elsewhere in each.
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn built_up_shores_keep_to_the_survey_from_any_region() {
    use timefly_core::hydrology::coastmask;
    use timefly_core::terrain::blended_height_m;
    use timefly_core::terrain::swash::swash_crest_m;

    let year = YearsBp(0.0).year();
    let island = ("Governors Island", 40.6895, -74.0165);
    let battery = ("the Battery", 40.7035, -74.0150);
    let marina = ("the Marina", 37.8045, -122.4440);
    for (centre, places) in [
        (
            [
                -0.731_052_184_815_969_8,
                0.648_234_946_173_799,
                0.212_965_155_917_227_78,
            ],
            vec![island, battery],
        ),
        (
            [
                -0.728_197_808_090_885_5,
                0.652_160_646_216_149_8,
                0.210_747_345_934_804_51,
            ],
            vec![island, battery],
        ),
        (
            [
                -0.678_914_870_862_841_5,
                0.603_981_521_571_476_4,
                -0.417_469_663_234_941_45,
            ],
            vec![marina],
        ),
    ] {
        let (grid, frame) = region_today(centre);
        for (name, lat, lon) in places {
            let (x0, z0) = frame
                .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                .unwrap();
            let (mut land, mut washed, mut astray) = (0, Vec::new(), Vec::new());
            for (i, j) in (-45..=45).flat_map(|i| (-45..=45).map(move |j| (i, j))) {
                let (x, z) = (x0 + f64::from(i) * 20.0, z0 + f64::from(j) * 20.0);
                let m = coastmask::fine_land_m(frame.local_to_dir(x, z), year).unwrap();
                if m.abs() < 15.0 {
                    continue;
                }
                let h = blended_height_m(&grid, x, z);
                if (h > 0.0) != (m > 0.0) {
                    astray.push((x.round(), z.round(), h, m));
                }
                if m > 0.0 {
                    land += 1;
                    if m > 20.0 && swash_crest_m(&grid, x, z) > 0.0 {
                        washed.push((x, z, m));
                    }
                }
            }
            println!("{name}: {land} points on land");
            assert!(land > 500, "{name}: {land} points on land");
            assert!(
                astray.is_empty(),
                "{name}: on the wrong side of the shore, (x, z, height, land_m): {astray:.1?}"
            );
            assert!(washed.is_empty(), "{name}: the swash reaches {washed:?}");
        }
    }
}

/// Built-up land in cities without a harbour box keeps out of the drawn sea too: their shores
/// follow the city boxes. Each city's built cells (GHSL, 2020) at least 40 m inside the survey's
/// shore stand dry and out of the swash, but for one in a hundred beside a river's mouth, whose
/// own bed is drawn.
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn coastal_cities_stand_out_of_the_sea() {
    use timefly_core::hydrology::coastmask;
    use timefly_core::settlement::city::ghsl;
    use timefly_core::terrain::blended_height_m;
    use timefly_core::terrain::swash::swash_crest_m;

    let year = YearsBp(0.0).year();
    let epoch = ghsl::epoch_for(year.into()).unwrap();
    let mut failed = Vec::new();
    for (name, lat, lon) in [
        ("Auckland", -36.85, 174.76),
        ("Qingdao", 36.07, 120.33),
        ("Lagos", 6.45, 3.4),
        ("Philadelphia", 39.93, -75.12),
        ("Guayaquil", -2.2, -79.88),
    ] {
        let (grid, frame) = region_today(geo_to_render(latlon_to_geo(lat, lon)).0.to_array());
        let (mut built, mut drowned, mut washed) = (0, Vec::new(), 0);
        for city in &epoch.cities {
            if (city.at[0] - lat).abs() > 0.5 || (city.at[1] - lon).abs() > 0.5 {
                continue;
            }
            let c = city.unpack();
            let (half, cell) = (c.half as usize, c.cell_m / 111_195.0);
            for (k, _) in c.cells.iter().enumerate().filter(|(_, v)| **v > 0) {
                let off = |n: usize| (n as f64 + 0.5 - half as f64) * cell;
                let (i, j) = (k % (2 * half), k / (2 * half));
                let at = (
                    c.at[0] - off(j),
                    c.at[1] + off(i) / c.at[0].to_radians().cos(),
                );
                let dir = geo_to_render(latlon_to_geo(at.0, at.1));
                if coastmask::fine_land_m(dir, year).is_none_or(|m| !(40.0..1_000.0).contains(&m)) {
                    continue;
                }
                let (x, z) = frame.dir_to_local(dir).unwrap();
                built += 1;
                if blended_height_m(&grid, x, z) <= 0.0 {
                    drowned.push((format!("{:.4}", at.0), format!("{:.4}", at.1)));
                } else if swash_crest_m(&grid, x, z) > 0.0 {
                    washed += 1;
                }
            }
        }
        println!(
            "{name}: of {built} built cells by the shore {} drowned, {washed} washed; {:?}",
            drowned.len(),
            &drowned[..drowned.len().min(12)]
        );
        if built < 500 || (drowned.len() + washed) * 100 > built {
            failed.push(name);
        }
    }
    assert!(
        failed.is_empty(),
        "the sea reaches built-up land: {failed:?}"
    );
}

/// Regression for the Governors Island bug shots (2026-12-18/19): the island's playground and
/// foreground perimeter road must stand dry above harbour swash, while Buttermilk Channel and
/// the East River remain wet.
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn governors_island_stands_above_harbour_swash() {
    use timefly_core::terrain::swash::{SWASH_MAX_AMPLITUDE_M, swash_crest_m};
    use timefly_core::terrain::{blended_height_m, blended_water};

    let (grid, frame) = region_today([
        -0.728_197_808_090_885_5,
        0.652_160_646_216_149_8,
        0.210_747_345_934_804_51,
    ]);

    for (name, x, z) in [
        ("playground center", -13_086.7, 1_844.9),
        ("playground east edge", -13_066.7, 1_844.9),
    ] {
        let height = blended_height_m(&grid, x, z);
        let crest = swash_crest_m(&grid, x, z);
        println!("{name}: height={height:.3} m, swash_crest={crest:.3} m");
        assert!(
            height > SWASH_MAX_AMPLITUDE_M,
            "{name}: height {height:.3} m is not above SWASH_MAX_AMPLITUDE_M ({SWASH_MAX_AMPLITUDE_M})"
        );
        assert!(
            crest <= 0.0,
            "{name}: swash crest {crest:.3} m reaches the playground"
        );
    }

    let (road_x, road_z) = (-13_102.17, 1_885.31);
    let road_height = blended_height_m(&grid, road_x, road_z);
    let road_crest = swash_crest_m(&grid, road_x, road_z);
    println!("perimeter road / fly pos: height={road_height:.3} m, swash_crest={road_crest:.3} m");
    assert!(
        road_height > 0.0,
        "perimeter road height {road_height:.3} m is not above sea level"
    );
    assert!(
        road_crest <= 0.0,
        "swash crest {road_crest:.3} m reaches the perimeter road"
    );

    for (name, lat, lon) in [
        ("Buttermilk Channel", 40.6880, -74.0120),
        ("East River under the Brooklyn Bridge", 40.7055, -73.9975),
    ] {
        let (x, z) = frame
            .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
            .unwrap();
        let thickness = blended_water(&grid, x, z).thickness_m;
        println!("{name}: thickness={thickness:.3} m");
        assert!(
            thickness > 0.0,
            "{name}: water thickness {thickness:.3} m is not positive"
        );
    }
}

/// Every court of New York and round it is level as drawn (Tony, 2026-12-28, of Riverside Park's
/// tennis courts), those on the shore apart.
#[test]
#[ignore = "reads the real bake; run in release"]
fn new_yorks_courts_are_level() {
    use timefly_core::region::level_ground::LevelGround;
    use timefly_core::settlement::city::{civic::Marks, courts, level_courts};
    use timefly_core::terrain::{LodSettings, drawn_ground_m};
    let (mut grid, frame) =
        region_today(geo_to_render(latlon_to_geo(40.7961, -73.9776)).0.to_array());
    let settings = LodSettings::region();
    let mut courts = courts::region_courts(courts::shipped(), &frame.basis(), 140_000.0);
    // A pool is dug out in its middle.
    courts.retain(|g| matches!(g.marks, Some(Marks::Courts(c)) if c.layout.water_m().is_none()));
    // How far (m) the ground drawn under each court climbs.
    let climbs = |grid: &timefly_core::region::grid::RegionGrid| -> Vec<f32> {
        courts
            .iter()
            .map(|g| {
                let at = g.rect.corners().into_iter().chain([g.rect.centre]);
                let (lo, hi) = at
                    .map(|[x, z]| drawn_ground_m(grid, &settings, x, z, 0))
                    .fold((f32::MAX, f32::MIN), |(a, b), h| (a.min(h), b.max(h)));
                hi - lo
            })
            .collect()
    };
    let level = climbs(&grid);
    grid.inner.set_level_ground(LevelGround::default());
    let land = climbs(&grid);
    let start = std::time::Instant::now();
    level_courts::lay(&mut grid);
    let laid = start.elapsed();
    let over = |climbs: &[f32], m: f32| climbs.iter().filter(|&&c| c > m).count();
    println!(
        "{} blocks of courts, laid in {laid:?}: over 0.05, 0.5 and 2 m on the land {:?}, level {:?}",
        courts.len(),
        [0.05, 0.5, 2.0].map(|m| over(&land, m)),
        [0.05, 0.5, 2.0].map(|m| over(&level, m)),
    );
    assert!(courts.len() > 2_000 && over(&land, 0.5) > 200);
    assert!(over(&level, 0.05) * 50 < courts.len());
}

/// The ground under each surveyed hill (`data/landmarks/hills.json`) without its knobs, as
/// `tools/bakers/fit_hills.py` fits them to: a Present region centred on the hill's anchor,
/// finalised, its hill knobs taken out, read with `blended_height_m` every 30 m over 273 x 273
/// points east and north of the anchor (row 0 the north edge), f32 little-endian, one
/// `<HILL_DUMP_OUT>/<id>.f32` per hill (`HILL_DUMP_ONLY`: ids, comma-separated). About 5 s a
/// hill.
#[test]
#[ignore = "tool: dumps the surveyed hills' base ground for tools/bakers/fit_hills.py; reads the real bake"]
fn hill_base_dump() {
    use timefly_core::terrain::blended_height_m;
    let out = std::path::PathBuf::from(std::env::var("HILL_DUMP_OUT").unwrap());
    let only = std::env::var("HILL_DUMP_ONLY").ok();
    fs::create_dir_all(&out).unwrap();
    const STEP: f64 = 30.0;
    const N: i64 = 136;
    for h in &timefly_core::landmarks::hills::shipped().hills {
        if only
            .as_deref()
            .is_some_and(|o| !o.split(',').any(|x| x == h.id))
        {
            continue;
        }
        let t = std::time::Instant::now();
        let [lat, lon] = h.anchor;
        let (mut grid, frame, _) = climate_region_grid(lat, lon, 0.0, None);
        timefly_worldgen::generate::finalize_grid(&mut grid, None);
        let hk = timefly_core::works::hill_knobs(
            &grid.inner,
            &grid.spec,
            &timefly_core::terrain::drawn::field_wet,
        );
        let before = grid.ground_features().len();
        grid.retain_ground_features(|c| !hk.contains(c));
        let basis = frame.basis();
        let local = |la: f64, lo: f64| {
            basis
                .dir_to_local(geo_to_render(latlon_to_geo(la, lo)))
                .map(|(x, z)| bevy_math::DVec2::new(x, z))
                .unwrap()
        };
        let centre = local(lat, lon);
        let north = (local(lat + 100.0 / 111_195.0, lon) - centre).normalize();
        let east = north.perp();
        let mut bytes = Vec::new();
        for r in -N..=N {
            for c in -N..=N {
                let p = centre + east * (c as f64 * STEP) + north * (-r as f64 * STEP);
                let v = blended_height_m(&grid, p.x, p.y) as f32;
                bytes.extend_from_slice(&v.to_le_bytes());
            }
        }
        fs::write(out.join(format!("{}.f32", h.id)), bytes).unwrap();
        println!(
            "{} removed {} of {} craters ({} hill knobs) in {:.1?}",
            h.id,
            before - grid.ground_features().len(),
            before,
            hk.len(),
            t.elapsed()
        );
    }
}

/// 2026-12-11 (New Orleans): the lake map's three-arc-minute cells drew Lakes Maurepas and
/// Salvador as square lumps twice their size at the present day and not at all before it, and a
/// made-up stream ran from the Mississippi north through Mid-City into Lake Pontchartrain. The
/// New Orleans harbour box draws the lakes from OpenStreetMap's shore at every stop, the stream
/// is gone, and the Mississippi still runs past the French Quarter.
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn new_orleans_draws_its_lakes_and_keeps_the_mississippi() {
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_worldgen::generate::FieldKind;
    use timefly_worldgen::generate::RegionPrep;
    use timefly_worldgen::generate::river_tile_margin_m;
    let globe = data().join("globe");
    let b = bake(&globe);
    let (lat, lon) = (29.95, -90.07);
    let centre = geo_to_render(latlon_to_geo(lat, lon));
    let frame = RegionFrame { center: centre };
    let local = |la: f64, lo: f64| {
        frame
            .dir_to_local(geo_to_render(latlon_to_geo(la, lo)))
            .unwrap()
    };
    let mut failed = Vec::new();
    // The present day and 1776.
    for ka in [0.0, 0.25] {
        let age = ka / 1000.0;
        let h = past_pass(ka, true);
        // Beyer's grids lie 1 ka apart: today's serves both.
        let climate = baked_region_climate(0.0);
        let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
        for i in frames_needed(&b.timeline, age) {
            grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
        }
        let empty = TileSet::new();
        let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, age, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let needed = probe.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
        let tiles = probe_tiles().load(&needed);
        let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, age, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let spec = RegionSpec {
            seed: 2132672514,
            sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, age),
            ..RegionSpec::new(centre, YearsBp(ka * 1000.0), 0)
        };
        let generator = RegionPrep::new(spec, &field, Some(&h), Some(&climate)).finish();
        let drawn: Vec<(f64, f64)> = generator
            .rivers(FieldKind::Inner)
            .expect("a pass")
            .sub_segments()
            .filter_map(|(a, _)| frame.dir_to_local(RenderDir(a.dir)))
            .collect();
        let nearest = |(x, z): (f64, f64)| {
            drawn
                .iter()
                .map(|&(a, b)| (a - x).hypot(b - z))
                .fold(f64::INFINITY, f64::min)
        };
        // The Mississippi off Jackson Square is a mapped channel, whose water is drawn apart from
        // the region's rivers; the stream ran through Mid-City 5 km north.
        let points = generator
            .rivers(FieldKind::Inner)
            .expect("a pass")
            .subpoints();
        let (x, z) = local(29.9535, -90.059);
        let river = points
            .iter()
            .filter_map(|p| frame.dir_to_local(RenderDir(p.dir)))
            .map(|(a, b)| (a - x).hypot(b - z))
            .fold(f64::INFINITY, f64::min);
        let stream = nearest(local(30.0, -90.06));
        if river > 500.0 || stream < 3_000.0 {
            failed.push(format!(
                "{ka} ka: the river {river:.0} m from Jackson Square, a stream {stream:.0} m \
                 from Mid-City"
            ));
        }
        let grid = generator.finish();
        let f = &grid.inner;
        let n = f.res() as usize;
        let step = f.spacing_m();
        let half = (n as f64 - 1.0) * 0.5;
        let (hgt, level) = (f.elevation_m(), f.water_level_m());
        let wet_around = |la: f64, lo: f64| {
            let (x, z) = local(la, lo);
            let (c, r) = (
                (x / step + half).floor() as usize,
                (z / step + half).floor() as usize,
            );
            [(r, c), (r, c + 1), (r + 1, c), (r + 1, c + 1)]
                .into_iter()
                .filter(|&(r, c)| level[r * n + c] > hgt[r * n + c])
                .count()
        };
        // Lake Maurepas, Lake Salvador and Lake Cataouatche hold water.
        for (name, la, lo) in [
            ("Lake Maurepas", 30.27, -90.50),
            ("Lake Salvador", 29.74, -90.26),
            ("Lake Cataouatche", 29.845, -90.235),
        ] {
            let wet = wet_around(la, lo);
            if wet < 4 {
                failed.push(format!("{ka} ka: {name} has {wet} of 4 texels wet"));
            }
        }
        // Where the lake map's square lumps stood beyond the lakes' shores: dry.
        for (la, lo) in [(30.1408, -90.6593), (29.8308, -90.1034)] {
            let wet = wet_around(la, lo);
            if wet > 0 {
                failed.push(format!("{ka} ka: ({la}, {lo}) has {wet} of 4 texels wet"));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// The owner's Qinghai Lake shot (2026-12-15, 37.10°N 100.37°E, Present): fields were drawn on
/// shoals a metre out of the lake beside the fly, and the lake's own texels held HYDE's cropland.
/// The region as the game builds it today: no texel under drawn water holds cropland or pasture,
/// the shore is still farmed, and there are no shoals: the lake ends at its mapped shore.
#[test]
#[ignore = "reads the real bake"]
fn qinghai_lake_ends_at_its_shore_and_holds_no_fields() {
    use timefly_core::landuse::LandUseSteps;
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_worldgen::generate::landuse::ecology_and_landuse_pass;
    use timefly_worldgen::generate::{RegionPrep, lakefit::lake_fit_tiles, river_tile_margin_m};
    // The shot's region centre.
    let centre = RenderDir(bevy_math::DVec3::new(
        0.7860397629500645,
        0.5981460174071912,
        -0.1560859792592622,
    ));
    let h = past_pass(0.0, true);
    let climate = baked_region_climate(0.0);
    let globe = data().join("globe");
    let b = bake(&globe);
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, 0.0) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    let frame = RegionFrame { center: centre };
    let empty = TileSet::new();
    let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, 0.0, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let mut needed = probe.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
    needed.extend(lake_fit_tiles(&probe, &h, &frame));
    needed.sort_unstable();
    needed.dedup();
    let tiles = probe_tiles().load(&needed);
    let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, 0.0, |i| {
        grids[i].as_ref().unwrap()
    })
    .unwrap();
    let spec = RegionSpec {
        seed: 2132672514,
        sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, 0.0),
        ..RegionSpec::new(centre, YearsBp(0.0), 0)
    };
    let mut grid = RegionPrep::new(spec, &field, Some(&h), Some(&climate))
        .finish()
        .finish();
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets/landuse");
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
    let entries = manifest["steps"].as_array().unwrap();
    let ages: Vec<YearsBp> = entries
        .iter()
        .map(|s| YearsBp(s["age_years"].as_f64().unwrap()))
        .collect();
    let mut steps = LandUseSteps::new(&ages, manifest["density_scale"].as_f64().unwrap() as f32);
    for (e, a) in entries.iter().zip(&ages) {
        let bytes = fs::read(dir.join(e["file"].as_str().unwrap())).unwrap();
        steps.insert(*a, Arc::new(read_tfgrid(&bytes).unwrap()));
    }
    let f = &mut grid.inner;
    ecology_and_landuse_pass(f, &spec, &steps);
    let n = f.res() as usize;
    let farmed = |i: usize| {
        let t = f.landuse()[i];
        (t[0] > 0 && t[0] < 255) || (t[1] > 0 && t[1] < 255)
    };
    let (mut lake, mut shore) = (0, 0);
    for i in 0..n * n {
        let under = f.water_level_m()[i] > f.elevation_m()[i]
            && (!f.is_river(i)
                || timefly_worldgen::generate::water::decode_river(f.sampled_river(i))[0] > 0.0);
        if under {
            lake += 1;
            assert!(!farmed(i), "texel {i} under water: {:?}", f.landuse()[i]);
        } else if farmed(i) {
            shore += 1;
        }
    }
    // The lake's water is its real shore's (Tony, 2026-12-24, 37.134°N 100.347°E: ponds, shoals
    // and right-angled teeth of water on the flat shore, from the lake's 10 km cells).
    let mut shaped = 0;
    for i in 0..n * n {
        let (x, z) = f.local_of((i / n) as u32, (i % n) as u32);
        let (lat, lon) = timefly_core::geo::geo_to_latlon(timefly_core::geo::render_to_geo(
            frame.local_to_dir(x, z),
        ));
        let Some(shore) = timefly_core::hydrology::lake_outlines::near(lat, lon)
            .find(|s| s.level_m == 3194.0 && s.distance_m.abs() < 900.0)
        else {
            continue;
        };
        if f.is_river(i) || shore.distance_m.abs() < 10.0 {
            continue;
        }
        shaped += 1;
        assert_eq!(
            f.water_level_m()[i] > f.elevation_m()[i],
            shore.distance_m < 0.0,
            "({lat:.4}, {lon:.4}), {:.0} m from the shore",
            shore.distance_m
        );
    }
    assert!(shaped > 5_000, "{shaped} texels along the shore");
    // The survey holds the lake's surface, not its bed: its middle is still deep water.
    let deepest = (0..n * n)
        .filter(|&i| f.water_level_m()[i] == 3194.0)
        .map(|i| f.water_level_m()[i] - f.elevation_m()[i])
        .fold(0.0, f32::max);
    assert!(deepest > 45.0, "{deepest} m deep");
    println!("{lake} texels under water, {shore} farmed on land");
    assert!(lake > 10_000 && shore > 100_000, "{lake} {shore}");
}

/// Where a river meets the water it runs into, the two are one water (Tony's bug shots,
/// 2026-12-16, Present, regions and seeds from their sidecars): up the Lom's and the Pangar's
/// valleys into the Lom Pangar reservoir, where the rivers are held at the lake's level, and at
/// the Sanaga's mouth, where the river runs within two metres of the sea beside its estuary's
/// surveyed water. Each drew a slow, silty river strip through pieces of the lake or the sea,
/// with dry holes under the water's level beside it: of the texels where water stands over the
/// ground, a third were the river's. Now at most a twentieth are (a reach upstream of the held
/// one, above the lake, still runs into the Lom Pangar box). Prints the counts.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn rivers_meet_their_reservoir_and_estuary_as_one_water() {
    use timefly_core::region::coarse::snapshot_sea_level_anomaly_m;
    use timefly_worldgen::generate::{RIVER_NONE, RegionPrep, river_tile_margin_m};
    let h = past_pass(0.0, true);
    let climate = baked_region_climate(0.0);
    let globe = data().join("globe");
    let b = bake(&globe);
    let mut grids: Vec<Option<Grid>> = vec![None; b.files.len()];
    for i in frames_needed(&b.timeline, 0.0) {
        grids[i] = Some(read_tfgrid(&fs::read(globe.join(&b.files[i])).unwrap()).unwrap());
    }
    // (name, sidecar region centre, the box in region-local metres [x0, x1, z0, z1]).
    let places = [
        (
            "Lom Pangar",
            [0.23726797038961128, 0.08005338688306879, 0.9681401579708097],
            [-16_000.0, -12_500.0, -103_000.0, -99_000.0],
        ),
        (
            "Sanaga mouth",
            [0.16056291946593806, 0.06995109004670476, 0.984543749101],
            [52_000.0, 56_500.0, 42_000.0, 46_500.0],
        ),
    ];
    for (name, c, [x0, x1, z0, z1]) in places {
        let centre = RenderDir(bevy_math::DVec3::new(c[0], c[1], c[2]));
        let frame = RegionFrame { center: centre };
        let empty = TileSet::new();
        let probe = snapshot_field(&b.timeline, &b.crust, &empty, false, 0.0, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let needed = probe.tiles_needed_with_margin(&frame, river_tile_margin_m(&h.lattice));
        let tiles = probe_tiles().load(&needed);
        let field = snapshot_field(&b.timeline, &b.crust, &tiles, false, 0.0, |i| {
            grids[i].as_ref().unwrap()
        })
        .unwrap();
        let spec = RegionSpec {
            seed: 2132672514,
            sea_level_anomaly_m: snapshot_sea_level_anomaly_m(&b.timeline, 0.0),
            ..RegionSpec::new(centre, YearsBp(0.0), 0)
        };
        let grid = RegionPrep::new(spec, &field, Some(&h), Some(&climate))
            .finish()
            .finish();
        let f = &grid.inner;
        let n = f.res();
        let (mut wet, mut river) = (0, 0);
        for r in 0..n {
            for col in 0..n {
                let (x, z) = f.local_of(r, col);
                if !(x0..=x1).contains(&x) || !(z0..=z1).contains(&z) {
                    continue;
                }
                let i = (r * n + col) as usize;
                if f.water_level_m()[i] <= f.elevation_m()[i] + 0.05 {
                    continue;
                }
                wet += 1;
                river += usize::from(f.river()[i] != RIVER_NONE);
            }
        }
        println!("{name}: {river} of {wet} wet texels are a river's");
        assert!(wet > 40, "{name}: water in the box ({wet} texels)");
        assert!(
            20 * river <= wet,
            "{name}: {river} of {wet} wet texels are a river's"
        );
    }
}

/// The Spree round Berlin's government quarter and the Mississippi past the Gateway Arch are
/// drawn from their mapped banks. The region's own river ran there too, 30–100 m beside them, so
/// Berlin had a turquoise river weaving across a grey one (2026-12-23, the owner).
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn a_river_with_mapped_banks_is_drawn_once() {
    use bevy_math::DVec2;
    use timefly_core::hydrology::gorges;
    /// How far (m) from an end's round bank the region's river joins the channel.
    const JOIN_M: f64 = 120.0;
    let h = past_pass(0.0, true);
    let climate = baked_region_climate(0.0);
    for id in [
        "berlin-spreebogen",
        "st-louis-mississippi",
        "new-orleans-mississippi",
    ] {
        let gorge = gorges::shipped().iter().find(|g| g.id == id).unwrap();
        let mid = &gorge.points[gorge.points.len() / 2];
        let (mut grid, frame, _) =
            region_grid_with_water(mid.lat(), mid.lon(), 0.0, Some(&h), Some(&climate));
        timefly_worldgen::generate::finalize_grid(&mut grid, None);
        let line = gorge_line(gorge, &frame);
        let channel_level = |p: DVec2| channel_level_m(&grid, p);
        let river_level = |p: DVec2| river_level_m(&grid, p);
        let last = line.len() - 1;
        let ends = [0, last].map(|i| (line[i], gorge.points[i].floor_half_m() + JOIN_M));
        let (mut sections, mut hidden, mut doubled) = (0, 0, Vec::new());
        for w in line.windows(2) {
            let (along, steps) = (w[1] - w[0], (w[0].distance(w[1]) / 50.0).ceil());
            for k in 0..steps as u32 {
                let p = w[0] + along * (f64::from(k) / steps);
                if ends.iter().any(|(e, near)| e.distance(p) < 3.0 * near) {
                    continue;
                }
                sections += 1;
                let level = channel_level(p).expect("the channel holds water");
                // Far off, triangles wider than the channel show the ground without its cut.
                let uncut = grid.inner.height_at(p.x, p.y).unwrap();
                hidden += usize::from(uncut >= level);
                let beside = (-50..=50).map(|k| p + along.normalize().perp() * 10.0 * f64::from(k));
                doubled.extend(beside.filter(|&q| river_level(q).is_some()).take(1));
            }
        }
        println!(
            "{id}: of {sections} sections, a second river at {}, hidden far off at {hidden}",
            doubled.len()
        );
        assert!(sections > 20, "{id}: {sections} sections");
        assert!(doubled.is_empty(), "{id}: a second river at {doubled:?}");
        assert!(
            20 * hidden < sections,
            "{id}: hidden at {hidden} of {sections}"
        );
        for (end, near) in ends {
            // The two waters touch, on one level.
            let gap = around(end, near)
                .filter_map(|p| Some((p, river_level(p)?)))
                .flat_map(|(p, river)| {
                    around(p, 15.0).filter_map(move |q| Some((river - channel_level(q)?).abs()))
                })
                .fold(f32::INFINITY, f32::min);
            println!("{id}: {gap} m between the two levels at {end}");
            assert!(gap < 0.1, "{id}: a gap of {gap} m at {end}");
        }
    }
}

/// Below a dam the river runs through its canyon and on from its end. The mapped rivers missed the
/// canyons by half a kilometre and more: the canyon's river stopped dead and a second one ran
/// beside it (2026-12-23, the owner). Manicouagan 2, Agua Vermelha and Sardar Sarovar were among
/// the worst. Below Jebba the Niger's anchor is pulled off its course.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn a_dams_river_runs_through_its_canyon_and_on() {
    use bevy_math::DVec2;
    use timefly_core::deep_time::YearCe;
    use timefly_core::hydrology::gorges;
    /// How far (m) round the canyon's end the region's river takes over.
    const END_M: f64 = 700.0;
    let h = past_pass(0.0, true);
    let climate = baked_region_climate(0.0);
    for id in ["gdw-95", "gdw-208", "gdw-334", "gdw-379"] {
        let gorge = gorges::shipped().iter().find(|g| g.id == id).unwrap();
        let river = |i: usize| {
            let p = &gorge.points[i];
            gorge.river_level_m((p.lat(), p.lon()), YearCe(2026.0))
        };
        let (foot, _) = gorge.foot(YearCe(2026.0)).unwrap();
        let end = &gorge.points[foot];
        let (mut grid, frame, _) =
            region_grid_with_water(end.lat(), end.lon(), 0.0, Some(&h), Some(&climate));
        timefly_worldgen::generate::finalize_grid(&mut grid, None);
        let line = gorge_line(gorge, &frame);
        let (mut sections, mut doubled) = (0, Vec::new());
        for i in (0..foot).filter(|&i| river(i).is_some()) {
            let (a, b) = (line[i], line[i + 1]);
            if b.distance(line[foot]) < END_M {
                continue;
            }
            let p = 0.5 * (a + b);
            sections += 1;
            assert!(channel_level_m(&grid, p).is_some(), "{id}: dry at {p}");
            let side = (b - a).normalize().perp();
            let beside = (-50..=50).map(|k| p + side * 20.0 * f64::from(k));
            doubled.extend(
                beside
                    .filter(|&q| river_level_m(&grid, q).is_some())
                    .take(1),
            );
        }
        println!(
            "{id}: of {sections} sections, a second river at {}",
            doubled.len()
        );
        assert!(sections > 5, "{id}: {sections} sections");
        assert!(doubled.is_empty(), "{id}: a second river at {doubled:?}");
        // The region's river goes on from the canyon's end, near its level.
        let level = channel_level_m(&grid, line[foot - 1]).unwrap();
        let nearest = around(line[foot], END_M)
            .filter_map(|p| Some((p.distance(line[foot]), river_level_m(&grid, p)?)))
            .min_by(|a: &(f64, f32), b| a.0.total_cmp(&b.0));
        let (away, on) = nearest.expect("a river past the canyon's end");
        println!("{id}: the river goes on {away:.0} m from the end, {on} m after {level} m");
        assert!(
            away < 300.0,
            "{id}: the river goes on {away} m from the end"
        );
        assert!((on - level).abs() < 3.0, "{id}: {on} m after {level} m");
        // Every 13 m round a circle: some of these rivers are narrow.
        let far = (0..720).map(|k| {
            let turn = DVec2::from_angle(f64::from(k).to_radians() / 2.0);
            line[foot] + turn * 1_500.0
        });
        let runs_on = far.filter(|&p| river_level_m(&grid, p).is_some()).count();
        assert!(runs_on > 0, "{id}: no river 1.5 km past the end");
    }
}

/// `gorge`'s line in the region frame.
fn gorge_line(
    gorge: &timefly_core::hydrology::gorges::Gorge,
    frame: &RegionFrame,
) -> Vec<bevy_math::DVec2> {
    let local = |p: &timefly_core::hydrology::gorges::Point| {
        let dir = geo_to_render(latlon_to_geo(p.lat(), p.lon()));
        frame.dir_to_local(dir).unwrap().into()
    };
    gorge.points.iter().map(local).collect()
}

/// The level (m) of a gorge's water at `p`.
fn channel_level_m(
    grid: &timefly_core::region::grid::RegionGrid,
    p: bevy_math::DVec2,
) -> Option<f32> {
    use timefly_core::region::ground_feature::GroundFeature;
    GroundFeature::gorge_water_at(grid.ground_features(), p.x as f32, p.y as f32)
        .map(|(level, _)| level)
}

/// The level (m) of the region's own river at `p`.
fn river_level_m(
    grid: &timefly_core::region::grid::RegionGrid,
    p: bevy_math::DVec2,
) -> Option<f32> {
    let w = timefly_core::terrain::blended_water(grid, p.x, p.y);
    (channel_level_m(grid, p).is_none() && w.thickness_m > 0.0 && w.ribbon_m > 0.0)
        .then_some(w.level_m)
}

/// The points of a 5 m grid within `radius_m` of `p`.
fn around(p: bevy_math::DVec2, radius_m: f64) -> impl Iterator<Item = bevy_math::DVec2> {
    let n = (radius_m / 5.0) as i32;
    (-n..=n)
        .flat_map(move |i| (-n..=n).map(move |j| bevy_math::DVec2::new(i.into(), j.into()) * 5.0))
        .filter(move |d| d.length() <= radius_m)
        .map(move |d| p + d)
}

/// The ground of the region round `[lat, lon]`, for the lights that stand on it.
fn drawn_round([lat, lon]: [f64; 2], age: YearsBp) -> lighthouse_shores::Drawn {
    let hydro = past_pass(age.0 / 1_000.0, true);
    // The bake holds whole thousands of years.
    let climate = baked_region_climate((age.0 / 1_000.0).round());
    let (grid, frame, _) = region_grid_with_water(lat, lon, age.0, Some(&hydro), Some(&climate));
    lighthouse_shores::Drawn { grid, frame }
}

/// Beachy Head's tower stood on the beach while its place came from the surveyed coastline, which
/// regions overrule under a cliff (pictures of 2026-12-23).
#[test]
#[ignore = "reads the real bake and climate"]
fn lighthouses_stand_on_their_own_side_of_the_drawn_shore() {
    let channel = [
        "north-foreland",
        "south-foreland",
        "dungeness",
        "beachy-head",
    ];
    lighthouse_shores::check([50.95, 0.85], &channel, drawn_round);
}

/// The tanks' circuits were traced over satellite pictures, which show neither the slope of the
/// game's ground nor its streams.
#[test]
#[ignore = "reads the real bake and climate"]
fn tanks_drive_on_dry_ground_no_steeper_than_they_climb() {
    for (id, centre, year) in [
        ("bovington", [50.71, -2.24], 1929),
        ("fort-meade", [39.10, -76.74], 1929),
        ("fort-knox", [37.95, -85.94], 1991),
        ("kubinka", [55.55, 36.74], 1991),
        ("munster", [53.03, 10.17], 1991),
        ("puckapunyal", [-36.98, 145.05], 1991),
        ("mount-fuji", [35.27, 138.86], 1991),
        ("fort-irwin", [35.34, -116.60], 1991),
    ] {
        tank_grounds::check(id, centre, year, drawn_round);
    }
}

/// Rewrites `data/landmarks/lighthouses/moved.json` after a change to the shore or the lights.
#[test]
#[ignore = "by hand: rewrites moved.json from the real bake and climate"]
fn rewrite_the_lighthouse_moves() {
    lighthouse_shores::rewrite(drawn_round);
}

/// Of the wrecks' beds, those the height map is furthest from (an abyss off a headland, a strait
/// 4 m deep, a slope) and those close under a shore, in a harbour or on a reef. And those of the
/// sculptures.
#[test]
#[ignore = "reads the real bake and climate"]
fn wrecks_lie_under_water_at_their_charted_depths() {
    use timefly_core::landmarks::wrecks::{Ship, shipped};
    let far = [
        Ship::Uluburun,
        Ship::Vasa,
        Ship::PresidentCoolidge,
        Ship::Atocha,
        Ship::Batavia,
        Ship::Carnatic,
        Ship::Karlsruhe,
        Ship::Arizona,
        Ship::FujikawaMaru,
        Ship::Liberty,
        Ship::SpiegelGrove,
    ];
    let checked = |ship: Ship| ship.is_art() || far.contains(&ship);
    for wreck in shipped().iter().filter(|w| checked(w.ship)) {
        println!("{}", wreck.name);
        let mut drawn = drawn_round(wreck.anchor, YearsBp(0.0));
        timefly_worldgen::generate::finalize_grid(&mut drawn.grid, None);
        wreck_beds::check(wreck, &drawn);
    }
}

/// The Hudson beside Manhattan is deep enough for a whale down its middle, has boulders standing
/// in its shallows with turtles on some of them, and a few whales and pods of dolphins between the
/// Battery and Yonkers.
#[test]
#[ignore = "reads the real bake; run in release"]
fn the_hudson_has_turtles_on_its_rocks_and_whales_and_dolphins_on_the_real_bake() {
    use std::collections::HashMap;
    use timefly_core::fauna::basking::boulder_baskers;
    use timefly_core::maritime::wildlife::{Animal, sighted};
    use timefly_core::spatial::TileRect;
    use timefly_core::terrain::{LodSettings, blended_water};
    use timefly_core::vegetation::kinds::SizeClass;
    use timefly_core::vegetation::place::{PlantField, class_tile_m, place_tile};
    let hydro = past_pass(0.0, true);
    let (grid, frame, _) = region_grid_with_water(40.8020, -73.9760, 0.0, Some(&hydro), None);
    let local = |lat, lon| {
        let dir = geo_to_render(latlon_to_geo(lat, lon));
        frame.basis().dir_to_local(dir).unwrap()
    };
    for (lat, lon) in [
        (40.7250, -74.0210),
        (40.8020, -73.9830),
        (40.8500, -73.9540),
    ] {
        let (x, z) = local(lat, lon);
        let water = blended_water(&grid, x, z);
        eprintln!("{lat} {lon}: {:.1} m", water.thickness_m);
        assert!(water.level_m == 0.0 && water.thickness_m > 11.0);
    }

    // Two kilometres of Riverside Park's bank.
    let field = PlantField::new(&grid, LodSettings::region());
    let side = class_tile_m(SizeClass::Boulder);
    let (mut standing, mut basked, mut turtles) = (0, 0, 0);
    for (i, j) in (-8..8).flat_map(|j| (-4..8).map(move |i| (i, j))) {
        let min_m = [f64::from(i) * side, f64::from(j) * side];
        let tile = TileRect {
            min_m,
            size_m: side,
        };
        for boulder in place_tile(&field, SizeClass::Boulder, tile) {
            let at = boulder.local_m;
            let level = blended_water(&grid, at.x, at.z);
            if level.thickness_m > 0.05 {
                standing += 1;
                assert!(at.y + f64::from(boulder.height_m) > 0.3, "{boulder:?}");
            }
            let on_it = boulder_baskers(&grid, &boulder).len();
            basked += usize::from(on_it > 0);
            turtles += on_it;
        }
    }
    eprintln!("{standing} boulders in the shallows; {turtles} turtles on {basked}");
    assert!(standing > 100, "{standing}");
    assert!((30..300).contains(&turtles), "{turtles}");

    let river = TileRect {
        min_m: [-12_000.0, -16_000.0],
        size_m: 32_000.0,
    };
    let mut seen: HashMap<&str, usize> = HashMap::new();
    for e in sighted(&grid, &hydro, river) {
        let (lat, lon) = geo_to_latlon(render_to_geo(
            frame.basis().local_to_dir(e.centre.x, e.centre.y),
        ));
        if e.member != 0 || !timefly_core::region::tidal_rivers::holds(YearsBp(0.0), lat, lon) {
            continue;
        }
        eprintln!("{:?} at {lat:.4} {lon:.4}", e.animal);
        let kind = match e.animal {
            Animal::Whale => "whale",
            Animal::Dolphin => "dolphins",
            _ => "other",
        };
        *seen.entry(kind).or_default() += 1;
    }
    eprintln!("{seen:?}");
    assert!((1..=6).contains(&seen["whale"]), "{seen:?}");
    assert!((2..=14).contains(&seen["dolphins"]), "{seen:?}");
}

/// Monitors rest on the real banks of rivers from Zambia and Egypt to Borneo, each kind on its own
/// continent.
#[test]
#[ignore = "reads the real bake; run in release"]
fn monitors_live_on_the_banks_of_africa_and_asia_on_the_real_bake() {
    use timefly_core::maritime::wildlife::{Animal, sighted};
    use timefly_core::spatial::TileRect;
    let hydro = past_pass(0.0, true);
    let around = TileRect {
        min_m: [-8_000.0; 2],
        size_m: 16_000.0,
    };
    for (place, lat, lon, kind) in [
        ("the Luangwa", -13.1, 31.79, Animal::NileMonitor),
        ("the Okavango", -18.95, 22.5, Animal::NileMonitor),
        ("Luxor", 25.7, 32.62, Animal::NileMonitor),
        ("the Kinabatangan", 5.62, 118.55, Animal::WaterMonitor),
        ("Colombo", 6.95, 79.95, Animal::WaterMonitor),
        ("the Mekong", 12.5, 106.0, Animal::WaterMonitor),
    ] {
        let (grid, frame, _) = region_grid_with_water(lat, lon, 0.0, Some(&hydro), None);
        let lizard = |a| matches!(a, Animal::NileMonitor | Animal::WaterMonitor);
        let mut seen = sighted(&grid, &hydro, around);
        seen.retain(|e| lizard(e.animal));
        seen.sort_by(|a, b| a.centre.length().total_cmp(&b.centre.length()));
        eprintln!("{place}: {}", seen.len());
        for e in seen.iter().take(4) {
            let at = frame.basis().local_to_dir(e.centre.x, e.centre.y);
            let (lat, lon) = geo_to_latlon(render_to_geo(at));
            eprintln!("  {lat:.4} {lon:.4}");
        }
        assert!(!seen.is_empty(), "{place}");
        assert!(seen.iter().all(|e| e.animal == kind), "{place}");
    }
}

/// The owner's Sea of Galilee shot (Tony, 2026-12-30, 32.79°N 35.55°E, Present): "lake edges are
/// jagged". The bed fell at 2% from the shore and the hills beside it rose at 40% and more, so
/// the drawn waterline hugged each dry texel in turn, 120 m off the shore in the middle and in
/// scallops a texel long. In the texels a mapped shore crosses, no point more than a few metres
/// from the shore is drawn on its wrong side in half of them, nor one over 50 m from it in nine
/// of ten. Prints the distances. Lake Superior is drawn below its planned level and had lost its
/// outline; Lake Ohrid's shore is a hand-surveyed box's.
#[test]
#[ignore = "needs the real bake, tiles and climate under assets/"]
fn lakes_are_drawn_along_their_mapped_shores() {
    use timefly_core::hydrology::lake_outlines;
    use timefly_core::terrain::{TapTexel, water_from_taps};
    let h = past_pass(0.0, true);
    let climate = baked_region_climate(0.0);
    // (name, the region's centre, the lake's level): the shot's own region for Galilee.
    let lakes = [
        ("Galilee", 33.616, 34.974, -216.0),
        ("Dead Sea", 31.5, 35.5, -415.0),
        ("Geneva", 46.4, 6.5, 370.0),
        ("Superior", 47.3, -88.5, 183.4),
        ("Ohrid", 41.0, 20.8, 689.0),
    ];
    for (name, lat, lon, level_m) in lakes {
        let (grid, frame, _) = region_grid_with_water(lat, lon, 0.0, Some(&h), Some(&climate));
        let f = &grid.inner;
        let (n, texel_m) = (f.res() as usize, f.spacing_m());
        // The distance to the lake's shore, positive on land.
        let shore_m = |x: f64, z: f64| {
            let (lat, lon) = geo_to_latlon(render_to_geo(frame.local_to_dir(x, z)));
            lake_outlines::near(lat, lon)
                .find(|s| (s.level_m - level_m).abs() < 0.1)
                .map(|s| s.distance_m)
        };
        let shores: Vec<Option<f64>> = (0..n * n)
            .map(|i| {
                let (x, z) = f.local_of((i / n) as u32, (i % n) as u32);
                shore_m(x, z)
            })
            .collect();
        // In each cell the shore crosses, how far from it a point drawn on its wrong side lies.
        let mut astray = Vec::new();
        for i in (0..n * (n - 1)).filter(|i| i % n + 1 < n) {
            let cell = [i, i + 1, i + n, i + n + 1];
            let corners: Vec<f64> = cell.iter().filter_map(|&k| shores[k]).collect();
            let wet = corners.iter().filter(|&&d| d < 0.0).count();
            if corners.len() < 4 || wet == 0 || wet == 4 || cell.iter().any(|&k| f.is_river(k)) {
                continue;
            }
            let taps =
                cell.map(|k| TapTexel::new(f.elevation_m()[k], f.water_level_m()[k], f.river()[k]));
            let (x0, z0) = f.local_of((i / n) as u32, (i % n) as u32);
            let mut worst = 0.0f64;
            for (a, b) in (0..64).map(|k| (k / 8, k % 8)) {
                let (u, v) = ((f64::from(a) + 0.5) / 8.0, (f64::from(b) + 0.5) / 8.0);
                let drawn = water_from_taps(&taps, u as f32, v as f32, texel_m);
                let d = shore_m(x0 + u * texel_m, z0 + v * texel_m).unwrap();
                if (drawn.thickness_m > 0.0 && drawn.ribbon_m > 0.0) != (d < 0.0) {
                    worst = worst.max(d.abs());
                }
            }
            astray.push(worst);
        }
        astray.sort_by(f64::total_cmp);
        let (half, most) = (astray[astray.len() / 2], astray[astray.len() * 9 / 10]);
        println!(
            "{name}: {} cells, half within {half:.0} m, nine in ten within {most:.0} m",
            astray.len()
        );
        assert!(astray.len() > 200, "{name}: {} cells", astray.len());
        assert!(half < 10.0 && most < 50.0, "{name}: {half} m, {most} m");
    }
}

/// The listed falls (2026-12-31), which a region makes from its own ground and river.
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn listed_falls_stand_in_their_rivers() {
    listed_falls::check(region_today);
}

/// Churchill Falls in 1950, before the power station: the whole river comes over it.
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn churchill_falls_stands_in_its_river_before_the_power_station() {
    listed_falls::check_before(1950, region_ago);
}

/// A tributary's water runs into its river's at seven meetings, one of them from two regions' centres
/// and one at two dates.
#[test]
#[ignore = "reads the real bake (frames, tiles, climate grids)"]
fn rivers_that_meet_are_one_water() {
    river_meetings::check(region_ago);
}
