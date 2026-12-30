//! A landscaped park on its pad (Central Park): lakes and reservoirs as water, lawns mown a
//! shade lighter, and woods and tree rows as clumps of crowns, on the lawn the terrain paints.
//!
//! Params (model space, as every landmark's: `+x` along the footprint's length, `+z` across):
//!
//! - `waters`: `[x, z, length, width, turn_deg, square]`: an oval of water (`square` 0) or a
//!   rectangle with rounded corners (`square` 1, a masonry reservoir), its length along `x`
//!   turned by `turn_deg`.
//! - `water_outlines`: `{name, ring, rim}`: a water's surveyed shore, `ring` its `[x, z]`
//!   points (anticlockwise from `+x` towards `+z`), `rim` a masonry edge (a reservoir), `depth_m`
//!   how deep it is dug ([`timefly_core::landmarks::pools`]): real water that ripples, with rocks
//!   along its shore, or with `banks` of `earth` or a stone edge (`quay`), and `islands`, their
//!   shores as `ring`.
//! - `lawns`: `[x, z, length, width]`: an oval meadow, mown lighter.
//! - `lawn_outlines`: `{name, ring}`: a meadow's surveyed edge, as `water_outlines`.
//! - `trees`: the table of where each tree stands ([`timefly_core::landmarks::park_trees`]).
//! - `half_m`: `[length / 2, width / 2]`: the park's edge.
//! - `seed`: the trees' sizes and shapes.
//!
//! The water is drawn just over the pad, so it never shows through the lawn; the crowns stand
//! on short trunks. Far off only the water and the woods' crowns remain.

use crate::prelude::*;
use timefly_core::landmarks::params::modern::{Banks, Outline, Park};
use timefly_core::landmarks::park_trees::TreeMap;
use timefly_core::landmarks::pools::{
    BANK_TO_M, CROWN as BANK_CROWN, CROWN_M as BANK_M, QUAY_M, Rock, bank_m, dug, rocks,
};

use super::models::{Finish, Lod, Model, jitter};
use super::parts::{crown, prism, unit_of};
use crate::geometry::Builder;

/// Lake and reservoir water, dark and a little green.
const WATER: [u8; 3] = [46, 70, 84];
/// The deep water of a dug lake (`terrain.wesl`'s `POND_WATER`).
const DEEP_WATER: [u8; 3] = [69, 82, 82];
/// The rocks along its shore: the park's grey schist.
const ROCKS: [[u8; 3]; 3] = [[112, 110, 106], [94, 93, 91], [128, 124, 116]];
/// Trodden earth along a bank, and the grass of an island.
const EARTH: [u8; 3] = [124, 108, 80];
const GRASS: [u8; 3] = [102, 134, 80];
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
pub const WATER_Y: f32 = super::models::GROUND_TOP_M + 0.10;
const SINK_M: f32 = 2.0;
/// A reservoir's rim: its height (m) over the water and its width.
const RIM_M: [f32; 2] = [QUAY_M[0] as f32, QUAY_M[1] as f32];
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

/// The outlines of at least three points: each one's ring and whether it has a rim.
fn outlines(outlines: &[Outline]) -> Vec<(Vec<Vec2>, bool)> {
    outlines
        .iter()
        .filter(|o| o.ring.len() >= 3)
        .map(|o| (o.ring.iter().copied().map(Vec2::from).collect(), o.rim))
        .collect()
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
    /// How far the hills lift the ground it stands on over the level park, and how far a rock lifts
    /// its foot over that ground.
    pub hill_m: f32,
    pub lift_m: f32,
    pub crown_r_m: f32,
    pub seed: u32,
}

/// All full-detail tree placements for `params`.
pub fn tree_placements(params: &Park) -> Vec<ParkTree> {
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
    planted(params, &wet, 1).collect()
}

/// Every `keep`-th tree of the park's table. The table keeps off today's surveyed shores itself; a
/// water that is gone today, drawn with its shore or as an oval (`wet`, as [`ponds`] gives them), it
/// does not know.
fn planted(
    params: &Park,
    wet: &[(Vec2, Vec2, f32)],
    keep: usize,
) -> impl Iterator<Item = ParkTree> {
    let spots = params.trees.into_iter().flat_map(TreeMap::trees);
    spots
        .enumerate()
        .step_by(keep)
        .map(|(k, p)| (k as u32, Vec2::from(p)))
        .filter(|&(_, p)| dry(p, wet) && !params.water_outlines.iter().any(|o| o.wet(p.into())))
        .map(|(k, p)| ParkTree {
            local_xz: p,
            hill_m: params.trees.map_or(0.0, |map| map.hill_m(p.into())),
            lift_m: params.trees.map_or(0.0, |map| map.lift_m(p.into())),
            crown_r_m: CROWN_M
                * params.trees.map_or(1.0, |map| map.crown(p.into()))
                * (1.0 + CROWN_VARY * (2.0 * unit_of(params.seed ^ 0x51ed, k) - 1.0)),
            // Mix index bits into the upper seed bits so `ScatterInstance::shape`
            // (which shifts right by 12) spreads trees across all variants.
            seed: (params.seed ^ k).wrapping_mul(0x9E37_79B9),
        })
}

