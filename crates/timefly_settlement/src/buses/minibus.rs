//! Karachi's W-11 minibus: a Mazda truck's chassis under a body of stamped steel, painted panels
//! and coloured bulbs, with a crest over the windscreen and a peacock's crown of thin sticks along
//! the roof.
//!
//! The steel, the painted flowers and peacocks, the bulbs and the sticks are as Ibrahim M. Khalil
//! (Mick Douglas's W-11 tram archive, 2006) and Arab News (2025) tell them. No source gives the
//! body's measures: they are close to photographs.
use super::*;

pub const HEIGHT_M: f32 = 3.55;
/// Half its width (m).
pub const SIDE: f32 = 1.1;
const END: f32 = Kind::Minibus.build().length_m as f32 / 2.0;
/// The top of the roof, and of the steel along the skirt.
const ROOF: f32 = 2.72;
const SKIRT: f32 = 0.92;
/// The windows' sills and heads.
const WINDOWS: [f32; 2] = [1.56, 2.2];
/// The windscreen's.
const SCREEN: [f32; 2] = [1.36, 2.12];

const STEEL: [u8; 3] = [214, 218, 222];
const PINK: [u8; 3] = [236, 62, 140];
const GREEN: [u8; 3] = [24, 150, 74];
const BLUE: [u8; 3] = [32, 92, 200];
const ORANGE: [u8; 3] = [246, 132, 28];
const TURQUOISE: [u8; 3] = [32, 186, 190];
const PURPLE: [u8; 3] = [122, 48, 160];

/// The colours of its panels, one bus after another: the first of each is the most of it.
const SCHEMES: [[[u8; 3]; 2]; 6] = [
    [RED, YELLOW],
    [BLUE, ORANGE],
    [GREEN, PINK],
    [PURPLE, YELLOW],
    [ORANGE, TURQUOISE],
    [TURQUOISE, RED],
];

/// The two colours of the bus `id`.
pub fn colours(id: usize) -> [[u8; 3]; 2] {
    SCHEMES[id % SCHEMES.len()]
}

const PETALS: [Paint; 3] = [
    Paint::Fixed(YELLOW),
    Paint::Fixed(PINK),
    Paint::Fixed(WHITE),
];
const BULBS: [[u8; 3]; 4] = [
    [255, 70, 60],
    [255, 214, 70],
    [90, 235, 120],
    [90, 170, 255],
];

/// A flat side to paint on: a point on it, and the way out of it.
#[derive(Copy, Clone)]
struct Canvas {
    at: Vec3,
    right: Vec3,
    out: Vec3,
}

/// How much further out (m) each coat lies than the one under it.
const COAT_M: f32 = 0.006;

impl Canvas {
    fn new(at: [f32; 3], out: Vec3) -> Canvas {
        Canvas {
            at: at.into(),
            right: Vec3::Y.cross(out),
            out,
        }
    }

    /// The point `u` m to the right and `v` m up, on this coat.
    fn point(self, [u, v]: [f32; 2], coat: u8) -> Vec3 {
        self.at + self.right * u + Vec3::Y * v + self.out * (COAT_M * f32::from(coat))
    }

    /// A shape that bulges outward all round, counter-clockwise.
    fn shape(self, b: &mut Builder, coat: u8, outline: &[[f32; 2]]) {
        let points: Vec<Vec3> = outline.iter().map(|&p| self.point(p, coat)).collect();
        let fan: Vec<[usize; 3]> = (1..points.len() - 1).map(|k| [0, k, k + 1]).collect();
        b.add(&points, &fan);
    }

    fn panel(self, b: &mut Builder, coat: u8, [u, v]: [f32; 2], [w, h]: [f32; 2]) {
        let (w, h) = (w / 2.0, h / 2.0);
        let corners = [
            [u - w, v - h],
            [u + w, v - h],
            [u + w, v + h],
            [u - w, v + h],
        ];
        self.shape(b, coat, &corners);
    }

