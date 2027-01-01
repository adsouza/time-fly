//! The ground at the great waterfalls: rasters of surveyed heights, 5 to 14 m apart, with the
//! river above the edge and the river below it, laid over the fields' ground.
//!
//! The inner field's texels lie 293 m apart, wider than most gorges, so a waterfall drawn from them
//! was a slope a river ran down. A patch ([`FallsPatch`]) holds the cliff itself: each node its
//! height and the water nearest it (its level, which way it runs and how fast, and whether it shows
//! there). The generator lays the patches of the region's falls (`timefly_worldgen::generate::falls`)
//! from [`crate::falls`]' surveys; [`crate::terrain`] reads them, and the `falls_*` functions of
//! `terrain_cdlod.wesl` mirror [`FallsGround`].
//!
//! **The rule.** Patches fold over the blended fields in order, before the ground features: within a
//! patch the ground goes from what lay under it, at the patch's edge, to the survey's, `shoulder_m`
//! in ([`FallsPatch::weight`]). The water is that of the last patch over a point: it stands over the
//! folded ground as deep as it stands over the survey's, and where the patch is dry there is none,
//! whatever the texels hold.
//!
//! **Hilly cities.** A patch of [`FallsPatch::land`] holds a city's hills
//! ([`crate::city_ground`]), or Central Park's ([`crate::landmarks::park_ground`]), and no water.
//! Each of its nodes has the share of the ground it takes in place of a water: all of it inland,
//! none on the shore and the lakes, where the ground and the water stay the fields' own.

use super::codec_io::{GridDecodeError, Reader, Writer};

/// How far below the ground the water level sits where there is no water (m).
pub const NO_WATER_DROP_M: f64 = 64.0;

/// What a land patch's row holds in place of its base (`FALLS_LAND_BASE_M` in terrain_cdlod.wesl).
const LAND_BASE_M: f32 = -1.0e6;
/// How far (m) to each side the light reads the ground on a falls' patch (`terrain_cdlod.wesl`'s
/// `falls_light_step`). A land patch's own step is its nodes'.
const FALLS_LIGHT_STEP_M: f32 = 8.0;
/// `UNDER_BRINK_M` in terrain_cdlod.wesl: how far (m) under a cliff's ground its nodes' water lies.
const UNDER_BRINK_M: f32 = 3.0;
/// `FOOT_MPS` in terrain_cdlod.wesl: how fast the water runs where a fall strikes it, which draws it
/// white.
const FOOT_MPS: f32 = 7.0;
/// `LEDGE_M` in terrain_cdlod.wesl: a river this far (m) over a fall's pool is the one above the brink.
const LEDGE_M: f32 = 3.0;
/// A node's water in one number an f32 holds exactly: the level in decimetres over the patch's base
/// (14 bits), the way it runs in 64ths of a turn from +x toward +z (6 bits), its speed in m/s (3
/// bits), and whether it shows at the node (1 bit).
const LEVEL_BITS: u32 = 14;
const WAY_BITS: u32 = 6;
const SPEED_BITS: u32 = 3;
const LEVEL_STEP_M: f32 = 0.1;
/// How far (m) over the nearest water the ground takes the terrain's whole detail relief: none on
/// a river's bed, whose rocks would stand out of the water.
const RELIEF_RISE_M: f32 = 4.0;

/// The water nearest a node.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NodeWater {
    /// Its level (m) over the patch's base.
    pub level_m: f32,
    /// The way it runs (64ths of a turn from +x toward +z) and its speed (m/s, 0 to 7; 0 under a brink).
    pub way: u8,
    pub speed_mps: u8,
    /// Whether it reaches the node: on it, or up to its bank's edge.
    pub shown: bool,
}

impl NodeWater {
    pub fn pack(self) -> f32 {
        let level = (self.level_m / LEVEL_STEP_M).round().max(0.0) as u32;
        let code = level.min((1 << LEVEL_BITS) - 1)
            | (u32::from(self.way) % (1 << WAY_BITS)) << LEVEL_BITS
            | u32::from(self.speed_mps).min((1 << SPEED_BITS) - 1) << (LEVEL_BITS + WAY_BITS)
            | u32::from(self.shown) << (LEVEL_BITS + WAY_BITS + SPEED_BITS);
        code as f32
    }

