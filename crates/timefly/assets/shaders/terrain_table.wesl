// The terrain's patch buffer (`terrain_buffer_bytes`): the frame's `TerrainParams`, then the
// patches, the clearings and the marks. Imported as `package::terrain_table` by every shader of a
// material that binds it, always at 100.

import package::terrain_cdlod::{PatchInstance, TerrainBuffer, TerrainParams};
@if(TABLE_TEXTURES)
import package::table::{table_floats, table_row};

@if(!TABLE_TEXTURES) {
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<storage, read> terrain: TerrainBuffer;

fn terrain_params() -> TerrainParams {
    return terrain.params;
}

fn terrain_patch(i: u32) -> PatchInstance {
    return terrain.patches[i];
}

// Word `j` of patch `i`'s `cells`.
fn patch_cell(i: u32, j: u32) -> u32 {
    return terrain.patches[i].cells[j];
}
}

@if(TABLE_TEXTURES) {
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var terrain: texture_2d<u32>;

// How many rows `TerrainParams` is.
const PARAMS_ROWS: u32 = 9u;

fn terrain_params() -> TerrainParams {
    return TerrainParams(
        table_floats(terrain, 0u),
        table_floats(terrain, 1u),
        table_floats(terrain, 2u),
        table_floats(terrain, 3u),
        table_floats(terrain, 4u),
        table_floats(terrain, 5u),
        table_floats(terrain, 6u),
        table_floats(terrain, 7u),
        table_floats(terrain, 8u),
    );
}

fn terrain_patch(i: u32) -> PatchInstance {
    let row = PARAMS_ROWS + 2u * i;
    return PatchInstance(table_row(terrain, row), table_floats(terrain, row + 1u));
}

fn patch_cell(i: u32, j: u32) -> u32 {
    return table_row(terrain, PARAMS_ROWS + 2u * i)[j];
}
}
