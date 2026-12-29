//! The shapes of what grows and lies on the bed ([`Grown`]): each is built where it stands into one
//! mesh for its tile ([`Shapes`]), painted in its vertices, in the material of everything under
//! water ([`super::submerged`]). A leaf gives way to the water by its sway, which rides in the
//! colour's alpha ([`Shapes::push`]).

use std::f32::consts::{PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use timefly_core::vegetation::bed_life::Grown;

/// Leaves are drawn with half the cuts and stand farther apart on the web.
const FINE: bool = cfg!(not(target_arch = "wasm32"));
/// The shade at a plant's foot, over its own colour.
const FOOT_SHADE: f32 = 0.45;

// Linear colours.
const GREEN: Vec3 = Vec3::new(0.085, 0.19, 0.035);
const YELLOW_GREEN: Vec3 = Vec3::new(0.19, 0.24, 0.045);
const DEEP_GREEN: Vec3 = Vec3::new(0.035, 0.105, 0.035);
const REED: Vec3 = Vec3::new(0.17, 0.20, 0.07);
const PAD_BELOW: Vec3 = Vec3::new(0.15, 0.055, 0.045);
const PAD: Vec3 = Vec3::new(0.10, 0.22, 0.05);
const LILY_WHITE: Vec3 = Vec3::new(0.86, 0.84, 0.80);
const LILY_PINK: Vec3 = Vec3::new(0.82, 0.30, 0.44);
const LILY_HEART: Vec3 = Vec3::new(0.86, 0.55, 0.05);
const LOTUS_LEAF: Vec3 = Vec3::new(0.12, 0.27, 0.12);
const LOTUS_PINK: Vec3 = Vec3::new(0.86, 0.27, 0.42);
const LOTUS_YELLOW: Vec3 = Vec3::new(0.86, 0.74, 0.30);
const LOTUS_HEART: Vec3 = Vec3::new(0.80, 0.60, 0.10);
const KELP: Vec3 = Vec3::new(0.16, 0.115, 0.022);
const KELP_FLOAT: Vec3 = Vec3::new(0.27, 0.20, 0.05);
const BARK: Vec3 = Vec3::new(0.055, 0.042, 0.028);
const HEARTWOOD: Vec3 = Vec3::new(0.18, 0.12, 0.065);
const SLIME: Vec3 = Vec3::new(0.06, 0.085, 0.022);
const RED_WEED: Vec3 = Vec3::new(0.19, 0.028, 0.035);
const LIME: Vec3 = Vec3::new(0.46, 0.42, 0.34);
const DARK_HOLE: Vec3 = Vec3::new(0.03, 0.025, 0.022);

/// The colours living coral and sponges come in.
const CORALS: [Vec3; 6] = [
    Vec3::new(0.38, 0.25, 0.085),
    Vec3::new(0.27, 0.30, 0.09),
    Vec3::new(0.46, 0.17, 0.16),
    Vec3::new(0.21, 0.15, 0.36),
    Vec3::new(0.42, 0.33, 0.20),
    Vec3::new(0.12, 0.25, 0.30),
];
const FANS: [Vec3; 3] = [
    Vec3::new(0.30, 0.07, 0.30),
    Vec3::new(0.46, 0.10, 0.045),
    Vec3::new(0.48, 0.33, 0.06),
];
const SPONGES: [Vec3; 4] = [
    Vec3::new(0.50, 0.33, 0.05),
    Vec3::new(0.46, 0.13, 0.05),
    Vec3::new(0.33, 0.15, 0.34),
    Vec3::new(0.40, 0.31, 0.20),
];

/// Where and how one of them stands.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stand {
    /// Its foot, about the tile's middle (m).
    pub foot: Vec3,
    pub tall_m: f32,
    pub yaw: f32,
    pub shade: f32,
    /// The way the water runs, as long as it bends a leaf (0 still, 1 flat along the bed); x, z.
    pub drift: Vec2,
    /// The bed's rise per metre along x and z.
    pub slope: Vec2,
}

impl Stand {
    /// The `k`th of its own chances, 0 to 1.
    fn chance(&self, k: usize) -> f32 {
        let seed = self.shade.to_bits() ^ self.yaw.to_bits().rotate_left(13);
        let mut h = seed ^ (k as u32).wrapping_mul(0x9e37_79b9);
        for m in [0x2c1b_3c6du32, 0x297a_2d39] {
            h ^= h >> 15;
            h = h.wrapping_mul(m);
        }
        (h ^ (h >> 16)) as f32 / u32::MAX as f32
    }

    fn pick(&self, colours: &[Vec3]) -> Vec3 {
        let k = (self.shade * colours.len() as f32) as usize;
        colours[k.min(colours.len() - 1)] * (0.8 + 0.4 * self.chance(91))
    }
}

/// The mesh of a tile as it is built.
#[derive(Default)]
pub(super) struct Shapes {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

/// A point along a stem or a leaf.
#[derive(Clone, Copy)]
struct Joint {
    at: Vec3,
    half_width: f32,
    colour: Vec3,
    sway_m: f32,
}

impl Shapes {
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
        .with_inserted_indices(Indices::U32(self.indices))
    }

    /// A vertex that the water moves by up to `sway_m`: the colour's alpha is what is left of 1
    /// (`submerged.wesl`).
    fn push(&mut self, at: Vec3, normal: Vec3, colour: Vec3, sway_m: f32) -> u32 {
        self.positions.push(at.to_array());
        self.normals.push(normal.normalize_or(Vec3::Y).to_array());
        self.colours.push(colour.extend(1.0 - sway_m).to_array());
        self.positions.len() as u32 - 1
    }

    /// A flat leaf through `joints`, its breadth along `across`. It is lit as if it looked up, as
    /// thin leaves are.
    fn leaf(&mut self, joints: impl IntoIterator<Item = Joint>, across: Vec3) {
        let mut last: Option<[u32; 2]> = None;
        for joint in joints {
            let side = across * joint.half_width;
            let pair = [-1.0, 1.0].map(|s| {
                let normal = Vec3::Y + 0.45 * s * across;
                self.push(joint.at + side * s, normal, joint.colour, joint.sway_m)
            });
            if let Some([a, b]) = last {
                self.indices.extend([a, b, pair[1], a, pair[1], pair[0]]);
            }
            last = Some(pair);
        }
    }

