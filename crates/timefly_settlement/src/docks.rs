//! The models of a container dock ([`timefly_core::transport::docks`]): the paved yard, the
//! cranes and what they carry with, the ship ([`ship`]) and the containers that stand still
//! ([`stacks`]). All in the berth's own axes: `x` along the quay, `y` up from the water, `z` out
//! over it.

use bevy_mesh::Mesh;
use timefly_core::transport::docks::{
    ABREAST_M, BAY_M, Berth, DECK_M, QUAY_LANE_M, RAIL_M, STACK, TALL_M, mix,
};
use timefly_geom::{Builder, taper};

use crate::prelude::*;

pub mod ship;
pub mod stacks;

type Rgb = [u8; 3];

const CONCRETE: Rgb = [158, 154, 146];
const ASPHALT: Rgb = [92, 93, 94];
const LINE: Rgb = [214, 186, 70];
pub const BLACK: Rgb = crate::trucks::BLACK;
const GLASS: Rgb = [42, 52, 62];
const HOUSE: Rgb = [222, 222, 216];
/// The colours docks paint their cranes.
const CRANES: [Rgb; 5] = [
    [30, 84, 146],
    [196, 62, 40],
    [226, 226, 220],
    [44, 118, 96],
    [214, 150, 44],
];
/// The frame that holds a container, and the yard cranes.
const SAFETY: Rgb = [232, 176, 36];

/// A model's parts by colour.
#[derive(Default)]
pub struct Paints(Vec<(Rgb, Builder)>);

impl Paints {
    fn of(&mut self, colour: Rgb) -> &mut Builder {
        let at = self.0.iter().position(|(c, _)| *c == colour);
        let at = at.unwrap_or_else(|| {
            self.0.push((colour, Builder::default()));
            self.0.len() - 1
        });
        &mut self.0[at].1
    }

    fn block(&mut self, colour: Rgb, centre: [f32; 3], size: [f32; 3]) {
        let (centre, size) = (centre.into(), size.into());
        self.of(colour).cuboid(centre, size, Quat::IDENTITY);
    }

    /// A box between two corners.
    fn span(&mut self, colour: Rgb, low: [f32; 3], high: [f32; 3]) {
        let (low, high) = (Vec3::from(low), Vec3::from(high));
        let size = high - low;
        self.of(colour)
            .cuboid((low + high) / 2.0, size, Quat::IDENTITY);
    }

    fn bar(&mut self, colour: Rgb, from: Vec3, to: Vec3, radius: f32) {
        taper(self.of(colour), from, to, radius, radius);
    }

    /// Each colour's mesh.
    pub fn meshes(self) -> Vec<(Rgb, Mesh)> {
        self.0.into_iter().map(|(c, b)| (c, b.mesh())).collect()
    }
}

/// The colour of a dock's cranes.
pub fn paint(berth: &Berth) -> Rgb {
    // A quay's berths share their number but for its last eight bits.
    CRANES[mix(berth.id >> 8) as usize % CRANES.len()]
}

/// Everything about a berth that stands still, but for its containers.
pub fn standing(berth: &Berth) -> Vec<(Rgb, Mesh)> {
    let mut m = Paints::default();
    yard(&mut m, berth);
    for x in berth.cranes() {
        crane(&mut m, berth, x);
        yard_crane(&mut m, berth, x);
    }
    if !berth.empty {
        ship::hull(&mut m, berth);
    }
    m.meshes()
}

