//! Takht-i-Bahi: a monastery on a spur of rock, with the great stupa's court up its steps, a court
//! crowded with small stupas, the monks' square of cells and a tall hall. `+x` runs just south of
//! east, `+z` down the axis from the cells to the great stupa.
use super::*;

const SLATE: Colour = [170, 148, 116];
const FLAG: Colour = [186, 170, 142];
const PLASTER: Colour = [236, 226, 204];
/// The levels of the votive court, the cells and the great stupa's court.
const LOW: f32 = 1.;
const CELLS: f32 = 2.4;
const HIGH: f32 = 4.4;
const VOTIVE: [f32; 4] = [0., 6., 35.4, 15.2];
const SQUARE: [f32; 4] = [2., -20., 32., 34.];
const COURT: [f32; 4] = [0., 25., 24., 21.];
const ASSEMBLY: [f32; 4] = [-25., -14., 17.4, 17.4];
const DARK_ROOMS: [f32; 4] = [-27., 12., 13., 30.];

pub(super) fn monastery(s: &mut Site) {
    let phase = s.phase.unwrap_or("dug");
    let whole = matches!(phase, "first" | "great");
    let c = if whole { PLASTER } else { SLATE };
    s.block(SLATE, [0., -6.6, 37., 9.8], 0., LOW);
    s.block(FLAG, VOTIVE, 0., LOW);
    s.block(FLAG, SQUARE, 0., CELLS);
    s.block(FLAG, COURT, 0., HIGH);
    let axis = 0.;
    s.climb(
        SLATE,
        Vec3::new(axis, LOW, 9.6),
        Vec3::new(axis, HIGH, 14.6),
        2.6,
        0.2,
    );
    s.climb(
        SLATE,
        Vec3::new(axis, LOW, -0.4),
        Vec3::new(axis, CELLS, -3.),
        2.6,
        0.2,
    );
    great_stupa(s, c, whole);
    cells(s, c, whole);
    if phase == "first" {
        for i in 0..5 {
            votive(s, Vec2::new(-13. + 6.5 * i as f32, 4.), 1.4, true);
        }
        return;
    }
    crowd(s, c, whole);
    hall(s, c, whole);
    vaults(s, whole);
    if phase == "lost" {
        for i in 0..s.steps(24, 14, 6) {
            let p = Vec2::new(
                60. * (spread(i * 3 + 2) - 0.5),
                64. * (spread(i * 7 + 1) - 0.5),
            );
            s.taper(
                SLATE,
                [p.x, p.y, 7., 5.],
                0.,
                3.4 + 2.4 * spread(i + 5),
                [3., 2.],
            );
        }
    }
}

/// A chapel open toward `way`, of stone under a dome, or its three walls.
fn chapel(s: &mut Site, c: Colour, p: Vec2, way: Vec2, lo: f32, whole: bool, seed: usize) {
    let tall = if whole {
        3.6
    } else {
        2. + 2.2 * spread(seed * 5 + 3)
    };
    s.placed(p, way.y.atan2(way.x), |s| {
        s.block(c, [-1.05, 0., 0.5, 2.7], lo, lo + tall);
        for side in [-1., 1.] {
            let drop = 0.7 + 0.3 * spread(seed * 3 + side as usize);
            s.block(c, [0.2, side * 1.1, 2., 0.5], lo, lo + tall * drop);
        }
        let kept = whole || spread(seed * 7) > 0.8;
        if kept {
            s.block(c, [0., 0., 2.7, 2.7], lo + tall, lo + tall + 0.4);
            s.cupola(c, Vec2::ZERO, lo + tall + 0.4, 1.2, 1.3);
            if s.full() {
                s.post(
                    c,
                    Vec2::ZERO,
                    &[(0.5, lo + tall + 1.6), (0.3, lo + tall + 2.2)],
                    6,
                );
            }
        }
        if whole && s.near() {
            s.block(FLAG, [-0.4, 0., 1., 1.6], lo, lo + 0.6);
            s.figure(GOLD, Vec2::new(-0.4, 0.), lo + 0.6, 1.9);
        }
    });
}

