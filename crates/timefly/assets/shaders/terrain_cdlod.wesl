// CDLOD vertex math for the region terrain (M2 design §6.3), shared by terrain.wesl (the main
// pass) and terrain_prepass.wesl (depth, normal and shadow passes), so every pass displaces a
// vertex identically. WGSL with a volcanic feature buffer and one import, the shared noise (for the
// detail relief), but for WebGL2's table: the GPU parity test (tests/region_gpu.rs) compiles it on
// its own, with noise.wesl in place of the import, and a compute entry point.
//
// It mirrors timefly_core::terrain operation for operation: `cdlod_morph` is `morph_vertex`,
// `blended_height` is `blended_height_m`, the drop in `cdlod_vertex` is `curvature_drop_m`,
// `terrain_normal` is `surface_normal`, `blended_water` is `blended_water`, `detail_relief` is
// `detail::detail_relief_m`, `blend_ecology` is `drawn_ground::detail_ecology`, and an
// unmorphed vertex's height is `drawn_ground::vertex_ground_m` (M4 Task 5).
// Heights are R32Float, which baseline WebGPU cannot filter, so they are read with textureLoad
// and interpolated by hand, as the Rust reference does.
//
// Units: metres, +x east, -z north, +y up, sea level at y = 0. Two horizontal frames (M4 Task
// 1): positions drawn (vertices, the camera, fragments' world positions) are in render space,
// region-local space less the render origin (`crate::render_origin`); the field lookups
// (`blended_height`, `blended_water`, `terrain_normal`) take region-local xz (`to_local`). A
// vertex's own height is read at texel coordinates made from its whole cells
// (`vertex_height`), never from its render position plus the origin, so it does not depend on
// the origin. Texture texel (col, row) holds field column col (west to east) and row row
// (north to south).
//
// Detail relief (M4 Task 5): below the 293 m texels the vertex adds sub-texel relief from the
// shared noise, anchored to the finest-cell lattice in exact integer arithmetic (the vertex's
// whole cells and its morph offset, never a position in metres; see
// timefly_core::terrain::detail), with octaves weighted by the vertex's quad, its LOD's grown
// by its morph factor so a fully morphed vertex matches the coarser patch beside it.

import package::noise::{gradient_noise2, gradient_noise2_grad};
@if(TABLE_TEXTURES)
import package::table::{table_floats, table_rows};

// Surveyed banks already have world heights and follow the survey chunk's
// curvature. Their mesh tag is outside the patch buffer (terrain/mod.rs).
const SURVEY_SHORE_TAG: u32 = 0xffffffffu;

// The buffer header, written once per frame (`TerrainParams` in terrain/material.rs).
struct TerrainParams {
    // xyz: the main camera (render space, m); w: sea level (0, heights are effective
    // elevation). The camera comes from here, never from the view, so the shadow passes morph
    // and drop vertices exactly as the main pass does.
    camera: vec4<f32>,
    // x: finest quad (m); y: the root's minimum corner (m); z: Earth radius (m); w: quads per
    // patch side.
    lattice: vec4<f32>,
    // x: size (m); y: texel spacing (m); z: resolution; w: blend start e0 (m).
    inner: vec4<f32>,
    // x: size (m); y: texel spacing (m); z: resolution; w: blend end e1 (m).
    apron: vec4<f32>,
    // xy: the render origin in finest-grid cells from the root's minimum corner (u32 bits,
    // `origin_cells`); z: the ground under the camera (m): the morph distance's vertical term is
    // the camera's height above it, as the selection's is (M4 Task 2); w: paint noise reduction.
    origin: vec4<f32>,
    // x > 0.5: wireframe view; y: fog start (m); z: fog scale (`ViewRanges` in
    // terrain/view.rs, see `fog_position`); w: the first shadow cascade's far bound (m), which
    // tells the prepass which cascade it draws (`terrain_prepass.wesl`, M4 Task 5).
    shading: vec4<f32>,
    // What the bed is made of while the camera is under water (`bed.wesl`).
    bed_shallow: vec4<f32>,
    bed_deep: vec4<f32>,
    bed_depths: vec4<f32>,
}

struct TerrainLook {
    // rgb: the hue shadowed light shifts toward (luminance 1); a: strength.
    shadow: vec4<f32>,
    // x: full-sun illumination; y: ramp amount; z: brush strength; w: centre latitude (deg).
    light: vec4<f32>,
    // x: relief exaggeration for shading; y: the era's sea-level anomaly (m), for the snowline;
    // z: the ramp floor for snow; w: the hue factor for shaded snow.
    relief: vec4<f32>,
    // xyz: the region centre's unit direction (era frame); w: Earth's radius (m).
    frame_center: vec4<f32>,
    // xyz: unit tangent toward north at the centre (local -z).
    frame_north: vec4<f32>,
    // xyz: unit tangent toward east at the centre (local +x).
    frame_east: vec4<f32>,
    // xyz: the prevailing wind's 3D axis W (tangent at the centre).
    // w: 1 when the dunes are drawn, 0 under --no-dunes (desert_at skips the dune work).
    wind: vec4<f32>,
    // x: main dune spacing (m); y: small dune spacing (m); z: main period (s); w: small period (s).
    dunes: vec4<f32>,
    // x: the sand-sea mask's noise scale (m); y: mean rock band thickness (m); z: the band warp's
    // amplitude (m); w: the slope (rise over run) from which dry bare
    // ground shows bands (BAND_FULL_SLOPE below is where they reach full weight).
    patterns: vec4<f32>,
    // xyz: the unit direction toward the region's sun (REGION_SUN_DIRECTION), for
    // bound_dune_tilt; w: 1 where the region's city has garden suburbs (`garden_suburb_region`).
    sun: vec4<f32>,
    // x: how far from the camera the canopy floor darkens (m: the shrubs' range); y: the band
    // it fades out over (m: their crossfade band). z: the era has forests. w: the city
    // roofscape takes the present-day palette (METRO_ROOF_GRAVEL).
    plants: vec4<f32>,
    dune_waves: array<vec4<f32>, 12>,
    // Where the tunnels of up to two mines come out of the hill, and the ground is left out, two
    // to each: xyz, its floor at the mouth and where the hill has closed over it (local m); w,
    // half its width and its height (m). Zeros where there are fewer.
    mouths: array<vec4<f32>, 4>,
    // The region's sky as its water reflects it (`WaterLook`): rgb, the zenith's colour; w, the
    // reflectance straight down. Then rgb, the horizon's colour; w, 1 where no wood lines the
    // rivers (`bare_banks`).
    sky_zenith: vec4<f32>,
    sky_horizon: vec4<f32>,
    // Where the region's fields may be in flower, two to each part: its box (local m: west,
    // north, east, south); then the rolls of the fields under the flower (x to y) and which
    // flower (z: FLOWER_*). Zeros past the last.
    flowers: array<vec4<f32>, 16>,
    // The land in bloom, three to each part: its box, as above; the flowers' colour, and how
    // much of what they cover they hide; then the heights (m) they grow between, how wide their
    // drifts are (m; 0 for the crowns of trees) and the noise's level at the edge of one. Zeros
    // past the last.
    blooms: array<vec4<f32>, 12>,
}

@if(!TABLE_TEXTURES) {
@group(constants::MATERIAL_BIND_GROUP) @binding(115) var<storage, read> volcanic_features: array<vec4<f32>>;

fn ground_feature(row: u32) -> vec4<f32> {
    return volcanic_features[row];
}

fn last_feature() -> vec4<f32> {
    return volcanic_features[arrayLength(&volcanic_features) - 1u];
}
}

@if(TABLE_TEXTURES) {
@group(constants::MATERIAL_BIND_GROUP) @binding(115) var volcanic_features: texture_2d<u32>;

fn ground_feature(row: u32) -> vec4<f32> {
    return table_floats(volcanic_features, row);
}

fn last_feature() -> vec4<f32> {
    return ground_feature(table_rows(volcanic_features) - 1u);
}
}

// The active settlement tiles append sparse roof pages to the terrain feature buffer.
// Negative directory entries flag mapped surface streets (mapped_roofs::append_atlas).
fn survey_page(header: u32, bounds: vec4<i32>, page: vec2<i32>) -> f32 {
    let at = page - bounds.xy;
    if any(at < vec2<i32>(0)) || any(at >= bounds.zw) { return 0.0; }
    let i = u32(at.y * bounds.z + at.x);
    return ground_feature(header + 1u + i / 4u)[i % 4u];
}

// Blend across page boundaries. Give a mapped street its whole block, then
// let the painted lanes return over the neighbouring unsurveyed blocks.
fn surveyed_streets(xz: vec2<f32>) -> f32 {
    let header = u32(last_feature().x);
    if header == 0u { return 0.0; }
    let bounds = vec4<i32>(ground_feature(header));
    let q = xz / 192.0 - 0.5;
    let p = vec2<i32>(floor(q));
    let f = fract(q);
    let flags = vec4<f32>(
        survey_page(header, bounds, p),
        survey_page(header, bounds, p + vec2<i32>(1, 0)),
        survey_page(header, bounds, p + vec2<i32>(0, 1)),
        survey_page(header, bounds, p + vec2<i32>(1, 1)),
    );
    let streets = select(vec4<f32>(0.0), vec4<f32>(1.0), flags < vec4<f32>(0.0));
    let pair = mix(streets.xz, streets.yw, f.x);
    return smoothstep(0.0, 0.25, mix(pair.x, pair.y, f.y));
}

// Each 12 m cell contains sixteen 3 m roof samples, RGB444 and a neighborhood bit.
fn surveyed_roof_cell(xz: vec2<f32>) -> u32 {
    let header = u32(last_feature().x);
    if header == 0u { return 0u; }
    let bounds = vec4<i32>(ground_feature(header));
    let cell = vec2<i32>(floor(xz / 12.0));
    let page = vec2<i32>(floor(xz / 192.0));
    let entry = survey_page(header, bounds, page);
    let start = u32(select(entry, -1.0 - entry, entry < 0.0));
    if start == 0u { return 0u; }
    let within = vec2<u32>(cell - 16 * page);
    let j = within.y * 16u + within.x;
    return bitcast<u32>(ground_feature(start + j / 4u)[j % 4u]);
}

// The rows of the records near xz (`volcanic_rows` in terrain/material.rs): its 8192 m bin,
// then, in a non-empty bin, its 512 m sub-bin (both clamped, as the CPU bins them).
// The records at xz: `[start, end)`, with the landmark pads last, from z on (`[start, z)` holds
// the craters alone).
// The six share vectors precede the tree. The CPU supplies them from Cover::shares.
fn surveyed_shares(kind: u32) -> vec4<f32> {
    return ground_feature(u32(ground_feature(0u).z) - 7u + kind);
}

fn surveyed_land_at(p: vec2<f32>) -> u32 {
    let header = ground_feature(0u);
    var i = u32(header.z);
    let stop = i + u32(header.w);
    var rank = 1e20;
    var kind = 0u;
    while i < stop {
        let a = ground_feature(i);
        let b = ground_feature(i + 1u);
        if b.z == 0.0 {
            if any(p < a.xy) || any(p > a.zw) {
                i += u32(b.w);
                continue;
            }
        } else if b.w < rank {
            let edges = vec3<f32>(
                (a.z-a.x)*(p.y-a.y) - (a.w-a.y)*(p.x-a.x),
                (b.x-a.z)*(p.y-a.w) - (b.y-a.w)*(p.x-a.z),
                (a.x-b.x)*(p.y-b.y) - (a.y-b.y)*(p.x-b.x));
            if all(edges >= vec3<f32>(0.0)) || all(edges <= vec3<f32>(0.0)) {
                rank = b.w;
                kind = u32(b.z);
            }
        }
        i += 2u;
    }
    return kind;
}

fn volcanic_range(xz: vec2<f32>) -> vec3<u32> {
    if ground_feature(0u).x == 0.0 { return vec3<u32>(0u); }
    let b = clamp(floor(xz / 8192.0 + vec2<f32>(32.0)), vec2<f32>(0.0), vec2<f32>(63.0));
    let bin = ground_feature(1u + u32(b.y) * 64u + u32(b.x));
    if bin.z == 0.0 { return vec3<u32>(0u); }
    let sub = clamp(floor((xz - (b - vec2<f32>(32.0)) * 8192.0) / 512.0), vec2<f32>(0.0), vec2<f32>(15.0));
    let span = ground_feature(u32(bin.z) + u32(sub.y) * 16u + u32(sub.x));
    if span.w == 0.0 { return vec3<u32>(span.xyz); }
    // A crowded sub-bin splits into 64 m cells.
    let corner = (b - vec2<f32>(32.0)) * 8192.0 + sub * 512.0;
    let cell = clamp(floor((xz - corner) / 64.0), vec2<f32>(0.0), vec2<f32>(7.0));
    return vec3<u32>(ground_feature(u32(span.w) + u32(cell.y) * 8u + u32(cell.x)).xyz);
}

// One selected patch (`PatchInstance` in terrain/material.rs), indexed by the entity's MeshTag.
struct PatchInstance {
    // xy: origin in finest-grid cells from the root's minimum corner; z: LOD; w: 2^LOD.
    cells: vec4<u32>,
    // x: morph start (m); y: morph end (m); z: patch size (m); w: reserved.
    morph: vec4<f32>,
}

