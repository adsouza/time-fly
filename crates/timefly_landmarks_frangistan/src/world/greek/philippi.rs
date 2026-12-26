//! Philippi: the theatre under its acropolis, and the great church (Basilica B) whose dome fell.
use super::super::super::parts::{lathe, slab};
use super::*;

const THEATRE: Theatre = Theatre {
    centre_x: 16.,
    front: 14.,
    tiers: &[
        Tier {
            rows: 10,
            row: [0.82, 0.42],
            wedges: 8,
            sweep: 196.,
        },
        Tier {
            rows: 12,
            row: [0.82, 0.44],
            wedges: 8,
            sweep: 186.,
        },
    ],
    walk: [2.2, 1.2],
    bank: 13.,
    earth: SCRUB,
};

pub(super) fn theatre(s: &mut Site) {
    let greek = Theatre {
        tiers: &THEATRE.tiers[..1],
        ..THEATRE
    };
    let look = match s.phase {
        Some("greek" | "roman") => Seats::Whole,
        Some("buried") => Seats::Buried,
        _ => Seats::Worn,
    };
    if s.phase == Some("greek") {
        greek.seats(s, look);
    } else {
        THEATRE.seats(s, look);
    }
    if look == Seats::Buried {
        return;
    }
    let c = [THEATRE.centre_x, 0.];
    s.turn(EARTH, c, &[(13.4, 0.), (13.4, 0.6)]);
    let x = THEATRE.centre_x + 15.;
    match s.phase {
        Some("greek") => {
            s.with_finish(Finish::Stone, |s| {
                s.block(ASHLAR, [x + 3., 0., 6., 24.], 0., 5.);
            });
            s.with_finish(Finish::RoofTile, |s| {
                s.taper(CLAY_TILE, [x + 3., 0., 7., 25.], 5., 6.8, [0.4, 20.]);
            });
        }
        Some("roman") => {
            // A front of three storeys, with columns before each, and a wall round the arena.
            s.with_finish(Finish::Stone, |s| {
                s.block(ASHLAR, [x + 5., 0., 8., 46.], 0., 14.6);
                let n = s.steps(24, 12, 6);
                for k in 0..n {
                    let a = PI * (0.42 + 1.16 * (k as f32 + 0.5) / n as f32);
                    let q = Vec2::from(c) + Vec2::from_angle(a) * 13.2;
                    s.m.part(MARBLE).cuboid(
                        point(q, 0.95),
                        Vec3::new(0.4, 1.9, 1.16 * PI * 13.6 / n as f32),
                        Quat::from_rotation_y(-a),
                    );
                    s.m.collide(point(q, 0.95), Vec3::new(1.5, 1.9, 1.5));
                }
            });
            for storey in 0..3 {
                let lo = 1.2 + 4.5 * storey as f32;
                for i in 0..10 {
                    let p = Vec2::new(x + 0.2, 4.4 * (i as f32 - 4.5));
                    s.order_column(MARBLE, Order::Corinthian, p, lo, [0.26, 3.7], 1.);
                }
                s.block(MARBLE, [x + 0.4, 0., 1.6, 41.5], lo + 3.7, lo + 4.3);
                for z in [-8.8, 0., 8.8] {
                    s.block(DARK, [x + 0.95, z, 0.2, 2.2], lo, lo + 3.);
                }
            }
            s.with_finish(Finish::Stone, |s| {
                s.block(ASHLAR, [x + 0.2, 0., 2., 44.], 0., 1.2);
            });
            s.with_finish(Finish::RoofTile, |s| {
                s.taper(CLAY_TILE, [x + 5., 0., 9., 47.], 14.6, 17., [0.4, 40.]);
            });
        }
        _ => {
            s.with_finish(Finish::Stone, |s| {
                for (x, w) in [(x + 1., 44.), (x + 5., 40.), (x + 8.6, 40.)] {
                    s.broken(RUBBLE, [x, 0., 1.1, w], 0., 1.5);
                }
                for z in [-15., -7.5, 0., 7.5, 15.] {
                    s.broken(RUBBLE, [x + 5., z, 7., 0.9], 0., 1.3);
                }
            });
        }
    }
}

