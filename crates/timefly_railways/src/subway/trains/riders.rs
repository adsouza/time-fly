//! The people who sit in the cars, reading newspapers and books, in the clothes of the year.

use bevy_math::{Vec2, Vec3};

use super::super::letters::Board;
use super::super::paint::{Colour, Paint, dim, rgb};
use super::Era;
use super::shape::{SKIN_M, Shape};

/// The breadth (m) of a seat, and how high it is.
pub const SEAT_M: f32 = 0.48;
pub const SEAT_HIGH_M: f32 = 0.46;

#[derive(Clone, Copy, PartialEq)]
enum Hat {
    None,
    /// With a brim: a fedora, or a straw one.
    Brim,
    /// A bell over the ears, of the 1920s.
    Cloche,
    /// With a peak.
    Peak,
    /// Knitted.
    Knit,
}

#[derive(Clone, Copy, PartialEq)]
enum Hair {
    Short,
    Long,
    /// Combed out round.
    Round,
}

struct Dress {
    coat: u32,
    legs: u32,
    skirt: bool,
    shoes: u32,
    hat: (Hat, u32),
    hair: Hair,
}

const fn dress(
    coat: u32,
    legs: u32,
    skirt: bool,
    shoes: u32,
    hat: (Hat, u32),
    hair: Hair,
) -> Dress {
    Dress {
        coat,
        legs,
        skirt,
        shoes,
        hat,
        hair,
    }
}

use Hair::{Long, Round, Short};
use Hat::{Brim, Cloche, Knit, None as Bare, Peak};

const NONE: (Hat, u32) = (Bare, 0);

/// Until about 1965: hats, overcoats and stockings.
const HATTED: [Dress; 6] = [
    dress(0x3b3a3d, 0x35353a, false, 0x1c1714, (Brim, 0x4a4642), Short),
    dress(
        0x7a3040,
        0x6e2b3a,
        true,
        0x2a1b18,
        (Cloche, 0x5b2432),
        Short,
    ),
    dress(0x6b563c, 0x4b4234, false, 0x3a2417, (Brim, 0x76603f), Short),
    dress(0x2f4a5c, 0x2b4353, true, 0x1d1a1a, (Cloche, 0x24394a), Long),
    dress(0x4d5145, 0x3c3d38, false, 0x241c18, (Peak, 0x55524a), Short),
    dress(0x8a6f4e, 0x3d3630, false, 0x2b1d14, NONE, Short),
];

/// To about 1985: wide collars, bright knits and denim.
const SEVENTIES: [Dress; 6] = [
    dress(0x8d4a22, 0x35507a, false, 0x4a2c1a, NONE, Round),
    dress(0xc98a1f, 0x5a3a24, false, 0x3a2418, NONE, Long),
    dress(0x3f5a34, 0x2f4668, false, 0x6a4a2e, (Peak, 0x2d3f6a), Short),
    dress(0xa8323a, 0x7b2a35, true, 0x2a1c1c, NONE, Long),
    dress(0x4b4a63, 0x4a4650, false, 0x1d1a1a, (Brim, 0x3c3a3a), Short),
    dress(0xd8cdb4, 0x39598a, false, 0xe8e4da, NONE, Round),
];

/// To about 2005: big jackets, suits and trainers.
const NINETIES: [Dress; 6] = [
    dress(0x2f3f7a, 0x3b5576, false, 0xe9e6e0, (Peak, 0x1f2a55), Short),
    dress(0x6b2f6e, 0x202024, false, 0x1c1a1c, NONE, Long),
    dress(0x4a4d52, 0x43464b, false, 0x1a1614, NONE, Short),
    dress(0x1f7a78, 0x4a6a92, false, 0xd8d6d0, NONE, Round),
    dress(0xb5343a, 0x24252a, true, 0x1d1a1a, NONE, Long),
    dress(0xc9b083, 0x5b5245, false, 0x4a3020, (Knit, 0x5a2f2a), Short),
];

const TODAY: [Dress; 6] = [
    dress(0x1f2226, 0x2a3442, false, 0xeceae6, (Knit, 0x8a8478), Short),
    dress(0xb78a5a, 0x1f2124, false, 0x2a2422, NONE, Long),
    dress(0x4c5c44, 0x3d5270, false, 0x9a7650, (Peak, 0x20262e), Short),
    dress(0x7f8a96, 0x24262b, false, 0xf0efec, NONE, Round),
    dress(0xc85a3c, 0x2c3e58, false, 0xe4e0d8, NONE, Long),
    dress(0x2b3a5c, 0x55585c, false, 0x33241c, NONE, Short),
];

