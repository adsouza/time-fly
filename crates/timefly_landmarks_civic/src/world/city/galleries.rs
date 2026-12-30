//! What the museums the fly can enter are made of: halls inside wings, and round-limbed figures.
use super::*;
use crate::interiors::{deco_box, solid_box, wall};
use crate::world::facade::Wall;
pub(super) use crate::world::limbs::{Stand, limb, tube};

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
