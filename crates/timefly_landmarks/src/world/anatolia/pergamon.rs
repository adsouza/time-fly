//! Pergamon's acropolis: the Great Altar, the temple of Trajan and the steepest of theatres.
use super::*;

/// The altar's base, along local `x` (whose `+` side has the stairs, on the west) and across it.
const BASE: [f32; 2] = [33.4, 35.6];
const STAIRS_W: f32 = 19.6;
/// The tops of the steps, the plinth, the frieze of the giants and its cornice.
const KREPIS: f32 = 1.4;
const PLINTH: f32 = 2.7;
const FRIEZE: f32 = 5.;
const DECK: f32 = 5.7;

pub(super) fn altar(s: &mut Site) {
    if s.phase != Some("altar") {
        return base(s);
    }
    let [l, w] = BASE;
    s.with_finish(Finish::Stone, |s| {
        for i in 0..4 {
            let out = 0.8 * (3 - i) as f32;
            let (lo, hi) = if i == 0 {
                (0., 0.65)
            } else {
                (0.4 + 0.25 * i as f32, 0.65 + 0.25 * i as f32)
            };
            s.block(ASHLAR, [0., 0., l + out, w + out], lo, hi);
        }
        // The body, with a bay for the stairs on the west.
        let deep = 0.5 * l - 11.;
        s.block(ASHLAR, [-0.5 * deep, 0., l - deep, w], KREPIS, DECK);
        for side in [-1., 1.] {
            let wing = 0.5 * (w - STAIRS_W);
            let z = side * 0.5 * (w - wing);
            s.block(ASHLAR, [0.5 * (l - deep), z, deep, wing], KREPIS, DECK);
        }
        let n = s.steps(24, 12, 6);
        for i in 0..n {
            let t = (i + 1) as f32 / n as f32;
            let (x0, x1) = (
                0.5 * l - deep,
                0.5 * l + 0.6 - (deep + 0.6) * i as f32 / n as f32,
            );
            let lo = KREPIS + (DECK - KREPIS) * i as f32 / n as f32;
            let hi = KREPIS + (DECK - KREPIS) * t;
            s.block(MARBLE, [0.5 * (x0 + x1), 0., x1 - x0, STAIRS_W], lo, hi);
        }
    });
    frieze(s);
    hall(s);
}

/// Gods and giants fighting, right round the base and up the stairs' cheeks.
fn frieze(s: &mut Site) {
    let [l, w] = BASE.map(|v| 0.5 * v);
    let runs = [
        (Vec2::new(-l, -w), Vec2::new(l, -w), Vec2::NEG_Y),
        (Vec2::new(-l, w), Vec2::new(l, w), Vec2::Y),
        (Vec2::new(-l, -w), Vec2::new(-l, w), Vec2::NEG_X),
        (Vec2::new(l, -w), Vec2::new(l, -0.5 * STAIRS_W), Vec2::X),
        (Vec2::new(l, 0.5 * STAIRS_W), Vec2::new(l, w), Vec2::X),
    ];
    for (r, (a, b, out)) in runs.into_iter().enumerate() {
        let mid = (a + b) * 0.5;
        let long = (b - a).abs();
        let band = |s: &mut Site, c, by: f32, lo, hi| {
            let size = long + out.abs() * by;
            s.block(c, [mid.x, mid.y, size.x, size.y], lo, hi);
        };
        band(s, PAINT_BLUE, 0.12, PLINTH, FRIEZE);
        band(s, MARBLE, 0.5, PLINTH - 0.25, PLINTH);
        band(s, MARBLE, 1.3, FRIEZE, DECK);
        if !s.near() {
            continue;
        }
        let n = ((b - a).length() / s.steps(1, 2, 4) as f32 / 1.05) as usize;
        for i in 0..n {
            let p = a.lerp(b, (i as f32 + 0.5) / n as f32) + out * 0.14;
            let seed = r * 40 + i;
            let way = Vec2::new(-out.y, out.x);
            // One strides, the next is down on snaky legs.
            let down = i % 3 == 1;
            let lean = (spread(seed) - 0.5) * 1.1;
            let tall = if down { 1.35 } else { 2.05 };
            let feet = point(p, PLINTH + 0.05);
            let chest = point(p + way * lean, PLINTH + 0.66 * tall);
            let head = point(p + way * lean * 1.3, PLINTH + 0.88 * tall);
            s.rod(MARBLE, feet - point(way, 0.) * 0.4, chest, 0.16);
            s.rod(MARBLE, feet + point(way, 0.) * 0.45, chest, 0.16);
            s.rod(
                MARBLE,
                chest,
                chest + Vec3::Y * 0.3 + point(way, 0.) * lean,
                0.24,
            );
            let arm = chest + point(way, 0.) * 0.75 * lean.signum() + Vec3::Y * 0.4;
            s.rod(MARBLE, chest, arm, 0.1);
            s.m.part(MARBLE)
                .cuboid(head, Vec3::splat(0.32), Quat::IDENTITY);
        }
    }
}

