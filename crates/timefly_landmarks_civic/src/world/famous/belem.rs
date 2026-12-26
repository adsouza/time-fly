//! Belém Tower: a keep over the Tagus with a six-sided gun bastion before it.
//!
//! Local `+z` points down to the river, a little west of south. The plan is OpenStreetMap's and
//! the height, 30 m, published.
use super::*;

const LIOZ: Colour = [232, 220, 192];
const WORN: Colour = [204, 190, 160];
const VOID: Colour = [72, 66, 58];
const CROSS: Colour = [168, 152, 120];

/// The bastion's outline, clockwise from its north-west corner.
const BASTION: [(f32, f32); 6] = [
    (-12.5, -10.6),
    (-12.5, 14.),
    (-5., 20.5),
    (4.8, 20.5),
    (12.4, 14.2),
    (12.4, -10.6),
];
const DECK: f32 = 7.;
const KEEP: [f32; 4] = [0., -13.8, 14., 13.8];
const WALK: f32 = 23.6;

pub(super) fn belem_tower(s: &mut Site) {
    s.block(WORN, [0., 1.2, 28., 43.], 0., 0.7);
    s.with_finish(Finish::Stone, |s| {
        bastion(s);
        keep(s);
    });
    // The footbridge from the bank.
    s.block(WORN, [9.6, -21., 4., 3.], 0., 3.2);
}

/// A battlement of the Order of Christ's shields along `len` metres: a round-headed slab with a
/// cross.
fn shields(s: &mut Site, wall: Wall, len: f32, y: f32) {
    let n = (len / 1.5).round() as usize;
    for u in bays(len, s.steps(n, 0, 0)) {
        let shield = Opening::new(u, 1.15, y, y + 1.5, Head::Round);
        wall.bar(
            s.m.part(LIOZ),
            [u - 0.57, u + 0.57],
            [y, y + 1.1],
            [-0.35, 0.],
        );
        wall.pane(s.m.part(LIOZ), shield, 0.02);
        let part = s.m.part(CROSS);
        wall.rib(part, [u - 0.1, u + 0.1], [y + 0.25, y + 1.15], 0.07);
        wall.rib(part, [u - 0.35, u + 0.35], [y + 0.65, y + 0.85], 0.07);
    }
    if !s.full() && s.near() {
        wall.bar(
            s.m.part(LIOZ),
            [-len / 2., len / 2.],
            [y, y + 1.2],
            [-0.35, 0.],
        );
    }
}

/// A sentry box on a corner: a corbelled drum under a ribbed dome.
fn bartizan(s: &mut Site, [x, z]: [f32; 2], y: f32, r: f32) {
    s.roundel(
        LIOZ,
        [x, z],
        &[
            (0.2, y - 1.6),
            (0.7 * r, y - 0.9),
            (r, y - 0.2),
            (r, y + 2.6),
            (1.2 * r, y + 2.8),
        ],
    );
    s.roundel(
        WORN,
        [x, z],
        &[
            (1.2 * r, y + 2.8),
            (1.02 * r, y + 3.7),
            (0.55 * r, y + 4.5),
            (0.12, y + 4.9),
            (0.1, y + 5.6),
        ],
    );
    if !s.full() {
        return;
    }
    let c = Vec2::new(x, z);
    for i in 0..4 {
        let wall = Wall::round(c, r * 0.95, TAU * i as f32 / 4., s.lod);
        wall.pane(
            s.m.part(VOID),
            Opening::new(0., 0.5, y + 0.8, y + 2.2, Head::Round),
            0.06,
        );
    }
}

