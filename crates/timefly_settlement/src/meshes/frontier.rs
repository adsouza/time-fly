//! The main street of a town of the American West: timber stores, a hotel, a saloon and a livery
//! barn behind false fronts, and the rails their customers' horses were hitched to
//! (`timefly_core::settlement::frontier_town`). They are set out in metres on their own fixed lots
//! ([`FrontierLot`]): `x` across the front from its middle, `y` up from the foot, and how far back
//! from the front of the boardwalk.

use super::regional::Solid;
use super::{Builder, Openings, Part, Vec3};
use Part::{Roof, Wall};
use timefly_core::settlement::architecture::Design;
use timefly_core::settlement::frontier_town::{FLOOR_M, FrontierLot, WALK_M};

/// The saloon's doorway (m): half its width, and its head over the building's foot.
pub const SALOON_DOOR: [f32; 2] = [0.85, 3.05];
/// The saloon's room (m) within its walls: half its width, how far back from the front of the
/// boardwalk it starts and ends, and its ceiling over the building's foot.
pub const SALOON_ROOM: ([f32; 1], [f32; 2], f32) = ([4.3], [2.75, 17.75], 3.85);
/// The saloon's sign board (m): half its width, its foot and head over the building's foot, and
/// how far back its face is from the front of the boardwalk.
pub const SALOON_SIGN: (f32, [f32; 2], f32) = (3.35, [4.1, 5.2], 2.45);
/// The front window beside the saloon's door is painted on; the wall's thickness there (m).
const WALL_M: f32 = 0.15;
/// How deep a part is set into the one it stands on (m).
const SET: f32 = 0.05;

