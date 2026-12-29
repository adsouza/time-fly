//! Arms and Armor, in the Pierpont Morgan Wing of 1910: the court where armored knights ride out
//! four together under their banners, and the galleries down both sides of it.
use super::*;
use knights::Colours;

const CEILING: f32 = 17.;
const SIDE: f32 = 11.;
const BUFF: Colour = [160, 150, 130];
/// The arcades between the court and its side galleries.
const ARCADE: [f32; 2] = [-5.4, 5.4];
/// The way in from the choir, and the way out to the American Wing.
const FROM_CHOIR: &[[f32; 3]] = &[[-1.2, 3., 9.]];
const TO_COURT: &[[f32; 3]] = &[[72., 76.4, 9.4]];

const HALL: Hall = Hall {
    wing: [51.5, 113., -14., 14.],
    hall: [52.5, 101., -13.2, 13.2],
    y: [LEVEL, CEILING],
    top: 20.,
    ways: [TO_COURT, &[], FROM_CHOIR, &[]],
    foot: LEVEL,
    stone: LIMESTONE,
    lining: BUFF,
    paving: [112, 100, 86],
};

const RIDERS: [Colours; 5] = [
    Colours {
        cloth: [156, 42, 40],
        second: [196, 166, 84],
        plume: [176, 50, 46],
    },
    Colours {
        cloth: [44, 66, 128],
        second: [184, 182, 172],
        plume: [186, 184, 174],
    },
    Colours {
        cloth: [52, 96, 66],
        second: [192, 160, 80],
        plume: [70, 116, 82],
    },
    Colours {
        cloth: [60, 56, 58],
        second: [180, 150, 72],
        plume: [190, 154, 70],
    },
    Colours {
        cloth: [168, 160, 146],
        second: [146, 44, 42],
        plume: [58, 74, 126],
    },
];

pub(super) fn draw(s: &mut Site, age: Age) {
    let mut hall = HALL;
    if age != Age::Now {
        hall.ways[0] = &[];
    }
    hall.build(&mut s.m);
    arcades(s);
    // Two by two down the middle, riding to meet whoever comes in.
    plinth(s, BLACK, [63.4, 73.4, -2.7, 2.7], LEVEL, 0.35);
    let y = LEVEL + 0.35;
    for (k, (x, z)) in [(65.6, -1.3), (65.9, 1.4), (70.6, -1.4), (70.9, 1.3)]
        .into_iter()
        .enumerate()
    {
        knights::mounted(s, Stand::new(v(x, y, z), PI, 1.), RIDERS[k], k % 2 == 0);
    }
    plinth(s, BLACK, [84.6, 89., -1.1, 1.1], LEVEL, 0.35);
    knights::mounted(s, Stand::new(v(86.8, y, 0.), PI, 1.), RIDERS[4], true);
    on_foot(s);
    banners(s);
    walls(s);
    let room = HALL.room_and([1.3, 0., 2.2, 0.]);
    for x in [58., 68., 78., 88., 97.] {
        daylight(s, 0.62, v(x, 15.8, 0.), 12.5, room);
        for z in [-9.4, 9.4] {
            lamp(s, 0.5, v(x, 10.2, z), 8.5, room);
        }
    }
}

