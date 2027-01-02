//! The containers of a dock that stand still: plain boxes on the liveries' texture, in one mesh,
//! without the sides that another container hides.

use bevy_asset::RenderAssetUsages;
use bevy_mesh::{Indices, Mesh, PrimitiveTopology};
use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::docks::cycle::SIDE_BAYS;
use timefly_core::transport::docks::{
    ABREAST_M, BAY_M, Berth, QUAY_LANE_M, RAIL_M, STACK, STRIP_M, TALL_M, WIDE_M, mix,
};
use timefly_core::transport::trucks::liveries::{LIVERIES, Stroke};

use super::ship;
use crate::prelude::*;

const LONG_M: f32 = 12.19;
/// The gap between a container and the next above (m).
const GAP_M: f32 = 0.05;
/// From one block's first row to the next block's (m): the rows and a lane.
const PITCH_M: f32 = STACK[0] as f32 * ABREAST_M + 8.0;

/// Which livery container number `n` of a dock has. A web shop's parodies come with the web.
pub fn livery(n: u32, year: CalendarYear) -> usize {
    let pick = mix(n) as usize % LIVERIES.len();
    let web = |k: usize| {
        matches!(
            LIVERIES[k].stroke,
            Some(Stroke::Dunes(_) | Stroke::River(_))
        )
    };
    if year < CalendarYear(1995) && web(pick) {
        (pick + 5) % LIVERIES.len()
    } else {
        pick
    }
}

/// A block of the yard: [`STACK`] rows, the first at `z` and the others behind it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Block {
    pub x: f32,
    pub z: f32,
    pub bays: i32,
    /// Whether a yard crane works the bay in its middle.
    pub worked: bool,
}

/// The blocks of a berth's yard.
pub fn blocks(berth: &Berth) -> impl Iterator<Item = Block> {
    let (front, lane) = (RAIL_M - berth.class.gauge - 14.0, berth.yard_lane());
    let worked = berth.in_yard(0.0, [0, 0]).z;
    let deep = (STACK[0] - 1) as f32 * ABREAST_M + 2.0;
    let back = -berth.depth_m + 4.0;
    let cranes: Vec<f32> = berth.cranes().collect();
    // Past the outermost cranes the strips have no trucks.
    let half = berth.length_m / 2.0;
    let last = cranes.last().copied().unwrap_or(0.0);
    let beyond = (1..8)
        .map(|k| last + k as f32 * STRIP_M)
        .take_while(move |x| x + STRIP_M / 2.0 < half);
    let quiet: Vec<f32> = beyond.flat_map(|x| [x, -x]).collect();
    let rows = move |from: f32, to: f32| {
        (0..20)
            .map(move |k| from - k as f32 * PITCH_M)
            .take_while(move |z| z - deep > to)
    };
    debug_assert!(front < QUAY_LANE_M);
    let mut all = Vec::new();
    for x in cranes {
        let block = |z: f32, bays: i32, worked: bool| Block { x, z, bays, worked };
        all.extend(rows(front, lane + 4.0).map(|z| block(z, 3, false)));
        all.push(block(worked, 2 * SIDE_BAYS + 1, true));
        all.extend(rows(worked - PITCH_M, back).map(|z| block(z, 5, false)));
    }
    for x in quiet {
        all.extend(rows(front, back).map(|z| Block {
            x,
            z,
            bays: 5,
            worked: false,
        }));
    }
    all.into_iter()
}

/// A stack: the containers one on another at a spot, `y` the underside of the lowest.
#[derive(Copy, Clone)]
struct Stack {
    at: Vec3,
    tiers: u32,
}

/// Rows of stacks side by side: bays along `x`, rows along `z`.
struct Grid {
    stacks: Vec<Stack>,
    rows: usize,
}

impl Grid {
    fn tiers(&self, bay: isize, row: isize) -> u32 {
        if row < 0 || row >= self.rows as isize || bay < 0 {
            return 0;
        }
        let at = bay as usize * self.rows + row as usize;
        self.stacks.get(at).map_or(0, |s| s.tiers)
    }
}

/// How many containers stand on each other in a yard's stack.
fn height(seed: u32, bay: i32, row: u32) -> u32 {
    let near = mix(seed ^ (bay / 2) as u32) % 3;
    let own = mix(seed ^ (bay as u32) << 8 ^ row << 16) % 4;
    (near + own.min(2)).min(STACK[1])
}

