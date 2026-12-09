//! Lock flights (landmark plan D5 "Engineering", Task 15): a canal's locks in steps, each
//! chamber between concrete walls that step up with it, closed by gates at both ends, in one or
//! two lanes side by side, and the walled forebay at the top that opens onto the upper pound.
//! The Panama Canal's 1914 locks (Gatun, Pedro Miguel, Miraflores: twin lanes, mitre gates)
//! and its 2016 locks (Agua Clara, Cocolí: one lane, rolling gates, water-saving basins
//! stepped down beside each chamber) (`lock_flight`).
//!
//! Model space as [`super::models`]: `+x` along the flight from its lower end to its upper end
//! (the entry's yaw), `+z` to its right, `+y` up from the lower pound's water (the pad's
//! surveyed height). The model is centred on its whole length.

use bevy::prelude::*;
use serde_json::{Map, Value};

use super::models::{Lod, Model, num, text};
use super::parts::{block, face};

/// The locks' concrete, weathered.
const CONCRETE: [u8; 3] = [176, 174, 164];
/// The tops of the walls, worn paler where the towing locomotives run.
const WALL_TOP: [u8; 3] = [196, 192, 180];
/// The locomotives' rails along the wall tops.
const RAIL: [u8; 3] = [72, 70, 68];
/// The gates' painted steel.
const GATE: [u8; 3] = [64, 70, 74];
/// The water in a chamber, a basin or the forebay: the canal's green-brown lake water.
const WATER: [u8; 3] = [64, 92, 88];

/// A mitre gate's leaves meet at this angle (radians) off square across the lane, pointing
/// upstream: a rise of one in three, as the Panama Canal's gates.
const MITRE_ANGLE: f32 = 0.32;
/// A mitre leaf's thickness (m), and a rolling gate's (m).
const MITRE_LEAF_M: f32 = 2.1;
const ROLLING_GATE_M: f32 = 10.0;
/// How far (m) a gate stands over the water it holds back.
const GATE_FREEBOARD_M: f32 = 1.0;
/// The rails' gauge (m), width (m) and how far (m) they stand on the wall top.
const RAIL_GAUGE_M: f32 = 1.5;
const RAIL_WIDTH_M: f32 = 0.3;
const RAIL_PROUD_M: f32 = 0.15;
/// A basin's rim stands this far (m) over its water, and its walls are this thick (m).
const BASIN_RIM_M: f32 = 1.5;
const BASIN_WALL_M: f32 = 3.0;
/// The water lies this far (m) proud of a wall's inner face, so the two never fight.
const WATER_INSET_M: f32 = 0.05;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Gates {
    /// Two leaves meeting in a V that points upstream (1914).
    Mitre,
    /// One thick steel box rolled across from a recess (2016).
    Rolling,
}

struct Flight {
    lanes: u32,
    /// A chamber's length and width between the gates and the walls.
    chamber: Vec2,
    /// The pounds' levels from the lower end up, from the model's base: the first is the lower
    /// pound's, a little over the base, as the pad lies just under that water so the canal
    /// shows over it up to the lower gate.
    levels: Vec<f32>,
    gate_len: f32,
    centre_wall: f32,
    side_wall: f32,
    /// How deep (m) a chamber's floor lies under its lower level.
    depth: f32,
    /// How far (m) the walls stand over a chamber's upper level.
    freeboard: f32,
    /// The guide walls' lengths beyond the lower end, and the forebay's beyond the upper.
    approach: [f32; 2],
    gates: Gates,
    /// The water-saving basins beside each chamber, on its `+z` side, side by side: where the
    /// nearest starts across from the axis, each basin's width and how many per chamber.
    basins: Option<(f32, f32, u32)>,
}

fn floats(params: &Map<String, Value>, key: &str) -> Option<Vec<f32>> {
    params
        .get(key)?
        .as_array()?
        .iter()
        .map(|v| v.as_f64().map(|x| x as f32))
        .collect()
}

fn fixed<const N: usize>(params: &Map<String, Value>, key: &str) -> Option<[f32; N]> {
    floats(params, key)?.try_into().ok()
}

