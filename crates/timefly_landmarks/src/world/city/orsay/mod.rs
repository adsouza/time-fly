//! The Gare d'Orsay (Victor Laloux, 1900), since 1986 the Musée d'Orsay. Seven arches on the quay
//! open into a vestibule along the river; past it one coffered vault of plaster and glass, 138 m
//! long, covers a hall whose floor lies under the street, as the tracks did. The hotel wraps the
//! hall's west end and its south side, and the way in from the square goes through it, under the
//! great gilded clock. [`hall`] has the vault and the clock, [`life`] what stands in the hall:
//! platforms and trains, then Gae Aulenti's stone galleries and the sculptures.
//!
//! In the model's frame `+z` looks out over the Seine and `+x` runs down the river to the square;
//! `y` is up from the pit that the ground is cut to.

use super::*;
use crate::carved::Arches;
use crate::doors::BRONZE;
use crate::interiors::{
    FLOOR_Y, Shell, arch_section, column, deco_box, floor, solid_box, vault, wall,
};
use crate::ornament::Panel;
use crate::parts::slab;

mod hall;
mod life;

const LIMESTONE: Colour = [222, 212, 188];
const CARVED: Colour = [210, 202, 182];
const SHADE: Colour = [176, 164, 138];
const PLASTER: Colour = [186, 176, 152];
const PAVING: Colour = [172, 166, 152];
const SLATE: Colour = [88, 96, 106];
const ZINC: Colour = [142, 150, 156];
const IRON: Colour = [72, 86, 80];
const WINDOW: Colour = [58, 66, 74];
/// The panes: of the roof and the canopies from without, and of the hall from within.
const ROOF_GLASS: Colour = [104, 132, 142];
const PANE: Colour = [206, 222, 226];

/// The street's level over the hall's floor.
const STREET: f32 = 5.0;
/// The paving round the building: its half length, and its edges on the rue de Lille and at the
/// river, across the quay. The site's own middle lies that much nearer the river than the
/// building's.
const PLOT_X: f32 = 95.8;
const PLOT_Z: [f32; 2] = [-40.9, 70.9];
const QUAY: f32 = 15.0;
/// The cornice.
const TOP: f32 = 25.0;
/// The hall: its ends, its axis across `z` and its half width.
const HALL_X: [f32; 2] = [-88.0, 50.0];
const AXIS: f32 = -3.0;
const HALF: f32 = 20.0;
const SIDES: [f32; 2] = [AXIS - HALF, AXIS + HALF];
/// The walls down its two sides, across `z`.
const SOUTH_WALL: [f32; 2] = [-24.5, SIDES[0]];
const NORTH_WALL: [f32; 2] = [SIDES[1], 18.5];
/// The vestibule between its two end pavilions, across `z`, and the wall on the quay.
const VESTIBULE_X: [f32; 2] = [-69.7, 27.6];
const FRONT: [f32; 2] = [36.0, 38.0];
/// The seven bays of the river front, and half the arch in each; where the arches spring on the
/// front and into the hall.
const BAYS: usize = 7;
const BAY: f32 = 14.5;
const FIRST: f32 = -64.6;
const ARCH: f32 = 5.1;
const FRONT_SPRING: f32 = STREET + 7.0;
const HALL_SPRING: f32 = STREET + 6.0;
/// Half a doorway and its head, on the quay and from the square.
const DOOR: [f32; 2] = [2.0, STREET + 4.8];
/// The hotel at the west end, the way through it across `z` and up to its ceiling, and the
/// middles of its three doors.
const HOTEL_X: [f32; 2] = [52.0, 79.0];
const PASSAGE: [f32; 2] = [-14.6, -2.6];
const PASSAGE_TOP: f32 = STREET + 6.0;
const WEST_DOORS: [f32; 3] = [-12.6, -8.6, -4.6];
/// The hall's roof from the eaves to the ridge, as `[out from the axis, up]`.
const ROOF: [[f32; 2]; 4] = [[22.4, TOP], [17.5, 32.5], [10., 35.2], [0., 36.6]];
/// The end pavilions' cornice and the tips of their roofs.
const PAVILION_TOP: f32 = 29.5;
const CREST: f32 = 40.0;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// The middle of the river front's bay `k`.
fn bay(k: usize) -> f32 {
    FIRST + BAY * k as f32
}

