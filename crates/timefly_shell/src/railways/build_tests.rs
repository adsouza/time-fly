//! The track build end to end on a synthetic region: edges in the tile format go through
//! `Build::collect`, `advance` lays their strips (`Build::strip`), and the railway systems run in
//! a headless app.
use super::*;
use crate::terrain::tests::scene::{self as test_scene, scene_app};

const LAT: f64 = 38.5;
const LON: f64 = -98.5;

/// Rolling ground: a 30 m swell every 2.5 km east to west, rising 10 m per km to the north.
fn hills(x: f64, z: f64) -> f32 {
    (200. + 30. * (x / 400.).sin() - 0.01 * z) as f32
}

fn region(year: i32, height: impl Fn(f64, f64) -> f32) -> Arc<RegionGrid> {
    test_scene::region(LAT, LON, year, height)
}

/// One edge in the tile format, from `a` to `b` (lat, lon), dated `start..end` (or modern with
/// a survey word when `start` is 0), relative to `cell`.
fn edge(cell: Cell, a: [f64; 2], b: [f64; 2], start: u16, word: u16) -> [u8; 12] {
    edge_in(cell, a, b, start, word, 1e-5)
}

/// [`edge`] with coordinates in `unit` degrees (streetcar tiles use 5e-6).
fn edge_in(cell: Cell, a: [f64; 2], b: [f64; 2], start: u16, word: u16, unit: f64) -> [u8; 12] {
    let off = |v: f64, base: f64| (((v - base) / unit).round() as i16).to_le_bytes();
    let mut e = [0u8; 12];
    e[0..2].copy_from_slice(&off(a[1], cell.lon));
    e[2..4].copy_from_slice(&off(a[0], cell.lat));
    e[4..6].copy_from_slice(&off(b[1], cell.lon));
    e[6..8].copy_from_slice(&off(b[0], cell.lat));
    e[8..10].copy_from_slice(&start.to_le_bytes());
    e[10..12].copy_from_slice(&word.to_le_bytes());
    e
}

/// The cell holding the region's centre.
fn centre_cell() -> Cell {
    nearby(LAT, LON, 0.)
        .into_iter()
        .find(|c| {
            (LAT - c.lat).abs() < 0.1 && (LON - c.lon).abs() < 0.1 && c.lat <= LAT && c.lon <= LON
        })
        .unwrap()
}

/// Runs `advance` to the end, returning how many frames it took.
fn finish(build: &mut Build, scene: &TerrainScene, center: DVec2) -> usize {
    (1..=10_000)
        .find(|_| {
            build.advance(
                &scene.grid,
                &scene.settings,
                center,
                crate::scene::SHORE_HEIGHT_M,
            )
        })
        .unwrap()
}

/// Points, indices, structure vertices, piers, and the sum of the track points (rounded).
fn fingerprint(mut build: Build) -> (usize, usize, usize, usize, i64) {
    let sum: f64 = build
        .points
        .iter()
        .map(|p| f64::from(p[0]) + 3. * f64::from(p[1]) + 7. * f64::from(p[2]))
        .sum();
    let structure = std::mem::take(&mut build.structures)
        .mesh()
        .map_or(0, |m| m.count_vertices());
    (
        build.points.len(),
        build.indices.len(),
        structure,
        build.piers.len(),
        (sum * 10.).round() as i64,
    )
}

fn build_of(
    year: i32,
    height: impl Fn(f64, f64) -> f32,
    edges: &[([u8; 12], u8)],
    tram: bool,
) -> Build {
    let grid = region(year, height);
    let app = scene_app(&grid);
    let scene = app.world().resource::<TerrainScene>();
    let cell = centre_cell();
    let data: Vec<u8> = edges.iter().flat_map(|(e, _)| *e).collect();
    let classes: Vec<u8> = edges.iter().map(|(_, c)| *c).collect();
    let mut build = Build::default();
    let cfg = config();
    if tram {
        build.collect::<true>(
            &scene.grid,
            DVec2::ZERO,
            CalendarYear(year),
            cell,
            &data,
            &classes,
            &cfg,
        );
    } else {
        build.collect::<false>(
            &scene.grid,
            DVec2::ZERO,
            CalendarYear(year),
            cell,
            &data,
            &classes,
            &cfg,
        );
    }
    finish(&mut build, scene, DVec2::ZERO);
    build
}

/// A line across the region's centre, west to east, 6 km long.
fn across(cell: Cell, start: u16, word: u16) -> [u8; 12] {
    edge(cell, [LAT, LON - 0.035], [LAT, LON + 0.035], start, word)
}

#[test]
fn a_dated_line_over_rolling_ground_is_laid_as_one_strip() {
    let cell = centre_cell();
    let build = build_of(
        1929,
        hills,
        &[(across(cell, 1900, 2000), traffic::LIGHT_RAIL)],
        false,
    );
    let (points, indices, structure, piers, sum) = fingerprint(build);
    eprintln!("dated: {:?}", (points, indices, structure, piers, sum));
    assert!(points > 100 && points % 2 == 0, "{points}");
    assert_eq!(indices, (points - 2) * 3);
}

