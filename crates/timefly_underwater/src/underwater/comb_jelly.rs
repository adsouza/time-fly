//! A comb jelly: a clear ball with eight combs of beating hairs down its sides and two trailing
//! threads. The combs split the daylight into bands of colour that run along them, and flash
//! blue-green when something comes close ([`flash`]).

use std::f32::consts::{PI, TAU};

use bevy::mesh::{MeshTag, VertexAttributeValues};
use bevy::prelude::*;
use timefly_geom::{Builder, taper};

use super::animal_models::{Model, add, painted, smooth};
use super::submerged::{Glow, glowing};

const COMBS: usize = 8;
/// The nymph sets one off from this near (m).
const TOUCH_M: f64 = 1.25;
/// It is a while (s) before one can flash again.
const REST_S: f32 = 4.0;

/// How one's combs shine.
pub(super) const GLOW: Glow = Glow {
    steady: 0.0,
    rainbow: 1.0,
    flash: 0.75,
    clear: 0.80,
};

/// Lets one `away_m` from the nymph at `now_s` (the shader's clock) flash, if it is time: its tag
/// says when it last did (`submerged.wesl`), 0 for never.
pub(super) fn flash(tag: &mut Mut<MeshTag>, away_m: f64, now_s: f32) {
    let since = now_s - f32::from_bits(tag.value);
    // The clock starts again now and then.
    let rested = tag.value == 0 || !(0.0..REST_S).contains(&since);
    if away_m < TOUCH_M && rested && now_s > 0.0 {
        tag.value = now_s.to_bits();
    }
}

/// Its outline: how far out it is at `v` from its top (0) to its mouth (1), and how high, in its
/// lengths.
fn outline(v: f32) -> Vec2 {
    let (s, c) = (PI * v).sin_cos();
    Vec2::new(0.36 * s.max(0.0).powf(0.85), 0.48 * c)
}

/// How many straight parts make one of its two threads.
const THREAD_PARTS: usize = 9;

/// The model `long` m from its top to its mouth.
pub(super) fn comb_jelly(long: f32) -> Model {
    let on = |v: f32, turn: f32, off: f32| {
        let at = outline(v);
        let (s, c) = turn.sin_cos();
        // A furrow runs under each comb.
        let out = at.x * (1.0 - 0.05 * (COMBS as f32 * turn).cos()) + off;
        Vec3::new(out * c, at.y, out * s) * long
    };
    let mut ball = Builder::default();
    ball.sheet(14, 32, |around, v| on(v, TAU * around, 0.0));
    let glass = Vec3::new(0.50, 0.60, 0.66);
    let mut body = painted(&ball, |p, _| {
        // Its gut shows as a paler core toward the mouth.
        glass * (1.0 + 0.35 * smooth(0.1, -0.45, p.y / long))
    });
    let mut threads = Builder::default();
    for side in [-1.0f32, 1.0] {
        // They leave its sides and trail in a long bend.
        let at = |k: usize| {
            let down = k as f32 / THREAD_PARTS as f32;
            let bend = (TAU * 0.6 * down).sin();
            let (x, z) = (0.30 + 0.17 * bend, 0.10 * down + 0.12 * bend * down);
            Vec3::new(x * side, 0.02 - 1.52 * down.powf(1.25), z * side) * long
        };
        let thick = |k: usize| (0.013 - 0.010 * k as f32 / THREAD_PARTS as f32) * long;
        for k in 0..THREAD_PARTS {
            taper(&mut threads, at(k), at(k + 1), thick(k), thick(k + 1));
        }
    }
    let pink = Vec3::new(0.62, 0.40, 0.36);
    let mut threads = painted(&threads, |_, _| pink);
    let height = |p: &[f32; 3]| (-p[1] / long).max(0.0);
    let give: Option<Vec<f32>> = match threads.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(at)) => Some(at.iter().map(height).collect()),
        _ => None,
    };
    if let (Some(give), Some(VertexAttributeValues::Float32x4(colours))) =
        (give, threads.attribute_mut(Mesh::ATTRIBUTE_COLOR))
    {
        for (colour, give) in colours.iter_mut().zip(give) {
            colour[3] = 1.0 - 0.25 * long * give;
        }
    }
    add(&mut body, &threads);
    for k in 0..COMBS {
        let middle = TAU * k as f32 / COMBS as f32;
        let mut comb = Builder::default();
        comb.sheet(18, 2, |across, down| {
            let half = 0.080 * (1.0 - (2.0 * down - 1.0).powi(4)).max(0.0).sqrt();
            // The strip bulges a little off the skin.
            let bulge = 0.012 * (1.0 - (2.0 * across - 1.0).powi(2));
            on(
                0.10 + 0.72 * down,
                middle + half * (2.0 * across - 1.0),
                0.006 + bulge,
            )
        });
        let comb = painted(&comb, |_, _| Vec3::new(0.70, 0.76, 0.80));
        let place = |p: Vec3| {
            // How far down its comb it is, from the height of the outline.
            let v = (p.y / (0.48 * long)).clamp(-1.0, 1.0).acos() / PI;
            ((v - 0.10) / 0.72).clamp(0.0, 1.0)
        };
        add(&mut body, &glowing(comb, place));
    }
    Model {
        body,
        limbs: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_flashes_when_the_nymph_comes_close_and_then_rests() {
        let mut world = World::new();
        let jelly = world.spawn(MeshTag::default()).id();
        let mut near = |away: f64, now: f32| {
            let mut tag = world.get_mut::<MeshTag>(jelly).unwrap();
            flash(&mut tag, away, now);
            f32::from_bits(tag.value)
        };
        assert_eq!(near(3.0, 10.0), 0.0);
        assert_eq!(near(1.0, 11.0), 11.0);
        assert_eq!(near(0.9, 13.0), 11.0);
        assert_eq!(near(0.9, 15.5), 15.5);
        assert_eq!(near(9.0, 25.0), 15.5);
        // The shader's clock has started again.
        assert_eq!(near(0.9, 2.0), 2.0);
    }
}