    /// A round stem through `joints`.
    fn stem(&mut self, sides: usize, joints: impl IntoIterator<Item = Joint>) {
        let joints: Vec<Joint> = joints.into_iter().collect();
        let mut last: Option<u32> = None;
        for (k, joint) in joints.iter().enumerate() {
            let before = joints[k.saturating_sub(1)].at;
            let after = joints[(k + 1).min(joints.len() - 1)].at;
            let axis = (after - before).normalize_or(Vec3::Y);
            let u = axis.any_orthonormal_vector();
            let v = axis.cross(u);
            let first = self.positions.len() as u32;
            for i in 0..sides {
                let (s, c) = (TAU * i as f32 / sides as f32).sin_cos();
                let out = u * c + v * s;
                self.push(
                    joint.at + out * joint.half_width,
                    out,
                    joint.colour,
                    joint.sway_m,
                );
            }
            if let Some(last) = last {
                for i in 0..sides as u32 {
                    let j = (i + 1) % sides as u32;
                    self.indices.extend([
                        last + i,
                        last + j,
                        first + j,
                        last + i,
                        first + j,
                        first + i,
                    ]);
                }
            }
            last = Some(first);
        }
    }

    /// A body turned about its upright axis: `profile` gives a ring's radius and height, from the
    /// foot up; `paint` the colour and the push outward (a share of the radius) at an angle and a
    /// ring.
    fn turned(
        &mut self,
        foot: Vec3,
        lean: Quat,
        sides: usize,
        profile: &[[f32; 2]],
        paint: impl Fn(f32, usize) -> (Vec3, f32),
    ) {
        let first = self.positions.len() as u32;
        let rows = profile.len();
        for (row, [r, y]) in profile.iter().copied().enumerate() {
            let [r0, y0] = profile[row.saturating_sub(1)];
            let [r1, y1] = profile[(row + 1).min(rows - 1)];
            for i in 0..sides {
                let angle = TAU * i as f32 / sides as f32;
                let (s, c) = angle.sin_cos();
                let (colour, bump) = paint(angle, row);
                let radius = r * (1.0 + bump);
                let normal = Vec3::new(c * (y1 - y0), r0 - r1, s * (y1 - y0));
                self.push(
                    foot + lean * Vec3::new(c * radius, y, s * radius),
                    lean * normal,
                    colour,
                    0.0,
                );
            }
        }
        let n = sides as u32;
        for row in 0..rows as u32 - 1 {
            for i in 0..n {
                let j = (i + 1) % n;
                let [a, b] = [i, j].map(|k| first + row * n + k);
                let [c, d] = [i, j].map(|k| first + (row + 1) * n + k);
                self.indices.extend([a, c, d, a, d, b]);
            }
        }
    }

    /// Adds `kind` as it stands.
    pub fn grow(&mut self, kind: Grown, s: &Stand) {
        match kind {
            Grown::Ribbonweed => self.ribbons(s, 7, 0.011, [GREEN, YELLOW_GREEN], 0.16),
            Grown::Seagrass => self.ribbons(s, 6, 0.006, [DEEP_GREEN, GREEN], 0.22),
            Grown::Pondweed => self.pondweed(s),
            Grown::Stonewort => self.stonewort(s),
            Grown::Reed => self.reeds(s),
            Grown::Horsetail => self.horsetails(s),
            Grown::Lily => self.lily(s),
            Grown::Lotus => self.lotus(s, [LOTUS_PINK, LOTUS_HEART]),
            Grown::YellowLotus => self.lotus(s, [LOTUS_YELLOW, LOTUS_HEART]),
            Grown::Log => self.log(s),
            Grown::Kelp => self.kelp(s),
            Grown::Seaweed => self.seaweed(s),
            Grown::SeaLily => self.sea_lily(s),
            Grown::BrainCoral => self.brain_coral(s),
            Grown::StaghornCoral => self.staghorn(s),
            Grown::TableCoral => self.table_coral(s),
            Grown::SeaFan => self.sea_fan(s),
            Grown::Rudist => self.rudists(s),
            Grown::HoneycombCoral => self.honeycomb(s),
            Grown::HornCoral => self.horn_corals(s),
            Grown::Stromatoporoid => self.layered_mound(s),
            Grown::Sponge => self.sponges(s),
            Grown::Stromatolite => self.stromatolite(s),
        }
    }

    /// A tuft of long leaves that stream with the water.
    fn ribbons(&mut self, s: &Stand, most: usize, half: f32, [low, high]: [Vec3; 2], sway: f32) {
        let leaves = if FINE { most } else { most / 2 + 1 };
        let cuts = if FINE { 5 } else { 3 };
        for k in 0..leaves {
            let long = s.tall_m * (0.55 + 0.45 * s.chance(k));
            let turn = s.yaw + TAU * (k as f32 + s.chance(k + 20)) / leaves as f32;
            let out = Vec2::from_angle(turn);
            let foot = s.foot + 0.035 * Vec3::new(out.x, 0.0, out.y);
            let lean = s.drift + out * (0.10 + 0.22 * s.chance(k + 40));
            let across = Vec3::new(-out.y, 0.0, out.x);
            let half = half * (0.8 + 0.5 * s.chance(k + 60));
            self.leaf(
                (0..=cuts).map(|j| {
                    let t = j as f32 / cuts as f32;
                    Joint {
                        at: foot + bent(lean, t) * long,
                        half_width: half * (1.0 - t.powi(4)).max(0.12),
                        colour: low.lerp(high, t) * (FOOT_SHADE + (1.0 - FOOT_SHADE) * t),
                        sway_m: sway * long * t * t,
                    }
                }),
                across,
            );
        }
    }

