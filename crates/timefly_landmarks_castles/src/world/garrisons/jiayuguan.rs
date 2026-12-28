//! Jiayuguan, the pass at the western end of the Ming's Great Wall: a square of rammed earth with a
//! tower over each gate, a wall in front of it with a third, and the desert beyond. `+x` is east
//! and a little north, `+z` south. The outlines follow the map.
use super::*;
use timefly_landmarks_kit::world::east_asia::Look;

const LOESS: Colour = [200, 170, 122];
const LOESS_OLD: Colour = [186, 154, 108];
const BRICKWORK: Colour = [150, 136, 116];
const YARD: Colour = [190, 168, 130];
const LINTEL: Colour = [96, 64, 46];
const LOOK: Look = Look {
    post: [150, 56, 44],
    wall: [104, 128, 110],
    tile: [92, 100, 92],
};
const RIDGE: Colour = [70, 116, 88];
const PLASTERED: Colour = [214, 190, 150];
const CHAR: Colour = [58, 48, 42];

/// The inner wall's outer face, `[x, z, l, w]`, its height and its thickness at foot and top.
const INNER: [f32; 4] = [1.5, 1., 153., 150.];
const HIGH: f32 = LOW + 9.;
const THICK: [f32; 2] = [6.6, 3.4];
/// The line both gates lie on, and the outer wall's height.
const AXIS: f32 = 3.;
const FRONT_HIGH: f32 = LOW + 10.5;

pub(super) fn fort(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(YARD, [INNER[0], INNER[1], 146., 143.], 0., LOW);
    if phase == "earth" {
        first_fort(s);
        return;
    }
    s.with_finish(Finish::Plaster, |s| {
        inner_wall(s, HIGH, LOESS);
        barbicans(s);
        front_wall(s);
        if phase != "towers" {
            outer_city(s);
        }
    });
    // The two towers inside, and the one that faces the west.
    for x in [67.5, -66.5] {
        s.placed(Vec2::new(x, AXIS), 0.5 * PI, |s| {
            tower(s, HIGH, [17.2, 13.2])
        });
    }
    if phase == "burnt" {
        charred(s);
    } else {
        s.placed(Vec2::new(-122., 2.), 0.5 * PI, |s| {
            tower(s, FRONT_HIGH, [18., 11.])
        });
    }
    corner_towers(s);
    inside(s);
    if phase != "towers" {
        outside(s);
    }
}

/// The wall from gate to gate: rammed earth, narrower above, with a brick breastwork outside.
fn inner_wall(s: &mut Site, top: f32, c: Colour) {
    let [x, z, l, w] = INNER;
    let at = AXIS - z;
    let gates = [[at, 12.4], [0., 0.], [at, 12.4], [0., 0.]];
    let half = 0.5 * Vec2::new(l, w);
    for mut side in quarters(half, gates, 0., 0) {
        for p in &mut side {
            p.0 += Vec2::new(x, z);
        }
        let slope = 0.5 * (THICK[0] - THICK[1]);
        let shape = [
            [-THICK[0], 0.],
            [slope - THICK[0], top],
            [-slope, top],
            [0., 0.],
        ];
        swath(s, c, &side, &shape, true);
        if top > LOW + 7. {
            breastwork(s, &side, -slope - 0.35, top);
        }
    }
}

/// A brick wall as high as a man along the outer edge, with gaps to shoot through.
fn breastwork(s: &mut Site, side: &[(Vec2, Vec2)], d: f32, top: f32) {
    let shape = [
        [d - 0.3, top],
        [d - 0.3, top + 0.8],
        [d + 0.3, top + 0.8],
        [d + 0.3, top],
    ];
    swath(s, BRICKWORK, side, &shape, true);
    toothed(s, BRICKWORK, side, [d, top + 0.8], [1.7, 0.95, 0.6]);
}

