//! Japanese roofs: the hipped skirt between two storeys, the hip-and-gable over a hall, and the
//! gables set into them. Everything is built about the origin, long side along `x`.
use super::*;
use crate::geometry::Builder;
use crate::models::Lod;

/// Grey fired tiles.
pub const TILES: Colour = [94, 99, 104];

/// White plaster walls and trim.
pub const PLASTER: Colour = [236, 233, 224];

/// Dark structural timber.
const TIMBER: Colour = [104, 74, 50];

fn finished(m: &mut Model, finish: Finish, f: impl FnOnce(&mut Model)) {
    let previous = m.set_finish(finish);
    f(m);
    m.set_finish(previous);
}

/// The weathered lattice that closes a hall's gable.
const LATTICE: Colour = [128, 114, 96];

/// What a roof is laid in.
#[derive(Clone, Copy)]
pub struct Cover {
    pub tile: Colour,
    /// The gable ends' faces.
    pub gable: Colour,
    /// The barge boards, ridge ends and finials.
    pub trim: Colour,
    /// What its planes are covered with: fired tiles, or bark.
    pub laid: Finish,
    pub lod: Lod,
}

impl Cover {
    /// A hall's: grey tiles, and gables behind a timber lattice.
    pub fn plain(lod: Lod) -> Self {
        Cover {
            tile: TILES,
            gable: LATTICE,
            trim: PLASTER,
            laid: Finish::RoofTile,
            lod,
        }
    }
    fn full(self) -> bool {
        self.lod == Lod::Full
    }
}

/// How far (as a share of the overhang) the eaves turn up at a corner.
const FLARE: f32 = 0.22;

/// A roof plane's ring from `outer` (half sizes at `y`) in to `inner` at `top`, hollow in
/// section as tiles hang, with its eaves' edge and underside.
pub fn skirt(m: &mut Model, c: Cover, outer: Vec2, y: f32, inner: Vec2, top: f32) {
    let lift = (outer - inner).min_element() * FLARE * 0.5;
    let mid = (outer.lerp(inner, 0.5), y + (top - y) * 0.4);
    let rings = if c.full() {
        vec![(outer, y), mid, (inner, top)]
    } else {
        vec![(outer, y), (inner, top)]
    };
    finished(m, c.laid, |m| {
        let part = m.part(c.tile);
        for (k, w) in rings.windows(2).enumerate() {
            let up = if k == 0 && c.full() { lift } else { 0. };
            four(part, w[0], w[1], up);
        }
    });
    if c.full() {
        let (depth, part) = (0.35, m.part(TIMBER));
        for i in 0..4 {
            let side = corners(outer);
            let (a, b) = (side[i], side[(i + 1) % 4]);
            let out = point((a + b) * 0.5, 0.);
            // The eaves' edge follows the turned-up corners.
            let (p, q) = (a.lerp(b, 0.16), a.lerp(b, 0.84));
            for (u, v, h, k) in [(a, p, lift, 0.), (p, q, 0., 0.), (q, b, 0., lift)] {
                let quad = [
                    point(u, y + h - depth),
                    point(v, y + k - depth),
                    point(v, y + k),
                    point(u, y + h),
                ];
                face(part, &quad, out);
            }
        }
        face(
            part,
            &corners(outer).map(|p| point(p, y - depth)),
            Vec3::NEG_Y,
        );
    }
}

fn corners(h: Vec2) -> [Vec2; 4] {
    [
        Vec2::new(-h.x, -h.y),
        Vec2::new(h.x, -h.y),
        Vec2::new(h.x, h.y),
        Vec2::new(-h.x, h.y),
    ]
}

/// The four planes between two rings, the lower one's corners raised by `lift`.
fn four(part: &mut Builder, (a, y): (Vec2, f32), (b, top): (Vec2, f32), lift: f32) {
    let (low, high) = (corners(a), corners(b));
    for i in 0..4 {
        let j = (i + 1) % 4;
        let out = point(low[i] + low[j], 1.);
        if lift == 0. {
            let quad = [
                point(low[i], y),
                point(low[j], y),
                point(high[j], top),
                point(high[i], top),
            ];
            face(part, &quad, out);
            continue;
        }
        let (p, q) = (low[i].lerp(low[j], 0.16), low[i].lerp(low[j], 0.84));
        let (r, t) = (high[i].lerp(high[j], 0.16), high[i].lerp(high[j], 0.84));
        for (u, v, w, x, [h, k]) in [
            (low[i], p, r, high[i], [lift, 0.]),
            (p, q, t, r, [0., 0.]),
            (q, low[j], high[j], t, [0., lift]),
        ] {
            let quad = [
                point(u, y + h),
                point(v, y + k),
                point(w, top),
                point(x, top),
            ];
            for t in [[0, 1, 2], [0, 2, 3]] {
                face(part, &t.map(|i: usize| quad[i]), out);
            }
        }
    }
}