    pub fn unpack(code: f32) -> Self {
        let code = code as u32;
        Self {
            level_m: (code & ((1 << LEVEL_BITS) - 1)) as f32 * LEVEL_STEP_M,
            way: ((code >> LEVEL_BITS) & ((1 << WAY_BITS) - 1)) as u8,
            speed_mps: ((code >> (LEVEL_BITS + WAY_BITS)) & ((1 << SPEED_BITS) - 1)) as u8,
            shown: (code >> (LEVEL_BITS + WAY_BITS + SPEED_BITS)) & 1 == 1,
        }
    }

    /// The level (m over the base) it brings to the water round it, on ground `ground_m` over the
    /// base. A node with no speed stands under a brink: `level_m` is that of the water below, and
    /// its own water lies in the ground, or the river above would run on down the cliff.
    pub(crate) fn blended_m(self, ground_m: f32) -> f32 {
        if self.speed_mps > 0 {
            return self.level_m;
        }
        self.level_m.min(ground_m - UNDER_BRINK_M)
    }

    /// Whether it is a node under a brink that the river below reaches, on ground `ground_m` over
    /// the base.
    pub(crate) fn is_pool(self, ground_m: f32) -> bool {
        self.shown && self.speed_mps == 0 && self.level_m > ground_m
    }

    /// Its flow along the region's +x and +z at `mps`, for a patch turned by `yaw_rad`.
    fn flow(self, mps: f32, yaw_rad: f32) -> [f32; 2] {
        let a = f32::from(self.way) * (std::f32::consts::TAU / 64.0) + yaw_rad;
        [a.cos() * mps, a.sin() * mps]
    }
}

/// One surveyed raster: `columns × rows` nodes `step_m` apart, rows along the patch's own +v (its
/// +u turned a quarter from +x toward +z), about a centre in region-local metres.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FallsPatch {
    pub centre: [f32; 2],
    /// The angle of +u from +x toward +z.
    pub yaw_rad: f32,
    pub step_m: f32,
    /// How far in from its edge it takes over the ground.
    pub shoulder_m: f32,
    /// What the nodes' water levels count from (m).
    pub base_m: f32,
    pub columns: u32,
    pub rows: u32,
    /// Whether it holds a city's hills, with no water.
    pub land: bool,
    /// Per node, row by row: its height (m) and its water ([`NodeWater::pack`]), or on a land patch
    /// the share (0 to 1) of the ground it takes.
    pub nodes: Vec<[f32; 2]>,
}

/// What the falls' patches draw at a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FallsWater {
    /// The surface over the ground (m): negative where there is none.
    pub thickness_m: f32,
    /// Along the region's +x and +z (m/s).
    pub flow: [f32; 2],
}

/// The mean of the waters of some of a point's nodes.
#[derive(Default)]
struct Mean {
    share: f32,
    level: f32,
    running: f32,
    flow: [f32; 2],
}

impl Mean {
    fn add(&mut self, w: f32, level_m: f32, mps: f32, flow: [f32; 2]) {
        self.share += w;
        self.level += w * level_m;
        self.running += if mps > 0.0 { w } else { 0.0 };
        self.flow = [self.flow[0] + w * flow[0], self.flow[1] + w * flow[1]];
    }

    /// Over ground `ground_m` over the base, which its levels count from.
    fn water(&self, ground_m: f32) -> Option<FallsWater> {
        (self.share > 0.0).then(|| FallsWater {
            thickness_m: self.level / self.share - ground_m,
            flow: (self.flow).map(|f| {
                if self.running > 0.0 {
                    f / self.running
                } else {
                    0.0
                }
            }),
        })
    }
}

/// A point's four nodes in a patch and its place among them.
struct Taps {
    nodes: [[f32; 2]; 4],
    fu: f32,
    fv: f32,
}

