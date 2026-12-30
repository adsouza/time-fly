//! Knights in plate armor, on foot and on armored horses. Each is laid out like the museum
//! animals: `+x` forward, `+y` up, `+z` to its right, its feet on the ground, in metres.
use super::facade::Wall;
use super::limbs::{Stand, limb, tube};
use super::*;
use crate::geometry::Builder;

const PLATE: Colour = [148, 152, 156];
const DULL: Colour = [104, 108, 112];
const DARK_COAT: Colour = [58, 46, 38];
const LEATHER: Colour = [96, 62, 42];
const BLACK: Colour = [38, 40, 42];
const GILT: Colour = [196, 154, 82];

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// What tells one knight from the next.
#[derive(Copy, Clone)]
pub struct Colours {
    pub cloth: Colour,
    pub second: Colour,
    pub plume: Colour,
}

/// A suit of plate, standing.
pub fn on_foot(s: &mut Site, st: Stand, c: Colours) {
    let n = s.steps(8, 5, 0);
    let b = s.m.part(PLATE);
    for z in [-0.12, 0.12] {
        let legs = [v(0., 0.95, z), v(0.05, 0.52, z * 1.2), v(0., 0.1, z * 1.3)];
        limb(b, &st, &legs, &[0.1, 0.07, 0.055], n);
        let foot = [v(-0.06, 0.05, z * 1.3), v(0.2, 0.04, z * 1.5)];
        limb(b, &st, &foot, &[0.05, 0.035], n);
        let knee = [v(-0.02, 0.52, z * 1.2), v(0.14, 0.53, z * 1.2)];
        limb(b, &st, &knee, &[0.085, 0.05], n);
    }
    upper(s, &st, v(0., 0.9, 0.), c, false);
    s.m.collide(st.at + Vec3::Y * 0.95, v(0.7, 1.9, 0.7));
}

/// The body from the hips up at `hip`: skirt, breastplate, shoulders, arms and a closed helmet
/// with a plume.
fn upper(s: &mut Site, st: &Stand, hip: Vec3, c: Colours, riding: bool) {
    let n = s.steps(10, 6, 0);
    let b = s.m.part(PLATE);
    let skirt = [
        (hip - v(0., 0.12, 0.), 0.25, 0.2),
        (hip + v(0., 0.14, 0.), 0.17, 0.13),
    ];
    tube(b, st, &skirt, n);
    let chest = [
        (hip + v(0., 0.12, 0.), 0.16, 0.13),
        (hip + v(0.03, 0.34, 0.), 0.21, 0.18),
        (hip + v(0.01, 0.5, 0.), 0.19, 0.14),
        (hip + v(0., 0.58, 0.), 0.09, 0.09),
    ];
    tube(b, st, &chest, n);
    let head = [
        (hip + v(0., 0.55, 0.), 0.1, 0.11),
        (hip + v(0.03, 0.64, 0.), 0.105, 0.14),
        (hip + v(0.03, 0.74, 0.), 0.11, 0.145),
        (hip + v(0., 0.84, 0.), 0.075, 0.09),
        (hip + v(0., 0.88, 0.), 0.02, 0.02),
    ];
    tube(b, st, &head, n);
    // The visor's point and its slit.
    let visor = [hip + v(0.1, 0.69, 0.), hip + v(0.24, 0.67, 0.)];
    limb(b, st, &visor, &[0.085, 0.02], n);
    for z in [-1f32, 1.] {
        let shoulder = [
            hip + v(-0.02, 0.5, 0.17 * z),
            hip + v(-0.01, 0.45, 0.28 * z),
        ];
        limb(b, st, &shoulder, &[0.11, 0.09], n);
        let hand = match (riding, z > 0.) {
            (true, true) => v(0.26, 0.2, 0.34),
            (true, false) => v(0.36, 0.16, -0.1),
            (false, true) => v(0.24, 0.1, 0.3),
            (false, false) => v(0.12, 0.02, -0.34),
        };
        let arm = [
            hip + v(-0.01, 0.46, 0.26 * z),
            hip + v(-0.02, 0.2, 0.36 * z),
            hip + hand,
        ];
        limb(b, st, &arm, &[0.07, 0.065, 0.055], n);
    }
    if !s.full() {
        return;
    }
    let dark = s.m.part(BLACK);
    let slit = [
        v(0.155, 0.725, -0.075),
        v(0.165, 0.725, 0.075),
        v(0.16, 0.742, 0.075),
        v(0.15, 0.742, -0.075),
    ];
    let turn = |d: Vec3| st.put(hip + d) - st.put(hip);
    face(dark, &slit.map(|p| st.put(hip + p)), turn(Vec3::X));
    let plume: Vec<_> = (0..6)
        .map(|k| k as f32 / 5.)
        .map(|t| {
            let at = hip
                + v(
                    -0.05 - 0.34 * t,
                    0.86 + 0.3 * (PI * (0.25 + 0.7 * t)).sin() - 0.12,
                    0.,
                );
            (at, 0.055 * (1.2 - t), 0.07 * (1.25 - t))
        })
        .collect();
    tube(s.m.part(c.plume), st, &plume, 5);
}