#[test]
fn a_dated_raised_line_runs_above_its_street_on_columns_or_arches() {
    let cell = centre_cell();
    let height = |build: &Build| {
        let near = build
            .points
            .iter()
            .min_by(|a, b| a[0].hypot(a[2]).total_cmp(&b[0].hypot(b[2])));
        near.unwrap()[1]
    };
    let line = |class, start| {
        let year = if start == 0 {
            timefly_core::deep_time::PRESENT_YEAR_CE
        } else {
            1900
        };
        let end = if start == 0 { 0 } else { 1950 };
        build_of(
            year,
            |_, _| 100.,
            &[(across(cell, start, end), class)],
            false,
        )
    };
    let ground = line(1, 1878);
    let raised = line(1 | traffic::ELEVATED, 1878);
    let rise = height(&raised) - height(&ground);
    assert!((rise - 6.).abs() < 0.2, "{rise}");
    assert!(ground.piers.is_empty());
    let columns: usize = raised.piers.values().map(|g| g.supports_len()).sum();
    // The 6 km line is laid in panels of at most 10 m, each with its column.
    assert!(columns >= 600, "{columns}");
    let arches = line(1 | traffic::ARCHES, 1878);
    let rise = height(&arches) - height(&ground);
    assert!((rise - 8.).abs() < 0.2, "{rise}");
    assert!(!arches.piers.is_empty());
    assert!(arches.routes.0.keys().eq(ground.routes.0.keys()));
    // The mark is not a kind of train.
    assert_eq!(
        raised.routes.0.keys().collect::<Vec<_>>(),
        ground.routes.0.keys().collect::<Vec<_>>()
    );
    // Today's lines have surveyed decks instead.
    assert!(line(1 | traffic::ELEVATED, 0).piers.is_empty());
}

#[test]
fn a_line_outside_its_dates_is_not_laid() {
    let cell = centre_cell();
    let build = build_of(1929, hills, &[(across(cell, 1950, 2000), 0)], false);
    assert!(build.points.is_empty());
}

#[test]
fn surveyed_modern_decks_raise_the_track_on_spans() {
    let cell = centre_cell();
    for (style, name) in [
        (2u16, "steel"),
        (3, "brick"),
        (4, "concrete"),
        (5, "earth"),
        (6, "monorail"),
    ] {
        // Rises of 8 m at both ends (16 half metres).
        let word = style << 12 | 16 << 6 | 16;
        let build = build_of(
            timefly_core::deep_time::PRESENT_YEAR_CE,
            |_, _| 100.,
            &[(across(cell, 0, word), 0)],
            false,
        );
        let print = fingerprint(build);
        eprintln!("{name}: {print:?}");
        assert!(print.0 > 0, "{name}");
    }
}

#[test]
fn streetcar_tracks_are_laid_in_the_street() {
    let cell = centre_cell();
    let short = edge_in(cell, [LAT, LON - 0.01], [LAT, LON + 0.01], 1900, 2000, 5e-6);
    let build = build_of(1929, |_, _| 100., &[(short, traffic::LIGHT_RAIL)], true);
    let print = fingerprint(build);
    eprintln!("tram: {print:?}");
    assert!(print.0 > 0);
}

/// The present-day tracks round the region's centre, read with `spent` deciding each frame's
/// end, and how many frames that took. The rail tile holds 1,500 edges in each of two cells.
fn gathered(spent: &mut dyn FnMut() -> bool) -> (Build, RailClearance, usize) {
    let grid = region(2026, hills);
    let app = scene_app(&grid);
    let scene = app.world().resource::<TerrainScene>();
    let home = centre_cell();
    let cells = gather::cells_round(&scene.grid, DVec2::ZERO);
    let mut bytes = Vec::new();
    let mut offsets = Vec::new();
    for slot in 0..=2500 {
        offsets.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        let Some(cell) = cells
            .iter()
            .find(|c| c.tile == home.tile && c.slot == slot && slot.abs_diff(home.slot) < 2)
        else {
            continue;
        };
        for i in 0..1500 {
            let lat = cell.lat + 0.03 + 4e-5 * f64::from(i);
            let (a, b) = ([lat, cell.lon + 0.01], [lat, cell.lon + 0.09]);
            bytes.extend_from_slice(&edge(*cell, a, b, 0, 0));
        }
    }
    let tile = RawTile::parse([offsets, bytes].concat()).unwrap();
    let mut trams = streetcars::Cache::default();
    let mut gathering = Gathering::new(scene, DVec2::ZERO, cells, true, None);
    let find = |id| (id == home.tile).then_some(&tile);
    let frames = (1..)
        .find(|_| gathering.advance(&scene.grid, DVec2::ZERO, &mut trams, find, &mut *spent))
        .unwrap();
    let (build, clearance) = gathering.finish();
    (build, clearance, frames)
}

#[test]
fn tracks_read_over_many_frames_are_those_read_in_one() {
    let (whole, clear, frames) = gathered(&mut || false);
    assert_eq!(frames, 1);
    assert!(whole.edges.len() > 1000, "{}", whole.edges.len());
    let (sliced, sliced_clear, frames) = gathered(&mut || true);
    // At most 256 edges a step, so a dense cell takes several frames.
    assert!(frames > 2 * 1500 / 256, "{frames}");
    assert_eq!(format!("{:?}", whole.edges), format!("{:?}", sliced.edges));
    let mut inside = 0;
    for i in 0..40 {
        for j in 0..40 {
            let at = [f64::from(i - 20) * 400., f64::from(j - 20) * 400.];
            let hit = clear.overlaps_footprint(at, [10., 10.], 0.);
            assert_eq!(hit, sliced_clear.overlaps_footprint(at, [10., 10.], 0.));
            inside += u32::from(hit);
        }
    }
    assert!(inside > 0);
}
