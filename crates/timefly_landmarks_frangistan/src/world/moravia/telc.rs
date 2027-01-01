//! One side of the long square at Telč. When Zacharias of Hradec put arcades and gables on it all, no two
//! neighbours chose the same ones. `+x` runs along the row, `+z` looks out over the square.
use super::*;

/// Each house's width, colour, trim, height of its walls, and the kind of its gable.
const HOUSES: [(f32, Colour, Colour, f32, usize); 11] = [
    (8.6, [238, 214, 160], [250, 244, 226], 10.4, 0),
    (8.4, [214, 170, 150], [248, 238, 222], 10., 1),
    (8., [232, 226, 210], [188, 152, 120], 9.6, 2),
    (8.2, [206, 214, 178], [248, 244, 230], 10.6, 0),
    (9.2, [240, 206, 176], [250, 246, 234], 10.2, 3),
    (9.2, [198, 210, 218], [246, 246, 240], 9.8, 0),
    (5.4, [244, 230, 186], [196, 140, 104], 9.4, 1),
    (5.4, [226, 188, 180], [250, 242, 230], 10., 2),
    (8., [236, 232, 220], [140, 96, 74], 10.8, 3),
    (5.6, [214, 196, 226], [248, 244, 240], 9.6, 0),
    (14., [240, 220, 170], [250, 246, 232], 10.6, 1),
];

pub(super) fn square(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let total: f32 = HOUSES.iter().map(|h| h.0).sum();
    s.block([186, 180, 166], [0., 14., total + 6., 30.], 0., LOW);
    let mut x = -0.5 * total;
    for (i, (wide, wall, trim, top, kind)) in HOUSES.into_iter().enumerate() {
        let mid = Vec2::new(x + 0.5 * wide, 0.);
        x += wide;
        s.placed(mid, 0., |s| {
            s.with_finish(Finish::Plaster, |s| match phase {
                "gothic" => plain(s, wide, top - 1.5, i),
                "renaissance" => {
                    house(s, wide, [wall, trim], top, if kind == 0 { 2 } else { kind })
                }
                _ => house(s, wide, [wall, trim], top, kind),
            });
        });
    }
    if phase == "now" {
        lady(s);
    }
}

/// The older houses: a wooden front room over the street and a steep roof of shingles.
fn plain(s: &mut Site, wide: f32, top: f32, i: usize) {
    let c = if i.is_multiple_of(3) {
        OAK
    } else {
        [204, 192, 168]
    };
    s.block(c, [0., -8., wide - 0.3, 16.], 0., top);
    s.taper(
        [112, 92, 74],
        [0., -8., wide - 0.1, 16.6],
        top,
        top + 0.9 * wide,
        [0.2, 15.],
    );
    s.relief(
        OAK,
        Vec3::new(0., top, 0.1),
        Vec2::Y,
        &[
            Vec2::new(-0.48 * wide, 0.),
            Vec2::new(0.48 * wide, 0.),
            Vec2::new(0., 0.82 * wide),
        ],
        0.3,
    );
    for u in bays(wide - 1., 2) {
        s.square_pane(PANE, Vec3::new(u, 5., 0.04), Vec2::Y, [0.9, 1.3]);
    }
    s.light(DARK, Vec3::new(0., LOW, 0.04), Vec2::Y, [2., 2.8], true);
}

