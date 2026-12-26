//! Palmyra, the caravan city: the Temple of Bel in its great court, the three-sided arch where the
//! colonnaded street bends, and the theatre.
use super::*;

/// The house of Bel, dedicated in AD 32, inside its ring of columns. `+x` is north.
const BEL: Temple = Temple {
    floor: [55., 30.],
    columns: [15, 8],
    radius: 0.86,
    height: 15.81,
    order: Order::Corinthian,
    steps: (4, 0.42),
    walls: ([-19.72, 19.72], 6.93, 1.5),
    porches: [0., 0.],
    entablature: 2.2,
    rise: 0.,
    tile: ROOF,
};
/// The court's half width, to the outside of its wall.
const COURT: f32 = 102.;

pub(super) fn bel(s: &mut Site) {
    let whole = s.phase == Some("temple");
    court(s, whole);
    match s.phase {
        Some("rubble") => {
            BEL.platform(s, HONEY_WORN);
            let lo = BEL.floor_m();
            s.with_finish(Finish::Stone, |s| {
                // Only the tall doorway stayed up.
                for z in [-1., 1.] {
                    s.block(HONEY, [-4. + 4.4 * z, -11.4, 2.2, 2.6], lo, lo + 12.4);
                }
                s.block(HONEY, [-4., -11.4, 12., 2.8], lo + 12.4, lo + 14.8);
                let n = s.steps(90, 45, 16);
                s.strewn(HONEY_WORN, [0., 0., 52., 26.], lo, n, 2.8);
                let n = s.steps(50, 20, 8);
                s.strewn(HONEY_WORN, [0., 4., 72., 50.], 0., n, 2.2);
            });
        }
        _ => cella(s, whole),
    }
    if s.phase == Some("fort") {
        // The village that grew inside the walls.
        s.houses([0., 0., 172., 168.], 0., 14., 3.4, |p| {
            p.x.abs() > 34. || p.y.abs() > 22.
        });
    }
}

/// The square court: a high wall, porches inside it, and the gate on the west.
fn court(s: &mut Site, whole: bool) {
    let h = 11.;
    let fort = s.phase == Some("fort");
    let edge = COURT - 0.8;
    s.with_finish(Finish::Stone, |s| {
        for (i, way) in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
            .into_iter()
            .enumerate()
        {
            let west = i == 3;
            let mut run = |u: f32, len: f32| {
                let p = way * edge + way.perp() * u;
                let size = way.perp().abs() * len + way.abs() * 1.6;
                let at = [p.x, p.y, size.x, size.y];
                if whole || fort {
                    s.block(HONEY, at, 0., h);
                } else {
                    s.broken(HONEY_WORN, at, 0., if i % 2 == 0 { 5. } else { 8.2 });
                }
                if s.full() && (whole || fort) {
                    // Flat pillars on the outside, and a cornice.
                    let n = (len / 9.) as usize;
                    for k in 0..n {
                        let v = u + len * ((k as f32 + 0.5) / n as f32 - 0.5);
                        let p = way * (edge + 0.9) + way.perp() * v;
                        s.block(HONEY_WORN, [p.x, p.y, 1.1, 1.1], 0., h - 0.8);
                    }
                }
            };
            if west {
                for side in [-1., 1.] {
                    run(side * 0.5 * (17.5 + edge), edge - 17.5);
                }
            } else {
                run(0., 2. * COURT - if i == 1 { 3.4 } else { 0. });
            }
        }
        gate(s, whole, fort);
    });
    porches(s, whole);
}

