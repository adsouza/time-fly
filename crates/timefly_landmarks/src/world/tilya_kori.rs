//! The mosque of the Tilya-Kori madrasa, the gilded one: in the middle of the west range a square
//! hall under a dome never finished until the 1970s, its walls and ceiling covered in *kundal*,
//! gilded relief over blue. The ceiling is flat; its leaves shrink toward the middle so that it
//! seems a dome. Low vaulted galleries open from both its sides.
//!
//! In its own frame: `-x` toward Mecca, `+x` out to the court, the hall's middle on the axis.

use super::super::carved::Arches;
use super::super::doors::Door;
use super::super::interiors::{column, deco_box, guard, solid_box, wall};
use super::super::ornament::{Faces, Panel, Quarter, lining};
use super::*;
use castles::GOLD;

const OCHRE: Colour = [193, 152, 98];
const LAPIS: Colour = [28, 58, 122];
const INK: Colour = [20, 38, 84];
const LEAF: Colour = [236, 190, 88];
const RUST: Colour = [150, 62, 44];
const MARBLE: Colour = [226, 220, 204];
const TURQUOISE: Colour = [52, 150, 164];
const PLASTER: Colour = [232, 220, 192];
const OAK: Colour = [104, 70, 44];

const FLOOR: f32 = 0.95;
/// Half the hall and its walls' outer face; where the walls end, the ceiling and the roof.
const HALF: f32 = 7.4;
pub(super) const OUT: f32 = 9.4;
const WALL_TOP: f32 = 9.8;
const CEILING: f32 = 14.0;
const ROOF: f32 = 15.0;
/// The galleries: how far along `z` they reach, their sides (`x`), their vaults' feet and roof.
pub(super) const GALLERY_Z: f32 = 23.6;
const GALLERY_X: [f32; 2] = [-9.4, 0.2];
const GALLERY_TOP: f32 = 12.0;
/// The arches: to the galleries and to the court, half their width and their springing.
const SIDE: [f32; 2] = [2.0, 3.8];
const DOOR: [f32; 2] = [1.4, 4.6];

const ARCH: Arches = Arches {
    wall: LAPIS,
    under: LEAF,
    point: 0.7,
    segs: 8,
};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Gilded leaves over blue.
fn kundal(k: usize, j: usize, q: Quarter) -> Colour {
    match ((k + j) % 2, q) {
        (0, Quarter::Foot | Quarter::Head) => LEAF,
        (0, _) => LAPIS,
        (_, Quarter::Foot) => RUST,
        (_, Quarter::Head) => LEAF,
        _ => INK,
    }
}

/// The hall and its galleries.
pub(super) fn mosque(lod: Lod) -> Model {
    let mut m = Model::default();
    hall(&mut m);
    ceiling(&mut m, lod);
    walls(&mut m, if lod == Lod::Full { 0.75 } else { 2.0 });
    mihrab(&mut m);
    for side in [-1., 1.] {
        gallery(&mut m, side, lod);
    }
    entrance(&mut m);
    let room = [
        v(-HALF - 0.2, 0.5, -HALF - 0.2),
        v(HALF + 0.2, CEILING + 0.2, HALF + 0.2),
    ];
    for z in [-3.4, 3.4] {
        m.light(v(0., 6.6, z), 7.5, room);
    }
    m.light(v(0., 11., 0.), 7., room);
    m
}

