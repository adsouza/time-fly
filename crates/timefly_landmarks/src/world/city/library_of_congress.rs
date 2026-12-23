//! The Library of Congress's Thomas Jefferson Building (1897): a granite quadrangle whose west
//! front hides the Great Hall, white marble stairs under a ceiling of stained glass, and in whose
//! middle stands the Main Reading Room, an octagon of coloured marbles under a coffered dome.
//!
//! In the model's frame the west front looks out along `+z` and the octagon is at the origin. It
//! is eight alike wedges, each built looking out along `+x` and turned into place.

use super::super::super::carved::Arches;
use super::super::super::interiors::{column, deck, deco_box, guard, polygon, solid_box, wall};
use super::super::super::ornament::{Faces, Facets, Panel, Quarter, lining};
use super::super::super::parts::{lathe, lathe_sides};
use super::super::castles;
use super::*;

const GRANITE: Colour = [204, 202, 194];
const MARBLE: Colour = [236, 232, 222];
const SIENA: Colour = [206, 160, 92];
const NUMIDIA: Colour = [142, 66, 48];
const TENNESSEE: Colour = [84, 50, 42];
const CREAM: Colour = [230, 212, 172];
const AZURE: Colour = [72, 108, 128];
const OLIVE: Colour = [112, 116, 74];
const MAHOGANY: Colour = [112, 62, 40];
const LEATHER: Colour = [70, 92, 72];
const BOOKS: [Colour; 3] = [[108, 48, 42], [58, 66, 84], [128, 98, 58]];
const SEPIA: Colour = [176, 134, 92];
const PANE: Colour = [198, 220, 226];
const AMBER: Colour = [240, 204, 120];
const LAMP: Colour = [255, 240, 204];

/// The main floor, up the west stairs.
const FLOOR: f32 = 5.5;
/// The octagon: from the middle to its arches, to the alcoves' backs and to their outer wall.
const ROOM: f32 = 15.3;
const BACK: f32 = 19.8;
const OUTER: f32 = 20.8;
/// Its gallery's floor, the gallery's ceiling, the dome's foot and its eye.
const GALLERY: f32 = 14.6;
const UPPER: f32 = 20.0;
const SPRING: f32 = 28.6;
const EYE: f32 = 43.2;
const EYE_R: f32 = 3.6;
const HALF: f32 = PI / 8.;

/// The Great Hall: half its width, its ends (`z`), its ceiling and its upper floor.
const HALL_X: f32 = 21.;
const HALL_Z: [f32; 2] = [35., 53.];
const CEILING: f32 = 25.6;
const ROOF: f32 = 27.6;
const PIANO: f32 = 13.2;
/// The part of it open from floor to ceiling.
const COURT_X: f32 = 8.6;
const COURT_Z: [f32; 2] = [37.6, 50.4];
/// The front wall and the wall between the vestibule and the hall.
const FRONT: [f32; 2] = [56.5, 58.];
/// Half a doorway and its head; half the way on to the octagon and its ceiling.
const DOOR: [f32; 2] = [1.5, 10.4];
const DOORS: [f32; 3] = [-6., 0., 6.];
const PASSAGE: [f32; 2] = [3., 11.];

const ALCOVE: Arches = Arches {
    wall: SIENA,
    under: MARBLE,
    point: 0.,
    segs: 8,
};
const WHITE_ARCH: Arches = Arches {
    wall: MARBLE,
    under: CREAM,
    point: 0.,
    segs: 8,
};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

fn segs(lod: Lod, full: usize, mid: usize) -> usize {
    if lod == Lod::Full { full } else { mid }
}

pub(super) fn library(s: &mut Site) {
    ranges(s);
    let near = s.near();
    if near {
        for k in 0..8 {
            s.m.extend_placed(wedge(k == 2, s.lod), Vec2::ZERO, k as f32 * 2. * HALF);
        }
        reading_room(&mut s.m, s.lod);
        great_hall(&mut s.m, s.lod);
        stairs(&mut s.m, s.lod);
        lamps(&mut s.m);
    } else {
        s.block(GRANITE, [0., 46., 2. * HALL_X, 24.], 0., ROOF);
        let ring = polygon(Vec2::ZERO, 8, OUTER, HALF);
        s.polygon(GRANITE, &ring, 0., UPPER + 0.8);
        let ring = polygon(Vec2::ZERO, 8, ROOM + 1.6, HALF);
        s.polygon(GRANITE, &ring, UPPER, 31.);
    }
    s.block(
        GRANITE,
        [0., 27.5, 2. * PASSAGE[0] + 5., 14.],
        if near { 12. } else { 0. },
        18.,
    );
    west_front(s);
    dome_outside(s);
}

/// The quadrangle's ranges and the book stacks that cross its courts.
fn ranges(s: &mut Site) {
    for side in [-1., 1.] {
        s.masonry(GRANITE, [side * 60., -3., 19., 104.], 0., 25.);
        s.masonry(GRANITE, [side * 36., 46., 30., 22.], 0., 25.);
        for z in [48.5, -54.5] {
            s.masonry(GRANITE, [side * 59.2, z, 21.4, 21.], 0., 28.);
        }
        s.masonry(GRANITE, [side * 35.5, 0., 30., 14.], 0., 21.);
    }
    s.masonry(GRANITE, [0., -54., 101., 20.], 0., 25.);
    s.masonry(GRANITE, [0., -32., 14., 24.], 0., 21.);
}

