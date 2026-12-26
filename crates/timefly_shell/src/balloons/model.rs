//! Balloon models: +Y up, the origin on the balloon's axis at its widest.
use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};
use timefly_core::aviation::balloons::BalloonClass;
use timefly_landmarks::geometry::{Builder, coloured_mesh, taper};

const WICKER: [u8; 3] = [150, 104, 58];
const LEATHER: [u8; 3] = [74, 48, 32];
const STEEL: [u8; 3] = [150, 154, 158];
const CABLE: [u8; 3] = [58, 58, 60];
const HEMP: [u8; 3] = [112, 92, 62];
const CANVAS: [u8; 3] = [176, 164, 134];

/// Gores (the envelope's upright strips) round it, and the rows of cloth down it.
const GORES: usize = 24;
const ROWS: usize = 18;
/// The rows from the crown to the widest ring; the rest narrow to the mouth.
const CROWN_ROWS: usize = 7;
/// A gas balloon's rows down its ball; the rest are its neck, the open tube below.
const BALL_ROWS: usize = 15;
/// How far (rad) round from the crown the ball goes before the neck.
const BALL_TURN: f32 = 2.85;
/// How far (m) a gas balloon's trail rope hangs below its basket.
const TRAIL_M: f32 = 30.;

/// A size of balloon, in metres.
#[derive(Clone, Copy)]
pub(super) struct Shape {
    /// Whether it is a ball of gas in a net, not a hot-air balloon.
    gas: bool,
    pub(super) radius: f32,
    /// From the widest ring up to the crown, and down to the mouth.
    crown: f32,
    mouth: f32,
    mouth_radius: f32,
    /// The basket's length, height and width.
    basket: Vec3,
}

impl Shape {
    pub(super) fn of(class: BalloonClass) -> Shape {
        let radius = class.radius_m() as f32;
        let gas = class.is_gas();
        Shape {
            gas,
            radius,
            crown: if gas { radius } else { 0.86 * radius },
            mouth: if gas { 1.22 * radius } else { 1.38 * radius },
            mouth_radius: if gas { 0.05 } else { 0.19 } * radius,
            basket: match class {
                BalloonClass::Coal => Vec3::new(1.3, 1.0, 1.1),
                BalloonClass::Race => Vec3::new(1.6, 1.1, 1.3),
                BalloonClass::Sport => Vec3::new(1.35, 1.1, 1.15),
                BalloonClass::Ride => Vec3::new(4.2, 1.2, 1.7),
            },
        }
    }

    /// How far the burner, or the hoop, hangs below the mouth.
    fn hang(&self) -> f32 {
        self.radius * if self.gas { 0.3 } else { 0.12 }
    }

    /// The height of the burner, or of the hoop that a gas balloon's net and basket hang from.
    pub(super) fn burner_y(&self) -> f32 {
        -self.mouth - self.hang()
    }

    /// The basket's floor.
    pub(super) fn floor_y(&self) -> f32 {
        self.burner_y() - 1.1 - self.basket.y
    }

    /// The balloon's height from basket to crown.
    pub(super) fn height(&self) -> f32 {
        self.crown - self.floor_y()
    }

    /// The envelope's radius and height at `row` rows down from the crown.
    fn ring(&self, row: usize) -> Vec2 {
        if self.gas {
            let (s, c) = (BALL_TURN * row.min(BALL_ROWS) as f32 / BALL_ROWS as f32).sin_cos();
            let ball = Vec2::new(s, c) * self.radius;
            let u = row.saturating_sub(BALL_ROWS) as f32 / (ROWS - BALL_ROWS) as f32;
            return ball.lerp(Vec2::new(self.mouth_radius, -self.mouth), u);
        }
        if row <= CROWN_ROWS {
            let (s, c) = (FRAC_PI_2 * row as f32 / CROWN_ROWS as f32).sin_cos();
            return Vec2::new(self.radius * s, self.crown * c);
        }
        let u = (row - CROWN_ROWS) as f32 / (ROWS - CROWN_ROWS) as f32;
        let narrow = (self.radius - self.mouth_radius) * u.powf(1.75);
        Vec2::new(self.radius - narrow, -self.mouth * u)
    }
}

