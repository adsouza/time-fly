//! London's red double-decker of today: low floor, two pairs of doors, dark window bands and
//! amber number displays. +X is ahead, y = 0 the road, and its middle at the origin; its doors
//! are on its left (−Z).
use crate::prelude::*;
use bevy_mesh::Mesh;
use timefly_core::transport::buses::drive::{LENGTH_M, WHEELBASE_M};
use timefly_geom::{Builder, taper};

mod display;

pub use display::ROUTES;

pub const HEIGHT_M: f32 = 4.38;
/// Half its width and half its length (m).
const SIDE: f32 = 1.26;
const END: f32 = LENGTH_M as f32 / 2.0;
const WHEEL_M: f32 = 0.48;

const RED: [u8; 3] = [200, 24, 32];
const GLASS: [u8; 3] = [46, 56, 66];
const BLACK: [u8; 3] = [26, 27, 30];
const GREY: [u8; 3] = [150, 153, 156];
const WHITE: [u8; 3] = [240, 240, 232];
const TAIL: [u8; 3] = [150, 14, 18];
const YELLOW: [u8; 3] = [236, 196, 40];

/// The body's outline at one height: its front, back and sides, and how far its corners are cut.
#[derive(Copy, Clone)]
struct Level {
    y: f32,
    front: f32,
    back: f32,
    side: f32,
    cut: f32,
}

const fn level(y: f32, front: f32, back: f32, side: f32, cut: f32) -> Level {
    Level {
        y,
        front,
        back,
        side,
        cut,
    }
}

impl Level {
    fn ring(self) -> [Vec3; 8] {
        let (f, b, s, c) = (self.front, -self.back, self.side, self.cut);
        [
            (f, -s + c),
            (f, s - c),
            (f - c, s),
            (b + c, s),
            (b, s - c),
            (b, -s + c),
            (b + c, -s),
            (f - c, -s),
        ]
        .map(|(x, z)| Vec3::new(x, self.y, z))
    }
}

/// A closed body through `levels`, from the bottom up.
fn hull(b: &mut Builder, levels: &[Level]) {
    for pair in levels.windows(2) {
        let (low, high) = (pair[0].ring(), pair[1].ring());
        for k in 0..8 {
            let j = (k + 1) % 8;
            b.add(&[low[k], high[k], high[j], low[j]], &[[0, 1, 2], [0, 2, 3]]);
        }
    }
    let fan: Vec<[usize; 3]> = (1..7).map(|k| [0, k + 1, k]).collect();
    let under: Vec<[usize; 3]> = fan.iter().map(|&[a, b, c]| [a, c, b]).collect();
    let (bottom, top) = (levels[0], levels[levels.len() - 1]);
    b.add(&bottom.ring(), &under);
    b.add(&top.ring(), &fan);
}

fn block(b: &mut Builder, centre: [f32; 3], size: [f32; 3]) {
    b.cuboid(centre.into(), size.into(), Quat::IDENTITY);
}

/// A disc on the bus's side `z` (its outer face), `thick` deep.
fn disc(b: &mut Builder, x: f32, y: f32, z: f32, radius: f32, thick: f32) {
    let inner = Vec3::new(x, y, z - z.signum() * thick);
    taper(b, inner, Vec3::new(x, y, z), radius, radius);
}

/// The bus's meshes, one per colour, without its displays.
pub fn model() -> Vec<([u8; 3], Mesh)> {
    let mut parts: [(Builder, [u8; 3]); 7] =
        [RED, GLASS, BLACK, GREY, WHITE, TAIL, YELLOW].map(|c| (Builder::default(), c));
    {
        let [red, glass, black, grey, white, tail, yellow] = &mut parts;
        body(&mut red.0, &mut glass.0, &mut black.0);
        doors(&mut glass.0, &mut black.0);
        for (x, side) in [(1.0, -1.0), (1.0, 1.0), (-1.0, -1.0), (-1.0, 1.0f32)] {
            let x = x * WHEELBASE_M as f32 / 2.0;
            disc(&mut black.0, x, 0.62, side * (SIDE + 0.008), 0.6, 0.3);
            disc(
                &mut black.0,
                x,
                WHEEL_M,
                side * (SIDE + 0.02),
                WHEEL_M,
                0.35,
            );
            disc(&mut grey.0, x, WHEEL_M, side * (SIDE + 0.035), 0.27, 0.1);
        }
        for side in [-1.0, 1.0f32] {
            block(&mut white.0, [END, 0.78, side * 0.9], [0.05, 0.17, 0.3]);
            block(&mut tail.0, [-END, 1.0, side * 1.0], [0.05, 0.42, 0.12]);
            block(&mut tail.0, [-END, 3.95, side * 0.95], [0.05, 0.08, 0.2]);
            // Mirrors on arms ahead of the doors and the driver.
            let z = side * (SIDE + 0.17);
            block(&mut black.0, [END + 0.02, 2.02, z], [0.12, 0.42, 0.2]);
            block(
                &mut black.0,
                [END - 0.06, 2.26, side * SIDE],
                [0.05, 0.05, 0.4],
            );
        }
        block(&mut white.0, [END + 0.01, 0.44, 0.0], [0.03, 0.12, 0.52]);
        block(&mut yellow.0, [-END - 0.01, 0.62, 0.0], [0.03, 0.12, 0.52]);
        display::housings(&mut black.0);
    }
    parts.into_iter().map(|(b, c)| (c, b.mesh())).collect()
}

