//! Mulberry B at Arromanches: a harbour that was towed across the Channel in June 1944. Hollow boxes of
//! concrete were sunk in a row to break the waves (`+z` is the open sea), pier heads stood on legs, and
//! roads floated in to the beach. Six of the boxes still stand in a row off the town.
use super::*;

const OAK: Colour = [96, 70, 48];

const CONCRETE: Colour = [168, 164, 152];
const WET: Colour = [98, 98, 84];
const STEEL: Colour = [108, 116, 114];
const ROAD: Colour = [128, 128, 120];
const HULL: Colour = [112, 122, 126];
/// How long a box is, how wide, and how high it stands on its bed 9 m down.
const LONG: f32 = 60.;
const WIDE: f32 = 17.;
const HIGH: f32 = 9.;
const BED: f32 = -9.;

/// The boxes the map still shows, along and across the row, and how each leans.
const LEFT: [[f32; 3]; 6] = [
    [155., -3., -0.03],
    [91., 3., 0.02],
    [21., 2., -0.02],
    [-45., -1., 0.],
    [-108., -20., -0.05],
    [-152., 32., 0.2],
];

pub(super) fn harbour(s: &mut Site) {
    if s.phase == Some("harbour") {
        for i in 0..7 {
            caisson(s, [-192. + 64. * i as f32, 0.], 0., false, i);
        }
        for i in 0..3 {
            pier_head(s, -72. + 68. * i as f32);
        }
        road(s);
        ship(s, Vec2::new(-34., -58.));
        ship(s, Vec2::new(66., -58.));
        return;
    }
    for (i, [x, z, turn]) in LEFT.into_iter().enumerate() {
        caisson(s, [x, z], turn, true, i);
    }
}

/// One box: walls round cells that are open to the sky, a ledge half way up, and a gun on its roof.
fn caisson(s: &mut Site, at: [f32; 2], turn: f32, old: bool, i: usize) {
    s.placed(Vec2::from(at), turn, |s| {
        let top = if old {
            HIGH - 2. - 0.7 * (i % 3) as f32
        } else {
            HIGH
        };
        s.block(WET, [0., 0., LONG, WIDE], BED, 1.8);
        let gone = if old { i % 4 } else { 9 };
        let cells = 6;
        let step = LONG / cells as f32;
        for side in [-1., 1.] {
            for k in 0..cells {
                let x = -0.5 * LONG + step * (k as f32 + 0.5);
                let low = if old && (k + i) % 5 == gone {
                    3. + (k % 2) as f32
                } else {
                    top
                };
                s.block(
                    CONCRETE,
                    [x, side * (0.5 * WIDE - 1.6), step, 1.2],
                    1.7,
                    low,
                );
                if s.near() {
                    s.block(CONCRETE, [x, side * (0.5 * WIDE - 0.5), step, 1.], 1.7, 2.4);
                    for u in [-0.5, 0.] {
                        s.block(
                            CONCRETE,
                            [x + u * step, side * (0.5 * WIDE - 0.8), 0.5, 0.7],
                            2.3,
                            low - 0.6,
                        );
                    }
                }
            }
        }
        for k in 0..=cells {
            let x = -0.5 * LONG + step * k as f32;
            let shift = if k == 0 {
                0.5
            } else if k == cells {
                -0.5
            } else {
                0.
            };
            let low = if old && k % 3 == 1 { top - 2.2 } else { top };
            s.block(CONCRETE, [x + shift, 0., 1., WIDE - 3.2], 1.7, low);
        }
        if !old {
            s.block(CONCRETE, [0., 0., 9., WIDE - 3.], HIGH - 0.6, HIGH + 0.1);
            s.block(STEEL, [0., 0., 3., 3.], HIGH, HIGH + 1.2);
            s.beam(
                STEEL,
                Vec3::new(0., HIGH + 1.2, 0.),
                Vec3::new(1.6, HIGH + 4.4, 2.4),
                0.16,
            );
            // A balloon on a wire keeps aeroplanes off.
            if i.is_multiple_of(2) {
                let y = 58.;
                s.rod(STEEL, Vec3::new(4., HIGH, 0.), Vec3::new(8., y, 0.), 0.05);
                s.shell(
                    [176, 180, 178],
                    s.steps(10, 7, 5),
                    s.steps(10, 8, 6),
                    |u, v| {
                        let r = 3.4 * (PI * u).sin().max(0.).powf(0.7);
                        let a = TAU * v;
                        Vec3::new(8. + 19. * (u - 0.5), y + 3.4 + r * a.sin(), r * a.cos())
                    },
                );
            }
        } else if s.near() {
            for k in 0..3 {
                let x = -20. + 17. * k as f32;
                s.block(CONCRETE, [x, 2. - 2. * k as f32, 4.6, 3.6], 1.6, 2.9);
            }
        }
    });
}

