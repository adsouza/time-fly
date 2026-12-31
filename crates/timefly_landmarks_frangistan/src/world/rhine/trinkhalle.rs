//! The Trinkhalle at Baden-Baden: a long open hall of sixteen columns where people walked up and down with
//! a glass of hot spring water, and fourteen big paintings of the country's legends to look at meanwhile.
//! `+z` is the front, toward the river, and `+x` runs along it.
use super::*;

const STONE: Colour = [222, 200, 164];
const WARM: Colour = [204, 160, 118];
const HALF: f32 = 45.;
/// The front columns' line, the painted wall's face, and the floor.
const FRONT: f32 = 5.4;
const WALL: f32 = -3.4;
const FLOOR: f32 = 1.5;
const TOP: f32 = 11.6;

pub(super) fn arcade(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        s.block(STONE, [0., 1., 2. * HALF, 10.6], 0., FLOOR);
        s.stairs([0., FRONT + 2.8, 26., 3.6], 0., FLOOR);
        s.block(WARM, [0., WALL - 0.8, 2. * HALF, 1.6], 0., TOP);
        columns(s);
        ends(s);
        pediment(s);
        pump_room(s);
    });
    for i in 0..14 {
        let x = bay(if i < 7 { i } else { i + 1 });
        painting(s, x, i);
    }
    for (i, x) in [-39., -27., 27., 39.].into_iter().enumerate() {
        s.block(TURF, [x, 14.6, 9., 6.], 0., 0.66);
        tree(s, Vec2::new(x, 15.), 7., i);
    }
}

/// The middle of the bay `i`, of fifteen between sixteen columns.
fn bay(i: usize) -> f32 {
    2. * (HALF - 3.) * ((i as f32 + 0.5) / 15. - 0.5)
}

/// Columns with leaves on their heads, and flat brick arches from one to the next.
fn columns(s: &mut Site) {
    let step = 2. * (HALF - 3.) / 15.;
    for i in 0..16 {
        let x = bay(i) - 0.5 * step;
        s.block(STONE, [x, FRONT, 1.5, 1.5], FLOOR, FLOOR + 0.5);
        s.post(
            STONE,
            Vec2::new(x, FRONT),
            &[
                (0.6, FLOOR + 0.5),
                (0.52, FLOOR + 1.),
                (0.46, 7.2),
                (0.5, 7.3),
                (0.8, 8.3),
            ],
            s.steps(14, 10, 6),
        );
        s.block(STONE, [x, FRONT, 1.7, 1.7], 8.3, 8.6);
        if i < 15 {
            let n = s.steps(14, 7, 2);
            for k in 0..n {
                let u = (k as f32 + 0.5) / n as f32;
                let y = 8.6 + 1.3 * (1. - (2. * u - 1.).powi(2));
                s.block(WARM, [x + step * u, FRONT, step / n as f32, 1.1], y, TOP);
            }
        }
    }
    s.block(STONE, [0., 1., 2. * HALF + 1., 11.4], TOP, TOP + 0.7);
    s.taper(
        SLATE,
        [0., 1., 2. * HALF, 10.6],
        TOP + 0.7,
        TOP + 3.,
        [2. * HALF - 8., 1.],
    );
    // The coffers of the ceiling hang between the beams.
    for i in 0..if s.near() { 16 } else { 0 } {
        s.block(WARM, [bay(i) - 0.5 * step, 1., 0.5, 8.], TOP - 0.4, TOP);
    }
}

fn ends(s: &mut Site) {
    for side in [-1., 1.] {
        let x = side * (HALF - 1.2);
        s.placed(Vec2::new(x, 1.), 0.5 * PI, |s| {
            s.bay(WARM, Vec2::ZERO, 0., [4.6, 8.4, TOP], [4.4, 2.4], false);
        });
        s.block(STONE, [x, FRONT, 2.8, 1.8], 0., TOP);
    }
}

/// The gable over the middle: the nymph of the spring among those who came to be cured.
fn pediment(s: &mut Site) {
    let y = TOP + 0.7;
    s.with_finish(Finish::Stone, |s| {
        let line = [
            Vec2::new(-10., y),
            Vec2::new(10., y),
            Vec2::new(0., y + 4.2),
        ];
        let at = |p: Vec2, z: f32| Vec3::new(p.x, p.y, z);
        for (z, out) in [(FRONT + 0.7, Vec3::Z), (FRONT - 3.4, Vec3::NEG_Z)] {
            face(s.m.part(STONE), &line.map(|p| at(p, z)), out);
        }
        s.taper(STONE, [0., FRONT - 1.35, 19.6, 4.], y, y + 4.1, [0.2, 4.]);
    });
    if !s.near() {
        return;
    }
    let z = FRONT + 0.74;
    for (i, h) in [1., 1.5, 1.9, 2.9, 1.9, 1.5, 1.].into_iter().enumerate() {
        let x = 2. * (i as f32 - 3.);
        s.post(
            tone(STONE, 18),
            Vec2::new(x, z),
            &[
                (0.2 * h, y + 0.1),
                (0.13 * h, y + 0.6 * h),
                (0.09 * h, y + 0.78 * h),
                (0., y + h),
            ],
            6,
        );
    }
}