    /// Stems set with pairs of leaves.
    fn pondweed(&mut self, s: &Stand) {
        for k in 0..if FINE { 3 } else { 2 } {
            let long = s.tall_m * (0.6 + 0.4 * s.chance(k));
            let out = Vec2::from_angle(s.yaw + 2.1 * k as f32);
            let lean = 0.8 * s.drift + out * 0.18;
            let sway = |t: f32| 0.12 * long * t * t;
            let along = |t: f32| s.foot + bent(lean, t) * long;
            self.leaf(
                (0..=4).map(|j| {
                    let t = j as f32 / 4.0;
                    Joint {
                        at: along(t),
                        half_width: 0.004,
                        colour: YELLOW_GREEN * (FOOT_SHADE + 0.4 * t),
                        sway_m: sway(t),
                    }
                }),
                Vec3::new(-out.y, 0.0, out.x),
            );
            let pairs = ((long / if FINE { 0.11 } else { 0.2 }) as usize).clamp(3, 14);
            for j in 0..pairs {
                let t = (j as f32 + 0.8) / pairs as f32;
                let turn = s.yaw + 2.4 * j as f32 + k as f32;
                for way in [0.0, PI] {
                    let side = Vec2::from_angle(turn + way);
                    let out = Vec3::new(side.x, 0.35, side.y);
                    let leaf = 0.055 + 0.03 * s.chance(j + 7);
                    let base = along(t);
                    let colour = GREEN.lerp(YELLOW_GREEN, t) * (0.55 + 0.45 * t);
                    self.leaf(
                        [(0.0, 0.002), (0.45, 0.014), (1.0, 0.002)].map(|(d, half_width)| Joint {
                            at: base + out * leaf * d - Vec3::Y * 0.03 * d * d,
                            half_width,
                            colour,
                            sway_m: sway(t) + 0.01 * d,
                        }),
                        Vec3::new(-side.y, 0.0, side.x),
                    );
                }
            }
        }
    }

    /// A low bush of stems with whorls of fine branchlets.
    fn stonewort(&mut self, s: &Stand) {
        let stems = if FINE { 6 } else { 4 };
        for k in 0..stems {
            let out = Vec2::from_angle(s.yaw + TAU * k as f32 / stems as f32);
            let long = s.tall_m * (0.6 + 0.4 * s.chance(k));
            let lean = 0.5 * s.drift + out * (0.2 + 0.4 * s.chance(k + 10));
            self.leaf(
                [0.0f32, 0.5, 1.0].map(|t| Joint {
                    at: s.foot + bent(lean, t) * long,
                    half_width: 0.004 - 0.002 * t,
                    colour: Vec3::new(0.11, 0.17, 0.065) * (0.4 + 0.5 * t),
                    sway_m: 0.05 * long * t,
                }),
                Vec3::new(-out.y, 0.0, out.x),
            );
            for j in 0..4 {
                let t = (j as f32 + 0.6) / 4.0;
                let at = s.foot + bent(lean, t) * long;
                let colour = Vec3::new(0.11, 0.17, 0.065) * (0.45 + 0.55 * t);
                for i in 0..5 {
                    let turn = Vec2::from_angle(TAU * i as f32 / 5.0 + j as f32);
                    let way = Vec3::new(turn.x, 0.7, turn.y);
                    let reach = 0.33 * long * (1.0 - 0.45 * t);
                    self.leaf(
                        [(0.0, 0.004), (1.0, 0.001)].map(|(d, half_width)| Joint {
                            at: at + way * reach * d,
                            half_width,
                            colour,
                            sway_m: 0.05 * long * t,
                        }),
                        Vec3::new(-turn.y, 0.0, turn.x),
                    );
                }
            }
        }
    }

    /// A clump of canes up through the surface.
    fn reeds(&mut self, s: &Stand) {
        for k in 0..5 {
            let out = Vec2::from_angle(TAU * s.chance(k)) * (0.06 + 0.22 * s.chance(k + 9));
            let foot = s.foot + Vec3::new(out.x, 0.0, out.y);
            let half = 0.0045 + 0.004 * s.chance(k + 18);
            // Last year's canes are brown.
            let colour = REED.lerp(HEARTWOOD * 1.3, (s.chance(k + 27) - 0.5).max(0.0));
            self.stem(
                4,
                [0.0f32, 0.3, 1.0].map(|t| Joint {
                    at: foot + Vec3::new(0.25 * out.x * t, t, 0.25 * out.y * t) * s.tall_m,
                    half_width: half,
                    colour: colour * (FOOT_SHADE + 0.55 * (3.0 * t).min(1.0)),
                    sway_m: 0.012 * t,
                }),
            );
        }
    }

    /// Jointed green canes, dark at every joint.
    fn horsetails(&mut self, s: &Stand) {
        for k in 0..3 {
            let out = Vec2::from_angle(TAU * s.chance(k)) * (0.08 + 0.3 * s.chance(k + 9));
            let foot = s.foot + Vec3::new(out.x, 0.0, out.y);
            let half = 0.012 + 0.018 * s.chance(k + 18);
            let joints = (s.tall_m / 0.22).ceil() as usize;
            self.stem(
                6,
                (0..joints * 2).map(|j| {
                    // Each length ends in a thicker dark ring.
                    let (whole, ring) = (j / 2, j % 2 == 1);
                    let t = (whole as f32 + if ring { 0.93 } else { 0.0 }) / joints as f32;
                    Joint {
                        at: foot + Vec3::Y * t * s.tall_m,
                        half_width: half * if ring { 1.25 } else { 1.0 },
                        colour: if ring { DEEP_GREEN * 0.6 } else { REED },
                        sway_m: 0.0,
                    }
                }),
            );
        }
    }

    /// A disc of `sides` about `middle`, its rim `cup` higher, with a notch at `turn` where the
    /// stalk joins; `up` says which way it is seen from, in the middle's and the rim's colours.
    fn pad(
        &mut self,
        middle: Vec3,
        [radius, cup, turn]: [f32; 3],
        sides: usize,
        up: Vec3,
        [inner, outer]: [Vec3; 2],
    ) {
        let centre = self.push(middle, up, inner, 0.0);
        for i in 0..=sides {
            let angle = turn + 0.25 + (TAU - 0.5) * i as f32 / sides as f32;
            let (sin, cos) = angle.sin_cos();
            let at = middle + Vec3::new(cos * radius, cup, sin * radius);
            let rim = self.push(at, up, outer, 0.0);
            if i > 0 {
                self.indices.extend([centre, rim - 1, rim]);
            }
        }
    }

