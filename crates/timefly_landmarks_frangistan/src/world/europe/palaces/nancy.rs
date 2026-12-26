//! Place Stanislas in Nancy: the town hall along one side (`+z`), two palaces on each of the next,
//! low houses on the fourth, and gates of black iron and gold in the corners.
use super::*;

const WALLS: Walls = Walls {
    wall: [230, 216, 188],
    trim: [214, 196, 162],
    roof: SLATE,
    pane: [66, 74, 84],
};
const IRON: Colour = [44, 46, 50];

pub(super) fn square(s: &mut Site) {
    let now = s.phase == Some("now");
    let paving = if now {
        [222, 206, 172]
    } else {
        [172, 164, 150]
    };
    s.block(paving, [0., 0., 184., 206.], 0., LOW);
    if now {
        for a in [-1., 1.] {
            let way = Vec2::new(116., a * 142.);
            s.placed(Vec2::ZERO, way.to_angle(), |s| {
                s.block(
                    [128, 122, 112],
                    [0., 0., way.length(), 3.],
                    LOW - 0.1,
                    LOW + 0.05,
                );
            });
        }
    }
    let tall = Range {
        walls: WALLS,
        plan: [0., 88., 98., 26.],
        foot: 0.,
        eaves: 19.,
        ridge: 21.4,
        top: Top::Flat,
        rows: &[[1.2, 4.6], [7.6, 5.2], [14.4, 2.6]],
        wide: 1.8,
        bay: 3.9,
        arched: true,
        dormers: false,
        chimneys: 0,
    };
    tall.build(s);
    front(s, [0., 75., 18.]);
    for side in [-1., 1.] {
        s.block(WALLS.wall, [side * 45., 75.4, 8., 1.6], 0., 19.6);
        for z in [-38., 36.] {
            Range {
                plan: [side * 75., z, 27., 44.],
                ..tall
            }
            .build(s);
            vases(s, [side * 62., z, 1.5, 40.]);
        }
        // The low houses toward the old town.
        Range {
            plan: [side * 34., -86., 44., 14.],
            eaves: 8.6,
            ridge: 10.4,
            rows: &[[1.2, 5.]],
            ..tall
        }
        .build(s);
        vases(s, [side * 34., -79.6, 42., 1.5]);
        corner(s, Vec2::new(side * 57., 66.), side, false);
        corner(s, Vec2::new(side * 59., -70.), side, true);
    }
    vases(s, [0., 75.6, 94., 1.5]);
    middle(s);
}

/// The middle of the town hall: columns, a gable with the town's arms, and a balcony.
fn front(s: &mut Site, [x, z, wide]: [f32; 3]) {
    let c = WALLS.trim;
    s.block(WALLS.wall, [x, z, wide, 2.4], 0., 20.);
    for i in 0..5 {
        let u = x + (i as f32 - 2.) * wide / 4.6;
        s.block(c, [u, z - 1.5, 1., 0.9], 7., 19.4);
        if i < 4 {
            let u = u + 0.5 * wide / 4.6;
            s.light(
                DARK,
                Vec3::new(u, 1., z - 1.2),
                Vec2::NEG_Y,
                [2.2, 5.],
                false,
            );
            s.light(
                WALLS.pane,
                Vec3::new(u, 8., z - 1.2),
                Vec2::NEG_Y,
                [2., 6.],
                false,
            );
        }
    }
    s.block(IRON, [x, z - 2., wide, 1.6], 6.7, 7.6);
    let gable = [
        Vec2::new(-0.5 * wide - 0.4, 0.),
        Vec2::new(0.5 * wide + 0.4, 0.),
        Vec2::new(0., 4.4),
    ];
    s.pierced(c, Vec3::new(x, 20., z - 0.6), Vec2::X, &gable, 2.6);
    s.m.collide(Vec3::new(x, 21., z - 0.6), Vec3::new(wide * 0.6, 2., 2.4));
    s.medal(GOLD, Vec3::new(x, 21.6, z - 1.95), Vec2::NEG_Y, 1.1);
}

