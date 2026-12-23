//! The Hassan II Mosque in Casablanca (1993), out over the Atlantic. Its hall is 200 m long and
//! runs toward Mecca in three naves: the middle one 40 m wide and as lofty as a cathedral under a
//! roof of painted cedar that slides open, the side ones 27 m, all on granite pillars faced with
//! *zellige* and joined by great arches. Glass lamps from Murano hang down it.
//!
//! In the model's frame `+x` is the way to Mecca; the minaret stands cornerwise in the middle of
//! the landward side, `+z`. The plan follows the mapped outline.

use super::super::carved::Arches;
use super::super::interiors::{deco_box, solid_box, wall};
use super::super::ornament::{Panel, Quarter};
use super::super::parts::lathe_sides;
use super::*;
use castles::GOLD;

const JADE: Colour = [34, 123, 100];
const TRAVERTINE: Colour = [216, 200, 168];
const STUCCO: Colour = [236, 226, 202];
const GRANITE: Colour = [190, 160, 134];
const CEDAR: Colour = [128, 78, 48];
const DARK_CEDAR: Colour = [92, 56, 38];
const RUST: Colour = [158, 58, 44];
const TEAL: Colour = [36, 110, 122];
const TITANIUM: Colour = [134, 126, 108];
const CRYSTAL: Colour = [250, 236, 196];
const MARBLE: Colour = [222, 208, 180];

/// The floor: the platform's top.
const FLOOR: f32 = 2.0;
/// The hall's outside, `x` and `z`, and how thick its walls are.
const X: [f32; 2] = [-106.0, 98.5];
const Z: [f32; 2] = [-58.5, 47.5];
const WALL: f32 = 2.5;
/// The nave's middle (`z`), half its width, and the outer face of the pillars along it.
const MID: f32 = -5.5;
const NAVE: f32 = 20.0;
const ROW: f32 = 24.0;
/// The ceilings of the side naves and of the middle one, and the walls' tops over them.
const LOW: f32 = 25.0;
const LOW_TOP: f32 = 27.0;
const HIGH: f32 = 44.0;
const HIGH_TOP: f32 = 46.0;
/// The arcades' bays, their pillars' length and where their arches spring.
const BAYS: usize = 10;
const PILLAR: f32 = 4.4;
const SPRING: f32 = 13.5;
/// Half a doorway and its head: the west end's three, and the long sides' two each.
const DOOR: [f32; 2] = [2.6, 11.0];
const SIDE_DOORS: [f32; 2] = [-63.0, 57.0];
const END_DOORS: [f32; 3] = [MID - 37.0, MID, MID + 37.0];
/// The minaret's middle.
const MINARET: Vec2 = Vec2::new(-5.5, 55.5);

const ARCH: Arches = Arches {
    wall: STUCCO,
    under: MARBLE,
    point: 0.3,
    segs: 10,
};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The arcades' arch `i` from the west: its span and springing.
fn bay(i: usize) -> [f32; 3] {
    let (x0, x1) = (X[0] + WALL, X[1] - WALL);
    let step = (x1 - x0 + PILLAR) / BAYS as f32;
    let from = x0 + step * i as f32;
    [from, from + step - PILLAR, SPRING]
}

/// Zellige: stars of green, blue and white.
fn zellige(k: usize, j: usize, q: Quarter) -> Colour {
    match ((k + j) % 2, q) {
        (0, Quarter::Foot | Quarter::Head) => JADE,
        (0, _) => STUCCO,
        (_, Quarter::Foot | Quarter::Head) => TEAL,
        _ => GOLD,
    }
}

/// Carved plaster over the arches: cream on cream.
fn stucco(k: usize, j: usize, q: Quarter) -> Colour {
    match ((k + j) % 2, q) {
        (0, Quarter::Foot | Quarter::Head) => MARBLE,
        (1, Quarter::Back | Quarter::On) => TRAVERTINE,
        _ => STUCCO,
    }
}

