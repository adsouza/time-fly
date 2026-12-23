//! The Pucará de Tilcara: the top of a fortified hill town in the Humahuaca gorge, its low stone
//! houses roofed with cactus wood and mud among great cactuses. `+x` runs east.
use super::*;

const WALLING: Colour = [158, 128, 104];
const RUBBLE: Colour = [172, 146, 122];
const MUD: Colour = [186, 158, 124];
const CARDON: Colour = [108, 128, 84];
const PALE: Colour = [206, 194, 170];

/// The plateau drawn, and the lanes that cross it.
const FIELD: [f32; 2] = [150., 104.];
/// The square's middle and size.
const SQUARE: [f32; 4] = [-34., 4., 34., 28.];

pub(super) fn town(s: &mut Site) {
    let state = s.phase;
    let whole = matches!(state, Some("town" | "inca"));
    for (i, (p, turn, size)) in plots().enumerate() {
        let roofed = match state {
            Some("restored") => p.x > -8. && p.x < 44. && p.y < 14.,
            _ => whole,
        };
        s.placed(p, turn, |s| house(s, size, i, roofed));
    }
    match state {
        Some("inca") => {
            s.placed(Vec2::new(56., 34.), 0.1, |s| temple(s, true));
        }
        Some("restored") => {
            s.placed(Vec2::new(56., 34.), 0.1, |s| temple(s, false));
            monument(s);
        }
        _ => {}
    }
    corrals(s, whole);
    cactuses(s);
}

/// Where the houses stand, their turn and their size.
fn plots() -> impl Iterator<Item = (Vec2, f32, Vec2)> {
    let [l, w] = FIELD;
    let (n, m) = (13, 9);
    (0..n * m).filter_map(move |k| {
        let (i, j) = (k % n, k / n);
        let gap = Vec2::new(l / n as f32, w / m as f32);
        let wander = Vec2::new(spread(k * 3 + 1), spread(k * 5 + 2)) - 0.5;
        let p =
            Vec2::new(i as f32 + 0.5, j as f32 + 0.5) * gap - 0.5 * Vec2::new(l, w) + wander * 2.4;
        let [x, z, a, b] = SQUARE;
        let square = (p.x - x).abs() < 0.5 * a + 4. && (p.y - z).abs() < 0.5 * b + 3.;
        // The corrals, and the temple's yard.
        let pens = p.x < -34. && p.y > 24.;
        let holy = p.x > 42. && p.y > 22.;
        let edge = (p / Vec2::new(0.52 * l, 0.54 * w)).length() > 1.12;
        let lane = j == 3 || (i == 6 && j > 3);
        if square || pens || holy || edge || lane {
            return None;
        }
        let size = Vec2::new(6. + 2.6 * spread(k + 7), 5. + 2.2 * spread(k + 13));
        Some((p, 0.5 * (spread(k * 7) - 0.5), size))
    })
}

/// One room with a low door toward `+z`, its roof falling one way.
fn house(s: &mut Site, size: Vec2, i: usize, roofed: bool) {
    let (l, w) = (size.x, size.y);
    let c = [WALLING, RUBBLE][i % 2];
    let door = [1., 1.5];
    if !roofed {
        let h = 1. + 0.4 * spread(i * 3);
        s.rooms_left(c, [0., 0., l, w], [1, 1], 0.6, [0., h]);
        return;
    }
    s.room(
        c,
        [0., 0., l, w],
        0.6,
        [0., 1.9],
        [[0.; 2], [0.; 2], [0.; 2], door],
    );
    // The roof: cactus boards on poles, with cane and mud over them.
    let (lo, hi) = (1.9, 2.5);
    let (a, b) = (0.5 * l + 0.3, 0.5 * w + 0.3);
    let under = |z: f32| lo + (hi - lo) * (0.5 - 0.5 * z / b);
    let corner = |x: f32, z: f32, up: f32| Vec3::new(x, under(z) + up, z);
    let ring = [(-a, -b), (a, -b), (a, b), (-a, b)];
    let thick = 0.32;
    let part = s.m.part(MUD);
    face(part, &ring.map(|(x, z)| corner(x, z, thick)), Vec3::Y);
    for k in 0..4 {
        let (p, q) = (ring[k], ring[(k + 1) % 4]);
        let quad = [
            corner(p.0, p.1, 0.),
            corner(q.0, q.1, 0.),
            corner(q.0, q.1, thick),
            corner(p.0, p.1, thick),
        ];
        face(part, &quad, Vec3::new(p.0 + q.0, 0., p.1 + q.1));
    }
    face(
        s.m.part(TIMBER),
        &ring.map(|(x, z)| corner(x, z, 0.)),
        Vec3::NEG_Y,
    );
    for k in 0..3 {
        let z = b * (2. * k as f32 - 2.) / 3.;
        s.m.collide(
            Vec3::new(0., under(z) + 0.5 * thick, z),
            Vec3::new(2. * a, thick + 0.2, 0.67 * b),
        );
    }
    // The gap under the roof's high side is walled up.
    s.block(c, [0., -0.5 * w + 0.3, l, 0.6], 1.9, 2.42);
}

