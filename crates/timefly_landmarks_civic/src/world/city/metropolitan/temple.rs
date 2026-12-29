//! The Temple of Dendur in its hall of glass, where it has stood since 1978, with its gate before
//! it and water round it for the Nile.
use super::*;
use crate::parts::lathe_sides;

/// The hall, its ceiling and its roof. Its wall to the north slopes in from the ground.
const HALL: [f32; 4] = [115., 153., -16., 44.5];
const CEILING: f32 = 20.5;
const ROOF: f32 = 21.6;
const SLOPE: f32 = 147.3;
/// The platform, and the water before it.
const DECK: f32 = 6.1;
const PLATFORM: [f32; 4] = [120.4, 146.6, -12.8, 29.3];
const WATER: [f32; 4] = [118.9, 148.6, 14.8, 38.7];
/// The temple's axis, its front and its back, its half width and its height.
const MID: f32 = 134.2;
const FRONT: f32 = 0.3;
const BACK: f32 = -12.2;
const HALF: f32 = 3.2;
const HIGH: f32 = 6.4;
const GATE: [f32; 2] = [9.4, 12.75];

/// Nubian sandstone, course by course, and its carving in shadow.
const COURSES: [Colour; 4] = [
    [174, 142, 110],
    [168, 135, 103],
    [178, 147, 116],
    [164, 132, 102],
];
const CARVED: Colour = [140, 108, 80];
const GRANITE: Colour = [132, 126, 118];

pub(super) fn draw(s: &mut Site) {
    hall(s);
    if !s.near() {
        return;
    }
    egypt::draw(s);
    water(s);
    temple(s);
    gate(s);
    for (k, z) in [18., 23., 28., 33.].into_iter().enumerate() {
        egypt::sekhmet(s, v(116.1, LEVEL, z), 0., 2.1 + 0.05 * (k % 2) as f32);
    }
    for x in [126.6, 141.8] {
        egypt::pharaoh(s, v(x, DECK, 26.), PI / 2., 2.6);
    }
    let [x0, x1, z0, z1] = HALL;
    let room = [
        v(x0 - 0.1, LEVEL - 0.1, z0 - 0.1),
        v(x1 + 0.5, CEILING + 0.1, z1 + 0.1),
    ];
    for x in [122., 143.5] {
        for z in [-9., 6., 21., 36.] {
            daylight(s, 0.62, v(x, 16.6, z), 17., room);
        }
    }
    // Warm lamps inside the temple.
    for z in [-1.6, -5., -9.] {
        let inside = [
            v(MID - 2.8, DECK, BACK + 0.4),
            v(MID + 2.8, DECK + 4.6, FRONT + 0.2),
        ];
        lamp(s, 0.42, v(MID, DECK + 3.3, z), 4.5, inside);
    }
}

