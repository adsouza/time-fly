// The auroras' light along a line of sight, shared by the globe's shell of air (`atmosphere.wesl`)
// and the night sky of a region (`sky.wesl`). Where they stand: timefly_core::heavens::aurora.
//
// An aurora is a curtain: a thin sheet along the oval, hanging upright from about 280 km down to
// 100 km. The line of sight is walked through that layer, adding the curtains' light: green over
// most of the height, red at the top where the air is thin, a pink hem at the foot. The sheets fold
// (sines round the oval, in whole numbers of waves, so they meet themselves) and their light falls
// in rays that wander along them.
//
// It drifts by `t`, the hour's phase (0 to a turn, `aurora_phase`): every motion is a whole number of
// turns an hour, so nothing jumps where Bevy's clock wraps.
//
// Lengths are in Earth radii from the Earth's centre, in whichever frame the caller works in.

struct Aurora {
    // xyz: the magnetic axis, toward the north; w: the brightness (0 draws none).
    axis: vec4<f32>,
    // xyz: square to the axis, toward midnight; w: how far the ovals' centres are moved that way.
    midnight: vec4<f32>,
    // Each arc's distance from the oval's centre (radians).
    arcs: vec4<f32>,
    // x: a sheet's half thickness (radians); y: the size of its small folds (radians); z: how
    // strongly it falls in rays (0..1); w: the longest step along the line of sight.
    form: vec4<f32>,
}

const AURORA_FOOT: f32 = 1.0157;
const AURORA_TOP: f32 = 1.0440;
const AURORA_MOST_STEPS: f32 = 40.0;
const AURORA_REACH: f32 = 0.06;
// The cosine of the farthest from the magnetic axis that any oval reaches (40 degrees).
const AURORA_NEAR_AXIS: f32 = 0.766;

const AURORA_GREEN: vec3<f32> = vec3<f32>(0.10, 1.0, 0.38);
const AURORA_RED: vec3<f32> = vec3<f32>(0.95, 0.10, 0.22);
const AURORA_HEM: vec3<f32> = vec3<f32>(0.85, 0.22, 0.75);

fn aurora_hash(n: f32) -> f32 {
    return fract(sin(n * 12.9898) * 43758.547);
}

// Smooth noise along a line, 0..1.
fn aurora_noise(x: f32) -> f32 {
    let i = floor(x);
    let f = x - i;
    return mix(aurora_hash(i), aurora_hash(i + 1.0), f * f * (3.0 - 2.0 * f));
}

fn aurora_phase(seconds: f32) -> f32 {
    return seconds * 6.2831853 / 3600.0;
}

// The light (per Earth radius of path) at `p`, at the hour's phase `t`, on a walk in steps
// of `step`: a sheet thinner than a step is spread over it, as bright in all, so that none falls
// between two steps and leaves grain.
fn aurora_at(a: Aurora, p: vec3<f32>, t: f32, step: f32) -> vec3<f32> {
    let r = length(p);
    let height = (r - AURORA_FOOT) / (AURORA_TOP - AURORA_FOOT);
    if height <= -0.02 || height >= 1.0 {
        return vec3<f32>(0.0);
    }
    let d = p / r;
    let side = select(-1.0, 1.0, dot(d, a.axis.xyz) >= 0.0);
    let centre = normalize(side * a.axis.xyz + a.midnight.xyz * a.midnight.w);
    let out = acos(clamp(dot(d, centre), -1.0, 1.0));
    // No fold carries a sheet farther than this from its arc.
    if out < a.arcs.x - AURORA_REACH || out > a.arcs.w + AURORA_REACH {
        return vec3<f32>(0.0);
    }
    // Round the oval from midnight (0).
    let u = normalize(a.midnight.xyz - centre * dot(a.midnight.xyz, centre));
    let v = cross(centre, u);
    let round = atan2(dot(d, v), dot(d, u));

    // Broad folds, then the small ones a watcher below sees.
    let folds = 0.014 * sin(5.0 * round + 12.0 * t + side) + 0.009 * sin(11.0 * round - 19.0 * t)
        + 0.005 * sin(23.0 * round + 29.0 * t + 1.7);
    let ripples = sin(97.0 * round + 63.0 * t) + 0.7 * sin(211.0 * round - 109.0 * t + 0.6)
        + 0.45 * sin(467.0 * round + 178.0 * t + 2.1);
    let across = vec4<f32>(out) - a.arcs
        - vec4<f32>(folds) * vec4<f32>(1.0, 0.8, 0.6, 1.1)
        - a.form.y * (ripples * vec4<f32>(1.0, -0.8, 0.9, 1.2)
            + 1.6 * sin(vec4<f32>(61.0, 73.0, 53.0, 67.0) * round + vec4<f32>(0.4, 2.6, 4.4, 1.3)));
    let thick = length(vec2<f32>(a.form.x, 0.55 * step));
    let sheet = across / thick;
    // Each arc brightens and dies along its length, slowly.
    let life = vec4<f32>(0.62) + 0.38 * sin(
        vec4<f32>(7.0, 9.0, 13.0, 8.0) * round
            + vec4<f32>(25.0, -33.0, 22.0, 29.0) * t + vec4<f32>(0.3, 1.9, 0.9, 3.7));
    let sheets = dot(exp(-sheet * sheet), life * vec4<f32>(0.75, 1.0, 0.85, 0.6)) * a.form.x / thick;
    // The faint light spread between the arcs.
    let off = across.y / 0.035;
    let spread = 0.03 * exp(-off * off);

    // Rays: how high and how bright the sheet reaches here.
    let ray = mix(0.6, aurora_noise(round * 1150.0 + 30.0 * sin(10.0 * t)) * 0.55
        + aurora_noise(round * 3900.0 - 50.0 * sin(11.0 * t)) * 0.45, a.form.z);
    let h = max(height, 0.0) / (0.45 + 1.1 * ray);
    let foot = smoothstep(-0.02, 0.05, height);
    let green = foot * exp(-3.6 * h) * (0.45 + 1.1 * ray);
    let red = 0.34 * smoothstep(0.18, 0.55, height) * (1.0 - height) * (0.4 + ray);
    let low = height / 0.055;
    let hem = 0.55 * foot * exp(-low * low) * ray;
    let light = AURORA_GREEN * green + AURORA_RED * red + AURORA_HEM * hem;
    // Brighter round midnight, faint at noon.
    return light * (sheets + spread) * (0.4 + 0.6 * smoothstep(-0.7, 0.5, cos(round)));
}

