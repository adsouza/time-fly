//! The two colonnades that curve away from the rotunda between the lagoon and the hall: one line
//! of columns under a beam, and at every turn a cluster of columns that carries a great box with
//! women weeping over its corners.
use super::order::{Pose, column, urn, woman};
use super::*;
use crate::world::facade::Wall;

/// The underside of the beam, its top, and the rim of the boxes. The women's heads are at 21.4 m.
const SOFFIT: f32 = 14.3;
const BEAM: f32 = 17.42;
const RIM: f32 = 20.7;
/// The bearing of the straight wings' cross axis.
const SKEW: f32 = -0.147;

/// Four columns in a rectangle under a box: its middle and bearing (degrees), on the curve.
type Small = ([f32; 2], f32);

/// Two such rectangles set corner to corner over a solid core.
struct Double {
    at: [f32; 2],
    /// Where a second line of columns meets it at a right angle.
    turning: bool,
    mirrored: bool,
    /// Turned end for end.
    about: bool,
    /// It and the bit of beam beside it stand alone, past the colonnade's end.
    pylon: bool,
}

struct Side {
    small: [Small; 3],
    double: [Double; 4],
    /// The beams' lines. Columns stand under every point marked so.
    beams: &'static [&'static [([f32; 2], bool)]],
}

const NORTH: Side = Side {
    small: [
        ([-28.22, -68.], 36.9),
        ([-38.81, -48.99], 23.2),
        ([-44.99, -28.06], 9.5),
    ],
    double: [
        Double {
            at: [1.66, -111.66],
            turning: false,
            mirrored: false,
            about: false,
            pylon: false,
        },
        Double {
            at: [-14.32, -109.23],
            turning: false,
            mirrored: true,
            about: true,
            pylon: true,
        },
        Double {
            at: [5.64, -83.86],
            turning: false,
            mirrored: true,
            about: false,
            pylon: false,
        },
        Double {
            at: [-9.84, -81.36],
            turning: true,
            mirrored: false,
            about: false,
            pylon: false,
        },
    ],
    beams: &[
        &[
            ([1.66, -111.66], false),
            ([2.56, -106.], true),
            ([2.96, -101.84], true),
            ([3.6, -97.68], true),
            ([4.16, -93.52], true),
            ([4.64, -89.36], true),
            ([5.64, -83.86], false),
        ],
        &[
            ([5.64, -83.86], false),
            ([0.1, -83.], true),
            ([-4.3, -82.2], true),
            ([-9.84, -81.36], false),
        ],
        &[
            ([-9.84, -81.36], false),
            ([-15.25, -80.4], true),
            ([-18.88, -77.36], true),
            ([-22.72, -74.24], true),
            ([-26.2, -70.7], true),
            ([-28.22, -68.], false),
            ([-30.28, -65.3], true),
            ([-32.96, -60.96], true),
            ([-35.28, -56.48], true),
            ([-37.5, -52.2], true),
            ([-38.81, -48.99], false),
            ([-40.1, -46.], true),
            ([-41.84, -41.12], true),
            ([-43.2, -36.32], true),
            ([-44.3, -31.5], true),
            ([-44.99, -28.06], false),
        ],
        &[
            ([-9.84, -81.36], false),
            ([-10.6, -87.], true),
            ([-10.8, -88.3], false),
        ],
        &[
            ([-14.32, -109.23], false),
            ([-13.33, -103.6], true),
            ([-13.1, -102.3], false),
        ],
    ],
};

