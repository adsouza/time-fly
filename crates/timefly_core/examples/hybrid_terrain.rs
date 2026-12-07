//! Rebuild the course-dependent terrain tables for the modern hybrid river bake.
use std::{fs, path::Path};
use timefly_core::{
    formats::read_tfgrid,
    geo::*,
    hydrology::{
        CubeLattice, course_floor::*, params::*, ridged::*, today_rivers::parse_today_rivers,
    },
    worldgen::tiles::TileSet,
};
fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let out = Path::new(&dir);
    let json = fs::read_to_string(out.join("prototype.json")).unwrap();
    let rivers = parse_today_rivers(&json).unwrap();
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
    };
    let nodes = course_nodes(&l, &rivers);
    let hash = table_hash(&json);
    let steps = ridged_steps(&l, &nodes, &coarse, &fine, JOIN_RIDGE_M);
    let floors = course_floors(&l, &rivers, &nodes, &coarse, &fine);
    fs::write(
        out.join("ridged_steps.bin"),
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
        out.join("course_floors.bin"),
        CourseFloors {
            n,
            table_hash: hash,
            floors,
        }
        .to_bytes(),
    )
    .unwrap();
}
