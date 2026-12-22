//! What the mines share: the timber that holds a chamber up, treads down a sloping way, figures
//! and crystals of salt, and what still brine shows.
use super::super::interiors as kit;
use super::super::mine::Hall;
use super::super::parts::{block, lathe};
use super::*;
use crate::geometry::Builder;

/// Half the gauge of the rails, 2 feet.
pub(super) const GAUGE_M: f32 = 0.305;
const SLEEPER: Colour = [78, 60, 46];
const RAIL: Colour = [104, 100, 98];

/// The front of the portal of a mine that is entered by a tunnel, and where the tunnel starts behind
/// it. The yard before it runs back to -22.
pub(super) const FRONT_X: f32 = 18.0;
pub(super) const START_X: f32 = 20.0;
const YARD_X: f32 = -22.0;

const DARK_TIMBER: Colour = [88, 64, 44];

/// A crib: logs stacked crosswise from `foot` to `head`, `half` wide each way.
pub(super) fn crib(s: &mut Site, colour: Colour, at: Vec2, half: f32, [foot, head]: [f32; 2]) {
    let log = (0.16 * half + 0.16).min(0.5);
    let n = ((head - foot) / log).ceil() as usize;
    let part = s.m.part(colour);
    for i in 0..n {
        let y = foot + log * i as f32;
        for side in [-1., 1.] {
            let off = side * (half - 0.5 * log);
            let (c, l) = if i % 2 == 0 {
                (Vec2::new(0., off), Vec2::new(half, 0.46 * log))
            } else {
                (Vec2::new(off, 0.), Vec2::new(0.46 * log, half))
            };
            let c = at + c;
            block(part, point(c - l, y), point(c + l, y + log));
        }
    }
    s.m.collide(
        point(at, 0.5 * (foot + head)),
        Vec3::new(2. * half, head - foot, 2. * half),
    );
}

/// A robed figure of salt `tall` metres high, its foot at `at`.
pub(super) fn figure(s: &mut Site, colour: Colour, at: Vec3, tall: f32) {
    let y = |t: f32| at.y + t * tall;
    lathe(
        s.m.round_part(colour),
        at.xz(),
        &[
            (0.17 * tall, y(0.)),
            (0.11 * tall, y(0.4)),
            (0.10 * tall, y(0.58)),
            (0.135 * tall, y(0.76)),
            (0.10 * tall, y(0.815)),
            (0.035 * tall, y(0.835)),
            (0.062 * tall, y(0.885)),
            (0.062 * tall, y(0.95)),
            (0., y(1.)),
        ],
        9,
        0.,
    );
}

/// Timber treads down a sloping way.
pub(super) fn flight(s: &mut Site, way: &Hall, n: usize) {
    let part = s.m.part(DARK_TIMBER);
    let run = (way.hi.x - way.lo.x) / n as f32;
    for i in 0..n {
        let x0 = way.lo.x + run * i as f32;
        block(
            part,
            Vec3::new(x0, way.floor(x0) - 1., way.lo.z - 0.3),
            Vec3::new(x0 + run, way.floor(x0 + run) + 0.1, way.hi.z + 0.3),
        );
    }
}

/// A cut crystal of salt round `at`, `half` its height.
pub(super) fn crystal(b: &mut Builder, at: Vec3, half: f32) {
    let ends = [Vec3::NEG_Y, Vec3::Y].map(|d| at + d * half);
    let ring = |k: usize| {
        let d = radial(k, 4) * 0.42 * half;
        at + Vec3::new(d.x, 0.2 * half, d.y)
    };
    for k in 0..4 {
        let (a, c) = (ring(k), ring(k + 1));
        b.add(&[ends[0], a, c], &[[0, 1, 2]]);
        b.add(&[ends[1], c, a], &[[0, 1, 2]]);
    }
}

/// `colour` as still, dark water shows it.
pub(super) fn in_water([r, g, b]: Colour) -> Colour {
    let dim = |v: u8, share: f32| (f32::from(v) * share) as u8;
    [dim(r, 0.42), dim(g, 0.58), dim(b, 0.72)]
}

