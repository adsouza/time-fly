//! The textures of a home's surfaces, generated: greys that the patches' colours tint, and the
//! patterned tiles in their own colours, each repeating without a seam.

use std::collections::BTreeSet;

use timefly_texgen::{
    Layer, colour_mip, fbm, hash3, linear_to_srgb, mip_chain, mip_levels, periodic_noise, ramp,
    rgba_layer, unit,
};

use crate::broadcast::keys;
use crate::patch::Surface;
use crate::pear;
use crate::tilework;

/// A texture as its side, its number of sizes, and all their texels (sRGB).
pub type Texture = (u32, u32, Vec<u8>);

/// Some surfaces' textures: none for a plain one.
pub type Textures = Vec<(Surface, Option<Texture>)>;

/// The texture of `surface`; `None` for the plain one, for what is on television, which moves, and
/// for what is printed elsewhere.
pub fn texture(surface: Surface) -> Option<Texture> {
    let shade: fn(f32, f32) -> f32 = match surface {
        Surface::Plain | Surface::OnAir(_) | Surface::Printed(_) => return None,
        Surface::Plaster => plaster,
        Surface::Boards => boards,
        Surface::Wood => wood,
        Surface::Earth => earth,
        Surface::Matting => matting,
        Surface::Tiles => tiles,
        Surface::Brick => brick,
        Surface::Stripes => stripes,
        Surface::Flowers => flowers,
        Surface::Cloth => cloth,
        Surface::Carpet => carpet,
        Surface::Frosted => frosted,
        Surface::Towelling => towelling,
        Surface::Porcelain => porcelain,
        // The patterned tiles, the sign and the keys draw their own colours.
        _ => |_, _| 1.0,
    };
    let side = timefly_texgen::TEXTURE_PX;
    let at = |k: u32| (k as f32 + 0.5) / side as f32;
    let layer: Layer = rgba_layer(|x, y| {
        let (u, v) = (at(x), at(y));
        let c = match surface {
            Surface::Pear => pear::paint(u, v),
            Surface::Keys => keys::paint(u, v),
            _ => tilework::paint(surface, u, v).unwrap_or_else(|| [shade(u, v); 3]),
        };
        let [r, g, b] = c.map(|c| linear_to_srgb(c.clamp(0.0, 1.0)));
        [r, g, b, 255]
    });
    let levels = mip_chain(&layer, colour_mip);
    let finest = u32::from(tilework::coarse(surface));
    let kept = levels.into_iter().skip(finest as usize);
    let bytes = kept.flatten().flatten().collect();
    Some((side >> finest, mip_levels() - finest, bytes))
}

/// The textures of `surfaces`, but for those of `made`, which are there already.
pub fn textures(surfaces: impl IntoIterator<Item = Surface>, made: &[Surface]) -> Textures {
    let wanted: BTreeSet<Surface> = surfaces.into_iter().collect();
    let new = wanted.into_iter().filter(|s| !made.contains(s));
    new.map(|s| (s, texture(s))).collect()
}

/// A number in [0, 1) for a tile or a board.
fn each(x: f32, y: f32, seed: u32) -> f32 {
    unit(hash3(x as u32, y as u32, seed))
}

/// How near `t` (0 to 1 across a tile) is to the tile's edge: 0 on it, 1 past `wide`.
fn joint(t: f32, wide: f32) -> f32 {
    ramp(0.0, wide, t.min(1.0 - t))
}

fn plaster(u: f32, v: f32) -> f32 {
    0.8 + 0.16 * fbm(u, v, 3, 3, 4, 11) + 0.06 * periodic_noise(u, v, 90, 90, 12)
}

fn grain(u: f32, v: f32, seed: u32) -> f32 {
    let wave = 0.05 * fbm(u, v, 2, 3, 2, seed);
    let lines = periodic_noise((u + wave).fract(), v, 4, 64, seed + 1);
    0.65 * lines + 0.35 * periodic_noise(u, v, 8, 128, seed + 2)
}

fn boards(u: f32, v: f32) -> f32 {
    let row = (v * 8.0).floor();
    let along = (u + each(row, 0.0, 21)).fract() * 1.0;
    let gap = joint((v * 8.0).fract(), 0.06) * joint(along, 0.004);
    let tone = 0.74 + 0.2 * each(row, 1.0, 22);
    (tone + 0.16 * (grain(u, v, 23) - 0.5)) * (0.35 + 0.65 * gap)
}

