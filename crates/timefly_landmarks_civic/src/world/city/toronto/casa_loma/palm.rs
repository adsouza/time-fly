//! The conservatory: marble to the sills, white walls and leaded windows, a round alcove with a
//! fountain in its ferns at the east end, and a dome of coloured glass overhead.
use super::*;
use crate::interiors::{Shell, column, drum, ring_deck, wall};
use crate::world::facade::{Head, Opening, Wall};

/// Its walls from outside and in, and its walls' and battlements' height.
const OUTER: [f32; 4] = [18.9, 33.2, -2.7, 12.6];
const INNER: [f32; 4] = [19.6, 32.6, -2., 11.9];
const CORNICE: f32 = 6.;
const ROOF: f32 = 6.5;
/// The alcove: its middle, and its walls' faces.
const ALCOVE: Vec2 = Vec2::new(33.2, 4.95);
const ROUND: [f32; 2] = [3.55, 4.1];
/// It has seven of the fourteen sides of a round.
const SIDES: usize = 14;
const DOME: Vec2 = Vec2::new(26.1, 4.95);
const DOME_R: f32 = 4.4;
/// The bronze doors at the corridor's end.
const DOOR: &[[f32; 3]] = &[[3.9, 6., 4.2]];

const MARBLE: Colour = [132, 142, 134];
const WHITE_MARBLE: Colour = [214, 212, 204];
const DARK_MARBLE: Colour = [74, 82, 78];
const FERN: Colour = [70, 116, 58];
const BRONZE: Colour = crate::doors::BRONZE;

pub(super) fn draw(s: &mut Site) {
    crenels(s);
    if !s.near() {
        mass(s, CAST, OUTER, [0., ROOF]);
        s.turn(CAST, ALCOVE.into(), &[(ROUND[1], 0.), (ROUND[1], ROOF)]);
        s.dome_on(DAY, DOME.into(), ROOF, DOME_R + 0.4, 1.7);
        return;
    }
    walls(s);
    alcove(s);
    roof(s);
    glass(s);
    floor(s);
    garden(s);
    lamps(s);
}

fn crenels(s: &mut Site) {
    let [x0, x1, z0, z1] = OUTER;
    let r = ROUND[1] - 0.25;
    crenel(s, [x0, z0 + 0.25], [x1 - 0.25, z0 + 0.25], ROOF);
    crenel(s, [x0, z1 - 0.25], [x1 - 0.25, z1 - 0.25], ROOF);
    let p = |k: usize| {
        let q = ALCOVE + Vec2::from_angle(PI * (k as f32 / 7. - 0.5)) * r;
        [q.x, q.y]
    };
    crenel(s, [x1 - 0.25, z0 + 0.25], p(0), ROOF);
    crenel(s, p(7), [x1 - 0.25, z1 - 0.25], ROOF);
    for k in 0..7 {
        crenel(s, p(k), p(k + 1), ROOF);
    }
    for q in [[x1 - 0.3, z0 + 0.3], [x1 - 0.3, z1 - 0.3], p(3), p(4)] {
        crest(s, q, ROOF + 0.5, 1.5);
    }
}