/// A deck between four legs that stand on the sea bed; it goes up and down with the tide.
fn pier_head(s: &mut Site, x: f32) {
    let z = -86.;
    s.block(STEEL, [x, z, 61., 18.], -1.6, 2.4);
    s.block(ROAD, [x, z, 60., 17.], 2.3, 2.7);
    for a in [-26., 26.] {
        for b in [-7., 7.] {
            s.block(STEEL, [x + a, z + b, 1.3, 1.3], BED, 19.);
        }
    }
    s.block(STEEL, [x - 14., z, 11., 7.], 2.6, 6.6);
    for a in [2., 10.] {
        lorry(s, Vec2::new(x + a, z + 3.), 2.7);
    }
}

/// The road to the beach, on floats.
fn road(s: &mut Site) {
    let n = 11;
    for i in 0..n {
        let z = -108. - 24. * i as f32;
        s.block(ROAD, [-4., z, 3.6, 24.], 1.6, 2.1);
        for side in [-1., 1.] {
            let side = side * 1.9 - 4.;
            for (a, b) in [(0., 0.5), (0.5, 1.)] {
                let at = |t: f32, y: f32| Vec3::new(side, y, z - 12. + 24. * t);
                s.rod(
                    STEEL,
                    at(a, if a == 0. { 2. } else { 4.4 }),
                    at(b, if b == 1. { 2. } else { 4.4 }),
                    0.14,
                );
            }
            s.rod(STEEL, Vec3::new(side, 2., z), Vec3::new(side, 4.4, z), 0.1);
        }
        s.block(CONCRETE, [-4., z + 12., 12.6, 4.6], -1.4, 1.5);
        if i % 3 == 1 {
            lorry(s, Vec2::new(-4., z), 2.1);
        }
    }
}

fn lorry(s: &mut Site, p: Vec2, y: f32) {
    let green = [92, 98, 66];
    s.block(green, [p.x, p.y - 0.8, 2.1, 3.8], y + 0.5, y + 2.7);
    s.block(green, [p.x, p.y + 2., 2., 1.6], y + 0.5, y + 2.1);
    s.block(DARK, [p.x, p.y, 1.9, 5.2], y, y + 0.6);
}

/// A coaster alongside.
fn ship(s: &mut Site, p: Vec2) {
    let hull = [(-31., 3.6), (-27., 5.), (20., 5.), (31., 0.)];
    let mut line: Vec<Vec2> = hull.iter().map(|(x, z)| p + Vec2::new(*x, *z)).collect();
    line.extend(
        hull.iter()
            .rev()
            .skip(1)
            .map(|(x, z)| p + Vec2::new(*x, -z)),
    );
    s.polygon(HULL, &line, -2., 4.2);
    s.block([150, 154, 150], [p.x - 20., p.y, 11., 7.4], 4.1, 8.8);
    s.block(DARK, [p.x - 22., p.y, 2.4, 2.4], 8.7, 12.6);
    for x in [-6., 13.] {
        s.beam(
            OAK,
            Vec3::new(p.x + x, 4., p.y),
            Vec3::new(p.x + x, 17., p.y),
            0.22,
        );
        s.rod(
            OAK,
            Vec3::new(p.x + x, 6., p.y),
            Vec3::new(p.x + x - 7., 13., p.y - 4.),
            0.14,
        );
        s.block(DARK, [p.x + x - 5., p.y, 7., 5.], 4.1, 4.6);
    }
}
