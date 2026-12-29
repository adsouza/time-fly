//! The museum's animals: mounted skeletons, stuffed elephants and the blue whale. Each is laid out
//! with `+x` forward, `+y` up and `+z` to its right, its feet on the ground.
use super::*;
use crate::geometry::Builder;
use crate::parts::wire;

/// Dark fossil bone, as at the museum.
pub(super) const BONE: Colour = [116, 90, 64];
const HIDE: Colour = [92, 86, 82];
const IVORY: Colour = [222, 206, 170];
const WHALE: Colour = [70, 92, 112];
const BELLY: Colour = [152, 162, 166];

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

    fn put(&self, p: Vec3) -> Vec3 {
        self.at + Quat::from_rotation_y(-self.yaw) * (p * self.size)
    }
}

/// A round of `n` sides along `path`: each point with its half width and half height.
fn tube(b: &mut Builder, st: &Stand, path: &[(Vec3, f32, f32)], n: usize) {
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
fn limb(b: &mut Builder, st: &Stand, joints: &[Vec3], r: &[f32], n: usize) {
    let path: Vec<_> = joints.iter().zip(r).map(|(p, r)| (*p, *r, *r)).collect();
    tube(b, st, &path, n);
}

/// The smooth line through `p`, `t` from 0 at the first to 1 at the last.
fn along(p: &[[f32; 3]], t: f32) -> Vec3 {
    let last = p.len() - 1;
    let u = (t * last as f32).clamp(0., last as f32 - 1e-4);
    let (k, f) = (u as usize, u.fract());
    let at = |i: isize| Vec3::from(p[(k as isize + i).clamp(0, last as isize) as usize]);
    let (a, b, c, d) = (at(-1), at(0), at(1), at(2));
    0.5 * ((2. * b)
        + (c - a) * f
        + (2. * a - 5. * b + 4. * c - d) * f * f
        + (3. * b - a - 3. * c + d) * f * f * f)
}

/// A mounted skeleton.
struct Bones {
    /// The backbone from the skull to the tail's tip: `x`, `y`, and the half height of a vertebra.
    spine: &'static [[f32; 3]],
    vertebrae: usize,
    /// Where along the backbone the ribs begin and end, how many pairs, how deep and how wide.
    ribs: ([f32; 2], usize, f32, f32),
    /// Each leg's joints from the top, their `z` for the right side, and the thickest bone.
    legs: &'static [(&'static [[f32; 3]], f32)],
    /// The skull's length, height and width, and how far it nods and gapes.
    skull: [f32; 5],
}

impl Bones {
    fn draw(&self, s: &mut Site, st: Stand) {
        let full = s.full();
        let b = s.m.part(BONE);
        self.backbone(b, &st, full);
        self.cage(b, &st, full);
        for (joints, r) in self.legs {
            self.leg(b, &st, joints, *r, full);
        }
        self.skull(b, &st, full);
    }

    fn at(&self, t: f32) -> (Vec3, f32) {
        let p = along(self.spine, t);
        (p.with_z(0.), p.z.max(0.02))
    }

    fn backbone(&self, b: &mut Builder, st: &Stand, full: bool) {
        let n = if full { self.vertebrae } else { 14 };
        let turn = Quat::from_rotation_y(-st.yaw);
        for k in 0..n {
            let (a, r) = self.at(k as f32 / n as f32);
            let (c, _) = self.at((k + 1) as f32 / n as f32);
            let (way, mid) = (c - a, (a + c) / 2.);
            let lean = turn * Quat::from_rotation_z(way.y.atan2(way.x));
            let long = way.length() * if full { 0.78 } else { 1. };
            let size = v(long, 1.2 * r, 1.1 * r) * st.size;
            b.cuboid(st.put(mid), size, lean);
            if full {
                // The spine that stands on each vertebra.
                let up = v(way.y, -way.x, 0.).normalize_or(Vec3::Y);
                let foot = mid + up * r * 1.1;
                let size = v(0.4 * long, 1.1 * r, 0.22 * r) * st.size;
                b.cuboid(st.put(foot), size, lean);
            }
        }
    }

