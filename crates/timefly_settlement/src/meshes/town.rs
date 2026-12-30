//! The town houses of Europe (`timefly_core::settlement::europe`), their parish church, and the
//! street block they stand in past the houses' own range.
//!
//! - **Houses** ([`town_house`]): each fills its lot from party wall to party wall, its front on
//!   +z. The near mesh and the distant one (the block tier's, in the kit's mean colours) share
//!   one outline, chimneys and all, so a street keeps its skyline where the tiers change.
//!   `COLOR.g` carries the height of the windowed wall under the roof ([`Builder::head`]), so
//!   the shader fits whole storeys of sash windows below the eaves.
//! - **Street blocks** ([`street_block`]): rows of houses round open yards, a stretch of roof at
//!   a time, each stretch at its own height. The rows are as deep as the houses in metres on a
//!   block of any size, so the vertex shader places them: a vertex names its stretch, how far
//!   it stands in from the street and its level (`settlement.wesl`'s `street_block_vertex`).
use super::{Builder, Mesh, Openings, Part, Vec3};
use Part::{Roof, Wall};
use timefly_core::settlement::architecture::Design;

/// Every design [`town_house`] draws.
pub const TOWN_HOUSES: [Design; 9] = [
    Design::TerraceHouse,
    Design::ParapetHouse,
    Design::GableHouse,
    Design::JettyHouse,
    Design::MansardHouse,
    Design::TileHouse,
    Design::ParishChurch,
    Design::BayHouse,
    Design::BayPair,
];

/// A town house's profile: a convex outline across its extrusion, as (across, up) points.
type Outline<'a> = &'a [(f32, f32)];

/// Which way an outline runs: along the street (its points are (z, y)), or back from it (x, y).
#[derive(Copy, Clone, PartialEq)]
enum Run {
    Along,
    Back,
}

/// A house being built, near or distant.
struct House {
    b: Builder,
    distant: bool,
}

/// A wall's windows and the share of the height they stop at.
type Front = (Openings, f32);
const BLANK: Front = (Openings::None, 0.);

impl House {
    /// The convex polygon `corners` facing away from `inside`.
    fn face(&mut self, mut corners: Vec<Vec3>, inside: Vec3, part: Part, front: Front) {
        let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
        let mid = corners.iter().copied().sum::<Vec3>() / corners.len() as f32;
        if normal.dot(mid - inside) < 0. {
            corners.reverse();
        }
        (self.b.openings, self.b.head) = front;
        self.b.polygon(&corners, part, self.distant);
        (self.b.openings, self.b.head) = BLANK;
    }

    /// The solid of `outline` from `from` to `to`: each side's part by its slope (upright walls,
    /// the rest roof), `ends` the windows of its two ends (at `from`, at `to`) and `sides` those
    /// of its upright sides (on the outline's negative side, on its positive). A distant house
    /// leaves out its floor.
    fn solid(
        &mut self,
        run: Run,
        outline: Outline,
        [from, to]: [f32; 2],
        ends: [Front; 2],
        sides: [Front; 2],
    ) {
        let at = |along: f32, (across, y): (f32, f32)| match run {
            Run::Along => Vec3::new(along, y, across),
            Run::Back => Vec3::new(across, y, along),
        };
        let n = outline.len() as f32;
        let (sum, up) = outline
            .iter()
            .fold((0., 0.), |(a, b), p| (a + p.0, b + p.1));
        let inside = at((from + to) / 2., (sum / n, up / n));
        for (along, front) in [(from, ends[0]), (to, ends[1])] {
            let cap = outline.iter().map(|&p| at(along, p)).collect();
            self.face(cap, inside, Wall, front);
        }
        for (k, &p) in outline.iter().enumerate() {
            let q = outline[(k + 1) % outline.len()];
            let upright = (p.0 - q.0).abs() < 1e-4;
            let floor = (p.1 - q.1).abs() < 1e-4 && p.1 < up / n;
            if floor && self.distant {
                continue;
            }
            let quad = vec![at(from, p), at(to, p), at(to, q), at(from, q)];
            let (part, front) = match (upright, floor) {
                (true, _) => (Wall, sides[usize::from(p.0 > sum / n)]),
                (_, true) => (Wall, BLANK),
                _ => (Roof, BLANK),
            };
            self.face(quad, inside, part, front);
        }
    }

    /// The box between `lo` and `hi`, `front` on its +z face.
    fn block(&mut self, lo: [f32; 3], hi: [f32; 3], front: Front) {
        let outline = [
            (lo[0], lo[1]),
            (hi[0], lo[1]),
            (hi[0], hi[1]),
            (lo[0], hi[1]),
        ];
        self.solid(
            Run::Back,
            &outline,
            [lo[2], hi[2]],
            [BLANK, front],
            [BLANK; 2],
        );
    }

    /// A chimney stack over `x` and `z` from within the roof at `y` up to the full height, its
    /// pots' dark mouths its top.
    fn stack(&mut self, x: [f32; 2], y: f32, z: [f32; 2]) {
        self.block([x[0], y, z[0]], [x[1], 1., z[1]], BLANK);
    }
}

