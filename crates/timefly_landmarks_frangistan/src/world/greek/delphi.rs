//! Delphi: Apollo's temple on its terrace, the theatre above it, and the round building in the
//! sanctuary of Athena down the road.
use super::*;

/// The temple of 330 BC. The one before it had nearly the same plan.
pub(super) const TEMPLE: Temple = Temple {
    floor: [58.18, 21.68],
    columns: [15, 6],
    radius: 0.9,
    height: 10.59,
    order: Order::Doric,
    steps: (3, 0.45),
    walls: ([-22.4, 22.4], 6.2, 1.2),
    porches: [5.2, 6.4],
    entablature: 3.2,
    rise: 3.3,
    tile: MARBLE_TILE,
};

pub(super) fn temple(s: &mut Site) {
    match s.phase {
        Some("temple") => {
            let dress = Dress {
                gilt: true,
                ..PLAIN
            };
            TEMPLE.whole(s, &dress);
        }
        Some("fallen") => TEMPLE.ruin(
            s,
            &Ruin {
                whole: &[],
                broken: &[(1, 0.7), (4, 0.5), (12, 0.35)],
                stumps: 0.12,
                beams: false,
                walls: 1.8,
                fallen: &[8, 11, 14, 27, 30],
            },
        ),
        // Six columns stand again at the front, one of them whole.
        _ => TEMPLE.ruin(
            s,
            &Ruin {
                whole: &[0],
                broken: &[(1, 0.78), (2, 0.62), (3, 0.55), (37, 0.7), (36, 0.3)],
                stumps: 0.,
                beams: false,
                walls: 0.7,
                fallen: &[9, 13],
            },
        ),
    }
    // The ramp up to the front door.
    let floor = TEMPLE.floor_m();
    s.loft(
        RUBBLE,
        Vec3::new(31.8, 0., 0.),
        Vec3::new(30.8, floor - 0.1, 0.),
        Vec2::new(4.2, 4.6),
    );
}

const THEATRE: Theatre = Theatre {
    centre_x: 6.,
    front: 7.2,
    tiers: &[
        Tier {
            rows: 27,
            row: [0.56, 0.33],
            wedges: 7,
            sweep: 196.,
        },
        Tier {
            rows: 8,
            row: [0.56, 0.36],
            wedges: 6,
            sweep: 128.,
        },
    ],
    walk: [0.9, 0.8],
    bank: 10.,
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
    THEATRE.orchestra(s, 7.2, RUBBLE, WORN);
    let x = THEATRE.centre_x + 10.;
    s.with_finish(Finish::Stone, |s| {
        if look == Seats::Whole {
            // A low stage before a hall no taller than the view allowed.
            s.block(ASHLAR, [x, 0., 3., 18.], 0., 2.6);
            s.block(ASHLAR, [x + 4.2, 0., 5.4, 20.], 0., 5.4);
            for z in [-6., 0., 6.] {
                s.block(BRONZE, [x + 1.45, z, 0.3, 1.8], 2.6, 4.7);
            }
        } else {
            s.broken(RUBBLE, [x, 0., 1., 18.], 0., 0.9);
            s.broken(RUBBLE, [x + 5.5, 0., 1., 20.], 0., 0.9);
        }
    });
    if look == Seats::Whole {
        s.with_finish(Finish::RoofTile, |s| {
            s.taper(CLAY_TILE, [x + 4.2, 0., 6.2, 20.8], 5.4, 7., [0.4, 17.]);
        });
    }
}

const THOLOS: Tholos = Tholos {
    floor: 6.75,
    steps: (3, 0.31),
    columns: 20,
    column: [0.435, 5.93],
    order: Order::Doric,
    wall: [4.2, 0.6],
    entablature: 1.45,
    rise: 2.6,
    tile: MARBLE_TILE,
    finial: MARBLE,
};

pub(super) fn tholos(s: &mut Site) {
    match s.phase {
        Some("tholos") => THOLOS.whole(s),
        Some("ruin") => THOLOS.ruin(s, [0, 0], 0.14, 0.7),
        // Three columns raised with their beam, and a course or two of the wall.
        _ => THOLOS.ruin(s, [8, 3], 0.12, 1.1),
    }
}