/// The fort of 1372: one wall of earth six metres high, two gaps with timber gates, and tents.
fn first_fort(s: &mut Site) {
    s.with_finish(Finish::Plaster, |s| {
        inner_wall(s, LOW + 6., LOESS_OLD);
        for x in [72., -69.] {
            for side in [-1., 1.] {
                let z = AXIS + side * 7.6;
                s.taper(LOESS_OLD, [x, z, 9., 10.4], 0., LOW + 7., [7.4, 9.4]);
            }
            s.block(LINTEL, [x, AXIS, 2.4, 6.], LOW + 4.4, LOW + 5.2);
        }
        for (x, z, l) in [
            (-30., -50., 40.),
            (30., -50., 40.),
            (-30., 54., 40.),
            (32., 54., 36.),
        ] {
            hut(s, [x, z, l, 6.5], 3.);
        }
    });
    for i in 0..14 {
        let p = Vec2::new(-36. + 12. * (i % 7) as f32, if i < 7 { -22. } else { 30. });
        let tent = [
            (3.6, LOW),
            (3.4, LOW + 1.7),
            (0.4, LOW + 3.1),
            (0., LOW + 3.2),
        ];
        s.post([226, 218, 200], p, &tent, s.steps(10, 8, 5));
    }
}

/// A long low house of earth under a flat roof.
fn hut(s: &mut Site, [x, z, l, w]: [f32; 4], high: f32) {
    s.block(PLASTERED, [x, z, l, w], 0., LOW + high);
    let eaves = [x, z, l + 0.8, w + 0.8];
    s.block(LOESS_OLD, eaves, LOW + high, LOW + high + 0.25);
    for i in 0..s.steps((l.max(w) / 5.) as usize, 0, 0) {
        // Doors along the longer side.
        let u = 5. * (i as f32 + 0.5) - 0.5 * l.max(w);
        let (p, out) = if l >= w {
            (Vec2::new(x + u, z + 0.5 * w), Vec2::Y)
        } else {
            (Vec2::new(x + 0.5 * l, z + u), Vec2::X)
        };
        s.panel(LINTEL, p, out, [1.2, 2.1], LOW);
    }
}

/// A block of wall over a gate, with the way through it along `x`.
fn gate_block(s: &mut Site, [x, z, l, w]: [f32; 4], top: f32, tall: f32) {
    let way = 4.2;
    for side in [-1., 1.] {
        let each = 0.5 * (w - way);
        let v = z + side * 0.5 * (way + each);
        s.block(LOESS, [x, v, l, each], 0., top);
    }
    s.block(LOESS, [x, z, l, way + 0.1], LOW + tall, top);
    s.block(YARD, [x, z, l + 6., way], 0., LOW);
    // Brick round the mouth of the way, and the round of its arch.
    for side in [-1., 1.] {
        let face_x = x + side * (0.5 * l + 0.12);
        for v in [-1., 1.] {
            s.block(
                BRICKWORK,
                [face_x, z + v * 2.9, 0.3, 1.6],
                0.,
                LOW + tall + 1.2,
            );
        }
        s.block(
            BRICKWORK,
            [face_x, z, 0.3, 4.3],
            LOW + tall,
            LOW + tall + 1.2,
        );
    }
    let edge = [
        [-0.5 * l, -0.5 * w],
        [0.5 * l, -0.5 * w],
        [0.5 * l, 0.5 * w],
        [-0.5 * l, 0.5 * w],
    ];
    let mid = Vec2::new(x, z);
    for i in 0..4 {
        let [a, b] = [edge[i], edge[(i + 1) % 4]].map(|p| mid + Vec2::from(p));
        let inward = (mid - 0.5 * (a + b)).normalize() * 0.35;
        s.walling(BRICKWORK, [a + inward, b + inward], 0.5, [top, top + 0.8]);
        if s.near() {
            s.merlons(
                BRICKWORK,
                [a + inward, b + inward],
                top + 0.8,
                3.,
                [1.7, 0.95, 0.5],
            );
        }
    }
}