/// The middle of the west front: the double stairs, three arched doors and the portico over them.
fn west_front(s: &mut Site) {
    let steps = s.steps(16, 8, 4);
    for i in 0..steps {
        let t = |k: usize| k as f32 / steps as f32;
        let z = 65.8 - (65.8 - FRONT[1]) * t(i + 1);
        s.block(
            GRANITE,
            [0., 0.5 * (z + 65.8 - 7.8 * t(i)), 22., 7.8 / steps as f32],
            0.,
            FLOOR * t(i + 1),
        );
    }
    for side in [-1., 1.] {
        s.block(GRANITE, [side * 12., 62., 2., 7.6], 0., FLOOR + 1.);
    }
    let n = s.steps(12, 8, 5);
    s.block(MARBLE, [0., 58.7, 30., 1.4], 11.8, 12.8);
    for i in 0..4 {
        for d in [-0.75, 0.75] {
            let x = -12. + 8. * i as f32 + d;
            let shaft = [(0.62, 12.8), (0.5, 13.4), (0.44, 20.8), (0.7, 21.8)];
            castles::round(&mut s.m, MARBLE, v2(x, 58.7), &shaft, n);
        }
    }
    s.block(MARBLE, [0., 58.7, 30., 1.6], 21.8, 23.6);
    s.block(GRANITE, [0., 57., 2. * HALL_X + 1., 3.4], ROOF - 1.4, ROOF);
    s.taper(COPPER, [0., 46., 40., 22.], ROOF, 30., [30., 12.]);
    if !s.near() {
        return;
    }
    let p = Panel::wall(v(0., 0., FRONT[1]), Vec3::Z);
    for x in [-16., -8., 0., 8., 16.] {
        arched(&mut s.m, &p, [x, 13.6, 1.7, 18.], [DARK, MARBLE]);
        if x.abs() > 10. {
            arched(&mut s.m, &p, [x, 6.4, 1.5, 9.], [DARK, MARBLE]);
        }
    }
}

/// A round-headed window on `p`: its middle, foot, half width and springing.
fn arched(m: &mut Model, p: &Panel, [x, foot, half, spring]: [f32; 4], [pane, frame]: [Colour; 2]) {
    for (w, lift, c) in [(half + 0.4, 0.05, frame), (half, 0.1, pane)] {
        let mut ring = vec![v2(x - w, foot), v2(x + w, foot)];
        ring.extend((0..=8).map(|i| v2(x, spring) + w * Vec2::from_angle(PI * i as f32 / 8.)));
        p.paint(m, c, lift, &ring);
    }
}

/// The copper dome, its lantern and the gilded torch of learning on top.
fn dome_outside(s: &mut Site) {
    let n = s.steps(32, 24, 16);
    let r = 18.6;
    let at = |phi: f32| (r * phi.cos(), 31. + 16. * phi.sin());
    let rows = s.steps(8, 5, 4);
    let mut profile = vec![(r + 0.8, 30.2), (r + 0.8, 31.)];
    profile.extend((0..=rows).map(|i| at(1.32 * i as f32 / rows as f32)));
    let top = profile[profile.len() - 1];
    if s.near() {
        lathe_sides(s.m.round_part(COPPER), Vec2::ZERO, &profile, n, 0.);
        let skin = |u: f32, w: f32| {
            let (r, y) = at(1.32 * w);
            let d = Vec2::from_angle(2. * PI * u) * r;
            v(d.x, y, d.y)
        };
        guard(&mut s.m, Vec2::ZERO, [16, 6], -1., &skin);
    } else {
        castles::round(&mut s.m, COPPER, Vec2::ZERO, &profile, n);
    }
    let lantern = [
        (top.0 + 0.2, top.1 - 0.4),
        (4., 49.4),
        (4.4, 49.6),
        (3., 50.8),
        (0.5, 51.4),
    ];
    s.roundel(COPPER, [0., 0.], &lantern);
    s.roundel(
        GOLD,
        [0., 0.],
        &[(0.4, 51.4), (0.9, 51.9), (0.7, 52.4), (0., 53.)],
    );
}

/// The reading room's lining: eight-sided over its arches, round above.
fn dome(u: f32, w: f32) -> Vec3 {
    let a = u * 2. * PI;
    let off = (a + HALF).rem_euclid(2. * HALF) - HALF;
    let phi = 0.5 * PI * w;
    let foot = ROOM / off.cos();
    let round = EYE_R + (ROOM - EYE_R) * phi.cos();
    let r = foot + (round - foot) * (4. * w).min(1.);
    let d = Vec2::from_angle(a) * r;
    v(d.x, SPRING + (EYE - SPRING) * phi.sin(), d.y)
}

