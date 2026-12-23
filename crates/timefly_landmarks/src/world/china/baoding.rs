//! Great Buddha Bend at Baodingshan: a small valley shaped like a horseshoe, its walls one long
//! painted picture book. `+x` runs east to the closed end, `+z` south.
use super::colossus::{Paint, Pose};
use super::*;
use crate::sculpt::{egg, limb, melt};

const STONE: Colour = [170, 150, 116];
const HOLLOW: Colour = [86, 78, 62];
const DUSK: Colour = [138, 124, 96];
const WOODS: Colour = [92, 112, 60];
const PATH: Colour = [168, 160, 142];
const AZURE: Colour = [78, 122, 148];
const JADE: Colour = [92, 136, 104];
const VERMILION: Colour = [172, 76, 54];
const FLESH: Colour = [214, 190, 152];
const HALF: Vec2 = Vec2::new(68., 46.);
const TALL: f32 = 17.;

/// The foot of the cliff, from the mouth of the valley along the north wall, round the end and
/// back along the south.
const LINE: [Vec2; 17] = [
    Vec2::new(-72., -8.),
    Vec2::new(-52., -10.),
    Vec2::new(-39., -10.),
    Vec2::new(-24., -12.),
    Vec2::new(-9., -15.),
    Vec2::new(5., -20.),
    Vec2::new(22., -25.),
    Vec2::new(39., -30.),
    Vec2::new(53., -29.),
    Vec2::new(57.5, -22.),
    Vec2::new(57.5, -10.),
    Vec2::new(54., -3.),
    Vec2::new(47., 2.),
    Vec2::new(28., 9.),
    Vec2::new(22., 21.),
    Vec2::new(8., 34.),
    Vec2::new(-72., 40.),
];

/// How far `p` is from the cliff's foot: above 0 in the valley.
fn valley(p: Vec2) -> f32 {
    let d = LINE
        .windows(2)
        .map(|w| {
            let along = w[1] - w[0];
            let t = ((p - w[0]).dot(along) / along.length_squared()).clamp(0., 1.);
            p.distance(w[0] + along * t)
        })
        .fold(f32::MAX, f32::min);
    if crate::parts::within(&LINE, p) {
        d
    } else {
        -d
    }
}

/// A place on the wall between points `i` and `i + 1`, `t` of the way along: where it is, and
/// which way it looks.
fn on_wall(i: usize, t: f32) -> (Vec2, Vec2) {
    let (a, b) = (LINE[i], LINE[i + 1]);
    (a.lerp(b, t), (b - a).normalize().perp())
}

fn rock(p: Vec3) -> f32 {
    let flat = valley(p.xz());
    let rough = 0.5 * (0.5 * p.x + 0.3 * p.y).sin() + 0.4 * (0.43 * p.z + 1.).sin();
    // The top leans out and keeps the rain off the pictures; they stand in a long recess.
    let brow = 2.4 * eased(10.5, 13.5, p.y);
    let recess = 1.3 * (1. - eased(9.5, 12., p.y)) * eased(0., 1., p.y);
    let face = flat - 0.4 * rough - brow + recess;
    let top = p.y - TALL - 0.16 * (-flat).clamp(0., 26.) + 1.2 * (0.12 * p.x + 0.1 * p.z).sin();
    let edge = (p.x.abs() - HALF.x + 1.).max(p.z.abs() - HALF.y + 1.);
    // It all comes down toward the mouth of the valley.
    let mouth = 11. * eased(-34., -66., p.x);
    face.max(top + mouth).max(edge)
}