const SKINS: [u32; 6] = [0xe0b08c, 0x7d5236, 0xc48f68, 0x5a3a28, 0xe8bfa0, 0xa8744e];
/// Those of Beijing's riders, whose hair is black.
const BEIJING_SKINS: [u32; 3] = [0xe8bfa0, 0xdba982, 0xe0b694];
const HAIRS: [u32; 6] = [0x4a3526, 0x17120f, 0x241a14, 0x120e0c, 0x8a6a42, 0x5c5856];

#[derive(Clone, Copy, PartialEq)]
enum Reading {
    /// A sheet as wide as the reader's reach.
    Broadsheet,
    Tabloid,
    Book,
}

/// Where a rider's parts are: the seat's front of the wall, and the way they face.
#[derive(Clone, Copy)]
struct Place {
    at: Vec3,
    /// 1 on the right side of the car, facing its left.
    side: f32,
}

impl Place {
    /// The point `right` of the rider's middle, `up` from the floor and `front` of the seat's
    /// back.
    fn at(&self, right: f32, up: f32, front: f32) -> Vec3 {
        self.at + self.turned(Vec3::new(right, up, front))
    }

    fn turned(&self, v: Vec3) -> Vec3 {
        Vec3::new(v.x * self.side, v.y, -v.z * self.side)
    }
}

/// Seats some readers on the benches of a car: others in each variant.
pub(super) fn seat(paint: &mut Paint, shape: &Shape, cab: bool, variant: usize, era: Era) {
    let wall = shape.side_m - SKIN_M - 0.055;
    let mut n = variant * 7;
    for (k, [a, b]) in shape.benches(cab).into_iter().enumerate() {
        let count = ((b - a) / SEAT_M).round();
        for side in [1.0f32, -1.0] {
            let row = k * 2 + usize::from(side < 0.0);
            // One on most benches, two on some, never side by side.
            let taken: &[usize] = match (row + variant) % 5 {
                0 => &[],
                1 if count >= 6.0 => &[1, 5],
                3 if count >= 4.0 => &[0, 3],
                _ => &[2],
            };
            for &i in taken.iter().filter(|i| (**i as f32) < count) {
                let x = a + (i as f32 + 0.5) * (b - a) / count;
                let place = Place {
                    at: Vec3::new(x, 0.0, wall * side),
                    side,
                };
                reader(paint, &place, n, era, shape.is_beijing());
                n += 1;
            }
        }
    }
}

fn reader(paint: &mut Paint, place: &Place, n: usize, era: Era, beijing: bool) {
    let wardrobe = match era.year.get() {
        ..=1965 => &HATTED,
        1966..=1985 => &SEVENTIES,
        1986..=2005 => &NINETIES,
        _ => &TODAY,
    };
    let dress = &wardrobe[(n * 5 + 1) % wardrobe.len()];
    let of = |all: &[u32]| rgb(all[(n * 7 + 2) % all.len()]);
    let (skin, hair) = if beijing {
        (of(&BEIJING_SKINS), rgb(0x17120f))
    } else {
        (of(&SKINS), of(&HAIRS))
    };
    let reading = match n % 5 {
        0 | 3 => Reading::Broadsheet,
        2 => Reading::Tabloid,
        _ => Reading::Book,
    };
    let (coat, legs) = (rgb(dress.coat), rgb(dress.legs));
    let hand = match reading {
        Reading::Broadsheet => [0.31, 0.93, 0.4],
        Reading::Tabloid => [0.23, 0.92, 0.41],
        Reading::Book => [0.1, 0.84, 0.42],
    };
    for s in [-1.0, 1.0] {
        let p = |r: f32, u, f| place.at(r * s, u, f);
        let knee = p(0.11, 0.53, 0.58);
        taper(paint, p(0.09, 0.54, 0.16), knee, [0.095, 0.068], legs);
        let shin = if dress.skirt { skin } else { legs };
        let ankle = p(0.1, 0.1, 0.6);
        taper(paint, knee, ankle, [0.064, 0.044], shin);
        oval(
            paint,
            p(0.1, 0.05, 0.67),
            Vec3::new(0.05, 0.05, 0.135),
            [4, 6],
            rgb(dress.shoes),
        );
        let shoulder = p(0.17, 1.01, 0.15);
        let elbow = p(f32::max(hand[0], 0.2) * 0.95, 0.76, 0.24);
        let wrist = p(hand[0], hand[1], hand[2]);
        taper(paint, shoulder, elbow, [0.062, 0.05], dim(coat, 0.93));
        taper(paint, elbow, wrist, [0.05, 0.036], dim(coat, 0.97));
        oval(paint, wrist, Vec3::splat(0.043), [4, 6], skin);
    }
    if dress.skirt {
        taper(
            paint,
            place.at(0.0, 0.56, 0.12),
            place.at(0.0, 0.52, 0.56),
            [0.17, 0.16],
            legs,
        );
    }
    // The body, broader than it is deep.
    let body = |up, r: f32, f: f32| (place.at(0.0, up, 0.15), Vec3::new(r, 0.0, f));
    let rings = [
        body(0.47, 0.17, 0.13),
        body(0.62, 0.17, 0.135),
        body(0.82, 0.175, 0.125),
        body(0.98, 0.2, 0.115),
        body(1.06, 0.14, 0.09),
        body(1.09, 0.06, 0.06),
    ];
    for w in rings.windows(2) {
        ring_band(paint, place, w[0], w[1], coat);
    }
    taper(
        paint,
        place.at(0.0, 1.06, 0.15),
        place.at(0.0, 1.17, 0.17),
        [0.052, 0.05],
        skin,
    );
    head(paint, place, dress, skin, hair);
    match reading {
        Reading::Book => book(paint, place, n),
        paper => newspaper(paint, place, paper, n, beijing),
    }
}

