//! The Sistine Chapel, with its frescoes ([`super::super::paintings`]).
//!
//! Built 1473–1481 for Sixtus IV and consecrated on 15 August 1483: a plain brick hall on a
//! battered basement, 40.23 by 13.40 m inside and 20.70 m to the crown, six windows a side over
//! two tiers of painted wall, guard rooms and a tiled roof over the vault. Inside, the stages
//! follow its painters: the walls and a blue vault with gold stars (1483), Michelangelo's
//! ceiling (1512), his Last Judgment over the altar wall, whose two windows it closed (1541),
//! and the entrance wall's two repainted scenes (1574).
//!
//! Local `+x` points east, from the altar to the entrance, and `+z` south.
use super::super::doors::OAK;
use super::super::interiors::{self as kit, arch_section};
use super::super::paintings::{Corner, PROUD_M, Painting};
use super::*;

/// The hall's half length and half width inside.
pub(super) const HALF_X: f32 = 20.115;
pub(super) const HALF_Z: f32 = 6.7;
/// The hall's floor, over the basement's rooms.
pub(super) const FLOOR_M: f32 = 10.0;
/// The walls' outer faces, their plaster's thickness, and the basement's foot.
const OUTER: Vec2 = Vec2::new(22.9, 9.3);
const PLASTER_M: f32 = 0.3;
const FOOT_M: f32 = 1.2;
/// Heights over the floor: the painted hangings' top, the scenes' top (the windows' sills), the
/// windows' heads, where the vault springs, a lunette's crown, the vault's, and the slab's over it.
const HANGINGS_M: f32 = 5.6;
const SCENES_M: f32 = 10.4;
const HEADS_M: f32 = 14.6;
const SPRING_M: f32 = 14.0;
/// Where it springs over the end walls: from the corbels under Jonah and Zechariah.
const END_SPRING_M: f32 = 15.6;
const LUNETTE_M: f32 = 17.7;
pub(super) const CROWN_M: f32 = 20.7;
const LID_M: f32 = 21.2;
/// The guard rooms' eaves and the roof's ridge over the floor.
const EAVES_M: f32 = 25.2;
const RIDGE_M: f32 = 29.6;
/// The bays along each side, their width, and half a window's and half a lunette's.
const BAYS: usize = 6;
const BAY_M: f32 = 2.0 * HALF_X / BAYS as f32;
const WINDOW_HALF_M: f32 = 1.2;
const LUNETTE_HALF_M: f32 = 2.9;
/// How far (m) a lunette's web runs into the vault.
const WEB_M: f32 = 3.0;
/// The two windows, or lunettes, of an end wall lie this far off the axis.
const PAIR_M: f32 = 3.35;
/// The entrance: half its width, and its head over the floor.
const DOOR_HALF_M: f32 = 1.5;
const DOOR_TOP_M: f32 = 4.8;
/// The terrace before the entrance and the sacristy behind the altar end here.
const ANNEX_X: f32 = 30.8;
const ANNEX_Z: f32 = 8.0;
/// The marble screen across the hall.
pub(super) const SCREEN_X: f32 = 5.0;

const ROOF: Colour = [166, 104, 74];
const WALL: Colour = [186, 154, 116];
const DRESSED: Colour = [206, 190, 160];
const INTONACO: Colour = [172, 154, 122];
const MARBLE: Colour = [186, 178, 160];
const PAVING: Colour = [150, 136, 112];
const PORPHYRY: Colour = [104, 54, 48];
const SERPENTINE: Colour = [62, 82, 68];
const GOLD: Colour = [170, 130, 62];
const SILVER: Colour = [140, 134, 120];
const PAINTED: Colour = [146, 128, 100];
const NICHE: Colour = [104, 92, 78];
const AZURE: Colour = [38, 70, 128];
/// Window glass, apart from the matte [`GLASS`] so the two keep separate meshes.
const PANE: Colour = [150, 164, 160];

