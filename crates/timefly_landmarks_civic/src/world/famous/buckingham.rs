//! Buckingham Palace: four ranges round a quadrangle, Aston Webb's Portland stone front toward
//! the Mall and the Music Room's bow toward the garden.
//!
//! Local `+z` faces the Mall (north-east) and `+x` runs along the front (north-west). The front
//! is 108 m long and the palace 120 m deep and 24 m high; the plan is OpenStreetMap's.
use super::*;

const PORTLAND: Colour = [226, 220, 203];
const TRIM: Colour = [238, 234, 220];
const BATH: Colour = [214, 192, 150];
const CAEN: Colour = [222, 200, 158];
const PANE: Colour = [64, 74, 84];
const SLATE: Colour = [92, 98, 106];
const GRAVEL: Colour = [196, 164, 132];
const GILT: Colour = [214, 172, 80];
const FLAG: Colour = [188, 40, 44];

/// The east range, the Mall side: `[x, z, w, d]`.
const FRONT: [f32; 4] = [0., 51.4, 107.6, 23.6];

pub(super) fn buckingham_palace(s: &mut Site) {
    s.block(GRAVEL, [0., 0., 108.4, 128.], 0., 0.6);
    front(s);
    // The side ranges and the state rooms' range round the quadrangle.
    for side in [-1., 1.] {
        range(s, BATH, [side * 47., 9.2, 13.8, 61.], 18.4);
    }
    garden_front(s);
    // The Grand Entrance's portico across the quadrangle.
    portico(s, BATH, Wall::new([0., -19.4], [0., 1.], s.lod), 20., 4.6);
    s.rod(
        TRIM,
        Vec3::new(0., 24., 51.4),
        Vec3::new(0., 36., 51.4),
        0.16,
    );
    if s.near() {
        let y = [32.6, 35.8].map(|y| Vec3::new(0., y, 51.4));
        let fly = y.map(|p| p + Vec3::new(5., -0.4, 1.4));
        let part = s.m.part(FLAG);
        for out in [Vec3::Z, Vec3::NEG_Z] {
            face(part, &[y[0], fly[0], fly[1], y[1]], out);
        }
    }
}

/// A range of three storeys: a channelled ground floor, tall windows over it and a balustrade.
fn range(s: &mut Site, stone: Colour, body: [f32; 4], h: f32) {
    let [x, z, w, d] = body;
    s.block(stone, body, 0., h);
    s.hipped(SLATE, [x, z, w - 3., d - 3.], [h, h + 2.6]);
    s.course(TRIM, body, [0.32 * h, 0.35 * h], 0.35);
    s.course(TRIM, body, [h - 1., h], 0.7);
    s.course(TRIM, [x, z, w - 0.2, d - 0.2], [h, h + 1.1], 0.);
    let rows = [
        (0.07 * h, 0.24 * h, Head::Flat),
        (0.4 * h, 0.62 * h, Head::Flat),
        (0.72 * h, 0.88 * h, Head::Flat),
    ];
    s.windows([PANE, TRIM], body, &rows, [4.3, 1.6]);
}

/// Four giant columns `w` metres apart over all, under an entablature and a pediment, `depth`
/// off `wall`.
fn portico(s: &mut Site, stone: Colour, wall: Wall, w: f32, depth: f32) {
    let c = wall.at + wall.out * depth * 0.5;
    let across = wall.out.x.abs() > 0.5;
    let rect = |w: f32, d: f32| {
        if across {
            [c.x, c.y, d, w]
        } else {
            [c.x, c.y, w, d]
        }
    };
    s.block(stone, rect(w, depth), 0., 6.4);
    s.block(stone, rect(w, depth), 18., 20.4);
    let front = Wall {
        at: wall.at + wall.out * depth,
        ..wall
    };
    s.gabled(SLATE, rect(w, depth), [20.4, 20.6]);
    front.gable(s.m.part(TRIM), [0., w + 0.8], [20.4, 0.19 * w], 0.3);
    for u in bays(w + 2., 4) {
        let p = front.point(0.86 * u, 0., -0.8).xz();
        s.turn(
            TRIM,
            p.into(),
            &[
                (0.85, 6.4),
                (0.7, 7.),
                (0.6, 17.2),
                (0.95, 17.4),
                (0.95, 18.),
            ],
        );
    }
    if s.near() {
        for u in bays(w - 2., 3) {
            let arch = Opening::new(u, 2.8, 0.6, 5.2, Head::Round);
            front.pane(s.m.part(PANE), arch, 0.08);
            front.frame(s.m.part(TRIM), arch, 0.4, 0.2);
        }
    }
}