/// The hall's four walls and its roof.
fn hall(m: &mut Model) {
    let outer = Arches {
        wall: OCHRE,
        ..ARCH
    };
    let y = [0., ROOF - 0.6];
    for s in [-1., 1.] {
        let across = [f32::min(s * HALF, s * OUT), f32::max(s * HALF, s * OUT)];
        let side = [GALLERY_MID - SIDE[0], GALLERY_MID + SIDE[0], SIDE[1]];
        outer.wall(m, true, [-OUT, OUT], across, y, &[side]);
    }
    wall(m, OCHRE, false, [-HALF, HALF], [-OUT, -HALF], y, &[]);
    let door = [-DOOR[0], DOOR[0], DOOR[1]];
    wall(m, OCHRE, false, [-HALF, HALF], [HALF, OUT], y, &[door]);
    solid_box(m, OCHRE, v(-OUT, ROOF - 0.7, -OUT), v(OUT, ROOF, OUT));
    solid_box(m, PLASTER, v(-OUT, 0., -OUT), v(OUT, FLOOR, OUT));
    let p = Panel::floor(v(0., FLOOR, 0.), Vec3::X);
    p.fill(
        m,
        RUST,
        0.02,
        Vec2::splat(-HALF + 0.4),
        Vec2::splat(HALF - 0.4),
    );
    let rug = |k: usize, j: usize, q: Quarter| match q {
        Quarter::Foot | Quarter::Head => RUST,
        _ if (k + j).is_multiple_of(2) => LEAF,
        _ => INK,
    };
    let lo = Vec2::splat(-HALF + 1.);
    p.tiles(m, [lo, -lo], 1.6, &rug);
}

/// The middle of the galleries across `x`, where the arches to them stand.
const GALLERY_MID: f32 = 0.5 * (GALLERY_X[0] + GALLERY_X[1]) + 0.6;

/// The pendentives from the square to a ring, and the flat ceiling painted as a dome.
fn ceiling(m: &mut Model, lod: Lod) {
    let (n, rows) = if lod == Lod::Full { (40, 12) } else { (20, 4) };
    let square = |turn: f32| (HALF - 0.05) / turn.cos().abs().max(turn.sin().abs());
    let ring = HALF - 0.6;
    let at = |u: f32, w: f32| {
        let turn = TAU * u + 0.25 * PI;
        let ease = w * w * (3. - 2. * w);
        let r = square(turn) + (ring - square(turn)) * ease;
        v(
            r * turn.cos(),
            WALL_TOP + (CEILING - WALL_TOP) * w,
            r * turn.sin(),
        )
    };
    let middle = v(0., 0.5 * (WALL_TOP + CEILING), 0.);
    lining(m, [n, 5], &at, Faces::Toward(middle), &|k, j, q| {
        if j == 4 { LEAF } else { kundal(k, j, q) }
    });
    guard(m, Vec2::ZERO, [16, 3], 1.4, &at);
    // Each ring of leaves narrower than the last, as if it curved away.
    let disc = |u: f32, w: f32| {
        let turn = TAU * u + 0.25 * PI;
        let r = ring * (1. - w).powf(1.35);
        v(r * turn.cos(), CEILING, r * turn.sin())
    };
    let paint = |k: usize, j: usize, q: Quarter| match (j % 4, q) {
        _ if j + 1 == rows => LEAF,
        (3, _) => LEAF,
        (1, Quarter::Foot | Quarter::Head) => TURQUOISE,
        _ => kundal(k, j, q),
    };
    lining(m, [n, rows], &disc, Faces::Toward(middle), &paint);
}

