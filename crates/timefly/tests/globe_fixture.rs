//! The two-plate render fixture: the committed tiny bake (`tests/assets/data/globe`). Plate 101
//! (lat −30..30, lon −60..−10 today) turns 40° east about the pole by 540 Ma and plate 202
//! (lon 0..50) stays put, so at 540 Ma they overlap over lon 0..30 and leave an ocean gap over
//! lon −60..−20 behind plate 101.
//!
//! The CPU tests run the plate patches' selection and the CPU reference of the shader rules over
//! the bake.
//! The ignored GPU test renders the same fixture through the real shader path, headless:
//! `cargo test -p timefly --test globe_fixture -- --ignored`.

use std::fs;
use std::path::PathBuf;

use bevy::math::{Quat, Vec3};
use timefly_core::formats::{Grid, read_tfgrid, read_tfplates, read_tfrot};
use timefly_core::geo::{RenderDir, geo_to_render, latlon_to_geo};
use timefly_core::geodynamics::{CrustModel, PlateId, PlateIndex};
use timefly_core::globe::{
    DeepSampling, FrameSample, PlateRotations, RenderedSurface, plate_rotations, rendered_surface,
    source_id_ranks,
};
use timefly_core::surface::{FrameSelection, Timeline};

use timefly::globe::material::{piece_world_dir, plate_gpu_data};
use timefly::globe::mesh::{PIECE_DEPTH_COMPARE, later_draw_wins_ties};
use timefly::globe::patches::plate_draw_order;
use timefly_core::globe::lod::GlobeLod;
use timefly_core::globe::plate_lod::{
    PlateCoverage, PlatesAt, footprint_lists, select_plate_patches,
};

fn globe_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/assets/data/globe")
}

struct Tiny {
    crust: CrustModel,
    timeline: Timeline,
    /// Frame grids by frame index (CPU copies; the app keeps only GPU images).
    grids: Vec<Grid>,
}

fn tiny() -> Tiny {
    tiny_at(&globe_dir())
}

fn tiny_at(dir: &std::path::Path) -> Tiny {
    let manifest: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join("manifest.json")).unwrap()).unwrap();
    let footprints = read_tfplates(&fs::read(dir.join("plates.tfplates")).unwrap()).unwrap();
    let rotations = read_tfrot(&fs::read(dir.join("rotations.tfrot")).unwrap()).unwrap();
    let crust = CrustModel::new(rotations, footprints).unwrap();
    let frames = manifest["frames"].as_array().unwrap();
    let metas = frames
        .iter()
        .enumerate()
        .map(|(i, f)| timefly_core::surface::FrameMeta {
            age_myr: f["age_myr"].as_f64().unwrap(),
            source: match f["source"].as_str().unwrap() {
                "ice6g" => timefly_core::surface::FrameSource::Ice6g,
                _ => timefly_core::surface::FrameSource::PaleoDem {
                    source_rotation_age_myr: f["source_rotation_age_myr"].as_f64().unwrap(),
                },
            },
            image_slot: i as u32,
        })
        .collect();
    let curve = manifest["sea_level_curve"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| (k[0].as_f64().unwrap(), k[1].as_f64().unwrap()))
        .collect();
    let timeline = Timeline::new(metas, curve).unwrap();
    let grids = frames
        .iter()
        .map(|f| read_tfgrid(&fs::read(dir.join(f["file"].as_str().unwrap())).unwrap()).unwrap())
        .collect();
    Tiny {
        crust,
        timeline,
        grids,
    }
}

fn dir(lat: f64, lon: f64) -> RenderDir {
    geo_to_render(latlon_to_geo(lat, lon))
}

/// Seamless bilinear elevation and coverage (channels R and G), as the GPU filters the frame.
fn sample(grid: &Grid, d: RenderDir) -> FrameSample {
    let (mut elevation_m, mut coverage) = (0.0, 0.0);
    for ((face, col, row), w) in timefly_core::cube::bilinear_taps(d, grid.height) {
        elevation_m += w * f64::from(grid.texel_f32(face as usize, row, col, 0));
        coverage += w * f64::from(grid.texel_f32(face as usize, row, col, 1));
    }
    FrameSample {
        elevation_m,
        covered: coverage > 0.5,
    }
}