fn head(paint: &mut Paint, place: &Place, dress: &Dress, skin: Colour, hair: Colour) {
    let middle = place.at(0.0, 1.25, 0.19);
    oval(paint, middle, Vec3::new(0.076, 0.112, 0.092), [7, 10], skin);
    let p = |r, u, f| middle + place.turned(Vec3::new(r, u, f));
    // Looking down at the page: the eyes are nearly shut.
    for s in [-1.0, 1.0] {
        let (r, u) = (0.031 * s, 0.012);
        let c = [(-0.015, 0.0), (0.015, 0.0), (0.013, 0.01), (-0.013, 0.01)]
            .map(|(x, y)| p(r + x, u + y, 0.0885));
        paint.quad(c, dim(hair, 0.5), place.turned(Vec3::Z));
    }
    oval(
        paint,
        p(0.0, -0.018, 0.092),
        Vec3::new(0.012, 0.024, 0.014),
        [3, 5],
        dim(skin, 0.96),
    );
    match dress.hair {
        Hair::Short => oval(
            paint,
            p(0.0, 0.026, -0.022),
            Vec3::new(0.083, 0.108, 0.088),
            [6, 9],
            hair,
        ),
        Hair::Long => {
            oval(
                paint,
                p(0.0, 0.026, -0.024),
                Vec3::new(0.088, 0.112, 0.09),
                [6, 9],
                hair,
            );
            taper(
                paint,
                p(0.0, 0.03, -0.045),
                p(0.0, -0.21, -0.06),
                [0.086, 0.07],
                hair,
            );
        }
        Hair::Round => oval(
            paint,
            p(0.0, 0.05, -0.04),
            Vec3::new(0.145, 0.142, 0.132),
            [7, 10],
            hair,
        ),
    }
    let colour = rgb(dress.hat.1);
    let brim = |paint: &mut Paint, u, f, radius: [f32; 2]| {
        let (a, b) = (p(0.0, u, f), p(0.0, u + 0.012, f));
        taper(paint, a, b, radius, colour);
        for (at, up) in [(b, Vec3::Y), (a, -Vec3::Y)] {
            let rim: Vec<_> = (0..12)
                .map(|i| {
                    let (s, c) = (i as f32 / 12.0 * std::f32::consts::TAU).sin_cos();
                    let q = at + Vec3::new(c, 0.0, s) * radius[0];
                    (q, dim(colour, lit(up)), Vec2::ZERO)
                })
                .collect();
            paint.face(&rim, up);
        }
    };
    let crown =
        |paint: &mut Paint, u, f, half: Vec3| oval(paint, p(0.0, u, f), half, [6, 10], colour);
    match dress.hat.0 {
        Hat::None => {}
        Hat::Brim => {
            brim(paint, 0.062, -0.005, [0.15, 0.148]);
            crown(paint, 0.075, -0.012, Vec3::new(0.092, 0.1, 0.105));
        }
        Hat::Cloche => {
            crown(paint, 0.045, -0.018, Vec3::new(0.099, 0.112, 0.112));
            taper(
                paint,
                p(0.0, 0.03, -0.012),
                p(0.0, 0.0, -0.016),
                [0.101, 0.122],
                dim(colour, 0.9),
            );
        }
        Hat::Peak => {
            crown(paint, 0.062, -0.014, Vec3::new(0.09, 0.085, 0.1));
            let c = [(-0.07, 0.06), (0.07, 0.06), (0.05, 0.16), (-0.05, 0.16)];
            for (up, y) in [(Vec3::Y, 0.066), (-Vec3::Y, 0.062)] {
                let peak = c.map(|(r, f)| p(r, y - (f - 0.06) * 0.25, f));
                paint.quad(peak, dim(colour, 0.8 * lit(up)), up);
            }
        }
        Hat::Knit => {
            crown(paint, 0.055, -0.016, Vec3::new(0.09, 0.105, 0.102));
            taper(
                paint,
                p(0.0, 0.03, -0.012),
                p(0.0, 0.066, -0.012),
                [0.095, 0.096],
                dim(colour, 0.82),
            );
        }
    }
}