    fn diamond(self, b: &mut Builder, coat: u8, [u, v]: [f32; 2], [w, h]: [f32; 2]) {
        let (w, h) = (w / 2.0, h / 2.0);
        self.shape(b, coat, &[[u - w, v], [u, v - h], [u + w, v], [u, v + h]]);
    }

    /// A round patch, or the part of one from one share of a turn to another.
    fn round(self, b: &mut Builder, coat: u8, [u, v]: [f32; 2], radius: f32, part: [f32; 2]) {
        const SIDES: usize = 10;
        let turn = |k: usize| part[0] + (part[1] - part[0]) * k as f32 / SIDES as f32;
        let mut outline: Vec<[f32; 2]> = vec![[u, v]];
        outline.extend((0..=SIDES).map(|k| {
            let (s, c) = (turn(k) * std::f32::consts::TAU).sin_cos();
            [u + radius * c, v + radius * s]
        }));
        self.shape(b, coat, &outline);
    }

    /// A leaf or petal from `[u, v]`, as long and wide as `size`, leaning `turn` of a circle round
    /// from the right.
    fn petal(self, b: &mut Builder, coat: u8, [u, v]: [f32; 2], size: [f32; 2], turn: f32) {
        let (s, c) = (turn * std::f32::consts::TAU).sin_cos();
        let [long, wide] = size;
        let at = |a: f32, w: f32| {
            [
                u + a * long * c - w * wide * s,
                v + a * long * s + w * wide * c,
            ]
        };
        let outline = [
            at(0.0, 0.0),
            at(0.45, -0.42),
            at(0.8, -0.38),
            at(1.0, 0.0),
            at(0.8, 0.38),
            at(0.45, 0.42),
        ];
        self.shape(b, coat, &outline);
    }

    /// A flower of two rings of petals.
    fn flower(self, shapes: &mut Shapes, coat: u8, at: [f32; 2], radius: f32, first: usize) {
        for k in 0..8 {
            let turn = k as f32 / 8.0;
            let outer = shapes.of(PETALS[first % PETALS.len()]);
            self.petal(outer, coat, at, [radius, radius * 0.62], turn);
            let inner = shapes.of(PETALS[(first + 1) % PETALS.len()]);
            self.petal(
                inner,
                coat + 1,
                at,
                [radius * 0.62, radius * 0.4],
                turn + 0.0625,
            );
        }
        self.round(
            shapes.fixed(ORANGE),
            coat + 2,
            at,
            radius * 0.24,
            [0.0, 1.0],
        );
    }

    /// A row of half circles hanging from a line `length` m long.
    fn scallops(self, b: &mut Builder, coat: u8, [u, v]: [f32; 2], length: f32, count: usize) {
        let step = length / count as f32;
        for k in 0..count {
            let at = u - length / 2.0 + step * (k as f32 + 0.5);
            self.round(b, coat, [at, v], step * 0.48, [0.5, 1.0]);
        }
    }

    /// A peacock with its tail spread, `size` m high.
    fn peacock(self, shapes: &mut Shapes, coat: u8, [u, v]: [f32; 2], size: f32) {
        for (reach, count, paint) in [(1.0, 13, GREEN), (0.78, 11, TURQUOISE)] {
            for k in 0..count {
                // From one side round over the top to the other.
                let turn = 0.5 * (k as f32 + 0.5) / count as f32;
                let (s, c) = (turn * std::f32::consts::TAU).sin_cos();
                let long = size * 0.92 * reach;
                let feather = shapes.fixed(paint);
                self.petal(
                    feather,
                    coat,
                    [u, v + size * 0.08],
                    [long, size * 0.17],
                    turn,
                );
                let eye = [u + long * 0.84 * c, v + size * 0.08 + long * 0.84 * s];
                self.round(shapes.fixed(YELLOW), coat + 1, eye, size * 0.05, [0.0, 1.0]);
                self.round(
                    shapes.fixed(PURPLE),
                    coat + 2,
                    eye,
                    size * 0.026,
                    [0.0, 1.0],
                );
            }
        }
        let blue = shapes.fixed(BLUE);
        self.petal(
            blue,
            coat + 3,
            [u, v - size * 0.08],
            [size * 0.44, size * 0.26],
            0.25,
        );
        self.petal(
            blue,
            coat + 3,
            [u, v + size * 0.12],
            [size * 0.42, size * 0.1],
            0.25,
        );
        self.round(
            blue,
            coat + 4,
            [u, v + size * 0.54],
            size * 0.055,
            [0.0, 1.0],
        );
        let beak = [
            [u + size * 0.04, v + size * 0.52],
            [u + size * 0.12, v + size * 0.53],
            [u + size * 0.04, v + size * 0.56],
        ];
        self.shape(shapes.fixed(ORANGE), coat + 4, &beak);
    }
}

