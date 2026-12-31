//! The tower on the corner with its spire of brown stone, the turret at the front's other end and
//! the one before the transept.
use super::*;

pub(super) fn draw(s: &mut Site) {
    tower(s);
    belfry(s);
    spire(s);
    east_turret(s);
    corner_turret(s);
    // The post at the transept's far corner.
    turned(s, SPIRE, [-11., -24.2], 8, &[(0.75, 0.), (0.75, 16.4)]);
    turned(
        s,
        SPIRE,
        [-11., -24.2],
        8,
        &[
            (0.95, 16.4),
            (0.95, 17.),
            (0.6, 17.2),
            (0.55, 19.4),
            (0., 23.4),
        ],
    );
}

/// The square stages: plinth, stair windows that climb, paired windows, and buttresses in stripes.
fn tower(s: &mut Site) {
    let square = [TOWER.x, TOWER.y, 2. * TOWER_HALF, 2. * TOWER_HALF];
    s.with_finish(Finish::Stone, |s| s.block(GREEN, square, 0., 18.));
    plinth(s, square);
    s.course(BROWN, square, [11., 11.4], 0.2);
    s.course(BROWN, square, [17.8, 18.4], 0.45);
    for (i, (wall, _)) in Wall::sides(square, s.lod).into_iter().enumerate() {
        // North and east it stands against the church.
        let hidden = i == 1 || i == 2;
        for side in [-1.0f32, 1.] {
            let u = side * (TOWER_HALF - 0.65);
            let from = if hidden { 13. } else { 0. };
            if from == 0. {
                buttress(s, BUFF, &wall, u, 1.3, &[[0.75, 10.], [0.4, 16.6]]);
                stripes(s, &wall, [u, 1.3], [1.8, 9.8], 0.75);
                stripes(s, &wall, [u, 1.3], [11.4, 16.4], 0.4);
                if s.near() {
                    gablet(s, BUFF, &wall, [u, 1.2], [9.6, 1.9], 0.8);
                }
            } else if i == 1 {
                proud(s, BUFF, &wall, [u - 0.65, u + 0.65], [15.4, 17.8], 0.3);
            }
        }
        // Over the aisle's roof they are shorter, and the nave's hides them.
        let pair = [[12.6, 3.7], [14.3, 2.2], [0.; 2], [12.6, 3.7]][i];
        for u in [-1.05, 1.05] {
            if pair[1] > 0. {
                window(s, &wall, [u, pair[0]], [0.9, pair[1]]);
            }
        }
        if i == 0 {
            for (k, u) in [-1.35, 0., 1.35].into_iter().enumerate() {
                window(s, &wall, [u, 6.1 - 1.15 * k as f32], [0.8, 3.2]);
            }
        }
        if i == 3 {
            west_door(s, &wall);
        }
    }
}

/// A course of heavy blocks round the foot of a tower.
fn plinth(s: &mut Site, square: [f32; 4]) {
    s.course(BROWN, square, [0., 1.7], 0.3);
    s.course(BUFF, square, [1.7, 1.95], 0.2);
}

/// A lancet of one light in a frame of two stones by turns.
fn window(s: &mut Site, wall: &Wall, [u, sill]: [f32; 2], [wide, high]: [f32; 2]) {
    let light = Opening::new(u, wide, sill, sill + high, Head::Pointed);
    wall.pane(s.m.part(DARK), light, 0.03);
    if s.near() {
        frame(wide, u, sill + high).draw(s, wall, [BUFF, BROWN], sill, 0.12);
        let half = 0.5 * wide + 0.25;
        wall.rib(
            s.m.part(BROWN),
            [u - half, u + half],
            [sill - 0.25, sill],
            0.2,
        );
    }
}

/// The stones round a window `wide` across whose point is at `top`.
fn frame(wide: f32, u: f32, top: f32) -> Voussoirs {
    Voussoirs {
        u,
        half: 0.5 * wide,
        spring: top - crate::stained::rise(wide),
        point: 1.,
        wide: (0.3 * wide).clamp(0.24, 0.5),
    }
}

/// The door on the west side under its tall gable, up a flight of steps.
fn west_door(s: &mut Site, wall: &Wall) {
    proud(s, BUFF, wall, [-1.6, 1.6], [0., 5.4], 1.1);
    let ahead = Wall {
        at: wall.at + wall.out * 1.1,
        ..*wall
    };
    gablet(s, GREEN, wall, [0., 3.7], [5.2, 4.6], 1.1);
    let door = Opening::new(0., 1.9, 1.2, 5.6, Head::Pointed);
    ahead.pane(s.m.part(DOORS), door, 0.05);
    if s.near() {
        frame(1.9, 0., 5.6).draw(s, &ahead, [BUFF, BROWN], 1.2, 0.15);
    }
    for i in 0..6 {
        let out = 1.1 + 0.32 * (6 - i) as f32;
        proud(
            s,
            STEP,
            wall,
            [-1.5, 1.5],
            [0.2 * i as f32, 0.2 * (i + 1) as f32],
            out,
        );
    }
}