/// An eighth of the octagon; `open` where the way in from the Great Hall comes through.
fn wedge(open: bool, lod: Lod) -> Model {
    let mut m = Model::default();
    let half = |x: f32| x * HALF.tan();
    let side = half(ROOM);
    let n = segs(lod, 8, 5);
    let arches = Arches { segs: n, ..ALCOVE };
    // Below, one arch into the alcove; over it, the gallery's three.
    let across = [ROOM, ROOM + 1.];
    arches.wall(
        &mut m,
        false,
        [-side, side],
        across,
        [FLOOR, GALLERY],
        &[[-3.9, 3.9, FLOOR + 4.]],
    );
    let bays = [-2.9, 0., 2.9].map(|z| [z - 1.1, z + 1.1, GALLERY + 2.4]);
    arches.wall(
        &mut m,
        false,
        [-side, side],
        across,
        [GALLERY, UPPER + 0.8],
        &bays,
    );
    wall(
        &mut m,
        CREAM,
        false,
        [-side, side],
        across,
        [UPPER + 0.8, SPRING],
        &[],
    );
    let back = half(OUTER);
    let doors: &[[f32; 3]] = if open {
        &[[-PASSAGE[0], PASSAGE[0], PASSAGE[1]]]
    } else {
        &[]
    };
    wall(
        &mut m,
        GRANITE,
        false,
        [-back, back],
        [BACK, OUTER],
        [0., UPPER + 0.8],
        doors,
    );
    for (c, [y0, y1]) in [
        (MARBLE, [GALLERY - 0.7, GALLERY]),
        (CREAM, [UPPER, UPPER + 0.8]),
    ] {
        let [a, b] = [ROOM + 0.3, OUTER - 0.1];
        let lid = [[a, -half(a)], [b, -half(b)], [b, half(b)], [a, half(a)]].map(Vec2::from);
        deck(&mut m, c, &lid, [y0, y1]);
    }
    // The drum outside, up to the dome.
    let drum = half(ROOM + 1.6);
    wall(
        &mut m,
        GRANITE,
        false,
        [-drum, drum],
        [ROOM + 1., ROOM + 1.6],
        [UPPER, 31.],
        &[],
    );
    let out = Panel::wall(v(ROOM + 1.6, 0., 0.), Vec3::X);
    arched(&mut m, &out, [0., 22., 3.6, 24.6], [DARK, GRANITE]);
    bookcases(&mut m, open);
    let p = Panel::wall(v(ROOM, 0., 0.), Vec3::NEG_X);
    panelling(&mut m, &p, side);
    window(&mut m, &p, lod);
    pier(&mut m, lod);
    desks(&mut m, open);
    m
}

/// Books in the alcove and on the gallery over it.
fn bookcases(m: &mut Model, open: bool) {
    let p = Panel::wall(v(BACK, 0., 0.), Vec3::NEG_X);
    for (foot, rows) in [(FLOOR + 0.4, 7), (GALLERY + 0.4, 4)] {
        for k in 0..8 {
            let z = -7.2 + 1.8 * k as f32;
            if open && foot < GALLERY && z > -4.8 && z < 3.4 {
                continue;
            }
            p.fill(
                m,
                MAHOGANY,
                0.04,
                v2(z, foot - 0.4),
                v2(z + 1.8, foot + 0.95 * rows as f32 + 0.2),
            );
            for j in 0..rows {
                let y = foot + 0.95 * j as f32;
                let c = BOOKS[(k * 5 + j * 3 + k * j) % 3];
                let high = 0.6 + 0.06 * ((k * 7 + j * 5) % 4) as f32;
                p.fill(m, c, 0.08, v2(z + 0.12, y), v2(z + 1.68, y + high));
            }
        }
    }
}

/// The marble panels, balustrade and gilded cornice of one side.
fn panelling(m: &mut Model, p: &Panel, side: f32) {
    for s in [-1.0f32, 1.] {
        for (y, c) in [
            ([FLOOR, FLOOR + 1.1], TENNESSEE),
            ([GALLERY - 1.9, GALLERY - 0.9], NUMIDIA),
        ] {
            let (a, b) = (s * 4.1, s * side);
            p.fill(m, c, 0.03, v2(a.min(b), y[0]), v2(a.max(b), y[1]));
        }
    }
    for (y0, y1, out, c) in [
        (GALLERY - 0.7, GALLERY - 0.1, 0.35, MARBLE),
        (GALLERY + 0.95, GALLERY + 1.1, 0.3, MARBLE),
        (UPPER + 0.4, UPPER + 1.1, 0.5, CREAM),
        (UPPER + 1.1, UPPER + 1.4, 0.8, GOLD),
        (SPRING - 1.1, SPRING - 0.3, 0.4, CREAM),
        (SPRING - 0.3, SPRING, 0.6, GOLD),
    ] {
        deco_box(m, c, v(ROOM - out, y0, -side), v(ROOM, y1, side));
    }
    // Balusters before the gallery.
    for i in 0..18 {
        let z = -side + 0.4 + (2. * side - 0.8) * i as f32 / 17.;
        deco_box(
            m,
            MARBLE,
            v(ROOM - 0.25, GALLERY, z - 0.08),
            v(ROOM - 0.1, GALLERY + 0.95, z + 0.08),
        );
    }
}