impl Flight {
    fn from_params(params: &Map<String, Value>) -> Option<Flight> {
        let lanes = params.get("lanes").and_then(Value::as_u64)? as u32;
        let [cl, cw] = fixed(params, "chamber_m")?;
        let gates = match text(params, "gates")? {
            "mitre" => Gates::Mitre,
            "rolling" => Gates::Rolling,
            _ => return None,
        };
        let basins = match params.get("basins_m") {
            None => None,
            Some(_) => {
                let [z0, w, count] = fixed(params, "basins_m")?;
                Some((z0, w, count as u32))
            }
        };
        let f = Flight {
            lanes,
            chamber: Vec2::new(cl, cw),
            levels: floats(params, "levels_m")?,
            gate_len: num(params, "gate_m")?,
            centre_wall: num(params, "centre_wall_m").unwrap_or(0.0),
            side_wall: num(params, "side_wall_m")?,
            depth: num(params, "depth_m")?,
            freeboard: num(params, "freeboard_m")?,
            approach: fixed(params, "approach_m").unwrap_or([0.0, 0.0]),
            gates,
            basins,
        };
        let positive = [cl, cw, f.gate_len, f.side_wall, f.depth, f.freeboard]
            .iter()
            .all(|v| v.is_finite() && *v > 0.0);
        let valid = positive
            && (1..=2).contains(&lanes)
            && (lanes == 1 || f.centre_wall > 0.0)
            && f.levels.len() >= 2
            && f.levels.iter().all(|l| l.is_finite())
            && f.levels.windows(2).all(|w| w[1] > w[0])
            && f.approach.iter().all(|a| a.is_finite() && *a >= 0.0)
            && basins.is_none_or(|(z0, w, n)| w > 0.0 && (1..=5).contains(&n) && z0 >= 0.0);
        let clear = f
            .basins
            .is_none_or(|(z0, _, _)| z0 >= f.walls_z().last().map_or(0.0, |w| w.1));
        (valid && clear).then_some(f)
    }

    fn steps(&self) -> usize {
        self.levels.len() - 1
    }

    /// The whole length: the guide walls, the chambers and their gates, and the forebay.
    fn length(&self) -> f32 {
        let n = self.steps() as f32;
        self.approach[0] + n * self.chamber.x + (n + 1.0) * self.gate_len + self.approach[1]
    }

    /// Where the chambers' run starts (the lower end's first gate).
    fn start(&self) -> f32 {
        -self.length() / 2.0 + self.approach[0]
    }

    /// The `x` range of chamber `i`, between its gates.
    fn chamber_x(&self, i: usize) -> (f32, f32) {
        let x0 = self.start() + self.gate_len + i as f32 * (self.chamber.x + self.gate_len);
        (x0, x0 + self.chamber.x)
    }

    /// The `x` range of gate `i` (0 at the lower end, [`Flight::steps`] at the upper).
    fn gate_x(&self, i: usize) -> (f32, f32) {
        let x0 = self.start() + i as f32 * (self.chamber.x + self.gate_len);
        (x0, x0 + self.gate_len)
    }

    /// The lanes' `z` ranges, between their walls.
    fn lanes_z(&self) -> Vec<(f32, f32)> {
        let w = self.chamber.y;
        if self.lanes == 1 {
            vec![(-w / 2.0, w / 2.0)]
        } else {
            let c = self.centre_wall / 2.0;
            vec![(-c - w, -c), (c, c + w)]
        }
    }

    /// The walls' `z` ranges, from the `-z` side across: the side walls and the centre wall.
    fn walls_z(&self) -> Vec<(f32, f32)> {
        let lanes = self.lanes_z();
        let (lo, hi) = (lanes[0].0, lanes[lanes.len() - 1].1);
        let mut out = vec![(lo - self.side_wall, lo)];
        if self.lanes == 2 {
            out.push((lanes[0].1, lanes[1].0));
        }
        out.push((hi, hi + self.side_wall));
        out
    }

    /// The top (m) of the walls beside chamber `i`.
    fn top(&self, i: usize) -> f32 {
        self.levels[i + 1] + self.freeboard
    }

    /// The deepest floor (m), under the lowest chamber.
    fn floor(&self) -> f32 {
        self.levels[0] - self.depth
    }

    /// How far across (m) the flight reaches from its axis on each side, basins included.
    #[cfg(test)]
    fn half_width(&self) -> f32 {
        let walls = self.walls_z();
        let out = walls[walls.len() - 1].1;
        let basins = self.basins.map_or(0.0, |(z0, w, n)| z0 + n as f32 * w);
        out.max(-walls[0].0).max(basins)
    }
}