fn great_stupa(s: &mut Site, c: Colour, whole: bool) {
    let [x, z, l, w] = COURT;
    let steps = [(6.3, 0.9), (5.6, 1.8), (4.8, 2.6)];
    let mut lo = HIGH;
    for (i, (size, y)) in steps.into_iter().enumerate() {
        if whole || i < 3 {
            s.block(c, [x, z + 1., size, size], lo, HIGH + y);
        }
        lo = HIGH + y;
    }
    s.climb(
        c,
        Vec3::new(x, HIGH, z - 4.2),
        Vec3::new(x, HIGH + 2.6, z - 1.4),
        1.8,
        HIGH,
    );
    if whole {
        let p = Vec2::new(x, z + 1.);
        s.post(c, p, &[(2.2, lo), (2.2, lo + 1.7)], s.steps(16, 10, 6));
        s.cupola(c, p, lo + 1.7, 2.2, 2.3);
        s.block(c, [p.x, p.y, 1., 1.], lo + 3.9, lo + 4.6);
        s.beam(GOLD, point(p, lo + 4.6), point(p, lo + 8.2), 0.09);
        for i in 0..5 {
            let y = lo + 5. + 0.6 * i as f32;
            s.post(
                GOLD,
                p,
                &[(1.3 - 0.2 * i as f32, y), (0.1, y + 0.25)],
                s.steps(10, 8, 5),
            );
        }
    }
    for i in 0..6 {
        let v = z + 3.2 * (i as f32 - 2.2);
        for side in [-1., 1.] {
            let p = Vec2::new(x + side * (0.5 * l - 1.5), v);
            chapel(s, c, p, Vec2::X * -side, HIGH, whole, i * 2 + side as usize);
        }
        if i < 5 {
            let p = Vec2::new(x + 3.4 * (i as f32 - 2.), z + 0.5 * w - 1.5);
            chapel(s, c, p, Vec2::NEG_Y, HIGH, whole, i + 40);
        }
    }
}

/// The small stupas of the lower court, and the tall walls of chapels round three sides of it.
fn crowd(s: &mut Site, c: Colour, whole: bool) {
    let [x, z, l, w] = VOTIVE;
    for i in 0..33 {
        let p = Vec2::new(
            x + 2.5 * ((i % 11) as f32 - 5.),
            z + 3.5 * ((i / 11) as f32 - 1.) + 0.6 * spread(i),
        );
        // The way through from stair to stair stays open.
        if p.x.abs() < 2.2 {
            continue;
        }
        votive(s, p, 0.8 + 0.35 * spread(i * 5 + 2), whole);
    }
    for i in 0..7 {
        let v = z + 2.6 * (i as f32 - 2.4);
        if i < 6 {
            for side in [-1., 1.] {
                let p = Vec2::new(x + side * (0.5 * l + 1.), v);
                chapel(s, c, p, Vec2::X * -side, LOW, whole, i * 3 + 7);
            }
        }
        for side in [-1., 1.] {
            let u = x + side * (3.4 + 2.3 * i as f32);
            if u.abs() < 0.5 * l {
                let p = Vec2::new(u, z + 0.5 * w - 0.6);
                chapel(s, c, p, Vec2::NEG_Y, LOW, whole, i * 5 + 60);
            }
        }
    }
    // Colossal figures stood along the wall by the way in.
    let at = [-0.5 * l - 3., z - 4., 1., 12.];
    if whole {
        s.block(c, at, 0., 6.4);
        for i in 0..5 {
            let p = Vec2::new(at[0] - 1.2, at[1] + 2.4 * (i as f32 - 2.));
            s.figure(GOLD, p, 0., 5.4);
        }
    } else {
        s.broken(c, at, 0., 4.2);
    }
}

fn votive(s: &mut Site, p: Vec2, r: f32, whole: bool) {
    let c = if whole { PLASTER } else { SLATE };
    s.block(c, [p.x, p.y, 2.3 * r, 2.3 * r], LOW, LOW + 0.9 * r);
    s.block(c, [p.x, p.y, 2. * r, 2. * r], LOW + 0.9 * r, LOW + 1.5 * r);
    if !whole {
        return;
    }
    let lo = LOW + 1.5 * r;
    let n = s.steps(10, 6, 4);
    s.post(
        c,
        p,
        &[
            (0.8 * r, lo),
            (0.8 * r, lo + 0.7 * r),
            (0.5 * r, lo + 1.4 * r),
            (0., lo + 1.6 * r),
        ],
        n,
    );
    if s.near() {
        let top = lo + 1.6 * r;
        s.post(GOLD, p, &[(0.5 * r, top + 0.3), (0.06, top + 1.4 * r)], 6);
    }
}