    /// An open flower at `at`: `whorls` of pointed petals, the inner ones steeper, round a heart.
    fn flower(
        &mut self,
        at: Vec3,
        reach: f32,
        whorls: usize,
        [petal, heart]: [Vec3; 2],
        turn: f32,
    ) {
        for whorl in 0..whorls {
            let steep = 0.35 + 0.85 * whorl as f32 / whorls as f32;
            let long = reach * (1.0 - 0.18 * whorl as f32);
            let count = 8 - whorl;
            for k in 0..count {
                let angle = turn + TAU * (k as f32 + 0.5 * whorl as f32) / count as f32;
                let out = Vec2::from_angle(angle);
                let (rise, run) = steep.sin_cos();
                let way = Vec3::new(out.x * run, rise, out.y * run);
                let across = Vec3::new(-out.y, 0.0, out.x);
                self.leaf(
                    [(0.05, 0.05, 0.8), (0.55, 0.19, 1.0), (1.0, 0.015, 0.9)].map(
                        |(d, half, light)| Joint {
                            at: at + way * long * d,
                            half_width: half * long,
                            colour: petal * light,
                            sway_m: 0.0,
                        },
                    ),
                    across,
                );
            }
        }
        let r = 0.2 * reach;
        let ring = [[0.6 * r, 0.0], [r, 0.9 * r], [0.05 * r, 1.05 * r]];
        self.turned(at, Quat::IDENTITY, 6, &ring, |_, _| (heart, 0.0));
    }

    /// A lotus: leaves like shallow bowls on stalks that stand out of the water, some lower than
    /// others, and a flower or two above them.
    fn lotus(&mut self, s: &Stand, colours: [Vec3; 2]) {
        let sides = if FINE { 10 } else { 7 };
        let stalk = |shapes: &mut Self, tip: Vec3| {
            shapes.stem(
                3,
                [0.0, 0.5, 1.0].map(|t: f32| Joint {
                    at: s.foot + Vec3::new(tip.x * t * t, tip.y * t, tip.z * t * t),
                    half_width: 0.007,
                    colour: GREEN * (FOOT_SHADE + 0.55 * t),
                    sway_m: 0.02 * (PI * t).sin(),
                }),
            );
            s.foot + tip
        };
        let leaves = 6;
        for k in 0..leaves {
            let out = Vec2::from_angle(s.yaw + 2.4 * k as f32) * (0.25 + 0.75 * s.chance(k));
            let y = s.tall_m - 0.4 * s.chance(k + 20);
            let top = stalk(self, Vec3::new(out.x, y, out.y));
            let shape = [0.2 + 0.13 * s.chance(k + 40), 0.05, TAU * s.chance(k + 50)];
            let green = LOTUS_LEAF * (0.8 + 0.4 * s.chance(k + 60));
            self.pad(top, shape, sides, Vec3::Y, [green * 1.25, green]);
            let below = top - Vec3::Y * 0.006;
            self.pad(below, shape, sides, Vec3::NEG_Y, [green * 0.6, green * 0.7]);
        }
        for k in 0..1 + usize::from(s.chance(80) > 0.45) {
            let out =
                Vec2::from_angle(s.yaw + 1.0 + 2.9 * k as f32) * (0.15 + 0.4 * s.chance(k + 81));
            let y = s.tall_m + 0.06 + 0.1 * s.chance(k + 84);
            let top = stalk(self, Vec3::new(out.x, y, out.y));
            let reach = 0.13 + 0.04 * s.chance(k + 87);
            self.flower(top, reach, 2, colours, s.yaw + k as f32);
        }
    }

    /// Stalks up to the pads that float on the surface, and a flower among them.
    fn lily(&mut self, s: &Stand) {
        let top = s.tall_m - 0.05;
        if s.chance(70) < 0.7 {
            let out = Vec2::from_angle(s.yaw + 0.8) * (0.1 + 0.25 * s.chance(71));
            let at = s.foot + Vec3::new(out.x, s.tall_m + 0.05, out.y);
            let petal = [LILY_WHITE, LILY_PINK][usize::from(s.chance(72) > 0.75)];
            let reach = 0.075 + 0.035 * s.chance(73);
            self.flower(at, reach, 2, [petal, LILY_HEART], s.yaw);
        }
        for k in 0..4 {
            let away = 0.2 + 0.45 * s.tall_m * s.chance(k + 5);
            let out = Vec2::from_angle(s.yaw + TAU * k as f32 / 4.0 + s.chance(k)) * away;
            let pad = s.foot + Vec3::new(out.x, top, out.y);
            self.stem(
                3,
                (0..=4).map(|j| {
                    let t = j as f32 / 4.0;
                    let bow = t * t;
                    Joint {
                        at: s.foot + Vec3::new(out.x * bow, top * t, out.y * bow),
                        half_width: 0.004,
                        colour: PAD_BELOW.lerp(GREEN, 0.5) * (FOOT_SHADE + 0.5 * t),
                        sway_m: 0.03 * (PI * t).sin(),
                    }
                }),
            );
            let radius = 0.09 + 0.09 * s.chance(k + 13);
            let shape = [radius, 0.004, TAU * s.chance(k + 30)];
            self.pad(
                pad,
                shape,
                12,
                Vec3::NEG_Y,
                [PAD_BELOW, PAD_BELOW.lerp(GREEN, 0.55)],
            );
            // Its green face, just out of the water.
            let face = pad + Vec3::Y * 0.075;
            let green = PAD * (0.85 + 0.4 * s.chance(k + 45));
            self.pad(face, shape, 12, Vec3::Y, [green * 1.15, green]);
        }
    }

