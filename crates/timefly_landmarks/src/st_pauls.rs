//! Wren's St Paul's Cathedral hollow up close (issue 821), from the stage its dome stands
//! (1708): the great west door and the two transept porches open into a nave, choir and
//! transepts under barrel vaults, their aisles under flat ceilings, and the crossing's eight
//! piers carry the Whispering Gallery, the windowed drum and Thornhill's inner dome. The choir
//! keeps its stalls and, until the organ was split in 1860, the organ screen across its
//! entrance; the Victorian mosaics gild its vault, and the post-war baldacchino stands over
//! the high altar.
//!
//! The surveyed parts ([`super::domes`]) give the building's outside; the parts that fill the
//! body solid (its footprint prisms, the aisles, the crossing block, the drum and its rings,
//! the roofs over the crossing and the transept porches) are left out and drawn here as
//! shells. Model space as [`super::domes`]: `+x` east along the nave, `+z` north.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_8, PI, TAU};

use timefly_core::deep_time::CalendarYear;

use super::domes::{self, Finish, LEAD, Part, Roof};
use super::doors;
use super::interiors::{self as kit, FLOOR_Y, FOOTING_M, Shell};
use super::models::{Lod, Model};
use super::parts::{block, hollow_dome, shell_collide, shell_seg};
use crate::prelude::*;

/// The first stage drawn hollow: the dome and lantern complete.
const FROM: i32 = 1708;
/// The surveyed parts the hollow body replaces (by their place in `st-pauls.json`).
const REPLACED: [usize; 16] = [
    0, 12, 25, 36, 40, 44, 45, 46, 48, 50, 63, 73, 94, 95, 103, 104,
];

/// The nave's axis across (`z`) and the crossing's centre along it (`x`).
const AXIS_Z: f32 = 3.9;
const CROSS_X: f32 = -6.5;
/// The arms' half widths about their axes: inside and outside the outer walls.
const ARM_IN: f32 = 17.4;
const ARM_OUT: f32 = 19.0;
/// The central vessels' half span inside the arcades, and the arcades' back faces.
const NAVE_HALF: f32 = 6.25;
const ARCADE_BACK: f32 = 8.85;
/// The arcades stop this far from the crossing's centre, inside the crossing piers.
const ARCADE_END: f32 = 16.0;
/// The west front: its outer face, its inner face, and the towers' inner faces.
const WEST_OUT: f32 = -83.9;
const WEST_IN: f32 = -81.9;
const TOWERS_X: f32 = -77.1;
const TOWERS_Z: [f32; 2] = [-9.5, 17.2];
/// The choir's east wall and the transepts' end walls (inner, outer).
const EAST: [f32; 2] = [55.4, 57.0];
const NORTH: [f32; 2] = [40.2, 41.8];
const SOUTH: [f32; 2] = [-32.0, -33.6];
/// The crossing's octagon (apothems inside and outside its piers).
const OCTAGON: [f32; 2] = [15.4, 17.4];
/// The main arches' and the diagonal arches' crowns.
const MAIN_ARCH_M: f32 = 27.0;
const SIDE_ARCH_M: f32 = 13.0;
/// The Whispering Gallery's floor (top) and the upper drum's radii.
const GALLERY_M: f32 = 31.0;
const UPPER_DRUM: [f32; 2] = [16.9, 18.1];
const DRUM_TOP_M: f32 = 66.0;
/// Where the inner dome springs, and its rise to its outer crown.
const DOME_SPRING_M: f32 = 52.0;
const DOME_RISE_M: f32 = 13.0;
/// The arms' vaults: springing, shell thickness.
const SPRING_M: f32 = 22.5;
const VAULT_M: f32 = 0.9;
/// The aisles' flat ceilings, and the flat lead behind the screen walls.
const AISLE_CEILING: [f32; 2] = [16.0, 17.0];
const ROOF_DECK: [f32; 2] = [30.3, 31.0];
/// The screen walls' top.
const SCREEN_M: f32 = 31.0;
/// The arcades' arches (crowns) and the doors' heads.
const ARCADE_ARCH_M: f32 = 14.5;
const WEST_DOOR_M: f32 = 11.0;
const PORCH_DOOR_M: f32 = 10.0;
/// The transept porches: half-round, their half domes from the columns' tops.
const PORCH_R: f32 = 5.1;
const PORCH_ROOF_M: f32 = 15.0;
/// The apse's walls round the high altar.
const APSE_OUT: f32 = 8.2;
/// Richmond's mosaics in the choir from 1891; the organ split to the choir's sides in 1860;
/// the baldacchino from 1958; Thornhill's grisailles in the dome from 1719.
const MOSAICS_FROM: i32 = 1891;
const ORGAN_SPLIT: i32 = 1860;
const BALDACCHINO_FROM: i32 = 1958;
const THORNHILL_FROM: i32 = 1719;

