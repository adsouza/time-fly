//! The cathedral of Vigan: a wide, low church with buttresses against earthquakes, and its bell
//! tower standing apart. `+x` looks out of the front door, to the west-north-west.
use super::*;

/// The church's middle, from the model's.
const BODY: [f32; 4] = [-7., 8., 74., 26.];
const TOWER: Vec2 = Vec2::new(41., -22.);

pub(super) fn cathedral(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(TURF, [0., 0., 104., 66.], 0., LOW);
    s.block(PATH, [40., 6., 22., 44.], 0.3, 0.9);
    match phase {
        "first" => first(s, false),
        "burnt" => first(s, true),
        _ => {
            church(s);
            tower(s, phase == "cracked");
        }
    }
    for i in 0..s.steps(8, 6, 3) {
        let p = Vec2::new(-46. + 11. * i as f32, -14. - 9. * spread(i * 3));
        if p.distance(TOWER) > 12. {
            s.tree(p, 0.4, if i == 0 { 9. } else { 4. + 4. * spread(i) });
        }
    }
}

/// The church before this one: a plain hall of brick under thatch.
fn first(s: &mut Site, burnt: bool) {
    let wall: Colour = if burnt {
        [116, 98, 84]
    } else {
        [214, 196, 164]
    };
    let at = [-2., 8., 48., 17.];
    let top = if burnt { 5. } else { 7.4 };
    s.room(
        wall,
        at,
        1.2,
        [0., top],
        [[0., 0.], [3., 4.2], [0., 0.], [0., 0.]],
    );
    for side in [-1., 1.] {
        for i in 0..6 {
            let x = -21. + 7.6 * i as f32;
            s.taper(
                wall,
                [x, 8. + side * 9.4, 1.6, 2.],
                0.,
                0.7 * top,
                [1.6, 0.6],
            );
        }
    }
    if burnt {
        for i in 0..s.steps(12, 8, 4) {
            let a = Vec2::new(-22. + 40. * spread(i * 3), 8. + 12. * (spread(i * 7) - 0.5));
            let b = a + Vec2::from_angle(6. * spread(i + 2)) * 4.;
            if (b.y - 8.).abs() < 7. && b.x > -25. && b.x < 21. {
                s.beam(DARK, point(a, 0.9), point(b, 1. + 1.8 * spread(i)), 0.22);
            }
        }
    } else {
        s.gable([164, 138, 94], [-2., 8., 50., 20.], top, 7.);
        s.block(wall, [22.2, 8., 1.4, 15.], top, 10.);
        s.gable(wall, [22.2, 8., 1.4, 9.], 10., 3.6);
    }
}

fn church(s: &mut Site) {
    let white: Colour = [236, 230, 214];
    let trim: Colour = [214, 186, 132];
    let iron: Colour = [150, 84, 62];
    let [x, z, l, w] = BODY;
    let (low, high) = (8.6, 12.4);
    let front = x + 0.5 * l;
    let doors = [[0., 0.], [3.4, 5.4], [0., 0.], [0., 0.]];
    s.room(white, [x, z, l, w], 1.3, [0., low], doors);
    s.block([196, 176, 150], [x, z, l - 2., w - 2.], 0.4, 0.9);
    // Three naves between two rows of piers, the middle one the highest.
    for side in [-1., 1.] {
        let u = z + side * 5.6;
        for i in 0..8 {
            s.block(white, [x - 28. + 8. * i as f32, u, 1.5, 1.5], 0.8, low);
        }
        s.block(white, [x, u, l - 2., 1.2], low, high);
        let edge = z + side * 0.5 * w;
        let slope = [
            Vec3::new(x - 0.5 * l, low, edge + side * 0.7),
            Vec3::new(x + 0.5 * l, low, edge + side * 0.7),
            Vec3::new(x + 0.5 * l, high - 1., u),
            Vec3::new(x - 0.5 * l, high - 1., u),
        ];
        face(s.m.part(iron), &slope, Vec3::new(0., 1., 0.3 * side));
        face(s.m.part(white), &slope, Vec3::new(0., -1., -0.3 * side));
        let deep = 0.5 * w - 5.6;
        s.m.collide(
            Vec3::new(x, low + 1.4, z + side * (5.6 + 0.5 * deep)),
            Vec3::new(l, 2., deep),
        );
        for i in 0..7 {
            let at = [x - 30. + 9.6 * i as f32, edge + side * 1.6, 2.6, 3.6];
            s.taper(white, at, 0., low - 0.6, [2.4, 1.2]);
        }
        let ends = [-0.5, 0.5].map(|k| Vec2::new(x + k * l, edge));
        s.openings(
            DARK,
            ends,
            Vec2::Y * side,
            s.steps(8, 5, 0),
            3.4,
            [1.5, 3.2],
        );
    }
    s.gable(iron, [x, z, l + 0.4, 13.4], high, 3.8);
    // The altar, plated with silver.
    let y = 0.9;
    let back = x - 0.5 * l + 3.;
    s.block([206, 206, 204], [back + 2., z, 1.6, 4.], y, y + 1.2);
    s.stepped(
        [196, 170, 104],
        [back, z, 1.6, 9.],
        [y, y + 8.],
        5,
        [0.8, 2.6],
    );
    for i in 0..s.steps(10, 6, 2) {
        for side in [-1., 1.] {
            s.block(
                TIMBER,
                [x - 20. + 5. * i as f32, z + 2.7 * side, 0.8, 3.6],
                y,
                y + 0.9,
            );
        }
    }
    let room = [
        Vec3::new(x - 0.5 * l, 0.5, z - 0.5 * w),
        Vec3::new(front, high + 3., z + 0.5 * w),
    ];
    for k in [-22., 0., 22.] {
        s.m.light(Vec3::new(x + k, 8., z), 22., room);
    }
    facade(s, [white, trim], front, z, w);
}