fn hall(s: &mut Site) {
    let [x0, x1, z0, z1] = HALL;
    if !s.near() {
        s.block(LIMESTONE, [130.1, 14., 34.2, 62.], 0., ROOF);
        s.with_finish(Finish::Glass, |s| {
            let p = |x: f32, y: f32, z: f32| v(x, y, z);
            let (a, b) = (z0 - 1., z1 + 0.5);
            let pane = [
                p(x1, LEVEL, a),
                p(x1, LEVEL, b),
                p(SLOPE, ROOF, b),
                p(SLOPE, ROOF, a),
            ];
            face(s.m.part([64, 86, 98]), &pane, v(1., 0.3, 0.));
            for (z, out) in [(a, -1.), (b, 1.)] {
                let end = [p(x1, LEVEL, z), p(SLOPE, ROOF, z), p(SLOPE, LEVEL, z)];
                face(s.m.part([64, 86, 98]), &end, v(0., 0., out));
            }
        });
        s.block(
            LIMESTONE,
            rect([113., x1 + 0.4, z0 - 1., z1 + 0.5]),
            0.,
            LEVEL,
        );
        return;
    }
    let m = &mut s.m;
    let y = [LEVEL, CEILING];
    solid_box(
        m,
        LIMESTONE,
        v(113., 0., z0 - 1.),
        v(x1 + 0.4, LEVEL, z1 + 0.5),
    );
    deco_box(m, GRANITE, v(x0, LEVEL, z0), v(x1, LEVEL + 0.02, z1));
    solid_box(
        m,
        LIMESTONE,
        v(113., CEILING, z0 - 1.),
        v(SLOPE + 0.3, ROOF, z1 + 0.5),
    );
    let stone = [176, 168, 152];
    wall(m, stone, false, [z0 - 1., z1 + 0.5], [113., x0], y, &[]);
    // The ends stop at the slope of the glass.
    let north = &[[115.4, 118.4, 9.]];
    let south = &[[131.5, 135.5, 9.]];
    for (across, ways) in [([z0 - 1., z0], &north[..]), ([z1, z1 + 0.5], &south[..])] {
        wall(m, stone, true, [x0, SLOPE], across, y, ways);
        for (z, out) in [(across[0], Vec3::NEG_Z), (across[1], Vec3::Z)] {
            let (foot, head) = (v(SLOPE, LEVEL, z), v(SLOPE, CEILING, z));
            face(m.part(stone), &[foot, v(x1, LEVEL, z), head], out);
        }
        for k in 0..5 {
            let t = |k: usize| k as f32 / 6.;
            let foot = LEVEL + (CEILING - LEVEL) * t(k);
            let head = LEVEL + (CEILING - LEVEL) * t(k + 1);
            let edge = x1 + (SLOPE - x1) * t(k + 1);
            let (lo, hi) = (v(SLOPE, foot, across[0]), v(edge, head, across[1]));
            m.collide((lo + hi) / 2., hi - lo);
        }
    }
    // The ceiling's grid.
    for u in bays(32., 8) {
        let x = 131.2 + u;
        deco_box(
            m,
            STEEL,
            v(x - 0.1, CEILING - 0.5, z0),
            v(x + 0.1, CEILING, z1),
        );
    }
    for u in bays(z1 - z0, 14) {
        let z = (z0 + z1) / 2. + u;
        deco_box(
            m,
            STEEL,
            v(x0, CEILING - 0.4, z - 0.1),
            v(SLOPE, CEILING, z + 0.1),
        );
    }
    let glass = |u: f32, t: f32| {
        v(
            x1 + (SLOPE - x1) * t,
            LEVEL + (CEILING - LEVEL) * t,
            z0 + (z1 - z0) * u,
        )
    };
    net(s, [28, 9], 0.06, glass);
    for k in 0..6 {
        let p = glass(0.5, (k as f32 + 0.5) / 6.);
        s.m.collide(p + Vec3::X * 0.5, v(1.3, 2.7, z1 - z0));
    }
}

/// The platform of granite, and the water before it and at its sides.
fn water(s: &mut Site) {
    let [x0, x1, z0, z1] = PLATFORM;
    solid_box(&mut s.m, GRANITE, v(x0, LEVEL, z0), v(x1, DECK, z1));
    for (k, y) in [LEVEL + 0.37, LEVEL + 0.74].into_iter().enumerate() {
        // Steps up to it at the back.
        let out = 0.8 - 0.4 * k as f32;
        solid_box(
            &mut s.m,
            GRANITE,
            v(x0 + 6., LEVEL, z0 - out),
            v(x1 - 6., y, z0),
        );
    }
    let [a0, a1, b0, b1] = WATER;
    s.with_finish(Finish::Pond, |s| {
        let y = LEVEL + 0.16;
        for [p0, p1, q0, q1] in [[a0, x0, b0, b1], [x1, a1, b0, b1], [x0, x1, z1, b1]] {
            let quad = [v(p0, y, q0), v(p1, y, q0), v(p1, y, q1), v(p0, y, q1)];
            face(s.m.part([62, 78, 80]), &quad, Vec3::Y);
        }
    });
    let g = 0.45;
    for [p0, p1, q0, q1] in [
        [a0 - g, a0, b0 - g, b1 + g],
        [a1, a1 + g, b0 - g, b1 + g],
        [a0, a1, b1, b1 + g],
        [a0, x0, b0 - g, b0],
        [x1, a1, b0 - g, b0],
    ] {
        solid_box(&mut s.m, GRANITE, v(p0, LEVEL, q0), v(p1, LEVEL + 0.42, q1));
    }
    if s.full() {
        // Reeds of papyrus in two tubs, for the banks.
        for x in [122.4, 144.6] {
            plinth(s, GRANITE, [x - 0.7, x + 0.7, 27., 28.4], DECK, 0.6);
            for k in 0..16 {
                let a = 2.4 * k as f32;
                let r = 0.12 * (k as f32).sqrt();
                let foot = v(x + r * a.cos(), DECK + 0.6, 27.7 + r * a.sin());
                let tip = foot
                    + v(
                        0.5 * r * a.cos(),
                        1.5 + 0.1 * (k % 5) as f32,
                        0.5 * r * a.sin(),
                    );
                let green = [98, 122, 66];
                crate::parts::wire(s.m.part(green), foot, tip, 0.018);
                for j in 0..5 {
                    let d = point(Vec2::from_angle(TAU * j as f32 / 5. + a), 0.) * 0.2;
                    crate::parts::wire(s.m.part(green), tip, tip + d + Vec3::Y * 0.12, 0.01);
                }
            }
        }
    }
}

