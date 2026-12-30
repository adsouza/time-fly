//! St. Paul's Chapel on Broadway, Manhattan's oldest church: a Georgian hall of schist with
//! brown stone corners, finished in 1766, with its portico toward the street and its spire,
//! added thirty years later, over the churchyard at the other end.
//!
//! `+x` runs to Broadway and `+z` south. The plan is OpenStreetMap's and the elevations follow
//! the survey photographs of the Historic American Buildings Survey and the National Register,
//! scaled to the spire's recorded 220 feet. A guess: before the spire the west end is a plain
//! gable.
use super::*;

const SCHIST: Colour = [132, 122, 108];
const BROWNSTONE: Colour = [142, 106, 90];
/// The columns' sandstone.
const SANDSTONE: Colour = [184, 158, 138];
/// The plaster of the pediment.
const PLASTER: Colour = [222, 222, 214];
/// The spire's painted wood over its tower.
const SPIRE: Colour = [130, 124, 116];
const ROOF: Colour = [118, 120, 112];
/// The window sashes and the frames round them.
const SASH: Colour = [206, 194, 172];
const PANES: Colour = [58, 66, 70];
const CLOCK: Colour = [226, 220, 202];
const FIGURE: Colour = [206, 188, 158];

const HALL: Hall = Hall {
    along: Along::X,
    run: [-17.5, 17.5],
    across: [-11.5, 11.5],
    foot: 0.,
    eaves: 13.2,
    ridge: 18.6,
    eave: 0.,
};
/// The portico's front and half its width.
const FRONT: f32 = 22.4;
const WING: f32 = 10.35;
/// The tower's middle along the church.
const TOWER: f32 = -16.05;

pub(super) fn draw(s: &mut Site) -> Option<()> {
    let spire = match s.phase? {
        "chapel" => false,
        "spire" => true,
        _ => return None,
    };
    HALL.draw(s, SCHIST, ROOF, 0.);
    for out in [Vec2::Y, Vec2::NEG_Y] {
        flank(s, out);
    }
    quoins(s);
    portico(s);
    west_end(s, spire);
    if spire {
        steeple(s);
    }
    Some(())
}

/// A window with a round head in a stone frame with a keystone, its sashes white.
fn sash(s: &mut Site, wall: &Wall, u: f32, [wide, lo, hi]: [f32; 3]) {
    if !s.near() {
        let whole = Opening::new(u, wide, lo, hi, Head::Round);
        wall.pane(s.m.part(PANES), whole, 0.05);
        return;
    }
    let o = Opening::new(u, wide, lo, hi, Head::Round);
    wall.pane(s.m.part(PANES), o, 0.05);
    hood(s, SASH, wall, [u, lo], [wide, hi - lo], Head::Round);
    let part = s.m.part(SASH);
    wall.rib(part, [u - 0.14, u + 0.14], [hi - 0.05, hi + 0.45], 0.3);
    if s.full() {
        let part = s.m.part(SASH);
        for i in 1..4 {
            let x = u + wide * (i as f32 / 4. - 0.5);
            wall.rib(part, [x - 0.025, x + 0.025], [lo, hi - 0.25 * wide], 0.1);
        }
        let n = ((hi - lo) / 0.55) as usize;
        for i in 1..n {
            let y = lo + (hi - lo) * i as f32 / n as f32;
            wall.rib(
                part,
                [u - 0.5 * wide, u + 0.5 * wide],
                [y - 0.025, y + 0.025],
                0.1,
            );
        }
    }
}

