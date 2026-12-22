//! What closes Hagia Sophia overhead between its domes: the pendentives from the crossing's
//! square to the main dome's circle, the walls over the semi-domes' open rims, and the flat
//! vaults in the corners round the semi-domes and exedrae. Without them the sky shows through
//! when the fly looks up.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use super::{FLOOR_Y, LEAD, box_part, box_solid};
use crate::models::Model;
use crate::parts::{face, prism, prism_colliders_in_rows, slab};
use crate::prelude::*;

/// Where the main dome springs, and its inner radius and sides there at full detail.
const DOME_Y: f32 = 40.0;
const DOME_R: f32 = 15.8;
const DOME_SEGS: f32 = 24.0;
/// The crossing's square, just inside its walls, and how far along a wall its corner piers
/// stand.
const WALL: f32 = 15.9;
const PIER: f32 = 13.45;
/// The two great semi-domes: where their open rims stand along the nave, their inner radius,
/// springing and height within.
pub(super) const SEMI_X: [f32; 2] = [-17.7, 19.3];
const SEMI_R: f32 = 15.0;
const SEMI_Y: f32 = 23.0;
const SEMI_RISE: f32 = 14.95;
/// The exedrae's centres off the axes, outer radius and springing.
const EXEDRA: Vec2 = Vec2::new(27.2, 13.0);
const EXEDRA_R: f32 = 5.6;
const EXEDRA_Y: f32 = 29.0;
/// The flat vaults: their underside, crown and lead.
const VAULT_Y: [f32; 3] = [22.4, 24.2, 24.4];
/// The galleries' roofs begin here either side of the nave.
const GALLERY_Z: f32 = 18.1;

/// The height of the great arches round the crossing, `t` m along from the middle: they follow
/// the semi-domes' rims.
fn arch_y(t: f32) -> f32 {
    SEMI_Y + SEMI_RISE * (1.0 - (t / SEMI_R).powi(2)).max(0.0).sqrt()
}

/// The four pendentives, from the great arches and piers up to the main dome's foot, and the
/// lead over the corners outside the drum. None stand where the dome has fallen.
pub(super) fn pendentives(m: &mut Model, inner_c: [u8; 3], breached: impl Fn(f32) -> bool) {
    let corner = (PIER / WALL).atan();
    let side = TAU / DOME_SEGS;
    // One quadrant's bearings: the dome's own sides, and the corners of the piers.
    let bearings = [
        0.0,
        side,
        2.0 * side,
        corner,
        FRAC_PI_4,
        FRAC_PI_2 - corner,
        4.0 * side,
        5.0 * side,
        FRAC_PI_2,
    ];
    // The lower edge's radius and height at a bearing, on the square cut by its piers.
    let foot = |t: f32| {
        let (sin, cos) = (t % FRAC_PI_2).sin_cos();
        let (far, near) = (sin.max(cos), sin.min(cos));
        let r = WALL / far;
        if r * near <= PIER + 1e-3 {
            (r, arch_y(r * near))
        } else {
            (PIER / near, arch_y(PIER))
        }
    };
    // The dome's foot is a polygon: its flat sides stand a little inside the circle.
    let head = |t: f32| DOME_R * (side / 2.0).cos() / ((t.rem_euclid(side)) - side / 2.0).cos();
    // Between them they lie on the sphere through the piers' corners, which all but meets the
    // dome's foot, and leave it only to reach the walls.
    let sphere = |y: f32| {
        let rise = y - arch_y(PIER);
        (2.0 * PIER * PIER - rise * rise).sqrt()
    };
    const ROWS: usize = 5;
    let at = |t: f32, row: usize| {
        let s = row as f32 / ROWS as f32;
        let (r0, y0) = foot(t);
        let y = y0 + (DOME_Y - y0) * s;
        let r = sphere(y)
            + (r0 - sphere(y0)) * (1.0 - s).powi(3)
            + (head(t) - sphere(DOME_Y)) * s.powi(3);
        Vec3::new(r * t.cos(), y, r * t.sin())
    };
    for quarter in 0..4 {
        let start = quarter as f32 * FRAC_PI_2;
        for w in bearings.windows(2) {
            // Kept a hair inside the quadrant, whose end is the next one's start.
            let (a, b) = (start + w[0] + 1e-5, start + w[1] - 1e-5);
            let mid = (a + b) / 2.0;
            if breached(mid) {
                continue;
            }
            for row in 0..ROWS {
                let q = [at(a, row), at(b, row), at(b, row + 1), at(a, row + 1)];
                let inward = Vec3::new(-mid.cos(), -0.5, -mid.sin());
                face(m.part(inner_c), &[q[0], q[1], q[2]], inward);
                face(m.part(inner_c), &[q[0], q[2], q[3]], inward);
            }
            let edge = |t: f32, r: f32| Vec2::from_angle(t) * r;
            let square = |t: f32| 17.6 / t.cos().abs().max(t.sin().abs());
            prism(
                m.part(LEAD),
                &[
                    edge(a, 17.0),
                    edge(a, square(a)),
                    edge(b, square(b)),
                    edge(b, 17.0),
                ],
                DOME_Y - 0.1,
                DOME_Y + 0.4,
                true,
            );
        }
    }
}