const SOUTH: Side = Side {
    small: [
        ([-35.06, 33.82], 151.9),
        ([-22.82, 51.79], -42.5),
        ([-6.79, 66.47], -54.5),
    ],
    double: [
        Double {
            at: [30.47, 70.88],
            turning: false,
            mirrored: false,
            about: false,
            pylon: false,
        },
        Double {
            at: [14.91, 73.42],
            turning: true,
            mirrored: true,
            about: false,
            pylon: false,
        },
        Double {
            at: [35.25, 98.52],
            turning: false,
            mirrored: true,
            about: false,
            pylon: false,
        },
        Double {
            at: [19.12, 101.05],
            turning: false,
            mirrored: false,
            about: true,
            pylon: true,
        },
    ],
    beams: &[
        &[
            ([-35.06, 33.82], false),
            ([-33.4, 36.7], true),
            ([-30.88, 41.12], true),
            ([-28., 45.2], true),
            ([-25., 49.1], true),
            ([-22.82, 51.79], false),
            ([-20.6, 54.4], true),
            ([-17.04, 57.92], true),
            ([-13.28, 61.36], true),
            ([-9.6, 64.3], true),
            ([-6.79, 66.47], false),
            ([-3.7, 68.2], true),
            ([0.4, 70.72], true),
            ([5.12, 72.48], true),
            ([9.3, 74.], true),
            ([14.91, 73.42], false),
        ],
        &[
            ([14.91, 73.42], false),
            ([20.5, 72.6], true),
            ([24.9, 71.7], true),
            ([30.47, 70.88], false),
        ],
        &[
            ([30.47, 70.88], false),
            ([31.12, 76.4], true),
            ([32., 80.56], true),
            ([32.8, 84.72], true),
            ([33.52, 88.88], true),
            ([34.32, 92.88], true),
            ([35.25, 98.52], false),
        ],
        &[
            ([14.91, 73.42], false),
            ([15.9, 78.9], true),
            ([16.1, 80.2], false),
        ],
        &[
            ([19.12, 101.05], false),
            ([18.24, 95.5], true),
            ([18., 94.2], false),
        ],
    ],
};

/// The lines of the two curves, up to the double clusters at their far ends.
#[cfg(test)]
pub(super) fn curves() -> [Vec<Vec2>; 2] {
    let line = |side: Side, i: usize| -> Vec<Vec2> {
        let inner = |&&(p, _): &&([f32; 2], bool)| {
            side.double
                .iter()
                .all(|d| Vec2::from(d.at).distance(p.into()) > 1.)
        };
        side.beams[i]
            .iter()
            .filter(inner)
            .map(|&(p, _)| p.into())
            .collect()
    };
    [line(NORTH, 2), line(SOUTH, 0)]
}

pub(super) fn draw(s: &mut Site, paint: &Paint, north: bool) {
    let side = if north { NORTH } else { SOUTH };
    let whole = paint.age != Age::Rebuilt;
    for (i, line) in side.beams.iter().enumerate() {
        if i < 4 || whole {
            beam(s, paint, line, i == 2 || (i == 0 && !north));
        }
    }
    for (k, (at, bearing)) in side.small.into_iter().enumerate() {
        let near_rotunda = k == if north { 2 } else { 0 };
        s.placed(at.into(), bearing.to_radians(), |s| {
            small(s, paint, k);
        });
        if near_rotunda {
            link(s, at.into());
        }
    }
    for (k, double) in side.double.into_iter().enumerate() {
        if !double.pylon || whole {
            s.placed(double.at.into(), SKEW, |s| cluster(s, paint, &double, k));
        }
    }
}

/// The paving from the end of a colonnade to the rotunda.
fn link(s: &mut Site, from: Vec2) {
    let to = v2(-34., if from.y < 0. { -14. } else { 12. });
    s.polygon(PAVING, &band(&[from, to], 3.), 0., FLOOR);
}

/// The columns under a beam, the beam, and the walk beneath.
fn beam(s: &mut Site, paint: &Paint, line: &[([f32; 2], bool)], curved: bool) {
    let way: Vec<Vec2> = line.iter().map(|&(p, _)| p.into()).collect();
    // The curve's paving in short pieces, whose boxes keep to its line.
    if curved {
        for piece in way.windows(2) {
            s.polygon(PAVING, &band(piece, 3.6), 0., FLOOR);
        }
    } else {
        s.polygon(PAVING, &band(&way, 3.6), 0., FLOOR);
    }
    let colours = [paint.pillar, paint.trim];
    for &(at, stands) in line {
        if stands {
            column(s, colours, at.into(), 0.78, [FLOOR, up(SOFFIT)]);
        }
    }
    let b = s.m.part(paint.wall);
    crate::parts::prism(b, &band(&way, 0.98), up(SOFFIT), up(16.4), true);
    let b = s.m.part(paint.trim);
    for (half, lo, hi) in [(1.1, 15.3, 15.6), (1.3, 16.4, 16.75), (1.72, 16.75, BEAM)] {
        crate::parts::prism(b, &band(&way, half), up(lo), up(hi), true);
    }
    for w in way.windows(2) {
        beam_box(s, [w[0], w[1]], 2.6, [up(SOFFIT), up(BEAM)]);
        if s.full() {
            keys(s, paint, [w[0], w[1]]);
        }
    }
}

