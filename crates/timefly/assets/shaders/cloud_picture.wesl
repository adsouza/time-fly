// The picture a long hold shows over the transition cloud (`crate::cloud::picture`): the hold's
// hourglass or faucet, already drawn into an image of its own, laid over the cloud and under the
// fly.
//
// What of the faucet is in front of the fly (its stream as the fly passes behind, the water a
// nymph is half under) has a second quad, nearer than the fly; each quad leaves out what the
// other draws.
//
// Its depth is the cloud's (`cloud_depth` in cloud.wesl): the near plane, over everything, but
// for the fly's hole, where it sits just past the fly so the body stays in front. The quad
// itself sits between the cloud and the fly, which orders it after the one and before the
// other's blended wings.

import bevy_pbr::render::mesh_view_bindings::view;

struct PictureParams {
    // xy: the picture's centre (NDC); zw: its size (NDC).
    area: vec4<f32>,
    // The fly's hole, as in the cloud's params.
    fly: vec4<f32>,
    // x: the quad's view depth (world units); y: the view's aspect (width over height); z: 1 on
    // the quad in front of the fly, 0 on the one behind it.
    state: vec4<f32>,
    // The areas in front of the fly: xy their first corners, zw their last (shares of the
    // picture). Both empty while it is in front of it all.
    in_front: array<vec4<f32>, 2>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> picture: PictureParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var picture_image: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var picture_sampler: sampler;

struct PictureOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) ndc: vec2<f32>,
    @location(1) uv: vec2<f32>,
}

struct PictureFragment {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

// The clip depth of a point at `view_depth` along the view, whatever the projection.
fn clip_depth(view_depth: f32) -> f32 {
    let at = view.clip_from_view * vec4<f32>(0.0, 0.0, -view_depth, 1.0);
    return at.z / at.w;
}

// The quad's corners are at +-0.5.
@vertex
fn vertex(@location(0) corner: vec3<f32>) -> PictureOut {
    var out: PictureOut;
    out.ndc = picture.area.xy + corner.xy * picture.area.zw;
    out.clip = vec4<f32>(out.ndc, clip_depth(picture.state.x), 1.0);
    out.uv = vec2<f32>(0.5 + corner.x, 0.5 - corner.y);
    return out;
}

fn within(at: vec2<f32>, area: vec4<f32>) -> bool {
    return at.x >= area.x && at.y >= area.y && at.x < area.z && at.y < area.w;
}

@fragment
fn fragment(in: PictureOut) -> PictureFragment {
    let from_fly = length((in.ndc - picture.fly.xy) * vec2<f32>(picture.state.y, 1.0));
    let in_hole = picture.fly.z > 0.0 && from_fly <= picture.fly.z;
    let color = textureSample(picture_image, picture_sampler, in.uv);
    let in_front = within(in.uv, picture.in_front[0]) || within(in.uv, picture.in_front[1]);
    if in_front != (picture.state.z > 0.5) {
        discard;
    }
    // The image's colours are premultiplied, as the blend expects.
    return PictureFragment(
        color,
        select(1.0, clip_depth(picture.fly.w), in_hole),
    );
}
