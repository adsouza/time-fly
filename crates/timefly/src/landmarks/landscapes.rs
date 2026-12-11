//! Surveyed coastlines, earthworks and street plans. Each layer has its own construction
//! phase and level of detail. Concave shores and ramparts retain their open waterways.
use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};
use std::{collections::HashMap, sync::LazyLock};

use super::models::{Collider, Lod, Model, text};
use super::parts::prism;

#[derive(Deserialize)]
struct Layer {
    colour: [u8; 3],
    from: i32,
    detail: u8,
    floor: f32,
    top: f32,
    solid: bool,
    outlines: Vec<Vec<[f32; 2]>>,
}

static SITES: LazyLock<HashMap<String, Vec<Layer>>> = LazyLock::new(|| {
    serde_json::from_str(timefly_core::landmarks::landscape_sites_json())
        .expect("valid surveyed landscapes")
});

/// Approximate a concave solid with horizontal strips. At each strip's midpoint the
/// even–odd intersections give the occupied spans, including disjoint fronds and bastions.
fn solid_spans(outline: &[Vec2], floor: f32, top: f32, out: &mut Vec<Collider>) {
    let min = outline.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let max = outline
        .iter()
        .map(|p| p.y)
        .fold(f32::NEG_INFINITY, f32::max);
    let bands = ((max - min) / 14.0).ceil().max(1.0) as usize;
    let depth = (max - min) / bands as f32;
    let mut xs = Vec::new();
    for band in 0..bands {
        let z = min + (band as f32 + 0.5) * depth;
        xs.clear();
        for (a, b) in outline.iter().zip(outline.iter().cycle().skip(1)) {
            if (a.y > z) != (b.y > z) {
                xs.push(a.x + (b.x - a.x) * (z - a.y) / (b.y - a.y));
            }
        }
        xs.sort_by(f32::total_cmp);
        for span in xs.chunks_exact(2) {
            let width = span[1] - span[0];
            if width > 0.0 {
                out.push(Collider {
                    centre: Vec3::new((span[0] + span[1]) * 0.5, (top + floor) * 0.5, z),
                    half: Vec3::new(width, top - floor, depth) * 0.5,
                });
            }
        }
    }
}

pub(super) fn landscape(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let layers = SITES.get(text(params, "site")?)?;
    let year = params.get("phase")?.as_i64()? as i32;
    let detail = match lod {
        Lod::Far => 0,
        Lod::Mid => 1,
        Lod::Full => 2,
    };
    let mut m = Model::default();
    let mut colliders = Vec::new();
    for layer in layers
        .iter()
        .filter(|l| l.from <= year && l.detail <= detail)
    {
        let b = m.part(layer.colour);
        for points in &layer.outlines {
            let outline: Vec<_> = points.iter().copied().map(Vec2::from_array).collect();
            prism(b, &outline, layer.floor, layer.top, true);
            if layer.solid {
                solid_spans(&outline, layer.floor, layer.top, &mut colliders);
            }
        }
    }
    m.colliders = colliders;
    Some(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn solid_spans_leave_a_channel_between_two_fronds() {
        let outline = [
            [0., 0.],
            [50., 0.],
            [50., 100.],
            [40., 100.],
            [40., 10.],
            [10., 10.],
            [10., 100.],
            [0., 100.],
        ]
        .map(Vec2::from_array);
        let mut boxes = vec![];
        solid_spans(&outline, -2., 4., &mut boxes);
        let touches = |x| {
            boxes.iter().any(|b| {
                let d = (b.centre - Vec3::new(x, 2., 44.)).abs();
                d.cmple(b.half).all()
            })
        };
        assert!(touches(5.) && touches(45.));
        assert!(!touches(25.));
    }

    #[test]
    fn coastal_and_fort_landscapes_build_at_each_detail() {
        for (site, phase) in [
            ("palm-jumeirah", 2006),
            ("palmanova", 1593),
            ("palmanova", 1809),
            ("delta-works", 1986),
            ("ijssel", 1958),
            ("maeslant", 1997),
            ("buma", 1942),
            ("wortman", 1957),
            ("kuffeler", 1968),
        ] {
            let p = json!({"site":site,"phase":phase});
            for lod in [Lod::Far, Lod::Mid, Lod::Full] {
                let m = landscape(p.as_object().unwrap(), lod).unwrap();
                assert!(!m.colliders.is_empty(), "{site} {lod:?}");
                assert!(
                    m.colliders
                        .iter()
                        .all(|b| b.half.is_finite() && b.half.cmpgt(Vec3::ZERO).all())
                );
                assert!(m.triangles().all(|t| t.iter().all(|p| p.is_finite())));
            }
        }
    }
}
