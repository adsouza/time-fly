//! Susa: the palace of Darius on its mound, and the castle French archaeologists built from its
//! bricks.
//!
//! In the palace `+x` runs north and `+z` east, along the walls mapped by OpenStreetMap.
use super::*;

const TILE_BLUE: Colour = [58, 112, 138];
const TILE_GOLD: Colour = [206, 164, 84];
const CEDAR: Colour = [118, 82, 54];
/// The mound the palace was raised on.
const T: f32 = 15.;
const HALL: Vec2 = Vec2::new(52., 20.);
const BAY: f32 = 8.4;

pub(super) fn palace(s: &mut Site) {
    let whole = s.phase == Some("palace");
    if s.phase == Some("mound") {
        s.taper(EARTH, [0., 0., 268., 276.], 0., 9., [236., 246.]);
        s.taper(EARTH, [0., 4., 236., 246.], 9., 14., [190., 180.]);
        s.taper(EARTH, [HALL.x, HALL.y, 100., 100.], 13., 17., [50., 44.]);
        return;
    }
    let c = if whole { MUD } else { EARTH };
    s.taper(c, [0., 0., 268., 276.], 0., T, [238., 248.]);
    // The ramp up from the royal city, on the east.
    if whole {
        s.climb(
            MUD,
            Vec3::new(-30., 0., 137.6),
            Vec3::new(-30., T, 121.),
            20.,
            0.,
        );
    }
    audience(s);
    rooms(s);
}

fn columns() -> Vec<Vec2> {
    let row = |i: usize| (i as f32 - 2.5) * BAY;
    let mut all = Vec::new();
    for i in 0..36 {
        all.push(Vec2::new(row(i / 6), row(i % 6)));
    }
    for way in [Vec2::X, Vec2::NEG_Y, Vec2::Y] {
        for out in [38.5, 46.8] {
            for k in 0..6 {
                all.push(way * out + way.perp() * row(k));
            }
        }
    }
    all
}

/// The king's audience hall, the twin of Persepolis's.
fn audience(s: &mut Site) {
    let floor = T + 0.8;
    let h = 19.;
    s.with_finish(Finish::Stone, |s| {
        s.block(LIME, [HALL.x - 1., HALL.y, 104., 109.], T, floor);
        for (i, p) in columns().into_iter().enumerate() {
            let share = match s.phase {
                Some("palace") if i < 36 && !s.full() => continue,
                Some("palace") => 1.,
                Some("ruin") => 0.8 * f32::from(spread(i * 3 + 1) < 0.45) * spread(i + 4),
                _ => 0.,
            };
            s.bull_column(p + HALL, floor, [0.9, h], share);
        }
    });
    let hall = [HALL.x, HALL.y, 65., 65.];
    if s.phase != Some("palace") {
        s.with_finish(Finish::Plaster, |s| {
            let mean = if s.phase == Some("ruin") { 4.5 } else { 0.5 };
            for side in [-1., 1.] {
                for half in [-1., 1.] {
                    let (u, v) = (half * 18., side * 30.);
                    s.broken(MUD, [HALL.x + u, HALL.y + v, 28., 4.6], floor, mean);
                    s.broken(MUD, [HALL.x + v, HALL.y + u, 4.6, 28.], floor, mean);
                }
            }
        });
        // A capital or two lies where it fell.
        if s.near() {
            for i in 0..5 {
                let p = HALL + Vec2::new(-20. + 12. * i as f32, 18. - 40. * spread(i));
                s.block(LIME, [p.x, p.y, 3.6, 1.5], floor, floor + 1.5);
                s.block(LIME, [p.x + 2., p.y, 0.8, 0.8], floor, floor + 2.);
            }
        }
        return;
    }
    s.with_finish(Finish::Plaster, |s| {
        let top = floor + h;
        s.room(PLASTER, hall, 4.6, [floor, top], [[4., 11.]; 4]);
        s.block(CEDAR, [HALL.x, HALL.y, 65.4, 65.4], top, top + 1.4);
        s.teeth(TILE_BLUE, [HALL.x, HALL.y, 65.4, 65.4], top + 1.4, 2.8);
        for out in [Vec2::X, Vec2::NEG_Y, Vec2::Y] {
            let size = out.abs() * 19. + out.perp().abs() * 52.;
            let at = HALL + out * 41.6;
            s.block(CEDAR, [at.x, at.y, size.x, size.y], top, top + 1.2);
            s.teeth(TILE_BLUE, [at.x, at.y, size.x, size.y], top + 1.2, 2.4);
        }
        for (x, z) in [(1., -1.), (1., 1.), (-0.96, -1.), (-0.96, 1.)] {
            let at = [HALL.x + x * 41.5, HALL.y + z * 43.8, 19., 20.];
            s.block(PLASTER, at, floor, top + 1.6);
            s.block(
                TILE_BLUE,
                [at[0], at[1], 19.2, 20.2],
                floor + 6.,
                floor + 7.,
            );
            s.teeth(TILE_BLUE, at, top + 1.6, 2.4);
        }
    });
}

