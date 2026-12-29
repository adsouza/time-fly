//! The ground north of the museum: the Hayden Planetarium of 1935, and since 2000 the Rose Center
//! for Earth and Space, a white sphere in a cube of glass.
use super::*;

const BRICK: Colour = [150, 88, 66];
const COPPER: Colour = [104, 144, 126];
const WHITE: Colour = [186, 190, 196];
const STEEL: Colour = [132, 140, 148];
const DARK: Colour = [58, 62, 70];
const TERRACE: Colour = [168, 166, 160];
/// The cube's walls, as `[x0, x1, z0, z1]`, its floor and its roof.
const CUBE: [f32; 4] = [32., 68., -91., -54.];
const FLOOR: f32 = 0.6;
const TOP: f32 = 29.;
/// The sphere's middle and radius.
pub(super) const SPHERE: Vec3 = Vec3::new(50., 15.2, -71.);
pub(super) const RADIUS: f32 = 13.2;
/// The door on 81st Street: its sides and its head.
const DOORS: [[f32; 3]; 2] = [[46.6, 49.6, 4.2], [50.4, 53.4, 4.2]];

/// Morris and O'Connor's planetarium: a round brick hall under a copper dome, with low wings.
pub(super) fn hayden(s: &mut Site) {
    let c = [44., -70.];
    s.block(BRICK, rect([22., 66., -84., -56.]), 0., 12.);
    s.roofing(rect([22., 66., -84., -56.]), 12.);
    s.turn(
        BRICK,
        c,
        &[(14.4, 0.), (14.4, 16.5), (14.9, 16.8), (14.9, 17.6)],
    );
    s.dome_on(COPPER, c, 17.6, 14.2, 9.6);
    s.block(BRICK, rect([36., 52., -89., -83.]), 0., 13.);
    let floors = [(1.4, 5., Head::Flat), (7., 10.4, Head::Flat)];
    s.windows(
        [PANE, TRIM],
        rect([22., 66., -84., -56.]),
        &floors,
        [4.6, 1.8],
    );
    if s.near() {
        let wall = Wall::new([44., -89.], [0., -1.], s.lod);
        for u in [-4.6, 0., 4.6] {
            s.window(
                [PANE, TRIM],
                wall,
                Opening::new(u, 2.6, 0.7, 9.6, Head::Flat),
            );
        }
    }
}

pub(super) fn cube(s: &mut Site) {
    terrace(s);
    let [x0, x1, z0, z1] = CUBE;
    s.block(TERRACE, rect(CUBE), 0., FLOOR);
    // The solid side that backs on to the museum.
    s.block(WHITE, rect([x0, x1, z1 - 0.8, z1]), FLOOR, TOP);
    s.block(
        STEEL,
        rect([x0 - 0.3, x1 + 0.3, z0 - 0.3, z1]),
        TOP,
        TOP + 0.9,
    );
    let n = s.steps(48, 24, 12);
    let (rows, r) = (n / 2, RADIUS);
    s.shell(WHITE, rows, n, |t, p| {
        let ((lift, ring), (sin, cos)) = ((PI * t).sin_cos(), (TAU * p).sin_cos());
        SPHERE + r * v(lift * cos, ring, lift * sin)
    });
    if !s.near() {
        // From far off the walls are panes, for a grid of threads would shimmer.
        s.with_finish(Finish::Glass, |s| {
            s.block([86, 108, 128], rect([x0, x1, z0, z1 - 0.8]), FLOOR, TOP);
        });
        return;
    }
    walls(s);
    inside(s);
    let doors = &mut s.m;
    doors.hang_doors(crate::doors::BRONZE, true, &DOORS, [z0 + 0.1, 1.], FLOOR);
    let g = 0.1;
    let room = [v(x0 - g, FLOOR - g, z0 - g), v(x1 + g, TOP + g, z1 + g)];
    let blue = Vec3::new(0.3, 0.4, 0.62);
    for (x, z) in [(35., -88.), (65., -88.), (35., -58.), (65., -58.)] {
        for y in [6., 24.] {
            s.m.light_in(blue, v(x, y, z), 19., room);
        }
    }
    for (x, z) in [(50., -71.), (40., -80.), (60., -62.)] {
        s.m.light_in(Vec3::new(0.5, 0.46, 0.4), v(x, 1.4, z), 11., room);
    }
}