/// Brick bands show between the ashlar of the church.
const CHURCH_WALL: Colour = [198, 170, 140];
/// Half its width, and where the porch hall, the nave, the domed sanctuary and the apse start.
const HALF_W: f32 = 15.6;
const WEST: f32 = -27.;
const NAVE: f32 = -18.;
const DOME: f32 = 7.;
const EAST: f32 = 21.;

pub(super) fn basilica(s: &mut Site) {
    match s.phase {
        Some("church") => church(s),
        _ => fallen(s),
    }
}

fn tiled(s: &mut Site, at: [f32; 4], lo: f32, hi: f32, cap: [f32; 2]) {
    s.with_finish(Finish::RoofTile, |s| s.taper(CLAY_TILE, at, lo, hi, cap));
}

fn church(s: &mut Site) {
    let wide = 2. * HALF_W;
    s.with_finish(Finish::Brick, |s| {
        let c = CHURCH_WALL;
        s.block(c, [0.5 * (WEST + NAVE), 0., NAVE - WEST, wide], 0., 10.);
        // The nave stands tall between its aisles.
        s.block(c, [0.5 * (NAVE + DOME), 0., DOME - NAVE, 15.], 0., 19.);
        for z in [-1., 1.] {
            let z = z * 0.5 * (7.5 + HALF_W);
            s.block(
                c,
                [0.5 * (NAVE + DOME), z, DOME - NAVE, HALF_W - 7.5],
                0.,
                11.,
            );
        }
        // The arms either side of the dome.
        s.block(c, [0.5 * (DOME + EAST), 0., EAST - DOME, wide], 0., 17.);
        s.block(c, [0.5 * (DOME + EAST), 0., 14., 14.], 17., 21.);
        s.turn(c, [EAST, 0.], &[(5.6, 0.), (5.6, 13.)]);
        s.turn(c, [0.5 * (DOME + EAST), 0.], &[(6.6, 21.), (6.6, 24.5)]);
    });
    tiled(
        s,
        [0.5 * (WEST + NAVE), 0., NAVE - WEST + 0.8, wide + 0.8],
        10.,
        12.4,
        [0.4, wide - 6.],
    );
    tiled(
        s,
        [0.5 * (NAVE + DOME), 0., DOME - NAVE, 16.],
        19.,
        23.,
        [DOME - NAVE, 0.4],
    );
    for side in [-1., 1.] {
        // A lean-to roof over each aisle.
        let (out, inner) = (side * (HALF_W + 0.4), side * 7.4);
        let slope = [
            Vec2::new(out, 11.),
            Vec2::new(inner, 11.),
            Vec2::new(inner, 14.4),
        ];
        s.with_finish(Finish::RoofTile, |s| {
            slab(s.m.part(CLAY_TILE), NAVE, DOME, &slope);
        });
        s.m.collide(
            Vec3::new(0.5 * (NAVE + DOME), 12., side * 11.),
            Vec3::new(DOME - NAVE, 2., 6.),
        );
        tiled(
            s,
            [0.5 * (DOME + EAST), side * 11.3, EAST - DOME + 0.8, 9.2],
            17.,
            20.,
            [0.4, 9.2],
        );
    }
    s.with_finish(Finish::RoofTile, |s| {
        s.dome_on(CLAY_TILE, [0.5 * (DOME + EAST), 0.], 24.5, 6.9, 5.2);
        s.dome_on(CLAY_TILE, [EAST, 0.], 13., 5.9, 3.6);
    });
    if s.near() {
        let mid = 0.5 * (DOME + EAST);
        for i in 0..12 {
            let a = radial(2 * i + 1, 24);
            let p = Vec2::new(mid, 0.) + a * 6.55;
            s.m.part(DARK).cuboid(
                point(p, 22.9),
                Vec3::new(0.3, 2., 1.2),
                Quat::from_rotation_y(-a.to_angle()),
            );
        }
        for i in 0..5 {
            let x = NAVE + 3. + 4.8 * i as f32;
            for side in [-1., 1.] {
                s.block(DARK, [x, side * 7.5, 1.8, 0.3], 15., 18.);
                s.block(DARK, [x, side * HALF_W, 1.6, 0.3], 6.6, 9.4);
                s.block(DARK, [x, side * HALF_W, 1.6, 0.3], 2., 4.8);
            }
        }
        for z in [-9.5, 0., 9.5] {
            s.block(BRONZE, [WEST, z, 0.3, 2.8], 0., 5.);
            s.block(DARK, [WEST, z, 0.3, 2.2], 6.4, 8.8);
        }
    }
}