/// Fifteen cells round three sides of a square, one room deep and two high.
fn cells(s: &mut Site, c: Colour, whole: bool) {
    let [x, z, l, w] = SQUARE;
    let deep = 5.2;
    let tall = CELLS + 6.6;
    let sides = [
        [x - 0.5 * (l - deep), z, deep, w],
        [x + 0.5 * (l - deep), z, deep, w],
        [x, z - 0.5 * (w - deep), l - 2. * deep, deep],
    ];
    if !whole {
        for (i, at) in sides.into_iter().enumerate() {
            let split = if i < 2 { [1, 6] } else { [6, 1] };
            s.rooms_left(c, at, split, 0.9, [CELLS, 3.2]);
        }
        s.broken(c, [x - 8., z + 0.5 * w - 0.6, 12., 1.2], CELLS, 3.4);
        s.broken(c, [x + 8., z + 0.5 * w - 0.6, 12., 1.2], CELLS, 3.4);
        return;
    }
    for at in sides {
        s.block(c, at, CELLS, tall);
        s.block(
            FLAG,
            [at[0], at[1], at[2] + 0.3, at[3] + 0.3],
            tall,
            tall + 0.4,
        );
    }
    for side in [-1., 1.] {
        s.block(
            c,
            [x + side * 8., z + 0.5 * w - 0.6, 12., 1.2],
            CELLS,
            CELLS + 4.,
        );
        for i in 0..5 {
            let v = z + 5. * (i as f32 - 1.6);
            let u = x + side * (0.5 * l - deep - 0.05);
            for y in [CELLS + 0.1, CELLS + 3.6] {
                s.block(SHADE, [u, v, 0.1, 1.], y, y + 1.9);
                s.block(
                    SHADE,
                    [x + 4. * (i as f32 - 2.), z - 0.5 * w + deep + 0.05, 1., 0.1],
                    y,
                    y + 1.9,
                );
            }
            s.block(TIMBER, [x + side * 7.4, v, 0.3, 0.3], CELLS, CELLS + 3.);
        }
        s.block(
            TIMBER,
            [x + side * 9., z, 3.6, w - 11.],
            CELLS + 3.,
            CELLS + 3.3,
        );
    }
    s.block(POOL, [x + 5., z + 8., 4., 5.], CELLS, CELLS + 0.62);
}

/// The hall where the monks met, its tall walls open to the sky.
fn hall(s: &mut Site, c: Colour, whole: bool) {
    let [x, z, ..] = ASSEMBLY;
    s.block(FLAG, ASSEMBLY, 0., 0.7);
    let doors = [[0., 0.], [0., 0.], [0., 0.], [1.8, 3.]];
    s.room(
        c,
        ASSEMBLY,
        1.1,
        [0.7, if whole { 9.8 } else { 6.4 }],
        doors,
    );
    if !whole {
        for side in [-1., 1.] {
            s.broken(c, [x + side * 8.15, z, 1.1, 17.4], 6.3, 2.2);
            s.broken(c, [x, z + side * 8.15, 15.2, 1.1], 6.3, 2.);
        }
    }
}

/// Ten low rooms under corbelled roofs, dark even at noon, and the terrace over them.
fn vaults(s: &mut Site, whole: bool) {
    let [x, z, l, w] = DARK_ROOMS;
    let top = 4.9;
    for i in 0..=5 {
        let v = z + (w - 1.) * (i as f32 / 5. - 0.5);
        for side in [-1., 1.] {
            s.block(SLATE, [x + side * 3.9, v, 5.2, 1.], 0., top);
        }
    }
    for side in [-1., 1.] {
        s.block(SLATE, [x + side * 0.5 * (l - 0.8), z, 0.8, w], 0., top);
    }
    s.block(FLAG, [x, z, l, w], top, top + 0.6);
    if whole {
        let doors = [[1.4, 2.2], [0., 0.], [1.4, 2.2], [0., 0.]];
        s.room(PLASTER, [x, z, l, w], 0.7, [top + 0.6, top + 3.6], doors);
    }
}
