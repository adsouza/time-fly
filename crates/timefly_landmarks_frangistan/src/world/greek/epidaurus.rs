//! The sanctuary of Asklepios at Epidaurus: its theatre, and the round building over a maze of
//! foundation walls.
use super::*;

pub(super) const THEATRE: Theatre = Theatre {
    centre_x: 22.,
    front: 12.4,
    tiers: &[
        Tier {
            rows: 34,
            row: [0.82, 0.37],
            wedges: 12,
            sweep: 200.,
        },
        Tier {
            rows: 21,
            row: [0.76, 0.4],
            wedges: 22,
            sweep: 184.,
        },
    ],
    walk: [1.9, 1.],
    bank: 17.,
    earth: SCRUB,
};

pub(super) fn theatre(s: &mut Site) {
    let look = match s.phase {
        Some("lower" | "theatre" | "restored") => Seats::Whole,
        Some("buried") => Seats::Buried,
        _ => Seats::Worn,
    };
    let shown = if s.phase == Some("lower") {
        Theatre {
            tiers: &THEATRE.tiers[..1],
            ..THEATRE
        }
    } else {
        THEATRE
    };
    shown.seats(s, look);
    if look == Seats::Buried {
        return;
    }
    THEATRE.orchestra(s, 10.15, EARTH, MARBLE);
    // The altar stone in the middle.
    s.turn(MARBLE, [THEATRE.centre_x, 0.], &[(0.35, 0.), (0.35, 0.68)]);
    if matches!(s.phase, Some("lower" | "theatre")) {
        stage(s);
    } else {
        s.with_finish(Finish::Stone, |s| {
            let x = THEATRE.centre_x + 14.;
            for (x, w) in [(x, 24.), (x + 3.2, 20.), (x + 9.4, 20.)] {
                s.broken(RUBBLE, [x, 0., 0.8, w], 0., 0.85);
            }
        });
    }
    // Twin doorways across the ways in. The western one was put up again in 1907.
    let sides: &[f32] = if s.phase == Some("dug") {
        &[]
    } else {
        &[-1., 1.]
    };
    for z in sides {
        let x = THEATRE.centre_x + 11.;
        for dz in [-2.5, 0., 2.5] {
            s.block(PATCH, [x, z * 16. + dz, 0.9, 0.6], 0., 5.);
        }
        s.block(PATCH, [x, z * 16., 1.1, 6.4], 5., 5.8);
    }
}

/// The stage: a front of small columns under a wooden floor, before a hall of two storeys.
fn stage(s: &mut Site) {
    let x = THEATRE.centre_x + 14.;
    s.with_finish(Finish::Stone, |s| {
        s.block(ASHLAR, [x + 1.6, 0., 2.2, 22.], 0., 3.4);
        s.block(ASHLAR, [x + 6.4, 0., 6.6, 19.5], 0., 7.2);
    });
    for i in 0..14 {
        let p = Vec2::new(x + 0.35, 1.66 * (i as f32 - 6.5));
        s.order_column(MARBLE, Order::Ionic, p, 0., [0.19, 3.2], 1.);
    }
    s.block(TIMBER, [x + 1.4, 0., 3., 23.4], 3.4, 3.7);
    if s.near() {
        for z in [-6.4, -3.2, 0., 3.2, 6.4] {
            s.block(DARK, [x + 3.05, z, 0.2, 2.], 3.7, 6.3);
        }
    }
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(CLAY_TILE, [x + 6.4, 0., 7.6, 20.5], 7.2, 9., [0.4, 16.]);
    });
}

const THOLOS: Tholos = Tholos {
    floor: 10.1,
    steps: (3, 0.33),
    columns: 26,
    column: [0.49, 6.9],
    order: Order::Doric,
    wall: [6.85, 0.7],
    entablature: 1.75,
    rise: 3.9,
    tile: MARBLE_TILE,
    finial: MARBLE,
};

pub(super) fn tholos(s: &mut Site) {
    if s.phase == Some("tholos") {
        return THOLOS.whole(s);
    }
    // Six rings of foundation walls. Small gaps in the inner three made a maze.
    s.turn(EARTH, [0., 0.], &[(10.9, 0.), (10.9, 0.62)]);
    s.with_finish(Finish::Stone, |s| {
        for (i, r) in [10.6, 7., 5., 3.9, 2.8, 1.7].into_iter().enumerate() {
            let wide = if i < 3 { 1.1 } else { 0.45 };
            let top = 1.5 - 0.12 * i as f32;
            s.ring(RUBBLE, Vec2::ZERO, [r - wide, r], 0., top);
        }
    });
}