/// The great half-round window high in one side: the nation's seal in glass, the states' round it.
fn window(m: &mut Model, p: &Panel, lod: Lod) {
    let n = segs(lod, 16, 8);
    let at = |r: f32, i: usize| {
        let d = Vec2::from_angle(PI * i as f32 / n as f32) * r;
        p.point(v2(d.x, UPPER + 2.2 + d.y)) + Vec3::NEG_X * 0.1
    };
    for (r0, r1, c) in [(4.6, 5.1, GOLD), (3.5, 3.65, GOLD), (1.5, 1.65, GOLD)] {
        for i in 0..n {
            face(
                m.part(c),
                &[at(r0, i), at(r1, i), at(r1, i + 1), at(r0, i + 1)],
                Vec3::NEG_X,
            );
        }
    }
    for i in 0..n {
        let c = if i % 2 == 0 { AMBER } else { PANE };
        for (r0, r1, c) in [(3.65, 4.6, c), (1.65, 3.5, PANE)] {
            face(
                m.glass_part(c),
                &[at(r0, i), at(r1, i), at(r1, i + 1), at(r0, i + 1)],
                Vec3::NEG_X,
            );
        }
        face(
            m.glass_part(AMBER),
            &[at(0., 0), at(1.5, i), at(1.5, i + 1)],
            Vec3::NEG_X,
        );
    }
    p.fill(m, GOLD, 0.12, v2(-5.1, UPPER + 1.9), v2(5.1, UPPER + 2.2));
}

/// The clustered columns at a corner, with a figure ten feet tall on them.
fn pier(m: &mut Model, lod: Lod) {
    let n = segs(lod, 10, 6);
    let corner = ROOM / HALF.cos();
    let d = Vec2::from_angle(HALF);
    let at = |r: f32, across: f32| d * r + d.perp() * across;
    for (c, r) in [
        (at(corner - 0.3, 0.), 0.85),
        (at(corner - 0.1, 1.2), 0.5),
        (at(corner - 0.1, -1.2), 0.5),
    ] {
        column(m, NUMIDIA, c, r, [FLOOR + 1.3, UPPER - 0.8], n);
        for (y0, y1, wide, c1) in [
            (FLOOR, FLOOR + 1.3, 1.25, TENNESSEE),
            // Round the shaft's own swelling head.
            (UPPER - 0.85, UPPER - 0.1, 1.65, GOLD),
        ] {
            lathe_sides(
                m.part(c1),
                c,
                &[(r * wide, y0), (r * wide, y1), (0., y1 + 0.02)],
                n,
                0.,
            );
        }
    }
    let foot = at(corner - 1., 0.);
    let block = [(1.5, UPPER - 0.1), (1.5, UPPER + 1.4), (0., UPPER + 1.42)];
    lathe(m.part(MARBLE), foot, &block, 8, HALF);
    let robed = [
        (0.62, 0.),
        (0.5, 0.5),
        (0.46, 1.4),
        (0.56, 2.1),
        (0.5, 2.5),
        (0.17, 2.7),
        (0.16, 2.8),
        (0.27, 2.95),
        (0.27, 3.15),
        (0., 3.35),
    ];
    let robed = robed.map(|(r, y)| (r, UPPER + 1.4 + y));
    lathe_sides(m.round_part(MARBLE), foot, &robed, n, 0.);
    m.collide(v(foot.x, UPPER + 2.3, foot.y), v(1.8, 4.8, 1.8));
}

/// Three rings of readers' desks, with a lit lamp to each run of them.
fn desks(m: &mut Model, open: bool) {
    let aisle: f32 = if open { 1.5 } else { 0.9 };
    for r in [6.6, 9.2, 11.8] {
        let end = r * HALF.tan();
        for s in [-1.0f32, 1.] {
            let (a, b) = ((s * aisle).min(s * end), (s * aisle).max(s * end));
            solid_box(m, MAHOGANY, v(r, FLOOR, a), v(r + 0.9, FLOOR + 0.75, b));
            solid_box(m, MAHOGANY, v(r - 0.1, FLOOR, a), v(r, FLOOR + 1.25, b));
            deco_box(
                m,
                LEATHER,
                v(r + 0.15, FLOOR + 0.75, a + 0.1),
                v(r + 0.8, FLOOR + 0.78, b - 0.1),
            );
            let c = v2(r + 0.12, 0.5 * (a + b));
            deco_box(
                m,
                GOLD,
                v(c.x - 0.03, FLOOR + 1.2, c.y - 0.03),
                v(c.x + 0.03, FLOOR + 1.6, c.y + 0.03),
            );
            let shade = [(0.3, FLOOR + 1.55), (0.12, FLOOR + 1.8), (0., FLOOR + 1.82)];
            lathe_sides(m.glass_part(LAMP), c, &shade, 6, 0.);
        }
    }
}