/// A lamp of `colour` at `at` that lights nothing but `hall`, and its picture in the water of one.
pub(super) fn hang(s: &mut Site, hall: &Hall, colour: Vec3, at: Vec3, reach_m: f32) {
    let low = if hall.mirrored() {
        2. * hall.lo.y - hall.hi.y
    } else {
        hall.floor(hall.hi.x).min(hall.lo.y)
    };
    let room = [hall.lo.with_y(low) - 0.4, hall.hi + 0.4];
    s.m.light_in(colour, at, reach_m, room);
}

/// The open air before the tunnel `bore`, where the fly goes in.
pub(super) fn porch(bore: &Hall) -> Hall {
    let ground = 0.3;
    Hall {
        fall: -(bore.lo.y - ground) / (START_X - 2.0),
        ..Hall::level(
            [2.0, START_X],
            [bore.lo.z, bore.hi.z],
            ground,
            bore.hi.y - bore.lo.y,
        )
    }
}

/// The dark that stands in the mouth of the tunnel `bore`, seen from afar.
pub(super) fn shut(s: &mut Site, colour: Colour, bore: &Hall) {
    let plan = [START_X + 1.4, 0., 0.8, bore.hi.z - bore.lo.z];
    s.block(colour, plan, 0., bore.hi.y);
}

/// A yard cut into the foot of a hill, with the portal of a mine's tunnel at its back.
pub(super) struct Yard {
    /// The portal and the walls that hold up the bank, the paving, the tunnel's floor and the
    /// earth over its roof.
    pub stone: Colour,
    pub paved: Colour,
    pub trodden: Colour,
    pub bank: Colour,
    pub bore: Hall,
    /// The portal's height (m).
    pub head: f32,
    /// The hill's height (m) over the yard at `x = 24`, and how much it climbs for each metre on.
    pub hill: [f32; 2],
    /// Where the hill has closed over the tunnel.
    pub far: f32,
    /// The height (m) of the walls beside the yard at its open end, how much higher each is than
    /// the last, and the height of those beside the portal.
    pub walls: [f32; 3],
}

impl Yard {
    /// Draws it; from afar only the portal's block, and returns whether to go on.
    pub fn build(&self, s: &mut Site) -> bool {
        if !s.near() {
            s.block(self.stone, [19.4, 0., 2.8, 18.], -1., self.head);
            return false;
        }
        let bore = self.bore;
        let (half, high) = (bore.hi.z, bore.hi.y - bore.lo.y);
        let [low, step, back] = self.walls;
        s.with_finish(Finish::Stone, |s| {
            kit::wall(
                &mut s.m,
                self.stone,
                false,
                [-9., 9.],
                [FRONT_X, START_X + 0.8],
                [-1., self.head],
                &[[-half, half, bore.hi.y]],
            );
            // The walls that hold up the bank round the yard, higher toward the hill, and turn the
            // corner to the portal.
            for side in [-1., 1.] {
                s.block(self.stone, [21.2, side * 11.6, 0.8, 5.6], -1., back);
                for i in 0..5 {
                    let x = -18. + 8. * i as f32;
                    let head = low + step * i as f32;
                    s.block(self.stone, [x, side * 14.4, 8., 0.8], -1., head);
                }
                s.block(
                    self.stone,
                    [19.8, side * 14.4, 3.6, 0.8],
                    -1.,
                    low + 5. * step,
                );
            }
            // The tunnel's roof, until the hill has closed over it.
            for i in 0..4 {
                let x0 = START_X + 0.8 + 6. * i as f32;
                let roof = bore.floor(x0) + high;
                let x = x0 + 3.;
                let wide = 2. * half + 2.2;
                s.block(self.stone, [x, 0., 6., wide], roof + 0.4, roof + 1.2);
                for side in [-1., 1.] {
                    let z = side * (half + 0.75);
                    s.block(
                        self.stone,
                        [x, z, 6., 0.7],
                        bore.floor(x0 + 6.) - 0.6,
                        roof + 0.4,
                    );
                }
            }
        });
        block(
            s.m.part(self.paved),
            Vec3::new(YARD_X, -0.5, -14.),
            Vec3::new(FRONT_X, bore.lo.y, 14.),
        );
        // It runs on to the foot of the walls beside the portal.
        for side in [-1., 1.] {
            s.block(self.paved, [19.5, side * 11.6, 3.2, 5.6], -0.5, 0.6);
        }
        // The threshold, as far as the hewn floor.
        block(
            s.m.part(self.trodden),
            Vec3::new(FRONT_X - 0.1, -0.5, -half - 0.5),
            Vec3::new(START_X + 1.6, bore.lo.y - 0.04, half + 0.5),
        );
        self.bank_over(s);
        true
    }

