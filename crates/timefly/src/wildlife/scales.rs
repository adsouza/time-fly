//! The skin of the crocodiles and the alligators: where each part of the body lies on its texture
//! ([`timefly_texgen::scales`]), so that rows of scutes run down the back, small scales over the
//! flanks, the head and the legs, and plates across the belly.

use super::aquatic::section_at;
use bevy::prelude::*;
use std::f32::consts::PI;
use timefly_landmarks::geometry::Builder;
use timefly_texgen::scales::{FLANK, LONG_FOR_GIRTH, ROWS, SCUTE};

/// The body ahead of here (m from its centre) is the head, which has no scutes.
const HEAD_FROM_M: f32 = 0.64;
/// The keels down the back end behind here, and the eyes begin.
const KEELS_TO_M: f32 = 0.55;
/// Textures to the metre on what isn't wrapped round the body: the legs, the eyes and
/// the nostrils, and the keels down the back, each of which is part of one scute.
const LEG_PER_M: f32 = 1.6;
const LUMP_PER_M: f32 = 2.2;
const KEEL_PER_M: f32 = 0.4;
/// The tip of the tail keeps the scales of a tail this thick (half its girth, m).
const LEAST_HALF_GIRTH_M: f32 = 0.08;

/// How far the texture runs to the metre along the body at `x`, so that its scales keep their
/// shape as the body narrows.
fn per_m([x, _, h, w]: [f32; 4]) -> f32 {
    let half_girth = PI * ((h * h + w * w) / 2.).sqrt();
    let round = if x > HEAD_FROM_M { 1. - FLANK[0] } else { 1. };
    round / (LONG_FOR_GIRTH * half_girth.max(LEAST_HALF_GIRTH_M))
}

/// Where along the texture the body is at `x`.
fn along(sections: &[[f32; 4]], x: f32) -> f32 {
    const STEPS: usize = 48;
    let from = sections[0][0];
    let step = (x - from) / STEPS as f32;
    (0..STEPS)
        .map(|i| per_m(section_at(sections, from + (i as f32 + 0.5) * step)) * step)
        .sum()
}

/// Where the corners of a crocodilian's body or tail `b` lie on its skin, three a triangle. Its
/// hull is a profile of `sections`; what stands out of that is laid flat.
pub(super) fn body(b: &Builder, sections: &[[f32; 4]]) -> Vec<Vec2> {
    b.faces()
        .flat_map(|face| {
            let round = face.map(|p| {
                let [_, y, h, w] = section_at(sections, p.x);
                Vec2::new((p.y - y) / h, p.z.abs() / w)
            });
            let hull = round.iter().all(|r| (r.length() - 1.).abs() < 0.02);
            let cap = normal(face).x.abs() > 0.95;
            let at = middle(face);
            let head = at.x > HEAD_FROM_M;
            if !hull && at.x < KEELS_TO_M {
                let plate = Vec2::new(0.5 / ROWS as f32, 1.5 * SCUTE);
                return face.map(|p| {
                    let d = p - at;
                    plate + KEEL_PER_M * Vec2::new(d.x, d.y + d.z)
                });
            }
            if !hull || cap {
                let [_, y, ..] = section_at(sections, at.x);
                let folded = face.map(|p| p.with_z(p.z.abs()));
                return flat(folded, Vec2::new(y + 0.08, 0.08), LUMP_PER_M);
            }
            [0, 1, 2].map(|k| {
                let turn = round[k].to_angle() / PI;
                let v = if head { FLANK[0].lerp(1., turn) } else { turn };
                Vec2::new(along(sections, face[k].x), v)
            })
        })
        .collect()
}

/// Where the corners of a leg `b`, which reaches out along `z`, lie on the skin.
pub(super) fn leg(b: &Builder) -> Vec<Vec2> {
    b.faces()
        .flat_map(|face| {
            let turned = face.map(|p| Vec3::new(p.z, p.y, p.x));
            flat(turned, Vec2::new(-0.06, 0.), LEG_PER_M)
        })
        .collect()
}

fn middle(face: [Vec3; 3]) -> Vec3 {
    (face[0] + face[1] + face[2]) / 3.
}

fn normal([a, b, c]: [Vec3; 3]) -> Vec3 {
    (b - a).cross(c - a).normalize_or_zero()
}

