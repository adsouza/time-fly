//! Reads newer railway tiles than this build's as the game will, before `map-data.yml` offers them
//! to the installed games that this code is in (timefly_shell's `updates::data`).
use std::path::Path;

use timefly_core::{
    deep_time::YearsBp,
    region::grid::{Field, RegionSpec},
};

use super::*;

/// A cell of tile number `tile`.
fn cell(tile: usize, slot: usize) -> Cell {
    let row = tile / 72 * 50 + slot / 50;
    let col = tile % 72 * 50 + slot % 50;
    Cell {
        tile,
        slot,
        lon: col as f64 / 10. - 180.,
        lat: row as f64 / 10. - 90.,
    }
}

/// Lays the tracks of `cell` that ran in `year` over flat ground.
fn lay(tile: &Tile, cell: Cell, year: CalendarYear) {
    let center = geo_to_render(latlon_to_geo(cell.lat + 0.05, cell.lon + 0.05));
    let field = Field::dry(3, 30_000., vec![75.; 9], vec![[0; 4]; 9]);
    let grid = RegionGrid {
        spec: RegionSpec {
            inner_res: 3,
            apron_res: 3,
            ..RegionSpec::new(center, YearsBp::of_year(year.0), 1)
        },
        inner: field.clone(),
        apron: field,
        boulders: Vec::new(),
    };
    let config = BuildConfig {
        building_radius: 1000.,
        shore_height_m: 0.,
        replaces_track: |_, _, _| false,
    };
    let edges = tile.offset(cell.slot)..tile.offset(cell.slot + 1);
    let classes = &tile.1[edges.start / 12..edges.end / 12];
    let data = &tile.0[HEADER + edges.start..HEADER + edges.end];
    let mut build = Build::default();
    build.collect::<false>(&grid, DVec2::ZERO, year, cell, data, classes, &config);
    while !build.advance(&grid, &LodSettings::region(), DVec2::ZERO, 0.) {}
}

fn check(name: &str, bytes: Vec<u8>) -> Result<(), String> {
    let number = name
        .trim_start_matches("railways/")
        .trim_end_matches(".rail");
    let number: usize = number.parse().map_err(|_| "not a railway tile")?;
    let tile = Tile::parse(bytes).map_err(|e| e.to_string())?;
    if tile.1.len() != (tile.0.len() - HEADER) / 12 {
        return Err("no train of this game's knows its tracks".into());
    }
    let known = |&class: &u8| class & !traffic::MARKS <= traffic::SUSPENDED;
    if let Some(class) = tile.1.iter().find(|class| !known(class)) {
        return Err(format!("no train of this game's is of class {class}"));
    }
    // The cell with the most tracks.
    let tracks = |slot: &usize| tile.offset(slot + 1) - tile.offset(*slot);
    let slot = (0..2500).max_by_key(tracks).unwrap();
    for year in [CalendarYear::PRESENT, CalendarYear(1929)] {
        lay(&tile, cell(number, slot), year);
    }
    Ok(())
}

/// `TIMEFLY_PACKS` is the folder with the newer packs, `TIMEFLY_CHANGED_PACKS` a file with the
/// name of each one to check. Those that aren't railway tiles are for timefly_settlement.
#[test]
#[ignore = "reads the railway tiles that map-data.yml is about to publish"]
fn installed_games_can_read_newer_railways() {
    let folder = |name: &str| std::env::var_os(name).unwrap_or_else(|| panic!("set {name}"));
    let packs = folder("TIMEFLY_PACKS");
    let names = std::fs::read_to_string(folder("TIMEFLY_CHANGED_PACKS")).unwrap();
    let tiles = names.lines().filter(|name| name.starts_with("railways/"));
    let checked = tiles.map(|name| {
        // A tile that this code can't read may also make it panic.
        let read = std::panic::catch_unwind(|| {
            check(name, std::fs::read(Path::new(&packs).join(name)).unwrap())
        });
        read.unwrap_or_else(|_| Err("panicked".into()))
            .map_err(|why| format!("{name}: {why}"))
    });
    let checked: Vec<_> = checked.collect();
    println!("read {} railway tiles", checked.len());
    let failed: Vec<_> = checked.into_iter().filter_map(Result::err).collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
