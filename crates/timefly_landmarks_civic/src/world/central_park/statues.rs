//! The two statues children climb: Alice in Wonderland at her mushroom, and Balto on his rock.
use super::figures::limb;
use super::*;
use timefly_landmarks_kit::crag;

const BRONZE: Colour = [78, 70, 60];
/// Where hands and trousers have rubbed the bronze bright.
const RUBBED: Colour = [152, 126, 96];
const PAVING: Colour = [172, 166, 156];
const PLAQUE: Colour = [64, 62, 58];

/// A mushroom with its foot at `at`, and its cap `r` wide with its top `high` over the ground.
fn mushroom(s: &mut Site, at: [f32; 2], r: f32, high: f32) {
    let y = GROUND;
    let stem = [
        (0.3 * r + 0.08, y),
        (0.24 * r + 0.05, y + 0.4 * high),
        (0.3 * r, y + high - 0.38 * r),
    ];
    s.roundel(BRONZE, at, &stem);
    let cap = [
        (0.3 * r, y + high - 0.4 * r),
        (0.93 * r, y + high - 0.38 * r),
        (r, y + high - 0.26 * r),
        (0.86 * r, y + high - 0.1 * r),
        (0.5 * r, y + high - 0.02 * r),
        (0., y + high),
    ];
    s.roundel(RUBBED, at, &cap);
}