/// The inside's Portland stone, as the smoke left it and as it was cleaned.
const STONE_NEW: [u8; 3] = [230, 224, 208];
const STONE_SOOT: [u8; 3] = [196, 188, 170];
const STONE_CLEAN: [u8; 3] = [234, 228, 214];
const VAULT_WHITE: [u8; 3] = [238, 234, 222];
const MOSAIC_GOLD: [u8; 3] = [196, 158, 70];
const THORNHILL: [u8; 3] = [184, 172, 148];
const PLAIN_DOME: [u8; 3] = [226, 222, 212];
const FLOOR_PALE: [u8; 3] = [204, 200, 190];
const FLOOR_DARK: [u8; 3] = [62, 60, 58];
const OAK: [u8; 3] = [104, 72, 44];
const ALTAR: [u8; 3] = [228, 214, 196];
const BALDACCHINO_GILT: [u8; 3] = [214, 168, 66];
const BALDACCHINO_OAK: [u8; 3] = [72, 46, 30];
/// Wren's clear glass (used only with [`Model::glass_part`]).
const GLASS: [u8; 3] = [168, 190, 200];

/// Whether St Paul's stands hollow at `year` and `lod`.
pub(super) fn hollow(year: CalendarYear, lod: Lod) -> bool {
    lod != Lod::Far && year >= FROM
}

/// Whether the hollow body replaces the surveyed part at `index`.
pub(super) fn replaces(index: usize) -> bool {
    REPLACED.contains(&index)
}

/// The hollow body at `year`, its outside in the walls' `walls` colour.
pub(super) fn build(m: &mut Model, year: CalendarYear, walls: [u8; 3], lod: Lod) {
    let inner = if year >= 1964 {
        STONE_CLEAN
    } else if year >= 1800 {
        STONE_SOOT
    } else {
        STONE_NEW
    };
    floors(m);
    outer_walls(m, walls, inner);
    arcades(m, inner);
    vaults(m, year, inner);
    ceilings(m, inner);
    crossing(m, year, inner, walls);
    apse(m, year, inner, walls);
    roofs(m, walls);
    porches(m, inner, walls);
    windows(m, lod);
    fittings(m, year, lod);
    lamps(m);
}

/// Lamps down the nave and the choir, in the transepts, over the crossing and up in the dome.
fn lamps(m: &mut Model) {
    for door in [m.doors[0], m.doors[1], m.doors[2]] {
        m.light_doorway(&door);
    }
    let vaulted = SPRING_M + NAVE_HALF;
    let (z0, z1) = (about_z(-ARM_IN), about_z(ARM_IN));
    let nave = [
        Vec3::new(WEST_IN, 0.0, z0),
        Vec3::new(about_x(-OCTAGON[0]), vaulted, z1),
    ];
    for x in [-66.0, -38.0] {
        m.light(Vec3::new(x, 15.0, AXIS_Z), 17.0, nave);
    }
    let choir = [
        Vec3::new(about_x(OCTAGON[0]), 0.0, z0),
        Vec3::new(EAST[0] + APSE_OUT, vaulted, z1),
    ];
    for x in [22.0, 46.0] {
        m.light(Vec3::new(x, 15.0, AXIS_Z), 17.0, choir);
    }
    let (x0, x1) = (about_x(-ARM_IN), about_x(ARM_IN));
    for (end, at) in [(NORTH[0], 28.0), (SOUTH[0], -21.0)] {
        let near = AXIS_Z + OCTAGON[0] * (end - AXIS_Z).signum();
        let arm = [
            Vec3::new(x0, 0.0, near.min(end)),
            Vec3::new(x1, vaulted, near.max(end)),
        ];
        m.light(Vec3::new(CROSS_X, 15.0, at), 15.0, arm);
    }
    let c = Vec3::new(CROSS_X, 0.0, AXIS_Z);
    let reach = Vec3::new(UPPER_DRUM[0], 0.0, UPPER_DRUM[0]);
    let crossing = [c - reach, c + reach.with_y(DOME_SPRING_M + DOME_RISE_M)];
    m.light(c + Vec3::Y * 20.0, 22.0, crossing);
    m.light(c + Vec3::Y * 46.0, 22.0, crossing);
}

