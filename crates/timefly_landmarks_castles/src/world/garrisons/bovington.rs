//! The Tank Museum at Bovington: brick workshops full of tanks, more halls of steel, and the long
//! curved hall of 2009.
use super::*;
use timefly_core::transport::tanks::Tank;
use timefly_landmarks_kit::{beckon::WayIn, tanks};

const BRICK: Colour = [158, 92, 72];
const COPING: Colour = [196, 188, 172];
const ASBESTOS: Colour = [150, 152, 148];
const STEEL: Colour = [172, 182, 176];
const WHITE: Colour = [226, 228, 226];
const PAVING: Colour = [172, 168, 158];
const BOARDS: Colour = [186, 182, 172];
const GLASS: Colour = [96, 120, 130];
const POST: Colour = [96, 100, 102];
const TRACK: Colour = [64, 62, 58];
const KHAKI: Colour = [112, 104, 72];
const SAND: Colour = [184, 160, 112];
const GREEN: Colour = [78, 86, 58];
const COATS: [Colour; 3] = [[62, 78, 110], [150, 62, 54], [206, 196, 168]];

const FLOOR: f32 = 0.6;
/// How many workshops stand side by side, and each one's width and length.
const BAYS: usize = 4;
const BAY: Vec2 = Vec2::new(21., 74.);
const EAVES: f32 = 6.;
const HALL_TOP: f32 = 9.;

pub(super) fn museum(s: &mut Site) {
    let phase = s.phase;
    let halls = matches!(phase, Some("halls" | "now"));
    s.block(PAVING, [6., -26., 146., 124.], 0., FLOOR);
    workshops(s);
    if halls {
        for rect in [[-53.6, -48., 34.4, 52.], [56.4, -51.5, 15.6, 55.]] {
            shed(s, rect);
        }
    }
    if phase == Some("now") {
        story_hall(s);
    }
    collection(s);
    for i in 0..s.steps(9, 4, 0) {
        let p = Vec2::new(-30. + 8.3 * i as f32, 5. + 6. * spread(i * 7));
        s.figure(COATS[i % 3], p, FLOOR, 1.7);
    }
}

/// Four brick workshops under one row of gables, open to each other inside, with a door in the
/// front of each.
fn workshops(s: &mut Site) {
    let left = 6. - 0.5 * BAYS as f32 * BAY.x;
    let right = left + BAYS as f32 * BAY.x;
    let (back, front) = (-BAY.y, 0.);
    let mid = 0.5 * (back + front);
    for x in [left + 0.3, right - 0.3] {
        brickwork(s, BRICK, [x, mid, 0.6, BAY.y], 0., EAVES);
    }
    for i in 0..BAYS {
        let x = left + (i as f32 + 0.5) * BAY.x;
        // The doors stand open: 7 m wide and 5 m high.
        let pier = 0.5 * (BAY.x - 7.);
        for side in [-1., 1.] {
            let at = x + side * 0.5 * (7. + pier);
            brickwork(s, BRICK, [at, front - 0.3, pier, 0.6], 0., EAVES);
        }
        brickwork(s, BRICK, [x, front - 0.3, 7., 0.6], FLOOR + 5., EAVES);
        brickwork(s, BRICK, [x, back + 0.3, BAY.x, 0.6], 0., EAVES);
        let half = 0.5 * BAY.x;
        let gable = [Vec2::new(-half, 0.), Vec2::new(half, 0.), Vec2::new(0., 4.)];
        for z in [front - 0.3, back + 0.3] {
            s.with_finish(Finish::Brick, |s| {
                s.pierced(BRICK, Vec3::new(x, EAVES, z), Vec2::X, &gable, 0.6);
            });
            s.block(COPING, [x, z, 1.4, 0.9], EAVES + 3.7, EAVES + 4.3);
        }
        for side in [-1., 1.] {
            let ridge = |z: f32| Vec3::new(x, EAVES + 4., z);
            let gutter = |z: f32| Vec3::new(x + side * half, EAVES, z);
            let quad = [ridge(back), ridge(front), gutter(front), gutter(back)];
            let up = Vec3::new(side, 3., 0.);
            face(s.m.part(ASBESTOS), &quad, up);
            face(s.m.part(ASBESTOS), &quad.map(|p| p - Vec3::Y * 0.2), -up);
            for k in 0..4 {
                let (u, y) = ((k as f32 + 0.5) / 4., EAVES + 4. - (k as f32 + 0.5));
                let size = Vec3::new(half / 4., 0.9, BAY.y);
                s.m.collide(Vec3::new(x + side * u * half, y, mid), size);
            }
        }
        if i > 0 {
            for k in 0..s.steps(6, 6, 3) {
                let z = back + BAY.y * (k as f32 + 0.5) / s.steps(6, 6, 3) as f32;
                let at = [x - half, z, 0.35, 0.35];
                s.with_finish(Finish::PaintedSteel, |s| s.block(POST, at, FLOOR, EAVES));
            }
        }
    }
    let room = [
        Vec3::new(left + 1., FLOOR, back + 1.),
        Vec3::new(right - 1., EAVES + 3.4, front - 1.),
    ];
    for x in [left + 0.25 * (right - left), left + 0.75 * (right - left)] {
        s.m.light(Vec3::new(x, EAVES - 0.4, mid), 26., room);
    }
    for i in 0..BAYS {
        s.m.ways_in.push(WayIn {
            at: Vec2::new(left + (i as f32 + 0.5) * BAY.x, front),
            inward: Vec2::NEG_Y,
            y: [FLOOR, FLOOR + 5.],
        });
    }
}

