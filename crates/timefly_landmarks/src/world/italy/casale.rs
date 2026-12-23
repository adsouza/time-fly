//! The Villa del Casale near Piazza Armerina: a country palace with 3,500 square metres of mosaic
//! floors. `+x` runs east by north, from the gate to the great hall, and `+z` south by east.
use super::*;

const LOW: f32 = 0.64;
const STONE: Colour = [198, 170, 126];
const WORN_STONE: Colour = [178, 152, 114];
/// The colours of the floors, as they read from above.
const SEA: Colour = [122, 138, 136];
const RED_CLAY: Colour = [168, 96, 70];
const TAN: Colour = [210, 178, 130];
const COPPER: Colour = [128, 92, 66];
/// The garden court with its forty columns.
const COURT: [f32; 4] = [-2.6, -7.5, 41., 32.];
/// The corridor of the Great Hunt, 65 m long.
const HUNT: [f32; 4] = [21.3, -5., 5.4, 65.];
/// The great hall, before its round end.
const HALL: [f32; 4] = [39.4, -4.5, 30.4, 15.6];
/// The dining room with its three round ends.
const DINING: [f32; 4] = [5., 36., 12.6, 12.6];
/// The oval court before it.
const OVAL: [f32; 4] = [-17., 31., 27., 17.];
/// Rooms `[x, z, l, w]` round the court, each with a mosaic.
const ROOMS: [[f32; 4]; 17] = [
    [-20., -28., 8., 8.6],
    [-11.4, -28., 8., 8.6],
    [-2.8, -28., 8., 8.6],
    [5.8, -28., 8., 8.6],
    [14., -28., 7., 8.6],
    [-20., 13.4, 8., 8.6],
    [-11.4, 13.4, 8., 8.6],
    [-2.8, 13.4, 8., 8.6],
    [5.8, 13.4, 8., 8.6],
    [14.2, 13.4, 7., 8.6],
    [30.4, 10.6, 11., 12.],
    [41.6, 9.6, 9., 10.],
    [30.4, -20., 11., 12.],
    [41.6, -19.4, 9., 10.],
    [-29., -14., 9., 8.],
    [-29., -4., 9., 8.],
    [-29., 5.6, 9., 8.],
];
/// The baths: rooms `[x, z, l, w]`, the coldest first.
const BATHS: [[f32; 4]; 5] = [
    [-38., -32., 13., 13.],
    [-49., -31., 7., 14.],
    [-57., -38., 7., 6.],
    [-57., -30.6, 7., 6.],
    [-57., -23.4, 7., 6.],
];

pub(super) fn villa(s: &mut Site) {
    match s.phase {
        Some("villa") => whole(s),
        Some("village") => {
            broken(s, 2.2);
            s.houses([-6., 0., 100., 60.], LOW, 15., 3., |p| {
                spread((p.x + 90.) as usize) > 0.35
            });
        }
        Some("glass") => {
            broken(s, 1.6);
            shelter(s, [206, 214, 210], true);
        }
        _ => {
            broken(s, 1.7);
            shelter(s, COPPER, false);
        }
    }
}

fn floors(s: &mut Site) {
    let tone = |i: usize| [TAN, SEA, RED_CLAY][i % 3];
    let lay = |s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4]| {
        s.block(c, [x, z, l - 0.6, w - 0.6], 0., LOW);
    };
    for (i, r) in ROOMS.into_iter().chain(BATHS).enumerate() {
        lay(s, tone(i), r);
    }
    lay(s, TAN, HUNT);
    lay(s, MARBLE, HALL);
    lay(s, RED_CLAY, DINING);
    // Hunters, ox-carts and ships down the corridor.
    let [x, z, _, w] = HUNT;
    for i in 0..s.steps(24, 12, 0) {
        let v = z + w * ((i as f32 + 0.5) / 24. - 0.5);
        let c = [SEA, RED_CLAY, GRASS][i % 3];
        let at = [x + 1.6 * (spread(i) - 0.5), v, 1.4 + spread(i + 3), 1.];
        s.block(c, at, LOW, LOW + 0.03);
    }
    // The walk round the garden, its floor set with heads of beasts in wreaths.
    let [x, z, l, w] = COURT;
    for side in [-1., 1.] {
        s.block(TAN, [x, z + side * (0.5 * w - 2.), l, 4.], 0., LOW);
        s.block(TAN, [x + side * (0.5 * l - 2.), z, 4., w - 8.], 0., LOW);
        for i in 0..s.steps(12, 6, 0) {
            let u = x + l * ((i as f32 + 0.5) / 12. - 0.5);
            let at = [u, z + side * (0.5 * w - 2.), 1.6, 1.6];
            s.block([SEA, RED_CLAY][i % 2], at, LOW, LOW + 0.03);
        }
    }
    s.block(GRASS, [x, z, l - 8., w - 8.], 0., 0.61);
    let c = if s.phase == Some("village") {
        WORN
    } else {
        WATER
    };
    s.block(MARBLE, [x, z, 17., 6.4], 0., LOW + 0.5);
    s.block(c, [x, z, 16., 5.4], LOW + 0.5, LOW + 0.54);
}

