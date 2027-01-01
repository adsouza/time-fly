//! St George's at Voroneț, built in four months of 1488 and painted outside from top to toe in 1547, on
//! a blue that has its own name. `+x` is east, where the altar is.
use super::*;

const BLUE: Colour = [62, 98, 146];
const OCHRE: Colour = [196, 158, 96];
const RED: Colour = [154, 74, 58];
const GREEN: Colour = [98, 128, 92];
const STONE: Colour = [196, 188, 168];

/// Half the width of the walls, and how high they are.
const HALF: f32 = 4.4;
const WALL: f32 = 8.6;

pub(super) fn church(s: &mut Site) {
    let painted = s.phase.unwrap_or("now") == "now";
    s.polygon(
        GRASS,
        &[
            Vec2::new(-28., -26.),
            Vec2::new(40., -26.),
            Vec2::new(40., 28.),
            Vec2::new(-28., 28.),
        ],
        0.,
        0.62,
    );
    s.block(FLAGS, [-1., 0., 36., 15.], 0., LOW + 0.02);
    let west = if painted { -15. } else { -9.6 };
    let wall = if painted { BLUE } else { LIME };
    let east = 9.4;
    s.block(
        STONE,
        [0.5 * (west + east), 0., east - west + 0.6, 2. * HALF + 0.6],
        0.,
        1.5,
    );
    s.block(
        wall,
        [0.5 * (west + east), 0., east - west, 2. * HALF],
        1.4,
        WALL,
    );
    // Three round apses: east, north and south.
    for (p, r) in [
        (Vec2::new(east, 0.), 3.7),
        (Vec2::new(3., -HALF), 2.9),
        (Vec2::new(3., HALF), 2.9),
    ] {
        s.post(STONE, p, &[(r + 0.3, 0.), (r + 0.3, 1.5)], 12);
        s.post(wall, p, &[(r, 1.4), (r, WALL)], 12);
    }
    for (x, z) in [(-1.6, 1.), (-1.6, -1.), (7.2, 1.), (7.2, -1.)] {
        s.taper(STONE, [x, z * (HALF + 0.7), 1.2, 1.6], 0., 6.6, [1.2, 0.4]);
    }
    if painted {
        pictures(s, west);
    } else {
        discs(s, west, east);
    }
    roof(s, west, east);
    belfry(s);
    yard(s);
}

/// Rows of enamelled discs under the eaves, before the painters came.
fn discs(s: &mut Site, west: f32, east: f32) {
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for (i, u) in bays(east - west - 1., 14).enumerate() {
            let x = 0.5 * (west + east) + u;
            if (x - 3.).abs() < 3.1 {
                continue;
            }
            let at = point(Vec2::new(x, side * (HALF + 0.05)), 7.7);
            s.medal([OCHRE, GREEN, TIMBER][i % 3], at, v, 0.28);
        }
    }
    let v = Vec2::NEG_X;
    s.light(OAK, Vec3::new(west - 0.06, LOW, 0.), v, [1.6, 2.8], true);
}

/// The Last Judgement on the west wall, and rows of saints on all the others.
fn pictures(s: &mut Site, west: f32) {
    let v = Vec2::NEG_X;
    let x = west - 0.04;
    // The frame, the river of fire from the throne down to the right, and four rows of people.
    for (y, h) in [
        (1.6, 0.14),
        (3.2, 0.12),
        (4.8, 0.12),
        (6.4, 0.12),
        (8.3, 0.2),
    ] {
        s.square_pane(RED, Vec3::new(x, y, 0.), v, [2. * HALF - 0.4, h]);
    }
    for i in 0..5 {
        let t = i as f32 / 5.;
        let at = Vec3::new(x - 0.03, 6.2 - 0.98 * i as f32 - 1., -0.6 - 2.8 * t);
        s.square_pane(RED, at, v, [0.6 + 0.5 * t, 1.05]);
    }
    s.medal(GOLD, Vec3::new(x - 0.05, 7.3, 0.), v, 0.75);
    let robes = [OCHRE, LIME, RED, GREEN, GOLD];
    if s.near() {
        for row in 0..4 {
            for (i, u) in bays(2. * HALF - 0.8, 15).enumerate() {
                let y = 1.9 + 1.6 * row as f32;
                if (i as i32 - 7).abs() < 2 && row == 3 {
                    continue;
                }
                saint(s, robes[(i * 2 + row) % 5], Vec3::new(x - 0.06, y, u), v);
            }
        }
        for side in [-1., 1.] {
            let v = Vec2::new(0., side);
            for row in 0..4 {
                for (i, u) in bays(-west - 1.6, 17).enumerate() {
                    let at = Vec3::new(
                        0.5 * west - 0.4 + u,
                        1.9 + 1.6 * row as f32,
                        side * (HALF + 0.05),
                    );
                    saint(s, robes[(i * 3 + row) % 5], at, v);
                }
            }
        }
        apse_saints(s, Vec2::new(9.4, 0.), 3.7, 0.);
        for side in [-1., 1.] {
            apse_saints(
                s,
                Vec2::new(3., side * HALF),
                2.9,
                side * 0.5 * std::f32::consts::PI,
            );
        }
    }
    for side in [-1., 1.] {
        let at = Vec3::new(west + 2.4, LOW, side * (HALF + 0.09));
        s.light(OAK, at, Vec2::new(0., side), [1.4, 2.6], true);
    }
}