/// `z` at `off` across the nave's axis.
fn about_z(off: f32) -> f32 {
    AXIS_Z + off
}

/// `x` at `off` along the nave from the crossing's centre.
fn about_x(off: f32) -> f32 {
    CROSS_X + off
}

fn floors(m: &mut Model) {
    let (x_lo, x_hi) = (about_x(-ARM_IN), about_x(ARM_IN));
    let (z_lo, z_hi) = (about_z(-ARM_IN), about_z(ARM_IN));
    kit::floor(
        m,
        FLOOR_PALE,
        Vec2::new(WEST_IN, z_lo),
        Vec2::new(x_lo, z_hi),
    );
    kit::floor(
        m,
        FLOOR_PALE,
        Vec2::new(x_lo, SOUTH[0]),
        Vec2::new(x_hi, NORTH[0]),
    );
    kit::floor(
        m,
        FLOOR_PALE,
        Vec2::new(x_hi, z_lo),
        Vec2::new(EAST[0], z_hi),
    );
    let apse = half_disc(Vec2::new(EAST[0], AXIS_Z), APSE_OUT, -FRAC_PI_2);
    kit::deck(m, FLOOR_PALE, &apse, [-FOOTING_M, FLOOR_Y]);
    // The compass of dark marble under the dome (drawn only: the fly skims it).
    let rose = kit::polygon(Vec2::new(CROSS_X, AXIS_Z), 8, 7.0, -FRAC_PI_8);
    super::parts::prism(m.part(FLOOR_DARK), &rose, FLOOR_Y, FLOOR_Y + 0.02, false);
}

/// A wall of the inside's stone with a skin of the outside's `walls` colour on its outer face
/// (at `across[1]`, which may lie on either side of `across[0]`).
#[allow(clippy::too_many_arguments)]
fn skinned_wall(
    m: &mut Model,
    walls: [u8; 3],
    inner: [u8; 3],
    on_x: bool,
    along: [f32; 2],
    [inside, outside]: [f32; 2],
    y: [f32; 2],
    openings: &[[f32; 3]],
) {
    let skin = outside - 0.1 * (outside - inside).signum();
    let sorted = |a: f32, b: f32| [a.min(b), a.max(b)];
    kit::wall(m, inner, on_x, along, sorted(inside, skin), y, openings);
    kit::wall(m, walls, on_x, along, sorted(skin, outside), y, openings);
}