    fn cage(&self, b: &mut Builder, st: &Stand, full: bool) {
        let ([from, to], n, deep, wide) = self.ribs;
        let n = if full { n } else { n / 3 };
        for k in 0..n {
            let t = (k as f32 + 0.5) / n as f32;
            let (p, r) = self.at(from + (to - from) * t);
            let (q, _) = self.at(from + (to - from) * t + 0.02);
            let back = (q - p).normalize_or(Vec3::NEG_X);
            let down = v(-back.y, back.x, 0.);
            let belly = (PI * (0.15 + 0.8 * t)).sin();
            for side in [-1., 1.] {
                let z = Vec3::Z * side * wide * (0.45 + 0.55 * belly);
                let a = p + down * 0.2 * r;
                let c = p + z + down * deep * 0.38 * belly + back * 0.05 * deep;
                let d = p + z * 0.72 + down * deep * belly + back * 0.16 * deep;
                let thick = 0.24 * r * st.size;
                wire(b, st.put(a), st.put(c), thick);
                wire(b, st.put(c), st.put(d), thick);
            }
        }
    }

    /// A leg: long bones thick at their joints, and three toes.
    fn leg(&self, b: &mut Builder, st: &Stand, joints: &[[f32; 3]], r: f32, full: bool) {
        let n = if full { 6 } else { 4 };
        for (k, w) in joints.windows(2).enumerate() {
            let (a, c) = (Vec3::from(w[0]), Vec3::from(w[1]));
            let r = r * [1., 0.78, 0.6, 0.5, 0.5][k.min(4)];
            let path = [a, a.lerp(c, 0.18), a.lerp(c, 0.82), c];
            limb(b, st, &path, &[r, 0.6 * r, 0.55 * r, 0.9 * r], n);
        }
        let foot = Vec3::from(joints[joints.len() - 1]);
        if foot.y > 0.6 || !full {
            return;
        }
        for toe in [-0.6f32, 0., 0.6] {
            let tip = foot + v(2.6 * r * toe.cos(), 0., 2.6 * r * toe.sin());
            wire(b, st.put(foot), st.put(tip.with_y(0.04)), 0.4 * r * st.size);
        }
    }

    fn skull(&self, b: &mut Builder, st: &Stand, full: bool) {
        let [long, high, wide, nod, gape] = self.skull;
        let (root, _) = self.at(0.);
        let n = if full { 8 } else { 5 };
        let turned = |a: f32, x: f32, y: f32| root + Quat::from_rotation_z(a) * v(x, y, 0.);
        // The skull, then the jaw under it.
        let top = [
            (-0.1, 0.1, 0.5, 0.4),
            (0.2, 0.16, 1., 0.62),
            (0.55, 0.06, 0.72, 0.5),
            (1., -0.06, 0.46, 0.44),
        ]
        .map(|(x, y, w, h)| {
            let p = turned(nod, x * long, y * high);
            (p, w * wide / 2., h * high / 2.)
        });
        tube(b, st, &top, n);
        let jaw = [
            (0., -0.32, 0.8, 0.26),
            (0.5, -0.36, 0.6, 0.2),
            (0.95, -0.3, 0.3, 0.12),
        ]
        .map(|(x, y, w, h)| {
            let p = turned(nod - gape, x * long, y * high);
            (p, w * wide / 2., h * high / 2.)
        });
        tube(b, st, &jaw, n);
    }
}

/// The Barosaurus of the rotunda, reared up on its hind legs, its head 15 m over the floor.
const BAROSAURUS: Bones = Bones {
    spine: &[
        [5.5, 15.1, 0.12],
        [4.7, 14.4, 0.13],
        [4.1, 12.6, 0.16],
        [4., 10.4, 0.2],
        [3.5, 8.3, 0.27],
        [2.2, 6.3, 0.33],
        [0.4, 4.4, 0.36],
        [-1.6, 3.1, 0.3],
        [-4., 1.9, 0.22],
        [-6.8, 1.2, 0.15],
        [-9.6, 1.3, 0.09],
        [-12.2, 1.9, 0.05],
    ],
    vertebrae: 74,
    ribs: ([0.36, 0.54], 11, 2.1, 0.85),
    legs: &[
        (
            &[
                [0.3, 4.2, 0.55],
                [0.9, 2.2, 0.8],
                [0.1, 0.7, 0.8],
                [0.3, 0.1, 0.8],
            ],
            0.3,
        ),
        (
            &[
                [0.3, 4.2, -0.55],
                [-0.3, 2.2, -0.8],
                [-1., 0.7, -0.8],
                [-0.8, 0.1, -0.8],
            ],
            0.3,
        ),
        (
            &[
                [3.4, 7.2, 0.7],
                [4.6, 6., 0.9],
                [5.6, 6.5, 0.9],
                [6.1, 6.1, 0.9],
            ],
            0.22,
        ),
        (
            &[
                [3.4, 7.2, -0.7],
                [4.8, 6.5, -0.9],
                [5.7, 7.2, -0.9],
                [6.2, 6.9, -0.9],
            ],
            0.22,
        ),
    ],
    skull: [0.75, 0.42, 0.34, -0.35, 0.25],
};