/// José de Creeft's bronze of 1959, seen from the model-boat pond, which is toward `+z`.
pub(super) fn alice(s: &mut Site) {
    let y = GROUND;
    s.with_finish(Finish::Stone, |s| {
        s.ring(PAVING, Vec2::ZERO, [0., 8.6], 0., y + 0.06)
    });
    let base = [(2.9, y + 0.06), (2.7, y + 0.24), (0., y + 0.3)];
    s.turn(BRONZE, [0., 0.], &base);
    // The great mushroom is her seat and the tea party's table.
    mushroom(s, [0., 0.1], 1.6, 1.65);
    mushroom(s, [0.75, 1.35], 0.62, 1.3);
    mushroom(s, [0.2, 1.75], 0.42, 0.82);
    mushroom(s, [-1.5, -1.35], 0.6, 1.1);
    let top = y + 1.62;
    // Alice: her full skirt, her apron, her long hair and her open arms.
    let skirt = [
        (0.92, top),
        (0.8, top + 0.22),
        (0.34, top + 0.6),
        (0.27, top + 0.78),
        (0.33, top + 1.05),
        (0.12, top + 1.2),
    ];
    s.roundel(BRONZE, [0., -0.15], &skirt);
    let head = [
        (0.08, top + 1.18),
        (0.19, top + 1.32),
        (0.2, top + 1.48),
        (0.12, top + 1.63),
        (0., top + 1.68),
    ];
    s.roundel(BRONZE, [0., -0.12], &head);
    s.taper(
        BRONZE,
        [0., -0.36, 0.5, 0.2],
        top + 0.72,
        top + 1.55,
        [0.3, 0.14],
    );
    for side in [-1., 1.] {
        let shoulder = Vec3::new(0.28 * side, top + 1.05, -0.12);
        let elbow = Vec3::new(0.62 * side, top + 0.72, 0.1);
        let hand = Vec3::new(1.12 * side, top + 0.42, 0.32);
        s.rod(BRONZE, shoulder, elbow, 0.08);
        s.rod(BRONZE, elbow, hand, 0.065);
        let knee = Vec3::new(0.2 * side, top + 0.14, 0.75);
        s.rod(BRONZE, Vec3::new(0.18 * side, top + 0.2, 0.1), knee, 0.12);
        s.rod(BRONZE, knee, Vec3::new(0.2 * side, top - 0.3, 1.42), 0.08);
    }
    // The White Rabbit, who looks at his watch.
    let rabbit = [-1.95, 0.75];
    s.roundel(
        BRONZE,
        rabbit,
        &[
            (0.42, y + 0.2),
            (0.34, y + 0.8),
            (0.4, y + 1.2),
            (0.16, y + 1.5),
            (0.24, y + 1.68),
            (0.2, y + 1.9),
            (0., y + 2.02),
        ],
    );
    for lean in [-0.14, 0.12] {
        let foot = Vec3::new(rabbit[0] + 0.5 * lean, y + 1.9, rabbit[1] - 0.05);
        s.rod(BRONZE, foot, foot + Vec3::new(lean, 0.62, -0.1), 0.07);
    }
    s.rod(
        BRONZE,
        Vec3::new(-1.85, y + 1.2, 1.),
        Vec3::new(-1.35, y + 1.32, 1.15),
        0.08,
    );
    s.roundel(
        RUBBED,
        [-1.3, 1.15],
        &[(0.1, y + 1.28), (0.1, y + 1.36), (0., y + 1.37)],
    );
    // The Mad Hatter, with the price still in his hat.
    let hatter = [1.95, 0.7];
    s.roundel(
        BRONZE,
        hatter,
        &[
            (0.5, y + 0.2),
            (0.4, y + 0.7),
            (0.42, y + 1.2),
            (0.16, y + 1.45),
            (0.27, y + 1.65),
            (0.25, y + 1.9),
        ],
    );
    s.roundel(
        BRONZE,
        hatter,
        &[
            (0.46, y + 1.86),
            (0.44, y + 1.92),
            (0.27, y + 1.94),
            (0.33, y + 2.42),
            (0., y + 2.44),
        ],
    );
    s.rod(
        BRONZE,
        Vec3::new(1.7, y + 1.2, 0.95),
        Vec3::new(1.15, y + 1.72, 0.75),
        0.09,
    );
    // The Cheshire Cat grins from its tree behind her, and the Dormouse has the best of the tea.
    s.roundel(
        BRONZE,
        [-0.75, -0.95],
        &[
            (0.32, y + 0.2),
            (0.2, y + 1.3),
            (0.16, y + 2.4),
            (0.3, y + 2.6),
            (0., y + 2.75),
        ],
    );
    for (a, high) in [(1.4_f32, 2.95), (2.6, 3.1), (3.8, 2.85), (5.2, 3.)] {
        let way = Vec2::from_angle(a) * 0.62;
        let tip = Vec3::new(-0.75 + way.x, y + high, -0.95 + way.y);
        s.rod(BRONZE, Vec3::new(-0.75, y + 2.3, -0.95), tip, 0.07);
        if s.near() {
            s.roundel(
                BRONZE,
                [tip.x, tip.z],
                &[(0.05, tip.y - 0.15), (0.22, tip.y), (0., tip.y + 0.14)],
            );
        }
    }
    s.roundel(
        BRONZE,
        [-0.55, -0.62],
        &[
            (0.16, y + 2.2),
            (0.22, y + 2.35),
            (0.14, y + 2.5),
            (0., y + 2.54),
        ],
    );
    s.roundel(
        BRONZE,
        [-0.62, 0.95],
        &[
            (0.14, top),
            (0.15, top + 0.14),
            (0.05, top + 0.26),
            (0., top + 0.3),
        ],
    );
    // The round bench the terrace is built about, with verses from the book cut in its granite.
    if s.near() {
        for k in 0..16 {
            if k % 4 == 1 {
                continue;
            }
            let [a, b] = [radial(k, 16) * 7.9, radial(k + 1, 16) * 7.9].map(|p| p.rotate(Vec2::Y));
            s.with_finish(Finish::Stone, |s| {
                s.strip([158, 152, 144], [a, b], [y, y + 0.46], 0.5)
            });
        }
    }
}

