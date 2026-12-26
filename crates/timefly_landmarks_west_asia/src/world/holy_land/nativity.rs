//! The Church of the Nativity in Bethlehem. The altar end looks along `+x`, a little south of
//! east; `-z` is north, where the Latin church of Saint Catherine stands.
use super::*;

const STONE: Colour = [218, 200, 164];
const LEAD: Colour = [142, 146, 150];
const ROSE: Colour = [196, 140, 112];
/// The nave's walls: their ends, half the nave's width and half the whole width.
const WEST: f32 = -26.;
const EAST: f32 = 9.;
const NAVE: f32 = 5.2;
const SIDE: f32 = 13.4;
/// The floor, clear of the ground.
const FLOOR: f32 = 0.62;
const AISLES: f32 = 8.6;
const CLERE: f32 = 14.2;
const RIDGE: f32 = 18.4;

pub(super) fn church(s: &mut Site) {
    s.block(PATCH, [0., 0., 73., 27.4], 0., FLOOR);
    if s.phase == Some("first") {
        first(s);
        return;
    }
    s.with_finish(Finish::Stone, |s| {
        nave(s);
        apses(s);
        porch(s);
        if s.phase != Some("church") {
            convents(s);
        }
        if s.phase == Some("now") {
            catherine(s);
        }
    });
    grotto(s);
}

/// Columns `h` high in two rows either side of the nave.
fn columns(s: &mut Site, rows: &[f32], h: f32) {
    let n = s.steps(12, 8, 4);
    for i in 0..11 {
        let x = WEST + 3.6 + 2.72 * i as f32;
        for &z in rows {
            let line = [
                (0.56, FLOOR),
                (0.38, FLOOR + 0.5),
                (0.34, FLOOR + h - 0.8),
                (0.58, FLOOR + h),
            ];
            s.post(ROSE, Vec2::new(x, z), &line, n);
        }
    }
    let x = WEST + 3.6 + 13.6;
    for &z in rows {
        s.block(STONE, [x, z, 30.4, 0.9], FLOOR + h, FLOOR + h + 0.7);
    }
}

/// A wall along `x` with a row of round-headed windows, their sills `at` and `[wide, tall]`.
fn lit_wall(
    s: &mut Site,
    [x0, x1]: [f32; 2],
    z: f32,
    [lo, hi]: [f32; 2],
    [sill, wide, tall]: [f32; 3],
) {
    s.block(STONE, [0.5 * (x0 + x1), z, x1 - x0, 1.], lo, hi);
    if s.near() {
        let n = ((x1 - x0) / 5.4) as usize;
        for i in 0..n {
            let x = x0 + (x1 - x0) * (i as f32 + 0.5) / n as f32;
            for side in [-1., 1.] {
                let line = arch(wide, tall, false, s.steps(5, 2, 1));
                let at = Vec3::new(x, sill, z + side * 0.5);
                s.relief(GLASS_DARK, at, Vec2::Y * side, &line, 0.05);
            }
        }
    }
}
const GLASS_DARK: Colour = [70, 74, 80];

/// Two slopes from a ridge along `x` at `ridge` down to `eaves`, thin enough to stand under.
pub(in crate::world) fn pitched(
    s: &mut Site,
    c: Colour,
    [x0, x1]: [f32; 2],
    z: f32,
    half: f32,
    [eaves, ridge]: [f32; 2],
) {
    let n = 4;
    for side in [-1., 1.] {
        let at = |t: f32, y: f32| (z + side * half * t, y);
        let ((za, ya), (zb, yb)) = (at(0., ridge), at(1., eaves));
        for (y, up) in [(0., Vec3::Y), (-0.35, Vec3::NEG_Y)] {
            let quad = [
                Vec3::new(x0, ya + y, za),
                Vec3::new(x1, ya + y, za),
                Vec3::new(x1, yb + y, zb),
                Vec3::new(x0, yb + y, zb),
            ];
            face(s.m.part(if y < 0. { TIMBER } else { c }), &quad, up);
        }
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let y = ridge + (eaves - ridge) * t;
            let size = Vec3::new(x1 - x0, 0.7 + (ridge - eaves) / n as f32, half / n as f32);
            s.m.collide(
                Vec3::new(0.5 * (x0 + x1), y - 0.3, z + side * half * t),
                size,
            );
        }
    }
    for x in [x0 + 0.1, x1 - 0.1] {
        for d in [Vec3::X, Vec3::NEG_X] {
            let gable = [
                Vec3::new(x, eaves, z - half),
                Vec3::new(x, ridge - 0.1, z),
                Vec3::new(x, eaves, z + half),
            ];
            face(s.m.part(STONE), &gable, d);
        }
    }
}