pub(super) fn bend(s: &mut Site) {
    let done = s.phase != Some("begun");
    s.block(PATH, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        let cell = [1.9, 2.8, 4.8][s.steps(0, 1, 2)];
        let (lo, hi) = (point(-HALF, -cell), point(HALF, TALL + 7.));
        s.rock_skin(
            rock,
            [lo, hi],
            cell,
            [HOLLOW, DUSK, STONE],
            Some((8., WOODS)),
        );
        s.solid_rock(HALF, TALL + 6., 2., rock);
    });
    // The bottom of the valley is a garden, with a stream down it.
    s.polygon([112, 128, 72], &GARDEN, 0., LOW + 0.12);
    s.polygon(WATER, &STREAM, 0., LOW + 0.24);
    sleeper(s);
    wheel(s, done);
    if done {
        sages(s);
        guanyin(s);
        for k in 0..PANELS.len() {
            panel(s, k);
        }
    } else {
        scaffold(s);
    }
    let wood = |p: Vec2| {
        (valley(p) < -3.5 && p.x.abs() < 64. && p.y.abs() < 42.)
            .then(|| roof(p))
            .flatten()
    };
    s.pines(HALF, 150, [5., 9.], wood);
}

const GARDEN: [Vec2; 8] = [
    Vec2::new(-66., 2.),
    Vec2::new(-36., 0.),
    Vec2::new(-8., -4.),
    Vec2::new(22., -14.),
    Vec2::new(36., -13.),
    Vec2::new(14., 4.),
    Vec2::new(-2., 22.),
    Vec2::new(-66., 30.),
];
const STREAM: [Vec2; 7] = [
    Vec2::new(-68., 15.),
    Vec2::new(-30., 9.),
    Vec2::new(4., -3.),
    Vec2::new(27., -12.),
    Vec2::new(6., 0.),
    Vec2::new(-28., 13.),
    Vec2::new(-68., 19.),
];

fn roof(p: Vec2) -> Option<f32> {
    (2..48)
        .rev()
        .map(|k| 0.5 * k as f32)
        .find(|&y| rock(point(p, y)) < 0.)
}

/// The Buddha at the end of his life: 31 m of him, and the rest is still in the rock.
fn sleeper(s: &mut Site) {
    let (mid, _) = on_wall(9, 0.6);
    let long = 31.;
    let shape = |p: Vec3| {
        let q = p / long;
        // His head is to the north, on a pillow; he lies on his right side and looks out.
        let head = egg(
            q,
            Vec3::new(-0.38, 0.13, 0.01),
            Vec3::new(0.1, 0.082, 0.085),
        );
        let crown = egg(
            q,
            Vec3::new(-0.475, 0.14, -0.01),
            Vec3::new(0.04, 0.05, 0.055),
        );
        let nose = egg(
            q,
            Vec3::new(-0.375, 0.14, 0.1),
            Vec3::new(0.035, 0.014, 0.018),
        );
        let ear = egg(
            q,
            Vec3::new(-0.37, 0.2, -0.01),
            Vec3::new(0.06, 0.012, 0.022),
        );
        let chest = egg(
            q,
            Vec3::new(-0.12, 0.11, -0.03),
            Vec3::new(0.19, 0.125, 0.09),
        );
        let hip = egg(q, Vec3::new(0.16, 0.09, -0.04), Vec3::new(0.24, 0.1, 0.08));
        let legs = limb(
            q,
            Vec3::new(0.2, 0.08, -0.04),
            Vec3::new(0.5, 0.07, -0.04),
            [0.075, 0.06],
        );
        let arm = limb(
            q,
            Vec3::new(-0.2, 0.2, -0.01),
            Vec3::new(0.14, 0.17, 0.03),
            [0.034, 0.028],
        );
        let face = melt(melt(head, crown, 0.03), nose, 0.02).min(ear);
        let body = melt(melt(melt(chest, hip, 0.1), legs, 0.06), arm, 0.03);
        let cloth = 0.0035 * (95. * q.y + 9. * q.x + 60. * q.z).sin();
        melt(face, body + cloth, 0.03) * long
    };
    let cell = long / s.steps(62, 34, 18) as f32;
    // He lies along the end wall, looking west.
    s.placed(mid + Vec2::new(-1.2, 0.), 0.5 * PI, |s| {
        let lo = Vec3::new(-0.54, -0.02, -0.14) * long;
        let hi = Vec3::new(0.6, 0.26, 0.14) * long;
        s.sculpted(shape, [lo, hi], cell, |p, _| {
            if p.x < -0.45 * long {
                [70, 96, 112]
            } else if p.x < -0.28 * long {
                FLESH
            } else {
                [176, 128, 88]
            }
        });
        for i in 0..11 {
            let x = (0.1 * i as f32 - 0.48) * long;
            let high = [4.6, 6.4, 5.2, 6.8, 7., 6.4, 5.8, 5.4, 4.8, 4.4, 4.2][i];
            s.m.collide(Vec3::new(x, 0.5 * high, -0.4), Vec3::new(3.2, high, 4.8));
        }
        // His followers rise out of the ground before him, seen from the waist up.
        for i in 0..s.steps(14, 14, 7) {
            let x = 1.9 * i as f32 - 12.4;
            let robe = [VERMILION, JADE, AZURE][i % 3];
            s.taper(robe, [x, 4.4, 1.2, 0.8], 0., 2.5, [0.8, 0.5]);
            s.post(
                FLESH,
                Vec2::new(x, 4.4),
                &[(0.3, 2.4), (0.36, 2.8), (0., 3.3)],
                6,
            );
        }
    });
}

