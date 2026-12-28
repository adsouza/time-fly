// The transition cloud (M3 design §6): one full-screen pass over the world and under the fly
// and the UI. Not a ray march: a few octaves of the shared gradient noise, each on a sphere
// around the eye at its own distance, so the layers parallax as the camera moves.
//
// - Depth: whenever it draws, the cloud writes the near plane's depth and so draws over
//   everything, ground nearer than the fly included, but for a hole around the fly
//   (`crate::cloud::fly_hole`), where it sits just past the fly so the fly's body stays in front
//   (`crate::cloud::cloud_covers` mirrors the rule). Near ground is veiled from the first wisp
//   rather than left sharp until the cloud turns opaque. The pipeline depth-tests and never
//   writes depth. The triangle itself sits at the cloud's view depth (just past the fly,
//   `crate::cloud::fly_view_depth`), which only orders it before the fly's blended wings.
// - Field: octave k samples the noise at (dir × distance_k + motion) × (cells_k / distance_k):
//   cells_k cells per radian of view, offset by the camera's accumulated motion and the wind (in
//   cloud depths), which moves nearer layers across the view faster.
// - Light: the two broad octaves again, a step toward the sun; where the wisps thin toward the
//   sun they are lit. That relief and the view's angle to the sun go through the painterly ramp
//   (smoothstep(-0.25, 0.65, ·), as on the globe), between a warm sunlit white and a cool
//   lavender shade leaning to the era's zenith, all tinted a little by the era's horizon.
// - Opacity: the density lowers the field's coverage threshold and adds a veil; at density 1
//   every pixel is opaque, whatever the noise says.
// - Tilt-shift: while state.z > 0, the top and bottom bands drop the fine octaves and soften.
// - Froth: while sun.w > 0 (the change between the air and the water, `crate::cloud`) the pass draws
//   bubbles and froth instead, over the fly too, so its change of shape is never seen (`froth_color`).
// - Colour: display colour in both worlds, never tone-mapped (the globe camera does not tone
//   map; the region's materials tone-map themselves), so the cloud looks the same in each.

@if(!CLOUD_SCREEN_PIPELINE)
import bevy_pbr::render::mesh_view_bindings::view;
@if(CLOUD_SCREEN_PIPELINE)
import bevy_render::view::View;
import package::noise::{gradient_noise2, gradient_noise3, hash2};

struct CloudParams {
    // x: density (0 clear, 1 opaque); y: the cloud's view depth (world units); z: tilt-shift;
    // w: the view's aspect (width over height).
    state: vec4<f32>,
    // The fly's hole in the opaque cloud: xy its centre (NDC); z the radius (NDC height units, 0
    // for none); w the view depth just past the fly.
    fly: vec4<f32>,
    // xyz: the camera's accumulated motion and the wind, in cloud depths; w: how far the froth's
    // bubbles have risen (view heights).
    motion: vec4<f32>,
    // xyz: world direction toward the active world's sun; w: 1 to draw froth instead of cloud.
    sun: vec4<f32>,
    // rgb: the sun's linear colour; w: how much of the night there is (0..1).
    sun_color: vec4<f32>,
    // rgb: the era's sky overhead and at the horizon (linear); in froth, the water's colour.
    zenith: vec4<f32>,
    horizon: vec4<f32>,
}

@if(!CLOUD_SCREEN_PIPELINE)
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> cloud: CloudParams;
@if(CLOUD_SCREEN_PIPELINE) {
    @group(0) @binding(0) var<uniform> view: View;
    @group(0) @binding(1) var<uniform> cloud: CloudParams;
}
@if(CLOUD_COMPOSITE) {
    @group(0) @binding(2) var cloud_image: texture_2d<f32>;
    @group(0) @binding(3) var cloud_sampler: sampler;
}

