//! The gable between the towers: the rose under a great blind arch, and three doorways under
//! pierced gables at the head of the steps.
use super::*;

/// The porches: half each arch, its springing, half a bay, and the gables' feet and tips.
const ARCH: [f32; 2] = [1.12, 4.1];
const BAY: f32 = 1.6;
const GABLES: [f32; 2] = [4.6, 10.4];

pub(super) fn draw(s: &mut Site) {
    let ends = [AXIS - NAVE, AXIS + NAVE];
    if s.near() {
        let doors = DOORWAYS.map(|u| [AXIS + u - DOOR[0], AXIS + u + DOOR[0], DOOR[1]]);
        let y = [FLOOR, EAVES];
        s.with_finish(Finish::Stone, |s| {
            wall(&mut s.m, GREEN, true, ends, FRONT, y, &doors)
        });
        s.m.hang_doors(DOORS, true, &doors, [FRONT[1] - 0.3, -1.], FLOOR);
        solid_box(
            &mut s.m,
            BROWN,
            v(ends[0], 0., FRONT[0]),
            v(ends[1], FLOOR, FRONT[1]),
        );
    } else {
        s.block(GREEN, [AXIS, 23.25, 2. * NAVE, 0.7], 0., EAVES);
    }
    let gable = Hall {
        run: FRONT,
        ..sides::NAVE_ROOF
    };
    s.with_finish(Finish::Stone, |s| {
        extrude(s, GREEN, Along::Z, FRONT, &gable.gable(0., 0.5));
    });
    let wall = Wall::new([AXIS, FRONT[1]], [0., 1.], s.lod);
    let size = [NAVE, EAVES, RIDGE - EAVES];
    raking(s, BROWN, &wall, size, [0.45, 0.8], [-0.8, 0.15]);
    finial(s);
    rose(s, &wall);
    porches(s, &wall);
    steps(s);
}

/// The canopied post on the gable's tip.
fn finial(s: &mut Site) {
    let p = [AXIS, 23.4];
    turned(
        s,
        SPIRE,
        p,
        4,
        &[
            (0.15, 22.8),
            (0.5, 24.),
            (0.5, 24.6),
            (0.38, 24.8),
            (0.38, 26.9),
        ],
    );
    turned(
        s,
        SPIRE,
        p,
        4,
        &[
            (0.55, 26.9),
            (0.42, 27.3),
            (0.1, 28.8),
            (0.24, 29.),
            (0., 29.6),
        ],
    );
}

fn rose(s: &mut Site, wall: &Wall) {
    let great = Voussoirs {
        u: 0.,
        half: 4.2,
        spring: 12.6,
        point: 1.35,
        wide: 0.75,
    };
    great.draw(s, wall, [BROWN, BROWN], 9.4, 0.28);
    let [y, r] = ROSE;
    let round = Tracery {
        glass: ROSES,
        ..TRACERY
    };
    round.rose(s, wall, [0., y], r, 12);
    if !s.near() {
        return;
    }
    // Stones of two colours round the wheel.
    let n = 20;
    for k in 0..n {
        let at = |k: usize, r: f32| {
            let p = radial(k, n) * r;
            wall.point(p.x, y + p.y, 0.12)
        };
        let (a, b) = (1.12 * r, 1.36 * r);
        let ring = [at(k, a), at(k + 1, a), at(k + 1, b), at(k, b)];
        face(s.m.part([BUFF, BROWN][k % 2]), &ring, Vec3::Z);
    }
    wall.rib(s.m.part(BROWN), [-4.2, 4.2], [9.3, 9.65], 0.22);
    // Pairs of lancets between the porches' gables.
    for u in [-2.05, -1.15, 1.15, 2.05] {
        TRACERY.lancet(s, wall, [u, 6.9], [0.6, 2.2]);
    }
}