/// A terrace house's eaves and its ridge along the street: a slope of about 30 degrees over
/// three storeys.
const TERRACE_EAVES: f32 = 0.7;
const TERRACE_RIDGE: f32 = 0.93;
/// A parapet house's parapet, the roof behind it at the party walls, and at the gutter between
/// them (the London roof, unseen from the street).
const PARAPET: f32 = 0.93;
const PARAPET_ROOF: f32 = 0.915;
const PARAPET_GUTTER: f32 = 0.83;
/// A gable house's eaves along its sides, and the shoulders of its stepped gable: each step's
/// half width and top.
const GABLE_EAVES: f32 = 0.58;
const GABLE_RIDGE: f32 = 0.87;
const GABLE_STEPS: [(f32, f32); 4] = [(0.5, 0.61), (0.36, 0.71), (0.22, 0.81), (0.09, 0.93)];
/// A jettied house's first floor, out over its ground floor, its eaves and its ridge.
const JETTY_FLOOR: f32 = 0.27;
const JETTY_EAVES: f32 = 0.6;
const JETTY_RIDGE: f32 = 0.93;
const JETTY_OUT: f32 = 0.42;
/// A mansard house's cornice, and the break of its roof: (in from the front, up).
const MANSARD_EAVES: f32 = 0.77;
const MANSARD_BREAK: (f32, f32) = (0.41, 0.92);
/// A tile house's walls, under a low roof out over the street.
const TILE_EAVES: f32 = 0.86;
const TILE_WALL: f32 = 0.47;

/// A bay-and-gable house's eaves and its ridge along the street; how far out its front wall, its
/// gabled wing and its bay stand; the wing's share of its front, and its gable's top.
const BAY_EAVES: f32 = 0.67;
const BAY_RIDGE: f32 = 0.93;
const BAY_WALL: f32 = 0.4;
const BAY_WING: f32 = 0.455;
const BAY_SHARE: f32 = 0.57;
const BAY_GABLE: f32 = 0.955;

/// The mesh of a town house or the parish church; `distant` is the block tier's.
pub fn town_house(design: Design, distant: bool) -> Mesh {
    use Openings::{ChurchWindow, SashFront, SashRear, TimberWall};
    let mut h = House {
        b: Builder::default(),
        distant,
    };
    match design {
        Design::ParapetHouse => {
            // Two valleys' halves meet at the gutter between the party walls, a hair into each
            // other so that each stays closed.
            for side in [-1., 1.] {
                h.solid(
                    Run::Back,
                    &[
                        (-0.001 * side, 0.),
                        (0.5 * side, 0.),
                        (0.5 * side, PARAPET_ROOF),
                        (-0.001 * side, PARAPET_GUTTER),
                    ],
                    [-0.5, 0.47],
                    [(SashRear, PARAPET_GUTTER - 0.02), BLANK],
                    [BLANK; 2],
                );
            }
            h.block(
                [-0.5, 0., 0.455],
                [0.5, PARAPET, 0.5],
                (SashFront, PARAPET - 0.05),
            );
            h.stack([-0.5, -0.37], 0.8, [0.1, 0.27]);
            if !distant {
                h.stack([-0.5, -0.38], 0.8, [-0.32, -0.18]);
            }
        }
        Design::GableHouse => {
            h.solid(
                Run::Back,
                &[
                    (-0.5, 0.),
                    (0.5, 0.),
                    (0.5, GABLE_EAVES),
                    (0., GABLE_RIDGE),
                    (-0.5, GABLE_EAVES),
                ],
                [-0.5, 0.46],
                [(SashRear, GABLE_EAVES), BLANK],
                [BLANK; 2],
            );
            let mut foot = 0.;
            for (k, &(half, top)) in GABLE_STEPS.iter().enumerate() {
                let front = if k == 0 { (SashFront, top) } else { BLANK };
                h.block([-half, foot, 0.455], [half, top, 0.5], front);
                foot = top;
            }
            h.stack([-0.1, 0.1], 0.74, [-0.36, -0.24]);
        }
        Design::JettyHouse => {
            let wall = |head| (TimberWall, head);
            h.block(
                [-0.5, 0., -0.495],
                [0.5, JETTY_FLOOR, JETTY_OUT],
                (TimberWall, JETTY_FLOOR),
            );
            h.solid(
                Run::Back,
                &[
                    (-0.5, JETTY_FLOOR),
                    (0.5, JETTY_FLOOR),
                    (0.5, JETTY_EAVES),
                    (0., JETTY_RIDGE),
                    (-0.5, JETTY_EAVES),
                ],
                [-0.5, 0.5],
                [wall(JETTY_EAVES), wall(JETTY_EAVES)],
                [BLANK; 2],
            );
            h.stack([0.2, 0.38], 0.62, [-0.3, -0.16]);
        }
        Design::MansardHouse => {
            let (z, y) = MANSARD_BREAK;
            h.solid(
                Run::Along,
                &[
                    (-0.5, 0.),
                    (0.5, 0.),
                    (0.5, MANSARD_EAVES),
                    (z, y),
                    (0., 0.96),
                    (-z, y),
                    (-0.5, MANSARD_EAVES),
                ],
                [-0.5, 0.5],
                [BLANK; 2],
                [(SashRear, MANSARD_EAVES), (SashFront, MANSARD_EAVES)],
            );
            if !distant {
                for x in [-0.32, 0., 0.32] {
                    h.block(
                        [x - 0.055, 0.785, 0.36],
                        [x + 0.055, 0.885, 0.487],
                        (Openings::Dormer, 0.885),
                    );
                }
            }
            h.stack([-0.5, -0.44], 0.85, [-0.26, 0.26]);
        }
        Design::TileHouse => {
            h.solid(
                Run::Along,
                &[
                    (-TILE_WALL, 0.),
                    (TILE_WALL, 0.),
                    (TILE_WALL, TILE_EAVES),
                    (-TILE_WALL, TILE_EAVES),
                ],
                [-0.5, 0.5],
                [BLANK; 2],
                [(SashRear, TILE_EAVES), (SashFront, TILE_EAVES)],
            );
            h.solid(
                Run::Along,
                &[
                    (-0.5, TILE_EAVES - 0.01),
                    (0.5, TILE_EAVES - 0.01),
                    (0., 0.97),
                ],
                [-0.5, 0.5],
                [BLANK; 2],
                [BLANK; 2],
            );
            h.stack([0.26, 0.36], 0.87, [-0.22, -0.13]);
        }
        Design::ParishChurch => church(&mut h, (ChurchWindow, 0.2)),
        Design::BayHouse => bay_houses(&mut h, &[[-0.5, 0.5]]),
        Design::BayPair => bay_houses(&mut h, &[[-0.5, 0.], [0.5, 0.]]),
        _ => {
            h.solid(
                Run::Along,
                &[
                    (-0.5, 0.),
                    (0.5, 0.),
                    (0.5, TERRACE_EAVES),
                    (0., TERRACE_RIDGE),
                    (-0.5, TERRACE_EAVES),
                ],
                [-0.5, 0.5],
                [BLANK; 2],
                [(SashRear, TERRACE_EAVES), (SashFront, TERRACE_EAVES)],
            );
            h.stack([-0.5, -0.36], 0.84, [-0.09, 0.07]);
        }
    }
    h.b.mesh()
}