/// A shut steel shed.
fn shed(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    s.with_finish(Finish::PaintedSteel, |s| {
        s.block(STEEL, [x, z, l, w], 0., HALL_TOP - 1.6);
        s.gable(STEEL, [x, z, l, w], HALL_TOP - 1.6, 1.6);
        s.block(POST, [x, z + 0.5 * w, 6., 0.3], FLOOR, FLOOR + 5.);
    });
}

/// The hall of 2009: a wall that swings round in a long curve, under a flat roof.
fn story_hall(s: &mut Site) {
    let ring: Vec<Vec2> = [
        [48., 1.],
        [48., 30.],
        [64., 31.],
        [71., 79.],
        [54., 80.],
        [38., 77.],
        [21., 70.],
        [8., 60.],
        [-1., 52.],
        [-8., 41.6],
        [-14., 29.],
        [-18., 14.],
        [-18., 1.],
    ]
    .map(Vec2::from)
    .into();
    s.polygon(BOARDS, &ring, 0., FLOOR + 0.05);
    let door = [0.32, 0.68];
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let c = if i > 2 && i < 11 { WHITE } else { STEEL };
        s.with_finish(Finish::PaintedSteel, |s| {
            if i == 2 {
                // The way in, a gap in the east wall under a band of glass.
                s.strip(c, [a, a.lerp(b, door[0])], [FLOOR, HALL_TOP], 0.5);
                s.strip(c, [a.lerp(b, door[1]), b], [FLOOR, HALL_TOP], 0.5);
                s.strip(
                    GLASS,
                    [a.lerp(b, door[0]), a.lerp(b, door[1])],
                    [6., HALL_TOP],
                    0.4,
                );
            } else {
                s.strip(c, [a, b], [FLOOR, HALL_TOP], 0.5);
            }
        });
    }
    s.with_finish(Finish::PaintedSteel, |s| {
        s.polygon(WHITE, &ring, HALL_TOP, HALL_TOP + 0.7)
    });
    let room = [Vec3::new(-17., FLOOR, 2.), Vec3::new(70., HALL_TOP, 79.)];
    for p in [[6., 30.], [40., 54.]] {
        s.m.light(point(p.into(), HALL_TOP - 1.), 30., room);
    }
    let (a, b) = (ring[2], ring[3]);
    s.m.ways_in.push(WayIn {
        at: a.lerp(b, 0.5),
        inward: Vec2::new(a.y - b.y, b.x - a.x).normalize(),
        y: [FLOOR, 6.],
    });
}

/// A tank of the collection.
#[derive(Clone, Copy)]
enum Exhibit {
    /// One that also drives in the game.
    Kit(Tank, Colour),
    Willie,
    MarkOne,
    Tiger,
}

/// Which tanks stand where, by the date of the hall.
fn collection(s: &mut Site) {
    use Exhibit::*;
    let vickers = Kit(Tank::VickersMedium, [92, 98, 66]);
    let centurion = Kit(Tank::Centurion, SAND);
    let chieftain = Kit(Tank::Chieftain, [72, 80, 54]);
    let t54 = Kit(Tank::T54, [84, 92, 62]);
    let leopard = Kit(Tank::Leopard1, [86, 90, 70]);
    let challenger = Kit(Tank::Challenger1, SAND);
    let in_shops: &[(Exhibit, f32, f32)] = match s.phase {
        Some("sheds") => &[
            (Willie, -9., -16.),
            (MarkOne, -9., -34.),
            (vickers, 21., -16.),
        ],
        Some("tiger") => &[
            (Willie, -25., -16.),
            (MarkOne, -9., -16.),
            (vickers, 21., -16.),
            (Tiger, 6., -40.),
            (centurion, 37., -16.),
        ],
        Some("halls") => &[
            (Willie, -25., -16.),
            (MarkOne, -9., -16.),
            (vickers, 21., -16.),
            (Tiger, 6., -40.),
            (centurion, 37., -16.),
            (chieftain, 27., -40.),
            (t54, -15., -40.),
        ],
        _ => &[(MarkOne, -9., -16.), (t54, 21., -16.), (leopard, 6., -40.)],
    };
    for &(what, x, z) in in_shops {
        s.placed(Vec2::new(x, z), 0.5 * PI, |s| exhibit(s, what));
    }
    if s.phase == Some("now") {
        // In the order they were built, along the curve.
        let line = [
            (Willie, 56., 70., -0.05),
            (vickers, 40., 65., 0.25),
            (Tiger, 24., 57., 0.55),
            (centurion, 10., 44., 0.85),
            (chieftain, 0., 28., 1.2),
            (challenger, 16., 14., 2.6),
        ];
        for (what, x, z, yaw) in line {
            s.placed(Vec2::new(x, z), yaw, |s| exhibit(s, what));
        }
    }
}

