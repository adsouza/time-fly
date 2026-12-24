// The tables the game's shaders read, on WebGL2 (imported as `package::table`).
//
// Everywhere else a table is a read-only storage buffer, which WebGL2 doesn't have. There (the
// `webgl` feature, whose shaders have the `TABLE_TEXTURES` def) `gpu_table.rs` keeps the same bytes
// in an `Rgba32Uint` texture, 16 to a texel in reading order. Its last texel tells how many the
// table has.

// gpu_table::TABLE_WIDTH, as a power of two.
const TABLE_WIDTH_LOG2: u32 = 11u;

fn table_place(i: u32) -> vec2<i32> {
    return vec2<i32>(i32(i & ((1u << TABLE_WIDTH_LOG2) - 1u)), i32(i >> TABLE_WIDTH_LOG2));
}

// Bytes 16 i to 16 i + 15.
fn table_row(table: texture_2d<u32>, i: u32) -> vec4<u32> {
    return textureLoad(table, table_place(i), 0);
}

fn table_floats(table: texture_2d<u32>, i: u32) -> vec4<f32> {
    return bitcast<vec4<f32>>(table_row(table, i));
}

// Bytes 4 i to 4 i + 3.
fn table_word(table: texture_2d<u32>, i: u32) -> u32 {
    return table_row(table, i >> 2u)[i & 3u];
}

// How many rows of 16 bytes the table has.
fn table_rows(table: texture_2d<u32>) -> u32 {
    return textureLoad(table, vec2<i32>(textureDimensions(table)) - vec2<i32>(1), 0).x;
}

// The same of table `layer` of a stack (`gpu_table::TableStack`).
fn stacked_row(tables: texture_2d_array<u32>, layer: i32, i: u32) -> vec4<u32> {
    return textureLoad(tables, table_place(i), layer, 0);
}

fn stacked_floats(tables: texture_2d_array<u32>, layer: i32, i: u32) -> vec4<f32> {
    return bitcast<vec4<f32>>(stacked_row(tables, layer, i));
}

fn stacked_word(tables: texture_2d_array<u32>, layer: i32, i: u32) -> u32 {
    return stacked_row(tables, layer, i >> 2u)[i & 3u];
}