/// The walls over the semi-domes' rims, up to the frame that carries the main dome.
pub(super) fn great_arches(m: &mut Model, wall_c: [u8; 3]) {
    const TOP: f32 = 36.1;
    const STRIPS: usize = 16;
    for x in [[-19.4, -16.02], [16.02, 19.5]] {
        for i in 0..STRIPS {
            let z = |i: usize| (i as f32 / STRIPS as f32 * 2.0 - 1.0) * SEMI_R;
            let (z0, z1) = (z(i), z(i + 1));
            let (y0, y1) = (arch_y(z0), arch_y(z1));
            if y0.min(y1) >= TOP {
                continue;
            }
            let (y0, y1) = (y0.min(TOP - 0.02), y1.min(TOP - 0.02));
            let poly = [
                Vec2::new(z0, y0),
                Vec2::new(z1, y1),
                Vec2::new(z1, TOP),
                Vec2::new(z0, TOP),
            ];
            slab(m.part(wall_c), x[0], x[1], &poly);
            let low = y0.max(y1);
            m.collide(
                Vec3::new((x[0] + x[1]) / 2.0, (low + TOP) / 2.0, (z0 + z1) / 2.0),
                Vec3::new(x[1] - x[0], TOP - low, z1 - z0),
            );
        }
    }
}

/// A flat vault over an outline, leaded above.
fn vault(m: &mut Model, inner_c: [u8; 3], outline: &[Vec2]) {
    let [under, crown, lead] = VAULT_Y;
    prism(m.part(inner_c), outline, under, crown, true);
    prism(m.part(LEAD), outline, crown, lead, false);
    prism_colliders_in_rows(m, outline, under, lead, 2);
}

/// The four exedrae: each one's centre, and the bearing it bulges towards, straight away from
/// the middle of the semi-dome it opens into.
pub(super) fn exedrae() -> [(Vec2, f32); 4] {
    [(0, -1.0), (0, 1.0), (1, -1.0), (1, 1.0)].map(|(end, side)| {
        let along = if end == 0 { -EXEDRA.x } else { EXEDRA.x };
        let centre = Vec2::new(along, EXEDRA.y * side);
        (centre, (centre - Vec2::new(SEMI_X[end], 0.0)).to_angle())
    })
}