pub(super) fn orsay(site: &mut Site) {
    let mut own = Site {
        m: Model::default(),
        lod: site.lod,
        phase: site.phase,
        founded: false,
    };
    building(&mut own);
    site.m.extend_placed(own.m, v2(0., -QUAY), 0.);
}

fn building(s: &mut Site) {
    let museum = s.phase == Some("museum");
    ground(s);
    if s.near() {
        vestibule(s);
        hotel(s);
        hall::room(s);
        life::furnish(s, museum);
        lamps(&mut s.m);
    } else {
        let [x0, x1] = HALL_X;
        let [a, b] = [x0 - 6., HOTEL_X[1]];
        let long = [0.5 * (a + b), b - a];
        s.block(LIMESTONE, [long[0], -0.3, long[1], 75.4], -1., TOP);
        solid_box(&mut s.m, LIMESTONE, v(x0, TOP, -20.), v(x1, 30., 14.));
    }
    roofs(s);
    pavilions(s);
    river_front(s, museum);
    canopy(&mut s.m);
}

/// The paving at the street's level, round the pit that is the hall's floor.
fn ground(s: &mut Site) {
    let (x, [south, river]) = (PLOT_X, PLOT_Z);
    let [x0, x1] = HALL_X;
    let [z0, z1] = SIDES;
    if s.near() {
        for [a, b, c, d] in [
            [-x, x, z1, river],
            [-x, x, south, z0],
            [-x, x0, z0, z1],
            [x1, x, z0, z1],
        ] {
            solid_box(&mut s.m, PAVING, v(a, -1., c), v(b, STREET, d));
        }
        floor(&mut s.m, PAVING, v2(x0, z0), v2(x1, z1));
        // Plane trees along the quay, between the bays and so clear of the doors.
        let first = FIRST - 1.5 * BAY;
        grove(s, 12, |t| [first + 12. * BAY * t, 61.], STREET, 11.);
    } else {
        solid_box(&mut s.m, PAVING, v(-x, -1., south), v(x, STREET, river));
    }
}

/// The walls and vaults of the vestibule, the wing on the rue de Lille and the east end.
fn vestibule(s: &mut Site) {
    let segs = s.steps(12, 8, 6);
    let arches = Arches {
        wall: PLASTER,
        under: CARVED,
        point: 0.,
        segs,
    };
    let [x0, x1] = VESTIBULE_X;
    let doors: Vec<[f32; 3]> = (0..BAYS)
        .map(|k| [bay(k) - DOOR[0], bay(k) + DOOR[0], DOOR[1]])
        .collect();
    let m = &mut s.m;
    wall(
        m,
        LIMESTONE,
        true,
        VESTIBULE_X,
        FRONT,
        [STREET, TOP],
        &doors,
    );
    m.hang_doors(BRONZE, true, &doors, [FRONT[1] - 0.8, -1.], STREET);
    let ways: Vec<[f32; 3]> = (0..BAYS)
        .map(|k| [bay(k) - ARCH, bay(k) + ARCH, HALL_SPRING])
        .collect();
    let length = [HALL_X[0], HOTEL_X[0]];
    arches.wall(m, true, length, NORTH_WALL, [STREET, TOP], &ways);
    // The same arches down the south side are blind: the hotel's wing stands behind them.
    arches.wall(m, true, length, SOUTH_WALL, [STREET, TOP], &ways);
    let wing = [v(-94., STREET, -38.), v(HOTEL_X[0], TOP, SOUTH_WALL[0])];
    solid_box(m, LIMESTONE, wing[0], wing[1]);
    let east = [v(-94., STREET, SOUTH_WALL[0]), v(HALL_X[0], TOP, 18.5)];
    solid_box(m, LIMESTONE, east[0], east[1]);
    // The two pavilions' feet, solid.
    for [a, b] in [[-94., x0], [x1, HOTEL_X[0]]] {
        solid_box(m, LIMESTONE, v(a, STREET, 18.5), v(b, TOP, FRONT[1]));
    }
    let shell = Shell {
        outer: SHADE,
        inner: PLASTER,
        edge: SHADE,
    };
    let depth = [NORTH_WALL[1], FRONT[0]];
    for k in 0..BAYS {
        let c = bay(k);
        vault(m, shell, false, depth, c, ARCH, 0.4, FRONT_SPRING, 0., segs);
        let crown = FRONT_SPRING + ARCH;
        solid_box(
            m,
            SHADE,
            v(c - ARCH, crown + 0.4, depth[0]),
            v(c + ARCH, TOP, depth[1]),
        );
    }
    // Between the vaults, a flat soffit on pairs of columns.
    for k in 0..=BAYS {
        let c = bay(k) - 0.5 * BAY;
        let [a, b] = [
            (c - 0.5 * BAY + ARCH).max(x0),
            (c + 0.5 * BAY - ARCH).min(x1),
        ];
        if b - a > 0.05 {
            solid_box(
                m,
                PLASTER,
                v(a, FRONT_SPRING, depth[0]),
                v(b, TOP, depth[1]),
            );
        }
        if k > 0 && k < BAYS {
            for x in [c - 1.3, c + 1.3] {
                for z in [22.5, 32.] {
                    column(m, CARVED, v2(x, z), 0.5, [STREET, FRONT_SPRING], segs);
                }
            }
        }
    }
}