fn yard(berth: &Berth, block: Block, k: u32) -> Grid {
    let seed = mix(berth.seed ^ k.wrapping_mul(0x9E37));
    let floor = berth.in_yard(0.0, [0, 0]).y;
    let middle = block.bays / 2;
    let mut stacks = Vec::new();
    for bay in 0..block.bays {
        for row in 0..STACK[0] {
            let x = block.x + (bay - middle) as f32 * BAY_M;
            let taken = block.worked && bay == middle;
            stacks.push(Stack {
                at: Vec3::new(x, floor, block.z - row as f32 * ABREAST_M),
                tiers: if taken { 0 } else { height(seed, bay, row) },
            });
        }
    }
    Grid {
        stacks,
        rows: STACK[0] as usize,
    }
}

fn aboard(berth: &Berth) -> Grid {
    let class = berth.class;
    let cranes: Vec<f32> = berth.cranes().collect();
    let [work_rows, work_tiers] = class.work;
    let mut stacks = Vec::new();
    for bay in ship::bays(berth) {
        let x = bay as f32 * BAY_M;
        let edge = (class.rows - ship::abreast(berth, bay)) / 2;
        let worked = cranes.iter().any(|c| (c - x).abs() < 1.0);
        // Lower toward the bow, for the bridge to see over.
        let ahead = (x / class.length - 0.22).max(0.0) * 12.0;
        let most = (class.tiers - (ahead as u32).min(class.tiers - 1)).max(1);
        let short = mix(berth.seed ^ bay as u32) % 3 / 2;
        for row in 0..class.rows {
            let held = row >= edge && row < class.rows - edge;
            let tiers = if !held {
                0
            } else if worked && row < work_rows {
                class.tiers - work_tiers
            } else if worked {
                class.tiers
            } else {
                most.saturating_sub(short).max(1)
            };
            let at = berth.on_deck(x, [row, 0]);
            stacks.push(Stack { at, tiers });
        }
    }
    Grid {
        stacks,
        rows: class.rows as usize,
    }
}

/// Every container of the berth that stands still, laid out on the liveries' texture.
pub fn mesh(berth: &Berth, year: CalendarYear) -> Mesh {
    let mut faces = Faces::default();
    let mut n = berth.seed;
    let grids = blocks(berth)
        .enumerate()
        .map(|(k, block)| (yard(berth, block, k as u32), -1.0f32))
        .chain((!berth.empty).then(|| (aboard(berth), 1.0)));
    for (grid, out) in grids {
        for (k, stack) in grid.stacks.iter().enumerate() {
            let (bay, row) = ((k / grid.rows) as isize, (k % grid.rows) as isize);
            // The rows count away from the quay's edge.
            let sides = [1isize, -1].map(|d| grid.tiers(bay, row + d));
            for tier in 0..stack.tiers {
                n = n.wrapping_add(1);
                let at = stack.at + Vec3::Y * tier as f32 * TALL_M;
                let open = [(tier >= sides[0], out), (tier >= sides[1], -out)];
                faces.container(at, livery(n, year), open, tier + 1 == stack.tiers);
            }
        }
    }
    faces.mesh(RenderAssetUsages::RENDER_WORLD)
}

/// One container by itself, all sides but the underside. Its origin is the middle of that.
pub fn single(livery: usize) -> Mesh {
    let mut faces = Faces::default();
    faces.container(Vec3::ZERO, livery, [(true, 1.0), (true, -1.0)], true);
    faces.mesh(RenderAssetUsages::default())
}

#[derive(Default)]
struct Faces {
    points: Vec<Vec3>,
    normals: Vec<Vec3>,
    uv: Vec<Vec2>,
    indices: Vec<u32>,
}

impl Faces {
    /// Adds a container at `at` with its ends, the long sides that are open, and its roof if
    /// nothing stands on it.
    fn container(&mut self, at: Vec3, livery: usize, sides: [(bool, f32); 2], roof: bool) {
        let (long, tall, wide) = (LONG_M / 2.0, TALL_M - GAP_M, WIDE_M / 2.0);
        for (_, out) in sides.into_iter().filter(|(open, _)| *open) {
            // Read from outside, the name runs to the right.
            let along = Vec3::X * long * out;
            let foot = at + Vec3::Z * wide * out;
            let corners = [foot - along, foot + along];
            self.quad(corners, Vec3::Y * tall, Vec3::Z * out, livery, true);
        }
        for end in [-1.0, 1.0f32] {
            let across = Vec3::Z * -wide * end;
            let foot = at + Vec3::X * long * end;
            let corners = [foot - across, foot + across];
            self.quad(corners, Vec3::Y * tall, Vec3::X * end, livery, false);
        }
        if roof {
            let foot = at + Vec3::Y * tall + Vec3::Z * wide;
            let corners = [foot - Vec3::X * long, foot + Vec3::X * long];
            self.quad(corners, Vec3::Z * -WIDE_M, Vec3::Y, livery, false);
        }
    }