impl Tiny {
    fn sampling(&self, age_myr: f64) -> DeepSampling {
        match self.timeline.select_frames(age_myr) {
            FrameSelection::Deep(d) => DeepSampling::from_bracket(&self.timeline, age_myr, &d),
            other => panic!("expected a deep selection at {age_myr}, got {other:?}"),
        }
    }

    fn surface(&self, age_myr: f64, d: RenderDir) -> RenderedSurface {
        let sampling = self.sampling(age_myr);
        let plates = self.crust.rotations().plate_ids.len() as u32;
        let rotations: Vec<PlateRotations> = (0..plates)
            .map(|p| plate_rotations(self.crust.rotations(), PlateIndex(p), &sampling))
            .collect();
        let frames = sampling.endpoints.map(|e| e.frame);
        rendered_surface(&self.crust, d, &sampling, &rotations, |e, d| {
            sample(&self.grids[frames[e]], d)
        })
    }

    fn plate_index(&self, id: u32) -> PlateIndex {
        self.crust.rotations().index_of(PlateId(id)).unwrap()
    }
}

fn land_of(s: RenderedSurface) -> Option<u32> {
    match s {
        RenderedSurface::Land { plate_id, .. } => Some(plate_id.0),
        RenderedSurface::GapLand { .. } => Some(0),
        RenderedSurface::Ocean => None,
    }
}

#[test]
fn tiny_bake_draws_its_plates_lowest_source_id_last() {
    let t = tiny();
    let ranks = source_id_ranks(t.crust.rotations());
    let order = plate_draw_order(&ranks);
    let rank_order: Vec<u32> = order.iter().map(|p| ranks[p.0 as usize]).collect();
    // A later primitive wins exact depth ties, so ranks must not increase along the draw.
    assert!(later_draw_wins_ties(PIECE_DEPTH_COMPARE));
    assert!(
        rank_order.windows(2).all(|w| w[0] >= w[1]),
        "stable draw order, lowest source ID last"
    );
    // Both plates draw patches, plate 101's after plate 202's.
    let lists = footprint_lists(t.crust.footprints());
    let coverage = PlateCoverage::new(t.crust.footprints(), &lists);
    let sampling = t.sampling(0.03);
    let current: Vec<_> = (0..ranks.len() as u32)
        .map(|p| plate_rotations(t.crust.rotations(), PlateIndex(p), &sampling).current)
        .collect();
    let mut patches = Vec::new();
    select_plate_patches(
        bevy::math::DVec3::Z * (3.0 * timefly_core::globe::EARTH_RADIUS_KM),
        &PlatesAt {
            order: &order,
            current: &current,
            age: &coverage.at_age(&lists.lists, 0.03),
        },
        &coverage,
        &GlobeLod::standard(),
        true,
        &mut patches,
    );
    let p101 = t.plate_index(101);
    let p202 = t.plate_index(202);
    let first_101 = patches.iter().position(|p| p.plate == p101).unwrap();
    let last_202 = patches.iter().rposition(|p| p.plate == p202).unwrap();
    assert!(last_202 < first_101, "the lower source ID draws last");
}

#[test]
fn present_day_plates_sit_on_their_source_coasts() {
    let t = tiny();
    assert_eq!(land_of(t.surface(0.03, dir(0.0, -35.0))), Some(101));
    assert_eq!(land_of(t.surface(0.03, dir(0.0, 25.0))), Some(202));
    assert_eq!(land_of(t.surface(0.03, dir(0.0, 120.0))), None);
}