/// Toronto's bay-and-gable houses under one roof, each from the side its bay stands on to its
/// door's: a wing under a steep gable with a canted bay of two storeys up its front, and the
/// door and a window over it set back beside the wing.
fn bay_houses(h: &mut House, houses: &[[f32; 2]]) {
    use Openings::{BalconySlab, SashFront, SashRear};
    let windows = (SashRear, BAY_EAVES);
    h.solid(
        Run::Along,
        &[
            (-0.5, 0.),
            (BAY_WALL, 0.),
            (BAY_WALL, BAY_EAVES),
            (-0.05, BAY_RIDGE),
            (-0.5, BAY_EAVES),
        ],
        [-0.5, 0.5],
        [BLANK; 2],
        [windows, BLANK],
    );
    for &[bay, door] in houses {
        let across = |t: f32| bay + (door - bay) * t;
        let span = |a: f32, b: f32| {
            let [p, q] = [across(a), across(b)];
            [p.min(q), p.max(q)]
        };
        let [x0, x1] = span(0., BAY_SHARE);
        let mid = (x0 + x1) / 2.;
        h.solid(
            Run::Back,
            &[
                (x0, 0.),
                (x1, 0.),
                (x1, BAY_EAVES),
                (mid, BAY_GABLE),
                (x0, BAY_EAVES),
            ],
            [0.1, BAY_WING],
            [BLANK, windows],
            [BLANK; 2],
        );
        // Short of a pair's party wall, where the two would share an edge.
        let [d0, d1] = span(BAY_SHARE, 0.998);
        h.block(
            [d0, 0., 0.3],
            [d1, BAY_EAVES - 0.01, BAY_WALL + 0.004],
            (SashFront, BAY_EAVES - 0.01),
        );
        canted_bay(h, [x0, x1], BAY_EAVES - 0.05);
        if !h.distant {
            // The bargeboards.
            for x in [x0, x1] {
                // Short of each other at the top, where the two would share an edge.
                let mid = mid + (x - mid) * 0.004;
                h.solid(
                    Run::Back,
                    &[
                        (x, BAY_EAVES - 0.045),
                        (x, BAY_EAVES),
                        (mid, BAY_GABLE),
                        (mid, BAY_GABLE - 0.045),
                    ],
                    [BAY_WING - 0.002, BAY_WING + 0.006],
                    [BLANK, (BalconySlab, 0.)],
                    [BLANK; 2],
                );
            }
        }
    }
    // One porch and one chimney, which a pair shares over its party wall.
    let doors = houses
        .iter()
        .map(|&[bay, door]| [bay + (door - bay) * BAY_SHARE, door]);
    let ends = || doors.clone().flatten();
    let [d0, d1] = [ends().fold(1., f32::min), ends().fold(-1., f32::max)];
    if !h.distant {
        h.block([d0, 0.3, BAY_WALL], [d1, 0.325, 0.475], (BalconySlab, 0.));
    }
    let stack = if houses.len() > 1 {
        [-0.06, 0.06]
    } else {
        [0.38, 0.5]
    };
    h.stack(stack, 0.8, [-0.14, -0.04]);
}