/// A long side: two rows of seven windows, a string course between them, and a balustrade over
/// the cornice.
fn flank(s: &mut Site, out: Vec2) {
    let wall = HALL.wall(out, s.lod);
    for u in facade::bays(30.6, 7) {
        sash(s, &wall, u, [1.7, 2.1, 5.0]);
        sash(s, &wall, u, [1.7, 6.8, 11.0]);
    }
    let [a, b] = [-17.5, 17.5];
    let part = s.m.part(BROWNSTONE);
    wall.rib(part, [a, b], [12.2, 13.], 0.4);
    wall.rib(part, [a, b], [13., 13.5], 0.85);
    if !s.near() {
        return;
    }
    let part = s.m.part(BROWNSTONE);
    wall.rib(part, [a, b], [5.8, 6.1], 0.12);
    wall.rib(part, [a, b], [0., 0.7], 0.15);
    // The balustrade, and the posts that part it.
    wall.bar(part, [a, b], [13.5, 13.75], [0., 0.35]);
    wall.bar(part, [a, b], [14.55, 14.8], [0., 0.4]);
    for i in 0..=5 {
        let u = a + 0.35 + (b - a - 0.7) * i as f32 / 5.;
        wall.bar(part, [u - 0.35, u + 0.35], [13.5, 14.9], [-0.05, 0.45]);
    }
    let n = s.steps(90, 30, 0);
    let thick = if s.full() { 0.09 } else { 0.16 };
    let part = s.m.part(BROWNSTONE);
    for u in facade::bays(b - a, n) {
        wall.bar(part, [u - thick, u + thick], [13.7, 14.6], [0.08, 0.28]);
    }
    if s.full() {
        let part = s.m.part(BROWNSTONE);
        for u in facade::bays(b - a, 60) {
            wall.rib(part, [u - 0.1, u + 0.1], [12.8, 13.02], 0.75);
        }
    }
}

/// The corners' blocks of brown stone, long and short by turns.
fn quoins(s: &mut Site) {
    if !s.near() {
        return;
    }
    let part = s.m.part(BROWNSTONE);
    let n = 14;
    for x in [-1.0_f32, 1.] {
        for z in [-1.0_f32, 1.] {
            for i in 0..n {
                let [a, b] = if i % 2 == 0 { [1.2, 0.7] } else { [0.7, 1.2] };
                let y = 0.7 + 11.5 * i as f32 / n as f32;
                let corner = Vec3::new(x * 17.56, y, z * 11.56);
                let inner = Vec3::new(x * (17.56 - a), y + 11.5 / n as f32 - 0.09, z * (11.56 - b));
                crate::parts::block(part, corner.min(inner), corner.max(inner));
            }
        }
    }
}