/// The Inca's place of worship: rooms on two sides of a court, with two altars.
fn temple(s: &mut Site, whole: bool) {
    let c = if whole { RUBBLE } else { WALLING };
    let h = if whole { 2.4 } else { 1.7 };
    s.room(
        c,
        [0., 0., 26., 20.],
        0.7,
        [0., h],
        [[2., h], [0.; 2], [0.; 2], [0.; 2]],
    );
    s.room(
        c,
        [6., -5.5, 12., 7.],
        0.6,
        [0., h + 0.3],
        [[1.1, 1.7], [0.; 2], [0.; 2], [0.; 2]],
    );
    for x in [3., 7.] {
        s.block(PALE, [x, 5.6, 2.2, 1.6], 0., 1.1);
    }
    if whole {
        s.gable(THATCH, [6., -5.5, 13., 8.4], h + 0.2, 3.);
    }
}

/// The stepped stone pyramid put up in 1935 for the men who dug the town out.
fn monument(s: &mut Site) {
    let [x, z, ..] = SQUARE;
    s.taper(WALLING, [x, z, 13., 13.], 0., 7.6, [6., 6.]);
    s.block(PALE, [x, z, 6.4, 6.4], 7.6, 8.1);
    s.climb(
        PALE,
        Vec3::new(x, 0., z + 9.),
        Vec3::new(x, 7.6, z + 3.2),
        2.,
        0.,
    );
}

fn corrals(s: &mut Site, whole: bool) {
    let h = if whole { 1.3 } else { 1. };
    for i in 0..6 {
        let at = [
            -64. + 11.4 * (i % 3) as f32,
            30. + 11. * (i / 3) as f32,
            10.4,
            10.,
        ];
        s.room(
            RUBBLE,
            at,
            0.6,
            [0., h],
            [[0.; 2], [0.; 2], [0.; 2], [1.6, h]],
        );
    }
}

/// Cardón cactuses, as tall as a house, each with a few arms.
fn cactuses(s: &mut Site) {
    let homes: Vec<_> = plots().collect();
    for i in 0..64 {
        let p = Vec2::new(
            (FIELD[0] + 6.) * (spread(i * 7 + 3) - 0.5),
            (FIELD[1] + 6.) * (spread(i * 11 + 5) - 0.5),
        );
        let [x, z, a, b] = SQUARE;
        let square = (p.x - x).abs() < 0.5 * a && (p.y - z).abs() < 0.5 * b;
        let pens = p.x < -26. && p.y > 22.;
        let holy = p.x > 40. && p.y > 20.;
        if square
            || pens
            || holy
            || homes
                .iter()
                .any(|(q, _, size)| p.distance(*q) < 0.62 * size.x + 0.6)
        {
            continue;
        }
        let h = 3. + 3.4 * spread(i * 3);
        let n = s.steps(7, 5, 3);
        s.post(
            CARDON,
            p,
            &[(0.2, 0.), (0.28, 0.4 * h), (0.22, 0.94 * h), (0., h)],
            n,
        );
        if !s.near() {
            continue;
        }
        for k in 0..i % 4 {
            let way = Vec2::from_angle(2.2 * k as f32 + i as f32) * 0.62;
            let y = h * (0.36 + 0.1 * k as f32);
            s.rod(CARDON, point(p, y), point(p + way, y + 0.2), 0.14);
            s.post(
                CARDON,
                p + way,
                &[(0.12, y), (0.17, y + 0.5), (0., (y + 0.4 * h).min(h))],
                n,
            );
        }
    }
}