/// The walls that box in the space before each inner gate, so that nobody can ride straight in.
fn barbicans(s: &mut Site) {
    gate_block(s, [67.5, AXIS, 21., 25.], HIGH, 5.4);
    gate_block(s, [-65.5, AXIS - 0.5, 25., 34.], HIGH, 5.4);
    for (x0, x1, z0, z1, gate) in [
        (78., 102.5, -14., 23., 88.5),
        (-77., -102., -15., 19., -87.5),
    ] {
        let v = Vec2::new;
        let out = f32::signum(x1 - x0);
        let t = 1.6;
        let line = [
            (v(x0, z0), Vec2::NEG_Y),
            (v(x1, z0), Vec2::new(out, -1.)),
            (v(x1, z1), Vec2::new(out, 1.)),
            (v(gate + out * 3.4, z1), Vec2::Y),
        ];
        let shape = [[-2. * t, 0.], [-1.7 * t, HIGH], [-0.3, HIGH], [0., 0.]];
        let last = [(v(gate - out * 3.4, z1), Vec2::Y), (v(x0, z1), Vec2::Y)];
        for part in [&line[..], &last[..]] {
            swath(s, LOESS, part, &shape, true);
            breastwork(s, part, -0.7, HIGH);
        }
        // Its own gate opens to the south, under a little house.
        for side in [-1., 1.] {
            s.block(LOESS, [gate + side * 2.9, z1 - t, 2.2, 5.], 0., HIGH);
        }
        s.block(LOESS, [gate, z1 - t, 3.8, 5.], LOW + 4.6, HIGH);
        s.block(YARD, [gate, z1 - t, 3.7, 9.], 0., LOW);
        s.block(YARD, [0.5 * (x0 + x1), 0.5 * (z0 + z1), 22., 31.], 0., LOW);
        pavilion_on(s, v(gate, z1 - t), HIGH, [6., 4.6], 3.2);
    }
}

/// A small house of one room on a wall.
fn pavilion_on(s: &mut Site, p: Vec2, lo: f32, [l, w]: [f32; 2], tall: f32) {
    s.block(BRICKWORK, [p.x, p.y, l, w], lo, lo + tall);
    s.block(
        LOOK.post,
        [p.x, p.y, l + 0.3, w + 0.3],
        lo + tall - 0.4,
        lo + tall,
    );
    let half = 0.5 * Vec2::new(l, w) + 0.9;
    s.swept_roof(
        LOOK.tile,
        p,
        half,
        half.x - 0.8 * half.y,
        [lo + tall, 0.36 * w],
    );
}

/// The thick wall across the front, bent back at both ends, with the pass's own gate in it.
fn front_wall(s: &mut Site) {
    let v = Vec2::new;
    let west = Vec2::NEG_X;
    let north = [
        (v(-95., -90.), west),
        (v(-95., -35.5), v(-1., -1.)),
        (v(-121., -35.5), v(-1., -1.)),
        (v(-121., -11.), west),
    ];
    let south = [
        (v(-121., 14.5), west),
        (v(-121., 50.), v(-1., 1.)),
        (v(-95., 50.), v(-1., 1.)),
        (v(-95., 93.), west),
    ];
    let shape = [[-5.6, 0.], [-4.8, FRONT_HIGH], [-0.6, FRONT_HIGH], [0., 0.]];
    for side in [&north, &south] {
        swath(s, LOESS, side, &shape, true);
        breastwork(s, side, -1., FRONT_HIGH);
    }
    gate_block(s, [-122., 2., 22., 26.], FRONT_HIGH, 6.);
    for z in [-88., 91.] {
        s.block(LOESS, [-92.5, z, 6., 6.], 0., FRONT_HIGH);
        blockhouse(s, v(-92.5, z), FRONT_HIGH, 5.6);
    }
}

/// The low wall of earth round the land outside, which runs on as the Great Wall.
fn outer_city(s: &mut Site) {
    let v = Vec2::new;
    let c = LOESS_OLD;
    let shape = |s: &mut Site, a: Vec2, b: Vec2| {
        s.walling(c, [a, b], 2.2, [0., 2.4]);
        s.walling(c, [a, b], 1.2, [2.4, LOW + 3.8]);
    };
    for line in [
        &[v(-88., -90.), v(82., -88.), v(81.6, -96.)][..],
        &[
            v(-88., 93.4),
            v(94., 91.5),
            v(123., 66.7),
            v(128.6, 42.2),
            v(145.5, 42.1),
        ][..],
    ] {
        for pair in line.windows(2) {
            shape(s, pair[0], pair[1]);
        }
    }
}

