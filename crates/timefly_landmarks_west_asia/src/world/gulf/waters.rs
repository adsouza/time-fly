//! Water in a dry land: Falaj Daris at Nizwa, a stream led out of the hills through a tunnel and shared
//! by the hour, and the falls of Wadi Wurayah, which never run dry.
use super::*;
use crate::sculpt::{carve, melt};

const CEMENT: Colour = [196, 184, 158];
const STREAM: Colour = [84, 128, 122];

/// The open channel of Falaj Daris, from the mouth of its tunnel. The water runs toward `+z` and the
/// palm groves.
pub(super) fn falaj(s: &mut Site) {
    let new = s.phase == Some("dug");
    let c = if new { [160, 138, 108] } else { CEMENT };
    let half = 44.;
    for side in [-1., 1.] {
        // The banks: a path, and a wall down to the water.
        s.block(c, [side * 1.55, 0., 0.7, 2. * half], 0., 1.5);
        s.block(GRAVEL, [side * 4.2, 0., 4.6, 2. * half], 0., 1.2);
        s.block(DUST, [side * 9.5, 0., 6., 2. * half], 0., 0.9);
    }
    s.block(STREAM, [0., 0., 2.4, 2. * half], 0., 0.8);
    mouth(s, c, -half);
    // Steps down to the water where people wash, and where they fill their jars.
    for (z, side) in [(-14., 1.), (12., -1.)] {
        for k in 0..3 {
            let x = side * (1.3 + 0.35 * k as f32);
            s.block(c, [x, z, 0.36, 3.], 0., 0.96 + 0.2 * k as f32);
        }
    }
    if new {
        // Shafts with rings of clay over the tunnel can't be seen from here: only the diggers' heaps.
        for (i, z) in [-34., -6., 22.].into_iter().enumerate() {
            let p = Vec2::new(10. - 0.4 * i as f32, z);
            s.post(
                GRAVEL,
                p,
                &[(2.4, 0.4), (0.9, 1.9), (0., 2.1)],
                s.steps(10, 7, 5),
            );
        }
    } else {
        for z in [4., 27.] {
            // Little bridges.
            s.block(c, [0., z, 4.6, 1.6], 1.5, 1.75);
            for x in [-0.7, 0.7] {
                s.block(c, [0., z + x, 4.6, 0.14], 1.75, 2.4);
            }
        }
        for i in 0..s.steps(5, 3, 0) {
            let p = Vec2::new(-8.4, -30. + 14. * i as f32);
            s.tree(p, 0.7, 4.6 + spread(i));
        }
    }
    for i in 0..s.steps(16, 10, 10) {
        let side = if i % 2 == 0 { 1. } else { -1. };
        let p = Vec2::new(side * (7.6 + 3.4 * spread(i * 3)), -40. + 5.3 * i as f32);
        palm(s, p, 0.7, 6. + 4. * spread(i * 7));
    }
}

/// Where the tunnel ends and the water comes to light.
fn mouth(s: &mut Site, c: Colour, z: f32) {
    s.taper(GRAVEL, [0., z - 4., 19., 9.], 0., 3.6, [14., 4.]);
    s.bay(
        c,
        Vec2::new(0., z + 0.4),
        0.,
        [2.2, 2.6, 3.9],
        [3.6, 1.],
        true,
    );
    s.block(NIGHT, [0., z - 0.4, 2.3, 0.4], 0.8, 2.7);
}

const DARK: Colour = [88, 80, 72];
const RUST: Colour = [122, 98, 78];
const LIGHT: Colour = [142, 118, 94];
const WET: Colour = [58, 54, 50];
const SPAN: Vec2 = Vec2::new(26., 30.);
/// The ledge the stream comes over, how high it is and where.
const LEDGE: f32 = 7.4;
const LIP: f32 = -8.;
const POOL: f32 = 1.3;