/// What is painted at a stage.
#[derive(Copy, Clone, PartialEq, PartialOrd)]
enum Painted {
    Walls,
    Ceiling,
    Judgment,
    Entrance,
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    if id != "rome-sistine-chapel" {
        return None;
    }
    let painted = match s.phase? {
        "walls" => Painted::Walls,
        "ceiling" => Painted::Ceiling,
        "judgment" => Painted::Judgment,
        "entrance" => Painted::Entrance,
        _ => return None,
    };
    outside(s);
    if s.near() {
        walls(s, painted);
        vault(s, painted);
        doorway(s);
    } else {
        s.block(WALL, plan(OUTER), FLOOR_M, FLOOR_M + LID_M);
    }
    if s.full() {
        fittings(s);
        wall_paint(s, painted);
        pictures(s, painted);
    }
    Some(())
}

/// The plan of a block of half extents `half` on the axis.
fn plan(half: Vec2) -> [f32; 4] {
    [0., 0., 2. * half.x, 2. * half.y]
}

/// The middle of bay `i` from the altar.
pub(super) fn bay(i: usize) -> f32 {
    BAY_M * (i as f32 + 0.5) - HALF_X
}

/// The basement, the guard rooms and roof over the vault, the sacristy and the entrance terrace.
fn outside(s: &mut Site) {
    let foot = 2. * (OUTER + FOOT_M);
    s.taper(
        WALL,
        [0., 0., foot.x, foot.y],
        -kit::FOOTING_M,
        FLOOR_M - 1.,
        (2. * OUTER).into(),
    );
    s.block(PAVING, plan(OUTER), FLOOR_M - 1., FLOOR_M);
    let eaves = FLOOR_M + EAVES_M;
    s.block(WALL, plan(OUTER), FLOOR_M + LID_M, eaves);
    if s.near() {
        s.block(DRESSED, plan(OUTER + 0.35), eaves - 1.3, eaves - 0.9);
        merlons(s, eaves);
    }
    let roof = 2. * (OUTER - 0.9);
    let ridge = [roof.x - 6., 0.3];
    s.taper(
        ROOF,
        [0., 0., roof.x, roof.y],
        eaves,
        FLOOR_M + RIDGE_M,
        ridge,
    );
    let deep = ANNEX_X - OUTER.x;
    let at = OUTER.x + 0.5 * deep;
    s.block(WALL, [-at, 0., deep, 2. * ANNEX_Z], -kit::FOOTING_M, 15.);
    s.taper(
        ROOF,
        [-at, 0., deep, 2. * ANNEX_Z],
        15.,
        18.,
        [deep - 1., 0.3],
    );
    s.block(
        DRESSED,
        [at, 0., deep, 2. * ANNEX_Z],
        -kit::FOOTING_M,
        FLOOR_M,
    );
    if s.near() {
        for side in [-1., 1.] {
            let z = side * (ANNEX_Z - 0.25);
            s.block(DRESSED, [at, z, deep, 0.5], FLOOR_M, FLOOR_M + 1.);
        }
    }
}

/// The battlements the guards walked behind.
fn merlons(s: &mut Site, eaves: f32) {
    let step = if s.full() { 2.2 } else { 4.4 };
    let c = OUTER - 0.3;
    for (on_x, along, across) in [(true, c.x, c.y), (false, c.y, c.x)] {
        let n = (2. * along / step).floor() as usize;
        for i in 0..=n {
            let u = along * (2. * i as f32 / n as f32 - 1.);
            for side in [-across, across] {
                let (x, z) = if on_x { (u, side) } else { (side, u) };
                s.block(WALL, [x, z, 0.6 * 1.6, 0.6], eaves, eaves + 1.2);
            }
        }
    }
}

/// The hall's four walls: brick outside, plaster inside, with the windows still open at this
/// stage.
fn walls(s: &mut Site, painted: Painted) {
    let sides: Vec<f32> = (0..BAYS).map(bay).collect();
    for side in [-1., 1.] {
        wall(s, true, side, &sides, false);
    }
    let altar: &[f32] = if painted < Painted::Judgment {
        &[-PAIR_M, PAIR_M]
    } else {
        &[]
    };
    wall(s, false, -1., altar, false);
    wall(s, false, 1., &[], true);
}