/// The garden's columns, or their stumps.
fn columns(s: &mut Site, share: f32) {
    let [x, z, l, w] = COURT;
    let (a, b) = (0.5 * l - 4., 0.5 * w - 4.);
    for side in [-1., 1.] {
        let ends = [-a, a].map(|u| Vec2::new(x + u, z + side * b));
        s.row(MARBLE, ends, 10, LOW, [0.3, 4.6], share);
        let ends = [-b + 3., b - 3.].map(|v| Vec2::new(x + side * a, z + v));
        s.row(MARBLE, ends, 7, LOW, [0.3, 4.6], share);
    }
}

fn whole(s: &mut Site) {
    floors(s);
    columns(s, 1.);
    let tiled = |s: &mut Site, [x, z, l, w]: [f32; 4], y: f32| {
        // Ridges run along each room's longer side.
        let turn = if w > l { 0.5 * PI } else { 0. };
        let (a, b) = if w > l { (w, l) } else { (l, w) };
        s.placed(Vec2::new(x, z), turn, |s| {
            s.gable(STONE, [0., 0., a - 0.2, b - 0.2], y, 0.2 * b - 0.1);
            s.with_finish(Finish::RoofTile, |s| {
                s.gable(CLAY_TILE, [0., 0., a + 0.5, b + 0.8], y + 0.04, 0.2 * b);
            });
        });
    };
    let c = STONE;
    s.with_finish(Finish::Stone, |s| {
        for (i, r) in ROOMS.into_iter().enumerate() {
            // Doors look on the court.
            let mut doors = [NONE; 4];
            doors[if i < 5 {
                3
            } else if i < 10 {
                2
            } else if i < 14 {
                0
            } else {
                1
            }] = [1.6, 2.6];
            s.room(c, r, 0.6, [0., LOW + 4.4], doors);
            tiled(s, r, LOW + 4.4);
        }
        // The walk's sloping roof, on its columns.
        let [x, z, l, w] = COURT;
        for side in [-1., 1.] {
            s.block(
                MARBLE,
                [x, z + side * (0.5 * w - 4.), l - 7.4, 0.6],
                LOW + 4.6,
                LOW + 5.1,
            );
            s.block(
                MARBLE,
                [x + side * (0.5 * l - 4.), z, 0.6, w - 8.6],
                LOW + 4.6,
                LOW + 5.1,
            );
        }
        s.with_finish(Finish::RoofTile, |s| {
            for side in [-1., 1.] {
                s.block(
                    CLAY_TILE,
                    [x, z + side * (0.5 * w - 1.9), l, 4.6],
                    LOW + 5.1,
                    LOW + 5.4,
                );
                let at = [x + side * (0.5 * l - 1.9), z, 4.6, w - 8.4];
                s.block(CLAY_TILE, at, LOW + 5.1, LOW + 5.4);
            }
        });
        // The corridor opens on the court by an arcade, with a round end each way.
        let [x, z, l, w] = HUNT;
        s.room(
            c,
            HUNT,
            0.6,
            [0., LOW + 6.],
            [[5., 4.4], [6., 5.], NONE, NONE],
        );
        tiled(s, HUNT, LOW + 6.);
        for side in [-1., 1.] {
            s.placed(Vec2::new(x, z + side * 0.5 * w), side * 0.5 * PI, |s| {
                s.apse(c, Vec2::ZERO, 0.5 * l, LOW + 5.);
            });
        }
        // The great hall, its floor of coloured marbles.
        let [x, z, l, w] = HALL;
        s.room(
            c,
            HALL,
            0.9,
            [0., LOW + 11.],
            [[7., 8.], [9.4, 8.], NONE, NONE],
        );
        for v in [-1.7, 1.7] {
            s.smooth_column(
                RED_GRANITE,
                Vec2::new(x - 0.5 * l + 0.4, z + v),
                LOW,
                [0.45, 7.4],
            );
        }
        tiled(s, HALL, LOW + 11.);
        s.apse(c, Vec2::new(x + 0.5 * l - 0.5, z), 6., LOW + 9.);
        for side in [-1., 1.] {
            for i in 0..5 {
                let line = arch(1.8, 3.6, false, s.steps(4, 2, 1));
                let at = Vec3::new(x + 5.4 * (i as f32 - 2.), LOW + 6., z + side * 0.5 * w);
                s.relief(DARK, at, Vec2::Y * side, &line, 0.05);
            }
        }
        // The dining room, square in the middle.
        let [x, z, l, _] = DINING;
        let way = [8., 5.4];
        s.room(c, DINING, 0.8, [0., LOW + 7.6], [way, way, NONE, way]);
        s.with_finish(Finish::RoofTile, |s| {
            s.taper(
                CLAY_TILE,
                [x, z, l + 1., l + 1.],
                LOW + 7.6,
                LOW + 10.4,
                [0.2, 0.2],
            );
        });
        for (out, turn) in [(Vec2::X, 0.), (Vec2::Y, 0.5 * PI)] {
            s.placed(Vec2::new(x, z) + out * (0.5 * l - 0.4), turn, |s| {
                s.apse(c, Vec2::ZERO, 5.2, LOW + 5.6);
            });
        }
        oval(s, 1.);
        baths(s);
    });
    gate(s, true);
}
const RED_GRANITE: Colour = [168, 112, 100];