/// Three storeys of red posts under three roofs, seventeen metres high. The long side runs along
/// `x`.
fn tower(s: &mut Site, base: f32, [long, deep]: [f32; 2]) {
    let mut y = base;
    let p = Vec2::ZERO;
    s.block(BRICKWORK, [0., 0., long + 1.4, deep + 1.4], y, y + 0.4);
    y += 0.4;
    for (i, [k, tall, rise]) in [[1., 3.9, 1.5], [0.84, 3., 1.4], [0.72, 2.7, 3.1]]
        .into_iter()
        .enumerate()
    {
        let (l, w) = (long * k, deep * k);
        let room = [l - 3.4, w - 3.4];
        let wall = if i == 0 { BRICKWORK } else { LOOK.wall };
        s.block(wall, [0., 0., room[0], room[1]], y - 0.4, y + tall + 0.6);
        if s.near() {
            for side in [-1., 1.] {
                let z = side * (0.5 * room[1] + 0.06);
                for u in [-0.3, 0., 0.3] {
                    let w = if u == 0. { 2. } else { 1.6 };
                    s.block(
                        LOOK.post,
                        [u * room[0], z, w, 0.14],
                        y + 0.1,
                        y + 0.72 * tall,
                    );
                }
            }
            let bays = if s.full() { 5 } else { 3 };
            for a in 0..=bays {
                for b in 0..=3 {
                    if a % bays != 0 && b % 3 != 0 {
                        continue;
                    }
                    let q = Vec2::new(
                        l * (a as f32 / bays as f32 - 0.5),
                        w * (b as f32 / 3. - 0.5),
                    ) * 0.94;
                    s.post(
                        LOOK.post,
                        q,
                        &[(0.2, y - 0.1), (0.18, y + tall)],
                        s.steps(6, 4, 4),
                    );
                }
            }
            if i > 0 {
                // A rail round the gallery.
                for side in [-1., 1.] {
                    s.block(
                        LOOK.post,
                        [0., side * 0.47 * w, 0.94 * l, 0.1],
                        y + 0.7,
                        y + 0.85,
                    );
                    s.block(
                        LOOK.post,
                        [side * 0.47 * l, 0., 0.1, 0.94 * w],
                        y + 0.7,
                        y + 0.85,
                    );
                }
            }
        }
        s.block(
            LOOK.wall,
            [0., 0., 0.98 * l, 0.98 * w],
            y + tall - 0.1,
            y + tall + 0.6,
        );
        let half = 0.5 * Vec2::new(l, w) + 1.5;
        let ridge = half.x - 0.86 * half.y;
        s.swept_roof(
            LOOK.tile,
            p,
            half,
            ridge,
            [y + tall + 0.6, rise * if i == 2 { 1. } else { 1.7 }],
        );
        if i == 2 {
            s.ridge(RIDGE, p, ridge, y + tall + 0.6 + rise, 0.7);
        }
        y += tall + 1.;
    }
}

/// A brick box with slits, two storeys, on a wall's top.
fn blockhouse(s: &mut Site, p: Vec2, lo: f32, wide: f32) {
    s.taper(
        BRICKWORK,
        [p.x, p.y, wide, wide],
        lo - 0.2,
        lo + 4.6,
        [0.92 * wide, 0.92 * wide],
    );
    s.teeth(
        BRICKWORK,
        [p.x, p.y, 0.96 * wide, 0.96 * wide],
        lo + 4.6,
        1.7,
    );
    if s.near() {
        for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            for y in [0.9, 2.9] {
                let q = p + out * 0.5 * wide * if y < 1. { 0.99 } else { 0.97 };
                s.panel(NIGHT, q, out, [0.7, 1.1], lo + y);
            }
        }
    }
}

fn corner_towers(s: &mut Site) {
    for [x, z] in [[78., -73.], [-75., -74.], [78., 75.], [-74.5, 74.5]] {
        s.taper(LOESS, [x * 0.985, z * 0.985, 9., 9.], 0., HIGH, [7.4, 7.4]);
        blockhouse(s, Vec2::new(x, z) * 0.985, HIGH, 5.8);
    }
    // One house in the middle of the north wall and one of the south.
    for z in [-71.2, 73.2] {
        pavilion_on(s, Vec2::new(1.5, z), HIGH, [8., 3.6], 3.4);
    }
}

/// A hall and its wings round a yard, its front to the south.
fn yard_of(s: &mut Site, [x, z]: [f32; 2], wide: f32, deep: f32) {
    let small = |s: &mut Site, at: [f32; 4], bays: usize| {
        s.hall(LOOK, at, LOW, bays, [2.9, 0.34 * at[3] + 0.5]);
    };
    small(s, [x, z - 0.5 * deep + 4., 0.72 * wide, 6.], 5);
    small(s, [x, z + 0.5 * deep - 3., 0.72 * wide, 4.4], 3);
    for side in [-1., 1.] {
        s.placed(
            Vec2::new(x + side * (0.5 * wide - 2.6), z),
            side * 0.5 * PI,
            |s| {
                s.hall(LOOK, [0., 0., 0.42 * deep, 4.2], LOW, 3, [2.7, 1.9]);
            },
        );
    }
}