fn nave(s: &mut Site) {
    for side in [-1., 1.] {
        let at = [AISLES - 3.4, 1.3, 2.3];
        lit_wall(s, [WEST, EAST], side * (SIDE - 0.5), [0., AISLES], at);
        let at = [CLERE - 3.1, 1.3, 2.3];
        lit_wall(s, [WEST, EAST], side * NAVE, [FLOOR + 6.6, CLERE], at);
        // A lead roof leaning over the two aisles.
        let mid = side * 0.5 * (SIDE + NAVE);
        let x = 0.5 * (WEST + EAST);
        s.block(
            TIMBER,
            [x, mid, EAST - WEST, SIDE - NAVE],
            AISLES,
            AISLES + 0.25,
        );
        let (a, b) = (side * NAVE, side * SIDE);
        let quad = [
            Vec3::new(WEST, AISLES + 1.9, a),
            Vec3::new(EAST, AISLES + 1.9, a),
            Vec3::new(EAST, AISLES + 0.3, b),
            Vec3::new(WEST, AISLES + 0.3, b),
        ];
        face(s.m.part(LEAD), &quad, Vec3::Y);
        for e in [WEST, EAST] {
            let end = [
                Vec3::new(e, AISLES + 1.9, a),
                Vec3::new(e, AISLES + 0.2, a),
                Vec3::new(e, AISLES + 0.2, b),
                Vec3::new(e, AISLES + 0.3, b),
            ];
            face(s.m.part(STONE), &end, Vec3::X * e.signum());
        }
    }
    let rows = [-9.3, -NAVE, NAVE, 9.3];
    columns(s, &rows, 5.9);
    pitched(s, LEAD, [WEST, EAST], 0., NAVE + 0.8, [CLERE, RIDGE]);
    // The west wall, with the way in from the porch.
    let gate = [2.6, 4.];
    for side in [-1., 1.] {
        let at = [WEST + 0.5, side * 0.5 * (SIDE + 1.3), 1., SIDE - 1.3];
        s.block(STONE, at, 0., AISLES);
    }
    s.block(STONE, [WEST + 0.5, 0., 1., gate[0]], gate[1], AISLES);
    s.block(STONE, [WEST + 0.5, 0., 1., 2. * NAVE], AISLES, CLERE);
    if s.full() {
        // Tie beams and rafters.
        for i in 0..12 {
            let x = WEST + 2.2 + 2.72 * i as f32;
            s.block(TIMBER, [x, 0., 0.3, 2. * NAVE], CLERE - 0.4, CLERE);
            s.beam(
                TIMBER,
                Vec3::new(x, CLERE, 0.),
                Vec3::new(x, RIDGE - 0.6, 0.),
                0.12,
            );
        }
        // Gold mosaic left high on the walls.
        for side in [-1., 1.] {
            for x in [-20., -9., 2.] {
                let at = [x, side * (NAVE - 0.53), 4.2, 0.05];
                s.block([206, 168, 84], at, 7.9, 9.8);
            }
        }
    }
}