/// One wall, along `x` when `on_x`, on the `side` of the hall, with `windows` at these places.
fn wall(s: &mut Site, on_x: bool, side: f32, windows: &[f32], door: bool) {
    let (inner, outer, long, short) = if on_x {
        (HALF_Z, OUTER.y, OUTER.x, HALF_X)
    } else {
        (HALF_X, OUTER.x, HALF_Z + PLASTER_M, HALF_Z + PLASTER_M)
    };
    let across = |a: f32, b: f32| [(side * a).min(side * b), (side * a).max(side * b)];
    let doorway: &[[f32; 3]] = if door { &[entrance()] } else { &[] };
    let glazed: Vec<[f32; 3]> = windows
        .iter()
        .map(|&u| [u - WINDOW_HALF_M, u + WINDOW_HALF_M, FLOOR_M + HEADS_M])
        .collect();
    let [sill, head] = [FLOOR_M + SCENES_M, FLOOR_M + HEADS_M];
    let layers = [
        (WALL, long, across(inner + PLASTER_M, outer)),
        (INTONACO, short, across(inner, inner + PLASTER_M)),
    ];
    for (colour, half, depth) in layers {
        for (y, gaps) in [
            ([FLOOR_M, sill], doorway),
            ([sill, head], &glazed[..]),
            ([head, FLOOR_M + LID_M], &[]),
        ] {
            kit::wall(&mut s.m, colour, on_x, [-half, half], depth, y, gaps);
        }
    }
    let pane = across(inner + 1.1, inner + 1.3);
    let through = across(inner, outer);
    for &u in windows {
        let at = |u: f32, y: f32, w: f32| {
            if on_x {
                Vec3::new(u, y, w)
            } else {
                Vec3::new(w, y, u)
            }
        };
        let (lo, hi) = (
            at(u - WINDOW_HALF_M, sill, pane[0]),
            at(u + WINDOW_HALF_M, head, pane[1]),
        );
        super::super::parts::block(s.m.glass_part(PANE), lo, hi);
        s.m.collide(0.5 * (lo + hi), hi - lo);
        arch_head(
            s,
            &|p: Vec2, w: f32| at(u + p.x, head - WINDOW_HALF_M + p.y, w),
            through,
        );
    }
}

/// Rounds a window's square head: the masonry between its arch and the square, through the wall
/// from `through[0]` to `through[1]`. `at` places a point about the arch's centre.
fn arch_head(s: &mut Site, at: &dyn Fn(Vec2, f32) -> Vec3, through: [f32; 2]) {
    let arch = arch_section(WINDOW_HALF_M, 0., s.steps(10, 4, 4));
    for pair in arch.windows(2) {
        let [p, q] = [pair[0], pair[1]];
        let top = |p: Vec2| Vec2::new(p.x, WINDOW_HALF_M);
        for (w, other) in [(through[0], through[1]), (through[1], through[0])] {
            let out = at(p, w) - at(p, other);
            let colour = if w.abs() > other.abs() {
                WALL
            } else {
                INTONACO
            };
            let quad = [p, q, top(q), top(p)].map(|c| at(c, w));
            face(s.m.part(colour), &quad, out);
        }
        let soffit = [
            at(p, through[0]),
            at(q, through[0]),
            at(q, through[1]),
            at(p, through[1]),
        ];
        let inward = at(Vec2::ZERO, through[0]) - at(0.5 * (p + q), through[0]);
        face(s.m.part(INTONACO), &soffit, inward);
    }
}

fn entrance() -> [f32; 3] {
    [-DOOR_HALF_M, DOOR_HALF_M, FLOOR_M + DOOR_TOP_M]
}

