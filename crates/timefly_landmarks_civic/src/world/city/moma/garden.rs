//! The sculpture garden behind the museum: gravel and wooden screens in 1939, and since 1953 Philip
//! Johnson's courts of grey marble with two canals, birches, and a high wall on 54th Street.
use super::*;

const SLABS: Colour = [168, 170, 168];
const JOINTS: Colour = [140, 142, 142];
const BRICKS: Colour = [128, 126, 124];
const GRAVEL: Colour = [170, 160, 138];
const CEDAR: Colour = [142, 104, 72];
const IVY: Colour = [108, 138, 82];
const BARK: Colour = [198, 194, 184];
const LEAVES: Colour = [152, 176, 98];
const INNER_LEAVES: Colour = [116, 146, 78];
const BRONZE: Colour = [134, 112, 80];
const LEAD: Colour = [104, 108, 110];
const IRON: Colour = [66, 104, 82];
const AMBER: Colour = [206, 122, 52];

const WEST: f32 = 31.6;
const EAST: f32 = 85.5;
const TOP: f32 = STREET + 0.05;
/// The canals, `[x0, x1, z0, z1]`.
const CANALS: [[f32; 4]; 2] = [[40., 58., -18., -15.4], [54.6, 71., -23.8, -21.2]];
/// The terrace of 1964 at the garden's east end, over rooms, and its height.
const TERRACE: f32 = 73.;
const DECK: f32 = 5.5;

pub(super) fn draw(s: &mut Site, age: Age) {
    let south = if age == Age::Pelli { -11.7 } else { -4.5 };
    if age == Age::Goodwin {
        s.block(GRAVEL, rect([WEST, EAST, NORTH, south]), 0., TOP);
        screens(s);
        return;
    }
    s.block(SLABS, rect([WEST, EAST, NORTH, -11.7]), 0., TOP);
    if south > -11. {
        s.block(SLABS, rect([WEST, 71., -11.7, south]), 0., TOP);
    }
    s.block(SLABS, rect([71., EAST, -11.7, -4.5]), 0., TOP);
    wall_on_54th(s);
    let terrace = age < Age::Now;
    if terrace {
        east_terrace(s);
    }
    let east = if terrace { TERRACE - 7.6 } else { EAST - 1. };
    let corners = [[34.6, -28.4], [east - 4., south - 4.6], [35.4, south - 5.]];
    grove(s, &corners, 10.);
    if !s.near() {
        return;
    }
    joints(s, south);
    canals(s);
    planting(s, east);
    metro_gate(s, v(60., TOP, -27.7));
    cloaked(s, v(62., TOP, -14.6));
    bather(s);
    plinth(s, [37., -24.4], 1.1, 0.7);
    statue(s, BRONZE, v(37., TOP + 0.7, -24.4), 0.6, 2.);
    tables(s);
}

/// McAndrew and Barr's garden, laid out in two weeks: bent screens of wood on gravel.
fn screens(s: &mut Site) {
    s.block(CEDAR, rect([WEST, EAST, NORTH, NORTH + 0.2]), 0., 3.4);
    let spots = [
        [38., -24.],
        [54., -25.],
        [69., -26.],
        [80., -22.],
        [40., -9.],
        [70., -8.],
        [82., -9.],
    ];
    grove(s, &spots, 9.);
    if !s.near() {
        return;
    }
    let n = s.steps(10, 5, 0);
    for (c, r, from) in [
        (v2(46., -12.), 5., 0.4),
        (v2(62., -20.), 6., 2.6),
        (v2(76., -11.), 5., 1.),
    ] {
        for k in 0..n {
            let at = |k: usize| c + Vec2::from_angle(from + 1.9 * k as f32 / n as f32) * r;
            s.walling(CEDAR, [at(k), at(k + 1)], 0.12, [TOP, 3.2]);
        }
    }
    for (k, at) in [[46., -11.], [61., -19.4], [75., -10.4]]
        .into_iter()
        .enumerate()
    {
        plinth(s, at, 0.9, 0.8);
        let colour = [BRONZE, LEAD, BRONZE][k];
        statue(
            s,
            colour,
            v(at[0], TOP + 0.8, at[1]),
            0.8 + 1.7 * k as f32,
            1.9,
        );
    }
    bench(s, [54., -8.4], TOP, [3., 0.6]);
}