/// The wheel of life, in the jaws and claws of the demon of change.
fn wheel(s: &mut Site, done: bool) {
    let (p, out) = on_wall(14, 0.45);
    s.placed(p + out * 0.4, out.to_angle() - 0.5 * PI, |s| {
        let hub = Vec3::new(0., 4.9, 0.6);
        if done {
            for (r, c, z) in [
                (3.1, JADE, 0.),
                (2.7, FLESH, 0.14),
                (1.9, AZURE, 0.28),
                (1.2, FLESH, 0.4),
                (0.6, VERMILION, 0.52),
            ] {
                let n = s.steps(28, 16, 9);
                let ring: Vec<Vec2> = (0..n).map(|i| radial(i, n) * r).collect();
                s.relief(c, hub + Vec3::Z * z, Vec2::Y, &ring, 0.14);
            }
            for i in 0..6 {
                let way = radial(i, 6);
                let to = hub + Vec3::new(way.x * 2.7, way.y * 2.7, 0.5);
                s.rod(VERMILION, hub + Vec3::Z * 0.5, to, 0.07);
            }
        } else {
            let ring: Vec<Vec2> = (0..12).map(|i| radial(i, 12) * 3.1).collect();
            s.relief(STONE, hub, Vec2::Y, &ring, 0.3);
        }
        s.m.collide(hub, Vec3::new(6., 6., 1.4));
        let c = if done { [96, 118, 126] } else { DUSK };
        // The demon's head above it, his arms round it and his feet below.
        s.post(
            c,
            Vec2::new(0., 0.6),
            &[(0.9, 7.5), (1.3, 8.3), (1., 9.3), (0., 9.9)],
            8,
        );
        for side in [-1., 1.] {
            if s.near() {
                s.block(LIME, [side * 0.5, 1.72, 0.44, 0.3], 8.5, 8.8);
                s.block(LIME, [side * 0.42, 1.5, 0.16, 0.4], 7.3, 7.9);
            }
            let shoulder = Vec3::new(side * 1.1, 7.6, 0.5);
            let elbow = Vec3::new(side * 3.7, 6.4, 0.7);
            s.rod(c, shoulder, elbow, 0.45);
            s.rod(c, elbow, Vec3::new(side * 2.8, 4.8, 1.2), 0.38);
            s.rod(
                c,
                Vec3::new(side * 2.4, 2.6, 0.7),
                Vec3::new(side * 1.7, 0.7, 1.),
                0.5,
            );
        }
    });
}

