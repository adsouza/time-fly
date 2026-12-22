//! Florence Cathedral hollow up close (issue 821): the three west portals open into the nave
//! of four wide bays under its pointed vault, the aisles under flat ceilings, and the great
//! octagon, its piers carrying the drum's round windows and Brunelleschi's dome, bare plaster
//! until Vasari and Zuccari painted the Last Judgment across it (1572–1579). The three
//! tribunes open off the octagon's other arms, and the marble choir rings the high altar.
//!
//! Model space as [`super::churches::florence_duomo`]: `+x` east along the nave, the
//! octagon's centre at `(46, 0)`.

use std::f32::consts::{FRAC_PI_4, FRAC_PI_8, PI};

use super::super::doors::BRONZE;
use super::super::interiors::{self as kit, FLOOR_Y, FOOTING_M, Shell};
use super::super::parts::{block, shell_collide, shell_seg};
use super::*;

/// The octagon's centre, and its piers' inner and outer apothems.
pub(super) const OCTAGON_C: Vec2 = Vec2::new(46.0, 0.0);
const OCTAGON: [f32; 2] = [22.75, 25.87];
/// The drum's top, where the dome springs.
pub(super) const DRUM_TOP_M: f32 = 53.0;
/// The dome's outer profile (`(vertex radius, height)`) and its shells' thickness across.
pub(super) const DOME: [(f32, f32); 5] = [
    (27.0, 53.0),
    (26.0, 65.0),
    (22.0, 77.0),
    (15.0, 89.0),
    (6.0, 98.0),
];
const DOME_THICK_M: f32 = 2.2;
/// The octagon's faces turn so one flat faces down the nave (and each tribune).
pub(super) const PHASE: f32 = -FRAC_PI_8;
/// The west front (outer, inner), the nave's side walls, arcades and the vessel's half span.
const WEST: [f32; 2] = [-67.0, -65.5];
const WALL: [f32; 2] = [18.5, 20.0];
const ARCADE_BACK: f32 = 10.4;
const NAVE_HALF: f32 = 8.2;
/// Where the arcades stop, inside the octagon's west piers.
const ARCADE_END_X: f32 = 21.0;
/// Arcade arches, aisle ceilings, the vault's springing and pointing, the roof's foot.
const ARCH_M: f32 = 19.0;
const AISLE_CEILING: [f32; 2] = [20.0, 21.0];
const SPRING_M: f32 = 22.5;
const POINT: f32 = 0.2;
const VAULT_M: f32 = 0.8;
const ROOF_M: f32 = 33.0;
/// The arches from the octagon into the nave and the tribunes.
const NAVE_ARCH_M: f32 = 31.0;
const TRIBUNE_ARCH_M: f32 = 27.0;
/// Each tribune: its centre's distance from the octagon's, its walls' radii, its ceiling.
const TRIBUNE_AT: f32 = 27.0;
const TRIBUNE_R: [f32; 2] = [17.5, 19.0];
const TRIBUNE_CEILING: [f32; 2] = [28.0, 29.0];
/// The tribune walls' ends, where they meet the octagon's diagonal piers (from the tribune's
/// axis, outward).
const TRIBUNE_END: f32 = 1.99;
/// The portals: centre across, half width, head.
const PORTALS: [(f32, f32, f32); 3] = [(0.0, 3.0, 13.0), (-12.0, 2.2, 10.0), (12.0, 2.2, 10.0)];

const PLASTER: Colour = [226, 220, 206];
const PIETRA: Colour = [128, 128, 122];
const FLOOR_MARBLE: Colour = [198, 184, 166];
const FLOOR_RED: Colour = [150, 82, 70];
const FRESCO: Colour = [178, 142, 104];
const CHOIR_MARBLE: Colour = [232, 228, 218];
const ALTAR: Colour = [212, 200, 182];
/// The stained glass of the oculi and the aisles (used only with [`Model::glass_part`]).
const GLASS_AMBER: Colour = [196, 150, 72];

/// The facade's portals, for the facade to leave open (`(centre across, half width, head)`).
pub(super) fn portals() -> [(f32, f32, f32); 3] {
    PORTALS
}