/// The entrance's doors, and the lamps down the hall.
fn doorway(s: &mut Site) {
    let plane = [OUTER.x - 0.5, -1.];
    s.m.hang_doors(OAK, false, &[entrance()], plane, FLOOR_M);
    let door = s.m.doors[0];
    s.m.light_doorway(&door);
    let hall = [
        Vec3::new(-HALF_X, FLOOR_M, -HALF_Z),
        Vec3::new(HALF_X, FLOOR_M + CROWN_M, HALF_Z),
    ];
    for x in [-14.5, -5., 5., 14.5] {
        s.m.light(Vec3::new(x, FLOOR_M + 10., 0.), 13., hall);
    }
}

/// The vault's curve `d` (m) in from a wall it springs from at `foot`.
fn cove(foot: f32, d: f32) -> f32 {
    let t = 1. - (d / HALF_Z).clamp(0., 1.);
    foot + (CROWN_M - foot) * (1. - t * t).sqrt()
}

/// The web over a lunette, `u` (m) along the wall from its middle and `d` in from the wall.
fn web(u: f32, d: f32) -> f32 {
    let half = LUNETTE_HALF_M * (1. - d / WEB_M);
    if u.abs() >= half {
        return 0.;
    }
    let t = u / half;
    HEADS_M + (LUNETTE_M - HEADS_M) * (1. - t * t).sqrt() + 0.62 * d
}

/// The vault's height over the floor: a cove off each wall, cut by a web over every window and
/// over the two lunettes of each end.
pub(super) fn vault_m(p: Vec2) -> f32 {
    let nearest = (((p.x + HALF_X) / BAY_M).floor().max(0.) as usize).min(BAYS - 1);
    let side = HALF_Z - p.y.abs();
    let end = HALF_X - p.x.abs();
    groin(cove(SPRING_M, side), web(p.x - bay(nearest), side))
        .min(groin(cove(END_SPRING_M, end), web(p.y.abs() - PAIR_M, end)))
        .min(CROWN_M)
}

/// The higher of two shells, their meeting edge worn round as painted plaster is.
fn groin(a: f32, b: f32) -> f32 {
    0.5 * (a + b + (a - b).hypot(0.25))
}

/// The point of the vault's plan at `u` and `v` from 0 to 1 along and across it, closer together
/// toward the walls, where the vault is steep.
fn vault_plan(u: f32, v: f32) -> Vec2 {
    let bunch = |t: f32, k: f32| (1. - k) * t + k * (0.5 * PI * t).sin();
    Vec2::new(
        HALF_X * bunch(2. * u - 1., 0.35),
        HALF_Z * bunch(2. * v - 1., 1.),
    )
}

/// The vault's facets along and across it up close.
const VAULT_CELLS: [usize; 2] = [168, 40];

/// How far (m) the vault's plaster lies over its shape, so that the picture, on the same facets,
/// never meets it, not even where the vault folds.
const PLASTER_BACK_M: f32 = 0.12;

/// The vault: a plaster shell under the guard rooms' floor, with boxes that follow it.
fn vault(s: &mut Site, painted: Painted) {
    let colour = if painted == Painted::Walls {
        AZURE
    } else {
        INTONACO
    };
    let (nx, nz) = (VAULT_CELLS[0], VAULT_CELLS[1]);
    let (nx, nz) = (s.steps(nx, nx / 4, 1), s.steps(nz, nz / 4, 1));
    let at = |i: usize, k: usize| {
        let p = vault_plan(i as f32 / nx as f32, k as f32 / nz as f32);
        point(p, FLOOR_M + vault_m(p) + PLASTER_BACK_M)
    };
    let part = s.m.smooth_part(colour);
    let corners: Vec<Vec3> = (0..=nz)
        .flat_map(|k| (0..=nx).map(move |i| (i, k)))
        .map(|(i, k)| at(i, k))
        .collect();
    let mut triangles = Vec::new();
    for k in 0..nz {
        for i in 0..nx {
            let a = k * (nx + 1) + i;
            let b = a + nx + 1;
            triangles.extend([[a, a + 1, b + 1], [a, b + 1, b]]);
        }
    }
    part.add(&corners, &triangles);
    let (cx, cz) = (24, 12);
    let cell = Vec2::new(2. * HALF_X / cx as f32, 2. * HALF_Z / cz as f32);
    for i in 0..cx {
        for k in 0..cz {
            let c = Vec2::new(i as f32 + 0.5, k as f32 + 0.5) * cell - Vec2::new(HALF_X, HALF_Z);
            let under = FLOOR_M + vault_m(c);
            let top = FLOOR_M + LID_M;
            s.m.collide(
                point(c, 0.5 * (under + top)),
                Vec3::new(cell.x, top - under, cell.y),
            );
        }
    }
    if s.full() && painted == Painted::Walls {
        stars(s);
    }
}

