//! Buhen, the greatest of Egypt's forts at the Second Cataract: a square of mud brick by the Nile,
//! with a ditch cut in the rock, and a longer wall round the town. `+x` is toward the river, and
//! `+z` upstream.
use super::*;
use timefly_landmarks_kit::world::masonry::arabia::{pane, worn_wall};

const ROCK: Colour = [186, 158, 116];
const WASHED: Colour = [222, 206, 172];
const BRICKS: Colour = [174, 142, 102];
const SANDY: Colour = [196, 168, 122];
const ROOFS: Colour = [158, 130, 94];
const SANDSTONE: Colour = [214, 184, 136];
const DOOR: Colour = [98, 72, 50];

/// The ground over the ditches' floor.
const FLOOR: f32 = 2.4;
/// The fort: its landward and river sides, and half its length along the river.
const BACK: f32 = -54.;
const FRONT: f32 = 84.;
const HALF: f32 = 75.;
/// The town's wall: its landward side and half its length.
const TOWN: f32 = -80.;
const LONG: f32 = 200.;
const HIGH: f32 = FLOOR + 10.;
const RIVER_GATES: [f32; 2] = [-34., 34.];

pub(super) fn fortress(s: &mut Site) {
    let phase = s.phase.unwrap_or("great");
    let ruined = phase == "ruin";
    let town = phase != "first";
    ground(s, town);
    if ruined {
        ruin(s);
        return;
    }
    s.with_finish(Finish::Plaster, |s| {
        inner_walls(s);
        if town {
            outer_wall(s);
        }
        streets(s, phase == "kingdom");
        if town {
            huts(s, if phase == "kingdom" { 70 } else { 50 });
        }
    });
    if phase == "kingdom" {
        temple(s, 1.);
    }
    boats(s);
}

/// A course round three sides, from the river to the river, with a gate `gap` wide each way in
/// the middle of the landward side.
fn landward([back, front]: [f32; 2], half: f32, gap: f32) -> [Course; 2] {
    let west = Vec2::NEG_X;
    let v = Vec2::new;
    [
        vec![
            (v(front, -half), Vec2::NEG_Y),
            (v(back, -half), west + Vec2::NEG_Y),
            (v(back, -gap), west),
        ],
        vec![
            (v(back, gap), west),
            (v(back, half), west + Vec2::Y),
            (v(front, half), Vec2::Y),
        ],
    ]
}

/// The rock the fort stands on, its ditch, the town's ground and the bank outside.
fn ground(s: &mut Site, town: bool) {
    let slab = |s: &mut Site, [x0, x1]: [f32; 2], [z0, z1]: [f32; 2]| {
        let at = [0.5 * (x0 + x1), 0.5 * (z0 + z1), x1 - x0, z1 - z0];
        s.block(ROCK, at, 0., FLOOR);
    };
    let edge = FRONT + 4.;
    slab(s, [BACK - 5., edge], [-HALF - 5., HALF + 5.]);
    let near = HALF + 12.;
    if town {
        slab(s, [TOWN - 1.5, BACK - 12.], [-LONG - 1.5, LONG + 1.5]);
        for side in [-1., 1.] {
            let z = [side * near, side * (LONG + 1.5)];
            slab(s, [BACK - 12., edge], [z[0].min(z[1]), z[0].max(z[1])]);
        }
    }
    // The bank on the far side of the ditch, which falls away to the desert.
    let (line, out) = if town {
        (landward([TOWN, edge], LONG, 9.), 8.)
    } else {
        (landward([BACK, edge], HALF, 5.), 12.)
    };
    let bank = [[out, 0.], [out, FLOOR], [out + 2., FLOOR], [out + 11., 0.]];
    for side in &line {
        swath(s, ROCK, side, &bank, true);
    }
    // The ways over the ditch, and down to the river.
    let over = 5. + 12.;
    s.block(ROCK, [BACK - 0.5 * over, 0., over, 9.6], 0., FLOOR);
    if !town {
        let foot = [
            (Vec2::new(BACK - 12., -5.), Vec2::NEG_X),
            (Vec2::new(BACK - 12., 5.), Vec2::NEG_X),
        ];
        swath(
            s,
            ROCK,
            &foot,
            &[[0., 0.], [0., FLOOR], [2., FLOOR], [11., 0.]],
            true,
        );
    }
    let long = if town { LONG } else { HALF } + 5.;
    let shore = [
        (Vec2::new(edge, -long), Vec2::X),
        (Vec2::new(edge, long), Vec2::X),
    ];
    swath(
        s,
        ROCK,
        &shore,
        &[[-0.1, 0.], [-0.1, FLOOR], [0., FLOOR], [9., 0.]],
        true,
    );
    // Stone quays below the two river gates.
    for z in RIVER_GATES {
        s.taper(SANDSTONE, [98., z, 27., 9.], 0., FLOOR, [26., 7.6]);
    }
}

