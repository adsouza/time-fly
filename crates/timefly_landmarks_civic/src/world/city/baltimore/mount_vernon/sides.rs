//! The two aisles with their tall windows, the nave's roof over its strip of small lights, and
//! the transept across the back.
use super::*;

pub(super) const NAVE_ROOF: Hall = Hall {
    along: Along::Z,
    run: [CROSSING, FRONT[0]],
    across: [AXIS - NAVE, AXIS + NAVE],
    foot: 0.,
    eaves: EAVES,
    ridge: RIDGE,
    eave: 0.35,
};
const TRANSEPT: Hall = Hall {
    along: Along::X,
    run: [-11., 11.4],
    across: [BACK, CROSSING],
    foot: 0.,
    eaves: 13.4,
    ridge: 22.9,
    eave: 0.35,
};
/// Where each aisle's wall ends: against the tower, and against the turret.
pub(super) const ENDS: [f32; 2] = [17.6, 20.1];

pub(super) fn draw(s: &mut Site) {
    for k in 0..2 {
        aisle(s, k);
        clerestory(s, k);
    }
    nave_roof(s);
    transept(s);
}

/// Which way side `k` looks: west, then east.
pub(super) fn way(k: usize) -> f32 {
    [-1., 1.][k]
}

/// Aisle `k`: its wall with a two-light window between each pair of thin buttresses, and its
/// lean-to roof.
fn aisle(s: &mut Site, k: usize) {
    let side = way(k);
    let [outer, inner] = [WEST, EAST][k];
    let eaves = AISLE_EAVES[k];
    let z = [CROSSING, ENDS[k]];
    let nave = AXIS + side * NAVE;
    let over = [v2(outer + side * 0.3, eaves - 0.1), v2(nave, LEAN)];
    if s.near() {
        let x = [outer.min(inner), outer.max(inner)];
        s.with_finish(Finish::Stone, |s| {
            wall(&mut s.m, GREEN, false, z, x, [0., eaves], &[]);
        });
        let under = [v2(inner + side * 0.1, eaves - 0.3), v2(nave, LEAN - 0.35)];
        slope(&mut s.m, [ROOF, CREAM], over, under, z);
    } else {
        let mid = [0.5 * (outer + nave), 0.5 * (z[0] + z[1])];
        let size = [(outer - nave).abs(), z[1] - z[0]];
        s.block(GREEN, [mid[0], mid[1], size[0], size[1]], 0., eaves);
        let line = [over[0], over[1], v2(nave, eaves - 0.1)];
        extrude(s, ROOF, Along::Z, z, &line);
    }
    let wall = Wall::new([outer, 0.], [side, 0.], s.lod);
    let at = |z: f32| along(&wall, [outer, z]);
    let [sill, wide, high] = WINDOW;
    for z in WINDOWS {
        TRACERY.lancet(s, &wall, [at(z), sill], [wide, high]);
        if s.near() {
            let ring = Voussoirs {
                u: at(z),
                half: 0.5 * wide + 0.2,
                spring: sill + high - 1.45,
                point: 1.,
                wide: 0.4,
            };
            ring.draw(s, &wall, [BUFF, BROWN], sill, 0.1);
        }
    }
    for z in COLUMNS {
        buttress(s, BUFF, &wall, at(z), 0.7, &[[0.75, 5.2], [0.45, 9.2]]);
        if s.near() {
            stripes(s, &wall, [at(z), 0.7], [1.4, 5.2], 0.75);
        }
    }
    let u = [at(z[0]).min(at(z[1])), at(z[0]).max(at(z[1]))];
    wall.rib(s.m.part(BROWN), u, [0., 1.3], 0.25);
    wall.rib(s.m.part(BROWN), u, [eaves - 0.45, eaves - 0.12], 0.32);
    wall.rib(s.m.part(BUFF), u, [2.5, 2.75], 0.12);
    if s.full() {
        let n = ((u[1] - u[0]) / 0.7) as usize;
        let mid = 0.5 * (u[0] + u[1]);
        let part = s.m.part(BUFF);
        for x in facade::bays(u[1] - u[0], n) {
            let x = mid + x;
            wall.rib(
                part,
                [x - 0.12, x + 0.12],
                [eaves - 0.75, eaves - 0.45],
                0.24,
            );
        }
    }
}