/// The dark rock round the falls, once the floor of an ocean. `+z` looks down the wadi.
fn wadi(p: Vec3) -> f32 {
    let q = p.xz();
    let jag = 0.9 * (0.5 * q.x + 0.31 * p.y).sin() * (0.42 * q.y + 0.2).sin()
        + 0.4 * (1.3 * p.y + 0.8 * q.x).sin()
        + 0.3 * (1.1 * q.y - 0.6 * p.y).sin();
    let bank = q.x.abs() - 7.5 - 0.07 * (q.y - LIP).max(0.);
    let wall = 11. + 2.4 * (0.2 * q.y + q.x.signum()).sin();
    let top = LEDGE + 0.4 + (0.9 * bank).clamp(0., wall - LEDGE);
    let land = (p.y - top - jag) * 0.8;
    // Below the ledge the wadi's floor lies open.
    let foot = q - Vec2::new(0., LIP + 7.);
    let below = (foot.length() - 8.5).min((q.x.abs() - 6.8 - 0.05 * q.y).max(LIP + 1. - q.y));
    let mut d = carve(land, below + 0.7 * jag + 0.06 * p.y, 1.4);
    // The stream's groove above it.
    d = carve(
        d,
        (q.x.abs() - 1.7).max(LEDGE - 0.8 - p.y).max(q.y - LIP - 3.),
        0.5,
    );
    // The pool's basin, its rim, and the bed the water leaves by.
    let away = foot.length() - 6.8;
    let rim = 1.7 - 0.03 * (away - 1.2).max(0.) + 0.1 * jag;
    let bed = (q.x - 2.4 - 0.8 * (0.2 * q.y).sin()).abs() < 1.2 && q.y > 0.;
    let floor = if bed {
        0.6
    } else {
        0.62 + (rim - 0.62) * (away / 1.2).clamp(0., 1.)
    };
    d = d.min(0.9 * (p.y - floor));
    let edge = ((q.abs() / SPAN).max_element() - 0.93) * 24.;
    -melt(-d, -(edge.max(p.y - 40.)), 1.)
}

pub(super) fn wurayah(s: &mut Site) {
    let cell = [0.95, 1.7, 3.2][s.steps(0, 1, 2)];
    s.rock_skin(
        wadi,
        [point(-SPAN, -1.5), point(SPAN, 17.)],
        cell,
        [DARK, RUST, LIGHT],
        None,
    );
    s.solid_rock(SPAN, 15.5, 1.8, wadi);
    let n = s.steps(24, 14, 8);
    let mid = Vec2::new(0., LIP + 7.);
    s.post(STREAM, mid, &[(7.4, 0.3), (7.4, POOL), (0., POOL)], n);
    s.block(STREAM, [0., -18.6, 2.9, 20.], LEDGE - 1., LEDGE - 0.35);
    // The way the water goes on, over gravel.
    s.block(STREAM, [2.4, 16., 5., 24.], 0.3, 1.1);
    s.block(WET, [0., LIP - 0.1, 4.6, 0.8], 0.6, LEDGE - 0.7);
    for (x, wide, drop) in [(-0.5, 2., 0.), (1.5, 0.8, 0.3)] {
        s.waterfall(Fall {
            lip: Vec3::new(x, LEDGE - 0.3 - drop, LIP + 0.4),
            out: Vec2::Y,
            wide,
            drop: LEDGE - 0.3 - drop - POOL,
            throw: 1.5,
        });
    }
    for i in 0..s.steps(16, 9, 3) {
        let p = mid + radial(i, 16) * (7.6 + 2.6 * spread(i * 3));
        if p.y > LIP + 3. {
            let r = 0.6 + 1.1 * spread(i * 5);
            s.boulder(if i % 2 == 0 { RUST } else { LIGHT }, p, 0.7, r);
        }
    }
    // Reeds and oleander by the pool.
    for i in 0..s.steps(26, 12, 0) {
        let p = Vec2::new(
            if i % 2 == 0 { 6.4 } else { -6.2 },
            3. + 1.4 * i as f32 * 0.6,
        );
        let h = 1.6 + 1.2 * spread(i * 7);
        s.post(
            [96, 122, 66],
            p,
            &[(0.35, 0.8), (0.5, 0.8 + 0.6 * h), (0., 0.8 + h)],
            5,
        );
    }
}
