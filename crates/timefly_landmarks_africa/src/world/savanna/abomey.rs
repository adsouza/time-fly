//! The palaces of the kings of Dahomey at Abomey: long low halls behind walls of red earth, with
//! painted animals in square frames on every pillar that say what each king was proud of.
//!
//! `+x` bears 77°, `+z` 167°.
use super::abomey_halls::HALLS;
use super::*;

const RED: Colour = [170, 88, 58];
const DEEP_RED: Colour = [140, 70, 48];

pub(super) fn palace(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    s.with_finish(Finish::Plaster, |s| {
        for (i, h) in HALLS.iter().enumerate() {
            let v = h.map(f32::from);
            let p = Vec2::new(v[0], v[1]) * 0.1;
            if stage == "first" && i % 3 == 1 {
                continue;
            }
            s.placed(p, v[4].to_radians(), |s| {
                hall(s, [0.1 * v[2], 0.1 * v[3]], i, stage)
            });
        }
        fence(s, stage);
        tombs(s, stage);
    });
}

/// A hall with a porch along its long side, `+z`, or along its east if it is longer that way.
fn hall(s: &mut Site, [l, w]: [f32; 2], seed: usize, stage: &str) {
    if w > l {
        s.placed(Vec2::ZERO, 0.5 * PI, |s| hall(s, [w, l], seed, stage));
        return;
    }
    let burnt = stage == "burnt";
    let porch = 0.34 * w;
    let body = [0., -0.5 * porch, l - 1.4, w - porch - 1.2];
    let front = 0.5 * w - 0.8;
    let h = 2.9;
    s.block(DEEP_RED, [0., 0., l - 0.6, w - 0.5], 0., LOW);
    if burnt {
        let n = (l / 3.).ceil() as usize;
        let z = [body[1] - 0.5 * body[3], body[1] + 0.5 * body[3]];
        for k in 0..n {
            for (i, z) in z.into_iter().enumerate() {
                let x = (l - 1.4) * ((k as f32 + 0.5) / n as f32 - 0.5);
                let top = LOW + 0.5 + 2. * spread(seed * 7 + k * 5 + i);
                s.block(DEEP_RED, [x, z, (l - 1.4) / n as f32 - 0.1, 0.7], LOW, top);
            }
        }
        return;
    }
    s.block(RED, body, LOW, h);
    let straw = stage != "now" || seed == 7;
    let c = if straw { STRAW_DARK } else { TIN };
    thatch(
        s,
        c,
        [0., 0., l, w],
        h,
        if straw { 0.42 * w } else { 0.24 * w },
    );
    if !s.near() {
        return;
    }
    let n = ((l - 1.4) / 2.7).round().max(2.) as usize;
    for k in 0..=n {
        let x = (l - 2.2) * (k as f32 / n as f32 - 0.5);
        s.block(RED, [x, front, 0.9, 0.6], LOW, h - 0.3);
        let door = body[1] + 0.5 * body[3];
        if k < n {
            let mid = x + 0.5 * (l - 2.2) / n as f32;
            s.panel(NIGHT, Vec2::new(mid, door), Vec2::Y, [1.1, 1.8], LOW);
        }
        for (row, y) in [LOW + 0.15, LOW + 1.05].into_iter().enumerate() {
            relief(s, Vec3::new(x, y, front + 0.3), seed + k * 3 + row * 5);
        }
    }
}

/// A square of colour with a beast or a thing on it: lion, buffalo, ship, drum, sword.
fn relief(s: &mut Site, at: Vec3, seed: usize) {
    let ink = [
        [56, 82, 128],
        [222, 178, 70],
        [236, 228, 208],
        [60, 48, 44],
        [188, 62, 46],
    ];
    let ground = if seed.is_multiple_of(2) {
        KAOLIN
    } else {
        [214, 168, 96]
    };
    pane(s, ground, at, Vec2::Y, [0.76, 0.76]);
    if !s.full() {
        return;
    }
    let shapes: [&[[f32; 2]]; 4] = [
        // Something on four legs with its tail up.
        &[
            [-0.3, 0.08],
            [-0.2, 0.08],
            [-0.2, 0.26],
            [0.1, 0.26],
            [0.1, 0.08],
            [0.2, 0.08],
            [0.2, 0.36],
            [0.33, 0.44],
            [0.28, 0.6],
            [0.12, 0.5],
            [-0.24, 0.48],
            [-0.32, 0.64],
            [-0.35, 0.6],
            [-0.3, 0.42],
        ],
        // A ship from over the sea.
        &[
            [-0.24, 0.12],
            [0.22, 0.12],
            [0.32, 0.3],
            [0.05, 0.3],
            [0.05, 0.62],
            [-0.02, 0.62],
            [-0.02, 0.3],
            [-0.32, 0.3],
        ],
        // A bird.
        &[
            [-0.32, 0.5],
            [-0.05, 0.3],
            [0.02, 0.14],
            [0.1, 0.3],
            [0.32, 0.34],
            [0.12, 0.44],
            [0.04, 0.6],
            [-0.06, 0.46],
        ],
        // A blade.
        &[
            [-0.05, 0.08],
            [0.05, 0.08],
            [0.05, 0.28],
            [0.2, 0.6],
            [-0.02, 0.68],
            [-0.12, 0.34],
        ],
    ];
    let line: Vec<_> = shapes[seed % 4].iter().map(|&q| Vec2::from(q)).collect();
    s.relief(
        ink[(seed / 2) % 5],
        at + Vec3::Z * 0.05,
        Vec2::Y,
        &line,
        0.05,
    );
}

/// The high wall, thicker at the foot, with a gatehouse on the side of the great square.
fn fence(s: &mut Site, stage: &str) {
    let [x, z] = [61., 64.];
    let corner = [(-x, -z), (x, -z), (x, z), (-x, z)].map(Vec2::from);
    let h = match stage {
        "first" | "guezo" => 5.2,
        "burnt" => 3.6,
        _ => 2.8,
    };
    for i in 0..4 {
        let (a, b) = (corner[i], corner[(i + 1) % 4]);
        for k in 0..12 {
            if i == 2 && (k == 5 || k == 6) {
                continue;
            }
            let worn = if stage == "burnt" {
                0.4 + 0.6 * spread(i * 31 + k * 7)
            } else {
                1.
            };
            let ends = [a.lerp(b, k as f32 / 12.), a.lerp(b, (k + 1) as f32 / 12.)];
            mudwall(s, RED, ends, 0.9, [0., h * worn]);
        }
    }
    let gate = [0., z - 2., 14., 6.];
    if stage == "burnt" {
        return;
    }
    for x in [-5., 5.] {
        s.block(RED, [x, gate[1], 4., 4.6], 0., 3.2);
    }
    thatch(
        s,
        if stage == "now" { TIN } else { STRAW_DARK },
        gate,
        3.6,
        2.6,
    );
}

/// The round houses where a king's spirit rests, their straw nearly down to the ground.
fn tombs(s: &mut Site, stage: &str) {
    if stage == "burnt" {
        return;
    }
    for (i, [x, z]) in [[-44., 24.], [-32., 34.], [-46., 42.]]
        .into_iter()
        .enumerate()
    {
        if stage == "first" && i > 0 {
            break;
        }
        hut(s, [RED, STRAW], Vec2::new(x, z), 0., [3.4, 1.7, 4.2]);
    }
    for i in 0..7 {
        let p = Vec2::new(
            -50. + 15. * i as f32,
            52. * if i % 2 == 0 { 1. } else { -1.12 },
        );
        s.tree(p, 0., 7. + 3. * spread(i * 3));
    }
}
