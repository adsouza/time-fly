//! Bosra's Roman theatre of black basalt, and the Arab fortress built round it.
use super::*;

const BASALT: Colour = [74, 72, 72];
const BASALT_WORN: Colour = [98, 94, 90];

/// `+x` points from the seats to the stage, a little east of north.
const SEATS: Theatre = Theatre {
    centre_x: 0.,
    front: 12.2,
    tiers: &[
        Tier {
            rows: 14,
            row: [0.84, 0.46],
            wedges: 6,
            sweep: 184.,
        },
        Tier {
            rows: 18,
            row: [0.84, 0.5],
            wedges: 11,
            sweep: 184.,
        },
        Tier {
            rows: 5,
            row: [0.8, 0.5],
            wedges: 11,
            sweep: 184.,
        },
    ],
    walk: [1.8, 1.4],
    bank: 1.,
    earth: EARTH,
};

/// The fortress's towers, from the mapped outline: middle (north and east of the theatre's),
/// size, turn from north (degrees) and height.
const TOWERS: [([f32; 2], [f32; 2], f32, f32); 9] = [
    ([53., -43.], [27., 24.], 25., 24.),
    ([-7., -65.], [25., 13.], 4., 22.),
    ([-42., -36.], [12., 27.], -22., 20.),
    ([-53., -14.], [10., 21.], 14., 22.),
    ([-51., 19.], [10., 23.], -14., 22.),
    ([-33., 47.], [24., 17.], -42., 23.),
    ([-11., 61.], [13., 20.], 20., 21.),
    ([20., 60.], [27., 21.], 24., 24.),
    ([54., 8.], [12., 25.], 17., 23.),
];

/// From north and east of the middle to the model's own frame.
fn turned([n, e]: [f32; 2]) -> Vec2 {
    let (sin, cos) = 17_f32.to_radians().sin_cos();
    Vec2::new(n * cos + e * sin, e * cos - n * sin)
}

pub(super) fn theatre(s: &mut Site) {
    let fort = s.phase == Some("fort");
    let look = if s.phase == Some("theatre") {
        Seats::Whole
    } else {
        Seats::Worn
    };
    if fort {
        // Halls, a mosque and cisterns filled the bowl to its upper rows.
        s.turn(BASALT_WORN, [0., 0.], &[(44., 0.), (44., 14.)]);
        s.houses([0., 0., 62., 62.], 14., 15., 4., |p| p.length() < 34.);
    } else {
        SEATS.seats(s, look);
        SEATS.orchestra(s, 12., ASHLAR, BASALT_WORN);
        stage(s);
    }
    shell(s);
    if s.phase != Some("theatre") {
        fortress(s);
    }
}

/// The outer wall behind the seats, with its arched walks, and the columns on top.
fn shell(s: &mut Site) {
    let n = s.steps(36, 24, 12);
    let r = 50.;
    let h = 21.;
    s.with_finish(Finish::Stone, |s| {
        for i in 0..n {
            let a = |i: usize| PI * 0.5 - 0.04 + (PI + 0.08) * i as f32 / n as f32;
            let [p, q] = [a(i), a(i + 1)].map(|a| Vec2::from_angle(a) * r);
            segment(&mut s.m, BASALT, p, q, 0., h, 2.6);
            if s.full() && s.phase == Some("theatre") {
                let mid = 0.5 * (p + q);
                let way = mid.normalize();
                let line = arch(2.6, 5.4, false, 3);
                for lo in [0.7, 8.2] {
                    let at = point(mid + way * 1.3, lo);
                    s.relief(DARK, at, way, &line, 0.06);
                }
            }
        }
    });
    if s.phase == Some("fort") {
        return;
    }
    let m = s.steps(48, 24, 12);
    for i in 0..m {
        let a = PI * 0.5 + 0.03 + (PI - 0.06) * (i as f32 + 0.5) / m as f32;
        let up = s.phase == Some("theatre") || !(10..32).contains(&i);
        if up {
            let p = Vec2::from_angle(a) * 47.2;
            s.order_column(WORN, Order::Doric, p, 19.6, [0.32, 4.], 1.);
        }
    }
    let whole = s.phase == Some("theatre");
    let k = s.steps(24, 12, 6);
    for i in 0..k {
        if !whole && (5..16).contains(&(24 * i / k)) {
            continue;
        }
        let a = |i: usize| PI * 0.5 + 0.02 + (PI - 0.04) * i as f32 / k as f32;
        let [p, q] = [a(i), a(i + 1)].map(|a| Vec2::from_angle(a) * 47.6);
        segment(&mut s.m, BASALT_WORN, p, q, 23.6, 24.4, 2.4);
    }
}