/// How an envelope's cloth is laid out in its colours.
#[derive(Clone, Copy, Debug)]
pub(super) enum Pattern {
    /// Upright stripes, two gores wide.
    Stripes,
    /// Stripes winding down round it.
    Spiral,
    /// A plain envelope with a chequered belt.
    Belt,
    /// Zigzag bands.
    Zigzag,
    /// Level bands.
    Bands,
    /// A star about the crown over a plain envelope.
    Star,
}

const RED: [u8; 3] = [200, 34, 38];
const ORANGE: [u8; 3] = [236, 122, 28];
const YELLOW: [u8; 3] = [246, 204, 46];
const GREEN: [u8; 3] = [32, 134, 74];
const SKY: [u8; 3] = [60, 156, 214];
const NAVY: [u8; 3] = [28, 52, 120];
const PURPLE: [u8; 3] = [112, 56, 146];
const WHITE: [u8; 3] = [240, 238, 230];
const BLACK: [u8; 3] = [34, 34, 38];
const MAROON: [u8; 3] = [122, 26, 40];

/// A pattern and its colours, the first the ground's.
pub(super) type Look = (Pattern, &'static [[u8; 3]]);

/// The hot-air envelopes about.
const LOOKS: [Look; 14] = [
    (Pattern::Stripes, &[RED, YELLOW]),
    (Pattern::Spiral, &[NAVY, SKY, WHITE]),
    (Pattern::Zigzag, &[RED, ORANGE, YELLOW, WHITE]),
    (Pattern::Belt, &[YELLOW, NAVY, RED]),
    (
        Pattern::Bands,
        &[PURPLE, NAVY, SKY, GREEN, YELLOW, ORANGE, RED],
    ),
    (Pattern::Star, &[SKY, YELLOW]),
    (Pattern::Stripes, &[NAVY, WHITE, RED, WHITE]),
    (Pattern::Spiral, &[RED, ORANGE, YELLOW, GREEN, SKY, PURPLE]),
    (Pattern::Belt, &[MAROON, YELLOW, WHITE]),
    (Pattern::Zigzag, &[NAVY, PURPLE, SKY, WHITE]),
    (Pattern::Star, &[ORANGE, RED]),
    (Pattern::Stripes, &[GREEN, YELLOW, GREEN, WHITE]),
    (Pattern::Zigzag, &[BLACK, RED, YELLOW]),
    (Pattern::Belt, &[WHITE, RED, SKY]),
];

/// Varnished silk and cotton, and the paint of the showmen's balloons.
const VARNISH: [u8; 3] = [198, 158, 88];
const OCHRE: [u8; 3] = [168, 118, 58];
const LINEN: [u8; 3] = [222, 206, 168];
const CRIMSON: [u8; 3] = [158, 40, 42];
const COAL_LOOKS: [Look; 6] = [
    (Pattern::Stripes, &[VARNISH]),
    (Pattern::Stripes, &[LINEN, CRIMSON]),
    (Pattern::Stripes, &[OCHRE, VARNISH]),
    (Pattern::Stripes, &[LINEN]),
    (Pattern::Stripes, &[VARNISH, NAVY, LINEN, NAVY]),
    (Pattern::Belt, &[OCHRE, LINEN]),
];
/// Rubbered cotton, plain or under aluminium paint.
const ALUMINIUM: [u8; 3] = [186, 190, 192];
const RUBBER: [u8; 3] = [214, 176, 74];
const RACE_LOOKS: [Look; 5] = [
    (Pattern::Stripes, &[RUBBER]),
    (Pattern::Stripes, &[ALUMINIUM]),
    (Pattern::Stripes, &[LINEN]),
    (Pattern::Belt, &[RUBBER, ALUMINIUM]),
    (Pattern::Stripes, &[ALUMINIUM, RUBBER]),
];

/// The looks a class of balloon comes in.
pub(super) fn looks(class: BalloonClass) -> &'static [Look] {
    match class {
        BalloonClass::Coal => &COAL_LOOKS,
        BalloonClass::Race => &RACE_LOOKS,
        BalloonClass::Sport | BalloonClass::Ride => &LOOKS,
    }
}

