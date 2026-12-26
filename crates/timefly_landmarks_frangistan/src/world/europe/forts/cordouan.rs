//! Cordouan, a lighthouse for a king, on a rock in the mouth of the Gironde that the sea covers twice a
//! day. Louis de Foix gave it a hall, a royal bedroom and a chapel one on top of the other; Joseph
//! Teulère took off its head and made it 20 m taller.
use super::*;

const STONE: Colour = [220, 208, 178];
const TRIM: Colour = [234, 226, 202];
const ROCK: Colour = [122, 114, 96];
const WEED: Colour = [92, 100, 68];
const IRON: Colour = [70, 84, 80];
const GLASS: Colour = [176, 204, 206];
/// The top of the round wall, and of the yard inside it.
const WALL: f32 = 9.2;
const YARD: f32 = 7.;

pub(super) fn light(s: &mut Site) {
    rock(s);
    base(s);
    let tall = s.phase != Some("king");
    let n = s.steps(28, 16, 10);
    // The hall and the king's rooms, which nobody changed.
    let hall = [
        (8.6, YARD - 0.2),
        (8.6, YARD + 1.4),
        (8.1, YARD + 1.6),
        (8.1, 14.8),
        (8.9, 15.4),
        (8.9, 16.2),
        (6.9, 16.3),
    ];
    s.post(STONE, Vec2::ZERO, &hall, n);
    let rooms = [
        (6.7, 16.2),
        (6.7, 24.4),
        (7.4, 25.),
        (7.4, 25.8),
        (5.7, 25.9),
    ];
    s.post(STONE, Vec2::ZERO, &rooms, n);
    pillars(s, 8.15, [YARD + 1.6, 14.8], 16);
    pillars(s, 6.75, [16.4, 24.4], 14);
    rail(s, 8.6, 16.2);
    rail(s, 7.1, 25.8);
    openings(s, 8.2, YARD + 1.6, [1.5, 3.4], 8);
    openings(s, 6.8, 17.6, [1.4, 3.8], 7);
    porch(s);
    if tall {
        teulere(s, n);
    } else {
        foix(s, n);
    }
}

/// What the sea leaves bare: slabs of limestone with weed on them.
fn rock(s: &mut Site) {
    let n = s.steps(26, 16, 9);
    let rim = |k: usize, r: f32| {
        let t = TAU * k as f32 / n as f32;
        Vec2::from_angle(t) * r * (1. + 0.11 * (3. * t).sin() + 0.06 * (7. * t + 1.).cos())
    };
    let edge = |r: f32| (0..n).map(|k| rim(k, r)).collect::<Vec<_>>();
    s.polygon(ROCK, &edge(43.), -6., 0.9);
    s.polygon(WEED, &edge(35.), 0.8, 1.7);
    s.polygon(ROCK, &edge(28.), 1.6, 2.5);
}

/// The round wall that keeps the waves off, with the keepers' rooms against its inside.
fn base(s: &mut Site) {
    let n = s.steps(36, 20, 12);
    s.post(
        STONE,
        Vec2::ZERO,
        &[(20.8, 1.), (20.5, 5.2), (20.5, YARD)],
        n,
    );
    s.ring(STONE, Vec2::ZERO, [19., 20.5], YARD - 0.4, WALL);
    if s.near() {
        s.ring(TRIM, Vec2::ZERO, [18.8, 20.8], WALL, WALL + 0.35);
    }
    let k = s.steps(20, 14, 8);
    for i in 0..k {
        let t = 0.55 + (TAU - 1.1) * i as f32 / k as f32;
        let u = 0.55 + (TAU - 1.1) * (i + 1) as f32 / k as f32;
        let wedge =
            [(t, 14.), (t, 19.1), (u, 19.1), (u, 14.)].map(|(a, r)| Vec2::from_angle(a) * r);
        s.polygon(TRIM, &wedge, YARD - 0.2, YARD + 3.);
        if s.full() {
            let a = 0.5 * (t + u);
            let out = -Vec2::from_angle(a);
            s.light(
                DARK,
                point(-out * 13.95, YARD + 0.2),
                out,
                [1.1, 2.1],
                false,
            );
        }
    }
    // The stair in the wall, and the causeway to it.
    s.block(DARK, [20.6, 0., 0.9, 2.6], 3.4, 6.4);
    s.block(STONE, [33., 0., 26., 3.4], -3., 2.9);
    for i in 0..4 {
        s.block(
            STONE,
            [21.5 + 0.9 * i as f32, 0., 0.9, 3.],
            2.6,
            5.2 - 0.6 * i as f32,
        );
    }
}

/// Flat pillars round a storey.
fn pillars(s: &mut Site, r: f32, [lo, hi]: [f32; 2], n: usize) {
    if !s.full() {
        return;
    }
    for i in 0..n {
        let p = radial(i, n) * r;
        s.placed(p, p.to_angle(), |s| {
            s.block(TRIM, [0., 0., 0.5, 0.9], lo, hi);
            s.block(TRIM, [0.05, 0., 0.7, 1.15], hi - 0.6, hi);
        });
    }
}