/// The eight sides over the square, each with a window under a gablet, and the smaller eight over
/// those.
fn belfry(s: &mut Site) {
    let p: [f32; 2] = TOWER.into();
    let wide = 2. * TOWER_HALF + 0.5;
    s.with_finish(Finish::Stone, |s| {
        s.taper(GREEN, [p[0], p[1], wide, wide], 18.4, 20.8, [5.2, 5.2]);
        turned(
            s,
            GREEN,
            p,
            8,
            &[(2.35, 20.4), (2.35, 27.6), (1.9, 29.4), (1.9, 35.4)],
        );
    });
    turned(s, BROWN, p, 8, &[(2.15, 35.4), (2.2, 36.)]);
    for x in [-1.0f32, 1.] {
        for z in [-1.0f32, 1.] {
            let q = [p[0] + 2.75 * x, p[1] + 2.75 * z];
            pinnacle(s, SPIRE, q, 0.95, [18.2, 23., 26.6]);
        }
    }
    let low = Stage {
        r: 2.35,
        sill: 22.4,
        high: 4.2,
        gable: 3.8,
    };
    let high = Stage {
        r: 1.9,
        sill: 30.6,
        high: 4.,
        gable: 0.,
    };
    for stage in [low, high] {
        stage.draw(s, TOWER, GREEN);
    }
    if s.near() {
        for k in 0..8 {
            let q = eighth(TOWER, 2.5, k);
            pinnacle(s, SPIRE, q, 0.5, [22., 28., 31.]);
            let q = eighth(TOWER, 2., k);
            pinnacle(s, SPIRE, q, 0.36, [35.6, 36.8, 38.4]);
        }
    }
}

/// The corner `k` of an eight-sided tower about `c` whose flats are `r` from its middle.
fn eighth(c: Vec2, r: f32, k: usize) -> [f32; 2] {
    let way = Vec2::from_angle(TAU * (k as f32 + 0.5) / 8.);
    (c + way * r / (PI / 8.).cos()).into()
}

/// An eight-sided stage with a window in each side: how far out its flats lie, the windows' sill
/// and height, and how high the gablet over each climbs.
#[derive(Clone, Copy)]
struct Stage {
    r: f32,
    sill: f32,
    high: f32,
    gable: f32,
}

impl Stage {
    fn draw(&self, s: &mut Site, c: Vec2, stone: Colour) {
        let side = 2. * self.r * (PI / 8.).tan();
        let wide = 0.5 * side;
        for k in 0..8 {
            let wall = Wall::round(c, self.r, TAU * k as f32 / 8., s.lod);
            let top = self.sill + self.high;
            let light = Opening::new(0., wide, self.sill, top, Head::Pointed);
            wall.pane(s.m.part(DARK), light, 0.03);
            if !s.near() {
                continue;
            }
            if s.full() {
                frame(wide, 0., top).draw(s, &wall, [BUFF, BROWN], self.sill, 0.08);
            }
            if self.gable > 0. {
                let foot = top - 0.3;
                gablet(s, stone, &wall, [0., side], [foot, self.gable], 0.18);
            }
        }
    }
}

/// The spire: a crown of gablets, then a slim shaft that swells at two knops, and a stone cross.
fn spire(s: &mut Site) {
    let p: [f32; 2] = TOWER.into();
    let line = [
        (1.5, 36.),
        (1.3, 40.2),
        (0.9, 41.2),
        (0.56, 47.2),
        (0.78, 47.6),
        (0.78, 48.),
        (0.46, 48.3),
        (0.24, 51.4),
        (0.4, 51.6),
        (0.4, 51.8),
        (0.1, 52.1),
    ];
    turned(s, SPIRE, p, 8, &line);
    if s.near() {
        let crown = Stage {
            r: 1.42,
            sill: 36.6,
            high: 2.4,
            gable: 3.,
        };
        crown.draw(s, TOWER, SPIRE);
        for k in 0..8 {
            pinnacle(s, SPIRE, eighth(TOWER, 1.45, k), 0.3, [36., 39.6, 41.8]);
        }
    }
    cross(s, SPIRE, p, [51.8, 53.6], Along::X);
    turned(s, SPIRE, p, 4, &[(0.12, 52.8), (0.3, 53.05), (0.12, 53.3)]);
}

