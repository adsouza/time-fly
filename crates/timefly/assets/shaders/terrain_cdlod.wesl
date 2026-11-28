// CDLOD vertex math for the region terrain (M2 design §6.3), shared by terrain.wesl (the main
// pass) and terrain_prepass.wesl (depth, normal and shadow passes), so every pass displaces a
// vertex identically. Plain WGSL with no imports and no bindings: the GPU parity test
// (tests/region_gpu.rs) compiles it on its own with a compute entry point.
//
// It mirrors timefly_core::terrain operation for operation: `cdlod_morph` is `morph_vertex`,
// `blended_height` is `blended_height_m`, the drop in `cdlod_vertex` is `curvature_drop_m`,
// `terrain_normal` is `surface_normal` and `blended_water` is `blended_water`.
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
    // the camera's height above it, as the selection's is (M4 Task 2); w: reserved.
    origin: vec4<f32>,
    // x > 0.5: wireframe view; y: fog start (m); z: fog scale (`ViewRanges` in
    // terrain/view.rs, see `fog_position`); w reserved.
    shading: vec4<f32>,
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
    k: f32,
    // The vertex's whole cells from the root's minimum corner, and how far (in cells) its odd
    // indices slid toward the even ones: the morphed position is `cell - slide`.
    cell: vec2<u32>,
    slide: vec2<f32>,
}

struct CdlodVertex {
    // The displaced position: morphed xz, blended height minus the curvature drop.
    world: vec3<f32>,
    // The blended terrain height at the morphed xz, before the drop.
    height: f32,
    // The morph factor.
    k: f32,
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
    let xz = (rel - slide) * quad;
    return Morphed(xz, k, cell, slide);
}

