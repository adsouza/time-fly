//! The Taj Mahal's tomb hollow up close (issue 821): each of the four great arches (*iwans*)
//! is a deep open recess, a doorway at its back leads through the wall into the octagonal
//! chamber at the tomb's heart, and the chamber rises to its inner dome under the roof, well
//! below the outer dome the drum carries. The cenotaphs of Mumtaz Mahal and, west of hers,
//! Shah Jahan stand in the middle, ringed by the marble screen.
//!
//! The rest of the block (its corners' rooms and the outer dome's void) stays solid: the
//! mass is drawn as pieces round the voids, mirrored into each quarter.

use crate::prelude::*;

use super::doors::{Door, OAK};
use super::interiors::{self as kit, Shell};
use super::models::{Lod, Model};
use super::parts::hollow_dome;
use timefly_core::landmarks::params::mughal::{Block, Stone};

/// The chamber's octagon (apothem) and the depth of its doorways' passages.
const CHAMBER_M: f32 = 8.8;
/// The passage's half width and head (above the floor).
const PASSAGE_HALF_M: f32 = 1.5;
const PASSAGE_HEAD_M: f32 = 6.0;
/// Where an iwan's back wall stands from the centre, the iwan's half width (two thirds of the
/// pishtaq's frame), and its head (above the floor).
const IWAN_BACK_M: f32 = 18.0;
const IWAN_HEAD_M: f32 = 20.0;
/// The inner dome: its springing above the floor, its thickness, and its rise.
const DOME_SPRING_M: f32 = 14.5;
const DOME_THICK_M: f32 = 0.8;
const DOME_RISE_M: f32 = 9.3;
/// The roof slab over the chamber, under the block's top.
const ROOF_SLAB_M: f32 = 0.6;
/// How far a pishtaq's frame stands out from its wall.
const FRAME_OUT_M: f32 = 1.2;

const CHAMBER_DOME: [u8; 3] = [238, 234, 226];
const INLAY_FLOOR: [u8; 3] = [214, 204, 190];
const CENOTAPH: [u8; 3] = [244, 242, 236];
const JALI: [u8; 3] = [220, 212, 196];

/// Whether `b` is a domed marble tomb with four great arches drawn hollow at `lod`.
pub(super) fn hollow(b: &Block, lod: Lod) -> bool {
    lod != Lod::Far
        && b.stone == Stone::Marble
        && b.arches.len() == 4
        && b.domes.len() == 1
        && b.chamfer_m > 2.0
        && b.base_m > 0.0
        && b.yaw_deg == 0.0
        && b.size_m[0] == b.size_m[1]
        && b.pishtaq_m.is_some()
}

/// The tomb's mass round its iwans, passages and chamber, and the chamber's dome and
/// fittings, in the stone's `colour`.
pub(super) fn build(m: &mut Model, b: &Block, colour: [u8; 3], lod: Lod) {
    let c = Vec2::from(b.at_m);
    let half = b.size_m[0] / 2.0;
    let [w, top] = b.pishtaq_m.expect("a pishtaq");
    let iwan = (0.66 * w / 2.0).min(IWAN_BACK_M - CHAMBER_M);
    let floor = b.base_m;
    let roof = b.top_m;
    // Each quarter, in its own `(along x, along z)` with both positive.
    for (sx, sz) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let at = |x: f32, z: f32| c + Vec2::new(sx * x, sz * z);
        let solid = |m: &mut Model, x: [f32; 2], z: [f32; 2]| {
            let (p, q) = (at(x[0], z[0]), at(x[1], z[1]));
            kit::solid_box(
                m,
                colour,
                Vec3::new(p.x.min(q.x), floor, p.y.min(q.y)),
                Vec3::new(p.x.max(q.x), roof, p.y.max(q.y)),
            );
        };
        let (k, ph, ib, ch) = (CHAMBER_M, PASSAGE_HALF_M, IWAN_BACK_M, b.chamfer_m);
        let flat = k * (std::f32::consts::PI / 8.0).tan();
        // Beside each passage, between the iwans and the corners, and the corner itself.
        solid(m, [k, ib], [ph, iwan]);
        solid(m, [ph, iwan], [k, ib]);
        solid(m, [iwan, half], [iwan, half - ch]);
        solid(m, [iwan, half - ch], [half - ch, half]);
        let corner = [
            at(half - ch, half - ch),
            at(half, half - ch),
            at(half - ch, half),
        ];
        kit::deck(m, colour, &corner, [floor, roof]);
        // Between the chamber's diagonal face and the iwans' side walls.
        let wedge = [
            at(k, flat),
            at(k, iwan),
            at(iwan, iwan),
            at(iwan, k),
            at(flat, k),
        ];
        kit::deck(m, colour, &wedge, [floor, roof]);
    }
    // Over each passage and each iwan, up to the roof.
    for axis in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        let across = axis.perp();
        let piece = |m: &mut Model, a: [f32; 2], h: f32, y0: f32| {
            let p = c + axis * a[0] - across * h;
            let q = c + axis * a[1] + across * h;
            kit::solid_box(
                m,
                colour,
                Vec3::new(p.x.min(q.x), y0, p.y.min(q.y)),
                Vec3::new(p.x.max(q.x), roof, p.y.max(q.y)),
            );
        };
        piece(
            m,
            [CHAMBER_M, IWAN_BACK_M],
            PASSAGE_HALF_M,
            floor + PASSAGE_HEAD_M,
        );
        let door = Door {
            at: c + axis * (IWAN_BACK_M - 0.4),
            inward: -axis,
            half_m: PASSAGE_HALF_M,
            y: [floor, floor + PASSAGE_HEAD_M],
            colour: OAK,
        };
        m.hang_door(door);
        m.light_doorway(&door);
        piece(m, [IWAN_BACK_M, half], iwan, floor + IWAN_HEAD_M);
        frame(
            m,
            c,
            axis,
            half,
            [iwan, w / 2.0],
            [floor, floor + IWAN_HEAD_M, top],
            colour,
        );
    }
    chamber(m, c, floor, roof, colour, lod);
}