fn gate(s: &mut Site, whole: bool, fort: bool) {
    let z = -COURT + 4.;
    let h = if whole { 15.5 } else { 12.5 };
    // Three doorways in the wall between two towers.
    s.room(
        HONEY,
        [0., z, 35., 6.],
        1.4,
        [0., h],
        [[0., 0.], [0., 0.], [5., 9.], [5., 9.]],
    );
    if whole {
        s.climb(
            HONEY_WORN,
            Vec3::new(0., 0., -COURT - 12.),
            Vec3::new(0., 1.2, -COURT - 7.),
            21.,
            0.,
        );
        s.block(HONEY_WORN, [0., -COURT - 3., 35., 8.], 0., 1.2);
        for i in 0..8 {
            let p = Vec2::new(3. * (i as f32 - 3.5), -COURT - 5.6);
            s.order_column(HONEY, Order::Corinthian, p, 1.2, [0.62, 11.], 1.);
        }
        s.block(HONEY, [0., -COURT - 4., 23.4, 6.], 12.2, 13.8);
        for side in [-1., 1.] {
            s.block(HONEY, [side * 14.6, -COURT - 3.4, 5.8, 8.], 1.2, 15.5);
        }
    }
    if fort {
        // The Arabs' gate tower of 1132, blocks from the temple laid flat.
        s.block(HONEY_WORN, [0., -COURT - 1.6, 14., 6.], 0., 17.);
        s.block(DARK, [0., -COURT - 4.65, 3.4, 0.1], 0., 5.2);
        s.teeth(HONEY_WORN, [0., -COURT - 1.6, 14., 6.], 17., 2.6);
    }
}

/// Rows of columns round the court, two deep but for the taller single row on the west.
fn porches(s: &mut Site, whole: bool) {
    let n = s.steps(36, 18, 9);
    for (i, way) in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
        .into_iter()
        .enumerate()
    {
        let west = i == 3;
        let h = if west { 12.5 } else { 9.6 };
        let rows: &[f32] = if west || !whole { &[13.] } else { &[7.2, 13.] };
        for back in rows {
            for k in 0..n {
                let u = 2. * 87. * ((k as f32 + 0.5) / n as f32 - 0.5);
                let p = way * (COURT - back) + way.perp() * u;
                let r = 0.62;
                let share = if whole {
                    1.
                } else {
                    let v = spread(k * 7 + i * 31);
                    // Whole runs still stand on the west and the north.
                    if west && (8..18).contains(&k) || v > 0.86 {
                        1.
                    } else if v > 0.6 {
                        0.5 * v
                    } else {
                        continue;
                    }
                };
                let c = if whole { HONEY } else { HONEY_WORN };
                // A shaft with a flared capital, or a broken stump.
                let line = [(r, 0.), (0.82 * r, 0.9 * h * share), (1.25 * r, h * share)];
                let kept = if share >= 1. { 3 } else { 2 };
                s.post(c, p, &line[..kept], s.steps(8, 6, 4));
            }
        }
        if whole {
            let p = way * (COURT - 7.6);
            let size = way.abs() * 13. + way.perp().abs() * if i % 2 == 0 { 202. } else { 176. };
            s.block(HONEY, [p.x, p.y, size.x, size.y], h, h + 1.6);
            s.block(ROOF, [p.x, p.y, size.x - 1., size.y - 1.], h + 1.6, h + 1.8);
        }
    }
}

fn cella(s: &mut Site, whole: bool) {
    let c = if whole { HONEY } else { HONEY_WORN };
    BEL.platform(s, c);
    let lo = BEL.floor_m();
    let head = BEL.head_m();
    let fort = s.phase == Some("fort");
    for (i, p) in BEL.ring().into_iter().enumerate() {
        // Afterwards a run of the eastern flank was all that kept its beam.
        let share = if whole || (8..=15).contains(&i) || (i == 33 || i == 36) && fort {
            1.
        } else if fort || i % 3 == 0 {
            0.12 + 0.2 * spread(i)
        } else {
            continue;
        };
        s.order_column(c, BEL.order, p, lo, [BEL.radius, BEL.height], share);
    }
    s.with_finish(Finish::Stone, |s| {
        let wall_top = if whole { head + 0.6 } else { head - 1.4 };
        s.room(
            c,
            [0., 0., 39.45, 13.86],
            1.7,
            [lo, wall_top],
            [[0., 0.], [0., 0.], [4.2, 9.], [0., 0.]],
        );
        if s.full() {
            for x in [-1., 1.] {
                // Half columns with scrolls on the two short ends.
                for z in [-3., 3.] {
                    let p = Vec2::new(x * 19.7, z);
                    s.order_column(c, Order::Ionic, p, lo, [0.8, head - lo - 2.], 1.);
                }
            }
            for z in [-1., 1.] {
                for x in [-13., 6., 13.] {
                    s.block(DARK, [x, z * 6.95, 1.6, 0.06], lo + 9., lo + 12.4);
                }
            }
        }
        // The great door stands out between the columns, off the middle.
        for x in [-1., 1.] {
            s.block(c, [-4. + 4.4 * x, -11.4, 2.2, 2.6], lo, lo + 12.4);
        }
        s.block(c, [-4., -11.4, 12., 2.8], lo + 12.4, lo + 14.8);
        if whole {
            let e = head + BEL.entablature;
            for side in [-1., 1.] {
                s.block(c, [0., side * 13.9, 55., 2.2], head, e);
                s.block(c, [side * 26.4, 0., 2.2, 27.], head, e);
            }
            s.block(ROOF, [0., 0., 53., 26.], e - 0.9, e - 0.3);
            s.teeth(c, [0., 0., 55., 30.], e, 3.7);
        } else {
            let ring = BEL.ring();
            let (a, b) = (ring[8], ring[15]);
            segment(&mut s.m, c, a, b, head, head + 1.8, 1.5);
            if fort {
                // Roofed again as a mosque.
                s.block(ROOF, [0., 0., 36.2, 10.6], wall_top - 1.4, wall_top - 0.8);
            }
        }
    });
}