/// The strip of small lights over aisle `k`'s roof, between posts with copper caps.
fn clerestory(s: &mut Site, k: usize) {
    let side = way(k);
    let outer = AXIS + side * NAVE;
    let z = [CROSSING, FRONT[0]];
    if s.near() {
        let x = [outer, outer - side * 0.5];
        let x = [x[0].min(x[1]), x[0].max(x[1])];
        let y = [LEAN - 0.6, EAVES - 0.4];
        wall(&mut s.m, BROWN, false, z, x, y, &[]);
    } else if k == 0 {
        let mid = 0.5 * (z[0] + z[1]);
        s.block(GREEN, [AXIS, mid, 2. * NAVE, z[1] - z[0]], 0., EAVES);
    }
    let wall = Wall::new([outer, 0.], [side, 0.], s.lod);
    let at = |z: f32| along(&wall, [outer, z]);
    let lights = [LEAN + 0.35, EAVES - 0.55];
    let posts = [17., 13., 9., 5., 1., -3., -7., CROSSING + 0.3];
    for w in posts.windows(2) {
        let (a, b) = (at(w[0]), at(w[1]));
        let u = [a.min(b) + 0.3, a.max(b) - 0.3];
        let pane = Opening::new(0.5 * (a + b), u[1] - u[0], lights[0], lights[1], Head::Flat);
        wall.pane(s.m.part(DARK), pane, 0.03);
        let n = s.steps(7, 3, 0);
        let part = s.m.part(BUFF);
        for i in 1..n {
            let x = u[0] + (u[1] - u[0]) * i as f32 / n as f32;
            wall.rib(part, [x - 0.05, x + 0.05], lights, 0.1);
        }
    }
    if s.near() {
        for z in posts {
            let u = at(z);
            wall.rib(
                s.m.part(BUFF),
                [u - 0.25, u + 0.25],
                [LEAN - 0.1, EAVES + 0.3],
                0.45,
            );
            let c = v2(outer + side * 0.24, z);
            turned(
                s,
                COPPER,
                c.into(),
                4,
                &[(0.34, EAVES + 0.3), (0.34, EAVES + 0.45), (0., EAVES + 1.3)],
            );
        }
    }
}

/// The steep slate roof, hollow over the nave, its end over the transept and the iron cresting on
/// both ridges.
fn nave_roof(s: &mut Site) {
    let hall = NAVE_ROOF;
    let steep = (RIDGE - EAVES) / NAVE;
    if s.near() {
        for k in 0..2 {
            let side = way(k);
            let at = |half: f32, y: f32| v2(AXIS + side * half, y);
            let over = [at(NAVE + 0.35, EAVES - 0.35 * steep), at(0., RIDGE)];
            let under = [
                at(NAVE - 0.1, EAVES + 0.1 * steep - 0.6),
                at(0., RIDGE - 0.6),
            ];
            slope(&mut s.m, [ROOF, CREAM], over, under, [PULPIT[1], FRONT[0]]);
        }
    } else {
        extrude(
            s,
            ROOF,
            Along::Z,
            [PULPIT[1], FRONT[0]],
            &hall.gable(0.35, 0.),
        );
    }
    let end = [CROSSING, PULPIT[1] + 0.02];
    s.with_finish(Finish::Stone, |s| {
        s.block(
            GREEN,
            [AXIS, 0.5 * (end[0] + end[1]), 2. * NAVE, end[1] - end[0]],
            14.4,
            EAVES,
        );
        extrude(s, GREEN, Along::Z, end, &hall.gable(0., 0.4));
    });
    // The low roof that joins it to the transept's.
    let link = [v2(AXIS - 3.6, 17.2), v2(AXIS + 3.6, 17.2), v2(AXIS, 22.6)];
    extrude(s, ROOF, Along::Z, [-18.3, CROSSING], &link);
    let lines = [
        [v(AXIS, RIDGE, PULPIT[1]), v(AXIS, RIDGE, FRONT[0])],
        [
            v(TRANSEPT.run[0] + 0.7, 22.9, -18.3),
            v(TRANSEPT.run[1] - 0.7, 22.9, -18.3),
        ],
    ];
    if s.full() {
        for [a, b] in lines {
            let up = Vec3::Y * 0.35;
            s.rod(IRON, a + up, b + up, 0.04);
            let n = (a.distance(b) / 0.8) as usize;
            for i in 0..=n {
                let p = a.lerp(b, i as f32 / n as f32);
                s.rod(IRON, p - Vec3::Y * 0.1, p + 2. * up, 0.035);
            }
        }
    }
}