fn walls(s: &mut Site) {
    let [x0, x1, z0, z1] = OUTER;
    let [a0, a1, b0, b1] = INNER;
    let y = [FLOOR, ROOF];
    solid_box(&mut s.m, CAST, v(x0, 0., z0), v(x1, FLOOR, z1));
    let half = ROUND[0];
    let open = [ALCOVE.y - half, ALCOVE.y + half, CORNICE - 0.3];
    let skin = 0.08;
    let m = &mut s.m;
    for (c, on_x, along, across, ways) in [
        (CAST, true, [x0, x1], [z0, b0 - skin], &[][..]),
        (PLASTER, true, [a0, a1], [b0 - skin, b0], &[]),
        (CAST, true, [x0, x1], [b1 + skin, z1], &[]),
        (PLASTER, true, [a0, a1], [b1, b1 + skin], &[]),
        (CAST, false, [b0, b1], [a1 + skin, x1], &[open]),
        (PLASTER, false, [b0, b1], [a1, a1 + skin], &[open]),
        (PLASTER, false, [b0, b1], [x0, a0], DOOR),
    ] {
        wall(m, c, on_x, along, across, y, ways);
    }
    // Indoors, so it is no way in from outside.
    let [u0, u1, top] = DOOR[0];
    m.doors.push(crate::doors::Door {
        at: v2(x0 + 0.3, (u0 + u1) / 2.),
        inward: Vec2::X,
        half_m: (u1 - u0) / 2.,
        y: [FLOOR, top],
        colour: BRONZE,
    });
    // Marble to the sills.
    let dado = [FLOOR, 2.1];
    let w = east(s, a0);
    for (side, u) in [
        (south(s, b0), [a0, a1]),
        (north(s, b1), [a0, a1]),
        (w, [b0, DOOR[0][0]]),
        (w, [DOOR[0][1], b1]),
        (west(s, a1), [b0, open[0]]),
        (west(s, a1), [open[1], b1]),
    ] {
        side.rib(s, MARBLE, u, dado, 0.05);
        side.rib(s, DARK_MARBLE, u, [2.1, 2.2], 0.09);
        side.rib(s, TRIM, u, [CORNICE - 0.35, CORNICE], 0.18);
    }
    let pillars = [3.5, 6.4].map(|z| v2(a0 + 0.4, z));
    let mouth = [open[0] - 0.35, open[1] + 0.35].map(|z| v2(a1 - 0.5, z));
    let segs = s.steps(10, 6, 0);
    for c in pillars {
        column(&mut s.m, DARK_MARBLE, c, 0.2, [FLOOR, 4.6], segs);
    }
    for c in mouth {
        solid_box(
            &mut s.m,
            MARBLE,
            point(c - 0.42, FLOOR),
            point(c + 0.42, 2.1),
        );
        column(&mut s.m, PLASTER, c, 0.3, [2.1, CORNICE - 0.35], segs);
    }
    let head = Opening::new(-4.95, 2.1, 4.2, 5.4, Head::Round);
    w.wall.pane(s.m.part(BRONZE), head, 0.03);
    w.wall.frame(s.m.part(TRIM), head, 0.3, 0.12);
}

/// The side of the alcove numbered `k` of seven, from the north round to the south: its bearing.
fn bearing(k: usize) -> f32 {
    TAU / SIDES as f32 * (k as f32 - 3.)
}

fn alcove(s: &mut Site) {
    let shell = Shell {
        outer: CAST,
        inner: PLASTER,
        edge: CAST,
    };
    // The western half lies open to the room.
    let open: Vec<[f32; 2]> = (4..11).map(|k| [k as f32, ROOF]).collect();
    let phase = -PI / SIDES as f32;
    drum(
        &mut s.m,
        shell,
        ALCOVE,
        SIDES,
        phase,
        ROUND,
        [FLOOR, ROOF],
        &open,
    );
    let half: Vec<Vec2> = (0..=7)
        .map(|k| ALCOVE + Vec2::from_angle(PI * (k as f32 / 7. - 0.5)) * ROUND[1] / phase.cos())
        .collect();
    s.polygon(CAST, &half, 0., FLOOR);
    s.polygon(LEAD, &half, CORNICE + 0.05, ROOF - 0.05);
    let ceiling: Vec<Vec3> = half.iter().map(|&p| point(p, CORNICE + 0.03)).collect();
    face(s.m.part(PLASTER), &ceiling, Vec3::NEG_Y);
    for k in 0..7 {
        let within = inside(s, k);
        let u = [-0.86, 0.86];
        within.rib(s, MARBLE, u, [FLOOR, 2.1], 0.05);
        within.rib(s, DARK_MARBLE, u, [2.1, 2.2], 0.09);
        within.rib(s, TRIM, u, [CORNICE - 0.35, CORNICE], 0.18);
    }
}

/// The inner face of the alcove's side `k`.
fn inside(s: &Site, k: usize) -> Side {
    let w = Wall::round(ALCOVE, ROUND[0], bearing(k), s.lod);
    slant_of(Wall {
        at: w.at,
        out: -w.out,
        lod: s.lod,
    })
}

