//! A landscaped park on its pad (Central Park): lakes and reservoirs as water, lawns mown a
//! shade lighter, and woods and tree rows as clumps of crowns, on the lawn the terrain paints.
//!
//! Params (model space, as every landmark's: `+x` along the footprint's length, `+z` across):
//!
//! - `waters`: `[x, z, length, width, turn_deg, square]`: an oval of water (`square` 0) or a
//!   rectangle with rounded corners (`square` 1, a masonry reservoir), its length along `x`
//!   turned by `turn_deg`.
//! - `water_outlines`: `{name, ring, rim}`: a water's surveyed shore, `ring` its `[x, z]`
//!   points (anticlockwise from `+x` towards `+z`), `rim` a masonry edge (a reservoir).
//! - `lawns`: `[x, z, length, width]`: an oval meadow, mown lighter.
//! - `lawn_outlines`: `{name, ring}`: a meadow's surveyed edge, as `water_outlines`.
//! - `woods`: `[x, z, length, width, trees]`: an oval wood of `trees` crowns.
//! - `scatter`: trees spread over the rest of the park, off the water and the meadows.
//! - `edge_trees_m`: the spacing (m) of the trees along the park's walls, inside its edge
//!   (`half_m` `[length / 2, width / 2]` gives the edge).
//! - `seed`: the trees' scatter.
//!
//! The water is drawn just over the pad, so it never shows through the lawn; the crowns stand
//! on short trunks. Far off only the water and the woods' crowns remain.

use crate::prelude::*;
use timefly_core::landmarks::params::modern::{Outline, Park};

use super::models::{Lod, Model, jitter};
use super::parts::prism;
use crate::geometry::Builder;

/// Lake and reservoir water, dark and a little green.
const WATER: [u8; 3] = [46, 70, 84];
/// A reservoir's masonry rim.
const RIM: [u8; 3] = [150, 144, 132];
/// A mown meadow colour (kept for regression tests ensuring meadows stay off the mesh).
#[cfg(test)]
const MEADOW: [u8; 3] = [104, 150, 70];
/// Tree crowns, jittered tree by tree.
const CROWN: [u8; 3] = [58, 92, 46];
/// Trunks.
const TRUNK: [u8; 3] = [72, 58, 46];
/// How high (m) the water lies over the pad, and how far (m) its sides, the rims and the
/// trunks reach down under it. `grade_pad` zeroes terrain detail relief on the pad, so water sits
/// just above [`GROUND_TOP_M`] without floating into a raised mesa.
const WATER_Y: f32 = super::models::GROUND_TOP_M + 0.10;
const SINK_M: f32 = 2.0;
/// A reservoir's rim: its height (m) over the water and its width.
const RIM_M: [f32; 2] = [0.5, 2.5];
/// The sides of an oval.
const OVAL_SIDES: usize = 24;
/// A crown's radius (m) and the share it varies by, its trunk's height (m), and how far (m) a
/// tree keeps off the water.
const CROWN_M: f32 = 6.0;
const CROWN_VARY: f32 = 0.35;
const TRUNK_M: f32 = 3.0;
const WATER_CLEAR_M: f32 = 8.0;

/// A rectangle-ish oval's outline: the superellipse of exponent `power` (2 an ellipse).
fn outline(centre: Vec2, half: Vec2, turn: f32, power: f32) -> Vec<Vec2> {
    let (s, c) = turn.sin_cos();
    (0..OVAL_SIDES)
        .map(|k| {
            let a = std::f32::consts::TAU * k as f32 / OVAL_SIDES as f32;
            let (sa, ca) = a.sin_cos();
            let e = 2.0 / power;
            let p = Vec2::new(
                half.x * ca.signum() * ca.abs().powf(e),
                half.y * sa.signum() * sa.abs().powf(e),
            );
            centre + Vec2::new(p.x * c - p.y * s, p.x * s + p.y * c)
        })
        .collect()
}

