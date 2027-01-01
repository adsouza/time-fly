//! The rock church of the Virgin near Ivanovo: a room sixteen metres long, cut into a cliff over the river
//! Rusenski Lom and painted all over inside. The cliff looks along `+z`.
use super::*;

const LIMESTONE: [Colour; 4] = [
    [206, 194, 168],
    [186, 172, 146],
    [222, 212, 190],
    [168, 156, 134],
];
const HIGH: f32 = 38.;
/// The floor of the church, high in the cliff.
const FLOOR: f32 = 29.;

pub(super) fn cliff(s: &mut Site) {
    let now = s.phase.unwrap_or("now") == "now";
    s.block(SCRUB, [0., 0., 84., 58.], 0., 0.62);
    rock(s);
    // Four windows and a door in a smooth strip of rock.
    let z = 5.1;
    s.block(
        LIMESTONE[2],
        [2., z - 1.2, 21., 3.],
        FLOOR - 0.7,
        FLOOR + 4.2,
    );
    for u in [-5.4, -1.8, 1.8, 5.4] {
        let at = Vec3::new(2. + u, FLOOR + 0.8, z + 0.36);
        s.light(DARK, at, Vec2::Y, [1.3, 1.7], false);
        s.light(
            PAINT[0],
            at + Vec3::new(0., 0.9, 0.03),
            Vec2::Y,
            [0.9, 0.5],
            false,
        );
    }
    s.light(
        DARK,
        Vec3::new(11., FLOOR, z + 0.36),
        Vec2::Y,
        [1.1, 2.1],
        false,
    );
    // Holes of other cells, where monks lived one by one.
    for (x, y) in [
        (-26., 9.),
        (-21., 20.),
        (-14., 13.),
        (19., 17.),
        (26., 24.),
        (30., 11.),
        (-30., 27.),
    ] {
        let at = Vec3::new(x, y, 6.6 - 0.09 * y);
        s.block(LIMESTONE[2], [x, at.z - 1.6, 3.2, 3.], y - 0.6, y + 2.8);
        s.light(
            DARK,
            at + Vec3::new(0., 0., -0.05),
            Vec2::Y,
            [1.4, 2.],
            false,
        );
    }
    if now {
        terrace(s, z);
    } else {
        ladders(s, z);
    }
    for i in 0..14 {
        let x = -38. + 5.8 * i as f32;
        let z = 17. + 3. * ((i * 7) % 4) as f32;
        tree(s, Vec2::new(x, z), 7. + ((i * 3) % 5) as f32, i);
    }
}

const PAINT: [Colour; 1] = [[168, 116, 78]];

/// Layers of white rock, each a little further back than the one below, with grass on the top.
fn rock(s: &mut Site) {
    let n = 12;
    for i in 0..n {
        let [lo, hi] = [i, i + 1].map(|k| HIGH * k as f32 / n as f32);
        let back = 0.29 * i as f32 + 0.5 * ((i * 5) % 3) as f32;
        let wide = 78. - 1.1 * i as f32 - 1.5 * ((i * 7) % 4) as f32;
        let front = 7.4 - back;
        s.taper(
            LIMESTONE[i % 4],
            [
                0.6 * ((i * 3) % 5) as f32,
                0.5 * (front - 25.),
                wide,
                front + 25.,
            ],
            lo,
            hi + 0.05,
            [wide - 1.2, front + 24.4],
        );
    }
    s.taper(SCRUB, [0., -11., 66., 27.], HIGH, HIGH + 1.4, [58., 21.]);
    for i in 0..s.steps(26, 14, 6) {
        let x = -36. + 72. * ((i * 11) % 26) as f32 / 26.;
        let r = 0.9 + 0.5 * ((i * 7) % 5) as f32;
        s.boulder(
            LIMESTONE[(i * 3) % 4],
            Vec2::new(x, 9.4 + (i % 4) as f32),
            0.,
            r,
        );
    }
}

fn ladders(s: &mut Site, z: f32) {
    s.with_finish(Finish::Timber, |s| {
        let stops = [(20., 0.6), (13., 9.), (19., 18.), (11., FLOOR - 0.1)];
        for w in stops.windows(2) {
            let [a, b] = [w[0], w[1]].map(|(x, y)| Vec3::new(x, y, z + 3.4 - 0.09 * y));
            for side in [-0.35, 0.35] {
                let off = Vec3::Z * side;
                s.beam(WOOD, a + off, b + off, 0.09);
            }
            let n = (a.distance(b) / 0.8) as usize;
            for k in 0..n {
                let p = a.lerp(b, k as f32 / n as f32);
                s.beam(WOOD, p - Vec3::Z * 0.35, p + Vec3::Z * 0.35, 0.05);
            }
            s.block(WOOD, [b.x, b.z, 3., 1.8], b.y - 0.14, b.y);
        }
    });
}

/// The balcony and the steps that visitors use now.
fn terrace(s: &mut Site, z: f32) {
    s.with_finish(Finish::Timber, |s| {
        s.block(WOOD, [9., z + 1.7, 16., 2.8], FLOOR - 0.25, FLOOR);
        for u in bays(16., 11) {
            s.block(WOOD, [9. + u, z + 3., 0.1, 0.1], FLOOR, FLOOR + 1.1);
        }
        s.block(WOOD, [9., z + 3., 16., 0.12], FLOOR + 1.05, FLOOR + 1.17);
        for x in [2., 9., 16.] {
            s.beam(
                WOOD,
                Vec3::new(x, FLOOR - 3.2, z - 0.4),
                Vec3::new(x, FLOOR - 0.2, z + 2.8),
                0.14,
            );
        }
    });
    let n = 5;
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| {
            let x = if k % 2 == 0 { 34. } else { 20. };
            let y = LOW + (FLOOR - LOW) * k as f32 / n as f32;
            Vec3::new(if k == n { 17.2 } else { x }, y, 9.6 - 0.1 * y)
        });
        s.climb(LIMESTONE[1], a, b, 1.5, a.y.min(b.y) - 0.6);
    }
}