/// Piermatteo d'Amelia's gold stars on the first vault.
fn stars(s: &mut Site) {
    let (nx, nz) = (28, 9);
    let b = s.m.part(GOLD);
    for i in 0..nx {
        for k in 0..nz {
            let stagger = if k % 2 == 0 { 0.25 } else { 0.75 };
            let p = Vec2::new(
                HALF_X * (2. * (i as f32 + stagger) / nx as f32 - 1.),
                HALF_Z * (2. * (k as f32 + 0.5) / nz as f32 - 1.),
            );
            let out = down_at(p);
            let c = point(p, FLOOR_M + vault_m(p)) + out * PROUD_M;
            let right = out.cross(Vec3::Z).normalize();
            let up = right.cross(out);
            for turn in 0..4 {
                let a = Vec2::from_angle(TAU * turn as f32 / 4.) * 0.22;
                let w = a.perp() * 0.28;
                let q = |v: Vec2| c + right * v.x + up * v.y;
                face(b, &[q(a), q(w), q(-w)], out);
            }
        }
    }
}

/// The way the vault faces at `p`.
fn down_at(p: Vec2) -> Vec3 {
    let e = 0.12;
    let edge = Vec2::new(HALF_X, HALF_Z);
    let slope = |d: Vec2| {
        let (a, b) = ((p - d).clamp(-edge, edge), (p + d).clamp(-edge, edge));
        (vault_m(b) - vault_m(a)) / (b - a).length()
    };
    Vec3::new(slope(Vec2::X * e), -1., slope(Vec2::Y * e)).normalize()
}

/// The pavement, the altar and the marble screen.
fn fittings(s: &mut Site) {
    pavement(s);
    for (i, half) in [(0, 3.4), (1, 2.9), (2, 2.4)] {
        let y = FLOOR_M + 0.17 * i as f32;
        let deep = 4.4 - 0.45 * i as f32;
        s.block(
            MARBLE,
            [-HALF_X + 0.5 * deep, 0., deep, 2. * half],
            y,
            y + 0.17,
        );
    }
    let y = FLOOR_M + 0.51;
    s.block(MARBLE, [-HALF_X + 1.6, 0., 1.2, 3.4], y, y + 1.0);
    s.block(WHITE, [-HALF_X + 1.6, 0., 1.4, 3.6], y + 1.0, y + 1.08);
    screen(s);
}

/// The inlaid marble floor: a runner of discs down the middle between borders and squares.
fn pavement(s: &mut Site) {
    let top = FLOOR_M + 0.015;
    let lay = |s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], up: f32| {
        let half = 0.5 * Vec2::new(l, w);
        let corners = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .map(|(i, k)| point(Vec2::new(x + i * half.x, z + k * half.y), top + up));
        face(s.m.part(c), &corners, Vec3::Y);
    };
    for side in [-1., 1.] {
        lay(s, PORPHYRY, [2., side * 1.75, 35., 0.18], 0.);
        lay(s, SERPENTINE, [2., side * 5.9, 35., 0.3], 0.);
        for i in 0..14 {
            for (k, c) in [(0, SERPENTINE), (1, PORPHYRY)] {
                let x = -14.2 + 2.5 * i as f32 + 1.25 * k as f32;
                let z = side * (3. + 1.5 * ((i + k) % 2) as f32);
                lay(s, c, [x, z, 0.8, 0.8], 0.);
            }
        }
    }
    for i in 0..13 {
        let c = Vec2::new(-13.7 + 2.65 * i as f32, 0.);
        for (r, colour, up) in [
            (1.2, MARBLE, 0.),
            (0.95, SERPENTINE, 0.006),
            (0.55, PORPHYRY, 0.012),
        ] {
            let disc: Vec<Vec3> = (0..20)
                .map(|k| point(c + radial(k, 20) * r, top + up))
                .collect();
            face(s.m.part(colour), &disc, Vec3::Y);
        }
    }
}

