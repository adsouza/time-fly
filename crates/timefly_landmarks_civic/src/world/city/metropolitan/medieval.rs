//! The halls at the foot of the Grand Staircase, where the museum of 1880 stood: the medieval
//! sculpture hall behind its great iron screen, and the ways on to the armor and the American
//! Wing.
use super::*;
use crate::parts::{lathe_sides, wire};

const IRON: Colour = [66, 62, 58];
const PALE_STONE: Colour = [164, 156, 140];
/// The way out of the hall to the American Wing, and out of the choir to the armor.
const TO_COURT: &[[f32; 3]] = &[[-23., -18.4, 9.]];
const TO_ARMOR: &[[f32; 3]] = &[[-1.2, 3., 9.]];

/// The low hall between the staircase and the nave.
const CHOIR: Hall = Hall {
    wing: [-16., 16., -3.6, 14.],
    hall: [-8.8, 8.8, -3.6, 13.4],
    y: [LEVEL, 12.8],
    top: 22.,
    ways: [&[], &great_hall::AISLES, &[], &[]],
    foot: LEVEL,
    stone: LIMESTONE,
    lining: PALE_STONE,
    paving: FLOORING,
};
/// The sculpture hall, tall in the middle.
const NAVE: Hall = Hall {
    wing: [-16., 16., -39., -3.6],
    hall: [-14., 14.6, -37.4, -3.6],
    y: [LEVEL, 18.6],
    ways: [&[], &[], &[], &[]],
    ..CHOIR
};
/// From the choir to the armor, past rooms of French furniture.
const TO_THE_ARMOR: Hall = Hall {
    wing: [16., 51.5, -9., 14.],
    hall: [16., 51.5, -3., 4.6],
    y: [LEVEL, 10.4],
    top: 20.,
    ways: [&[]; 4],
    ..CHOIR
};
/// From the nave to the American Wing.
const TO_THE_COURT: Hall = Hall {
    wing: [16., 53., -26., -14.5],
    hall: [16., 53., -24., -17.4],
    y: [LEVEL, 10.4],
    top: 20.,
    ways: [&[]; 4],
    ..CHOIR
};

pub(super) fn draw(s: &mut Site, age: Age) {
    let (mut choir, mut nave) = (CHOIR, NAVE);
    let mut ways_on = Vec::new();
    if age >= Age::Knights {
        choir.ways[3] = TO_ARMOR;
        ways_on.push(&TO_THE_ARMOR);
        screen(s);
    }
    if age == Age::Now {
        nave.ways[3] = TO_COURT;
        ways_on.push(&TO_THE_COURT);
    }
    if !ways_on.is_empty() {
        for hall in &ways_on {
            hall.build(&mut s.m);
            let [x0, x1, z0, z1] = hall.hall;
            for t in [0.17, 0.5, 0.83] {
                let at = v(x0 + (x1 - x0) * t, 9.8, (z0 + z1) / 2.);
                lamp(s, 0.5, at, 9.5, hall.room_and([7., 1.3, 0., 0.]));
            }
        }
        passages(s, age);
    }
    choir.build(&mut s.m);
    nave.build(&mut s.m);
    piers(s);
    treasures(s);
    for z in [-31., -20., -9.] {
        for x in [-10.4, 0., 10.8] {
            let y = if x == 0. { 16.6 } else { 11. };
            lamp(s, 0.46, v(x, y, z), 11., nave.room());
        }
    }
    for x in [-5.6, 5.6] {
        lamp(s, 0.48, v(x, 11.4, 4.6), 11., choir.room());
    }
}