/// The portico on Broadway: four giant Ionic columns under a pediment with St. Paul in its
/// niche.
fn portico(s: &mut Site) {
    let deep = [17.5, FRONT];
    let rect = [0.5 * (deep[0] + deep[1]), 0., deep[1] - deep[0], 2. * WING];
    s.block(
        BROWNSTONE,
        [rect[0] + 0.3, 0., rect[2] + 0.6, rect[3] + 0.6],
        0.,
        0.6,
    );
    let entablature = |s: &mut Site, grow: f32, y: [f32; 2]| {
        s.block(
            BROWNSTONE,
            [
                rect[0] + 0.5 * grow,
                0.,
                rect[2] + grow,
                rect[3] + 2. * grow,
            ],
            y[0],
            y[1],
        );
    };
    entablature(s, 0., [11.2, 12.9]);
    entablature(s, 0.6, [12.9, 13.4]);
    let rise = 5.2;
    let gable = |half: f32, y: f32| {
        [
            Vec2::new(-half, 13.4),
            Vec2::new(half, 13.4),
            Vec2::new(0., y),
        ]
    };
    // The pediment stands on the front, and the roof runs back from it to the church's.
    extrude(
        s,
        PLASTER,
        Along::X,
        [FRONT - 0.7, FRONT],
        &gable(WING, 13.4 + rise),
    );
    extrude(
        s,
        ROOF,
        Along::X,
        [16.6, FRONT - 0.7],
        &gable(WING, 13.4 + rise),
    );
    let wall = Wall::new([FRONT, 0.], [1., 0.], s.lod);
    raking(
        s,
        BROWNSTONE,
        &wall,
        [WING + 0.6, 13.4, rise],
        [0., 0.5],
        [-1., 0.6],
    );
    // The columns stand wider apart in the middle, before the great window.
    for z in [-9.6, -4.75, 4.75, 9.6] {
        column(s, [FRONT - 0.8, z]);
    }
    let back = HALL.wall(Vec2::X, s.lod);
    let part = s.m.part(BROWNSTONE);
    for u in [-9.6, 9.6] {
        back.rib(part, [u - 0.5, u + 0.5], [0.5, 11.2], 0.3);
    }
    // The Palladian window, and a door under a pediment at each side with a window over it.
    sash(s, &back, 0., [2.6, 2.6, 9.4]);
    for side in [-1.0_f32, 1.] {
        let u = side * 2.65;
        back.pane(
            s.m.part(PANES),
            Opening::new(u, 1.2, 2.6, 7.4, Head::Flat),
            0.05,
        );
        if s.near() {
            let part = s.m.part(BROWNSTONE);
            for v in [1.75, 3.55] {
                let u = side * v;
                back.rib(part, [u - 0.28, u + 0.28], [1.6, 7.5], 0.35);
            }
            back.rib(part, [u - 1.4, u + 1.4], [7.5, 8.3], 0.55);
            back.rib(part, [u - 1.4, u + 1.4], [1.9, 2.5], 0.45);
        }
        let u = side * 7.1;
        let door = Opening::new(u, 1.8, 0.5, 3.6, Head::Flat);
        back.pane(s.m.part(DARK), door, 0.05);
        if s.near() {
            back.frame(s.m.part(BROWNSTONE), door, 0.4, 0.3);
            back.gable(s.m.part(BROWNSTONE), [u, 3.2], [4.1, 0.9], 0.5);
        }
        sash(s, &back, u, [1.7, 6.8, 10.6]);
    }
    if s.near() {
        let part = s.m.part(FIGURE);
        let niche = Opening::new(0., 1.4, 14.2, 16.9, Head::Round);
        wall.frame(part, niche, 0.25, 0.3);
        for u in [-3.4, 3.4] {
            wall.rib(part, [u - 0.5, u + 0.5], [14.3, 15.9], 0.2);
        }
        s.figure(FIGURE, Vec2::new(FRONT + 0.12, 0.), 14.2, 2.2);
    }
    // The urn on the pediment's point.
    s.block(BROWNSTONE, [FRONT - 0.6, 0., 1.0, 1.0], 18.4, 20.);
    s.post(
        BROWNSTONE,
        Vec2::new(FRONT - 0.6, 0.),
        &[
            (0.2, 20.),
            (0.4, 20.5),
            (0.12, 21.),
            (0.25, 21.3),
            (0., 21.6),
        ],
        s.steps(8, 6, 4),
    );
}

/// One Ionic column, its shaft fluted close by.
fn column(s: &mut Site, [x, z]: [f32; 2]) {
    let n = s.steps(16, 8, 6);
    let shaft = [(0.6, 1.0), (0.58, 4.5), (0.49, 10.5)];
    turned(s, SANDSTONE, [x, z], n, &shaft);
    s.block(SANDSTONE, [x, z, 1.5, 1.5], 0.5, 1.0);
    s.block(SANDSTONE, [x, z, 1.1, 1.5], 10.5, 11.2);
    if s.full() {
        let part = s.m.part(SANDSTONE);
        for side in [-1., 1.] {
            for face_x in [-0.56, 0.56] {
                let c = Vec3::new(x + face_x, 10.62, z + side * 0.66);
                let r = Vec3::new(0.07, 0.3, 0.3);
                crate::parts::block(part, c - r, c + r);
            }
        }
    }
}

