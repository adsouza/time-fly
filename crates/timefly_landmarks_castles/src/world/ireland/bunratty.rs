//! Bunratty: a tall block of rooms with a square tower at each corner, joined two and two by a high
//! arch. `+x` is east by south, across the castle, and `-z` is the end with the door.
use super::*;

const PUB: Colour = [232, 186, 82];
const DOOR: Colour = [150, 44, 38];
/// The castle's middle in the landmark's own frame, which holds the inn by the river too.
const AT: Vec2 = Vec2::new(-11., 1.5);
/// The block between the towers, and the four towers.
const BLOCK: [f32; 4] = [0.2, -0.1, 15.6, 23.];
const TOWERS: [[f32; 4]; 4] = [
    [6.9, -10., 6.8, 8.2],
    [-6.8, -10., 6.9, 8.2],
    [-6.8, 9.9, 7.2, 8.1],
    [6.6, 10., 7., 8.],
];
/// The floor of the great hall, the head of its walls, and the head of the towers.
const HALL: f32 = 7.5;
const EAVES: f32 = 17.5;
const HEAD: f32 = 24.;

pub(super) fn castle(s: &mut Site) {
    let phase = s.phase.unwrap_or("today").to_owned();
    s.placed(AT, 0., |s| {
        s.with_finish(Finish::Stone, |s| {
            let ruined = phase == "ruin";
            let stone = if phase == "macnamara" { NEW } else { OLD };
            block(s, stone, ruined);
            towers(s, stone, &phase);
            bawn(s, stone, &phase);
        });
        match phase.as_str() {
            "macnamara" => roof(s, SHINGLE, true),
            "thomond" => roof(s, LEAD, true),
            "neglect" => roof(s, LEAD, false),
            "ruin" => {}
            _ => roof(s, SLATE, true),
        }
        if phase != "ruin" {
            way_in(s);
        }
        match phase.as_str() {
            "thomond" => garden(s),
            "neglect" => creepers(s, 9.),
            "ruin" => creepers(s, 17.),
            "restored" | "today" => flags(s),
            _ => {}
        }
    });
    if phase == "today" {
        inn(s);
    }
}

/// The rooms between the towers: solid while they have a roof, an open shell once it has fallen.
fn block(s: &mut Site, c: Colour, ruined: bool) {
    let [x, z, l, w] = BLOCK;
    if ruined {
        s.block(c, BLOCK, 0., HALL);
        let t = 2.4;
        for side in [-1., 1.] {
            let at = x + side * 0.5 * (l - t);
            let line = [Vec2::new(at, z - 0.5 * w), Vec2::new(at, z + 0.5 * w)];
            let holes = [-3.4, 0., 3.4].map(|u| Opening::new(u, 1.5, 9.2, 12.6, Head::Pointed));
            Pierced {
                line,
                thick: t,
                y: [HALL, 15.6],
            }
            .build(s, c, &holes);
            s.broken(c, [at, z, t, w], 15.5, 1.6);
            s.block(
                c,
                [x, z + side * 0.5 * (w - t), l - 2. * t, t],
                HALL,
                EAVES + 1.,
            );
        }
        s.strewn(c, [x, z, l - 6., w - 6.], HALL, s.steps(22, 12, 5), 1.);
        return;
    }
    s.block(c, BLOCK, 0., EAVES);
    for side in [-1., 1.] {
        let at = x + side * (0.5 * l - 0.3);
        stepped(s, c, [Vec2::new(at, -5.8), Vec2::new(at, 5.8)], EAVES, 1.7);
        // The great hall's tall windows, and small ones for the guards below.
        let wall = Wall::new([x + side * 0.5 * l, 0.], [side, 0.], s.lod);
        for u in [-3.4, 0., 3.4] {
            for v in [-0.42, 0.42] {
                let o = Opening::new(u + v, 0.66, 9.2, 12.8, Head::Pointed);
                s.window([DARK, DRESSED], wall, o);
            }
            let slit = Opening::new(u + 1.7, 0.3, 3.4, 4.8, Head::Flat);
            s.window([DARK, DRESSED], wall, slit);
        }
    }
}