/// The coffered dome with its painted collar and lantern, the floor and the central desk.
fn reading_room(m: &mut Model, lod: Lod) {
    let middle = v(0., 26., 0.);
    // The mural about the eye takes the lining's last part.
    let collar = 0.8;
    let cells = [40, 8];
    let coffers = |u: f32, w: f32| dome(u, w * collar);
    lining(
        m,
        [80, segs(lod, 12, 8)],
        &coffers,
        Faces::Toward(middle),
        &|_, _, _| CREAM,
    );
    guard(m, Vec2::ZERO, [24, 9], 0.6, &dome);
    let mut f = Facets::default();
    for j in 0..cells[1] {
        for i in 0..cells[0] {
            let at = |a: f32, b: f32| {
                // The octagon's corners fall between two coffers.
                let p = coffers(
                    (i as f32 + a + 0.5) / cells[0] as f32,
                    (j as f32 + b) / cells[1] as f32,
                );
                p + (middle - p).normalize() * 0.1
            };
            let out = middle - at(0.5, 0.5);
            let [lo, hi] = [0.16, 0.84];
            f.push(
                AZURE,
                vec![at(lo, lo), at(hi, lo), at(hi, hi), at(lo, hi)],
                out,
            );
            if lod == Lod::Full {
                let lift = |a: f32, b: f32| at(a, b) + out.normalize() * 0.12;
                f.push(
                    GOLD,
                    vec![
                        lift(0.5, 0.24),
                        lift(0.72, 0.5),
                        lift(0.5, 0.76),
                        lift(0.28, 0.5),
                    ],
                    out,
                );
            }
        }
    }
    f.draw(m);
    // The Evolution of Civilization: twelve seated figures on gold.
    let mural = |u: f32, w: f32| dome(u, collar + (1. - collar) * w);
    lining(
        m,
        [48, 3],
        &mural,
        Faces::Toward(middle),
        &|k, j, q| match (k % 4, j, q) {
            (_, 2, _) => GOLD,
            (0, 0, Quarter::Foot) | (0, 1, Quarter::Foot) => MARBLE,
            (0, 1, Quarter::Head) => SEPIA,
            (0, 0, _) => [NUMIDIA, OLIVE, AZURE][(k / 4) % 3],
            (1 | 3, _, Quarter::Back | Quarter::On) => MARBLE,
            (1 | 3, _, _) => OLIVE,
            _ => SEPIA,
        },
    );
    // The lantern over the eye: Human Understanding on a blue sky.
    let n = 16;
    let cup = |u: f32, w: f32| {
        let d = Vec2::from_angle(2. * PI * u) * EYE_R;
        v(d.x, EYE + 3. * w, d.y)
    };
    let below = v(0., 40., 0.);
    lining(m, [n, 1], &cup, Faces::Toward(below), &|_, _, _| CREAM);
    for i in 0..8 {
        let at = |a: f32, w: f32| cup((i as f32 + a) / 8., w) * v(0.97, 1., 0.97);
        let pane = [at(0.25, 0.2), at(0.75, 0.2), at(0.75, 0.9), at(0.25, 0.9)];
        face(m.glass_part(PANE), &pane, below - pane[0]);
    }
    let lid = Panel::ceiling(v(0., EYE + 3., 0.), Vec3::X);
    let ring: Vec<Vec2> = (0..n).map(|i| radial(i, n) * (EYE_R + 0.1)).collect();
    lid.paint(m, AZURE, 0., &ring);
    lid.star(m, MARBLE, 0.1, Vec2::ZERO, [0.9, 2.2], 8);
    m.collide(v(0., EYE + 3.4, 0.), v(7.4, 0.8, 7.4));
    // The floor.
    let ring = polygon(Vec2::ZERO, 8, OUTER - 0.1, HALF);
    deck(m, SEPIA, &ring, [0., FLOOR]);
    let ground = Panel::floor(v(0., FLOOR, 0.), Vec3::X);
    for (r, c, lift) in [
        (14., TENNESSEE, 0.02),
        (13.6, CREAM, 0.04),
        (5.6, NUMIDIA, 0.06),
        (5.2, CREAM, 0.08),
    ] {
        ground.paint(m, c, lift, &polygon(Vec2::ZERO, 24, r, 0.));
    }
    // The desk the books come up to, round the superintendent's stand.
    let round = |m: &mut Model, r: [f32; 2], h: f32| {
        let profile = [
            (r[1], FLOOR),
            (r[1], FLOOR + h),
            (r[0], FLOOR + h),
            (r[0], FLOOR),
        ];
        lathe_sides(m.part(MAHOGANY), Vec2::ZERO, &profile, 24, 0.);
    };
    round(m, [3.4, 4.2], 1.2);
    round(m, [0.1, 1.7], 2.1);
    let disc = [(1.7, FLOOR + 2.1), (0., FLOOR + 2.12)];
    lathe_sides(m.part(MAHOGANY), Vec2::ZERO, &disc, 24, 0.);
    let ring = |u: f32, w: f32| {
        let d = Vec2::from_angle(2. * PI * u) * 3.4;
        v(d.x, FLOOR + 1.2 * w, d.y)
    };
    guard(m, Vec2::ZERO, [12, 1], 0.7, &ring);
    m.collide(v(0., FLOOR + 1.05, 0.), v(2.9, 2.1, 2.9));
}

