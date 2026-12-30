//! Works out every stop's rivers and lakes ahead, for the site to ship (`timefly_worldgen::ready`):
//! one file per stop. The site's build puts them in the folder its game looks in
//! ([`ready::folder`](timefly_worldgen::ready::folder)), and keeps them for later builds
//! (`packaging/rivers_key.py`).
//!
//! `cargo run --release -p timefly_worldgen --example ready_rivers -- <asset folder> <out folder>`
//!
//! The asset folder holds the full bake (`data/globe`, `data/tiles`, `data/climate`). About 6 s a
//! stop on four cores. The files are not compressed yet: the game reads `<name>.zst`, which the
//! site's build makes with `zstd -19` (`.github/workflows/pages.yml`).

#[cfg(not(target_arch = "wasm32"))]
mod stop_passes;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> stop_passes::Outcome<()> {
    use std::path::Path;
    use timefly_core::hydrology::EraHydrology;
    use timefly_worldgen::ready;

    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [root, out] = &args[..] else {
        return Err("usage: ready_rivers <asset folder> <out folder>".into());
    };
    let folder = Path::new(out);
    std::fs::create_dir_all(folder)?;
    stop_passes::each(root.as_ref(), |era| {
        let bytes = era.pack();
        if !era.reads_back_as(&EraHydrology::unpack(&bytes)?) {
            return Err(format!("{} years ago does not read back", era.age.0).into());
        }
        let name = ready::file_name(era.age);
        let name = name.strip_suffix(".zst").ok_or("an unexpected name")?;
        println!("{name}: {} bytes", bytes.len());
        Ok(std::fs::write(folder.join(name), bytes)?)
    })
}

#[cfg(target_arch = "wasm32")]
fn main() {}
