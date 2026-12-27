//! The rivers' pass of every stop, as the game runs it, from an asset folder holding the full bake
//! (`data/globe`, `data/tiles`, `data/climate`): what the bakes `same_water` and `ready_rivers`
//! go through.

use std::error::Error;
use std::fs;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use timefly_core::deep_time::StopCatalog;
use timefly_core::formats::{Grid, read_tfgrid, read_tfplates, read_tfrot};
use timefly_core::geodynamics::CrustModel;
use timefly_core::hydrology::{
    EraHydrology, HydroGraph, HydroPrep, LatticeSizes, NodeBlock, SnapshotSource,
};
use timefly_core::region::coarse::frames_needed;
use timefly_core::region::tiles::TileSet;
use timefly_core::surface::{FrameMeta, FrameSource, Timeline};
// Separate module paths so `packaging/rivers_key.py` tracks each module in `timefly_worldgen`.
use timefly_worldgen::climate::CLIMATE_MANIFEST_PATH;
use timefly_worldgen::climate::ClimateManifestData;
use timefly_worldgen::climate::climate_table;
use timefly_worldgen::pass::HydroInputs;
use timefly_worldgen::pass::PASS_STEP_UNITS;
use timefly_worldgen::pass::PassError;
use timefly_worldgen::tiles::OVERVIEW_PATH;
use timefly_worldgen::tiles::TILE_MANIFEST_PATH;
use timefly_worldgen::tiles::TileManifestData;

pub type Outcome<T> = Result<T, Box<dyn Error>>;

const SAMPLE_BLOCK_NODES: u32 = 4096;

fn grid(path: &Path) -> Outcome<Arc<Grid>> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Arc::new(read_tfgrid(&bytes)?))
}

fn node_blocks(len: u32, block: u32) -> Vec<Range<u32>> {
    let block = block.max(1);
    (0..len.div_ceil(block))
        .map(|b| b * block..((b + 1) * block).min(len))
        .collect()
}

fn run_parallel(inputs: &HydroInputs) -> Result<EraHydrology, PassError> {
    let field = inputs.field()?;
    let (lattice, mode) = inputs.lattice();
    let source = SnapshotSource::new(
        &field,
        &inputs.tiles,
        &inputs.timeline,
        inputs.age.myr(),
        mode,
    );
    let mut prep = HydroPrep::new(lattice, inputs.age);
    let ranges = node_blocks(lattice.len(), SAMPLE_BLOCK_NODES);
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1)
        .min(ranges.len().max(1));
    let mut blocks: Vec<(usize, NodeBlock)> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                let ranges = &ranges;
                let source = &source;
                let next = &next;
                s.spawn(move || {
                    let mut out = Vec::new();
                    loop {
                        let idx = next.fetch_add(1, Ordering::Relaxed);
                        let Some(range) = ranges.get(idx) else {
                            break;
                        };
                        out.push((
                            idx,
                            HydroPrep::sample_range(&lattice, source, range.clone()),
                        ));
                    }
                    out
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("sampling worker panicked"))
            .collect()
    });
    // Add blocks in ascending range order so results match the game's `run_parallel` bit-for-bit.
    blocks.sort_unstable_by_key(|(idx, _)| *idx);
    for (_, block) in blocks {
        prep.add_samples(block);
    }
    let zonal = inputs.zonal();
    match inputs.beyer() {
        Some(b) => while !prep.step(&source, &b, &inputs.table, PASS_STEP_UNITS) {},
        None => while !prep.step(&source, &zonal, &inputs.table, PASS_STEP_UNITS) {},
    }
    Ok(prep.finish())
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

/// Hands `take` each stop's pass, the present first.
pub fn each(root: &Path, mut take: impl FnMut(&EraHydrology) -> Outcome<()>) -> Outcome<()> {
    let globe_dir = root.join("data/globe");
    let (timeline, crust, files) = globe(&globe_dir)?;
    let (timeline, crust) = (Arc::new(timeline), Arc::new(crust));
    let manifest = TileManifestData::parse(&fs::read(root.join(TILE_MANIFEST_PATH))?)?;
    let mut tiles = TileSet::new();
    tiles.set_overview(grid(&root.join(manifest.payload_path(OVERVIEW_PATH)))?)?;
    let climate = ClimateManifestData::parse(&fs::read(root.join(CLIMATE_MANIFEST_PATH))?)?;
    let today = climate.today().map(|t| grid(&root.join(t.path())));
    let today = today.transpose()?;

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
            climate_today: today.clone().filter(|_| age.0 > 0.0),
            table: climate_table(),
            ready: None,
        };
        let era = run_parallel(&inputs)?;
        take(&era)?;
    }
    Ok(())
}
