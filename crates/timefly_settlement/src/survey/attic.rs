//! The roofs of France's mapped town houses: a mansard's steep slope, or a low hip, round
//! whatever outline the house has. An outline drawn in on the sides that are open to the air
//! carries the top; where a neighbour stands against the house, its wall goes straight up.
use super::*;
use timefly_core::settlement::layout::OrientedRect;

/// How far in its open walls are drawn (m), the first that an outline has room for: a narrow wing
/// has room for less, and an outline with room for none keeps its flat roof.
const MANSARD_IN_M: [f64; 3] = [1.6, 1.2, 0.8];
const HIP_IN_M: [f64; 4] = [4.5, 3., 2., 1.2];
/// How much higher a mansard's break stands than its cornice (m), however far in, and a hip's
/// rise for each metre in.
const MANSARD_RISE_M: f32 = 2.6;
const HIP_PITCH: f32 = 0.7;
/// The most of a house's height that is roof.
const ROOF_SHARE: f32 = 0.35;
/// How far out from a wall's middle a neighbour's outline is looked for (m), past the slivers
/// that maps leave between houses.
const NEIGHBOUR_M: f64 = 0.7;
/// How often walls without room are let go straight up before the next width is tried.
const ROUNDS: usize = 4;
/// The farthest a sharp corner moves in, over the distance of its walls.
const MITRE: f64 = 4.;

/// A sloping roof round a house's outline.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Attic {
    mansard: bool,
    /// How far in each point of its rings moves on the way up (m); empty until it is cut
    /// ([`cut_all`]) and where the outline has no room.
    shifts: Vec<Vec2>,
}

impl Batch<'_> {
    /// The roof of an ordinary house of France's towns, of `seed`, before it is cut; `None` for
    /// a building with a mapped roof or a flat one.
    pub(super) fn attic(
        &self,
        row: &Row,
        site: &Site,
        broad: Option<Broad>,
        seed: u32,
    ) -> Option<Attic> {
        let house = !site.point && site.form == 0 && row.roof_shape == 0 && broad.is_none();
        let roll = f64::from(seed.wrapping_mul(0x9E37_79B9) >> 16) / 65_536.;
        (self.boulevard && house).then(|| Attic {
            mansard: roll < europe::boulevard_mansards(self.year),
            shifts: Vec::new(),
        })
    }
}

/// Cuts the sloping roofs of `chunks`, whose neighbours are `blocks`.
pub(super) fn cut_all(chunks: &mut CellMap<(i32, i32), Chunk>, blocks: &MappedBlocks) {
    for solid in chunks.values_mut().flat_map(|c| &mut c.buildings) {
        let Some(mansard) = solid.attic.as_ref().map(|a| a.mansard) else {
            continue;
        };
        solid.attic = None;
        let open = open_walls(&solid.rings, blocks);
        let widths: &[f64] = if mansard { &MANSARD_IN_M } else { &HIP_IN_M };
        // Sloping on every open side if it can, else on those with room.
        let cut = [1, ROUNDS].iter().find_map(|&rounds| {
            widths
                .iter()
                .find_map(|&d| Some((d, fitted(&solid.rings, &solid.triangles, &open, d, rounds)?)))
        });
        if let Some((d, shifts)) = cut {
            let rise = if mansard {
                MANSARD_RISE_M
            } else {
                d as f32 * HIP_PITCH
            };
            solid.roof_rise = rise.min((solid.top - solid.base) * ROOF_SHARE);
            solid.attic = Some(Attic { mansard, shifts });
        }
    }
}

/// Twice the signed area of `ring`.
fn winding(ring: &[DVec2]) -> f64 {
    ring.iter()
        .zip(ring.iter().cycle().skip(1))
        .map(|(a, b)| (*a - ring[0]).perp_dot(*b - ring[0]))
        .sum()
}

/// Each wall of `rings` in turn: its ends and its unit normal into the building.
fn walls(rings: &[Vec<DVec2>]) -> impl Iterator<Item = (DVec2, DVec2, DVec2)> {
    rings.iter().enumerate().flat_map(|(r, ring)| {
        let side = if (winding(ring) > 0.) == (r == 0) {
            1.
        } else {
            -1.
        };
        (0..ring.len()).map(move |i| {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            (a, b, (b - a).normalize_or_zero().perp() * side)
        })
    })
}

/// Whether each wall of `rings` has no neighbour in `blocks` against its middle.
fn open_walls(rings: &[Vec<DVec2>], blocks: &MappedBlocks) -> Vec<bool> {
    let outer = rings.first().map_or(0, Vec::len);
    walls(rings)
        .enumerate()
        .map(|(i, (a, b, inward))| {
            let out = OrientedRect {
                centre: ((a + b) * 0.5 - inward * NEIGHBOUR_M).to_array(),
                half: [0.; 2],
                yaw: 0.,
            };
            // A courtyard lies within its own house's outline.
            i >= outer || !blocks.overlaps_outline(&out)
        })
        .collect()
}