#[test]
fn rift_moves_plates_rigidly_fills_the_gap_and_resolves_the_overlap() {
    let t = tiny();
    // Plate 101 moved 40 deg east; plate 202 stayed.
    assert_eq!(
        land_of(t.surface(540.0, dir(0.0, 5.0))),
        Some(101),
        "101 now covers lon 5"
    );
    assert_eq!(
        land_of(t.surface(540.0, dir(0.0, 40.0))),
        Some(202),
        "202 still alone at lon 40"
    );
    // Behind plate 101 the ocean shell shows.
    assert_eq!(
        land_of(t.surface(540.0, dir(0.0, -45.0))),
        None,
        "the rift gap is ocean"
    );
    // The overlap (lon 0..30): equal source land on both; the lower source ID wins the tie.
    assert_eq!(land_of(t.surface(540.0, dir(0.0, 15.0))), Some(101));

    // The pieces themselves: plate 101's vertices turn 40 deg about the pole, 202's do not.
    let sampling = t.sampling(540.0);
    let gpu = plate_gpu_data(&t.crust, &sampling);
    let p = dir(10.0, -35.0).0.as_vec3();
    let moved = piece_world_dir(&gpu[t.plate_index(101).0 as usize], p);
    let expected = Quat::from_rotation_y(40f32.to_radians()) * p;
    assert!((moved - expected).length() < 1e-3, "{moved} vs {expected}");
    let still = piece_world_dir(&gpu[t.plate_index(202).0 as usize], p);
    assert!((still - p).length() < 1e-5);
}

/// Writes a `.tfplates` (the format `read_tfplates` reads).
fn write_tfplates(path: &std::path::Path, fp: &timefly_core::geodynamics::PlateFootprints) {
    let mut raw = Vec::new();
    for o in &fp.offsets {
        raw.extend_from_slice(&o.to_le_bytes());
    }
    for e in &fp.entries {
        raw.extend_from_slice(&e.plate_index.0.to_le_bytes());
        raw.extend_from_slice(&e.younger_myr.to_le_bytes());
        raw.extend_from_slice(&e.older_myr.to_le_bytes());
    }
    let z =
        ruzstd::encoding::compress_to_vec(&raw[..], ruzstd::encoding::CompressionLevel::Fastest);
    let mut out = b"TFPLAT01".to_vec();
    out.extend_from_slice(&fp.cube_size.to_le_bytes());
    out.extend_from_slice(&(fp.entries.len() as u32).to_le_bytes());
    out.extend_from_slice(&(z.len() as u32).to_le_bytes());
    out.extend_from_slice(&z);
    fs::write(path, out).unwrap();
}

/// Rewrites a `.tfgrid` with `edit` applied to its (R, G) texels, keeping its header.
fn edit_tfgrid(path: &std::path::Path, edit: impl Fn(f32) -> f32) {
    let bytes = fs::read(path).unwrap();
    let grid = read_tfgrid(&bytes).unwrap();
    let mut data = grid.data.clone();
    for (i, word) in data.as_chunks_mut::<2>().0.iter_mut().enumerate() {
        if i % usize::from(grid.channels) == 0 {
            let v = half::f16::from_le_bytes(*word).to_f32();
            *word = half::f16::from_f32(edit(v)).to_le_bytes();
        }
    }
    let z =
        ruzstd::encoding::compress_to_vec(&data[..], ruzstd::encoding::CompressionLevel::Fastest);
    let mut out = bytes[..20].to_vec();
    out.extend_from_slice(&(z.len() as u32).to_le_bytes());
    out.extend_from_slice(&z);
    fs::write(path, out).unwrap();
}

