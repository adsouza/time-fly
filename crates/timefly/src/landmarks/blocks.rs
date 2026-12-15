//! Surveyed building outlines raised to their heights (`footprint_blocks`): a cluster of plain
//! flat-roofed buildings too irregular for [`super::towers::setback_tower`]'s boxes, such as Rikers
//! Island's jails, their wings and courtyards as OpenStreetMap draws them.
//!
//! Params (model space, as every landmark's: `+x` along the footprint's length, `+z` across, `+y`
//! up from the entry's fixed ground height):
//!
//! - `site`: the surveyed site, a file under `data/landmarks/sites/` holding `buildings`, each
//!   `{ "outline_m": [[x, z], ...], "top_m": roof height, "material": one of "concrete", "brick",
//!   "stone" or "seawall" (level grass behind a stone wall: a whole narrow island) }`, a simple
//!   polygon (a courtyard is cut out by splitting the outline round it).
//! - `sink_m`: how far (m) every wall reaches below the entry's ground height, so a building
//!   stands on ground a little higher or lower than the entry's height without a gap under it.
//!
//! Far off, buildings smaller than [`FAR_MIN_M2`] are left out.

use bevy::prelude::*;
use serde_json::{Map, Value};
use timefly_core::landmarks::params::sites::FootprintBlocks;

use super::models::{Lod, Model};
use super::parts::prism;

/// Pale poured concrete, a little weathered.
const CONCRETE: [u8; 3] = [176, 170, 158];
/// Red-brown brick.
const BRICK: [u8; 3] = [140, 86, 66];
/// Grey dressed stone.
const STONE: [u8; 3] = [150, 146, 136];
/// The flat roofs: tar and gravel.
const ROOF: [u8; 3] = [96, 96, 92];
/// Level ground behind a sea wall (`"material": "seawall"`): the wall's stone and the grass
/// on top, for an island too narrow for the terrain to draw ([`timefly_core::landmarks::narrow_land`]).
const LAWN: [u8; 3] = [104, 122, 72];
/// How deep (m) the roof slab is drawn in its own colour.
const ROOF_SLAB_M: f32 = 0.4;
/// The surveyed sites, by name.
const SITES: &[(&str, &str)] = &[
    (
        "rikers-island",
        include_str!("../../../../data/landmarks/sites/rikers-island.json"),
    ),
    (
        "roosevelt-island",
        include_str!("../../../../data/landmarks/sites/roosevelt-island.json"),
    ),
    (
        "kai-tak-runway",
        include_str!("../../../../data/landmarks/sites/kai-tak-runway.json"),
    ),
];

/// Buildings smaller than this (m²) are left out of the far tier.
pub const FAR_MIN_M2: f32 = 2_000.0;

struct Building {
    outline: Vec<Vec2>,
    top: f32,
    colour: [u8; 3],
    roof: [u8; 3],
}

fn area(p: &[Vec2]) -> f32 {
    (0..p.len())
        .map(|i| p[i].perp_dot(p[(i + 1) % p.len()]))
        .sum::<f32>()
        .abs()
        / 2.0
}

fn num(b: &Map<String, Value>, key: &str) -> Option<f32> {
    b.get(key).and_then(Value::as_f64).map(|v| v as f32)
}

fn text<'a>(b: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    b.get(key).and_then(Value::as_str)
}

/// The buildings of the site `name`.
fn buildings(name: &str) -> Option<Vec<Building>> {
    let (_, json) = SITES.iter().find(|(n, _)| *n == name)?;
    let site: Map<String, Value> = serde_json::from_str(json).ok()?;
    site.get("buildings")?
        .as_array()?
        .iter()
        .map(|b| {
            let b = b.as_object()?;
            let outline: Vec<Vec2> = b
                .get("outline_m")?
                .as_array()?
                .iter()
                .map(|p| match p.as_array()?.as_slice() {
                    [x, z] => Some(Vec2::new(x.as_f64()? as f32, z.as_f64()? as f32)),
                    _ => None,
                })
                .collect::<Option<_>>()?;
            let (colour, roof) = match text(b, "material")? {
                "concrete" => (CONCRETE, ROOF),
                "brick" => (BRICK, ROOF),
                "stone" => (STONE, ROOF),
                "seawall" => (STONE, LAWN),
                _ => return None,
            };
            let top = num(b, "top_m")?;
            let ok = outline.len() >= 3
                && outline.iter().all(|p| p.is_finite())
                && area(&outline) > 1.0
                && top > ROOF_SLAB_M;
            ok.then_some(Building {
                outline,
                top,
                colour,
                roof,
            })
        })
        .collect()
}

/// Surveyed outlines raised to their roofs: see the module.
pub fn footprint_blocks(params: &FootprintBlocks, lod: Lod) -> Option<Model> {
    let all = buildings(&params.site)?;
    let sink = params.sink_m;
    if all.is_empty() || sink < 0.0 {
        return None;
    }
    let mut m = Model::default();
    let shown = |b: &&Building| lod != Lod::Far || area(&b.outline) >= FAR_MIN_M2;
    for colour in [CONCRETE, BRICK, STONE] {
        let mut these = all
            .iter()
            .filter(shown)
            .filter(|b| b.colour == colour)
            .peekable();
        if these.peek().is_none() {
            continue;
        }
        let walls = m.part(colour);
        for b in these {
            prism(walls, &b.outline, -sink, b.top - ROOF_SLAB_M, false);
        }
    }
    for colour in [ROOF, LAWN] {
        let mut these = all
            .iter()
            .filter(shown)
            .filter(|b| b.roof == colour)
            .peekable();
        if these.peek().is_none() {
            continue;
        }
        let roofs = m.part(colour);
        for b in these {
            prism(roofs, &b.outline, b.top - ROOF_SLAB_M, b.top, false);
        }
    }
    for b in &all {
        let (lo, hi) = b.outline.iter().fold(
            (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
            |(lo, hi), p| (lo.min(*p), hi.max(*p)),
        );
        let mid = (lo + hi) / 2.0;
        m.collide(
            Vec3::new(mid.x, (b.top - sink) / 2.0, mid.y),
            Vec3::new(hi.x - lo.x, b.top + sink, hi.y - lo.y),
        );
    }
    Some(m)
}

#[cfg(test)]
#[path = "blocks_tests.rs"]
mod tests;
