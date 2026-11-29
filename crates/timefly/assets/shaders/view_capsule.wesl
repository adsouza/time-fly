// The camera-to-fly view capsule (M4 Task 11, ruling R7-1), mirrored one-to-one by
// `view_capsule_fade` in plants/material.rs. Plain WGSL with no imports, so plants.wesl imports
// it as `package::view_capsule` and the GPU parity test (tests/region_gpu.rs) compiles it alone.
//
// How much of foliage at `p` shows for an eye at `eye` chasing a fly at `fly` (all in one
// space): gone within `radius.x` of the segment from the eye toward the fly, whole from
// `radius.y`, smooth between. The segment ends `short_m` before the fly and is cut flat there
// (no round cap past it), so leaves right beside the fly stay; with the eye nearer the fly than
// that, or `short_m` negative (no fly), everything shows.

fn view_capsule_fade(p: vec3<f32>, eye: vec3<f32>, fly: vec3<f32>, radius: vec2<f32>, short_m: f32) -> f32 {
    let to_fly = fly - eye;
    let len = length(to_fly);
    let reach = len - short_m;
    if (short_m < 0.0 || reach <= 0.0) {
        return 1.0;
    }
    let dir = to_fly / len;
    let t = dot(p - eye, dir);
    if (t > reach) {
        return 1.0;
    }
    let d = length(p - (eye + dir * max(t, 0.0)));
    return smoothstep(radius.x, radius.y, d);
}
