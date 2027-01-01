//! The pile dwellings of Unteruhldingen: a village that stood in Lake Constance about 975 to 850 BC, and the
//! museum that built it again. `+x` runs out over the water. The model's zero is the lake.
use super::*;

const THATCH: Colour = [150, 128, 88];
const CLAY: Colour = [196, 170, 128];
const LOGS: Colour = [116, 90, 64];
const DECK: f32 = 2.6;

/// The middle of each house, its length and width, and how it is turned.
const HOUSES: [([f32; 4], f32); 12] = [
    ([-14., -22., 9., 6.], 0.1),
    ([-14., -10., 9., 6.], 0.),
    ([-14., 2., 9., 6.], -0.05),
    ([-14., 14., 9., 6.], 0.08),
    ([2., -24., 9., 6.], 0.),
    ([2., -12., 10., 6.4], 0.05),
    ([2., 0., 9., 6.], 0.),
    ([2., 12., 9., 6.], -0.08),
    ([18., -18., 9., 6.], 0.),
    ([18., -6., 9., 6.], 0.06),
    ([18., 6., 10., 6.4], 0.),
    ([18., 18., 9., 6.], -0.04),
];

pub(super) fn village(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    if phase == "lake" {
        // Only the posts' stumps are left, and nobody knows why they stand there.
        s.with_finish(Finish::Timber, |s| {
            for i in 0..40 {
                let p = Vec2::new(-20. + 6.2 * (i % 8) as f32, -20. + 9. * (i / 8) as f32);
                let p = p + Vec2::from_angle(2.4 * i as f32) * 1.4;
                s.block(
                    LOGS,
                    [p.x, p.y, 0.24, 0.24],
                    s.foot(-1.),
                    0.3 + 0.1 * (i % 4) as f32,
                );
            }
        });
        return;
    }
    let shown: &[usize] = match phase {
        "two" => &[1, 5],
        _ => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
    };
    s.with_finish(Finish::Timber, |s| {
        for &i in shown {
            let ([x, z, l, w], yaw) = HOUSES[i];
            platform(s, [x, z, l + 4., w + 3.]);
            s.placed(Vec2::new(x, z), yaw, |s| hut(s, [l, w], i));
        }
        walks(s, phase == "two");
        if phase == "bronze" {
            fence(s);
        }
    });
    boats(s);
}

fn platform(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    s.block(LOGS, [x, z, l, w], DECK - 0.35, DECK);
    for u in bays(l - 0.6, 4) {
        for v in bays(w - 0.6, 3) {
            s.block(LOGS, [x + u, z + v, 0.3, 0.3], s.foot(-1.), DECK - 0.2);
        }
    }
    if s.near() {
        for u in bays(l, 9) {
            s.block(
                [138, 110, 78],
                [x + u, z, 0.3, w - 0.2],
                DECK - 0.02,
                DECK + 0.05,
            );
        }
    }
}

/// A house of posts, wattle and clay, under a steep roof of reeds with crossed poles at its ends.
fn hut(s: &mut Site, [l, w]: [f32; 2], i: usize) {
    let eaves = DECK + 2.1;
    let ridge = DECK + 6.2;
    let wall = if i % 3 == 1 { LOGS } else { CLAY };
    s.block(wall, [0., 0., l - 1., w - 0.8], DECK, eaves + 0.2);
    s.taper(
        THATCH,
        [0., 0., l + 0.8, w + 1.4],
        eaves - 0.3,
        ridge,
        [l + 0.4, 0.2],
    );
    for side in [-1., 1.] {
        let x = side * (0.5 * l - 0.48);
        let gable = [
            Vec2::new(-0.42 * w, 0.),
            Vec2::new(0.42 * w, 0.),
            Vec2::new(0., ridge - eaves - 0.6),
        ];
        s.relief(
            wall,
            Vec3::new(x, eaves, 0.),
            Vec2::new(side, 0.),
            &gable,
            0.12,
        );
        if s.near() {
            for k in [-1., 1.] {
                s.beam(
                    LOGS,
                    Vec3::new(side * (0.5 * l + 0.42), eaves - 0.4, k * (0.5 * w + 0.74)),
                    Vec3::new(side * (0.5 * l + 0.42), ridge + 0.7, -k * 0.5),
                    0.09,
                );
            }
        }
    }
    let ends = [
        Vec2::new(-0.5 * l + 0.6, 0.5 * w - 0.4),
        Vec2::new(0.5 * l - 0.6, 0.5 * w - 0.4),
    ];
    timbers(s, LOGS, ends, Vec2::Y, [DECK, eaves], 4);
    let door = Vec3::new(-0.5 * l + 0.42, DECK, 0.);
    s.square_pane(DARK, door, Vec2::NEG_X, [1.1, 1.8]);
    if i == 5 {
        smoke(s, [190, 188, 184], Vec3::new(0., ridge - 0.2, 0.), 7.);
    }
}

fn walks(s: &mut Site, few: bool) {
    let mut plank = |plan: [f32; 4]| {
        let [x, z, l, w] = plan;
        s.block([138, 110, 78], plan, DECK - 0.3, DECK - 0.02);
        for u in bays(l, (l / 5.).ceil() as usize) {
            for v in bays(w, (w / 5.).ceil() as usize) {
                s.block(LOGS, [x + u, z + v, 0.24, 0.24], s.foot(-1.), DECK - 0.2);
            }
        }
    };
    if few {
        plank([-29., -10., 18., 1.8]);
        plank([-6., -11., 6., 1.8]);
        return;
    }
    plank([-29., -4., 18., 2.]);
    for x in [-21.4, -6., 10.] {
        plank([x, -4., 2., 48.]);
    }
    for z in [-16.6, 6.6] {
        plank([2., z, 46., 1.8]);
    }
}

/// A fence of stakes in the water, against waves and against other people.
fn fence(s: &mut Site) {
    let n = s.steps(90, 50, 26);
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        let p = Vec2::new(1. + 33. * a.cos(), -4. + 32. * a.sin());
        if p.x < -27. {
            continue;
        }
        s.block(
            LOGS,
            [p.x, p.y, 0.3, 0.3],
            s.foot(-1.),
            1.7 + 0.2 * (i % 3) as f32,
        );
    }
}

fn boats(s: &mut Site) {
    for (x, z, yaw) in [(27.4, 0., 1.5), (-8., 22., 0.3)] {
        s.placed(Vec2::new(x, z), yaw, |s| {
            s.taper(LOGS, [0., 0., 5.4, 0.6], -0.2, 0.4, [6.4, 0.9]);
            s.block([84, 62, 44], [0., 0., 5., 0.5], 0.3, 0.45);
        });
    }
}