/// A bay of two storeys up to `top` on the wing between `x0` and `x1`, its cheeks askew.
fn canted_bay(h: &mut House, [x0, x1]: [f32; 2], top: f32) {
    let w = x1 - x0;
    let plan = [
        (x0 + 0.08 * w, BAY_WING - 0.005),
        (x0 + 0.26 * w, 0.5),
        (x1 - 0.26 * w, 0.5),
        (x1 - 0.08 * w, BAY_WING - 0.005),
    ];
    let at = |(x, z): (f32, f32), y: f32| Vec3::new(x, y, z);
    let inside = Vec3::new((x0 + x1) / 2., top / 2., BAY_WING);
    let windows = (Openings::SashRear, top);
    for pair in plan.windows(2) {
        let [p, q] = [pair[0], pair[1]];
        let wall = vec![at(p, 0.), at(q, 0.), at(q, top), at(p, top)];
        h.face(wall, inside, Wall, windows);
    }
    let [a, b, c, d] = plan;
    let [left, right] = [a, d].map(|p| at(p, top + 0.05));
    let back = vec![at(d, top), at(d, 0.), at(a, 0.), at(a, top), left, right];
    h.face(back, inside, Wall, BLANK);
    h.face(plan.map(|p| at(p, 0.)).to_vec(), inside, Wall, BLANK);
    h.face(
        vec![left, at(b, top), at(c, top), right],
        inside,
        Roof,
        BLANK,
    );
    h.face(vec![left, at(a, top), at(b, top)], inside, Roof, BLANK);
    h.face(vec![right, at(c, top), at(d, top)], inside, Roof, BLANK);
}

/// A parish church along x: a west tower under a spire, pinnacles at its corners, a nave
/// between low aisles, and a lower chancel at the east.
fn church(h: &mut House, windows: Front) {
    let gabled = |half: f32, eaves: f32, ridge: f32| {
        [
            (-half, 0.),
            (half, 0.),
            (half, eaves),
            (0., ridge),
            (-half, eaves),
        ]
    };
    let blind = [BLANK; 2];
    h.solid(
        Run::Along,
        &gabled(0.33, windows.1, 0.32),
        [-0.33, 0.29],
        blind,
        [windows; 2],
    );
    h.solid(
        Run::Along,
        &gabled(0.24, 0.16, 0.25),
        [0.28, 0.5],
        [BLANK, (Openings::ChurchWindow, 0.16)],
        blind,
    );
    let aisle = [
        (-0.5, 0.),
        (0.5, 0.),
        (0.5, 0.1),
        (0.32, 0.14),
        (-0.32, 0.14),
        (-0.5, 0.1),
    ];
    h.solid(
        Run::Along,
        &aisle,
        [-0.27, 0.25],
        blind,
        [(Openings::ChurchWindow, 0.1); 2],
    );
    let (x, z) = ([-0.5, -0.31], 0.215);
    h.block(
        [x[0], 0., -z],
        [x[1], 0.56, z],
        (Openings::ChurchWindow, 0.54),
    );
    let (mid, half) = ((x[0] + x[1]) / 2., 0.084);
    let foot = [
        (half, -z * 0.88),
        (-half, -z * 0.88),
        (-half, z * 0.88),
        (half, z * 0.88),
    ]
    .map(|(dx, z)| Vec3::new(mid + dx, 0.55, z));
    let tip = Vec3::new(mid, 1., 0.);
    let inside = Vec3::new(mid, 0.6, 0.);
    for k in 0..4 {
        h.face(vec![foot[k], foot[(k + 1) % 4], tip], inside, Roof, BLANK);
    }
    h.face(foot.to_vec(), inside, Roof, BLANK);
    if !h.distant {
        for dx in x {
            for dz in [-z, z] {
                let lo = [dx.min(dx * 0.95 - 0.0155), 0.55, dz - 0.03 - dz * 0.12];
                h.block(lo, [lo[0] + 0.018, 0.63, lo[2] + 0.05], BLANK);
            }
        }
    }
}

/// How a distant street block's roofs stand.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Skyline {
    /// Slopes to the street and the yard at about 36 degrees.
    Pitched,
    /// Low roofs behind parapets, and the south's low tile.
    Low,
    /// Steep below the break, nearly flat above.
    Mansard,
    /// Flat roofs, row by row at their own heights.
    Flat,
    /// Houses packed over the whole block, no rows: flat roofs at their own heights.
    Packed,
}

impl Skyline {
    pub const ALL: [Self; 5] = [
        Self::Pitched,
        Self::Low,
        Self::Mansard,
        Self::Flat,
        Self::Packed,
    ];

    /// The roofs over a block of `design`, `None` where it is no town house.
    pub fn of(design: Design) -> Option<Self> {
        match design {
            Design::TerraceHouse
            | Design::GableHouse
            | Design::JettyHouse
            | Design::BayHouse
            | Design::BayPair => Some(Self::Pitched),
            Design::ParapetHouse | Design::TileHouse => Some(Self::Low),
            Design::MansardHouse => Some(Self::Mansard),
            _ => None,
        }
    }

