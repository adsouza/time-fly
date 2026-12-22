//! Hanoi's St Joseph's Cathedral, One Pillar Pagoda and Long Biên Bridge. The cathedral's and
//! the shrine's plans are OpenStreetMap's.
use super::*;

const GRANITE: Colour = [128, 124, 114];
const WEATHERED: Colour = [98, 95, 88];
const PALE_STONE: Colour = [196, 190, 174];
const STAINED: Colour = [66, 74, 104];
const TIMBER: Colour = [104, 58, 38];
const LACQUER: Colour = [148, 48, 36];
const TILES: Colour = [150, 84, 60];
const RIDGE: Colour = [198, 164, 122];
const POND: Colour = [70, 108, 92];
const LEAF: Colour = [92, 142, 82];
const LOTUS: Colour = [228, 150, 170];
const BRICK_OLD: Colour = [172, 96, 70];
const GOLD: Colour = [220, 176, 84];
const RUST: Colour = [122, 92, 78];
const ASPHALT: Colour = [92, 92, 92];

/// St Joseph's: local `+x` faces the square, east-north-east.
pub(super) fn st_josephs(s: &mut Site) {
    if s.phase == Some("pagoda") {
        bao_thien(s);
        return;
    }
    s.block(PALE_STONE, [0., 0., 72., 32.], 0., 0.7);
    // Nave, aisles and the shallow transept.
    s.block(GRANITE, [0.6, 0., 54., 9.6], 0.7, 15.);
    s.gabled(TILES, [0., 0., 55., 10.4], [15., 19.4]);
    for z in [-7.4, 7.4] {
        s.block(GRANITE, [2.6, z, 50., 5.8], 0.7, 9.6);
        s.taper(TILES, [2.6, z * 0.86, 50.4, 8.], 9.6, 12.2, [50.4, 3.6]);
    }
    s.block(GRANITE, [0.4, 0., 5.8, 21.4], 0.7, 14.);
    s.gabled(TILES, [0.4, 0., 6.4, 22.], [14., 17.4]);
    s.turn(GRANITE, [-26.4, 0.], &[(6., 0.7), (6., 11.)]);
    s.turn(TILES, [-26.4, 0.], &[(6.4, 11.), (0., 15.)]);
    if s.near() {
        for z in [-1., 1.] {
            let aisle = Wall::new([2.6, z * 10.3], [0., z], s.lod);
            for u in bays(50., 9) {
                s.window(
                    [STAINED, PALE_STONE],
                    aisle,
                    Opening::new(u, 1.5, 3., 8., Head::Pointed),
                );
                let u = u + 2.78;
                aisle.rib(s.m.part(WEATHERED), [u - 0.4, u + 0.4], [0.7, 8.6], 0.8);
            }
            let clere = Wall::new([0.6, z * 4.8], [0., z], s.lod);
            for u in bays(52., 9) {
                s.window(
                    [STAINED, PALE_STONE],
                    clere,
                    Opening::new(u, 1.2, 12.4, 14.4, Head::Round),
                );
            }
        }
    }
    west_towers(s);
}