/// The two halves of what is held open: for each its board from outside (what others see) and
/// from inside, about its middle, and half its size.
fn leaves(place: &Place, spine: [f32; 2], half: Vec2, fold: f32, lean: f32) -> [[Board; 2]; 2] {
    [-1.0, 1.0].map(|s| {
        let (sin, cos) = fold.sin_cos();
        // From the spine out to its edge, which comes back towards the reader.
        let along = place.turned(Vec3::new(s * cos, 0.0, -sin));
        let away = place.turned(Vec3::new(s * sin, 0.0, cos));
        let up = (Vec3::Y * lean.cos() + away * lean.sin()).normalize();
        let centre = place.at(0.0, spine[0], spine[1]) + along * half.x;
        let out = along.cross(up).normalize();
        let out = if out.dot(away) < 0.0 { -out } else { out };
        // A board's height runs along `out × along`.
        let board = |out: Vec3| {
            let along = if out.cross(along).dot(up) > 0.0 {
                along
            } else {
                -along
            };
            Board { centre, along, out }
        };
        [board(out), board(-out)]
    })
}

fn newspaper(paint: &mut Paint, place: &Place, kind: Reading, n: usize, beijing: bool) {
    let half = if kind == Reading::Broadsheet {
        Vec2::new(0.18, 0.27)
    } else {
        Vec2::new(0.135, 0.185)
    };
    let sheet = rgb(0xe6e1d2);
    let grey = rgb(0x8f8b82);
    let black = rgb(0x26241f);
    let pages = leaves(place, [0.93, 0.5], half, 0.42, 0.22);
    for (i, page) in pages.iter().enumerate() {
        for (j, board) in page.iter().enumerate() {
            let light = if j == 0 { 0.96 } else { 0.86 };
            board.panel(paint, Vec2::ZERO, half, 0.002, dim(sheet, light));
            let panel = |paint: &mut Paint, x: f32, y: f32, w: f32, h: f32, colour| {
                let at = Vec2::new(x, y) * half;
                board.panel(paint, at, Vec2::new(w, h) * half, 0.005, colour);
            };
            // Which outer page is the front one: the reader's right hand's, seen from before
            // them on the left.
            let front = j == 0 && i == 0;
            if front {
                let (name, height) = match (kind == Reading::Tabloid, beijing) {
                    (true, false) => ("BUZZ", 0.065),
                    (false, false) => ("THE DAILY FLY", 0.028),
                    (true, true) => ("嗡嗡", 0.08),
                    (false, true) => ("苍蝇日报", 0.05),
                };
                board.write(
                    paint,
                    name,
                    Vec2::new(0.0, 0.84 * half.y),
                    height,
                    0.006,
                    black,
                );
            }
            let top = if front { 0.58 } else { 0.84 };
            panel(paint, -0.1, top, 0.76, 0.045, black);
            panel(paint, -0.25, top - 0.14, 0.6, 0.035, black);
            let photo = if (n + i + j).is_multiple_of(2) {
                -0.42
            } else {
                0.42
            };
            panel(paint, photo, 0.12, 0.42, 0.24, dim(grey, 0.8));
            panel(paint, photo + 0.06, 0.06, 0.16, 0.16, dim(grey, 0.45));
            for k in 0..8 {
                let y = -0.24 - 0.085 * k as f32;
                for x in [-0.58, 0.0, 0.58] {
                    panel(paint, x, y, 0.23, 0.02, grey);
                }
            }
            for k in 0..4 {
                panel(paint, -photo, 0.3 - 0.1 * k as f32, 0.4, 0.022, grey);
            }
        }
    }
}