    /// A sunken trunk with the stubs of its branches, slimy on top.
    fn log(&mut self, s: &Stand) {
        let r = s.tall_m;
        let trunk = Trunk::of(s);
        let along = |t: f32| trunk.at(t) + Vec3::Y * 0.10 * r * (7.0 * t + s.yaw).sin();
        let first = self.positions.len();
        self.stem(
            9,
            (0..=7).map(|j| {
                let t = j as f32 / 7.0;
                let knot = 1.0 + 0.12 * (s.chance(j) - 0.5);
                Joint {
                    at: along(t),
                    half_width: r * (1.0 - 0.35 * t) * knot,
                    colour: BARK,
                    sway_m: 0.0,
                }
            }),
        );
        for (t, way) in [(0.0, -1.0), (1.0, 1.0)] {
            self.broken_end(along(t), trunk.way * way, r * (1.0 - 0.35 * t));
        }
        for k in 0..2 + (3.0 * s.chance(50)) as usize {
            let t = 0.3 + 0.6 * s.chance(k + 51);
            let turn = Quat::from_axis_angle(trunk.way, TAU * s.chance(k + 55));
            let up = turn * trunk.way.any_orthonormal_vector();
            // None grows down into the bed.
            let out = (up.with_y(up.y.abs()) + 0.5 * trunk.way).normalize();
            let long = r * (2.0 + 4.0 * s.chance(k + 60));
            let thick = 0.28 * r;
            self.stem(
                5,
                [0.0, 1.0].map(|d| Joint {
                    at: along(t) + out * (0.6 * r + long * d),
                    half_width: thick * (1.0 - 0.6 * d),
                    colour: BARK.lerp(HEARTWOOD, 0.5 * d),
                    sway_m: 0.0,
                }),
            );
        }
        for i in first..self.positions.len() {
            let up = self.normals[i][1].max(0.0);
            let c = Vec4::from_array(self.colours[i]).truncate();
            let c = c.lerp(SLIME, 0.75 * up) * (0.7 + 0.3 * up);
            self.colours[i] = c.extend(1.0).to_array();
        }
    }

    /// The splintered end of a trunk.
    fn broken_end(&mut self, at: Vec3, way: Vec3, r: f32) {
        let u = way.any_orthonormal_vector();
        let v = way.cross(u);
        let middle = self.push(at + way * 0.5 * r, way, HEARTWOOD, 0.0);
        let sides = 9;
        for i in 0..=sides {
            let (s, c) = (TAU * i as f32 / sides as f32).sin_cos();
            let rim = self.push(at + (u * c + v * s) * r, way, HEARTWOOD * 0.5, 0.0);
            if i > 0 {
                self.indices.extend([middle, rim - 1, rim]);
            }
        }
    }

    /// A stipe hung with blades, each on its float.
    fn kelp(&mut self, s: &Stand) {
        let long = s.tall_m;
        let lean = 0.35 * s.drift + 0.06 * Vec2::from_angle(s.yaw);
        let along = |t: f32| s.foot + bent(lean, t) * long;
        let sway = |t: f32| (0.055 * long * t.powf(1.5)).min(0.9);
        let cuts = (long / 2.0).ceil().max(3.0) as usize;
        self.stem(
            4,
            (0..=cuts).map(|j| {
                let t = j as f32 / cuts as f32;
                Joint {
                    at: along(t),
                    half_width: 0.014 * (1.0 - 0.5 * t),
                    colour: KELP * (FOOT_SHADE + 0.5 * t),
                    sway_m: sway(t),
                }
            }),
        );
        let step = if FINE { 0.42 } else { 0.85 };
        let blades = ((long - 0.6).max(0.0) / step) as usize;
        for k in 0..blades {
            let t = (0.6 + step * k as f32) / long;
            let side = Vec2::from_angle(s.yaw + 2.4 * k as f32);
            let blade = (0.5 + 0.35 * s.chance(k)) * (0.6 + 0.4 * (PI * t).sin());
            let out = Vec3::new(side.x, 0.3, side.y) + 0.8 * Vec3::new(s.drift.x, 0.0, s.drift.y);
            let base = along(t);
            let across = (Vec3::new(-side.y, 0.35, side.x)).normalize();
            let at = |d: f32| base + (out * d - Vec3::Y * 0.45 * d * d) * blade;
            let joints = [
                (0.0, 0.004),
                (0.10, 0.018),
                (0.2, 0.012),
                (0.55, 0.055),
                (1.0, 0.006),
            ];
            self.leaf(
                joints.map(|(d, half_width)| Joint {
                    at: at(d),
                    half_width,
                    colour: if d == 0.10 {
                        KELP_FLOAT
                    } else {
                        KELP * (0.85 + 0.6 * d)
                    },
                    sway_m: sway(t) + 0.10 * d * d,
                }),
                across,
            );
        }
    }

    /// A tuft of broad fronds, brown, green or red.
    fn seaweed(&mut self, s: &Stand) {
        let colour = s.pick(&[KELP, KELP * 0.8, GREEN, RED_WEED]);
        for k in 0..6 {
            let out = Vec2::from_angle(s.yaw + TAU * k as f32 / 6.0 + s.chance(k));
            let long = s.tall_m * (0.6 + 0.4 * s.chance(k + 8));
            let lean = 0.6 * s.drift + out * (0.35 + 0.5 * s.chance(k + 16));
            self.leaf(
                [(0.0, 0.06), (0.5, 0.16), (0.85, 0.20), (1.0, 0.07)].map(|(t, w)| Joint {
                    at: s.foot + bent(lean, t) * long,
                    half_width: 0.5 * w * long,
                    colour: colour * (FOOT_SHADE + 0.7 * t),
                    sway_m: 0.16 * long * t * t,
                }),
                Vec3::new(-out.y, 0.0, out.x),
            );
        }
    }

    /// A crinoid: feathery arms round a cup on a long stalk.
    fn sea_lily(&mut self, s: &Stand) {
        let colour = s.pick(&CORALS);
        let lean = 0.6 * s.drift + 0.12 * Vec2::from_angle(s.yaw);
        let long = 0.75 * s.tall_m;
        let sway = |t: f32| 0.07 * long * t * t;
        self.stem(
            4,
            (0..=4).map(|j| {
                let t = j as f32 / 4.0;
                Joint {
                    at: s.foot + bent(lean, t) * long,
                    half_width: 0.007,
                    colour: LIME.lerp(colour, 0.5) * (FOOT_SHADE + 0.4 * t),
                    sway_m: sway(t),
                }
            }),
        );
        let cup = s.foot + bent(lean, 1.0) * long;
        let arms = if FINE { 10 } else { 7 };
        let reach = 0.3 * s.tall_m;
        for k in 0..arms {
            let side = Vec2::from_angle(TAU * k as f32 / arms as f32 + s.yaw);
            let out = Vec3::new(side.x, 0.0, side.y);
            self.leaf(
                [(0.0, 0.05), (0.4, 0.11), (0.8, 0.09), (1.0, 0.02)].map(|(t, w): (f32, f32)| {
                    let open = 0.65 * (1.9 * t).sin();
                    Joint {
                        at: cup + (out * open + Vec3::Y * t) * reach,
                        half_width: w * reach,
                        colour: colour * (0.6 + 0.6 * t),
                        sway_m: sway(1.0) + 0.03 * t,
                    }
                }),
                Vec3::new(-side.y, 0.0, side.x),
            );
        }
    }