fn outer_walls(m: &mut Model, walls: [u8; 3], inner: [u8; 3]) {
    let y = [-FOOTING_M, SCREEN_M];
    for s in [-1.0f32, 1.0] {
        let z = [about_z(s * ARM_IN), about_z(s * ARM_OUT)];
        // The nave's and the choir's long walls.
        skinned_wall(
            m,
            walls,
            inner,
            true,
            [TOWERS_X, about_x(-ARM_IN)],
            z,
            y,
            &[],
        );
        skinned_wall(m, walls, inner, true, [about_x(ARM_IN), EAST[1]], z, y, &[]);
        // The transepts' side walls.
        let x = [about_x(s * ARM_IN), about_x(s * ARM_OUT)];
        skinned_wall(
            m,
            walls,
            inner,
            false,
            [SOUTH[1], about_z(-ARM_IN)],
            x,
            y,
            &[],
        );
        skinned_wall(
            m,
            walls,
            inner,
            false,
            [about_z(ARM_IN), NORTH[1]],
            x,
            y,
            &[],
        );
    }
    // The transepts' ends, each with the door behind its porch.
    let door = [about_x(-3.0), about_x(3.0), PORCH_DOOR_M];
    let ends = [about_x(-ARM_OUT), about_x(ARM_OUT)];
    for (end, out) in [(NORTH, 1.0), (SOUTH, -1.0)] {
        skinned_wall(m, walls, inner, true, ends, end, y, &[door]);
        m.hang_doors(
            doors::OAK,
            true,
            &[door],
            [end[1] - 0.5 * out, -out],
            FLOOR_Y,
        );
    }
    // The east wall round the apse's mouth.
    let mouth = [about_z(-NAVE_HALF), about_z(NAVE_HALF), SCREEN_M];
    let east = [about_z(-ARM_OUT), about_z(ARM_OUT)];
    skinned_wall(m, walls, inner, false, east, EAST, y, &[mouth]);
    // The west front between the towers: the great door and the two lesser ones,
    // clear of the towers' feet.
    let doors = [
        [about_z(-3.2), about_z(3.2), WEST_DOOR_M],
        [about_z(-5.9), about_z(-4.1), 7.0],
        [about_z(4.1), about_z(5.9), 7.0],
    ];
    skinned_wall(
        m,
        walls,
        inner,
        false,
        TOWERS_Z,
        [WEST_IN, WEST_OUT],
        y,
        &doors,
    );
    m.hang_doors(doors::OAK, false, &doors, [WEST_OUT + 0.6, 1.0], FLOOR_Y);
    // The chapels beside the west towers and the stair blocks beside the transepts, solid.
    let solid = |m: &mut Model, x: [f32; 2], z: [f32; 2]| {
        kit::solid_box(
            m,
            walls,
            Vec3::new(x[0], -FOOTING_M, z[0]),
            Vec3::new(x[1], SCREEN_M, z[1]),
        );
    };
    let (zs, zn) = (about_z(-ARM_OUT), about_z(ARM_OUT));
    solid(m, [TOWERS_X, -60.5], [-23.0, zs]);
    solid(m, [TOWERS_X, -60.5], [zn, 31.0]);
    solid(m, [-32.3, about_x(-ARM_OUT)], [-21.5, zs]);
    solid(m, [-32.3, about_x(-ARM_OUT)], [zn, 29.6]);
    solid(m, [about_x(ARM_OUT), 18.7], [-21.0, zs]);
    solid(m, [about_x(ARM_OUT), 18.7], [zn, 29.4]);
}

/// Openings for `n` arches between piers `pier` wide along `[a0, a1]`, piers at both ends.
fn bays([a0, a1]: [f32; 2], n: usize, pier: f32) -> Vec<[f32; 3]> {
    let open = (a1 - a0 - (n + 1) as f32 * pier) / n as f32;
    (0..n)
        .map(|i| {
            let u0 = a0 + pier + i as f32 * (open + pier);
            [u0, u0 + open, ARCADE_ARCH_M]
        })
        .collect()
}

fn arcades(m: &mut Model, inner: [u8; 3]) {
    let y = [-FOOTING_M, SPRING_M];
    let nave = [WEST_IN, about_x(-ARCADE_END)];
    let choir = [about_x(ARCADE_END), EAST[0]];
    let north = [about_z(ARCADE_END), NORTH[0]];
    let south = [SOUTH[0], about_z(-ARCADE_END)];
    for s in [-1.0f32, 1.0] {
        let z = [about_z(s * NAVE_HALF), about_z(s * ARCADE_BACK)];
        let z = [z[0].min(z[1]), z[0].max(z[1])];
        kit::wall(m, inner, true, nave, z, y, &bays(nave, 6, 3.6));
        kit::wall(m, inner, true, choir, z, y, &bays(choir, 4, 3.6));
        let x = [about_x(s * NAVE_HALF), about_x(s * ARCADE_BACK)];
        let x = [x[0].min(x[1]), x[0].max(x[1])];
        kit::wall(m, inner, false, north, x, y, &bays(north, 2, 3.6));
        kit::wall(m, inner, false, south, x, y, &bays(south, 2, 3.6));
    }
}