/// The flat vaults round the semi-domes, out to the galleries, narthex and apse.
pub(super) fn corner_vaults(m: &mut Model, inner_c: [u8; 3]) {
    const STRIP_M: f32 = 0.8;
    for (centre, bearing) in exedrae() {
        // Worked out for the corner where both axes run up, then turned to each of the four.
        let sign = Vec2::new(centre.x.signum(), centre.y.signum());
        let out = Vec2::from_angle(bearing) * sign;
        let (rim, end) = if sign.x < 0.0 {
            (-SEMI_X[0], 36.3)
        } else {
            (SEMI_X[1], 34.5)
        };
        // Within the semi-dome's shell.
        let shell = |x: f32| ((SEMI_R + 0.5).powi(2) - (x - rim).powi(2)).max(0.0).sqrt();
        // The span an exedra takes up, `d` along from its centre.
        let first = -EXEDRA_R * out.y;
        let exedra = |x: f32| {
            let d = (x - EXEDRA.x).clamp(first, EXEDRA_R);
            let half = (EXEDRA_R * EXEDRA_R - d * d).max(0.0).sqrt();
            [(-half).max(-d * out.x / out.y), half].map(|z| (EXEDRA.y + z).min(GALLERY_Z))
        };
        let cuts = [rim, EXEDRA.x + first, EXEDRA.x + EXEDRA_R, end];
        for (part, span) in cuts.windows(2).enumerate() {
            let n = ((span[1] - span[0]) / STRIP_M).ceil() as usize;
            let x_at = |i: usize| span[0] + (span[1] - span[0]) * i as f32 / n as f32;
            for i in 0..n {
                let x = [x_at(i), x_at(i + 1)];
                let mut lay = |lo: [f32; 2], hi: [f32; 2]| {
                    let hi = [hi[0].max(lo[0]), hi[1].max(lo[1])];
                    if hi[0] - lo[0] + hi[1] - lo[1] < 0.05 {
                        return;
                    }
                    let mut outline: Vec<Vec2> =
                        [(x[0], lo[0]), (x[1], lo[1]), (x[1], hi[1]), (x[0], hi[0])]
                            .map(|(x, z)| Vec2::new(x, z) * sign)
                            .into();
                    outline.dedup_by(|a, b| a.distance(*b) < 0.01);
                    vault(m, inner_c, &outline);
                };
                let near = x.map(shell);
                if part == 1 {
                    let [a, b] = x.map(exedra);
                    lay(near, [a[0], b[0]]);
                    lay([a[1], b[1]], [GALLERY_Z; 2]);
                } else {
                    lay(near, [GALLERY_Z; 2]);
                }
            }
        }
    }
}

/// The walls over the exedrae's arches: they open into the nave only below the vaults, and
/// these close their half-domes above.
pub(super) fn exedra_arches(m: &mut Model, wall_c: [u8; 3], inner_c: [u8; 3]) {
    const FOOT: f32 = VAULT_Y[0] + 0.05;
    // The half-domes' own outline where they are cut, within the shell.
    let outline = [
        (-5.65, FOOT),
        (5.65, FOOT),
        (5.65, EXEDRA_Y),
        (4.0, EXEDRA_Y + 3.85),
        (0.0, EXEDRA_Y + 5.48),
        (-4.0, EXEDRA_Y + 3.85),
        (-5.65, EXEDRA_Y),
    ];
    for (centre, bearing) in exedrae() {
        let out = Vec2::from_angle(bearing);
        for (back, colour, way) in [(0.0, inner_c, out), (0.01, wall_c, -out)] {
            let points = outline.map(|(d, y)| {
                let p = centre + out.perp() * d - out * back;
                Vec3::new(p.x, y, p.y)
            });
            face(m.part(colour), &points, Vec3::new(way.x, 0.0, way.y));
        }
    }
}

/// The short walls and vault between the east wall and the apse, and the wall over the apse's
/// arch, which closes its half-dome.
pub(super) fn apse_arch(m: &mut Model, wall_c: [u8; 3], inner_c: [u8; 3]) {
    const X: [f32; 2] = [35.9, 37.1];
    const HALF: f32 = 7.2;
    for s in [-1.0_f32, 1.0] {
        let (z0, z1) = (5.8 * s, HALF * s);
        box_solid(
            m,
            wall_c,
            Vec3::new(X[0], FLOOR_Y, z0.min(z1)),
            Vec3::new(X[1], 24.0, z0.max(z1)),
        );
    }
    box_solid(
        m,
        inner_c,
        Vec3::new(34.3, VAULT_Y[0], -HALF),
        Vec3::new(X[1], VAULT_Y[1], HALF),
    );
    box_part(
        m,
        LEAD,
        Vec3::new(34.3, VAULT_Y[1], -HALF),
        Vec3::new(X[1], VAULT_Y[2], HALF),
    );
    let mut poly = vec![Vec2::new(-6.6, VAULT_Y[1]), Vec2::new(6.6, VAULT_Y[1])];
    poly.extend((0..=8).map(|i| {
        let t = PI * i as f32 / 8.0;
        Vec2::new(6.6 * t.cos(), 27.0 + 5.7 * t.sin())
    }));
    slab(m.part(wall_c), X[0] + 0.6, X[1], &poly);
}
