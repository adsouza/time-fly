//! The Archabbey of Pannonhalma on its hill: a church of 1224, a cloister of 1486, and since 1832 a tower
//! that you can see from three counties, with the library beside it. `+x` is east, where the altar is.
use super::*;

const ASHLAR: Colour = [212, 200, 172];
const CREAM: Colour = [232, 220, 188];
const YELLOW: Colour = [226, 204, 150];

/// The wings that stand now, `[x, z, length, width]`, with how high their eaves are.
const WINGS: [([f32; 4], f32); 9] = [
    ([-14., 3.5, 66., 13.], 12.),
    ([-20.5, -12., 19., 18.], 12.),
    ([12., -13., 12., 18.], 12.),
    ([48.5, 1.5, 19., 13.], 11.),
    ([33.5, 19., 13., 30.], 13.),
    ([32.5, 38., 51., 12.], 14.),
    ([-23., 37.5, 34., 10.], 12.),
    ([-14., 54., 20., 24.], 12.),
    ([-6., 71.5, 60., 11.], 14.),
];

pub(super) fn abbey(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let now = phase == "now";
    let ground = [
        Vec2::new(-52., -82.),
        Vec2::new(28., -82.),
        Vec2::new(62., -10.),
        Vec2::new(62., 88.),
        Vec2::new(-46., 88.),
        Vec2::new(-52., 10.),
    ];
    s.polygon(GRASS, &ground, s.foot(0.), 0.62);
    basilica(s, now);
    if now {
        s.polygon(FLAGS, &ground_front(), 0., LOW + 0.03);
        for (at, top) in WINGS {
            wing(s, at, top, YELLOW);
        }
        for [a, b] in [
            [Vec2::new(19.5, -46.), Vec2::new(-15., -68.5)],
            [Vec2::new(22., -45.), Vec2::new(32., -5.)],
        ] {
            let along = b - a;
            s.placed(0.5 * (a + b), along.y.atan2(along.x), |s| {
                wing(s, [0., 0., along.length(), 11.], 12., CREAM);
            });
        }
        library(s);
        west_tower(s);
    } else {
        old_house(s, phase == "cloister");
    }
}

fn ground_front() -> [Vec2; 4] {
    [
        Vec2::new(-52., -52.),
        Vec2::new(-38., -52.),
        Vec2::new(-38., -4.),
        Vec2::new(-52., -4.),
    ]
}

/// A plain wing with straight windows on every floor and a red roof.
fn wing(s: &mut Site, [x, z, l, w]: [f32; 4], top: f32, wall: Colour) {
    s.block(wall, [x, z, l, w], 0., top);
    s.block(LIME, [x, z, l + 0.5, w + 0.5], top - 0.5, top);
    let roof = 0.36 * l.min(w);
    let cap = if l >= w {
        [l - 0.8 * w, 0.2]
    } else {
        [0.2, w - 0.8 * l]
    };
    s.taper(TILES, [x, z, l + 1., w + 1.], top, top + roof, cap);
    let rows = [[1.6, 2.], [5.4, 2.], [9., 1.8]];
    for v in SIDES {
        let [long, half] = if v.x == 0. {
            [l, 0.5 * w]
        } else {
            [w, 0.5 * l]
        };
        let n = (long / 4.2) as usize;
        let mid = Vec2::new(x, z) + v * (half + 0.05);
        let side = v.perp() * (0.5 * long - 1.);
        if n > 1 {
            panes(s, [mid - side, mid + side], v, &rows, n, 1.3);
        }
    }
}

/// The church: a high nave between lower aisles, and a square choir over its crypt.
fn basilica(s: &mut Site, now: bool) {
    let z = -30.5;
    s.with_finish(Finish::Stone, |s| {
        s.block(ASHLAR, [-13.5, z, 51., 9.6], 0., 17.);
        s.block(ASHLAR, [-15., z, 48., 20.], 0., 9.);
        for side in [-1., 1.] {
            let v = Vec2::new(0., side);
            for u in bays(44., 7) {
                let at = Vec2::new(-15. + u, z + side * 4.85);
                s.light(PANE, point(at, 11.4), v, [1.3, 3.6], true);
                let low = Vec2::new(-15. + u, z + side * 10.05);
                s.light(PANE, point(low, 3.6), v, [1.1, 3.2], true);
                s.block(ASHLAR, [low.x + 3.1, low.y, 1., 1.2], 0., 7.6);
            }
            s.taper(
                TILES,
                [-15., z + side * 7.4, 48.6, 5.8],
                9.,
                11.2,
                [48.6, 0.3],
            );
        }
        for u in [-2.6, 0., 2.6] {
            let at = Vec3::new(12.05, 7., z + u);
            s.light(
                PANE,
                at,
                Vec2::X,
                [1.2, if u == 0. { 7. } else { 5.8 }],
                true,
            );
        }
    });
    s.ridged(TILES, [-13.5, z, 51.8, 10.8], 16.9, 6.);
    if !now {
        // Two short towers flanked the front before the tall one.
        for side in [-1., 1.] {
            let q = [-36., z + side * 7.4, 5.4, 5.4];
            s.with_finish(Finish::Stone, |s| s.block(ASHLAR, q, 0., 20.));
            s.taper(TILES, [q[0], q[1], 6.4, 6.4], 19.9, 26., [0.2, 0.2]);
            for v in SIDES {
                let at = Vec2::new(q[0], q[1]) + v * 2.75;
                s.light(DARK, point(at, 15.6), v, [1.4, 2.8], false);
            }
        }
        s.light(OAK, Vec3::new(-39.1, LOW, z), Vec2::NEG_X, [2.6, 4.4], true);
    }
}