/// How each point of `rings` moves when their `open` walls draw in by `d` (m). A wall with no room
/// for that, such as a short jog's, goes straight up instead; `None` where walls still have none after
/// `rounds` tries.
fn fitted(
    rings: &[Vec<DVec2>],
    triangles: &[[usize; 3]],
    open: &[bool],
    d: f64,
    rounds: usize,
) -> Option<Vec<Vec2>> {
    let mut open = open.to_vec();
    for _ in 0..rounds {
        if !open.contains(&true) {
            return None;
        }
        let (shifts, cramped) = drawn_in(rings, triangles, &open, d);
        if cramped.is_empty() {
            return Some(shifts.into_iter().map(|s| s.as_vec2()).collect());
        }
        for wall in cramped {
            open[wall] = false;
        }
    }
    None
}

/// How each point of `rings` moves when their `open` walls draw in by `d` (m), and the walls that
/// this turns over, with those beside them and those at the corners of `triangles` turned over.
fn drawn_in(
    rings: &[Vec<DVec2>],
    triangles: &[[usize; 3]],
    open: &[bool],
    d: f64,
) -> (Vec<DVec2>, Vec<usize>) {
    let walls: Vec<_> = walls(rings).collect();
    let depth = |w: usize| if open[w] { d } else { 0. };
    let mut before = Vec::with_capacity(walls.len());
    let mut after = Vec::with_capacity(walls.len());
    for ring in rings {
        let (first, n) = (before.len(), ring.len());
        before.extend((0..n).map(|i| first + (i + n - 1) % n));
        after.extend((0..n).map(|i| first + (i + 1) % n));
    }
    let shifts: Vec<DVec2> = (0..walls.len())
        .map(|i| {
            let at = |w: usize| (walls[w].2, depth(w));
            corner(at(before[i]), at(i))
        })
        .collect();
    let mut cramped = Vec::new();
    for (i, &(a, b, _)) in walls.iter().enumerate() {
        if shifts[i].length() > MITRE * d {
            cramped.extend([before[i], i]);
        }
        if (b - a).dot(b - a + shifts[after[i]] - shifts[i]) < 0. {
            cramped.extend([before[i], i, after[i]]);
        }
    }
    if cramped.is_empty() {
        let area = |t: [DVec2; 3]| (t[1] - t[0]).perp_dot(t[2] - t[0]) / 2.;
        for t in triangles {
            let over = area(t.map(|i| walls[i].0 + shifts[i]));
            // A sliver along a straight wall may turn over unseen.
            if area(t.map(|i| walls[i].0)) * over < 0. && over.abs() > 0.1 {
                cramped.extend(t.iter().flat_map(|&i| [before[i], i]));
            }
        }
    }
    (shifts, cramped)
}

/// How the corner between two walls moves when each, by its normal, moves in by its depth.
fn corner((n, a): (DVec2, f64), (m, b): (DVec2, f64)) -> DVec2 {
    let turn = n.perp_dot(m);
    if turn.abs() < 0.15 {
        return (n * a + m * b) / 2.;
    }
    DVec2::new(a * m.y - b * n.y, b * n.x - a * m.x) / turn
}

