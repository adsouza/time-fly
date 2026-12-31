//! The Chilehaus in Hamburg: ten floors of dark brick bent round a corner until they came to a point like
//! the bow of a ship. Its upper floors step back like decks. `+x` is the bow.
use super::*;

const DARK_BRICK: Colour = [112, 68, 58];
const RIB: Colour = [134, 82, 66];
const FRAME: Colour = [226, 222, 210];
const FLOOR: f32 = 3.6;
/// The outer walls, once round from the bow.
const LINE: [Vec2; 15] = [
    Vec2::new(82., 1.),
    Vec2::new(58., 9.5),
    Vec2::new(43., 13.5),
    Vec2::new(33., 17.),
    Vec2::new(23., 21.),
    Vec2::new(10., 26.6),
    Vec2::new(-1., 28.),
    Vec2::new(-38., 29.),
    Vec2::new(-40., 34.),
    Vec2::new(-83., 11.),
    Vec2::new(-67., -27.),
    Vec2::new(-21., -29.),
    Vec2::new(12., -30.),
    Vec2::new(28., -30.5),
    Vec2::new(75., -5.),
];
/// The walls of the courts inside, corner for corner. At the bow they meet: it is solid.
const COURT: [Vec2; 15] = [
    Vec2::new(66., -1.),
    Vec2::new(56., -2.),
    Vec2::new(41., -1.),
    Vec2::new(30., 4.),
    Vec2::new(19., 9.),
    Vec2::new(7., 14.),
    Vec2::new(-2., 15.),
    Vec2::new(-42., 16.),
    Vec2::new(-44., 18.),
    Vec2::new(-66., 5.),
    Vec2::new(-58., -14.),
    Vec2::new(-21., -16.),
    Vec2::new(12., -17.),
    Vec2::new(25., -17.),
    Vec2::new(66., -2.),
];

/// Corner `i` of the outer wall, stepped back by `d` from both of its walls.
fn corner(i: usize, d: f32) -> Vec2 {
    let n = LINE.len();
    let [a, b, c] = [LINE[(i + n - 1) % n], LINE[i], LINE[(i + 1) % n]];
    // The line runs anticlockwise from above, so the inside is on its left in `(x, z)`.
    let [p, q] = [(b - a).normalize().perp(), (c - b).normalize().perp()];
    b + (p + q) * (d / (1. + p.dot(q)).max(0.8))
}

pub(super) fn ship(s: &mut Site) {
    s.block(FLAGS, [-20., 2., 90., 52.], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        for i in 0..LINE.len() {
            wing(s, i);
        }
        // Two wings run across, with a street under them.
        for x in [-27., 2.] {
            s.block(DARK_BRICK, [x, 0., 12., 34.], 5.4, 30.);
            s.block(DARK_BRICK, [x - 4.8, 0., 2.4, 34.], 0., 5.4);
            s.block(DARK_BRICK, [x + 4.8, 0., 2.4, 34.], 0., 5.4);
        }
        bow(s);
    });
}

fn wing(s: &mut Site, i: usize) {
    let j = (i + 1) % LINE.len();
    let edge = |d: f32| [corner(i, d), corner(j, d)];
    let [a, b] = edge(0.);
    let way = (b - a).normalize();
    let out = -way.perp();
    let long = a.distance(b);
    let quad = |d: f32| {
        let [a, b] = edge(d);
        [a, b, COURT[j], COURT[i]]
    };
    let wall = 7. * FLOOR + 1.;
    s.polygon(DARK_BRICK, &quad(0.), 0., wall);
    for k in 1..=3 {
        let d = 1.8 * k as f32;
        let y = wall + FLOOR * (k - 1) as f32;
        s.polygon(DARK_BRICK, &quad(d), y, y + FLOOR);
        // The rail of each deck, white from far away.
        if s.near() {
            s.strip(FRAME, edge(d - 1.7), [y, y + 0.9], 0.14);
        }
    }
    let n = ((long / if s.full() { 2.7 } else { 5.4 }).round() as usize).max(1);
    let bay = long / n as f32;
    for i in 0..n {
        let foot = a + way * bay * (i as f32 + 0.5);
        shop(s, foot, out, bay);
        for f in 1..10 {
            let d = if f < 7 { 0. } else { 1.8 * (f - 6) as f32 };
            let y = if f < 7 {
                1. + FLOOR * f as f32
            } else {
                wall + FLOOR * (f - 7) as f32
            };
            let [a, b] = edge(d);
            let at = point(a.lerp(b, (i as f32 + 0.5) / n as f32), y + 0.8);
            let out = -(b - a).normalize_or(way).perp();
            let bay = a.distance(b) / n as f32;
            if s.full() {
                s.square_pane(FRAME, at - Vec3::Y * 0.1, out, [0.66 * bay, 2.3]);
            }
            if s.near() || f % 2 == 1 {
                let up = point(out * 0.04, 0.);
                s.square_pane(PANE, at + up, out, [0.56 * bay, 2.1]);
            }
        }
    }
    if s.near() {
        // Thin piers of brick run up between the windows.
        for i in 0..=n {
            let p = a + way * bay * i as f32;
            let q = [p + out * 0.3, p - out * 0.2];
            s.strip(RIB, q, [4.6, wall + 0.8], 0.42);
        }
    }
    s.strip(RIB, [a + out * 0.1, b + out * 0.1], [4.2, 4.7], 0.5);
}

/// A shop window under a round arch.
fn shop(s: &mut Site, foot: Vec2, out: Vec2, bay: f32) {
    if s.near() {
        s.light(RIB, point(foot, LOW), out, [0.86 * bay, 3.5], false);
        let at = point(foot + out * 0.05, LOW);
        s.light(DARK, at, out, [0.68 * bay, 3.1], false);
    }
}

/// The bow itself, a blade of brick, and the condor of Chile on it.
fn bow(s: &mut Site) {
    let tip = LINE[0];
    let wall = 7. * FLOOR + 1.;
    let back = Vec2::new(72., 1.6);
    s.strip(RIB, [tip + Vec2::X * 0.6, back], [0., wall + 2.4], 0.8);
    // The top deck's roof stands out over the point.
    let roof = [
        tip + Vec2::X * 1.4,
        Vec2::new(62., 6.6),
        Vec2::new(62., -8.4),
    ];
    s.polygon(FRAME, &roof, wall + 1.6, wall + 2.);
    const BRONZE: Colour = [96, 122, 106];
    let at = Vec3::new(tip.x + 1.3, 6.4, tip.y);
    s.beam(BRONZE, at, at + Vec3::Y * 2.6, 0.5);
    s.beam(
        BRONZE,
        at + Vec3::Y * 2.6,
        at + Vec3::new(0.8, 3.1, 0.),
        0.26,
    );
    for side in [-1., 1.] {
        let wing = [
            at + Vec3::Y * 2.4,
            at + Vec3::new(-0.6, 3.6, side * 1.2),
            at + Vec3::new(-1., 0.4, side * 1.1),
        ];
        face(s.m.part(BRONZE), &wing, Vec3::X);
        face(s.m.part(BRONZE), &wing, Vec3::NEG_X);
    }
}