/// The park (module docs).
pub fn park(params: &Park, lod: Lod) -> Option<Model> {
    let mut m = Model::default();
    let wet = ponds(&mut m, &params.waters, lod);
    for (outline, _) in dug(params) {
        let ring: Vec<Vec2> = outline.ring.iter().copied().map(Vec2::from).collect();
        let finish = m.set_finish(Finish::Pond);
        // Its sides look out over the lawn: from under the water it does not show.
        prism(m.part(DEEP_WATER), &ring, -SINK_M, WATER_Y, false);
        m.set_finish(finish);
        for island in &outline.islands {
            lay_island(&mut m, island, lod);
        }
        if lod != Lod::Far {
            match outline.banks {
                Banks::Earth => {
                    let [crown, over] = BANK_CROWN.map(|m| m as f32);
                    bank(m.part(EARTH), &ring, &[-UNDER_M, crown], false);
                    let grown_over = [crown, over, BANK_TO_M as f32];
                    bank(m.part(GRASS), &ring, &grown_over, false);
                }
                Banks::Quay => rim(m.part(RIM), &ring, &grown(&ring, RIM_M[1])),
                Banks::Rocks => {}
            }
            for rock in rocks(outline) {
                lay_rock(&mut m, &rock, lod);
            }
        }
    }
    let painted: Vec<Outline> = params
        .water_outlines
        .iter()
        .filter(|o| o.depth_m.is_none())
        .cloned()
        .collect();
    for (ring, rimmed) in &outlines(&painted) {
        prism(m.part(WATER), ring, -SINK_M, WATER_Y, false);
        if *rimmed && lod != Lod::Far {
            rim(m.part(RIM), ring, &grown(ring, RIM_M[1]));
        }
    }
    if params.trees == Some(TreeMap::CentralPark) {
        super::park_rocks::lay(&mut m, lod);
    }
    // The meadows are clearings on the textured terrain, not raised solid green prisms.
    // At Lod::Full the shell spawns real BroadleafTree scatter pools from `tree_placements`;
    // farther off a few broader crowns stand for them all.
    if let Some((keep, broader)) = match lod {
        Lod::Full => None,
        Lod::Mid => Some((6, 1.6)),
        Lod::Far => Some((40, 2.4)),
    } {
        for t in planted(params, &wet, keep) {
            let foot = Vec3::new(t.local_xz.x, t.hill_m + t.lift_m, t.local_xz.y);
            tree(&mut m, foot, broader * t.crown_r_m, t.seed, lod);
        }
    }
    // No boxes but the rocks': the fly bounces off the trunks of the trees the shell plants, as
    // in any wood.
    Some(m)
}

/// How far (m) into the water a bank of earth is drawn.
const UNDER_M: f32 = 1.0;

/// A bank along the shore `ring`, through the points `out` metres from it onto the land: away from
/// the ring's middle, or toward it on an island.
fn bank(b: &mut Builder, ring: &[Vec2], out: &[f32], island: bool) {
    let side = if island { -1.0 } else { 1.0 };
    let lines: Vec<Vec<Vec3>> = out
        .iter()
        .map(|&d| {
            let y = WATER_Y + bank_m(f64::from(d), island) as f32;
            let line = grown(ring, side * d).into_iter();
            line.map(|p| Vec3::new(p.x, y, p.y)).collect()
        })
        .collect();
    let n = ring.len();
    for pair in lines.windows(2) {
        for k in 0..n {
            let j = (k + 1) % n;
            let quad = [pair[0][k], pair[0][j], pair[1][j], pair[1][k]];
            let tris = if island {
                [[0, 2, 1], [0, 3, 2]]
            } else {
                [[0, 1, 2], [0, 2, 3]]
            };
            b.add(&quad, &tris);
        }
    }
}

/// An island with its shore along `ring`: level, but for its bank.
fn lay_island(m: &mut Model, ring: &[[f32; 2]], lod: Lod) {
    let ring: Vec<Vec2> = ring.iter().copied().map(Vec2::from).collect();
    let crown = BANK_CROWN[0] as f32;
    let top = WATER_Y + BANK_M as f32;
    let inner = grown(&ring, -crown);
    prism(m.part(GRASS), &inner, WATER_Y - 0.1, top, false);
    if lod != Lod::Far {
        bank(m.part(EARTH), &ring, &[-UNDER_M, crown], true);
    }
}

/// The fly bounces off rocks at least this wide (m, their half-width).
const SOLID_ROCK_M: f32 = 0.6;