    /// The roofs over a block of houses drawn with `mesh` (an index in
    /// [`MESHES`](super::MESHES)), the flat ones `packed` over all of it or in rows: every tradition's block
    /// has a roofline of its houses' heights from afar. `None` for the round and tented forms.
    pub fn over(mesh: u16, packed: bool) -> Option<Self> {
        let design = usize::from(mesh)
            .checked_sub(super::regional_index(Design::ALL[0]).into())
            .and_then(|k| Design::ALL.get(k).copied());
        if let Some(skyline) = design.and_then(Self::of) {
            return Some(skyline);
        }
        if design.is_some_and(Design::is_rowhouse) {
            return None;
        }
        let name = super::MESHES[usize::from(mesh)];
        let own = match name {
            "gabled_house" | "thatched_house" | "porch_house" | "veranda_house" | "shelter"
            | "hipped_house" | "stilt_house" => Self::Pitched,
            "ChineseHouse" | "Hanok" | "Minka" | "TimberFrame" | "Turf" | "Kancha"
            | "MayaHouse" | "ShopHouse" | "FalseFront" | "FrontierHotel" | "Saloon" | "Livery" => {
                Self::Pitched
            }
            "house" | "courtyard_house" | "low_rise" | "flats" | "small_court" | "lime_terrace"
            | "SahelHouse" | "WindTower" | "MayaRange" | "EarthHouse" => Self::Flat,
            _ => return None,
        };
        // Pitched roofs crowd in rows too: only flat ones read as one mass of plots.
        Some(if packed && own == Self::Flat {
            Self::Packed
        } else {
            own
        })
    }

    /// The mean height of its houses, as a share of its instance's: the tallest reach the top.
    pub fn mean(self) -> f32 {
        match self {
            Self::Packed => PACKED_MEAN,
            _ => STRETCH_MEAN,
        }
    }

    /// The slope (rise over run) of its roofs; the steep slope's where it breaks.
    fn slope(self) -> f32 {
        match self {
            Self::Pitched => 0.72,
            Self::Low => 0.34,
            Self::Mansard => 1.6,
            Self::Flat | Self::Packed => 0.04,
        }
    }
}

/// The stretches of roof along a block's long sides and its short ones.
pub const LONG_STRETCHES: usize = 4;
pub const SHORT_STRETCHES: usize = 1;
/// The side a street block's range in the yard is coded as, after its four rows.
const YARD_RANGE: usize = 4;
/// The rows' depth in the unit form, before the shader lays them out in metres.
const ROW: f32 = 0.2;
/// A block's stretches stand between a share of its instance's height and all of it, so their
/// mean is this share of it: the instance is that much taller than its houses' mean.
pub const STRETCH_MEAN: f32 = 0.87;
/// The same for the houses of a packed block, which differ more (`settlement.wesl`).
pub const PACKED_MEAN: f32 = 0.78;
/// The plots a packed block is drawn as, along x and z: near, and past
/// [`STREET_BLOCK_DETAIL_M`](crate::tiles::STREET_BLOCK_DETAIL_M).
const PACKED_PLOTS: [[usize; 2]; 2] = [[6, 3], [3, 2]];
/// The levels a vertex may stand at (`UV_0.y` less 8 times its stretch).
const GROUND: u32 = 0;
const EAVES: u32 = 1;
const RIDGE: u32 = 2;
const BREAK: u32 = 3;
/// Added to the level of a row drawn as one stretch at the stretches' mean height.
const WHOLE_ROW: u32 = 4;
/// How far in from the street and the yard a mansard breaks, as a share of the row's depth.
const BREAK_IN: f32 = 0.16;