/// Saints all round an apse whose middle looks along `turn`.
fn apse_saints(s: &mut Site, p: Vec2, r: f32, turn: f32) {
    let robes = [OCHRE, LIME, RED, GREEN];
    for row in 0..4 {
        for i in 0..12 {
            // One saint on each of the wall's flat sides that looks outward.
            let a = std::f32::consts::TAU * (i as f32 + 0.5) / 12.;
            let v = Vec2::from_angle(a);
            if v.dot(Vec2::from_angle(turn)) < 0.2 {
                continue;
            }
            let near = r * (std::f32::consts::PI / 12.).cos() + 0.05;
            for u in [-0.4, 0.4] {
                let at = p + v * near + v.perp() * u;
                saint(
                    s,
                    robes[(i + row) % 4],
                    point(at, 1.9 + 1.6 * row as f32),
                    v,
                );
            }
        }
    }
}

fn saint(s: &mut Site, robe: Colour, at: Vec3, v: Vec2) {
    s.square_pane(robe, at, v, [0.3, 0.9]);
    s.medal(GOLD, at + Vec3::Y * 1.05, v, 0.2);
}

/// A steep roof of shingles with wide eaves, and the round tower on its two stars.
fn roof(s: &mut Site, west: f32, east: f32) {
    s.with_finish(Finish::Timber, |s| {
        let [l, x] = [east - west, 0.5 * (west + east)];
        s.taper(
            SHINGLES,
            [x, 0., l + 3.4, 2. * HALF + 3.6],
            WALL - 0.4,
            14.8,
            [l - 5., 0.3],
        );
        for (p, r) in [
            (Vec2::new(east, 0.), 5.3),
            (Vec2::new(3., -HALF), 4.4),
            (Vec2::new(3., HALF), 4.4),
        ] {
            s.steep(SHINGLES, p, [r, WALL - 0.4, 13.4], 12);
        }
        let p = Vec2::new(3., 0.);
        s.steep(SHINGLES, p, [3.7, 19.6, 26.4], 12);
    });
    let p = Vec2::new(3., 0.);
    let skin = if west < -12. { BLUE } else { LIME };
    s.block(LIME, [p.x, p.y, 4.6, 4.6], 11., 14.6);
    s.placed(p, 0.25 * std::f32::consts::PI, |s| {
        s.block(LIME, [0., 0., 4., 4.], 13., 15.4);
    });
    s.post(skin, p, &[(1.75, 15.), (1.75, 19.8)], 16);
    for i in 0..8 {
        let v = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (i as f32 + 0.25));
        s.light(PANE, point(p + v * 1.74, 16.), v, [0.5, 2.6], false);
    }
    cross(s, p, 26.2, 1.8);
    cross(s, Vec2::new(west + 3., 0.), 14.6, 1.2);
}

/// The bell tower at the yard's wall, over its gate.
fn belfry(s: &mut Site) {
    let q = Vec2::new(31.8, 17.3);
    s.with_finish(Finish::Stone, |s| {
        s.block(STONE, [q.x, q.y, 7.6, 7.6], 0., 11.6);
    });
    s.with_finish(Finish::Timber, |s| {
        s.taper(SHINGLES, [q.x, q.y, 9.6, 9.6], 11.4, 17.6, [0.3, 0.3]);
    });
    for v in SIDES {
        s.light(DARK, point(q + v * 3.85, 7.6), v, [1.6, 2.8], true);
    }
    s.light(
        OAK,
        point(q - Vec2::X * 3.86, LOW),
        Vec2::NEG_X,
        [2.2, 3.4],
        false,
    );
    cross(s, q, 17.4, 1.4);
}

fn yard(s: &mut Site) {
    let line = [
        Vec2::new(-28., -26.),
        Vec2::new(40., -26.),
        Vec2::new(40., 28.),
        Vec2::new(-28., 28.),
    ];
    s.with_finish(Finish::Stone, |s| {
        ringed(s, STONE, &line, [0., 2.8], 0.9, false)
    });
    s.with_finish(Finish::Timber, |s| {
        for i in 0..4 {
            let [a, b] = [line[i], line[(i + 1) % 4]];
            s.strip(SHINGLES, [a, b], [2.8, 3.1], 1.6);
        }
    });
    for (i, p) in [(-20., -18.), (22., -19.), (-19., 20.), (12., 21.)]
        .iter()
        .enumerate()
    {
        tree(s, Vec2::from(*p), 8. + (i % 3) as f32, i);
    }
}