/// Painted cedar.
fn cedar(k: usize, j: usize, q: Quarter) -> Colour {
    match ((k + j) % 2, q) {
        (0, Quarter::Foot | Quarter::Head) => GOLD,
        (0, _) => RUST,
        (_, Quarter::Foot | Quarter::Head) => JADE,
        _ => CEDAR,
    }
}

pub(super) fn hassan_ii(s: &mut Site) {
    s.block(PALE, [0., 0., 216., 156.], -2., FLOOR);
    roofs(s);
    if s.near() {
        shell(&mut s.m);
        arcades(&mut s.m, s.lod);
        linings(&mut s.m, s.lod);
        doors_and_lamps(&mut s.m);
        fittings(&mut s.m, s.lod);
    } else {
        let mid = [0.5 * (X[0] + X[1]), 0.5 * (Z[0] + Z[1])];
        let [l, w] = [X[1] - X[0], Z[1] - Z[0]];
        s.block(TRAVERTINE, [mid[0], mid[1], l, w], FLOOR, LOW_TOP);
        s.block(TRAVERTINE, [mid[0], MID, l, 2. * ROW], LOW_TOP, HIGH_TOP);
    }
    facades(s);
    let mut tower = Site {
        founded: false,
        m: Model::default(),
        lod: s.lod,
        phase: None,
    };
    minaret(&mut tower);
    s.m.extend_placed(tower.m, MINARET, PI * 0.25);
}

/// The green-tiled roofs: a lean-to over each side nave and the great hipped one.
fn roofs(s: &mut Site) {
    let x = 0.5 * (X[0] + X[1]);
    let l = X[1] - X[0];
    s.taper(
        JADE,
        [x, MID, l + 2., 2. * ROW + 2.],
        HIGH_TOP,
        56.,
        [150., 12.],
    );
    // The part that slides away, on its rails.
    s.taper(JADE, [-1.3, MID, 77.5, 34.], 52., 60., [66., 10.]);
    s.block(GOLD, [-1.3, MID, 60., 0.8], 60., 60.8);
    for (edge, side) in [(Z[0], -1.), (Z[1], 1.)] {
        let ridge = MID + side * ROW;
        let n = 4;
        for i in 0..n {
            let t = |k: usize| k as f32 / n as f32;
            let at = |k: usize| (edge + (ridge - edge) * t(k), LOW_TOP + 9. * t(k));
            let ((z0, y0), (z1, y1)) = (at(i), at(i + 1));
            let quad = [
                v(X[0], y0, z0),
                v(X[1], y0, z0),
                v(X[1], y1, z1),
                v(X[0], y1, z1),
            ];
            face(s.m.part(JADE), &quad, v(0., 1., side));
            let (lo, hi) = (z0.min(z1), z0.max(z1));
            s.m.collide(
                v(x, 0.5 * (LOW_TOP + y1), 0.5 * (lo + hi)),
                v(l, y1 - LOW_TOP, hi - lo),
            );
        }
        for x in X {
            let end = [
                v(x, LOW_TOP, edge),
                v(x, LOW_TOP, ridge),
                v(x, LOW_TOP + 9., ridge),
            ];
            face(s.m.part(TRAVERTINE), &end, v(x, 0., 0.));
        }
        s.block(
            GOLD,
            [x, edge + side * 0.3, l + 1.2, 0.7],
            LOW_TOP - 0.8,
            LOW_TOP + 0.4,
        );
    }
}