/// A long-necked dinosaur walking, 21 m long: the museum's Brontosaurus, or the young Barosaurus.
const WALKING: Bones = Bones {
    spine: &[
        [10.2, 4.3, 0.12],
        [9., 4.5, 0.15],
        [7.2, 4.3, 0.2],
        [5.2, 3.9, 0.26],
        [3.2, 4., 0.32],
        [1.2, 4.6, 0.36],
        [-0.8, 4.7, 0.38],
        [-3., 4., 0.32],
        [-5.4, 2.5, 0.22],
        [-7.8, 1.3, 0.14],
        [-10., 0.6, 0.06],
    ],
    vertebrae: 68,
    ribs: ([0.38, 0.6], 12, 2.4, 1.05),
    legs: &[
        (
            &[
                [-1., 4.4, 0.7],
                [-0.3, 2.4, 0.9],
                [-1.1, 0.8, 0.9],
                [-0.9, 0.1, 0.9],
            ],
            0.34,
        ),
        (
            &[
                [-1., 4.4, -0.7],
                [-1., 2.4, -0.9],
                [-2.1, 0.9, -0.9],
                [-2., 0.1, -0.9],
            ],
            0.34,
        ),
        (
            &[
                [3., 3.4, 0.85],
                [2.7, 2., 1.],
                [2.5, 0.8, 1.],
                [2.7, 0.1, 1.],
            ],
            0.28,
        ),
        (
            &[
                [3., 3.4, -0.85],
                [3.5, 2., -1.],
                [3.4, 0.8, -1.],
                [3.7, 0.1, -1.],
            ],
            0.28,
        ),
    ],
    skull: [0.7, 0.42, 0.36, -0.2, 0.15],
};

/// Tyrannosaurus as it has stood since the 1990s, its back level and its tail in the air; the
/// Allosaurus of the rotunda is the same beast at two thirds the size.
const STALKING: Bones = Bones {
    spine: &[
        [4.4, 4., 0.2],
        [3.8, 3.9, 0.24],
        [3., 3.4, 0.28],
        [1.6, 3.2, 0.32],
        [0., 3.4, 0.36],
        [-1.8, 3.4, 0.3],
        [-3.8, 3.2, 0.2],
        [-5.8, 3.2, 0.12],
        [-7.4, 3.5, 0.05],
    ],
    vertebrae: 54,
    ribs: ([0.26, 0.46], 10, 1.7, 0.72),
    legs: &[
        (
            &[
                [0., 3.2, 0.35],
                [1., 2.1, 0.55],
                [-0.1, 1.1, 0.55],
                [0.5, 0.15, 0.55],
            ],
            0.26,
        ),
        (
            &[
                [0., 3.2, -0.35],
                [0.3, 1.9, -0.55],
                [-1.3, 1.2, -0.55],
                [-1.1, 0.15, -0.55],
            ],
            0.26,
        ),
        (&[[2.5, 2.7, 0.5], [2.3, 2.1, 0.6], [2.8, 1.9, 0.55]], 0.1),
        (
            &[[2.5, 2.7, -0.5], [2.3, 2.1, -0.6], [2.8, 1.9, -0.55]],
            0.1,
        ),
    ],
    skull: [1.6, 1.3, 0.85, -0.08, 0.36],
};