/// A flat polygon (convex, a fan from its first corner) at height `y`, facing up.
fn flat(b: &mut Builder, ring: &[Vec2], y: f32) {
    let points: Vec<Vec3> = ring.iter().map(|p| Vec3::new(p.x, y, p.y)).collect();
    // The outline turns from +x towards +z, clockwise seen from above, so the fan is wound the
    // other way to face up.
    let tris: Vec<[usize; 3]> = (1..points.len() - 1).map(|k| [0, k + 1, k]).collect();
    b.add(&points, &tris);
}

/// A wall round `ring` from `y0` to `y1`, facing out.
fn band(b: &mut Builder, ring: &[Vec2], y0: f32, y1: f32) {
    let n = ring.len();
    for k in 0..n {
        let (p, q) = (ring[k], ring[(k + 1) % n]);
        b.add(
            &[
                Vec3::new(p.x, y0, p.y),
                Vec3::new(q.x, y0, q.y),
                Vec3::new(q.x, y1, q.y),
                Vec3::new(p.x, y1, p.y),
            ],
            &[[0, 2, 1], [0, 3, 2]],
        );
    }
}

/// A tree's crown: an octahedron of radius `r` at `c`, flattened a little.
fn crown(b: &mut Builder, c: Vec3, r: f32) {
    let h = 0.8 * r;
    let p = [
        c + Vec3::new(r, 0.0, 0.0),
        c + Vec3::new(0.0, 0.0, r),
        c + Vec3::new(-r, 0.0, 0.0),
        c + Vec3::new(0.0, 0.0, -r),
        c + Vec3::new(0.0, h, 0.0),
        c + Vec3::new(0.0, -h, 0.0),
    ];
    b.add(
        &p,
        &[
            [0, 4, 1],
            [1, 4, 2],
            [2, 4, 3],
            [3, 4, 0],
            [0, 1, 5],
            [1, 2, 5],
            [2, 3, 5],
            [3, 0, 5],
        ],
    );
}

/// A hash of `k` under `seed` in [0, 1).
fn unit(seed: u32, k: u32) -> f32 {
    let mut h = seed ^ k.wrapping_mul(0x9E37_79B9);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^= h >> 16;
    (h >> 8) as f32 / 16_777_216.0
}

/// The outlines of at least three points: each one's ring and whether it has a rim.
fn outlines(outlines: &[Outline]) -> Vec<(Vec<Vec2>, bool)> {
    outlines
        .iter()
        .filter(|o| o.ring.len() >= 3)
        .map(|o| (o.ring.iter().copied().map(Vec2::from).collect(), o.rim))
        .collect()
}

/// Whether `p` lies inside `ring`.
fn within(ring: &[Vec2], p: Vec2) -> bool {
    let n = ring.len();
    let mut inside = false;
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + n - 1) % n]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
            inside = !inside;
        }
    }
    inside
}

/// How far `p` lies from `ring`'s edge.
fn edge_distance(ring: &[Vec2], p: Vec2) -> f32 {
    let n = ring.len();
    (0..n)
        .map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            let e = b - a;
            let t = ((p - a).dot(e) / e.length_squared().max(1e-6)).clamp(0.0, 1.0);
            p.distance(a + e * t)
        })
        .fold(f32::INFINITY, f32::min)
}

/// `ring` (anticlockwise from `+x` towards `+z`) moved out by `d` at every corner.
fn grown(ring: &[Vec2], d: f32) -> Vec<Vec2> {
    let n = ring.len();
    let out = |e: Vec2| Vec2::new(e.y, -e.x).normalize_or_zero();
    (0..n)
        .map(|i| {
            let (a, p, b) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
            let m = (out(p - a) + out(b - p)).normalize_or_zero();
            // A mitre, held to twice the width at a sharp corner.
            let cos = m.dot(out(b - p)).max(0.5);
            p + m * d / cos
        })
        .collect()
}