const HALF: f32 = 5.2;
/// A stretch of the street, `+x` up it to the north-west, with the arch at the lower end.
pub(super) fn street(s: &mut Site) {
    let whole = s.phase == Some("street");
    let c = if whole { HONEY } else { HONEY_WORN };
    if whole {
        s.block(EARTH, [6., 0., 116., 32.], 0., 0.62);
    }
    let n = 30;
    for side in [-1., 1.] {
        for i in 0..n {
            let x = -44. + 3.6 * i as f32;
            let p = Vec2::new(x, side * (HALF + 0.9));
            let share = if whole {
                1.
            } else {
                // Most of the northern row was up when travellers first drew it.
                let v = spread(i * 5 + if side > 0. { 60 } else { 7 });
                let up = if side > 0. { 0.35 } else { 0.72 };
                if v < up {
                    1.
                } else if v < 0.9 {
                    0.2 + 0.4 * (v - up)
                } else {
                    continue;
                }
            };
            s.order_column(c, Order::Corinthian, p, 0.4, [0.47, 9.1], share);
            if share >= 1. && s.near() {
                // The bracket that held a merchant's statue.
                let q = p - Vec2::Y * side * 0.8;
                s.block(c, [q.x, q.y, 0.9, 1.], 6., 6.5);
                if whole {
                    s.figure(BRONZE, q, 6.5, 1.9);
                }
            }
            let next = |i: usize| spread(i * 5 + if side > 0. { 60 } else { 7 });
            let up = if side > 0. { 0.35 } else { 0.72 };
            if whole || share >= 1. && i + 1 < n && next(i + 1) < up {
                let to = if i + 1 < n { p + Vec2::X * 3.6 } else { p };
                let mid = 0.5 * (p + to);
                s.block(c, [mid.x, mid.y, to.x - p.x + 1., 1.], 9.5, 10.7);
            }
        }
        if whole {
            // Shops behind the pavement, under one long roof.
            let z = side * 13.4;
            s.block(HONEY_WORN, [8., z, 104., 4.4], 0., 8.6);
            for i in 0..s.steps(20, 20, 0) {
                let x = -41. + 5.2 * i as f32;
                s.block(DARK, [x, z - side * 2.25, 2.4, 0.1], 0.6, 3.8);
            }
            s.block(CLAY_TILE, [8., side * 10.8, 104.6, 9.6], 10.7, 11.1);
        }
    }
    triple_arch(s, c);
    if s.phase == Some("fallen") {
        let n = s.steps(46, 22, 8);
        s.strewn(HONEY, [-52., 0., 14., 24.], 0., n, 1.9);
    } else if !whole {
        let n = s.steps(26, 12, 4);
        s.strewn(HONEY_WORN, [10., 0., 100., 26.], 0., n, 1.3);
    }
}

