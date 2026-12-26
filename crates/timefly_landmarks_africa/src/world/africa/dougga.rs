//! Dougga's Capitol, the temple of Jupiter, Juno and Minerva, with the forum beside it. `+x` runs
//! south, the way its porch faces, and `+z` west.
use super::*;

const STONE: Colour = [212, 180, 124];
const WORN_STONE: Colour = [184, 152, 104];
const PAVING: Colour = [176, 164, 138];
/// The Capitol's middle along `z`.
const Z: f32 = -17.;
/// The floor, up two flights of nine and eleven steps.
const FLOOR: f32 = 3.5;
/// Fluted columns 8 m high.
const COLUMN: [f32; 2] = [0.5, 8.];
const HEAD: f32 = FLOOR + COLUMN[1];
const EAVES: f32 = HEAD + 1.4;
/// The point of the gable.
const TOP: f32 = EAVES + 2.6;
/// The forum's middle and size.
const FORUM: [f32; 4] = [1., 13., 38.5, 24.];

pub(super) fn capitol(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        temple(s);
        forum(s);
        match s.phase {
            Some("fort") => fort(s, 7.5, false),
            Some("ruin") => {
                fort(s, 3., true);
                let n = s.steps(50, 24, 8);
                s.strewn(WORN_STONE, [2., 4., 46., 44.], 0., n, 1.1);
            }
            Some("now") => fort(s, 2., true),
            _ => {}
        }
    });
    if s.phase == Some("ruin") {
        // Villagers lived among the ruins.
        s.houses([18., -24.5, 14., 7.], 0., 7., 3., |_| true);
        s.houses([2., 10., 24., 12.], 0., 8., 3., |_| true);
    }
}

fn temple(s: &mut Site) {
    let whole = matches!(s.phase, Some("capitol" | "fort"));
    let c = if whole { STONE } else { WORN_STONE };
    // The podium, the steps between its arms, and the platform before them.
    s.block(c, [-4., Z, 16., 14.4], 0., FLOOR);
    s.climb(c, Vec3::new(9.4, 1.6, Z), Vec3::new(4., FLOOR, Z), 12.4, 0.);
    s.climb(c, Vec3::new(13., 0., Z), Vec3::new(9.4, 1.6, Z), 15., 0.);
    for side in [-1., 1.] {
        s.block(c, [6.2, Z + side * 6.7, 4.6, 1.], 0., FLOOR);
    }
    // Rubble walls between uprights of dressed stone, and the door's tall frame.
    let hall = [-5., Z, 13.4, 13.4];
    let wall = if whole { EAVES } else { FLOOR + 7.6 };
    s.room(c, hall, 0.8, [FLOOR, wall], [NONE, [4.4, 6.6], NONE, NONE]);
    if s.near() {
        for side in [-1., 1.] {
            for i in 0..6 {
                let x = -11.2 + 2.48 * i as f32;
                let at = [x, Z + side * 6.72, 0.5, 0.12];
                s.block(PATCH, at, FLOOR, wall - 0.3);
            }
        }
    }
    // Three niches for the three gods at the back.
    for (z, w, h) in [(-4., 2., 3.), (0., 3., 5.), (4., 2., 3.)] {
        let line = arch(w, h, false, s.steps(6, 4, 2));
        s.relief(
            DARK,
            Vec3::new(-10.9, FLOOR + 1.6, Z + z),
            Vec2::X,
            &line,
            0.05,
        );
    }
    let (x, half) = (3., 5.9);
    for z in [-half, -half / 3., half / 3., half] {
        let p = Vec2::new(x, Z + z);
        s.order_column(STONE, Order::Corinthian, p, FLOOR, COLUMN, 1.);
    }
    for side in [-1., 1.] {
        s.block(c, [0.2, Z + side * half, 6.8, 1.], HEAD, EAVES);
    }
    s.block(STONE, [x, Z, 1.1, 13.4], HEAD, EAVES);
    // The gable over the porch, where an eagle carries the emperor to heaven.
    let gable = [
        Vec2::new(Z - 7., EAVES),
        Vec2::new(Z + 7., EAVES),
        Vec2::new(Z, TOP),
    ];
    crate::parts::slab(s.m.part(STONE), x - 0.5, x + 0.5, &gable);
    for i in 0..5 {
        let z = 2.8 * (i as f32 - 2.);
        let h = (TOP - EAVES) * (1. - z.abs() / 7.);
        s.m.collide(Vec3::new(x, EAVES + 0.5 * h, Z + z), Vec3::new(1., h, 2.8));
    }
    if s.near() {
        let at = Vec3::new(x + 0.5, EAVES + 0.4, Z);
        let eagle = [
            [0., 0.],
            [0.35, 0.4],
            [1.9, 0.5],
            [1.5, 0.9],
            [0.3, 1.],
            [0., 1.6],
            [-0.3, 1.],
            [-1.5, 0.9],
            [-1.9, 0.5],
            [-0.35, 0.4],
        ]
        .map(Vec2::from);
        s.relief(PATCH, at, Vec2::X, &eagle, 0.14);
    }
    if whole {
        s.block(c, [-4.3, Z, 14., 13.4], EAVES - 0.2, EAVES);
        s.with_finish(Finish::RoofTile, |s| {
            s.gable(CLAY_TILE, [-4.7, Z, 14.2, 14.4], EAVES, TOP - EAVES - 0.1);
        });
    }
}

