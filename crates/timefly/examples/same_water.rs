//! Bakes what a nymph that travels through time needs to know of its water at every other stop:
//! `same_water.bin`, where every river and lake is at each stop whose terrain is today's
//! (`timefly_core::hydrology::same_water`), and `open_sea.bin`, which parts of the world the sea
//! covers at each stop (`timefly_core::hydrology::open_sea`).
//!
//! `cargo run --release -p timefly --example same_water -- <asset folder> data/hydrology`
//!
//! The asset folder holds the full bake (`data/globe`, `data/tiles`, `data/climate`). It runs the
//! rivers' pass of every stop, as the game does; run it again when the river tables, the
//! lake map, the reservoirs, the stops or the pass change.

#[cfg(not(target_arch = "wasm32"))]
mod bake {
    use std::error::Error;
    use std::fs;
    use std::path::Path;
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;

    use bevy::tasks::{AsyncComputeTaskPool, TaskPool};
    use timefly::hydro::climate::{CLIMATE_MANIFEST_PATH, ClimateManifest, climate_table};
    use timefly::hydro::job::{HydroInputs, run_parallel};
    use timefly::region::tiles::{OVERVIEW_PATH, TILE_MANIFEST_PATH, TileManifest};
    use timefly_core::deep_time::StopCatalog;
    use timefly_core::formats::{Grid, read_tfgrid, read_tfplates, read_tfrot};
    use timefly_core::geodynamics::CrustModel;
    use timefly_core::hydrology::LatticeSizes;
    use timefly_core::hydrology::open_sea::SeaMap;
    use timefly_core::hydrology::same_water::{Bake, river_ids};
    use timefly_core::region::coarse::frames_needed;
    use timefly_core::region::tiles::TileSet;
    use timefly_core::surface::{FrameMeta, FrameSource, Timeline};

    type Outcome<T> = Result<T, Box<dyn Error>>;

    fn grid(path: &Path) -> Outcome<Arc<Grid>> {
        let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Arc::new(read_tfgrid(&bytes)?))
    }

    /// The globe's timeline and plates, and its frames' files.
    fn globe(dir: &Path) -> Outcome<(Timeline, CrustModel, Vec<String>)> {
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.join("manifest.json"))?)?;
        let file = |v: &serde_json::Value| v.as_str().map(str::to_owned).ok_or("a file's name");
        let footprints = read_tfplates(&fs::read(dir.join(file(&manifest["footprints"])?))?)?;
        let rotations = read_tfrot(&fs::read(dir.join(file(&manifest["rotations"])?))?)?;
        let crust = CrustModel::new(rotations, footprints)?;
        let (mut metas, mut files) = (Vec::new(), Vec::new());
        for (i, f) in manifest["frames"]
            .as_array()
            .ok_or("no frames")?
            .iter()
            .enumerate()
        {
            let source = match f["source"].as_str() {
                Some("ice6g") => FrameSource::Ice6g,
                _ => FrameSource::PaleoDem {
                    source_rotation_age_myr: f["source_rotation_age_myr"]
                        .as_f64()
                        .ok_or("a frame's age")?,
                },
            };
            metas.push(FrameMeta {
                age_myr: f["age_myr"].as_f64().ok_or("a frame's age")?,
                source,
                image_slot: i as u32,
            });
            files.push(file(&f["file"])?);
        }
        let curve = manifest["sea_level_curve"]
            .as_array()
            .ok_or("no sea level")?
            .iter()
            .map(|k| Some((k[0].as_f64()?, k[1].as_f64()?)))
            .collect::<Option<Vec<_>>>()
            .ok_or("a sea level")?;
        Ok((Timeline::new(metas, curve)?, crust, files))
    }

    pub fn run(root: &Path, out: &Path) -> Outcome<()> {
        AsyncComputeTaskPool::get_or_init(TaskPool::new);
        let globe_dir = root.join("data/globe");
        let (timeline, crust, files) = globe(&globe_dir)?;
        let (timeline, crust) = (Arc::new(timeline), Arc::new(crust));
        let manifest = TileManifest::parse(&fs::read(root.join(TILE_MANIFEST_PATH))?)?;
        let mut tiles = TileSet::new();
        tiles.set_overview(grid(&root.join(manifest.payload_path(OVERVIEW_PATH)))?)?;
        let climate = ClimateManifest::parse(&fs::read(root.join(CLIMATE_MANIFEST_PATH))?)?;
        let today = climate.today().map(|t| grid(&root.join(t.path())));
        let today = today.transpose()?;

        let mut bake = Bake::new(river_ids());
        let mut sea = SeaMap::default();
        for age in StopCatalog::shipped().stops().iter().map(|s| s.age) {
            let mut frames = vec![None; files.len()];
            for i in frames_needed(&timeline, age.myr()) {
                frames[i] = Some(grid(&globe_dir.join(&files[i]))?);
            }
            let bracket = climate.bracket(age).map(|([young, old], weight)| {
                Outcome::Ok((
                    [
                        grid(&root.join(young.path()))?,
                        grid(&root.join(old.path()))?,
                    ],
                    weight,
                ))
            });
            let inputs = HydroInputs {
                age,
                sizes: LatticeSizes::default(),
                timeline: timeline.clone(),
                crust: crust.clone(),
                tiles: tiles.clone(),
                frames,
                climate: bracket.transpose()?,
                climate_today: today.clone(),
                table: climate_table(),
            };
            let pass = run_parallel(&inputs, &AtomicBool::new(false))?;
            // Older stops than the table covers are passed over.
            bake.add(&pass.hydrology);
            sea.add(&pass.hydrology);
            println!("{} years ago: {} lakes", age.0, pass.hydrology.lakes.len());
        }
        let table = bake.finish();
        let (bytes, sea) = (table.to_bytes(), sea.to_bytes());
        println!(
            "{} river points, {} lake points, {} bytes; the sea, {} bytes",
            table.rivers.len(),
            table.lakes.len(),
            bytes.len(),
            sea.len()
        );
        fs::write(out.join("same_water.bin"), bytes)?;
        fs::write(out.join("open_sea.bin"), sea)?;
        Ok(())
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [root, out] = &args[..] else {
        return Err("usage: same_water <asset folder> <out folder>".into());
    };
    bake::run(root.as_ref(), out.as_ref())
}

#[cfg(target_arch = "wasm32")]
fn main() {}