// How much of the night there is over the direction `n` of the globe under a sun `sun`: on its night
// side, and always beyond the polar circles, as in the regions there.
fn polar_night(n: vec3<f32>, sun: vec3<f32>) -> f32 {
    let own = 1.0 - smoothstep(-0.20, 0.06, dot(n, sun));
    return max(own, polar_cap(n));
}

// The polar caps, from the circles (66.56 degrees) out through a dusk of a few degrees.
fn polar_cap(n: vec3<f32>) -> f32 {
    return smoothstep(0.862, 0.9175, abs(n.y));
}

// The auroras' light toward `dir` from `eye`. `jitter` (0..1, by the pixel) starts the walk between
// two steps, so its steps don't show as bands. Under a sun `sun` (zero: it is night everywhere) they
// pale into the day.
fn aurora_light(
    a: Aurora, eye: vec3<f32>, dir: vec3<f32>, sun: vec3<f32>, t: f32, jitter: f32,
) -> vec3<f32> {
    if a.axis.w <= 0.0 {
        return vec3<f32>(0.0);
    }
    let along = -dot(eye, dir);
    let miss2 = dot(eye, eye) - along * along;
    let top2 = AURORA_TOP * AURORA_TOP - miss2;
    if top2 <= 0.0 {
        return vec3<f32>(0.0);
    }
    var near = max(along - sqrt(top2), 0.0);
    var far = along + sqrt(top2);
    let foot2 = AURORA_FOOT * AURORA_FOOT - miss2;
    if foot2 > 0.0 {
        if dot(eye, eye) < AURORA_FOOT * AURORA_FOOT {
            // From below, out through the layer.
            near = along + sqrt(foot2);
        } else if miss2 < 1.0 && along > 0.0 {
            // From above: the Earth is behind the layer.
            far = along - sqrt(foot2);
        }
    }
    if far <= near {
        return vec3<f32>(0.0);
    }
    // The distance along the axis runs straight between the ends.
    let first = eye + dir * near;
    let last = eye + dir * far;
    if max(abs(dot(first, a.axis.xyz)), abs(dot(last, a.axis.xyz))) < AURORA_NEAR_AXIS * AURORA_FOOT {
        return vec3<f32>(0.0);
    }
    let steps = clamp(ceil((far - near) / a.form.w), 8.0, AURORA_MOST_STEPS);
    let step = (far - near) / steps;
    var light = vec3<f32>(0.0);
    for (var i = 0.0; i < steps; i += 1.0) {
        let p = eye + dir * (near + (i + jitter) * step);
        let night = select(polar_night(p / length(p), sun), 1.0, dot(sun, sun) == 0.0);
        if night > 0.0 {
            light += aurora_at(a, p, t, step) * night;
        }
    }
    return light * step * a.axis.w;
}

// A pixel's place in the walk's first step (interleaved gradient noise).
fn aurora_jitter(pixel: vec2<f32>) -> f32 {
    return fract(52.982918 * fract(dot(pixel, vec2<f32>(0.06711056, 0.00583715))));
}