/// A lock flight from its parameters ([module docs](self)).
pub fn lock_flight(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let f = Flight::from_params(params)?;
    let mut m = Model::default();
    let n = f.steps();
    let walls = f.walls_z();
    let lanes = f.lanes_z();
    let bottom = f.floor();
    // The walls, chamber by chamber, each stepping up with its chamber; each run takes in the
    // gate below it. The upper end's gate stands with the top chamber's walls.
    for i in 0..n {
        let (x0, _) = f.gate_x(i);
        let (_, mut x1) = f.chamber_x(i);
        if i + 1 == n {
            x1 = f.gate_x(n).1;
        }
        for &(z0, z1) in &walls {
            wall(
                &mut m,
                Vec3::new(x0, bottom, z0),
                Vec3::new(x1, f.top(i), z1),
                lod,
            );
        }
    }
    // The lower guide walls: the centre wall (or the `-z` wall of one lane) run on into the
    // lower pound at its own wall height.
    let low_top = f.levels[0] + f.freeboard;
    if f.approach[0] > 0.0 {
        let (z0, z1) = walls[if f.lanes == 2 { 1 } else { 0 }];
        let x1 = f.start();
        wall(
            &mut m,
            Vec3::new(x1 - f.approach[0], bottom, z0),
            Vec3::new(x1, low_top, z1),
            lod,
        );
    }
    // The forebay: the side walls (and the centre wall) run on to the upper pound, the water
    // between them at its level.
    let up = f.levels[n];
    let fore = (f.gate_x(n).1, f.gate_x(n).1 + f.approach[1]);
    if f.approach[1] > 0.0 {
        for &(z0, z1) in &walls {
            wall(
                &mut m,
                Vec3::new(fore.0, bottom, z0),
                Vec3::new(fore.1, up + f.freeboard, z1),
                lod,
            );
        }
        let b = m.part(WATER);
        for &(z0, z1) in &lanes {
            flat(b, fore.0, fore.1, z0, z1, up);
        }
    }
    // The chambers' water: lanes and steps alternate between full and empty, as a flight in
    // use.
    {
        let b = m.part(WATER);
        for i in 0..n {
            let (x0, x1) = f.chamber_x(i);
            for (k, &(z0, z1)) in lanes.iter().enumerate() {
                let full = (i + k) % 2 == 0;
                let y = if full { f.levels[i + 1] } else { f.levels[i] };
                flat(b, x0, x1, z0, z1, y);
            }
        }
    }
    if lod != Lod::Far {
        for g in 0..=n {
            // A gate holds back the chamber above it when full; the top gate, the upper pound.
            let held = f.levels[(g + 1).min(n)];
            for &(z0, z1) in &lanes {
                gate(&mut m, &f, g, z0, z1, held + GATE_FREEBOARD_M);
            }
        }
    }
    if let Some((first, w, count)) = f.basins {
        for i in 0..n {
            let (x0, x1) = f.chamber_x(i);
            let (lo, hi) = (f.levels[i], f.levels[i + 1]);
            for j in 0..count {
                // The nearest basin holds the highest water; each farther one steps down.
                let y = lo + (hi - lo) * (count - j) as f32 / (count + 1) as f32;
                let z0 = first + j as f32 * w;
                basin(&mut m, x0, x1, z0, z0 + w, bottom.max(y - f.depth), y, lod);
            }
        }
    }
    if lod == Lod::Full {
        let b = m.part(RAIL);
        let x1 = f.gate_x(n).1;
        for i in 0..n {
            let (c0, _) = f.gate_x(i);
            let c1 = if i + 1 == n { x1 } else { f.chamber_x(i).1 };
            for &(z0, z1) in &walls {
                let mid = (z0 + z1) / 2.0;
                for s in [-0.5, 0.5] {
                    let z = mid + s * RAIL_GAUGE_M;
                    block(
                        b,
                        Vec3::new(c0, f.top(i), z - RAIL_WIDTH_M / 2.0),
                        Vec3::new(c1, f.top(i) + RAIL_PROUD_M, z + RAIL_WIDTH_M / 2.0),
                    );
                }
            }
        }
    }
    Some(m)
}