pub(super) fn build(shapes: &mut Shapes) {
    body(shapes);
    // Its arches stand out over the paint.
    Frame::of(Kind::Minibus, SIDE + 0.03).wheels(shapes, 0.4, YELLOW);
    for z in [-1.0, 1.0] {
        side(shapes, z);
    }
    doors(shapes);
    front(shapes);
    crest(shapes);
    back(shapes);
    roof(shapes);
    display::boards(shapes, Kind::Minibus);
}

fn body(shapes: &mut Shapes) {
    let (e, s) = (END, SIDE);
    let steel = shapes.fixed(STEEL);
    hull(
        steel,
        &[
            level(0.42, e - 0.08, e - 0.06, s - 0.03, 0.12),
            level(0.6, e, e, s, 0.12),
            level(SCREEN[0], e, e, s, 0.12),
            level(SCREEN[0] + 0.04, e - 0.02, e, s, 0.12),
            level(ROOF - 0.12, e - 0.1, e, s, 0.12),
            level(ROOF, e - 0.3, e - 0.15, s - 0.16, 0.14),
        ],
    );
    span(
        shapes.fixed(BLACK),
        [-e + 0.2, 0.26, -s + 0.2],
        [e - 0.25, 0.44, s - 0.2],
    );
}

/// One side, all but the doors: a stamped steel skirt, a row of painted panels, the windows, and a
/// frieze with bulbs under the roof.
fn side(shapes: &mut Shapes, z: f32) {
    let c = Canvas::new([0.0, 0.0, z * SIDE], Vec3::Z * z);
    let length = 2.0 * END - 0.3;
    // Diamonds stamped in the steel, and a hem of red and yellow.
    c.panel(shapes.fixed(GREY), 1, [0.0, 0.76], [length, 0.28]);
    let count = 30;
    for k in 0..count {
        let u = length * ((k as f32 + 0.5) / count as f32 - 0.5);
        let paint = if k % 2 == 0 { STEEL } else { WHITE };
        c.diamond(
            shapes.fixed(paint),
            2,
            [u, 0.76],
            [length / count as f32, 0.26],
        );
    }
    c.panel(shapes.fixed(RED), 1, [0.0, 0.57], [length, 0.08]);
    c.scallops(shapes.fixed(YELLOW), 2, [0.0, 0.61], length, 36);
    panels(shapes, c, length);
    windows(shapes, c, length);
    // The frieze.
    let v = (WINDOWS[1] + ROOF - 0.12) / 2.0 + 0.02;
    let high = ROOF - 0.12 - WINDOWS[1] - 0.06;
    c.panel(shapes.of(Paint::Livery), 1, [0.0, v], [length, high]);
    c.scallops(shapes.of(Paint::Trim), 2, [0.0, v + high / 2.0], length, 24);
    let count = 12;
    for k in 0..count {
        let u = length * ((k as f32 + 0.5) / count as f32 - 0.5);
        c.flower(shapes, 3, [u, v - 0.05], 0.1, k);
    }
    bulbs(shapes, c, [0.0, WINDOWS[1] + 0.03], length, 40);
}