/// Square towers along a course, which stand `deep` out of the wall.
fn towers(s: &mut Site, course: &Course, gap: f32, [wide, deep]: [f32; 2], top: f32) {
    for step in course.windows(2) {
        let (a, b) = (step[0].0, step[1].0);
        let out = if (a.x - b.x).abs() < 0.1 {
            Vec2::X * step[0].1.x.signum()
        } else {
            Vec2::Y * step[0].1.y.signum()
        };
        let long = a.distance(b);
        let n = (long / gap).floor().max(1.) as usize;
        for i in 0..n {
            let p = a.lerp(b, (i as f32 + 0.5) / n as f32) + out * (0.5 * deep - 0.6);
            tower(s, p, out, [wide, deep + 1.2], top);
        }
    }
}

fn tower(s: &mut Site, p: Vec2, out: Vec2, [wide, deep]: [f32; 2], top: f32) {
    let size = |w: f32, d: f32| if out.x.abs() > 0.5 { [d, w] } else { [w, d] };
    let [l, w] = size(wide, deep);
    s.taper(
        WASHED,
        [p.x, p.y, l, w],
        FLOOR - 0.1,
        top,
        size(0.88 * wide, 0.88 * deep),
    );
    let [l, w] = size(0.96 * wide, 0.96 * deep);
    s.block(WASHED, [p.x, p.y, l, w], top, top + 0.35);
    if s.near() {
        let side = out.perp() * 0.32 * wide;
        for q in [p - side, p + side] {
            let q = q + out * 0.36 * deep;
            s.block(WASHED, [q.x, q.y, 0.8, 0.8], top + 0.35, top + 1.4);
        }
    }
}

/// A wall of mud brick, thinner toward its top, with teeth.
fn wall(s: &mut Site, course: &Course, thick: f32, top: f32) {
    let shape = [
        [-thick, FLOOR - 0.1],
        [-0.93 * thick, top],
        [-0.35, top],
        [0., FLOOR - 0.1],
    ];
    swath(s, WASHED, course, &shape, true);
    toothed(s, WASHED, course, [-0.75, top], [1.3, 1.4, 0.6]);
}