    /// The earth banked over the tunnel's roof, running out into the hill on each side.
    fn bank_over(&self, s: &mut Site) {
        let bore = self.bore;
        let hill = |x: f32| self.hill[0] + self.hill[1] * (x - 24.0);
        let near = START_X + 0.8;
        let high = bore.hi.y - bore.lo.y;
        let top = |x: f32| (bore.floor(x) + high + 1.6).max(hill(x) - 0.3);
        let half = bore.hi.z + 1.2;
        // Out in the open: rough earth, which the dusk of the mine under it leaves alone.
        s.with_finish(Finish::Plaster, |s| {
            let part = s.m.part(self.bank);
            let n = 4;
            for i in 0..n {
                let row = |i: usize| {
                    let x = near + (self.far - near) * i as f32 / n as f32;
                    [
                        (-half - 5.3, hill(x) - 0.6),
                        (-half, top(x)),
                        (half, top(x)),
                        (half + 5.3, hill(x) - 0.6),
                    ]
                    .map(|(z, y)| Vec3::new(x, y, z))
                };
                let (a, b) = (row(i), row(i + 1));
                for k in 0..3 {
                    part.add(&[a[k], a[k + 1], b[k + 1], b[k]], &[[0, 1, 2], [0, 2, 3]]);
                }
            }
        });
    }
}

/// Narrow rails on their sleepers over `x`, on a floor at `floor`.
pub(super) fn rails(s: &mut Site, [x0, x1]: [f32; 2], z: f32, floor: impl Fn(f32) -> f32) {
    let part = s.m.part(SLEEPER);
    let n = ((x1 - x0) / 1.5) as usize;
    for i in 0..n {
        let x = x0 + 0.4 + 1.5 * i as f32;
        let y = floor(x);
        block(
            part,
            Vec3::new(x - 0.1, y - 0.15, z - 0.55),
            Vec3::new(x + 0.1, y + 0.05, z + 0.55),
        );
    }
    let part = s.m.part(RAIL);
    for side in [-1., 1.] {
        let at = |x: f32| Vec3::new(x, floor(x) + 0.09, z + side * GAUGE_M);
        part.prism(at(x0), at(x1), 0.05);
    }
}

/// A set of timbers, or an arch of stone, in a tunnel `half` wide and `high`: posts, haunches and
/// a cap `r` thick at `x`, over the floor `foot`. Only the posts of `sides` stand.
pub(super) fn arch(
    part: &mut Builder,
    [x, foot]: [f32; 2],
    [half, high]: [f32; 2],
    r: f32,
    sides: &[f32],
) {
    let z = half - 0.08;
    let head = foot + high - 0.15;
    for side in sides {
        let at = |y: f32| Vec3::new(x, y, side * z);
        part.prism(at(foot - 0.3), at(head - 0.7), r);
        part.prism(at(head - 0.8), Vec3::new(x, head, side * (z - 1.1)), r);
    }
    part.prism(Vec3::new(x, head, 0.2 - z), Vec3::new(x, head, z - 0.2), r);
}
