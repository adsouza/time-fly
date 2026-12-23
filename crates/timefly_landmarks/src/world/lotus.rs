//! The Lotus Temple in Delhi (1986): the Baháʼí House of Worship, a half-open flower of
//! twenty-seven petals in white marble among nine pools. The nine outermost lean out over the
//! doors, nine more cover a ring of galleries, and the inner nine close about one round hall,
//! whose white ribs cross one another all the way up to a nine-pointed skylight 28 m overhead.
//!
//! The whole is nine alike wedges; each is built looking out along `+x` and turned into place.

use super::super::carved::Arches;
use super::super::interiors::{column, deck, guard, solid_box, wall};
use super::super::ornament::{Faces, Facets, Panel, Quarter, lining};
use super::*;
use castles::GOLD;

const MARBLE: Colour = [238, 236, 228];
const SHADE: Colour = [214, 212, 206];
const PALER: Colour = [248, 246, 240];
const TEAK: Colour = [140, 92, 58];
const SKY: Colour = [206, 228, 238];
const FELT: Colour = [150, 54, 48];

/// The petals' count, and half a wedge.
const PETALS: usize = 9;
const HALF: f32 = PI / PETALS as f32;
const FLOOR: f32 = 2.0;
/// From the middle to the arches about the hall, and to the wall with the doors.
const ARCADE: f32 = 18.8;
const OUTER: f32 = 27.0;
/// The galleries' ceiling, the dome's foot and its skylight.
const LOW: f32 = 10.6;
const SPRING: f32 = 11.6;
const CROWN: f32 = 30.0;
const SKYLIGHT: f32 = 4.2;
/// Half a doorway and its head.
const DOOR: [f32; 2] = [1.7, 6.6];

const ARCH: Arches = Arches {
    wall: MARBLE,
    under: SHADE,
    point: 0.5,
    segs: 8,
};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The dome's lining, `u` round it and `w` up it: nine-sided over the arches, round above, and
/// pleated all the way by its fifty-four ribs.
fn dome(u: f32, w: f32) -> Vec3 {
    let a = u * 2. * PI;
    let off = (a + HALF).rem_euclid(2. * HALF) - HALF;
    let foot = ARCADE / off.cos();
    let phi = 0.5 * PI * w;
    let rib = 1. - 2. * ((u * 54.).rem_euclid(1.) - 0.5).abs();
    let round = SKYLIGHT + (ARCADE - SKYLIGHT) * phi.cos();
    let r = foot + (round - foot) * (3. * w).min(1.) - 0.55 * rib * (4. * w).min(1.) * (1. - w);
    let d = Vec2::from_angle(a) * r;
    v(d.x, SPRING + (CROWN - SPRING) * phi.sin(), d.y)
}

/// One leaf standing on the ring `r`, leaning in to `end` at its tip `h` above the podium.
/// `foot` is the part of its width it stands on.
fn leaf(d: Vec2, [r, end, h]: [f32; 3], foot: f32, u: f32, w: f32) -> Vec3 {
    let t = 2. * w - 1.;
    let spread = (1. - u * u).max(0.).sqrt() * (foot + 2.6 * u).min(1.);
    let radius = r + (end - r) * u + 5. * (PI * u).sin() - 4. * t * t * spread;
    point(
        d * radius + d.perp() * t * r * 0.37 * spread,
        FLOOR + h * (u + 0.17 * (PI * u).sin()) - 6. * t.abs() * spread * u,
    )
}

/// The leaf that opens outward over a door: an arch on the wall, drawn out to a lifted tip.
fn canopy(u: f32, w: f32) -> Vec3 {
    let t = 2. * w - 1.;
    let over = (1. - t * t).max(0.);
    v(
        OUTER - 0.6 + 12. * u * (0.18 + 0.82 * (1. - t.abs()).powf(0.8)),
        FLOOR + 7.4 * over.powf(0.6) + 2.6 * u * u * over - 0.8 * (PI * u).sin() * over,
        t * (8.2 + 2.4 * u),
    )
}