fn vaults(m: &mut Model, year: CalendarYear, inner: [u8; 3]) {
    let shell = |face: [u8; 3]| Shell {
        outer: inner,
        inner: face,
        edge: inner,
    };
    let choir = if year >= MOSAICS_FROM {
        MOSAIC_GOLD
    } else {
        VAULT_WHITE
    };
    // Each vault reaches a little into the crossing's piers, so its end hides in them.
    let reach = OCTAGON[0] + 0.1;
    let (half, thick, spring) = (NAVE_HALF, VAULT_M, SPRING_M);
    let nave = [WEST_IN, about_x(-reach)];
    let east = [about_x(reach), EAST[0]];
    kit::vault(
        m,
        shell(VAULT_WHITE),
        true,
        nave,
        AXIS_Z,
        half,
        thick,
        spring,
        0.0,
        10,
    );
    kit::vault(
        m,
        shell(choir),
        true,
        east,
        AXIS_Z,
        half,
        thick,
        spring,
        0.0,
        10,
    );
    let north = [about_z(reach), NORTH[0]];
    let south = [SOUTH[0], about_z(-reach)];
    kit::vault(
        m,
        shell(VAULT_WHITE),
        false,
        north,
        CROSS_X,
        half,
        thick,
        spring,
        0.0,
        10,
    );
    kit::vault(
        m,
        shell(VAULT_WHITE),
        false,
        south,
        CROSS_X,
        half,
        thick,
        spring,
        0.0,
        10,
    );
}

/// The aisles' flat ceilings, those in the corners beside the crossing cut along the outer
/// faces of its diagonal piers.
fn ceilings(m: &mut Model, inner: [u8; 3]) {
    let rect = |x: [f32; 2], z: [f32; 2]| {
        vec![
            Vec2::new(x[0], z[0]),
            Vec2::new(x[1], z[0]),
            Vec2::new(x[1], z[1]),
            Vec2::new(x[0], z[1]),
        ]
    };
    let (b, a) = (ARCADE_BACK, ARM_IN);
    for s in [-1.0f32, 1.0] {
        let z = [
            about_z(s * b).min(about_z(s * a)),
            about_z(s * b).max(about_z(s * a)),
        ];
        kit::deck(m, inner, &rect([WEST_IN, about_x(-a)], z), AISLE_CEILING);
        kit::deck(m, inner, &rect([about_x(a), EAST[0]], z), AISLE_CEILING);
        let x = [
            about_x(s * b).min(about_x(s * a)),
            about_x(s * b).max(about_x(s * a)),
        ];
        kit::deck(m, inner, &rect(x, [about_z(a), NORTH[0]]), AISLE_CEILING);
        kit::deck(m, inner, &rect(x, [SOUTH[0], about_z(-a)]), AISLE_CEILING);
    }
    // The diagonal piers' outer faces run where |x| + |z| = apothem · √2 about the crossing.
    let cut = OCTAGON[1] * std::f32::consts::SQRT_2;
    for (sx, sz) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let at = |x: f32, z: f32| Vec2::new(about_x(sx * x), about_z(sz * z));
        let mut corner = vec![at(cut - b, b), at(a, b), at(a, a), at(b, a), at(b, cut - b)];
        if sx * sz < 0.0 {
            corner.reverse();
        }
        kit::deck(m, inner, &corner, AISLE_CEILING);
    }
}

