//! The East Hall: steam engines on the ground floor, three floors of galleries round a well, and
//! the glass vault over it.
use super::exhibits::{beam_engine, cases, mill_engine};
use super::*;

/// The well, and the crown of the vault over it.
pub(super) const WELL_X: [f32; 2] = [93., 132.];
pub(super) const WELL_Z: [f32; 2] = [MID - 5., MID + 5.];
pub(super) const VAULT: f32 = 28.4;

/// Daylight through the vault.
const DAY: Colour = [206, 222, 236];
const VAULT_GLASS: Colour = [148, 172, 188];
const TILES: Colour = [142, 108, 84];
const TURQUOISE: Colour = [62, 140, 142];
/// How deep a gallery's edge beam is, and its floor.
const EDGE: f32 = 0.85;
const DEEP: f32 = 0.4;
/// The columns along each side of the well.
const COLUMNS: usize = 7;

pub(super) fn draw(s: &mut Site) {
    floors(s);
    structure(s);
    vault(s);
    bridge(s);
    engines(s);
    doors(&mut s.m);
    lamps(&mut s.m);
}

/// The four sides of a gallery round the well, each as its ends along `x` and `z`.
fn sides() -> [[[f32; 2]; 2]; 4] {
    [
        [HALL_X, [HALL_Z[0], WELL_Z[0]]],
        [HALL_X, [WELL_Z[1], HALL_Z[1]]],
        [[HALL_X[0], WELL_X[0]], WELL_Z],
        [[WELL_X[1], HALL_X[1]], WELL_Z],
    ]
}

/// The ground floor's tiles and the three galleries with their railings.
fn floors(s: &mut Site) {
    let ground = rect([HALL_X[0], FACE], HALL_Z);
    s.block(TILES, ground, 0.3, FLOORS[0]);
    if s.full() {
        // Squares of a second brown, as in the real floor.
        let p = crate::ornament::Panel::floor(v(WELL_X[0], FLOORS[0], MID), Vec3::Z);
        for i in 0..13 {
            for j in 0..6 {
                if (i * 5 + j * 3) % 4 == 0 {
                    let lo = v2(3. * i as f32, 1.6 * j as f32 - 4.8);
                    p.fill(&mut s.m, [118, 84, 64], 0.012, lo, lo + v2(3., 1.6));
                }
            }
        }
    }
    let m = &mut s.m;
    for y in &FLOORS[1..] {
        for [x, z] in sides() {
            solid_box(m, CREAM, v(x[0], y - DEEP, z[0]), v(x[1], y - 0.03, z[1]));
            deco_box(m, OAK, v(x[0], y - 0.05, z[0]), v(x[1], *y, z[1]));
        }
        railing(m, *y);
    }
    // The ceiling over the third floor.
    for [x, z] in sides() {
        deco_box(
            m,
            CREAM,
            v(x[0], CEILING, z[0]),
            v(x[1], CEILING + 0.32, z[1]),
        );
    }
}

/// The edge beam and the iron railing round the well at the gallery `y`.
fn railing(m: &mut Model, y: f32) {
    let ([x0, x1], [z0, z1]) = (WELL_X, WELL_Z);
    for (lo, hi) in [
        (v2(x0, z0 - 0.3), v2(x1, z0)),
        (v2(x0, z1), v2(x1, z1 + 0.3)),
        (v2(x0 - 0.3, z0 - 0.3), v2(x0, z1 + 0.3)),
        (v2(x1, z0 - 0.3), v2(x1 + 0.3, z1 + 0.3)),
    ] {
        solid_box(m, CREAM, point(lo, y - EDGE), point(hi, y + 0.1));
        let (a, b) = (lo + 0.1, hi - 0.1);
        deco_box(m, IRON, point(a, y + 1.04), point(b, y + 1.14));
        deco_box(m, IRON, point(a, y + 0.2), point(b, y + 0.26));
        let long = b - a;
        let n = (long.max_element() / 0.42).floor();
        for k in 0..n as usize {
            let c = a + long * if long.x > long.y { Vec2::X } else { Vec2::Y } * k as f32 / n;
            deco_box(m, IRON, point(c, y + 0.1), point(c + 0.05, y + 1.05));
        }
        m.collide(point((a + b) / 2., y + 0.6), point(b - a, 1.1));
    }
}

/// The white steel columns at the edge of the well, floor to ceiling, and the beams from them to
/// the walls.
fn structure(s: &mut Site) {
    let m = &mut s.m;
    let pitch = (WELL_X[1] - WELL_X[0]) / (COLUMNS - 1) as f32;
    for k in 0..COLUMNS {
        let x = WELL_X[0] + pitch * k as f32;
        for (side, z) in [(-1.0f32, WELL_Z[0]), (1., WELL_Z[1])] {
            let c = z + side * 0.62;
            let h = v(0.32, 0., 0.32);
            solid_box(m, CREAM, v(x, FLOORS[0], c) - h, v(x, CEILING, c) + h);
            let wall = if side < 0. { HALL_Z[0] } else { HALL_Z[1] };
            for y in FLOORS[1..].iter().copied().chain([CEILING]) {
                let (a, b) = (c.min(wall), c.max(wall));
                let top = y - if y == CEILING { 0. } else { DEEP };
                deco_box(m, CREAM, v(x - 0.2, top - 0.5, a), v(x + 0.2, top, b));
            }
        }
    }
}

