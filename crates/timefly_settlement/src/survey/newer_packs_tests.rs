//! Reads newer packs than this build's as the game will, before `map-data.yml` offers them to the
//! installed games that this code is in (timefly_shell's `updates::data`).
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use timefly_core::deep_time::{CalendarYear, StopCatalog};

use super::*;
use crate::{test_support::flat_source_in, tiles::TileJob};

/// A tile can take some seconds. Of more packs than this, only some get one.
const MOST_TILES: usize = 400;

fn layer_of(name: &Path) -> Option<Layer> {
    let folder = name.parent()?.to_str()?;
    Layer::ALL.into_iter().find(|l| l.directory() == folder)
}

struct Packs(PathBuf);

impl Packs {
    fn read(&self, name: &Path) -> Vec<u8> {
        std::fs::read(self.0.join(name)).unwrap_or_else(|e| panic!("{}: {e}", name.display()))
    }

    fn pack(&self, layer: Layer, bundle: usize) -> Pack {
        let name = format!("{}/{bundle}.{}", layer.directory(), layer.extension());
        Pack::parse_named(&self.read(name.as_ref()), &name).unwrap()
    }
}

/// Every row of `frame`, or why it can't be read.
fn decode(layer: Layer, frame: &Frame) -> Result<(), String> {
    let read = match layer {
        Layer::ModernStreetDetails => frame.street_detail().map(|_| ()),
        Layer::Golf => frame.golf_courses().map(|_| ()),
        Layer::Power => frame.power_runs().map(|_| ()),
        Layer::ModernBuildings => frame.modern_rows().map(|_| ()),
        _ if layer.is_road() => frame.road_rows().map(|_| ()),
        _ => frame.rows().map(|_| ()),
    };
    read.map_err(|error| format!("{:?}", frame.failure(error)))
}

/// Where and when the first of `frame` stands: latitude, longitude, first and last year.
fn place(frame: &Frame) -> Option<(f64, f64, f64, f64)> {
    if let Some([x0, y0, x1, y1, start, end]) = frame.bounds {
        let middle = |a: f64, b: f64| (a + b) / 2. * 1e-7;
        return Some((middle(y0, y1), middle(x0, x1), start, end));
    }
    let row = frame.rows().ok()?.first()?;
    let degrees = |e7: i32| f64::from(e7) * 1e-7;
    Some((degrees(row.lat), degrees(row.lon), row.start, row.end))
}

/// The latest stop of the slider from `start` until `end`.
fn stop(start: f64, end: f64) -> Option<CalendarYear> {
    let mut ages = StopCatalog::shipped().stops().iter().map(|s| s.age);
    ages.find(|age| active(start, end, age.date()))
        .map(YearsBp::year)
}

/// Lays out the settlement tile over `lat`, `lon` in `year`, with all the packs it reads. How many
/// it read.
fn lay(packs: &Packs, lat: f64, lon: f64, year: CalendarYear) -> Result<usize, String> {
    let source = flat_source_in(lat, lon, 30., year);
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let at = neighbourhood(&source, key);
    let mut job = TileJob::new(&source, key);
    let mut read = HashMap::new();
    for (layer, i) in needed(&source, key) {
        let bundle = i / FRAMES_PER_PACK;
        let pack = read
            .entry((layer, bundle))
            .or_insert_with(|| packs.pack(layer, bundle));
        take_frames(&mut job.inputs, layer, i, pack, at);
    }
    while !job.step(&source) {}
    if job.inputs.failures.is_empty() {
        Ok(read.len())
    } else {
        Err(format!("{:?}", job.inputs.failures))
    }
}

/// Reads all of the pack called `name`, and lays out a tile over it if `to_lay`. How many packs the
/// tile read.
fn check(packs: &Packs, name: &Path, to_lay: bool) -> Result<usize, String> {
    let bytes = packs.read(name);
    let layer = layer_of(name).ok_or("no layer of this game reads it")?;
    let pack = Pack::parse_named(&bytes, &name.display().to_string()).map_err(|e| e.to_string())?;
    for frame in &pack.0 {
        decode(layer, frame)?;
    }
    if !to_lay {
        return Ok(0);
    }
    // None of the slider's stops may see it.
    let seen = place(&pack.0[0]).and_then(|(lat, lon, a, b)| Some((lat, lon, stop(a, b)?)));
    seen.map_or(Ok(0), |(lat, lon, year)| lay(packs, lat, lon, year))
}

/// `TIMEFLY_PACKS` is the folder with all the newer packs, `TIMEFLY_CHANGED_PACKS` a file with the
/// name of each one to check. Railway tiles are for timefly_railways. The tables are read from `data/`, like every test's.
#[test]
#[ignore = "reads the packs that map-data.yml is about to publish"]
fn installed_games_can_read_newer_packs() {
    let folder = |name: &str| std::env::var_os(name).unwrap_or_else(|| panic!("set {name}"));
    let packs = Packs(folder("TIMEFLY_PACKS").into());
    let names = std::fs::read_to_string(folder("TIMEFLY_CHANGED_PACKS")).unwrap();
    let names = names.lines().filter(|name| !name.starts_with("railways/"));
    let names: Vec<_> = names.map(Path::new).collect();
    // Newer tables are read wherever the fly is, also when no pack changed.
    for (lat, lon, year) in [
        (40.706, -74.004, CalendarYear::PRESENT),
        (40.706, -74.004, CalendarYear(1857)),
        (51.507, -0.128, CalendarYear(1991)),
    ] {
        assert!(lay(&packs, lat, lon, year).unwrap() > 0);
    }
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let step = names.len().div_ceil(MOST_TILES).max(1);
    let share = &|first: usize| {
        let names = names.iter().enumerate().skip(first).step_by(threads);
        // A pack that this code can't read may also make it panic.
        let checked = names.map(|(i, name)| {
            let read = std::panic::catch_unwind(|| check(&packs, name, i % step == 0));
            read.unwrap_or_else(|_| Err("panicked".into()))
                .map_err(|why| format!("{}: {why}", name.display()))
        });
        checked.collect::<Vec<_>>()
    };
    let checked: Vec<_> = std::thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|n| scope.spawn(move || share(n)))
            .collect();
        let shares = running.into_iter().map(|thread| thread.join().unwrap());
        shares.flatten().collect()
    });
    let laid = checked.iter().filter(|read| matches!(read, Ok(1..)));
    println!(
        "read {} packs, laid out {} tiles",
        names.len(),
        laid.count()
    );
    let failed: Vec<_> = checked.into_iter().filter_map(Result::err).collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