impl Taps {
    fn weights(&self) -> [f32; 4] {
        let (u, v) = (self.fu, self.fv);
        [(1.0 - u) * (1.0 - v), u * (1.0 - v), (1.0 - u) * v, u * v]
    }

    fn height_m(&self) -> f32 {
        let [a, b, c, d] = self.nodes.map(|n| n[0]);
        let top = a + (b - a) * self.fu;
        let bottom = c + (d - c) * self.fu;
        top + (bottom - top) * self.fv
    }

    /// The share of the ground a land patch's nodes take.
    fn share(&self) -> f32 {
        let [a, b, c, d] = self.nodes.map(|n| n[1]);
        let top = a + (b - a) * self.fu;
        let bottom = c + (d - c) * self.fu;
        top + (bottom - top) * self.fv
    }
}

impl FallsPatch {
    /// Half its extent along u and v (m).
    fn half(&self) -> [f32; 2] {
        [self.columns, self.rows].map(|n| 0.5 * (n.max(1) - 1) as f32 * self.step_m)
    }

    /// A point's place in the patch's own axes, from its centre.
    fn own(&self, x: f32, z: f32) -> [f32; 2] {
        let (sin, cos) = self.yaw_rad.sin_cos();
        let (dx, dz) = (x - self.centre[0], z - self.centre[1]);
        [dx * cos + dz * sin, dz * cos - dx * sin]
    }