/// The three-lobed east end round the grotto.
fn apses(s: &mut Site) {
    let mid = 18.5;
    let lobe = |s: &mut Site, at: Vec2, way: f32| {
        let n = s.steps(10, 6, 4);
        let r = 5.6;
        let p = |i: usize| at + Vec2::from_angle(way + PI * (i as f32 / n as f32 - 0.5)) * r;
        for i in 0..n {
            segment(&mut s.m, STONE, p(i), p(i + 1), 0., 11.4, 1.);
            let (a, b) = (point(p(i), 11.4), point(p(i + 1), 11.4));
            let fan = [a, b, point(at, 13.6)];
            face(s.m.part(LEAD), &fan, Vec3::Y);
            face(
                s.m.part(TIMBER),
                &fan.map(|p| p - Vec3::Y * 0.2),
                Vec3::NEG_Y,
            );
        }
        s.m.collide(point(at, 11.9), Vec3::new(9., 1., 9.));
    };
    lobe(s, Vec2::new(30.4, 0.), 0.);
    lobe(s, Vec2::new(mid, 12.2), 0.5 * PI);
    lobe(s, Vec2::new(mid, -12.2), -0.5 * PI);
    // The walls over the lobes' mouths.
    s.block(STONE, [30.4, 0., 0.8, 11.2], 11.4, CLERE - 0.6);
    for z in [-12.2, 12.2] {
        s.block(STONE, [mid, z, 11.2, 0.8], 11.4, CLERE - 0.8);
    }
    // The crossing's outer corners, with leads over them.
    for z in [-1., 1.] {
        for (x, l, side) in [(0.5 * (EAST + 12.6), 3.6, 0.), (27.4, 6., 1.)] {
            let deep = SIDE - NAVE - 0.4 * side;
            s.block(STONE, [x, z * (SIDE - 0.5), l, 1.], 0., AISLES + 0.6);
            if side > 0. {
                s.block(
                    STONE,
                    [x + 0.5 * l - 0.5, z * (NAVE + 0.5 * deep), 1., deep],
                    0.,
                    AISLES + 0.6,
                );
            }
            s.block(
                LEAD,
                [x, z * (NAVE + 0.5 * deep), l, deep],
                AISLES + 0.6,
                AISLES + 1.,
            );
        }
    }
    for z in [-1., 1.] {
        for x in [13.6, 23.6] {
            s.block(STONE, [x, z * NAVE, 1.5, 1.5], FLOOR, 10.4);
        }
    }
    pitched(
        s,
        LEAD,
        [EAST, 30.4],
        0.,
        NAVE + 0.8,
        [CLERE - 0.6, RIDGE - 0.6],
    );
    s.placed(Vec2::new(mid, 0.), 0.5 * PI, |s| {
        pitched(
            s,
            LEAD,
            [-12.4, 12.4],
            0.,
            NAVE + 0.8,
            [CLERE - 0.8, RIDGE - 0.8],
        );
    });
    for side in [-1., 1.] {
        s.block(
            STONE,
            [0.5 * (EAST + 13.), side * NAVE, 4., 1.],
            9.6,
            CLERE - 0.6,
        );
        s.block(STONE, [27.4, side * NAVE, 6., 1.], 0., CLERE - 0.6);
        for x in [13.2, 23.8] {
            let z = side * (NAVE + 3.4);
            s.block(STONE, [x, z, 1., 6.6], AISLES + 0.6, CLERE - 0.8);
        }
    }
    // The altar on its raised floor, before a tall gilt screen.
    let screen = [24., 0., 0.4, 9.];
    s.block(PATCH, [22., 0., 14., 9.6], FLOOR, FLOOR + 0.7);
    s.block([176, 134, 62], screen, FLOOR + 0.7, FLOOR + 5.6);
}

/// Where the grotto lies, under the crossing: steps go down to a small arched door on each side.
fn grotto(s: &mut Site) {
    for side in [-1., 1.] {
        let at = Vec3::new(20., FLOOR + 0.7, side * 4.82);
        s.relief(
            DARK,
            at - Vec3::Y * 0.6,
            Vec2::Y * side,
            &arch(1.5, 2.1, true, 4),
            0.06,
        );
        let lamps = s.steps(5, 3, 0);
        for i in 0..lamps {
            let x = 17. + 1.5 * i as f32;
            s.beam(
                TIMBER,
                Vec3::new(x, 8., side * 3.),
                Vec3::new(x, 4.4, side * 3.),
                0.03,
            );
            s.block([212, 172, 84], [x, side * 3., 0.24, 0.24], 4., 4.45);
        }
    }
}

/// The porch and the Door of Humility: a great doorway walled up twice, to a hole 1.2 m high.
fn porch(s: &mut Site) {
    let (x0, x1) = (-32.6, WEST);
    let x = 0.5 * (x0 + x1);
    let l = x1 - x0;
    for side in [-1., 1.] {
        s.block(STONE, [x, side * (SIDE - 0.5), l, 1.], 0., 7.);
    }
    s.block(LEAD, [x, 0., l, 2. * SIDE], 7., 7.5);
    let first = s.phase == Some("church");
    let (w, h) = if first { (2.8, 5.) } else { (0.9, 1.35) };
    for side in [-1., 1.] {
        let deep = SIDE - 0.5 * w;
        s.block(
            STONE,
            [x0 + 0.6, side * 0.5 * (SIDE + 0.5 * w), 1.2, deep],
            0.,
            7.,
        );
    }
    s.block(STONE, [x0 + 0.6, 0., 1.2, w], FLOOR + h, 7.);
    if first {
        for z in [-8., 8.] {
            let line = arch(2., 3.8, false, 4);
            let at = Vec3::new(x0, FLOOR, z);
            s.relief(TIMBER, at, Vec2::NEG_X, &line, 0.06);
        }
        return;
    }
    // The outlines of the older doors stay in the wall, and a buttress leans on it.
    let at = Vec3::new(x0, FLOOR, 0.);
    let old = [[-1.4, 1.5], [-1.4, 4.4], [1.4, 4.4], [1.4, 1.5]].map(Vec2::from);
    s.relief(PATCH, at, Vec2::NEG_X, &old, 0.08);
    let line = [[-1.9, 4.4], [-1.9, 4.8], [1.9, 4.8], [1.9, 4.4]].map(Vec2::from);
    s.relief(STONE, at, Vec2::NEG_X, &line, 0.4);
    s.taper(STONE, [x0 - 1.3, -4.6, 2.8, 2.4], 0., 6.6, [0.6, 2.4]);
}