/// The arcades either side of the court, the lower ceilings behind them, and the skylight.
fn arcades(s: &mut Site) {
    let (x0, x1) = (52.5, 101.);
    let bay = (x1 - x0) / 6.;
    for (z, wall_z) in [(ARCADE[0], -13.2), (ARCADE[1], 13.2)] {
        let (lo, hi) = (z.min(wall_z), z.max(wall_z));
        solid_box(&mut s.m, BUFF, v(x0, SIDE, lo), v(x1, SIDE + 0.5, hi));
        for k in 0..=6 {
            let x = (x0 + bay * k as f32).clamp(x0 + 0.5, x1 - 0.5);
            let half = v(0.55, 0., 0.5);
            let c = v(x, 0., z);
            solid_box(
                &mut s.m,
                BUFF,
                c - half + Vec3::Y * LEVEL,
                c + half + Vec3::Y * CEILING,
            );
        }
        for u in bays(x1 - x0, 6) {
            let mid = v2((x0 + x1) / 2. + u, z);
            for (crown, top) in [(10.4, SIDE + 0.5), (15.8, CEILING)] {
                let span = Span {
                    mid,
                    on_x: true,
                    bay,
                    width: bay - 1.1,
                    thick: 0.7,
                    crown,
                    top,
                };
                span.draw(s, BUFF);
            }
        }
        // The balcony over the side galleries, where the musical instruments are.
        let side = Wall::new([(x0 + x1) / 2., z], [0., -z.signum()], s.lod);
        let along = [-(x1 - x0) / 2., (x1 - x0) / 2.];
        side.bar(s.m.part(TRIM), along, [SIDE + 0.5, SIDE + 0.8], [0., 0.6]);
        side.bar(
            s.m.part(TRIM),
            along,
            [SIDE + 1.4, SIDE + 1.55],
            [0.35, 0.55],
        );
    }
    let sky = v(0., CEILING - 0.08, 0.);
    let p = |x: f32, z: f32| v(x, sky.y, z);
    for u in bays(44., 8) {
        let x = 76.75 + u;
        let pane = [
            p(x - 2.5, -3.6),
            p(x + 2.5, -3.6),
            p(x + 2.5, 3.6),
            p(x - 2.5, 3.6),
        ];
        face(s.m.part([204, 214, 218]), &pane, Vec3::NEG_Y);
        if s.full() {
            for d in [-1.25, 0., 1.25] {
                let (a, b) = (v(x + d, sky.y - 0.04, -3.6), v(x + d, sky.y - 0.04, 3.6));
                crate::parts::wire(s.m.part(BRONZE), a, b, 0.04);
            }
        }
    }
}

/// Suits of armor on their stands and in cases, down the court's sides and the side galleries.
fn on_foot(s: &mut Site) {
    let mut suit = |x: f32, z: f32, yaw: f32, k: usize| {
        plinth(s, WOOD, [x - 0.5, x + 0.5, z - 0.5, z + 0.5], LEVEL, 0.4);
        let st = Stand::new(v(x, LEVEL + 0.4, z), yaw, 1.);
        knights::on_foot(s, st, RIDERS[k % 5]);
    };
    for (k, x) in [56.6, 80.5, 93.].into_iter().enumerate() {
        suit(x, -4., PI / 2., k);
        suit(x, 4., -PI / 2., k + 2);
    }
    for (k, x) in [58., 66., 84., 92., 98.].into_iter().enumerate() {
        suit(x, -12., PI / 2., k + 1);
        suit(
            x + 1.5 - 3. * (k == 4) as usize as f32,
            12.,
            -PI / 2.,
            k + 3,
        );
    }
    samurai(s, v(99.4, LEVEL, -2.6));
    samurai(s, v(99.4, LEVEL, 2.6));
}

/// A Japanese armor on its box: laced skirts, wide shoulders and a horned helmet.
fn samurai(s: &mut Site, at: Vec3) {
    const LACING: Colour = [128, 44, 40];
    plinth(
        s,
        BLACK,
        [at.x - 0.6, at.x + 0.6, at.z - 0.6, at.z + 0.6],
        at.y,
        0.9,
    );
    let st = Stand::new(at + Vec3::Y * 0.9, PI, 1.);
    let n = s.steps(8, 5, 0);
    let b = s.m.part(LACING);
    let robe = [
        (v(0.1, 0., 0.), 0.42, 0.34),
        (v(0.04, 0.3, 0.), 0.3, 0.24),
        (v(0., 0.42, 0.), 0.2, 0.16),
        (v(0., 0.8, 0.), 0.24, 0.17),
        (v(0., 0.9, 0.), 0.1, 0.1),
    ];
    tube(b, &st, &robe, n);
    for z in [-1f32, 1.] {
        let plate = [
            v(-0.14, 0.86, 0.26 * z),
            v(0.16, 0.86, 0.26 * z),
            v(0.18, 0.48, 0.42 * z),
            v(-0.16, 0.48, 0.42 * z),
        ]
        .map(|p| st.put(p));
        let out = st.put(v(0., 0., z)) - st.put(Vec3::ZERO);
        face(b, &plate, out);
        face(b, &plate, -out);
    }
    let helmet = [
        (v(0., 0.92, 0.), 0.2, 0.2),
        (v(0., 1.04, 0.), 0.15, 0.16),
        (v(0., 1.16, 0.), 0.1, 0.11),
        (v(0., 1.2, 0.), 0.02, 0.02),
    ];
    tube(s.m.part(BLACK), &st, &helmet, n);
    let mask = [
        (v(0.08, 0.98, 0.), 0.08, 0.07),
        (v(0.15, 0.97, 0.), 0.05, 0.05),
    ];
    tube(s.m.part([92, 60, 48]), &st, &mask, n);
    for z in [-1f32, 1.] {
        let horn = [
            v(0.12, 1.1, 0.04 * z),
            v(0.14, 1.32, 0.16 * z),
            v(0.12, 1.5, 0.15 * z),
        ];
        limb(s.m.part(GILT), &st, &horn, &[0.022, 0.018, 0.006], 5);
    }
    s.m.collide(at + Vec3::Y * 1.6, v(0.9, 1.6, 0.9));
}