fn inner_walls(s: &mut Site) {
    for side in &landward([BACK, FRONT], HALF, 9.) {
        wall(s, side, 5., HIGH);
        towers(s, side, 10.5, [4.2, 2.6], HIGH + 1.2);
        // The low wall at the ditch's edge, with round bastions for archers.
        let low = [
            [3.4, FLOOR - 0.1],
            [3.5, FLOOR + 1.7],
            [4.4, FLOOR + 1.7],
            [4.6, FLOOR - 0.1],
        ];
        swath(s, WASHED, side, &low, true);
        for step in side.windows(2) {
            let (a, b) = (step[0], step[1]);
            let out = 0.5 * (a.1 + b.1);
            let out = if out.x.abs() > out.y.abs() {
                Vec2::X * out.x.signum()
            } else {
                Vec2::Y * out.y.signum()
            };
            let n = (a.0.distance(b.0) / 21.).round().max(1.) as usize;
            for i in 0..n {
                let p = a.0.lerp(b.0, (i as f32 + 0.5) / n as f32) + out * 5.;
                s.roundel(WASHED, p.into(), &[(2.6, 0.), (2.3, FLOOR + 1.9)]);
            }
        }
    }
    for z in [-HALF, HALF] {
        for x in [BACK, FRONT] {
            s.taper(WASHED, [x, z, 9., 9.], FLOOR - 0.1, HIGH + 2., [8., 8.]);
            s.teeth(WASHED, [x, z, 8., 8.], HIGH + 2., 2.4);
        }
    }
    // The river front, between its two gates.
    let v = |z: f32| (Vec2::new(FRONT, z), Vec2::X);
    let [a, b] = RIVER_GATES;
    for [from, to] in [[-HALF, a - 6.], [a + 6., b - 6.], [b + 6., HALF]] {
        let side = vec![v(from), v(to)];
        wall(s, &side, 5., HIGH);
        towers(s, &side, 11., [4.2, 1.8], HIGH + 1.2);
    }
    for z in RIVER_GATES {
        gate(s, Vec2::new(FRONT, z), Vec2::X, [6., 9.], HIGH + 1.8);
    }
    gate(s, Vec2::new(BACK, 0.), Vec2::NEG_X, [9., 14.], HIGH + 3.);
}

/// Two towers and a deep way between them, under a lintel. `+z` is outward, and the wall's face at 0.
fn gate(s: &mut Site, at: Vec2, out: Vec2, [wide, deep]: [f32; 2], top: f32) {
    fronting(s, at, out, |s| {
        let mid = 0.5 * deep - 6.;
        let way = 1.7;
        let each = wide + 0.3 - way;
        for side in [-1., 1.] {
            let x = side * (way + 0.5 * each);
            s.taper(
                WASHED,
                [x, mid, each, deep],
                FLOOR - 0.1,
                top,
                [each - 0.5, deep - 0.8],
            );
            s.teeth(WASHED, [x, mid, each - 0.5, deep - 0.8], top, 2.);
        }
        s.block(
            WASHED,
            [0., mid, 2. * way + 0.6, deep - 3.],
            FLOOR + 4.6,
            top - 2.4,
        );
        let front = mid + 0.5 * deep;
        s.block(
            SANDSTONE,
            [0., front - 1.4, 2. * way + 0.5, 0.6],
            FLOOR + 4.,
            FLOOR + 4.7,
        );
        for z in [-1., 1.] {
            let p = point(Vec2::new(0., mid + z), FLOOR);
            pane(&mut s.0, DOOR, p, Vec2::Y, [2. * way, 4.6]);
            pane(&mut s.0, DOOR, p, Vec2::NEG_Y, [2. * way, 4.6]);
        }
    });
}