/// The painted panels below the windows: flowers, with a peacock in the middle of the side.
fn panels(shapes: &mut Shapes, c: Canvas, length: f32) {
    let v = (SKIRT + WINDOWS[0]) / 2.0;
    let high = WINDOWS[0] - SKIRT - 0.06;
    const COUNT: usize = 9;
    let wide = length / COUNT as f32;
    for k in 0..COUNT {
        let u = wide * (k as f32 + 0.5) - length / 2.0;
        let paint = if k % 2 == 0 {
            Paint::Livery
        } else {
            Paint::Trim
        };
        c.panel(shapes.of(paint), 1, [u, v], [wide - 0.05, high]);
        if k % 4 == 0 {
            c.peacock(shapes, 2, [u, v - high * 0.36], high * 0.82);
        } else {
            c.flower(shapes, 2, [u, v], high * 0.4, k);
            for (du, turn) in [(-1.0, 0.125), (1.0, 0.375)] {
                let leaf = shapes.fixed(GREEN);
                let at = [u + du * wide * 0.42, v - high * 0.44];
                c.petal(leaf, 2, at, [0.2, 0.09], turn);
                let at = [u - du * wide * 0.42, v + high * 0.44];
                c.petal(leaf, 2, at, [0.2, 0.09], turn + 0.5);
            }
        }
    }
}

fn windows(shapes: &mut Shapes, c: Canvas, length: f32) {
    let v = (WINDOWS[0] + WINDOWS[1]) / 2.0;
    let high = WINDOWS[1] - WINDOWS[0];
    c.panel(shapes.fixed(GLASS), 1, [0.0, v], [length - 0.1, high]);
    const COUNT: usize = 8;
    let step = (length - 0.1) / COUNT as f32;
    for k in 0..=COUNT {
        let u = step * k as f32 - (length - 0.1) / 2.0;
        c.panel(shapes.fixed(STEEL), 2, [u, v], [0.07, high]);
        c.diamond(shapes.fixed(RED), 3, [u, v], [0.05, 0.16]);
    }
    // Two rails keep elbows in.
    for up in [0.16, 0.26] {
        c.panel(
            shapes.fixed(STEEL),
            3,
            [0.0, WINDOWS[0] + up],
            [length - 0.1, 0.02],
        );
    }
}

/// A row of small coloured bulbs.
fn bulbs(shapes: &mut Shapes, c: Canvas, [u, v]: [f32; 2], length: f32, count: usize) {
    for k in 0..count {
        let at = u + length * ((k as f32 + 0.5) / count as f32 - 0.5);
        let b = shapes.of(Paint::Lit(BULBS[k % BULBS.len()]));
        b.cuboid(c.point([at, v], 4), Vec3::splat(0.04), Quat::IDENTITY);
    }
}

/// Two open doorways on the kerb side, behind each axle.
fn doors(shapes: &mut Shapes) {
    let c = Canvas::new([0.0, 0.0, -SIDE], Vec3::NEG_Z);
    for x in [END - 2.3, -END + 0.75] {
        c.panel(shapes.fixed(STEEL), 5, [-x, 1.36], [0.84, 1.74]);
        c.panel(shapes.fixed(BLACK), 6, [-x, 1.36], [0.7, 1.62]);
        block(
            shapes.fixed(STEEL),
            [x, 0.4, -SIDE - 0.06],
            [0.7, 0.05, 0.22],
        );
        for z in [-0.3, 0.3] {
            let rail = shapes.fixed(STEEL);
            block(rail, [x + z, 1.35, -SIDE - 0.07], [0.03, 1.1, 0.03]);
        }
    }
}