/// The three sages of Huayan, 7 m tall, who lean out and hold up the rock with their robes.
fn sages(s: &mut Site) {
    for i in 0..3 {
        let (p, out) = on_wall(13, 0.2 + 0.32 * i as f32);
        let paint = Paint {
            skin: FLESH,
            robe: [[150, 112, 82], [164, 88, 64], [136, 118, 92]][i],
            hair: AZURE,
            fold: [96, 78, 60],
        };
        let at = point(p + out * 1.1, LOW);
        s.block(DUSK, [at.x, at.z, 3., 3.], 0., LOW + 0.5);
        s.carved_figure(Pose::Standing, paint, at, out, 7.4, [24, 12, 7]);
        if i != 1 {
            // Two of them hold a pagoda out on one hand.
            let q = p + out * 2.5;
            s.post(
                DUSK,
                q,
                &[(0.3, 4.9), (0.5, 5.1), (0.34, 6.2), (0., 6.8)],
                6,
            );
        }
    }
}

/// Guanyin of the thousand hands, gold from end to end, in a hall of her own.
fn guanyin(s: &mut Site) {
    let (p, out) = on_wall(12, 0.55);
    s.placed(p + out * 3.4, out.to_angle() - 0.5 * PI, |s| {
        let (l, w) = (14.4, 8.4);
        for x in [-7.2_f32, -3.6, 3.6, 7.2] {
            let q = Vec2::new(x, 0.5 * w);
            s.post(RED, q, &[(0.34, LOW), (0.3, 8.4)], s.steps(8, 6, 4));
        }
        for side in [-1., 1.] {
            s.block(OCHRE, [side * 0.5 * l, 0., 0.4, w], 0., 8.4);
        }
        s.block(RED, [0., 0.5 * w, l, 0.5], 7.4, 8.6);
        s.swept_roof(GREY_TILE, Vec2::ZERO, Vec2::new(8.8, 5.8), 4.6, [8.6, 4.2]);
        s.ridge(GREY_TILE, Vec2::ZERO, 4.6, 12.8, 0.7);
        // Her hands spread like a peacock's tail.
        let z = -0.5 * w + 0.6;
        for ring in 0..s.steps(7, 5, 3) {
            let r = 1.5 + 0.8 * ring as f32;
            let n = s.steps(11 + 4 * ring, 7 + 2 * ring, 5);
            for i in 0..n {
                let a = PI * (1.12 * (i as f32 + 0.5) / n as f32 - 0.06);
                let at = Vec3::new(r * a.cos() * 1.05, 3.4 + r * a.sin() * 0.62, z);
                let out = Vec3::new(a.cos() * 0.5, a.sin() * 0.5, 0.5);
                let c = if (i + ring) % 5 == 0 { AZURE } else { GILDED };
                s.rod(c, at, at + out, 0.16);
            }
        }
        let gold = Paint {
            skin: GILDED,
            robe: [206, 160, 66],
            hair: AZURE,
            fold: [150, 110, 48],
        };
        let at = Vec3::new(0., 1.6, z + 1.1);
        s.block(VERMILION, [0., z + 1., 5., 2.4], 0., 1.6);
        s.carved_figure(Pose::Crossed, gold, at, Vec2::Y, 3., [18, 10, 6]);
        let room = [Vec3::new(-7., 0., -5.), Vec3::new(7., 9., 6.)];
        s.m.light(Vec3::new(0., 6., 2.), 10., room);
    });
}

/// Long pictures on the north wall: the wall's stretch, how far along it, how long, and what is
/// in them.
const PANELS: [(usize, f32, f32, Scene); 6] = [
    (7, 0.5, 11., Scene::Dragons),
    (6, 0.5, 15., Scene::Parents),
    (5, 0.5, 15., Scene::Paradise),
    (4, 0.5, 13., Scene::Hell),
    (3, 0.5, 13., Scene::Saint),
    (2, 0.5, 13., Scene::Herders),
];

#[derive(Clone, Copy, PartialEq)]
enum Scene {
    Dragons,
    Parents,
    Paradise,
    Hell,
    Saint,
    Herders,
}