/// The three deep arches before the doors.
fn porches(s: &mut Site, wall: &Wall) {
    let [foot, tip] = GABLES;
    let half = 3. * BAY;
    let local = |x: f32| {
        let u = x - AXIS;
        let nearest = DOORWAYS.map(|d| u - d).into_iter();
        nearest
            .min_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap_or(0.)
    };
    let top = |x: f32| foot + (tip - foot) * (1. - local(x).abs() / BAY).max(0.);
    let [open, spring] = ARCH;
    // Two arcs struck from past the middle.
    let arc = |u: f32| {
        let far = open * 1.9;
        let c = far - open;
        spring + (far * far - (u.abs() + c).powi(2)).max(0.).sqrt()
    };
    let hole = |x: f32| {
        let u = local(x);
        (s.near() && u.abs() < open).then(|| [FLOOR, arc(u)])
    };
    let n = s.steps(8, 5, 2);
    let mut us = vec![AXIS - half, AXIS + half];
    for d in DOORWAYS {
        us.extend(samples(
            [AXIS + d - BAY, AXIS + d + BAY],
            AXIS + d,
            open,
            2 * n,
        ));
    }
    super::shell::sort(&mut us);
    let plan = |x: f32| [v2(x, PORCH), v2(x, PORCH - 0.5)];
    let paint = [BUFF, BUFF, BROWN];
    let mut porch = Model::default();
    screen(&mut porch, paint, &us, &plan, FLOOR, &top, &hole);
    s.m.extend(porch);
    if !s.near() {
        return;
    }
    let ahead = Wall {
        at: v2(AXIS, PORCH),
        ..*wall
    };
    let inner = Arches {
        wall: BUFF,
        under: BROWN,
        point: 0.9,
        segs: s.steps(10, 6, 2),
    };
    let doors = DOORWAYS.map(|d| [AXIS + d - DOOR[0], AXIS + d + DOOR[0], 4.]);
    let z = [FRONT[1], PORCH - 0.5];
    let ends = [AXIS - half, AXIS + half];
    inner.wall(&mut s.m, true, ends, z, [FLOOR, 6.4], &doors);
    let dark = Glass {
        fields: [[70, 74, 84]; 2],
        ..DULL
    };
    for d in DOORWAYS {
        let wide = 2. * open;
        let ring = Voussoirs {
            u: d,
            half: open,
            spring,
            point: 0.9,
            wide: 0.22,
        };
        ring.draw(s, &ahead, [BROWN, BUFF], spring, 0.12);
        // Glass over the leaves, and the wheel that pierces the gable.
        let lunette = Opening::new(d, 2. * DOOR[0], DOOR[1], 5.95, Head::Pointed);
        wall.pane(s.m.part(DARK), lunette, 0.03);
        let wheel = Tracery {
            bars: BUFF,
            trim: BROWN,
            glass: dark,
            lights: 1,
        };
        wheel.rose(s, &ahead, [d, 7.25], 0.52, 6);
        raking(
            s,
            BROWN,
            &Wall {
                at: v2(AXIS + d, PORCH),
                ..ahead
            },
            [BAY, foot, tip - foot],
            [0., 0.2],
            [-0.55, 0.1],
        );
        let bud = [(0.1, 0.), (0.26, 0.35), (0.1, 0.6), (0.2, 0.85), (0., 1.2)];
        let bud = bud.map(|(r, y)| (r, tip - 0.1 + y));
        turned(s, SPIRE, [AXIS + d, PORCH - 0.25], 4, &bud);
        for side in [-1.0f32, 1.] {
            // Shafts of polished granite in the jambs.
            let c = v2(AXIS + d + side * (0.5 * wide + 0.1), PORCH + 0.08);
            let shaft = [
                (0.17, FLOOR),
                (0.17, FLOOR + 0.3),
                (0.11, FLOOR + 0.35),
                (0.11, 3.75),
                (0.2, 4.1),
            ];
            lathe_sides(s.m.part(SPIRE), c, &shaft, 6, 0.);
        }
        let lamp = v(AXIS + d, 4.9, PORCH - 0.6);
        s.rod(IRON, lamp, lamp + Vec3::Y * 1., 0.03);
        let glow = [(0.08, 4.35), (0.16, 4.75), (0.05, 4.95)];
        lathe_sides(s.m.part(inside::FLAME), lamp.xz(), &glow, 6, 0.);
    }
}

/// Nine steps down to the square, in three flights between sloping cheeks, with iron rails.
fn steps(s: &mut Site) {
    let half = 3. * BAY + 0.1;
    let x = [AXIS - half, AXIS + half];
    solid_box(
        &mut s.m,
        STEP,
        v(x[0], 0., FRONT[1]),
        v(x[1], FLOOR, PORCH + 0.3),
    );
    let n = 9;
    for i in 1..n {
        let y = FLOOR * (1. - i as f32 / n as f32);
        let z = PORCH + 0.3 + 0.33 * i as f32;
        solid_box(&mut s.m, STEP, v(x[0], 0., z - 0.33), v(x[1], y, z));
    }
    if !s.near() {
        return;
    }
    let foot = PORCH + 0.3 + 0.33 * n as f32;
    for u in [-1., -1. / 3., 1. / 3., 1.] {
        let c = AXIS + u * half;
        let line = [
            v2(PORCH + 0.2, FLOOR + 0.5),
            v2(foot - 0.3, 0.5),
            v2(foot - 0.3, 0.),
            v2(PORCH + 0.2, 0.),
        ];
        slab(s.m.part(BUFF), c - 0.2, c + 0.2, &line);
        s.m.collide(v(c, 0.6, PORCH + 1.2), v(0.4, 1.2, 2.4));
    }
    for u in [-2. / 3., 0., 2. / 3.] {
        for side in [-0.5, 0.5] {
            let c = AXIS + u * half + side;
            let [a, b] = [v(c, FLOOR + 0.9, PORCH + 0.4), v(c, 1., foot - 0.1)];
            s.rod(IRON, a, b, 0.03);
            for p in [a, a.lerp(b, 0.5), b] {
                s.rod(IRON, p - Vec3::Y * 0.95, p, 0.025);
            }
        }
    }
}