fn bastion(s: &mut Site) {
    let ring = BASTION.map(Vec2::from);
    s.polygon(LIOZ, &ring, 0., DECK);
    let mid = Vec2::new(0., 3.);
    for i in 0..ring.len() {
        let [a, b] = [ring[i], ring[(i + 1) % ring.len()]];
        // The side against the keep has no battlement.
        if i == ring.len() - 1 {
            continue;
        }
        let run = b - a;
        let mut out = run.perp().normalize();
        if out.dot(0.5 * (a + b) - mid) < 0. {
            out = -out;
        }
        let wall = Wall {
            at: 0.5 * (a + b),
            out,
            lod: s.lod,
        };
        let half = 0.5 * run.length();
        if s.near() {
            for (y, h) in [(4.8, 0.35), (DECK - 0.4, 0.5)] {
                wall.rib(s.m.part(WORN), [-half, half], [y, y + h], 0.22);
            }
            for u in bays(2. * half, (half / 2.2).round() as usize) {
                let port = Opening::new(u, 1.5, 2., 3.3, Head::Flat);
                s.window([VOID, WORN], wall, port);
            }
        }
        shields(s, wall, 2. * half - 2., DECK);
    }
    for c in ring {
        let c = c + (c - mid).normalize() * 0.2;
        bartizan(s, c.into(), DECK, 1.35);
    }
    // The cloister's light well in the deck, with its balustrade and pinnacles.
    let well = [0., 2.6, 6.4, 11.8];
    let [x, z, w, d] = well;
    let deck = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
        .map(|(u, v)| Vec3::new(x + u * w, DECK + 0.04, z + v * d));
    face(s.m.part(VOID), &deck, Vec3::Y);
    for (wall, len) in Wall::sides(well, s.lod) {
        let half = 0.5 * len;
        wall.bar(
            s.m.part(LIOZ),
            [-half, half],
            [DECK + 0.9, DECK + 1.15],
            [-0.1, 0.25],
        );
        for u in bays(len, s.steps((len / 0.8) as usize, 0, 0)) {
            wall.bar(
                s.m.part(LIOZ),
                [u - 0.1, u + 0.1],
                [DECK, DECK + 0.9],
                [0., 0.18],
            );
        }
    }
    for (u, v) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
        let c = [x + u * w, z + v * d];
        s.roundel(
            LIOZ,
            c,
            &[(0.3, DECK), (0.26, DECK + 2.2), (0., DECK + 3.4)],
        );
    }
    // Our Lady of Safe Homecoming under her canopy, looking to the ships.
    s.roundel(
        LIOZ,
        [0., 9.4],
        &[
            (0.8, DECK),
            (0.6, DECK + 1.6),
            (0.4, DECK + 3.2),
            (0., DECK + 5.),
        ],
    );
}

fn keep(s: &mut Site) {
    let [x, z, w, d] = KEEP;
    s.block(LIOZ, KEEP, 0., WALK);
    for y in [DECK + 3.4, 17.4] {
        s.course(WORN, KEEP, [y, y + 0.4], 0.22);
    }
    // The battlemented walk on its corbels, and the smaller top room.
    s.block(LIOZ, [x, z, w + 1., d + 1.], WALK, WALK + 0.8);
    let top = [x, z, 11.6, 11.6];
    s.block(LIOZ, top, WALK + 0.8, 29.2);
    s.course(WORN, top, [28.7, 29.2], 0.3);
    for (wall, len) in Wall::sides([x, z, w + 1., d + 1.], s.lod) {
        shields(s, wall, len - 2.4, WALK + 0.8);
        if s.full() {
            for u in bays(len, 16) {
                wall.bar(
                    s.m.part(WORN),
                    [u - 0.2, u + 0.2],
                    [WALK - 0.8, WALK],
                    [-0.6, -0.05],
                );
            }
        }
    }
    for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        bartizan(s, [x + u * 7.3, z + v * 7.2], WALK + 0.6, 1.1);
    }
    for (wall, len) in Wall::sides(top, s.lod) {
        for u in bays(len, s.steps(7, 4, 0)) {
            // Pyramids for merlons.
            let c = wall.point(u, 0., -0.4).xz();
            crate::parts::lathe(
                s.m.part(LIOZ),
                c,
                &[(0.5, 29.2), (0.5, 29.7), (0., 31.)],
                4,
                PI / 4.,
            );
        }
        s.window(
            [VOID, WORN],
            wall,
            Opening::new(0., 1.6, 25., 27.4, Head::Round),
        );
    }
    for (i, (wall, _)) in Wall::sides(KEEP, s.lod).into_iter().enumerate() {
        if i == 0 {
            loggia(s, wall);
        } else {
            balcony(s, wall);
        }
        for u in [-3.4, 3.4] {
            for (lo, hi) in [(9., 10.6), (13., 15.4), (18.8, 21.4)] {
                if i != 0 || lo > 16. || lo < 10. {
                    s.window(
                        [VOID, WORN],
                        wall,
                        Opening::new(u, 1.1, lo, hi, Head::Round),
                    );
                }
            }
        }
        for u in [-0.75, 0.75] {
            s.window(
                [VOID, WORN],
                wall,
                Opening::new(u, 1.2, 18.6, 21.6, Head::Round),
            );
        }
    }
}