/// The Great Hall and the vestibule before it: their walls, floors, arcades and glass ceiling.
fn great_hall(m: &mut Model, lod: Lod) {
    let [z0, z1] = HALL_Z;
    let x = [-HALL_X, HALL_X];
    solid_box(m, CREAM, v(x[0], 0., z0 - 1.), v(x[1], FLOOR, FRONT[1]));
    solid_box(
        m,
        GRANITE,
        v(x[0], CEILING, z0 - 1.),
        v(x[1], ROOF, FRONT[1]),
    );
    let doorways = DOORS.map(|x| [x - DOOR[0], x + DOOR[0], DOOR[1]]);
    wall(m, GRANITE, true, x, FRONT, [FLOOR, CEILING], &doorways);
    let arches = Arches {
        segs: segs(lod, 8, 5),
        ..WHITE_ARCH
    };
    let wide = DOORS.map(|x| [x - 2., x + 2., FLOOR + 3.6]);
    arches.wall(m, true, x, [z1, z1 + 0.8], [FLOOR, PIANO], &wide);
    let way = [-PASSAGE[0], PASSAGE[0], PASSAGE[1]];
    wall(m, MARBLE, true, x, [z0 - 1., z0], [FLOOR, CEILING], &[way]);
    for side in [-1., 1.] {
        let across = [side * HALL_X, side * (HALL_X - 0.6)];
        let across = [
            f32::min(across[0], across[1]),
            f32::max(across[0], across[1]),
        ];
        wall(
            m,
            MARBLE,
            false,
            [z0, FRONT[0]],
            across,
            [FLOOR, CEILING],
            &[],
        );
    }
    passage(m);
    court(m, arches);
    ceiling(m);
    hall_floor(m);
    // Gold mosaic over the vestibule, and Pompeian red on the upper walls.
    let over = Panel::ceiling(v(0., PIANO - 0.8, 0.5 * (z1 + 0.8 + FRONT[0])), Vec3::Z);
    over.tiles(
        m,
        [v2(-14., -1.3), v2(14., 1.3)],
        1.4,
        &|k, j, q| match ((k + j) % 2, q) {
            (0, Quarter::Foot | Quarter::Head) => GOLD,
            (0, _) => MARBLE,
            _ => CREAM,
        },
    );
    for (z, out) in [(z0, Vec3::Z), (FRONT[0], Vec3::NEG_Z)] {
        let p = Panel::wall(v(0., 0., z), out);
        for x in [-15., -9., -3., 3., 9., 15.] {
            p.fill(m, NUMIDIA, 0.03, v2(x - 2.5, PIANO + 1.), v2(x + 2.5, 21.6));
            p.fill(m, GOLD, 0.05, v2(x - 2.2, PIANO + 1.3), v2(x + 2.2, 21.3));
            p.fill(
                m,
                NUMIDIA,
                0.07,
                v2(x - 2.1, PIANO + 1.4),
                v2(x + 2.1, 21.2),
            );
            p.placed(v2(x, 17.6), 1.)
                .star(m, OLIVE, 0.09, Vec2::ZERO, [0.7, 1.4], 8);
        }
        p.fill(m, AZURE, 0.05, v2(-20., 22.2), v2(20., 24.));
        p.fill(m, GOLD, 0.07, v2(-20., 23.8), v2(20., 24.));
    }
}

/// The way on to the reading room.
fn passage(m: &mut Model) {
    let (half, top) = (PASSAGE[0], PASSAGE[1]);
    let z = [OUTER - 0.3, HALL_Z[0] - 0.9];
    solid_box(m, SEPIA, v(-half - 1., 0., z[0]), v(half + 1., FLOOR, z[1]));
    solid_box(m, CREAM, v(-half - 1., top, z[0]), v(half + 1., 12.4, z[1]));
    for s in [-1.0f32, 1.] {
        let (a, b) = (s * half, s * (half + 2.));
        solid_box(m, SIENA, v(a.min(b), FLOOR, z[0]), v(a.max(b), top, z[1]));
        let p = Panel::wall(v(a, 0., 0.5 * (z[0] + z[1])), Vec3::X * -s);
        p.fill(m, TENNESSEE, 0.03, v2(-6.4, FLOOR), v2(6.4, FLOOR + 1.2));
        for k in -1..=1 {
            let u = 4.2 * k as f32;
            p.fill(m, GOLD, 0.03, v2(u - 1.7, FLOOR + 1.8), v2(u + 1.7, 10.2));
            p.fill(m, OLIVE, 0.05, v2(u - 1.5, FLOOR + 2.), v2(u + 1.5, 10.));
        }
    }
    let p = Panel::ceiling(v(0., top, 0.5 * (z[0] + z[1])), Vec3::Z);
    p.tiles(
        m,
        [v2(-half, -6.4), v2(half, 6.4)],
        1.5,
        &|k, j, q| match ((k + j) % 2, q) {
            (0, Quarter::Foot | Quarter::Head) => GOLD,
            (0, _) => AZURE,
            _ => CREAM,
        },
    );
}

/// Two storeys of arches round the hall's open middle, and the upper floor behind them.
fn court(m: &mut Model, arches: Arches) {
    let z0 = HALL_Z[0];
    let [c0, c1] = COURT_Z;
    let [l, r] = [-COURT_X, COURT_X];
    let t = 0.8;
    // Upper floor, but for the middle and the wells of the two stairs.
    let y = [PIANO - 0.8, PIANO];
    for (a, b) in [
        (v2(-HALL_X, c1), v2(HALL_X, FRONT[0])),
        (v2(-HALL_X, z0), v2(HALL_X, c0)),
        (v2(l - 1.6, c0), v2(l, c1)),
        (v2(r, c0), v2(r + 1.6, c1)),
    ] {
        solid_box(m, MARBLE, v(a.x, y[0], a.y), v(b.x, y[1], b.y));
    }
    let long = [-5.6, 0., 5.6].map(|x| [x - 2.2, x + 2.2]);
    let mid = 0.5 * (c0 + c1);
    let short = [-4.2, 0., 4.2].map(|z| [mid + z - 1.6, mid + z + 1.6]);
    for (on_x, along, at, bays) in [
        (true, [l - t, r + t], [[c0 - t, c0], [c1, c1 + t]], long),
        (false, [c0, c1], [[l - t, l], [r, r + t]], short),
    ] {
        for across in at {
            let low = bays.map(|[a, b]| [a, b, FLOOR + 4.]);
            arches.wall(m, on_x, along, across, [FLOOR, y[0]], &low);
            let high = bays.map(|[a, b]| [a, b, PIANO + 4.8]);
            arches.wall(m, on_x, along, across, [PIANO, CEILING], &high);
            let point = |u: f32, y: f32, w: f32| if on_x { v(u, y, w) } else { v(w, y, u) };
            for [a, b] in bays {
                // A balustrade in each upper arch.
                let w = 0.5 * (across[0] + across[1]);
                let (lo, hi) = (point(a, PIANO, w - 0.12), point(b, PIANO + 1., w + 0.12));
                solid_box(m, MARBLE, lo.min(hi), lo.max(hi));
            }
            for y in [y[0], 21.8] {
                let (lo, hi) = (
                    point(along[0], y, across[0] - 0.2),
                    point(along[1], y + 0.7, across[1] + 0.2),
                );
                deco_box(m, CREAM, lo.min(hi), lo.max(hi));
            }
        }
    }
}