/// The room behind, where the water was drawn.
fn pump_room(s: &mut Site) {
    Range {
        walls: Walls {
            wall: WARM,
            trim: STONE,
            roof: SLATE,
            pane: PANE,
        },
        plan: [0., -13.6, 30., 17.6],
        foot: 0.,
        eaves: 10.6,
        ridge: 14.4,
        top: Top::Hip,
        rows: &[[2.6, 4.6]],
        wide: 1.9,
        bay: 5.,
        arched: true,
        dormers: false,
        chimneys: 0,
    }
    .build(s);
    let at = Vec3::new(0., FLOOR, WALL);
    s.light(STONE, at, Vec2::Y, [4., 6.6], false);
    s.light(DARK, at + Vec3::Z * 0.06, Vec2::Y, [2.8, 5.6], false);
}

/// One legend: a frame, a sky, hills or a wood, a castle or a lake, and two or three people.
fn painting(s: &mut Site, x: f32, i: usize) {
    let at = |d: f32| Vec3::new(x, 0., WALL + 0.02 * d);
    s.patch(GOLD, at(1.), Vec2::Y, [-2.3, 2.3], [3.5, 7.9]);
    let sky = [[142, 172, 196], [214, 180, 138], [104, 120, 154]][i % 3];
    s.patch(sky, at(2.), Vec2::Y, [-2.1, 2.1], [3.7, 7.7]);
    if !s.near() {
        return;
    }
    let hills = [[88, 112, 84], [104, 116, 126], [70, 92, 70]][i % 3];
    let mut fill = |c: Colour, d: f32, line: &[[f32; 2]]| {
        let line: Vec<_> = line
            .iter()
            .map(|p| at(d) + Vec3::new(p[0], p[1], 0.))
            .collect();
        face(s.m.part(c), &line, Vec3::Z);
    };
    let tip = -1.2 + 0.6 * (i % 5) as f32;
    fill(
        hills,
        3.,
        &[[-2.1, 3.7], [2.1, 3.7], [2.1, 5.3], [tip, 6.4], [-2.1, 5.]],
    );
    let ground = if i % 4 == 1 {
        [112, 148, 160]
    } else {
        [120, 104, 70]
    };
    fill(
        ground,
        4.,
        &[[-2.1, 3.7], [2.1, 3.7], [2.1, 4.5], [-2.1, 4.7]],
    );
    if i.is_multiple_of(2) {
        // A castle on the hill.
        let c = [188, 166, 136];
        fill(
            c,
            5.,
            &[
                [tip - 0.5, 6.],
                [tip + 0.4, 6.],
                [tip + 0.4, 6.7],
                [tip - 0.5, 6.7],
            ],
        );
        fill(
            c,
            5.,
            &[
                [tip - 0.5, 6.7],
                [tip - 0.2, 6.7],
                [tip - 0.2, 7.3],
                [tip - 0.5, 7.3],
            ],
        );
    } else {
        // Tall firs at the side.
        for u in [-1.7, -1.1, 1.6] {
            fill(
                [48, 70, 54],
                5.,
                &[[u - 0.4, 4.4], [u + 0.4, 4.4], [u, 6.9]],
            );
        }
    }
    let robes = [
        [168, 62, 54],
        [230, 220, 200],
        [66, 86, 132],
        [198, 152, 72],
    ];
    for k in 0..2 + i % 2 {
        let u = -0.7 + 0.75 * k as f32;
        let h = 1.5 + 0.12 * ((i + k) % 3) as f32;
        let c = robes[(i + k) % 4];
        let w = 0.22;
        fill(
            c,
            6.,
            &[
                [u - 1.3 * w, 4.1],
                [u + 1.3 * w, 4.1],
                [u + 0.7 * w, 4.1 + 0.8 * h],
                [u - 0.7 * w, 4.1 + 0.8 * h],
            ],
        );
        let head = 4.1 + 0.82 * h;
        fill(
            [222, 180, 146],
            7.,
            &[
                [u - 0.12, head],
                [u + 0.12, head],
                [u + 0.1, head + 0.27],
                [u - 0.1, head + 0.27],
            ],
        );
    }
}