/// The front: two square towers of 31.5 m, flat-topped as Notre-Dame's are, with a gable, a rose
/// and three portals between.
fn west_towers(s: &mut Site) {
    let lod = s.lod;
    for z in [-7.5, 7.5] {
        let tower = [29.6, z, 6.6, 6.];
        s.block(GRANITE, tower, 0.7, 29.4);
        for y in [9.4, 17., 28.8] {
            s.course(WEATHERED, tower, [y, y + 0.6], 0.3);
        }
        for (wall, len) in Wall::sides(tower, lod) {
            for (lo, hi) in [(11., 15.8), (19., 27.4)] {
                for u in [-1.25, 1.25] {
                    s.window(
                        [WEATHERED, PALE_STONE],
                        wall,
                        Opening::new(u, 1.3, lo, hi, Head::Pointed),
                    );
                }
            }
            if s.near() {
                for u in [-0.5 * len, 0.5 * len] {
                    wall.rib(s.m.part(WEATHERED), [u - 0.5, u + 0.5], [0.7, 28.8], 0.45);
                }
            }
            wall.merlons(s.m.part(GRANITE), len, [29.4, 0.9], 0.8, 0.4);
        }
        for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            let c = [29.6 + 3.1 * u, z + 2.8 * v];
            s.roundel(WEATHERED, c, &[(0.45, 29.4), (0.45, 30.2), (0., 31.6)]);
        }
    }
    s.block(GRANITE, [30.6, 0., 3.4, 9.], 0.7, 18.);
    let front = Wall::new([32.3, 0.], [1., 0.], lod);
    front.gable(s.m.part(GRANITE), [0., 9.4], [18., 4.6], 0.);
    s.gabled(TILES, [30., 0., 4.4, 9.4], [18., 22.4]);
    // A cross on the gable.
    s.block(PALE_STONE, [31.8, 0., 0.35, 0.35], 22., 25.6);
    s.block(PALE_STONE, [31.8, 0., 0.35, 1.8], 24., 24.4);
    if !s.near() {
        return;
    }
    let ring = |r: f32, d: f32| -> Vec<Vec3> {
        (0..20)
            .map(|k| Vec2::from_angle(TAU * k as f32 / 20.) * r)
            .map(|p| front.point(p.x, 14. + p.y, d))
            .collect()
    };
    face(s.m.part(PALE_STONE), &ring(2.3, 0.1), Vec3::X);
    face(s.m.part(STAINED), &ring(1.9, 0.2), Vec3::X);
    for k in 0..s.steps(8, 0, 0) {
        let at = Vec2::from_angle(TAU * k as f32 / 8.) * 1.9;
        let [p, q] = [
            front.point(0., 14., 0.25),
            front.point(at.x, 14. + at.y, 0.25),
        ];
        wire(s.m.part(PALE_STONE), p, q, 0.09);
    }
    let door = Opening::new(0., 2.6, 0.7, 6.4, Head::Pointed);
    s.window([TIMBER, PALE_STONE], front, door);
    front.gable(s.m.part(WEATHERED), [0., 4.6], [7.2, 2.4], 0.4);
    for z in [-7.5, 7.5] {
        let side = Wall::new([32.9, z], [1., 0.], lod);
        s.window(
            [TIMBER, PALE_STONE],
            side,
            Opening::new(0., 1.9, 0.7, 5.4, Head::Pointed),
        );
        side.gable(s.m.part(WEATHERED), [0., 3.4], [6., 1.8], 0.4);
    }
}

/// The Báo Thiên pagoda, which stood here from 1057.
fn bao_thien(s: &mut Site) {
    s.block(PALE_STONE, [0., 0., 40., 40.], 0., 0.8);
    s.block(PALE_STONE, [0., 0., 18., 18.], 0.8, 1.8);
    for tier in 0..10 {
        let t = tier as f32;
        let w = 9.6 - 0.66 * t;
        let y = 1.8 + 2.35 * t;
        let body = [0., 0., w, w];
        s.block(BRICK_OLD, body, y, y + 1.75);
        s.taper(
            TILES,
            [0., 0., w + 1.9, w + 1.9],
            y + 1.75,
            y + 2.35,
            [w - 0.3, w - 0.3],
        );
        for (wall, _) in Wall::sides(body, s.lod) {
            s.window(
                [TIMBER, RIDGE],
                wall,
                Opening::new(0., 0.24 * w, y + 0.1, y + 1.4, Head::Round),
            );
        }
    }
    s.roundel(
        GOLD,
        [0., 0.],
        &[(1.1, 25.3), (0.7, 26.2), (0.9, 26.6), (0.1, 28.)],
    );
}

/// One Pillar Pagoda: a small square shrine on brackets that open from a single stone pillar like
/// a lotus from its stalk, in a square pond. Local `-x` is the stair's side.
pub(super) fn one_pillar(s: &mut Site) {
    let ruined = s.phase == Some("ruined");
    s.block(PALE_STONE, [0., 0., 24., 24.], 0., 0.7);
    s.block(POND, [0., 0., 19., 19.], 0., 0.76);
    if s.near() {
        for (wall, len) in Wall::sides([0., 0., 20., 20.], s.lod) {
            let part = s.m.part(BRICK_OLD);
            wall.bar(part, [-len / 2., len / 2.], [0.7, 0.95], [-0.4, 0.]);
            wall.bar(part, [-len / 2., len / 2.], [1.5, 1.7], [-0.4, 0.]);
            for u in bays(len, s.steps(16, 6, 0)) {
                wall.bar(
                    s.m.part(BRICK_OLD),
                    [u - 0.14, u + 0.14],
                    [0.95, 1.5],
                    [-0.34, -0.06],
                );
            }
        }
        lotuses(s);
    }
    let pillar = [0., 0.];
    let head = if ruined { 2.5 } else { 4.8 };
    s.turn(
        PALE_STONE,
        pillar,
        &[(0.95, 0.), (0.95, 0.95), (0.63, 1.), (0.63, head)],
    );
    if !ruined {
        shrine(s);
    }
}