/// A hip-and-gable roof over walls of `size`, its eaves `over` out at `y`, its ridge at `top`.
pub fn hip_and_gable(m: &mut Model, c: Cover, size: Vec2, y: f32, over: f32, top: f32) {
    let half = size * 0.5;
    let outer = half + Vec2::splat(over);
    let brow = Vec2::new(half.x * 0.84, outer.y * 0.52);
    let y1 = y + (top - y) * 0.42;
    skirt(m, c, outer, y, brow, y1);
    let ridge = brow.x + over * 0.25;
    finished(m, c.laid, |m| {
        let part = m.part(c.tile);
        for z in [-1., 1.] {
            let quad = [
                Vec3::new(-ridge, y1, z * brow.y),
                Vec3::new(ridge, y1, z * brow.y),
                Vec3::new(ridge, top, 0.),
                Vec3::new(-ridge, top, 0.),
            ];
            face(part, &quad, Vec3::new(0., 1., z));
        }
    });
    let end = m.part(c.gable);
    for x in [-1., 1.] {
        let tri = [
            Vec3::new(x * brow.x, y1, -brow.y),
            Vec3::new(x * brow.x, y1, brow.y),
            Vec3::new(x * brow.x, top, 0.),
        ];
        face(end, &tri, Vec3::X * x);
    }
    if c.lod == Lod::Far {
        return;
    }
    let ridge_size = Vec3::new(ridge * 2., 0.5, 0.5);
    m.part(c.tile)
        .cuboid(Vec3::new(0., top + 0.1, 0.), ridge_size, Quat::IDENTITY);
    if c.full() {
        barge_boards(m, c, ridge, brow.y, [y1, top]);
    }
}

/// The boards along a gable's two slopes, at both ends of the ridge.
fn barge_boards(m: &mut Model, c: Cover, x: f32, z: f32, [lo, top]: [f32; 2]) {
    let part = m.part(c.trim);
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            let quad = [
                Vec3::new(sx * x, lo - 0.1, sz * z),
                Vec3::new(sx * x, lo - 0.65, sz * z),
                Vec3::new(sx * x, top - 0.75, 0.),
                Vec3::new(sx * x, top + 0.05, 0.),
            ];
            face(part, &quad, Vec3::X * sx);
            face(part, &quad, Vec3::X * -sx);
        }
    }
}

/// A gable's outline across it: the plain triangle, or the bowed one with its brow flat at the
/// ends (karahafu). Shares of the half width and of the height.
const PEAK: [(f32, f32); 3] = [(-1., 0.), (0., 1.), (1., 0.)];
const BOWED: [(f32, f32); 9] = [
    (-1., 0.),
    (-0.78, 0.04),
    (-0.52, 0.34),
    (-0.26, 0.82),
    (0., 1.),
    (0.26, 0.82),
    (0.52, 0.34),
    (0.78, 0.04),
    (1., 0.),
];

/// A dormer gable: its foot's middle at `at`, facing `turn` (radians from `+x` toward `+z`),
/// `size` wide, high and deep.
pub fn gable(m: &mut Model, c: Cover, at: Vec3, turn: f32, size: Vec3, bowed: bool) {
    let line: &[(f32, f32)] = if bowed && c.full() { &BOWED } else { &PEAK };
    let (out, side) = (Vec2::from_angle(turn), Vec2::from_angle(turn).perp());
    let place =
        |(u, v): (f32, f32), d: f32| at + point(side * u * size.x * 0.5 + out * d, v * size.y);
    finished(m, Finish::RoofTile, |m| {
        let part = m.part(c.tile);
        for w in line.windows(2) {
            let quad = [
                place(w[0], 0.35),
                place(w[1], 0.35),
                place(w[1], -size.z),
                place(w[0], -size.z),
            ];
            let lean = (w[0].0 + w[1].0) * 0.5;
            face(part, &quad, point(side * lean, 1.));
        }
    });
    let inset = |(u, v): (f32, f32)| (u * 0.86, v * 0.84);
    let front: Vec<Vec3> = line.iter().map(|&p| place(inset(p), 0.)).collect();
    let part = m.part(c.gable);
    for w in front.windows(2) {
        let foot = [front[0], front[line.len() - 1]];
        let mid = (foot[0] + foot[1]) * 0.5;
        face(part, &[mid, w[0], w[1]], point(out, 0.));
    }
    if c.full() {
        let part = m.part(c.trim);
        for w in line.windows(2) {
            let quad = [
                place(w[0], 0.36),
                place(w[1], 0.36),
                place(inset(w[1]), 0.36),
                place(inset(w[0]), 0.36),
            ];
            face(part, &quad, point(out, 0.));
        }
    }
}

/// A row of `n` barred windows along each long side (`x`) and `k` along each short one, their
/// middles at `y`, on walls of `size`.
pub fn windows(
    m: &mut Model,
    c: [Colour; 2],
    size: Vec2,
    y: f32,
    pane: Vec2,
    [n, k]: [usize; 2],
    bars: bool,
) {
    let half = size * 0.5;
    for (turn, count, length, off) in [
        (0., n, size.x, half.y),
        (PI, n, size.x, half.y),
        (PI * 0.5, k, size.y, half.x),
        (-PI * 0.5, k, size.y, half.x),
    ] {
        let along = Vec2::from_angle(turn);
        let out = along.perp();
        for i in 0..count {
            let u = length * ((i as f32 + 0.5) / count as f32 - 0.5);
            let mid = along * u + out * (off + 0.05);
            let quad = |a: f32, b: f32, lift: f32| {
                [(a, -1.), (b, -1.), (b, 1.), (a, 1.)]
                    .map(|(s, v)| point(mid + along * s + out * lift, y + v * pane.y * 0.5))
            };
            let w = pane.x * 0.5;
            face(m.part(c[0]), &quad(-w, w, 0.), point(out, 0.));
            if bars {
                let part = m.part(c[1]);
                for b in [-0.5, 0., 0.5] {
                    let x = b * pane.x;
                    face(part, &quad(x - 0.07, x + 0.07, 0.06), point(out, 0.));
                }
            }
        }
    }
}
