//! Rebuild the course-dependent terrain tables for the modern hybrid river bake.
//!
//! `hybrid_terrain DIR` reads `DIR/prototype.json`, stops its HydroRIVERS courses at the lake
//! map's shores (`hybrid_cut_at_lakes`, rewriting `prototype.json`), and writes
//! `ridged_steps.bin` and `course_floors.bin` there. `hybrid_terrain DIR --historical` cuts the past eras' small
//! courses from the shipped tables (`small_course_rule`), writes them as `small_courses.bin`,
//! and bakes `historical_ridged_steps.bin` and `historical_course_floors.bin` from the past
//! eras' table (the curated baseline `data/hydrology/rivers_today.json` with those courses).
//! Either way the 60″ ground is the region tiles' with the fine relief boxes added
//! ([`timefly_core::region::fine_relief`]), as the regions draw it.
//!
//! `hybrid_terrain DIR --relief-patch` (2026-12-11) changes only what the relief boxes change:
//! it bakes both tables with and without the boxes and moves each shipped file in
//! `data/hydrology/` by that difference (steps added and dropped, floors set where the two
//! bakes differ), writing the results into DIR. A whole rebake from freshly baked tiles also
//! moves a handful of floors far from any box (tile bake and table drift), which a box needn't.
//!
//! `hybrid_terrain DIR --canyon-patch` (2026-12-23) does the same for what the dams' canyons
//! change ([`timefly_core::hydrology::surveyed_reaches`]): both tables with the mapped courses
//! run through the canyons, and as mapped past them. Run it when a dam's gorge is added or moved.
//!
//! When a surveyed reach or a row of `course_seats.json` moves a course onto other nodes, run
//! `hybrid_terrain RAW --raw` before the change, which bakes both tables as they stand into RAW,
//! and `hybrid_terrain DIR --patch-from RAW` after it (2027-01-01).
use std::{fs, path::Path};
use timefly_core::{
    formats::read_tfgrid,
    geo::*,
    hydrology::{
        CubeLattice,
        course_floor::*,
        params::*,
        ridged::*,
        today_rivers::{
            TodayRiver, hybrid_cut_at_lakes, parse_today_rivers, past_table_json,
            past_table_json_of, rivers_past_canyons, small_course_rule,
        },
    },
    region::tiles::TileSet,
};
fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let mode = std::env::args().nth(2);
    let out = Path::new(&dir);
    let canyons = mode.as_deref() == Some("--canyon-patch");
    if mode.as_deref() == Some("--raw") {
        for (json, prefix) in both_tables(&shipped_hybrid()) {
            let (steps, floors) = bake(&parse_today_rivers(json).unwrap(), true);
            write(out, prefix, HYDRO_RECENT_N, table_hash(json), steps, floors);
        }
        return;
    }
    if mode.as_deref() == Some("--patch-from") {
        let raw = std::env::args().nth(3).expect("the --raw bake's directory");
        for (json, prefix) in both_tables(&shipped_hybrid()) {
            let read = |f: &str| fs::read(Path::new(&raw).join(format!("{prefix}{f}"))).unwrap();
            let base = (
                RidgedSteps::parse(&read("ridged_steps.bin")).unwrap().steps,
                CourseFloors::parse(&read("course_floors.bin"))
                    .unwrap()
                    .floors,
            );
            let rivers = parse_today_rivers(json).unwrap();
            patch(out, json, prefix, base, bake(&rivers, true));
        }
        return;
    }
    if canyons || mode.as_deref() == Some("--relief-patch") {
        for (json, prefix) in both_tables(&shipped_hybrid()) {
            let rivers = parse_today_rivers(json).unwrap();
            let base = if canyons {
                bake(&rivers_past_canyons(json).unwrap(), true)
            } else {
                bake(&rivers, false)
            };
            patch(out, json, prefix, base, bake(&rivers, true));
        }
        return;
    }
    let historical = mode.as_deref() == Some("--historical");
    let json = if historical {
        let small = small_course_rule();
        println!("{} small courses", small.stretches.len());
        fs::write(out.join("small_courses.bin"), small.to_bytes()).unwrap();
        past_table_json_of(&small)
    } else {
        let (cut, n) =
            hybrid_cut_at_lakes(&fs::read_to_string(out.join("prototype.json")).unwrap());
        println!("{n} courses stopped at lake shores");
        fs::write(out.join("prototype.json"), &cut).unwrap();
        cut
    };
    let prefix = if historical { "historical_" } else { "" };
    let (steps, floors) = bake(&parse_today_rivers(&json).unwrap(), true);
    let (n, hash) = (HYDRO_RECENT_N, table_hash(&json));
    write(out, prefix, n, hash, steps, floors);
}

fn shipped_hybrid() -> String {
    fs::read_to_string("data/hydrology/rivers_hybrid.json").unwrap()
}

/// The hybrid course table and the past one, each with its files' prefix.
fn both_tables(hybrid: &str) -> [(&str, &'static str); 2] {
    [(hybrid, ""), (past_table_json(), "historical_")]
}

/// The shipped `{prefix}` tables of the course table `json` moved by the difference from `base`
/// to `with`, written into `out`. (A shipped step a fresh bake no longer finds stays, unless its
/// nodes are no longer a feeder and a course's.)
fn patch(out: &Path, json: &str, prefix: &str, base: Tables, with: Tables) {
    use std::collections::{BTreeMap, BTreeSet};
    let (n, hash) = (HYDRO_RECENT_N, table_hash(json));
    let course = course_nodes(&CubeLattice { n }, &parse_today_rivers(json).unwrap());
    let on_course = |v: &u32| course.binary_search(v).is_ok();
    let ((base_steps, base_floors), (steps, floors)) = (base, with);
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
    let before = new_steps.len();
    new_steps.retain(|(u, c)| !on_course(u) && on_course(c));
    dropped += before - new_steps.len();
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
    new_floors.retain(|v, _| on_course(v));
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

/// A table's ridged steps (`(feeder, course node)`) and course floors (`(node, m)`).
type Tables = (Vec<(u32, u32)>, Vec<(u32, f32)>);

/// The ridged steps and course floors of `rivers`, from the region tiles, with the fine relief
/// boxes added to the 60″ ground when `relief`.
fn bake(rivers: &[TodayRiver], relief: bool) -> Tables {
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
    let nodes = course_nodes(&l, rivers);
    let steps = ridged_steps(&l, &nodes, &coarse, &fine, JOIN_RIDGE_M);
    let floors = course_floors(&l, rivers, &nodes, &coarse, &fine);
    (steps, floors)
}