/// The royal apartments: long rooms round three courts in a row, walls of glazed archers and lions.
fn rooms(s: &mut Site) {
    const H: f32 = 8.5;
    // `[x0, x1, z0, z1]` of the wings; the gaps between them are the courts.
    let wings: [([f32; 4], f32); 11] = [
        ([-22., -4., -118., -36.], 0.9),
        ([-113., -92., -118., 118.], 0.9),
        ([-92., -22., -118., -100.], 0.9),
        ([-92., -22., -68., -54.], 1.),
        ([-92., -22., -14., 4.], 1.),
        ([-92., -22., 70., 84.], 1.15),
        ([-92., -22., 104., 118.], 0.9),
        ([-22., -4., -36., 118.], 0.95),
        ([-92., -76., -100., -68.], 0.85),
        ([-92., -78., 4., 70.], 1.25),
        ([-92., -74., 84., 104.], 0.8),
    ];
    s.with_finish(Finish::Plaster, |s| {
        for ([x0, x1, z0, z1], k) in wings {
            let [x, z, l, w] = [0.5 * (x0 + x1), 0.5 * (z0 + z1), x1 - x0, z1 - z0];
            let top = T + H * k;
            if s.phase == Some("palace") {
                s.block(PLASTER, [x, z, l, w], T, top);
                s.block(ROOF, [x, z, l + 0.4, w + 0.4], top, top + 0.5);
                s.teeth(TILE_BLUE, [x, z, l, w], top + 0.5, 2.2);
                continue;
            }
            // Only the lines of the walls, laid again in low brick by the archaeologists.
            let mean = if s.phase == Some("ruin") { 2.6 } else { 0.7 };
            for side in [-1., 1.] {
                s.broken(MUD, [x + side * 0.5 * (l - 2.), z, 2., w], T, mean);
                s.broken(MUD, [x, z + side * 0.5 * (w - 2.), l - 4., 2.], T, mean);
            }
            let long = l.max(w);
            for j in 1..(long / 16.) as usize {
                let u = long * j as f32 / (long / 16.).floor() - 0.5 * long;
                if l > w {
                    s.broken(MUD, [x + u, z, 1.6, w - 4.], T, mean * 0.8);
                } else {
                    s.broken(MUD, [x, z + u, l - 4., 1.6], T, mean * 0.8);
                }
            }
        }
        if s.phase != Some("palace") {
            return;
        }
        // Friezes round the great eastern court: archers in rows, in glazed brick.
        for (x, side) in [(-22., -1.), (-78., 1.)] {
            let at = x + side * 0.12;
            s.block(TILE_BLUE, [at, 37., 0.3, 62.], T + 1.2, T + 4.6);
            for i in 0..s.steps(40, 16, 0) {
                let z = 37. + 60. * ((i as f32 + 0.5) / s.steps(40, 16, 1) as f32 - 0.5);
                s.block(TILE_GOLD, [at + side * 0.1, z, 0.3, 0.6], T + 1.7, T + 3.9);
            }
        }
        // The gate on the east.
        s.block(PLASTER, [-57., 116., 26., 6.], T, T + 14.);
        s.teeth(TILE_BLUE, [-57., 116., 26., 6.], T + 14., 2.4);
        s.block(DARK, [-57., 119.1, 5., 0.3], T, T + 9.);
    });
}

