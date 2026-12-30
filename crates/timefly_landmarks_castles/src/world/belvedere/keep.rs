//! The stone castle itself: a low block and a tall one, each with a flat roof to look out from, and
//! the round tower at the corner.
use super::*;

/// `[x, z, length, width]` of the two blocks, and their roofs' floors.
pub(super) const LOW: [f32; 4] = [-2.15, 12.15, 8.7, 9.7];
const TALL: [f32; 4] = [-5.25, 19.15, 8.5, 5.7];
const LOW_DECK: f32 = 17.2;
const TALL_DECK: f32 = 21.2;
const TOWER: Vec2 = Vec2::new(-7.5, 22.);
const RADIUS: f32 = 1.9;
/// The tower's cornice, the head of its roof, and the tip of its flagpole.
const CORNICE: f32 = 26.5;
const CAP: f32 = 29.4;
const TIP: f32 = 34.8;

pub(super) fn blocks(s: &mut Site, look: &Look) {
    let c = look.walls;
    for ([x, z, l, w], deck, foot) in [(LOW, LOW_DECK, 12.4), (TALL, TALL_DECK, 13.2)] {
        s.taper(c, [x, z, l + 2., w + 2.], 3., foot, [l, w]);
        s.block(c, [x, z, l, w], foot - 0.1, deck);
        s.course(GRANITE, [x, z, l, w], [foot - 0.1, foot + 0.2], 0.12);
        crown(s, c, [x, z, l, w], deck);
    }
    s.course(GRANITE, TALL, [17.1, 17.35], 0.12);
    // Small round turrets hang on the low block's corners over the terrace.
    for end in [-1., 1.] {
        let p = Vec2::new(LOW[0] + end * 0.5 * LOW[2], LOW[1] - 0.5 * LOW[3]);
        let line = [
            (0.15, 15.5),
            (0.62, 16.6),
            (0.62, 18.5),
            (0.74, 18.55),
            (0.74, 18.8),
        ];
        s.post(GRANITE, p, &line, s.steps(12, 8, 5));
    }
    if s.near() {
        windows(s, look);
    }
    if look.lookout {
        lookout(s);
    }
}

fn windows(s: &mut Site, look: &Look) {
    let pane = look.pane();
    let low = [14.2, 16.3];
    let [(_, _), (terrace, _), (pond, len), (south, _)] = Wall::sides(LOW, s.lod);
    for u in bays(len, 4) {
        arched(s, pane, pond, u, 1.25, low);
    }
    for u in [-2.6, 2.6] {
        arched(s, pane, terrace, u, 1.25, low);
    }
    arched(s, pane, terrace, 0., 1.5, [FLOOR, 16.2]);
    for u in [-2.8, 0.2] {
        arched(s, pane, south, u, 1.25, low);
    }
    let [(east, _), (west, _), (pond, _), (south, _)] = Wall::sides(TALL, s.lod);
    for (wall, u) in [(east, 2.1), (pond, 0.), (south, -0.9)] {
        arched(s, pane, wall, u, 1.3, [14.3, 16.5]);
        paired(s, pane, wall, u, [18.2, 19.8]);
    }
    // The door out to the low roof.
    arched(s, pane, west, -2.2, 1.1, [LOW_DECK, 19.5]);
}

/// The small roof on posts over the head of the stair.
fn lookout(s: &mut Site) {
    let rect = [-2.7, 17.7, 2.5, 2.5];
    s.posts(CREAM, rect, [TALL_DECK, 23.5], [1, 1], 0.22);
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(SLATE, [rect[0], rect[1], 4., 4.], 23.45, 24.7, [0.5, 0.5]);
    });
}

