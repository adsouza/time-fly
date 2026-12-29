//! Mathematics: The Winton Gallery (Zaha Hadid Architects, 2016). The Handley Page Gugnunc of
//! 1929 hangs in the middle of it, and the lit fabric, the benches and the showcases follow the
//! lines that the air would take round it. The difference engine stands on the south side.
use super::*;
use crate::difference_engine::{Engine, Make};
use crate::parts::{block, lathe_sides};

const RESIN: Colour = [132, 124, 126];
const LINE: Colour = [84, 76, 92];
pub(super) const PLASTER: Colour = [146, 140, 156];
const FABRIC: Colour = [150, 112, 204];
const RIM: Colour = [46, 42, 50];
const CONCRETE: Colour = [150, 146, 146];
const PANEL: Colour = [44, 40, 104];
const LINEN: Colour = [206, 184, 140];
const SILVER: Colour = [186, 190, 194];
const FLOOR: f32 = FLOORS[2];
/// The room's middle, under the aeroplane.
const X: f32 = (MATHS_X[0] + MATHS_X[1]) / 2.;
const Z: f32 = (MATHS_Z[0] + MATHS_Z[1]) / 2.;
/// The plinth the engine stands on.
const PLINTH: f32 = 0.7;

/// The engine, its figures toward the middle of the room.
pub(super) const ENGINE: Engine = Engine {
    at: Vec3::new(X + 6.5, FLOOR + PLINTH, 26.6),
    yaw: PI,
};

pub(super) fn draw(s: &mut Site) {
    let full = s.full();
    room(s);
    sails(s);
    gugnunc(s, v(X, FLOOR + 3.55, Z));
    furniture(s);
    let m = &mut s.m;
    let at = ENGINE.at;
    let h = v(1.25, 0., 0.62);
    solid_box(m, CONCRETE, at.with_y(FLOOR) - h, at + h);
    deco_box(
        m,
        PANEL,
        at + v(-0.9, -0.52, -0.64),
        at + v(0.9, -0.12, -0.61),
    );
    ENGINE.stand(m, Make::Donkin, full);
    lamps(m);
}

fn room(s: &mut Site) {
    let ([x0, x1], [z0, z1]) = (MATHS_X, MATHS_Z);
    let m = &mut s.m;
    solid_box(m, RESIN, v(x0, FLOOR - 0.04, z0), v(BACK, FLOOR, z1));
    solid_box(
        m,
        RESIN,
        v(BACK, FLOOR - 0.04, PASSAGE[0]),
        v(HALL_X[0], FLOOR, PASSAGE[1]),
    );
    // Dim linings, so that the stone of the block round it doesn't show.
    deco_box(
        m,
        PLASTER,
        v(x0, MATHS_TOP - 0.06, z0),
        v(x1, MATHS_TOP - 0.01, z1),
    );
    deco_box(m, PLASTER, v(x0, FLOOR, z0), v(x0 + 0.05, MATHS_TOP, z1));
    deco_box(m, PLASTER, v(x0, FLOOR, z0), v(x1, MATHS_TOP, z0 + 0.05));
    deco_box(m, PLASTER, v(x0, FLOOR, z1 - 0.05), v(x1, MATHS_TOP, z1));
    let n = s.steps(12, 8, 0);
    for x in [X - 8., X, X + 8.] {
        for z in [Z - 5., Z + 5.] {
            let c = v2(x, z);
            let tall = [(0.42, FLOOR), (0.42, MATHS_TOP - 0.05)];
            lathe_sides(s.m.round_part(PLASTER), c, &tall, n, 0.);
            s.m.collide(point(c, FLOOR + 2.8), v(0.84, 5.6, 0.84));
        }
    }
    if !s.full() {
        return;
    }
    // The air's lines, let into the floor.
    for side in [-1.0f32, 1.] {
        for k in 0..6 {
            let line = |t: f32| v2(X + 14.4 * t, Z + side * stream(0.7 + 1.9 * k as f32, t));
            let steps = 24;
            for i in 0..steps {
                let t = |i: usize| 2. * i as f32 / steps as f32 - 1.;
                let (a, b) = (line(t(i)), line(t(i + 1)));
                let g = (b - a).normalize().perp() * 0.035;
                let quad = [a - g, a + g, b + g, b - g].map(|p| point(p, FLOOR + 0.012));
                face(s.m.part(LINE), &quad, Vec3::Y);
            }
        }
    }
}