/// A face laid flat on the small scales, by the way it looks. `at` is the height and the distance
/// from the middle that lie halfway across their band.
fn flat(face: [Vec3; 3], at: Vec2, per_m: f32) -> [Vec2; 3] {
    let n = normal(face).abs();
    let across = (FLANK[0] + FLANK[1]) / 2.;
    face.map(|p| {
        let (up, out) = (p.y - at.x, p.z - at.y);
        let [u, v] = if n.y >= n.x.max(n.z) {
            [p.x, out]
        } else if n.z >= n.x {
            [p.x, up]
        } else {
            [p.z, up]
        };
        Vec2::new(u * per_m, across + v * per_m)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wildlife::aquatic::{self, body_parts, sections};
    use timefly_core::maritime::wildlife::Animal;

    /// Every triangle of a piece with its corners on the skin.
    fn laid(b: &Builder, uv: &[Vec2]) -> Vec<([Vec3; 3], [Vec2; 3])> {
        let (uv, rest) = uv.as_chunks();
        assert!(rest.is_empty());
        let faces: Vec<_> = b.faces().zip(uv.iter().copied()).collect();
        assert_eq!(faces.len(), b.faces().count());
        faces
    }

    /// The scutes lie on the back, the plates under the belly and no scutes on the head.
    #[test]
    fn each_part_has_its_own_scales() {
        for animal in [Animal::Crocodile, Animal::Alligator] {
            let hull = sections(animal);
            for piece in body_parts(animal) {
                for (face, uv) in laid(&piece, &body(&piece, &hull)) {
                    let (n, at) = (normal(face), middle(face));
                    let v = (uv[0].y + uv[1].y + uv[2].y) / 3.;
                    assert!(uv.iter().all(|c| (-1e-4..=1.0001).contains(&c.y)), "{uv:?}");
                    let sunk = section_at(&hull, at.x)[1];
                    if n.x.abs() < 0.9 && n.y.abs() > 0.95 && at.y < sunk {
                        assert!(v > FLANK[1], "{animal:?} {at}: {v}");
                    }
                    if at.x > HEAD_FROM_M && n.x.abs() < 0.9 {
                        assert!(uv.iter().all(|c| c.y > FLANK[0] - 0.02), "{at}: {uv:?}");
                    }
                }
            }
        }
    }

    /// The skin meets itself along the body: neighbours give a corner they share one place.
    #[test]
    fn the_skin_has_no_tears_on_the_trunk() {
        let hull = sections(Animal::Crocodile);
        let [front, _] = body_parts(Animal::Crocodile);
        let mut seen: Vec<(Vec3, Vec2)> = Vec::new();
        for (face, uv) in laid(&front, &body(&front, &hull)) {
            let on_hull = |p: Vec3| {
                let [_, y, h, w] = section_at(&hull, p.x);
                (Vec2::new((p.y - y) / h, p.z / w).length() - 1.).abs() < 1e-3
            };
            let trunk = middle(face).x < HEAD_FROM_M && normal(face).x.abs() < 0.9;
            if !trunk || !face.iter().all(|p| on_hull(*p)) {
                continue;
            }
            for (p, c) in face.into_iter().zip(uv) {
                match seen.iter().find(|(q, _)| q.distance(p) < 1e-4) {
                    Some((_, d)) => assert!(c.distance(*d) < 1e-3, "{p}: {c} {d}"),
                    None => seen.push((p, c)),
                }
            }
        }
        assert!(seen.len() > 40, "{}", seen.len());
    }

    /// Scales are of a like size all over: none is stretched thin or drawn large.
    #[test]
    fn scales_are_a_few_centimetres_across() {
        let hull = sections(Animal::Crocodile);
        let mut pieces: Vec<_> = body_parts(Animal::Crocodile)
            .map(|p| laid(&p, &body(&p, &hull)))
            .into();
        let limb = aquatic::leg(0);
        pieces.push(laid(&limb, &leg(&limb)));
        let area = |[a, b, c]: [Vec3; 3]| (b - a).cross(c - a).length();
        for (face, uv) in pieces.into_iter().flatten() {
            let skin = (uv[1] - uv[0]).perp_dot(uv[2] - uv[0]).abs();
            // But for the keels, each of which is part of one scute.
            if area(face) < 6e-3 {
                continue;
            }
            // A row of scutes is an eighth of the texture.
            let row_m = (area(face) / skin).sqrt() / 8.;
            assert!((0.01..0.12).contains(&row_m), "{face:?}: {row_m}");
        }
    }
}