fn crossing(m: &mut Model, year: CalendarYear, inner: [u8; 3], walls: [u8; 3]) {
    let c = Vec2::new(CROSS_X, AXIS_Z);
    let stone = Shell {
        outer: inner,
        inner,
        edge: inner,
    };
    // The eight piers: the four main arches to the arms, the four lesser ones to the aisles.
    let mut openings = Vec::new();
    for side in 0..8 {
        let top = if side % 2 == 0 {
            MAIN_ARCH_M
        } else {
            SIDE_ARCH_M
        };
        openings.push([side as f32, top]);
    }
    kit::drum(
        m,
        stone,
        c,
        8,
        -FRAC_PI_8,
        OCTAGON,
        [FLOOR_Y, GALLERY_M],
        &openings,
    );
    // The Whispering Gallery, reaching in over the piers, and its railing.
    kit::drum(
        m,
        stone,
        c,
        32,
        0.0,
        [15.0, UPPER_DRUM[0]],
        [GALLERY_M - 1.0, GALLERY_M],
        &[],
    );
    kit::drum(
        m,
        stone,
        c,
        32,
        0.0,
        [15.0, 15.15],
        [GALLERY_M, GALLERY_M + 1.1],
        &[],
    );
    // The upper drum to the outer dome's foot, and the stone rings round it outside.
    let drum = Shell {
        outer: walls,
        inner,
        edge: walls,
    };
    kit::drum(
        m,
        drum,
        c,
        32,
        0.0,
        UPPER_DRUM,
        [GALLERY_M, DRUM_TOP_M],
        &[],
    );
    let ring = Shell {
        outer: walls,
        inner: walls,
        edge: walls,
    };
    kit::drum(
        m,
        ring,
        c,
        32,
        0.0,
        [UPPER_DRUM[1], 20.5],
        [GALLERY_M, 41.0],
        &[],
    );
    kit::drum(
        m,
        ring,
        c,
        32,
        0.0,
        [UPPER_DRUM[1], 20.8],
        [52.0, 56.0],
        &[],
    );
    // Thornhill's inner dome, under the outer dome the surveyed parts draw.
    let painted = if year >= THORNHILL_FROM {
        THORNHILL
    } else {
        PLAIN_DOME
    };
    hollow_dome(
        m,
        c,
        0.0,
        TAU,
        UPPER_DRUM[0] - 1.0,
        UPPER_DRUM[0],
        DOME_SPRING_M,
        DOME_RISE_M,
        32,
        8,
        inner,
        painted,
        inner,
        16,
    );
    let r = [UPPER_DRUM[0] - 1.0, UPPER_DRUM[0]];
    kit::dome_lid(m, c, r, DOME_SPRING_M, DOME_RISE_M, 8);
}

/// Corners of a half disc of radius `r` about `c`, from bearing `from` through half a turn.
fn half_disc(c: Vec2, r: f32, from: f32) -> Vec<Vec2> {
    (0..=12)
        .map(|k| c + Vec2::from_angle(from + PI * k as f32 / 12.0) * r)
        .collect()
}

fn apse(m: &mut Model, year: CalendarYear, inner: [u8; 3], walls: [u8; 3]) {
    let c = Vec2::new(EAST[0], AXIS_Z);
    for k in 0..9 {
        let a = -FRAC_PI_2 + PI * k as f32 / 9.0;
        let b = -FRAC_PI_2 + PI * (k + 1) as f32 / 9.0;
        let lo = (NAVE_HALF, APSE_OUT, -FOOTING_M);
        let hi = (NAVE_HALF, APSE_OUT, SCREEN_M);
        shell_seg(
            m,
            c,
            [a, b],
            lo,
            hi,
            walls,
            inner,
            inner,
            k == 0,
            k == 8,
            true,
            true,
        );
        shell_collide(m, c, [a, b], lo, hi);
    }
    let gold = if year >= MOSAICS_FROM {
        MOSAIC_GOLD
    } else {
        VAULT_WHITE
    };
    hollow_dome(
        m,
        c,
        -FRAC_PI_2,
        PI,
        NAVE_HALF,
        NAVE_HALF + VAULT_M,
        SPRING_M,
        NAVE_HALF + VAULT_M,
        12,
        6,
        inner,
        gold,
        inner,
        8,
    );
}