/// A variant of the tiny bake:
/// - plate 101's cells north of the equator expire at 250 Ma, so at 200 Ma they draw with only
///   their younger endpoint (0 Ma) available and at 300 and 400 Ma they are hidden;
/// - plate 202's flat 300 m land (and the 540 Ma overlap, also 300 m) is raised to 1500 m, so
///   between frames plate 202 (higher source ID) has the higher land in the overlap and must
///   win, while at 540 Ma both plates sample the same 1500 m and tie (lower ID wins).
fn tiny_with_expiry() -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("globe_fixture-expiry-{}", std::process::id()));
    let globe = root.join("data/globe");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(globe.join("frames")).unwrap();
    for entry in fs::read_dir(globe_dir().join("frames")).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), globe.join("frames").join(entry.file_name())).unwrap();
    }
    for f in ["manifest.json", "rotations.tfrot"] {
        fs::copy(globe_dir().join(f), globe.join(f)).unwrap();
    }
    let t = tiny();
    let p101 = t.plate_index(101);
    let mut fp = t.crust.footprints().clone();
    let n = fp.cube_size;
    for cell in 0..fp.offsets.len() - 1 {
        let face = timefly_core::cube::CubeFace::ALL[cell / (n * n) as usize];
        let within = (cell % (n * n) as usize) as u32;
        let centre = timefly_core::cube::texel_center_dir(face, within % n, within / n, n);
        if centre.0.y > 0.0 {
            for e in &mut fp.entries[fp.offsets[cell] as usize..fp.offsets[cell + 1] as usize] {
                if e.plate_index == p101 {
                    e.older_myr = 250.0;
                }
            }
        }
    }
    write_tfplates(&globe.join("plates.tfplates"), &fp);
    for frame in ["f0001.tfgrid", "f0002.tfgrid"] {
        edit_tfgrid(&globe.join("frames").join(frame), |v| {
            if (280.0..=320.0).contains(&v) {
                v + 1200.0
            } else {
                v
            }
        });
    }
    root
}

impl Tiny {
    /// The plates with visible land at an era direction, as `(plate index, land m)`.
    fn land_candidates(&self, age_myr: f64, d: RenderDir) -> Vec<(u32, f64)> {
        let sampling = self.sampling(age_myr);
        let frames = sampling.endpoints.map(|e| e.frame);
        let mut out = Vec::new();
        self.crust.resolve(d, age_myr, |c| {
            let rotations = plate_rotations(self.crust.rotations(), c.plate_index, &sampling);
            if let Some(land) = timefly_core::globe::plate_land_m(
                self.crust.footprints(),
                c.plate_index,
                &rotations,
                c.plate_fixed_dir,
                &sampling,
                |e, d| sample(&self.grids[frames[e]], d).elevation_m,
            ) {
                out.push((c.plate_index.0, land));
            }
            None
        });
        out
    }
}

/// Lat/lon grid directions (render frame) over the fixture's plates.
fn grid_dirs(step_deg: f64) -> Vec<Vec3> {
    let mut out = Vec::new();
    let mut lat = -56.0;
    while lat <= 56.0 {
        let mut lon = -80.0;
        while lon <= 70.0 {
            out.push(dir(lat, lon).0.as_vec3());
            lon += step_deg;
        }
        lat += step_deg;
    }
    out
}