/// The red body with its dark window bands, and the pillars between the panes.
fn body(red: &mut Builder, glass: &mut Builder, black: &mut Builder) {
    let (f, b, s) = (END, END, SIDE);
    hull(
        black,
        &[
            level(0.24, f - 0.12, b - 0.12, s - 0.06, 0.2),
            level(0.36, f - 0.02, b - 0.02, s - 0.01, 0.2),
        ],
    );
    hull(
        red,
        &[
            level(0.34, f - 0.02, b - 0.02, s - 0.01, 0.2),
            level(1.12, f, b, s, 0.2),
        ],
    );
    hull(
        glass,
        &[
            level(1.12, f - 0.02, b - 0.02, s - 0.02, 0.2),
            level(2.12, f - 0.1, b - 0.02, s - 0.03, 0.22),
        ],
    );
    hull(
        red,
        &[
            level(2.12, f - 0.08, b, s - 0.01, 0.22),
            level(2.82, f - 0.13, b, s - 0.01, 0.24),
        ],
    );
    hull(
        glass,
        &[
            level(2.82, f - 0.15, b - 0.02, s - 0.03, 0.24),
            level(3.72, f - 0.33, b - 0.06, s - 0.06, 0.28),
        ],
    );
    hull(
        red,
        &[
            level(3.72, f - 0.31, b - 0.04, s - 0.04, 0.28),
            level(4.12, f - 0.42, b - 0.08, s - 0.08, 0.32),
            level(4.32, f - 0.62, b - 0.22, s - 0.26, 0.36),
            level(HEIGHT_M, f - 1.0, b - 0.5, s - 0.6, 0.4),
        ],
    );
    // The engine is behind the lower deck: no window there.
    block(red, [-b + 0.35, 1.62, 0.0], [0.68, 1.02, 2.0 * s - 0.42]);
    block(red, [-b + 0.62, 1.62, 0.0], [0.6, 1.02, 2.0 * s]);
    for k in 0..4 {
        let y = 1.3 + 0.1 * k as f32;
        block(black, [-b + 0.005, y, 0.0], [0.02, 0.04, 1.2]);
    }
    for k in 0..7 {
        let x = -b + 1.5 + 1.42 * k as f32;
        for side in [-1.0, 1.0] {
            block(black, [x, 3.27, side * (s - 0.045)], [0.07, 0.92, 0.03]);
            block(black, [x, 1.62, side * (s - 0.02)], [0.07, 1.02, 0.03]);
        }
    }
    // The front pillar of the upper deck's window.
    block(black, [f - 0.24, 3.27, 0.0], [0.05, 0.92, 0.06]);
}

/// The front and middle doors on the left: pairs of tall panes in dark frames.
fn doors(glass: &mut Builder, black: &mut Builder) {
    for (x, width) in [(END - 0.98, 1.2), (0.35, 1.3)] {
        block(black, [x, 1.24, -SIDE], [width + 0.14, 1.86, 0.05]);
        for half in [-1.0, 1.0] {
            let pane = [width / 2.0 - 0.07, 1.68, 0.05];
            block(glass, [x + half * width / 4.0, 1.24, -SIDE - 0.012], pane);
        }
    }
}

/// The mesh of a bus's lit displays as it runs on route `ROUTES[route]`: amber letters on its
/// front, back and left side.
pub fn displays(route: usize) -> ([u8; 3], Mesh) {
    display::lit(route)
}

/// The boxes (centre and half size, m) that a fly bumps into.
pub fn solid() -> [(Vec3, Vec3); 1] {
    let half = Vec3::new(END, (HEIGHT_M - 0.24) / 2.0, SIDE);
    [(Vec3::Y * (0.24 + half.y), half)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        let p = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        p.as_float3()
            .unwrap()
            .iter()
            .map(|&p| Vec3::from(p))
            .collect()
    }

    #[test]
    fn a_bus_is_as_big_as_its_box_and_stands_on_its_wheels() {
        let all: Vec<Vec3> = model().iter().flat_map(|(_, m)| points(m)).collect();
        let low = all.iter().copied().reduce(Vec3::min).unwrap();
        let high = all.iter().copied().reduce(Vec3::max).unwrap();
        assert!(low.y.abs() < 0.06, "{low}");
        assert!((high.y - HEIGHT_M).abs() < 1e-3);
        assert!((high.x - low.x - LENGTH_M as f32).abs() < 0.2);
        let [(centre, half)] = solid();
        // Only the mirrors stand out of it.
        for p in &all {
            let out = (*p - centre).abs() - half;
            assert!(out.x < 0.1 && out.y < 0.25 && out.z < 0.3, "{p}");
        }
    }

    #[test]
    fn faces_of_the_hull_look_outward() {
        let mut b = Builder::default();
        let l = |y| level(y, 3.0, 3.0, 1.0, 0.2);
        hull(&mut b, &[l(0.0), l(2.0)]);
        for [p, q, r] in b.faces() {
            let normal = (q - p).cross(r - p);
            let out = (p + q + r) / 3.0 - Vec3::Y;
            assert!(normal.dot(out) > 0.0, "{p} {q} {r}");
        }
    }

    #[test]
    fn every_route_is_lit_on_the_front_back_and_left() {
        for route in 0..ROUTES.len() {
            let (_, mesh) = displays(route);
            let all = points(&mesh);
            assert!(all.iter().any(|p| p.x > END - 0.2));
            assert!(all.iter().any(|p| p.x < -END + 0.1));
            assert!(all.iter().any(|p| p.z < -SIDE && p.x.abs() < 4.5));
            assert!(all.iter().all(|p| p.y > 2.1 && p.y < 2.85));
        }
    }
}