/// Walls laid in courses of a slightly different stone, from `y` up, with one way through.
fn coursed(
    s: &mut Site,
    on_x: bool,
    along: [f32; 2],
    across: [f32; 2],
    y: [f32; 2],
    ways: &[[f32; 3]],
) {
    let n = s.steps(((y[1] - y[0]) / 0.53) as usize, 2, 1).max(1);
    for k in 0..n {
        let at = |k: usize| y[0] + (y[1] - y[0]) * k as f32 / n as f32;
        let band = [at(k), at(k + 1)];
        let open: Vec<_> = ways
            .iter()
            .copied()
            .filter(|w| w[2] > band[0] + 0.05)
            .collect();
        let open: Vec<_> = open
            .iter()
            .map(|w| [w[0], w[1], w[2].min(band[1])])
            .collect();
        let c = COURSES[(k * 3 + on_x as usize) % 4];
        wall(&mut s.m, c, on_x, along, across, band, &open);
    }
}

/// A rounded moulding and a cornice that curls out over it, round the top of a block
/// `[x0, x1, z0, z1]`, from `y` to `top`.
fn cornice(s: &mut Site, at: [f32; 4], [y, top]: [f32; 2]) {
    let [x, z, w, d] = rect(at);
    let h = top - y;
    s.block(COURSES[2], [x, z, w + 0.2, d + 0.2], y, y + 0.14 * h);
    let mut from = 0.04;
    for (k, out) in [0.05, 0.12, 0.26].into_iter().enumerate() {
        let lo = y + h * (0.14 + 0.22 * k as f32);
        let size = [x, z, w + 2. * from, d + 2. * from];
        let cap = [w + 2. * out * 1.2, d + 2. * out * 1.2];
        s.taper(COURSES[k], size, lo, lo + 0.22 * h, cap);
        from = out * 1.2;
    }
    s.block(
        COURSES[0],
        [x, z, w + 2.4 * 0.27, d + 2.4 * 0.27],
        y + 0.8 * h,
        top,
    );
    s.m.collide(v(x, (y + top) / 2., z), v(w + 0.5, h, d + 0.5));
}