    /// How much of its ground a point takes: 0 on its edge and past it, 1 from `shoulder_m` in.
    pub fn weight(&self, x: f32, z: f32) -> f32 {
        let ([u, v], [hu, hv]) = (self.own(x, z), self.half());
        let inside = (hu - u.abs()).min(hv - v.abs());
        let t = (inside / self.shoulder_m).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn taps(&self, x: f32, z: f32) -> Taps {
        self.taps_own(self.own(x, z))
    }

    fn taps_own(&self, [u, v]: [f32; 2]) -> Taps {
        let [hu, hv] = self.half();
        let last = [self.columns, self.rows].map(|n| (n - 2) as f32);
        let (u, v) = ((u + hu) / self.step_m, (v + hv) / self.step_m);
        let (i, j) = (u.floor().clamp(0.0, last[0]), v.floor().clamp(0.0, last[1]));
        let k = j as usize * self.columns as usize + i as usize;
        let n = self.columns as usize;
        Taps {
            nodes: [k, k + 1, k + n, k + n + 1].map(|k| self.nodes[k]),
            fu: u - i,
            fv: v - j,
        }
    }

    /// The river above ends at its brink ([`NodeWater::blended_m`]). The one below stands level in to
    /// the cliff, over the nodes under the brink that it reaches: the falling water lands there.
    fn water(&self, taps: &Taps) -> FallsWater {
        let nodes = (taps.nodes).map(|n| (n[0] - self.base_m, NodeWater::unpack(n[1])));
        let ground = taps.height_m() - self.base_m;
        let pool = (nodes.iter())
            .filter(|(h, water)| water.is_pool(*h))
            .map(|(_, water)| water.level_m)
            .fold(f32::INFINITY, f32::min);
        let (mut river, mut foot) = (Mean::default(), Mean::default());
        for ((h, water), w) in nodes.into_iter().zip(taps.weights()) {
            if !water.shown {
                continue;
            }
            let mps = f32::from(water.speed_mps);
            let flow = water.flow(mps, self.yaw_rad);
            river.add(w, water.blended_m(h), mps, flow);
            if water.level_m < pool + LEDGE_M && pool.is_finite() {
                let mps = if water.is_pool(h) { FOOT_MPS } else { mps };
                foot.add(w, water.level_m, mps, water.flow(mps, self.yaw_rad));
            }
        }
        let river = river.water(ground).unwrap_or(FallsWater {
            thickness_m: -(NO_WATER_DROP_M as f32),
            flow: [0.0; 2],
        });
        foot.water(ground)
            .filter(|foot| foot.thickness_m > river.thickness_m)
            .unwrap_or(river)
    }

    /// The height (m over the base) of what is drawn at a point of its own axes: its water, or its
    /// ground where that is dry.
    pub(crate) fn surface_m(&self, u: f32, v: f32) -> f32 {
        let taps = self.taps_own([u, v]);
        taps.height_m() - self.base_m + self.water(&taps).thickness_m.max(0.0)
    }

    /// Whether a point lies over it, or within `margin` metres of it.
    fn near(&self, x: f64, z: f64, margin: f64) -> bool {
        let ([u, v], [hu, hv]) = (self.own(x as f32, z as f32), self.half());
        u.abs() < hu + margin as f32 && v.abs() < hv + margin as f32
    }

    /// How far (m) from its centre it reaches along x or z.
    pub fn reach_m(&self) -> f32 {
        let [u, v] = self.half();
        u.hypot(v)
    }

    /// Lifts the whole patch, ground and water, by `by` metres.
    pub fn raise(&mut self, by: f32) {
        self.base_m += by;
        for node in &mut self.nodes {
            node[0] += by;
        }
    }

    /// Where a point `[u, height over the base, v]` of the patch lies in the region.
    pub fn local(&self, [u, y, v]: [f32; 3]) -> [f32; 3] {
        let [dx, dz] = self.turned([u, v]);
        [self.centre[0] + dx, self.base_m + y, self.centre[1] + dz]
    }

    /// A way along the patch's u and v, as one along the region's x and z.
    pub fn turned(&self, [u, v]: [f32; 2]) -> [f32; 2] {
        let (sin, cos) = self.yaw_rad.sin_cos();
        [u * cos - v * sin, u * sin + v * cos]
    }

    /// The place in the region of the node at column `i` of row `j`.
    pub fn node_at(&self, i: usize, j: usize) -> [f32; 2] {
        let [hu, hv] = self.half();
        let (u, v) = (i as f32 * self.step_m - hu, j as f32 * self.step_m - hv);
        let [x, _, z] = self.local([u, 0.0, v]);
        [x, z]
    }

    /// The highest node within `radius` of a point.
    fn highest(&self, x: f64, z: f64, radius: f64) -> f32 {
        let ([u, v], [hu, hv]) = (self.own(x as f32, z as f32), self.half());
        // A square turned to the patch's axes lies in the circle round it.
        let reach = radius as f32 * std::f32::consts::SQRT_2;
        let nodes = |at: f32, half: f32, count: u32| {
            let last = (count - 1) as f32;
            let low = ((at - reach + half) / self.step_m).floor();
            let high = ((at + reach + half) / self.step_m).ceil();
            low.clamp(0.0, last) as usize..=high.clamp(0.0, last) as usize
        };
        let (across, down) = (nodes(u, hu, self.columns), nodes(v, hv, self.rows));
        down.flat_map(|j| &self.nodes[j * self.columns as usize..][across.clone()])
            .fold(f32::NEG_INFINITY, |a, n| a.max(n[0]))
    }

    /// Every `stride`-th node round its edge: its place in the region and its height.
    pub fn edge_nodes(&self, stride: usize) -> impl Iterator<Item = ([f32; 2], f32)> {
        let (columns, rows) = (self.columns as usize, self.rows as usize);
        let sides = (0..columns)
            .flat_map(move |i| [(i, 0), (i, rows - 1)])
            .chain((0..rows).flat_map(move |j| [(0, j), (columns - 1, j)]));
        sides
            .step_by(stride)
            .map(move |(i, j)| (self.node_at(i, j), self.nodes[j * columns + i][0]))
    }

    fn is_sound(&self) -> bool {
        self.columns > 1
            && self.rows > 1
            && self.nodes.len() as u64 == u64::from(self.columns) * u64::from(self.rows)
            && self.step_m > 0.0
            && self.shoulder_m > 0.0
    }
}

/// The patches of a region's falls, in the order they fold over the ground.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FallsGround {
    patches: Vec<FallsPatch>,
}

impl FallsGround {
    pub fn new(patches: Vec<FallsPatch>) -> Self {
        debug_assert!(patches.iter().all(FallsPatch::is_sound));
        Self { patches }
    }

    pub fn is_empty(&self) -> bool {
        self.patches.is_empty()
    }