fn exhibit(s: &mut Site, what: Exhibit) {
    match what {
        Exhibit::Kit(class, skin) if s.full() => {
            let mut tank = tanks::parked(class, skin);
            tank.raise(FLOOR);
            s.m.extend(tank);
        }
        Exhibit::Kit(class, skin) => {
            let f = class.frame();
            let [l, w, h] = [f.hull, f.width, f.height].map(|v| v as f32);
            s.block(skin, [0., 0., l, w], FLOOR, FLOOR + 0.6 * h);
            s.block(
                skin,
                [0., 0., 0.45 * l, 0.6 * w],
                FLOOR + 0.6 * h,
                FLOOR + 0.9 * h,
            );
        }
        Exhibit::Willie => {
            tracks(
                s,
                &[
                    [-2.9, 0.5],
                    [-2.4, 0.],
                    [2.2, 0.],
                    [2.9, 0.9],
                    [2.4, 1.4],
                    [-2.6, 1.3],
                ],
                1.1,
            );
            s.block(KHAKI, [0., 0., 4.9, 2.6], FLOOR + 0.7, FLOOR + 2.4);
            s.block(KHAKI, [2.2, 0., 0.5, 1.5], FLOOR + 2.4, FLOOR + 2.65);
        }
        Exhibit::MarkOne => {
            let side = [
                [-4., 1.],
                [-3.1, 0.],
                [1.6, 0.],
                [4., 1.5],
                [3.9, 2.2],
                [2.5, 2.45],
                [-3.4, 1.7],
            ];
            tracks(s, &side, 1.55);
            s.block(KHAKI, [-0.2, 0., 6.4, 2.6], FLOOR + 0.5, FLOOR + 1.9);
            s.block(KHAKI, [2.1, 0., 1.4, 1.5], FLOOR + 1.9, FLOOR + 2.6);
            for z in [-1., 1.] {
                s.block(KHAKI, [0.5, z * 2.05, 2., 0.9], FLOOR + 0.8, FLOOR + 1.8);
                let gun = Vec3::new(1.3, FLOOR + 1.3, z * 2.2);
                s.rod(TRACK, gun, gun + Vec3::X * 1.7, 0.07);
            }
        }
        Exhibit::Tiger => {
            let side = [
                [-3., 0.7],
                [-2.5, 0.],
                [2.3, 0.],
                [3.1, 0.8],
                [2.9, 1.15],
                [-2.8, 1.15],
            ];
            tracks(s, &side, 1.42);
            s.block(SAND, [-0.1, 0., 5.9, 2.2], FLOOR + 0.5, FLOOR + 1.2);
            s.block(SAND, [-0.3, 0., 5.2, 3.5], FLOOR + 1.2, FLOOR + 1.8);
            s.post(
                SAND,
                Vec2::new(-0.2, 0.),
                &[(1.25, FLOOR + 1.8), (1.2, FLOOR + 2.65)],
                14,
            );
            s.post(
                SAND,
                Vec2::new(-0.8, -0.6),
                &[(0.4, FLOOR + 2.65), (0.38, FLOOR + 2.95)],
                10,
            );
            s.block(SAND, [1.2, 0., 0.4, 2.], FLOOR + 1.95, FLOOR + 2.55);
            let gun = Vec3::new(1.4, FLOOR + 2.25, 0.);
            s.rod(SAND, gun, gun + Vec3::X * 3.9, 0.1);
            s.rod(GREEN, gun + Vec3::X * 3.9, gun + Vec3::X * 4.4, 0.17);
        }
    }
}

/// A track on either side, its outline seen from the side.
fn tracks(s: &mut Site, outline: &[[f32; 2]], out: f32) {
    let ring: Vec<Vec2> = outline.iter().map(|&p| p.into()).collect();
    for z in [-out, out] {
        s.pierced(TRACK, Vec3::new(0., FLOOR, z), Vec2::X, &ring, 0.5);
    }
}