/// The transept, as tall as a church of its own: a great window in each gable, two rows of small
/// lights in its roof, and copper on its copings.
fn transept(s: &mut Site) {
    TRANSEPT.draw(s, GREEN, ROOF, 0.4);
    let [z0, z1] = TRANSEPT.across;
    let (mid, half) = (0.5 * (z0 + z1), 0.5 * (z1 - z0));
    for (k, end) in TRANSEPT.run.into_iter().enumerate() {
        let side = way(k);
        let wall = TRANSEPT.wall(Vec2::X * side, s.lod);
        let size = [half, TRANSEPT.eaves, TRANSEPT.ridge - TRANSEPT.eaves];
        raking(s, COPPER, &wall, size, [0.35, 0.7], [-0.7, 0.12]);
        let great = Voussoirs {
            u: 0.,
            half: 4.1,
            spring: 8.6,
            point: 1.2,
            wide: 0.7,
        };
        great.draw(s, &wall, [BROWN, BROWN], 3.6, 0.25);
        let window = Tracery {
            lights: 4,
            ..TRACERY
        };
        window.lancet(s, &wall, [0., 7.6], [4.2, 7.4]);
        frame_of(4.6, 0., 15.2).draw(s, &wall, [BUFF, BROWN], 7.6, 0.18);
        for i in 0..5 {
            let u = 1.3 * (i as f32 - 2.);
            TRACERY.lancet(s, &wall, [u, 4.], [0.8, 2.7]);
        }
        for u in [-half + 0.8, half - 0.8] {
            buttress(s, BUFF, &wall, u, 1.2, &[[0.45, 7.], [0.3, 12.4]]);
            stripes(s, &wall, [u, 1.2], [1.4, 7.], 0.45);
        }
        wall.rib(s.m.part(BROWN), [-half, half], [0., 1.4], 0.25);
        let tip = [end - side * 0.35, mid];
        pinnacle(s, BUFF, tip, 0.5, [22.8, 24.2, 25.8]);
        // Little lights in the slopes.
        if s.near() {
            for i in 0..4 {
                dormer(s, [-8. + 5.2 * i as f32, mid + side * half], side);
            }
        }
    }
    let north = TRANSEPT.wall(Vec2::NEG_Y, s.lod);
    for u in facade::bays(21., 5) {
        TRACERY.lancet(s, &north, [u, 6.2], [1.5, 5.4]);
        s.window(
            [DARK, BUFF],
            north,
            Opening::new(u, 1.1, 2., 4.4, Head::Flat),
        );
    }
    for u in [-6.3, -2.1, 2.1, 6.3] {
        buttress(s, BUFF, &north, u, 0.8, &[[0.5, 5.4], [0.3, 10.]]);
    }
    north.rib(s.m.part(BROWN), [-11.2, 11.2], [12.9, 13.3], 0.3);
}

fn frame_of(wide: f32, u: f32, top: f32) -> Voussoirs {
    Voussoirs {
        u,
        half: 0.5 * wide,
        spring: top - crate::stained::rise(wide),
        point: 1.,
        wide: 0.5,
    }
}

/// A small three-cornered light in the transept's roof, over the eaves at `foot`, on the slope
/// that looks along `side`.
fn dormer(s: &mut Site, [x, foot]: [f32; 2], side: f32) {
    let [z0, z1] = TRANSEPT.across;
    let steep = (TRANSEPT.ridge - TRANSEPT.eaves) / (0.5 * (z1 - z0));
    let on = |y: f32| foot - side * (y - TRANSEPT.eaves) / steep;
    for y in [15.6, 18.6] {
        let z = on(y);
        let [a, b] = [-0.55, 0.55].map(|u| v(x + u, y, z + side * 0.05));
        let tip = v(x, y + 1.2, z + side * 0.05);
        let back = v(x, y + 1.2, on(y + 1.2));
        face(s.m.part(COPPER), &[a, b, tip], Vec3::Z * side);
        let part = s.m.part(ROOF);
        face(part, &[a, tip, back], v(-1., 0.5, 0.));
        face(part, &[b, tip, back], v(1., 0.5, 0.));
    }
}