/// The turret at the front's east end: striped buttresses, three storeys of small windows, a steep
/// gable to each side, and a spire over two rings of openings.
fn east_turret(s: &mut Site) {
    let square = [TURRET.x, TURRET.y, 2. * TURRET_HALF, 2. * TURRET_HALF];
    s.with_finish(Finish::Stone, |s| {
        s.block(GREEN, square, 0., 14.6);
        s.taper(GREEN, square, 14.6, 17.4, [2., 2.]);
    });
    plinth(s, square);
    for y in [5.8, 10.] {
        s.course(BROWN, square, [y, y + 0.35], 0.18);
    }
    for (i, (wall, _)) in Wall::sides(square, s.lod).into_iter().enumerate() {
        if i == 3 {
            continue;
        }
        gablet(s, GREEN, &wall, [0., 3.4], [14.2, 3.8], 0.2);
        if i == 1 {
            continue;
        }
        for u in [-TURRET_HALF + 0.45, TURRET_HALF - 0.45] {
            buttress(s, BUFF, &wall, u, 0.9, &[[0.5, 9.8], [0.3, 13.4]]);
            stripes(s, &wall, [u, 0.9], [1.8, 9.6], 0.5);
            stripes(s, &wall, [u, 0.9], [10.4, 13.2], 0.3);
        }
        for u in [-0.6, 0.6] {
            window(s, &wall, [u, 2.9], [0.62, 2.2]);
            window(s, &wall, [u, 6.6], [0.62, 2.2]);
        }
        window(s, &wall, [0., 10.7], [1.3, 3.5]);
    }
    for x in [-1.0f32, 1.] {
        for z in [-1.0f32, 1.] {
            let mut q = TURRET + v2(x, z) * (TURRET_HALF - 0.1);
            if z < 0. {
                // Clear of the organ loft behind the wall.
                q.x = q.x.max(AXIS + NAVE + 0.3);
            }
            pinnacle(s, SPIRE, q.into(), 0.6, [12., 15.8, 18.6]);
        }
    }
    lantern(s, TURRET, [1.25, 15.], 31.2);
}

/// The turret in the corner before the transept, with a small gabled door at its foot.
fn corner_turret(s: &mut Site) {
    let p: [f32; 2] = CORNER.into();
    s.with_finish(Finish::Stone, |s| {
        turned(s, GREEN, p, 8, &[(1.8, 0.), (1.8, 16.)])
    });
    turned(s, BROWN, p, 8, &[(1.95, 0.), (1.95, 1.8)]);
    turned(
        s,
        BROWN,
        p,
        8,
        &[(1.8, 15.6), (2.15, 16.3), (2.15, 16.8), (1.35, 17.4)],
    );
    let wall = Wall::round(CORNER, 1.8, PI, s.lod);
    proud(s, BUFF, &wall, [-1., 1.], [0., 3.2], 0.7);
    gablet(s, GREEN, &wall, [0., 2.3], [3., 2.8], 0.7);
    let ahead = Wall {
        at: wall.at + wall.out * 0.7,
        ..wall
    };
    let door = Opening::new(0., 1.1, 0.4, 3.3, Head::Pointed);
    ahead.pane(s.m.part(DOORS), door, 0.05);
    if s.near() {
        frame(1.1, 0., 3.3).draw(s, &ahead, [BUFF, BROWN], 0.4, 0.12);
        for (y, k) in [(6., 3), (6., 5), (10.5, 3), (10.5, 4), (10.5, 5)] {
            let wall = Wall::round(CORNER, 1.8, TAU * k as f32 / 8., s.lod);
            window(s, &wall, [0., y], [0.5, 2.4]);
        }
    }
    lantern(s, CORNER, [1.35, 17.], 30.6);
}

/// The two rings of openings and the little spire that end a turret, up to `tip`: the first ring's
/// size and foot.
fn lantern(s: &mut Site, c: Vec2, [r, foot]: [f32; 2], tip: f32) {
    let p: [f32; 2] = c.into();
    let rise = tip - foot;
    let (mid, top) = (foot + 0.4 * rise, foot + 0.64 * rise);
    let line = [
        (r, foot),
        (r, mid - 0.4),
        (0.72 * r, mid),
        (0.72 * r, top - 0.4),
        (0.95 * r, top - 0.2),
        (0.95 * r, top),
        (0.66 * r, top + 0.1),
        (0.16, tip - 1.2),
        (0.3, tip - 1.),
        (0.3, tip - 0.8),
        (0.1, tip - 0.6),
        (0.22, tip - 0.3),
        (0., tip),
    ];
    turned(s, SPIRE, p, 8, &line);
    if !s.near() {
        return;
    }
    Stage {
        r,
        sill: mid - 4.,
        high: 2.4,
        gable: 1.9,
    }
    .draw(s, c, SPIRE);
    Stage {
        r: 0.72 * r,
        sill: mid + 0.7,
        high: 2.2,
        gable: 1.,
    }
    .draw(s, c, SPIRE);
    for k in 0..8 {
        pinnacle(
            s,
            SPIRE,
            eighth(c, 1.04 * r, k),
            0.26,
            [mid - 4.6, mid - 1., mid + 1.2],
        );
    }
}