// A field's texel coordinate at region-local xz. field: (size m, spacing m, resolution, unused).
fn field_uv(field: vec4<f32>, xz: vec2<f32>) -> vec2<f32> {
    return (xz + vec2<f32>(field.x * 0.5)) / field.y;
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

// `blended_height_m`'s blend at region-local xz, of the fields read at `inner_uv` and
// `apron_uv`: a smoothstep on max(|x|, |z|) between e0 and e1. Each side is skipped where its
// weight is zero.
fn blend_fields(
    inner: texture_2d<f32>,
    apron: texture_2d<f32>,
    params: TerrainParams,
    xz: vec2<f32>,
    inner_uv: vec2<f32>,
    apron_uv: vec2<f32>,
) -> f32 {
    let a = max(abs(xz.x), abs(xz.y));
    let s = smoothstep(params.inner.w, params.apron.w, a);
    if s <= 0.0 {
        return field_height_at(inner, params.inner, inner_uv);
    }
    let ha = field_height_at(apron, params.apron, apron_uv);
    if s >= 1.0 {
        return ha;
    }
    let hi = field_height_at(inner, params.inner, inner_uv);
    return hi + (ha - hi) * s;
}

// `blended_height_m`: the inner field, the apron, and the blend between them, at region-local
// xz.
fn blended_height(
    inner: texture_2d<f32>,
    apron: texture_2d<f32>,
    params: TerrainParams,
    xz: vec2<f32>,
) -> f32 {
    return blend_fields(inner, apron, params, xz, field_uv(params.inner, xz), field_uv(params.apron, xz));
}

// `blended_height_m` at a morphed vertex, from its whole cells alone: its region-local xz (for
// the blend) and both texel coordinates count from the root's corner, so the height is the same
// from every render origin.
fn vertex_height(
    inner: texture_2d<f32>,
    apron: texture_2d<f32>,
    params: TerrainParams,
    cell: vec2<u32>,
    slide: vec2<f32>,
) -> f32 {
    let centre = i32(round(-params.lattice.y / params.lattice.x));
    let xz = (vec2<f32>(vec2<i32>(cell) - centre) - slide) * params.lattice.x;
    return blend_fields(
        inner, apron, params, xz,
        cell_uv(params, params.inner, cell, slide),
        cell_uv(params, params.apron, cell, slide),
    );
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
}

// One field's water before the fields are mixed: (level, thickness, half-width, offset) and the
// flow.
struct FieldWater {
    a: vec4<f32>,
    flow: vec2<f32>,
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

// One field's water at xz, read as `field_height` reads heights, with `blended_water`'s
// crossing guard: offsets of both signs further apart than CROSSING_REACH_TEXELS texels are two
// rivers, so the field gives its interpolated ribbons (as the half-width, offset 0) instead.
// Standing water (`field_level`): where no tap is a river and some tap is wet, the level is
// interpolated over the wet taps alone (n / d), and the thickness moves with it.
fn field_water(tex: texture_2d<u32>, field: vec4<f32>, xz: vec2<f32>) -> FieldWater {
    let last = field.z - 1.0;
    let uv = clamp((xz + vec2<f32>(field.x * 0.5)) / field.y, vec2<f32>(0.0), vec2<f32>(last));
    let c0 = min(floor(uv), vec2<f32>(last - 1.0));
    let f = uv - c0;
    let i = vec2<i32>(c0);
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
    let q00 = unpack2x16float(w00.w);
    let q10 = unpack2x16float(w10.w);
    let q01 = unpack2x16float(w01.w);
    let q11 = unpack2x16float(w11.w);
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
    return FieldWater(a, flow);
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
    let a = max(abs(xz.x), abs(xz.y));
    let s = smoothstep(params.inner.w, params.apron.w, a);
    var w: FieldWater;
    if s <= 0.0 {
        w = field_water(inner, params.inner, xz);
    } else if s >= 1.0 {
        w = field_water(apron, params.apron, xz);
    } else {
        let wi = field_water(inner, params.inner, xz);
        let wa = field_water(apron, params.apron, xz);
        w = FieldWater(wi.a + (wa.a - wi.a) * s, wi.flow + (wa.flow - wi.flow) * s);
    }
    return WaterSample(w.a.x, w.a.y, w.a.z - abs(w.a.w), w.flow);
}

// One texel of the field that dominates at xz: the inner field's inside the blend's end, the
// apron's beyond it.
fn texel_step(params: TerrainParams, xz: vec2<f32>) -> f32 {
    let a = max(abs(xz.x), abs(xz.y));
    return select(params.apron.y, params.inner.y, a < params.apron.w);
}

// `surface_normal` at region-local xz: the normal of the drawn surface, the blended height minus
// the curvature drop, by central differences over one texel. The drop's slope is -d/R along the
// line from the camera, so far terrain tilts away from it (9 degrees at 1,000 km) and is lit as
// the curved surface it is drawn as.
fn terrain_normal(
    inner: texture_2d<f32>,
    apron: texture_2d<f32>,
    params: TerrainParams,
    xz: vec2<f32>,
) -> vec3<f32> {
    let e = texel_step(params, xz);
    let west = blended_height(inner, apron, params, xz - vec2<f32>(e, 0.0));
    let east = blended_height(inner, apron, params, xz + vec2<f32>(e, 0.0));
    let north = blended_height(inner, apron, params, xz - vec2<f32>(0.0, e));
    let south = blended_height(inner, apron, params, xz + vec2<f32>(0.0, e));
    let d = xz - to_local(params, params.camera.xz);
    let r = params.lattice.z;
    return normalize(vec3<f32>(
        west - east + 2.0 * e * d.x / r,
        2.0 * e,
        north - south + 2.0 * e * d.y / r,
    ));
}

// The displaced vertex (render space): morph, then the blended height at the morphed position
// (from its cells, `vertex_height`), then the curvature drop d² / 2R for the horizontal
// distance d from the camera (the region itself is flat).
fn cdlod_vertex(
    grid_index: vec2<u32>,
    inst: PatchInstance,
    params: TerrainParams,
    inner: texture_2d<f32>,
    apron: texture_2d<f32>,
) -> CdlodVertex {
    let m = cdlod_morph(grid_index, inst, params);
    let h = vertex_height(inner, apron, params, m.cell, m.slide);
    let d = m.xz - params.camera.xz;
    let drop = dot(d, d) / (2.0 * params.lattice.z);
    return CdlodVertex(vec3<f32>(m.xz.x, h - drop, m.xz.y), h, m.k);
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