/// The paving, its wall down into the water with the fenders, and the lamp posts.
fn yard(m: &mut Paints, berth: &Berth) {
    let (half, back) = (berth.length_m / 2.0, -berth.depth_m);
    let apron = RAIL_M - berth.class.gauge - 6.0;
    m.span(CONCRETE, [-half, -9.0, -1.5], [half, DECK_M, 0.0]);
    m.span(CONCRETE, [-half, DECK_M - 0.8, apron], [half, DECK_M, -1.5]);
    m.span(ASPHALT, [-half, DECK_M - 0.8, back], [half, DECK_M, apron]);
    let count = (berth.length_m / 13.0) as i32;
    for k in 0..count {
        let x = -half + (k as f32 + 0.5) * berth.length_m / count as f32;
        m.block(BLACK, [x, 1.7, 0.7], [1.6, 2.6, 1.4]);
        m.block(LINE, [x + 6.0, DECK_M + 0.3, -1.0], [0.6, 0.6, 0.6]);
    }
    // The cranes' rails, and the lines beside the trucks' lane.
    for z in [RAIL_M, RAIL_M - berth.class.gauge] {
        m.block(BLACK, [0.0, DECK_M + 0.05, z], [2.0 * half, 0.1, 0.5]);
    }
    for z in [QUAY_LANE_M - 2.2, QUAY_LANE_M + 2.2] {
        m.block(LINE, [0.0, DECK_M + 0.03, z], [2.0 * half, 0.06, 0.25]);
    }
    for (x, z) in [-1.0, 1.0f32]
        .into_iter()
        .flat_map(|side| [apron - 4.0, back + 3.0].map(|z| (side * (half - 2.0), z)))
    {
        let foot = Vec3::new(x, DECK_M, z);
        taper(m.of(HOUSE), foot, foot + Vec3::Y * 30.0, 0.35, 0.18);
        m.block(HOUSE, [x, DECK_M + 30.0, z], [3.4, 0.5, 3.4]);
    }
}

/// How far along the quay a crane's legs are from its middle (m): a container passes between.
const LEGS_M: f32 = 9.0;
/// How far a crane's two girders are to either side.
const GIRDERS_M: f32 = 3.0;

/// A quay crane, without its trolley. Where no ship lies its boom is up.
fn crane(m: &mut Paints, berth: &Berth, x: f32) {
    let (class, colour) = (berth.class, paint(berth));
    let [sea, land] = [RAIL_M, RAIL_M - class.gauge];
    let top = class.boom;
    let portal = DECK_M + 13.0;
    for side in [-1.0, 1.0f32] {
        let leg = x + side * LEGS_M;
        for z in [sea, land] {
            m.span(
                colour,
                [leg - 0.7, DECK_M + 1.6, z - 0.9],
                [leg + 0.7, top, z + 0.9],
            );
            // The bogies it rolls on.
            for off in [-2.6, 2.6] {
                m.block(BLACK, [leg + off, DECK_M + 0.8, z], [3.6, 1.4, 1.0]);
            }
        }
        m.span(
            colour,
            [leg - 0.6, portal - 0.8, land],
            [leg + 0.6, portal + 0.8, sea],
        );
        let foot = |y: f32, z: f32| Vec3::new(leg, y, z);
        m.bar(colour, foot(portal, land), foot(top - 1.0, sea), 0.45);
        // Up to the tip that holds the boom.
        let tip = Vec3::new(x + side * 2.0, top + class.gauge * 0.62, sea);
        m.bar(colour, foot(top, sea), tip, 0.55);
        m.bar(colour, foot(top, land), tip, 0.35);
    }
    for z in [sea, land] {
        for (y, tall) in [(DECK_M + 2.2, 1.4), (portal, 1.5), (top - 0.8, 1.6)] {
            let size = [2.0 * LEGS_M, tall, 1.2];
            m.block(colour, [x, y, z], size);
        }
    }
    let tip = top + class.gauge * 0.62;
    m.block(colour, [x, tip, sea], [5.2, 1.2, 1.2]);
    // The girders from behind the land legs to the boom's hinge, and the boom.
    let (rear, hinge) = (land - class.gauge * 0.45, sea + 3.0);
    let reach = berth.ship_z() + class.beam / 2.0 + 5.0;
    girders(m, colour, x, [rear, hinge], &|z| Vec3::new(0.0, top, z));
    let up = berth.empty;
    let boom = move |z: f32| {
        if up {
            // Raised, a little short of upright.
            let (sin, cos) = 80f32.to_radians().sin_cos();
            Vec3::new(0.0, top + (z - hinge) * sin, hinge + (z - hinge) * cos)
        } else {
            Vec3::new(0.0, top, z)
        }
    };
    girders(m, colour, x, [hinge, reach], &boom);
    for side in [-1.0, 1.0f32] {
        let from = Vec3::new(x + side * 2.0, tip, sea);
        for share in [0.5, 0.94] {
            let to = boom(hinge + (reach - hinge) * share) + Vec3::X * (x + side * GIRDERS_M);
            m.bar(colour, from, to, 0.16);
        }
        let back = Vec3::new(x + side * GIRDERS_M, top + 0.6, rear + 1.0);
        m.bar(colour, from, back, 0.2);
    }
    let house = land - class.gauge * 0.2;
    m.block(HOUSE, [x, top + 3.4, house], [7.5, 5.0, class.gauge * 0.42]);
}

