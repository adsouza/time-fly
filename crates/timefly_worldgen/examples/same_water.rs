//! Bakes what a nymph that travels through time needs to know of its water at every other stop:
//! `same_water.bin`, where every river and lake is at each stop whose terrain is today's
//! (`timefly_core::hydrology::same_water`), and `open_sea.bin`, which parts of the world the sea
//! covers at each stop (`timefly_core::hydrology::open_sea`).
//!
//! `cargo run --release -p timefly_worldgen --example same_water -- <asset folder> data/hydrology`
//!
//! The asset folder holds the full bake (`data/globe`, `data/tiles`, `data/climate`). It runs the
//! rivers' pass of every stop, as the game does; run it again when the river tables, the
//! lake map, the reservoirs, the stops or the pass change.

#[cfg(not(target_arch = "wasm32"))]
mod stop_passes;

#[cfg(not(target_arch = "wasm32"))]
mod bake {
    use std::fs;
    use std::path::Path;

    use timefly_core::hydrology::open_sea::SeaMap;
    use timefly_core::hydrology::same_water::{Bake, river_ids};

    use crate::stop_passes::{self, Outcome};

    pub fn run(root: &Path, out: &Path) -> Outcome<()> {
        let mut bake = Bake::new(river_ids());
        let mut sea = SeaMap::default();
        stop_passes::each(root, |era| {
            // Older stops than the table covers are passed over.
            bake.add(era);
            sea.add(era);
            println!("{} years ago: {} lakes", era.age.0, era.lakes.len());
            Ok(())
        })?;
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