    /// A rounded head, its winding grooves darker.
    fn brain_coral(&mut self, s: &Stand) {
        let colour = s.pick(&CORALS);
        let r = 0.75 * s.tall_m;
        let turns = 5.0 + (3.0 * s.chance(3)).floor();
        let (rows, sides) = if FINE { (9, 26) } else { (6, 16) };
        self.turned(
            s.foot,
            leaning(s, 0.5),
            sides,
            &dome(rows, r, s.tall_m, 1.12),
            |angle, row| {
                let v = row as f32 / rows as f32;
                let groove = (turns * angle + 3.0 * (7.0 * v + s.yaw).sin()).sin();
                let light = 0.75 + 0.25 * groove;
                (colour * light * (0.4 + 0.6 * v), 0.03 * groove)
            },
        );
    }

    /// A low head of honeycomb.
    fn honeycomb(&mut self, s: &Stand) {
        let colour = s.pick(&[LIME * 0.7, CORALS[0], CORALS[4]]);
        let (rows, sides) = if FINE { (7, 22) } else { (5, 14) };
        self.turned(
            s.foot,
            leaning(s, 0.8),
            sides,
            &dome(rows, 1.35 * s.tall_m, s.tall_m, 1.05),
            |angle, row| {
                // Every other corner is the mouth of a tube.
                let i = (angle / TAU * sides as f32).round() as usize;
                let mouth = (i + row).is_multiple_of(2);
                let v = row as f32 / rows as f32;
                let light = if mouth { 0.42 } else { 1.05 };
                (colour * light * (0.45 + 0.55 * v), 0.0)
            },
        );
    }

    /// A thicket of branches, pale at their growing tips.
    fn staghorn(&mut self, s: &Stand) {
        let colour = s.pick(&CORALS);
        let stems = if FINE { 6 } else { 4 };
        let mut twig = |from: Vec3, way: Vec3, long: f32, r: f32, low: f32| {
            let to = from + way * long;
            self.stem(
                5,
                [(0.0, 1.0), (0.85, 0.75), (1.0, 0.25)].map(|(t, w): (f32, f32)| Joint {
                    at: from.lerp(to, t),
                    half_width: r * w,
                    colour: colour.lerp(LIME * 1.35, 0.7 * t.powi(3)) * (low + (1.0 - low) * t),
                    sway_m: 0.0,
                }),
            );
        };
        for k in 0..stems {
            let side =
                Vec2::from_angle(s.yaw + TAU * (k as f32 + 0.6 * s.chance(k)) / stems as f32);
            let way = Vec3::new(side.x, 0.55 + 0.9 * s.chance(k + 8), side.y).normalize();
            let long = s.tall_m * (0.75 + 0.35 * s.chance(k + 16));
            let r = 0.055 * s.tall_m;
            twig(s.foot, way, long, r, FOOT_SHADE);
            for j in 0..if FINE { 4 } else { 2 } {
                let t = 0.35 + 0.16 * j as f32;
                let off = Vec2::from_angle(TAU * s.chance(8 * k + j + 24));
                let up = (way + 0.8 * Vec3::new(off.x, 0.9, off.y)).normalize();
                twig(s.foot + way * long * t, up, 0.42 * long, 0.75 * r, 0.8);
            }
        }
    }

    /// A plate on a foot.
    fn table_coral(&mut self, s: &Stand) {
        let colour = s.pick(&CORALS);
        let (h, r) = (s.tall_m, 1.25 * s.tall_m);
        let profile = [
            [0.16, 0.0],
            [0.11, 0.35],
            [0.2, 0.72],
            [0.95, 0.90],
            [1.0, 0.95],
            [0.93, 0.98],
            [0.4, 0.93],
            [0.0, 0.92],
        ]
        .map(|[w, y]| [w * r, y * h]);
        self.turned(
            s.foot,
            leaning(s, 0.25),
            if FINE { 22 } else { 14 },
            &profile,
            |angle, row| {
                let lobes = 0.10 * (3.0 * angle + s.yaw).sin() + 0.05 * (7.0 * angle).sin();
                let out = if row > 2 { lobes } else { 0.0 };
                let light = [0.4, 0.4, 0.4, 0.5, 1.35, 1.2, 0.85, 0.8][row];
                (colour * light, out)
            },
        );
    }

    /// A flat net of branches across the water's way.
    fn sea_fan(&mut self, s: &Stand) {
        let colour = s.pick(&FANS);
        let across = if s.drift.length() > 0.1 {
            Vec2::new(-s.drift.y, s.drift.x).normalize()
        } else {
            Vec2::from_angle(s.yaw)
        };
        let across = Vec3::new(across.x, 0.0, across.y);
        let flat = across.cross(Vec3::Y);
        // Each branch forks into two.
        let mut tips = vec![(s.foot, 0.0f32, 0.0f32)];
        let levels = if FINE { 5 } else { 4 };
        let step = 1.15 * s.tall_m / levels as f32;
        for level in 0..levels {
            let mut next = Vec::new();
            for (n, &(from, lean, t)) in tips.iter().enumerate() {
                let forks: &[f32] = if level == 0 { &[0.0] } else { &[-1.0, 1.0] };
                for &fork in forks {
                    let spread = 0.62 / (1.0 + 0.35 * level as f32);
                    let turn = lean + fork * spread + 0.15 * (s.chance(16 * level + n) - 0.5);
                    let way = across * turn.sin() + Vec3::Y * turn.cos();
                    let to = from + way * step * (1.0 - 0.08 * level as f32);
                    let high = t + 1.0 / levels as f32;
                    let half = 0.011 * (1.0 - 0.7 * t) + 0.002;
                    let joint = |at: Vec3, t: f32| Joint {
                        at,
                        half_width: half,
                        colour: colour * (0.5 + 0.6 * t),
                        sway_m: 0.06 * s.tall_m * t * t,
                    };
                    let side = way.cross(flat).normalize_or(across);
                    self.leaf([joint(from, t), joint(to, high)], side);
                    next.push((to, turn, high));
                }
            }
            tips = next;
        }
    }