/// The hall's walls, open at its doors, and the roofs' undersides.
fn shell(m: &mut Model) {
    let c = TRAVERTINE;
    let doorway = |mid: &f32| [mid - DOOR[0], mid + DOOR[0], DOOR[1]];
    let y = [FLOOR, LOW_TOP];
    let sides = SIDE_DOORS.each_ref().map(doorway);
    let ends = END_DOORS.each_ref().map(doorway);
    wall(m, c, true, X, [Z[0], Z[0] + WALL], y, &sides);
    wall(m, c, true, X, [Z[1] - WALL, Z[1]], y, &sides);
    let inner = [Z[0] + WALL, Z[1] - WALL];
    wall(m, c, false, inner, [X[0], X[0] + WALL], y, &ends);
    wall(m, c, false, inner, [X[1] - WALL, X[1]], y, &[]);
    let nave = [MID - ROW, MID + ROW];
    for x in [[X[0], X[0] + WALL], [X[1] - WALL, X[1]]] {
        wall(m, c, false, nave, x, [LOW_TOP, HIGH_TOP], &[]);
    }
    for z in [[Z[0], nave[0]], [nave[1], Z[1]]] {
        solid_box(m, c, v(X[0], LOW, z[0]), v(X[1], LOW_TOP, z[1]));
    }
    solid_box(m, c, v(X[0], HIGH, nave[0]), v(X[1], HIGH_TOP, nave[1]));
}

/// The two rows of pillars, the arches between them, and the walls they carry.
fn arcades(m: &mut Model, lod: Lod) {
    let bays: Vec<[f32; 3]> = (0..BAYS).map(bay).collect();
    let along = [X[0] + WALL, X[1] - WALL];
    let segs = if lod == Lod::Full { 10 } else { 6 };
    let arch = Arches { segs, ..ARCH };
    for side in [-1., 1.] {
        let across = [side * NAVE, side * ROW].map(|z| MID + z);
        let across = [across[0].min(across[1]), across[0].max(across[1])];
        arch.wall(m, true, along, across, [FLOOR, HIGH], &bays);
        for i in 0..BAYS - 1 {
            // Granite under the springing, its foot in zellige, a carved block over it.
            let x = [bay(i)[1], bay(i + 1)[0]];
            let grown = |d: f32, y: [f32; 2]| {
                (
                    v(x[0] - d, y[0], across[0] - d),
                    v(x[1] + d, y[1], across[1] + d),
                )
            };
            let (lo, hi) = grown(0.06, [FLOOR + 4., SPRING - 1.2]);
            deco_box(m, GRANITE, lo, hi);
            let (lo, hi) = grown(0.3, [SPRING - 1.2, SPRING]);
            deco_box(m, MARBLE, lo, hi);
            let (lo, hi) = grown(0.25, [FLOOR, FLOOR + 0.5]);
            deco_box(m, GRANITE, lo, hi);
            if lod == Lod::Full {
                dado(m, x, across);
            }
        }
    }
}

/// Zellige round the foot of a pillar.
fn dado(m: &mut Model, x: [f32; 2], z: [f32; 2]) {
    let mid = [0.5 * (x[0] + x[1]), 0.5 * (z[0] + z[1])];
    let half = [0.5 * (x[1] - x[0]), 0.5 * (z[1] - z[0])];
    for (out, off, wide) in [
        (Vec3::X, half[0], half[1]),
        (Vec3::NEG_X, half[0], half[1]),
        (Vec3::Z, half[1], half[0]),
        (Vec3::NEG_Z, half[1], half[0]),
    ] {
        let p = Panel::wall(v(mid[0], FLOOR, mid[1]) + out * off, out);
        let (lo, hi) = (Vec2::new(-wide, 0.5), Vec2::new(wide, 4.));
        p.tiles(m, [lo, hi], 1.4, &zellige);
    }
}