/// The hollow cathedral: nave, octagon, tribunes, dome, fittings.
pub(super) fn build(s: &mut Site) {
    // Vasari's Last Judgment (1572–1579) shows from the 1887 stage; the 1436 dome is bare.
    let painted = s.phase.is_none();
    nave(&mut s.m);
    octagon(&mut s.m);
    for d in [Vec2::X, Vec2::Y, Vec2::NEG_Y] {
        tribune(&mut s.m, d);
    }
    dome(&mut s.m, painted);
    windows(&mut s.m, s.lod);
    fittings(&mut s.m);
    lamps(&mut s.m);
}

/// Lamps down the nave, over the choir and up in the dome.
fn lamps(m: &mut Model) {
    let nave = [
        Vec3::new(WEST[1], 0.0, -WALL[0]),
        Vec3::new(OCTAGON_C.x - OCTAGON[0], ROOF_M, WALL[0]),
    ];
    for x in [-48.0, -20.0, 8.0] {
        m.light(Vec3::new(x, 17.0, 0.0), 17.0, nave);
    }
    let c = Vec3::new(OCTAGON_C.x, 0.0, 0.0);
    let reach = TRIBUNE_AT + TRIBUNE_R[0];
    let foot = Vec3::new(OCTAGON[1], TRIBUNE_CEILING[0] + 0.2, reach);
    let choir = [c - foot.with_y(0.0), c + foot.with_x(reach)];
    m.light(c + Vec3::Y * 18.0, 24.0, choir);
    let dome = Vec3::new(DOME[0].0, DOME[4].1, DOME[0].0);
    let dome = [c - dome.with_y(-TRIBUNE_CEILING[0]), c + dome];
    m.light(c + Vec3::Y * 50.0, 30.0, dome);
}

/// Where the line `z = z` meets the octagon's outer diagonal face toward the nave.
fn diagonal_x(z: f32) -> f32 {
    OCTAGON_C.x - (OCTAGON[1] * std::f32::consts::SQRT_2 - z.abs())
}

fn nave(m: &mut Model) {
    let west_in = WEST[1];
    kit::floor(
        m,
        FLOOR_MARBLE,
        Vec2::new(west_in, -WALL[0]),
        Vec2::new(30.0, WALL[0]),
    );
    let doors: Vec<[f32; 3]> = PORTALS
        .iter()
        .map(|&(z, w, top)| [z - w, z + w, top])
        .collect();
    kit::wall(
        m,
        PLASTER,
        false,
        [-WALL[1], WALL[1]],
        WEST,
        [-FOOTING_M, ROOF_M],
        &doors,
    );
    m.hang_doors(BRONZE, false, &doors, [WEST[0] + 0.4, 1.0], FLOOR_Y);
    for door in m.doors.clone() {
        m.light_doorway(&door);
    }
    let arcade = [west_in, ARCADE_END_X];
    let open = (arcade[1] - arcade[0] - 5.0 * 4.0) / 4.0;
    let bays: Vec<[f32; 3]> = (0..4)
        .map(|i| {
            let u0 = arcade[0] + 4.0 + i as f32 * (open + 4.0);
            [u0, u0 + open, ARCH_M]
        })
        .collect();
    for s in [-1.0f32, 1.0] {
        let side = |a: f32, b: f32| [(s * a).min(s * b), (s * a).max(s * b)];
        let end = diagonal_x(WALL[1]);
        kit::wall(
            m,
            PLASTER,
            true,
            [WEST[0], end],
            side(WALL[0], WALL[1]),
            [-FOOTING_M, ROOF_M],
            &[],
        );
        kit::wall(
            m,
            PIETRA,
            true,
            arcade,
            side(NAVE_HALF, ARCADE_BACK),
            [-FOOTING_M, SPRING_M],
            &bays,
        );
        // The aisle's ceiling, and the lead over it, both cut along the octagon's diagonal pier.
        for (z0, y) in [
            (ARCADE_BACK, AISLE_CEILING),
            (NAVE_HALF, [ROOF_M - 0.7, ROOF_M]),
        ] {
            let mut outline = vec![
                Vec2::new(west_in, s * z0),
                Vec2::new(diagonal_x(z0), s * z0),
                Vec2::new(diagonal_x(WALL[1]), s * WALL[1]),
                Vec2::new(west_in, s * WALL[1]),
            ];
            if s < 0.0 {
                outline.reverse();
            }
            let colour = if y == AISLE_CEILING { PLASTER } else { TILE };
            kit::deck(m, colour, &outline, y);
        }
    }
    let shell = Shell {
        outer: PLASTER,
        inner: PLASTER,
        edge: PIETRA,
    };
    let reach = OCTAGON_C.x - OCTAGON[0] + 0.1;
    kit::vault(
        m,
        shell,
        true,
        [west_in, reach],
        0.0,
        NAVE_HALF,
        VAULT_M,
        SPRING_M,
        POINT,
        10,
    );
}