/// The cab's face: bumper, grille and lamps, painted eyes and a two-piece windscreen.
fn front(shapes: &mut Shapes) {
    let c = Canvas::new([END, 0.0, 0.0], Vec3::X);
    block(
        shapes.fixed(STEEL),
        [END + 0.03, 0.5, 0.0],
        [0.12, 0.22, 2.1],
    );
    c.panel(shapes.of(Paint::Livery), 1, [0.0, 1.0], [1.9, 0.64]);
    c.panel(shapes.fixed(BLACK), 2, [0.0, 0.86], [0.9, 0.24]);
    for k in 0..5 {
        c.panel(
            shapes.fixed(STEEL),
            3,
            [0.0, 0.77 + 0.045 * k as f32],
            [0.88, 0.02],
        );
    }
    c.scallops(shapes.of(Paint::Trim), 2, [0.0, 1.31], 1.9, 9);
    c.flower(shapes, 3, [0.0, 1.13], 0.13, 0);
    for u in [-0.7, 0.7] {
        c.round(shapes.fixed(STEEL), 3, [u, 0.88], 0.17, [0.0, 1.0]);
        c.round(shapes.fixed(WHITE), 4, [u, 0.88], 0.12, [0.0, 1.0]);
        c.flower(shapes, 3, [u * 0.62, 1.13], 0.09, 1);
        let mirror = [END - 0.02, 1.86, u.signum() * (SIDE + 0.16)];
        block(shapes.fixed(STEEL), mirror, [0.06, 0.34, 0.2]);
        block(
            shapes.fixed(STEEL),
            [END - 0.06, 2.0, u.signum() * SIDE],
            [0.03, 0.03, 0.3],
        );
        block(
            shapes.fixed(ORANGE),
            [END + 0.02, 0.7, u * 1.3],
            [0.05, 0.08, 0.14],
        );
    }
    let v = (SCREEN[0] + SCREEN[1]) / 2.0;
    let screen = Canvas::new([END - 0.045, 0.0, 0.0], Vec3::X);
    screen.panel(
        shapes.fixed(GLASS),
        7,
        [0.0, v + 0.02],
        [1.88, SCREEN[1] - SCREEN[0] - 0.02],
    );
    screen.panel(
        shapes.fixed(STEEL),
        8,
        [0.0, v + 0.02],
        [0.05, SCREEN[1] - SCREEN[0]],
    );
    // A fringe hangs inside the top of the glass.
    screen.scallops(shapes.fixed(PINK), 8, [0.0, SCREEN[1]], 1.88, 14);
    chains(shapes, END + 0.06);
}

/// Little plates on chains under the bumper, that jingle.
fn chains(shapes: &mut Shapes, x: f32) {
    for k in 0..15 {
        let z = 0.14 * (k as f32 - 7.0);
        let b = shapes.fixed(BULBS[k % BULBS.len()]);
        block(b, [x, 0.32, z], [0.015, 0.12, 0.05]);
        let chain = shapes.fixed(STEEL);
        block(chain, [x, 0.39, z], [0.015, 0.06, 0.012]);
    }
}

/// How high over its shoulders the crest is this share of the way across, as a share of its most.
fn rise(across: f32) -> f32 {
    (std::f32::consts::PI * across).sin().max(0.0).powf(0.8)
}

/// The crest over the windscreen: an arched board that leans forward, with a sun on it.
fn crest(shapes: &mut Shapes) {
    let c = Canvas::new([END - 0.02, SCREEN[1] + 0.06, 0.0], Vec3::X);
    const POINTS: usize = 13;
    let arch = |grow: f32| -> Vec<[f32; 2]> {
        let mut outline = vec![[-1.05 - grow, 0.0 - grow], [1.05 + grow, 0.0 - grow]];
        outline.extend((0..POINTS).map(|k| {
            let t = k as f32 / (POINTS - 1) as f32;
            let u = (1.05 + grow) * (1.0 - 2.0 * t);
            [u, 0.46 + grow + 0.5 * rise(t)]
        }));
        outline
    };
    // Its edge and back are steel.
    let steel = shapes.fixed(STEEL);
    let outline = arch(0.03);
    c.shape(steel, 0, &outline);
    let back = Canvas::new([END - 0.1, SCREEN[1] + 0.06, 0.0], Vec3::NEG_X);
    let mirrored: Vec<[f32; 2]> = outline.iter().rev().map(|&[u, v]| [-u, v]).collect();
    back.shape(steel, 0, &mirrored);
    for (k, &p) in outline.iter().enumerate() {
        let q = outline[(k + 1) % outline.len()];
        let deep = Vec3::X * -0.08;
        let (p, q) = (c.point(p, 0), c.point(q, 0));
        steel.add(&[q, p, p + deep, q + deep], &[[0, 1, 2], [0, 2, 3]]);
    }
    c.shape(shapes.of(Paint::Trim), 1, &arch(-0.02));
    for k in 0..15 {
        let turn = 0.5 * (k as f32 + 0.5) / 15.0;
        // The white ones lie over the others.
        let (ray, coat) = if k % 2 == 0 {
            (Paint::Livery, 2)
        } else {
            (Paint::Fixed(WHITE), 3)
        };
        c.petal(shapes.of(ray), coat, [0.0, 0.42], [0.46, 0.11], turn);
    }
    for u in [-0.78, 0.78] {
        c.flower(shapes, 2, [u, 0.52], 0.17, 0);
    }
    let count = 14;
    for k in 0..count {
        let t = (k as f32 + 0.5) / count as f32;
        let at = c.point([1.02 * (1.0 - 2.0 * t), 0.45 + 0.49 * rise(t)], 4);
        let b = shapes.of(Paint::Lit(BULBS[k % BULBS.len()]));
        b.cuboid(at, Vec3::splat(0.045), Quat::IDENTITY);
    }
}