fn house(s: &mut Site, wide: f32, [wall, trim]: [Colour; 2], top: f32, kind: usize) {
    s.block(wall, [0., -9., wide, 18.], 0., top);
    let high = 0.62 * wide.min(10.) + 1.6;
    s.taper(
        TILES,
        [0., -9.6, wide, 16.8],
        top,
        top + high - 1.,
        [0.2, 16.8],
    );
    let at = Vec3::new(0., top, -0.25);
    let half = 0.5 * wide;
    match kind {
        0 => curly(s, trim, at, Vec2::Y, [half, high]),
        1 => {
            // Steps, each with a round top.
            for k in 0..4 {
                let w = wide * (1. - 0.26 * k as f32);
                let [lo, hi] = [0.25 * k as f32, 0.25 * (k + 1) as f32];
                s.block(wall, [0., -0.3, w, 0.6], top + lo * high, top + hi * high);
                for side in [-1., 1.] {
                    let p = Vec3::new(side * (0.5 * w - 0.5), top + hi * high - 0.1, 0.02);
                    s.medal(trim, p, Vec2::Y, 0.5);
                }
            }
        }
        2 => {
            // A wall that hides the roof, with swallows' tails on it.
            s.block(wall, [0., -0.3, wide, 0.6], top, top + 0.62 * high);
            for u in bays(wide, (wide / 2.) as usize) {
                let line = [
                    Vec2::new(-0.7, 0.),
                    Vec2::new(0.7, 0.),
                    Vec2::new(0.8, 1.7),
                    Vec2::new(0., 1.),
                    Vec2::new(-0.8, 1.7),
                ];
                let p = Vec3::new(u, top + 0.62 * high, -0.3);
                s.pierced(trim, p, Vec2::X, &line, 0.5);
            }
        }
        _ => {
            let line = [
                Vec2::new(-half, 0.),
                Vec2::new(half, 0.),
                Vec2::new(half, 0.3 * high),
                Vec2::new(0., high),
                Vec2::new(-half, 0.3 * high),
            ];
            standing(s, wall, at, Vec2::Y, &line, 0.6);
            for u in [-0.8, 0., 0.8] {
                let y = top + high * (1. - 0.7 * f32::abs(u));
                s.steep(trim, Vec2::new(u * half, -0.2), [0.35, y - 0.2, y + 1.3], 6);
            }
        }
    }
    s.block(trim, [0., 0.1, wide, 0.5], top - 0.3, top + 0.1);
    // Two or three arches with a walk behind them, and rows of windows.
    let n = ((wide / 3.4).round() as usize).max(1);
    for u in bays(wide - 0.4, n) {
        let w = (wide - 0.4) / n as f32;
        s.light(
            trim,
            Vec3::new(u, LOW, 0.03),
            Vec2::Y,
            [w - 0.2, 3.7],
            false,
        );
        s.light(DARK, Vec3::new(u, LOW, 0.1), Vec2::Y, [w - 0.9, 3.2], false);
        for y in [5.4, 8.] {
            if y + 1.8 < top {
                s.square_pane(trim, Vec3::new(u, y - 0.2, 0.03), Vec2::Y, [1.7, 2.]);
                s.square_pane(PANE, Vec3::new(u, y, 0.09), Vec2::Y, [1.1, 1.6]);
            }
        }
    }
    s.light(
        PANE,
        Vec3::new(0., top + 0.9, 0.08),
        Vec2::Y,
        [0.8, 1.4],
        false,
    );
}

/// The column the townspeople paid for in the 18th century, with a fountain by it.
fn lady(s: &mut Site) {
    const STONE: Colour = [200, 190, 166];
    let p = Vec2::new(-6., 23.);
    s.block(STONE, [p.x, p.y, 6., 6.], 0., 1.);
    s.block(STONE, [p.x, p.y, 3., 3.], 1., 4.);
    s.post(
        STONE,
        p,
        &[(0.62, 4.), (0.5, 11.6), (0.9, 12.2), (0.9, 12.7)],
        10,
    );
    s.figure(STONE, p, 12.7, 2.4);
    s.medal(GOLD, point(p, 15.2), Vec2::Y, 0.5);
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        s.figure(STONE, p + Vec2::new(x, z) * 2.3, 1., 2.);
    }
    let q = Vec2::new(20., 23.);
    let n = s.steps(16, 12, 8);
    s.post(STONE, q, &[(2.8, 0.), (2.8, 1.5)], n);
    s.post(WATER, q, &[(2.4, 0.), (2.4, 1.56)], n);
    s.post(STONE, q, &[(0.5, 1.), (0.4, 3.4)], 8);
    s.figure(STONE, q, 3.4, 1.6);
}