/// The painted ceilings, the carved plaster over the arches, the zellige along the walls and the
/// marble floor with its carpets.
fn linings(m: &mut Model, lod: Lod) {
    let cell = if lod == Lod::Full { 1.0 } else { 3.0 };
    let (x0, x1) = (X[0] + WALL, X[1] - WALL);
    let mid = 0.5 * (x0 + x1);
    let half = 0.5 * (x1 - x0);
    let v2 = Vec2::new;
    let over = Panel::ceiling(v(mid, HIGH, MID), Vec3::Z);
    over.tiles(m, [v2(-half, -NAVE), v2(half, NAVE)], 4. * cell, &cedar);
    for i in 0..=2 * BAYS {
        // Beams across the nave.
        let x = x0 + (x1 - x0) * i as f32 / (2 * BAYS) as f32;
        let (lo, hi) = (
            v(x - 0.4, HIGH - 1.3, MID - NAVE),
            v(x + 0.4, HIGH, MID + NAVE),
        );
        deco_box(m, DARK_CEDAR, lo, hi);
    }
    for side in [-1., 1.] {
        let wall_z = if side < 0. { Z[0] + WALL } else { Z[1] - WALL };
        let row = MID + side * ROW;
        let low = Panel::ceiling(v(mid, LOW, 0.5 * (wall_z + row)), Vec3::Z);
        let wide = 0.5 * (wall_z - row).abs();
        low.tiles(m, [v2(-half, -wide), v2(half, wide)], 5. * cell, &cedar);
        let out = v(0., 0., -side);
        let nave = Panel::wall(v(mid, 0., MID + side * NAVE), out);
        nave.tiles(m, [v2(-half, 27.), v2(half, 34.)], 3.5 * cell, &stucco);
        nave.fill(m, JADE, 0.05, v2(-half, 25.8), v2(half, 26.6));
        nave.tiles(m, [v2(-half, 41.), v2(half, 42.7)], 1.7 * cell, &zellige);
        // Windows of coloured glass, high under the roof.
        for i in 0..BAYS {
            let [a, b, _] = bay(i);
            let x = (0.5 * (a + b) - mid) * -side;
            let arch = [
                [-1.8, 35.],
                [1.8, 35.],
                [1.8, 38.6],
                [0., 40.4],
                [-1.8, 38.6],
            ];
            for d in [-4.5, 0., 4.5] {
                let pane = arch.map(|q| nave.point(Vec2::new(x + d + q[0], q[1])) + out * 0.08);
                face(m.glass_part([176, 214, 206]), &pane, out);
            }
        }
        let aisle = Panel::wall(v(mid, 0., wall_z), out);
        let mut from = -half;
        for door in SIDE_DOORS
            .map(|x| (x - mid) * -side)
            .into_iter()
            .rev()
            .chain([half + 9.])
        {
            // The doors lie the other way round on the wall that looks the other way.
            let (a, b) = (door - DOOR[0] - 0.5, door + DOOR[0] + 0.5);
            if a > from {
                let to = a.min(half);
                aisle.tiles(
                    m,
                    [v2(from, FLOOR), v2(to, FLOOR + 5.)],
                    1.6 * cell,
                    &zellige,
                );
                aisle.fill(m, GOLD, 0.05, v2(from, FLOOR + 5.), v2(to, FLOOR + 5.3));
            }
            from = b;
        }
        balcony(m, side, wall_z);
    }
    let ground = Panel::floor(v(mid, FLOOR, MID), Vec3::Z);
    ground.tiles(
        m,
        [v2(-half, -50.), v2(half, 50.)],
        10. * cell,
        &|k, j, q| match q {
            Quarter::Foot | Quarter::Head if (k + j) % 2 == 0 => MARBLE,
            Quarter::Back | Quarter::On if (k + j) % 2 == 1 => MARBLE,
            _ => STUCCO,
        },
    );
    // `right` on this floor runs west. Rows of red carpet across the head of the nave, and the floor of glass over the sea.
    for i in 0..9 {
        let x = 6.2 * i as f32 - 0.94 * half;
        ground.fill(m, RUST, 0.06, v2(x, -NAVE + 3.), v2(x + 5.2, NAVE - 3.));
        ground.fill(
            m,
            GOLD,
            0.08,
            v2(x + 0.4, -NAVE + 3.),
            v2(x + 0.6, NAVE - 3.),
        );
    }
    let sea = [v2(50., -5.), v2(70., -5.), v2(70., 5.), v2(50., 5.)];
    let sea = sea.map(|q| ground.point(q) + Vec3::Y * 0.08);
    face(m.glass_part(WATER), &sea, Vec3::Y);
}