fn temple(s: &mut Site) {
    let (x0, x1) = (MID - HALF, MID + HALF);
    let head = DECK + 5.35;
    let y = [DECK, head];
    let t = 0.75;
    coursed(s, false, [BACK, FRONT], [x0, x0 + t], y, &[]);
    coursed(s, false, [BACK, FRONT], [x1 - t, x1], y, &[]);
    let inner = [x0 + t, x1 - t];
    coursed(s, true, inner, [BACK, BACK + 0.7], y, &[]);
    // The doors to the two inner rooms, one behind the other.
    for (z, half, high) in [(-3.6, 0.8, 3.3), (-7.4, 0.72, 2.9)] {
        let way = [MID - half, MID + half, DECK + high];
        coursed(s, true, inner, [z - 0.55, z], y, &[way]);
    }
    // The beam over the porch, and the roof of slabs.
    coursed(
        s,
        true,
        inner,
        [FRONT - 0.75, FRONT],
        [DECK + 4.6, head],
        &[],
    );
    solid_box(
        &mut s.m,
        COURSES[1],
        v(x0, head, BACK),
        v(x1, DECK + 5.9, FRONT),
    );
    cornice(s, [x0, x1, BACK, FRONT], [head, DECK + HIGH]);
    for x in [MID - 1.15, MID + 1.15] {
        lotus(s, v2(x, FRONT - 0.45), [DECK, DECK + 4.6]);
    }
    let (front, inside) = ([0., 1.], FRONT - 0.);
    let over = Wall::new([MID, inside], front, s.lod);
    winged_sun(s, over, DECK + 5., 1.5);
    let door = Wall::new([MID, -3.6], front, s.lod);
    winged_sun(s, door, DECK + 3.8, 1.);
    if !s.full() {
        return;
    }
    // Kings before gods: two rows down each side, one row on the back and beside the doors.
    let deep = (FRONT + BACK) / 2.;
    for (at, out) in [([x0, deep], [-1., 0.]), ([x1, deep], [1., 0.])] {
        let side = Wall::new(at, out, s.lod);
        for row in 0..2 {
            let y = DECK + 0.75 + 2.2 * row as f32;
            for (k, u) in bays(11.6, 11).enumerate() {
                figure(s, side, [u, y], 1.85, k + row);
            }
            side.rib(s.m.part(CARVED), [-5.9, 5.9], [y - 0.1, y - 0.05], 0.015);
        }
    }
    let back = Wall::new([MID, BACK], [0., -1.], s.lod);
    for (k, u) in bays(5.8, 5).enumerate() {
        figure(s, back, [u, DECK + 1.2], 2.4, k);
    }
    for (x, out) in [(x0 + t, 1.), (x1 - t, -1.)] {
        for (z, n) in [(-1.8, 2), (-5.7, 2), (-9.7, 3)] {
            let side = Wall::new([x, z], [out, 0.], s.lod);
            for (k, u) in bays(1.05 * n as f32, n).enumerate() {
                figure(s, side, [u, DECK + 1.], 2.2, k + n);
            }
        }
    }
}

/// A column with a bundle of lotus for its capital.
fn lotus(s: &mut Site, c: Vec2, [y0, y1]: [f32; 2]) {
    let n = s.steps(12, 7, 0);
    let shaft = [
        (0.44, y0),
        (0.44, y0 + 0.2),
        (0.33, y0 + 0.26),
        (0.31, y1 - 1.05),
        (0.36, y1 - 1.),
        (0.33, y1 - 0.92),
        (0.42, y1 - 0.6),
        (0.55, y1 - 0.3),
        (0.36, y1 - 0.28),
        (0.36, y1),
    ];
    lathe_sides(s.m.round_part(COURSES[0]), c, &shaft, n, 0.);
    if s.full() {
        for k in 0..8 {
            let d = Vec2::from_angle(TAU * k as f32 / 8.);
            let (a, b) = (
                point(c + d * 0.34, y1 - 0.9),
                point(c + d * 0.56, y1 - 0.32),
            );
            crate::parts::wire(s.m.part(COURSES[2]), a, b, 0.07);
        }
        for y in [y0 + 1.1, y0 + 2.3, y0 + 2.45] {
            let band = [(0.345, y), (0.345, y + 0.05)];
            lathe_sides(s.m.round_part(CARVED), c, &band, n, 0.);
        }
    }
    s.m.collide(point(c, (y0 + y1) / 2.), v(0.62, y1 - y0, 0.62));
}