fn towers(s: &mut Site, c: Colour, phase: &str) {
    for (i, rect) in TOWERS.into_iter().enumerate() {
        let [x, z, l, w] = rect;
        s.taper(c, [x, z, l + 0.9, w + 0.9], 0., 2.6, [l, w]);
        s.block(c, rect, 0., HEAD);
        match phase {
            "ruin" => {
                for side in [-1., 1.] {
                    s.broken(c, [x, z + side * (0.5 * w - 0.5), l, 1.], HEAD - 0.1, 1.2);
                    s.broken(c, [x + side * (0.5 * l - 0.5), z, 1., w], HEAD - 0.1, 1.);
                }
            }
            "neglect" => crown(s, c, rect, HEAD, 1.3),
            _ => crown(s, c, rect, HEAD, 1.9),
        }
        // Small lights up every outer face, one above the other, and a pair near the top.
        for (k, (wall, len)) in Wall::sides(rect, s.lod).into_iter().enumerate() {
            for (j, y) in [4.2, 7.8, 11.4, 15., 18.6].into_iter().enumerate() {
                let u = (0.5 * len - 2.1) * if (i + k + j) % 3 == 0 { 0.5 } else { -0.35 };
                let o = Opening::new(u, 0.46, y, y + 1.5, Head::Pointed);
                s.window([DARK, DRESSED], wall, o);
            }
            for v in [-0.5, 0.5] {
                let o = Opening::new(v, 0.6, 20.8, 22.6, Head::Pointed);
                s.window([DARK, DRESSED], wall, o);
            }
        }
    }
    // The arch at each end carries the rooms between the towers' tops.
    for (z, out) in [(-14.1, -1.), (13.95, 1.)] {
        let wall = Wall::new([0., z], [0., out], s.lod);
        let deep = 2.5;
        let (wide, top) = (6.9, 19.7);
        let arch = Opening::new(0., wide, 0., top, Head::Round);
        s.block(c, [0., z - out * 0.5 * deep, wide, deep], top, HEAD);
        wall.arch(s.m.part(c), arch, [wide, top + 0.02], [-deep, 0.]);
        let line = [
            Vec2::new(-0.5 * wide, z - out * 0.3),
            Vec2::new(0.5 * wide, z - out * 0.3),
        ];
        if phase == "ruin" {
            s.broken(c, [0., z - out * 0.5, wide, 1.], HEAD - 0.1, 1.);
        } else {
            stepped(s, c, line, HEAD, if phase == "neglect" { 1.3 } else { 1.9 });
        }
        for u in [-1.6, 0., 1.6] {
            let o = Opening::new(u, 0.7, 20.9, 22.7, Head::Pointed);
            s.window([DARK, DRESSED], wall, o);
        }
        // At the back of the arch, the windows of the rooms on each floor.
        let back = Wall::new([0., 0.5 * out * BLOCK[3] - 0.1], [0., out], s.lod);
        for y in [9., 13.] {
            for v in [-0.5, 0.5] {
                let o = Opening::new(v, 0.7, y, y + 2.2, Head::Pointed);
                s.window([DARK, DRESSED], back, o);
            }
        }
    }
    if phase != "ruin" {
        // The end rooms rise over the hall to the towers' height.
        for z in [-9.9, 9.8] {
            s.block(c, [0., z, 7.2, 4.4], EAVES - 0.4, HEAD - 0.6);
        }
    }
}

/// The hall's long roof, with an eight-sided louvre that lets out the smoke of its open hearth.
fn roof(s: &mut Site, c: Colour, louvre: bool) {
    let [x, z, l, w] = BLOCK;
    s.gabled(c, [x, z, l - 1.8, w - 6.4], [EAVES - 0.1, 22.4]);
    if louvre {
        s.post(OAK, Vec2::new(x, z), &[(0.9, 21.6), (0.9, 23.6)], 8);
        s.post(c, Vec2::new(x, z), &[(1.3, 23.5), (0., 25.2)], 8);
    }
    for [x, z, l, w] in TOWERS {
        s.hipped(c, [x, z, l - 2., w - 2.], [HEAD - 0.05, HEAD + 1.7]);
    }
}

/// A timber stair and a bridge that can be drawn up, to the door on the first floor.
fn way_in(s: &mut Site) {
    let (foot, head, y) = (-23., -16.4, 4.6);
    let n = s.steps(14, 8, 4);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let top = y * (i as f32 + 1.) / n as f32;
        let at = [0., foot + (head - foot) * t, 2.2, (head - foot) / n as f32];
        s.block(OAK, at, (top - 0.35).max(0.), top.max(0.62));
    }
    s.block(
        OAK,
        [0., 0.5 * (head - 11.7), 2.6, head.abs() - 11.6],
        y - 0.3,
        y,
    );
    if s.near() {
        for side in [-1.2, 1.2] {
            let post = |z: f32| Vec3::new(side, 0., z);
            for z in [head, -14.2] {
                s.rod(OAK, post(z), post(z) + Vec3::Y * (y + 1.1), 0.12);
            }
            let up = Vec3::Y * 1.1;
            s.rod(OAK, post(foot) + up, post(head) + Vec3::Y * y + up, 0.07);
            s.rod(
                OAK,
                post(head) + Vec3::Y * y + up,
                post(-11.8) + Vec3::Y * y + up,
                0.07,
            );
        }
    }
    let wall = Wall::new([0., -11.6], [0., -1.], s.lod);
    s.window(
        [OAK, DRESSED],
        wall,
        Opening::new(0., 1.7, y, y + 2.9, Head::Round),
    );
}