pub(super) fn lotus_temple(s: &mut Site) {
    s.turn(GRASS, [0., 0.], &[(94., 0.), (94., 0.8)]);
    s.turn(PALE, [0., 0.], &[(44., 0.8), (44., FLOOR)]);
    let n = s.steps(12, 8, 4);
    for j in 0..PETALS {
        let a = radial(j, PETALS);
        // The pools lie between the paths to the doors.
        let d = Vec2::from_angle(HALF).rotate(a);
        let b = d.perp();
        let pool = [
            d * 46. - b * 12.,
            d * 74. - b * 20.,
            d * 86.,
            d * 74. + b * 20.,
            d * 46. + b * 12.,
        ];
        s.polygon(WATER, &pool, 0.8, 1.2);
        let c = a.perp() * 2.6;
        s.polygon(
            PALE,
            &[a * 43. - c, a * 93. - c, a * 93. + c, a * 43. + c],
            0.8,
            1.3,
        );
        s.shell(WHITE, n, n, |u, w| leaf(d, [31., 25., 25.], 0.3, u, w));
        s.shell(WHITE, n, n, |u, w| {
            // From the galleries' roof up.
            leaf(a, [24., 4., 35.], 1., 0.2 + 0.8 * u, w)
        });
        let m = s.steps(8, 6, 3);
        s.shell(WHITE, m, m + 2, |u, w| {
            let p = canopy(u, w);
            point(a.rotate(p.xz()), p.y)
        });
    }
    s.dome_on(GLASS, [0., 0.], 34., 6., 2.);
    if !s.near() {
        s.turn(MARBLE, [0., 0.], &[(OUTER - 1., FLOOR), (OUTER - 1., LOW)]);
        return;
    }
    for j in 0..PETALS {
        let a = radial(j, PETALS).to_angle();
        s.m.extend_placed(wedge(s.lod), Vec2::ZERO, a);
    }
    hall(&mut s.m, s.lod);
}

/// A ninth of the building: its door, the gallery behind it and the arch into the hall.
fn wedge(lod: Lod) -> Model {
    let mut m = Model::default();
    let half = |x: f32| x * HALF.tan();
    let side = half(OUTER);
    let doorway = [-DOOR[0], DOOR[0], DOOR[1]];
    wall(
        &mut m,
        MARBLE,
        false,
        [-side, side],
        [OUTER - 0.6, OUTER],
        [FLOOR, LOW + 0.6],
        &[doorway],
    );
    m.hang_doors(TEAK, false, &[doorway], [OUTER - 0.3, -1.], FLOOR);
    // Glass about the door, inside and out.
    for (x, out) in [(OUTER, Vec3::X), (OUTER - 0.6, Vec3::NEG_X)] {
        let p = Panel::wall(v(x, 0., 0.), out);
        for [a, b] in [[-5.6, -DOOR[0] - 0.4], [DOOR[0] + 0.4, 5.6]] {
            let pane = [[a, 2.6], [b, 2.6], [b, DOOR[1]], [a, DOOR[1]]];
            let pane = pane.map(|q| p.point(Vec2::from(q)) + out * 0.04);
            face(m.glass_part(SKY), &pane, out);
            let mid = 0.5 * (a + b);
            p.fill(
                &mut m,
                MARBLE,
                0.08,
                Vec2::new(mid - 0.12, 2.6),
                Vec2::new(mid + 0.12, DOOR[1]),
            );
        }
    }
    let inner = half(ARCADE);
    let segs = if lod == Lod::Full { 8 } else { 5 };
    Arches { segs, ..ARCH }.wall(
        &mut m,
        false,
        [-inner, inner],
        [ARCADE, ARCADE + 1.],
        [FLOOR, SPRING],
        // Their crowns stay under the galleries' roof.
        &[[-inner + 1.5, inner - 1.5, FLOOR + 1.6]],
    );
    // The gallery's ceiling.
    let [a, b] = [ARCADE + 0.2, OUTER];
    let lid = [[a, -half(a)], [b, -half(b)], [b, half(b)], [a, half(a)]].map(Vec2::from);
    deck(&mut m, SHADE, &lid, [LOW, LOW + 0.6]);
    // Ribs that spring from the arches' feet, across the spandrels.
    let p = Panel::wall(v(ARCADE, 0., 0.), Vec3::NEG_X);
    for s in [-1., 1.] {
        let ring = [
            [inner, FLOOR + 1.],
            [inner - 0.5, FLOOR + 1.],
            [inner - 0.35, 7.],
            [0.6, SPRING],
            [1.4, SPRING],
            [inner, 7.6],
        ];
        p.paint(&mut m, PALER, 0.06, &ring.map(|[x, y]| Vec2::new(s * x, y)));
    }
    // Piers where two wedges meet.
    let d = Vec2::from_angle(HALF) * 20.5;
    column(
        &mut m,
        MARBLE,
        d,
        0.95,
        [FLOOR, SPRING],
        if lod == Lod::Full { 10 } else { 6 },
    );
    let room = [v(1., FLOOR - 0.5, -side), v(OUTER - 0.5, SPRING, side)];
    m.light(v(16., 7., 0.), 7.5, room);
    m
}