/// Tyrannosaurus as the museum stood it up in 1915: upright, its tail along the ground.
const UPRIGHT: Bones = Bones {
    spine: &[
        [2.6, 5.4, 0.2],
        [2.1, 5.4, 0.24],
        [1.7, 4.8, 0.28],
        [0.9, 3.9, 0.32],
        [-0.2, 3.1, 0.36],
        [-1.7, 2., 0.3],
        [-3.4, 0.8, 0.2],
        [-5.4, 0.2, 0.12],
        [-7.4, 0.15, 0.05],
    ],
    vertebrae: 54,
    ribs: ([0.26, 0.46], 10, 1.7, 0.72),
    legs: &[
        (
            &[
                [0., 3., 0.35],
                [0.9, 1.9, 0.55],
                [-0.2, 0.9, 0.55],
                [0.2, 0.15, 0.55],
            ],
            0.26,
        ),
        (
            &[
                [0., 3., -0.35],
                [0.5, 1.8, -0.55],
                [-0.9, 0.9, -0.55],
                [-0.6, 0.15, -0.55],
            ],
            0.26,
        ),
        (&[[1.7, 3.9, 0.5], [1.7, 3.2, 0.6], [2.2, 3.2, 0.55]], 0.1),
        (
            &[[1.7, 3.9, -0.5], [1.7, 3.2, -0.6], [2.2, 3.2, -0.55]],
            0.1,
        ),
    ],
    skull: [1.6, 1.25, 0.85, 0.05, 0.3],
};

/// Triceratops, without its frill and horns.
const HORNED: Bones = Bones {
    spine: &[
        [2.5, 1.8, 0.2],
        [1.6, 2.1, 0.24],
        [0.2, 2.5, 0.26],
        [-1.4, 2.4, 0.26],
        [-2.8, 1.6, 0.18],
        [-4.2, 0.7, 0.07],
    ],
    vertebrae: 32,
    ribs: ([0.16, 0.56], 12, 1.45, 0.72),
    legs: &[
        (
            &[
                [-1.3, 2.2, 0.45],
                [-0.7, 1.3, 0.6],
                [-1.2, 0.5, 0.6],
                [-1., 0.1, 0.6],
            ],
            0.22,
        ),
        (
            &[
                [-1.3, 2.2, -0.45],
                [-1.1, 1.3, -0.6],
                [-1.8, 0.5, -0.6],
                [-1.6, 0.1, -0.6],
            ],
            0.22,
        ),
        (
            &[
                [1.3, 1.7, 0.55],
                [0.9, 1., 0.8],
                [1.2, 0.4, 0.7],
                [1.4, 0.1, 0.7],
            ],
            0.2,
        ),
        (
            &[
                [1.3, 1.7, -0.55],
                [1.3, 1., -0.8],
                [1.6, 0.4, -0.7],
                [1.8, 0.1, -0.7],
            ],
            0.2,
        ),
    ],
    skull: [1.6, 0.9, 0.7, -0.25, 0.08],
};

pub(super) fn barosaurus(s: &mut Site, st: Stand) {
    BAROSAURUS.draw(s, st);
}

pub(super) fn walking(s: &mut Site, st: Stand) {
    WALKING.draw(s, st);
}

pub(super) fn hunter(s: &mut Site, st: Stand, upright: bool) {
    if upright { &UPRIGHT } else { &STALKING }.draw(s, st);
}

pub(super) fn triceratops(s: &mut Site, st: Stand) {
    HORNED.draw(s, st);
    // The frill, a fan of bone behind the skull, and the three horns.
    let b = s.m.part(BONE);
    let root = v(2.5, 2., 0.);
    let edge = |k: usize| {
        let a = PI * k as f32 / 8.;
        root + v(-0.55 - 0.25 * a.sin(), 0.95 * a.sin(), 0.95 * a.cos())
    };
    for k in 0..8 {
        for out in [Vec3::X, Vec3::NEG_X] {
            let tri = [root, edge(k), edge(k + 1)].map(|p| st.put(p));
            face(b, &tri, Quat::from_rotation_y(-st.yaw) * out);
        }
    }
    for (foot, tip) in [
        (v(2.9, 2., 0.28), v(3.8, 2.6, 0.45)),
        (v(2.9, 2., -0.28), v(3.8, 2.6, -0.45)),
        (v(3.7, 1.5, 0.), v(3.95, 1.85, 0.)),
    ] {
        limb(b, &st, &[foot, tip], &[0.1, 0.02], 6);
    }
}