/// How far from the middle the air that comes in at `off` flows past, `t` from -1 to 1 along the
/// room: pushed aside by the wings.
fn stream(off: f32, t: f32) -> f32 {
    off + 2.2 * (-(t * 2.4).powi(2)).exp() / (0.6 + 0.4 * off)
}

/// The fabric: a long loop on each side of the aeroplane, lit violet, its lower edge rising and
/// falling, and a wide funnel hung behind its tail.
fn sails(s: &mut Site) {
    let (rows, cols) = (s.steps(5, 3, 0), s.steps(28, 14, 0));
    for side in [-1.0f32, 1.] {
        let at = move |u: f32, t: f32| {
            let t = 2. * t - 1.;
            let low = FLOOR + 2.9 + 1.1 * (PI * 1.5 * t).cos().powi(2);
            let y = low + (MATHS_TOP - 0.1 - low) * u;
            // It bellies out like a sail between its two edges.
            let out = 7.2 + 0.9 * (PI * u).sin() + 1.6 * u;
            let turn = 1. - 0.55 * t.abs().powf(2.5);
            v(X + 11.5 * t, y, Z + side * out * turn)
        };
        s.shell(FABRIC, rows, cols, at);
        rim(s, cols, |t| at(0., t));
        rim(s, rows, |u| at(u, 0.));
        rim(s, rows, |u| at(u, 1.));
    }
    let tail = |u: f32, t: f32| {
        let a = PI * (0.5 + 1. * t);
        let r = 3.1 + 2.1 * u;
        v(
            X - 7.8 + r * a.cos(),
            FLOOR + 2.5 + (MATHS_TOP - FLOOR - 2.6) * u,
            Z + r * a.sin(),
        )
    };
    s.shell(FABRIC, rows, cols, tail);
    rim(s, cols, |t| tail(0., t));
}

/// The dark tube along an edge of the fabric.
fn rim(s: &mut Site, n: usize, at: impl Fn(f32) -> Vec3) {
    let b = s.m.part(RIM);
    for k in 0..n {
        b.prism(at(k as f32 / n as f32), at((k + 1) as f32 / n as f32), 0.05);
    }
}