const OCTAVES: u32 = 4u;
// `OPAQUE_FROM` in cloud.rs: from this density every pixel is opaque (alpha only).
const OPAQUE_FROM: f32 = 0.999;
// The broad octaves that shape the wisps; the sun lights these.
const SHAPE_OCTAVES: u32 = 2u;
// Per octave: x: cells per radian of view; y: the layer's distance in cloud depths; z: weight
// (they sum to 1); w: noise seed.
const LAYERS = array<vec4<f32>, 4>(
    vec4<f32>(1.6, 4.0, 0.46, 11.0),
    vec4<f32>(3.4, 2.6, 0.27, 23.0),
    vec4<f32>(7.2, 1.7, 0.16, 37.0),
    vec4<f32>(14.5, 1.15, 0.11, 53.0),
);
// How far toward the sun the lighting looks (radians), and how strongly the difference lights.
const SUN_STEP: f32 = 0.08;
const RELIEF_GAIN: f32 = 7.0;
// The field's contrast around its mean.
const CONTRAST: f32 = 1.8;

struct CloudVertex {
    @location(0) position: vec3<f32>,
}

struct CloudOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) ndc: vec2<f32>,
}

struct CloudFragment {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

// The clip depth of a point at `view_depth` along the view, whatever the projection.
fn clip_depth(view_depth: f32) -> f32 {
    let at = view.clip_from_view * vec4<f32>(0.0, 0.0, -view_depth, 1.0);
    return at.z / at.w;
}

@if(!CLOUD_SCREEN_PIPELINE)
@vertex
fn vertex(v: CloudVertex) -> CloudOut {
    var out: CloudOut;
    // The clip depth of a point at the cloud's view depth, whatever the projection.
    let at = view.clip_from_view * vec4<f32>(0.0, 0.0, -cloud.state.y, 1.0);
    out.clip = vec4<f32>(v.position.xy, at.z / at.w, 1.0);
    out.ndc = v.position.xy;
    return out;
}

@if(CLOUD_SCREEN_PIPELINE)
@vertex
fn vertex(@builtin(vertex_index) i: u32) -> CloudOut {
    let xy = array(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));
    return CloudOut(vec4<f32>(xy[i], 1.0, 1.0), xy[i]);
}