/// The flat roof, and the dome of glass panes over the middle of the room.
fn roof(s: &mut Site) {
    let n = s.steps(24, 16, 0);
    let [a0, a1, b0, b1] = INNER;
    let around = [v2(a0 - 0.1, b0 - 0.1), v2(a1 + 0.1, b1 + 0.1)];
    let y = [CORNICE, ROOF - 0.05];
    ring_deck(&mut s.m, PLASTER, DOME, n, DOME_R, 0., around, y);
    let edge = 0.4;
    let rings = s.steps(6, 4, 0);
    s.m.set_finish(Finish::Glass);
    crate::parts::hollow_dome(
        &mut s.m,
        DOME,
        0.,
        TAU,
        DOME_R,
        DOME_R + edge,
        ROOF - 0.05,
        1.8,
        n,
        rings,
        [118, 142, 138],
        [119, 142, 138],
        [120, 142, 138],
        8,
    );
    s.m.set_finish(Finish::Matte);
    let rise = 1.8 - edge * 0.7;
    let at = |k: f32, j: f32, lift: f32| {
        let (t, a) = (PI / 2. * j, TAU * k / n as f32);
        let r = (DOME_R - 0.06 - lift) * t.cos();
        point(
            DOME + Vec2::from_angle(a) * r,
            ROOF - 0.05 + (rise - 0.05 - lift) * t.sin(),
        )
    };
    // Vines in green and purple on pale glass, in iron.
    let pale: Colour = [214, 222, 186];
    let grape: Colour = [122, 66, 132];
    let leaf: Colour = [92, 148, 82];
    let glow = Finish::Stained(crate::models::Side::Inside);
    for k in 0..n {
        for j in 0..rings {
            let (a, b) = (j as f32 / rings as f32, (j + 1) as f32 / rings as f32);
            let k = k as f32;
            let ring = [
                at(k, a, 0.),
                at(k + 1., a, 0.),
                at(k + 1., b, 0.),
                at(k, b, 0.),
            ];
            let inward = point(DOME, FLOOR) - ring[0];
            face(s.m.finished_part(glow, pale), &ring, inward);
            let (u, w) = (k + 0.5, (a + b) / 2.);
            let d = 0.32 * (b - a);
            let c = if (k as usize + j).is_multiple_of(3) {
                grape
            } else {
                leaf
            };
            if s.full() && j + 1 < rings {
                let spot = [
                    at(u - 0.3, w, 0.03),
                    at(u, w - d, 0.03),
                    at(u + 0.3, w, 0.03),
                    at(u, w + d, 0.03),
                ];
                face(s.m.finished_part(glow, c), &spot, inward);
            }
            if (k as usize).is_multiple_of(2) {
                wire(s.m.part(IRON), at(k, a, 0.02), at(k, b, 0.02), 0.03);
            }
            if j == 0 {
                wire(s.m.part(TRIM), at(k, a, 0.), at(k + 1., a, 0.), 0.11);
            } else if s.full() {
                wire(s.m.part(IRON), at(k, a, 0.02), at(k + 1., a, 0.02), 0.03);
            }
        }
    }
}

/// The windows: tall, three lights over three, and pointed ones in the alcove.
fn glass(s: &mut Site) {
    let y = [2.3, 5.4];
    let g = Glazing {
        lights: [3, 3],
        ..TWO
    };
    let iron = Glazing {
        pane: DAY,
        frame: TRIM,
        lights: [3, 3],
    };
    let xs = [21.3, 24.5, 27.7, 30.9];
    windows(s, north(s, OUTER[2]), &xs[..], 2.1, &[y], g);
    windows(s, south(s, OUTER[3]), &xs[..], 2.1, &[y], g);
    windows(s, south(s, INNER[2]), &xs, 2., &[y], iron);
    windows(s, north(s, INNER[3]), &xs, 2., &[y], iron);
    for z in [-0.9, 10.8] {
        window(s, east(s, OUTER[1]), z, 1.7, y, TWO);
        window(
            s,
            west(s, INNER[1]),
            z - (z - 4.95) * 0.06,
            1.3,
            y,
            TWO.within(),
        );
    }
    for k in 1..6 {
        let out = Wall::round(ALCOVE, ROUND[1], bearing(k), s.lod);
        window(s, slant_of(out), 0., 1.3, y, TWO);
        let side = inside(s, k).wall;
        let o = Opening::new(0., 1.05, 2.35, 5.5, Head::Pointed);
        side.pane(s.m.part(DAY), o, 0.05);
        side.frame(s.m.part(TRIM), o, 0.1, 0.12);
        if s.full() {
            let part = s.m.part(IRON);
            for u in [-0.2, 0.2] {
                side.rib(part, [u - 0.02, u + 0.02], [2.35, 4.9], 0.08);
            }
            for j in 0..7 {
                let y = 2.35 + 0.42 * j as f32;
                side.rib(part, [-0.52, 0.52], [y, y + 0.03], 0.075);
            }
        }
    }
}