    /// A clump of upright horns with lids.
    fn rudists(&mut self, s: &Stand) {
        for k in 0..if FINE { 7 } else { 4 } {
            let out = Vec2::from_angle(s.yaw + 2.4 * k as f32) * 0.16 * (k as f32).sqrt();
            let h = s.tall_m * (0.6 + 0.4 * s.chance(k));
            let r = 0.26 * h;
            let lean = Quat::from_scaled_axis(Vec3::new(out.y, 0.0, -out.x) * 0.9);
            let foot = s.foot + Vec3::new(out.x, 0.0, out.y) * (s.tall_m / 0.3);
            let profile = [
                [0.45, 0.0],
                [0.8, 0.45],
                [1.0, 0.86],
                [0.96, 0.93],
                [0.5, 1.0],
                [0.0, 1.02],
            ];
            self.turned(
                foot,
                lean,
                if FINE { 12 } else { 8 },
                &profile.map(|[w, y]| [w * r, y * h]),
                |angle, row| {
                    let rib = (6.0 * angle).cos();
                    let light = [0.4, 0.7, 0.9, 0.45, 1.05, 1.1][row];
                    (LIME * light * (0.9 + 0.1 * rib), 0.05 * rib)
                },
            );
        }
    }

    /// Bent horns that open upward.
    fn horn_corals(&mut self, s: &Stand) {
        let colour = s.pick(&[LIME, CORALS[4], CORALS[0]]);
        for k in 0..3 {
            let out = Vec2::from_angle(s.yaw + 2.2 * k as f32);
            let h = s.tall_m * (0.6 + 0.4 * s.chance(k));
            let foot = s.foot + Vec3::new(out.x, 0.0, out.y) * 0.7 * s.tall_m * s.chance(k + 5);
            let bend = |t: f32| foot + Vec3::new(out.x * 0.5 * t * t, t, out.y * 0.5 * t * t) * h;
            self.stem(
                8,
                (0..=4).map(|j| {
                    let t = j as f32 / 4.0;
                    Joint {
                        at: bend(t),
                        half_width: h * (0.05 + 0.27 * t),
                        colour: colour * (0.45 + 0.5 * t),
                        sway_m: 0.0,
                    }
                }),
            );
            // The cup and the animal in it.
            self.stem(
                8,
                [
                    (1.0, 0.32, LIME),
                    (0.9, 0.2, DARK_HOLE),
                    (1.08, 0.02, colour * 1.3),
                ]
                .map(|(t, w, colour)| Joint {
                    at: bend(t),
                    half_width: w * h,
                    colour,
                    sway_m: 0.0,
                }),
            );
        }
    }

    /// A mound laid down sheet over sheet.
    fn layered_mound(&mut self, s: &Stand) {
        let colour = LIME.lerp(s.pick(&CORALS), 0.4);
        let sheets = 5;
        let mut profile = Vec::new();
        for k in 0..sheets {
            let t = k as f32 / sheets as f32;
            let r = 1.15 * s.tall_m * (1.0 - t * t).sqrt();
            profile.extend([
                [r, t * s.tall_m],
                [0.97 * r, (t + 0.8 / sheets as f32) * s.tall_m],
            ]);
        }
        profile.push([0.0, s.tall_m]);
        self.turned(
            s.foot,
            leaning(s, 0.7),
            if FINE { 20 } else { 13 },
            &profile,
            |angle, row| {
                let v = row as f32 / profile.len() as f32;
                let light = if row % 2 == 0 { 1.0 } else { 0.6 };
                let wave = 0.06 * (4.0 * angle + s.yaw + 0.4 * row as f32).sin();
                (colour * light * (0.5 + 0.5 * v), wave)
            },
        );
    }

    /// Open tubes and vases in a clump.
    fn sponges(&mut self, s: &Stand) {
        let colour = s.pick(&SPONGES);
        let wide = 0.10 + 0.22 * s.chance(1);
        for k in 0..3 + (2.0 * s.chance(2)) as usize {
            let out = Vec2::from_angle(s.yaw + 2.4 * k as f32);
            let h = s.tall_m * (0.55 + 0.45 * s.chance(k + 3));
            let r = wide * s.tall_m;
            let foot = s.foot + Vec3::new(out.x, 0.0, out.y) * r * 1.6 * (k as f32).sqrt();
            let lean = Quat::from_scaled_axis(Vec3::new(out.y, 0.0, -out.x) * 0.18);
            let profile = [
                [0.6, 0.0],
                [0.85, 0.4],
                [1.0, 1.0],
                [0.75, 1.0],
                [0.6, 0.6],
                [0.0, 0.5],
            ];
            self.turned(
                foot,
                lean,
                if FINE { 11 } else { 8 },
                &profile.map(|[w, y]| [w * r, y * h]),
                |angle, row| {
                    let light = [0.45, 0.8, 1.15, 1.0, 0.25, 0.12][row];
                    (colour * light, 0.05 * (5.0 * angle + s.yaw).sin())
                },
            );
        }
    }

    /// A club or a dome of limy layers.
    fn stromatolite(&mut self, s: &Stand) {
        let r = s.tall_m * (0.45 + 0.4 * s.chance(1));
        let profile = [
            [0.72, 0.0],
            [0.80, 0.25],
            [0.95, 0.5],
            [1.0, 0.72],
            [0.85, 0.89],
            [0.5, 0.98],
            [0.0, 1.0],
        ];
        self.turned(
            s.foot,
            leaning(s, 0.2),
            if FINE { 16 } else { 10 },
            &profile.map(|[w, y]| [w * r, y * s.tall_m]),
            |angle, row| {
                let v = row as f32 / 6.0;
                let mat = Vec3::new(0.16, 0.15, 0.075);
                let colour = (LIME * 0.6).lerp(mat, v) * (0.5 + 0.5 * v);
                (colour, 0.07 * (3.0 * angle + s.yaw + row as f32).sin())
            },
        );
    }
}