/// A Greek key along both faces of a beam, and the blocks under its cornice.
fn keys(s: &mut Site, paint: &Paint, [p, q]: [Vec2; 2]) {
    let long = p.distance(q);
    let n = (long / 1.25) as usize;
    let out = (q - p).normalize().perp();
    for side in [out, -out] {
        let wall = Wall {
            at: (p + q) / 2. + side * 0.98,
            out: side,
            lod: s.lod,
        };
        for u in crate::world::facade::bays(long - 0.6, n) {
            let flat = |b: &mut crate::geometry::Builder, u0: f32, u1: f32, y0: f32, y1: f32| {
                let on = |u: f32, y: f32| wall.point(u, up(y), 0.03);
                let quad = [on(u0, y0), on(u1, y0), on(u1, y1), on(u0, y1)];
                face(b, &quad, point(side, 0.));
            };
            let b = s.m.part(paint.panel);
            flat(b, u - 0.5, u + 0.4, 15.02, 15.12);
            flat(b, u - 0.5, u - 0.4, 14.5, 15.02);
            flat(b, u - 0.4, u + 0.1, 14.5, 14.6);
            flat(b, u, u + 0.1, 14.6, 14.85);
            flat(b, u + 0.3, u + 0.4, 14.5, 15.02);
            let b = s.m.part(paint.trim);
            wall.rib(b, [u - 0.22, u + 0.22], [up(16.1), up(16.4)], 0.5);
        }
    }
}

/// The beam and the box that a cluster of columns carries, its outline `ring`, with a woman bowed
/// over each of the `mourners`.
fn chest(s: &mut Site, paint: &Paint, ring: &[Vec2], mourners: &[Vec2], first: usize) {
    let b = s.m.part(paint.wall);
    crate::parts::prism(b, &grown(ring, -0.45), up(SOFFIT), up(16.4), true);
    let body = grown(ring, -0.85);
    crate::parts::prism(b, &body, up(BEAM), up(RIM) - 0.3, false);
    courses(
        s,
        paint.trim,
        ring,
        &[
            [-0.33, up(15.3), up(15.6)],
            [-0.2, up(16.4), up(16.75)],
            [0., up(16.75), up(BEAM)],
            [-0.7, up(BEAM), up(17.75)],
            [-0.7, up(RIM) - 0.45, up(RIM)],
        ],
    );
    if s.near() {
        for i in 0..body.len() {
            let (p, q) = (body[i], body[(i + 1) % body.len()]);
            panel(s, paint, [p, q], ring);
        }
    }
    for (k, &corner) in mourners.iter().enumerate() {
        if paint.lost(first + k) {
            continue;
        }
        let middle = mourners.iter().sum::<Vec2>() / mourners.len() as f32;
        let inward = (middle - corner).normalize();
        let at = point(corner + inward * 0.55, up(BEAM));
        woman(s, paint.figure, at, inward.to_angle(), 4., Pose::Weeping);
    }
}

/// A sunk panel on the face of a box from `p` to `q`.
fn panel(s: &mut Site, paint: &Paint, [p, q]: [Vec2; 2], ring: &[Vec2]) {
    let long = p.distance(q);
    if long < 2.4 {
        return;
    }
    let middle = ring.iter().sum::<Vec2>() / ring.len() as f32;
    let mut out = (q - p).normalize().perp();
    if out.dot((p + q) / 2. - middle) < 0. {
        out = -out;
    }
    let wall = Wall {
        at: (p + q) / 2.,
        out,
        lod: s.lod,
    };
    let half = long / 2. - 0.85;
    let b = s.m.part(paint.panel);
    wall.rib(b, [-half, half], [up(18.1), up(19.9)], 0.04);
}

/// Four columns and their box; its long side lies along `+x`, across the walk.
fn small(s: &mut Site, paint: &Paint, k: usize) {
    let ring = corners([-3.57, 3.57, -2.77, 2.77]);
    s.block(PAVING, [0., 0., 7.6, 6.4], 0., FLOOR);
    for (x, z) in [(-2.35, -1.4), (2.35, -1.4), (2.35, 1.4), (-2.35, 1.4)] {
        let colours = [paint.pillar, paint.trim];
        column(s, colours, v2(x, z), 0.78, [FLOOR, up(SOFFIT)]);
    }
    chest(s, paint, &ring, &ring, 4 * k);
    s.m.collide(
        v(0., up((SOFFIT + BEAM) / 2.), 0.),
        v(6.6, BEAM - SOFFIT, 5.),
    );
    s.m.collide(v(0., up((BEAM + RIM) / 2.), 0.), v(5.7, RIM - BEAM, 4.1));
}