fn openings(s: &mut Site, r: f32, y: f32, size: [f32; 2], n: usize) {
    if !s.near() {
        return;
    }
    for i in 0..n {
        let out = Vec2::from_angle(TAU * (i as f32 + 0.5) / n as f32);
        s.light(DARK, point(out * r, y), out, size, false);
    }
}

/// A rail of stone round a ledge.
fn rail(s: &mut Site, r: f32, y: f32) {
    if s.near() {
        s.ring(TRIM, Vec2::ZERO, [r - 0.25, r], y + 0.85, y + 1.1);
    }
    let n = s.steps(36, 0, 0);
    for i in 0..n {
        let p = radial(i, n) * (r - 0.12);
        s.rod(TRIM, point(p, y - 0.1), point(p, y + 0.9), 0.11);
    }
}

/// The great door, with the king's arms over it.
fn porch(s: &mut Site) {
    s.block(TRIM, [8.6, 0., 1.6, 5.2], YARD - 0.2, 14.);
    s.light(
        DARK,
        Vec3::new(9.4, YARD + 0.1, 0.),
        Vec2::X,
        [2.2, 4.2],
        false,
    );
    if s.near() {
        for z in [-2., 2.] {
            s.beam(TRIM, Vec3::new(9.7, YARD, z), Vec3::new(9.7, 12.2, z), 0.32);
        }
        s.block(TRIM, [9.5, 0., 1.4, 5.6], 12.2, 12.9);
        s.taper(TRIM, [9.4, 0., 1.2, 5.6], 12.9, 14.8, [1.2, 0.4]);
    }
}

/// As Louis de Foix left it: a dome over the chapel, a small temple on it and a fire on top.
fn foix(s: &mut Site, n: usize) {
    let p = Vec2::ZERO;
    s.post(
        STONE,
        p,
        &[
            (5.3, 25.8),
            (5.3, 31.),
            (5.9, 31.5),
            (5.9, 32.),
            (5.2, 32.1),
        ],
        n,
    );
    openings(s, 5.35, 26.8, [1.2, 3.], 8);
    let dome = [(5.2, 32.), (5., 34.), (4.2, 36.2), (2.9, 37.8), (2., 38.4)];
    s.post(TRIM, p, &dome, n);
    if s.near() {
        for i in 0..8 {
            let (a, b) = (radial(i, 8) * 5.2, radial(i, 8) * 3.6);
            s.block(
                DARK,
                [0.5 * (a.x + b.x), 0.5 * (a.y + b.y), 0.9, 0.9],
                33.4,
                35.3,
            );
        }
    }
    s.post(
        STONE,
        p,
        &[
            (2.3, 38.2),
            (2.3, 38.8),
            (1.7, 38.9),
            (1.7, 42.),
            (2.2, 42.3),
            (2.2, 42.7),
        ],
        n,
    );
    s.post(
        TRIM,
        p,
        &[
            (1.9, 42.6),
            (1.5, 44.),
            (0.6, 45.),
            (0.5, 47.6),
            (0.8, 47.8),
            (0., 49.),
        ],
        n,
    );
    openings(s, 1.75, 39.2, [0.7, 2.], 6);
    s.post(
        [255, 196, 110],
        p,
        &[(0.9, 40.), (1.1, 40.6), (0., 41.8)],
        6,
    );
}

/// As Joseph Teulère left it: a plain tower like a chimney, a gallery and a lantern.
fn teulere(s: &mut Site, n: usize) {
    let p = Vec2::ZERO;
    s.post(
        STONE,
        p,
        &[
            (5.3, 25.8),
            (5.3, 31.6),
            (5.8, 32.),
            (5.8, 32.6),
            (4.9, 32.7),
        ],
        n,
    );
    openings(s, 5.35, 26.8, [1.2, 3.], 8);
    let shaft = [(4.9, 32.6), (3.9, 52.4), (4., 53.), (4.9, 54.4), (4.9, 55.)];
    s.post(STONE, p, &shaft, n);
    if s.near() {
        for (r, y) in [(4.72, 37.6), (4.45, 43.), (4.2, 48.)] {
            s.ring(TRIM, p, [r - 0.4, r + 0.12], y, y + 0.5);
        }
    }
    for y in [34., 39.4, 44.8, 49.4] {
        openings(s, 4.9 - (y - 32.6) * 0.0505 + 0.02, y, [0.8, 1.8], 4);
    }
    rail(s, 4.8, 55.);
    s.post(
        STONE,
        p,
        &[(2.9, 54.9), (2.9, 57.6), (3.2, 57.8), (3.2, 58.1)],
        n,
    );
    s.post(GLASS, p, &[(2.4, 58.), (2.4, 62.4)], s.steps(16, 10, 8));
    s.post(
        [255, 238, 190],
        p,
        &[(0.8, 58.4), (1.1, 60.), (0.8, 61.6)],
        8,
    );
    for i in 0..s.steps(12, 6, 0) {
        let q = radial(i, s.steps(12, 6, 0)) * 2.45;
        s.rod(IRON, point(q, 58.), point(q, 62.4), 0.09);
    }
    let roof = [
        (2.8, 62.3),
        (2.6, 63.2),
        (1.6, 64.6),
        (0.5, 65.4),
        (0.5, 66.),
        (0.25, 66.4),
        (0., 67.5),
    ];
    s.post(IRON, p, &roof, s.steps(16, 10, 8));
}
