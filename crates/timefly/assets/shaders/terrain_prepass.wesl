// The region terrain's prepass vertex shader: depth, normal and motion-vector prepasses and
// every shadow-map pass. It displaces through terrain_cdlod.wesl exactly as terrain.wesl does,
// from the main camera in the patch buffer (not this pass's view), so depth and shadows sit on
// the drawn surface. It writes Bevy's prepass VertexOutput, so StandardMaterial's prepass
// fragment shader runs unchanged after it when a pass needs one.
//
// It declares the material's ecology textures (bindings 107 and 108, M4 Task 3) beside the
// heights, as the main pass does: the same bind group serves both, and the detail relief (Task
// 5) reads their roughness and water fade in both vertex stages, so depth and the first shadow
// cascade carry the relief too (`draws_relief`). The normal it writes for a normal prepass is the texel-scale `terrain_normal`
// without the relief's (the terrain's cameras run no normal prepass).

import package::terrain_cdlod::{
    SURVEY_SHORE_TAG, TerrainBuffer, TerrainParams, cdlod_vertex, grid_index_of, terrain_normal, to_local,
};
import bevy_pbr::render::mesh_functions::{get_tag, get_world_from_local};
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::prepass::io::VertexOutput;

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<storage, read> terrain: TerrainBuffer;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var inner_height: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var apron_height: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var inner_ecology: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var apron_ecology: texture_2d<f32>;

// Whether this pass draws the detail relief (ruling R5-4): every perspective pass, and of the
// directional shadow cascades (orthographic) only the first. A cascade's square spans its
// bounding sphere, so the first, out to `shading.w` (2.5 km low down), is under about 7 km wide
// and the second (out to about 8 km) over 15 km: the line between them is 4 x `shading.w`.
// Beyond the first cascade a shadow texel is metres across and a 0.3 m bump's shadow is lost in
// it, while every cascade would otherwise run the relief's noise for every vertex near the fly.
fn draws_relief(params: TerrainParams) -> bool {
    let projection = view.clip_from_view;
    let orthographic = projection[3][3] > 0.5;
    let width = 2.0 / projection[0][0];
    return !orthographic || width <= 4.0 * params.shading.w;
}

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
}

@vertex
fn vertex(in: Vertex) -> VertexOutput {
    let params = terrain.params;
    let tag = get_tag(in.instance_index);
    var grid_index: vec2<u32>;
    var out: VertexOutput;
    if tag == SURVEY_SHORE_TAG {
        out.world_position = get_world_from_local(in.instance_index) * vec4<f32>(in.position, 1.0);
    } else {
        grid_index = grid_index_of(in.position, params);
        let v = cdlod_vertex(
            grid_index, terrain.patches[tag], params, inner_height, apron_height, inner_ecology,
            apron_ecology, draws_relief(params),
        );
        out.world_position = vec4<f32>(v.world, 1.0);
    }
    out.position = position_world_to_clip(out.world_position.xyz);
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
}
    @if(VERTEX_UVS_A)
    out.uv = vec2<f32>(grid_index) / params.lattice.w;
    @if(VERTEX_UVS_B)
    out.uv_b = vec2<f32>(grid_index) / params.lattice.w;
    @if(NORMAL_PREPASS_OR_DEFERRED_PREPASS)
    out.world_normal = terrain_normal(inner_height, apron_height, params, to_local(params, out.world_position.xz));
    @if(NORMAL_PREPASS_OR_DEFERRED_PREPASS && VERTEX_TANGENTS)
    out.world_tangent = vec4<f32>(1.0, 0.0, 0.0, 1.0);
    @if(VERTEX_COLORS)
    out.color = vec4<f32>(1.0);
    // The patch buffer holds only this frame, so a vertex's last position is not known; the
    // terrain itself does not move.
    @if(MOTION_VECTOR_PREPASS)
    out.previous_world_position = out.world_position;
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = in.instance_index;
    @if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = 0;
    return out;
}