/// A knight on a horse in armor and cloth, 2.6 m to the helmet, with a lance upright.
pub fn mounted(s: &mut Site, st: Stand, c: Colours, stepping: bool) {
    horse(s, &st, stepping);
    barding(s, &st, c);
    let n = s.steps(8, 5, 0);
    // The saddle, high before and behind.
    let b = s.m.part(LEATHER);
    for (x, high) in [(-0.4, 0.3), (0.26, 0.26)] {
        let bow = [
            (v(x, 1.5, 0.), 0.26, 0.05),
            (v(x - 0.03, 1.56 + high, 0.), 0.16, 0.04),
        ];
        tube(b, &st, &bow, n);
    }
    let b = s.m.part(PLATE);
    for z in [-1f32, 1.] {
        let leg = [
            v(-0.05, 1.68, 0.16 * z),
            v(0.3, 1.34, 0.4 * z),
            v(0.2, 0.86, 0.44 * z),
        ];
        limb(b, &st, &leg, &[0.11, 0.085, 0.06], n);
        let foot = [v(0.14, 0.8, 0.44 * z), v(0.42, 0.78, 0.46 * z)];
        limb(b, &st, &foot, &[0.055, 0.03], n);
    }
    upper(s, &st, v(-0.06, 1.7, 0.), c, true);
    // The lance, striped, with a pennon at its head.
    let (foot, head) = (st.put(v(0.22, 1.05, 0.42)), st.put(v(0.12, 4.5, 0.36)));
    let r = 0.032 * st.size;
    let parts = s.steps(12, 4, 0);
    for k in 0..parts {
        let at = |k: usize| foot.lerp(head, k as f32 / parts as f32);
        let paint = if k % 2 == 0 { c.cloth } else { c.second };
        wire(s.m.part(paint), at(k), at(k + 1), r);
    }
    let tip = head + (head - foot).normalize() * 0.22;
    wire(s.m.part(PLATE), head, tip, r * 0.7);
    if s.full() {
        let p = |x: f32, y: f32| st.put(v(0.12 - x, 4.4 + y, 0.36));
        let flag = [
            p(0., 0.),
            p(0.95, -0.12),
            p(0.62, -0.22),
            p(0.95, -0.36),
            p(0., -0.42),
        ];
        let mid = [flag[0], flag[2], flag[4]];
        for out in [1., -1.] {
            let way = (st.put(Vec3::Z) - st.put(Vec3::ZERO)) * out;
            face(s.m.part(c.cloth), &[flag[0], flag[1], flag[2]], way);
            face(s.m.part(c.cloth), &mid, way);
            face(s.m.part(c.second), &[flag[2], flag[3], flag[4]], way);
        }
    }
    let turned = |x: f32, z: f32| (st.put(v(x, 0., z)) - st.at).abs().with_y(0.);
    s.m.collide(
        st.at + Vec3::Y * 1.1 * st.size,
        (turned(2.5, 0.) + turned(0., 0.9)).with_y(2.2 * st.size),
    );
    s.m.collide(
        st.at + Vec3::Y * 2.2 * st.size,
        (turned(0.8, 0.) + turned(0., 0.9)).with_y(1. * st.size),
    );
}

