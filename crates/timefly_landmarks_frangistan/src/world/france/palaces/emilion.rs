//! The church of Saint-Émilion that nobody built: it was dug, all in one piece, into the cliff under
//! the town. A bell tower stands on its roof. The mouth looks along `+z`, and the fly can go in.
use super::*;

const ROCK: Colour = [206, 188, 150];
const HEWN: Colour = [216, 200, 164];
const OLD: Colour = [190, 174, 140];
/// The church's half width, its front and its back, the floor and the vault.
const HALF: f32 = 10.;
const FRONT: f32 = 20.;
const BACK: f32 = -18.;
const FLOOR: f32 = LOW;
const VAULT: f32 = 12.4;
/// The top of the cliff.
const CLIFF: f32 = 15.;

pub(super) fn church(s: &mut Site) {
    let done = s.phase != Some("dug");
    s.block([196, 182, 152], [0., 0., 74., 66.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        // The rock on both sides, behind and over the church.
        for side in [-1., 1.] {
            s.block(ROCK, [side * 23., 1., 26., 38.], 0., CLIFF);
        }
        s.block(ROCK, [0., -25.5, 72., 15.], 0., CLIFF);
        // The cliff's face is rough, and breaks off lower at both ends.
        for i in 0..s.steps(16, 10, 6) {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let k = (i / 2) as f32;
            let high = [11., 13.6, 8., 12.4, 14.4, 6.6, 10., 4.4][i / 2];
            let deep = 1.2 + 0.9 * ((i * 7) % 4) as f32;
            s.taper(
                ROCK,
                [side * (13.4 + 3.1 * k), FRONT + 0.4, 4.2, 2. * deep],
                0.,
                high,
                [3., deep],
            );
        }
        s.block(ROCK, [0., 1., 20., 38.], VAULT + 0.2, CLIFF);
        front(s);
    });
    s.block(TURF, [0., -9., 70., 46.], CLIFF, CLIFF + 0.3);
    nave(s);
    tower(s, done);
    houses(s);
    if s.phase == Some("now") {
        // Bands of steel hold the four pillars under the tower.
        for (x, z) in [(-3.4, -4.), (3.4, -4.), (-3.4, 3.), (3.4, 3.)] {
            for y in [3., 5.4, 7.8] {
                s.block([112, 116, 122], [x, z, 3., 3.], y, y + 0.35);
            }
        }
        for i in 0..s.steps(8, 5, 0) {
            let p = Vec2::new(-28. + 8. * i as f32, 29.);
            s.block([186, 60, 54], [p.x, p.y, 2.6, 2.6], 3., 3.3);
            s.rod(DARK, point(p, LOW), point(p, 3.2), 0.05);
        }
    }
}

/// The front: a carved door and three tall windows cut through the rock.
fn front(s: &mut Site) {
    let z = FRONT - 0.8;
    // Wall in strips between the openings.
    for (x, l) in [(-9., 2.), (9., 2.), (-3.2, 3.2), (3.2, 3.2)] {
        s.block(HEWN, [x, z, l, 1.6], 0., VAULT + 0.2);
    }
    for (x, wide, lo, hi) in [
        (0., 3.2, 5.6, VAULT + 0.2),
        (-6.4, 3.2, 0., 3.),
        (6.4, 3.2, 0., 3.),
        (-6.4, 3.2, 9.4, VAULT + 0.2),
        (6.4, 3.2, 9.4, VAULT + 0.2),
    ] {
        s.block(HEWN, [x, z, wide, 1.6], lo, hi);
    }
    for side in [-1., 1.] {
        for x in [-6.4, 6.4] {
            s.block(OLD, [x + side * 1.3, z, 0.6, 1.4], 3., 9.4);
        }
        s.block(OLD, [side * 2., FRONT + 0.1, 0.7, 0.7], 0., 5.4);
    }
    if s.near() {
        // The day the dead get up, over the door.
        let figure = [184, 168, 132];
        for i in 0..7 {
            let x = (i as f32 - 3.) * 0.62;
            s.post(
                figure,
                Vec2::new(x, FRONT + 0.05),
                &[(0.2, 5.9), (0.16, 6.6), (0.08, 6.8), (0.13, 7.), (0., 7.2)],
                5,
            );
        }
        for (x, y) in [(-8., 5.), (8., 5.), (-3.2, 8.6), (3.2, 8.6)] {
            s.light(DARK, Vec3::new(x, y, FRONT), Vec2::Y, [0.9, 2.2], true);
        }
    }
}