/// The arch: a wedge in plan, so that each front looks squarely down its own street.
fn triple_arch(s: &mut Site, c: Colour) {
    let fallen = s.phase == Some("fallen");
    for (x, yaw) in [(-49., 0.), (-54.5, 0.26)] {
        s.placed(Vec2::new(x, 0.), PI * 0.5 + yaw, |s| {
            if fallen {
                for (u, h) in [(-4.9, 9.4), (4.9, 7.8), (-10., 4.6), (10.4, 3.2)] {
                    s.block(c, [u, 0., 2.6, 2.2], 0., h);
                }
                return;
            }
            s.with_finish(Finish::Stone, |s| {
                s.bay(c, Vec2::ZERO, 0., [7., 13.6, 17.4], [2.8, 2.4], false);
                for side in [-1., 1.] {
                    let p = Vec2::X * side * 8.4;
                    s.bay(c, p, 0., [3.4, 6.6, 11.6], [3.6, 2.4], false);
                }
                if s.full() {
                    for side in [-1., 1.] {
                        for face in [-1., 1.] {
                            // Bands of carved vines and pearls up the piers.
                            let z = face * 1.24;
                            s.block(PATCH, [side * 4.9, z, 1.1, 0.1], 1., 9.6);
                            s.block(PATCH, [side * 4.9, z, 2.7, 0.3], 9.6, 10.2);
                            s.block(PATCH, [side * 8.4, z, 6.6, 0.3], 10.9, 11.6);
                        }
                    }
                }
                if s.phase == Some("street") {
                    s.block(c, [0., 0., 10.4, 3.], 17.4, 18.6);
                }
            });
        });
    }
}

/// Rows of seats built up on flat ground, facing north-east.
const SEATS: Theatre = Theatre {
    centre_x: 0.,
    front: 12.,
    tiers: &[Tier {
        rows: 12,
        row: [1.05, 0.44],
        wedges: 11,
        sweep: 176.,
    }],
    walk: [0., 0.],
    bank: 0.6,
    earth: EARTH,
};

pub(super) fn theatre(s: &mut Site) {
    let look = match s.phase {
        Some("theatre") => Seats::Whole,
        Some("sand") => Seats::Buried,
        _ => Seats::Worn,
    };
    SEATS.seats(s, look);
    let sand = look == Seats::Buried;
    if !sand {
        SEATS.orchestra(s, 11.75, HONEY, HONEY_WORN);
    }
    let whole = s.phase == Some("theatre");
    let c = if whole { HONEY } else { HONEY_WORN };
    let base = if sand { 0. } else { 1.6 };
    s.with_finish(Finish::Stone, |s| {
        if !sand {
            s.block(c, [18.4, 0., 10.5, 45.5], 0., 1.6);
            if s.full() {
                // Round and square niches along the stage's front.
                for i in 0..19 {
                    let z = 2.3 * (i as f32 - 9.);
                    let wide = if i % 2 == 0 { 1.3 } else { 1. };
                    s.block(DARK, [13.13, z, 0.06, wide], 0.68, 1.4);
                }
            }
        }
        // The stage's back wall: five doorways, set in and out, behind pairs of columns.
        let doors = [(-17., 1.8), (-9., 2.2), (0., 3.2), (9., 2.2), (17., 1.8)];
        let mut from = -22.7_f32;
        for (z, wide) in doors.into_iter().chain([(24.2, 3.)]) {
            let to = z - 0.5 * wide;
            if to > from {
                let at = [22.6, 0.5 * (from + to), 1.6, to - from];
                s.block(c, at, 0., base + 7.4);
            }
            if z < 20. {
                s.block(c, [22.6, z, 1.6, wide], base + 0.62 * 7.4, base + 7.4);
            }
            from = z + 0.5 * wide;
        }
        for (i, (z, wide)) in doors.into_iter().enumerate() {
            for side in [-1., 1.] {
                for out in [0.9, 2.5] {
                    let p = Vec2::new(19.9, z + side * (0.5 * wide + out));
                    if sand && spread(i * 9 + out as usize) < 0.6 {
                        continue;
                    }
                    s.order_column(c, Order::Corinthian, p, base, [0.36, 6.1], 1.);
                }
                if !sand {
                    let at = [20.4, z + side * (0.5 * wide + 1.7), 2., 2.9];
                    s.block(c, at, base + 6.1, base + 7.1);
                }
            }
            if i == 2 && !sand {
                // A gable over the king's door.
                s.block(c, [20.4, 0., 2., 9.6], base + 7.1, base + 7.7);
                s.taper(c, [20.4, 0., 2., 9.6], base + 7.7, base + 9.6, [2., 0.1]);
            }
        }
        if whole {
            // An upper storey that was planned with the first.
            s.block(c, [22.6, 0., 1.6, 45.4], base + 7.4, base + 9.);
        }
    });
}