impl Pattern {
    /// Which of `n` colours the cloth at `row` and `gore` takes.
    fn colour(self, row: usize, gore: usize, n: usize) -> usize {
        // 0 to 3 and back down over six gores.
        let peak = (gore % 6).min(6 - gore % 6);
        match self {
            Pattern::Stripes => gore / 2 % n,
            Pattern::Spiral => (gore + row) / 2 % n,
            Pattern::Belt if (6..10).contains(&row) => 1 + (gore / 2 + row / 2) % (n - 1),
            Pattern::Zigzag => (row + peak) / 3 % n,
            Pattern::Bands => (row / 2).min(n - 1),
            Pattern::Star if row < 4 + peak => 1,
            Pattern::Belt | Pattern::Star => 0,
        }
    }
}

/// The envelope's cloth, open at the mouth. Each gore bulges between its seams.
fn envelope(shape: &Shape, (pattern, colours): Look) -> Mesh {
    // Gas under its net keeps the cloth taut.
    let (seam_in, seam_lean) = if shape.gas {
        (0.995, 0.06)
    } else {
        (0.975, 0.22)
    };
    let linear: Vec<[f32; 4]> = colours
        .iter()
        .map(|&[r, g, b]| Color::srgb_u8(r, g, b).to_linear().to_f32_array())
        .collect();
    let slope = |row: usize| {
        let (a, b) = (
            shape.ring(row.saturating_sub(1)),
            shape.ring((row + 1).min(ROWS)),
        );
        // The outline's outward normal: across it, away from the axis.
        Vec2::new(a.y - b.y, b.x - a.x).normalize()
    };
    let (mut positions, mut normals, mut cloth) = (vec![], vec![], vec![]);
    // Two strips a gore: from a seam to its middle, and on to the next seam.
    for side in 0..2 * GORES {
        let gore = side / 2;
        for row in 0..ROWS {
            let corner = |(down, on): (usize, usize)| {
                let ring = shape.ring(row + down);
                let seam = (side + on).is_multiple_of(2);
                let angle = TAU * (side + on) as f32 / (2 * GORES) as f32;
                let (s, c) = angle.sin_cos();
                let r = ring.x * if seam { seam_in } else { 1. };
                // The bulge turns the cloth at a seam towards its own gore's middle.
                let lean = match (seam, side % 2) {
                    (false, _) => 0.,
                    (true, 0) => -seam_lean,
                    (true, _) => seam_lean,
                };
                let (ls, lc) = (angle + lean).sin_cos();
                let n = slope(row + down);
                (
                    Vec3::new(r * c, ring.y, r * s),
                    Vec3::new(n.x * lc, n.y, n.x * ls).normalize(),
                )
            };
            let colour = linear[pattern.colour(row, gore, colours.len())];
            for at in [(0, 0), (0, 1), (1, 1), (0, 0), (1, 1), (1, 0)] {
                let (p, n) = corner(at);
                positions.push(p.to_array());
                normals.push(n.to_array());
                cloth.push(colour);
            }
        }
    }
    let uv = vec![[0.0f32; 2]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, cloth)
}