/// The colonnade on top, its two wings, and the altar in the court behind.
fn hall(s: &mut Site) {
    let [l, w] = BASE.map(|v| 0.5 * v);
    let head = DECK + 2.4;
    let line = |s: &mut Site, a: Vec2, b: Vec2| {
        let n = ((b - a).length() / 1.62).round() as usize;
        for i in 0..=n {
            let p = a.lerp(b, i as f32 / n as f32);
            s.order_column(MARBLE, Order::Ionic, p, DECK, [0.19, 2.4], 1.);
        }
        let size = (b - a).abs() + Vec2::splat(0.7);
        let mid = (a + b) * 0.5;
        s.block(MARBLE, [mid.x, mid.y, size.x, size.y], head, head + 0.55);
    };
    let (x, z) = (l - 0.4, w - 0.4);
    line(s, Vec2::new(-x, -z), Vec2::new(x, -z));
    line(s, Vec2::new(-x, z), Vec2::new(x, z));
    line(s, Vec2::new(-x, -z), Vec2::new(-x, z));
    let stair = l - 11.6;
    line(s, Vec2::new(5.2, -8.), Vec2::new(5.2, 8.));
    for side in [-1., 1.] {
        line(s, Vec2::new(stair, side * 10.4), Vec2::new(x, side * 10.4));
        line(s, Vec2::new(x, side * 10.4), Vec2::new(x, side * z));
        s.with_finish(Finish::Stone, |s| {
            s.block(ASHLAR, [10.6, side * 14.2, 10., 3.8], DECK, head);
            s.block(ASHLAR, [-2.6, side * 14.6, 24., 1.], DECK, head);
        });
        s.block(
            MARBLE,
            [10.8, side * 14.1, 12.4, 8.3],
            head + 0.5,
            head + 0.9,
        );
        s.block(MARBLE, [-3., side * 15.4, 27., 5.2], head + 0.5, head + 0.9);
    }
    s.with_finish(Finish::Stone, |s| {
        s.block(ASHLAR, [-13.4, 0., 1., 29.], DECK, head);
        // The table where the offerings burnt.
        s.block(ASHLAR, [-4.4, 0., 6., 10.], DECK, DECK + 1.1);
        s.block(EARTH, [-4.4, 0., 3., 6.4], DECK + 1.1, DECK + 1.8);
    });
    s.block(MARBLE, [-14.6, 0., 4.2, 35.8], head + 0.5, head + 0.9);
    for (px, pz) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        s.finial(MARBLE, Vec2::new(px * x, pz * z), head + 0.85, 1.7);
    }
}