/// Frederick Roth's sled dog of 1925 on an outcrop beside the path. He looks along `+x`.
pub(super) fn balto(s: &mut Site) {
    let y = GRASS;
    outcrop(s);
    let rock = y + 1.62;
    // Ice and torn traces under his feet.
    s.taper(
        BRONZE,
        [0., 0., 1.75, 0.7],
        rock - 0.15,
        rock + 0.12,
        [1.5, 0.5],
    );
    let foot = rock + 0.1;
    let shin = |x: f32, z: f32| {
        [
            Vec3::new(x, foot, z),
            Vec3::new(x + 0.02, foot + 0.55, 0.9 * z),
        ]
    };
    for (x, z) in [(0.42, -0.13), (0.48, 0.13), (-0.5, -0.15), (-0.42, 0.15)] {
        let [a, b] = shin(x, z);
        s.beam(BRONZE, a, b, 0.065);
        s.rod(BRONZE, a, a + Vec3::X * 0.1, 0.06);
    }
    for z in [-0.12, 0.12] {
        s.rod(
            BRONZE,
            Vec3::new(-0.42, foot + 0.32, z),
            Vec3::new(-0.34, foot + 0.66, z),
            0.12,
        );
    }
    // His back, his deep chest and the ruff of his neck.
    let body = [
        (Vec3::new(-0.52, foot + 0.72, 0.), 0.17),
        (Vec3::new(-0.3, foot + 0.74, 0.), 0.2),
        (Vec3::new(0.05, foot + 0.72, 0.), 0.21),
        (Vec3::new(0.36, foot + 0.74, 0.), 0.26),
        (Vec3::new(0.52, foot + 0.86, 0.), 0.23),
        (Vec3::new(0.66, foot + 1.08, 0.), 0.18),
        (Vec3::new(0.76, foot + 1.2, 0.), 0.15),
        (Vec3::new(0.93, foot + 1.18, 0.), 0.08),
        (Vec3::new(1.02, foot + 1.16, 0.), 0.055),
    ];
    let c = if s.near() { RUBBED } else { BRONZE };
    limb(s, &body[..5], c);
    limb(s, &body[4..], BRONZE);
    for z in [-0.09, 0.09] {
        let ear = Vec3::new(0.72, foot + 1.3, z);
        s.rod(
            BRONZE,
            ear,
            ear + Vec3::new(-0.02, 0.17, 0.02 * z.signum()),
            0.045,
        );
    }
    // His tail curls over his back.
    let tail = [
        (Vec3::new(-0.62, foot + 0.8, 0.), 0.09),
        (Vec3::new(-0.76, foot + 0.98, 0.), 0.11),
        (Vec3::new(-0.7, foot + 1.16, 0.), 0.11),
        (Vec3::new(-0.5, foot + 1.14, 0.), 0.07),
    ];
    limb(s, &tail, BRONZE);
    s.m.collide(Vec3::new(0.1, foot + 0.75, 0.), Vec3::new(1.4, 0.7, 0.5));
}

/// The schist he stands on, with a slate let into its face.
fn outcrop(s: &mut Site) {
    let y = GRASS;
    let height = |x: f32, z: f32| {
        let r = Vec2::new(x / 3.6, (z + 0.6) / 2.5).length();
        let dome = (1. - r * r).max(-0.3);
        y + 1.7 * dome.min(0.92 + 0.08 * dome)
    };
    let step = 1.2;
    for i in -3..3 {
        for k in -3..3 {
            let at = |i: i32, k: i32| {
                let (x, z) = (i as f32 * step, k as f32 * step - 0.6);
                Vec3::new(x, height(x, z), z)
            };
            let quad = [at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)];
            // Its top is left as it is, for the statue to stand on.
            let free = quad.map(|p| if p.xz().length() < 1.3 { 0. } else { 0.45 });
            crag::crag(&mut s.m, &quad, free);
            let high = 0.25 * quad.iter().map(|p| p.y).sum::<f32>();
            if high > y + 0.2 {
                let mid = 0.5 * (quad[0] + quad[2]);
                s.m.collide(mid.with_y(0.5 * high), Vec3::new(step, high, step));
            }
        }
    }
    s.relief(
        PLAQUE,
        Vec3::new(0.7, y + 0.35, 1.45),
        Vec2::Y,
        &[
            Vec2::new(-0.6, 0.),
            Vec2::new(0.6, 0.),
            Vec2::new(0.6, 0.8),
            Vec2::new(-0.6, 0.8),
        ],
        0.12,
    );
}