/// The women's gallery, hung in carved cedar along a side nave.
fn balcony(m: &mut Model, side: f32, wall_z: f32) {
    let edge = wall_z - side * 7.;
    let (z0, z1) = (edge.min(wall_z), edge.max(wall_z));
    for [a, b] in [
        [X[0] + WALL + 8., SIDE_DOORS[0] - 6.],
        [SIDE_DOORS[0] + 6., -32.],
        [22., SIDE_DOORS[1] - 6.],
    ] {
        solid_box(m, CEDAR, v(a, 12.4, z0), v(b, 13.2, z1));
        let rail = edge + side * 0.3;
        solid_box(
            m,
            DARK_CEDAR,
            v(a, 13.2, rail.min(edge)),
            v(b, 14.6, rail.max(edge)),
        );
        let p = Panel::wall(v(0.5 * (a + b), 0., edge), v(0., 0., -side));
        let half = 0.5 * (b - a);
        p.tiles(
            m,
            [Vec2::new(-half, 12.4), Vec2::new(half, 14.6)],
            1.1,
            &cedar,
        );
    }
}

/// The prayer niche toward Mecca, and the lamps of Murano glass.
fn fittings(m: &mut Model, lod: Lod) {
    let x = X[1] - WALL;
    let p = Panel::wall(v(x, 0., MID), Vec3::NEG_X);
    let v2 = Vec2::new;
    for [a, b] in [
        [v2(-NAVE, FLOOR), v2(-9., 20.)],
        [v2(9., FLOOR), v2(NAVE, 20.)],
        [v2(-NAVE, 20.), v2(NAVE, 27.)],
    ] {
        p.tiles(m, [a, b], 2., &stucco);
    }
    p.tiles(m, [v2(-9., FLOOR), v2(9., 20.)], 1.2, &zellige);
    for (w, h, lift, c) in [
        (6.4, 18.0, 0.08, STUCCO),
        (5.8, 17.2, 0.1, JADE),
        (4.6, 14.8, 0.12, MARBLE),
        (3.8, 13.4, 0.14, TEAL),
        (3.0, 11.8, 0.16, STUCCO),
    ] {
        // A horseshoe's shoulders draw in again at its foot.
        let y = h - 1.7 * w;
        let ring = [
            [-0.86 * w, FLOOR],
            [0.86 * w, FLOOR],
            [0.86 * w, y - 0.4 * w],
            [w, y],
            [0.86 * w, y + 0.7 * w],
            [0.45 * w, y + 1.35 * w],
            [0., h],
            [-0.45 * w, y + 1.35 * w],
            [-0.86 * w, y + 0.7 * w],
            [-w, y],
            [-0.86 * w, y - 0.4 * w],
        ];
        p.paint(m, c, lift, &ring.map(Vec2::from));
    }
    let n = if lod == Lod::Full { 10 } else { 6 };
    for i in 0..BAYS {
        let [a, b, _] = bay(i);
        let x = 0.5 * (a + b);
        lustre(m, v(x, HIGH, MID), [15., 3.4], n);
        for side in [-1., 1.] {
            // None where the minaret's corner comes in.
            let z = MID + side * 37.;
            if (Vec2::new(x, z) - MINARET).length() > 24. {
                lustre(m, v(x, LOW, z), [6., 2.], n);
            }
        }
    }
}