/// The ramps for horses up to the towers, the commander's house, a well, and the drill ground.
fn inside(s: &mut Site) {
    for (x, way) in [(74., -1.), (-71., 1.)] {
        for (z, k) in [(-10.6, -1.), (17., 1.)] {
            let from = Vec3::new(x + way * 5.4, LOW, z + k * 24.);
            let to = Vec3::new(x + way * 5.4, HIGH, z);
            s.climb(BRICKWORK, from, to, 2.8, 0.);
        }
    }
    s.with_finish(Finish::Plaster, |s| {
        yard_of(s, [25., -55.], 27., 24.);
        yard_of(s, [26., -27.], 24., 27.);
        for at in [
            [-34., -48., 30., 6.],
            [-34., -34., 30., 6.],
            [-34., -20., 30., 6.],
        ] {
            hut(s, at, 2.9);
        }
        for at in [[52., 40., 6., 34.], [-52., 40., 6., 34.]] {
            hut(s, at, 2.9);
        }
    });
    for i in 0..s.steps(12, 12, 6) {
        let k = i as f32;
        let p = Vec2::new(-44. + 8. * k, 14. + 3. * spread(i * 3));
        s.tree(p, LOW - 0.1, 7. + 4. * spread(i * 7));
    }
    // The well under its six-sided roof.
    let p = Vec2::new(0., -30.);
    for i in 0..6 {
        let q = p + radial(i, 6) * 2.2;
        s.post(LOOK.post, q, &[(0.16, LOW), (0.14, LOW + 2.9)], 5);
    }
    s.post(
        LOOK.tile,
        p,
        &[(3.4, LOW + 2.9), (1.4, LOW + 3.8), (0., LOW + 4.8)],
        6,
    );
    s.post(
        BRICKWORK,
        p,
        &[(0.9, LOW - 0.1), (0.9, LOW + 0.7)],
        s.steps(10, 6, 5),
    );
}

/// Outside the east gate: the Wenchang pavilion, a temple and the open stage across from it.
fn outside(s: &mut Site) {
    let v = Vec2::new;
    s.block(YARD, [121., 5., 34., 52.], 0., LOW);
    s.placed(v(126., 5.), 0.5 * PI, |s| {
        s.block(BRICKWORK, [0., 0., 14., 12.], 0., LOW + 0.5);
        s.hall(LOOK, [0., 0., 10.6, 7.4], LOW + 0.5, 3, [3.2, 1.8]);
        s.block(LOOK.wall, [0., 0., 8., 5.2], LOW + 5.6, LOW + 8.2);
        s.swept_roof(LOOK.tile, Vec2::ZERO, v(5.6, 4.2), 2.2, [LOW + 8.2, 2.4]);
        s.ridge(RIDGE, Vec2::ZERO, 2.2, LOW + 10.6, 0.5);
    });
    s.block(YARD, [113., -24., 18., 14.], 0., LOW);
    s.hall(LOOK, [113., -26., 13., 6.4], LOW, 3, [3.1, 2.6]);
    s.placed(v(112., 40.5), PI, |s| {
        s.block(BRICKWORK, [0., 0., 10., 7.], 0., LOW + 1.3);
        s.hall(LOOK, [0., 0., 8.4, 5.4], LOW + 1.3, 3, [3., 2.2]);
    });
}

/// What was left of the front tower: its floor and some black posts.
fn charred(s: &mut Site) {
    let lo = FRONT_HIGH;
    s.block(BRICKWORK, [-122., 2., 12.4, 19.4], lo, lo + 0.5);
    for i in 0..6 {
        for x in [-126.6, -117.4] {
            let z = 2. + 16. * (i as f32 / 5. - 0.5);
            let h = 0.4 + 1.8 * spread(i * 7 + (x > -120.) as usize);
            s.block(CHAR, [x, z, 0.4, 0.4], lo + 0.4, lo + 0.5 + h);
        }
    }
}