    /// A rectangle from the foot of its left edge to that of its right, and `up` from there.
    fn quad(&mut self, [left, right]: [Vec3; 2], up: Vec3, out: Vec3, livery: usize, name: bool) {
        let first = self.points.len() as u32;
        self.points.extend([left, right, right + up, left + up]);
        self.normals.extend([out; 4]);
        let plain = Vec2::new(0.03, 0.12);
        let corners = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]].map(Vec2::from);
        self.uv.extend(corners.map(|uv| {
            let on_side = if name { uv } else { plain };
            crate::trucks::on_atlas(livery, on_side)
        }));
        self.indices.extend([0, 1, 2, 0, 2, 3].map(|k| first + k));
    }

    fn mesh(self, usage: RenderAssetUsages) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, usage)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::berth;
    use super::*;
    use timefly_core::transport::docks::cycle::{Held, JOBS, Work};
    use timefly_core::transport::docks::{BIG, SMALL};
    use timefly_core::transport::trucks::Tractor;

    /// Every container that stands still.
    fn still(b: &Berth) -> Vec<Vec3> {
        let yards = blocks(b)
            .enumerate()
            .map(|(k, block)| yard(b, block, k as u32));
        yards
            .chain([aboard(b)])
            .flat_map(|g| g.stacks)
            .flat_map(|s| (0..s.tiers).map(move |t| s.at + Vec3::Y * t as f32 * TALL_M))
            .collect()
    }

    fn overlap(p: Vec3, q: Vec3) -> bool {
        let d = (p - q).abs();
        d.x < LONG_M && d.y < TALL_M - 0.1 && d.z < WIDE_M
    }

    #[test]
    fn a_crane_never_swings_a_container_through_another() {
        for class in [SMALL, BIG] {
            let b = berth(class);
            let still = still(&b);
            for t in (0..3_900).map(f64::from) {
                let work = Work::at(&b, 0, t);
                for i in 0..JOBS {
                    if matches!(work.held(i), Held::Truck(_)) {
                        continue;
                    }
                    let at = work.container(i).at;
                    let hit = still.iter().find(|p| overlap(at, **p));
                    assert!(hit.is_none(), "{t}: {:?} at {at} in {hit:?}", work.held(i));
                }
            }
        }
    }

    #[test]
    fn trucks_keep_clear_of_the_stacks() {
        for class in [SMALL, BIG] {
            for depth_m in [120.0, 180.0, 300.0] {
                let b = Berth {
                    depth_m,
                    ..berth(class)
                };
                let still = still(&b);
                for t in (0..140).map(f64::from) {
                    for x in 0..class.cranes as usize {
                        let rig = Work::at(&b, x, t).truck(0, Tractor::Conventional);
                        for part in [rig.tractor, rig.trailer] {
                            let near = still.iter().find(|p| {
                                let d = (**p - part.at).abs();
                                d.x < LONG_M / 2.0 + 1.3 && d.z < WIDE_M / 2.0 + 1.3
                            });
                            assert!(near.is_none(), "{depth_m} {t}: {part:?} {near:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_yard_stays_on_its_paving_and_off_the_apron() {
        for depth_m in [120.0, 200.0, 330.0] {
            let b = Berth {
                depth_m,
                length_m: 490.0,
                ..berth(SMALL)
            };
            for block in blocks(&b) {
                assert!(block.z + 1.3 < RAIL_M - b.class.gauge, "{block:?}");
                assert!(block.z - 14.5 > -depth_m, "{depth_m}: {block:?}");
                let reach = block.x.abs() + block.bays as f32 * BAY_M / 2.0;
                assert!(reach < b.length_m / 2.0, "{block:?}");
            }
        }
    }

    #[test]
    fn a_web_shop_has_no_containers_before_the_web() {
        let named = |year: CalendarYear| {
            let all = (0..500).map(|n| LIVERIES[livery(n, year)].name);
            all.filter(|n| ["sahara", "congo"].contains(n)).count()
        };
        assert_eq!(named(CalendarYear(1974)), 0);
        assert!(named(CalendarYear::PRESENT) > 20);
    }
}