/// The kundal on the walls, in tall panels between gilded pilasters over a dado of onyx.
fn walls(m: &mut Model, cell: f32) {
    let v2 = Vec2::new;
    for out in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let p = Panel::wall(-out * HALF, out);
        // Each wall's opening: its middle along the panel, half its width and its crown.
        let (mid, half, crown) = if out == Vec3::NEG_X {
            (0., DOOR[0], DOOR[1])
        } else if out == Vec3::X {
            (0., 1.9, 7.4)
        } else {
            let along = GALLERY_MID * p.right.x;
            let [half, spring] = SIDE;
            (along, half, ARCH.crown([-half, half, spring]))
        };
        let (a, b) = (mid - half - 0.35, mid + half + 0.35);
        for [x0, x1] in [[-HALF, a], [b, HALF]] {
            if x1 - x0 < 0.3 {
                continue;
            }
            p.fill(m, MARBLE, 0.03, v2(x0, FLOOR), v2(x1, 2.5));
            p.fill(m, LEAF, 0.05, v2(x0, 2.5), v2(x1, 2.7));
            p.tiles(m, [v2(x0, 2.7), v2(x1, WALL_TOP - 0.8)], cell, &kundal);
            for x in [x0 + 0.12, x1 - 0.12] {
                p.fill(m, LEAF, 0.06, v2(x - 0.12, FLOOR), v2(x + 0.12, WALL_TOP));
            }
        }
        p.tiles(
            m,
            [v2(a, crown + 0.3), v2(b, WALL_TOP - 0.8)],
            cell,
            &kundal,
        );
        p.fill(m, LEAF, 0.05, v2(a, crown + 0.05), v2(b, crown + 0.3));
        // A frieze of script in gold on ink.
        p.fill(m, INK, 0.07, v2(-HALF, WALL_TOP - 0.8), v2(HALF, WALL_TOP));
        for i in 0..if cell < 1. { 24 } else { 0 } {
            let x = HALF * (2. * (i as f32 + 0.5) / 24. - 1.);
            let tall = 0.2 + 0.3 * ((i * 7 % 5) as f32 / 4.);
            p.fill(
                m,
                LEAF,
                0.09,
                v2(x - 0.24, WALL_TOP - 0.65),
                v2(x + 0.2, WALL_TOP - 0.55),
            );
            p.fill(
                m,
                LEAF,
                0.09,
                v2(x, WALL_TOP - 0.65),
                v2(x + 0.09, WALL_TOP - 0.6 + tall),
            );
        }
    }
}

/// The marble niche in its gilded frame, and the marble pulpit by it.
fn mihrab(m: &mut Model) {
    let p = Panel::wall(v(-HALF, 0., 0.), Vec3::X);
    let arch = |w: f32, h: f32| {
        [
            [-w, FLOOR],
            [w, FLOOR],
            [w, h - 1.5 * w],
            [0.6 * w, h - 0.55 * w],
            [0., h],
            [-0.6 * w, h - 0.55 * w],
            [-w, h - 1.5 * w],
        ]
        .map(Vec2::from)
    };
    p.fill(m, LEAF, 0.04, Vec2::new(-1.9, FLOOR), Vec2::new(1.9, 7.4));
    for (w, h, lift, c) in [
        (1.7, 7.1, 0.06, LAPIS),
        (1.5, 6.6, 0.08, MARBLE),
        (1.1, 5.7, 0.1, INK),
        (0.95, 5.3, 0.12, TURQUOISE),
    ] {
        p.paint(m, c, lift, &arch(w, h));
    }
    p.star(m, GOLD, 0.14, Vec2::new(0., 3.6), [0.35, 0.7], 8);
    for k in 0..11 {
        let (y, out) = (FLOOR + 0.3 * k as f32, 0.34 * k as f32);
        let x = -HALF + 4.1 - out;
        deco_box(m, MARBLE, v(x - 0.34, FLOOR, 3.0), v(x, y + 0.3, 4.1));
    }
    m.collide(v(-HALF + 1.4, 2.3, 3.55), v(2.6, 2.7, 1.1));
}