/// Where a leaf a metre long that leans by `lean` has got to, `t` of the way from its foot: it
/// stands up first and gives way more and more.
fn bent(lean: Vec2, t: f32) -> Vec3 {
    let away = lean.clamp_length_max(1.4) * t * t;
    let up = t / (1.0 + away.length_squared()).sqrt();
    let flat = away / (1.0 + away.length_squared()).sqrt();
    // Never into the bed.
    Vec3::new(flat.x, up.max(0.12 * t), flat.y)
}

/// The rings of a dome `r` wide at the foot and `h` tall, `bulge` its widest over its foot.
fn dome(rows: usize, r: f32, h: f32, bulge: f32) -> Vec<[f32; 2]> {
    (0..=rows)
        .map(|k| {
            let t = k as f32 / rows as f32;
            let a = t * 0.5 * PI;
            let out = 1.0 + (bulge - 1.0) * (PI * (2.0 * t).min(1.0)).sin();
            [r * a.cos().max(0.0) * out, h * a.sin()]
        })
        .collect()
}

/// Turned `share` of the way square to the bed's slope.
fn leaning(s: &Stand, share: f32) -> Quat {
    let normal = Vec3::new(-s.slope.x * share, 1.0, -s.slope.y * share).normalize();
    Quat::from_rotation_arc(Vec3::Y, normal)
}

/// The line of a sunken trunk.
#[derive(Clone, Copy, Debug)]
pub(super) struct Trunk {
    pub middle: Vec3,
    /// Along it, from root to crown.
    pub way: Vec3,
    pub long_m: f32,
}

impl Trunk {
    pub fn of(s: &Stand) -> Trunk {
        // Currents lay a trunk along them.
        let along = if s.drift.length() > 0.1 {
            s.drift.to_angle() + 0.7 * (s.chance(70) - 0.5)
        } else {
            s.yaw
        };
        let flat = Vec2::from_angle(along);
        Trunk {
            middle: s.foot + Vec3::Y * 0.55 * s.tall_m,
            way: Vec3::new(flat.x, flat.dot(s.slope), flat.y).normalize(),
            long_m: s.tall_m * (13.0 + 11.0 * s.chance(71)),
        }
    }

    fn at(&self, t: f32) -> Vec3 {
        self.middle + self.way * self.long_m * (t - 0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stand(shade: f32, drift: Vec2) -> Stand {
        Stand {
            foot: Vec3::new(1.0, -0.2, 2.0),
            tall_m: 1.0,
            yaw: 5.0 * shade + 0.3,
            shade,
            drift,
            slope: Vec2::new(0.1, -0.05),
        }
    }

    #[test]
    fn everything_that_grows_has_a_shape_of_its_height_on_its_foot() {
        for kind in Grown::ALL {
            for shade in [0.02, 0.4, 0.77, 0.99] {
                for drift in [Vec2::ZERO, Vec2::new(0.8, 0.3)] {
                    let s = stand(shade, drift);
                    let mut shapes = Shapes::default();
                    shapes.grow(kind, &s);
                    assert!(!shapes.is_empty(), "{kind:?}");
                    let n = shapes.positions.len();
                    assert!(n < 2_600, "{kind:?} has {n} vertices");
                    assert!(shapes.indices.iter().all(|&i| (i as usize) < n));
                    let numbers = shapes.positions.iter().chain(&shapes.normals);
                    assert!(numbers.flatten().all(|v| v.is_finite()), "{kind:?}");
                    let rise = |p: &[f32; 3]| p[1] - s.foot.y;
                    let top = shapes.positions.iter().map(rise).fold(f32::MIN, f32::max);
                    let low = shapes.positions.iter().map(rise).fold(f32::MAX, f32::min);
                    if kind != Grown::Log {
                        assert!((0.2..1.35).contains(&top), "{kind:?} is {top} tall");
                    }
                    // Nothing hangs over the bed.
                    assert!(low < 0.06, "{kind:?} starts at {low}");
                    // Rigid things never sway, and nothing sways at its foot.
                    let sway = |c: &[f32; 4]| 1.0 - c[3];
                    let most = shapes.colours.iter().map(sway).fold(0.0, f32::max);
                    assert!(most <= 1.0 && shapes.colours.iter().all(|c| sway(c) > -1e-6));
                    let soft = !kind.of_reef() || kind == Grown::SeaFan;
                    let soft = soft && !matches!(kind, Grown::Log | Grown::Horsetail);
                    assert_eq!(most > 0.001, soft, "{kind:?} sways {most}");
                }
            }
        }
    }

    #[test]
    fn solid_shapes_face_out() {
        for kind in [
            Grown::BrainCoral,
            Grown::TableCoral,
            Grown::Stromatolite,
            Grown::StaghornCoral,
            Grown::Log,
        ] {
            let mut shapes = Shapes::default();
            shapes.grow(kind, &stand(0.3, Vec2::ZERO));
            let at = |i: u32| Vec3::from_array(shapes.positions[i as usize]);
            let normal = |i: u32| Vec3::from_array(shapes.normals[i as usize]);
            let mut wrong = 0;
            let triangles = shapes.indices.as_chunks::<3>().0;
            for &[a, b, c] in triangles {
                let face = (at(b) - at(a)).cross(at(c) - at(a));
                let out = normal(a) + normal(b) + normal(c);
                wrong += usize::from(face.dot(out) < 0.0);
            }
            assert!(wrong * 50 < triangles.len(), "{kind:?}: {wrong}");
        }
    }

    #[test]
    fn leaves_stream_with_the_water_but_not_into_the_bed() {
        let still = bent(Vec2::ZERO, 1.0);
        assert!(still.abs_diff_eq(Vec3::Y, 1e-6));
        let swept = bent(Vec2::new(1.0, 0.0), 1.0);
        assert!(swept.x > 0.6 && swept.y < 0.8 && (swept.length() - 1.0).abs() < 1e-5);
        for k in 1..10 {
            assert!(bent(Vec2::new(5.0, 5.0), k as f32 / 10.0).y > 0.0);
        }
    }
}