/// Mino da Fiesole's screen: a panelled marble wall with slender pillars and a grille of gilt
/// iron over it, open in the middle.
fn screen(s: &mut Site) {
    for side in [-1., 1.] {
        let [a, b] = [1.1, HALF_Z];
        let (mid, long) = (side * 0.5 * (a + b), b - a);
        s.block(MARBLE, [SCREEN_X, mid, 0.4, long], FLOOR_M, FLOOR_M + 1.7);
        s.block(
            MARBLE,
            [SCREEN_X, mid, 0.5, long],
            FLOOR_M + 4.0,
            FLOOR_M + 4.35,
        );
        for i in 0..5 {
            let z = side * (a + 0.2 + (long - 0.4) * i as f32 / 4.);
            s.block(
                MARBLE,
                [SCREEN_X, z, 0.3, 0.3],
                FLOOR_M + 1.7,
                FLOOR_M + 4.0,
            );
        }
        for i in 0..4 {
            let z = side * (a + 0.2 + (long - 0.4) * (i as f32 + 0.5) / 4.);
            for face_x in [-0.21, 0.21] {
                let half = Vec3::new(0.012, 0.5, 0.42);
                let c = Vec3::new(SCREEN_X + face_x, FLOOR_M + 0.9, z);
                kit::deco_box(&mut s.m, PORPHYRY, c - half, c + half);
            }
            for k in -2..=2 {
                let half = Vec3::new(0.02, 1.15, 0.02);
                let c = Vec3::new(SCREEN_X, FLOOR_M + 2.85, z + 0.22 * k as f32);
                kit::deco_box(&mut s.m, GOLD, c - half, c + half);
            }
        }
    }
}

/// What the walls carry besides the pictures: painted hangings, cornices, pilasters and the
/// popes' niches.
fn wall_paint(s: &mut Site, painted: Painted) {
    for side in [-1., 1.] {
        let on = |x: f32, y: f32, d: f32| Vec3::new(x, FLOOR_M + y, side * (HALF_Z - d));
        let mut put = |c: Colour, x: [f32; 2], y: [f32; 2], d: f32| {
            let (a, b) = (on(x[0], y[0], 0.), on(x[1], y[1], d));
            kit::deco_box(&mut s.m, c, a.min(b), a.max(b));
        };
        for y in [HANGINGS_M, SCENES_M - 0.25] {
            put(MARBLE, [-HALF_X, HALF_X], [y, y + 0.25], 0.22);
        }
        for i in 0..BAYS {
            let c = bay(i);
            hanging(&mut put, c, if i % 2 == 0 { GOLD } else { SILVER });
            for u in [-1.95, 1.95] {
                put(NICHE, [c + u - 0.5, c + u + 0.5], [10.9, 13.6], 0.02);
                put(PAINTED, [c + u - 0.6, c + u + 0.6], [10.65, 10.9], 0.05);
            }
        }
        for i in 0..=BAYS {
            let x = (i as f32 * BAY_M - HALF_X).clamp(-HALF_X + 0.2, HALF_X - 0.2);
            put(PAINTED, [x - 0.2, x + 0.2], [0., SCENES_M - 0.25], 0.06);
            put(
                GOLD,
                [x - 0.07, x + 0.07],
                [HANGINGS_M + 0.4, SCENES_M - 0.5],
                0.075,
            );
        }
    }
    ends_paint(s, painted);
}