/// Stone vases and figures along the rail of a roof.
fn vases(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    let n = s.steps(11, 6, 0);
    let top = if z < -70. { 10.4 } else { 21.4 };
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32 - 0.5;
        let p = if l > w {
            Vec2::new(x + t * l, z)
        } else {
            Vec2::new(x, z + t * w)
        };
        if top > 20. && p.x.abs() < 10. {
            continue;
        }
        let vase = [
            (0.3, top - 0.3),
            (0.65, top + 1.),
            (0.3, top + 1.5),
            (0.5, top + 1.8),
            (0., top + 2.5),
        ];
        s.post(WALLS.trim, p, &vase, 6);
    }
}

/// A gate in a corner: tall posts of iron with gold crowns, and in two of the corners a fountain.
fn corner(s: &mut Site, p: Vec2, side: f32, wet: bool) {
    let across = Vec2::new(side, if wet { -1. } else { 1. })
        .normalize()
        .perp();
    for i in 0..5 {
        let u = (i as f32 - 2.) * 4.6;
        let q = p + across * u;
        let high = [8.2, 9.4, 11.4, 9.4, 8.2][i];
        s.block(IRON, [q.x, q.y, 0.9, 0.9], 0., high);
        s.block(GOLD, [q.x, q.y, 1.2, 1.2], high - 1.1, high - 0.6);
        s.post(
            GOLD,
            q,
            &[
                (0.7, high),
                (0.9, high + 0.5),
                (0.2, high + 1.),
                (0.35, high + 1.4),
                (0., high + 2.),
            ],
            6,
        );
        if i < 4 && s.near() {
            let r = q + across * 4.6;
            let arch = |k: usize| {
                let t = k as f32 / 6.;
                point(q.lerp(r, t), 6.4 + 1.9 * (PI * t).sin())
            };
            for k in 0..6 {
                s.beam(
                    if k % 2 == 0 { GOLD } else { IRON },
                    arch(k),
                    arch(k + 1),
                    0.14,
                );
            }
            if wet || i == 0 || i == 3 {
                s.railing(IRON, [q, r], [LOW, 5.4]);
            }
            let lamp = point(q.lerp(r, 0.5), 7.6);
            s.block(GOLD, [lamp.x, lamp.z, 0.5, 0.5], 6.7, 7.7);
        }
    }
    if wet {
        // Neptune on one side, and his wife on the other.
        let q = p - Vec2::new(side, -1.).normalize() * 5.;
        s.basin([196, 186, 166], q, [6., LOW - 0.1, 0.9]);
        s.post([150, 144, 132], q, &[(2.6, LOW), (1.8, 2.4), (1., 3.4)], 7);
        s.on_a_block([[150, 144, 132], [92, 100, 96]], q, [0.8, 3.2, 0.8, 3.]);
        if s.full() {
            for k in 0..6 {
                let v = radial(k, 6);
                s.beam(
                    [206, 224, 228],
                    point(q + v * 1.4, 2.8),
                    point(q + v * 3.6, 1.2),
                    0.08,
                );
            }
        }
    }
}

/// Whoever stands in the middle.
fn middle(s: &mut Site) {
    let stone = [222, 216, 204];
    s.block(stone, [0., 0., 12., 12.], LOW - 0.1, LOW + 0.5);
    match s.phase {
        Some("louis") => {
            s.on_a_block([stone, [92, 84, 64]], Vec2::ZERO, [2., LOW + 0.5, 4.6, 4.4]);
            for k in 0..4 {
                let p = Vec2::from_angle(PI * (0.25 + 0.5 * k as f32)) * 4.2;
                s.on_a_block([stone, [92, 84, 64]], p, [0.5, LOW + 0.5, 0.8, 2.2]);
            }
        }
        Some("wings") => {
            s.on_a_block([stone, stone], Vec2::ZERO, [1.6, LOW + 0.5, 3.6, 3.4]);
            for side in [-1., 1.] {
                let wing = [
                    Vec2::new(0., 0.),
                    Vec2::new(side * 1.9, 1.5),
                    Vec2::new(side * 0.5, -1.1),
                ];
                s.pierced(stone, Vec3::new(0., 7.4, 0.35), Vec2::X, &wing, 0.2);
            }
        }
        _ => {
            s.on_a_block([stone, BRONZE], Vec2::ZERO, [1.9, LOW + 0.5, 5.2, 5.]);
            // He points at the old town.
            s.beam(
                BRONZE,
                Vec3::new(0.6, 9.9, 0.),
                Vec3::new(1.4, 10., -2.),
                0.24,
            );
        }
    }
}