fn lotuses(s: &mut Site) {
    for i in 0..s.steps(26, 8, 0) {
        let a = 2.4 * i as f32;
        let p = Vec2::from_angle(a) * (3.2 + 5.6 * ((i * 7 % 13) as f32 / 13.));
        s.m.part(LEAF).prism(point(p, 0.76), point(p, 0.82), 0.55);
        if i % 4 == 0 {
            crate::parts::lathe(
                s.m.part(LOTUS),
                p,
                &[(0.05, 0.8), (0.24, 1.1), (0., 1.3)],
                6,
                0.,
            );
        }
    }
}

fn shrine(s: &mut Site) {
    const DECK: f32 = 4.9;
    // The brackets: eight bent beams from the pillar out to the deck.
    for k in 0..8 {
        let d = Vec2::from_angle(TAU * k as f32 / 8. + PI / 8.);
        let [a, b, c] = [(0.6, 2.7), (1.7, 3.5), (2.5, DECK - 0.1)].map(|(r, y)| point(d * r, y));
        s.beam(TIMBER, a, b, 0.17);
        s.beam(TIMBER, b, c, 0.17);
    }
    s.block(TIMBER, [0., 0., 5.4, 5.4], DECK - 0.15, DECK + 0.1);
    let room = [0., 0., 3.2, 3.2];
    s.block(LACQUER, room, DECK, 7.7);
    if s.near() {
        for (wall, len) in Wall::sides([0., 0., 5.2, 5.2], s.lod) {
            let part = s.m.part(TIMBER);
            wall.bar(
                part,
                [-len / 2., len / 2.],
                [DECK + 0.8, DECK + 0.92],
                [-0.1, 0.],
            );
            for u in bays(len, s.steps(11, 4, 0)) {
                wall.bar(
                    s.m.part(TIMBER),
                    [u - 0.04, u + 0.04],
                    [DECK, DECK + 0.8],
                    [-0.08, -0.02],
                );
            }
        }
        for (wall, _) in Wall::sides(room, s.lod) {
            s.window(
                [TIMBER, GOLD],
                wall,
                Opening::new(0., 1.4, DECK + 0.1, 7.1, Head::Flat),
            );
        }
        for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            column(
                s.m.part(TIMBER),
                Vec2::new(2.3 * u, 2.3 * v),
                0.13,
                [DECK, 7.8],
                s.lod,
            );
        }
    }
    curled_roof(s);
    stair(s, DECK);
}

/// A four-sided tiled roof whose eaves lift at the corners, with two dragons and a moon on the
/// ridge.
fn curled_roof(s: &mut Site) {
    let n = s.steps(12, 6, 2);
    s.block(TIMBER, [0., 0., 5., 5.], 7.6, 7.9);
    for k in 0..4 {
        let turn = Vec2::from_angle(0.5 * PI * k as f32);
        s.shell(TILES, n, s.steps(5, 3, 1), move |u, v| {
            let t = 2. * u - 1.;
            // From the eaves in to a short ridge, dished on the way.
            let half = 3.6 - 3.1 * v;
            let y = 7.7 + 2.3 * v.powf(1.5) + 0.55 * t.abs().powi(4) * (1. - v).powi(2);
            point(turn.rotate(Vec2::new(half, t * half)), y)
        });
        let hip = |r: f32, y: f32| point(turn.rotate(Vec2::splat(r)), y);
        s.rod(RIDGE, hip(3.5, 8.3), hip(1.9, 8.6), 0.1);
        s.rod(RIDGE, hip(1.9, 8.6), hip(0.5, 10.05), 0.1);
    }
    s.block(RIDGE, [0., 0., 0.4, 1.7], 9.9, 10.2);
    for z in [-0.75, 0.75] {
        s.block(RIDGE, [0., z, 0.16, 0.4], 10.2, 10.6);
    }
    s.block(GOLD, [0., 0., 0.12, 0.42], 10.2, 10.6);
}

fn stair(s: &mut Site, deck: f32) {
    let n = 13;
    for k in 0..n {
        let t = k as f32 / n as f32;
        let x = -3. - 5.4 * (1. - t);
        s.block(
            BRICK_OLD,
            [x, 0., 0.5, 1.5],
            0.,
            0.76 + (deck - 0.76) * (t + 1. / n as f32),
        );
    }
    for z in [-0.85, 0.85] {
        let [a, b] = [Vec3::new(-8.6, 1.5, z), Vec3::new(-2.8, deck + 0.9, z)];
        s.rod(BRICK_OLD, a, b, 0.12);
    }
}