fn outer_wall(s: &mut Site) {
    let top = FLOOR + 8.;
    for side in &landward([TOWN, FRONT], LONG, 14.) {
        wall(s, side, 4., top);
        towers(s, side, 17., [5., 3.2], top + 1.);
    }
    for z in [-LONG, LONG] {
        s.taper(
            WASHED,
            [TOWN, z, 8., 8.],
            FLOOR - 0.1,
            top + 1.8,
            [7.2, 7.2],
        );
        s.teeth(WASHED, [TOWN, z, 7.2, 7.2], top + 1.8, 2.2);
    }
    // A lower wall along the river.
    for side in [-1., 1.] {
        let mut ends = [side * (HALF + 5.), side * LONG];
        ends.sort_by(f32::total_cmp);
        let line = ends.map(|z| (Vec2::new(FRONT, z), Vec2::X)).to_vec();
        wall(s, &line, 2.4, FLOOR + 4.);
    }
    // The great west gate: two walls that reach far out over the ditch, 47 m by 30 m, so that
    // whoever comes in walks between archers.
    let (inner, outer) = (TOWN + 21., TOWN - 24.);
    for side in [-1., 1.] {
        let z = side * 10.;
        let at = [0.5 * (inner + outer), z, inner - outer, 10.];
        s.taper(WASHED, at, 0., top + 2.6, [inner - outer - 1., 8.8]);
        s.teeth(WASHED, [at[0], z, inner - outer - 1., 8.8], top + 2.6, 2.4);
        for i in 0..4 {
            let x = outer + 5. + 7.6 * i as f32;
            tower(
                s,
                Vec2::new(x, z + side * 5.),
                Vec2::Y * side,
                [4.2, 3.2],
                top + 1.4,
            );
        }
        tower(s, Vec2::new(outer, z), Vec2::NEG_X, [7., 3.4], top + 3.4);
    }
    s.block(
        ROCK,
        [0.5 * (TOWN + outer) + 1., 0., TOWN - outer + 2., 11.],
        0.,
        FLOOR,
    );
    s.climb(
        ROCK,
        Vec3::new(outer - 6., 0., 0.),
        Vec3::new(outer, FLOOR, 0.),
        8.,
        0.,
    );
    // Two doors, and the drawbridge between them.
    for x in [TOWN - 14., TOWN + 4.] {
        s.block(WASHED, [x, 0., 3., 10.4], FLOOR + 4.8, top);
        for out in [Vec2::NEG_X, Vec2::X] {
            pane(
                &mut s.0,
                DOOR,
                point(Vec2::new(x, 0.), FLOOR),
                out,
                [10., 4.8],
            );
        }
    }
    s.block(DOOR, [TOWN - 6., 0., 9., 5.], FLOOR - 0.1, FLOOR + 0.14);
}

/// A house with a flat roof behind a low edge.
fn flat_house(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], high: f32) {
    let y = FLOOR + high;
    s.block(c, [x, z, l, w], FLOOR - 0.1, y);
    if s.near() {
        s.block(ROOFS, [x, z, l - 0.7, w - 0.7], y, y + 0.1);
    }
}

/// The streets inside, as straight as in a camp: barracks, stores, and the commander's house in the
/// corner by the north wall.
fn streets(s: &mut Site, kingdom: bool) {
    let mut seed = 5;
    for (i, x) in [-36., -14., 8., 30., 52., 70.].into_iter().enumerate() {
        for (j, z) in [-54., -30., -13., 13., 30., 54.].into_iter().enumerate() {
            let commander = i < 2 && j == 0;
            let court = kingdom && (2..5).contains(&i) && j > 3;
            if commander || court {
                continue;
            }
            let deep = [22., 18., 9., 9., 18., 22.][j];
            let wide = if i == 5 { 11. } else { 18. };
            let n = [4, 3, 2, 2, 3, 4][j];
            for k in 0..n {
                for half in [-1., 1.] {
                    seed += 1;
                    let v = z + deep * ((k as f32 + 0.5) / n as f32 - 0.5);
                    let high = 2.9 + 1.7 * spread(seed * 7);
                    let c = if spread(seed * 3) > 0.45 {
                        WASHED
                    } else {
                        BRICKS
                    };
                    let at = [
                        x + 0.25 * half * wide,
                        v,
                        0.5 * wide - 0.05,
                        deep / n as f32 - 0.05,
                    ];
                    flat_house(s, c, at, high);
                    if s.full() {
                        let p = Vec2::new(at[0] + 0.5 * half * at[2], v);
                        pane(&mut s.0, DOOR, point(p, FLOOR), Vec2::X * half, [1., 2.]);
                    }
                }
            }
        }
    }
    // The commander's house: two storeys, and a hall on posts.
    flat_house(s, WASHED, [-37., -55., 20., 24.], 7.4);
    flat_house(s, WASHED, [-14., -62., 24., 11.], 5.);
    for i in 0..5 {
        let x = -24. + 5. * i as f32;
        s.roundel(RED, [x, -49.], &[(0.4, FLOOR), (0.34, FLOOR + 3.6)]);
    }
    s.block(ROOFS, [-14., -52.6, 24., 8.4], FLOOR + 3.6, FLOOR + 4.);
}