fn octagon(m: &mut Model) {
    let c = OCTAGON_C;
    kit::deck(
        m,
        FLOOR_MARBLE,
        &kit::polygon(c, 8, OCTAGON[1], PHASE),
        [-FOOTING_M, FLOOR_Y],
    );
    let stone = Shell {
        outer: PLASTER,
        inner: PLASTER,
        edge: PIETRA,
    };
    // Side 0 faces east, 2 north, 4 west down the nave, 6 south.
    let openings = [
        [0.0, TRIBUNE_ARCH_M],
        [2.0, TRIBUNE_ARCH_M],
        [4.0, NAVE_ARCH_M],
        [6.0, TRIBUNE_ARCH_M],
    ];
    kit::drum(
        m,
        stone,
        c,
        8,
        PHASE,
        OCTAGON,
        [FLOOR_Y, DRUM_TOP_M],
        &openings,
    );
    // The ring of red marble round the choir, drawn only on the floor.
    let ring = kit::polygon(c, 8, 13.0, PHASE);
    super::super::parts::prism(m.part(FLOOR_RED), &ring, FLOOR_Y, FLOOR_Y + 0.02, false);
}

/// The tribune off the octagon's face toward `d`: its round walls, floor, flat ceiling and
/// roof (the roof's cone as the solid model draws it, from the walls' top).
fn tribune(m: &mut Model, d: Vec2) {
    let c = OCTAGON_C + d * TRIBUNE_AT;
    let axis = d.to_angle();
    let n = 10;
    for k in 0..n {
        let a = axis - TRIBUNE_END + 2.0 * TRIBUNE_END * k as f32 / n as f32;
        let b = axis - TRIBUNE_END + 2.0 * TRIBUNE_END * (k + 1) as f32 / n as f32;
        let lo = (TRIBUNE_R[0], TRIBUNE_R[1], -FOOTING_M);
        let hi = (TRIBUNE_R[0], TRIBUNE_R[1], 30.0);
        shell_seg(
            m,
            c,
            [a, b],
            lo,
            hi,
            WHITE,
            PLASTER,
            PLASTER,
            k == 0,
            k + 1 == n,
            true,
            true,
        );
        shell_collide(m, c, [a, b], lo, hi);
    }
    // Floor and ceiling: the tribune's circle beyond the octagon's piers.
    let mut outline: Vec<Vec2> = (0..=12)
        .map(|k| {
            let t = axis - 1.958 + 2.0 * 1.958 * k as f32 / 12.0;
            c + Vec2::from_angle(t) * TRIBUNE_R[0]
        })
        .collect();
    let side = d.perp() * (OCTAGON[1] * (PI / 8.0).tan());
    let face = OCTAGON_C + d * OCTAGON[1];
    outline.push(face + side);
    outline.push(face - side);
    kit::deck(m, FLOOR_MARBLE, &outline, [-FOOTING_M, FLOOR_Y]);
    kit::deck(m, PLASTER, &outline, TRIBUNE_CEILING);
    // The roof's cone over the same arc, its cut ends against the octagon's piers.
    let cone: [(f32, f32); 3] = [(19.0, 30.0), (15.0, 39.0), (0.3, 46.0)];
    for k in 0..n {
        let a = axis - TRIBUNE_END + 2.0 * TRIBUNE_END * k as f32 / n as f32;
        let b = axis - TRIBUNE_END + 2.0 * TRIBUNE_END * (k + 1) as f32 / n as f32;
        for (j, w) in cone.windows(2).enumerate() {
            let ((r0, y0), (r1, y1)) = (w[0], w[1]);
            let lo = (r0 - 0.4, r0, y0);
            let hi = ((r1 - 0.4).max(0.02), r1, y1);
            let (first, last) = (k == 0, k + 1 == n);
            shell_seg(
                m,
                c,
                [a, b],
                lo,
                hi,
                WHITE,
                PLASTER,
                WHITE,
                first,
                last,
                j == 0,
                false,
            );
            for t in 0..3 {
                let at = |t: f32| {
                    (
                        r0 + (r1 - r0) * t - 0.4,
                        r0 + (r1 - r0) * t,
                        y0 + (y1 - y0) * t,
                    )
                };
                shell_collide(m, c, [a, b], at(t as f32 / 3.0), at((t + 1) as f32 / 3.0));
            }
        }
    }
}