pub(super) fn tower(s: &mut Site, look: &Look) {
    let c = look.walls;
    let n = s.steps(24, 14, 8);
    let shaft = [
        (RADIUS + 0.75, 3.),
        (RADIUS + 0.15, 14.),
        (RADIUS, 21.6),
        (RADIUS, CORNICE - 0.9),
    ];
    s.post(c, TOWER, &shaft, n);
    let bands = [
        [(RADIUS + 0.3, 13.6), (RADIUS + 0.22, 14.)],
        [(RADIUS + 0.2, 21.7), (RADIUS + 0.1, 22.)],
        [(RADIUS + 0.05, CORNICE - 0.95), (RADIUS + 0.3, CORNICE)],
    ];
    for band in bands {
        s.post(GRANITE, TOWER, &band, n);
    }
    if !s.near() {
        return;
    }
    // A big round window to each side, between small columns under a gable.
    for out in [Vec2::Y, Vec2::NEG_Y] {
        bay(s, look, out);
    }
    for (k, a) in [0.05, 0.95, 1.05].into_iter().enumerate() {
        let slit = Opening::new(0., 0.34, 23.4, 24.9, Head::Flat);
        let wall = Wall::round(TOWER, RADIUS + 0.02, PI * a, s.lod);
        s.window([look.pane(), GRANITE], wall, slit);
        let wall = Wall::round(TOWER, RADIUS + 0.1, PI * (0.2 + 0.3 * k as f32), s.lod);
        let y = 11.4 + 3.2 * k as f32;
        let o = Opening::new(0., 0.34, y, y + 1.4, Head::Flat);
        s.window([look.pane(), GRANITE], wall, o);
    }
}

fn bay(s: &mut Site, look: &Look, out: Vec2) {
    let deep = 0.35;
    let front = TOWER + out * (RADIUS + deep);
    let wide = 2.5;
    let mid = TOWER + out * 0.5 * (RADIUS + deep);
    let foot = 21.4;
    let size = [wide, RADIUS + deep];
    s.block(look.walls, [mid.x, mid.y, size[0], size[1]], foot, 23.2);
    s.block(GRANITE, [mid.x, mid.y, size[0], size[1]], 23.2, 26.2);
    let wall = Wall {
        at: front,
        out,
        lod: s.lod,
    };
    let sides = s.steps(16, 10, 6);
    let disc = |r: f32| -> Vec<Vec2> { (0..sides).map(|i| radial(i, sides) * r).collect() };
    let [ring, glass] = [disc(0.78), disc(0.62)];
    let middle = point(front, 24.55);
    s.relief(GRANITE, middle, out, &ring, 0.08);
    s.relief(look.pane(), middle, out, &glass, 0.1);
    for u in [-1., 1.] {
        let p = wall.point(u * 1.08, 0., 0.12);
        column(
            s.m.part(GRANITE),
            Vec2::new(p.x, p.z),
            0.15,
            [23.3, 25.5],
            wall.lod,
        );
    }
    wall.rib(s.m.part(GRANITE), [-1.4, 1.4], [23.05, 23.3], 0.3);
    if look.pointed {
        wall.gable(s.m.part(GRANITE), [0., wide + 0.3], [26.1, 1.7], 0.12);
    } else {
        wall.rib(s.m.part(GRANITE), [-1.35, 1.35], [26.1, 26.5], 0.2);
    }
    if look.clock && out.y > 0. {
        let face_at = point(front, 22.35);
        s.relief(IRON, face_at, out, &disc(0.66), 0.06);
        s.relief(PALE, face_at, out, &disc(0.56), 0.09);
        for (turn, long) in [(0.6_f32, 0.46), (2.4, 0.3)] {
            let tip = wall.point(long * turn.sin(), 22.35 + long * turn.cos(), 0.12);
            s.rod(IRON, wall.point(0., 22.35, 0.12), tip, 0.03);
        }
    }
}