/// A gallery beside the hall on the side `s`: three bays of shallow vaults, white and blue.
fn gallery(m: &mut Model, s: f32, lod: Lod) {
    let [x0, x1] = GALLERY_X;
    let (lo, hi) = (x0 + 1.2, x1 - 1.0);
    let z = |a: f32, b: f32| [f32::min(s * a, s * b), f32::max(s * a, s * b)];
    let y = [0., GALLERY_TOP];
    for across in [[x0, lo], [hi, x1]] {
        wall(m, OCHRE, false, z(OUT, GALLERY_Z), across, y, &[]);
    }
    wall(
        m,
        OCHRE,
        true,
        [lo, hi],
        z(GALLERY_Z - 1., GALLERY_Z),
        y,
        &[],
    );
    let [a, b] = z(OUT, GALLERY_Z);
    solid_box(m, OCHRE, v(x0, 9.6, a), v(x1, GALLERY_TOP, b));
    solid_box(m, PLASTER, v(lo, 0., a), v(hi, FLOOR, b));
    let bays = 3;
    let deep = (GALLERY_Z - 1. - OUT) / bays as f32;
    let cells = if lod == Lod::Full { 8 } else { 4 };
    for k in 0..bays {
        let near = OUT + deep * k as f32;
        let vault = |u: f32, w: f32| {
            let rise = ((PI * u).sin() * (PI * w).sin()).max(0.).powf(0.6);
            v(lo + (hi - lo) * u, 6.6 + 2.8 * rise, s * (near + deep * w))
        };
        let toward = Faces::Toward(v(0., -900., 0.));
        lining(m, [cells, cells], &vault, toward, &|i, j, q| match q {
            Quarter::Foot | Quarter::Head => PLASTER,
            _ if (i + j) % 2 == 0 => LAPIS,
            _ => TURQUOISE,
        });
        for x in [lo + 0.25, hi - 0.25] {
            if k > 0 {
                column(m, MARBLE, Vec2::new(x, s * near), 0.25, [FLOOR, 6.7], 8);
            }
        }
    }
    for (x, out) in [(lo, 1.), (hi, -1.)] {
        let p = Panel::wall(v(x, 0., s * 0.5 * (OUT + GALLERY_Z - 1.)), v(out, 0., 0.));
        let half = 0.5 * (GALLERY_Z - 1. - OUT);
        let v2 = Vec2::new;
        p.fill(m, TURQUOISE, 0.03, v2(-half, FLOOR), v2(half, 2.3));
        p.fill(m, PLASTER, 0.03, v2(-half, 2.3), v2(half, 6.7));
        p.fill(m, LEAF, 0.05, v2(-half, 2.3), v2(half, 2.45));
    }
    let room = [v(lo - 0.1, 0.5, a - 1.), v(hi + 0.1, 9.6, b)];
    m.light(v(GALLERY_MID, 4.6, s * 16.), 7., room);
}

/// The hall's front on the court: a tall blue frame round its door.
fn entrance(m: &mut Model) {
    let p = Panel::wall(v(OUT, 0., 0.), Vec3::X);
    let v2 = Vec2::new;
    let (half, head) = (DOOR[0], DOOR[1]);
    for s in [-1., 1.] {
        let (a, b) = (f32::min(s * half, s * 6.), f32::max(s * half, s * 6.));
        p.tiles(m, [v2(a, FLOOR), v2(b, 12.5)], 1.2, &kundal);
        let edge = [f32::min(s * 6., s * 6.5), f32::max(s * 6., s * 6.5)];
        p.fill(m, TURQUOISE, 0.04, v2(edge[0], FLOOR), v2(edge[1], 13.));
    }
    p.tiles(m, [v2(-half, head), v2(half, 12.5)], 1.2, &kundal);
    p.fill(m, TURQUOISE, 0.04, v2(-6., 12.5), v2(6., 13.));
    let door = Door {
        at: Vec2::new(0.5 * (HALF + OUT), 0.),
        inward: Vec2::NEG_X,
        half_m: half,
        y: [FLOOR, head],
        colour: OAK,
    };
    m.hang_door(door);
    m.light_doorway(&door);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interiors::probe::{blocked, hits};

    #[test]
    fn the_gilded_hall_opens_to_the_court_and_to_its_galleries() {
        let m = mosque(Lod::Full);
        let open = |a: Vec3, b: Vec3| assert_eq!(blocked(&m, a, b), None);
        open(v(14., 3., 0.), v(-6., 3., 0.));
        open(v(0., 2., 0.), v(0., 13.6, 0.));
        open(v(GALLERY_MID, 3., -21.), v(GALLERY_MID, 3., 21.));
        for p in [
            v(0., 14.8, 0.),
            v(8.4, 3., 5.),
            v(-8.4, 3., 0.),
            v(-0.5, 11., 16.),
        ] {
            assert!(hits(&m.colliders, p, 0.3), "{p} is open");
        }
    }
}