/// The court with curved walks before the dining room.
fn oval(s: &mut Site, share: f32) {
    let [x, z, l, w] = OVAL;
    s.block(PATCH, [x, z, l, w], 0., LOW - 0.02);
    let n = 9;
    for side in [-1., 1.] {
        for i in 0..n {
            let u = i as f32 / (n - 1) as f32 - 0.5;
            let p = Vec2::new(x + u * (l - 3.), z + side * (0.5 * w - 1. - 11. * u * u));
            if share >= 1. {
                s.smooth_column(MARBLE, p, LOW, [0.26, 3.8]);
            } else {
                s.stump(WORN, p, LOW, [0.26, 3.8], share * spread(i));
            }
        }
        let c = if share >= 1. { STONE } else { WORN_STONE };
        let top = if share >= 1. { LOW + 4.6 } else { LOW + 1.2 };
        s.block(c, [x, z + side * (0.5 * w + 0.6), l, 0.6], 0., top);
    }
}

fn baths(s: &mut Site) {
    let c = STONE;
    let [x, z, l, _] = BATHS[0];
    // The cold room, eight-sided inside, under a dome.
    s.room(
        c,
        BATHS[0],
        0.8,
        [0., LOW + 6.4],
        [[1.8, 3.], [1.8, 3.], NONE, NONE],
    );
    s.block(c, [x, z, l, l], LOW + 6.4, LOW + 6.8);
    s.dome_on(PLASTER, [x, z], LOW + 6.8, 5.6, 3.6);
    for out in [Vec2::Y, Vec2::NEG_Y] {
        s.placed(
            Vec2::new(x, z) + out * (0.5 * l - 0.4),
            out.to_angle(),
            |s| {
                s.apse(c, Vec2::ZERO, 3.4, LOW + 4.6);
            },
        );
    }
    for (i, r) in BATHS.into_iter().enumerate().skip(1) {
        let h = LOW + 4.6;
        s.room(c, r, 0.6, [0., h], [NONE, [1.4, 2.4], NONE, NONE]);
        let [x, z, l, w] = r;
        s.block(PLASTER, [x, z, l, w], h, h + 0.4);
        if i > 1 {
            s.apse(c, Vec2::new(x - 0.5 * l + 0.4, z), 0.01 + 0.3, 0.7);
            s.dome_on(PLASTER, [x, z], h + 0.4, 2.8, 1.8);
        } else {
            s.placed(Vec2::new(x, z), 0.5 * PI, |s| {
                s.half_barrel([0., 0., w, l], h + 0.4);
            });
        }
    }
}

/// The gate of three arches with a fountain in its court.
fn gate(s: &mut Site, whole: bool) {
    let (c, hi) = if whole {
        (STONE, 7.)
    } else {
        (WORN_STONE, 2.6)
    };
    let p = Vec2::new(-32., 40.);
    s.placed(p, 0.5 * PI, |s| {
        if whole {
            let ways = [[-5., 2.4, 3.6], [0., 3.6, 5.], [5., 2.4, 3.6]];
            s.gateway(c, Vec2::ZERO, [0., hi], [16., 2.4], &ways);
        } else {
            for u in [-7.2, -2.8, 2.8, 7.2] {
                s.block(c, [0., u, 2.4, 1.8], 0., hi + spread(u as usize + 9));
            }
        }
    });
    s.block(PATCH, [-33., 26., 18., 20.], 0., LOW - 0.03);
    let share = if whole { 1. } else { 0.3 };
    for side in [-1., 1.] {
        let ends = [18., 34.].map(|z| Vec2::new(-33. + side * 7.6, z));
        s.row(MARBLE, ends, 6, LOW, [0.28, 4.], share);
    }
}