/// The hotel across the west end, with the way in from the square through its ground floor.
fn hotel(s: &mut Site) {
    let [x0, x1] = HOTEL_X;
    let screen = x1 - 1.6;
    let m = &mut s.m;
    let way = [[PASSAGE[0], PASSAGE[1], PASSAGE_TOP]];
    let long = [-38., 37.1];
    wall(m, LIMESTONE, false, long, [x0, screen], [STREET, TOP], &way);
    let doors = WEST_DOORS.map(|z| [z - 1.5, z + 1.5, DOOR[1]]);
    wall(
        m,
        LIMESTONE,
        false,
        long,
        [screen, x1],
        [STREET, TOP],
        &doors,
    );
    m.hang_doors(BRONZE, false, &doors, [x1 - 0.7, -1.], STREET);
    // The hall's own end wall, up to the clock's window.
    let across = [HALL_X[1], x0];
    let sides = [SOUTH_WALL[0], NORTH_WALL[1]];
    wall(m, PLASTER, false, sides, across, [STREET, TOP], &way);
}

/// The lamps of the hall, the vestibule and the passage, and in every doorway.
fn lamps(m: &mut Model) {
    let room = [
        v(HALL_X[0], 0., SOUTH_WALL[0] - 0.1),
        v(HALL_X[1], hall::CROWN, SIDES[1]),
    ];
    for i in 0..6 {
        m.light(v(-76. + 22.4 * i as f32, 17., AXIS), 19., room);
    }
    let [x0, x1] = VESTIBULE_X;
    let room = [
        v(x0, STREET, SIDES[1]),
        v(x1, FRONT_SPRING + ARCH, FRONT[0]),
    ];
    for i in 0..4 {
        m.light(v(bay(2 * i), FRONT_SPRING, 27.), 11., room);
    }
    let room = [
        v(HALL_X[1], STREET, PASSAGE[0]),
        v(HOTEL_X[1] - 1.6, PASSAGE_TOP, PASSAGE[1]),
    ];
    m.light(
        v(65., PASSAGE_TOP - 1.5, 0.5 * (PASSAGE[0] + PASSAGE[1])),
        12.,
        room,
    );
    for door in m.doors.clone() {
        m.light_doorway(&door);
    }
}

/// The boxes of a shell that runs along `x`, between its `inner` and `outer` outlines `(z, y)`.
fn guard_along(m: &mut Model, [x0, x1]: [f32; 2], inner: &[Vec2], outer: &[Vec2]) {
    const RUNS: usize = 4;
    const CUTS: usize = 4;
    for (p, q) in inner.windows(2).zip(outer.windows(2)) {
        for j in 0..CUTS {
            let t = [j, j + 1].map(|j| j as f32 / CUTS as f32);
            let ends = t.map(|t| [p[0].lerp(p[1], t), q[0].lerp(q[1], t)]);
            let all = [ends[0][0], ends[0][1], ends[1][0], ends[1][1]];
            let lo = all.into_iter().reduce(Vec2::min).expect("corners");
            let hi = all.into_iter().reduce(Vec2::max).expect("corners");
            for i in 0..RUNS {
                let [a, b] = [i, i + 1].map(|i| x0 + (x1 - x0) * i as f32 / RUNS as f32);
                let (lo, hi) = (v(a, lo.y, lo.x), v(b, hi.y, hi.x));
                m.collide(0.5 * (lo + hi), (hi - lo).max(Vec3::splat(0.3)));
            }
        }
    }
}