fn horse(s: &mut Site, st: &Stand, stepping: bool) {
    let n = s.steps(10, 6, 0);
    let b = s.m.part(DARK_COAT);
    let body = [
        (v(-1., 1.3, 0.), 0.1, 0.14),
        (v(-0.88, 1.26, 0.), 0.25, 0.28),
        (v(-0.6, 1.24, 0.), 0.32, 0.34),
        (v(-0.1, 1.17, 0.), 0.32, 0.33),
        (v(0.4, 1.17, 0.), 0.3, 0.35),
        (v(0.68, 1.22, 0.), 0.22, 0.31),
        (v(0.82, 1.28, 0.), 0.1, 0.16),
    ];
    tube(b, st, &body, n);
    let neck = [
        (v(0.5, 1.32, 0.), 0.17, 0.3),
        (v(0.78, 1.58, 0.), 0.13, 0.22),
        (v(0.98, 1.86, 0.), 0.1, 0.16),
        (v(1.02, 2.02, 0.), 0.08, 0.1),
    ];
    tube(b, st, &neck, n);
    let head = [
        (v(0.94, 2.04, 0.), 0.07, 0.08),
        (v(1.08, 1.98, 0.), 0.1, 0.14),
        (v(1.26, 1.78, 0.), 0.075, 0.1),
        (v(1.4, 1.6, 0.), 0.06, 0.075),
        (v(1.45, 1.54, 0.), 0.04, 0.05),
    ];
    tube(b, st, &head, n);
    // One foreleg and the hind leg across from it are lifted in a walk.
    let lift = if stepping { 1. } else { 0. };
    let legs = [
        (0.55, -0.17, lift, true),
        (0.55, 0.17, 0., true),
        (-0.72, -0.18, 0., false),
        (-0.72, 0.18, 0.5 * lift, false),
    ];
    for (x, z, up, fore) in legs {
        let joints = if fore {
            [
                v(x, 1.1, z),
                v(x + 0.06 + 0.24 * up, 0.62 + 0.18 * up, z),
                v(x + 0.02 + 0.1 * up, 0.16 + 0.24 * up, z),
                v(x + 0.06 + 0.06 * up, 0.24 * up, z),
            ]
        } else {
            [
                v(x, 1.1, z),
                v(x - 0.12 + 0.2 * up, 0.6 + 0.1 * up, z),
                v(x + 0.24 * up, 0.16 + 0.1 * up, z),
                v(x + 0.06 + 0.24 * up, 0.08 * up, z),
            ]
        };
        limb(b, st, &joints, &[0.16, 0.075, 0.05, 0.075], n.min(7));
    }
    let tail = [
        (v(-1., 1.38, 0.), 0.05, 0.05),
        (v(-1.16, 1.2, 0.), 0.09, 0.09),
        (v(-1.18, 0.8, 0.), 0.08, 0.08),
        (v(-1.12, 0.46, 0.), 0.02, 0.02),
    ];
    tube(s.m.part(BLACK), st, &tail, 6);
}