/// Two rows of piers with arches between them, and the lower ceilings over the aisles.
fn piers(s: &mut Site) {
    let n = s.steps(12, 8, 0);
    let rows = [-34.6, -26.8, -19., -11.2, -3.4];
    for x in [-7.2, 7.4] {
        for z in rows {
            let c = v2(x, z);
            let shaft = [
                (0.75, LEVEL),
                (0.75, LEVEL + 0.6),
                (0.55, LEVEL + 0.9),
                (0.55, 10.),
                (0.85, 10.8),
                (0.85, 11.2),
            ];
            lathe_sides(s.m.round_part(PALE_STONE), c, &shaft, n, 0.);
            s.m.collide(point(c, 8.), v(1.2, 6.4, 1.2));
        }
        for z in rows.windows(2) {
            let span = Span {
                mid: v2(x, (z[0] + z[1]) / 2.),
                on_x: false,
                bay: 7.8,
                width: 6.6,
                thick: 1.1,
                crown: 14.2,
                top: 18.6,
            };
            span.draw(s, PALE_STONE);
        }
        // The wall from the last pier to the hall's end.
        let (lo, hi) = (v(x - 0.55, 11.2, -37.4), v(x + 0.55, 18.6, -34.6));
        solid_box(&mut s.m, PALE_STONE, lo, hi);
        let side = if x < 0. { [-14., x] } else { [x, 14.6] };
        let (lo, hi) = (v(side[0], 14.6, -37.4), v(side[1], 15., -3.6));
        solid_box(&mut s.m, PALE_STONE, lo, hi);
        // Round-headed windows of coloured glass high in the aisles' walls.
        let (at, out) = if x < 0. { (-14., 1.) } else { (14.6, -1.) };
        let wall = Wall::new([at, -20.5], [out, 0.], s.lod);
        for u in bays(33., 4) {
            // The way to the court goes through under one.
            window(s, wall, u);
        }
    }
    // Beams across the nave.
    for z in rows {
        let (lo, hi) = (v(-7.2, 17.6, z - 0.3), v(7.4, 18.6, z + 0.3));
        solid_box(&mut s.m, WOOD, lo, hi);
    }
}

/// A window of coloured glass: a net of lead with a red and a blue ground.
fn window(s: &mut Site, wall: Wall, u: f32) {
    let o = Opening::new(u, 2., 10.4, 14.2, Head::Round);
    wall.pane(s.m.part([58, 74, 128]), o, 0.03);
    if !s.full() {
        return;
    }
    wall.frame(s.m.part(PALE_STONE), o, 0.2, 0.14);
    for k in 0..12 {
        let (a, y) = (-0.6 + 0.6 * (k % 3) as f32, 10.8 + 0.72 * (k / 3) as f32);
        let r = 0.2;
        let c = [
            [150, 48, 44],
            [186, 146, 70],
            [70, 116, 88],
            [160, 160, 150],
        ][(k * 3 + k / 3) % 4];
        let p = |du: f32, dy: f32| wall.point(u + a + du, y + dy, 0.05);
        let lozenge = [p(-r, 0.), p(0., -r * 1.5), p(r, 0.), p(0., r * 1.5)];
        face(s.m.part(c), &lozenge, point(wall.out, 0.));
    }
}