/// The hall's roof of slate and glass with its gables, and the mansards about it.
fn roofs(s: &mut Site) {
    let side = |out: f32, lift: f32| {
        let near = ROOF.map(|[z, y]| v2(AXIS + out * z, y + lift));
        near.to_vec()
    };
    let ends = [HALL_X[0] - 2., HOTEL_X[0]];
    for out in [-1., 1.] {
        let outer = side(out, 0.);
        for (i, p) in outer.windows(2).enumerate() {
            let quad = [
                v(ends[0], p[0].y, p[0].x),
                v(ends[1], p[0].y, p[0].x),
                v(ends[1], p[1].y, p[1].x),
                v(ends[0], p[1].y, p[1].x),
            ];
            let up = v(0., 1., 0.3 * out);
            if i == 0 {
                face(s.m.part(SLATE), &quad, up);
            } else {
                face(s.m.glass_part(ROOF_GLASS), &quad, up);
            }
        }
        guard_along(&mut s.m, ends, &side(out, -0.5), &outer);
        if s.full() {
            // The iron bars over the glass.
            for i in 0..=28 {
                let x = ends[0] + (ends[1] - ends[0]) * i as f32 / 28.;
                for p in outer[1..].windows(2) {
                    s.rod(ZINC, v(x, p[0].y, p[0].x), v(x, p[1].y, p[1].x), 0.14);
                }
            }
        }
    }
    let mut gable = side(-1., 0.);
    gable.extend(side(1., 0.).into_iter().rev().skip(1));
    for [a, b] in [[ends[0], HALL_X[0]], [HALL_X[1], ends[1]]] {
        slab(s.m.part(LIMESTONE), a, b, &gable);
        for p in ROOF.windows(2) {
            let half = p[1][0].max(5.);
            let (lo, hi) = (v(a, p[0][1], AXIS - half), v(b, p[1][1], AXIS + half));
            s.m.collide(0.5 * (lo + hi), hi - lo);
        }
    }
    let [x0, x1] = HOTEL_X;
    s.taper(
        SLATE,
        [0.5 * (x0 + x1), -0.45, x1 - x0, 75.1],
        TOP,
        32.5,
        [20., 68.],
    );
    s.taper(SLATE, [-21., -31.8, 146., 12.4], TOP, 31., [142., 6.]);
    let [x0, x1] = VESTIBULE_X;
    let at = [0.5 * (x0 + x1), 28.6, x1 - x0, 17.];
    s.taper(ZINC, at, TOP, 27.5, [x1 - x0, 10.]);
}

/// A half-round window in the panel `p`, `r` about the origin: panes between bars, under a
/// moulding of stone.
fn fan(m: &mut Model, p: &Panel, r: Vec2, glass: Colour, segs: usize) {
    let out = p.right.cross(p.up).normalize();
    let rim = |k: f32| -> Vec<Vec2> {
        (0..=segs)
            .map(|i| Vec2::from_angle(PI * i as f32 / segs as f32) * r * k)
            .collect()
    };
    let (edge, moulding) = (rim(0.9), rim(1.));
    let pane: Vec<Vec3> = edge.iter().map(|&q| p.point(q) + out * 0.04).collect();
    face(m.glass_part(glass), &pane, out);
    for i in 0..segs {
        let ring = [edge[i], moulding[i], moulding[i + 1], edge[i + 1]];
        p.paint(m, CARVED, 0.1, &ring);
    }
    for i in 1..8 {
        let u = -0.9 + 0.225 * i as f32;
        let tall = (0.81 - u * u).max(0.).sqrt() * r.y;
        p.fill(
            m,
            IRON,
            0.08,
            v2(u * r.x - 0.09, 0.),
            v2(u * r.x + 0.09, tall),
        );
    }
    for y in [0.3f32, 0.6] {
        let wide = (0.81 - y * y).sqrt() * r.x;
        p.fill(
            m,
            IRON,
            0.08,
            v2(-wide, y * r.y - 0.09),
            v2(wide, y * r.y + 0.09),
        );
    }
}