/// An African elephant 3.2 m high at the shoulder, its trunk up when it is `alarmed`.
pub(super) fn elephant(s: &mut Site, st: Stand, alarmed: bool) {
    let n = s.steps(10, 6, 0);
    let b = s.m.round_part(HIDE);
    let body = [
        (-1.75, 1.75, 0.3, 0.35),
        (-1.45, 2., 0.72, 0.8),
        (-0.5, 2.05, 0.92, 0.98),
        (0.6, 2.2, 0.88, 0.95),
        (1.3, 2.4, 0.62, 0.72),
        (1.85, 2.65, 0.46, 0.56),
        (2.3, 2.55, 0.3, 0.38),
    ]
    .map(|(x, y, w, h)| (v(x, y, 0.), w, h));
    tube(b, &st, &body, n);
    for (x, step) in [(-1.2, 0.18), (0.85, -0.18)] {
        for side in [-1f32, 1.] {
            let z = 0.48 * side;
            let foot = x + step * side;
            let leg = [
                v(x, 1.7, z),
                v(x, 0.85, z),
                v(foot, 0.25, z),
                v(foot, 0., z),
            ];
            limb(b, &st, &leg, &[0.34, 0.24, 0.23, 0.27], n);
        }
    }
    let trunk = if alarmed {
        [
            v(2.3, 2.5, 0.),
            v(2.9, 2.4, 0.),
            v(3.4, 2.9, 0.),
            v(3.5, 3.5, 0.),
        ]
    } else {
        [
            v(2.3, 2.5, 0.),
            v(2.65, 1.7, 0.),
            v(2.65, 0.9, 0.),
            v(2.85, 0.35, 0.),
        ]
    };
    limb(b, &st, &trunk, &[0.27, 0.2, 0.14, 0.09], n);
    limb(
        b,
        &st,
        &[v(-1.75, 2., 0.), v(-2., 0.9, 0.)],
        &[0.07, 0.03],
        5,
    );
    for side in [-1f32, 1.] {
        // An ear, held out from the head.
        let ear = [
            (1.7, 3.2, 0.42),
            (1.15, 3.25, 1.05),
            (0.95, 2.5, 1.15),
            (1.35, 1.85, 0.8),
            (1.75, 2.2, 0.45),
        ]
        .map(|(x, y, z)| st.put(v(x, y, z * side)));
        for out in [Vec3::X, Vec3::NEG_X] {
            face(b, &ear, Quat::from_rotation_y(-st.yaw) * out);
        }
    }
    let b = s.m.part(IVORY);
    for side in [-1f32, 1.] {
        let z = 0.27 * side;
        let tusk = [v(2.2, 2.2, z), v(2.8, 1.75, 1.3 * z), v(3.3, 1.85, 1.2 * z)];
        limb(b, &st, &tusk, &[0.075, 0.06, 0.02], 5);
    }
    let turned = Quat::from_rotation_y(-st.yaw);
    let along = (turned * Vec3::X).abs();
    let size = v(1.8 + 2.4 * along.x, 3., 1.8 + 2.4 * along.z) * st.size;
    s.m.collide(st.put(v(0.2, 1.6, 0.)), size);
}

/// The pleats of a whale's throat, its eyes and the line of its mouth.
fn whale_marks(
    s: &mut Site,
    st: &Stand,
    dive: impl Fn(f32, f32, f32) -> Vec3,
    hull: &[(f32, f32, f32, f32)],
) {
    const PLEAT: Colour = [96, 112, 122];
    let on = |k: usize, a: f32| {
        let (x, y, w, h) = hull[k];
        let (sin, cos) = a.sin_cos();
        st.put(dive(x, y + 1.01 * h * sin, 1.01 * w * cos))
    };
    for i in 0..13 {
        let a = PI * (1.15 + 0.7 * i as f32 / 12.);
        for k in 1..5 {
            wire(s.m.part(PLEAT), on(k, a), on(k + 1, a), 0.045);
        }
    }
    for a in [-0.2, PI + 0.2] {
        for k in 0..2 {
            wire(s.m.part(BLACK), on(k, a), on(k + 1, a), 0.05);
        }
        let eye = on(2, a);
        s.m.part(BLACK)
            .cuboid(eye, Vec3::splat(0.26), Quat::IDENTITY);
    }
}