/// The choir screen of Valladolid's cathedral, wrought iron of 1763: 16 m high in the real hall
/// and as wide as its nave, with a gate in the middle. The museum has had it since 1957.
fn screen(s: &mut Site) {
    let z = -30.6;
    let (x0, x1) = (-6.6, 6.8);
    let mid = 0.1;
    let bars = s.steps(76, 30, 0);
    for k in 0..=bars {
        let x = x0 + (x1 - x0) * k as f32 / bars as f32;
        let gate = (x - mid).abs() < 1.7;
        let foot = if gate { 9. } else { LEVEL };
        wire(s.m.part(IRON), v(x, foot, z), v(x, 14.4, z), 0.035);
    }
    for (y, tall, c) in [
        (LEVEL, 0.9, PALE_STONE),
        (9., 0.45, IRON),
        (12., 0.3, GILT),
        (14.4, 0.5, IRON),
    ] {
        for (a, b) in [(x0, mid - 1.7), (mid - 1.7, mid + 1.7), (mid + 1.7, x1)] {
            if y == LEVEL && a == mid - 1.7 {
                continue;
            }
            deco_box(&mut s.m, c, v(a, y, z - 0.14), v(b, y + tall, z + 0.14));
        }
    }
    for x in [x0, -4.2, mid - 1.7, mid + 1.7, 4.4, x1] {
        solid_box(
            &mut s.m,
            IRON,
            v(x - 0.13, LEVEL, z - 0.13),
            v(x + 0.13, 15.4, z + 0.13),
        );
        if s.full() {
            let top = [(0.12, 15.4), (0.3, 15.9), (0.05, 16.3)];
            lathe_sides(s.m.round_part(GILT), v2(x, z), &top, 8, 0.);
        }
    }
    // Scrolls that rise to the arms in the middle of its crest.
    if s.full() {
        for side in [-1f32, 1.] {
            for k in 0..5 {
                let r = 0.75 - 0.08 * k as f32;
                let c = v(mid + side * (1.2 + 1.15 * k as f32), 15.4 + r * 0.6, z);
                scroll(s, c, r, side);
            }
        }
        let ring: Vec<Vec3> = (0..12)
            .map(|k| Vec2::from_angle(TAU * k as f32 / 12.))
            .map(|a| v(mid + 0.7 * a.x, 16. + 0.95 * a.y, z))
            .collect();
        face(s.m.part(GILT), &ring, Vec3::Z);
        face(s.m.part(GILT), &ring, Vec3::NEG_Z);
    }
    for (a, b, foot) in [
        (x0, mid - 1.7, LEVEL),
        (mid + 1.7, x1, LEVEL),
        (mid - 1.7, mid + 1.7, 9.),
    ] {
        s.m.collide(
            v((a + b) / 2., (foot + 14.9) / 2., z),
            v(b - a, 14.9 - foot, 0.25),
        );
    }
}

/// A flat spiral of iron.
fn scroll(s: &mut Site, c: Vec3, r: f32, side: f32) {
    let p = |t: f32| {
        let a = 1.5 * TAU * t;
        c + v(side * a.cos(), a.sin(), 0.) * r * (1. - 0.75 * t)
    };
    for k in 0..12 {
        let (a, b) = (p(k as f32 / 12.), p((k + 1) as f32 / 12.));
        wire(s.m.part(IRON), a, b, 0.04);
    }
}

/// Saints on their stands, two tombs and tapestries of flowers.
fn treasures(s: &mut Site) {
    let y = LEVEL;
    for (k, (x, z)) in [
        (-11.8, -34.),
        (-11.8, -15.),
        (12.6, -34.),
        (12.6, -14.),
        (-3.8, -35.),
        (4., -35.),
        (-2.6, 11.),
        (2.6, 11.),
    ]
    .into_iter()
    .enumerate()
    {
        let c = [PALE_STONE, [128, 96, 68], MARBLE][k % 3];
        plinth(s, TRIM, [x - 0.45, x + 0.45, z - 0.45, z + 0.45], y, 1.);
        let yaw = if x < 0. { 0. } else { PI };
        statue(s, c, v(x, y + 1., z), yaw, 1.5);
    }
    for x in [-3.2, 3.4] {
        // A knight lies on his tomb.
        plinth(s, PALE_STONE, [x - 0.65, x + 0.65, -16., -13.6], y, 1.);
        let st = Stand::new(v(x, y + 1.15, -14.8), PI / 2., 1.);
        let n = s.steps(7, 5, 0);
        let body = [
            (v(-1., 0., 0.), 0.1, 0.1),
            (v(-0.3, 0.02, 0.), 0.2, 0.13),
            (v(0.4, 0.04, 0.), 0.25, 0.15),
            (v(0.62, 0.04, 0.), 0.1, 0.09),
            (v(0.8, 0.06, 0.), 0.13, 0.12),
            (v(0.95, 0.06, 0.), 0.06, 0.06),
        ];
        tube(s.m.part([140, 132, 118]), &st, &body, n);
    }
    let walls = [
        (
            Wall::new([-14., -20.], [1., 0.], s.lod),
            vec![-10., -1., 9.],
        ),
        (Wall::new([14.6, -20.], [-1., 0.], s.lod), vec![-7.5, 11.5]),
        (Wall::new([0., -37.4], [0., 1.], s.lod), vec![-10.8, 11.]),
    ];
    for (k, (wall, along)) in walls.into_iter().enumerate() {
        for u in along {
            tapestry(s, wall, u, k);
        }
    }
}