/// A masonry rim round the water `ring`, `outer` its outside edge (as many points).
fn rim(b: &mut Builder, ring: &[Vec2], outer: &[Vec2]) {
    let top = WATER_Y + RIM_M[0];
    band(b, outer, -SINK_M, top);
    // The rim's top, a ring of quads between the water's edge and the outer wall.
    let n = ring.len();
    for k in 0..n {
        let j = (k + 1) % n;
        let p = [ring[k], ring[j], outer[j], outer[k]].map(|p| Vec3::new(p.x, top, p.y));
        b.add(&p, &[[0, 1, 2], [0, 2, 3]]);
    }
    // Extend the inner wall below the pad so it can never appear detached if viewed from below.
    band(b, ring, top, -SINK_M);
}

/// A deterministic tree placement in park model space (`local_xz` in metres).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ParkTree {
    pub local_xz: Vec2,
    pub crown_r_m: f32,
    pub seed: u32,
}

/// All full-detail tree placements for `params`, keeping clear of water and park edges.
pub fn tree_placements(params: &Park) -> Vec<ParkTree> {
    let half = Vec2::from(params.half_m);
    let shores = outlines(&params.water_outlines);
    let meadows = outlines(&params.lawn_outlines);
    let wet: Vec<(Vec2, Vec2, f32)> = params
        .waters
        .iter()
        .map(|&[x, z, l, w, turn, _]| {
            (
                Vec2::new(x, z),
                Vec2::new(l, w) / 2.0 + WATER_CLEAR_M,
                turn.to_radians(),
            )
        })
        .collect();
    tree_spots(params, &meadows, Lod::Full)
        .into_iter()
        .enumerate()
        .filter_map(|(k, p)| {
            let k = k as u32;
            let r = CROWN_M * (1.0 + CROWN_VARY * (2.0 * unit(params.seed ^ 0x51ed, k) - 1.0));
            (dry(p, &wet, &shores) && p.x.abs() <= half.x - r && p.y.abs() <= half.y - r).then_some(
                ParkTree {
                    local_xz: p,
                    crown_r_m: r,
                    // Mix index bits into the upper seed bits so `ScatterInstance::shape`
                    // (which shifts right by 12) spreads trees across all variants.
                    seed: (params.seed ^ k).wrapping_mul(0x9E37_79B9),
                },
            )
        })
        .collect()
}

/// The park (module docs).
pub fn park(params: &Park, lod: Lod) -> Option<Model> {
    let half = Vec2::from(params.half_m);
    let mut m = Model::default();
    let wet = ponds(&mut m, &params.waters, lod);
    let shores = outlines(&params.water_outlines);
    for (ring, rimmed) in &shores {
        prism(m.part(WATER), ring, -SINK_M, WATER_Y, false);
        if *rimmed && lod != Lod::Far {
            rim(m.part(RIM), ring, &grown(ring, RIM_M[1]));
        }
    }
    let meadows = outlines(&params.lawn_outlines);
    // Keep meadows/lawns as tree-free clearings on the textured terrain underneath rather
    // than covering them with raised untextured solid green prisms.
    // At Lod::Full the shell spawns real BroadleafTree scatter pools from `tree_placements`.
    if lod != Lod::Full {
        let spots = tree_spots(params, &meadows, lod);
        for (k, p) in spots.into_iter().enumerate() {
            let k = k as u32;
            let r = CROWN_M * (1.0 + CROWN_VARY * (2.0 * unit(params.seed ^ 0x51ed, k) - 1.0));
            if !dry(p, &wet, &shores) || p.x.abs() > half.x - r || p.y.abs() > half.y - r {
                continue;
            }
            tree(&mut m, p, r, params.seed ^ k, lod);
        }
    }
    // The fly bounces off the woods' canopy, as a box over each wood.
    for &[x, z, l, w, _] in params.woods.iter() {
        let top = TRUNK_M + 1.6 * CROWN_M * (1.0 + CROWN_VARY);
        m.collide(Vec3::new(x, top / 2.0, z), Vec3::new(l, top, w));
    }
    Some(m)
}