/// The basket's wicker and its leather trim.
fn basket(shape: &Shape) -> [Builder; 2] {
    let [mut wicker, mut leather] = std::array::from_fn(|_| Builder::default());
    let Vec3 { x: l, y: h, z: w } = shape.basket;
    let (floor, rim) = (shape.floor_y(), shape.floor_y() + h);
    let flat = Quat::IDENTITY;
    wicker.cuboid(Vec3::new(0., floor + 0.05, 0.), Vec3::new(l, 0.1, w), flat);
    for side in [-1., 1.] {
        let wall = Vec3::new(0., floor + h / 2., side * (w / 2. - 0.04));
        wicker.cuboid(wall, Vec3::new(l, h, 0.08), flat);
        leather.cuboid(wall.with_y(rim), Vec3::new(l + 0.06, 0.09, 0.15), flat);
        let end = Vec3::new(side * (l / 2. - 0.04), floor + h / 2., 0.);
        wicker.cuboid(end, Vec3::new(0.08, h, w), flat);
        leather.cuboid(end.with_y(rim), Vec3::new(0.15, 0.09, w + 0.06), flat);
        leather.cuboid(
            Vec3::new(0., floor + 0.06, side * w / 2.),
            Vec3::new(l + 0.04, 0.12, 0.06),
            flat,
        );
    }
    [wicker, leather]
}

/// A hot-air balloon's basket, its burner on uprights and the cables from the mouth.
fn burner_rig(shape: &Shape) -> Mesh {
    let [wicker, mut leather] = basket(shape);
    let [mut steel, mut cable] = std::array::from_fn(|_| Builder::default());
    let Vec3 { x: l, y: h, z: w } = shape.basket;
    let (rim, burner) = (shape.floor_y() + h, shape.burner_y());
    let frame = Vec2::new(0.5, 0.4);
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let top = Vec3::new(x * frame.x, burner, z * frame.y);
        let foot = Vec3::new(x * (l / 2. - 0.06), rim, z * (w / 2. - 0.06));
        leather.prism(foot, top, 0.035);
        steel.prism(top, Vec3::new(-z * frame.x, burner, x * frame.y), 0.03);
        for turn in [-0.3, 0.3] {
            let angle = z.atan2(x) + turn;
            let mouth = Vec3::new(angle.cos(), 0., angle.sin()) * shape.mouth_radius;
            cable.prism(top, mouth.with_y(-shape.mouth), 0.015);
        }
    }
    for side in [-1., 1.] {
        let can = Vec3::new(side * 0.2, burner - 0.22, 0.);
        steel.prism(can, can + Vec3::Y * 0.42, 0.13);
    }
    coloured_mesh([
        (wicker, WICKER),
        (leather, LEATHER),
        (steel, STEEL),
        (cable, CABLE),
    ])
}

/// How many meshes of the net go round the ball, and how many rows of them down to where its
/// ropes leave it for the hoop.
const NET_ROUND: usize = 16;
const NET_ROWS: usize = 7;
const NET_TURN: f32 = 1.9;