/// Three walls of clear glass: a net of steel joints, a rod behind each, and the arch round the
/// door. The panes are left out, for the game's glass is opaque, but they stop the fly.
fn walls(s: &mut Site) {
    let [x0, x1, z0, z1] = CUBE;
    let (mid_x, mid_z) = ((x0 + x1) / 2., (z0 + z1) / 2.);
    let sides = [
        (Wall::new([mid_x, z0], [0., -1.], s.lod), x1 - x0),
        (Wall::new([x0, mid_z], [-1., 0.], s.lod), z1 - z0),
        (Wall::new([x1, mid_z], [1., 0.], s.lod), z1 - z0),
    ];
    let cells = s.steps(12, 6, 1);
    for (wall, len) in sides {
        let b = s.m.part(STEEL);
        for k in 0..=cells {
            let u = len * (k as f32 / cells as f32 - 0.5);
            wall.bar(b, [u - 0.05, u + 0.05], [FLOOR, TOP], [-0.1, 0.]);
        }
        for k in 1..=9 {
            let y = FLOOR + (TOP - FLOOR) * k as f32 / 9.;
            wall.bar(b, [-len / 2., len / 2.], [y - 0.05, y + 0.05], [-0.1, 0.]);
        }
    }
    let high = TOP - FLOOR;
    let y = FLOOR + high / 2.;
    for x in [x0, x1] {
        s.m.collide(v(x, y, mid_z), v(0.3, high, z1 - z0));
    }
    let [[a, b, head], [c, d, _]] = DOORS;
    for (x0, x1, foot) in [(x0, a, FLOOR), (b, c, FLOOR), (d, x1, FLOOR), (a, d, head)] {
        let size = v(x1 - x0, TOP - foot, 0.3);
        s.m.collide(v((x0 + x1) / 2., (foot + TOP) / 2., z0), size);
    }
    // The frame of the doors.
    let front = Wall::new([mid_x, z0], [0., -1.], s.lod);
    let bar = s.m.part(DARK);
    for u in [a, b, c, d] {
        let u = mid_x - u;
        front.bar(bar, [u - 0.08, u + 0.08], [FLOOR, head], [-0.2, 0.12]);
    }
    front.bar(bar, [-3.5, 3.5], [head, head + 0.35], [-0.2, 0.5]);
}

/// The sphere's legs, the ramp that winds down round it, and planets hung about it.
fn inside(s: &mut Site) {
    let n = s.steps(10, 6, 0);
    for k in 0..6 {
        let a = TAU * (k as f32 + 0.5) / 6.;
        let out = v(a.cos(), 0., a.sin());
        let foot = (SPHERE + out * 9.6).with_y(FLOOR);
        let head = SPHERE + (out * 0.72 - Vec3::Y * 0.69) * RADIUS;
        s.m.part(STEEL).prism(foot, head, 0.3);
        s.m.collide((foot + head) / 2., (head - foot).abs() + Vec3::splat(0.5));
    }
    // The cosmic pathway, from the second floor to the ground, clear of the doors.
    let turns = s.steps(56, 28, 0);
    let at = |k: usize| {
        let t = k as f32 / turns as f32;
        let a = -0.4 * PI + 1.75 * PI * t;
        (a, 9.2 - 8.2 * t)
    };
    for k in 0..turns {
        let ((a, y), (b, y1)) = (at(k), at(k + 1));
        let rim = |a: f32, r: f32, y: f32| (SPHERE + v(r * a.cos(), 0., r * a.sin())).with_y(y);
        let (r0, r1) = (14.6, 16.7);
        let quad = [rim(a, r0, y), rim(a, r1, y), rim(b, r1, y1), rim(b, r0, y1)];
        face(s.m.part(DARK), &quad, Vec3::Y);
        let under = quad.map(|p| p - Vec3::Y * 0.25);
        face(s.m.part(WHITE), &under, Vec3::NEG_Y);
        for (i, j, out) in [(0, 3, -1.), (1, 2, 1.)] {
            let edge = [under[i], under[j], quad[j] + Vec3::Y, quad[i] + Vec3::Y];
            let away = (edge[0] - SPHERE).with_y(0.) * out;
            face(s.m.part(WHITE), &edge, away);
            face(s.m.part(WHITE), &edge, -away);
        }
        let mid = (quad[0] + quad[2]) / 2.;
        let size = (quad[2] - quad[0]).abs().max((quad[1] - quad[3]).abs());
        s.m.collide(mid + Vec3::Y * 0.2, size.with_y(1.));
    }
    // Planets in scale with the sphere for a sun: Jupiter, Saturn, Uranus and Neptune.
    for (x, y, z, r, c) in [
        (36.4, 22., -86.6, 1.5, [190, 150, 116]),
        (63.8, 21., -87.2, 1.25, [204, 178, 124]),
        (64.6, 24., -57.6, 0.6, [140, 186, 196]),
        (35.4, 24., -58., 0.6, [74, 104, 178]),
    ] {
        let at = v(x, y, z);
        let m = 2 * n;
        s.shell(c, n, m, |t, p| {
            let ((lift, ring), (sin, cos)) = ((PI * t).sin_cos(), (TAU * p).sin_cos());
            at + r * v(lift * cos, ring, lift * sin)
        });
        let top = at + Vec3::Y * r;
        crate::parts::wire(s.m.part(DARK), top, top.with_y(TOP), 0.03);
        if x == 63.8 && s.full() {
            for k in 0..24 {
                let p = |k: usize, d: f32| {
                    let (sin, cos) = (TAU * k as f32 / 24.).sin_cos();
                    at + d * v(cos, 0.35 * cos, sin)
                };
                let quad = [p(k, 1.6), p(k, 2.6), p(k + 1, 2.6), p(k + 1, 1.6)];
                for out in [Vec3::Y, Vec3::NEG_Y] {
                    face(s.m.part(c), &quad, out);
                }
            }
        }
    }
}

/// The Ross Terrace west of the cube, with its trees and jets of water.
fn terrace(s: &mut Site) {
    let ground = [-68., 31.6, -89., -54.];
    s.block(TERRACE, rect(ground), 0., 1.4);
    if !s.near() {
        return;
    }
    let grove: Vec<_> = (0..12)
        .map(|k| [-62. + 8. * (k % 4) as f32, -84. + 12. * (k / 4) as f32])
        .collect();
    trees(s, &grove, 9.);
    for k in 0..5 {
        s.block(DARK, [20. - 8. * k as f32, -71.5, 0.5, 30.], 1.38, 1.44);
    }
}