/// A street block of town houses past their own range: closed rows round open yards (module
/// docs). `UV_0` is (the share of the row's depth in from the street, 8 × stretch + level),
/// a stretch numbered 4 × side + its place, the sides +z, −z, +x, −x; `COLOR.a` the slope.
/// A fifth side is the range of mews or workshops in the yard: the shader sets it there where
/// the block has one, at the seed's length and height.
///
/// The `distant` one, for past [`STREET_BLOCK_DETAIL_M`](crate::tiles::STREET_BLOCK_DETAIL_M),
/// has a third of the triangles: a long side is one stretch at the mean height, and nothing
/// stands in the yard.
pub fn street_block(skyline: Skyline, distant: bool) -> Mesh {
    if skyline == Skyline::Packed {
        return packed_block(PACKED_PLOTS[usize::from(distant)]);
    }
    let mut b = Builder::default();
    let slope = skyline.slope();
    let mut outline = vec![(0., GROUND), (0., EAVES)];
    match skyline {
        Skyline::Mansard => {
            outline.extend([(BREAK_IN, BREAK), (0.5, RIDGE), (1. - BREAK_IN, BREAK)])
        }
        _ => outline.push((0.5, RIDGE)),
    }
    outline.extend([(1., EAVES), (1., GROUND)]);
    let y = |level| match level {
        GROUND => 0.,
        EAVES => 0.7,
        BREAK => 0.9,
        _ => 1.,
    };
    let sides = if distant { YARD_RANGE } else { YARD_RANGE + 1 };
    for side in 0..sides {
        let long = side < 2 || side == YARD_RANGE;
        let whole = if distant && long { WHOLE_ROW } else { 0 };
        let (n, half) = match side {
            0 | 1 if distant => (1, 0.5),
            0 | 1 => (LONG_STRETCHES, 0.5),
            YARD_RANGE => (1, 0.5),
            _ => (SHORT_STRETCHES, 0.5 - ROW),
        };
        let out = if side % 2 == 0 { 1. } else { -1. };
        for k in 0..n {
            let ends = [k, k + 1].map(|k| half * (2. * k as f32 / n as f32 - 1.));
            let stretch = (4 * side + k) as f32;
            let at = |along: f32, (inset, level): (f32, u32)| {
                let across = out * (0.5 - inset * ROW);
                let p = if long {
                    Vec3::new(along, y(level), across)
                } else {
                    Vec3::new(across, y(level), along)
                };
                (p, [inset, 8. * stretch + (level + whole) as f32])
            };
            let inside = at((ends[0] + ends[1]) / 2., (0.5, EAVES)).0 - Vec3::Y * 0.3;
            for pair in outline.windows(2) {
                let part = if pair.iter().any(|p| p.1 == GROUND) {
                    Wall
                } else {
                    Roof
                };
                let quad = [
                    at(ends[0], pair[0]),
                    at(ends[1], pair[0]),
                    at(ends[1], pair[1]),
                    at(ends[0], pair[1]),
                ];
                stretch_face(&mut b, &quad, inside, part, Openings::StreetBlock, slope);
            }
            // A short side runs into the long ones, whose roofs cover its ends from afar.
            for along in ends.into_iter().filter(|_| long || !distant) {
                let cap: Vec<_> = outline.iter().map(|&p| at(along, p)).collect();
                stretch_face(&mut b, &cap, inside, Wall, Openings::StreetBlock, slope);
            }
        }
    }
    // The yards, just over the ground.
    let half = 0.5 - ROW;
    let yard = [(-half, -half), (-half, half), (half, half), (half, -half)]
        .map(|(x, z)| (Vec3::new(x, 0.05, z), [0., 0.]));
    stretch_face(&mut b, &yard, Vec3::ZERO, Roof, Openings::StreetYard, slope);
    b.mesh()
}

/// A block packed with houses past their own range, one box a plot of `plots` (along x and z);
/// the shader sets each to its own height. `UV_0` is (the plot's number, the place along the
/// wall from the plot's middle), `COLOR.a` the plot's half width along the wall.
fn packed_block(plots: [usize; 2]) -> Mesh {
    let mut b = Builder::default();
    let half = plots.map(|n| 0.5 / n as f32);
    for i in 0..plots[0] {
        for k in 0..plots[1] {
            let mid = [i, k].map(|v| v as f32 + 0.5);
            let (x, z) = (2. * half[0] * mid[0] - 0.5, 2. * half[1] * mid[1] - 0.5);
            let lo = Vec3::new(x - half[0], 0., z - half[1]);
            let hi = Vec3::new(x + half[0], 1., z + half[1]);
            let first = b.positions.len();
            b.lidded_walls(lo, hi, Wall, Roof, true);
            for v in first..b.positions.len() {
                let [px, _, pz] = b.positions[v];
                let [nx, ny, _] = b.normals[v];
                let (along, width) = if nx.abs() > 0.5 {
                    (pz - z, half[1])
                } else {
                    (px - x, half[0])
                };
                let code = if ny > 0.5 {
                    Openings::PackedRoof
                } else {
                    Openings::PackedWall
                };
                b.uvs[v] = [(i * plots[1] + k) as f32, along];
                b.colours[v][2] = code as u8 as f32 / 255.;
                b.colours[v][3] = width;
            }
        }
    }
    b.mesh()
}