/// A lamp hung `[drop, r]` from `from`: three crowns of lit glass on gilded rings.
fn lustre(m: &mut Model, from: Vec3, [drop, r]: [f32; 2], n: usize) {
    let c = from.xz();
    let foot = from.y - drop;
    deco_box(
        m,
        GOLD,
        v(c.x - 0.06, foot + 1.6 * r, c.y - 0.06),
        v(c.x + 0.06, from.y, c.y + 0.06),
    );
    for (k, wide) in [(0, 0.55), (1, 1.0), (2, 0.6)] {
        let y = foot + 0.55 * r * k as f32;
        let w = wide * r;
        let glass = [(0.35 * w, y), (0.95 * w, y + 0.12 * r), (w, y + 0.3 * r)];
        lathe_sides(m.glass_part(CRYSTAL), c, &glass, n, 0.);
        let rim = [
            (w, y + 0.3 * r),
            (1.04 * w, y + 0.36 * r),
            (0.3 * w, y + 0.42 * r),
        ];
        lathe_sides(m.part(GOLD), c, &rim, n, 0.);
    }
    m.collide(v(c.x, foot + 0.8 * r, c.y), v(1.5 * r, 1.6 * r, 1.5 * r));
}

/// Tall blind arches down the outer walls, faced with green zellige.
fn facades(s: &mut Site) {
    if !s.near() {
        return;
    }
    let mid = 0.5 * (X[0] + X[1]);
    let v2 = Vec2::new;
    let m = &mut s.m;
    let mut arch = |p: &Panel, x: f32, w: f32, h: f32| {
        for (w, h, lift, c) in [
            (w, h, 0.05, JADE),
            (0.82 * w, h - 1.0, 0.09, STUCCO),
            (0.6 * w, h - 2.6, 0.13, DARK),
        ] {
            let y = h - 1.25 * w;
            let ring = [
                [-w, FLOOR],
                [w, FLOOR],
                [w, y],
                [0.6 * w, y + 0.8 * w],
                [0., h],
                [-0.6 * w, y + 0.8 * w],
                [-w, y],
            ];
            p.paint(m, c, lift, &ring.map(|q| Vec2::from(q) + Vec2::X * x));
        }
    };
    for (z, side) in [(Z[0], -1.), (Z[1], 1.)] {
        let p = Panel::wall(v(mid, 0., z), v(0., 0., side));
        for i in 0..BAYS {
            let [a, b, _] = bay(i);
            let x = 0.5 * (a + b);
            let door = SIDE_DOORS.iter().any(|d| (d - x).abs() < 9.);
            let tower = side > 0. && (x - MINARET.x).abs() < 14.;
            if !door && !tower {
                arch(&p, (x - mid) * side, 5.4, 21.);
            }
        }
    }
    // Round each door a frame of the same tiles, open in the middle.
    let mut frame = |p: &Panel, x: f32| {
        for s in [-1., 1.] {
            let (a, b) = (s * (DOOR[0] + 0.2), s * (DOOR[0] + 2.4));
            p.tiles(
                m,
                [v2(x + f32::min(a, b), FLOOR), v2(x + f32::max(a, b), 16.)],
                1.1,
                &zellige,
            );
        }
        let w = DOOR[0] + 0.2;
        p.tiles(m, [v2(x - w, DOOR[1] + 0.2), v2(x + w, 16.)], 1.1, &zellige);
        p.fill(m, GOLD, 0.05, v2(x - w - 2.4, 16.), v2(x + w + 2.4, 16.6));
    };
    for (z, side) in [(Z[0], -1.), (Z[1], 1.)] {
        let p = Panel::wall(v(mid, 0., z), v(0., 0., side));
        for x in SIDE_DOORS {
            frame(&p, (x - mid) * side);
        }
    }
    let west = Panel::wall(v(X[0], 0., MID), Vec3::NEG_X);
    for z in END_DOORS {
        frame(&west, z - MID);
    }
}