/// Six skylights of stained glass between gilded beams.
fn ceiling(m: &mut Model) {
    let mid = 0.5 * (COURT_Z[0] + COURT_Z[1]);
    let p = Panel::ceiling(v(0., CEILING, mid), Vec3::Z);
    p.fill(m, GOLD, 0.03, v2(-COURT_X, -6.4), v2(COURT_X, 6.4));
    for i in 0..3 {
        for j in 0..2 {
            let c = v2(5.6 * (i as f32 - 1.), 6.2 * (j as f32 - 0.5));
            for (half, glass, lift) in [(v2(2.4, 2.7), PANE, 0.06), (v2(1.7, 2.), AMBER, 0.09)] {
                let ring = [
                    v2(-half.x, -half.y),
                    v2(half.x, -half.y),
                    half,
                    v2(-half.x, half.y),
                ];
                let pane = ring.map(|q| p.point(c + q) + Vec3::NEG_Y * lift);
                face(m.glass_part(glass), &pane, Vec3::NEG_Y);
            }
            p.star(m, AZURE, 0.12, c, [0.6, 1.5], 8);
            for d in [-1., 1.] {
                p.fill(
                    m,
                    GOLD,
                    0.12,
                    c + v2(d * 1.75 - 0.06, -2.7),
                    c + v2(d * 1.75 + 0.06, 2.7),
                );
            }
        }
    }
    for x in [-8.4, -2.8, 2.8, 8.4] {
        deco_box(
            m,
            GOLD,
            v(x - 0.3, CEILING - 0.6, COURT_Z[0]),
            v(x + 0.3, CEILING, COURT_Z[1]),
        );
    }
}

/// Marble inlaid with a brass sun and the signs of the zodiac round it.
fn hall_floor(m: &mut Model) {
    let mid = 0.5 * (COURT_Z[0] + COURT_Z[1]);
    let p = Panel::floor(v(0., FLOOR, mid), Vec3::Z);
    p.fill(m, NUMIDIA, 0.02, v2(-8.2, -6.), v2(8.2, 6.));
    p.fill(m, MARBLE, 0.04, v2(-7.4, -5.2), v2(7.4, 5.2));
    p.fill(m, SEPIA, 0.05, v2(-3.4, -3.4), v2(3.4, 3.4));
    p.star(m, GOLD, 0.07, Vec2::ZERO, [1.1, 2.6], 16);
    for i in 0..12 {
        let x = -7. + 14. * (i % 6) as f32 / 5.;
        let z = if i < 6 { -4.4 } else { 4.4 };
        p.star(m, GOLD, 0.07, v2(x, z), [0.25, 0.5], 4);
    }
}

/// The two marble stairs, each up a middle flight to a landing and back along both walls.
fn stairs(m: &mut Model, lod: Lod) {
    let n = segs(lod, 12, 8);
    let mid = 0.5 * (COURT_Z[0] + COURT_Z[1]);
    let landing = 0.5 * (FLOOR + PIANO);
    let (foot, head) = (10.4, 17.2);
    for s in [-1.0f32, 1.] {
        let mut slab = |c: Colour, x: [f32; 2], y: [f32; 2], z: [f32; 2]| {
            let (a, b) = (s * x[0], s * x[1]);
            solid_box(m, c, v(a.min(b), y[0], z[0]), v(a.max(b), y[1], z[1]));
        };
        let step = (head - foot) / n as f32;
        for i in 0..n {
            let up = |k: usize| k as f32 / n as f32;
            let x = foot + step * i as f32;
            let y = FLOOR + (landing - FLOOR) * up(i + 1);
            slab(MARBLE, [x, x + step], [FLOOR, y], [mid - 1.8, mid + 1.8]);
            // The upper flights come back over it, open underneath.
            let y = landing + (PIANO - landing) * up(n - i);
            for z in [[COURT_Z[0], mid - 2.4], [mid + 2.4, COURT_Z[1]]] {
                slab(MARBLE, [x, x + step], [y - 0.9, y], z);
            }
        }
        slab(
            MARBLE,
            [head, HALL_X - 0.6],
            [landing - 0.8, landing],
            [COURT_Z[0], COURT_Z[1]],
        );
        for z in [mid - 2.2, mid + 2.2] {
            for k in 0..4 {
                // The balustrade between the flights, stepped with the lower one.
                let x = [foot + 1.7 * k as f32, foot + 1.7 * (k + 1) as f32];
                let y = FLOOR + (landing - FLOOR) * (k as f32 + 1.) / 4.;
                slab(CREAM, x, [FLOOR, y + 0.9], [z - 0.18, z + 0.18]);
            }
        }
        // A bronze torch-bearer on each newel.
        for z in [mid - 2.2, mid + 2.2] {
            let c = v2(s * (foot - 0.5), z);
            let post = [(0.45, FLOOR), (0.45, FLOOR + 1.5), (0., FLOOR + 1.52)];
            lathe_sides(m.part(MARBLE), c, &post, 8, HALF);
            let y = FLOOR + 1.5;
            let figure = [
                (0.3, y),
                (0.22, y + 0.7),
                (0.26, y + 1.1),
                (0.1, y + 1.4),
                (0.16, y + 1.6),
                (0.05, y + 1.8),
                (0.05, y + 2.3),
            ];
            lathe_sides(m.part(OLIVE), c, &figure, 8, 0.);
            let globe = [
                (0.05, y + 2.3),
                (0.26, y + 2.5),
                (0.26, y + 2.7),
                (0., y + 2.9),
            ];
            lathe_sides(m.glass_part(LAMP), c, &globe, 8, 0.);
            m.collide(v(c.x, FLOOR + 2., c.y), v(0.8, 4., 0.8));
        }
    }
}