/// The low wall round the castle's yard.
fn bawn(s: &mut Site, c: Colour, phase: &str) {
    let line: &[[f32; 2]] = &[
        [12., -14.],
        [15.2, -12.],
        [15.5, 11.6],
        [13.8, 19.2],
        [9.9, 22.9],
        [4.5, 24.1],
        [-20., 24.6],
    ];
    let back: &[[f32; 2]] = &[[-20., 24.6], [-20., -13.7], [-10.6, -14.]];
    for part in [line, back] {
        for w in part.windows(2) {
            let ends = [Vec2::from(w[0]), Vec2::from(w[1])];
            if phase == "ruin" || phase == "neglect" {
                let (way, long) = (ends[1] - ends[0], ends[0].distance(ends[1]));
                let n = ((long / 4.).ceil() as usize).max(1);
                for i in 0..n {
                    let t = |k: usize| ends[0] + way * k as f32 / n as f32;
                    let high = 1. + 1.6 * spread(i * 3 + long as usize);
                    s.walling(c, [t(i), t(i + 1)], 0.9, [0., high]);
                }
                continue;
            }
            let high = if phase == "today" || phase == "restored" {
                2.4
            } else {
                4.2
            };
            s.walling(c, ends, 0.9, [0., high]);
            if phase == "macnamara" || phase == "thomond" {
                stepped(s, c, ends, high, 1.1);
            }
        }
    }
}

/// Lord Thomond's garden: clipped beds beside the castle, and fruit trees.
fn garden(s: &mut Site) {
    for k in 0..4 {
        let z = -9. + 7.4 * k as f32;
        s.block(LEAF, [-15., z, 5.4, 5.4], 0., 0.75);
        if s.near() {
            s.block(STRAW, [-15., z, 3.6, 3.6], 0., 0.8);
            s.post(
                LEAF,
                Vec2::new(-15., z),
                &[(0.9, 0.), (0.7, 1.4), (0., 2.2)],
                8,
            );
        }
    }
    for k in 0..5 {
        s.tree(
            Vec2::new(24. + 4. * (k % 2) as f32, -20. + 9. * k as f32),
            0.,
            5.5,
        );
    }
}

fn creepers(s: &mut Site, high: f32) {
    for (i, rect) in TOWERS.into_iter().enumerate() {
        for (k, (wall, len)) in Wall::sides(rect, s.lod).into_iter().enumerate() {
            if (i * 3 + k) % 4 < 2 {
                let half = 0.5 * len;
                let from = if k % 2 == 0 { -half } else { -0.2 * half };
                ivy(s, wall, [from, from + 1.1 * half], [0., high]);
            }
        }
    }
    let side = Wall::new([-7.6, 0.], [-1., 0.], s.lod);
    ivy(s, side, [-5.5, 2.], [0., 0.8 * high]);
}

fn flags(s: &mut Site) {
    let green = [52, 128, 78];
    let gold = [226, 178, 70];
    for (i, [x, z, ..]) in TOWERS.into_iter().enumerate() {
        let c = if i % 2 == 0 { green } else { gold };
        banner(s, c, Vec3::new(x, HEAD + 1.4, z), 4.6, Vec2::new(0.8, 0.6));
    }
}

/// Durty Nelly's, the yellow inn between the castle and the river.
fn inn(s: &mut Site) {
    let range = |s: &mut Site, at: Vec2, [l, w]: [f32; 2], [eaves, ridge]: [f32; 2]| {
        s.placed(at, 97.8_f32.to_radians(), |s| {
            let rect = [0., 0., l, w];
            s.block(PUB, rect, 0., eaves);
            s.gabled(PUB, [0., 0., l, w], [eaves - 0.02, ridge - 0.15]);
            // Slates lie over the gable, a little wider than the walls.
            for side in [-1., 1.] {
                let foot = side * (0.5 * w + 0.35);
                let quad = [
                    Vec3::new(-0.5 * l - 0.2, eaves - 0.2, foot),
                    Vec3::new(0.5 * l + 0.2, eaves - 0.2, foot),
                    Vec3::new(0.5 * l + 0.2, ridge, 0.),
                    Vec3::new(-0.5 * l - 0.2, ridge, 0.),
                ];
                face(s.m.part(SLATE), &quad, Vec3::Y);
            }
            for side in [-0.5, 0.5] {
                let x = side * (l - 1.6);
                s.block(PUB, [x, 0., 1., 1.5], ridge - 1., ridge + 1.3);
            }
            let floors = [(1., 2.3, Head::Flat), (3.7, 4.8, Head::Flat)];
            s.windows([DARK, LIMEWASH], rect, &floors, [3.6, 1.]);
            let front = Wall::new([0., -0.5 * w], [0., -1.], s.lod);
            s.window(
                [DOOR, LIMEWASH],
                front,
                Opening::new(1.8, 1.2, 0., 2.3, Head::Flat),
            );
        });
    };
    range(s, Vec2::new(16., -1.8), [11., 7.], [4.6, 7.9]);
    range(s, Vec2::new(17.6, 9.4), [13., 7.2], [5.6, 9.]);
    range(s, Vec2::new(19.2, 20.4), [11., 7.], [4.9, 8.2]);
    range(s, Vec2::new(26.2, 20.2), [18., 7.4], [5., 8.2]);
}