/// The stepped foundation left on the hill, under two old pines.
fn base(s: &mut Site) {
    let [l, w] = BASE;
    s.with_finish(Finish::Stone, |s| {
        for (i, h) in [0.65, 1., 1.35].into_iter().enumerate() {
            let out = 1.6 * (2 - i) as f32;
            for side in [-1., 1.] {
                let z = side * 0.5 * (w - 5. + out);
                s.block(RUBBLE, [0., z, l + out, 5.], 0., h + 0.01 * side);
                let x = side * 0.5 * (l - 5. + out);
                s.block(RUBBLE, [x, 0., 5., w - 6.], 0., h + 0.02 * side);
            }
        }
        for i in -3..=3 {
            s.broken(RUBBLE, [0., 4. * i as f32, l - 8., 1.], 0., 1.2);
            s.broken(RUBBLE, [4. * i as f32, 0., 1., w - 8.], 0., 1.1);
        }
    });
    if s.phase == Some("pines") {
        for (x, z, h) in [(-3., 6., 13.), (4., -7., 14.5), (8., 3., 11.)] {
            s.beam(TIMBER, Vec3::new(x, 0.6, z), Vec3::new(x, 0.62 * h, z), 0.3);
            for (dx, dz, up, r) in [
                (0., 0., 0.55, 4.6),
                (2.1, 1.2, 0.62, 3.2),
                (-1.8, 1.6, 0.7, 3.),
            ] {
                let lo = up * h;
                s.roundel(
                    SCRUB,
                    [x + dx, z + dz],
                    &[
                        (0.5 * r, lo),
                        (r, lo + 0.14 * h),
                        (0.75 * r, lo + 0.25 * h),
                        (0., lo + 0.33 * h),
                    ],
                );
            }
        }
    }
}

/// The temple of Trajan, on a podium with stairs at its front.
pub(super) const TRAJAN: Temple = Temple {
    floor: [32.4, 18.4],
    columns: [9, 6],
    radius: 0.55,
    height: 9.8,
    order: Order::Corinthian,
    steps: (1, 2.9),
    walls: ([-12.4, 12.4], 5., 1.),
    porches: [0., 5.4],
    entablature: 2.2,
    rise: 3.6,
    tile: MARBLE_TILE,
};
/// The terrace's court: where it ends along local `x`, and half its width.
const COURT: [f32; 3] = [-24., 34., 33.];

pub(super) fn trajan(s: &mut Site) {
    let [back, front, half] = COURT;
    s.with_finish(Finish::Stone, |s| {
        s.block(
            ASHLAR,
            [0.5 * (back + front), 0., front - back, 2. * half],
            0.,
            0.64,
        );
    });
    let whole = s.phase == Some("temple");
    match s.phase {
        Some("temple") => TRAJAN.whole(s, &PLAIN),
        Some("ruin") => TRAJAN.ruin(
            s,
            &Ruin {
                whole: &[],
                broken: &[(2, 0.4), (7, 0.3), (15, 0.5), (22, 0.3)],
                stumps: 0.05,
                beams: false,
                walls: 1.6,
                fallen: &[7, 10, 20, 23],
            },
        ),
        // German builders raised the back corner, with its beams.
        _ => TRAJAN.ruin(
            s,
            &Ruin {
                whole: &[9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19],
                broken: &[(5, 0.6), (0, 0.5), (25, 0.4)],
                stumps: 0.05,
                beams: true,
                walls: 1.4,
                fallen: &[7],
            },
        ),
    }
    // Stairs up the podium.
    let n = s.steps(12, 6, 3);
    let floor = TRAJAN.floor_m();
    s.with_finish(Finish::Stone, |s| {
        for i in 0..n {
            let t = (i + 1) as f32 / n as f32;
            let out = 16.2 + 5.4 * (1. - i as f32 / n as f32);
            let hi = ((floor - 0.1) * t).max(0.61 + 0.01 * i as f32);
            s.block(ASHLAR, [0.5 * (15. + out), 0., out - 15., 15.], 0., hi);
        }
    });
    // The halls of columns on three sides. The one at the back stands higher.
    let sides = [
        (
            Vec2::new(back + 7., -half + 5.),
            Vec2::new(front - 1., -half + 5.),
            0.64,
        ),
        (
            Vec2::new(back + 7., half - 5.),
            Vec2::new(front - 1., half - 5.),
            0.64,
        ),
        (
            Vec2::new(back + 5., -half + 5.),
            Vec2::new(back + 5., half - 5.),
            3.2,
        ),
    ];
    for (k, (a, b, lo)) in sides.into_iter().enumerate() {
        let way = (b - a).normalize();
        let out = if k == 0 {
            Vec2::NEG_Y
        } else if k == 1 {
            Vec2::Y
        } else {
            Vec2::NEG_X
        };
        let long = (b - a).length();
        let mid = (a + b) * 0.5 + out * 2.2;
        let span = way.abs() * (long + 1.) + out.abs() * 5.4;
        let wall = mid + out * 2.4;
        let wall = [
            wall.x,
            wall.y,
            way.abs().x * long + out.abs().x * 0.8,
            way.abs().y * long + out.abs().y * 0.8,
        ];
        if lo > 1. {
            s.with_finish(Finish::Stone, |s| {
                s.block(ASHLAR, [mid.x, mid.y, span.x, span.y], 0.6, lo);
            });
        }
        let n = (long / 2.9).round() as usize;
        for i in 0..=n {
            // Since the repairs part of the back hall stands too.
            let share = match s.phase {
                Some("temple") => 1.,
                Some("restored") if k == 2 && (7..14).contains(&i) => 1.,
                Some("restored") if i % 3 == 0 => 0.5,
                _ if i % 4 == 1 => 0.25,
                _ => 0.,
            };
            if share > 0. {
                let p = a.lerp(b, i as f32 / n as f32);
                let c = if whole { MARBLE } else { WORN };
                s.order_column(c, Order::Corinthian, p, lo, [0.34, 5.6], share);
            }
        }
        if whole {
            s.block(MARBLE, [mid.x, mid.y, span.x, span.y], lo + 5.6, lo + 6.5);
            s.with_finish(Finish::Stone, |s| s.block(ASHLAR, wall, lo, lo + 5.6));
            let cap = way.abs() * long + out.abs() * 0.3;
            s.with_finish(Finish::RoofTile, |s| {
                let at = [mid.x, mid.y, span.x + 0.6, span.y + 0.6];
                s.taper(CLAY_TILE, at, lo + 6.5, lo + 8., cap.into());
            });
        } else {
            s.with_finish(Finish::Stone, |s| s.broken(RUBBLE, wall, lo.min(3.), 2.));
        }
    }
}