const CASTLE: [Vec2; 5] = [
    Vec2::new(-40., -33.),
    Vec2::new(-39., 31.),
    Vec2::new(36., 29.),
    Vec2::new(26., 12.),
    Vec2::new(-10., -33.),
];

/// The castle: long wings round a wedge-shaped court, on a knoll of the old citadel.
pub(super) fn castle(s: &mut Site) {
    const SAND: Colour = [204, 172, 122];
    const WORN_BRICK: Colour = [182, 148, 102];
    // The knoll keeps the castle's own shape, in two banks.
    for (grow, lo, hi) in [(1.3, 0., 2.6), (1.22, 2.6, 5.)] {
        let bank = CASTLE.map(|p| p * grow);
        s.polygon(EARTH, &bank, lo, hi);
    }
    s.with_finish(Finish::Brick, |s| {
        for i in 0..5 {
            let (a, b) = (CASTLE[i], CASTLE[(i + 1) % 5]);
            let long = (b - a).length();
            segment(&mut s.m, SAND, a, b, 5., 14., 8.);
            segment(&mut s.m, ROOF, a, b, 14., 14.3, 7.2);
            let way = (b - a) / long;
            let out = -way.perp();
            let out = if (0.5 * (a + b) - Vec2::new(-10., 0.)).dot(out) < 0. {
                -out
            } else {
                out
            };
            segment(
                &mut s.m,
                WORN_BRICK,
                a + out * 3.9,
                b + out * 3.9,
                13.,
                15.,
                0.9,
            );
            let n = (long / s.steps(2, 6, 40) as f32) as usize;
            for k in 0..n {
                let p = a + way * long * (k as f32 + 0.5) / n as f32 + out * 3.9;
                s.placed(p, way.to_angle(), |s| {
                    s.block(SAND, [0., 0., 0.55 * long / n as f32, 0.7], 15., 16.)
                });
                if k % 2 == 0 && s.near() {
                    let line = arch(0.9, 2.4, true, 3);
                    s.relief(DARK, point(p + out * 0.1, 9.5), out, &line, 0.2);
                }
            }
        }
        // A square keep at one end, round towers on the corners, the gate on the short side.
        for (p, half, top) in [(CASTLE[2], 6., 24.), (CASTLE[0], 5., 19.)] {
            s.taper(
                SAND,
                [p.x, p.y, 2.3 * half, 2.3 * half],
                4.,
                top,
                [2.1 * half, 2.1 * half],
            );
            s.block(
                WORN_BRICK,
                [p.x, p.y, 2.4 * half, 2.4 * half],
                top,
                top + 0.8,
            );
            s.teeth(SAND, [p.x, p.y, 2.4 * half, 2.4 * half], top + 0.8, 2.2);
            for way in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                for y in [8., 13.5] {
                    let line = arch(1.3, 2.8, true, 4);
                    s.relief(DARK, point(p + way * 1.1 * half, y), way, &line, 0.35);
                }
            }
        }
        for i in [1, 3, 4] {
            let p = CASTLE[i];
            let line = [(5., 4.), (4.7, 15.), (5.3, 15.6), (5.3, 16.6)];
            s.turn(SAND, p.into(), &line);
        }
        let gate = Vec2::new(-43.6, 6.);
        s.block(SAND, [gate.x, gate.y, 6., 11.], 4.5, 17.);
        s.teeth(SAND, [gate.x, gate.y, 6., 11.], 17., 2.);
        let line = arch(3.6, 6., true, 5);
        s.relief(
            DARK,
            Vec3::new(gate.x - 3., 5., gate.y),
            Vec2::NEG_X,
            &line,
            0.2,
        );
        s.climb(
            SAND,
            Vec3::new(-51.6, 0., 6.),
            Vec3::new(-46.8, 5., 6.),
            7.,
            0.,
        );
    });
}