/// The gable over the churchyard, with a door, windows and two small round lights.
fn west_end(s: &mut Site, spire: bool) {
    let wall = HALL.wall(Vec2::NEG_X, s.lod);
    let part = s.m.part(BROWNSTONE);
    wall.rib(part, [-11.5, 11.5], [12.2, 13.], 0.4);
    wall.rib(part, [-11.5, 11.5], [13., 13.5], 0.8);
    for u in [-7.4, 7.4] {
        sash(s, &wall, u, [1.7, 2.1, 5.0]);
        sash(s, &wall, u, [1.7, 6.8, 11.0]);
    }
    if !s.near() {
        return;
    }
    let part = s.m.part(BROWNSTONE);
    wall.rib(part, [-11.5, 11.5], [5.8, 6.1], 0.12);
    if spire {
        for u in [-5.6, 5.6] {
            roundel(s, &wall, [u, 14.6], 0.75);
        }
    } else {
        sash(s, &wall, 0., [1.7, 6.8, 11.0]);
        let door = Opening::new(0., 2., 0., 3.8, Head::Flat);
        wall.pane(s.m.part(DARK), door, 0.05);
        wall.frame(s.m.part(BROWNSTONE), door, 0.4, 0.25);
        roundel(s, &wall, [0., 15.5], 0.9);
    }
}

/// A round light in a stone ring.
fn roundel(s: &mut Site, wall: &Wall, [u, y]: [f32; 2], r: f32) {
    let line = |r: f32, off: f32| -> Vec<Vec3> {
        (0..12)
            .map(|k| {
                let v = radial(k, 12) * r;
                wall.point(u + v.x, y + v.y, off)
            })
            .collect()
    };
    let ahead = point(wall.out, 0.);
    face(s.m.part(BROWNSTONE), &line(1.4 * r, 0.12), ahead);
    face(s.m.part(PANES), &line(r, 0.16), ahead);
}

/// The tower and its spire: a square belfry under four pediments with a clock in each, two
/// eight-sided storeys and a slim point.
fn steeple(s: &mut Site) {
    let square = |half: f32| [TOWER, 0., 2. * half, 2. * half];
    s.with_finish(Finish::Stone, |s| s.block(SCHIST, square(3.6), 0., 22.));
    s.block(BROWNSTONE, square(3.55), 22., 24.2);
    s.block(BROWNSTONE, square(3.1), 24.2, 31.);
    s.course(BROWNSTONE, square(3.6), [21.7, 22.2], 0.3);
    s.course(BROWNSTONE, square(3.3), [30.3, 31.], 0.55);
    let sides = Wall::sides(square(3.6), s.lod);
    let west = sides[3].0;
    for (i, (wall, _)) in sides.into_iter().enumerate() {
        if s.near() {
            let part = s.m.part(BROWNSTONE);
            for k in 0..22 {
                let y = 0.5 + 0.96 * k as f32;
                let wide = if k % 2 == 0 { 1.1 } else { 0.65 };
                for side in [-1.0_f32, 1.] {
                    let ends = [side * 3.66, side * (3.66 - wide)];
                    let run = [ends[0].min(ends[1]), ends[0].max(ends[1])];
                    wall.rib(part, run, [y, y + 0.87], 0.07);
                }
            }
            if i != 2 {
                roundel(s, &wall, [0., 19.4], 0.85);
            }
        }
        belfry_side(
            s,
            Wall {
                at: wall.at - wall.out * 0.5,
                ..wall
            },
        );
    }
    // The way in from the churchyard, under a porch.
    sash(s, &west, 0., [1.8, 8., 11.6]);
    west.rib(s.m.part(BROWNSTONE), [-3.9, 3.9], [13., 13.5], 0.6);
    west.gable(s.m.part(BROWNSTONE), [0., 8.2], [13.5, 2.2], 0.6);
    s.block(BROWNSTONE, [-21.7, 0., 4., 7.2], 4.8, 5.4);
    extrude(
        s,
        ROOF,
        Along::X,
        [-23.7, -19.6],
        &[
            Vec2::new(-3.7, 5.4),
            Vec2::new(3.7, 5.4),
            Vec2::new(0., 6.9),
        ],
    );
    for z in [-3.1, 3.1] {
        turned(s, BROWNSTONE, [-23.2, z], 8, &[(0.32, 0.), (0.27, 4.8)]);
    }
    west.pane(
        s.m.part(DARK),
        Opening::new(0., 2.2, 0., 4., Head::Flat),
        0.06,
    );
    lantern(s, 3.05, [32., 41.]);
    lantern(s, 2.4, [41., 49.3]);
    let c = [TOWER, 0.];
    turned(
        s,
        SPIRE,
        c,
        8,
        &[(1.75, 49.3), (1.7, 51.6), (1.95, 51.6), (1.95, 52.)],
    );
    turned(s, SPIRE, c, 8, &[(1.45, 52.), (1.0, 53.3), (0.14, 64.4)]);
    turned(
        s,
        GOLD,
        c,
        8,
        &[(0.12, 64.2), (0.5, 64.8), (0.12, 65.4), (0.05, 67.)],
    );
    if s.near() {
        s.block(GOLD, [TOWER, 0., 1.2, 0.06], 66., 66.4);
    }
}

