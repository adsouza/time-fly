//! The doors along a platform's edge ([`Gates`]): a screen beside each car of the train that
//! stands there, whose leaves slide with the car's own, and a wall on to either end of the
//! platform.
//!
//! A screen is built about the middle of its car at the height of the platform: `x` along the
//! train and `z` towards the platform. Cars are the same from either end, so one screen does for
//! all of a train. The colours and the breadths of the posts are Claude's from photographs.

use bevy_math::{Quat, Vec3};
use bevy_mesh::Mesh;
use timefly_core::transport::subway::gates::Gates;
use timefly_core::transport::subway::trains::{Service, Stock};

use super::super::interior::Light;
use super::super::letters;
use super::super::paint::{ALL, Colour, Paint, dim, rgb};
use super::cabin::Block;
use super::shape::Shape;
use super::{Pose, Way};

/// How far (m) in from the platform's edge the leaves stand, and the posts and panes behind them, nearer to
/// the platform; and half as thick as each is.
const LEAF_OFF_M: f32 = 0.09;
const PANE_OFF_M: f32 = 0.19;
const THIN_M: f32 = 0.025;
/// How much wider (m) than the train's doorway theirs is, on either side: it need not stop just so.
const SPARE_M: f32 = 0.14;
/// The width (m) of a post, a rail and a leaf's frame.
const POST_M: f32 = 0.08;
const RAIL_M: f32 = 0.06;
/// The height (m) of the kerb under the panes.
const KERB_M: f32 = 0.12;
/// Less than this (m) from the last car to the platform's end is left open.
const LEAST_END_M: f32 = 0.4;
/// The metal and the glass.
const METAL: u32 = 0xc3_c8_cb;
const GLASS: u32 = 0xc9_e4_e6;

/// The heights (m) over the platform that one kind of them has: its leaves' tops, and its own.
fn heights(kind: Gates) -> [f32; 2] {
    match kind {
        Gates::Tall => [2.1, 2.55],
        Gates::Low => [1.38, 1.5],
    }
}

/// How far (m) in from the platform's edge they reach.
const DEEP_M: f32 = PANE_OFF_M + 0.06;

/// Opaque faces, and those of glass.
pub struct Pane {
    pub frame: Mesh,
    pub glass: Mesh,
}

/// The models of a platform's screens.
pub struct Screens {
    /// Beside a car: what stays, and the leaves that slide ahead and back.
    pub fixed: Pane,
    pub fore: Pane,
    pub aft: Pane,
    /// The wall from a train's end to the platform's, where there is any.
    pub end: Option<Pane>,
}

/// Where a platform's screens stand, and what the fly meets of them.
#[derive(Clone, Debug)]
pub struct Row {
    kind: Gates,
    stock: Stock,
    /// How far (m) from the middle of a car they stand: at the platform's edge, but clear of it.
    face_m: f32,
    /// Beside each car, and the walls at the ends: the middle, and the turn about the vertical.
    pub cars: Vec<(Vec3, f32)>,
    pub ends: Vec<(Vec3, f32)>,
    /// How long (m) one of those is.
    end_m: f32,
}

/// Half the breadth of their doorways.
fn half_door_m(stock: Stock) -> f32 {
    Shape::of(stock).door_half_m + SPARE_M
}

impl Row {
    /// Those of the platform that `service`'s trains stop at.
    pub fn new(kind: Gates, way: &Way, service: &Service) -> Self {
        // `z` is to the right of a train that goes along `x`.
        let turn = if way.side > 0.0 {
            0.0
        } else {
            std::f32::consts::PI
        };
        let place = |pose: Pose| {
            let about = if pose.turned {
                std::f32::consts::PI
            } else {
                0.0
            };
            (pose.at, pose.yaw - about + turn)
        };
        let cars = way.cars(&service.stood(), service.cars).map(place);
        let hall = way.length_m();
        let end_m = (hall - service.length_m() as f32) / 2.0;
        let end = |from: f32, to: f32| {
            let (a, b) = (way.point(from), way.point(to));
            let (mid, along) = ((a + b) / 2.0, b - a);
            let at = Vec3::new(mid.x, way.floor, mid.y);
            (at, (-along.y).atan2(along.x) + turn)
        };
        let ends = [end(0.0, end_m), end(hall - end_m, hall)];
        Self {
            kind,
            stock: service.stock,
            face_m: way.edge_m.max(service.stock.half_width_m() as f32),
            cars: cars.collect(),
            ends: ends.into_iter().filter(|_| end_m > LEAST_END_M).collect(),
            end_m,
        }
    }

