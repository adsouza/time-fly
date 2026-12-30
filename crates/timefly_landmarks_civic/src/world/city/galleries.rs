//! What the museums the fly can enter are made of: halls inside wings, and round-limbed figures.
use super::*;
use crate::interiors::{deco_box, solid_box, wall};
use crate::world::facade::Wall;
pub(super) use crate::world::limbs::{Stand, limb, tube};

pub(super) const GILT: Colour = [186, 146, 74];
pub(super) const EBONY: Colour = [40, 37, 35];
const BENCH: Colour = [92, 66, 44];
/// The bronze of [`strider`].
const STRIDER: Colour = [122, 88, 50];

pub(super) fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

pub(super) fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// Street trees on the lawns, `h` tall.
pub(super) fn trees(s: &mut Site, spots: &[[f32; 2]], h: f32) {
    if !s.near() {
        return;
    }
    for (k, &[x, z]) in spots.iter().enumerate() {
        let h = h * (0.85 + 0.1 * (k * 7 % 4) as f32);
        s.block([92, 72, 54], [x, z, 0.4, 0.4], 0., 0.4 * h);
        let crown = [
            (0.08, 0.3),
            (0.26, 0.45),
            (0.3, 0.62),
            (0.2, 0.85),
            (0.03, 1.),
        ];
        s.roundel([78, 110, 58], [x, z], &crown.map(|(r, y)| (r * h, y * h)));
    }
}

/// A rectangle from its ends as `[x, z, width, depth]`.
pub(super) fn rect([x0, x1, z0, z1]: [f32; 4]) -> [f32; 4] {
    [(x0 + x1) / 2., (z0 + z1) / 2., x1 - x0, z1 - z0]
}

/// A hall inside a wing: the wing's walls and the hall's, as `[x0, x1, z0, z1]`, the hall's floor
/// and ceiling, and the wing's roof.
pub(super) struct Hall {
    pub(super) wing: [f32; 4],
    pub(super) hall: [f32; 4],
    pub(super) y: [f32; 2],
    pub(super) top: f32,
    /// The ways through its north, south, west and east walls: from, to and their head.
    pub(super) ways: [&'static [[f32; 3]]; 4],
    /// The height the ways' foot stands at.
    pub(super) foot: f32,
    pub(super) stone: Colour,
    pub(super) lining: Colour,
    pub(super) paving: Colour,
}

impl Hall {
    pub(super) fn build(&self, m: &mut Model) {
        self.build_on(m, 0.);
    }

    /// [`Hall::build`] for an upper floor: its wing's stone starts at `base`.
    pub(super) fn build_on(&self, m: &mut Model, base: f32) {
        let [x0, x1, z0, z1] = self.wing;
        let [a0, a1, b0, b1] = self.hall;
        let [floor, ceiling] = self.y;
        solid_box(m, self.stone, v(x0, base, z0), v(x1, floor, z1));
        solid_box(m, self.stone, v(x0, ceiling, z0), v(x1, self.top, z1));
        self.walls(m);
        let (lo, hi) = (v(a0, floor - 0.02, b0), v(a1, floor + 0.02, b1));
        deco_box(m, self.paving, lo, hi);
        let (lo, hi) = (v(a0, ceiling - 0.05, b0), v(a1, ceiling + 0.02, b1));
        deco_box(m, self.lining, lo, hi);
    }

    /// The four walls, lined inside.
    pub(super) fn walls(&self, m: &mut Model) {
        let [x0, x1, z0, z1] = self.wing;
        let [a0, a1, b0, b1] = self.hall;
        let skin = 0.08;
        let [north, south, west, east] = self.ways;
        for (on_x, along, outer, inner, ways) in [
            (true, [x0, x1], z0, b0, north),
            (true, [x0, x1], z1, b1, south),
            (false, [b0, b1], x0, a0, west),
            (false, [b0, b1], x1, a1, east),
        ] {
            // A hall that reaches its wing's end is open there.
            if (outer - inner).abs() < 0.2 {
                continue;
            }
            let mid = inner + skin * (outer - inner).signum();
            self.side(m, self.stone, on_x, along, [outer, mid], ways);
            self.side(m, self.lining, on_x, along, [mid, inner], ways);
        }
    }

    fn side(
        &self,
        m: &mut Model,
        c: Colour,
        on_x: bool,
        along: [f32; 2],
        [p, q]: [f32; 2],
        ways: &[[f32; 3]],
    ) {
        let across = [p.min(q), p.max(q)];
        let [floor, ceiling] = self.y;
        if self.foot > floor + 0.1 {
            wall(m, c, on_x, along, across, [floor, self.foot], &[]);
        }
        let y = [self.foot.max(floor), ceiling];
        wall(m, c, on_x, along, across, y, ways);
    }