fn roofs(m: &mut Model, walls: [u8; 3]) {
    let rect = |x: [f32; 2], z: [f32; 2]| {
        vec![
            Vec2::new(x[0], z[0]),
            Vec2::new(x[1], z[0]),
            Vec2::new(x[1], z[1]),
            Vec2::new(x[0], z[1]),
        ]
    };
    let (zs, zn) = (about_z(-ARM_OUT), about_z(ARM_OUT));
    let (xw, xe) = (about_x(-ARM_OUT), about_x(ARM_OUT));
    // The lead flats behind the screen walls, round the drum's foot over the crossing.
    kit::deck(
        m,
        LEAD,
        &rect([WEST_OUT, about_x(-ARM_IN)], [zs, zn]),
        ROOF_DECK,
    );
    kit::deck(
        m,
        LEAD,
        &rect([about_x(ARM_IN), EAST[1]], [zs, zn]),
        ROOF_DECK,
    );
    kit::deck(
        m,
        LEAD,
        &rect([xw, xe], [about_z(ARM_IN), NORTH[1]]),
        ROOF_DECK,
    );
    kit::deck(
        m,
        LEAD,
        &rect([xw, xe], [SOUTH[1], about_z(-ARM_IN)]),
        ROOF_DECK,
    );
    let (lo, hi) = (
        Vec2::new(about_x(-ARM_IN), about_z(-ARM_IN)),
        Vec2::new(about_x(ARM_IN), about_z(ARM_IN)),
    );
    let c = Vec2::new(CROSS_X, AXIS_Z);
    kit::ring_deck(m, LEAD, c, 8, OCTAGON[1], -FRAC_PI_8, [lo, hi], ROOF_DECK);
    let apse = half_disc(Vec2::new(EAST[0], AXIS_Z), APSE_OUT, -FRAC_PI_2);
    kit::deck(m, LEAD, &apse, ROOF_DECK);
    // The arms' gabled roofs, stopping at the drum.
    let gable = |m: &mut Model, outline: Vec<Vec2>| {
        let p = Part {
            outline_m: outline.iter().map(|q| [q.x, q.y]).collect(),
            base_m: SCREEN_M,
            top_m: 35.0,
            roof: Roof::Gable,
            roof_m: 3.8,
            finish: Finish::Walls,
            from: None,
            until: None,
        };
        domes::part(m, &p, walls, Lod::Full);
    };
    let reach = UPPER_DRUM[1];
    gable(m, rect([-61.0, about_x(-reach)], [-4.0, 11.9]));
    gable(m, rect([about_x(reach), 62.9], [-4.0, 11.9]));
    gable(m, rect([-14.7, 1.6], [-32.9, about_z(-reach)]));
    gable(m, rect([-14.7, 1.6], [about_z(reach), 41.0]));
}

/// The two half-round transept porches: their floors and half domes (the surveyed parts keep
/// their columns).
fn porches(m: &mut Model, inner: [u8; 3], walls: [u8; 3]) {
    for (z, from) in [(NORTH[1], 0.0), (SOUTH[1], PI)] {
        let c = Vec2::new(CROSS_X, z);
        kit::deck(
            m,
            walls,
            &half_disc(c, PORCH_R, from),
            [-FOOTING_M, FLOOR_Y],
        );
        hollow_dome(
            m,
            c,
            from,
            PI,
            PORCH_R - 1.1,
            PORCH_R,
            PORCH_ROOF_M,
            4.6,
            12,
            5,
            LEAD,
            inner,
            walls,
            6,
        );
    }
}