/// The town between the two walls: low houses in clumps.
fn huts(s: &mut Site, n: usize) {
    for i in 0..n {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let row = (i / 2) % 5;
        let k = i / 10;
        let x = -52. + 27. * row as f32 + 9. * (spread(i * 5) - 0.5);
        let z = side * (98. + 13.4 * k as f32 + 3. * (spread(i * 9) - 0.5));
        let size = [8. + 5. * spread(i * 3), 6.4 + 3. * spread(i * 11)];
        let c = if i % 3 == 0 { WASHED } else { BRICKS };
        flat_house(s, c, [x, z, size[0], size[1]], 2.5 + 0.9 * spread(i * 17));
        if i % 4 == 0 {
            palm(s, Vec2::new(x + 9.5, z + 5.), FLOOR, 7. + 3. * spread(i));
        }
    }
}

fn palm(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let top = point(p + Vec2::new(0.05 * h, 0.03 * h), lo + h);
    s.rod(TIMBER, point(p, lo), top, 0.18);
    let n = s.steps(9, 6, 4);
    for i in 0..n {
        let way = radial(i, n);
        let mid = top + point(way * 1.6, 0.6);
        let side = point(way.perp() * 0.45, 0.);
        let end = top + point(way * 3.2, -0.9);
        for up in [Vec3::Y, Vec3::NEG_Y] {
            face(s.m.part(LEAF), &[top, mid + side, end, mid - side], up);
        }
    }
}

/// The temple Hatshepsut built for Horus of Buhen: a small house of stone in a ring of columns.
fn temple(s: &mut Site, share: f32) {
    let (x, z) = (30., 43.);
    s.with_finish(Finish::Stone, |s| {
        s.block(SANDSTONE, [x, z, 34., 25.], FLOOR - 0.1, FLOOR + 0.5);
        let lo = FLOOR + 0.5;
        let high = 4.6 * share;
        s.block(SANDSTONE, [x - 3., z, 18., 11.], lo, lo + high);
        if share >= 1. {
            s.block(
                SANDSTONE,
                [x - 3., z, 18.6, 11.6],
                lo + high,
                lo + high + 0.5,
            );
        }
        for i in 0..9 {
            for side in [-1., 1.] {
                let u = x - 15. + 3.7 * i as f32;
                let left = if share >= 1. {
                    1.
                } else {
                    0.25 + 0.7 * spread(i * 7 + side as i32 as usize % 5)
                };
                s.roundel(
                    SANDSTONE,
                    [u, z + side * 9.6],
                    &[(0.55, lo), (0.48, lo + 4.2 * left)],
                );
            }
        }
        if share >= 1. {
            for side in [-1., 1.] {
                s.block(
                    SANDSTONE,
                    [x - 0.2, z + side * 9.6, 32., 1.2],
                    lo + 4.2,
                    lo + 4.9,
                );
            }
            s.block(SANDSTONE, [x - 0.2, z, 32., 20.4], lo + 4.9, lo + 5.3);
            // The court in front, and its door toward the river.
            for side in [-1., 1.] {
                s.block(
                    SANDSTONE,
                    [x + 22., z + side * 9.6, 10., 1.2],
                    FLOOR - 0.1,
                    lo + 4.,
                );
                s.taper(
                    SANDSTONE,
                    [x + 27., z + side * 6., 3., 8.],
                    FLOOR - 0.1,
                    lo + 6.4,
                    [2.2, 7.4],
                );
            }
            pane(
                &mut s.0,
                DOOR,
                point(Vec2::new(x + 6., z), lo),
                Vec2::X,
                [1.8, 3.6],
            );
        }
    });
}