/// A wall from `lo` to `hi`: concrete faces, a paler top, and its collider.
fn wall(m: &mut Model, lo: Vec3, hi: Vec3, lod: Lod) {
    if lod == Lod::Far {
        block(m.part(CONCRETE), lo, hi);
    } else {
        let b = m.part(CONCRETE);
        let corners = [
            Vec3::new(lo.x, 0.0, lo.z),
            Vec3::new(hi.x, 0.0, lo.z),
            Vec3::new(hi.x, 0.0, hi.z),
            Vec3::new(lo.x, 0.0, hi.z),
        ];
        let c = (lo + hi) / 2.0;
        for k in 0..4 {
            let (p, q) = (corners[k], corners[(k + 1) % 4]);
            let out = (p + q) / 2.0 - Vec3::new(c.x, 0.0, c.z);
            face(
                b,
                &[
                    p.with_y(lo.y),
                    q.with_y(lo.y),
                    q.with_y(hi.y),
                    p.with_y(hi.y),
                ],
                out,
            );
        }
        face(m.part(WALL_TOP), &corners.map(|p| p.with_y(hi.y)), Vec3::Y);
    }
    m.collide((lo + hi) / 2.0, hi - lo);
}

/// A flat water surface over `x0..x1` and `z0..z1` at height `y`, inset from the walls.
fn flat(b: &mut crate::geometry::Builder, x0: f32, x1: f32, z0: f32, z1: f32, y: f32) {
    let i = WATER_INSET_M;
    face(
        b,
        &[
            Vec3::new(x0 + i, y, z0 + i),
            Vec3::new(x1 - i, y, z0 + i),
            Vec3::new(x1 - i, y, z1 - i),
            Vec3::new(x0 + i, y, z1 - i),
        ],
        Vec3::Y,
    );
}

/// Gate `g` across the lane `z0..z1`, from the floor to `top`: two mitre leaves meeting
/// upstream, or one rolling gate.
fn gate(m: &mut Model, f: &Flight, g: usize, z0: f32, z1: f32, top: f32) {
    let (gx0, gx1) = f.gate_x(g);
    let x = (gx0 + gx1) / 2.0;
    let y0 = f.floor();
    let (h, mid_y) = (top - y0, (top + y0) / 2.0);
    let width = z1 - z0;
    let b = m.part(GATE);
    match f.gates {
        Gates::Rolling => {
            let t = ROLLING_GATE_M.min(f.gate_len);
            let (lo, hi) = (
                Vec3::new(x - t / 2.0, y0, z0),
                Vec3::new(x + t / 2.0, top, z1),
            );
            block(b, lo, hi);
            m.collide((lo + hi) / 2.0, hi - lo);
        }
        Gates::Mitre => {
            // Each leaf from its wall to the lane's middle, its far end upstream (`+x`).
            let half = width / 2.0;
            let rise = half * MITRE_ANGLE.tan();
            let len = half / MITRE_ANGLE.cos();
            let zc = (z0 + z1) / 2.0;
            for side in [-1.0f32, 1.0] {
                let centre = Vec3::new(x, mid_y, zc + side * half / 2.0);
                // Turned about `+y` so the leaf runs from its wall, at `x - rise/2`, to the
                // middle, at `x + rise/2`: turning takes `+z` to `(sin, 0, cos)`.
                let turn = Quat::from_rotation_y(-side * MITRE_ANGLE);
                b.cuboid(centre, Vec3::new(MITRE_LEAF_M, h, len), turn);
            }
            m.collide(
                Vec3::new(x, mid_y, zc),
                Vec3::new(rise + MITRE_LEAF_M, h, width),
            );
        }
    }
}

/// A water-saving basin over `x0..x1` and `z0..z1`: four rim walls round its water at `y`, its
/// floor at `floor`.
#[expect(
    clippy::too_many_arguments,
    reason = "a basin's box and its two levels"
)]
fn basin(m: &mut Model, x0: f32, x1: f32, z0: f32, z1: f32, floor: f32, y: f32, lod: Lod) {
    let (t, top) = (BASIN_WALL_M, y + BASIN_RIM_M);
    for (lo, hi) in [
        (Vec3::new(x0, floor, z0), Vec3::new(x1, top, z0 + t)),
        (Vec3::new(x0, floor, z1 - t), Vec3::new(x1, top, z1)),
        (Vec3::new(x0, floor, z0 + t), Vec3::new(x0 + t, top, z1 - t)),
        (Vec3::new(x1 - t, floor, z0 + t), Vec3::new(x1, top, z1 - t)),
    ] {
        wall(m, lo, hi, lod);
    }
    flat(m.part(WATER), x0 + t, x1 - t, z0 + t, z1 - t, y);
}

#[cfg(test)]
#[path = "locks_tests.rs"]
mod tests;