/// The wall of grey brick, with gates of wooden slats in it.
fn wall_on_54th(s: &mut Site) {
    const HIGH: f32 = 6.1;
    let z = [NORTH, NORTH + 0.5];
    let gate = [57., 63.];
    for [a, b] in [[WEST + 0.1, gate[0]], [gate[1], EAST]] {
        s.block(BRICKS, rect([a, b, z[0], z[1]]), 0., HIGH);
    }
    s.block(
        CEDAR,
        rect([gate[0], gate[1], z[0] + 0.15, z[1] - 0.15]),
        0.,
        HIGH - 0.6,
    );
    if !s.near() {
        return;
    }
    let slats = s.steps(16, 6, 1);
    for out in [-1., 1.] {
        let face_z = if out < 0. { z[0] + 0.15 } else { z[1] - 0.15 };
        let side = Wall::new([60., face_z], [0., out], s.lod);
        let b = s.m.part([118, 84, 56]);
        for k in 0..slats {
            let y = 0.9 + 4.6 * k as f32 / slats as f32;
            side.rib(b, [-3., 3.], [y, y + 0.08], 0.06);
        }
    }
}

/// The terrace over the wing of 1964, and the broad steps up to it.
fn east_terrace(s: &mut Site) {
    s.block(
        BRICKS,
        rect([TERRACE, EAST, NORTH + 0.5, -4.5]),
        0.,
        DECK - 0.3,
    );
    s.block(
        SLABS,
        rect([TERRACE - 0.2, EAST, NORTH + 0.5, -4.5]),
        DECK - 0.3,
        DECK,
    );
    let (foot, head) = (v(TERRACE - 7.4, TOP, -25.), v(TERRACE - 0.2, DECK, -25.));
    if s.near() {
        flight(s, SLABS, foot, head, 7.);
        for z in [-20.8, -4.8] {
            let a = v(TERRACE, DECK + 1., z);
            s.beam(STEELWORK, a, v(EAST, DECK + 1., z), 0.04);
        }
        s.beam(
            STEELWORK,
            v(TERRACE, DECK + 1., -21.3),
            v(TERRACE, DECK + 1., -4.8),
            0.04,
        );
        trees(s, &[[79., -10.], [82., -26.]], 9.8);
    }
}

/// The lines between the slabs.
fn joints(s: &mut Site, south: f32) {
    if !s.full() {
        return;
    }
    let y = TOP + 0.004;
    let part = s.m.part(JOINTS);
    let mut line = |a: Vec2, b: Vec2| {
        let quad = [point(a, y), v(b.x, y, a.y), point(b, y), v(a.x, y, b.y)];
        face(part, &quad, Vec3::Y);
    };
    let (z0, z1) = (NORTH + 0.5, south - 0.1);
    for k in 1..23 {
        let x = WEST + 2.34 * k as f32;
        line(v2(x - 0.02, z0), v2(x + 0.02, z1.min(-11.8)));
    }
    let rows = ((z1 - z0) / 1.17) as usize;
    for k in 1..rows {
        let z = z0 + 1.17 * k as f32;
        line(v2(WEST, z - 0.02), v2(71., z + 0.02));
    }
}

/// The two canals with their stone rims, and slabs to cross them on.
fn canals(s: &mut Site) {
    for [x0, x1, z0, z1] in CANALS {
        s.with_finish(Finish::Pond, |s| {
            let y = TOP + 0.03;
            let quad = [v(x0, y, z0), v(x1, y, z0), v(x1, y, z1), v(x0, y, z1)];
            face(s.m.part([58, 74, 74]), &quad, Vec3::Y);
        });
        let g = 0.25;
        for [a, b, c, d] in [
            [x0 - g, x1 + g, z0 - g, z0],
            [x0 - g, x1 + g, z1, z1 + g],
            [x0 - g, x0, z0, z1],
            [x1, x1 + g, z0, z1],
        ] {
            deco_box(&mut s.m, SLABS, v(a, TOP, c), v(b, TOP + 0.12, d));
        }
        let mid = x0 + (x1 - x0) * 0.36;
        solid_box(
            &mut s.m,
            SLABS,
            v(mid - 1.2, TOP, z0 - 0.5),
            v(mid + 1.2, TOP + 0.26, z1 + 0.5),
        );
    }
}

