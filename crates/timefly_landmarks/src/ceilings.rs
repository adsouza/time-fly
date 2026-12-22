//! Flat ceilings with openings for the domes that rise from them: seen from the floor, now that
//! the fly can look up, anything left open round a dome shows the sky.

use std::f32::consts::TAU;

use super::models::Model;
use super::parts::{face, prism_colliders_in_rows};
use crate::prelude::*;

/// A regular part of a circle's rim as an opening's outline: `sides` sides from the bearing
/// `start` round `span` radians, the first and last corners on its ends. A half circle's
/// straight side closes it.
pub(super) fn arc(c: Vec2, r: f32, start: f32, span: f32, sides: usize) -> Vec<Vec2> {
    let full = span > TAU - 1e-3;
    (0..sides + usize::from(!full))
        .map(|i| c + Vec2::from_angle(start + span * i as f32 / sides as f32) * r)
        .collect()
}

/// The span of `z` a convex outline takes up at `x`, if any.
fn span_at(outline: &[Vec2], x: f32) -> Option<[f32; 2]> {
    let mut span: Option<[f32; 2]> = None;
    for (i, a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        let mut meet = |z: f32| {
            let [lo, hi] = span.unwrap_or([z, z]);
            span = Some([lo.min(z), hi.max(z)]);
        };
        if (a.x - b.x).abs() < 1e-5 {
            if (a.x - x).abs() < 1e-4 {
                meet(a.y);
                meet(b.y);
            }
        } else if (x - a.x.min(b.x)) > -1e-4 && (x - a.x.max(b.x)) < 1e-4 {
            let t = ((x - a.x) / (b.x - a.x)).clamp(0.0, 1.0);
            meet(a.y + (b.y - a.y) * t);
        }
    }
    span
}

/// The rectangle from `lo` to `hi` less its convex `holes`, which may touch but not cross, as
/// convex pieces.
pub(super) fn pierced(lo: Vec2, hi: Vec2, holes: &[Vec<Vec2>]) -> Vec<Vec<Vec2>> {
    let mut cuts: Vec<f32> = holes.iter().flatten().map(|p| p.x).collect();
    cuts.retain(|x| (lo.x + 0.01..hi.x - 0.01).contains(x));
    cuts.extend([lo.x, hi.x]);
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    let mut pieces = vec![];
    for x in cuts.windows(2) {
        let (a, b) = (x[0], x[1]);
        let mut taken: Vec<[[f32; 2]; 2]> = holes
            .iter()
            .filter(|h| span_at(h, (a + b) / 2.0).is_some_and(|[p, q]| q - p > 0.01))
            .filter_map(|h| Some([span_at(h, a)?, span_at(h, b)?]))
            .collect();
        taken.sort_by(|p, q| (p[0][0] + p[1][0]).total_cmp(&(q[0][0] + q[1][0])));
        taken.push([[hi.y; 2]; 2]);
        let mut from = [lo.y; 2];
        for [p, q] in taken {
            let to = [p[0].min(hi.y).max(from[0]), q[0].min(hi.y).max(from[1])];
            if to[0] - from[0] + to[1] - from[1] > 0.02 {
                let mut piece = vec![
                    Vec2::new(a, from[0]),
                    Vec2::new(b, from[1]),
                    Vec2::new(b, to[1]),
                    Vec2::new(a, to[0]),
                ];
                piece.dedup_by(|p, q| p.distance(*q) < 1e-3);
                pieces.push(piece);
            }
            from = [from[0].max(p[1]), from[1].max(q[1])];
        }
    }
    pieces
}

/// A flat ceiling over the rectangle from `lo` to `hi`, open under each of `holes`: its
/// underside at `y[0]` and rims in `under`, its top at `y[1]` in `over`, and solid to the fly.
/// Its outer edges are left for the walls it meets.
pub(super) fn pierced_ceiling(
    m: &mut Model,
    [under, over]: [[u8; 3]; 2],
    [lo, hi]: [Vec2; 2],
    y: [f32; 2],
    holes: &[Vec<Vec2>],
) {
    let at = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
    for piece in pierced(lo, hi, holes) {
        let bottom: Vec<Vec3> = piece.iter().map(|&p| at(p, y[0])).collect();
        let top: Vec<Vec3> = piece.iter().map(|&p| at(p, y[1])).collect();
        face(m.part(under), &bottom, Vec3::NEG_Y);
        face(m.part(over), &top, Vec3::Y);
        let wide = piece.iter().map(|p| p.x).fold(f32::MIN, f32::max)
            - piece.iter().map(|p| p.x).fold(f32::MAX, f32::min);
        if wide > 0.8 {
            prism_colliders_in_rows(m, &piece, y[0], y[1], 1);
        }
    }
    let open = |p: Vec2| {
        holes
            .iter()
            .any(|h| span_at(h, p.x).is_some_and(|[lo, hi]| (lo..hi).contains(&p.y)))
    };
    for hole in holes {
        let mid = hole.iter().sum::<Vec2>() / hole.len() as f32;
        for (i, &a) in hole.iter().enumerate() {
            let b = hole[(i + 1) % hole.len()];
            let inward = mid - (a + b) / 2.0;
            // No rim where the next hole or the ceiling's own edge carries on.
            let beyond = (a + b) / 2.0 - inward.normalize_or_zero() * 0.1;
            if beyond.cmpge(lo).all() && beyond.cmple(hi).all() && !open(beyond) {
                face(
                    m.part(under),
                    &[at(a, y[0]), at(b, y[0]), at(b, y[1]), at(a, y[1])],
                    Vec3::new(inward.x, 0.0, inward.y),
                );
            }
        }
    }
}