/// The front: pilasters in pairs, three doors, a curved gable and lions from China in relief.
fn facade(s: &mut Site, [white, trim]: [Colour; 2], x: f32, z: f32, w: f32) {
    for side in [-1., 1.] {
        s.block(
            white,
            [x + 0.3, z + side * 0.32 * w, 1.6, 0.36 * w],
            0.,
            10.4,
        );
        s.block(DARK, [x + 1.12, z + side * 8., 0.12, 2.2], 0.9, 4.6);
        s.block(DARK, [x + 1.12, z + side * 8., 0.12, 1.5], 6.2, 8.4);
        for u in [4.4, 5.6, 11., 12.2] {
            s.block(trim, [x + 1.2, z + side * u, 0.5, 0.8], 0., 9.8);
        }
    }
    s.block(white, [x + 0.3, z, 1.6, 8.], 6.4, 13.4);
    s.block(DARK, [x + 1.12, z, 0.12, 2.4], 8., 11.);
    s.block(trim, [x + 0.4, z, 1.9, w + 2.4], 9.8, 10.4);
    let gable: Vec<_> = [
        (-13., 0.),
        (13., 0.),
        (11., 1.6),
        (8., 2.2),
        (6.4, 4.4),
        (4., 5.4),
        (2., 7.6),
        (0., 8.2),
        (-2., 7.6),
        (-4., 5.4),
        (-6.4, 4.4),
        (-8., 2.2),
        (-11., 1.6),
    ]
    .map(|(u, y)| Vec2::new(u, y))
    .into();
    s.relief(white, Vec3::new(x - 0.4, 10.4, z), Vec2::X, &gable, 1.2);
    s.relief(white, Vec3::new(x + 0.6, 10.4, z), Vec2::NEG_X, &gable, 1.2);
    s.post(
        trim,
        Vec2::new(x + 0.2, z),
        &[(0.4, 18.4), (0.3, 19.2), (0., 20.)],
        8,
    );
    for side in [-1., 1.] {
        for u in [7., 12.4] {
            let y = if u > 10. { 11.4 } else { 13. };
            s.post(
                trim,
                Vec2::new(x + 0.2, z + side * u),
                &[(0.6, y - 1.), (0.5, y + 0.4), (0., y + 1.8)],
                8,
            );
        }
    }
}

/// The bell tower, 25 m high, eight-sided above, with a cock for Saint Peter on its top.
fn tower(s: &mut Site, cracked: bool) {
    let c: Colour = [222, 208, 180];
    let trim: Colour = [198, 170, 122];
    let p = TOWER;
    let mut lo = 0.;
    for (i, (r, hi)) in [(5.2, 7.), (4.6, 12.6), (4., 17.6)].into_iter().enumerate() {
        s.post(
            c,
            p,
            &[
                (r, lo),
                (r, hi - 0.3),
                (r + 0.4, hi - 0.3),
                (r + 0.4, hi),
                (0., hi),
            ],
            8,
        );
        for k in 0..8 {
            let way = Vec2::from_angle((k as f32 + 0.5) * TAU / 8.);
            let q = p + way * (0.924 * r + 0.02);
            s.placed(q, way.to_angle(), |s| {
                let h = 0.5 * (hi - lo);
                s.block(DARK, [0., 0., 0.14, 0.42 * r], lo + 0.3 * h, lo + 1.4 * h);
                let gone = cracked && i == 2 && k % 3 == 0;
                if !gone {
                    s.block(trim, [0.06, 0.33 * r, 0.3, 0.2], lo, hi);
                }
            });
        }
        lo = hi;
    }
    s.post(
        trim,
        p,
        &[(4., 17.6), (3.4, 19.6), (1.7, 21.2), (0.7, 21.8)],
        8,
    );
    s.post(c, p, &[(0.9, 21.6), (0.9, 23.), (0., 23.8)], 8);
    s.rod(DARK, point(p, 23.6), point(p, 24.6), 0.06);
    s.block([176, 132, 60], [p.x, p.y, 0.9, 0.12], 24.4, 25.);
}