/// The river side's loggia: seven arches on corbels, a lace of stone below and a sloping roof.
fn loggia(s: &mut Site, wall: Wall) {
    const Y: f32 = 11.2;
    let c = wall.at + wall.out * 0.9;
    s.m.collide(point(c, Y + 2.6), Vec3::new(12.6, 6., 1.8));
    let part = s.m.part(LIOZ);
    wall.bar(part, [-6.3, 6.3], [Y - 0.5, Y], [0., 1.9]);
    wall.bar(part, [-6.3, 6.3], [Y, Y + 1.2], [1.6, 1.85]);
    for u in bays(12.6, 7) {
        let o = Opening::new(u, 1.4, Y + 1.2, Y + 4., Head::Round);
        wall.arch(part, o, [1.8, Y + 4.7], [1.55, 1.85]);
        wall.rib(part, [u - 0.2, u + 0.2], [Y - 1.4, Y - 0.5], 1.2);
    }
    for k in 0..=7 {
        let c = wall.point(-6.3 + 1.8 * k as f32, 0., 1.7).xz();
        column(s.0.m.part(LIOZ), c, 0.17, [Y + 1.2, Y + 3.4], s.0.lod);
    }
    let roof = [
        (-6.5, 0., 6.),
        (6.5, 0., 6.),
        (6.5, 2.1, 4.7),
        (-6.5, 2.1, 4.7),
    ]
    .map(|(u, d, y)| wall.point(u, Y + y, d));
    face(s.m.part(WORN), &roof, Vec3::Y);
    let dark = Opening::new(0., 11.6, Y, Y + 4.4, Head::Flat);
    wall.pane(s.m.part(VOID), dark, 0.05);
    for (u, v) in [(-6.3, -1.), (6.3, 1.)] {
        let end =
            [(0., 0.), (1.85, 0.), (1.85, 4.7), (0., 6.)].map(|(d, y)| wall.point(u, Y + y, d));
        let along = wall.point(v, 0., 0.) - wall.point(0., 0., 0.);
        face(s.m.part(LIOZ), &end, along);
    }
}

/// A box balcony of two arches on the keep's other sides.
fn balcony(s: &mut Site, wall: Wall) {
    const Y: f32 = 12.;
    let part = s.m.part(LIOZ);
    wall.bar(part, [-1.7, 1.7], [Y - 0.4, Y + 1.1], [0., 1.3]);
    wall.bar(part, [-1.9, 1.9], [Y + 3.6, Y + 4.2], [0., 1.5]);
    for u in [-1.6, 0., 1.6] {
        wall.bar(part, [u - 0.12, u + 0.12], [Y + 1.1, Y + 3.6], [1., 1.25]);
        wall.rib(part, [u - 0.2, u + 0.2], [Y - 1.2, Y - 0.4], 0.8);
    }
    wall.pane(
        s.m.part(VOID),
        Opening::new(0., 3., Y, Y + 3.6, Head::Flat),
        0.06,
    );
}