fn back(shapes: &mut Shapes) {
    let c = Canvas::new([-END, 0.0, 0.0], Vec3::NEG_X);
    c.panel(shapes.of(Paint::Livery), 1, [0.0, 1.12], [1.86, 0.9]);
    c.panel(shapes.of(Paint::Trim), 2, [0.0, 1.12], [1.5, 0.8]);
    c.peacock(shapes, 3, [0.0, 0.8], 0.68);
    c.panel(shapes.fixed(GLASS), 1, [0.0, 1.9], [1.6, 0.5]);
    c.scallops(shapes.fixed(YELLOW), 2, [0.0, 2.15], 1.6, 11);
    bulbs(shapes, c, [0.0, 1.6], 1.84, 14);
    for u in [-0.84, 0.84] {
        c.panel(shapes.fixed(TAIL), 3, [u, 0.86], [0.14, 0.26]);
        c.panel(shapes.fixed(ORANGE), 3, [u, 1.06], [0.14, 0.1]);
        c.flower(shapes, 3, [u, 1.34], 0.09, 2);
    }
    // The ladder to the roof.
    for z in [0.62, 0.94] {
        block(
            shapes.fixed(STEEL),
            [-END - 0.07, 1.75, z],
            [0.03, 2.1, 0.03],
        );
    }
    for k in 0..6 {
        let rung = [-END - 0.07, 0.85 + 0.35 * k as f32, 0.78];
        block(shapes.fixed(STEEL), rung, [0.03, 0.03, 0.32]);
    }
    block(
        shapes.fixed(STEEL),
        [-END - 0.03, 0.5, 0.0],
        [0.1, 0.16, 2.1],
    );
    chains(shapes, -END - 0.05);
}

/// A rail round the roof, and the crown of thin sticks with a bright tip each.
fn roof(shapes: &mut Shapes) {
    let (e, s) = (END - 0.35, SIDE - 0.14);
    for z in [-s, s] {
        block(
            shapes.fixed(STEEL),
            [-0.1, ROOF + 0.2, z],
            [2.0 * e, 0.035, 0.035],
        );
        for k in 0..9 {
            let x = -e - 0.1 + 2.0 * e * k as f32 / 8.0;
            block(shapes.fixed(STEEL), [x, ROOF + 0.09, z], [0.03, 0.2, 0.03]);
        }
    }
    const STICKS: usize = 17;
    for k in 0..STICKS {
        let t = k as f32 / (STICKS - 1) as f32 * 2.0 - 1.0;
        // A fan across the front of the roof, behind the crest.
        let foot = Vec3::new(END - 0.5, ROOF - 0.02, t * 0.5);
        let tip = Vec3::new(END - 0.72, HEIGHT_M - 0.03 - 0.34 * t * t, t * 1.0);
        taper(shapes.fixed(STEEL), foot, tip, 0.012, 0.006);
        let bead = shapes.fixed(BULBS[k % BULBS.len()]);
        bead.cuboid(tip, Vec3::splat(0.06), Quat::from_rotation_x(0.78));
    }
}