/// A gas balloon's net from the valve down to the hoop, and the basket hung from that with its
/// sandbags and its trail rope.
fn net_rig(shape: &Shape) -> Mesh {
    let [wicker, leather] = basket(shape);
    let [mut hemp, mut canvas, mut wood] = std::array::from_fn(|_| Builder::default());
    let round = |k: f32, n: usize| Vec2::from_angle(TAU * k / n as f32);
    // Half a mesh on at every other row.
    let knot = |row: usize, k: usize| {
        let on = round(k as f32 + 0.5 * (row % 2) as f32, NET_ROUND);
        let (s, c) = (NET_TURN * (row + 1) as f32 / (NET_ROWS + 1) as f32).sin_cos();
        // Far enough out that the straight ropes between knots stay outside the cloth.
        Vec3::new(on.x * s, c, on.y * s) * shape.radius * 1.015
    };
    let valve = Vec3::Y * shape.radius;
    wood.prism(valve, valve + Vec3::Y * 0.12, 0.45);
    let hoop = |on: Vec2| Vec3::new(on.x * 0.5, shape.burner_y(), on.y * 0.5);
    // A flat ribbon lying along the cloth: there are too many to draw round.
    let mut rope = |a: Vec3, b: Vec3| {
        let across = (a + b).cross(a - b).normalize() * 0.025;
        hemp.add(
            &[a - across, a + across, b + across, b - across],
            &[[0, 1, 2], [0, 2, 3]],
        );
    };
    for k in 0..NET_ROUND {
        rope(valve, knot(0, k));
        for row in 1..NET_ROWS {
            // The two knots above it.
            let left = k + row % 2;
            rope(knot(row, k), knot(row - 1, left % NET_ROUND));
            rope(
                knot(row, k),
                knot(row - 1, (left + NET_ROUND - 1) % NET_ROUND),
            );
        }
    }
    for k in 0..NET_ROUND {
        let last = knot(NET_ROWS - 1, k);
        hemp.prism(last, hoop(round(k as f32, NET_ROUND)), 0.02);
    }
    let Vec3 { x: l, y: h, z: w } = shape.basket;
    let (floor, rim) = (shape.floor_y(), shape.floor_y() + h);
    for k in 0..8 {
        let on = round(k as f32 + 0.5, 8);
        wood.prism(hoop(on), hoop(round(k as f32 + 1.5, 8)), 0.05);
        // Out to the basket's edge.
        let out = on / (on.x / (l / 2.)).abs().max((on.y / (w / 2.)).abs());
        hemp.prism(hoop(on), Vec3::new(out.x, rim, out.y), 0.025);
        let bag = Vec3::new(out.x, 0., out.y) * 1.12;
        canvas.prism(bag.with_y(rim - 0.55), bag.with_y(rim - 0.1), 0.12);
    }
    let foot = Vec3::new(l / 2. + 0.05, floor, 0.);
    hemp.prism(foot.with_y(rim), foot.with_y(floor - TRAIL_M), 0.03);
    coloured_mesh([
        (wicker, WICKER),
        (leather, LEATHER),
        (hemp, HEMP),
        (canvas, CANVAS),
        (wood, OCHRE),
    ])
}

/// A whole balloon in the look `look`.
pub(super) fn balloon(class: BalloonClass, look: usize) -> Mesh {
    let shape = Shape::of(class);
    let mut mesh = envelope(&shape, looks(class)[look]);
    let rig = if shape.gas {
        net_rig(&shape)
    } else {
        burner_rig(&shape)
    };
    mesh.merge(&rig).expect("the parts share attributes");
    mesh
}

/// The burner's flame, from the burner up into the mouth.
pub(super) fn flame(class: BalloonClass) -> Mesh {
    let shape = Shape::of(class);
    let foot = Vec3::Y * (shape.burner_y() + 0.15);
    let tall = 0.36 * shape.radius;
    let (mut hot, mut core) = (Builder::default(), Builder::default());
    for side in [-1., 1.] {
        let foot = foot + Vec3::X * side * 0.2;
        taper(&mut hot, foot, foot + Vec3::Y * tall * 0.35, 0.12, 0.3);
        taper(
            &mut hot,
            foot + Vec3::Y * tall * 0.35,
            foot + Vec3::Y * tall,
            0.3,
            0.03,
        );
        taper(&mut core, foot, foot + Vec3::Y * tall * 0.4, 0.14, 0.05);
    }
    coloured_mesh([(hot, [255, 168, 60]), (core, [120, 170, 255])])
}

/// What the fly hits: boxes turned about the envelope, and the basket's (middle, half size).
pub(super) fn solids(class: BalloonClass) -> (Vec<Vec3>, (Vec3, Vec3)) {
    let shape = Shape::of(class);
    let r = shape.radius;
    let body = [
        (0.92, 0.3, 0.3),
        (0.3, 0.3, 0.92),
        (0.66, 0.4, 0.66),
        (0.4, 0.7, 0.4),
        (0.8, 0.2, 0.5),
        (0.5, 0.2, 0.8),
    ]
    .map(|(x, y, z)| Vec3::new(x, y, z) * r);
    let basket = Vec3::Y * (shape.floor_y() + shape.basket.y / 2.);
    (body.to_vec(), (basket, shape.basket / 2.))
}