const THEATRE: Theatre = Theatre {
    centre_x: 27.,
    front: 13.,
    tiers: &[
        Tier {
            rows: 26,
            row: [0.58, 0.45],
            wedges: 7,
            sweep: 158.,
        },
        Tier {
            rows: 26,
            row: [0.58, 0.45],
            wedges: 6,
            sweep: 140.,
        },
        Tier {
            rows: 26,
            row: [0.58, 0.45],
            wedges: 6,
            sweep: 124.,
        },
    ],
    walk: [1.7, 0.35],
    bank: 9.,
    earth: SCRUB,
};

pub(super) fn theatre(s: &mut Site) {
    let look = match s.phase {
        Some("theatre") => Seats::Whole,
        Some("buried") => Seats::Buried,
        _ => Seats::Worn,
    };
    THEATRE.seats(s, look);
    if look == Seats::Buried {
        return;
    }
    let whole = look == Seats::Whole;
    // A long terrace runs under the seats, with the holes for a stage of wood, and a hall below.
    let x = THEATRE.centre_x;
    s.with_finish(Finish::Stone, |s| {
        s.block(
            if whole { ASHLAR } else { RUBBLE },
            [x + 6.4, 0., 21., 110.],
            0.,
            0.64,
        );
    });
    if whole {
        s.block(TIMBER, [x + 9., 0., 4., 20.], 0.6, 2.7);
        s.block(TIMBER, [x + 11.6, 0., 1.4, 20.], 0.6, 6.4);
        for z in [-5., 0., 5.] {
            s.block(DARK, [x + 10.86, z, 0.12, 1.6], 2.7, 4.9);
        }
        for side in [-1., 1.] {
            for i in 0..12 {
                let p = Vec2::new(x + 13.4, side * (13. + 3.5 * i as f32));
                s.order_column(MARBLE, Order::Doric, p, 0.64, [0.32, 4.2], 1.);
            }
            let at = [x + 15., side * 33.4, 4.4, 42.];
            s.block(MARBLE, at, 4.84, 5.6);
            s.with_finish(Finish::RoofTile, |s| {
                s.taper(CLAY_TILE, at, 5.6, 7., [0.3, 41.])
            });
            s.with_finish(Finish::Stone, |s| {
                s.block(ASHLAR, [x + 16.8, side * 33.4, 0.7, 42.], 0., 4.84);
            });
        }
    } else {
        s.with_finish(Finish::Stone, |s| {
            for side in [-1., 1.] {
                s.broken(RUBBLE, [x + 16., side * 32., 0.9, 44.], 0., 1.7);
            }
        });
    }
}