/// A blue whale 28.7 m long, pitched down as it dives. `st.at` is its middle.
pub(super) fn whale(s: &mut Site, st: Stand) {
    let n = s.steps(28, 12, 0);
    // Along the whale: how far on, how high its middle, its half width and half height.
    let hull = [
        (13.9, 0.1, 0.5, 0.25),
        (13., 0.15, 1.35, 0.7),
        (11., 0.1, 1.85, 1.25),
        (8., -0.1, 2., 1.75),
        (4., -0.15, 2., 1.95),
        (0., 0., 1.8, 1.8),
        (-4., 0.2, 1.35, 1.4),
        (-8., 0.4, 0.8, 1.),
        (-11.4, 0.6, 0.32, 0.62),
        (-13.2, 0.7, 0.12, 0.3),
    ];
    let dive = Quat::from_rotation_z(-0.2);
    let ring = |k: usize, i: usize| {
        let (x, y, w, h) = hull[k];
        let (sin, cos) = (TAU * i as f32 / n as f32).sin_cos();
        st.put(dive * v(x, y + h * sin, w * cos))
    };
    let middle = |k: usize| st.put(dive * v(hull[k].0, hull[k].1, 0.));
    for (colour, under) in [(WHALE, false), (BELLY, true)] {
        let b = s.m.round_part(colour);
        for k in 0..hull.len() - 1 {
            for i in 0..n {
                let low = (TAU * (i as f32 + 0.5) / n as f32).sin() < -0.35;
                if (low && k < 5) != under {
                    continue;
                }
                let quad = [
                    ring(k, i),
                    ring(k, i + 1),
                    ring(k + 1, i + 1),
                    ring(k + 1, i),
                ];
                let out = (quad[0] + quad[2]) / 2. - (middle(k) + middle(k + 1)) / 2.;
                face(b, &[quad[0], quad[1], quad[2]], out);
                face(b, &[quad[0], quad[2], quad[3]], out);
            }
        }
    }
    if s.full() {
        whale_marks(s, &st, |x, y, z| dive * v(x, y, z), &hull);
    }
    let b = s.m.part(WHALE);
    let snout: Vec<Vec3> = (0..n).map(|i| ring(0, i)).collect();
    face(b, &snout, middle(0) - middle(1));
    let mut blade = |line: &[[f32; 3]]| {
        let pts: Vec<Vec3> = line.iter().map(|p| st.put(dive * Vec3::from(*p))).collect();
        for (lift, out) in [(0.06, Vec3::Y), (-0.06, Vec3::NEG_Y)] {
            let side: Vec<Vec3> = pts.iter().map(|p| *p + Vec3::Y * lift).collect();
            face(b, &side, out);
        }
    };
    for side in [-1f32, 1.] {
        blade(&[
            [8.4, -0.9, 1.6 * side],
            [6.9, -1.1, 1.7 * side],
            [4.4, -3., 3.6 * side],
            [5.2, -2.9, 3.9 * side],
        ]);
        blade(&[
            [-11.8, 0.65, 0.],
            [-14., 0.75, 0.],
            [-15., 0.8, 3.6 * side],
            [-14., 0.8, 3.4 * side],
        ]);
    }
    let fin = [[-7.4, 1.4, 0.], [-8.7, 1.25, 0.], [-8.8, 1.85, 0.]];
    for out in [Vec3::Z, Vec3::NEG_Z] {
        let pts = fin.map(|p| st.put(dive * Vec3::from(p)));
        face(s.m.part(WHALE), &pts, Quat::from_rotation_y(-st.yaw) * out);
    }
    for k in 0..12 {
        let x = 13. - 2.3 * k as f32;
        let r = 3.9 * (1. - (x.abs() / 17.).powi(2));
        s.m.collide(st.put(dive * v(x, 0., 0.)), v(2.8, r, 2.8));
    }
}
