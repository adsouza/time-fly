//! Rebuild the course-dependent terrain tables for the modern hybrid river bake.
//!
//! `hybrid_terrain DIR` reads `DIR/prototype.json` and writes `ridged_steps.bin` and
//! `course_floors.bin` there. `hybrid_terrain DIR --historical` reads the curated baseline
//! (`data/hydrology/rivers_today.json`) instead and writes `historical_ridged_steps.bin` and
//! `historical_course_floors.bin`. Either way the 60″ ground is the region tiles' with the
//! fine relief boxes added ([`timefly_core::region::fine_relief`]), as the regions draw it.
//!
//! `hybrid_terrain DIR --relief-patch` (2026-12-11) changes only what the relief boxes change:
//! it bakes both tables with and without the boxes and moves each shipped file in
//! `data/hydrology/` by that difference (steps added and dropped, floors set where the two
//! bakes differ), writing the results into DIR. A whole rebake from freshly baked tiles also
//! moves a handful of floors far from any box (tile bake and table drift), which a box needn't.
use std::{fs, path::Path};
use timefly_core::{
    formats::read_tfgrid,
    geo::*,
    hydrology::{
        CubeLattice, course_floor::*, params::*, ridged::*, today_rivers::parse_today_rivers,
    },
    region::tiles::TileSet,
};
fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let mode = std::env::args().nth(2);
    let out = Path::new(&dir);
    if mode.as_deref() == Some("--relief-patch") {
        for (table, prefix) in [
            ("data/hydrology/rivers_hybrid.json", ""),
            ("data/hydrology/rivers_today.json", "historical_"),
        ] {
            relief_patch(out, table, prefix);
        }
        return;
    }
    let historical = mode.as_deref() == Some("--historical");
    let json = if historical {
        fs::read_to_string("data/hydrology/rivers_today.json").unwrap()
    } else {
        fs::read_to_string(out.join("prototype.json")).unwrap()
    };
    let prefix = if historical { "historical_" } else { "" };
    let (steps, floors) = bake(&json, true);
    let (n, hash) = (HYDRO_RECENT_N, table_hash(&json));
    write(out, prefix, n, hash, steps, floors);
}

/// The shipped `{prefix}` tables moved by what the relief boxes change, written into `out`.
fn relief_patch(out: &Path, table: &str, prefix: &str) {
    use std::collections::{BTreeMap, BTreeSet};
    let json = fs::read_to_string(table).unwrap();
    let (n, hash) = (HYDRO_RECENT_N, table_hash(&json));
    let (base_steps, base_floors) = bake(&json, false);
    let (steps, floors) = bake(&json, true);
    let shipped = |f: &str| fs::read(format!("data/hydrology/{prefix}{f}")).unwrap();
    let old_steps = RidgedSteps::parse(&shipped("ridged_steps.bin")).unwrap();
    let old_floors = CourseFloors::parse(&shipped("course_floors.bin")).unwrap();
    assert_eq!((old_steps.table_hash, old_floors.table_hash), (hash, hash));
    let (base, with): (BTreeSet<_>, BTreeSet<_>) = (
        base_steps.into_iter().collect(),
        steps.into_iter().collect(),
    );
    let mut new_steps: BTreeSet<_> = old_steps.steps.into_iter().collect();
    let (mut added, mut dropped) = (0, 0);
    for s in base.difference(&with) {
        dropped += usize::from(new_steps.remove(s));
    }
    for &s in with.difference(&base) {
        added += usize::from(new_steps.insert(s));
    }
    let (base, with): (BTreeMap<_, _>, BTreeMap<_, _>) = (
        base_floors.into_iter().collect(),
        floors.into_iter().collect(),
    );
    let mut new_floors: BTreeMap<_, _> = old_floors.floors.into_iter().collect();
    let nodes: BTreeSet<u32> = base.keys().chain(with.keys()).copied().collect();
    let mut moved = 0;
    for v in nodes {
        if base.get(&v) != with.get(&v) {
            moved += 1;
            match with.get(&v) {
                Some(&f) => new_floors.insert(v, f),
                None => new_floors.remove(&v),
            };
        }
    }
    println!("{prefix}tables: {added} steps added, {dropped} dropped; {moved} floors moved");
    write(
        out,
        prefix,
        n,
        hash,
        new_steps.into_iter().collect(),
        new_floors.into_iter().collect(),
    );
}

fn write(
    out: &Path,
    prefix: &str,
    n: u32,
    hash: u64,
    steps: Vec<(u32, u32)>,
    floors: Vec<(u32, f32)>,
) {
    fs::write(
        out.join(format!("{prefix}ridged_steps.bin")),
        RidgedSteps {
            n,
            table_hash: hash,
            ridge_m: JOIN_RIDGE_M as f32,
            steps,
        }
        .to_bytes(),
    )
    .unwrap();
    fs::write(
        out.join(format!("{prefix}course_floors.bin")),
        CourseFloors {
            n,
            table_hash: hash,
            floors,
        }
        .to_bytes(),
    )
    .unwrap();
}

/// The ridged steps and course floors of a course table, from the region tiles, with the fine
/// relief boxes added to the 60″ ground when `relief`.
/// A table's ridged steps (`(feeder, course node)`) and course floors (`(node, m)`).
type Tables = (Vec<(u32, u32)>, Vec<(u32, f32)>);

fn bake(json: &str, relief: bool) -> Tables {
    let rivers = parse_today_rivers(json).unwrap();
    let root = Path::new("crates/timefly/assets/data/tiles");
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("manifest.json")).unwrap()).unwrap();
    let root = match manifest["version"].as_u64() {
        Some(1) => root.to_owned(),
        Some(2) => {
            let id = manifest["generation"]
                .as_str()
                .expect("missing tile generation");
            assert!(id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()));
            root.join(id)
        }
        _ => panic!("unsupported tile manifest version"),
    };
    let read = |file: &str| read_tfgrid(&fs::read(root.join(file)).unwrap()).unwrap();
    let mut tiles = TileSet::new();
    tiles.set_overview(read("overview.tfgrid")).unwrap();
    for tile in manifest["tiles"].as_array().unwrap() {
        let r = tile["row"].as_u64().unwrap() as u8;
        let c = tile["col"].as_u64().unwrap() as u8;
        tiles
            .insert(r, c, read(&format!("r{r:02}c{c:02}.tfgrid")))
            .unwrap();
    }
    let boxes = timefly_core::region::fine_relief::shipped();
    let n = HYDRO_RECENT_N;
    let l = CubeLattice { n };
    let ll = |d| geo_to_latlon(render_to_geo(RenderDir(d)));
    let coarse = |v| {
        let (y, x) = ll(l.dir(v).0);
        tiles.sample_overview(y, x).unwrap().0 as f64
    };
    let fine = |d| {
        let (y, x) = ll(d);
        tiles
            .sample(y, x)
            .or_else(|| tiles.sample_overview(y, x))
            .unwrap()
            .0 as f64
            + if relief { boxes.residual_m(y, x) } else { 0.0 }
    };
    let nodes = course_nodes(&l, &rivers);
    let steps = ridged_steps(&l, &nodes, &coarse, &fine, JOIN_RIDGE_M);
    let floors = course_floors(&l, &rivers, &nodes, &coarse, &fine);
    (steps, floors)
}