/// The Handley Page H.P.39 of 1929, a biplane 12.2 m across and 7.9 m long, its nose toward the
/// way in.
fn gugnunc(s: &mut Site, at: Vec3) {
    let ring = s.steps(12, 8, 0);
    let m = &mut s.m;
    let wing = |m: &mut Model, x: f32, y: f32, half: f32, chord: f32| {
        // Three flat bands make each wing's curve.
        for (dx, dy, tilt, part) in [
            (0.36, -0.03, -0.12, 0.3),
            (0.02, 0.0, 0., 0.42),
            (-0.36, -0.03, 0.12, 0.32),
        ] {
            let c = at + v(x + dx * chord, y + dy, 0.);
            let size = v(part * chord, 0.07, 2. * half);
            m.part(LINEN).cuboid(c, size, Quat::from_rotation_z(tilt));
        }
        m.collide(at + v(x, y, 0.), v(chord, 0.3, 2. * half));
    };
    wing(m, 0.9, 1.25, 6.1, 1.5);
    wing(m, 0.35, -0.5, 4.6, 1.2);
    // The struts and the wires between the wings.
    for side in [-1., 1.] {
        for z in [1.2, 4.] {
            let z = side * z;
            let b = m.part(SILVER);
            for dx in [-0.4, 0.4] {
                b.prism(at + v(0.4 + dx, -0.48, z), at + v(0.9 + dx, 1.22, z), 0.035);
            }
        }
        let b = m.part(IRON);
        b.prism(
            at + v(0.4, -0.45, side * 1.2),
            at + v(0.9, 1.2, side * 4.),
            0.015,
        );
        b.prism(
            at + v(0.4, -0.45, side * 4.),
            at + v(0.9, 1.2, side * 1.2),
            0.015,
        );
    }
    // The body, tapering to the tail.
    let half = |x: f32| {
        let t = ((x + 5.) / 7.).clamp(0., 1.);
        (0.12 + 0.36 * t, 0.16 + 0.42 * t)
    };
    let stations = [-5., -3., -1., 1., 2.];
    for w in stations.windows(2) {
        let corner = |x: f32, i: usize| {
            let (wide, high) = half(x);
            let (y, z) = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)][i % 4];
            at + v(x, y * high, z * wide)
        };
        for i in 0..4 {
            let quad = [
                corner(w[0], i),
                corner(w[1], i),
                corner(w[1], i + 1),
                corner(w[0], i + 1),
            ];
            let mid = (quad[0] + quad[1] + quad[2] + quad[3]) / 4.;
            face(m.part(SILVER), &quad, (mid - at).with_x(0.));
        }
    }
    let tail: Vec<Vec3> = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
        .map(|(y, z)| at + v(-5., 0.16 * y, 0.12 * z))
        .to_vec();
    face(m.part(SILVER), &tail, Vec3::NEG_X);
    m.collide(at - Vec3::X * 1.4, v(7.4, 1.2, 1.));
    let b = m.part(LINEN);
    b.cuboid(at + v(-4.6, 0.15, 0.), v(0.9, 0.06, 3.4), Quat::IDENTITY);
    b.cuboid(at + v(-4.75, 0.7, 0.), v(0.8, 1.1, 0.06), Quat::IDENTITY);
    // The radial engine, its five cylinders, and the propeller at rest.
    let nose = at + Vec3::X * 2.;
    let b = m.part(IRON);
    b.prism(nose, nose + Vec3::X * 0.5, 0.34);
    for k in 0..5 {
        let turn = Quat::from_rotation_x(TAU * k as f32 / 5.);
        b.cuboid(
            nose + v(0.25, 0., 0.) + turn * (Vec3::Y * 0.45),
            v(0.24, 0.5, 0.24),
            turn,
        );
    }
    b.cuboid(
        nose + Vec3::X * 0.62,
        v(0.1, 2.7, 0.2),
        Quat::from_rotation_x(0.6),
    );
    // The undercarriage.
    for side in [-1., 1.] {
        let hub = at + v(1.1, -1.35, side * 1.05);
        let b = m.part(IRON);
        b.prism(at + v(0.7, -0.5, side * 0.5), hub, 0.04);
        b.prism(at + v(1.5, -0.5, side * 0.5), hub, 0.04);
        for k in 0..ring {
            let turn = Quat::from_rotation_z(TAU * k as f32 / ring as f32);
            b.cuboid(
                hub + turn * (Vec3::Y * 0.32),
                v(0.8 / ring as f32 * 3., 0.1, 0.1),
                turn,
            );
        }
        // The wires it hangs by.
        b.prism(
            at + v(0.9, 1.25, side * 3.),
            v(at.x + 0.9, MATHS_TOP, at.z + side * 3.),
            0.02,
        );
    }
}