fn tapestry(s: &mut Site, wall: Wall, u: f32, seed: usize) {
    let ground = [[108, 48, 44], [52, 70, 62], [58, 62, 92]][seed % 3];
    let (half, lo, hi) = (2., 6.4, 9.9);
    wall.rib(
        s.m.part([136, 112, 76]),
        [u - half - 0.12, u + half + 0.12],
        [lo - 0.12, hi + 0.12],
        0.05,
    );
    wall.rib(s.m.part(ground), [u - half, u + half], [lo, hi], 0.07);
    if !s.full() {
        return;
    }
    // A thousand flowers, or forty.
    for k in 0..40 {
        let a = u - half + 0.25 + (2. * half - 0.5) * ((k * 17 % 40) as f32 / 39.);
        let y = lo + 0.2 + (hi - lo - 0.4) * ((k * 7 % 40) as f32 / 39.);
        let c = [[190, 150, 110], [120, 140, 92], [176, 96, 88]][k % 3];
        wall.rib(
            s.m.part(c),
            [a - 0.07, a + 0.07],
            [y - 0.07, y + 0.07],
            0.075,
        );
    }
    // A white unicorn in the middle.
    let white = [188, 180, 162];
    let p = |x: f32, y: f32| wall.point(u + x, lo + 1.3 + y, 0.08);
    let out = point(wall.out, 0.);
    for shape in [
        vec![p(-0.7, 0.1), p(0.5, 0.), p(0.65, 0.5), p(-0.6, 0.55)],
        vec![p(0.35, 0.4), p(0.65, 0.4), p(0.95, 1.05), p(0.65, 1.1)],
        vec![p(0.62, 1.12), p(0.95, 1.12), p(1.2, 0.82), p(1.05, 0.76)],
        vec![p(0.8, 1.12), p(0.88, 1.12), p(1.15, 1.75)],
        vec![p(-0.68, 0.1), p(-0.5, 0.1), p(-0.55, -0.6), p(-0.66, -0.6)],
        vec![p(0.3, 0.1), p(0.48, 0.1), p(0.45, -0.6), p(0.34, -0.6)],
    ] {
        face(s.m.part(white), &shape, out);
    }
}

/// Furniture and pictures along the ways on.
fn passages(s: &mut Site, age: Age) {
    let y = LEVEL;
    let north = Wall::new([34., -3.], [0., 1.], s.lod);
    let south = Wall::new([34., 4.6], [0., -1.], s.lod);
    for (k, x) in [21., 28., 40., 47.].into_iter().enumerate() {
        let z = if k % 2 == 0 { -2.4 } else { 4. };
        plinth(s, WOOD, [x - 0.9, x + 0.9, z - 0.4, z + 0.4], y, 0.95);
        asia::jar(s, v(x, y + 0.95, z), 0.7, [92, 112, 150]);
        let side = if k % 2 == 0 { north } else { south };
        for wide in [-3.2, 3.2] {
            let u = if k % 2 == 0 { x - 34. } else { 34. - x };
            side.rib(
                s.m.part([112, 124, 116]),
                [u + wide - 0.9, u + wide + 0.9],
                [y + 1., y + 4.4],
                0.05,
            );
        }
    }
    hang(s, north, ("parody-boating", 1.325), [0., y + 2.6], 2.2);
    hang(s, south, ("parody-dance-class", 0.925), [0., y + 2.6], 2.2);
    if age != Age::Now {
        return;
    }
    let east = Wall::new([34., -24.], [0., 1.], s.lod);
    hang(s, east, ("parody-madame-x", 0.734), [0., y + 2.6], 2.8);
    for x in [22., 46.] {
        for (z, yaw) in [(-23.2, PI / 2.), (-18.2, -PI / 2.)] {
            plinth(s, TRIM, [x - 0.5, x + 0.5, z - 0.5, z + 0.5], y, 1.);
            statue(s, MARBLE, v(x, y + 1., z), yaw, 1.7);
        }
    }
}