/// Renders the fixture (with expiring cells) headless through the real shaders and compares the
/// shader's result with the CPU reference, direction by direction: in the verification view
/// (winning plate or ocean) at four ages covering the sea-level bridge frame, distinct blended
/// endpoints with per-endpoint availability, expired-cell hiding and the overlap tie; and in the
/// painterly view (land/water via `classify`) at two ages. Needs a GPU adapter.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn shader_matches_the_cpu_reference_on_the_two_plate_fixture() {
    use timefly::globe::capture::{
        CaptureSession, ParityStats, compare_mask_with_reference, compare_with_reference,
    };
    let root = tiny_with_expiry();
    let t = tiny_at(&root.join("data/globe"));
    let p101 = t.plate_index(101).0;
    let p202 = t.plate_index(202).0;
    let cpu_plate = |age: f64| {
        let t = &t;
        move |d: Vec3| match t.surface(age, RenderDir(d.as_dvec3().normalize())) {
            RenderedSurface::Land { plate_id, .. } => {
                Some(t.crust.rotations().index_of(plate_id).unwrap().0)
            }
            RenderedSurface::GapLand { .. } => Some(timefly::globe::capture::GAP_LAND_ID),
            RenderedSurface::Ocean => None,
        }
    };
    // 0.6 of a footprint cell at cube size 8: covers nearest (CPU) vs bilinear (GPU) sampling,
    // and leaves the overlaps' interiors comparable.
    let tolerance = (0.6 * 90.0f32 / 8.0).to_radians();
    let max_angle = 60f32.to_radians();
    let dirs = grid_dirs(1.0);
    let distance = 3.0 * timefly_core::globe::EARTH_RADIUS_KM;

    // The cases the ages are meant to exercise hold in the CPU reference.
    let north101 = dir(20.0, -35.0).0.as_vec3();
    assert_eq!(cpu_plate(0.03)(north101), Some(p101));
    // Expired: plate 101 is hidden (the shell may show frame land or ocean there).
    assert_ne!(
        cpu_plate(300.0)(dir(20.0, -10.0).0.as_vec3()),
        Some(p101),
        "expired, hidden"
    );
    assert_eq!(cpu_plate(300.0)(dir(-20.0, -10.0).0.as_vec3()), Some(p101));
    assert_eq!(
        cpu_plate(540.0)(dir(-10.0, 15.0).0.as_vec3()),
        Some(p101),
        "overlap tie"
    );
    assert_eq!(
        cpu_plate(400.0)(dir(-15.0, 8.0).0.as_vec3()),
        Some(p202),
        "higher land beats the lower source ID"
    );

    let mut session = CaptureSession::new(&root, (480, 480), true).expect("session");
    let mut total = ParityStats::default();
    let mut ties_compared = 0;
    let mut higher_id_wins_compared = 0;
    for age_myr in [0.03, 200.0, 300.0, 400.0, 540.0] {
        let shot = session
            .shoot(
                timefly_core::deep_time::YearsBp::from_myr(age_myr),
                (0.0, -10.0),
                distance,
            )
            .expect("capture");
        let stats = compare_with_reference(
            &shot,
            dirs.iter().copied(),
            cpu_plate(age_myr),
            tolerance,
            max_angle,
        );
        println!(
            "{age_myr} Ma: compared {}, plate agree {}, near boundary {}, unreadable {}, mismatches {:?}",
            stats.compared,
            stats.plate_agree,
            stats.near_boundary,
            stats.unreadable,
            stats.mismatches
        );
        if let Ok(out) = std::env::var("GLOBE_FIXTURE_SHOTS") {
            shot.save_png(&PathBuf::from(out).join(format!("ids-{age_myr}.png")))
                .unwrap();
            for (d, _, _) in &stats.mismatches {
                let around: Vec<_> = (-2..=2)
                    .map(|k| shot.pixel_at(*d + Vec3::new(0.004 * k as f32, 0.0, 0.0)))
                    .collect();
                println!("mismatch {d}: along x {around:?}, p101 {p101} p202 {p202}");
            }
        }
        assert!(
            stats.compared > 150,
            "{age_myr} Ma: too few comparable directions"
        );
        assert!(
            stats.mismatches.is_empty(),
            "{age_myr} Ma: {:?}",
            stats.mismatches
        );
        // Both plates and the ocean were actually compared.
        let seen = |want: Option<u32>| {
            dirs.iter().any(|&d| {
                d.angle_between(shot.view_dir()) < max_angle && cpu_plate(age_myr)(d) == want
            })
        };
        assert!(seen(Some(p101)) && seen(None), "{age_myr} Ma");
        if age_myr != 300.0 {
            assert!(seen(Some(p202)), "{age_myr} Ma");
        }
        for &d in &stats.compared_dirs {
            let c = t.land_candidates(age_myr, RenderDir(d.as_dvec3().normalize()));
            if c.len() == 2 {
                let (a, b) = (c[0], c[1]);
                if age_myr == 540.0 && a.1 == b.1 {
                    ties_compared += 1;
                }
                let winner = if a.1 >= b.1 { a } else { b };
                if winner.0 == p202 && a.1 != b.1 {
                    higher_id_wins_compared += 1;
                }
            }
        }
        total.add(&stats);
    }
    println!(
        "verification view total: {} compared, {} agree; exact ties compared at 540 Ma: \
         {ties_compared}; overlaps won by the higher land of the higher source ID: \
         {higher_id_wins_compared}",
        total.compared, total.plate_agree
    );
    assert!(
        ties_compared >= 20,
        "exact-tie overlap directions actually compared"
    );
    assert!(
        higher_id_wins_compared >= 10,
        "higher-land-wins overlap directions compared"
    );
    drop(session);

    let mut session = CaptureSession::new(&root, (480, 480), false).expect("session");
    for age_myr in [200.0, 540.0] {
        let shot = session
            .shoot(
                timefly_core::deep_time::YearsBp::from_myr(age_myr),
                (0.0, -10.0),
                distance,
            )
            .expect("capture");
        let cpu = cpu_plate(age_myr);
        let stats = compare_mask_with_reference(
            &shot,
            dirs.iter().copied(),
            |d| cpu(d).is_some(),
            tolerance,
            // The atmosphere rim tints water toward the limb, so colours are only read
            // head-on.
            45f32.to_radians(),
        );
        println!(
            "painterly {age_myr} Ma: compared {}, mask agree {}, mismatches {:?}",
            stats.compared, stats.mask_agree, stats.mismatches
        );
        assert!(stats.compared > 150);
        assert!(
            stats.mismatches.is_empty(),
            "{age_myr} Ma: {:?}",
            stats.mismatches
        );
    }
}