/// The house of the monks in the Middle Ages: a square of low wings round a yard, inside a wall.
fn old_house(s: &mut Site, cloister: bool) {
    for at in [
        [-2.5, 2., 41., 8.],
        [-19., -11.5, 8., 19.],
        [14., -11.5, 8., 19.],
    ] {
        s.with_finish(Finish::Stone, |s| {
            s.block(ASHLAR, at, 0., 7.6);
        });
        s.ridged(TILES, [at[0], at[1], at[2] + 0.8, at[3] + 0.8], 7.5, 4.);
    }
    if cloister {
        // King Matthias's cloister, with a row of pointed arches on each side of the grass.
        for v in SIDES {
            let mid = Vec2::new(-2.5, -11.) + v * Vec2::new(12.4, 8.6);
            let long = if v.x == 0. { 24. } else { 16. };
            for u in bays(long, if v.x == 0. { 6 } else { 4 }) {
                let at = mid - v * 1.2 + v.perp() * u;
                s.light(LIME, point(at, LOW), -v, [2.9, 4.3], true);
                s.light(DARK, point(at - v * 0.06, LOW + 0.5), -v, [2.2, 3.5], true);
            }
        }
    } else {
        s.block(GRASS, [-2.5, -11., 24., 17.], 0., LOW + 0.02);
    }
    let line = [
        Vec2::new(-49., -56.),
        Vec2::new(24., -52.),
        Vec2::new(40., -12.),
        Vec2::new(36., 22.),
        Vec2::new(-44., 20.),
    ];
    s.with_finish(Finish::Stone, |s| {
        ringed(s, ASHLAR, &line, [0., 5.4], 1.4, true);
        for p in line {
            s.post(ASHLAR, p, &[(3., 0.), (3., 8.)], 12);
            s.steep(TILES, p, [3.6, 8., 12.4], 12);
        }
    });
}

/// The library of 1832: a long hall and an oval one, with a round window over its door.
fn library(s: &mut Site) {
    let [x, z] = [-31.5, -66.];
    wing(s, [x, z, 33., 24.], 13., CREAM);
    let v = Vec2::NEG_X;
    s.block(LIME, [x - 16.8, z, 1., 12.], 0., 13.6);
    let line = [Vec2::new(-6.6, 0.), Vec2::new(6.6, 0.), Vec2::new(0., 3.4)];
    s.relief(LIME, Vec3::new(x - 16.4, 13.4, z), v, &line, 1.);
    for u in [-4., 0., 4.] {
        s.light(PANE, Vec3::new(x - 17.36, 2.4, z + u), v, [1.8, 6.], false);
    }
}

/// János Packh's tower of 1832: a square foot with a porch, a square belfry, a round temple and a dome.
fn west_tower(s: &mut Site) {
    let p = Vec2::new(-34.5, -30.5);
    let v = Vec2::NEG_X;
    s.block(CREAM, [p.x, p.y, 13., 13.], 0., 20.);
    s.block(LIME, [p.x, p.y, 14., 14.], 19.2, 20.4);
    s.block(CREAM, [p.x, p.y, 11., 11.], 20.4, 32.);
    s.block(LIME, [p.x, p.y, 12.2, 12.2], 31., 32.2);
    for v in SIDES {
        s.light(DARK, point(p + v * 5.55, 22.8), v, [3., 6.6], false);
        for u in [-4.6, 4.6] {
            let q = p + v * 5.6 + v.perp() * u;
            s.block(LIME, [q.x, q.y, 0.9, 0.9], 20.4, 31.);
        }
        s.medal(LIME, point(p + v * 6.56, 16.), v, 1.3);
        s.medal(DARK, point(p + v * 6.62, 16.), v, 1.05);
    }
    s.post(CREAM, p, &[(3.6, 32.), (3.6, 41.)], 16);
    for i in 0..12 {
        let a = std::f32::consts::TAU * i as f32 / 12.;
        let q = p + 4.7 * Vec2::from_angle(a);
        s.post(LIME, q, &[(0.42, 32.2), (0.36, 40.)], 8);
        let v = Vec2::from_angle(a + std::f32::consts::PI / 12.);
        if i % 2 == 0 {
            s.light(DARK, point(p + v * 3.62, 33.6), v, [1.1, 4.4], false);
        }
    }
    s.post(LIME, p, &[(5.3, 40.), (5.3, 41.2)], 16);
    s.post(
        COPPER,
        p,
        &[
            (4.9, 41.2),
            (4.7, 43.),
            (3.8, 45.2),
            (2.2, 46.8),
            (1.1, 47.3),
        ],
        16,
    );
    s.post(LIME, p, &[(1., 47.2), (1., 49.6)], 8);
    s.post(COPPER, p, &[(1.3, 49.6), (0.9, 50.8), (0.1, 52.)], 8);
    cross(s, p, 51.8, 3.2);
    // The porch: four columns and a gable.
    for u in [-4.2, -1.5, 1.5, 4.2] {
        s.post(LIME, p + Vec2::new(-7.6, u), &[(0.55, 0.), (0.48, 9.)], 10);
    }
    s.block(LIME, [p.x - 7.2, p.y, 2.6, 11.], 9., 10.2);
    let line = [Vec2::new(-5.8, 0.), Vec2::new(5.8, 0.), Vec2::new(0., 2.8)];
    s.relief(LIME, Vec3::new(p.x - 6.4, 10.2, p.y), v, &line, 2.);
    s.light(OAK, Vec3::new(p.x - 6.56, LOW, p.y), v, [2.8, 5.4], false);
}