/// [`trees`], which from afar are plain blocks as high.
fn grove(s: &mut Site, spots: &[[f32; 2]], h: f32) {
    trees(s, spots, h);
    if s.near() {
        return;
    }
    for (k, &[x, z]) in spots.iter().enumerate() {
        let h = h * (0.85 + 0.1 * (k * 7 % 4) as f32);
        let at = [x, z, 0.4 * h, 0.4 * h];
        s.taper(LEAVES, at, 0.3 * h, h, [0.1 * h, 0.1 * h]);
    }
}

/// Beds of ivy with birches in them, and darker trees toward the wall.
fn planting(s: &mut Site, east: f32) {
    let beds = [
        [40.6, 50., -21.6, -19.],
        [59.6, 66., -19., -16.4],
        [49.6, 55.4, -29.6, -26.],
        [33.4, 37., -20., -14.],
        [64.4, east.min(80.), -29.6, -28.],
    ];
    let mut k = 0;
    for [x0, x1, z0, z1] in beds {
        if x1 - x0 < 1. {
            continue;
        }
        solid_box(&mut s.m, IVY, v(x0, TOP, z0), v(x1, TOP + 0.34, z1));
        let n = ((x1 - x0) / 2.6).ceil() as usize;
        for j in 0..n {
            let x = x0 + (x1 - x0) * (j as f32 + 0.5) / n as f32;
            let z = z0 + (z1 - z0) * (0.3 + 0.4 * (k % 2) as f32);
            birch(s, [x, z], k as f32);
            k += 1;
        }
    }
}

/// A birch: a thin white stem or two and a loose light crown.
fn birch(s: &mut Site, [x, z]: [f32; 2], k: f32) {
    let h = 8.6 + 1.9 * (k * 1.7).sin();
    let lean = 0.5 * (k * 2.3).cos();
    let foot = v(x, TOP + 0.2, z);
    let head = v(x + lean, TOP + 0.72 * h, z + 0.3 * (k * 3.1).sin());
    s.rod(BARK, foot, head, 0.09);
    if s.full() {
        s.rod(
            BARK,
            foot,
            foot.lerp(head, 0.8) + v(-1.1 * lean, 0., 0.7),
            0.06,
        );
    }
    let crown = [
        (0.05, 0.3),
        (0.13, 0.46),
        (0.17, 0.64),
        (0.12, 0.84),
        (0.02, 1.),
    ];
    // Close by, the crown is loose clumps that show the sky between them.
    let (clumps, wide, tall, out) = if s.full() {
        (5, 0.62, 0.62, 0.075 * h)
    } else {
        (1, 1., 1., 0.)
    };
    for j in 0..clumps {
        let leaves = if j % 2 == 0 { LEAVES } else { INNER_LEAVES };
        let j = j as f32;
        let (sin, cos) = (2.4 * j + k).sin_cos();
        let foot = 0.3 + 0.02 * j;
        s.roundel(
            leaves,
            [head.x + out * cos, head.z + out * sin],
            &crown.map(|(r, y)| (wide * r * h, TOP + (foot + (y - 0.3) * tall) * h)),
        );
    }
}

/// A block of marble for a figure.
fn plinth(s: &mut Site, [x, z]: [f32; 2], wide: f32, high: f32) {
    let half = v(wide / 2., 0., wide / 2.);
    let at = v(x, TOP, z);
    solid_box(&mut s.m, MARBLE, at - half, at + half + Vec3::Y * high);
}