    /// [`Hall::room`] with as much more at each side, `[x0, x1, z0, z1]`, for the depth of its
    /// doorways.
    pub(super) fn room_and(&self, [west, east, north, south]: [f32; 4]) -> [Vec3; 2] {
        let [lo, hi] = self.room();
        [lo - v(west, 0., north), hi + v(east, 0., south)]
    }

    /// The hall's box, for its lamps.
    pub(super) fn room(&self) -> [Vec3; 2] {
        let [x0, x1, z0, z1] = self.hall;
        let g = 0.12;
        [
            v(x0 - g, self.y[0] - g, z0 - g),
            v(x1 + g, self.y[1] + g, z1 + g),
        ]
    }
}

/// A picture of [`crate::paintings::PICTURES`] and its width over its height, its title plate apart.
pub(super) type Canvas = (&'static str, f32);

/// `picture` in a frame of colour `c` on `side`, its middle `u` along it at `y`, `high` tall with
/// its title plate.
pub(super) fn framed(
    s: &mut Site,
    c: Colour,
    side: Wall,
    (name, shape): Canvas,
    [u, y]: [f32; 2],
    high: f32,
) {
    let wide = high * shape * 0.92;
    let (hw, hh, rail) = (wide / 2., high / 2., 0.06 * high);
    let b = s.m.part(c);
    for (a, c, lo, hi) in [
        (-hw - rail, hw + rail, hh, hh + rail),
        (-hw - rail, hw + rail, -hh - rail, -hh),
        (-hw - rail, -hw, -hh, hh),
        (hw, hw + rail, -hh, hh),
    ] {
        side.rib(b, [u + a, u + c], [y + lo, y + hi], 0.14);
    }
    let corner = side.point(u - hw, y + hh, 0.02);
    let right = side.point(u + hw, y + hh, 0.02) - corner;
    if s.full() {
        let sheet = crate::paintings::Painting::panel(name, corner, right, -Vec3::Y * high);
        s.m.hang(sheet);
    }
}

/// A person of stone or bronze on a round base, `high` tall, facing `yaw` (from `+x` toward `+z`).
pub(super) fn statue(s: &mut Site, c: Colour, at: Vec3, yaw: f32, high: f32) {
    let st = Stand::new(at, yaw, high);
    let n = s.steps(8, 5, 4);
    let b = s.m.part(c);
    for z in [-0.05, 0.05] {
        let joints = [v(0., 0.5, z), v(0.02, 0.27, z), v(-0.02 + z * 0.6, 0., z)];
        limb(b, &st, &joints, &[0.055, 0.042, 0.03], n);
    }
    let torso = [
        (v(0., 0.46, 0.), 0.085, 0.06),
        (v(0., 0.6, 0.), 0.07, 0.05),
        (v(0.01, 0.74, 0.), 0.1, 0.062),
        (v(0., 0.82, 0.), 0.085, 0.045),
        (v(0., 0.86, 0.), 0.03, 0.03),
    ];
    tube(b, &st, &torso, n);
    let head = [
        (v(0.005, 0.85, 0.), 0.026, 0.028),
        (v(0.012, 0.9, 0.), 0.04, 0.048),
        (v(0.012, 0.95, 0.), 0.04, 0.05),
        (v(0.004, 0.995, 0.), 0.015, 0.02),
    ];
    tube(b, &st, &head, n);
    let arms = [
        [v(0., 0.79, -0.1), v(-0.01, 0.62, -0.13), v(0.08, 0.5, -0.1)],
        [v(0., 0.79, 0.1), v(0.06, 0.66, 0.15), v(0.13, 0.76, 0.09)],
    ];
    for joints in arms {
        limb(b, &st, &joints, &[0.03, 0.024, 0.017], n);
    }
    s.m.collide(at + Vec3::Y * high / 2., v(0.35, 1., 0.35) * high);
}

/// A picture on a gallery's wall: what [`Canvas`] says, and the year of the original.
pub(super) type Work = (&'static str, f32, i32);

/// A lamp of a warm `strength` at `at` in `room`.
pub(super) fn lamp(s: &mut Site, strength: f32, at: Vec3, reach: f32, room: [Vec3; 2]) {
    let warm = Vec3::new(1., 0.9, 0.74) * strength;
    s.m.light_in(warm, at, reach, room);
}

/// Pale daylight from a skylight at `at`.
pub(super) fn daylight(s: &mut Site, strength: f32, at: Vec3, reach: f32, room: [Vec3; 2]) {
    let day = Vec3::new(0.92, 0.96, 1.) * strength;
    s.m.light_in(day, at, reach, room);
}

/// Hangs `works` in a row on `side` between `from` and `to` along it, evenly, their middles at
/// `y`. None is over `most` tall, nor wider than its share of the wall.
pub(super) fn row(
    s: &mut Site,
    frame: Colour,
    side: Wall,
    [from, to]: [f32; 2],
    y: f32,
    most: f32,
    works: &[Work],
) {
    let share = (to - from) / works.len().max(1) as f32;
    for (k, &(name, shape, _)) in works.iter().enumerate() {
        let high = most.min((share - 0.9) / (shape * 0.92 + 0.12));
        let u = from + share * (k as f32 + 0.5);
        framed(s, frame, side, (name, shape), [u, y], high);
    }
}

/// A long seat with nothing to lean on, `long` along `x` and `wide` along `z`.
pub(super) fn bench(s: &mut Site, [x, z]: [f32; 2], y: f32, [long, wide]: [f32; 2]) {
    let half = v(long / 2., 0., wide / 2.);
    let at = v(x, y, z);
    solid_box(
        &mut s.m,
        BENCH,
        at - half + Vec3::Y * 0.34,
        at + half + Vec3::Y * 0.46,
    );
    let foot = half * 0.7;
    deco_box(&mut s.m, EBONY, at - foot, at + foot + Vec3::Y * 0.34);
}

/// A moulding round the walls of the block at `at`, from `y[0]` to `y[1]`, which stands `proud` of
/// them. Unlike [`Site::course`] it leaves the inside free, for a block with rooms in it.
pub(super) fn moulding(s: &mut Site, c: Colour, [x, z, w, d]: [f32; 4], y: [f32; 2], proud: f32) {
    const DEEP: f32 = 0.2;
    let (a, b) = (w / 2. + proud, d / 2. + proud);
    let thick = proud + DEEP;
    for side in [-1., 1.] {
        let (dx, dz) = (side * (a - thick / 2.), side * (b - thick / 2.));
        for [cx, cz, w, d] in [
            [x, z + dz, 2. * a, thick],
            [x + dx, z, thick, 2. * (b - thick)],
        ] {
            let half = v(w / 2., 0., d / 2.);
            let at = v(cx, 0., cz);
            deco_box(
                &mut s.m,
                c,
                at - half + Vec3::Y * y[0],
                at + half + Vec3::Y * y[1],
            );
        }
    }
}

/// A bronze of a dragonfly in a hurry, walking upright, its wings blown to flames behind it.
pub(super) fn strider(s: &mut Site, at: Vec3) {
    solid_box(
        &mut s.m,
        EBONY,
        at - v(1.3, 0.05, 0.8),
        at + v(1.3, 0.9, 0.8),
    );
    let st = Stand::new(at + Vec3::Y * 0.9, PI, 1.15);
    let n = s.steps(10, 6, 0);
    let b = s.m.part(STRIDER);
    let trunk = [
        (v(-0.15, 1.05, 0.), 0.2, 0.2),
        (v(0.05, 1.5, 0.), 0.3, 0.34),
        (v(0.15, 1.9, 0.), 0.32, 0.3),
        (v(0.18, 2.15, 0.), 0.12, 0.12),
    ];
    tube(b, &st, &trunk, n);
    for z in [-0.15, 0.15] {
        let eye = [
            (v(0.06, 2.3, z), 0.08, 0.1),
            (v(0.2, 2.34, z), 0.2, 0.22),
            (v(0.38, 2.28, z), 0.06, 0.08),
        ];
        tube(b, &st, &eye, n);
    }
    for (step, z) in [(0.62, -0.16), (-0.66, 0.16)] {
        let leg = [
            v(-0.1, 1.15, z),
            v(0.45 * step + 0.12, 0.65, z),
            v(step, 0., z),
        ];
        limb(b, &st, &leg, &[0.2, 0.15, 0.09], n);
        // The calf trails back in a fin.
        let fin = [v(0.45 * step + 0.05, 0.7, z), v(step - 0.42, 0.42, z)];
        limb(b, &st, &fin, &[0.13, 0.02], n);
    }
    for (y, z) in [(1.75, -0.3), (1.75, 0.3), (1.35, -0.26), (1.35, 0.26)] {
        let wing = [
            v(0.02, y, z),
            v(-0.5, y + 0.22, 1.7 * z),
            v(-1.05, y - 0.05, 1.3 * z),
        ];
        limb(b, &st, &wing, &[0.1, 0.17, 0.02], n);
    }
    let tail = [v(-0.15, 1.1, 0.), v(-0.6, 0.75, 0.), v(-1., 0.8, 0.)];
    limb(b, &st, &tail, &[0.17, 0.11, 0.03], n);
    s.m.collide(at + Vec3::Y * 2.2, v(1.6, 2.6, 0.9));
}