/// Two boats at the quays.
fn boats(s: &mut Site) {
    for (z, k) in [(RIVER_GATES[0] + 7.4, 1.), (RIVER_GATES[1] - 7.4, -1.)] {
        let hull = |u: f32| Vec3::new(101. + 5.6 * u, 0.7 + 1.5 * u * u, z);
        let n = s.steps(10, 6, 4);
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|j| 2. * j as f32 / n as f32 - 1.);
            let wide = |u: f32| Vec3::Z * 1.5 * (1. - u * u).max(0.02).sqrt();
            let (p, q) = (hull(a), hull(b));
            let quad = [p - wide(a), p + wide(a), q + wide(b), q - wide(b)];
            face(s.m.part(DOOR), &quad, Vec3::Y);
            for side in [-1., 1.] {
                let keel = |u: f32| hull(u) - Vec3::Y * 0.9 * (1. - u * u);
                let quad = [p + wide(a) * side, q + wide(b) * side, keel(b), keel(a)];
                face(s.m.part(DOOR), &quad, Vec3::Z * side);
            }
        }
        s.m.collide(Vec3::new(101., 0.8, z), Vec3::new(9., 0.8, 2.4));
        s.rod(
            DOOR,
            Vec3::new(101.6, 0.6, z),
            Vec3::new(101.6, 8.4, z),
            0.12,
        );
        s.rod(
            DOOR,
            Vec3::new(101.6, 7.9, z - 2.6 * k),
            Vec3::new(101.6, 7.9, z + 2.6 * k),
            0.08,
        );
    }
}

/// What the wind left: lumps of the walls, sand in the ditch, and the temple's stones.
fn ruin(s: &mut Site) {
    let v = Vec2::new;
    let half = HALF - 2.5;
    let (back, front) = (BACK + 2.5, FRONT - 2.5);
    for (i, (a, b)) in [
        (v(back, -half), v(back, -10.)),
        (v(back, 10.), v(back, half)),
        (v(back, -half), v(front, -half)),
        (v(back, half), v(front, half)),
        (v(front, -half), v(front, -40.)),
        (v(front, -28.), v(front, 28.)),
        (v(front, 40.), v(front, half)),
    ]
    .into_iter()
    .enumerate()
    {
        lumps(s, [a, b], 5.4, [2.2, 6.6], i * 5 + 1);
    }
    let long = LONG - 2.;
    let town = TOWN + 2.;
    for (i, (a, b)) in [
        (v(town, -long), v(town, -16.)),
        (v(town, 16.), v(town, long)),
        (v(town, -long), v(front, -long)),
        (v(town, long), v(front, long)),
    ]
    .into_iter()
    .enumerate()
    {
        lumps(s, [a, b], 4.2, [0.9, 4.], i * 7 + 3);
    }
    for side in [-1., 1.] {
        lumps(
            s,
            [v(TOWN - 22., side * 10.), v(TOWN + 20., side * 10.)],
            9.,
            [3., 7.4],
            9 + side as i32 as usize % 7,
        );
    }
    // Sand in the ditch, and the feet of the streets.
    for z in [-83.5, 83.5] {
        s.taper(SANDY, [12., z, 142., 7.], 0., 1.3, [140., 4.]);
    }
    s.taper(SANDY, [BACK - 8.5, 0., 7., 160.], 0., 1.2, [4., 158.]);
    for i in 0..s.steps(46, 30, 14) {
        let p = v(
            -44. + 118. * spread(i * 13 + 5),
            124. * (spread(i * 29 + 11) - 0.5),
        );
        if (p - v(30., 43.)).abs().cmplt(v(24., 17.)).all() {
            continue;
        }
        let along = i % 2 == 0;
        let long = 5. + 7. * spread(i * 3);
        let size = if along { [long, 1.1] } else { [1.1, long] };
        let h = 0.5 + 1.3 * spread(i * 7);
        s.taper(
            BRICKS,
            [p.x, p.y, size[0], size[1]],
            FLOOR - 0.1,
            FLOOR + h,
            [0.9 * size[0], 0.8 * size[1]],
        );
    }
    temple(s, 0.42);
}

/// An old wall in lumps, on the rock.
fn lumps(s: &mut Site, ends: [Vec2; 2], thick: f32, [low, high]: [f32; 2], seed: usize) {
    worn_wall(
        &mut s.0,
        BRICKS,
        ends,
        thick,
        [FLOOR + low, FLOOR + high],
        seed,
    );
}