/// The gate of a Paris Métro station of 1900, green iron grown like stalks, with two amber lamps
/// that could be eyes.
fn metro_gate(s: &mut Site, at: Vec3) {
    let st = Stand::new(at, 0., 1.);
    let n = s.steps(8, 5, 0);
    for side in [-1., 1.] {
        let x = 2.1 * side;
        let iron = s.m.part(IRON);
        // The stalk comes up out of a foot like a root, and bends over at the top.
        let stalk = [
            v(x, 0., 0.),
            v(x - 0.1 * side, 1.3, 0.),
            v(x + 0.08 * side, 2.8, 0.),
            v(x - 0.1 * side, 4., 0.1),
            v(x - 0.75 * side, 4.55, 0.35),
        ];
        limb(iron, &st, &stalk, &[0.26, 0.13, 0.12, 0.1, 0.06], n);
        let leaf = [
            v(x, 2.7, 0.),
            v(x + 0.35 * side, 3.4, 0.),
            v(x + 0.2 * side, 3.9, 0.),
        ];
        limb(iron, &st, &leaf, &[0.1, 0.12, 0.02], n);
        for (k, y) in [0.35, 1.15].into_iter().enumerate() {
            let rail = [v(x, y, 0.), v(x, y + 0.12, -1.1), v(x, y, -2.4)];
            limb(iron, &st, &rail, &[0.05, 0.05, 0.05], 4);
            let shield = v(x, 0.75, -0.7 - 1.1 * k as f32);
            let pts = [
                (0., -0.4),
                (0.38, -0.1),
                (0.3, 0.36),
                (-0.3, 0.36),
                (-0.38, -0.1),
            ]
            .map(|(z, y)| st.put(shield + v(0.02 * side, y, z)));
            face(iron, &pts, v(side, 0., 0.));
            face(
                iron,
                &pts.map(|p| p - v(0.05 * side, 0., 0.)),
                v(-side, 0., 0.),
            );
        }
        let lamp = v(x - 0.95 * side, 4.42, 0.45);
        let bud = [
            (lamp + v(0.16 * side, 0.14, -0.08), 0.05, 0.05),
            (lamp + v(0.05 * side, 0.04, 0.), 0.2, 0.2),
            (lamp - v(0.14 * side, 0.12, -0.1), 0.17, 0.17),
            (lamp - v(0.26 * side, 0.24, -0.16), 0.03, 0.03),
        ];
        tube(s.m.part(AMBER), &st, &bud, n);
        s.m.collide(at + v(x, 2.2, 0.), v(0.5, 4.4, 0.5));
        s.m.collide(at + v(x, 0.7, -1.3), v(0.3, 1.4, 2.4));
    }
    // The sign between them.
    let y = [3.05, 3.75];
    deco_box(
        &mut s.m,
        IRON,
        at + v(-2., y[0], -0.06),
        at + v(2., y[1], 0.06),
    );
    for (out, z) in [(1., 0.06), (-1., -0.06)] {
        let side = Wall::new([at.x, at.z + z], [0., out], s.lod);
        side.rib(
            s.m.part([214, 196, 120]),
            [-1.85, 1.85],
            [at.y + y[0] + 0.1, at.y + y[1] - 0.1],
            0.02,
        );
        for u in bays(2.7, 12) {
            side.rib(
                s.m.part(IRON),
                [u - 0.07, u + 0.07],
                [at.y + y[0] + 0.2, at.y + y[1] - 0.2],
                0.035,
            );
        }
    }
    s.m.collide(at + v(0., 3.4, 0.), v(4., 0.7, 0.3));
}

/// A great writer in a dressing gown, after Rodin, who is a dragonfly with its wings folded round
/// it.
fn cloaked(s: &mut Site, at: Vec3) {
    plinth(s, [at.x, at.z], 1.6, 0.9);
    let st = Stand::new(at + Vec3::Y * 0.9, PI * 0.75, 1.);
    let n = s.steps(14, 8, 0);
    let b = s.m.part(BRONZE);
    // Leaning back, wide at the shoulders.
    let gown = [
        (v(0.2, 0., 0.), 0.66, 0.58),
        (v(0.12, 0.7, 0.), 0.56, 0.5),
        (v(0., 1.5, 0.), 0.62, 0.52),
        (v(-0.14, 2.15, 0.), 0.64, 0.46),
        (v(-0.24, 2.5, 0.), 0.3, 0.26),
    ];
    tube(b, &st, &gown, n);
    let head = [
        (v(-0.28, 2.42, 0.), 0.2, 0.2),
        (v(-0.26, 2.7, 0.), 0.27, 0.28),
        (v(-0.3, 2.95, 0.), 0.1, 0.12),
    ];
    tube(b, &st, &head, n);
    for z in [-0.2, 0.2] {
        let eye = [
            (v(-0.24, 2.72, z), 0.1, 0.12),
            (v(-0.06, 2.8, z * 1.15), 0.21, 0.23),
            (v(0.1, 2.78, z * 1.2), 0.07, 0.08),
        ];
        tube(b, &st, &eye, n);
        // The lapels are wings.
        let wing = [
            v(0.24, 2.3, 0.4 * z),
            v(0.5, 1.4, 1.5 * z),
            v(0.66, 0.2, 2.2 * z),
        ];
        limb(b, &st, &wing, &[0.08, 0.2, 0.05], n);
    }
    s.m.collide(at + Vec3::Y * 2.3, v(1.5, 2.9, 1.5));
}

