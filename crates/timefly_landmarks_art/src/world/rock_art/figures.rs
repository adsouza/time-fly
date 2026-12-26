//! The figures: outlines redrawn by hand in unit space and laid just proud of a flat wall.
//!
//! Each [`Figure`] faces left, standing on `y = 0`, and is sized by [`Pose::size`]. Its
//! outlines run through a few points and are rounded between them.
use super::*;
use crate::parts::triangulate;

/// How far (m) a mark lies proud of its wall, and each layer over the last.
const LAYER_M: f32 = 0.012;

pub(super) type P = [f32; 2];

/// A flat stretch of rock: a point on it, and its directions right and up as seen from outside.
#[derive(Clone, Copy)]
pub(super) struct Wall {
    pub origin: Vec3,
    pub right: Vec3,
    pub up: Vec3,
}

impl Wall {
    /// The wall over the run of a section from `foot` to `head`, both `(z, y)`, its origin at
    /// `x` on the foot.
    pub fn over(x: f32, foot: Vec2, head: Vec2) -> Wall {
        let up = (head - foot).normalize();
        Wall {
            origin: Vec3::new(x, foot.y, foot.x),
            right: Vec3::X,
            up: Vec3::new(0.0, up.y, up.x),
        }
    }

    pub fn point(&self, p: Vec2, layer: usize) -> Vec3 {
        self.origin + self.right * p.x + self.up * p.y + self.out() * (LAYER_M * (layer + 1) as f32)
    }

    fn out(&self) -> Vec3 {
        self.right.cross(self.up)
    }
}

/// Where a figure goes on its wall (m from the origin), its size, and whether it faces right.
#[derive(Clone, Copy)]
pub(super) struct Pose {
    pub at: Vec2,
    pub size: f32,
    pub right: bool,
    /// Turned anticlockwise (radians).
    pub turn: f32,
}

pub(super) fn pose(x: f32, y: f32, size: f32) -> Pose {
    Pose {
        at: Vec2::new(x, y),
        size,
        right: false,
        turn: 0.0,
    }
}

impl Pose {
    pub fn facing_right(self) -> Pose {
        Pose {
            right: true,
            ..self
        }
    }
    pub fn turned(self, turn: f32) -> Pose {
        Pose { turn, ..self }
    }
    /// A pose `share` the size at the point `p` of this one, turned and facing alike.
    pub fn on(self, p: P, share: f32) -> Pose {
        Pose {
            at: self.place(Vec2::from(p)),
            size: self.size * share,
            ..self
        }
    }
    fn place(&self, p: Vec2) -> Vec2 {
        let p = if self.right { Vec2::new(-p.x, p.y) } else { p };
        self.at + Vec2::from_angle(self.turn).rotate(p) * self.size
    }
}

/// Filled outlines, and lines with their widths, all in units of the figure's size.
pub(super) struct Figure {
    pub fills: &'static [&'static [P]],
    pub lines: &'static [(f32, &'static [P])],
}

/// A colour and the layer it lies in: a higher layer covers a lower one.
#[derive(Clone, Copy)]
pub(super) struct Ink(pub Colour, pub usize);

/// Rounds a run of points (Catmull–Rom), `cuts` to a span.
pub(super) fn rounded(points: &[Vec2], closed: bool, cuts: usize) -> Vec<Vec2> {
    let n = points.len();
    if n < 3 {
        return points.to_vec();
    }
    let at = |i: isize| {
        if closed {
            points[i.rem_euclid(n as isize) as usize]
        } else {
            points[i.clamp(0, n as isize - 1) as usize]
        }
    };
    let spans = if closed { n } else { n - 1 };
    let mut out = Vec::with_capacity(spans * cuts + 1);
    for i in 0..spans as isize {
        let [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        for k in 0..cuts {
            let t = k as f32 / cuts as f32;
            out.push(
                0.5 * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                    + (3.0 * b - a - 3.0 * c + d) * t * t * t),
            );
        }
    }
    if !closed {
        out.push(points[n - 1]);
    }
    out
}

fn vecs(points: &[P]) -> Vec<Vec2> {
    points.iter().map(|p| Vec2::from(*p)).collect()
}