/// The tiny bake with an overview whose sea floor lies 500 m down everywhere, where the frames'
/// own lies at 3,500 m.
fn tiny_with_shallow_overview() -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("globe_fixture-sea-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("data/globe/frames")).unwrap();
    fs::create_dir_all(root.join("data/tiles")).unwrap();
    for f in [
        "globe/manifest.json",
        "globe/plates.tfplates",
        "globe/rotations.tfrot",
        "globe/frames/f0000.tfgrid",
        "globe/frames/f0001.tfgrid",
        "globe/frames/f0002.tfgrid",
        "tiles/overview.tfgrid",
    ] {
        let source = globe_dir().join("..").join(f);
        fs::copy(source, root.join("data").join(f)).unwrap();
    }
    edit_tfgrid(&root.join("data/tiles/overview.tfgrid"), |_| -500.0);
    // No tiles: the overview alone draws the detail.
    fs::write(
        root.join("data/tiles/manifest.json"),
        r#"{"version": 1, "tile_deg": 5, "samples": 301, "tiles": []}"#,
    )
    .unwrap();
    root
}

/// Close up, the sea takes its tint from the detailed sea floor near land and far from it alike.
/// The frames' land fraction runs from 0.70 at 58° W to 0 at 69.4° W along the equator; the
/// detail used to stop dead there, which drew the frames' one-degree cells as jagged steps in
/// the sea. Needs a GPU adapter.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn the_sea_keeps_its_depth_where_the_land_fraction_ends() {
    use timefly::globe::capture::CaptureSession;
    let root = tiny_with_shallow_overview();
    let mut session = CaptureSession::new(&root, (480, 480), false).expect("session");
    let shot = session
        .shoot(
            timefly_core::deep_time::YearsBp(0.0),
            (0.0, -69.4),
            timefly_core::globe::EARTH_RADIUS_KM + 900.0,
        )
        .expect("capture");
    if let Ok(out) = std::env::var("GLOBE_FIXTURE_SHOTS") {
        shot.save_png(&PathBuf::from(out).join("sea.png")).unwrap();
    }
    let brightness = |lon: f64| {
        let rows = [-0.5, -0.25, 0.0, 0.25, 0.5];
        let sum: f64 = rows
            .iter()
            .map(|&lat| {
                let px = shot.pixel_at(dir(lat, lon).0.as_vec3()).expect("in view");
                f64::from(px[1]) + f64::from(px[2])
            })
            .sum();
        sum / rows.len() as f64
    };
    let row: Vec<(f64, f64)> = (0..=24)
        .map(|i| -72.4 + 0.25 * f64::from(i))
        .map(|lon| (lon, brightness(lon)))
        .collect();
    let low = row.iter().map(|r| r.1).fold(f64::INFINITY, f64::min);
    let high = row.iter().map(|r| r.1).fold(0.0, f64::max);
    // The brush noise and the light's slow change across the view stay well inside this.
    assert!(high < 1.12 * low, "the sea changes tint: {row:?}");
}