/// The Armenian convent on the south-west, and the Greek one on the south-east with its bell tower.
fn convents(s: &mut Site) {
    s.block(STONE, [-34., 14.6, 6.6, 12.], 0., 11.);
    s.block(ROOF, [-34., 14.6, 6., 11.4], 11., 11.2);
    s.block(STONE, [24.6, 17.6, 9.6, 6.6], 0., 11.6);
    s.block(ROOF, [24.6, 17.6, 9., 6.], 11.6, 11.8);
    for (i, x) in [-36., -34., -32., 21.6, 24.6, 27.6].into_iter().enumerate() {
        let z = if i < 3 { 20.6 } else { 20.9 };
        for y in [4., 7.6] {
            let line = arch(0.8, 1.6, false, 3);
            s.relief(DARK, Vec3::new(x, y, z), Vec2::Y, &line, 0.05);
        }
    }
    s.block(STONE, [27.6, 17.4, 4.4, 4.4], 11.6, 19.);
    for (way, d) in [
        (Vec2::X, 2.2),
        (Vec2::Y, 2.2),
        (Vec2::NEG_X, 2.2),
        (Vec2::NEG_Y, 2.2),
    ] {
        let p = Vec2::new(27.6, 17.4) + way * d;
        s.relief(DARK, point(p, 14.6), way, &arch(1.8, 3.2, false, 4), 0.05);
    }
    s.taper(LEAD, [27.6, 17.4, 4.8, 4.8], 19., 22., [0.3, 0.3]);
}

/// Saint Catherine's, a church of 1882 with a cloister before it.
fn catherine(s: &mut Site) {
    s.placed(Vec2::new(0., -28.), 0.07, |s| {
        for side in [-1., 1.] {
            let at = [6.6, 1.2, 2.8];
            lit_wall(s, [8., 44.], side * 8.6, [0., 10.], at);
            let x = 26.;
            s.block(LEAD, [x, side * 6.8, 36., 4.6], 10., 10.4);
            lit_wall(s, [8., 44.], side * 4.6, [10., 13.4], [10.8, 1., 1.8]);
        }
        s.block(STONE, [8.5, 0., 1., 17.2], 0., 13.4);
        s.block(STONE, [43.5, 0., 1., 17.2], 0., 13.4);
        pitched(s, CLAY_TILE, [8., 44.], 0., 5.4, [13.4, 16.2]);
        for z in [-5.4, 0., 5.4] {
            let h = if z == 0. { 4.2 } else { 3. };
            s.relief(
                DARK,
                Vec3::new(8., 0.62, z),
                Vec2::NEG_X,
                &arch(0.5 * h, h, false, 5),
                0.06,
            );
        }
        // A bell gable over the front.
        s.block(STONE, [8.6, 0., 1.4, 5.], 13.4, 18.);
        s.relief(
            DARK,
            Vec3::new(7.9, 14.6, 0.),
            Vec2::NEG_X,
            &arch(1.6, 2.6, false, 4),
            0.05,
        );
        // The cloister, on slender paired columns.
        s.block(PATCH, [-4., 0., 23., 17.], 0., 0.64);
        for side in [-1., 1.] {
            s.block(STONE, [-4., side * 7., 23., 3.4], 4., 4.7);
            s.block(STONE, [-4., side * 8.5, 23., 0.6], 0., 4.);
        }
        s.block(STONE, [-14., 0., 3.4, 10.6], 4., 4.7);
        let n = s.steps(8, 5, 3);
        for i in 0..s.steps(9, 9, 5) {
            let u = -12. + 19. * i as f32 / (s.steps(9, 9, 5) - 1) as f32;
            for side in [-5.4, 5.4] {
                s.post(
                    PATCH,
                    Vec2::new(u, side),
                    &[(0.22, 0.6), (0.18, 3.6), (0.4, 4.)],
                    n,
                );
            }
        }
        s.post(
            PATCH,
            Vec2::new(-2., 0.),
            &[(0.7, 0.6), (0.4, 2.2), (0.3, 4.6)],
            n,
        );
    });
}