/// The ponds (`[x, z, length, width, turn°, square]`), rimmed where square, and the ellipses
/// round them the trees keep out of (centre, half size, turn).
fn ponds(m: &mut Model, waters: &[[f32; 6]], lod: Lod) -> Vec<(Vec2, Vec2, f32)> {
    let mut wet = Vec::new();
    for &[x, z, l, w, turn, square] in waters.iter() {
        let (centre, h, turn) = (Vec2::new(x, z), Vec2::new(l, w) / 2.0, turn.to_radians());
        let power = if square > 0.5 { 8.0 } else { 2.0 };
        let ring = outline(centre, h, turn, power);
        flat(m.part(WATER), &ring, WATER_Y);
        band(m.part(WATER), &ring, -SINK_M, WATER_Y);
        if square > 0.5 && lod != Lod::Far {
            let outer = outline(centre, h + RIM_M[1], turn, power);
            rim(m.part(RIM), &ring, &outer);
        }
        wet.push((centre, h + WATER_CLEAR_M, turn));
    }
    wet
}

/// Whether `p` keeps clear of every pond and shore.
fn dry(p: Vec2, wet: &[(Vec2, Vec2, f32)], shores: &[(Vec<Vec2>, bool)]) -> bool {
    wet.iter().all(|&(c, h, turn)| {
        let (s, co) = turn.sin_cos();
        let d = p - c;
        let q = Vec2::new(d.x * co + d.y * s, -d.x * s + d.y * co) / h;
        q.length_squared() > 1.0
    }) && shores
        .iter()
        .all(|(ring, _)| !within(ring, p) && edge_distance(ring, p) > WATER_CLEAR_M)
}

/// Where trees may stand: the woods everywhere, and nearer than the far tier the trees
/// scattered over open ground and the rows along the walls. Farther tiers keep fewer.
fn tree_spots(params: &Park, meadows: &[(Vec<Vec2>, bool)], lod: Lod) -> Vec<Vec2> {
    let half = Vec2::from(params.half_m);
    let seed = params.seed;
    let keep = match lod {
        Lod::Full => 1,
        Lod::Mid => 2,
        Lod::Far => 4,
    };
    let mut spots: Vec<Vec2> = Vec::new();
    for (i, &[x, z, l, w, n]) in params.woods.iter().enumerate() {
        for k in (0..n as u32).step_by(keep) {
            let key = (i as u32) << 16 | k;
            let r = unit(seed, 2 * key).sqrt();
            let a = std::f32::consts::TAU * unit(seed, 2 * key + 1);
            spots.push(Vec2::new(
                x + 0.5 * l * r * a.cos(),
                z + 0.5 * w * r * a.sin(),
            ));
        }
    }
    if lod == Lod::Far {
        return spots;
    }
    let open = |p: Vec2| {
        params.lawns.iter().all(|&[x, z, l, w]| {
            let q = (p - Vec2::new(x, z)) / (Vec2::new(l, w) / 2.0);
            q.length_squared() > 1.0
        }) && meadows.iter().all(|(ring, _)| !within(ring, p))
    };
    for k in (0..params.scatter).step_by(keep) {
        let key = 0x00ff_0000 | k;
        let p = Vec2::new(
            (2.0 * unit(seed, 2 * key) - 1.0) * half.x,
            (2.0 * unit(seed, 2 * key + 1) - 1.0) * half.y,
        );
        if open(p) {
            spots.push(p);
        }
    }
    if let Some(step) = params.edge_trees_m {
        edge_rows(&mut spots, half, step);
    }
    spots
}

/// Rows of trees `step` apart just inside the park's walls.
fn edge_rows(spots: &mut Vec<Vec2>, half: Vec2, step: f32) {
    let inset = CROWN_M + 2.0;
    let along = (2.0 * (half.x - inset) / step).floor() as i32;
    for k in 0..=along {
        let x = -half.x + inset + k as f32 * step;
        for z in [-half.y + inset, half.y - inset] {
            spots.push(Vec2::new(x, z));
        }
    }
    let across = (2.0 * (half.y - inset) / step).floor() as i32;
    for k in 1..across {
        let z = -half.y + inset + k as f32 * step;
        for x in [-half.x + inset, half.x - inset] {
            spots.push(Vec2::new(x, z));
        }
    }
}