/// One flat face of a [`street_block`], facing away from `inside`, its vertices' places in
/// `UV_0`.
fn stretch_face(
    b: &mut Builder,
    corners: &[(Vec3, [f32; 2])],
    inside: Vec3,
    part: Part,
    code: Openings,
    slope: f32,
) {
    let mut corners = corners.to_vec();
    let [p, q, r] = [0, 1, 2].map(|k| corners[k].0);
    let mid = corners.iter().map(|c| c.0).sum::<Vec3>() / corners.len() as f32;
    if (q - p).cross(r - p).dot(mid - inside) < 0. {
        corners.reverse();
    }
    let first = b.positions.len();
    let places: Vec<Vec3> = corners.iter().map(|c| c.0).collect();
    b.openings = code;
    b.polygon(&places, part, true);
    for (k, (_, uv)) in corners.iter().enumerate() {
        b.uvs[first + k] = *uv;
        b.colours[first + k][3] = slope;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_mesh::VertexAttributeValues::{Float32x2, Float32x3, Float32x4};

    struct Read {
        at: Vec<Vec3>,
        normal: Vec<Vec3>,
        uv: Vec<[f32; 2]>,
        colour: Vec<[f32; 4]>,
        triangles: usize,
    }

    fn read(mesh: &Mesh) -> Read {
        let v3 = |a| match mesh.attribute(a) {
            Some(Float32x3(v)) => v.iter().copied().map(Vec3::from).collect(),
            _ => panic!("three floats"),
        };
        let Some(Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else {
            panic!("uvs");
        };
        let Some(Float32x4(colour)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else {
            panic!("colours");
        };
        Read {
            at: v3(Mesh::ATTRIBUTE_POSITION),
            normal: v3(Mesh::ATTRIBUTE_NORMAL),
            uv: uv.clone(),
            colour: colour.clone(),
            triangles: mesh.indices().expect("indices").len() / 3,
        }
    }

    /// Each house has a street front of windows on +z and a roof with a chimney at its top;
    /// its distant mesh keeps the outline for far fewer triangles.
    #[test]
    fn a_distant_town_house_keeps_the_near_ones_outline() {
        for design in TOWN_HOUSES {
            let (near, far) = (
                read(&town_house(design, false)),
                read(&town_house(design, true)),
            );
            let name = design.name();
            // A pair is two houses.
            let more = if design == Design::BayPair { 5 } else { 4 };
            let most = |triangles: usize| triangles * more / 4;
            assert!(
                near.triangles <= most(super::super::MAX_FORM_TRIANGLES),
                "{name}"
            );
            assert!(far.triangles <= most(84), "{name}: {}", far.triangles);
            assert!(far.triangles <= near.triangles, "{name}");
            for (mesh, block) in [(&near, false), (&far, true)] {
                let top = mesh.at.iter().fold(0f32, |h, p| h.max(p.y));
                assert!((top - 1.).abs() < 1e-5, "{name} {top}");
                for (p, c) in mesh.at.iter().zip(&mesh.colour) {
                    assert!(
                        p.x.abs() <= 0.5001 && p.z.abs() <= 0.5001 && p.y >= 0.,
                        "{name} {p}"
                    );
                    assert_eq!(c[1] > 0.5, block, "{name}");
                    assert!(c[1] >= 0., "{name}");
                }
            }
            // The windows, their wall's top and the way they face are the same in both.
            let windows = |mesh: &Read| {
                let mut all: Vec<_> = (0..mesh.at.len())
                    .filter(|&k| (17.5..22.5).contains(&(mesh.colour[k][2] * 255.)))
                    .filter(|&k| (mesh.colour[k][2] * 255.).round() as u8 != Openings::Dormer as u8)
                    .map(|k| {
                        let q = |v: f32| (v * 1000.).round() as i32;
                        let p = mesh.at[k];
                        let head = mesh.colour[k][1].fract() / super::super::HEAD_CODE;
                        (q(p.x), q(p.y), q(p.z), q(mesh.normal[k].z), q(head))
                    })
                    .collect();
                all.sort_unstable();
                all
            };
            let near = windows(&near);
            assert_eq!(near, windows(&far), "{name}");
            assert!(!near.is_empty(), "{name}");
            if design != Design::ParishChurch {
                assert!(near.iter().any(|w| w.3 == 1000), "{name} has a front");
            }
        }
    }

    /// The street block codes what the shader lays out: every stretch's vertices name it, its
    /// sides and its levels, and the ridge stands midway between the street and the yard.
    #[test]
    fn a_street_block_codes_its_rows() {
        for (skyline, distant) in Skyline::ALL
            .into_iter()
            .filter(|&s| s != Skyline::Packed)
            .flat_map(|s| [(s, false), (s, true)])
        {
            let mesh = read(&street_block(skyline, distant));
            let most = if distant { 70 } else { 260 };
            assert!(mesh.triangles <= most, "{skyline:?}: {}", mesh.triangles);
            let mut stretches = std::collections::BTreeSet::new();
            for k in 0..mesh.at.len() {
                let code = (mesh.colour[k][2] * 255.).round() as u8;
                assert_eq!(mesh.colour[k][1], 1., "in the block tier");
                assert_eq!(mesh.colour[k][3], skyline.slope());
                if code == Openings::StreetYard as u8 {
                    assert!(mesh.normal[k].y > 0.99);
                    continue;
                }
                assert_eq!(code, Openings::StreetBlock as u8);
                let [inset, place] = mesh.uv[k];
                let (stretch, level) = (place as u32 / 8, place as u32 % 8 % WHOLE_ROW);
                assert_eq!(place as u32 % 8 >= WHOLE_ROW, distant && stretch < 8);
                stretches.insert(stretch);
                assert!((0. ..=1.).contains(&inset));
                assert_eq!(level == RIDGE, inset == 0.5, "{inset} {level}");
                assert_eq!(level == GROUND, mesh.at[k].y == 0.);
                let p = mesh.at[k];
                let across = [p.z, -p.z, p.x, -p.x, p.z][stretch as usize / 4];
                assert!((across - (0.5 - inset * ROW)).abs() < 1e-5);
            }
            let long = if distant { 1 } else { LONG_STRETCHES as u32 };
            let sides = YARD_RANGE as u32 + u32::from(!distant);
            let want: Vec<u32> = (0..2)
                .flat_map(|side| (0..long).map(move |k| 4 * side + k))
                .chain((2..sides).map(|side| 4 * side))
                .collect();
            assert_eq!(stretches.into_iter().collect::<Vec<_>>(), want);
        }
    }

    /// A packed block fills its whole outline with plots under flat roofs, each vertex naming
    /// its plot and the width of its wall.
    #[test]
    fn a_packed_block_codes_its_plots() {
        for (distant, [nx, nz]) in [(false, PACKED_PLOTS[0]), (true, PACKED_PLOTS[1])] {
            let mesh = read(&street_block(Skyline::Packed, distant));
            assert!(mesh.triangles <= 10 * nx * nz, "{}", mesh.triangles);
            let mut roofed = vec![0f32; nx * nz];
            for (k, p) in mesh.at.iter().enumerate() {
                let [plot, along] = mesh.uv[k];
                let [_, tier, code, width] = mesh.colour[k];
                assert_eq!(tier, 1., "in the block tier");
                let i = (plot as usize / nz) as f32;
                let j = (plot as usize % nz) as f32;
                let mid = [(i + 0.5) / nx as f32 - 0.5, (j + 0.5) / nz as f32 - 0.5];
                let half = [0.5 / nx as f32, 0.5 / nz as f32];
                assert!((p.x - mid[0]).abs() < half[0] + 1e-5);
                assert!((p.z - mid[1]).abs() < half[1] + 1e-5);
                assert!((along.abs() - width).abs() < 1e-5, "{along} {width}");
                if mesh.normal[k].y > 0.5 {
                    assert_eq!((code * 255.).round(), f32::from(Openings::PackedRoof as u8));
                    assert_eq!(p.y, 1.);
                    // Four corners a roof.
                    roofed[plot as usize] += half[0] * half[1];
                } else {
                    assert_eq!((code * 255.).round(), f32::from(Openings::PackedWall as u8));
                }
            }
            assert!(roofed.iter().all(|&a| a > 0.));
            assert!((roofed.iter().sum::<f32>() - 1.).abs() < 1e-4);
        }
    }

    /// Every tradition's houses have a roofline from afar; only round and tented forms, and
    /// Brooklyn's own rows, keep their plain mass.
    #[test]
    fn every_box_like_house_has_a_roofline() {
        let bare = |mesh: &str| {
            let at = super::super::MESHES.iter().position(|m| *m == mesh);
            let at = at.expect("a mesh of that name") as u16;
            [false, true].map(|packed| Skyline::over(at, packed))
        };
        for mesh in ["house", "courtyard_house", "SahelHouse"] {
            assert_eq!(
                bare(mesh),
                [Some(Skyline::Flat), Some(Skyline::Packed)],
                "{mesh}"
            );
        }
        for mesh in ["porch_house", "gabled_house", "ChineseHouse"] {
            assert_eq!(bare(mesh), [Some(Skyline::Pitched); 2], "{mesh}");
        }
        assert_eq!(bare("TerraceHouse"), [Some(Skyline::Pitched); 2]);
        assert_eq!(bare("Brownstone"), [None; 2]);
        assert_eq!(bare("MarbleRowhouse"), [None; 2]);
        assert_eq!(Skyline::Packed.mean(), PACKED_MEAN);
        assert_eq!(Skyline::Flat.mean(), STRETCH_MEAN);
    }

    /// The shader's constants are this module's.
    #[test]
    fn the_shader_lays_the_rows_out_as_the_mesh_codes_them() {
        let shader = include_str!("../../../timefly/assets/shaders/settlement.wesl");
        let steep = Skyline::Mansard.slope();
        let pitched = Skyline::Pitched.slope();
        for line in [
            format!("const STREET_ROW: f32 = {ROW};"),
            format!("const YARD_RANGE: u32 = {YARD_RANGE}u;"),
            format!("const WHOLE_ROW: u32 = {WHOLE_ROW}u;"),
            format!("const STRETCH_MEAN: f32 = {STRETCH_MEAN};"),
            format!("const STRETCH_LEAST: f32 = {:.2};", 2. * STRETCH_MEAN - 1.),
            format!("const HEAD_CODE: f32 = {};", super::super::HEAD_CODE),
            format!("const SASH_FRONT: u32 = {}u;", Openings::SashFront as u8),
            format!(
                "const STREET_BLOCK: u32 = {}u;",
                Openings::StreetBlock as u8
            ),
            format!(
                "const CHURCH_WINDOW: u32 = {}u;",
                Openings::ChurchWindow as u8
            ),
            format!(
                "const CHURCH_STONE: u32 = {}u;",
                timefly_core::settlement::layout::MATERIAL_MONUMENT.0
            ),
            format!("const STREET_YARD: u32 = {}u;", Openings::StreetYard as u8),
            format!("const PACKED_ROOF: u32 = {}u;", Openings::PackedRoof as u8),
            format!("const PACKED_WALL: u32 = {}u;", Openings::PackedWall as u8),
            format!("const PACKED_LEAST: f32 = {:.2};", 2. * PACKED_MEAN - 1.),
        ] {
            assert!(shader.contains(&line), "{line}");
        }
        let split: f32 = shader
            .split_once("const MANSARD_SLOPE: f32 = ")
            .and_then(|(_, rest)| rest.split(';').next())
            .and_then(|v| v.parse().ok())
            .expect("MANSARD_SLOPE");
        assert!(pitched < split && split < steep);
    }
}