/// The first way up from `from`, 24° or more above level, that meets no face of `m` turned
/// towards it, which would show the sky: faces turned away aren't drawn.
#[cfg(test)]
pub(super) fn open_sky(m: &Model, from: Vec3) -> Option<Vec3> {
    const RAYS: usize = 700;
    let tris: Vec<[Vec3; 3]> = m.triangles().collect();
    let shut = |way: Vec3| {
        tris.iter().any(|[a, b, c]| {
            let (e, f) = (*b - *a, *c - *a);
            let p = way.cross(f);
            let det = e.dot(p);
            let t = from - *a;
            let q = t.cross(e);
            let (u, v) = (t.dot(p), way.dot(q));
            det > 1e-9 && u >= 0.0 && v >= 0.0 && u + v <= det && f.dot(q) > 0.0
        })
    };
    // Evenly over the sky.
    (0..RAYS)
        .map(|k| {
            let up = 0.4 + 0.6 * (k as f32 + 0.5) / RAYS as f32;
            let level = Vec2::from_angle(k as f32 * 2.399_96) * (1.0 - up * up).sqrt();
            Vec3::new(level.x, up, level.y)
        })
        .find(|&way| !shut(way))
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use timefly_core::landmarks::table::shipped;

    use super::*;
    use crate::Seat;
    use crate::models::{self, Lod};

    #[test]
    fn looking_up_in_the_blue_mosque_and_st_peters_never_shows_the_sky() {
        for (id, places) in [
            (
                "sultan-ahmed-mosque",
                [(34.0, 0.3), (20.0, 14.0), (48.0, -14.5), (50.0, 0.4)],
            ),
            (
                "st-peters-basilica",
                [(-163.0, 9.0), (-162.6, -48.0), (-208.0, 0.3), (-90.0, 0.4)],
            ),
        ] {
            let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
            let last = &e.stages.last().unwrap().params;
            let m = models::build(last, &Seat::default(), Lod::Full).unwrap();
            for (x, z) in places {
                let way = open_sky(&m, Vec3::new(x, 5.0, z));
                assert!(
                    way.is_none(),
                    "{id}: open sky from ({x}, {z}) towards {way:?}"
                );
            }
        }
    }

    fn area(p: &[Vec2]) -> f32 {
        (0..p.len())
            .map(|i| p[i].perp_dot(p[(i + 1) % p.len()]))
            .sum::<f32>()
            .abs()
            / 2.0
    }

    #[test]
    fn a_pierced_ceiling_covers_all_but_its_holes() {
        let holes = [
            arc(Vec2::new(-4.0, -3.0), 2.0, 0.3, TAU, 10),
            arc(Vec2::new(5.0, 0.0), 4.0, -PI / 2.0, PI, 12),
            arc(Vec2::new(-4.0, 3.5), 1.5, 0.0, TAU, 8),
        ];
        let pieces = pierced(Vec2::new(-10.0, -6.0), Vec2::new(10.0, 6.0), &holes);
        let covered: f32 = pieces.iter().map(|p| area(p)).sum();
        let open: f32 = holes.iter().map(|p| area(p)).sum();
        assert!((covered + open - 240.0).abs() < 0.2, "{covered} + {open}");
    }

    #[test]
    fn a_hole_over_the_edge_opens_only_what_lies_within() {
        let hole = arc(Vec2::new(10.0, 0.0), 3.0, 0.0, TAU, 24);
        let pieces = pierced(
            Vec2::new(-10.0, -6.0),
            Vec2::new(10.0, 6.0),
            std::slice::from_ref(&hole),
        );
        let covered: f32 = pieces.iter().map(|p| area(p)).sum();
        assert!(
            (covered + area(&hole) / 2.0 - 240.0).abs() < 0.2,
            "{covered}"
        );
    }

    #[test]
    fn a_shell_segment_is_closed_at_both_ends() {
        let mut m = Model::default();
        let (grey, bearings) = ([90; 3], [0.4_f32, 0.9]);
        let [foot, head] = [0.0, 5.0].map(|y| (2.0, 3.0, y));
        crate::parts::shell_seg(
            &mut m,
            Vec2::ZERO,
            bearings,
            foot,
            head,
            grey,
            grey,
            grey,
            true,
            true,
            true,
            true,
        );
        for bearing in bearings {
            let end: f32 = m
                .triangles()
                .filter(|t| t.iter().all(|p| (p.z.atan2(p.x) - bearing).abs() < 1e-3))
                .map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0)
                .sum();
            assert!((end - 5.0).abs() < 1e-3, "end at {bearing}: {end} m²");
        }
    }
}