/// A double cluster, its walk along `z`.
fn cluster(s: &mut Site, paint: &Paint, double: &Double, k: usize) {
    let [h, d, ox, oz] = if double.turning {
        [2.73, 3.1, 1.35, 1.07]
    } else {
        [2.65, 2.87, 1.55, 1.45]
    };
    let (turn, flip) = (
        if double.about { -1. } else { 1. },
        if double.mirrored { -1. } else { 1. },
    );
    let put = |x: f32, z: f32| v2(x * turn, z * turn * flip);
    let span = |[x0, x1, z0, z1]: [f32; 4]| {
        let (a, b) = (put(x0, z0), put(x1, z1));
        let (lo, hi) = (a.min(b), a.max(b));
        [lo.x, hi.x, lo.y, hi.y]
    };
    let halves = [
        [-ox - h, -ox + h, -oz - d, -oz + d],
        [ox - h, ox + h, oz - d, oz + d],
    ];
    let [a, b] = halves;
    let ring = [
        (a[0], a[2]),
        (a[1], a[2]),
        (a[1], b[2]),
        (b[1], b[2]),
        (b[1], b[3]),
        (b[0], b[3]),
        (b[0], a[3]),
        (a[0], a[3]),
    ]
    .map(|(x, z)| put(x, z));
    let mourners = [0, 1, 3, 4, 5, 7].map(|i| ring[i]);
    s.polygon(PAVING, &grown(&ring, 0.6), 0., FLOOR);
    let (core, posts): (&[[f32; 4]], &[(f32, f32)]) = if double.turning {
        (
            &[[-1.5, 1.1, -3.9, 2.1], [-3.1, 3.5, -1.6, 2.1]],
            &[(-3.2, -2.9), (0.4, 3.5), (3.1, 3.5)],
        )
    } else {
        (
            &[[-1.1, 1.9, -2.1, 4.]],
            &[
                (-3.2, -3.5),
                (-0.1, -3.6),
                (-3.3, 0.),
                (3.4, -0.3),
                (3.3, 3.3),
            ],
        )
    };
    for &part in core {
        let sides = corners(span(part));
        s.block(paint.wall, rect(span(part)), 0., up(SOFFIT));
        courses(
            s,
            paint.trim,
            &sides,
            &[
                [0.14, FLOOR, up(1.)],
                [0.06, up(1.), up(1.2)],
                [0.1, up(12.6), up(13.)],
                [0.2, up(13.7), up(SOFFIT)],
            ],
        );
        if s.near() {
            pilasters(s, paint, span(part));
        }
    }
    for &(x, z) in posts {
        let colours = [paint.pillar, paint.trim];
        column(s, colours, put(x, z), 0.78, [FLOOR, up(SOFFIT)]);
    }
    chest(s, paint, &ring, &mourners, 12 + 6 * k);
    for half in halves {
        let [x, z, w, l] = rect(span(half));
        let (beam, body) = (up((SOFFIT + BEAM) / 2.), up((BEAM + RIM) / 2.));
        s.m.collide(v(x, beam, z), v(w - 0.6, BEAM - SOFFIT, l - 0.6));
        s.m.collide(v(x, body, z), v(w - 1.5, RIM - BEAM, l - 1.5));
    }
    if double.pylon && s.near() {
        let foot = put(-0.2, -7.6);
        urn(s, paint.trim, foot, 0.7, FLOOR, 2.6);
    }
}

/// Fluted pilasters at the corners of a cluster's core.
fn pilasters(s: &mut Site, paint: &Paint, [x0, x1, z0, z1]: [f32; 4]) {
    let lod = s.lod;
    for (wall, long) in Wall::sides(rect([x0, x1, z0, z1]), lod) {
        let u = long / 2. - 0.55;
        for u in [-u, u] {
            let b = s.m.part(paint.pillar);
            for f in [-0.36, -0.12, 0.12, 0.36] {
                wall.rib(b, [u + f - 0.08, u + f + 0.08], [up(1.2), up(12.6)], 0.09);
            }
        }
        if long > 3.4 {
            let b = s.m.part(paint.panel);
            let half = long / 2. - 1.3;
            wall.rib(b, [-half, half], [up(2.), up(11.8)], 0.03);
        }
    }
}