    /// How far (m) a leaf slides.
    pub fn slide_m(&self) -> f32 {
        half_door_m(self.stock) - POST_M
    }

    /// Their models, with a stripe in the colour of `route`.
    pub fn screens(&self, route: Option<&str>) -> Screens {
        let stripe = route.map_or(rgb(METAL), |r| rgb(letters::route(r)[0]));
        let long = !self.ends.is_empty();
        Screens {
            fixed: self.fixed(stripe),
            fore: self.leaves(1.0),
            aft: self.leaves(-1.0),
            end: long.then(|| self.wall(stripe)),
        }
    }

    /// How far (m) from the train's side they reach.
    pub fn deep_m(&self) -> f32 {
        self.face_m + DEEP_M - self.stock.half_width_m() as f32
    }

    /// The stretches of a screen between its doorways.
    fn stretches(&self) -> Vec<[f32; 2]> {
        let end = self.stock.length_m() as f32 / 2.0;
        let half = half_door_m(self.stock);
        let mut from = -end;
        let mut found = Vec::new();
        for door in Shape::of(self.stock).doors {
            found.push([from, door - half]);
            from = door + half;
        }
        found.push([from, end]);
        found
    }

    fn fixed(&self, stripe: Colour) -> Pane {
        let mut build = Build::new(self);
        for [a, b] in self.stretches() {
            build.panes(a, b);
        }
        let half = half_door_m(self.stock);
        match self.kind {
            Gates::Tall => {
                let end = self.stock.length_m() as f32 / 2.0;
                build.header(-end, end, stripe);
            }
            // Each leaf's motor stands beside its door.
            Gates::Low => {
                let doors = Shape::of(self.stock).doors.iter();
                for x in doors.flat_map(|d| [1.0, -1.0].map(|side| d + side * (half + 0.2))) {
                    build.motor(x, stripe);
                }
            }
        }
        build.done()
    }

    fn wall(&self, stripe: Colour) -> Pane {
        let mut build = Build::new(self);
        let half = self.end_m / 2.0;
        build.panes(-half, half);
        if self.kind == Gates::Tall {
            build.header(-half, half, stripe);
        }
        build.done()
    }

    fn leaves(&self, way: f32) -> Pane {
        let mut build = Build::new(self);
        let half = half_door_m(self.stock);
        for door in Shape::of(self.stock).doors {
            build.leaf(door + way * half / 2.0, half / 2.0);
        }
        build.done()
    }

    /// What there is to meet beside a car, in the screen's own metres, with its doors open or shut.
    pub fn blocks(&self, open: bool) -> Vec<Block> {
        let end = self.stock.length_m() as f32 / 2.0;
        let [door, top] = heights(self.kind);
        if !open {
            return vec![self.block([-end, end], [0.0, top])];
        }
        let walls = self.stretches().into_iter();
        let mut all: Vec<_> = walls.map(|s| self.block(s, [0.0, top])).collect();
        if self.kind == Gates::Tall {
            all.push(self.block([-end, end], [door, top]));
        }
        all
    }

    /// And of a wall at the platform's end.
    pub fn end_block(&self) -> Block {
        let half = self.end_m / 2.0;
        self.block([-half, half], [0.0, heights(self.kind)[1]])
    }

    /// From the car's side to the platform's side of the screen: the fly has no room between them.
    fn block(&self, [a, b]: [f32; 2], [low, high]: [f32; 2]) -> Block {
        let (side, deep) = (self.stock.half_width_m() as f32, self.deep_m());
        Block {
            centre: Vec3::new((a + b) / 2.0, (low + high) / 2.0, side + deep / 2.0),
            half: Vec3::new((b - a) / 2.0, (high - low) / 2.0, deep / 2.0),
        }
    }
}

/// The point `p` of a screen at `place`.
pub fn beside((at, yaw): (Vec3, f32), p: Vec3) -> Vec3 {
    at + Quat::from_rotation_y(yaw) * p
}