/// The barrel of glass over the well, on open white ribs.
fn vault(s: &mut Site) {
    let half = WELL_Z[1] - MID;
    let rise = VAULT - 0.12 - CEILING;
    let n = s.steps(10, 6, 0);
    let arc: Vec<Vec2> = (0..=n)
        .map(|k| {
            let a = PI * k as f32 / n as f32;
            v2(MID - half * a.cos(), CEILING + rise * a.sin())
        })
        .collect();
    let [x0, x1] = WELL_X;
    let centre = v(0., CEILING - 4., MID);
    let quad = |a: Vec2, b: Vec2, x: [f32; 2], lift: f32| {
        [(x[0], a), (x[1], a), (x[1], b), (x[0], b)].map(|(x, p)| v(x, p.y + lift, p.x))
    };
    for w in arc.windows(2) {
        let inside = quad(w[0], w[1], [x0, x1], 0.);
        let mid = (inside[0] + inside[2]) / 2.;
        let out = (mid - centre).with_x(0.);
        face(s.m.part(DAY), &inside, -out);
        let outside = quad(w[0], w[1], [x0, x1], 0.12);
        s.with_finish(Finish::Glass, |s| {
            face(s.m.part(VAULT_GLASS), &outside, out);
        });
        s.m.collide(
            mid + Vec3::Y * 0.3,
            v(x1 - x0, 0.7, (w[1].x - w[0].x).abs() + 0.2),
        );
    }
    // Its two ends.
    for (x, out) in [(x0, -1.0f32), (x1, 1.)] {
        let end: Vec<Vec3> = arc.iter().map(|p| v(x, p.y, p.x)).collect();
        face(s.m.part(DAY), &end, Vec3::X * -out);
        let end: Vec<Vec3> = arc
            .iter()
            .map(|p| v(x + 0.05 * out, p.y + 0.12, p.x))
            .collect();
        face(s.m.part(CREAM), &end, Vec3::X * out);
        s.m.collide(v(x, CEILING + rise / 2., MID), v(0.4, rise, 2. * half));
    }
    let ribs = s.steps(13, 7, 0);
    for k in 0..ribs {
        let x = x0 + (x1 - x0) * k as f32 / (ribs - 1) as f32;
        let b = s.m.part(CREAM);
        for w in arc.windows(2) {
            let at = |p: Vec2| v(x, p.y - 0.06, p.x);
            b.prism(at(w[0]), at(w[1]), 0.09);
        }
        // A tie across the foot of every other rib.
        if k % 2 == 0 {
            let y = CEILING - 0.1;
            b.prism(v(x, y, WELL_Z[0]), v(x, y, WELL_Z[1]), 0.12);
        }
    }
}

/// The footbridge of turquoise glass across the well at the second floor.
fn bridge(s: &mut Site) {
    let y = FLOORS[2];
    let (x, z) = ([111.4, 113.6], WELL_Z);
    let m = &mut s.m;
    solid_box(
        m,
        TURQUOISE,
        v(x[0], y - 0.3, z[0]),
        v(x[1], y + 0.02, z[1]),
    );
    for x in x {
        solid_box(
            m,
            TURQUOISE,
            v(x - 0.05, y, z[0]),
            v(x + 0.05, y + 1.1, z[1]),
        );
        deco_box(
            m,
            METAL,
            v(x - 0.08, y + 1.1, z[0]),
            v(x + 0.08, y + 1.18, z[1]),
        );
    }
}

/// What stands in the hall.
fn engines(s: &mut Site) {
    let y = FLOORS[0];
    mill_engine(s, v(105.5, y, MID));
    for (x, z, c) in [
        (124., MID - 9.6, [52, 84, 62]),
        (98., MID - 9.6, [58, 60, 64]),
        (124., MID + 9.6, [58, 60, 64]),
        (98., MID + 9.6, [92, 48, 40]),
    ] {
        beam_engine(s, v(x, y, z), c);
    }
    for (k, y) in FLOORS[1..].iter().enumerate() {
        for side in [-1., 1.] {
            cases(
                s,
                [96., 130.],
                MID + side * 10.6,
                *y,
                3 * k + if side > 0. { 1 } else { 0 },
            );
        }
    }
}

fn doors(m: &mut Model) {
    let gaps = DOORS.map(|z| [z - DOOR_HALF, z + DOOR_HALF, DOOR_TOP]);
    m.hang_doors(
        crate::doors::BRONZE,
        false,
        &gaps,
        [FACE - 1., -1.],
        FLOORS[0],
    );
}

/// The hall's lamps: a row along each gallery on every floor, and three high over the well.
fn lamps(m: &mut Model) {
    let g = 0.12;
    let room = [
        v(HALL_X[0] - g, FLOORS[0] - g, HALL_Z[0] - g),
        v(HALL_X[1] + g, VAULT, HALL_Z[1] + g),
    ];
    // Dimmed, or the cream walls would burn out to white.
    let warm = Vec3::new(0.52, 0.44, 0.34);
    for (k, y) in FLOORS.into_iter().enumerate() {
        for side in [-1., 1.] {
            for x in [97., 112.5, 128.] {
                m.light_in(warm, v(x, y + 4.6, MID + side * 8.), 7., room);
            }
        }
        if k > 0 {
            for x in [88.5, 136.] {
                m.light_in(warm, v(x, y + 4.6, MID), 6., room);
            }
        }
    }
    for x in [100., 125.] {
        let day = Vec3::new(0.5, 0.56, 0.62);
        m.light_in(day, v(x, 24., MID), 9., room);
    }
    let lobby = [
        v(HALL_X[1] - g, FLOORS[0] - g, HALL_Z[0]),
        v(FACE, DOOR_TOP + g, HALL_Z[1]),
    ];
    m.light(v(141., 4.2, MID), 5., lobby);
}