fn stage(s: &mut Site) {
    let whole = s.phase == Some("theatre");
    let lo = 1.7;
    s.with_finish(Finish::Stone, |s| {
        s.block(BASALT, [19., 0., 8., 45.], 0., lo);
        // The stage house: a wall with three doorways bowing back, and towers at both ends.
        for side in [-1., 1.] {
            s.block(BASALT, [27., side * 27.5, 24., 10.], 0., 21.);
            for x in [19., 26., 33.] {
                s.block(DARK, [x, side * 22.46, 1.6, 0.06], 2., 5.);
            }
        }
        for (z, l) in [(-17.2, 10.), (-6.2, 6.4), (6.2, 6.4), (17.2, 10.)] {
            s.block(BASALT, [27.2, z, 3., l], 0., if whole { 20. } else { 17. });
        }
        for z in [-10.8, 0., 10.8] {
            let wide = if z == 0. { 6. } else { 2.8 };
            s.block(
                BASALT,
                [28.2, z, 1.6, wide],
                7.,
                if whole { 20. } else { 17. },
            );
        }
        s.block(BASALT, [37., 0., 2.4, 45.], 0., 15.);
    });
    // White columns before the dark wall, storey on storey.
    let storeys = if whole { 3 } else { 1 };
    for storey in 0..storeys {
        let y = lo + 6.4 * storey as f32;
        for i in 0..16 {
            let z = 2.8 * (i as f32 - 7.5);
            if z.abs() < 1.8 {
                continue;
            }
            // Only the two ends were found and set up again.
            if !whole && z.abs() < 5. {
                continue;
            }
            let p = Vec2::new(24.6, z);
            s.order_column(MARBLE, Order::Corinthian, p, y, [0.34, 5.4], 1.);
        }
        let spans: &[[f32; 2]] = if whole {
            &[[0., 44.]]
        } else {
            &[[-14., 16.], [14., 16.]]
        };
        for &[z, l] in spans {
            s.block(MARBLE, [24.9, z, 1.6, l], y + 5.4, y + 6.4);
        }
    }
    if whole {
        s.with_finish(Finish::Timber, |s| {
            s.taper(TIMBER, [21.5, 0., 13., 45.], 21., 21.6, [12., 45.]);
        });
    }
}

fn fortress(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        for (at, [l, w], turn, h) in TOWERS {
            let yaw = (turn - 17.).to_radians();
            s.placed(turned(at), yaw, |s| {
                s.taper(BASALT_WORN, [0., 0., l + 2., w + 2.], 0., 6., [l, w]);
                s.block(BASALT, [0., 0., l, w], 6., h);
                s.teeth(BASALT_WORN, [0., 0., l, w], h, 3.2);
                if s.full() {
                    // Arrow slits, a row to each of two floors.
                    for lo in [8., 15.] {
                        for side in [-1., 1.] {
                            for u in [-0.28, 0.28] {
                                let z = side * (0.5 * w + 0.03);
                                s.block(DARK, [u * l, z, 0.35, 0.06], lo, lo + 2.2);
                                let x = side * (0.5 * l + 0.03);
                                s.block(DARK, [x, u * w, 0.06, 0.35], lo, lo + 2.2);
                            }
                        }
                    }
                }
            });
        }
        // Walls from tower to tower.
        for (i, tower) in TOWERS.iter().enumerate() {
            let next = TOWERS[(i + 1) % TOWERS.len()];
            let (a, b) = (turned(tower.0), turned(next.0));
            segment(&mut s.m, BASALT, a, b, 0., 17., 3.);
        }
    });
}