/// The Mall front: a middle and two end pavilions with giant columns and pediments, pilasters
/// between, and the balcony. Edward Blore's front of 1850 stood here in soft Caen stone.
fn front(s: &mut Site) {
    let old = s.phase == Some("blore");
    let stone = if old { CAEN } else { PORTLAND };
    range(s, stone, FRONT, 21.);
    let wall = Wall::new([0., FRONT[1] + FRONT[3] / 2.], [0., 1.], s.lod);
    for (u, w) in [(0., 19.), (-46.6, 14.), (46.6, 14.)] {
        let own = Wall {
            at: wall.at + Vec2::X * u,
            ..wall
        };
        s.block(stone, [u, wall.at.y - 5., w, 10.], 20., 22.2);
        if old {
            // Blore's tall attics, with statues over the middle.
            s.block(stone, [u, wall.at.y - 0.4, w, 1.6], 0., 23.4);
            continue;
        }
        portico(s, stone, own, w, 1.4);
    }
    if s.full() {
        for k in 0..=17 {
            let u = -38. + 76. * k as f32 / 17.;
            if u.abs() > 10. {
                wall.rib(s.m.part(TRIM), [u - 0.45, u + 0.45], [7.4, 20.], 0.35);
            }
        }
        balusters(s, wall, 107.6, 22.1);
    }
    // The balcony over the middle arch.
    let part = s.m.part(TRIM);
    wall.bar(part, [-6.6, 6.6], [6.7, 7.1], [0., 3.6]);
    wall.bar(part, [-6.6, 6.6], [8., 8.25], [3.3, 3.6]);
    s.m.collide(
        point(wall.at + Vec2::Y * 1.8, 7.4),
        Vec3::new(13.2, 1.7, 3.6),
    );
    if s.near() {
        for u in bays(13., s.steps(26, 10, 0)) {
            wall.bar(s.m.part(TRIM), [u - 0.1, u + 0.1], [7.1, 8.], [3.35, 3.55]);
        }
        // The quadrangle's archway gates.
        let gate = Opening::new(0., 2.4, 0.6, 4.4, Head::Round);
        wall.pane(s.m.part(GILT), gate, 1.55);
    }
}

/// Balusters under a rail along the roof's edge.
fn balusters(s: &mut Site, wall: Wall, len: f32, y: f32) {
    for u in bays(len, (len / 1.4) as usize) {
        wall.bar(
            s.m.part(TRIM),
            [u - 0.16, u + 0.16],
            [y, y + 0.9],
            [-0.5, -0.2],
        );
    }
    let half = 0.5 * len;
    wall.bar(
        s.m.part(TRIM),
        [-half, half],
        [y + 0.9, y + 1.15],
        [-0.6, -0.1],
    );
}

/// John Nash's garden front: the state rooms with the Music Room's domed bow in the middle, and
/// lower wings.
fn garden_front(s: &mut Site) {
    range(s, BATH, [0., -38.4, 56., 34.], 21.);
    for side in [-1., 1.] {
        range(s, BATH, [side * 40.4, -37., 25., 30.], 17.);
        s.block(BATH, [side * 25., -55.8, 7., 1.6], 0., 22.6);
        let wall = Wall::new([side * 40.4, -52.], [0., -1.], s.lod);
        for u in bays(24., s.steps(6, 6, 0)) {
            let c = wall.point(u, 0., 1.2).xz();
            column(s.0.m.part(TRIM), c, 0.4, [0.6, 6.4], s.0.lod);
        }
        s.block(TRIM, [side * 40.4, -53., 25., 2.4], 6.4, 7.2);
    }
    let c = [0., -55.6];
    s.turn(
        BATH,
        c,
        &[
            (7.4, 0.),
            (7.4, 6.6),
            (7., 6.7),
            (7., 20.4),
            (7.6, 20.6),
            (7.6, 21.6),
        ],
    );
    s.dome_on(SLATE, c, 21.6, 6.6, 3.);
    if !s.near() {
        return;
    }
    let mut m = Model::default();
    let lod = s.lod;
    for k in 0..5 {
        let a = -PI * (0.1 + 0.2 * k as f32);
        let wall = Wall::round(Vec2::ZERO, 7., a, lod);
        for (lo, hi) in [(8., 12.6), (14.6, 17.6)] {
            wall.pane(m.part(PANE), Opening::new(0., 2., lo, hi, Head::Flat), 0.1);
        }
        let low = Wall::round(Vec2::ZERO, 7.4, a, lod);
        low.pane(
            m.part(PANE),
            Opening::new(0., 2., 1.2, 5.2, Head::Flat),
            0.1,
        );
    }
    for k in 0..6 {
        let post = Vec2::from_angle(-PI * (0.2 * k as f32)) * 7.5;
        column(m.part(TRIM), post, 0.5, [6.8, 20.4], lod);
    }
    s.m.extend_placed(m, c.into(), 0.);
}
