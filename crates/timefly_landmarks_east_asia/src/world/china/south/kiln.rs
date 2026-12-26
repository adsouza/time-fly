//! The emperor's kilns at Jingdezhen: sheds round great brick kilns shaped like eggs lying down,
//! and now a museum of eight brick vaults, open at both ends like the kilns. `+z` runs along the
//! vaults, to the south-south-east.
use super::*;

const VAULT: Colour = [158, 92, 72];
const INNER: Colour = [128, 78, 62];
const COURT: Colour = [168, 156, 136];
const SHED: Colour = [124, 90, 62];

/// Each vault's middle, half width, height, and half length.
const VAULTS: [[f32; 5]; 8] = [
    [-26., 14., 4., 6.4, 20.],
    [-17., -22., 4.4, 7.2, 23.],
    [-14., 25., 4., 6.6, 20.],
    [-5., -8., 4.8, 8.6, 30.],
    [6., 20., 4.6, 7.8, 25.],
    [9., -31., 4., 6.6, 16.],
    [18., -4., 4.6, 8., 27.],
    [27., 28., 3.8, 6.2, 17.],
];

pub(super) fn works(s: &mut Site) {
    s.block(COURT, [0., 0., 68., 104.], 0., LOW);
    if s.phase == Some("kilns") {
        for (x, z) in [(-16., -28.), (16., -28.), (-16., 12.), (16., 12.)] {
            s.placed(Vec2::new(x, z), 0.5 * PI, kiln_shed);
        }
        // Workshops round a court, and boards of pots drying.
        for side in [-1., 1.] {
            s.placed(Vec2::new(side * 20., 40.), 0., |s| {
                s.block(WHITE, [0., 0., 22., 8.], 0., LOW + 3.6);
                s.gable(SLATE, [0., 0., 23., 10.], LOW + 3.6, 2.2);
            });
            for k in 0..5 {
                let z = 30. - 0.9 * k as f32;
                s.block(SHED, [side * 20., z - 1., 16., 0.4], LOW + 0.8, LOW + 0.9);
                s.block(WHITE, [side * 20., z - 1., 15., 0.3], LOW + 0.9, LOW + 1.15);
            }
        }
        s.block(RED, [0., 48., 12., 1.], 0., LOW + 4.6);
        s.gable(SLATE, [0., 48., 14., 3.4], LOW + 4.6, 1.4);
        return;
    }
    // Water at the vaults' feet, as in a kiln man's rinsing pond.
    s.block(POND, [-10., 46., 26., 8.], 0., LOW + 0.12);
    s.block(POND, [28., -36., 9., 22.], 0., LOW + 0.12);
    for v in VAULTS {
        vault(s, v);
    }
    s.block(COURT, [-4., 8., 12., 3.], LOW, LOW + 3.);
    for p in [
        [-29., -44.],
        [-30., -30.],
        [30., -48.],
        [30., 6.],
        [-29., 46.],
        [16., 47.],
    ] {
        s.tree(p.into(), LOW - 0.1, 9.);
    }
}

/// A vault of brick that swells in the middle and lets the air through.
fn vault(s: &mut Site, [x, z, a, h, l]: [f32; 5]) {
    let (rows, cols) = (s.steps(12, 6, 4), s.steps(14, 10, 6));
    let at = |i: usize, j: usize, thin: f32| {
        let u = 2. * i as f32 / rows as f32 - 1.;
        let v = 2. * j as f32 / cols as f32 - 1.;
        let swell = 1. - 0.16 * u * u;
        let turn = 0.5 * PI * v;
        let across = turn.sin() * (a * swell - thin);
        let up = turn.cos().max(0.).powf(0.8) * (h * swell - thin);
        Vec3::new(x + across, LOW - 0.2 + up, z + u * l)
    };
    let out_of = |p: Vec3| Vec3::new(p.x - x, p.y - LOW - 0.3 * h, 0.);
    for i in 0..rows {
        for j in 0..cols {
            let ring = |t: f32| {
                [
                    at(i, j, t),
                    at(i + 1, j, t),
                    at(i + 1, j + 1, t),
                    at(i, j + 1, t),
                ]
            };
            let (outer, inner) = (ring(0.), ring(0.6));
            let mid = 0.5 * (outer[0] + outer[2]);
            face(s.m.smooth_part(VAULT), &outer, out_of(mid));
            face(s.m.smooth_part(INNER), &inner, -out_of(mid));
            for (end, k) in [(i == 0, [0, 3]), (i + 1 == rows, [1, 2])] {
                if end {
                    let way = Vec3::Z * if i == 0 { -1. } else { 1. };
                    let rim = [outer[k[0]], outer[k[1]], inner[k[1]], inner[k[0]]];
                    face(s.m.part(VAULT), &rim, way);
                }
            }
            let lo = outer
                .into_iter()
                .chain(inner)
                .reduce(Vec3::min)
                .unwrap_or(mid);
            let hi = outer
                .into_iter()
                .chain(inner)
                .reduce(Vec3::max)
                .unwrap_or(mid);
            s.m.collide(0.5 * (lo + hi), hi - lo);
        }
    }
}

/// A long kiln like an egg on its side, under a roof on posts, with a tall thin chimney.
fn kiln_shed(s: &mut Site) {
    let n = s.steps(12, 8, 6);
    let rows = s.steps(10, 7, 5);
    let size = |t: f32| 3.6 * (PI * (0.08 + 0.86 * t)).sin().max(0.).powf(0.6) * (1.1 - 0.3 * t);
    for i in 0..rows {
        let [t, u] = [i, i + 1].map(|k| k as f32 / rows as f32);
        for j in 0..n {
            let p = |t: f32, j: usize| {
                let a = PI * j as f32 / n as f32;
                let r = size(t);
                Vec3::new(
                    18. * t - 9.,
                    LOW - 0.1 + 1.25 * r * a.sin().max(0.),
                    r * a.cos(),
                )
            };
            let quad = [p(t, j), p(u, j), p(u, j + 1), p(t, j + 1)];
            let mid = 0.5 * (quad[0] + quad[2]);
            face(
                s.m.smooth_part(VAULT),
                &quad,
                Vec3::new(0., mid.y - LOW, mid.z),
            );
        }
        let r = 0.5 * (size(t) + size(u));
        let x = 9. * (t + u) - 9.;
        let across = Vec3::new(18. / rows as f32, 1.1 * r, 1.7 * r);
        s.m.collide(Vec3::new(x, LOW + 0.55 * r, 0.), across);
    }
    for end in [-9., 9.] {
        s.block(VAULT, [end, 0., 0.8, 3.6], 0., LOW + 2.6);
    }
    s.block(SHADE, [-9.44, 0., 0.1, 1.1], LOW, LOW + 2.);
    let line = [(1.7, LOW), (1.1, LOW + 9.), (0.8, LOW + 18.6)];
    s.post(VAULT, Vec2::new(11.2, 0.), &line, s.steps(12, 8, 6));
    for i in 0..5 {
        for side in [-1., 1.] {
            let p = Vec2::new(4.9 * i as f32 - 10.8, side * 6.4);
            s.post(SHED, p, &[(0.22, LOW - 0.2), (0.18, LOW + 5.4)], 5);
        }
    }
    for side in [-1., 1.] {
        s.block(SHED, [-1., side * 6.4, 21., 0.3], LOW + 5.2, LOW + 5.5);
    }
    s.gable(SLATE, [-1., 0., 21.6, 15.], LOW + 5.5, 3.4);
}