/// The forum's paved floor, and the columns of coloured marble round three of its sides.
fn forum(s: &mut Site) {
    let [x, z, l, w] = FORUM;
    s.block(PAVING, [x, z, l, w], 0., 0.62);
    let share = match s.phase {
        Some("capitol") => 1.,
        Some("fort") => 0.6,
        Some("ruin") => 0.1,
        _ => 0.35,
    };
    let (a, b) = (0.5 * l - 3.6, 0.5 * w - 3.6);
    let at = |u: f32, v: f32| Vec2::new(x + u, z + v);
    let size = [0.28, 4.4];
    let red: Colour = [186, 118, 92];
    s.row(red, [at(-a, b), at(a, b)], 13, 0.62, size, share);
    s.row(red, [at(-a, -b), at(-a, b - 2.6)], 6, 0.62, size, share);
    s.row(red, [at(a, -b), at(a, b - 2.6)], 6, 0.62, size, share);
    if share < 1. {
        return;
    }
    s.block(MARBLE, [x, z + b, 2. * a + 0.7, 0.7], 5.02, 5.7);
    s.with_finish(Finish::RoofTile, |s| {
        s.block(CLAY_TILE, [x, z + b + 1.8, l, 4.4], 5.7, 6.);
    });
    s.block(PLASTER, [x, z + 0.5 * w - 0.3, l, 0.6], 0.62, 5.7);
    for side in [-1., 1.] {
        s.block(MARBLE, [x + side * a, z, 0.7, 2. * b], 5.02, 5.7);
        s.with_finish(Finish::RoofTile, |s| {
            let at = [x + side * (a + 1.8), z - 1.8, 4.4, w - 3.8];
            s.block(CLAY_TILE, at, 5.7, 6.);
        });
        s.block(
            PLASTER,
            [x + side * (0.5 * l - 0.3), z, 0.6, w - 1.2],
            0.62,
            5.7,
        );
    }
}

/// The wall the Byzantines threw round temple and forum, out of the town's own stones.
fn fort(s: &mut Site, h: f32, broken: bool) {
    let c = WORN_STONE;
    let [l, w] = [50., 56.];
    for side in [-1., 1.] {
        for at in [
            [0., side * 0.5 * (w - 2.2), l, 2.2],
            [side * 0.5 * (l - 2.2), 0., 2.2, w - 4.4],
        ] {
            if broken {
                s.broken(c, at, 0., h);
            } else {
                s.block(c, at, 0., h);
                s.teeth(c, at, h, 2.6);
            }
        }
    }
    if !broken {
        // Two towers, on the north and the south.
        for (x, z) in [(-21.5, -2.), (21.5, 4.)] {
            s.block(c, [x, z, 7., 7.], 0., h + 3.);
            s.teeth(c, [x, z, 7., 7.], h + 3., 2.4);
        }
    }
}