pub(super) fn tower_top(s: &mut Site, look: &Look) {
    let n = s.steps(24, 14, 8);
    if look.pointed {
        s.with_finish(Finish::RoofTile, |s| {
            let cone = [
                (RADIUS + 0.45, CORNICE - 0.03),
                (0.75, CAP - 0.2),
                (0.7, CAP),
            ];
            s.post(SLATE, TOWER, &cone, n);
            if s.near() {
                // The roofs of the two gables run back into the cone.
                s.gabled(SLATE, [TOWER.x, TOWER.y, 3., 4.7], [26.2, 28.]);
            }
        });
        s.block(IRON, [TOWER.x, TOWER.y, 1.7, 1.7], CAP - 0.02, CAP + 0.16);
        flagpole(s, CAP);
        if s.full() {
            vane(s, TOWER + Vec2::new(-0.6, -0.6), CAP + 0.1, 1.);
            cups(s, TOWER + Vec2::new(0.6, 0.6), CAP + 0.1, 0.8);
        }
        return;
    }
    // A flat top with a rail, for the instruments.
    let deck = CORNICE + 0.5;
    s.with_finish(Finish::Stone, |s| {
        s.post(
            GRANITE,
            TOWER,
            &[(RADIUS + 0.3, CORNICE - 0.02), (RADIUS + 0.3, deck)],
            n,
        );
    });
    if s.near() {
        let posts = s.steps(10, 6, 4);
        let spot = |i: usize, y: f32| point(TOWER + radial(i, posts) * (RADIUS + 0.1), y);
        for i in 0..posts {
            if look.derelict && i % 4 == 1 {
                continue;
            }
            s.rod(IRON, spot(i, deck), spot(i, deck + 1.), 0.04);
            for y in [0.5, 1.] {
                s.rod(IRON, spot(i, deck + y), spot(i + 1, deck + y), 0.03);
            }
        }
    }
    if look.weather {
        flagpole(s, deck);
        if s.near() {
            vane(s, TOWER + Vec2::new(-1.2, -0.7), deck, 3.4);
            cups(s, TOWER + Vec2::new(1.2, 0.7), deck, 3.);
            // The white box with slats that keeps the sun off the thermometers.
            s.block(
                WHITE,
                [TOWER.x + 0.9, TOWER.y - 0.9, 0.8, 0.8],
                deck + 0.7,
                deck + 1.6,
            );
            s.rod(
                IRON,
                point(TOWER + Vec2::new(0.9, -0.9), deck),
                point(TOWER + Vec2::new(0.9, -0.9), deck + 0.7),
                0.08,
            );
        }
    }
}

/// The Stars and Stripes, blown toward Fifth Avenue by the west wind.
fn flagpole(s: &mut Site, foot: f32) {
    const FLAG: [Colour; 3] = [[178, 34, 52], [240, 240, 240], [44, 48, 100]];
    s.beam(POLE, point(TOWER, foot), point(TOWER, TIP), 0.08);
    let top = TIP - 0.2;
    let cloth = |u: f32, v: f32| {
        let wave = 0.22 * u * (7. * u).sin();
        Vec3::new(
            TOWER.x + wave,
            top - 1.5 * v - 0.25 * u * u,
            TOWER.y + 0.1 + 2.6 * u,
        )
    };
    let folds = s.steps(6, 2, 1);
    let mut sheet = |c: Colour, [long, from, to]: [f32; 3], lift: f32| {
        for i in 0..folds {
            let [a, b] = [i, i + 1].map(|k| long * k as f32 / folds as f32);
            for out in [Vec3::X, Vec3::NEG_X] {
                let ring =
                    [(a, from), (b, from), (b, to), (a, to)].map(|(u, v)| cloth(u, v) + lift * out);
                face(s.m.part(c), &ring, out);
            }
        }
    };
    let stripe = |k: usize| k as f32 / 13.;
    for k in 0..13 {
        sheet(FLAG[k % 2], [1., stripe(k), stripe(k + 1)], 0.01);
    }
    sheet(FLAG[2], [0.4, 0., stripe(7)], 0.03);
}

/// A wind vane on a mast.
fn vane(s: &mut Site, p: Vec2, foot: f32, high: f32) {
    let head = point(p, foot + high);
    s.rod(IRON, point(p, foot), head, 0.04);
    let way = Vec3::new(0.3, 0., 0.95);
    s.rod(IRON, head - 0.5 * way, head + 0.5 * way, 0.03);
    let tail = head + 0.5 * way;
    let fin = [
        tail - Vec3::Y * 0.2,
        tail + 0.35 * way - Vec3::Y * 0.2,
        tail + 0.35 * way + Vec3::Y * 0.2,
        tail + Vec3::Y * 0.2,
    ];
    for out in [Vec3::X, Vec3::NEG_X] {
        face(s.m.part(POLE), &fin, out);
    }
}

/// Three cups that the wind turns, on a mast.
fn cups(s: &mut Site, p: Vec2, foot: f32, high: f32) {
    let head = foot + high;
    s.rod(IRON, point(p, foot), point(p, head), 0.04);
    for i in 0..3 {
        let cup = p + radial(i, 3) * 0.4;
        s.rod(IRON, point(p, head), point(cup, head), 0.02);
        s.post(IRON, cup, &[(0.03, head - 0.09), (0.1, head + 0.07)], 5);
    }
}