/// One picture: rows of small painted figures on ledges, under Buddhas seen from the waist up.
fn panel(s: &mut Site, k: usize) {
    let (i, t, long, scene) = PANELS[k];
    let (p, out) = on_wall(i, t);
    s.placed(p, out.to_angle() - 0.5 * PI, |s| {
        let ground = [
            [98, 122, 130],
            [150, 106, 82],
            [112, 130, 100],
            [104, 98, 86],
            [146, 98, 78],
            [118, 128, 100],
        ][k];
        s.block(ground, [0., -0.7, long, 1.], 0., 9.6);
        let (rows, big) = match scene {
            Scene::Dragons => (1, 1),
            Scene::Paradise => (2, 3),
            Scene::Saint => (2, 1),
            Scene::Herders => (1, 0),
            _ => (3, 5),
        };
        for r in 0..rows {
            let y = LOW + 2.1 * r as f32;
            let z = 0.9 - 0.36 * r as f32;
            s.block(DUSK, [0., z, long, 0.9], 0., y);
            let n = (long / 1.5) as usize;
            for j in 0..s.steps(n, n, n / 2) {
                let x =
                    long * ((j as f32 + 0.5) / n as f32 - 0.5) + 0.3 * (spread(j + 9 * r) - 0.5);
                let robe = [VERMILION, AZURE, JADE, FLESH, [142, 104, 70]][(j * 3 + r + k) % 5];
                let h = 1.5 + 0.3 * spread(j * 7 + r);
                s.taper(robe, [x, z, 0.72, 0.6], y, y + 0.8 * h, [0.46, 0.34]);
                if s.near() {
                    let q = Vec2::new(x, z);
                    let head = [(0.13, y + 0.78 * h), (0.2, y + 0.9 * h), (0., y + 1.08 * h)];
                    s.post(FLESH, q, &head, s.steps(6, 5, 4));
                }
            }
        }
        let y = LOW + 2.1 * rows as f32 + 0.2;
        for j in 0..big {
            let x = long * ((j as f32 + 0.5) / big as f32 - 0.5);
            let h = (9.2 - y).min(0.95 * long / big as f32);
            let paint = Paint {
                skin: if scene == Scene::Paradise {
                    GILDED
                } else {
                    FLESH
                },
                robe: [VERMILION, [156, 108, 76]][j % 2],
                hair: AZURE,
                fold: [92, 66, 52],
            };
            let at = Vec3::new(x, y - 0.12 * h, 0.1);
            s.carved_figure(Pose::Crossed, paint, at, Vec2::Y, h, [16, 9, 6]);
        }
        match scene {
            Scene::Dragons => {
                // Nine dragons' heads wash the newborn: a real spring runs out of the middle one.
                for j in 0..9 {
                    let x = 0.9 * (j as f32 - 4.);
                    let y = 7.4 + 0.8 * (1. - (x / 4.).powi(2));
                    s.rod(
                        JADE,
                        Vec3::new(x, y, -0.4),
                        Vec3::new(0.8 * x, y - 0.5, 1.2),
                        0.3,
                    );
                }
            }
            Scene::Herders => {
                // The boys and their oxen, who learn to get on.
                for j in 0..5 {
                    let x = 2.5 * j as f32 - 5.;
                    let c = [
                        [84, 70, 58],
                        [112, 94, 74],
                        [142, 124, 100],
                        [176, 160, 136],
                        [212, 202, 184],
                    ][j];
                    s.block(c, [x, 0.8, 1.7, 0.7], 5., 6.1);
                    s.block(c, [x + 1., 0.8, 0.5, 0.45], 5.5, 6.3);
                    for a in [-0.6, 0.6] {
                        s.block(c, [x + a, 0.8, 0.25, 0.5], 4.2, 5.);
                    }
                }
                s.block(DUSK, [0., 0.6, long, 1.1], 3.6, 4.2);
            }
            _ => (),
        }
    });
}

/// Bamboo staging along the wall that is still to be cut.
fn scaffold(s: &mut Site) {
    for i in 3..8 {
        for t in [0.15, 0.5, 0.85] {
            let (p, out) = on_wall(i, t);
            let q = p + out * 2.6;
            s.beam([176, 158, 96], point(q, 0.), point(q, 10.), 0.1);
            for y in [3.4, 6.8] {
                s.block([176, 158, 96], [q.x, q.y - 0.6, 3.4, 1.4], y, y + 0.14);
            }
        }
    }
}