/// The walls left standing, some `mean` metres high, round the floors.
fn broken(s: &mut Site, mean: f32) {
    if s.phase == Some("village") {
        // Trodden ground, worn out toward the fields.
        let line: Vec<_> = (0..24)
            .map(|i| {
                let out = radial(i, 24);
                let share = 0.86 + 0.14 * spread(i);
                Vec2::new(-3. + 59. * share * out.x, 42. * share * out.y)
            })
            .collect();
        s.polygon(EARTH, &line, 0., 0.6);
    }
    floors(s);
    columns(s, 0.7);
    s.with_finish(Finish::Stone, |s| {
        for r in ROOMS.into_iter().chain(BATHS) {
            s.rooms_broken(WORN_STONE, r, 0.6, LOW + mean);
        }
        s.rooms_broken(WORN_STONE, HUNT, 0.6, LOW + mean);
        s.rooms_broken(WORN_STONE, HALL, 0.9, LOW + 1.8 * mean);
        s.rooms_broken(WORN_STONE, DINING, 0.8, LOW + 1.3 * mean);
        let n = s.steps(12, 8, 5);
        for (p, r, a) in [
            (Vec2::new(HALL[0] + 15., HALL[1]), 6., 0.),
            (Vec2::new(DINING[0] + 6., DINING[1]), 5., 0.),
            (Vec2::new(DINING[0], DINING[1] + 6.), 5., 0.5),
            (Vec2::new(HUNT[0], HUNT[1] - 32.), 2.4, -0.5),
            (Vec2::new(HUNT[0], HUNT[1] + 32.), 2.4, 0.5),
        ] {
            let ends = [(a - 0.5) * PI, (a + 0.5) * PI];
            s.bow(WORN_STONE, p, [r, 0.7], ends, n, [0., LOW + mean]);
        }
        oval(s, 0.5);
    });
    gate(s, false);
}

/// Today's cover: long roofs on light walls over the rooms, the garden left open.
fn shelter(s: &mut Site, c: Colour, glass: bool) {
    let lid = |s: &mut Site, [x, z, l, w]: [f32; 4], y: f32| {
        let turn = if w > l { 0.5 * PI } else { 0. };
        let (a, b) = if w > l { (w, l) } else { (l, w) };
        s.placed(Vec2::new(x, z), turn, |s| {
            let n = (a / 5.).ceil() as usize;
            for side in [-1., 1.] {
                for i in 0..=n {
                    let u = a * (i as f32 / n as f32 - 0.5);
                    s.beam(
                        if glass { STEEL } else { TIMBER },
                        Vec3::new(u, 0., side * 0.5 * b),
                        Vec3::new(u, y, side * 0.5 * b),
                        0.09,
                    );
                }
                if !glass {
                    s.block(PLASTER, [0., side * 0.5 * b, a, 0.1], 2.9, y);
                }
            }
            s.gable(
                c,
                [0., 0., a + 0.8, b + 1.2],
                y,
                if glass { 0.8 } else { 0.17 * b },
            );
        });
    };
    lid(s, [-3.4, -28., 43., 10.], 5.4);
    lid(s, [-3.4, 13.4, 43., 10.], 5.4);
    lid(s, HUNT, 6.6);
    lid(s, [36., 11., 22., 13.], 5.6);
    lid(s, [36., -20., 22., 13.], 5.6);
    lid(s, [-29., -4., 10., 30.], 5.2);
    lid(s, [HALL[0] + 3., HALL[1], 37., 17.], 9.);
    lid(s, [DINING[0], DINING[1], 24., 24.], 7.4);
    lid(s, [-48., -31., 27., 17.], 6.2);
}

impl Site<'_> {
    /// A plastered barrel roof over `[x, z, l, w]`, along `x`.
    fn half_barrel(&mut self, [x, z, l, w]: [f32; 4], y: f32) {
        let n = self.steps(8, 5, 3);
        for i in 0..n {
            let on = |i: usize| {
                let (sin, cos) = (PI * i as f32 / n as f32).sin_cos();
                (0.5 * w * cos, 0.5 * w * sin)
            };
            let ((a, ya), (b, yb)) = (on(i), on(i + 1));
            let hi = ya.max(yb).max(0.2);
            self.block(
                PLASTER,
                [x, z + 0.5 * (a + b), l, (a - b).abs().max(0.2)],
                y,
                y + hi,
            );
        }
    }
}