/// Two girders side by side with ties between them, from `from` to `to` along the line `at`.
fn girders(m: &mut Paints, colour: Rgb, x: f32, [from, to]: [f32; 2], at: &dyn Fn(f32) -> Vec3) {
    let (a, b) = (at(from), at(to));
    let turn = Quat::from_rotation_arc(Vec3::Z, (b - a).normalize());
    let long = a.distance(b);
    for side in [-1.0, 1.0f32] {
        let centre = (a + b) / 2.0 + Vec3::X * (x + side * GIRDERS_M);
        m.of(colour).cuboid(centre, Vec3::new(0.9, 1.9, long), turn);
    }
    let ties = (long / 9.0).ceil() as usize;
    for k in 0..=ties {
        let centre = a.lerp(b, k as f32 / ties as f32) + Vec3::X * x;
        let size = Vec3::new(2.0 * GIRDERS_M, 0.5, 0.5);
        m.of(colour).cuboid(centre, size, turn);
    }
}

/// How high the yard crane's beams are (m).
const YARD_BEAM_M: f32 = DECK_M + STACK[1] as f32 * TALL_M + 9.0;

/// A yard crane on its rubber tires, astride its stack and the trucks' lane, without its trolley.
fn yard_crane(m: &mut Paints, berth: &Berth, x: f32) {
    let near = berth.yard_lane() + 2.6;
    let far = berth.in_yard(x, [STACK[0] - 1, 0]).z - 2.6;
    for z in [near, far] {
        for side in [-1.0, 1.0f32] {
            let leg = x + side * 7.0;
            m.span(
                SAFETY,
                [leg - 0.45, DECK_M + 1.4, z - 0.4],
                [leg + 0.45, YARD_BEAM_M, z + 0.4],
            );
            for off in [-0.9, 0.9] {
                m.block(BLACK, [leg + off, DECK_M + 0.75, z], [1.45, 1.5, 0.7]);
            }
        }
        m.block(SAFETY, [x, DECK_M + 2.0, z], [14.9, 1.1, 0.9]);
        m.block(SAFETY, [x, YARD_BEAM_M - 0.5, z], [14.9, 0.9, 0.7]);
    }
    for side in [-1.0, 1.0f32] {
        let beam = x + side * GIRDERS_M;
        m.span(
            SAFETY,
            [beam - 0.4, YARD_BEAM_M - 0.7, far],
            [beam + 0.4, YARD_BEAM_M + 0.7, near],
        );
    }
    m.block(HOUSE, [x + 5.0, DECK_M + 3.6, far], [3.4, 2.0, 1.6]);
}

/// How high the trolleys run (m): that of the quay crane, and that of the yard crane.
pub fn trolley_m(berth: &Berth) -> [f32; 2] {
    [berth.class.boom - 1.6, YARD_BEAM_M - 1.2]
}

/// A trolley, with the driver's cabin where `cabin`: its origin is where the ropes come out.
pub fn trolley(cabin: bool) -> Vec<(Rgb, Mesh)> {
    let mut m = Paints::default();
    m.block(BLACK, [0.0, 0.4, 0.0], [2.0 * GIRDERS_M + 0.6, 0.8, 5.0]);
    m.block(HOUSE, [0.0, 1.5, 0.0], [3.6, 1.4, 3.4]);
    if cabin {
        m.block(HOUSE, [-1.6, -1.4, -4.2], [2.0, 2.4, 2.4]);
        m.block(GLASS, [-1.6, -1.5, -3.0], [1.8, 1.7, 0.2]);
        m.block(HOUSE, [-1.6, 0.2, -3.4], [1.4, 0.9, 1.8]);
    }
    m.meshes()
}