/// A bather in lead who has rolled to the very edge of the water, after Maillol.
fn bather(s: &mut Site) {
    let [x0, _, z0, z1] = CANALS[1];
    let at = v(x0 - 1.3, TOP, (z0 + z1) / 2.);
    solid_box(
        &mut s.m,
        MARBLE,
        at - v(1.3, 0., 0.7),
        at + v(1.1, 0.36, 0.7),
    );
    let st = Stand::new(at + Vec3::Y * 0.36, 0., 1.);
    let n = s.steps(10, 6, 0);
    let b = s.m.part(LEAD);
    let trunk = [
        (v(-0.5, 0.34, 0.), 0.3, 0.28),
        (v(0.1, 0.3, 0.05), 0.2, 0.2),
        (v(0.7, 0.3, 0.), 0.27, 0.22),
        (v(0.95, 0.28, 0.), 0.1, 0.1),
    ];
    tube(b, &st, &trunk, n);
    let head = [
        (v(1., 0.22, 0.), 0.12, 0.12),
        (v(1.25, 0.08, 0.05), 0.17, 0.18),
        (v(1.48, -0.06, 0.05), 0.08, 0.08),
    ];
    tube(b, &st, &head, n);
    for z in [-0.12, 0.2] {
        let eye = [
            (v(1.2, 0.1, z), 0.05, 0.05),
            (v(1.36, 0.06, z), 0.12, 0.13),
            (v(1.48, 0., z), 0.03, 0.03),
        ];
        tube(b, &st, &eye, n);
    }
    for joints in [
        [
            v(-0.55, 0.36, -0.12),
            v(-1., 0.86, -0.1),
            v(-1.35, 0.2, -0.25),
        ],
        [v(-0.55, 0.3, 0.14), v(-1.15, 0.4, 0.3), v(-1.75, 0.12, 0.2)],
    ] {
        limb(b, &st, &joints, &[0.19, 0.14, 0.07], n);
    }
    for joints in [
        [v(0.75, 0.4, -0.2), v(1., 0.8, -0.3), v(1.4, 0.7, -0.1)],
        [v(0.75, 0.2, 0.22), v(1.05, -0.1, 0.45), v(1.4, -0.25, 0.4)],
    ] {
        limb(b, &st, &joints, &[0.09, 0.07, 0.04], n);
    }
    for (z, y) in [(-0.7, 1.05), (0.75, 0.9)] {
        let wing = [
            v(0.4, 0.42, z * 0.2),
            v(0., y, z),
            v(-0.55, y + 0.15, z * 1.3),
        ];
        limb(b, &st, &wing, &[0.05, 0.16, 0.03], n);
    }
    s.m.collide(at + v(0.1, 0.9, 0.), v(3., 1.1, 1.2));
}

/// Small tables with wire chairs round them.
fn tables(s: &mut Site) {
    if !s.full() {
        return;
    }
    for (k, [x, z]) in [[66., -24.6], [69.6, -18.], [52., -23.4], [36.6, -9.9]]
        .into_iter()
        .enumerate()
    {
        if k == 3 {
            continue;
        }
        let y = TOP;
        s.turn(MARBLE, [x, z], &[(0.42, y + 0.7), (0.42, y + 0.74)]);
        s.rod(STEELWORK, v(x, y, z), v(x, y + 0.7, z), 0.03);
        for j in 0..3 {
            let a = TAU * j as f32 / 3. + k as f32;
            let out = v(a.cos(), 0., a.sin());
            let c = v(x, y, z) + out * 0.85;
            let across = v(-out.z, 0., out.x) * 0.22;
            let seat = [
                c - across - out * 0.2,
                c + across - out * 0.2,
                c + across + out * 0.2,
                c - across + out * 0.2,
            ];
            let part = s.m.part(STEELWORK);
            for (dy, up) in [(0.46, Vec3::Y), (0.43, Vec3::NEG_Y)] {
                face(part, &seat.map(|p| p + Vec3::Y * dy), up);
            }
            let back = [
                seat[2],
                seat[3],
                seat[3] + out * 0.1 + Vec3::Y * 0.5,
                seat[2] + out * 0.1 + Vec3::Y * 0.5,
            ];
            for (d, dir) in [(0., -out), (0.03, out)] {
                face(part, &back.map(|p| p + Vec3::Y * 0.44 + out * d), dir);
            }
            for p in seat {
                crate::parts::wire(part, p, p + Vec3::Y * 0.44, 0.012);
            }
        }
    }
}