/// Wren's clear glass: in the aisles' outer walls, the clerestory over the arcades, round the
/// upper drum and in the apse.
fn windows(m: &mut Model, lod: Lod) {
    let pane = |m: &mut Model, lo: Vec3, hi: Vec3| block(m.glass_part(GLASS), lo, hi);
    let step = if lod == Lod::Full { 9.6 } else { 19.2 };
    for s in [-1.0f32, 1.0] {
        let wall = about_z(s * (ARM_IN - 0.06));
        let clerestory = about_z(s * (NAVE_HALF - 0.06));
        for (x0, x1) in [(-74.0, about_x(-ARM_IN)), (about_x(ARM_IN) + 3.0, EAST[0])] {
            let mut x = x0 + 3.0;
            while x < x1 - 3.0 {
                pane(
                    m,
                    Vec3::new(x - 1.3, 4.0, wall - 0.05),
                    Vec3::new(x + 1.3, 13.0, wall + 0.05),
                );
                pane(
                    m,
                    Vec3::new(x - 1.3, AISLE_CEILING[1] + 1.0, clerestory - 0.05),
                    Vec3::new(x + 1.3, SPRING_M - 1.0, clerestory + 0.05),
                );
                x += step;
            }
        }
    }
    let c = Vec2::new(CROSS_X, AXIS_Z);
    let n = if lod == Lod::Full { 16 } else { 8 };
    for k in 0..n {
        let t = TAU * (k as f32 + 0.5) / n as f32;
        let r = UPPER_DRUM[0] - 0.08;
        let at = c + Vec2::from_angle(t) * r;
        let across = Vec2::from_angle(t + FRAC_PI_2) * 1.4;
        let b = m.glass_part(GLASS);
        let lo = Vec3::new(at.x - across.x, 36.0, at.y - across.y);
        let hi = Vec3::new(at.x + across.x, 48.0, at.y + across.y);
        super::parts::face(
            b,
            &[
                lo,
                Vec3::new(hi.x, lo.y, hi.z),
                hi,
                Vec3::new(lo.x, hi.y, lo.z),
            ],
            Vec3::new(-t.cos(), 0.0, -t.sin()),
        );
    }
}

fn fittings(m: &mut Model, year: CalendarYear, lod: Lod) {
    let y0 = FLOOR_Y;
    let z = |off: f32| about_z(off);
    // The choir stalls, Grinling Gibbons's oak, along both sides of the choir.
    for s in [-1.0f32, 1.0] {
        let (a, b) = (z(s * 4.0), z(s * 6.2));
        kit::solid_box(
            m,
            OAK,
            Vec3::new(14.0, y0, a.min(b)),
            Vec3::new(34.0, 3.0, a.max(b)),
        );
    }
    if year < ORGAN_SPLIT {
        // The organ screen across the choir's entrance, its door, and the organ on top.
        let door = [z(-1.6), z(1.6), 5.5];
        let across = [z(-NAVE_HALF), z(NAVE_HALF)];
        kit::wall(m, OAK, false, across, [10.0, 12.0], [y0, 11.0], &[door]);
        kit::solid_box(
            m,
            OAK,
            Vec3::new(10.0, 11.0, z(-4.0)),
            Vec3::new(12.0, 17.0, z(4.0)),
        );
    } else {
        for s in [-1.0f32, 1.0] {
            let (a, b) = (z(s * 4.6), z(s * NAVE_HALF));
            kit::solid_box(
                m,
                OAK,
                Vec3::new(10.0, y0, a.min(b)),
                Vec3::new(14.0, 15.0, a.max(b)),
            );
        }
    }
    // The high altar, and over it from 1958 the baldacchino on its twisted oak columns.
    kit::solid_box(
        m,
        ALTAR,
        Vec3::new(50.0, y0, z(-2.0)),
        Vec3::new(51.2, 1.6, z(2.0)),
    );
    if year >= BALDACCHINO_FROM {
        let sides = if lod == Lod::Full { 10 } else { 6 };
        for (dx, dz) in [(-2.6, -2.6), (-2.6, 2.6), (2.6, -2.6), (2.6, 2.6)] {
            let at = Vec2::new(50.6 + dx, z(dz));
            kit::column(m, BALDACCHINO_OAK, at, 0.35, [y0, 11.0], sides);
        }
        kit::solid_box(
            m,
            BALDACCHINO_GILT,
            Vec3::new(47.4, 11.0, z(-3.3)),
            Vec3::new(53.8, 13.5, z(3.3)),
        );
    }
}

#[cfg(test)]
#[path = "st_pauls_tests.rs"]
mod tests;