/// Brunelleschi's dome over the octagon: its eight sails as a thick shell (the outer brick
/// and the inner plaster), each sail a flat facet per course of the profile.
fn dome(m: &mut Model, painted: bool) {
    let inner = if painted { FRESCO } else { PLASTER };
    let c = OCTAGON_C;
    for i in 0..8 {
        let a = PHASE + i as f32 * FRAC_PI_4;
        let b = a + FRAC_PI_4;
        for (j, w) in DOME.windows(2).enumerate() {
            let ((r0, y0), (r1, y1)) = (w[0], w[1]);
            let lo = ((r0 - DOME_THICK_M).max(0.5), r0, y0);
            let hi = ((r1 - DOME_THICK_M).max(0.5), r1, y1);
            shell_seg(
                m,
                c,
                [a, b],
                lo,
                hi,
                RED,
                inner,
                PIETRA,
                false,
                false,
                j == 0,
                j == 3,
            );
            // Short boxes up each sail keep the colliders close to its slope.
            let steps = 4;
            for k in 0..steps {
                let t0 = k as f32 / steps as f32;
                let t1 = (k + 1) as f32 / steps as f32;
                // Across each flat sail the shell stands at its apothem, not its corners' radius.
                let flat = (PI / 8.0).cos();
                let at = |t: f32| {
                    let r = r0 + (r1 - r0) * t;
                    let r_in = (r - DOME_THICK_M).max(0.5);
                    (r_in * flat, r * flat, y0 + (y1 - y0) * t)
                };
                shell_collide(m, c, [a, b], at(t0), at(t1));
            }
        }
    }
}

/// The drum's round windows, and tall lancets in the aisles' walls.
fn windows(m: &mut Model, lod: Lod) {
    for i in 0..8 {
        let t = PHASE + (i as f32 + 0.5) * FRAC_PI_4;
        let at = OCTAGON_C + Vec2::from_angle(t) * (OCTAGON[0] - 0.08);
        let across = Vec2::from_angle(t + PI / 2.0) * 2.2;
        let b = m.glass_part(GLASS_AMBER);
        let (y0, y1) = (45.0, 49.4);
        face(
            b,
            &[
                Vec3::new(at.x - across.x, y0, at.y - across.y),
                Vec3::new(at.x + across.x, y0, at.y + across.y),
                Vec3::new(at.x + across.x, y1, at.y + across.y),
                Vec3::new(at.x - across.x, y1, at.y - across.y),
            ],
            Vec3::new(-t.cos(), 0.0, -t.sin()),
        );
    }
    let n = if lod == Lod::Full { 4 } else { 2 };
    for s in [-1.0f32, 1.0] {
        let z = s * (WALL[0] - 0.06);
        for k in 0..n {
            let x = WEST[1] + (k as f32 + 0.5) * 80.0 / n as f32;
            block(
                m.glass_part(GLASS_AMBER),
                Vec3::new(x - 1.0, 6.0, z - 0.05),
                Vec3::new(x + 1.0, 16.0, z + 0.05),
            );
        }
    }
}

/// The marble choir enclosure round the high altar under the dome, open on its four axes.
fn fittings(m: &mut Model) {
    let c = OCTAGON_C;
    let stone = Shell {
        outer: CHOIR_MARBLE,
        inner: CHOIR_MARBLE,
        edge: CHOIR_MARBLE,
    };
    let open = [[0.0, 2.6], [2.0, 2.6], [4.0, 2.6], [6.0, 2.6]];
    kit::drum(m, stone, c, 8, PHASE, [9.4, 10.0], [FLOOR_Y, 2.6], &open);
    kit::solid_box(
        m,
        ALTAR,
        Vec3::new(c.x + 2.5, FLOOR_Y, c.y - 1.8),
        Vec3::new(c.x + 3.7, 1.6, c.y + 1.8),
    );
}

#[cfg(test)]
#[path = "florence_tests.rs"]
mod tests;