/// Fills an outline on a wall.
pub(super) fn fill(s: &mut Site, wall: &Wall, ink: Ink, outline: &[Vec2]) {
    let part = s.m.part(ink.0);
    for t in triangulate(outline) {
        face(part, &t.map(|i| wall.point(outline[i], ink.1)), wall.out());
    }
}

/// Draws a line `width` (m) wide on a wall, mitred at its bends.
pub(super) fn line(s: &mut Site, wall: &Wall, ink: Ink, points: &[Vec2], width: f32) {
    let n = points.len();
    if n < 2 {
        return;
    }
    let side = |i: usize| {
        let along =
            (points[(i + 1).min(n - 1)] - points[i.saturating_sub(1)]).normalize_or(Vec2::X);
        along.perp() * (width / 2.0)
    };
    let part = s.m.part(ink.0);
    for i in 0..n - 1 {
        let (a, b, u, v) = (points[i], points[i + 1], side(i), side(i + 1));
        let quad = [a - u, b - v, b + v, a + u].map(|p| wall.point(p, ink.1));
        face(part, &quad, wall.out());
    }
}

/// Lays a figure on a wall: its fills in one ink and its lines in another, either left out.
pub(super) fn draw(
    s: &mut Site,
    wall: &Wall,
    figure: &Figure,
    pose: Pose,
    [fills, lines]: [Option<Ink>; 2],
) {
    let place = |p: Vec<Vec2>| p.into_iter().map(|p| pose.place(p)).collect::<Vec<_>>();
    if let Some(ink) = fills {
        for outline in figure.fills {
            fill(s, wall, ink, &place(rounded(&vecs(outline), true, 3)));
        }
    }
    if let Some(ink) = lines {
        for (width, points) in figure.lines {
            let run = place(rounded(&vecs(points), false, 3));
            line(s, wall, ink, &run, width * pose.size);
        }
    }
}

/// Lays a small figure on a wall in one ink, its corners left sharp: a crowd costs little.
pub(super) fn stamp(s: &mut Site, wall: &Wall, figure: &Figure, pose: Pose, ink: Ink) {
    let place =
        |run: &[P]| -> Vec<Vec2> { run.iter().map(|p| pose.place(Vec2::from(*p))).collect() };
    for outline in figure.fills {
        fill(s, wall, ink, &place(outline));
    }
    for (width, run) in figure.lines {
        line(s, wall, ink, &place(run), width * pose.size);
    }
}

/// Cuts a whole figure in outline, every line `width` of its size wide.
pub(super) fn engrave(
    s: &mut Site,
    wall: &Wall,
    figure: &Figure,
    pose: Pose,
    ink: Ink,
    width: f32,
) {
    trace(s, wall, figure, pose, ink, width);
    for (_, points) in figure.lines {
        let run: Vec<Vec2> = rounded(&vecs(points), false, 3)
            .into_iter()
            .map(|p| pose.place(p))
            .collect();
        line(s, wall, ink, &run, width * pose.size);
    }
}

/// Traces a figure's fills as lines `width` of its size wide.
pub(super) fn trace(s: &mut Site, wall: &Wall, figure: &Figure, pose: Pose, ink: Ink, width: f32) {
    for outline in figure.fills {
        let mut run = rounded(&vecs(outline), true, 3);
        run.extend(run.first().copied());
        run.extend(run.get(1).copied());
        let run: Vec<Vec2> = run.into_iter().map(|p| pose.place(p)).collect();
        line(s, wall, ink, &run, width * pose.size);
    }
}

/// A ring of `r` metres, its line `width` wide.
pub(super) fn ring(s: &mut Site, wall: &Wall, ink: Ink, at: Vec2, r: f32, width: f32) {
    let run: Vec<Vec2> = (0..=12)
        .map(|i| at + Vec2::from_angle(TAU * i as f32 / 12.0) * r)
        .collect();
    line(s, wall, ink, &run, width);
}