/// The round hall: its dome and skylight, its floor and its benches.
fn hall(m: &mut Model, lod: Lod) {
    let middle = v(0., 14., 0.);
    let cells = if lod == Lod::Full { [108, 16] } else { [54, 9] };
    // Lozenges, where the ribs cross.
    lining(
        m,
        cells,
        &dome,
        Faces::Toward(middle),
        &|k, j, q| match ((k + j) % 2, q) {
            (0, Quarter::Foot | Quarter::Head) => MARBLE,
            (0, _) => PALER,
            (_, Quarter::Foot | Quarter::Head) => SHADE,
            _ => MARBLE,
        },
    );
    guard(m, Vec2::ZERO, [27, 9], 0.5, &dome);
    // Light falls between the petals through nine tall slits.
    for j in 0..PETALS {
        let u = (j as f32 + 0.5) / PETALS as f32;
        let at = |du: f32, w: f32| dome(u + du, w) * v(0.985, 1., 0.985);
        for [lo, hi] in [[0.3, 0.5], [0.5, 0.72]] {
            let wide = |w: f32| if w == 0.5 { 0.012 } else { 0.001 };
            let quad = [
                at(-wide(lo), lo),
                at(wide(lo), lo),
                at(wide(hi), hi),
                at(-wide(hi), hi),
            ];
            let mid = 0.25 * quad.iter().sum::<Vec3>();
            face(m.glass_part(SKY), &quad, middle - mid);
        }
    }
    // The skylight: a nine-pointed star of glass, and a small gilded one hung in it.
    let lid = Panel::ceiling(v(0., CROWN, 0.), Vec3::X);
    let ring: Vec<Vec2> = (0..18).map(|i| radial(i, 18) * (SKYLIGHT + 0.1)).collect();
    lid.paint(m, MARBLE, 0., &ring);
    let mut star = Facets::default();
    for i in 0..18 {
        let r = |i: usize| if i.is_multiple_of(2) { SKYLIGHT } else { 2.5 };
        let at = |i: usize| lid.point(radial(i, 18) * r(i)) + v(0., -0.05, 0.);
        star.push(
            SKY,
            vec![lid.at + v(0., -0.05, 0.), at(i), at(i + 1)],
            Vec3::NEG_Y,
        );
    }
    star.glaze(m);
    lid.star(m, GOLD, 0.35, Vec2::ZERO, [0.8, 1.5], 9);
    m.collide(v(0., CROWN + 0.5, 0.), v(9.5, 1., 9.5));
    // Their reach ends before the petals outside, though the room's corners do not.
    let room = [v(-20.1, SPRING, -20.1), v(20.1, CROWN + 0.2, 20.1)];
    for i in 0..3 {
        let d = radial(i, 3) * 6.;
        m.light(v(d.x, 17., d.y), 9., room);
    }
    // The floor's rings, and benches that all look one way, at the reader's stand.
    let ground = Panel::floor(v(0., FLOOR, 0.), Vec3::X);
    for (r, c, lift) in [(18.6, SHADE, 0.02), (16.4, PALER, 0.04), (15.8, FELT, 0.06)] {
        let ring: Vec<Vec2> = (0..27).map(|i| radial(i, 27) * r).collect();
        ground.paint(m, c, lift, &ring);
    }
    for i in 0..13 {
        let x = -12. + 1.6 * i as f32;
        let reach = (15.2f32 * 15.2 - x * x).sqrt();
        for [a, b] in [[-reach, -5.2], [-4., -0.6], [0.6, 4.], [5.2, reach]] {
            if b - a > 1.2 {
                solid_box(m, MARBLE, v(x, FLOOR, a), v(x + 0.55, FLOOR + 0.45, b));
                solid_box(m, TEAK, v(x - 0.12, FLOOR, a), v(x, FLOOR + 0.95, b));
            }
        }
    }
    solid_box(m, MARBLE, v(10.6, FLOOR, -3.4), v(14.2, FLOOR + 0.35, 3.4));
    solid_box(
        m,
        TEAK,
        v(11.6, FLOOR + 0.35, -0.5),
        v(12.1, FLOOR + 1.5, 0.5),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interiors::probe::{blocked, hits};

    fn temple() -> Model {
        let mut s = Site {
            founded: false,
            m: Model::default(),
            lod: Lod::Full,
            phase: None,
        };
        lotus_temple(&mut s);
        s.m
    }

    #[test]
    fn a_way_leads_in_under_each_of_the_nine_petals() {
        let m = temple();
        for j in 0..PETALS {
            let d = radial(j, PETALS);
            let at = |r: f32, y: f32| v(d.x * r, y, d.y * r);
            assert_eq!(blocked(&m, at(48., 4.), at(3., 4.)), None, "door {j}");
        }
        assert_eq!(m.doors.len(), PETALS);
    }

    #[test]
    fn the_hall_is_open_to_its_skylight_and_closed_all_round() {
        let m = temple();
        assert_eq!(blocked(&m, v(0., 4.5, 0.), v(0., 28.8, 0.)), None);
        for i in 0..36 {
            let d = radial(i, 36);
            for y in [13., 17., 21., 25., 28.] {
                let out = blocked(&m, v(0., y, 0.), v(d.x * 21., y, d.y * 21.));
                assert!(out.is_some(), "a way out at {i}, {y}");
            }
            let near = v(d.x * 15., 14., d.y * 15.);
            assert!(
                !hits(&m.colliders, near, 0.3),
                "a petal stands inside at {i}"
            );
        }
    }
}