/// Benches along the air's lines, leaning showcases, and the dark panels that name the sections.
fn furniture(s: &mut Site) {
    let along = |off: f32, t: f32| v(X + 14.4 * t, FLOOR, Z + stream(off.abs(), t) * off.signum());
    for (off, t) in [(3.1, -0.42), (-3.1, -0.42), (3.1, 0.52), (-3.1, 0.52)] {
        let (a, b) = (along(off, t - 0.07), along(off, t + 0.07));
        let turn = Quat::from_rotation_arc(Vec3::X, (b - a).normalize());
        let c = (a + b) / 2.;
        let m = &mut s.m;
        let part = m.part(CONCRETE);
        part.cuboid(c + Vec3::Y * 0.4, v(1.9, 0.12, 0.6), turn);
        part.cuboid(c + Vec3::Y * 0.18, v(0.9, 0.34, 0.36), turn);
        m.collide(c + Vec3::Y * 0.23, v(1.9, 0.46, 0.7));
    }
    let shown = [
        (9.6, -0.72),
        (9.6, -0.38),
        (9.6, -0.04),
        (-9.4, -0.72),
        (-9.4, -0.38),
        (-9.4, -0.04),
        (5.6, -0.8),
        (-5.6, -0.8),
        (-9.4, 0.3),
    ];
    for (k, (off, t)) in shown.into_iter().enumerate() {
        let c = along(off, t);
        let m = &mut s.m;
        solid_box(m, CONCRETE, c - v(0.95, 0., 0.42), c + v(0.95, 0.82, 0.42));
        let b = m.part(RIM);
        for (x, z) in [(-0.9, -0.38), (0.9, -0.38), (-0.9, 0.38), (0.9, 0.38)] {
            block(
                b,
                c + v(x - 0.02, 0.82, z - 0.02),
                c + v(x + 0.02, 1.75, z + 0.02),
            );
        }
        block(b, c + v(-0.94, 1.75, -0.41), c + v(0.94, 1.81, 0.41));
        m.collide(c + Vec3::Y * 1.3, v(1.88, 1., 0.84));
        if s.full() {
            exhibits::model(s, c + Vec3::Y * 0.82, 4 * k + 1 + 2 * (k % 2));
        }
    }
    for (x, z) in [
        (X + 8., Z - 5.),
        (X + 8., Z + 5.),
        (X - 8., Z - 5.),
        (X - 8., Z + 5.),
    ] {
        let toward = if x > X { 0.46 } else { -0.46 };
        let (a, b) = (x + toward, x + toward * 1.15);
        let (lo, hi) = (
            v(a.min(b), FLOOR + 1.1, z - 0.4),
            v(a.max(b), FLOOR + 2.5, z + 0.4),
        );
        deco_box(&mut s.m, PANEL, lo, hi);
    }
}

/// Violet light behind the fabric, warm light over the showcases, and two lamps on the engine.
fn lamps(m: &mut Model) {
    let g = 0.12;
    let room = [
        v(MATHS_X[0] - g, FLOOR - g, MATHS_Z[0] - g),
        v(MATHS_X[1] + g, MATHS_TOP + g, MATHS_Z[1] + g),
    ];
    let violet = Vec3::new(0.36, 0.16, 0.62);
    for (x, z) in [
        (0., -4.2),
        (0., 4.2),
        (-10., 0.),
        (7., -4.),
        (7., 4.),
        (-5., 0.),
    ] {
        m.light_in(violet, v(X + x, MATHS_TOP - 1.2, Z + z), 4.5, room);
    }
    let white = Vec3::new(0.36, 0.32, 0.29);
    for (x, z) in [
        (-12., -10.),
        (-2., -10.8),
        (11., -10.),
        (-12., 10.),
        (-2., 10.8),
        (12.5, 0.),
    ] {
        m.light_in(white, v(X + x, MATHS_TOP - 1., Z + z), 4.5, room);
    }
    for x in [-1.6, 1.6] {
        m.light_in(white * 1.6, ENGINE.at + v(x, 2.6, -2.2), 3., room);
    }
    let way = [
        v(MATHS_X[1], FLOOR - g, PASSAGE[0] - g),
        v(HALL_X[0], PASSAGE[2] + g, PASSAGE[1] + g),
    ];
    let mid = v(
        (way[0].x + way[1].x) / 2.,
        PASSAGE[2] - 0.5,
        (PASSAGE[0] + PASSAGE[1]) / 2.,
    );
    m.light_in(violet, mid, 4., way);
}