/// Two rows of square pillars left standing in the rock, round vaults between them, and angels.
fn nave(s: &mut Site) {
    for side in [-1., 1.] {
        for i in 0..5 {
            let z = -11. + 7. * i as f32;
            s.block(HEWN, [side * 3.4, z, 2.6, 2.6], 0., VAULT + 0.2);
        }
    }
    // The vaults, seen from under them: a long one in the middle and one over each aisle.
    let n = s.steps(8, 5, 3);
    for (x, half, spring) in [(0., 2.1, 9.8), (-7.4, 2.6, 8.8), (7.4, 2.6, 8.8)] {
        for i in 0..n {
            let at = |i: usize, z: f32| {
                let a = PI * i as f32 / n as f32;
                Vec3::new(x + half * a.cos(), spring + (VAULT - spring) * a.sin(), z)
            };
            let quad = [
                at(i, BACK),
                at(i, FRONT - 1.6),
                at(i + 1, FRONT - 1.6),
                at(i + 1, BACK),
            ];
            let mid = 0.25 * (quad[0] + quad[1] + quad[2] + quad[3]);
            face(
                s.m.part(HEWN),
                &quad,
                Vec3::new(x, spring - 2., mid.z) - mid,
            );
        }
        for side in [-1., 1.] {
            let u = x + side * half;
            s.m.collide(
                Vec3::new(u - side * 0.2, 0.5 * (spring + 1.4 + VAULT), 1.),
                Vec3::new(0.4, VAULT - spring - 1.4, 36.),
            );
        }
    }
    s.block(HEWN, [0., BACK - 0.4, 20., 0.6], 0., VAULT);
    s.block(OLD, [0., BACK + 2.4, 3.6, 1.4], FLOOR, FLOOR + 1.1);
    if s.near() {
        // Two angels with four wings each, on the vault's end wall.
        let ochre = [176, 112, 72];
        for side in [-1., 1.] {
            let at = Vec3::new(side * 1.2, 7.4, BACK + 0.02);
            s.medal(ochre, at + Vec3::Y * 1.5, Vec2::Y, 0.26);
            s.light(ochre, at, Vec2::Y, [0.5, 1.4], true);
            for w in [-1., 1.] {
                s.light(
                    [198, 150, 104],
                    at + Vec3::new(w * 0.55, 0.2, 0.),
                    Vec2::Y,
                    [0.36, 1.7],
                    true,
                );
            }
        }
    }
    let lamp = Vec3::new(1.0, 0.8, 0.54) * 0.5;
    for z in [-14., -4., 6.] {
        s.m.light_in(
            lamp,
            Vec3::new(0., 7., z),
            13.,
            [Vec3::new(-HALF, 0., BACK), Vec3::new(HALF, VAULT, FRONT)],
        );
    }
}

/// The bell tower on the cliff, 68 m over the square below.
fn tower(s: &mut Site, done: bool) {
    let p = Vec2::new(0., -1.);
    s.placed(p, 0., |s| {
        s.with_finish(Finish::Stone, |s| {
            s.block(OLD, [0., 0., 12., 12.], CLIFF, CLIFF + 6.);
            s.block(
                HEWN,
                [0., 0., 10., 10.],
                CLIFF + 6.,
                if done { 45. } else { 34. },
            );
            for side in [-1., 1.] {
                for w in [-1., 1.] {
                    s.block(
                        OLD,
                        [side * 5.2, w * 5.2, 2., 2.],
                        CLIFF,
                        if done { 42. } else { 30. },
                    );
                }
            }
        });
        s.louvres(Vec2::ZERO, 5., [2., 1.7, 25., 6.], false);
        if !done {
            s.steep([148, 96, 74], Vec2::ZERO, [7.4, 34., 39.], 4);
            return;
        }
        s.louvres(Vec2::ZERO, 5., [2., 1.8, 35., 7.6], true);
        s.block(OLD, [0., 0., 11., 11.], 45., 46.);
        for side in [-1., 1.] {
            for w in [-1., 1.] {
                s.steep(OLD, Vec2::new(side * 4.6, w * 4.6), [0.9, 46., 51.], 4);
            }
        }
        s.steep(HEWN, Vec2::ZERO, [4.8, 46., 67.], 8);
        for k in 0..s.steps(12, 6, 0) {
            let y = 48. + 1.4 * k as f32;
            let r = 4.8 * (67. - y) / 21.;
            for i in 0..4 {
                let q = radial(i, 4) * r;
                s.block(OLD, [q.x, q.y, 0.3, 0.3], y, y + 0.4);
            }
        }
        s.rod(DARK, Vec3::Y * 66.6, Vec3::Y * 68., 0.1);
    });
}

/// Houses of the town on the cliff, and one built against it.
fn houses(s: &mut Site) {
    let walls = Walls {
        wall: [220, 202, 164],
        trim: [204, 186, 148],
        roof: [176, 112, 82],
        pane: [70, 66, 62],
    };
    for (x, z, l, w, lo, high) in [
        (-24., -18., 14., 10., CLIFF, 7.),
        (25., -16., 16., 11., CLIFF, 6.),
        (-25., 2., 12., 9., CLIFF, 5.6),
        (24., 4., 13., 9., CLIFF, 7.6),
    ] {
        Range {
            walls,
            plan: [x, z, l, w],
            foot: lo,
            eaves: lo + high,
            ridge: lo + high + 2.6,
            top: Top::Gable,
            rows: &[[1.2, 2.], [4., 1.2]],
            wide: 1.,
            bay: 3.6,
            arched: false,
            dormers: false,
            chimneys: 1,
        }
        .build(s);
    }
}