/// A bay's painted hanging, its folds and its border.
fn hanging(put: &mut impl FnMut(Colour, [f32; 2], [f32; 2], f32), c: f32, colour: Colour) {
    let half = 0.5 * BAY_M - 0.35;
    put(colour, [c - half, c + half], [0.7, HANGINGS_M - 0.25], 0.02);
    let shade = colour.map(|c| (f32::from(c) * 0.78) as u8);
    for k in 0..9 {
        let x = c - half + 2. * half * (k as f32 + 0.5) / 9.;
        put(shade, [x - 0.11, x + 0.11], [0.7, HANGINGS_M - 0.4], 0.035);
    }
    put(PORPHYRY, [c - half, c + half], [0.7, 0.95], 0.045);
}

/// The end walls' cornices and hangings, and the altar wall's first paintings (lost, so drawn as
/// plain fields).
fn ends_paint(s: &mut Site, painted: Painted) {
    for side in [-1., 1.] {
        if side < 0. && painted >= Painted::Judgment {
            continue;
        }
        let mut put = |c: Colour, z: [f32; 2], y: [f32; 2], d: f32| {
            let a = Vec3::new(side * HALF_X, FLOOR_M + y[0], z[0]);
            let b = Vec3::new(side * (HALF_X - d), FLOOR_M + y[1], z[1]);
            kit::deco_box(&mut s.m, c, a.min(b), a.max(b));
        };
        for y in [HANGINGS_M, SCENES_M - 0.25] {
            put(MARBLE, [-HALF_Z, HALF_Z], [y, y + 0.25], 0.22);
        }
        for half in [-1., 1.] {
            let z = |a: f32, b: f32| [(half * a).min(half * b), (half * a).max(half * b)];
            put(GOLD, z(2.4, 6.2), [0.7, HANGINGS_M - 0.25], 0.02);
            for middle in [1., 5.7] {
                put(NICHE, z(middle - 0.5, middle + 0.5), [10.9, 13.6], 0.02);
                put(PAINTED, z(middle - 0.6, middle + 0.6), [10.65, 10.9], 0.05);
            }
            if side < 0. {
                put(AZURE, z(0.5, 6.2), [HANGINGS_M + 0.4, SCENES_M - 0.4], 0.02);
            }
        }
        if side < 0. {
            // Perugino's Assumption of the Virgin, over the altar until the Last Judgment.
            put(GOLD, [-1.9, 1.9], [2., HANGINGS_M - 0.05], 0.12);
            put(AZURE, [-1.7, 1.7], [2.2, HANGINGS_M - 0.25], 0.14);
        }
    }
}

/// The Moses cycle down the south wall and the Christ cycle down the north, from the altar.
const MOSES: [&str; 6] = [
    "sistine-moses-1",
    "sistine-moses-2",
    "sistine-moses-3",
    "sistine-moses-4",
    "sistine-moses-5",
    "sistine-moses-6",
];
const CHRIST: [&str; 6] = [
    "sistine-christ-1",
    "sistine-christ-2",
    "sistine-christ-3",
    "sistine-christ-4",
    "sistine-christ-5",
    "sistine-christ-6",
];
/// A scene's width and height, and its top over the floor.
const SCENE: Vec2 = Vec2::new(5.7, 3.5);
const SCENE_TOP_M: f32 = 9.75;
/// The Last Judgment's top and height: its lunettes meet the vault's.
const JUDGMENT_TOP_M: f32 = 17.9;
const JUDGMENT_M: f32 = 14.2;