/// The front on the quay: an arch over each door between coupled pilasters, the cornice and the
/// seated cities; the porch over the pavement while it was a station.
fn river_front(s: &mut Site, museum: bool) {
    let z = FRONT[1];
    let [x0, x1] = VESTIBULE_X;
    if !s.near() {
        for k in 0..BAYS {
            let p = Panel::wall(v(bay(k), STREET, z), Vec3::Z);
            p.fill(&mut s.m, WINDOW, 0.05, v2(-4., 0.), v2(4., 11.));
        }
        return;
    }
    let segs = s.steps(16, 10, 6);
    for k in 0..BAYS {
        let r = v2(ARCH, ARCH);
        let p = Panel::wall(v(bay(k), FRONT_SPRING, z), Vec3::Z);
        fan(&mut s.m, &p, r, ROOF_GLASS, segs);
        let p = Panel::wall(v(bay(k), FRONT_SPRING, FRONT[0]), Vec3::NEG_Z);
        fan(&mut s.m, &p, r * 0.98, PANE, segs);
        for side in [-1f32, 1.] {
            // The glazed screen beside each door.
            let [a, b] = [side * (DOOR[0] + 0.4), side * (ARCH - 0.6)];
            let p = Panel::wall(v(bay(k), STREET, z), Vec3::Z);
            let (lo, hi) = (v2(a.min(b), 0.8), v2(a.max(b), 6.4));
            p.fill(&mut s.m, WINDOW, 0.05, lo, hi);
        }
    }
    for k in 1..BAYS {
        let c = bay(k) - 0.5 * BAY;
        for x in [c - 1.25, c + 1.25] {
            let (lo, hi) = (v(x - 0.65, STREET, z), v(x + 0.65, TOP - 4.2, z + 0.6));
            solid_box(&mut s.m, CARVED, lo, hi);
        }
    }
    for (y, tall, deep) in [(TOP - 4.2, 0.8, 0.8), (TOP - 1.6, 1.6, 1.3)] {
        solid_box(&mut s.m, CARVED, v(x0, y, z), v(x1, y + tall, z + deep));
    }
    // The names of the places its trains went to stood on these panels.
    let p = Panel::wall(v(0., TOP - 2.5, z), Vec3::Z);
    for k in 0..BAYS {
        p.fill(
            &mut s.m,
            SHADE,
            0.05,
            v2(bay(k) - 5.5, -0.7),
            v2(bay(k) + 5.5, 0.7),
        );
    }
    for k in [1, 3, 5] {
        life::city(s, v(bay(k), TOP, z - 0.6));
    }
    if !museum {
        let (lo, hi) = (
            v(x0, FRONT_SPRING - 0.9, z),
            v(x1, FRONT_SPRING - 0.7, z + 2.8),
        );
        s.m.collide(0.5 * (lo + hi), hi - lo);
        crate::parts::block(s.m.glass_part(ROOF_GLASS), lo, hi);
        deco_box(
            &mut s.m,
            IRON,
            v(x0, lo.y - 0.25, hi.z - 0.1),
            v(x1, hi.y + 0.1, hi.z),
        );
    }
}

/// The two pavilions that end the river front, each with a great clock under a round gable.
fn pavilions(s: &mut Site) {
    for [a, b] in [[-94., VESTIBULE_X[0]], [VESTIBULE_X[1], 50.]] {
        let c = 0.5 * (a + b);
        let (wide, z) = (b - a, 28.3);
        s.block(LIMESTONE, [c, z, wide, 19.4], TOP, PAVILION_TOP);
        s.taper(
            SLATE,
            [c, z, wide - 1., 18.4],
            PAVILION_TOP,
            38.6,
            [10., 6.],
        );
        s.block(ZINC, [c, z, 10.6, 6.6], 38.6, CREST);
        let front = FRONT[1];
        let half = 6.2;
        solid_box(
            &mut s.m,
            CARVED,
            v(c - half, STREET, front),
            v(c + half, 26., front + 0.8),
        );
        let gable: Vec<Vec2> = arch_section(half + 0.6, 0., s.steps(16, 10, 6))
            .iter()
            .map(|p| v2(c + p.x, 26. + p.y * 0.95))
            .collect();
        let (z0, z1) = (front - 3., front + 1.4);
        let deck = |z: f32| -> Vec<Vec3> { gable.iter().map(|p| v(p.x, p.y, z)).collect() };
        face(s.m.part(CARVED), &deck(z1), Vec3::Z);
        face(s.m.part(CARVED), &deck(z0), Vec3::NEG_Z);
        for p in gable.windows(2) {
            let q = [v(p[0].x, p[0].y, z0), v(p[1].x, p[1].y, z0)];
            let q = [q[0], q[1], q[1].with_z(z1), q[0].with_z(z1)];
            face(s.m.part(SHADE), &q, q[0] + q[1] - 2. * v(c, 26., z0));
            let y = 0.5 * (p[0].y + p[1].y);
            let (lo, hi) = (v(p[0].x.min(p[1].x), 26., z0), v(p[0].x.max(p[1].x), y, z1));
            s.m.collide(0.5 * (lo + hi), (hi - lo).max(Vec3::splat(0.2)));
        }
        let sill = [v(c - half - 0.6, 26., z0), v(c + half + 0.6, 26., z0)];
        let sill = [sill[0], sill[1], sill[1].with_z(z1), sill[0].with_z(z1)];
        face(s.m.part(SHADE), &sill, Vec3::NEG_Y);
        let p = Panel::wall(v(c, 26.6, z1), Vec3::Z);
        let n = s.steps(32, 20, 12);
        hall::dial(&mut s.m, &p, 3.6, n, false);
        if s.near() {
            let p = Panel::wall(v(c, FRONT_SPRING, front + 0.8), Vec3::Z);
            fan(&mut s.m, &p, v2(4.6, 4.6), ROOF_GLASS, n / 2);
            p.fill(&mut s.m, WINDOW, 0.05, v2(-4., 1.0 - 7.), v2(4., -0.4));
        }
    }
    windows(s);
}