    pub fn patches(&self) -> &[FallsPatch] {
        &self.patches
    }

    /// Whether a falls' patch lies over a point, or within `margin` metres of it.
    pub fn near(&self, x: f64, z: f64, margin: f64) -> bool {
        self.patches.iter().any(|p| !p.land && p.near(x, z, margin))
    }

    /// The ground at a point where the fields' is `ground` high.
    pub fn fold(&self, x: f32, z: f32, ground: f32) -> f32 {
        self.patches.iter().fold(ground, |ground, p| {
            let w = p.weight(x, z);
            if w <= 0.0 {
                return ground;
            }
            let taps = p.taps(x, z);
            let w = if p.land { w * taps.share() } else { w };
            ground + (taps.height_m() - ground) * w
        })
    }

    /// How far (m) to each side of a point the light reads the ground ([`crate::terrain::surface_normal`])
    /// where the fields' own way is `coarse`: `None` off the patches. On a land patch it goes from
    /// `coarse` to the nodes' step as the survey takes the ground over.
    pub fn light_step_m(&self, x: f32, z: f32, coarse: f32) -> Option<f32> {
        self.patches
            .iter()
            .filter_map(|p| {
                let w = p.weight(x, z);
                (w > 0.0).then(|| match p.land {
                    true => coarse + (p.step_m - coarse) * w * p.taps(x, z).share(),
                    false => FALLS_LIGHT_STEP_M,
                })
            })
            .reduce(f32::min)
    }

    /// The last falls' patch over a point.
    fn over(&self, x: f32, z: f32) -> Option<&FallsPatch> {
        self.patches
            .iter()
            .rev()
            .find(|p| !p.land && p.weight(x, z) > 0.0)
    }

    /// The water at a point under a falls' patch.
    pub fn water(&self, x: f32, z: f32) -> Option<FallsWater> {
        self.over(x, z).map(|p| p.water(&p.taps(x, z)))
    }

    /// The share of the terrain's detail relief left at a point: none on the water's bed.
    pub fn relief_share(&self, x: f32, z: f32) -> f32 {
        let Some(p) = self.over(x, z) else {
            return 1.0;
        };
        let taps = p.taps(x, z);
        let level = taps
            .nodes
            .iter()
            .map(|n| NodeWater::unpack(n[1]).level_m)
            .fold(0.0, f32::max);
        ((taps.height_m() - p.base_m - level) / RELIEF_RISE_M).clamp(0.0, 1.0)
    }

    /// How much of the ground at a point is a hilly city's survey. The terrain's detail relief is
    /// made up, so it keeps off by this share: streets and stairs lie on the survey's own ground.
    pub fn surveyed_share(&self, x: f32, z: f32) -> f32 {
        self.patches
            .iter()
            .filter(|p| p.land)
            .map(|p| (p, p.weight(x, z)))
            .filter(|(_, w)| *w > 0.0)
            .map(|(p, w)| w * p.taps(x, z).share())
            .fold(0.0, f32::max)
    }

    /// The highest node of the patches that reach within `radius` of a point.
    pub fn highest(&self, x: f64, z: f64, radius: f64) -> f32 {
        self.patches
            .iter()
            .filter(|p| p.near(x, z, radius))
            .map(|p| p.highest(x, z, radius))
            .fold(f32::NEG_INFINITY, f32::max)
    }

    /// The bytes it holds, by capacity.
    pub fn bytes(&self) -> usize {
        self.patches.iter().map(|p| p.nodes.capacity() * 8).sum()
    }