/// The horse's own armor: over its head, neck, chest and rump, with cloth hung under it.
fn barding(s: &mut Site, st: &Stand, c: Colours) {
    let n = s.steps(12, 7, 0);
    // Half rounds that lie over the back and stop at the flanks.
    let over = |b: &mut Builder, path: &[(Vec3, f32, f32)], from: f32| {
        let rim = |k: usize, i: usize| {
            let (p, wide, high) = path[k];
            let a = from + (PI - 2. * from) * i as f32 / n as f32;
            st.put(p + v(0., high * a.sin(), wide * a.cos()))
        };
        for k in 0..path.len() - 1 {
            for i in 0..n {
                let quad = [rim(k, i), rim(k, i + 1), rim(k + 1, i + 1), rim(k + 1, i)];
                let mid = st.put((path[k].0 + path[k + 1].0) / 2.);
                let out = (quad[0] + quad[2]) / 2. - mid;
                for tri in [[0, 1, 2], [0, 2, 3]] {
                    let tri = tri.map(|k: usize| quad[k]);
                    face(b, &tri, out);
                    face(b, &tri, -out);
                }
            }
        }
    };
    let rump = [
        (v(-1.12, 1.18, 0.), 0.2, 0.26),
        (v(-0.9, 1.22, 0.), 0.36, 0.4),
        (v(-0.6, 1.22, 0.), 0.41, 0.42),
        (v(-0.36, 1.2, 0.), 0.4, 0.38),
    ];
    over(s.m.part(PLATE), &rump, -0.35);
    let chest = [
        (v(0.24, 1.2, 0.), 0.38, 0.36),
        (v(0.55, 1.2, 0.), 0.4, 0.4),
        (v(0.86, 1.2, 0.), 0.3, 0.3),
        (v(1., 1.2, 0.), 0.12, 0.16),
    ];
    over(s.m.part(PLATE), &chest, -0.5);
    // Cloth to the knees, in two colours.
    let skirts = [([-1.05, -0.36], 0.4), ([0.24, 0.92], 0.4)];
    for ([x0, x1], z) in skirts {
        let parts = s.steps(4, 2, 0);
        for k in 0..parts {
            let x = |k: usize| x0 + (x1 - x0) * k as f32 / parts as f32;
            for side in [-z, z] {
                let quad = [
                    v(x(k), 1.12, side),
                    v(x(k + 1), 1.12, side),
                    v(x(k + 1), 0.56, 1.12 * side),
                    v(x(k), 0.56, 1.12 * side),
                ]
                .map(|p| st.put(p));
                let paint = if k % 2 == 0 { c.cloth } else { c.second };
                let out = st.put(v(0., 0., side)) - st.put(Vec3::ZERO);
                face(s.m.part(paint), &quad, out);
                face(s.m.part(paint), &quad, -out);
            }
        }
    }
    // Lames down the neck, and the plate over the face.
    let lames = s.steps(6, 3, 0);
    for k in 0..lames {
        let t = |k: f32| k / lames as f32;
        let at = |t: f32| {
            let p = v(0.58, 1.44, 0.).lerp(v(1., 2., 0.), t);
            (p, 0.19 - 0.08 * t, 0.26 - 0.12 * t)
        };
        let paint = if k % 2 == 0 { PLATE } else { DULL };
        let strip = [at(t(k as f32)), at(t(k as f32 + 1.06))];
        tube(s.m.part(paint), st, &strip, n.min(8));
    }
    let shaffron = [
        (v(1.0, 2.09, 0.), 0.06, 0.05),
        (v(1.13, 2., 0.), 0.12, 0.13),
        (v(1.3, 1.8, 0.), 0.09, 0.1),
        (v(1.42, 1.64, 0.), 0.07, 0.07),
    ];
    over(s.m.part(PLATE), &shaffron, 0.);
    let b = s.m.part(PLATE);
    for z in [-0.06, 0.06] {
        let ear = [v(1.02, 2.06, z), v(0.99, 2.24, z * 1.3)];
        limb(b, st, &ear, &[0.04, 0.01], 5);
    }
}

/// A rack of weapons on a wall about `u`: swords, axes and halberds fanned round a shield.
pub fn trophy(s: &mut Site, wall: Wall, u: f32, y: f32, c: Colours) {
    if !s.full() {
        return;
    }
    let out = point(wall.out, 0.);
    for k in 0..7 {
        let a = PI * (0.14 + 0.72 * k as f32 / 6.);
        let p = |r: f32, d: f32| wall.point(u + r * a.cos(), y + r * a.sin(), d);
        wire(s.m.part(PLATE), p(-1.2, 0.08), p(1.5, 0.08), 0.022);
        wire(s.m.part(LEATHER), p(-1.25, 0.08), p(-0.95, 0.08), 0.035);
        let cross = |side: f32| p(-0.92, 0.09) + (p(0., 0.) - p(1., 0.)).cross(out) * 0.16 * side;
        wire(s.m.part(GILT), cross(-1.), cross(1.), 0.02);
    }
    let edge = [
        (-0.42, 0.45),
        (0.42, 0.45),
        (0.4, -0.05),
        (0.22, -0.4),
        (0., -0.58),
        (-0.22, -0.4),
        (-0.4, -0.05),
    ];
    let shield = edge.map(|(x, h)| wall.point(u + x, y + h, 0.16));
    face(s.m.part(c.cloth), &shield, out);
    wall.rib(
        s.m.part(c.second),
        [u - 0.08, u + 0.08],
        [y - 0.5, y + 0.44],
        0.18,
    );
}