/// The pishtaq's frame round the open iwan facing `axis`: its two jambs and the panel over
/// the opening, standing out from the face, with the pointed arch's spandrels.
fn frame(
    m: &mut Model,
    c: Vec2,
    axis: Vec2,
    half: f32,
    [iwan, w]: [f32; 2],
    [y0, head, top]: [f32; 3],
    colour: [u8; 3],
) {
    let across = axis.perp();
    let out = [half, half + FRAME_OUT_M];
    let piece = |m: &mut Model, a: [f32; 2], b: [f32; 2], y: [f32; 2]| {
        let p = c + axis * a[0] + across * b[0];
        let q = c + axis * a[1] + across * b[1];
        kit::solid_box(
            m,
            colour,
            Vec3::new(p.x.min(q.x), y[0], p.y.min(q.y)),
            Vec3::new(p.x.max(q.x), y[1], p.y.max(q.y)),
        );
    };
    piece(m, out, [-w, -iwan], [y0, top]);
    piece(m, out, [iwan, w], [y0, top]);
    piece(m, out, [-iwan, iwan], [head, top]);
    // The arch's shoulders, filling the opening's top corners in the face's plane.
    let shoulder = 0.3 * (head - y0);
    for s in [-1.0f32, 1.0] {
        let at = |x: f32| c + axis * half + across * (s * x);
        let foot = at(iwan);
        let apex = at(0.0);
        let p = |q: Vec2, y: f32| Vec3::new(q.x, y, q.y);
        let b = m.part(colour);
        let tri = [p(foot, head - shoulder), p(foot, head), p(apex, head)];
        let n = Vec3::new(axis.x, 0.0, axis.y);
        super::parts::face(b, &tri, n);
        super::parts::face(b, &[tri[0], tri[2], tri[1]], -n);
        let mid = (foot + at(iwan * 0.5)) * 0.5;
        m.collide(
            Vec3::new(mid.x, head - shoulder * 0.25, mid.y),
            (Vec3::new(across.x.abs(), 0.0, across.y.abs()) * iwan * 0.5
                + Vec3::new(axis.x.abs(), 0.0, axis.y.abs()) * 0.4)
                .with_y(shoulder * 0.5),
        );
    }
}

/// The octagonal chamber: its inlaid floor, inner dome and roof slab, the cenotaphs and the
/// screen round them.
fn chamber(m: &mut Model, c: Vec2, floor: f32, roof: f32, colour: [u8; 3], lod: Lod) {
    let phase = -std::f32::consts::FRAC_PI_8;
    let octagon = kit::polygon(c, 8, CHAMBER_M, phase);
    super::parts::prism(m.part(INLAY_FLOOR), &octagon, floor, floor + 0.05, false);
    kit::deck(m, colour, &octagon, [roof - ROOF_SLAB_M, roof]);
    let spring = floor + DOME_SPRING_M;
    let at = Vec3::new(c.x, floor, c.y);
    let reach = Vec3::new(CHAMBER_M + 0.4, 0.0, CHAMBER_M + 0.4);
    let room = [
        at - reach.with_y(0.5),
        at + reach.with_y(DOME_SPRING_M + DOME_RISE_M),
    ];
    m.light(at + Vec3::Y * 10.0, 12.0, room);
    // Wide enough at its foot to cover the octagon's corners.
    let r = [
        CHAMBER_M,
        CHAMBER_M / (std::f32::consts::PI / 8.0).cos() + 0.1,
    ];
    let r = [r[0], r[1].max(r[0] + DOME_THICK_M)];
    hollow_dome(
        m,
        c,
        0.0,
        std::f32::consts::TAU,
        r[0],
        r[1],
        spring,
        DOME_RISE_M,
        if lod == Lod::Full { 32 } else { 16 },
        6,
        colour,
        CHAMBER_DOME,
        colour,
        12,
    );
    kit::dome_lid(m, c, r, spring, DOME_RISE_M, 6);
    // Mumtaz Mahal's cenotaph in the middle, Shah Jahan's to its west (`-z`).
    for (dz, len) in [(0.0, 2.6), (-2.4, 2.9)] {
        kit::solid_box(
            m,
            CENOTAPH,
            Vec3::new(c.x - len / 2.0, floor, c.y + dz - 0.55),
            Vec3::new(c.x + len / 2.0, floor + 1.4, c.y + dz + 0.55),
        );
    }
    // The marble screen (1643), open where it faces the south (`-x`) door.
    let screen = Shell {
        outer: JALI,
        inner: JALI,
        edge: JALI,
    };
    kit::drum(
        m,
        screen,
        c - Vec2::Y * 1.2,
        8,
        phase,
        [4.6, 4.8],
        [floor, floor + 2.4],
        &[[4.0, floor + 2.4]],
    );
}

#[cfg(test)]
#[path = "mughal_tomb_tests.rs"]
mod tests;