    /// The patches as the shader reads them (`falls_*` in `terrain_cdlod.wesl`), for a buffer whose
    /// next row is `start`: `[patches, 0, 0, 0]`; three rows a patch, `[centre x, z, cos, sin of the
    /// yaw]`, `[half u, half v, step, shoulder]` and `[columns, rows, first node row, base]`
    /// ([`LAND_BASE_M`] on a land patch); then each patch's nodes, two to a row.
    pub fn rows(&self, start: usize) -> Vec<[f32; 4]> {
        let mut rows = vec![[self.patches.len() as f32, 0.0, 0.0, 0.0]];
        let mut first = start + 1 + 3 * self.patches.len();
        for p in &self.patches {
            let (sin, cos) = p.yaw_rad.sin_cos();
            let [hu, hv] = p.half();
            rows.push([p.centre[0], p.centre[1], cos, sin]);
            rows.push([hu, hv, p.step_m, p.shoulder_m]);
            let base = if p.land { LAND_BASE_M } else { p.base_m };
            rows.push([p.columns as f32, p.rows as f32, first as f32, base]);
            first += p.nodes.len().div_ceil(2);
        }
        for p in &self.patches {
            rows.extend(p.nodes.chunks(2).map(|n| {
                let b = n.get(1).copied().unwrap_or_default();
                [n[0][0], n[0][1], b[0], b[1]]
            }));
        }
        rows
    }

    pub(super) fn write(&self, w: &mut Writer) {
        w.u32(self.patches.len() as u32);
        for p in &self.patches {
            for v in [
                p.centre[0],
                p.centre[1],
                p.yaw_rad,
                p.step_m,
                p.shoulder_m,
                p.base_m,
            ] {
                w.f32(v);
            }
            w.u32(p.columns);
            w.u32(p.rows);
            w.u8(u8::from(p.land));
            w.f32s(p.nodes.as_flattened());
        }
    }

    pub(super) fn read(r: &mut Reader) -> Result<Self, GridDecodeError> {
        let count = r.u32()?;
        let mut patches = Vec::new();
        for _ in 0..count {
            let patch = FallsPatch {
                centre: [r.f32()?, r.f32()?],
                yaw_rad: r.f32()?,
                step_m: r.f32()?,
                shoulder_m: r.f32()?,
                base_m: r.f32()?,
                columns: r.u32()?,
                rows: r.u32()?,
                land: r.u8()? != 0,
                nodes: r.f32s()?.as_chunks().0.to_vec(),
            };
            if !patch.is_sound() {
                return Err(GridDecodeError::Invalid("falls patch"));
            }
            patches.push(patch);
        }
        Ok(Self { patches })
    }
}

/// Three patches: a river 60 m over a gorge whose own river runs on, another partly over it, and
/// north of both a city's hills with a lake among them, for byte round trips and the shader's
/// checks.
#[cfg(any(test, feature = "test-tables"))]
pub fn test_falls(x: f32, z: f32) -> FallsGround {
    let patch = |centre: [f32; 2], yaw_rad: f32, columns: u32, rows: u32| {
        let nodes = (0..rows)
            .flat_map(|j| (0..columns).map(move |i| (i, j)))
            .map(|(i, j)| {
                let (u, v) = (
                    i as f32 / (columns - 1) as f32,
                    j as f32 / (rows - 1) as f32,
                );
                let across = (v - 0.5).abs();
                let above = u < 0.45;
                let under_brink = !above && ((i - 1) as f32 / (columns - 1) as f32) < 0.45;
                let level = if above { 72.0 - 3.0 * u } else { 10.0 - u };
                let wet = across < 0.2;
                let bank = if above {
                    74.0 + 9.0 * across
                } else {
                    60.0 * across
                };
                let height = if wet {
                    level - 3.0
                } else {
                    level.max(bank) + 1.0
                };
                let water = NodeWater {
                    level_m: level,
                    way: (4 + 7 * (j % 3)) as u8,
                    speed_mps: if under_brink {
                        0
                    } else {
                        (1 + (i + j) % 7) as u8
                    },
                    shown: across < 0.24,
                };
                [150.0 + height, water.pack()]
            })
            .collect();
        FallsPatch {
            centre,
            yaw_rad,
            step_m: 10.0,
            shoulder_m: 80.0,
            base_m: 150.0,
            columns,
            rows,
            land: false,
            nodes,
        }
    };
    FallsGround::new(vec![
        patch([x, z], 0.4, 61, 40),
        patch([x + 220.0, z + 130.0], -1.1, 33, 51),
        test_hills(x + 40.0, z - 700.0),
    ])
}