/// The gate that stood in the wall round the temple's court.
fn gate(s: &mut Site) {
    let [z0, z1] = GATE;
    let (x0, x1) = (MID - 1.83, MID + 1.83);
    let way = [MID - 0.95, MID + 0.95, DECK + 5.2];
    coursed(s, true, [x0, x1], [z0, z1], [DECK, DECK + 7.1], &[way]);
    cornice(s, [x0, x1, z0, z1], [DECK + 7.1, DECK + 8.08]);
    for (z, out) in [(z1, 1.), (z0, -1.)] {
        let side = Wall::new([MID, z], [0., out], s.lod);
        winged_sun(s, side, DECK + 6.1, 1.4);
        if s.full() {
            for row in 0..3 {
                for u in [-1.4, 1.4] {
                    let y = DECK + 0.7 + 1.55 * row as f32;
                    figure(s, side, [u, y], 1.3, row);
                }
            }
        }
    }
}

/// The sun between two spread wings, `half` across to each tip.
fn winged_sun(s: &mut Site, wall: Wall, y: f32, half: f32) {
    if !s.full() {
        return;
    }
    let out = point(wall.out, 0.);
    let p = |u: f32, h: f32, d: f32| wall.point(u * half, y + h * half, d);
    for side in [-1., 1.] {
        for k in 0..3 {
            let low = -0.02 - 0.08 * k as f32;
            let tip = 1. - 0.13 * k as f32;
            let wing = [
                p(side * 0.1, 0.1 + low, 0.02),
                p(side * tip, 0.06 + low, 0.02),
                p(side * (tip - 0.06), low, 0.02),
                p(side * 0.1, 0.02 + low, 0.02),
            ];
            face(s.m.part(CARVED), &wing, out);
        }
    }
    let disc: Vec<Vec3> = (0..12)
        .map(|k| Vec2::from_angle(TAU * k as f32 / 12.) * 0.13)
        .map(|a| p(a.x, a.y, 0.05))
        .collect();
    face(s.m.part([158, 92, 62]), &disc, out);
}

/// A figure in sunk relief, `high` tall with its feet at `[u, y]`: a king who offers, or a god
/// with a staff and a tall crown.
fn figure(s: &mut Site, wall: Wall, [u, y]: [f32; 2], high: f32, kind: usize) {
    let god = kind % 2 == 1;
    let way = if god { -1. } else { 1. };
    let out = point(wall.out, 0.);
    let p = |x: f32, h: f32| wall.point(u + way * x * high, y + h * high, 0.015);
    let mut shapes = vec![
        vec![
            p(-0.1, 0.),
            p(0.02, 0.),
            p(0.02, 0.03),
            p(-0.04, 0.04),
            p(-0.02, 0.3),
            p(-0.08, 0.3),
        ],
        vec![
            p(0.06, 0.),
            p(0.2, 0.),
            p(0.2, 0.03),
            p(0.12, 0.04),
            p(0.06, 0.3),
            p(-0.02, 0.3),
        ],
        vec![p(-0.09, 0.28), p(0.12, 0.26), p(0.05, 0.47), p(-0.06, 0.47)],
        vec![p(-0.06, 0.47), p(0.05, 0.47), p(0.13, 0.7), p(-0.13, 0.7)],
        vec![
            p(-0.04, 0.7),
            p(0.03, 0.7),
            p(0.08, 0.76),
            p(0.06, 0.84),
            p(-0.05, 0.84),
            p(-0.07, 0.72),
        ],
    ];
    if god {
        shapes.extend([
            vec![
                p(-0.05, 0.84),
                p(0.05, 0.84),
                p(0.03, 1.),
                p(-0.01, 1.03),
                p(-0.04, 1.),
            ],
            vec![p(0.1, 0.7), p(0.13, 0.64), p(0.25, 0.52), p(0.27, 0.55)],
            vec![p(0.255, 0.), p(0.275, 0.), p(0.275, 0.78), p(0.255, 0.78)],
        ]);
    } else {
        shapes.extend([
            vec![p(-0.07, 0.84), p(0.06, 0.84), p(0.08, 0.91), p(-0.09, 0.95)],
            vec![p(0.1, 0.7), p(0.11, 0.64), p(0.28, 0.62), p(0.28, 0.655)],
            vec![p(0.25, 0.66), p(0.33, 0.66), p(0.31, 0.73), p(0.27, 0.73)],
        ]);
    }
    for shape in shapes {
        face(s.m.part(CARVED), &shape, out);
    }
}