/// One side of the belfry: a louvred arch between coupled columns, and a clock over it.
fn belfry_side(s: &mut Site, wall: Wall) {
    let arch = Opening::new(0., 1.7, 25.6, 29.4, Head::Round);
    wall.pane(s.m.part(DARK), arch, 0.05);
    let part = s.m.part(BROWNSTONE);
    wall.gable(part, [0., 6.6], [31., 1.9], 0.5);
    if s.near() {
        let part = s.m.part(BROWNSTONE);
        wall.frame(part, arch, 0.3, 0.2);
        for u in [-2.75, -1.75, 1.75, 2.75] {
            wall.rib(part, [u - 0.24, u + 0.24], [24.2, 30.3], 0.4);
        }
    }
    let dial = |r: f32, off: f32| -> Vec<Vec3> {
        (0..12)
            .map(|k| {
                let v = radial(k, 12) * r;
                wall.point(v.x, 33.9 + v.y, off)
            })
            .collect()
    };
    let ahead = point(wall.out, 0.);
    wall.rib(s.m.part(BROWNSTONE), [-1.35, 1.35], [32.2, 35.3], 0.3);
    face(s.m.part(CLOCK), &dial(1.05, 0.34), ahead);
    if s.near() {
        let hands = s.m.part(DARK);
        wall.rib(hands, [-0.05, 0.05], [33.9, 34.75], 0.4);
        wall.rib(hands, [0., 0.6], [33.85, 33.95], 0.4);
    }
}

/// An eight-sided storey with an arch in each side, a column at each corner and urns round its
/// foot.
fn lantern(s: &mut Site, half: f32, [lo, hi]: [f32; 2]) {
    let c = Vec2::new(TOWER, 0.);
    let foot = lo + 0.2 * (hi - lo);
    let head = hi - 0.9;
    let core = 0.84 * half;
    turned(
        s,
        SPIRE,
        c.into(),
        8,
        &[
            (half, lo),
            (half, foot),
            (core, foot),
            (core, head),
            (half, head),
            (1.08 * half, hi - 0.4),
            (1.08 * half, hi),
        ],
    );
    let corner = half / (PI / 8.).cos();
    for k in 0..8 {
        let wall = Wall::round(c, core, TAU * k as f32 / 8., s.lod);
        let wide = 0.62 * half;
        let arch = Opening::new(0., 0.75 * wide, foot + 0.3, head - 0.5, Head::Round);
        wall.pane(s.m.part(DARK), arch, 0.04);
        if s.near() {
            let way = Vec2::from_angle(TAU * (k as f32 + 0.5) / 8.);
            let r = 0.09 * half;
            let (at, lod) = (c + way * (corner - 1.6 * r), s.lod);
            facade::column(s.m.part(SPIRE), at, r, [foot, head], lod);
            let urn = c + way * (corner - 0.2);
            s.post(
                SPIRE,
                urn,
                &[
                    (0.12, hi),
                    (0.26, hi + 0.5),
                    (0.08, hi + 0.8),
                    (0., hi + 1.1),
                ],
                4,
            );
        }
    }
}