/// A land patch of hills 40 m high over ground at 150 m, with a lake's share of 0 in the middle.
#[cfg(any(test, feature = "test-tables"))]
fn test_hills(x: f32, z: f32) -> FallsPatch {
    let (columns, rows, step_m) = (61, 47, 24.0);
    let nodes = (0..rows)
        .flat_map(|j| (0..columns).map(move |i| (i as f32, j as f32)))
        .map(|(i, j)| {
            let hills = 170.0 + 20.0 * (i * 0.6).sin() * (j * 0.45).cos();
            let lake = ((i - 30.0).hypot(j - 23.0) * step_m / 90.0 - 1.0).clamp(0.0, 1.0);
            [hills, lake]
        })
        .collect();
    FallsPatch {
        centre: [x, z],
        yaw_rad: 0.15,
        step_m,
        shoulder_m: 200.0,
        base_m: 150.0,
        columns,
        rows,
        land: true,
        nodes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nodes_water_survives_its_packing() {
        for (level_m, way, speed_mps, shown) in [
            (0.0, 0, 0, false),
            (1638.3, 63, 7, true),
            (52.7, 17, 3, true),
        ] {
            let water = NodeWater {
                level_m,
                way,
                speed_mps,
                shown,
            };
            let back = NodeWater::unpack(water.pack());
            assert!((back.level_m - level_m).abs() < 1e-3);
            assert_eq!(
                (back.way, back.speed_mps, back.shown),
                (way, speed_mps, shown)
            );
        }
    }

    #[test]
    fn a_patch_takes_the_ground_over_from_its_edge_in() {
        let falls = test_falls(1000.0, -400.0);
        let p = &falls.patches()[0];
        assert_eq!(p.weight(1000.0, -400.0), 1.0);
        let (sin, cos) = p.yaw_rad.sin_cos();
        let at = |u: f32, v: f32| (1000.0 + u * cos - v * sin, -400.0 + u * sin + v * cos);
        let (x, z) = at(-300.0, 0.0);
        assert!(p.weight(x, z) < 1e-4, "its edge");
        let (x, z) = at(-260.0, 0.0);
        assert!((p.weight(x, z) - 0.5).abs() < 1e-3, "half its shoulder in");
        let only = FallsGround::new(vec![p.clone()]);
        let survey = p.taps(x, z).height_m();
        assert!((only.fold(x, z, 400.0) - 0.5 * (survey + 400.0)).abs() < 0.01);
        // As deep over the folded ground as over the survey's.
        assert!((only.water(x, z).unwrap().thickness_m - 3.0).abs() < 0.2);
    }

    #[test]
    fn the_river_drops_over_the_edge_and_the_land_beside_it_is_dry() {
        let p = test_falls(0.0, 0.0).patches()[0].clone();
        let falls = FallsGround::new(vec![p.clone()]);
        let (sin, cos) = p.yaw_rad.sin_cos();
        let level = |u: f32, v: f32| {
            let (x, z) = (u * cos - v * sin, u * sin + v * cos);
            let w = falls.water(x, z).unwrap();
            (falls.fold(x, z, 0.0) + w.thickness_m, w)
        };
        let ((above, a), (below, b)) = (level(-100.0, 0.0), level(100.0, 0.0));
        assert!(above > 215.0 && below < 165.0, "{above} {below}");
        assert!(a.thickness_m > 2.0 && b.thickness_m > 2.0);
        assert!(a.flow[0].hypot(a.flow[1]) > 0.5);
        let (_, dry) = level(0.0, 110.0);
        assert_eq!(dry.thickness_m, -(NO_WATER_DROP_M as f32));
        assert!(falls.water(2000.0, 0.0).is_none());
        assert_eq!(falls.fold(2000.0, 0.0, 37.0), 37.0);
        assert_eq!(falls.relief_share(-100.0 * cos, -100.0 * sin), 0.0);
        assert_eq!(falls.relief_share(2000.0, 0.0), 1.0);
    }

    #[test]
    fn the_river_above_ends_at_its_brink_and_does_not_run_down_the_cliff() {
        let p = test_falls(0.0, 0.0).patches()[0].clone();
        let row = (p.rows / 2 * p.columns) as usize;
        let nodes = &p.nodes[row..row + p.columns as usize];
        let foot = nodes.iter().position(|n| n[0] < 190.0).unwrap();
        let along = |share: f32| {
            let u = (foot as f32 - 1.0 + share) * p.step_m - p.half()[0];
            let [x, _, z] = p.local([u, 0.0, 0.0]);
            p.water(&p.taps(x, z))
        };
        for share in [0.6, 0.7, 0.8, 0.9] {
            assert!(
                along(share).thickness_m < 0.0,
                "{share}: {:?}",
                along(share)
            );
        }
        // It keeps its pace up to the brink, and the river below reaches the cliff, white there.
        let brink = along(0.2);
        assert!(brink.thickness_m > 0.0 && brink.flow[0].hypot(brink.flow[1]) > 0.9);
        let level = |share: f32| {
            let u = (foot as f32 - 1.0 + share) * p.step_m - p.half()[0];
            p.surface_m(u, 0.0)
        };
        for share in [1.0, 1.2, 1.5, 1.9] {
            let water = along(share);
            assert!(water.thickness_m > 2.0, "{share}: {water:?}");
            // Its levels are kept to a tenth of a metre.
            assert!((level(share) - level(2.0)).abs() < 0.15, "{share}");
        }
        let struck = along(1.0);
        assert!(struck.flow[0].hypot(struck.flow[1]) > 6.0);
        // The nodes under it hold the level of the water below, for the surface drawn beside them.
        let under = NodeWater::unpack(nodes[foot][1]);
        assert!(under.speed_mps == 0 && under.level_m < 10.0);
    }

    #[test]
    fn a_citys_hills_take_the_ground_by_their_share_and_hold_no_water() {
        let p = test_hills(0.0, 0.0);
        let hills = FallsGround::new(vec![p.clone()]);
        // A node of full share, and the lake's in the middle.
        let [x, z] = p.node_at(12, 23);
        assert!((hills.fold(x, z, 30.0) - p.nodes[23 * 61 + 12][0]).abs() < 0.01);
        assert_eq!(hills.fold(0.0, 0.0, 30.0), 30.0);
        assert_eq!(hills.fold(2000.0, 0.0, 30.0), 30.0);
        // To the falls' readers it isn't there.
        assert!(hills.water(x, z).is_none() && !hills.near(f64::from(x), f64::from(z), 0.0));
        assert_eq!(hills.relief_share(x, z), 1.0);
        // The made-up bumps keep off the hills, but not the lake or the land beyond.
        assert_eq!(hills.surveyed_share(x, z), 1.0);
        assert_eq!(hills.surveyed_share(0.0, 0.0), 0.0);
        assert_eq!(hills.surveyed_share(2000.0, 0.0), 0.0);
        // The light reads the hills a node to each side, and the lake as the fields' own ground.
        assert!((hills.light_step_m(x, z, 293.0).unwrap() - 24.0).abs() < 0.01);
        assert_eq!(hills.light_step_m(0.0, 0.0, 293.0), Some(293.0));
        assert_eq!(hills.light_step_m(2000.0, 0.0, 293.0), None);
    }

    #[test]
    fn the_highest_node_is_told_from_those_near_a_point() {
        let mut p = test_hills(300.0, -200.0);
        p.nodes[10 * 61 + 50][0] = 900.0;
        let hills = FallsGround::new(vec![p.clone()]);
        let [x, z] = p.node_at(50, 10).map(f64::from);
        assert_eq!(hills.highest(x - 90.0, z + 90.0, 100.0), 900.0);
        assert!(hills.highest(x - 400.0, z + 300.0, 100.0) < 200.0);
        assert_eq!(hills.highest(5000.0, 0.0, 100.0), f32::NEG_INFINITY);
    }

    #[test]
    fn a_damaged_patch_is_refused() {
        let mut falls = test_falls(0.0, 0.0);
        falls.patches[0].columns += 1;
        let mut w = Writer(Vec::new());
        falls.write(&mut w);
        assert!(FallsGround::read(&mut Reader::new(&w.0)).is_err());
    }
}
