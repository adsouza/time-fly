//! Region-world generation (spec §8.3): terrain heights and brush noise for the ground-level view.
//!
//! Pure functions only. Generation is the one place that puts the core's contexts together: it
//! reads the shared kernel ([`timefly_core::region`]), the era's water
//! ([`timefly_core::hydrology`]), the drawn surface rules ([`timefly_core::terrain`]), land use
//! and vegetation, and writes a [`RegionGrid`](timefly_core::region::grid::RegionGrid). It is a
//! crate of its own so that an edit here rebuilds none of the core.

pub mod climate;
pub mod generate;
mod generation_data;
pub mod pass;
pub mod ready;
pub mod remote;
pub mod run;
pub mod tiles;

#[cfg(test)]
mod tests;

/// Combine the build fingerprint with the pins of the tables in use. New tables
/// participate by default. Survey packs used only after generation are excluded.
pub fn generation_digest() -> String {
    digest_with_tables(timefly_core::packed::tables_in_use())
}

fn digest_with_tables(tables: &[timefly_core::packed::Table]) -> String {
    let mut input = env!("TIMEFLY_GENERATION_DIGEST").to_owned();
    for table in tables {
        if !generation_data::included(std::path::Path::new(table.path)) {
            continue;
        }
        input.push_str(table.path);
        input.push('\0');
        input.push_str(table.sha256);
    }
    timefly_core::sha256::sha256_hex(input.as_bytes())
}

#[cfg(test)]
#[test]
fn vegetation_pins_change_the_saved_world_but_survey_packs_do_not() {
    let tables = timefly_core::packed::fetched_tables();
    for path in [
        "vegetation/forests.bin",
        "vegetation/mangroves.bin",
        "vegetation/tree_heights.bin",
        "terrain/bedrock.bin",
        "terrain/glaciers.bin",
        "terrain/ice_shelves.bin",
        "terrain/shore_ground.bin",
        "roads/modern/index.json",
        "railways/traffic.bin",
        "landmarks/ohm/index.json",
    ] {
        let mut changed = tables.to_vec();
        changed.iter_mut().find(|t| t.path == path).unwrap().sha256 = "changed";
        assert_eq!(
            digest_with_tables(&changed) != generation_digest(),
            path.starts_with("vegetation/") || path.starts_with("terrain/")
        );
    }
}