struct TerrainBuffer {
    params: TerrainParams,
    patches: array<PatchInstance>,
}

struct Morphed {
    // Render space.
    xz: vec2<f32>,
    // The same in finest cells: xz is this times the quad.
    at: vec2<f32>,
    k: f32,
    // The vertex's whole cells from the root's minimum corner, and how far (in cells) its odd
    // indices slid toward the even ones: the morphed position is `cell - slide`.
    cell: vec2<u32>,
    slide: vec2<f32>,
}

struct CdlodVertex {
    // The displaced position: morphed xz, drawn height minus the curvature drop.
    world: vec3<f32>,
    // The drawn height at the morphed xz, before the drop: the blended height plus the relief.
    height: f32,
    // The morph factor.
    k: f32,
    // The morphed position in finest cells from the anchor's (`cell - slide` less the origin's
    // cells and the anchor), small near the camera, where its f32 keeps its precision: the
    // fragment rebuilds whole cells and a fraction from it, and its footprint from its
    // derivatives. Measured from the render origin (up to 32,768 cells off) an f32 resolves only
    // 1/256 cell, about a millimetre, which at a 2 m eye is about a pixel (fix round 1).
    cells: vec2<f32>,
    // The camera's cell off the render origin's (`camera_anchor`), the same for every vertex of
    // the frame, passed flat so the fragment adds back exactly what the vertex took off.
    anchor: vec2<i32>,
    // The ecology field's roughness and water fade at the vertex (`blend_ecology`).
    ecology: vec2<f32>,
    // The detail relief and the rock layers' offset (`strata_offset`) in `height`.
    relief: f32,
    // The quad the relief's octaves were weighted by: quad × 2^lod × (1 + k).
    lod_quad: f32,
    // How far the river floors lowered `height` (`river_lowered`, ≥ 0): the fragment adds it
    // back to colour by the ground's own height, so a lowered trench is not painted as beach.
    river_drop: f32,
}

// The render origin's cells from the root's minimum corner (`RenderOrigin::cells`).
fn origin_cells(params: TerrainParams) -> vec2<u32> {
    return bitcast<vec2<u32>>(params.origin.xy);
}

// The render origin in region-local metres: exact, since its cells are whole multiples of the
// origin's step and the quad and root are exact.
fn origin_local(params: TerrainParams) -> vec2<f32> {
    return vec2<f32>(origin_cells(params)) * params.lattice.x + params.lattice.y;
}

// A render-space position's region-local xz, for the field lookups.
fn to_local(params: TerrainParams, render_xz: vec2<f32>) -> vec2<f32> {
    return render_xz + origin_local(params);
}

// The whole-number patch grid index of a mesh vertex, whose position is (i, 0, j) / quads.
// Snapping by index (spec §7.2), never by rounding world positions.
fn grid_index_of(position: vec3<f32>, params: TerrainParams) -> vec2<u32> {
    return vec2<u32>(round(position.xz * params.lattice.w));
}

// `morph_vertex`: cells are exact integers, drawn from the render origin's cell; odd indices
// slide toward the even index below (ruling R12) by the morph factor, in index space. The
// distance's vertical term is the camera's height above the ground under it, never below zero:
// one number per frame, so a shared vertex morphs alike in every patch.
fn cdlod_morph(grid_index: vec2<u32>, inst: PatchInstance, params: TerrainParams) -> Morphed {
    let quad = params.lattice.x;
    let cell = inst.cells.xy + grid_index * inst.cells.w;
    let rel = vec2<f32>(vec2<i32>(cell) - vec2<i32>(origin_cells(params)));
    let p = rel * quad;
    let cam = params.camera.xyz;
    let dx = p.x - cam.x;
    let dz = p.y - cam.z;
    let cy = max(cam.y - params.origin.z, 0.0);
    let d = sqrt((dx * dx + cy * cy) + dz * dz);
    let k = clamp((d - inst.morph.x) / (inst.morph.y - inst.morph.x), 0.0, 1.0);
    let odd = vec2<f32>(grid_index & vec2<u32>(1u));
    let slide = odd * k * f32(inst.cells.w);
    let at = rel - slide;
    let xz = at * quad;
    return Morphed(xz, at, k, cell, slide);
}

// A field's texel coordinate at region-local xz. field: (size m, spacing m, resolution, unused).
fn field_uv(field: vec4<f32>, xz: vec2<f32>) -> vec2<f32> {
    return (xz + vec2<f32>(field.x * 0.5)) / field.y;
}

// Where a point lies in one field: the texel at its cell's low corner, clamped to the field, and
// how far across the cell it is (0..1).
struct FieldSpot {
    texel: vec2<i32>,
    f: vec2<f32>,
}

// The spot at region-local `origin + offset`. `field_uv` counts texels from the field's corner in
// one f32, which past texel 512 steps by 6e-5 texel: 18 mm in the inner field. Up close those
// steps cut a river's edge into teeth (the Nigeria shot, 2026-12-27). Here the whole texels of
// `origin` are taken off first, so a point given from the render origin keeps the precision of
// its `offset`.
fn field_spot(field: vec4<f32>, origin: vec2<f32>, offset: vec2<f32>) -> FieldSpot {
    let last = field.z - 1.0;
    let corner = origin + vec2<f32>(field.x * 0.5);
    let whole = floor(corner / field.y);
    let at = ((corner - whole * field.y) + offset) / field.y;
    let step = floor(at);
    let texel = whole + step;
    let low = texel < vec2<f32>(0.0);
    let high = texel > vec2<f32>(last - 1.0);
    let f = select(select(at - step, vec2<f32>(1.0), high), vec2<f32>(0.0), low);
    return FieldSpot(vec2<i32>(clamp(texel, vec2<f32>(0.0), vec2<f32>(last - 1.0))), f);
}

// `LodSettings::field_cells`: a field's first texel in finest cells from the root's minimum
// corner, and its texel spacing in cells. Whole numbers for every region field, recovered
// exactly by rounding.
fn field_cells(params: TerrainParams, field: vec4<f32>) -> vec2<i32> {
    let quad = params.lattice.x;
    let start = (-params.lattice.y - field.x * 0.5) / quad;
    return vec2<i32>(i32(round(start)), i32(round(field.y / quad)));
}

// The texel coordinate of the morphed position `cell - slide` in one field, from whole cells:
// the same from every render origin.
fn cell_uv(params: TerrainParams, field: vec4<f32>, cell: vec2<u32>, slide: vec2<f32>) -> vec2<f32> {
    let f = field_cells(params, field);
    return (vec2<f32>(vec2<i32>(cell) - f.x) - slide) / f32(f.y);
}

// Bilinear height of one field at texel coordinate `at`, clamped to the field
// (`sample_clamped`). field: (size m, spacing m, resolution, unused).
fn field_height_at(tex: texture_2d<f32>, field: vec4<f32>, at: vec2<f32>) -> f32 {
    let last = field.z - 1.0;
    let uv = clamp(at, vec2<f32>(0.0), vec2<f32>(last));
    let c0 = min(floor(uv), vec2<f32>(last - 1.0));
    let f = uv - c0;
    let i = vec2<i32>(c0);
    let h00 = textureLoad(tex, i, 0).r;
    let h10 = textureLoad(tex, i + vec2<i32>(1, 0), 0).r;
    let h01 = textureLoad(tex, i + vec2<i32>(0, 1), 0).r;
    let h11 = textureLoad(tex, i + vec2<i32>(1, 1), 0).r;
    let top = h00 + (h10 - h00) * f.x;
    let bottom = h01 + (h11 - h01) * f.x;
    return top + (bottom - top) * f.y;
}

// Bilinear height of one field at region-local xz.
fn field_height(tex: texture_2d<f32>, field: vec4<f32>, xz: vec2<f32>) -> f32 {
    return field_height_at(tex, field, field_uv(field, xz));
}

// Crater::reach: past it the record leaves the ground alone. A plug's wall fades out 260 m past
// its extent; a pad (kind -3) reaches its corners and its shoulder; a relief knob (kind -4)
// its radius.
fn crater_reach(vent: vec4<f32>, shape: vec4<f32>) -> f32 {
    if shape.w == -9.0 { return vent.z + shape.y + shape.z; }
    if shape.w == -7.0 { return max(vent.z, shape.z); }
    if shape.w == -4.0 { return vent.z; }
    // A gorge segment (kind -5) reaches its walls' top, GORGE_RELIEF_M above its floor; its
    // water (kind -6) its band.
    if shape.w == -5.0 { return vent.z + shape.y + GORGE_RELIEF_M / GORGE_WALL_SLOPE; }
    if shape.w == -6.0 { return vent.z + shape.y; }
    if shape.w == -3.0 || shape.w == -8.0 || shape.w == -10.0 { return length(vec2<f32>(vent.z, shape.z)) + shape.y; }
    if shape.w == -1.0 { return max(vent.z + 400.0, shape.z + 260.0); }
    return vent.z + 400.0;
}

// `GORGE_RELIEF_M`, `GORGE_WALL_SLOPE` in timefly_core's volcano.rs.
const GORGE_RELIEF_M: f32 = 600.0;
const GORGE_WALL_SLOPE: f32 = 1.25;
// `GORGE_RUNNING_GRADE`, `GORGE_RIBBON_M` in timefly_core.
const GORGE_RUNNING_GRADE: f32 = 1e-5;
const GORGE_RIBBON_M: f32 = 500.0;

// Crater::along_segment: (out, value) of a gorge segment or its water at xz: how far out from
// the segment (half length vent.z, turned shape.x) xz lies, and the floor or level at the
// segment's nearest point (vent.w at the middle, shape.z per metre along).
fn gorge_along(vent: vec4<f32>, shape: vec4<f32>, xz: vec2<f32>) -> vec2<f32> {
    let cs = vec2<f32>(cos(shape.x), sin(shape.x));
    let delta = xz - vent.xy;
    let along = clamp(dot(delta, cs), -vent.z, vent.z);
    return vec2<f32>(length(delta - cs * along), vent.w + shape.z * along);
}

// A gorge segment (Crater::gorge): h lowered to the floor within shape.y of the segment, the
// walls rising GORGE_WALL_SLOPE per metre out from there; never raised.
fn gorge_cut(vent: vec4<f32>, shape: vec4<f32>, xz: vec2<f32>, h: f32) -> f32 {
    let a = gorge_along(vent, shape, xz);
    // A rounded bed (-9) stores the shoulder distance in place of grade.
    if shape.w == -9.0 {
        let t = clamp((a.x - shape.y) / shape.z, 0.0, 1.0);
        return h - max(h - vent.w, 0.0) * (1.0 - t*t*(3.0 - 2.0*t));
    }
    return min(h, a.y + GORGE_WALL_SLOPE * max(a.x - shape.y, 0.0));
}

// GroundFeature::height for pads (-3), level grounds (-10) and channel beds and banks (-8).
fn terrace_height(vent: vec4<f32>, shape: vec4<f32>, xz: vec2<f32>, h: f32) -> f32 {
    let cs = vec2<f32>(cos(shape.x), sin(shape.x));
    let delta = xz - vent.xy;
    let u = abs(dot(delta, cs)) - vent.z;
    let v = abs(dot(delta, vec2<f32>(-cs.y, cs.x))) - shape.z;
    let out = length(max(vec2<f32>(u, v), vec2<f32>(0.0)));
    if out >= shape.y { return h; }
    let t = out / shape.y;
    return vent.w + (h - vent.w) * (t*t*(3.0 - 2.0*t));
}

// `LevelGround::relief_share`: the share of the detail relief left at xz, none on a level ground.
fn level_relief(xz: vec2<f32>) -> f32 {
    var share = 1.0;
    let span = volcanic_range(xz);
    var i = span.z;
    while i < span.y {
        let idx = i;
        i += 2u;
        let shape = ground_feature(idx + 1u);
        if shape.w != -10.0 { continue; }
        let pad = ground_feature(idx);
        share = min(share, terrace_height(vec4<f32>(pad.xyz, 0.0), shape, xz, 1.0));
    }
    return share;
}

// The surveys of the great waterfalls and the hilly cities (`timefly_core::region::falls_ground`,
// laid out by `FallsGround::rows` from the row the buffer's last row names).
struct FallsPatch {
    // Its centre (region-local m), then the cosine and sine of its yaw.
    place: vec4<f32>,
    // Its half extent along u and v, its nodes' step and its shoulder (m).
    size: vec4<f32>,
    // Its columns and rows, its first node's row and what its levels count from (m), or
    // FALLS_LAND_BASE_M on a city's hills, which hold no water.
    nodes: vec4<f32>,
}

// A point's four nodes, their heights and their waters (`NodeWater::pack`; on a city's hills the share of
// the ground they take), and its place among them.
struct FallsTaps {
    heights: vec4<f32>,
    waters: vec4<f32>,
    f: vec2<f32>,
}

fn falls_patch(header: u32, k: u32) -> FallsPatch {
    let row = header + 1u + 3u * k;
    return FallsPatch(ground_feature(row), ground_feature(row + 1u), ground_feature(row + 2u));
}