/// Constantine's church: a shorter nave, an open court before it and an eight-sided room over the
/// cave.
fn first(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        let (x0, x1) = (-20., 8.);
        for side in [-1., 1.] {
            lit_wall(s, [x0, x1], side * (SIDE - 0.5), [0., 7.6], [4.4, 1.2, 2.2]);
            lit_wall(
                s,
                [x0, x1],
                side * NAVE,
                [FLOOR + 5.4, 11.6],
                [8.8, 1.2, 2.],
            );
            let mid = side * 0.5 * (SIDE + NAVE);
            s.block(
                CLAY_TILE,
                [0.5 * (x0 + x1), mid, x1 - x0, SIDE - NAVE],
                7.6,
                8.,
            );
        }
        let n = s.steps(12, 8, 4);
        for i in 0..9 {
            for z in [-9.3, -NAVE, NAVE, 9.3] {
                let p = Vec2::new(x0 + 2.8 + 2.8 * i as f32, z);
                let top = if z.abs() < 6. { 6.02 } else { 7.6 };
                s.post(
                    ROSE,
                    p,
                    &[(0.5, FLOOR), (0.36, 1.1), (0.34, top - 0.7), (0.55, top)],
                    n,
                );
            }
        }
        for (x, w) in [(x0 + 0.5, 1.), (x1 - 0.5, 1.)] {
            for side in [-1., 1.] {
                s.block(
                    STONE,
                    [x, side * 0.5 * (SIDE + 1.6), w, SIDE - 1.6],
                    0.,
                    7.6,
                );
            }
            s.block(STONE, [x, 0., w, 3.2], 4.4, 7.6);
            s.block(STONE, [x, 0., w, 2. * NAVE], 7.6, 11.6);
        }
        pitched(s, CLAY_TILE, [x0, x1], 0., NAVE + 0.8, [11.6, 14.6]);
        // The octagon over the cave, a hole railed off in the middle of its floor.
        let mid = Vec2::new(16.4, 0.);
        for i in 0..8 {
            let at = |k: usize| mid + Vec2::from_angle(TAU * (k as f32 + 0.5) / 8.) * 9.;
            let (a, b) = (at(i), at(i + 1));
            // The side toward the nave is open.
            if i != 3 {
                segment(&mut s.m, STONE, a, b, 0., 10., 1.);
            } else {
                segment(&mut s.m, STONE, a, b, 5., 10., 1.);
            }
            let peak = point(mid, 15.2);
            face(
                s.m.part(CLAY_TILE),
                &[point(a, 10.), point(b, 10.), peak],
                Vec3::Y,
            );
        }
        s.m.collide(point(mid, 11.), Vec3::new(15., 2., 15.));
        s.m.collide(point(mid, 13.), Vec3::new(7., 2.4, 7.));
        s.ring(PATCH, mid, [2., 2.5], FLOOR, FLOOR + 1.);
        s.block(DARK, [mid.x, 0., 2.8, 2.8], FLOOR, FLOOR + 0.1);
        // The open court with its covered walks.
        for side in [-1., 1.] {
            s.block(STONE, [-28., side * (SIDE - 0.4), 16., 0.8], 0., 5.);
            s.block(CLAY_TILE, [-28., side * (SIDE - 2.6), 16., 5.2], 5., 5.4);
            for i in 0..5 {
                let p = Vec2::new(-34.6 + 3.3 * i as f32, side * (SIDE - 5.));
                s.post(
                    ROSE,
                    p,
                    &[(0.4, FLOOR), (0.3, 1.), (0.3, 4.4), (0.45, 5.)],
                    n,
                );
            }
            s.block(
                STONE,
                [-35.6, side * 0.5 * (SIDE + 1.5), 0.8, SIDE - 1.5],
                0.,
                5.,
            );
        }
        s.block(STONE, [-35.6, 0., 0.8, 3.], 4., 5.);
    });
}