fn doors_and_lamps(m: &mut Model) {
    let doorway = |mid: &f32| [mid - DOOR[0], mid + DOOR[0], DOOR[1]];
    let ends = END_DOORS.each_ref().map(doorway);
    let sides = SIDE_DOORS.each_ref().map(doorway);
    let deep = 0.5 * WALL;
    m.hang_doors(TITANIUM, false, &ends, [X[0] + deep, 1.], FLOOR);
    m.hang_doors(TITANIUM, true, &sides, [Z[0] + deep, 1.], FLOOR);
    m.hang_doors(TITANIUM, true, &sides, [Z[1] - deep, -1.], FLOOR);
    let hall = [
        v(X[0] + WALL - 0.2, 1.5, Z[0] + WALL - 0.2),
        v(X[1] - WALL + 0.2, HIGH + 0.2, Z[1] - WALL + 0.2),
    ];
    for x in [-82., -28., 26., 78.] {
        m.light(v(x, 25., MID), 30., hall);
        for side in [-1., 1.] {
            m.light(v(x + 8., 15., MID + side * 38.), 17., hall);
        }
    }
}

/// The minaret about the origin: 172 m of shaft, the lantern and three gilded globes.
fn minaret(s: &mut Site) {
    s.block(WHITE, [0., 0., 25., 25.], 0., 165.);
    for sign in [-1., 1.] {
        for y in [[37., 88.], [92., 148.]] {
            s.block(JADE, [0., 12.5 * sign, 15., 0.6], y[0], y[1]);
            s.block(JADE, [12.5 * sign, 0., 0.6, 15.], y[0], y[1]);
        }
        if !s.near() {
            continue;
        }
        for i in 0..10 {
            let y = 38. + 11. * i as f32;
            for d in [-7., 7.] {
                let rod = |s: &mut Site, at: &dyn Fn(f32, f32) -> Vec3| {
                    s.rod(PALE, at(d, y), at(-d, y + 11.), 0.55);
                };
                rod(s, &|u, y| v(u, y, 12.8 * sign));
                rod(s, &|u, y| v(12.8 * sign, y, u));
            }
        }
    }
    s.block(JADE, [0., 0., 27., 27.], 160., 165.);
    s.block(PALE, [0., 0., 27.4, 27.4], 165., 166.5);
    s.block(WHITE, [0., 0., 14., 14.], 166.5, 190.);
    s.block(JADE, [0., 0., 15., 15.], 184., 188.);
    s.taper(JADE, [0., 0., 16., 16.], 190., 198., [2., 2.]);
    s.roundel(
        GOLD,
        [0., 0.],
        &[
            (0.8, 197.),
            (2.6, 200.),
            (0.7, 202.8),
            (1.7, 204.6),
            (0.5, 206.4),
            (0., 210.),
        ],
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interiors::probe::{blocked, hits};

    fn mosque() -> Model {
        let mut s = Site {
            founded: false,
            m: Model::default(),
            lod: Lod::Full,
            phase: None,
        };
        hassan_ii(&mut s);
        s.m
    }

    #[test]
    fn the_nave_is_clear_from_the_west_doors_to_the_niche() {
        let m = mosque();
        let open = |a: Vec3, b: Vec3| assert_eq!(blocked(&m, a, b), None);
        open(v(-112., 6., MID), v(94., 6., MID));
        open(v(-20., 6., MID), v(-20., 41., MID));
        let [a, b, _] = bay(6);
        let x = 0.5 * (a + b);
        open(v(x, 8., Z[0] + 9.), v(x, 8., MID + 40.));
        for p in [
            v(x, 26., MID + 37.),
            v(x, 45., MID),
            v(x, 30., MID + 22.),
            v(97., 6., MID),
        ] {
            assert!(hits(&m.colliders, p, 0.3), "{p} is open");
        }
    }

    #[test]
    fn the_minaret_stands_cornerwise_in_the_landward_wall() {
        let m = mosque();
        let at = |x: f32, z: f32| hits(&m.colliders, v(MINARET.x + x, 100., MINARET.y + z), 0.1);
        assert!(at(0., 17.) && at(17., 0.) && at(0., 0.));
        assert!(!at(12., 12.));
    }
}