// `FallsPatch::own`.
fn falls_own(p: FallsPatch, xz: vec2<f32>) -> vec2<f32> {
    let d = xz - p.place.xy;
    return vec2<f32>(d.x * p.place.z + d.y * p.place.w, d.y * p.place.z - d.x * p.place.w);
}

// `FallsPatch::weight`, of a point's own place.
fn falls_weight(p: FallsPatch, own: vec2<f32>) -> f32 {
    let inside = p.size.xy - abs(own);
    let t = clamp(min(inside.x, inside.y) / p.size.w, 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

fn falls_node(p: FallsPatch, k: u32) -> vec2<f32> {
    let row = ground_feature(u32(p.nodes.z) + k / 2u);
    return select(row.xy, row.zw, k % 2u == 1u);
}

fn falls_taps(p: FallsPatch, own: vec2<f32>) -> FallsTaps {
    let at = (own + p.size.xy) / p.size.z;
    let low = clamp(floor(at), vec2<f32>(0.0), p.nodes.xy - 2.0);
    let columns = u32(p.nodes.x);
    let k = u32(low.y) * columns + u32(low.x);
    var heights = vec4<f32>(0.0);
    var waters = vec4<f32>(0.0);
    for (var i = 0u; i < 4u; i++) {
        let node = falls_node(p, k + (i & 1u) + (i >> 1u) * columns);
        heights[i] = node.x;
        waters[i] = node.y;
    }
    return FallsTaps(heights, waters, at - low);
}

fn falls_height(taps: FallsTaps) -> f32 {
    return four_taps(taps.heights, taps.f);
}

fn falls_is_land(p: FallsPatch) -> bool {
    return p.nodes.w == FALLS_LAND_BASE_M;
}

// `Taps::share`.
fn falls_share(taps: FallsTaps) -> f32 {
    return four_taps(taps.waters, taps.f);
}

// `FallsGround::fold`: the ground at xz where the fields' is h high.
fn falls_fold(xz: vec2<f32>, h: f32) -> f32 {
    let header = u32(last_feature().w);
    if header == 0u { return h; }
    var ground = h;
    let count = u32(ground_feature(header).x);
    var k = 0u;
    while k < count {
        let idx = k;
        k += 1u;
        let p = falls_patch(header, idx);
        let own = falls_own(p, xz);
        var w = falls_weight(p, own);
        if w <= 0.0 { continue; }
        let taps = falls_taps(p, own);
        if falls_is_land(p) { w *= falls_share(taps); }
        ground += (falls_height(taps) - ground) * w;
    }
    return ground;
}

// `FallsGround::light_step_m`, 1e9 off the surveys.
fn falls_light_step(xz: vec2<f32>, coarse: f32) -> f32 {
    var step = 1e9;
    let header = u32(last_feature().w);
    if header == 0u { return step; }
    let count = u32(ground_feature(header).x);
    var k = 0u;
    while k < count {
        let idx = k;
        k += 1u;
        let p = falls_patch(header, idx);
        let own = falls_own(p, xz);
        let w = falls_weight(p, own);
        if w <= 0.0 { continue; }
        if falls_is_land(p) {
            let share = w * falls_share(falls_taps(p, own));
            step = min(step, coarse + (p.size.z - coarse) * share);
        } else {
            step = min(step, FALLS_LIGHT_STEP_M);
        }
    }
    return step;
}

// `FallsGround::surveyed_share`: how much of the ground at xz is a hilly city's survey.
fn surveyed_hills(xz: vec2<f32>) -> f32 {
    var share = 0.0;
    let header = u32(last_feature().w);
    if header == 0u { return share; }
    let count = u32(ground_feature(header).x);
    var k = 0u;
    while k < count {
        let idx = k;
        k += 1u;
        let p = falls_patch(header, idx);
        if !falls_is_land(p) { continue; }
        let own = falls_own(p, xz);
        let w = falls_weight(p, own);
        if w > 0.0 { share = max(share, w * falls_share(falls_taps(p, own))); }
    }
    return share;
}

struct FallsAt {
    found: bool,
    relief: f32,
    hills: f32,
    step: f32,
}

// Combined `falls_light_step`, `surveyed_hills`, and `falls_relief` in a single pass over the
// falls surveys at xz (forward loop overwrites water patches so the last matching patch wins,
// matching `falls_relief`'s backward scan).
fn falls_at(xz: vec2<f32>, coarse: f32) -> FallsAt {
    var out = FallsAt(false, 1.0, 0.0, 1e9);
    let header = u32(last_feature().w);
    if header == 0u { return out; }
    let count = u32(ground_feature(header).x);
    var k = 0u;
    while k < count {
        let idx = k;
        k += 1u;
        let p = falls_patch(header, idx);
        let own = falls_own(p, xz);
        let w = falls_weight(p, own);
        if w <= 0.0 { continue; }
        let taps = falls_taps(p, own);
        if falls_is_land(p) {
            let share = w * falls_share(taps);
            out.hills = max(out.hills, share);
            out.step = min(out.step, coarse + (p.size.z - coarse) * share);
        } else {
            out.step = min(out.step, FALLS_LIGHT_STEP_M);
            let codes = vec4<u32>(taps.waters);
            let levels = vec4<f32>(codes & vec4<u32>(0x3fffu)) * 0.1;
            let high = max(max(levels.x, levels.y), max(levels.z, levels.w));
            out.found = true;
            out.relief = clamp((falls_height(taps) - p.nodes.w - high) / FALLS_RELIEF_RISE_M, 0.0, 1.0);
        }
    }
    return out;
}

// Whether a falls' survey lies over xz (`x > 0.0`), and its `FallsGround::relief_share` (`y`).
// Same patch lookup and relief formula as `falls_water`, without the water surface's flow or
// pool math: terrain.wesl and cdlod_vertex only need these two fields.
fn falls_relief(xz: vec2<f32>) -> vec2<f32> {
    let header = u32(last_feature().w);
    if header == 0u { return vec2<f32>(0.0, 1.0); }
    var k = u32(ground_feature(header).x);
    while k > 0u {
        k -= 1u;
        let p = falls_patch(header, k);
        let own = falls_own(p, xz);
        if falls_is_land(p) || falls_weight(p, own) <= 0.0 { continue; }
        let taps = falls_taps(p, own);
        let codes = vec4<u32>(taps.waters);
        let levels = vec4<f32>(codes & vec4<u32>(0x3fffu)) * 0.1;
        let high = max(max(levels.x, levels.y), max(levels.z, levels.w));
        let height = falls_height(taps);
        let relief = clamp((height - p.nodes.w - high) / FALLS_RELIEF_RISE_M, 0.0, 1.0);
        return vec2<f32>(1.0, relief);
    }
    return vec2<f32>(0.0, 1.0);
}

// The water of the last falls' survey over xz (`FallsGround::water`).
struct FallsWater {
    // Whether a falls' survey lies over xz.
    found: bool,
    // The surface over the ground (m), negative where there is none, and its flow (m/s, region +x
    // and +z).
    thickness: f32,
    flow: vec2<f32>,
    // The water nearest xz over the survey's ground (m), on dry land too.
    nearest: f32,
    // `FallsGround::relief_share`.
    relief: f32,
}

fn falls_water(xz: vec2<f32>) -> FallsWater {
    var out = FallsWater(false, 0.0, vec2<f32>(0.0), 0.0, 1.0);
    let header = u32(last_feature().w);
    if header == 0u { return out; }
    var k = u32(ground_feature(header).x);
    while k > 0u {
        k -= 1u;
        let p = falls_patch(header, k);
        let own = falls_own(p, xz);
        if falls_is_land(p) || falls_weight(p, own) <= 0.0 { continue; }
        let taps = falls_taps(p, own);
        // All four nodes at once. Do not walk them in a loop that indexes an array: Apple's shader
        // compiler gave the wrong water for some of them, though only in the water's own material,
        // so the river below Kegon Falls had holes in it (bug shots, 2026-12-30).
        let shares = vec4<f32>(
            (1.0 - taps.f.x) * (1.0 - taps.f.y), taps.f.x * (1.0 - taps.f.y),
            (1.0 - taps.f.x) * taps.f.y, taps.f.x * taps.f.y,
        );
        // `NodeWater::unpack`.
        let codes = vec4<u32>(taps.waters);
        let levels = vec4<f32>(codes & vec4<u32>(0x3fffu)) * 0.1;
        let ways = vec4<f32>((codes >> vec4<u32>(14u)) & vec4<u32>(63u)) * 0.09817477;
        let speeds = vec4<f32>((codes >> vec4<u32>(20u)) & vec4<u32>(7u));
        let shown = select(vec4<f32>(0.0), shares, (codes >> vec4<u32>(23u)) != vec4<u32>(0u));
        let moving = speeds > vec4<f32>(0.0);
        // `NodeWater::blended_m`: a node with no speed stands under a brink.
        let sunk = min(levels, taps.heights - p.nodes.w - UNDER_BRINK_M);
        let share = dot(shown, vec4<f32>(1.0));
        let level = dot(shown, select(sunk, levels, moving));
        let running = dot(shown, select(vec4<f32>(0.0), vec4<f32>(1.0), moving));
        let flow = vec2<f32>(dot(shown * speeds, cos(ways)), dot(shown * speeds, sin(ways)));
        let high = max(max(levels.x, levels.y), max(levels.z, levels.w));
        let height = falls_height(taps);
        out.found = true;
        out.nearest = p.nodes.w + dot(shares, levels) - height;
        out.relief = clamp((height - p.nodes.w - high) / FALLS_RELIEF_RISE_M, 0.0, 1.0);
        out.thickness = -NO_WATER_DROP_M;
        var turned = vec2<f32>(0.0);
        if share > 0.0 {
            out.thickness = p.nodes.w + level / share - height;
            turned = select(vec2<f32>(0.0), flow / max(running, 1e-6), running > 0.0);
        }
        // The river below stands level in to the cliff, over the nodes under the brink that it
        // reaches (`NodeWater::is_pool`).
        let is_shown = (codes >> vec4<u32>(23u)) != vec4<u32>(0u);
        let pools = is_shown & !moving & (levels > taps.heights - p.nodes.w);
        let pooled = select(vec4<f32>(1e9), levels, pools);
        let pool = min(min(pooled.x, pooled.y), min(pooled.z, pooled.w));
        let foot = select(vec4<f32>(0.0), shown, levels < vec4<f32>(pool + LEDGE_M));
        let foot_share = dot(foot, vec4<f32>(1.0));
        if pool < 1e8 && foot_share > 0.0 {
            let foot_level = p.nodes.w + dot(foot, levels) / foot_share;
            if foot_level - height > out.thickness {
                out.thickness = foot_level - height;
                let struck = select(speeds, vec4<f32>(FOOT_MPS), pools);
                let runs = dot(foot, select(vec4<f32>(0.0), vec4<f32>(1.0), struck > vec4<f32>(0.0)));
                turned = vec2<f32>(dot(foot * struck, cos(ways)), dot(foot * struck, sin(ways)))
                    / max(runs, 1e-6);
            }
            // On the cliff between them: the river that is nearer in height.
            let rest = shares - foot;
            let rest_share = dot(rest, vec4<f32>(1.0));
            let over = p.nodes.w + dot(rest, levels) / max(rest_share, 1e-6);
            let upper = rest_share > 1e-6 && over - height < height - foot_level;
            out.nearest = select(foot_level, over, upper) - height;
        }
        out.flow = vec2<f32>(
            turned.x * p.place.z - turned.y * p.place.w, turned.y * p.place.z + turned.x * p.place.w,
        );
        return out;
    }
    return out;
}

// `RELIEF_RISE_M` in falls_ground.rs, and `NO_WATER_DROP_M`: how far a dry node's water lies under it.
const FALLS_RELIEF_RISE_M: f32 = 4.0;
// `LAND_BASE_M` and `FALLS_LIGHT_STEP_M` in falls_ground.rs.
const FALLS_LAND_BASE_M: f32 = -1.0e6;
const FALLS_LIGHT_STEP_M: f32 = 8.0;
// `UNDER_BRINK_M` in falls_ground.rs.
const UNDER_BRINK_M: f32 = 3.0;
// `FOOT_MPS` and `LEDGE_M` in falls_ground.rs.
const FOOT_MPS: f32 = 7.0;
const LEDGE_M: f32 = 3.0;
const NO_WATER_DROP_M: f32 = 64.0;

// The ground h at xz with gorges and banks applied in record order: the ground the
// gorges' water stands over (`gorge_water`).
fn gorge_ground(xz: vec2<f32>, h: f32) -> f32 {
    var height = h;
    let span = volcanic_range(xz);
    for (var i = span.x; i < span.z; i += 2u) {
        let shape = ground_feature(i + 1u);
        if shape.w == -5.0 || shape.w == -9.0 {
            height = gorge_cut(ground_feature(i), shape, xz, height);
        } else if shape.w == -8.0 {
            height = terrace_height(ground_feature(i), shape, xz, height);
        }
    }
    return height;
}

// Crater::gorge_water_at: x > 0.5 where a gorge's water (kind -6) holds xz, then its level (y)
// and flow (zw, m/s, region +x and +z): the water record whose segment lies nearest within its
// band. Running down the segment where its level falls (`gorge_flow_mps`), still where level.
// Dry water-mesh vertices may support the adjacent water surface within one triangle diagonal.
// Fragments and CPU samples use its exact mapped band (zero vertex margin).
fn gorge_water(xz: vec2<f32>, vertex_margin: f32) -> vec4<f32> {
    var best = 1e30;
    var covered = false;
    var found = vec4<f32>(0.0);
    let span = volcanic_range(xz);
    var i = span.x;
    while i < span.z {
        let idx = i;
        i += 2u;
        let shape = ground_feature(idx + 1u);
        if shape.w != -6.0 { continue; }
        let vent = ground_feature(idx);
        let a = gorge_along(vent, shape, xz);
        let inside = a.x < shape.y;
        let g = abs(shape.z);
        if a.x < shape.y + vertex_margin && ((inside && !covered) || (inside == covered && a.x < best)) {
            best = a.x;
            covered = inside;
            var speed = 0.0;
            if g > GORGE_RUNNING_GRADE { speed = min(0.8 + 60.0 * sqrt(g), 7.0); }
            speed = -speed * sign(shape.z);
            found = vec4<f32>(1.0, a.y, vec2<f32>(cos(shape.x), sin(shape.x)) * speed);
        }
    }
    return found;
}

// Whether xz lies beside a gorge's water: in its band and no more than `past` metres beyond its
// segment's ends, where a course painted on the ground may go on.
fn beside_gorge_water(xz: vec2<f32>, past: f32) -> bool {
    let span = volcanic_range(xz);
    var i = span.x;
    while i < span.z {
        let idx = i;
        i += 2u;
        let shape = ground_feature(idx + 1u);
        if shape.w != -6.0 { continue; }
        let vent = ground_feature(idx);
        let delta = xz - vent.xy;
        let cs = vec2<f32>(cos(shape.x), sin(shape.x));
        let across = dot(delta, vec2<f32>(-cs.y, cs.x));
        if abs(dot(delta, cs)) < vent.z + past && abs(across) < shape.y { return true; }
    }
    return false;
}

// Mirror Crater::height so the collision surface and the mesh agree between texels. Without
// `pads`, landmark pads are left out: the ground the light sees (`terrain_normal`).
fn crater_height(params: TerrainParams, xz: vec2<f32>, h: f32, pads: bool) -> f32 {
    var height = h;
    let span = volcanic_range(xz);
    let end = select(span.z, span.y, pads);
    var i = span.x;
    while i < end {
        let idx = i;
        i += 2u;
        let shape = ground_feature(idx + 1u);
        let vent = ground_feature(idx);
        let r = vent.z;
        let d = length(xz - vent.xy);
        if d >= crater_reach(vent, shape) { continue; }
        if shape.w == -7.0 {
            let cs = vec2<f32>(cos(shape.x), sin(shape.x));
            let delta = xz - vent.xy;
            let u = length(vec2<f32>(dot(delta,cs)/r, dot(delta,vec2<f32>(-cs.y,cs.x))/shape.z));
            let count = max(round(shape.y/15.0), 1.0);
            let t = clamp((u-0.12)/0.84,0.0,1.0)*count;
            let level = floor(t) + clamp((fract(t)-0.52)/0.48,0.0,1.0);
            let y = vent.w + (level/count-1.0)*shape.y;
            height = mix(y,height,smoothstep(0.96,1.0,u));
            continue;
        }
        if shape.w == -4.0 {
            // A relief knob (Crater::knob): the ground rises toward the top vent.w by the
            // weight (1 - (d/r)^2)^2, and is never lowered.
            let u = d / r;
            let w = (1.0 - u*u) * (1.0 - u*u);
            height = height + max(vent.w - height, 0.0) * w;
            continue;
        }
        if shape.w == -5.0 || shape.w == -9.0 {
            height = gorge_cut(vent, shape, xz, height);
            continue;
        }
        if shape.w == -6.0 { continue; }
        if shape.w == -3.0 || shape.w == -8.0 || shape.w == -10.0 {
            height = terrace_height(vent, shape, xz, height);
            continue;
        }
        if shape.w == -2.0 {
            let delta = xz - vent.xy;
            let along = clamp(dot(delta, shape.xy), -r, r);
            let dist = length(delta - shape.xy * along);
            if dist < shape.z {
                let t = dist / shape.z;
                height = vent.w + (height - vent.w) * (t*t*(3.0 - 2.0*t));
            }
            continue;
        }
        if shape.w == -1.0 {
            let t = clamp((d - r) / (shape.z - r), 0.0, 1.0);
            let wall = vent.w + (shape.x - vent.w) * (t*t*(3.0 - 2.0*t));
            let f = clamp((d - shape.z) / 260.0, 0.0, 1.0);
            height = wall + (height - wall) * (f*f*(3.0 - 2.0*f));
            continue;
        }
        let t = clamp((d / r - 0.32) / 0.68, 0.0, 1.0);
        let profile = vent.w - shape.x * (1.0 - t*t*(3.0 - 2.0*t))
            - shape.y * max(d - r, 0.0);
        var a = clamp((d - r - 100.0) / 300.0, 0.0, 1.0);
        if shape.z > 0.0 {
            if d >= shape.z { continue; }
            a = clamp((d - r) / (shape.z - r), 0.0, 1.0);
        }
        height = profile + (height - profile) * (a*a*(3.0 - 2.0*a));
    }
    return height;
}

// `timefly_core::terrain::river_bank`: the ground beside a river as it is drawn, shelving up to
// the water's edge and climbing a bank past it, where the texels hold a trough hundreds of metres
// wide.
const BANK_SLOPE: f32 = 0.2;
const SHELF_RUN: f32 = 4.0;
const BROOK_RISE_M: f32 = 0.4;
const RISE_PER_HALF_WIDTH: f32 = 0.04;
const RISE_MORE_M: f32 = 1.6;
const COARSE_QUADS = vec2<f32>(0.5, 1.0);
const SUNK_M: f32 = 0.25;
const SUNK_PER_QUAD: f32 = 0.01;
const STANDING_HALF_WIDTH_M: f32 = 1.0e6;

// `bank_rise_m`.
fn bank_rise(half_width: f32) -> f32 {
    return BROOK_RISE_M + min(RISE_PER_HALF_WIDTH * max(half_width, 0.0), RISE_MORE_M);
}

// `banked_m` once its taps are read: the ground `h` under or beside a river's water at `level`,
// `inside` metres in from its edge, a `half_width` from its middle, with a share `standing` of
// the taps over standing water.
fn river_banked(
    h: f32, level: f32, half_width: f32, inside: f32, standing: f32, spacing: f32, quad: f32,
) -> f32 {
    let keep = 1.0 - smoothstep(0.0, 0.5, standing);
    if keep <= 0.0 {
        return h;
    }
    let wide = max(half_width, 0.01);
    let coarse = smoothstep(COARSE_QUADS.x, COARSE_QUADS.y, quad / wide);
    let sunk = SUNK_M + SUNK_PER_QUAD * quad;
    let up = bank_rise(wide);
    let rise = up - (up + sunk) * coarse;
    let depth = level - h;
    var shaped: f32;
    if inside >= 0.0 {
        if depth <= 0.0 {
            return h;
        }
        let shelf = max(min(0.5 * wide, SHELF_RUN * depth), 0.01);
        shaped = level - max(depth * min(inside / shelf, 1.0), min(-rise, depth));
    } else {
        let bank = level + min(rise, -BANK_SLOPE * inside);
        let far = 1.0 - smoothstep(spacing, 2.0 * spacing, -inside);
        shaped = h + (max(h, bank) - h) * far;
    }
    return h + (shaped - h) * keep;
}

// The height of a field with banks at texel coordinate `at`, clamped as `field_height_at`:
// `banked_m` over the texture's four channels (`BankTap`: height, water level, half-width,
// centreline offset).
fn banked_height_at(tex: texture_2d<f32>, field: vec4<f32>, at: vec2<f32>, quad: f32) -> f32 {
    let last = field.z - 1.0;
    let uv = clamp(at, vec2<f32>(0.0), vec2<f32>(last));
    let c0 = min(floor(uv), vec2<f32>(last - 1.0));
    let f = uv - c0;
    let i = vec2<i32>(c0);
    let t00 = textureLoad(tex, i, 0);
    let t10 = textureLoad(tex, i + vec2<i32>(1, 0), 0);
    let t01 = textureLoad(tex, i + vec2<i32>(0, 1), 0);
    let t11 = textureLoad(tex, i + vec2<i32>(1, 1), 0);
    let top = t00.xy + (t10.xy - t00.xy) * f.x;
    let bottom = t01.xy + (t11.xy - t01.xy) * f.x;
    let ground = top + (bottom - top) * f.y;
    let widths = vec4<f32>(t00.z, t10.z, t01.z, t11.z);
    let none = TAP_RIBBON_NONE_M;
    let still = widths >= vec4<f32>(STANDING_HALF_WIDTH_M);
    if !any(!still & (widths > vec4<f32>(-none))) {
        return ground.x;
    }
    let offsets = vec4<f32>(t00.w, t10.w, t01.w, t11.w);
    let all_rivers = all(!still & (widths > vec4<f32>(-none)));
    let w = min(widths, vec4<f32>(none));
    let lo = min(min(offsets.x, offsets.y), min(offsets.z, offsets.w));
    let hi = max(max(offsets.x, offsets.y), max(offsets.z, offsets.w));
    // (half-width, centreline offset).
    var river: vec2<f32>;
    if lo < 0.0 && hi > 0.0 && hi - lo > CROSSING_REACH_TEXELS * field.y {
        river = vec2<f32>(four_taps(w - abs(offsets), f), 0.0);
    } else {
        river = vec2<f32>(four_taps(w, f), four_taps(offsets, f));
    }
    if all_rivers {
        river = joined_river(river, i, f, field.y);
    }
    let standing = four_taps(select(vec4<f32>(0.0), vec4<f32>(1.0), still), f);
    let inside = river.x - abs(river.y);
    return river_banked(ground.x, ground.y, river.x, inside, standing, field.y, quad);
}

// `bilerp` in timefly_core::terrain.
fn four_taps(v: vec4<f32>, f: vec2<f32>) -> f32 {
    let top = v.x + (v.y - v.x) * f.x;
    let bottom = v.z + (v.w - v.z) * f.x;
    return top + (bottom - top) * f.y;
}

// `JOIN_BLOCK` in timefly_core::region::river_joins: a directory block's cells to a side.
const JOIN_BLOCK: i32 = 8;

// A river's (half-width, centreline offset) in the inner field's cell at `texel`, `f` of the way
// across it, with the rivers' own courses weighed in where they meet (`RiverJoins::read` and
// `JoinedRiver::over`; only where the cell's four texels are all a river's, `taps_join`). The row
// before the fine shore's (`fine_shore`) names the cells' (`RiverJoins::rows`).
fn joined_river(river: vec2<f32>, texel: vec2<i32>, f: vec2<f32>, spacing: f32) -> vec2<f32> {
    let shore = u32(last_feature().z);
    if shore == 0u { return river; }
    let header = u32(ground_feature(shore - 1u).x);
    if header == 0u { return river; }
    let block = texel / vec2<i32>(JOIN_BLOCK);
    let page = u32(survey_page(header, vec4<i32>(ground_feature(header)), block));
    if page == 0u { return river; }
    let inside = texel - block * JOIN_BLOCK;
    let k = u32(inside.y * JOIN_BLOCK + inside.x);
    var row = u32(ground_feature(page + k / 4u)[k % 4u]);
    if row == 0u { return river; }
    let corners = (vec4<u32>(u32(ground_feature(row + 1u).w)) >> vec4<u32>(0u, 1u, 2u, 3u)) & vec4<u32>(1u);
    let weight = four_taps(vec4<f32>(corners), f);
    if weight <= 0.0 { return river; }
    var own = vec2<f32>(0.0, 1.0e30);
    loop {
        let line = ground_feature(row);
        let end = ground_feature(row + 1u);
        let along = line.zw - line.xy;
        let p = f - line.xy;
        let t = clamp(dot(p, along) / max(dot(along, along), 1.0e-12), 0.0, 1.0);
        let away = length(p - t * along) * spacing;
        let half_width = end.x + (end.y - end.x) * t;
        if half_width - away > own.x - abs(own.y) {
            own = vec2<f32>(half_width, select(-away, away, along.x * p.y - along.y * p.x <= 0.0));
        }
        if end.z != 0.0 { break; }
        row += 2u;
    }
    return river + (own - river) * weight;
}

// `SHORE_CELLS` and `SHORE_NODES` in timefly_core::region::fine_shore: a page's cells to a side,
// and its nodes.
const SHORE_CELLS: f32 = 8.0;
const SHORE_NODES: u32 = 9u;

// One node of the page from row `start`.
fn shore_node(start: u32, k: u32) -> f32 {
    return ground_feature(start + k / 4u)[k % 4u];
}

// `FineShore::height`: the fine ground along a harbour's shore in the inner field's cell at
// `texel`, `f` of the way across it: (1, height), or (0, 0) where the cell has no page. Its
// directory (`FineShore::rows`, found from the buffer's last row) is laid out as the roofs'.
fn fine_shore(texel: vec2<i32>, f: vec2<f32>) -> vec2<f32> {
    let header = u32(last_feature().z);
    if header == 0u { return vec2<f32>(0.0); }
    let start = u32(survey_page(header, vec4<i32>(ground_feature(header)), texel));
    if start == 0u { return vec2<f32>(0.0); }
    let at = f * SHORE_CELLS;
    let low = clamp(floor(at), vec2<f32>(0.0), vec2<f32>(SHORE_CELLS - 1.0));
    let k = u32(low.y) * SHORE_NODES + u32(low.x);
    let nodes = vec4<f32>(
        shore_node(start, k), shore_node(start, k + 1u),
        shore_node(start, k + SHORE_NODES), shore_node(start, k + SHORE_NODES + 1u),
    );
    return vec2<f32>(1.0, four_taps(nodes, at - low));
}

// `FineShore::wet`: whether the inner field's cell at `texel` has a page with ground under the sea
// in it. A page's lowest height follows its last node.
fn page_wet(texel: vec2<i32>) -> bool {
    let header = u32(last_feature().z);
    if header == 0u { return false; }
    let start = u32(survey_page(header, vec4<i32>(ground_feature(header)), texel));
    return start > 0u && shore_node(start, SHORE_NODES * SHORE_NODES) < 0.0;
}

// `height_with`'s blend at region-local xz, of the fields read at `inner_uv` and `apron_uv`: a
// smoothstep on max(|x|, |z|) between e0 and e1. Each side is skipped where its weight is zero.
// The inner field has its rivers' banks as quads `bank_quad` m wide draw them and its fine shores
// (`fine_shore`), or neither where that is 0.
fn blend_fields(
    inner: texture_2d<f32>,
    apron: texture_2d<f32>,
    params: TerrainParams,
    xz: vec2<f32>,
    inner_uv: vec2<f32>,
    apron_uv: vec2<f32>,
    bank_quad: f32,
    pads: bool,
) -> f32 {
    let a = max(abs(xz.x), abs(xz.y));
    let s = smoothstep(params.inner.w, params.apron.w, a);
    var hi = 0.0;
    if s < 1.0 {
        if bank_quad > 0.0 {
            let last = params.inner.z - 1.0;
            let uv = clamp(inner_uv, vec2<f32>(0.0), vec2<f32>(last));
            let low = min(floor(uv), vec2<f32>(last - 1.0));
            let shore = fine_shore(vec2<i32>(low), uv - low);
            if shore.x > 0.0 {
                hi = shore.y;
            } else {
                hi = banked_height_at(inner, params.inner, inner_uv, bank_quad);
            }
        } else {
            hi = field_height_at(inner, params.inner, inner_uv);
        }
    }
    if s > 0.0 {
        let ha = field_height_at(apron, params.apron, apron_uv);
        hi = select(hi + (ha - hi) * s, ha, s >= 1.0);
    }
    // One call: it is long, and drivers write it out at each.
    return crater_height(params, xz, falls_fold(xz, hi), pads);
}

// `blended_height_m`: the inner field, the apron, and the blend between them, at region-local
// xz.
fn blended_height(
    inner: texture_2d<f32>,
    apron: texture_2d<f32>,
    params: TerrainParams,
    xz: vec2<f32>,
) -> f32 {
    return blend_fields(
        inner, apron, params, xz, field_uv(params.inner, xz), field_uv(params.apron, xz),
        params.lattice.x, true,
    );
}

// `lit_height_m`: `blended_height` without the landmark pads, the rivers' banks and the fine shores,
// the ground `terrain_normal` lights.
fn lit_height(
    inner: texture_2d<f32>,
    apron: texture_2d<f32>,
    params: TerrainParams,
    xz: vec2<f32>,
) -> f32 {
    return blend_fields(
        inner, apron, params, xz, field_uv(params.inner, xz), field_uv(params.apron, xz), 0.0,
        false,
    );
}

const SIDES = array<vec2<f32>, 4>(
    vec2<f32>(-1.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, -1.0), vec2<f32>(0.0, 1.0),
);

// `lit_height` `e` metres west, east, north and south of xz. One call in a loop: it is long, and
// drivers write it out at each.
fn lit_heights_beside(
    inner: texture_2d<f32>,
    apron: texture_2d<f32>,
    params: TerrainParams,
    xz: vec2<f32>,
    e: f32,
) -> vec4<f32> {
    var heights = vec4<f32>(0.0);
    for (var i = 0u; i < 4u; i++) {
        heights[i] = lit_height(inner, apron, params, xz + e * SIDES[i]);
    }
    return heights;
}

// A morphed vertex's region-local xz from its whole cells and its slide (`Morphed`), counted
// from the region's centre cell, so it is the same from every render origin. The water's vertex
// stage reads its fields here too.
fn cell_local(params: TerrainParams, cell: vec2<u32>, slide: vec2<f32>) -> vec2<f32> {
    let centre = i32(round(-params.lattice.y / params.lattice.x));
    return (vec2<f32>(vec2<i32>(cell) - centre) - slide) * params.lattice.x;
}

// `quad_height_m` at a morphed vertex of quads `quad` m wide, from its whole cells alone: its region-local xz (for
// the blend) and both texel coordinates count from the root's corner, so the height is the same
// from every render origin.
fn vertex_height(
    inner: texture_2d<f32>,
    apron: texture_2d<f32>,
    params: TerrainParams,
    cell: vec2<u32>,
    slide: vec2<f32>,
    quad: f32,
) -> f32 {
    let xz = cell_local(params, cell, slide);
    return blend_fields(
        inner, apron, params, xz,
        cell_uv(params, params.inner, cell, slide),
        cell_uv(params, params.apron, cell, slide),
        quad,
        true,
    );
}

// `river_floor::RIVER_FLOOR_NONE`: no wet river texel (f32::MAX, finite). Written as f32::MAX's
// exact value: the rounded `3.40282347e38` passes naga but Chrome's Tint rejects it as not
// representable as f32 (WESL emits the literal's exact expansion), leaving the web build black.
const RIVER_FLOOR_NONE: f32 = 3.4028234663852886e38;

// `river_floor_m`: the river floor of a LOD `lod` vertex at `cell`, the least of the inner
// height texture's mip-`j` texels (mips 1 and up hold the floors, `height_image`) in cells
// {n − 1, n}² with j = lod − log2(texel cells) and n = floor((cell − start) / 2^lod). A cell
// past the mip's last that still starts inside the field is the last; one starting outside
// holds nothing. None where the quad is no wider than a texel.
struct RiverMip {
    level: u32,
    first: vec2<i32>,
    last: vec2<i32>,
}

@if(!TABLE_TEXTURES) {
// Which power of two `n` is.
fn power_of_two(n: u32) -> u32 {
    return countTrailingZeros(n);
}

fn height_levels(inner: texture_2d<f32>) -> u32 {
    return textureNumLevels(inner);
}

fn water_levels(inner: texture_2d<u32>) -> u32 {
    return textureNumLevels(inner);
}
}

// WebGL2 has neither builtin. The field's textures have all the mip levels their size allows.
@if(TABLE_TEXTURES) {
fn power_of_two(n: u32) -> u32 {
    return u32(round(log2(f32(n))));
}

fn all_levels(size: u32) -> u32 {
    return u32(floor(log2(f32(size) + 0.5))) + 1u;
}

fn height_levels(inner: texture_2d<f32>) -> u32 {
    return all_levels(textureDimensions(inner).x);
}

fn water_levels(inner: texture_2d<u32>) -> u32 {
    return all_levels(textureDimensions(inner).x);
}
}

// Inclusive mip footprint. An empty range also handles points outside the field. Mirrored by
// timefly_core::terrain::river_floor::river_mip.
fn river_mip(params: TerrainParams, cell: vec2<u32>, lod: u32, levels: u32) -> RiverMip {
    let empty = RiverMip(0u, vec2<i32>(1), vec2<i32>(0));
    let f = field_cells(params, params.inner);
    let per = u32(f.y);
    if f.y <= 0 || (per & (per - 1u)) != 0u || lod <= power_of_two(per) {
        return empty;
    }
    let j = lod - power_of_two(per);
    if j >= levels { return empty; }
    let res = i32(params.inner.z);
    let n = (vec2<i32>(cell) - vec2<i32>(f.x)) >> vec2<u32>(lod);
    let first = max(n - vec2<i32>(1), vec2<i32>(0));
    let last = min(n, vec2<i32>((res - 1) >> j));
    if any(first > last) { return empty; }
    let edge = vec2<i32>((res >> j) - 1);
    return RiverMip(j, min(first, edge), min(last, edge));
}

// `river_floor::touches_fine_water`: whether a LOD `lod` vertex at `cell` touches a cell of texels
// whose fine shore holds water, where its quads are as wide as a texel or half as wide.
fn touches_fine_water(params: TerrainParams, cell: vec2<u32>, lod: u32) -> bool {
    let f = field_cells(params, params.inner);
    let per = u32(f.y);
    if f.y <= 0 || (per & (per - 1u)) != 0u { return false; }
    let shift = power_of_two(per);
    if lod > shift || lod + 1u < shift || last_feature().z == 0.0 { return false; }
    let at = vec2<i32>(cell) - vec2<i32>(f.x);
    let first = (at - vec2<i32>(1)) >> vec2<u32>(shift);
    let last = at >> vec2<u32>(shift);
    for (var y = first.y; y <= last.y; y += 1) {
        for (var x = first.x; x <= last.x; x += 1) {
            if page_wet(vec2<i32>(x, y)) { return true; }
        }
    }
    return false;
}

// x: the river floor; y: the shore level (`river_floor::shore_level_m`), the least standing water
// level in the same cells.
fn river_floor(inner: texture_2d<f32>, params: TerrainParams, cell: vec2<u32>, lod: u32) -> vec2<f32> {
    let mip = river_mip(params, cell, lod, height_levels(inner));
    var least = vec2<f32>(RIVER_FLOOR_NONE);
    for (var y = mip.first.y; y <= mip.last.y; y += 1) {
        for (var x = mip.first.x; x <= mip.last.x; x += 1) {
            least = min(least, textureLoad(inner, vec2<i32>(x, y), i32(mip.level)).rg);
        }
    }
    return least;
}

// `SHORE_SINK_M`, `SHORE_RISE_SHARE` and `shore_share` in river_floor.rs: how much of the way a
// corner with quads `quad` wide goes down to the standing water beside it, so coarse ground never
// bridges a tidal channel (New York's rivers drawn as sand from 91 km, 2026-12-27) while sea
// cliffs keep their height.
const SHORE_SINK_M: f32 = 8.0;
const SHORE_RISE_SHARE: vec2<f32> = vec2<f32>(0.05, 0.12);
fn shore_share(ground: f32, shore: f32, quad: f32) -> f32 {
    if shore >= RIVER_FLOOR_NONE {
        return 0.0;
    }
    return 1.0 - smoothstep(SHORE_RISE_SHARE.x, SHORE_RISE_SHARE.y, (ground - shore) / quad);
}

fn shore_lowered(h: f32, shore: f32, quad: f32) -> f32 {
    let share = shore_share(h, shore, quad);
    if share <= 0.0 {
        return h;
    }
    return h + (min(h, shore - SHORE_SINK_M) - h) * share;
}

// `river_floor::lowered_m`: the ground `h` of a LOD `lod` vertex at `cell`, lowered onto its river
// floor and under the standing water beside it.
fn lod_lowered(inner: texture_2d<f32>, params: TerrainParams, h: f32, cell: vec2<u32>, lod: u32) -> f32 {
    var floors = river_floor(inner, params, cell, lod);
    if touches_fine_water(params, cell, lod) {
        floors.y = 0.0;
    }
    return min(min(h, floors.x), shore_lowered(h, floors.y, params.lattice.x * f32(1u << lod)));
}

// Bound a dry corner over ground at `ground` by the lowest wet channel level in its terrain-floor
// footprint, and bring it down to the standing water there as far as the ground goes. The CPU
// twin is timefly_core::terrain::river_floor::river_surface_m (compared in region_gpu.rs).
fn river_surface(inner_water: texture_2d<u32>, params: TerrainParams, cell: vec2<u32>, lod: u32, height: f32, ground: f32) -> f32 {
    let mip = river_mip(params, cell, lod, water_levels(inner_water));
    var least = vec2<f32>(RIVER_FLOOR_NONE);
    for (var y = mip.first.y; y <= mip.last.y; y += 1) {
        for (var x = mip.first.x; x <= mip.last.x; x += 1) {
            least = min(least, bitcast<vec2<f32>>(textureLoad(inner_water, vec2<i32>(x, y), i32(mip.level)).rg));
        }
    }
    if touches_fine_water(params, cell, lod) {
        least.y = 0.0;
    }
    let level = min(height, least.x);
    let share = shore_share(ground, least.y, params.lattice.x * f32(1u << lod));
    if share <= 0.0 {
        return level;
    }
    return min(level, height + (min(height, least.y) - height) * share);
}

// A vertex's blended height `h` lowered onto its river floors and under standing water (timefly_core::terrain::
// river_floor): its own LOD's at its cell, blended by the morph factor into the next LOD's at the
// cell it slides to, as `own (1 − k) + next k` so k = 0 and k = 1 give each exactly and a fully
// morphed vertex matches the coarser patch beside it.
fn river_lowered(
    inner: texture_2d<f32>,
    params: TerrainParams,
    h: f32,
    cell: vec2<u32>,
    grid_index: vec2<u32>,
    inst: PatchInstance,
    k: f32,
) -> f32 {
    let own = lod_lowered(inner, params, h, cell, inst.cells.z);
    if k <= 0.0 {
        return own;
    }
    let slid = cell - (grid_index & vec2<u32>(1u)) * inst.cells.w;
    let next = lod_lowered(inner, params, h, slid, inst.cells.z + 1u);
    return own * (1.0 - k) + next * k;
}

// The ecology field's roughness and water fade (bytes 2 and 3) of one field at texel coordinate
// `at`, bilinear and clamped as `field_height_at` reads heights.
fn field_ecology_at(tex: texture_2d<f32>, field: vec4<f32>, at: vec2<f32>) -> vec2<f32> {
    let last = field.z - 1.0;
    let uv = clamp(at, vec2<f32>(0.0), vec2<f32>(last));
    let c0 = min(floor(uv), vec2<f32>(last - 1.0));
    let f = uv - c0;
    let i = vec2<i32>(c0);
    let e00 = textureLoad(tex, i, 0).zw;
    let e10 = textureLoad(tex, i + vec2<i32>(1, 0), 0).zw;
    let e01 = textureLoad(tex, i + vec2<i32>(0, 1), 0).zw;
    let e11 = textureLoad(tex, i + vec2<i32>(1, 1), 0).zw;
    let top = e00 + (e10 - e00) * f.x;
    let bottom = e01 + (e11 - e01) * f.x;
    return top + (bottom - top) * f.y;
}

// `drawn_ground::detail_ecology` at a morphed vertex: each field's (roughness, water fade) at its
// whole-cell texel coordinates, blended as `vertex_height` blends heights.
fn vertex_ecology(
    inner: texture_2d<f32>,
    apron: texture_2d<f32>,
    params: TerrainParams,
    cell: vec2<u32>,
    slide: vec2<f32>,
) -> vec2<f32> {
    let centre = i32(round(-params.lattice.y / params.lattice.x));
    let xz = (vec2<f32>(vec2<i32>(cell) - centre) - slide) * params.lattice.x;
    let a = max(abs(xz.x), abs(xz.y));
    let s = smoothstep(params.inner.w, params.apron.w, a);
    let inner_uv = cell_uv(params, params.inner, cell, slide);
    if s <= 0.0 {
        return field_ecology_at(inner, params.inner, inner_uv);
    }
    let ea = field_ecology_at(apron, params.apron, cell_uv(params, params.apron, cell, slide));
    if s >= 1.0 {
        return ea;
    }
    let ei = field_ecology_at(inner, params.inner, inner_uv);
    return ei + (ea - ei) * s;
}

// `detail::DETAIL_*`: octave k's cell is 2^DETAIL_SHIFTS[k] finest cells, its height
// mix(DETAIL_SOFT_M[k], DETAIL_ROUGH_M[k], roughness) x water fade, its seed DETAIL_SEED + k.
const DETAIL_SEED: u32 = 0x7f1e0d01u;
const DETAIL_SHIFTS = array<u32, 4>(8u, 6u, 4u, 2u);
const DETAIL_SOFT_M = array<f32, 4>(0.8, 0.3, 0.1, 0.03);
const DETAIL_ROUGH_M = array<f32, 4>(1.5, 0.6, 0.25, 0.08);
// `detail::DETAIL_FADE_EDGE`: the water fade's remap, zero within about a texel of drawn water.
const DETAIL_FADE_EDGE = vec2<f32>(0.5, 1.0);

// `detail::smoothstep_f32`: WGSL's smoothstep, spelled out so its operations are the Rust ones.
fn detail_smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = clamp((x - e0) / (e1 - e0), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

// `detail::cell_octave_noise`: the shared 2D noise at `cell + offset` (finest cells from the root's
// corner) in an octave of 2^shift-cell cells: index cell >> shift, fraction
// ((cell & mask) + offset) x 2^-shift, exact in f32.
fn cell_octave_noise(cell: vec2<u32>, offset: vec2<f32>, shift: u32, seed: u32) -> f32 {
    let mask = (1u << shift) - 1u;
    let inv = bitcast<f32>((127u - shift) << 23u);
    let index = vec2<i32>(cell >> vec2<u32>(shift));
    let fraction = (vec2<f32>(cell & vec2<u32>(mask)) + offset) * inv;
    return gradient_noise2(index, fraction, seed);
}

// `detail::octave_weight`: 1 - smoothstep(c / 4, c / 2, lod_quad) for the octave's cell c (m),
// spelled out so its operations are the Rust ones.
fn detail_octave_weight(shift: u32, lod_quad: f32, quad: f32) -> f32 {
    let c = f32(1u << shift) * quad;
    return 1.0 - detail_smoothstep(c * 0.25, c * 0.5, lod_quad);
}

// `detail::detail_relief_m`: the relief (m) at `cell + offset` on ground of `roughness` and
// `water_fade`, drawn with quads `lod_quad` wide; `quad` is the finest quad.
fn detail_relief(
    cell: vec2<u32>,
    offset: vec2<f32>,
    roughness: f32,
    water_fade: f32,
    lod_quad: f32,
    quad: f32,
) -> f32 {
    let fade = detail_smoothstep(DETAIL_FADE_EDGE.x, DETAIL_FADE_EDGE.y, water_fade);
    var sum = 0.0;
    for (var k = 0u; k < 4u; k = k + 1u) {
        let shift = DETAIL_SHIFTS[k];
        let w = detail_octave_weight(shift, lod_quad, quad);
        if w > 0.0 && fade > 0.0 {
            let soft = DETAIL_SOFT_M[k];
            let amp = (soft + (DETAIL_ROUGH_M[k] - soft) * roughness) * fade;
            sum = sum + amp * w * cell_octave_noise(cell, offset, shift, DETAIL_SEED + k);
        }
    }
    return sum;
}

// The relief's gradient (per finest cell, x and z) at a pixel of footprint `footprint` (m), for
// the shading normal: each octave's analytic noise gradient (`gradient_noise2_grad`) times its
// amplitude and weight, over its cell (the fraction runs 2^-shift per cell). Each octave is also
// faded out as it shrinks below a couple of pixels (1 - smoothstep(0.25, 0.6, footprint / cell),
// as the paint's brush octaves fade), so it never aliases into sparkle where the view grazes the
// ground (fix round 1, ruling R5-1). Analytic, not screen-space derivatives of the relief: those
// read the interpolants of the helper pixels beside the slivers a collapsing morph makes, which
// extrapolate wildly, and drew dashes along the morph rings. The weights' own slopes are left out
// (they change over tens of metres). Shading only: the geometry keeps `detail_relief`.
fn detail_relief_gradient(
    cell: vec2<u32>,
    offset: vec2<f32>,
    roughness: f32,
    water_fade: f32,
    lod_quad: f32,
    quad: f32,
    footprint: f32,
) -> vec2<f32> {
    let fade = detail_smoothstep(DETAIL_FADE_EDGE.x, DETAIL_FADE_EDGE.y, water_fade);
    var sum = vec2<f32>(0.0);
    for (var k = 0u; k < 4u; k = k + 1u) {
        let shift = DETAIL_SHIFTS[k];
        let c = f32(1u << shift) * quad;
        let w = detail_octave_weight(shift, lod_quad, quad)
            * (1.0 - smoothstep(0.25, 0.6, footprint / c));
        if w > 0.0 && fade > 0.0 {
            let soft = DETAIL_SOFT_M[k];
            let amp = (soft + (DETAIL_ROUGH_M[k] - soft) * roughness) * fade;
            let mask = (1u << shift) - 1u;
            let inv = bitcast<f32>((127u - shift) << 23u);
            let index = vec2<i32>(cell >> vec2<u32>(shift));
            let fraction = (vec2<f32>(cell & vec2<u32>(mask)) + offset) * inv;
            let n = gradient_noise2_grad(index, fraction, DETAIL_SEED + k);
            sum = sum + amp * w * inv * n.yz;
        }
    }
    return sum;
}

// The coarsest octave's weight at quads `lod_quad` wide: above zero while any relief is drawn.
fn detail_coarse_weight(lod_quad: f32, quad: f32) -> f32 {
    return detail_octave_weight(DETAIL_SHIFTS[0], lod_quad, quad);
}


// Rock layers on canyon walls (`timefly_core::terrain::strata`, mirrored operation for
// operation): each zone's wall steps down from its datum in units of a cliff over a slope. The
// zones follow the craters in the ground-feature rows (`strata_rows` in terrain/material.rs);
// row 0's y names their first row, 0 when there are none.
const STRATA_SLOPE = vec2<f32>(0.14, 0.58);
const STRATA_FADE_EDGE = vec2<f32>(0.5, 1.0);
const STRATA_WARP_SHIFTS = array<u32, 2>(10u, 8u);
const STRATA_WARP_WEIGHTS = array<f32, 2>(0.7, 0.3);
const STRATA_SEED: u32 = 0x5742a7a1u;
const STRATA_WARP_EDGE_M: f32 = 30.0;

// One zone as read from its header rows: `first`, the zones' first row; `rect` [x0, z0, x1, z1];
// `shape` [feather, warp, depth, period]; `datum` [origin x, origin z, cell, columns]; `rows`
// [rows, first datum row, first unit row, unit count] (from `first`); `weight` its edge weight,
// 0 where no zone holds the point.
struct StrataZone {
    first: u32,
    rect: vec4<f32>,
    shape: vec4<f32>,
    datum: vec4<f32>,
    rows: vec4<f32>,
    weight: f32,
}

// `strata::zone_at`: the first zone with weight at region-local xz.
fn strata_zone(xz: vec2<f32>) -> StrataZone {
    var zone: StrataZone;
    zone.weight = 0.0;
    let first = u32(ground_feature(0u).y);
    if first == 0u { return zone; }
    let count = u32(ground_feature(first).x);
    for (var k = 0u; k < count; k = k + 1u) {
        let h = first + 1u + 4u * k;
        let rect = ground_feature(h);
        let shape = ground_feature(h + 1u);
        let e = min(min(min(xz.x - rect.x, rect.z - xz.x), xz.y - rect.y), rect.w - xz.y);
        let w = detail_smoothstep(0.0, shape.x, e);
        if w > 0.0 {
            zone.first = first;
            zone.rect = rect;
            zone.shape = shape;
            zone.datum = ground_feature(h + 2u);
            zone.rows = ground_feature(h + 3u);
            zone.weight = w;
            return zone;
        }
    }
    return zone;
}

fn strata_datum_value(zone: StrataZone, i: u32) -> f32 {
    return ground_feature(zone.first + u32(zone.rows.y) + i / 4u)[i % 4u];
}

// `StrataZone::datum_at`: the datum lattice read bilinearly, the coordinate clamped.
fn strata_datum(zone: StrataZone, xz: vec2<f32>) -> f32 {
    let lc = zone.datum.w - 1.0;
    let lr = zone.rows.x - 1.0;
    let u = clamp((xz.x - zone.datum.x) / zone.datum.z, 0.0, lc);
    let v = clamp((xz.y - zone.datum.y) / zone.datum.z, 0.0, lr);
    let c0 = min(floor(u), lc - 1.0);
    let r0 = min(floor(v), lr - 1.0);
    let fu = u - c0;
    let fv = v - r0;
    let n = u32(zone.datum.w);
    let i = u32(r0) * n + u32(c0);
    let a = strata_datum_value(zone, i);
    let b = strata_datum_value(zone, i + 1u);
    let c = strata_datum_value(zone, i + n);
    let d = strata_datum_value(zone, i + n + 1u);
    let top = a + (b - a) * fu;
    let bottom = c + (d - c) * fu;
    return top + (bottom - top) * fv;
}

// `strata::terrace`: the terraced depth F(d) and its slope F'(d), band-limited for quads (or
// pixels) `q` wide on ground of `slope`.
fn strata_terrace(zone: StrataZone, d: f32, q: f32, slope: f32) -> vec2<f32> {
    if d <= 0.0 || d >= zone.shape.z {
        return vec2<f32>(d, 1.0);
    }
    let repeats = floor(d / zone.shape.w);
    var a = repeats * zone.shape.w;
    let units = zone.first + u32(zone.rows.z) + 1u;
    for (var k = 0u; k < u32(zone.rows.w); k = k + 1u) {
        let unit = ground_feature(units + 3u * k);
        let t = unit.x;
        if d < a + t {
            let c = unit.y;
            let r = min(max(2.0 * q * slope / t, unit.z), c);
            let p = (d - a) / t;
            if p < r {
                return vec2<f32>(a + t * (p / r * c), c / r);
            }
            return vec2<f32>(
                a + t * (c + (p - r) / (1.0 - r) * (1.0 - c)), (1.0 - c) / (1.0 - r),
            );
        }
        a = a + t;
    }
    return vec2<f32>(d, 1.0);
}

// `strata::wander_m`: the cliff lines' wander (m of depth) at `cell + offset`, on ground of
// `slope`, at depth `d`.
fn strata_wander(zone: StrataZone, cell: vec2<u32>, offset: vec2<f32>, slope: f32, d: f32) -> f32 {
    var n = 0.0;
    for (var k = 0u; k < 2u; k = k + 1u) {
        n = n + STRATA_WARP_WEIGHTS[k]
            * cell_octave_noise(cell, offset, STRATA_WARP_SHIFTS[k], STRATA_SEED + k);
    }
    let edge = detail_smoothstep(0.0, STRATA_WARP_EDGE_M, d)
        * detail_smoothstep(0.0, STRATA_WARP_EDGE_M, zone.shape.z - d);
    return slope * zone.shape.y * n * edge;
}

// The wander's gradient (m of depth per m, +x and +z), for the shading: each octave's analytic
// noise gradient; the slope's and the edge fade's own gradients are left out.
fn strata_wander_gradient(
    zone: StrataZone, cell: vec2<u32>, offset: vec2<f32>, slope: f32, d: f32, quad: f32,
) -> vec2<f32> {
    var g = vec2<f32>(0.0);
    for (var k = 0u; k < 2u; k = k + 1u) {
        let shift = STRATA_WARP_SHIFTS[k];
        let mask = (1u << shift) - 1u;
        let inv = bitcast<f32>((127u - shift) << 23u);
        let index = vec2<i32>(cell >> vec2<u32>(shift));
        let fraction = (vec2<f32>(cell & vec2<u32>(mask)) + offset) * inv;
        g = g + STRATA_WARP_WEIGHTS[k] * inv * gradient_noise2_grad(index, fraction, STRATA_SEED + k).yz;
    }
    let edge = detail_smoothstep(0.0, STRATA_WARP_EDGE_M, d)
        * detail_smoothstep(0.0, STRATA_WARP_EDGE_M, zone.shape.z - d);
    return slope * zone.shape.y * edge * g / quad;
}

// `strata::strata_weight`.
fn strata_weight(edge: f32, slope: f32, water_fade: f32) -> f32 {
    return edge * detail_smoothstep(STRATA_SLOPE.x, STRATA_SLOPE.y, slope)
        * detail_smoothstep(STRATA_FADE_EDGE.x, STRATA_FADE_EDGE.y, water_fade);
}

// `strata::strata_offset_m`: how far the rock layers move the ground at region-local xz (the
// finest-cell point `cell + offset`) over ground `h` high with `gradient` (rise over run).
fn strata_offset(
    zone: StrataZone,
    xz: vec2<f32>,
    h: f32,
    gradient: vec2<f32>,
    cell: vec2<u32>,
    offset: vec2<f32>,
    water_fade: f32,
    q: f32,
) -> f32 {
    if zone.weight <= 0.0 { return 0.0; }
    let slope = sqrt(gradient.x * gradient.x + gradient.y * gradient.y);
    let w = strata_weight(zone.weight, slope, water_fade);
    if w <= 0.0 { return 0.0; }
    let d = strata_datum(zone, xz) - h;
    let wander = strata_wander(zone, cell, offset, slope, d);
    let f = strata_terrace(zone, d + wander, q, slope).x;
    return w * (d - f);
}

// `strata::rock_rgb`: the rock's colour at terraced depth `d`; alpha 0 above the datum.
fn strata_rock(zone: StrataZone, d: f32) -> vec4<f32> {
    if d < 0.0 { return vec4<f32>(0.0); }
    let units = zone.first + u32(zone.rows.z);
    let basement = vec4<f32>(ground_feature(units).xyz, 1.0);
    if d >= zone.shape.z { return basement; }
    var a = floor(d / zone.shape.w) * zone.shape.w;
    for (var k = 0u; k < u32(zone.rows.w); k = k + 1u) {
        let unit = ground_feature(units + 1u + 3u * k);
        if d < a + unit.x {
            // The unit's cliff colour row follows its own, the slope's the cliff's.
            let row = units + 2u + 3u * k + select(1u, 0u, d - a < unit.y * unit.x);
            return vec4<f32>(ground_feature(row).xyz, 1.0);
        }
        a = a + unit.x;
    }
    return basement;
}

// `terrain::terrain_gradient`: the ground's gradient (rise over run) by central differences of
// `lit_height` one inner texel either side.
fn terrain_gradient(
    inner: texture_2d<f32>,
    apron: texture_2d<f32>,
    params: TerrainParams,
    xz: vec2<f32>,
) -> vec2<f32> {
    let e = params.inner.y;
    let sides = lit_heights_beside(inner, apron, params, xz, e);
    return (sides.yw - sides.xz) / (2.0 * e);
}

// `WaterSample` in timefly_core::terrain: the water at a point, as drawn.
struct WaterSample {
    // The water surface (m).
    level: f32,
    // The water's thickness over the ground (m): positive where it stands over the ground.
    thickness: f32,
    // Positive inside a river's channel: w/2 minus the distance to its centreline. About
    // RIBBON_NONE_M (1,000 m) or more over standing water.
    ribbon: f32,
    // The river's flow (m/s), (east, -north) in each texel's own frame, read as region (+x, +z)
    // (`water_image`).
    flow: vec2<f32>,
    // A river mouth's tide on standing sea (`estuaries::tint`): along its channel, downstream;
    // its length up to 1 is the current's share, past 1 the silt plume's (`tide_current`,
    // `tide_plume` in water.wesl). None on rivers, lakes and the open sea.
    tide: vec2<f32>,
    // A river's half-width (m), interpolated as the ribbon's; RIBBON_NONE_M or more over
    // standing water. Shader-only: the water draws a river narrower than a pixel not at all
    // (the ground's stream line carries it, `stream_line_at` in terrain.wesl).
    half_width: f32,
    // How much of the sample is standing water's: 0 on a river, 1 on a lake or the sea, between
    // them across the cell where the one runs into the other. Shader-only.
    standing: f32,
}

// How many metres across a river a pixel spans, from the pixel's steps `dx` and `dy` over the
// ground (dpdx and dpdy of the region position) and the river's `flow` (across is
// perpendicular to it): what `fwidth` of the signed distance to the centreline gives, without
// that distance's fold at the centreline, where `fwidth(ribbon)` collapsed and let pixels
// straddling a thin stream draw it in dots (the Morocco render, 2026-12-16). `fallback` (the
// pixel's whole footprint) where the water does not flow, and at most that.
fn across_span_m(flow: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, fallback: f32) -> f32 {
    let speed = length(flow);
    if speed < 1e-4 {
        return fallback;
    }
    let across = vec2<f32>(-flow.y, flow.x) / speed;
    return min(abs(dot(across, dx)) + abs(dot(across, dy)), fallback);
}

// One field's water before the fields are mixed: (level, thickness, half-width, offset) and the
// flow.
struct FieldWater {
    a: vec4<f32>,
    flow: vec2<f32>,
    tide: vec2<f32>,
    // The share of the taps that are a canal's (`canal_tap`).
    canal: f32,
    // Bilinear share of river/canal taps, standing-water taps, and max river half-width (m).
    river: f32,
    standing: f32,
    max_river_half: f32,
}

// `CANAL_FLOW_MPS` in timefly_core::landmarks::canals: a canal's texels flow at 0.2 m/s, a
// speed no river texel has (rivers run at 0.3 m/s or more, standing water at none), so a tap
// whose speed lies in this band is a canal's.
const CANAL_TAP_SPEED_MPS: vec2<f32> = vec2<f32>(0.15, 0.25);

// 1 where a water texel is a canal's (`CANAL_TAP_SPEED_MPS`), else 0.
fn canal_tap(w: vec4<u32>) -> f32 {
    let speed = length(unpack2x16float(w.w));
    return select(
        0.0,
        1.0,
        w.z != RIVER_NONE_WORD && speed >= CANAL_TAP_SPEED_MPS.x && speed <= CANAL_TAP_SPEED_MPS.y,
    );
}

// `CROSSING_REACH_TEXELS` in timefly_core::terrain: taps whose centreline offsets differ in sign
// by more than this many texels belong to different rivers.
const CROSSING_REACH_TEXELS: f32 = 1.5;
// `DRY_BELOW_M` in timefly_core::terrain: a texel whose level - h is at or below this is dry
// (dry texels store h - NO_WATER_DROP_M, 64 m under the ground).
const DRY_BELOW_M: f32 = -32.0;
// Word 2 of a water texel that is no river: `RIVER_NONE`'s ribbon (RIBBON_NONE_M = 1,000 m as
// f16, 0x63D0) and offset (0).
const RIVER_NONE_WORD: u32 = 0x63D0u;

// 1 where a water texel stands (no river, its level above DRY_BELOW_M under its ground), else 0.
fn standing(w: vec4<u32>) -> f32 {
    return select(0.0, 1.0, w.z == RIVER_NONE_WORD && bitcast<f32>(w.y) > DRY_BELOW_M);
}

// `RIBBON_NONE_M` in timefly_core::hydrology::params.
const TAP_RIBBON_NONE_M: f32 = 1000.0;

// `river_taps` in timefly_core::terrain: in a cell with a river tap, a dry tap that is no river
// stands outside the water (ribbon -RIBBON_NONE_M, offset 0), not over standing water.
fn dry_outside(w: vec4<u32>, any_river: bool) -> bool {
    return any_river && w.z == RIVER_NONE_WORD && bitcast<f32>(w.y) <= DRY_BELOW_M;
}

// A tap's (ribbon, offset), as `river_taps` reads it.
fn tap_river(w: vec4<u32>, any_river: bool) -> vec2<f32> {
    return select(unpack2x16float(w.z), vec2<f32>(-TAP_RIBBON_NONE_M, 0.0), dry_outside(w, any_river));
}

// A water texel (`water_image`): (level, level - h, ribbon + |offset|, offset).
fn water_texel(w: vec4<u32>, any_river: bool) -> vec4<f32> {
    let river = tap_river(w, any_river);
    return vec4<f32>(bitcast<f32>(w.x), bitcast<f32>(w.y), river.x + abs(river.y), river.y);
}

// A texel's (flow, tide): standing water has no flow, so its flow slot carries the tide;
// decoded apart before interpolation.
fn flow_and_tide(w: vec4<u32>) -> vec4<f32> {
    let q = unpack2x16float(w.w);
    return select(vec4<f32>(q, 0.0, 0.0), vec4<f32>(0.0, 0.0, q), w.z == RIVER_NONE_WORD);
}

// One field's water at a spot (`field_spot`), read as `field_height` reads heights, with
// `blended_water`'s crossing guard: offsets of both signs further apart than CROSSING_REACH_TEXELS texels are two
// rivers, so the field gives its interpolated ribbons (as the half-width, offset 0) instead.
// Standing water (`field_level`): where no tap is a river and some tap is wet, the level is
// interpolated over the wet taps alone (n / d), and the thickness moves with it.
fn field_water(tex: texture_2d<u32>, field: vec4<f32>, spot: FieldSpot) -> FieldWater {
    let f = spot.f;
    let i = spot.texel;
    let w00 = textureLoad(tex, i, 0);
    let w10 = textureLoad(tex, i + vec2<i32>(1, 0), 0);
    let w01 = textureLoad(tex, i + vec2<i32>(0, 1), 0);
    let w11 = textureLoad(tex, i + vec2<i32>(1, 1), 0);
    let any_river = w00.z != RIVER_NONE_WORD || w10.z != RIVER_NONE_WORD
        || w01.z != RIVER_NONE_WORD || w11.z != RIVER_NONE_WORD;
    let a00 = water_texel(w00, any_river);
    let a10 = water_texel(w10, any_river);
    let a01 = water_texel(w01, any_river);
    let a11 = water_texel(w11, any_river);
    let top = a00 + (a10 - a00) * f.x;
    let bottom = a01 + (a11 - a01) * f.x;
    var a = top + (bottom - top) * f.y;
    let q00 = flow_and_tide(w00);
    let q10 = flow_and_tide(w10);
    let q01 = flow_and_tide(w01);
    let q11 = flow_and_tide(w11);
    let flow_top = q00 + (q10 - q00) * f.x;
    let flow_bottom = q01 + (q11 - q01) * f.x;
    let flow = flow_top + (flow_bottom - flow_top) * f.y;
    let m00 = standing(w00);
    let m10 = standing(w10);
    let m01 = standing(w01);
    let m11 = standing(w11);
    let wet = m00 + m10 + m01 + m11;
    // The wet taps' levels, dry taps standing in with the first wet level: all equal when the
    // wet taps share one level.
    let first = select(select(select(a11.x, a01.x, m01 > 0.0), a10.x, m10 > 0.0), a00.x, m00 > 0.0);
    let l00 = select(first, a00.x, m00 > 0.0);
    let l10 = select(first, a10.x, m10 > 0.0);
    let l01 = select(first, a01.x, m01 > 0.0);
    let l11 = select(first, a11.x, m11 > 0.0);
    let flat = l00 == first && l10 == first && l01 == first && l11 == first;
    if !any_river && wet > 0.0 && wet < 4.0 && flat {
        a = vec4<f32>(first, a.y + (first - a.x), a.z, a.w);
    } else if !any_river && wet > 0.0 && wet < 4.0 {
        // Positive weights only, so a small wet share loses no precision.
        let k00 = m00 * ((1.0 - f.x) * (1.0 - f.y));
        let k10 = m10 * (f.x * (1.0 - f.y));
        let k01 = m01 * ((1.0 - f.x) * f.y);
        let k11 = m11 * (f.x * f.y);
        let n = k00 * a00.x + k10 * a10.x + k01 * a01.x + k11 * a11.x;
        let d = k00 + k10 + k01 + k11;
        if d > 0.0 {
            let level = n / d;
            a = vec4<f32>(level, a.y + (level - a.x), a.z, a.w);
        }
    }
    let lo = min(min(a00.w, a10.w), min(a01.w, a11.w));
    let hi = max(max(a00.w, a10.w), max(a01.w, a11.w));
    if lo < 0.0 && hi > 0.0 && hi - lo > CROSSING_REACH_TEXELS * field.y {
        let r00 = tap_river(w00, any_river).x;
        let r10 = tap_river(w10, any_river).x;
        let r01 = tap_river(w01, any_river).x;
        let r11 = tap_river(w11, any_river).x;
        let r_top = r00 + (r10 - r00) * f.x;
        let r_bottom = r01 + (r11 - r01) * f.x;
        a = vec4<f32>(a.x, a.y, r_top + (r_bottom - r_top) * f.y, 0.0);
    }
    let c_top = canal_tap(w00) + (canal_tap(w10) - canal_tap(w00)) * f.x;
    let c_bottom = canal_tap(w01) + (canal_tap(w11) - canal_tap(w01)) * f.x;
    let r00_f = select(0.0, 1.0, w00.z != RIVER_NONE_WORD);
    let r10_f = select(0.0, 1.0, w10.z != RIVER_NONE_WORD);
    let r01_f = select(0.0, 1.0, w01.z != RIVER_NONE_WORD);
    let r11_f = select(0.0, 1.0, w11.z != RIVER_NONE_WORD);
    let rv_top = r00_f + (r10_f - r00_f) * f.x;
    let rv_bottom = r01_f + (r11_f - r01_f) * f.x;
    let river_share = rv_top + (rv_bottom - rv_top) * f.y;
    let st_top = m00 + (m10 - m00) * f.x;
    let st_bottom = m01 + (m11 - m01) * f.x;
    let standing_share = st_top + (st_bottom - st_top) * f.y;
    let max_rh = max(
        max(a00.z * r00_f, a10.z * r10_f),
        max(a01.z * r01_f, a11.z * r11_f),
    );
    return FieldWater(
        a,
        flow.xy,
        flow.zw,
        c_top + (c_bottom - c_top) * f.y,
        river_share,
        standing_share,
        max_rh,
    );
}

// The inner field's water at a spot: `field_water` with the rivers' own courses where they meet.
fn inner_field_water(tex: texture_2d<u32>, params: TerrainParams, spot: FieldSpot) -> FieldWater {
    var w = field_water(tex, params.inner, spot);
    if w.river >= 1.0 {
        let river = joined_river(w.a.zw, spot.texel, spot.f, params.inner.y);
        w.a = vec4<f32>(w.a.xy, river);
    }
    return w;
}

// The inner field's water over the ground with its rivers' banks: only its thickness changes.
fn banked_water(w: FieldWater, params: TerrainParams) -> FieldWater {
    if w.river <= 0.0 {
        return w;
    }
    var out = w;
    let ground = river_banked(
        w.a.x - w.a.y, w.a.x, w.a.z, w.a.z - abs(w.a.w), w.standing, params.inner.y,
        params.lattice.x,
    );
    out.a.y = w.a.x - ground;
    return out;
}

// `blended_water`: each field's water, mixed quantity by quantity with `blended_height`'s
// weight (each side skipped where its weight is zero); then ribbon = half-width - |offset|.
// The thickness is the blend of each texel's `level - h` (word 1), the level minus the blended
// height to rounding, so the water needs no height texture.
fn blended_water(
    inner: texture_2d<u32>,
    apron: texture_2d<u32>,
    params: TerrainParams,
    xz: vec2<f32>,
) -> WaterSample {
    return blended_water_from(inner, apron, params, vec2<f32>(0.0), xz);
}

// `blended_water` at region-local `origin + offset`, as finely as `offset` tells it
// (`field_spot`): what a fragment reads, from its render-space position and `origin_local`.
fn blended_water_from(
    inner: texture_2d<u32>,
    apron: texture_2d<u32>,
    params: TerrainParams,
    origin: vec2<f32>,
    offset: vec2<f32>,
) -> WaterSample {
    let xz = origin + offset;
    let a = max(abs(xz.x), abs(xz.y));
    let s = smoothstep(params.inner.w, params.apron.w, a);
    var w: FieldWater;
    if s <= 0.0 {
        w = banked_water(inner_field_water(inner, params, field_spot(params.inner, origin, offset)), params);
    } else if s >= 1.0 {
        w = field_water(apron, params.apron, field_spot(params.apron, origin, offset));
    } else {
        let wi = banked_water(inner_field_water(inner, params, field_spot(params.inner, origin, offset)), params);
        let wa = field_water(apron, params.apron, field_spot(params.apron, origin, offset));
        w = FieldWater(
            wi.a + (wa.a - wi.a) * s,
            wi.flow + (wa.flow - wi.flow) * s,
            mix(wi.tide, wa.tide, s),
            mix(wi.canal, wa.canal, s),
            mix(wi.river, wa.river, s),
            mix(wi.standing, wa.standing, s),
            mix(wi.max_river_half, wa.max_river_half, s),
        );
    }
    return WaterSample(w.a.x, w.a.y, w.a.z - abs(w.a.w), w.flow, w.tide, w.a.z, w.standing);
}

// One texel of the field that dominates at xz: the inner field's inside the blend's end, the
// apron's beyond it.
fn texel_step(params: TerrainParams, xz: vec2<f32>) -> f32 {
    let a = max(abs(xz.x), abs(xz.y));
    return select(params.apron.y, params.inner.y, a < params.apron.w);
}

// `surface_normal` at region-local xz: the normal of the drawn surface, the blended height minus
// the curvature drop, by central differences over one texel (8 m near a crater). Landmark pads
// are left out (`lit_height`): a pad's bank is lit as the land it was cut from, so a bank cut
// into rising ground never reads as a dark band from above, and the normal's taps never read a
// pad record (they stop where the pads begin, `volcanic_range`'s z).
// The drop's slope is -d/R along the line from the camera, so far terrain tilts away from it
// (9 degrees at 1,000 km) and is lit as the curved surface it is drawn as.
fn terrain_normal(
    inner: texture_2d<f32>,
    apron: texture_2d<f32>,
    params: TerrainParams,
    xz: vec2<f32>,
) -> vec3<f32> {
    let e = normal_step(params, xz);
    return normal_between(params, xz, lit_heights_beside(inner, apron, params, xz, e), e);
}

// How far to each side of xz `terrain_normal` reads the ground: closer beside a narrow bank, a
// canal's, or the level street 8 m off it is shaded as the bank (`GroundFeature::light_step_m`).
fn normal_step_with(params: TerrainParams, xz: vec2<f32>, coarse: f32, falls_step: f32) -> f32 {
    var step = 1e9;
    let span = volcanic_range(xz);
    var i = span.x;
    while i < span.z {
        let idx = i;
        i += 2u;
        let shape = ground_feature(idx + 1u);
        // Level lava beds keep the terrain's original normal sampling
        // distance, as in surface_normal. Only real cones need a finer step.
        if shape.w == -6.0 || (shape.w == 0.0 && shape.x == 0.0 && shape.y == 0.0) { continue; }
        let vent = ground_feature(idx);
        let offset = abs(xz - vent.xy);
        if max(offset.x, offset.y) <= crater_reach(vent, shape) {
            step = min(step, select(8.0, clamp(0.4 * shape.z, 1.0, 8.0), shape.w == -9.0));
        }
    }
    step = min(step, falls_step);
    return select(coarse, step, step < 1e9);
}

fn normal_step(params: TerrainParams, xz: vec2<f32>) -> f32 {
    let coarse = texel_step(params, xz);
    return normal_step_with(params, xz, coarse, falls_light_step(xz, coarse));
}

// `terrain_normal` from the heights `e` metres to its sides (`lit_heights_beside`).
fn normal_between(params: TerrainParams, xz: vec2<f32>, sides: vec4<f32>, e: f32) -> vec3<f32> {
    let d = xz - to_local(params, params.camera.xz);
    let r = params.lattice.z;
    return normalize(vec3<f32>(
        sides.x - sides.y + 2.0 * e * d.x / r,
        2.0 * e,
        sides.z - sides.w + 2.0 * e * d.y / r,
    ));
}

// The camera's whole cells off the render origin's: where `CdlodVertex.cells` counts from.
fn camera_anchor(params: TerrainParams) -> vec2<i32> {
    return vec2<i32>(floor(params.camera.xz / params.lattice.x));
}

// The displaced vertex (render space): morph, then the blended height at the morphed position
// (from its cells, `vertex_height`) plus the detail relief there (`detail_relief`, at offset
// -slide, on the ecology read like the heights, with octaves weighted by the LOD's quad grown
// by the morph factor), then the curvature drop d² / 2R for the horizontal distance d from the
// camera (the region itself is flat). Unmorphed, the height is
// `drawn_ground::vertex_ground_m`.
fn cdlod_vertex(
    grid_index: vec2<u32>,
    inst: PatchInstance,
    params: TerrainParams,
    inner: texture_2d<f32>,
    apron: texture_2d<f32>,
    inner_ecology: texture_2d<f32>,
    apron_ecology: texture_2d<f32>,
    with_relief: bool,
) -> CdlodVertex {
    let m = cdlod_morph(grid_index, inst, params);
    let quad = params.lattice.x;
    let lod_quad = quad * f32(inst.cells.w) * (1.0 + m.k);
    let local = cell_local(params, m.cell, m.slide);
    let falls = falls_relief(local);
    // Coarse vertices draw no relief: they skip the ecology reads (their relief is 0 either way).
    var ecology = vec2<f32>(0.0);
    var relief = 0.0;
    if with_relief && detail_coarse_weight(lod_quad, quad) > 0.0 {
        ecology = vertex_ecology(inner_ecology, apron_ecology, params, m.cell, m.slide);
        relief = detail_relief(m.cell, -m.slide, ecology.x, ecology.y, lod_quad, quad);
        if relief != 0.0 {
            relief = relief * level_relief(local) * falls.y * (1.0 - surveyed_hills(local));
        }
    }
    let blended = vertex_height(inner, apron, params, m.cell, m.slide, lod_quad);
    // The falls' survey holds its rivers' beds: the texels' would cut trenches into it.
    var ground = blended;
    if falls.x <= 0.0 {
        ground = river_lowered(inner, params, blended, m.cell, grid_index, inst, m.k);
    }
    // The rock layers in a canyon's zone, at every LOD and in every pass (they move the ground
    // by tens of metres, which every shadow cascade must see).
    let zone = strata_zone(local);
    if zone.weight > 0.0 {
        if !(with_relief && detail_coarse_weight(lod_quad, quad) > 0.0) {
            ecology = vertex_ecology(inner_ecology, apron_ecology, params, m.cell, m.slide);
        }
        let gradient = terrain_gradient(inner, apron, params, local);
        // The wander's noise reads the morphed point as a whole cell and a fraction in [0, 1):
        // a morphed vertex slides up to 2^lod cells, and the noise extrapolates wildly from a
        // fraction that far outside its cell. Unmorphed, this is `m.cell` at offset 0.
        let back = ceil(m.slide);
        relief = relief + strata_offset(
            zone, local, blended, gradient, m.cell - vec2<u32>(back), back - m.slide, ecology.y,
            lod_quad,
        );
    }
    let h = ground + relief;
    let d = m.xz - params.camera.xz;
    let drop = dot(d, d) / (2.0 * params.lattice.z);
    let anchor = camera_anchor(params);
    let near = vec2<f32>(vec2<i32>(m.cell) - vec2<i32>(origin_cells(params)) - anchor) - m.slide;
    return CdlodVertex(
        vec3<f32>(m.xz.x, h - drop, m.xz.y), h, m.k, near, anchor, ecology, relief, lod_quad,
        blended - ground,
    );
}

// Where Bevy's distance fog should read a fragment at `world`: pulled toward the main camera so
// the fog sees its distance `d` as max(d − start, 1 m) × scale (shading.yz). Above M2's 60 km
// ceiling the region's fog starts beyond the empty air under the camera and still completes
// before the apron's edge; at M2's heights (start 0, scale 1) the position is returned as is.
// Only the fog reads the result: call it after the lighting.
fn fog_position(params: TerrainParams, world: vec3<f32>) -> vec3<f32> {
    let start = params.shading.y;
    let scale = params.shading.z;
    if (start <= 0.0 && scale == 1.0) || scale <= 0.0 {
        return world;
    }
    let rel = world - params.camera.xyz;
    let d = length(rel);
    // At least a metre out: Bevy's fog divides by the distance it reads (its sun scattering
    // normalises the view ray), so ground nearer than the start must not land on the camera.
    let k = max(d - start, 1.0) * scale / max(d, 1.0);
    return params.camera.xyz + rel * k;
}