/// Long Biên Bridge: Daydé and Pillé's steel cantilevers of 1902, peaked over the stone piers,
/// with the railway through the middle and a road hung on each side. American bombing from 1967
/// brought spans down; plain girders on new piers stand in for them.
pub(super) fn long_bien(s: &mut Site) {
    const SPAN: f32 = 70.;
    const DECK: f32 = 9.4;
    let damaged = s.phase == Some("damaged");
    s.block(RUST, [0., 0., 632., 5.], DECK - 0.7, DECK);
    for z in [-4.9, 4.9] {
        s.block(ASPHALT, [0., z, 632., 3.6], DECK - 0.5, DECK - 0.05);
        if s.near() {
            s.block(
                PALE_STONE,
                [0., z * 1.37, 632., 0.25],
                DECK - 0.1,
                DECK + 1.,
            );
        }
    }
    if s.near() {
        for z in [-0.75, 0.75] {
            s.block(WEATHERED, [0., z, 632., 0.12], DECK, DECK + 0.18);
        }
        for x in bays(632., s.steps(320, 0, 0)) {
            s.block(TIMBER, [x, 0., 0.5, 2.6], DECK - 0.02, DECK + 0.06);
        }
    }
    for i in 0..9 {
        let x = SPAN * (i as f32 - 4.);
        pier(s, x);
        if damaged && (3..=5).contains(&i) {
            for dx in [-23., 23.] {
                s.block(PALE_STONE, [x + dx, 0., 2.6, 9.], 0., DECK - 2.4);
            }
            for z in [-2.8, 2.8] {
                s.block(RUST, [x, z, SPAN, 0.5], DECK - 2.4, DECK + 1.);
            }
        } else {
            for z in [-2.9, 2.9] {
                cantilever(s, [x, z], SPAN, DECK);
            }
            sway(s, x, DECK);
        }
    }
}

/// A stone pier with rounded cutwaters.
fn pier(s: &mut Site, x: f32) {
    s.taper(PALE_STONE, [x, 0., 6.4, 12.], 0., 8.4, [4.4, 10.4]);
    for z in [-5.6, 5.6] {
        s.turn(
            PALE_STONE,
            [x, z],
            &[(3.2, 0.), (2.2, 7.4), (2.6, 7.6), (2.6, 8.4)],
        );
    }
}

/// The truss's height over the deck, `t` of the way from a pier to the middle of the span.
fn chord(t: f32) -> f32 {
    12.4 - 7.6 * (t * PI * 0.5).sin().powf(0.8)
}

/// One truss centred on a pier: its curved top chord, posts and crossed ties.
fn cantilever(s: &mut Site, [x, z]: [f32; 2], span: f32, deck: f32) {
    let n = s.steps(8, 4, 2);
    let half = 0.5 * span;
    for side in [-1., 1.] {
        let at = |k: usize, top: bool| {
            let t = k as f32 / n as f32;
            let y = if top { deck + chord(t) } else { deck - 0.6 };
            Vec3::new(x + side * half * t, y, z)
        };
        for k in 0..n {
            s.beam(RUST, at(k, true), at(k + 1, true), 0.3);
            s.rod(RUST, at(k, false), at(k, true), 0.2);
            if s.near() {
                let part = s.m.part(RUST);
                wire(part, at(k, false), at(k + 1, true), 0.16);
                wire(part, at(k, true), at(k + 1, false), 0.16);
            }
        }
        s.rod(RUST, at(n, false), at(n, true), 0.2);
        s.m.collide(
            Vec3::new(x + side * 0.5 * half, deck + 0.6, z),
            Vec3::new(half, 2.4, 0.5),
        );
    }
}

/// The braces over the track between a pier's two trusses.
fn sway(s: &mut Site, x: f32, deck: f32) {
    if !s.near() {
        return;
    }
    for t in [-0.75_f32, -0.5, -0.25, 0., 0.25, 0.5, 0.75] {
        let y = deck + chord(t.abs());
        let px = x + 35. * t;
        let part = s.m.part(RUST);
        wire(part, Vec3::new(px, y, -2.9), Vec3::new(px, y, 2.9), 0.2);
        wire(
            part,
            Vec3::new(px, y - 1.4, -2.9),
            Vec3::new(px, y, 0.),
            0.12,
        );
        wire(
            part,
            Vec3::new(px, y - 1.4, 2.9),
            Vec3::new(px, y, 0.),
            0.12,
        );
    }
}