/// White marble with rings of darker stone under the dome and in the alcove.
fn floor(s: &mut Site) {
    let [a0, a1, b0, b1] = INNER;
    let y = FLOOR + 0.02;
    deco_box(
        &mut s.m,
        WHITE_MARBLE,
        v(a0, FLOOR - 0.02, b0),
        v(a1 + 0.6, y, b1),
    );
    let half: Vec<Vec3> = (0..=14)
        .map(|k| {
            point(
                ALCOVE + Vec2::from_angle(PI * (k as f32 / 14. - 0.5)) * ROUND[0],
                y,
            )
        })
        .collect();
    face(s.m.part(WHITE_MARBLE), &half, Vec3::Y);
    let n = s.steps(28, 14, 0);
    for (c, r, width, y) in [
        (DOME, 4., 0.3, y + 0.012),
        (DOME, 2.6, 0.2, y + 0.012),
        (DOME, 1.2, 0.5, y + 0.012),
        (ALCOVE, 2.7, 0.24, y + 0.012),
        (ALCOVE, 2.1, 0.14, y + 0.012),
    ] {
        for k in 0..n {
            let p = |k: usize, r: f32| point(c + radial(k, n) * r, y);
            let ring = [p(k, r), p(k + 1, r), p(k + 1, r + width), p(k, r + width)];
            face(s.m.part(DARK_MARBLE), &ring, Vec3::Y);
        }
    }
}

/// The fountain among its ferns, and palms in pots.
fn garden(s: &mut Site) {
    let c: [f32; 2] = ALCOVE.into();
    let y = FLOOR;
    s.turn(
        DARK_MARBLE,
        c,
        &[(1.3, y), (1.35, y + 0.45), (1.1, y + 0.45), (1.1, y + 0.3)],
    );
    let bronze = [
        (0.2, y + 0.3),
        (0.1, y + 0.7),
        (0.1, y + 1.),
        (0.62, y + 1.2),
        (0.66, y + 1.28),
        (0.08, y + 1.26),
        (0.07, y + 1.6),
        (0.26, y + 1.72),
        (0.05, y + 1.74),
        (0., y + 1.95),
    ];
    let n = s.steps(12, 6, 0);
    castles::round(&mut s.m, DARK_MARBLE, ALCOVE, &bronze, n);
    let pool: Vec<Vec3> = (0..12)
        .map(|k| point(ALCOVE + radial(k, 12) * 0.6, y + 1.29))
        .collect();
    face(s.m.part(WATER), &pool, Vec3::Y);
    for k in 0..10 {
        fronds(s, point(ALCOVE + radial(k, 10) * 0.85, y + 0.42), 0.55, 5);
    }
    for [x, z] in [
        [21., -0.6],
        [21., 10.5],
        [31.3, -0.8],
        [31.3, 10.7],
        [26.1, -1.1],
        [26.1, 11.],
    ] {
        let pot = [(0.26, y), (0.4, y + 0.6), (0.34, y + 0.6)];
        let n = s.steps(8, 6, 0);
        s.post([166, 96, 66], v2(x, z), &pot, n);
        let top = v(x, y + 1.9, z);
        s.rod([116, 92, 62], v(x, y + 0.5, z), top, 0.07);
        fronds(s, top, 1.15, s.steps(9, 5, 0));
    }
}

/// `n` arching leaves from one crown, `long` each.
fn fronds(s: &mut Site, at: Vec3, long: f32, n: usize) {
    let part = s.m.part(FERN);
    for k in 0..n {
        let way = point(radial(k, n), 0.);
        let side = way.cross(Vec3::Y) * 0.14 * long;
        let mid = at + way * 0.5 * long + Vec3::Y * 0.38 * long;
        let tip = at + way * long + Vec3::Y * 0.02 * long;
        for out in [Vec3::Y, -Vec3::Y] {
            face(part, &[at, mid - side, mid + side], out);
            face(part, &[mid - side, tip, mid + side], out);
        }
    }
}

fn lamps(s: &mut Site) {
    let [a0, a1, b0, b1] = INNER;
    let g = 0.12;
    let room = [
        v(a0 - 0.75, FLOOR - g, b0 - g),
        v(a1 + g, ROOF + 1.7, b1 + g),
    ];
    for (x, z) in [(23., 1.8), (23., 8.1), (29.2, 1.8), (29.2, 8.1)] {
        daylight(s, 0.42, v(x, 4.4, z), 6., room);
    }
    let round = [
        v(a1 - 0.2, FLOOR - g, ALCOVE.y - ROUND[0] - 0.2),
        v(
            ALCOVE.x + ROUND[0] + 0.2,
            CORNICE + 0.1,
            ALCOVE.y + ROUND[0] + 0.2,
        ),
    ];
    daylight(s, 0.7, v(ALCOVE.x + 0.4, 4.6, ALCOVE.y), 4.5, round);
}