fn wood(u: f32, v: f32) -> f32 {
    0.78 + 0.26 * (grain(u, v, 31) - 0.4)
}

fn earth(u: f32, v: f32) -> f32 {
    let grit = periodic_noise(u, v, 110, 110, 42);
    0.7 + 0.24 * fbm(u, v, 4, 4, 5, 41) + 0.1 * (grit - 0.5)
}

fn matting(u: f32, v: f32) -> f32 {
    // Strips over and under one another.
    let (x, y) = (u * 24.0, v * 24.0);
    let over = (x.floor() as i32 + y.floor() as i32) % 2 == 0;
    let (along, across) = if over { (x, y) } else { (y, x) };
    let round = (across.fract() * std::f32::consts::PI).sin();
    let dip = (along.fract() * std::f32::consts::PI).sin();
    let fibre = periodic_noise(
        u,
        v,
        if over { 24 } else { 160 },
        if over { 160 } else { 24 },
        51,
    );
    0.5 + 0.22 * round + 0.1 * dip + 0.16 * fibre
}

fn tiles(u: f32, v: f32) -> f32 {
    let (x, y) = (u * 5.0, v * 5.0);
    let gap = joint(x.fract(), 0.035) * joint(y.fract(), 0.035);
    let tone = 0.86 + 0.1 * each(x.floor(), y.floor(), 61);
    (tone + 0.05 * fbm(u, v, 6, 6, 3, 62)) * (0.55 + 0.45 * gap)
}

fn brick(u: f32, v: f32) -> f32 {
    let row = (v * 12.0).floor();
    let x = u * 4.0 + 0.5 * (row % 2.0);
    let gap = joint(x.fract(), 0.03) * joint((v * 12.0).fract(), 0.09);
    let tone = 0.62 + 0.3 * each(x.floor() % 4.0, row, 71);
    (tone + 0.12 * fbm(u, v, 8, 8, 3, 72)) * gap + 0.8 * (1.0 - gap)
}

fn stripes(u: f32, v: f32) -> f32 {
    let t = (u * 6.0).fract();
    let band = ramp(0.08, 0.12, t) * (1.0 - ramp(0.48, 0.52, t));
    let line = ramp(0.72, 0.74, t) * (1.0 - ramp(0.78, 0.8, t));
    0.95 - 0.16 * band - 0.22 * line - 0.04 * fbm(u, v, 4, 4, 3, 81)
}

/// A spray of petals and leaves about the middle of a tile, 0 to 1.
fn sprig(x: f32, y: f32) -> f32 {
    let (r, a) = (x.hypot(y), y.atan2(x));
    let petals = 0.15 + 0.05 * (5.0 * a).cos();
    let flower = 1.0 - ramp(petals - 0.03, petals, r);
    let heart = 1.0 - ramp(0.035, 0.055, r);
    let stem = (1.0 - ramp(0.008, 0.02, (x - 0.08 * (y * 9.0).sin()).abs()))
        * f32::from(y > 0.1 && y < 0.46);
    let leaf = |cx: f32, cy: f32, turn: f32| {
        let (s, c) = turn.sin_cos();
        let (p, q) = ((x - cx) * c + (y - cy) * s, (y - cy) * c - (x - cx) * s);
        1.0 - ramp(0.8, 1.0, (p / 0.1).hypot(q / 0.04))
    };
    let leaves = leaf(0.13, 0.26, 0.7)
        .max(leaf(-0.1, 0.34, 2.4))
        .max(leaf(0.2, -0.16, -0.6));
    (flower * (1.0 - 0.7 * heart))
        .max(0.8 * stem)
        .max(0.75 * leaves)
}

fn flowers(u: f32, v: f32) -> f32 {
    // Half-dropped, as wallpaper is hung: two sprigs to a repeat each way.
    let place = |x: f32, y: f32| {
        sprig(
            (x + 0.5).rem_euclid(1.0) - 0.5,
            (y + 0.5).rem_euclid(1.0) - 0.5,
        )
    };
    let (x, y) = (u * 2.0, v * 2.0);
    let first = place(x, y).max(0.6 * place(x + 0.5, -(y + 0.5)));
    0.93 - 0.34 * first - 0.04 * fbm(u, v, 5, 5, 3, 91)
}

