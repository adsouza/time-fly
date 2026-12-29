//! What the museums the fly can enter are made of: halls inside wings, and round-limbed figures.
use super::*;
use crate::geometry::Builder;
use crate::interiors::{deco_box, solid_box, wall};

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

/// Where an animal stands, the way it faces (from `+x` toward `+z`) and its size.
#[derive(Copy, Clone)]
pub(super) struct Stand {
    pub at: Vec3,
    pub yaw: f32,
    pub size: f32,
}

impl Stand {
    pub fn new(at: Vec3, yaw: f32, size: f32) -> Self {
        Self { at, yaw, size }
    }

    pub(super) fn put(&self, p: Vec3) -> Vec3 {
        self.at + Quat::from_rotation_y(-self.yaw) * (p * self.size)
    }
}

/// A round of `n` sides along `path`: each point with its half width and half height.
pub(super) fn tube(b: &mut Builder, st: &Stand, path: &[(Vec3, f32, f32)], n: usize) {
    // Each ring's sideways turns no more than the path does, or an upright limb would twist.
    let mut side = Vec3::ZERO;
    let mut rings: Vec<Vec<Vec3>> = Vec::new();
    for (k, &(p, wide, high)) in path.iter().enumerate() {
        let way = path[(k + 1).min(path.len() - 1)].0 - path[k.saturating_sub(1)].0;
        let way = way.normalize_or(Vec3::X);
        let level = way.cross(Vec3::Y);
        side = if k > 0 {
            side.reject_from_normalized(way)
        } else if level.length() > 0.3 {
            level
        } else {
            Vec3::Z.reject_from_normalized(way)
        }
        .normalize_or(Vec3::Z);
        let up = side.cross(way);
        let ring = (0..n).map(|i| {
            let (sin, cos) = (TAU * i as f32 / n as f32).sin_cos();
            st.put(p + side * (cos * wide) + up * (sin * high))
        });
        rings.push(ring.collect());
    }
    for (k, pair) in rings.windows(2).enumerate() {
        let mid = st.put((path[k].0 + path[k + 1].0) / 2.);
        for i in 0..n {
            let j = (i + 1) % n;
            let quad = [pair[0][i], pair[0][j], pair[1][j], pair[1][i]];
            let out = (quad[0] + quad[1] + quad[2] + quad[3]) / 4. - mid;
            for tri in [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]] {
                face(b, &tri, out);
            }
        }
    }
    let ends = [(0, 1), (path.len() - 1, path.len() - 2)];
    for (end, next) in ends {
        face(b, &rings[end], st.put(path[end].0) - st.put(path[next].0));
    }
}

/// A limb of even thickness at each joint.
pub(super) fn limb(b: &mut Builder, st: &Stand, joints: &[Vec3], r: &[f32], n: usize) {
    let path: Vec<_> = joints.iter().zip(r).map(|(p, r)| (*p, *r, *r)).collect();
    tube(b, st, &path, n);
}