fn lamps(m: &mut Model) {
    let doorways = DOORS.map(|x| [x - DOOR[0], x + DOOR[0], DOOR[1]]);
    m.hang_doors(
        MAHOGANY,
        true,
        &doorways,
        [0.5 * (FRONT[0] + FRONT[1]), -1.],
        FLOOR,
    );
    let low = [v(-BACK, FLOOR - 0.5, -BACK), v(BACK, UPPER, BACK)];
    let high = [v(-16.8, UPPER, -16.8), v(16.8, EYE + 3.2, 16.8)];
    for i in 0..4 {
        let d = Vec2::from_angle(PI * (0.25 + 0.5 * i as f32)) * 8.5;
        m.light(v(d.x, 12.5, d.y), 13., low);
    }
    for i in 0..3 {
        let d = radial(i, 3) * 5.;
        m.light(v(d.x, 30.5, d.y), 14.5, high);
    }
    let way = [v(-3.1, FLOOR - 0.5, BACK), v(3.1, 11.2, HALL_Z[0])];
    m.light(v(0., 9., 27.5), 10., way);
    let hall = [
        v(-HALL_X + 0.4, FLOOR - 0.5, HALL_Z[0] - 0.2),
        v(HALL_X - 0.4, CEILING + 0.1, FRONT[0] + 0.2),
    ];
    let mid = 0.5 * (COURT_Z[0] + COURT_Z[1]);
    for x in [-14.5, 14.5] {
        m.light(v(x, 17.5, mid), 8., hall);
    }
    m.light(v(0., 11., mid + 2.), 8., hall);
    m.light(v(0., 20., mid - 1.), 8., hall);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interiors::probe::{blocked, hits};

    fn building() -> Model {
        let mut s = Site {
            founded: false,
            m: Model::default(),
            lod: Lod::Full,
            phase: None,
        };
        library(&mut s);
        s.m
    }

    #[test]
    fn the_way_leads_through_the_great_hall_to_the_reading_room() {
        let m = building();
        let open = |a: Vec3, b: Vec3| assert_eq!(blocked(&m, a, b), None);
        for x in DOORS {
            open(v(x, 8.5, 70.), v(x, 8.5, 45.));
        }
        open(v(0., 8.5, 45.), v(0., 8.5, 6.));
        open(v(0., 8.5, 44.), v(0., 25., 44.));
        // Up to the lantern, and into an alcove and the gallery over it.
        open(v(0., 9., 7.), v(0., 40., 2.));
        open(v(0., 40., 0.), v(0., 45.8, 0.));
        open(v(8., 9., 0.), v(19., 9., 0.));
        open(v(8., 17., 0.), v(19., 17., 0.));
    }

    #[test]
    fn the_upper_hall_is_reached_by_the_stairs() {
        let m = building();
        let mid = 0.5 * (COURT_Z[0] + COURT_Z[1]);
        for s in [-1.0f32, 1.] {
            let way = [
                v(0., 8.5, mid),
                v(s * 9.6, 8.5, mid),
                v(s * 17., 11.6, mid),
                v(s * 17.4, 12., mid + 4.),
            ];
            let on = [v(s * 9.5, 15.5, mid + 4.), v(0., 16.5, 54.)];
            let way: Vec<Vec3> = way.into_iter().chain(on).collect();
            for leg in way.windows(2) {
                assert_eq!(blocked(&m, leg[0], leg[1]), None, "{leg:?}");
            }
        }
    }

    #[test]
    fn the_dome_and_the_glass_ceiling_keep_the_fly_in() {
        let m = building();
        for i in 0..32 {
            let d = radial(i, 32);
            for y in [18., 24., 30., 34., 38., 42.] {
                let out = blocked(&m, v(0., y, 0.), v(d.x * 21.5, y, d.y * 21.5));
                assert!(out.is_some(), "a way out at {i}, {y}");
            }
        }
        for p in [
            v(0., 46.5, 0.),
            v(0., 26., 44.),
            v(20.8, 10., 45.),
            v(25., 10., 45.),
        ] {
            assert!(hits(&m.colliders, p, 0.3), "{p} is open");
        }
    }
}