fn cloth(u: f32, v: f32) -> f32 {
    let thread = |t: f32| (t * std::f32::consts::TAU * 32.0).sin();
    0.84 + 0.05 * thread(u) + 0.05 * thread(v) + 0.12 * (fbm(u, v, 5, 5, 3, 101) - 0.5)
}

fn carpet(u: f32, v: f32) -> f32 {
    // Stepped medallions, as knots make them.
    let step = |t: f32| (t * 48.0).floor() / 48.0;
    let (x, y) = ((step(u) * 2.0).fract() - 0.5, (step(v) * 2.0).fract() - 0.5);
    let d = x.abs() + y.abs();
    let ring = match (d * 12.0) as u32 {
        0 => 0.55,
        1 => 1.0,
        2 => 0.7,
        3 => 0.92,
        4 => 0.6,
        5 => 0.95,
        n if n % 2 == 0 => 0.78,
        _ => 0.88,
    };
    let hook = if ((x.abs() * 24.0) as u32 + (y.abs() * 24.0) as u32).is_multiple_of(5) {
        0.82
    } else {
        1.0
    };
    ring * hook * (0.93 + 0.1 * periodic_noise(u, v, 96, 96, 111))
}

fn frosted(u: f32, v: f32) -> f32 {
    0.82 + 0.1 * fbm(u, v, 24, 24, 2, 121) + 0.1 * (periodic_noise(u, v, 100, 100, 122) - 0.5)
}

fn towelling(u: f32, v: f32) -> f32 {
    // Rows of loops, each lying its own way, half a loop on from the row before.
    const LOOPS: f32 = 40.0;
    let row = (v * LOOPS).floor();
    let x = u * LOOPS + 0.5 * (row % 2.0);
    let own = each(x.floor() % LOOPS, row, 131);
    let (p, q) = (x.fract() - 0.5, (v * LOOPS).fract() - 0.5);
    let round = 1.0 - ramp(0.2, 0.62, p.hypot(q + 0.16 * (own - 0.5)));
    0.62 + 0.3 * round + 0.12 * (own - 0.5) + 0.12 * (fbm(u, v, 4, 4, 3, 132) - 0.5)
}

fn porcelain(u: f32, v: f32) -> f32 {
    let drift = 0.08 * fbm(u, v, 2, 2, 3, 141);
    let sheen = 0.5 + 0.5 * ((u + v + drift) * std::f32::consts::TAU).sin();
    let sheen = sheen * sheen;
    let cloud = fbm(u, v, 3, 3, 3, 142);
    let pore = periodic_noise(u, v, 36, 36, 143) - 0.5;
    0.76 + 0.14 * sheen + 0.10 * cloud + 0.04 * pore
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::broadcast::Programme;

    #[test]
    fn every_surface_has_a_pattern_and_keeps_most_of_its_colour() {
        for s in Surface::ALL {
            let Some((side, levels, bytes)) = texture(s) else {
                assert!(s == Surface::Plain || Programme::on(s).is_some());
                continue;
            };
            let first = &bytes[..(side * side * 4) as usize];
            let greys = || first.iter().step_by(4).copied();
            let mean = greys().map(f64::from).sum::<f64>() / f64::from(side * side);
            let spread = greys().max().unwrap() - greys().min().unwrap();
            assert!((105.0..=250.0).contains(&mean), "{s:?}: {mean}");
            assert!(spread > 15, "{s:?}: {spread}");
            assert!(levels > 6 && bytes.len() < 400_000);
        }
    }

    #[test]
    fn porcelain_repeats_without_a_seam() {
        let mut off = 0.0f32;
        let n = 400;
        for k in 0..n {
            let t = (k as f32 + 0.5) / n as f32;
            off += (porcelain(1e-4, t) - porcelain(1.0 - 1e-4, t)).abs();
            off += (porcelain(t, 1e-4) - porcelain(t, 1.0 - 1e-4)).abs();
        }
        assert!(off / (n as f32) < 0.02, "{off}");
    }
}