/// Banners hung from poles out over the court, each with its own arms.
fn banners(s: &mut Site) {
    for (k, x) in [60.6, 68.7, 76.7, 84.8, 92.9].into_iter().enumerate() {
        for (side, z) in [(1f32, -4.9), (-1., 4.9)] {
            let c = RIDERS[(k * 2 + (side > 0.) as usize) % 5];
            let (from, to) = (v(x, 12.6, z), v(x, 14.4, z + side * 2.3));
            crate::parts::wire(s.m.part(WOOD), from, to, 0.04);
            let at = |t: f32, drop: f32| from.lerp(to, t) - Vec3::Y * drop;
            let cloth = [
                at(0.12, 0.),
                at(1., 0.),
                at(1., 2.4),
                at(0.56, 2.9),
                at(0.12, 2.),
            ];
            let hub = at(0.56, 1.2);
            for out in [Vec3::X, Vec3::NEG_X] {
                for i in 0..5 {
                    let paint = if i % 2 == 0 { c.cloth } else { c.second };
                    let tri = [cloth[i], cloth[(i + 1) % 5], hub];
                    face(s.m.part(paint), &tri, out);
                }
                if s.full() {
                    let r = 0.38;
                    let star = [v(0., r, 0.), v(0., 0., r), v(0., -r, 0.), v(0., 0., -r)]
                        .map(|d| hub + d + out * 0.02);
                    face(s.m.part(c.plume), &star, out);
                }
            }
        }
    }
}

/// Weapons on the galleries' walls, and helmets and swords in cases under them.
fn walls(s: &mut Site) {
    for (z, out) in [(-13.2, 1f32), (13.2, -1.)] {
        let wall = Wall::new([76.75, z], [0., out], s.lod);
        for (k, x) in [62., 70., 80.4, 88.4, 95.2].into_iter().enumerate() {
            knights::trophy(
                s,
                wall,
                (x - 76.75) * out,
                8.4,
                RIDERS[(k + (out > 0.) as usize) % 5],
            );
        }
        for x in [62., 80.6, 88.4] {
            let at = [x - 1.6, x + 1.6, z + out * 0.9 - 0.4, z + out * 0.9 + 0.4];
            plinth(s, WOOD, at, LEVEL, 1.);
            helmets(s, v(x, LEVEL + 1., z + out * 0.9));
        }
    }
}

fn helmets(s: &mut Site, at: Vec3) {
    s.m.collide(at + Vec3::Y * 0.25, v(3., 0.5, 0.7));
    if !s.full() {
        return;
    }
    for (k, u) in bays(3., 5).enumerate() {
        let c = [[148, 152, 156], [110, 112, 114], GILT][k % 3];
        let p = at + Vec3::X * u;
        let shape = [
            (0.17, p.y),
            (0.15, p.y + 0.18),
            (0.1, p.y + 0.32),
            (0.01, p.y + 0.4),
        ];
        crate::parts::lathe_sides(s.m.round_part(c), p.xz(), &shape, 9, 0.);
    }
}