/// The dome came down soon after it went up. The wall between porch and nave and some of the
/// great piers still stand.
fn fallen(s: &mut Site) {
    let chapel = s.phase == Some("chapel");
    let wide = 2. * HALF_W;
    let long = EAST - WEST;
    let mid = 0.5 * (EAST + WEST);
    s.block(EARTH, [mid, 0., long + 2., wide + 1.], 0., 0.62);
    s.with_finish(Finish::Stone, |s| {
        for side in [-1., 1.] {
            s.broken(RUBBLE, [mid, side * (HALF_W - 0.6), long, 1.3], 0., 1.9);
        }
        s.broken(RUBBLE, [WEST + 0.6, 0., 1.3, wide - 2.], 0., 2.4);
        s.broken(RUBBLE, [EAST - 0.6, 0., 1.3, wide - 2.], 0., 1.6);
        // The wall with its three tall doorways.
        for (z, w, top) in [
            (-12.6, 5.4, 9.),
            (-5.5, 4.6, 12.6),
            (5.5, 4.6, 13.2),
            (12.6, 5.4, 8.),
        ] {
            s.block(RUBBLE, [NAVE, z, 2.2, w], 0., top);
        }
        s.block(RUBBLE, [NAVE, 0., 2.2, 6.6], 8.4, 11.6);
        // Piers of the nave and the dome. Two carry a broken spring of vault.
        for (x, z, top) in [
            (-9., -7.4, 13.8),
            (-9., 7.4, 3.2),
            (DOME, -7.4, 12.2),
            (DOME, 7.4, 13.4),
            (EAST - 2., -7.4, 2.8),
            (EAST - 2., 7.4, 4.6),
        ] {
            s.block(RUBBLE, [x, z, 3.2, 2.6], 0., top);
            if top > 10. {
                let lean = -z.signum() * 1.5;
                s.loft(
                    RUBBLE,
                    Vec3::new(x, top - 1.4, z),
                    Vec3::new(x, top + 0.9, z + lean),
                    Vec2::new(2.8, 2.2),
                );
            }
        }
        for i in 0..9 {
            let p = Vec2::new(
                NAVE + 4. + 24. * spread(i),
                (spread(i + 20) - 0.5) * (wide - 6.),
            );
            let size = 0.8 + 1.1 * spread(i + 50);
            s.block(RUBBLE, [p.x, p.y, size * 1.3, size], 0., 0.62 + 0.5 * size);
        }
    });
    // Columns of the arcades, broken off and with their capitals about them.
    for i in 0..6 {
        for side in [-1., 1.] {
            let p = Vec2::new(NAVE + 3.5 + 3.8 * i as f32, side * 7.4);
            let share = 0.1 + 0.4 * spread(i + if side > 0. { 7 } else { 0 });
            s.order_column(WORN, Order::Corinthian, p, 0.6, [0.4, 7.], share);
        }
    }
    if s.near() {
        let n = s.steps(16, 8, 6);
        lathe(
            s.m.part(RUBBLE),
            Vec2::new(EAST, 0.),
            &[(5.2, 0.), (5.2, 1.4)],
            n,
            0.,
        );
        s.m.collide(Vec3::new(EAST + 1., 0.7, 0.), Vec3::new(8., 1.4, 8.));
    }
    if chapel {
        // A small church built into the old porch hall.
        let at = [0.5 * (WEST + NAVE), 0., 7.4, 13.];
        s.with_finish(Finish::Brick, |s| {
            s.block(CHURCH_WALL, at, 0., 6.);
            s.turn(CHURCH_WALL, [NAVE + 1.4, 0.], &[(2.3, 0.), (2.3, 5.)]);
        });
        tiled(s, [at[0], 0., 8.2, 13.8], 6., 8.4, [0.4, 13.8]);
        tiled(s, [NAVE + 1.4, 0., 4.8, 4.8], 5., 6.4, [0.4, 0.4]);
    }
}