impl SolidDraw<'_> {
    /// The slopes up from the eaves, the walls against neighbours, and the top between them.
    pub(super) fn attic_roof(
        &self,
        attic: &Attic,
        meshes: &mut HashMap<[u8; 3], Builder>,
        out: &mut Vec<Obstacle>,
    ) {
        let s = self.solid;
        let high: Vec<Vec3> = self
            .flat
            .iter()
            .zip(&attic.shifts)
            .map(|(&p, &shift)| self.vec3(p + shift, s.top))
            .collect();
        let mut first = 0;
        for (r, ring) in s.rings.iter().enumerate() {
            let n = ring.len();
            let forward = (winding(ring) > 0.) == (r == 0);
            for i in 0..n {
                let (mut a, mut b) = (first + i, first + (i + 1) % n);
                if !forward {
                    std::mem::swap(&mut a, &mut b);
                }
                // A neighbour's wall may draw in along itself, at its open corners.
                let along = (self.flat[b] - self.flat[a]).normalize_or_zero();
                let upright = [a, b]
                    .iter()
                    .all(|&i| along.perp_dot(attic.shifts[i]).abs() < 1e-3);
                let colour = if upright { s.wall } else { s.roof };
                let mesh = meshes.entry(colour).or_default();
                let (low_a, low_b) = (self.top(self.flat[a]), self.top(self.flat[b]));
                self.panel(mesh, out, [low_a, high[a], high[b]]);
                self.panel(mesh, out, [low_a, high[b], low_b]);
            }
            first += n;
        }
        self.lid(meshes.entry(s.roof).or_default(), out, &high);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(points: &[(f64, f64)]) -> Vec<DVec2> {
        points.iter().map(|&(x, z)| DVec2::new(x, z)).collect()
    }

    /// An L of wings 8 m deep, wound either way, whose west wall a neighbour stands against.
    fn cut(turned: bool, mansard: bool) -> Solid {
        let mut l = ring(&[
            (0., 0.),
            (20., 0.),
            (20., 8.),
            (8., 8.),
            (8., 20.),
            (0., 20.),
        ]);
        if turned {
            l.reverse();
        }
        let mut blocks = MappedBlocks::default();
        blocks.insert_outline(&l);
        blocks.insert_outline(&ring(&[(-9., 0.), (-0.2, 0.), (-0.2, 20.), (-9., 20.)]));
        let mut solid = Solid::block_of([DVec2::ZERO; 4], 0., 15., 7);
        solid.triangles = vec![[0, 1, 2], [0, 2, 3], [0, 3, 4], [0, 4, 5]];
        if turned {
            solid.triangles = vec![[5, 4, 3], [5, 3, 2], [5, 2, 1], [5, 1, 0]];
        }
        solid.rings = vec![l];
        solid.attic = Some(Attic {
            mansard,
            shifts: Vec::new(),
        });
        let mut chunks = CellMap::default();
        let chunk = Chunk {
            buildings: vec![solid],
            ..Default::default()
        };
        chunks.insert((0, 0), chunk);
        cut_all(&mut chunks, &blocks);
        chunks.remove(&(0, 0)).unwrap().buildings.remove(0)
    }

    #[test]
    fn a_mansard_slopes_on_the_open_sides_and_not_against_a_neighbour() {
        for turned in [false, true] {
            let solid = cut(turned, true);
            assert!((solid.wall_top() - 12.4).abs() < 1e-4);
            let mut out = Vec::new();
            let mut meshes = HashMap::new();
            solid.draw(DVec2::ZERO, &mut meshes, &mut Facades::default(), &mut out);
            let holds = |x, y, z| {
                let p = bevy_math::DVec3::new(x, y, z);
                out.iter().any(|o| o.holds(p, 0.05))
            };
            // Under the top by the neighbour, over the slope by the street and in the yard.
            assert!(holds(0.3, 14.8, 10.) && holds(4., 14.8, 4.));
            assert!(!holds(10., 14.8, 0.4) && !holds(7.6, 14.8, 14.));
            assert!(holds(10., 12.3, 0.4) && holds(7.6, 12.3, 14.));
            // Every face looks out: up, or level where the wall goes on up.
            let faces = |m: &Builder| m.faces().collect::<Vec<_>>();
            for [a, b, c] in faces(&meshes[&solid.roof]) {
                assert!((b - a).cross(c - a).y > 0.);
            }
            for [a, b, c] in faces(&meshes[&solid.wall]) {
                assert!((b - a).cross(c - a).x < -1.);
            }
        }
    }

    #[test]
    fn a_narrow_wing_takes_a_narrower_hip_and_a_sliver_stays_flat() {
        let hip = cut(false, false);
        // Wings of 8 m leave room for 3 m from both sides, not 4.5.
        assert!((hip.top - hip.wall_top() - 3. * HIP_PITCH).abs() < 1e-4);
        let sliver = [ring(&[(0., 0.), (9., 0.), (9., 1.), (0., 1.)])];
        let open = [true; 4];
        let halves = [[0, 1, 2], [0, 2, 3]];
        assert!(fitted(&sliver, &halves, &open, 0.6, ROUNDS).is_none());
        assert!(fitted(&sliver, &halves, &open, 0.4, 1).is_some());
    }

    #[test]
    fn a_short_jog_goes_straight_up_between_its_slopes() {
        // A corner cut off by 1 m has no room for a slope of its own.
        let house = [ring(&[
            (0., 0.),
            (12., 0.),
            (12., 9.3),
            (11.3, 10.),
            (0., 10.),
        ])];
        let fan = [[0, 1, 2], [0, 2, 3], [0, 3, 4]];
        assert!(fitted(&house, &fan, &[true; 5], 1.6, 1).is_none());
        let shifts = fitted(&house, &fan, &[true; 5], 1.6, ROUNDS).unwrap();
        assert!((shifts[0] - Vec2::splat(1.6)).length() < 1e-4);
        // The cut keeps its own line, and only the walls beside it give way.
        let cut = (house[0][3] - house[0][2]).as_vec2();
        assert!(shifts[2..4].iter().all(|s| s.perp_dot(cut).abs() < 1e-4));
    }
}