/// The frescoes.
fn pictures(s: &mut Site, painted: Painted) {
    let scene = |name, middle: Vec3, right: Vec3| {
        let top_left = middle + Vec3::Y * (FLOOR_M + SCENE_TOP_M) - right * 0.5 * SCENE.x;
        Painting::panel(name, top_left, right * SCENE.x, Vec3::NEG_Y * SCENE.y)
    };
    for i in 0..BAYS {
        let at = |side: f32| Vec3::new(bay(i), 0., side * HALF_Z);
        s.m.hang(scene(MOSES[i], at(1.), Vec3::NEG_X));
        s.m.hang(scene(CHRIST[i], at(-1.), Vec3::X));
    }
    if painted >= Painted::Entrance {
        // Each closes its own wall's cycle.
        for (name, side) in [("sistine-resurrection", -1.), ("sistine-body-of-moses", 1.)] {
            s.m.hang(scene(name, Vec3::new(HALF_X, 0., side * PAIR_M), Vec3::Z));
        }
    }
    if painted >= Painted::Judgment {
        s.m.hang(Painting::panel(
            "sistine-judgment",
            Vec3::new(-HALF_X, FLOOR_M + JUDGMENT_TOP_M, HALF_Z),
            Vec3::NEG_Z * 2. * HALF_Z,
            Vec3::NEG_Y * JUDGMENT_M,
        ));
    }
    if painted >= Painted::Ceiling {
        ceiling(s);
    }
}

/// Michelangelo's ceiling over the vault, and his lunettes round the side windows' heads.
fn ceiling(s: &mut Site) {
    const PICTURE: &str = "sistine-ceiling";
    s.m.hang(Painting::sheet(PICTURE, VAULT_CELLS, |u, v| {
        let p = vault_plan(u, v);
        let on = Vec3::new(p.x, vault_m(p), p.y);
        Corner {
            at: on + Vec3::Y * FLOOR_M,
            out: down_at(p),
            uv: ceiling_uv(on),
        }
    }));
    for side in [-1., 1.] {
        for i in 0..BAYS {
            s.m.hang(Painting::sheet(PICTURE, [28, 5], |u, v| {
                let t = BAY_M * (u - 0.5);
                let x = (bay(i) + t).clamp(-HALF_X, HALF_X);
                let window = (WINDOW_HALF_M * WINDOW_HALF_M - t * t).max(0.).sqrt();
                let foot = (HEADS_M - WINDOW_HALF_M + window).max(LUNETTE_FOOT_M);
                // Up behind the vault's edge, whose folds are finer than these facets.
                let top = LUNETTE_M + 0.3;
                let on = Vec3::new(x, foot + (top - foot) * v, side * HALF_Z);
                let out = Vec3::NEG_Z * side;
                Corner {
                    at: on + Vec3::Y * FLOOR_M + out * PROUD_M,
                    out,
                    uv: ceiling_uv(on),
                }
            }));
        }
    }
}

/// The foot of the painted lunettes over the floor, above the popes' niches.
const LUNETTE_FOOT_M: f32 = 13.65;

/// Where the ceiling's photograph shows the point `on` (its height over the floor).
///
/// It was taken straight up from under the middle of the hall, its foot toward the altar. The
/// numbers fit it to the hall by the eight spandrels' tips, the windows' heads and the prophets'
/// name plates. The end walls' last metre lies off the photograph, so there the picture draws out
/// to reach them.
pub(super) fn ceiling_uv(on: Vec3) -> Vec2 {
    const SIZE: Vec2 = Vec2::new(1766., 4000.);
    const FOCAL: f32 = 2130.;
    const EYE_M: f32 = -3.;
    const MIDDLE: Vec2 = Vec2::new(886., 1955.);
    const LEAN: f32 = 0.017;
    const TRUE_TO: f32 = 1850.;
    const LEFT_OVER: f32 = 190.;
    let scale = FOCAL / (on.y - EYE_M);
    let along = -on.x * scale;
    let over = (along.abs() - TRUE_TO).max(0.);
    let along =
        along.signum() * (along.abs().min(TRUE_TO) + LEFT_OVER * (1. - (-over / LEFT_OVER).exp()));
    let across = -on.z * scale + LEAN * along;
    ((MIDDLE + Vec2::new(across, along)) / SIZE).clamp(Vec2::ZERO, Vec2::ONE)
}

#[cfg(test)]
#[path = "sistine_tests.rs"]
mod tests;