/// How high the frame is over the container it holds, to where the ropes go (m).
pub const FRAME_M: f32 = 1.5;

/// The frame that holds a container by its corners. Its origin is the middle of the container's
/// underside.
pub fn frame() -> Vec<(Rgb, Mesh)> {
    let mut m = Paints::default();
    let y = TALL_M + 0.2;
    for side in [-1.0, 1.0f32] {
        m.block(SAFETY, [0.0, y, side * 0.45], [12.0, 0.35, 0.3]);
        m.block(SAFETY, [side * 5.95, y, 0.0], [0.3, 0.4, 2.42]);
    }
    m.block(SAFETY, [0.0, y + 0.4, 0.0], [4.4, 0.5, 1.6]);
    m.block(BLACK, [0.0, y + 0.9, 0.0], [2.8, 0.6, 1.2]);
    m.meshes()
}

/// The ropes of a crane, a metre long, from its frame up.
pub fn ropes() -> Mesh {
    let mut b = Builder::default();
    for (x, z) in [(-1.3, -0.5), (-1.3, 0.5), (1.3, -0.5), (1.3, 0.5)] {
        let foot = Vec3::new(x, 0.0, z);
        b.cuboid(
            foot + Vec3::Y * 0.5,
            Vec3::new(0.07, 1.0, 0.07),
            Quat::IDENTITY,
        );
    }
    b.mesh()
}

/// What a fly bumps into (the middles and half sizes of boxes).
pub fn solids(berth: &Berth) -> Vec<(Vec3, Vec3)> {
    let span = |low: [f32; 3], high: [f32; 3]| {
        let (low, high) = (Vec3::from(low), Vec3::from(high));
        ((low + high) / 2.0, (high - low) / 2.0)
    };
    let mut all = Vec::new();
    let half = berth.length_m / 2.0;
    all.push(span([-half, -9.0, -berth.depth_m], [half, DECK_M, 0.0]));
    let class = berth.class;
    for x in berth.cranes() {
        for (leg, z) in [-LEGS_M, LEGS_M]
            .into_iter()
            .flat_map(|leg| [RAIL_M, RAIL_M - class.gauge].map(|z| (x + leg, z)))
        {
            let (low, high) = (
                [leg - 0.7, DECK_M, z - 0.9],
                [leg + 0.7, class.boom, z + 0.9],
            );
            all.push(span(low, high));
        }
        let rear = RAIL_M - class.gauge * 1.45;
        let reach = if berth.empty {
            RAIL_M + 3.0
        } else {
            berth.ship_z() + class.beam / 2.0 + 5.0
        };
        let (low, high) = (class.boom - 1.0, class.boom + 1.0);
        for side in [-GIRDERS_M, GIRDERS_M] {
            let beam = x + side;
            all.push(span([beam - 0.5, low, rear], [beam + 0.5, high, reach]));
        }
    }
    all.extend(stacks::blocks(berth).map(|b| {
        let long = BAY_M * b.bays as f32 / 2.0;
        let deep = ABREAST_M * (STACK[0] - 1) as f32;
        let high = DECK_M + 2.0 * TALL_M;
        span(
            [b.x - long, DECK_M, b.z - deep - 1.3],
            [b.x + long, high, b.z + 1.3],
        )
    }));
    if !berth.empty {
        all.extend(ship::solids(berth));
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::transport::docks::Class;

    /// A berth for a ship of `class`, with room to spare.
    pub(super) fn berth(class: Class) -> Berth {
        Berth {
            id: 0x0301,
            seed: 77,
            origin: DVec2::ZERO,
            along: DVec2::X,
            out: DVec2::Y,
            length_m: class.length + 30.0,
            depth_m: 300.0,
            class,
            empty: false,
        }
    }
}