/// How high (m) in the park's model the flat top of `rock` is.
pub fn rock_top_y(rock: &Rock) -> f32 {
    WATER_Y + rock.top_m
}

/// A rock at the water's edge: broadest under the water, with a flat top over it.
fn lay_rock(m: &mut Model, rock: &Rock, lod: Lod) {
    let sides = if lod == Lod::Full { 9 } else { 5 };
    // Each ring's share of the half-width, and its height.
    let shoulder = WATER_Y + 0.45 * rock.top_m;
    let rings = [
        (0.7, WATER_Y - rock.foot_m),
        (1.2, WATER_Y - 0.45 * rock.foot_m),
        (1.0, shoulder),
        (0.8, rock_top_y(rock)),
    ];
    let rough =
        |ring: usize, k: usize| 1.0 + 0.16 * (unit_of(rock.seed ^ ring as u32, k as u32) - 0.5);
    let mut points = Vec::with_capacity(rings.len() * sides + 1);
    for (r, (share, y)) in rings.into_iter().enumerate() {
        for k in 0..sides {
            let turn =
                rock.yaw + std::f32::consts::TAU * (k as f32 + 0.3 * r as f32) / sides as f32;
            // The top stays as wide as whoever lies on it takes it to be.
            let out = share * rock.half_m * rough(r, k);
            let at = rock.at + out * Vec2::from_angle(turn);
            points.push(Vec3::new(at.x, y, at.y));
        }
    }
    let top = points.len();
    points.push(Vec3::new(rock.at.x, rock_top_y(rock), rock.at.y));
    let mut tris = Vec::new();
    for r in 0..rings.len() - 1 {
        for k in 0..sides {
            let j = (k + 1) % sides;
            let [a, b, c, d] = [
                r * sides + k,
                r * sides + j,
                (r + 1) * sides + j,
                (r + 1) * sides + k,
            ];
            tris.extend([[a, c, b], [a, d, c]]);
        }
    }
    for k in 0..sides {
        let last = (rings.len() - 1) * sides;
        tris.push([last + (k + 1) % sides, last + k, top]);
    }
    m.part(ROCKS[rock.seed as usize % ROCKS.len()])
        .add(&points, &tris);
    if lod == Lod::Full && rock.half_m >= SOLID_ROCK_M {
        let low = WATER_Y - rock.foot_m;
        m.collide(
            Vec3::new(rock.at.x, 0.5 * (low + rock_top_y(rock)), rock.at.y),
            Vec3::new(1.5 * rock.half_m, rock_top_y(rock) - low, 1.5 * rock.half_m),
        );
    }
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

/// Whether `p` keeps clear of every oval pond.
fn dry(p: Vec2, wet: &[(Vec2, Vec2, f32)]) -> bool {
    wet.iter().all(|&(c, h, turn)| {
        let (s, co) = turn.sin_cos();
        let d = p - c;
        let q = Vec2::new(d.x * co + d.y * s, -d.x * s + d.y * co) / h;
        q.length_squared() > 1.0
    })
}

/// A tree at `foot` with crown radius `r` (`seed` shades it), its trunk at full detail.
fn tree(m: &mut Model, foot: Vec3, r: f32, seed: u32, lod: Lod) {
    let colour = jitter(CROWN, seed, 10);
    crown(m.part(colour), foot + Vec3::Y * (TRUNK_M + 0.8 * r), r, 0.8);
    if lod == Lod::Full {
        let top = TRUNK_M + 0.3 * r;
        m.part(TRUNK).cuboid(
            foot + Vec3::Y * (top - SINK_M) / 2.0,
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
            "trees": "central_park",
            "waters": [[400.0, -30.0, 880.0, 600.0, 0.0, 0.0], [-100.0, 0.0, 280.0, 160.0, 0.0, 1.0]],
            "lawns": [[-600.0, 0.0, 300.0, 200.0]]
        })
        .as_object()
        .unwrap()
        .clone()
    }

    #[test]
    fn no_tree_stands_in_the_reservoir_that_lay_in_central_park_until_the_1930s() {
        let trees = |year: i32| {
            let entries = &timefly_core::landmarks::table::shipped().entries;
            let park = entries.iter().find(|e| e.id == "central-park").unwrap();
            let age = timefly_core::deep_time::YearsBp::of_year(year);
            let stage = timefly_core::landmarks::standing_at(park, age).unwrap();
            let timefly_core::landmarks::params::Params::Park(params) = &stage.params else {
                panic!("a park");
            };
            // The middle of today's Great Lawn's trees, and the reservoir's south-east corner.
            let inside = |t: &ParkTree| {
                (-405.0..-230.0).contains(&t.local_xz.x) && (-90.0..80.0).contains(&t.local_xz.y)
            };
            tree_placements(params).iter().filter(|t| inside(t)).count()
        };
        assert_eq!(trees(1900), 0);
        assert!(trees(2026) > 20);
    }

    #[test]
    fn a_dug_lake_ripples_between_rocks_that_look_outward() {
        let mut p = params();
        let ring: Vec<[f32; 2]> = (0..40)
            .map(|k| Vec2::from_angle(std::f32::consts::TAU * k as f32 / 40.0) * 60.0)
            .map(|v| v.to_array())
            .collect();
        p.insert(
            "water_outlines".into(),
            serde_json::json!([{"name": "A lake", "ring": ring, "depth_m": 6.0}]),
        );
        let m = park(&typed(p), Lod::Full).unwrap();
        let ponds = |m: &Model| {
            m.looks()
                .iter()
                .filter(|(l, _)| l.finish == Finish::Pond)
                .count()
        };
        assert_eq!(ponds(&m), 1);
        assert!(m.colliders.len() > 20, "{}", m.colliders.len());
        let rock = Rock {
            at: Vec2::new(3.0, 4.0),
            half_m: 1.0,
            top_m: 0.3,
            foot_m: 1.0,
            toward: Vec2::X,
            yaw: 0.4,
            seed: 9,
        };
        let mut alone = Model::default();
        lay_rock(&mut alone, &rock, Lod::Full);
        let middle = Vec3::new(3.0, WATER_Y - 0.3, 4.0);
        for t in alone.triangles() {
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            assert!(n.dot((t[0] + t[1] + t[2]) / 3.0 - middle) > 0.0, "{t:?}");
        }
        // It is flat as far out as turtles lie.
        let tops = alone
            .triangles()
            .flatten()
            .filter(|p| p.y > rock_top_y(&rock) - 1e-4);
        let rim = tops
            .map(|p| (Vec2::new(p.x, p.z) - rock.at).length())
            .filter(|r| *r > 0.01);
        assert!(rim.fold(f32::MAX, f32::min) > 0.7);
    }

    #[test]
    fn a_lake_with_banks_of_earth_has_an_island_and_no_rocks() {
        let round = |r: f32| -> Vec<[f32; 2]> {
            (0..60)
                .map(|k| Vec2::from_angle(std::f32::consts::TAU * k as f32 / 60.0) * r)
                .map(|v| v.to_array())
                .collect()
        };
        let mut p = params();
        p.remove("trees");
        p.insert("waters".into(), serde_json::json!([]));
        p.insert(
            "water_outlines".into(),
            serde_json::json!([{
                "name": "A lake", "ring": round(60.0), "islands": [round(20.0)],
                "depth_m": 2.0, "banks": "earth"
            }]),
        );
        let m = park(&typed(p), Lod::Full).unwrap();
        assert!(m.colliders.is_empty());
        // What animals walk on is what is drawn.
        let mut out = [f32::MAX, f32::MIN];
        for (colour, mesh) in m.meshes() {
            if ![EARTH, GRASS].contains(&colour) {
                continue;
            }
            let points = mesh.attribute(bevy_mesh::Mesh::ATTRIBUTE_POSITION).unwrap();
            for p in points.as_float3().unwrap() {
                let from_middle = Vec2::new(p[0], p[2]).length();
                let island = from_middle < 40.0;
                // The island's level top is a plate of its own.
                if island && colour == GRASS {
                    assert!(p[1] <= WATER_Y + BANK_M as f32 + 1e-3);
                    continue;
                }
                let onto = if island {
                    20.0 - from_middle
                } else {
                    from_middle - 60.0
                };
                let height = WATER_Y + bank_m(f64::from(onto), island) as f32;
                assert!((p[1] - height).abs() < 0.02, "{p:?}: {height}");
                out = [out[0].min(onto), out[1].max(onto)];
            }
        }
        assert!(out[0] < -0.9 && out[1] > 3.7, "{out:?}");
        // All of it faces up, and the ground of the pad is as far under the water as animals
        // take it to be.
        let bank_up = m.triangles().filter(|t| t.iter().all(|p| p.y > WATER_Y));
        for t in bank_up {
            assert!((t[1] - t[0]).cross(t[2] - t[0]).y >= 0.0, "{t:?}");
        }
        const EMBED_M: f32 = 0.3;
        let over = WATER_Y - EMBED_M - timefly_core::landmarks::pools::SURFACE_M as f32;
        assert!(over.abs() < 1e-5, "{over}");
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
                let sides = timefly_core::landmarks::park_ground::sides_m([pt.x, pt.z]);
                assert!(pt.y >= -SINK_M - sides && pt.y < 45.0, "{pt:?}");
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
            assert!(t.local_xz.x.abs() < 2050.0 && t.local_xz.y.abs() < 415.0);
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
    fn a_surveyed_lake_fills_its_outline_and_a_meadow_is_open_ground() {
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
