//! Smooth steps: from 0 to 1 with no corner at either end.

/// `t`, held to 0..1, eased at both ends.
pub fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 0 up to `from` and 1 from `to` on, eased between them.
pub fn smoothstep(from: f64, to: f64, x: f64) -> f64 {
    smooth((x - from) / (to - from))
}

/// [`smooth`] in single precision.
pub fn smooth_f32(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// [`smoothstep`] in single precision.
pub fn smoothstep_f32(from: f32, to: f32, x: f32) -> f32 {
    smooth_f32((x - from) / (to - from))
}