/// A tree at `p` with crown radius `r` (`seed` shades it), its trunk at full detail.
fn tree(m: &mut Model, p: Vec2, r: f32, seed: u32, lod: Lod) {
    let colour = jitter(CROWN, seed, 10);
    crown(m.part(colour), Vec3::new(p.x, TRUNK_M + 0.8 * r, p.y), r);
    if lod == Lod::Full {
        let top = TRUNK_M + 0.3 * r;
        m.part(TRUNK).cuboid(
            Vec3::new(p.x, (top - SINK_M) / 2.0, p.y),
            Vec3::new(0.6, top + SINK_M, 0.6),
            Quat::IDENTITY,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use serde_json::{Map, Value};

    fn typed(params: Map<String, Value>) -> Park {
        serde_json::from_value(Value::Object(params)).unwrap()
    }

    fn params() -> Map<String, Value> {
        serde_json::json!({
            "half_m": [2050.0, 415.0],
            "seed": 7,
            "edge_trees_m": 14.0,
            "waters": [[400.0, -30.0, 880.0, 600.0, 0.0, 0.0], [-100.0, 0.0, 280.0, 160.0, 0.0, 1.0]],
            "lawns": [[-600.0, 0.0, 300.0, 200.0]],
            "woods": [[1600.0, 0.0, 500.0, 600.0, 200.0]],
            "scatter": 300
        })
        .as_object()
        .unwrap()
        .clone()
    }

    #[test]
    fn the_park_draws_water_lawns_and_trees_inside_its_edge() {
        let p = typed(params());
        let m = park(&p, Lod::Full).unwrap();
        let tris: Vec<_> = m.triangles().collect();
        assert!(!tris.is_empty());
        for t in &tris {
            for pt in t {
                assert!(pt.x.abs() <= 2050.0 && pt.z.abs() <= 415.0, "{pt:?}");
                assert!(pt.y >= -SINK_M && pt.y < 20.0, "{pt:?}");
            }
        }
        let colours: Vec<[u8; 3]> = m.meshes().into_iter().map(|(c, _)| c).collect();
        for c in [WATER, RIM] {
            assert!(colours.contains(&c), "{c:?}");
        }
        assert!(
            !colours.contains(&MEADOW),
            "meadows should let textured terrain show"
        );
        // At Lod::Full the shell spawns real broadleaf trees, not octahedra.
        assert!(!colours.contains(&TRUNK));
        // The reservoir sits low over the graded pad and its rim reaches below ground.
        const { assert!(WATER_Y <= 0.7) };
        let rim_min_y = m
            .meshes()
            .into_iter()
            .find(|(c, _)| *c == RIM)
            .unwrap()
            .1
            .attribute(bevy_mesh::Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
            .iter()
            .map(|pt| pt[1])
            .fold(f32::INFINITY, f32::min);
        assert!(rim_min_y <= -SINK_M + 1e-4, "rim_min_y={rim_min_y}");
        // The water faces up.
        let up = tris.iter().filter(|t| {
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            n.y > 0.0 && (t[0].y - WATER_Y).abs() < 1e-4
        });
        assert!(up.count() > 0);
        // Full-detail tree placements stay dry and inside the park.
        let trees = tree_placements(&p);
        assert!(!trees.is_empty());
        for t in &trees {
            assert!(
                t.local_xz.x.abs() <= 2050.0 - t.crown_r_m
                    && t.local_xz.y.abs() <= 415.0 - t.crown_r_m
            );
            assert!(
                Vec2::new(
                    (t.local_xz.x - 400.0) / 440.0,
                    (t.local_xz.y + 30.0) / 300.0
                )
                .length()
                    >= 1.0
            );
        }
        // At Mid LOD the far-off park model keeps its simplified crowns.
        let mid = park(&p, Lod::Mid).unwrap();
        let mid_tris: Vec<_> = mid.triangles().collect();
        let crowns_in_lake = mid_tris.iter().filter(|t| {
            t[0].y > TRUNK_M
                && Vec2::new((t[0].x - 400.0) / 440.0, (t[0].z + 30.0) / 300.0).length() < 0.9
        });
        assert_eq!(crowns_in_lake.count(), 0);
    }

    #[test]
    fn surveyed_shores_and_meadows_keep_the_trees_off() {
        // An L-shaped lake (its inner corner concave) with a rim, and a square meadow.
        let lake = [
            [-600.0, -200.0],
            [0.0, -200.0],
            [0.0, 0.0],
            [-400.0, 0.0],
            [-400.0, 200.0],
            [-600.0, 200.0],
        ];
        let meadow = [
            [300.0, -150.0],
            [700.0, -150.0],
            [700.0, 150.0],
            [300.0, 150.0],
        ];
        let mut params = params();
        params.insert("waters".into(), serde_json::json!([]));
        params.insert("lawns".into(), serde_json::json!([]));
        params.insert("woods".into(), serde_json::json!([]));
        params.insert("scatter".into(), serde_json::json!(3000));
        params.insert(
            "water_outlines".into(),
            serde_json::json!([{ "name": "lake", "ring": lake, "rim": true }]),
        );
        params.insert(
            "lawn_outlines".into(),
            serde_json::json!([{ "name": "meadow", "ring": meadow }]),
        );
        let parsed = typed(params);
        let m = park(&parsed, Lod::Full).unwrap();
        let colours: Vec<[u8; 3]> = m.meshes().into_iter().map(|(c, _)| c).collect();
        for c in [WATER, RIM] {
            assert!(colours.contains(&c), "{c:?}");
        }
        assert!(
            !colours.contains(&MEADOW),
            "meadows should let textured terrain show"
        );
        let lake: Vec<Vec2> = lake.iter().map(|&[x, z]| Vec2::new(x, z)).collect();
        let meadow: Vec<Vec2> = meadow.iter().map(|&[x, z]| Vec2::new(x, z)).collect();
        let tris: Vec<_> = m.triangles().collect();
        // The water's surface covers the L and not its notch, facing up.
        let surface: f32 = tris
            .iter()
            .filter(|t| t.iter().all(|p| (p.y - WATER_Y).abs() < 1e-4))
            .map(|t| {
                let n = (t[1] - t[0]).cross(t[2] - t[0]);
                assert!(n.y > 0.0);
                n.length() / 2.0
            })
            .sum();
        assert!((surface - 160_000.0).abs() < 1.0, "{surface}");
        // No crown in the water, the notch keeps its trees, none on the meadow.
        let crowns: Vec<Vec2> = tree_placements(&parsed)
            .into_iter()
            .map(|t| t.local_xz)
            .collect();
        assert!(!crowns.iter().any(|&p| within(&lake, p)));
        assert!(
            !crowns
                .iter()
                .any(|&p| within(&meadow, p) && edge_distance(&meadow, p) > 10.0)
        );
        assert!(
            crowns
                .iter()
                .any(|&p| p.x > -380.0 && p.x < -20.0 && p.y > 20.0)
        );
    }

    #[test]
    fn far_off_only_water_and_some_woods_remain() {
        let mid = park(&typed(params()), Lod::Mid)
            .unwrap()
            .triangles()
            .count();
        let far = park(&typed(params()), Lod::Far).unwrap();
        let colours: Vec<[u8; 3]> = far.meshes().into_iter().map(|(c, _)| c).collect();
        assert!(colours.contains(&WATER));
        assert!(!colours.contains(&MEADOW) && !colours.contains(&TRUNK));
        assert!(far.triangles().count() * 4 < mid);
    }

    #[test]
    fn tree_placement_seeds_span_multiple_variants() {
        let trees = tree_placements(&typed(params()));
        assert!(!trees.is_empty());
        let variants: std::collections::HashSet<usize> = trees
            .iter()
            .map(|t| ((t.seed & 0xFF_FFFF) as usize >> 12) % 3)
            .collect();
        assert_eq!(
            variants.len(),
            3,
            "expected all 3 tree variants: {variants:?}"
        );
    }
}