fn book(paint: &mut Paint, place: &Place, n: usize) {
    const COVERS: [u32; 6] = [0x8c2f2a, 0x2f5a7c, 0x3d6b48, 0xc9972e, 0x5b3a6a, 0xd9d2c0];
    let cover = rgb(COVERS[(n * 5 + 1) % COVERS.len()]);
    let ink = rgb(COVERS[(n * 5 + 4) % COVERS.len()]);
    let half = Vec2::new(0.07, 0.105);
    let grey = rgb(0x9b978c);
    for page in leaves(place, [0.88, 0.46], half, 0.3, 0.5) {
        let [outer, inner] = page;
        outer.panel(paint, Vec2::ZERO, half, 0.008, cover);
        outer.panel(
            paint,
            Vec2::new(0.0, 0.045),
            Vec2::new(0.045, 0.012),
            0.011,
            ink,
        );
        outer.panel(
            paint,
            Vec2::new(0.0, -0.03),
            Vec2::new(0.032, 0.032),
            0.011,
            dim(ink, 0.8),
        );
        inner.panel(paint, Vec2::ZERO, half * 0.95, 0.004, rgb(0xf0ebdc));
        for k in 0..9 {
            let y = 0.075 - 0.0185 * k as f32;
            inner.panel(
                paint,
                Vec2::new(0.0, y),
                Vec2::new(0.052, 0.003),
                0.006,
                grey,
            );
        }
    }
}

/// How the lamps overhead light a face with this normal.
fn lit(n: Vec3) -> f32 {
    0.74 + 0.22 * n.y + 0.05 * n.x
}

fn taper(paint: &mut Paint, a: Vec3, b: Vec3, radii: [f32; 2], colour: Colour) {
    const SIDES: usize = 7;
    let dir = (b - a).normalize_or(Vec3::Y);
    let p = dir.any_orthonormal_vector();
    let q = dir.cross(p);
    let ring = |i: usize| {
        let (s, c) = (i as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
        p * c + q * s
    };
    for i in 0..SIDES {
        let (n, m) = (ring(i), ring(i + 1));
        let at = |p: Vec3, n: Vec3| (p, dim(colour, lit(n)), Vec2::ZERO);
        paint.face(
            &[
                at(a + n * radii[0], n),
                at(b + n * radii[1], n),
                at(b + m * radii[1], m),
                at(a + m * radii[0], m),
            ],
            n + m,
        );
    }
}

/// An upright band between two level ovals about the rider's middle.
fn ring_band(
    paint: &mut Paint,
    place: &Place,
    (a, ra): (Vec3, Vec3),
    (b, rb): (Vec3, Vec3),
    colour: Colour,
) {
    const SIDES: usize = 10;
    let ring = |i: usize| {
        let (s, c) = (i as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
        place.turned(Vec3::new(c, 0.0, s))
    };
    let rise = (ra.x - rb.x) / (b.y - a.y).max(1e-3);
    for i in 0..SIDES {
        let (n, m) = (ring(i), ring(i + 1));
        let at = |p: Vec3, r: Vec3, n: Vec3| {
            let normal = (n + Vec3::Y * rise).normalize();
            (p + n * r, dim(colour, lit(normal)), Vec2::ZERO)
        };
        let half = |r: Vec3| Vec3::new(r.x, 0.0, r.z);
        paint.face(
            &[
                at(a, half(ra), n),
                at(a, half(ra), m),
                at(b, half(rb), m),
                at(b, half(rb), n),
            ],
            n + m,
        );
    }
}

/// An oval with its axes along the car's: its half sizes across the rider, up, and before them.
pub(super) fn oval(
    paint: &mut Paint,
    centre: Vec3,
    half: Vec3,
    [rows, sides]: [usize; 2],
    colour: Colour,
) {
    let at = |row: usize, side: usize| {
        let (sp, cp) = (row as f32 / rows as f32 * std::f32::consts::PI).sin_cos();
        let (st, ct) = (side as f32 / sides as f32 * std::f32::consts::TAU).sin_cos();
        Vec3::new(sp * ct, cp, sp * st)
    };
    let corner = |n: Vec3| (centre + n * half, dim(colour, lit(n)), Vec2::ZERO);
    for r in 0..rows {
        for s in 0..sides {
            let c = [at(r, s), at(r, s + 1), at(r + 1, s + 1), at(r + 1, s)];
            let towards = c[0] + c[1] + c[2] + c[3];
            // The rows by its poles are triangles.
            if r == 0 {
                paint.face(&[corner(c[0]), corner(c[2]), corner(c[3])], towards);
            } else if r + 1 == rows {
                paint.face(&[corner(c[0]), corner(c[1]), corner(c[2])], towards);
            } else {
                paint.face(&c.map(corner), towards);
            }
        }
    }
}