/// A part of a building: a box, or the roof over it with its ridge from front to back.
#[derive(Clone, Copy, Debug)]
struct Piece {
    x: [f32; 2],
    y: [f32; 2],
    back: [f32; 2],
    look: Look,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Look {
    Boards,
    /// The kit's roofing: shingles, and the dark paint of doors and trim.
    Dark,
    /// Boards with windows, or windows and a door, up to a height (m).
    Glazed(Openings, f32),
    Gable,
}
use Look::{Boards, Dark, Gable, Glazed};

const fn piece(x: [f32; 2], y: [f32; 2], back: [f32; 2], look: Look) -> Piece {
    Piece { x, y, back, look }
}

/// The boardwalk with the floor behind it, the posts and the roof over it, on a front `w` wide
/// and `d` deep.
fn walk(w: f32, d: f32) -> impl Iterator<Item = Piece> {
    let half = w / 2.0;
    let front = WALK_M as f32;
    [
        piece([-half, half], [0., FLOOR_M], [0., d], Boards),
        piece([-half + 0.02, half - 0.02], [3.15, 3.3], [0.1, front], Dark),
    ]
    .into_iter()
    .chain([-1., 1.].map(|s| {
        let x = s * (half - 0.25);
        piece(
            [x - 0.07, x + 0.07],
            [FLOOR_M - SET, 3.2],
            [0.2, 0.34],
            Boards,
        )
    }))
}

/// The false front's cornice, `w` wide under the top `h`.
fn cornice(w: f32, h: f32, back: f32) -> Piece {
    piece([-w / 2., w / 2.], [h - 0.3, h], [back, back + 0.55], Dark)
}

fn pieces(design: Design) -> Vec<Piece> {
    let Some(lot) = FrontierLot::of(design) else {
        // The hitching rail, of a unit lot: a pole on two posts.
        return vec![
            piece([-0.5, 0.5], [0.88, 1.], [0.02, 0.98], Boards),
            piece([-0.4, -0.36], [0., 0.9], [0.1, 0.9], Boards),
            piece([0.36, 0.4], [0., 0.9], [0.1, 0.9], Boards),
        ];
    };
    let (w, d, h) = (lot.width_m as f32, lot.depth_m as f32, lot.height_m);
    let half = w / 2.0;
    let front = WALK_M as f32;
    let foot = FLOOR_M - SET;
    let mut out = Vec::new();
    match design {
        Design::FalseFront => {
            out.extend(walk(w, d));
            out.extend([
                piece(
                    [-half + 0.1, half - 0.1],
                    [foot, 3.6],
                    [front + 0.1, d - 0.1],
                    Boards,
                ),
                piece(
                    [-half + 0.05, half - 0.05],
                    [3.5, 5.1],
                    [front + 0.05, d - 0.03],
                    Gable,
                ),
                piece(
                    [-half + 0.02, half - 0.02],
                    [foot + 0.01, h - 0.2],
                    [front - 0.1, front + 0.15],
                    Glazed(Openings::SashFront, 3.4),
                ),
                piece(
                    [-half * 0.7, half * 0.7],
                    [3.9, 4.8],
                    [front - 0.18, front - 0.05],
                    Dark,
                ),
                cornice(w, h, front - 0.25),
            ]);
        }
        Design::FrontierHotel => {
            let posts = [-half + 0.25, 0., half - 0.25];
            out.extend([
                piece([-half, half], [0., FLOOR_M], [0., d], Boards),
                piece(
                    [-half + 0.1, half - 0.1],
                    [foot, 6.3],
                    [front + 0.1, d - 0.1],
                    Glazed(Openings::SashRear, 6.2),
                ),
                piece(
                    [-half + 0.05, half - 0.05],
                    [6.2, 8.1],
                    [front + 0.05, d - 0.03],
                    Gable,
                ),
                piece(
                    [-half + 0.02, half - 0.02],
                    [foot + 0.01, h - 0.2],
                    [front - 0.1, front + 0.15],
                    Glazed(Openings::SashFront, 6.6),
                ),
                cornice(w, h, front - 0.25),
                piece(
                    [-half + 0.03, half - 0.03],
                    [3.5, 3.66],
                    [0.05, front],
                    Boards,
                ),
                piece([-half + 0.06, half - 0.06], [4.5, 4.6], [0.23, 0.31], Dark),
                piece([-half + 0.02, half - 0.02], [6.4, 6.55], [0.1, front], Dark),
            ]);
            out.extend(
                posts.map(|x| piece([x - 0.08, x + 0.08], [foot, 6.45], [0.19, 0.35], Boards)),
            );
        }
        Design::Saloon => {
            let ([room], [from, to], ceiling) = SALOON_ROOM;
            let [door, head] = SALOON_DOOR;
            let (sign, board, face) = SALOON_SIGN;
            out.extend(walk(w, d));
            out.extend([-1., 1.].map(|s: f32| {
                let (a, b) = (s * room, s * (room + WALL_M));
                piece(
                    [a.min(b), a.max(b)],
                    [foot, ceiling + SET],
                    [from - 0.1, to + 0.1],
                    Boards,
                )
            }));
            out.push(piece(
                [-room - 0.05, room + 0.05],
                [foot - 0.01, ceiling + 0.04],
                [to, to + WALL_M],
                Boards,
            ));
            out.extend([-1., 1.].map(|s: f32| {
                let (a, b) = (s * door, s * (room + 0.1));
                piece(
                    [a.min(b), a.max(b)],
                    [foot - 0.02, head + SET],
                    [from - WALL_M, from],
                    Glazed(Openings::SashRear, head + SET),
                )
            }));
            out.extend([
                piece(
                    [-half + 0.02, half - 0.02],
                    [head, h - 0.2],
                    [from - 0.2, from + 0.02],
                    Boards,
                ),
                piece(
                    [-half + 0.04, half - 0.04],
                    [ceiling, 5.7],
                    [from - 0.02, d - 0.05],
                    Gable,
                ),
                piece([-sign, sign], board, [face, from - 0.17], Dark),
                cornice(w, h, from - 0.4),
            ]);
        }
        _ => {
            out.extend([
                piece([-half + 0.1, half - 0.1], [0., 4.2], [0.5, d - 0.1], Boards),
                piece(
                    [-half + 0.05, half - 0.05],
                    [4.1, 6.7],
                    [0.45, d - 0.03],
                    Gable,
                ),
                piece(
                    [-half + 0.02, half - 0.02],
                    [0., h - 0.2],
                    [0.2, 0.55],
                    Boards,
                ),
                piece([-1.9, 1.9], [0., 3.9], [0.1, 0.25], Dark),
                piece([-0.7, 0.7], [4.7, 6.3], [0.12, 0.27], Dark),
                cornice(w, h, 0.),
            ]);
        }
    }
    out
}

/// Whether `design` is one of these.
pub(super) const fn draws(design: Design) -> bool {
    matches!(
        design,
        Design::FalseFront
            | Design::FrontierHotel
            | Design::Saloon
            | Design::Livery
            | Design::HitchingRail
    )
}

/// What a length in metres is multiplied by for the unit form, along x, y and z.
fn unit(design: Design) -> Vec3 {
    FrontierLot::of(design).map_or(Vec3::ONE, |l| {
        Vec3::new(l.width_m as f32, l.height_m, l.depth_m as f32).recip()
    })
}

/// The boxes round the pieces of `design`, for the fly's colliders.
pub(super) fn solids(design: Design) -> Vec<Solid> {
    let k = unit(design);
    pieces(design)
        .iter()
        .map(|p| {
            let mid = |[a, b]: [f32; 2]| (a + b) / 2.0;
            let half = |[a, b]: [f32; 2]| (b - a) / 2.0;
            Solid::new(
                [mid(p.x) * k.x, 0.5 - mid(p.back) * k.z],
                [half(p.x) * k.x, half(p.back) * k.z],
                p.y.map(|y| y * k.y),
            )
        })
        .collect()
}

pub(super) fn build(b: &mut Builder, design: Design) {
    let k = unit(design);
    for p in pieces(design) {
        // Each about its own middle, since windows are set out from the middle of a face.
        let mut own = Builder::default();
        let mid = (p.x[0] + p.x[1]) / 2.0 * k.x;
        let lo = Vec3::new(p.x[0] * k.x - mid, p.y[0] * k.y, 0.5 - p.back[1] * k.z);
        let hi = Vec3::new(p.x[1] * k.x - mid, p.y[1] * k.y, 0.5 - p.back[0] * k.z);
        match p.look {
            Boards => own.cuboid(lo, hi, Wall, Wall, false),
            Dark => own.cuboid(lo, hi, Roof, Roof, false),
            Glazed(openings, head) => {
                (own.openings, own.head) = (openings, head * k.y);
                own.cuboid(lo, hi, Wall, Wall, false);
            }
            Gable => gable(&mut own, lo, hi),
        }
        b.append(own, mid, 0.);
    }
}

/// A roof between `lo` and `hi`, its ridge along z over the middle.
fn gable(b: &mut Builder, lo: Vec3, hi: Vec3) {
    let v = Vec3::new;
    let ridge = |z| v((lo.x + hi.x) / 2.0, hi.y, z);
    let (a, c) = (ridge(lo.z), ridge(hi.z));
    let foot = |x, z| v(x, lo.y, z);
    b.polygon(&[foot(lo.x, hi.z), foot(hi.x, hi.z), c], Wall, false);
    b.polygon(&[foot(hi.x, lo.z), foot(lo.x, lo.z), a], Wall, false);
    b.polygon(&[foot(hi.x, hi.z), foot(hi.x, lo.z), a, c], Roof, false);
    b.polygon(&[foot(lo.x, lo.z), foot(lo.x, hi.z), c, a], Roof, false);
    b.polygon(
        &[
            foot(lo.x, lo.z),
            foot(hi.x, lo.z),
            foot(hi.x, hi.z),
            foot(lo.x, hi.z),
        ],
        Wall,
        false,
    );
}