struct Build {
    kind: Gates,
    /// The platform's edge.
    side: f32,
    frame: Paint,
    glass: Paint,
}

impl Build {
    fn new(row: &Row) -> Self {
        Self {
            kind: row.kind,
            side: row.face_m,
            frame: Paint::default(),
            glass: Paint::default(),
        }
    }

    fn done(self) -> Pane {
        Pane {
            frame: self.frame.mesh(),
            glass: self.glass.mesh(),
        }
    }

    fn block(&mut self, [a, b]: [f32; 2], [low, high]: [f32; 2], [near, far]: [f32; 2], c: Colour) {
        let centre = Vec3::new((a + b) / 2.0, (low + high) / 2.0, (near + far) / 2.0);
        let half = Vec3::new((b - a) / 2.0, (high - low) / 2.0, (far - near) / 2.0);
        self.frame
            .block(centre, Vec3::X, half, dim(c, Light::WALL), ALL);
    }

    /// Glass seen from both sides.
    fn pane(&mut self, [a, b]: [f32; 2], [low, high]: [f32; 2], z: f32) {
        let corners = [[a, low], [b, low], [b, high], [a, high]];
        for towards in [Vec3::Z, Vec3::NEG_Z] {
            let corners = corners.map(|[x, y]| Vec3::new(x, y, z));
            self.glass
                .quad(corners, dim(rgb(GLASS), Light::WALL), towards);
        }
    }

    /// Posts with glass between them, from `a` to `b`.
    fn panes(&mut self, a: f32, b: f32) {
        /// About as wide as a pane is.
        const WIDE_M: f32 = 1.6;
        let [high, top] = heights(self.kind);
        let z = self.side + PANE_OFF_M;
        let deep = [z - THIN_M, z + THIN_M];
        let metal = rgb(METAL);
        self.block([a, b], [0.0, KERB_M], deep, dim(metal, 0.7));
        if self.kind == Gates::Low {
            self.block([a, b], [high, top], [z - 0.05, z + 0.05], metal);
        }
        let count = ((b - a) / WIDE_M).round().max(1.0);
        let step = (b - a - POST_M) / count;
        for i in 0..=count as usize {
            let post = a + step * i as f32;
            self.block([post, post + POST_M], [KERB_M, high], deep, metal);
            if i < count as usize {
                self.pane([post + POST_M, post + step], [KERB_M, high], z);
            }
        }
    }

    /// The box along over the panes and the doorways that has the doors' motors in it, with the
    /// line's colour on it.
    fn header(&mut self, a: f32, b: f32, stripe: Colour) {
        let [door, top] = heights(self.kind);
        let near = self.side + PANE_OFF_M + THIN_M;
        let deep = [self.side + LEAF_OFF_M - THIN_M, near];
        self.block([a, b], [door, top], deep, rgb(METAL));
        let band = [door + 0.06, door + 0.16];
        self.block([a, b], band, [near, near + 0.01], stripe);
    }

    /// One leaf of a door about `x`.
    fn leaf(&mut self, x: f32, half: f32) {
        let high = heights(self.kind)[0];
        let z = self.side + LEAF_OFF_M;
        let deep = [z - THIN_M, z + THIN_M];
        let [a, b] = [x - half, x + half];
        let metal = dim(rgb(METAL), 0.92);
        for [from, to] in [[a, a + POST_M], [b - POST_M, b]] {
            self.block([from, to], [0.02, high], deep, metal);
        }
        for [low, top] in [[0.02, 0.02 + RAIL_M], [high - RAIL_M, high]] {
            self.block([a + POST_M, b - POST_M], [low, top], deep, metal);
        }
        self.pane([a + POST_M, b - POST_M], [0.02 + RAIL_M, high - RAIL_M], z);
    }

    fn motor(&mut self, x: f32, stripe: Colour) {
        let top = heights(self.kind)[1];
        let deep = [self.side + PANE_OFF_M - 0.05, self.side + DEEP_M];
        let wide = [x - 0.2, x + 0.2];
        self.block(wide, [0.0, top - 0.14], deep, rgb(METAL));
        self.block(wide, [top - 0.14, top + 0.01], deep, stripe);
    }
}