/// A round dab of `r` metres with a wandering edge.
pub(super) fn dab(s: &mut Site, wall: &Wall, ink: Ink, at: Vec2, r: f32, seed: u32) {
    let outline: Vec<Vec2> = (0..10)
        .map(|i| {
            at + Vec2::from_angle(TAU * i as f32 / 10.0) * r * (0.85 + 0.3 * rock::chance(i, seed))
        })
        .collect();
    fill(s, wall, ink, &outline);
}

/// A hand held to the wall and blown round with pigment: the wall's own colour shows through.
/// `size` is the hand's length (m).
pub(super) fn stencil(
    s: &mut Site,
    wall: &Wall,
    [pigment, bare]: [Colour; 2],
    pose: Pose,
    seed: u32,
) {
    let centre = pose.place(Vec2::new(-0.03, 0.5));
    let halo: Vec<Vec2> = (0..12)
        .map(|i| {
            let d = Vec2::from_angle(TAU * i as f32 / 12.0 + pose.turn);
            let r = Vec2::new(0.62, 0.74) * (0.88 + 0.24 * rock::chance(i, seed));
            centre + d * r * pose.size
        })
        .collect();
    fill(s, wall, Ink(pigment, seed as usize % 2), &halo);
    let hand: Vec<Vec2> = HAND.iter().map(|p| pose.place(Vec2::from(*p))).collect();
    fill(s, wall, Ink(bare, 2), &hand);
}

/// A left hand, palm to the wall.
const HAND: &[P] = &[
    [0.15, 0.0],
    [0.20, 0.25],
    [0.26, 0.46],
    [0.36, 0.72],
    [0.29, 0.78],
    [0.23, 0.74],
    [0.15, 0.53],
    [0.21, 0.88],
    [0.14, 0.95],
    [0.08, 0.90],
    [0.05, 0.55],
    [0.03, 0.94],
    [-0.04, 1.0],
    [-0.11, 0.94],
    [-0.07, 0.54],
    [-0.16, 0.86],
    [-0.24, 0.90],
    [-0.28, 0.83],
    [-0.20, 0.46],
    [-0.38, 0.62],
    [-0.47, 0.62],
    [-0.46, 0.53],
    [-0.30, 0.27],
    [-0.16, 0.10],
    [-0.14, 0.0],
];

/// A guanaco, heavy with young, as the hunters of the Pinturas painted them.
pub(super) const GUANACO: Figure = Figure {
    fills: &[&[
        [0.0, 0.86],
        [0.06, 0.92],
        [0.10, 1.0],
        [0.13, 0.91],
        [0.16, 0.76],
        [0.22, 0.60],
        [0.40, 0.57],
        [0.65, 0.58],
        [0.84, 0.54],
        [0.92, 0.42],
        [0.89, 0.22],
        [0.92, 0.0],
        [0.87, 0.0],
        [0.82, 0.22],
        [0.74, 0.28],
        [0.56, 0.24],
        [0.38, 0.29],
        [0.34, 0.16],
        [0.35, 0.0],
        [0.30, 0.0],
        [0.27, 0.20],
        [0.19, 0.38],
        [0.11, 0.58],
        [0.08, 0.78],
        [0.01, 0.80],
    ]],
    lines: &[
        (0.05, &[[0.40, 0.32], [0.41, 0.15], [0.44, 0.0]]),
        (0.05, &[[0.77, 0.32], [0.77, 0.15], [0.74, 0.0]]),
    ],
};

/// A hunter running with a bola, a stroke figure.
pub(super) const HUNTER: Figure = Figure {
    fills: &[&[[-0.08, 0.88], [0.0, 0.80], [0.08, 0.88], [0.0, 0.98]]],
    lines: &[
        (0.11, &[[0.0, 0.84], [0.03, 0.62], [0.05, 0.42]]),
        (0.08, &[[0.05, 0.44], [-0.10, 0.26], [-0.16, 0.0]]),
        (0.08, &[[0.05, 0.44], [0.20, 0.24], [0.34, 0.08]]),
        (0.06, &[[0.02, 0.72], [-0.18, 0.62], [-0.32, 0.74]]),
        (0.06, &[[0.02, 0.72], [0.20, 0.62], [0.28, 0.48]]),
    ],
};