/// The hotel's windows, on the square, the rue de Lille and the quay, and the east end's.
fn windows(s: &mut Site) {
    if !s.near() {
        return;
    }
    let every = if s.full() { 3.75f32 } else { 7.5 };
    let half = if s.full() { 0.75 } else { 1.5 };
    let sides = [
        (v(HOTEL_X[1], STREET, 0.), Vec3::X, [-37., 36.]),
        (v(0., STREET, -38.), Vec3::NEG_Z, [-78., 93.]),
        (v(0., STREET, 37.1), Vec3::Z, [53., 78.]),
        (v(-94., STREET, 0.), Vec3::NEG_X, [-37., 37.]),
    ];
    for (at, out, [u0, u1]) in sides {
        let p = Panel::wall(at, out);
        // The panel's own `x` runs either way along the wall.
        let way = p.right.x + p.right.z;
        let n = ((u1 - u0) / every).floor() as usize;
        for i in 0..n {
            let u = u0 + (u1 - u0) * (i as f32 + 0.5) / n as f32;
            let u = way * u;
            let doorway = out == Vec3::X && (p.point(v2(u, 0.)).z + 8.6).abs() < 7.5;
            for (y, tall) in [(1.4, 3.4), (7.2, 3.6), (12.4, 3.), (16.6, 2.2)] {
                if !(doorway && y < 7.) {
                    p.fill(
                        &mut s.m,
                        WINDOW,
                        0.05,
                        v2(u - half, y),
                        v2(u + half, y + tall),
                    );
                }
            }
        }
        for (y, tall) in [(6.2, 0.4), (TOP - STREET - 1., 0.9)] {
            // The string course over the ground floor, and the cornice.
            let [a, b] = [(u0, y), (u1, y + tall)].map(|(u, y)| p.point(v2(way * u, y)));
            deco_box(
                &mut s.m,
                CARVED,
                a.min(b).min(a + 0.5 * out),
                a.max(b).max(a + 0.5 * out),
            );
        }
    }
}

/// The iron and glass canopy before the hotel, on the square.
fn canopy(m: &mut Model) {
    let (lo, hi) = (
        v(HOTEL_X[1], STREET + 6.4, -26.9),
        v(93.8, STREET + 6.7, 9.6),
    );
    m.collide(0.5 * (lo + hi), hi - lo);
    crate::parts::block(m.glass_part(ROOF_GLASS), lo, hi);
    deco_box(
        m,
        IRON,
        v(93.4, lo.y - 0.5, lo.z),
        v(93.8, hi.y + 0.2, hi.z),
    );
    for z in [lo.z + 0.4, -17.8, 0.6, hi.z - 0.4] {
        solid_box(m, IRON, v(93.2, STREET, z - 0.15), v(93.5, lo.y, z + 0.15));
    }
}

#[cfg(test)]
#[path = "../orsay_tests.rs"]
mod tests;