fn srgb(r: f32, g: f32, b: f32) -> vec3<f32> {
    let c = vec3<f32>(r, g, b) / 255.0;
    let lo = c / 12.92;
    let hi = pow((c + 0.055) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
}

// Octave `k` of the field along the world view direction `dir`, in about +-0.88.
fn octave(dir: vec3<f32>, k: u32) -> f32 {
    let layer = LAYERS[k];
    let p = (dir * layer.y + cloud.motion.xyz) * (layer.x / layer.y);
    let base = floor(p);
    return gradient_noise3(vec3<i32>(base), p - base, u32(layer.w));
}

// The broad octaves alone: the wisps' shape.
fn shape(dir: vec3<f32>) -> f32 {
    var s = 0.0;
    for (var k = 0u; k < SHAPE_OCTAVES; k += 1u) {
        s += octave(dir, k) * LAYERS[k].z;
    }
    return s;
}

fn cloud_depth(ndc: vec2<f32>, raster_depth: f32) -> f32 {
    if cloud.state.x <= 0.0 {
        return raster_depth;
    }
    // The near plane (reverse-Z 1): over everything but the fly's hole.
    let in_hole = cloud.fly.z > 0.0 && length((ndc - cloud.fly.xy) * vec2<f32>(cloud.state.w, 1.0)) <= cloud.fly.z;
    return select(1.0, clip_depth(cloud.fly.w), in_hole);
}

@if(!CLOUD_SCREEN_PIPELINE)
@fragment
fn fragment(in: CloudOut) -> CloudFragment {
    return CloudFragment(cloud_color(in), cloud_depth(in.ndc, in.clip.z));
}

@if(CLOUD_SCREEN_PIPELINE && !CLOUD_COMPOSITE)
@fragment
fn fragment(in: CloudOut) -> @location(0) vec4<f32> {
    let color = cloud_color(in);
    return vec4<f32>(color.rgb * color.a, color.a);
}

@if(CLOUD_COMPOSITE)
@fragment
fn fragment(in: CloudOut) -> CloudFragment {
    let uv = in.ndc * vec2<f32>(0.5, -0.5) + vec2<f32>(0.5);
    return CloudFragment(textureSample(cloud_image, cloud_sampler, uv), cloud_depth(in.ndc, in.clip.z));
}

// What a polar night leaves of the cloud's light: the moon's, as in the region's.
fn night_tint() -> vec3<f32> {
    return mix(vec3<f32>(1.0), vec3<f32>(0.075, 0.105, 0.18), cloud.sun_color.w);
}

fn cloud_color(in: CloudOut) -> vec4<f32> {
    let density = cloud.state.x;
    if density <= 0.0 {
        // Clear: drawn only to warm the pipeline.
        return vec4<f32>(0.0);
    }
    if cloud.sun.w > 0.0 {
        let froth = froth_color(in.ndc, density);
        return vec4<f32>(froth.rgb * night_tint(), froth.a);
    }
    // The view ray, rotated to the world without subtracting large world positions (the globe is
    // in kilometres thousands out).
    let v = view.view_from_clip * vec4<f32>(in.ndc, 1.0, 1.0);
    let dir = normalize((view.world_from_view * vec4<f32>(v.xyz / v.w, 0.0)).xyz);

    let broad = shape(dir);

    // Light: lit where the wisps thin toward the sun, and brighter on the sun's side of the view.
    let sun = normalize(cloud.sun.xyz);
    let tangent = sun - dir * dot(dir, sun);
    let toward = normalize(dir + tangent * SUN_STEP);
    let relief = clamp((broad - shape(toward)) * RELIEF_GAIN, -1.0, 1.0);
    let facing = dot(dir, sun);
    let ndl = 0.7 * relief + 0.3 * facing + 0.15;
    let ramp = smoothstep(-0.25, 0.65, ndl);

    let horizon = cloud.horizon.rgb / max(max(cloud.horizon.r, cloud.horizon.g), max(cloud.horizon.b, 1e-4));
    let lit = mix(vec3<f32>(1.0, 0.99, 0.97), cloud.sun_color.rgb, 0.3) * mix(vec3<f32>(1.0), horizon, 0.15);
    let lavender = srgb(150.0, 140.0, 176.0);
    let shade = mix(lit * 0.66, mix(cloud.zenith.rgb, lavender, 0.5), 0.4);
    var color = mix(shade, lit, ramp);
    // Forward scatter: a warm glow toward the sun.
    color += cloud.sun_color.rgb * pow(max(facing, 0.0), 6.0) * 0.25;
    // The white-out: as the cloud closes the shade lifts toward the light; the wisps still move.
    color = mix(color, lit, smoothstep(0.75, 1.0, density) * 0.65);
    color = min(color, vec3<f32>(1.0)) * night_tint();
    if density >= OPAQUE_FROM {
        return vec4<f32>(color, 1.0);
    }

    // Opacity: the density lowers the coverage threshold and thickens a veil; the view's edges
    // gather first, so the cloud closes in around the fly. The top and bottom bands soften.
    let band = cloud.state.z * smoothstep(0.35, 0.95, abs(in.ndc.y));
    var field = broad;
    for (var k = SHAPE_OCTAVES; k < OCTAVES; k += 1u) {
        field += octave(dir, k) * LAYERS[k].z * (1.0 - band);
    }
    let edge = smoothstep(0.4, 1.3, length(in.ndc)) * (1.0 - density) * 0.15;
    let w = clamp(0.5 + field * CONTRAST + edge, 0.0, 1.0);
    let threshold = mix(1.15, -0.1, density);
    let soft = mix(0.16, 0.4, band);
    let wisps = smoothstep(threshold - soft, threshold + soft, w);
    let veil = 0.65 * density * density;
    let alpha = 1.0 - (1.0 - wisps) * (1.0 - veil);
    return vec4<f32>(color, alpha);
}

// The froth's layers of bubbles, near to far: x: cells per view height; y: how fast they rise over
// the nearest; z: how much of a cell the largest bubble fills; w: hash seed.
const BUBBLE_LAYERS = array<vec4<f32>, 4>(
    vec4<f32>(3.5, 1.0, 0.46, 101.0),
    vec4<f32>(8.0, 0.8, 0.44, 211.0),
    vec4<f32>(17.0, 0.62, 0.42, 307.0),
    vec4<f32>(34.0, 0.5, 0.40, 401.0),
);

// One layer of bubbles at `p` (view heights, up): x: the light on them, y: how much of the pixel
// they cover. A bubble is a bright ring round a clearer middle with a glint up and to the left.
fn bubbles(p: vec2<f32>, layer: vec4<f32>) -> vec2<f32> {
    // Each column of cells starts and rises on its own, so the bubbles never line up in rows.
    let across = floor(p.x * layer.x);
    let own = f32(hash2(vec2<i32>(i32(across), 0), u32(layer.w)) & 255u) / 255.0;
    let rise = cloud.motion.w * layer.x * layer.y * (0.75 + 0.5 * own);
    let at = p * layer.x + vec2<f32>(0.0, 7.0 * own - rise);
    let cell = floor(at);
    let h = hash2(vec2<i32>(cell), u32(layer.w));
    let jitter = vec2<f32>(f32(h & 255u), f32((h >> 8u) & 255u)) / 255.0;
    let size = f32((h >> 16u) & 255u) / 255.0;
    let radius = layer.z * (0.35 + 0.65 * size);
    // Kept whole inside its cell, so no bubble is cut off at a cell's edge.
    let centre = mix(vec2<f32>(radius), vec2<f32>(1.0 - radius), jitter);
    let d = (at - cell - centre) / radius;
    // One cell in five is empty.
    let r = length(d) + select(0.0, 2.0, (h >> 24u) % 5u == 0u);
    let soft = 2.0 * layer.x / 700.0 / radius + 0.04;
    let inside = 1.0 - smoothstep(1.0 - soft, 1.0, r);
    let rim = smoothstep(0.55, 0.95, r) * inside;
    let glint = (1.0 - smoothstep(0.10, 0.22, length(d - vec2<f32>(-0.38, 0.42)))) * inside;
    return vec2<f32>(0.75 * rim + glint, inside * (0.35 + 0.65 * max(rim, glint)));
}

// The change between the air and the water: foam and rising bubbles that well up from below as
// the density grows and sink away as it falls, opaque at density 1 like the cloud.
fn froth_color(ndc: vec2<f32>, density: f32) -> vec4<f32> {
    let p = vec2<f32>(ndc.x * cloud.state.w, ndc.y) * 0.5;
    let q = p * 5.0 - vec2<f32>(0.0, cloud.motion.w * 2.4);
    let base = floor(q);
    let churn = gradient_noise2(vec2<i32>(base), q - base, 503u);
    let q2 = p * 13.0 + vec2<f32>(churn, -cloud.motion.w * 5.0);
    let base2 = floor(q2);
    let foam = clamp(0.5 + 0.6 * churn + 0.45 * gradient_noise2(vec2<i32>(base2), q2 - base2, 509u), 0.0, 1.0);

    let water = cloud.zenith.rgb;
    let white = vec3<f32>(0.90, 0.97, 0.98);
    var color = mix(water, white, 0.25 + 0.6 * foam);
    var cover = 0.0;
    for (var k = 4u; k > 0u; k -= 1u) {
        let b = bubbles(p, BUBBLE_LAYERS[k - 1u]);
        color = mix(color, mix(mix(water, white, 0.35), white, min(b.x, 1.0)), 0.8 * b.y);
        cover = max(cover, b.y);
    }
    if density >= OPAQUE_FROM {
        return vec4<f32>(color, 1.0);
    }
    // It wells up: the foot of the view fills first. The bubbles run ahead of the foam.
    let fill = 1.5 * density - 0.35 * (0.5 + 0.5 * ndc.y);
    let foamed = smoothstep(1.0 - fill - 0.18, 1.0 - fill + 0.18, 0.15 + 0.7 * foam);
    let bubbled = cover * smoothstep(0.0, 0.35, fill);
    let veil = density * density;
    return vec4<f32>(color, 1.0 - (1.0 - max(foamed, bubbled)) * (1.0 - veil));
}
