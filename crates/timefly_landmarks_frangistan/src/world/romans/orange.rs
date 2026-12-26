//! The Roman theatre of Orange, whose stage wall stands to its full height. `+x` runs north, from
//! the seats to the wall.
use super::*;

const HOUSE: Theatre = Theatre {
    centre_x: 13.,
    front: 15.,
    tiers: &[
        Tier {
            rows: 20,
            row: [0.86, 0.42],
            wedges: 8,
            sweep: 180.,
        },
        Tier {
            rows: 9,
            row: [0.86, 0.45],
            wedges: 12,
            sweep: 180.,
        },
        Tier {
            rows: 5,
            row: [0.86, 0.48],
            wedges: 12,
            sweep: 180.,
        },
    ],
    walk: [1.9, 1.2],
    bank: 3.,
    earth: AGED,
};
const STONE: Colour = [198, 172, 132];
const AGED: Colour = [170, 142, 106];
/// The middle of the stage wall, its height and its length.
const WALL: f32 = 33.6;
const TALL: f32 = 37.;
const LONG: f32 = 103.;
/// The stage's floor.
const STAGE: f32 = 1.5;

pub(super) fn theatre(s: &mut Site) {
    let phase = s.phase;
    let whole = phase == Some("whole");
    let look = match phase {
        Some("whole" | "restored" | "roof") => Seats::Whole,
        _ => Seats::Worn,
    };
    HOUSE.seats(s, look);
    if phase == Some("houses") {
        town(s);
    } else {
        HOUSE.orchestra(s, 12.4, MARBLE, ASHLAR);
        s.with_finish(Finish::Stone, |s| {
            s.block(ASHLAR, [27., 0., 9.4, 61.], 0., STAGE);
        });
    }
    let c = if whole { STONE } else { AGED };
    s.with_finish(Finish::Stone, |s| {
        wall(s, c, whole);
        wings(s, c, whole);
    });
    match phase {
        Some("whole") => {
            // A wooden roof over the stage, and sails over the seats.
            let up = [Vec3::new(21., 34., 0.), Vec3::new(32.6, 31., 0.)];
            plate(s, TIMBER, up, 61.);
            masts(s);
        }
        Some("roof") => {
            // The roof of 2006: glass on a beam of steel lattice.
            for z in [-30.4, 30.4] {
                s.beam(STEEL, Vec3::new(22., 27., z), Vec3::new(32., 30., z), 0.3);
            }
            for y in [27., 30.] {
                s.beam(STEEL, Vec3::new(22., y, -31.), Vec3::new(22., y, 31.), 0.24);
            }
            let n = s.steps(24, 12, 4);
            for i in 0..n {
                let z = |k: usize| 62. * (k as f32 / n as f32 - 0.5);
                let (a, b) = if i % 2 == 0 { (27., 30.) } else { (30., 27.) };
                let foot = Vec3::new(22., a, z(i));
                s.beam(STEEL, foot, Vec3::new(22., b, z(i + 1)), 0.12);
            }
            s.with_finish(Finish::Glass, |s| {
                let up = [Vec3::new(21., 30.4, 0.), Vec3::new(32.4, 31.6, 0.)];
                plate(s, GLASS, up, 62.);
            });
        }
        _ => (),
    }
}

const GLASS: Colour = [150, 178, 186];

/// A flat roof sloping between the middles of two edges, `wide` along `z`.
fn plate(s: &mut Site, c: Colour, [a, b]: [Vec3; 2], wide: f32) {
    let line = [
        Vec2::new(a.x, a.y),
        Vec2::new(b.x, b.y),
        Vec2::new(b.x, b.y + 0.35),
        Vec2::new(a.x, a.y + 0.35),
    ];
    s.pierced(c, Vec3::ZERO, Vec2::X, &line, wide);
    let mid = (a + b) * 0.5 + Vec3::Y * 0.17;
    s.m.collide(mid, Vec3::new(b.x - a.x, (b.y - a.y).abs() + 0.35, wide));
}

/// The great wall: three doors on to the stage, blind arches and two rows of corbels on the
/// street, and on the stage three storeys of columns round a statue of Augustus.
fn wall(s: &mut Site, c: Colour, whole: bool) {
    let doors = [
        [-19., 2.8, STAGE + 4.6],
        [0., 3.8, STAGE + 7.],
        [19., 2.8, STAGE + 4.6],
    ];
    s.gateway(c, Vec2::new(WALL, 0.), [0., TALL], [LONG, 2.2], &doors);
    let street = WALL + 1.1;
    // Steps up to the doors, for the stage lies above the street.
    for [z, w, _] in doors {
        s.block(ASHLAR, [WALL, z, 2.4, w - 0.1], 0., STAGE);
    }
    if s.near() {
        // Arches along the street, and a row of blind ones over them.
        for i in 0..18 {
            let z = 5.7 * (i as f32 - 8.5);
            let line = arch(3.4, 6.4, false, s.steps(5, 3, 1));
            if doors.iter().all(|d| (d[0] - z).abs() > 3.) {
                s.relief(DARK, Vec3::new(street, 0.7, z), Vec2::X, &line, 0.06);
            }
            let blind = arch(3.8, 6.6, false, s.steps(5, 3, 1));
            s.relief(WORN, Vec3::new(street, 15., z), Vec2::X, &blind, 0.06);
        }
        for y in [11.6, 23.4] {
            s.block(c, [street + 0.2, 0., 0.5, LONG], y, y + 0.7);
        }
        for y in [27., 33.4] {
            let n = s.steps(43, 21, 1);
            for i in 0..n {
                let z = (LONG - 4.) * ((i as f32 + 0.5) / n as f32 - 0.5);
                s.block(c, [street + 0.4, z, 0.9, 0.8], y, y + 0.9);
            }
        }
    }
    // The niche of the emperor.
    let face = WALL - 1.1;
    let niche = arch(4.2, 7.2, false, s.steps(6, 3, 1));
    s.relief(WORN, Vec3::new(face, 14.2, 0.), Vec2::NEG_X, &niche, 0.08);
    let out = if whole { 1. } else { 0.6 };
    s.block(MARBLE, [face - 0.6, 0., 1.2, 1.6], 13.6, 14.4);
    if whole || matches!(s.phase, Some("restored" | "roof")) {
        s.figure(MARBLE, Vec2::new(face - 0.6, 0.), 14.4, 3.55);
    }
    // Ledges where the storeys were.
    for (lo, h) in [(STAGE, 8.6), (STAGE + 10., 7.6), (STAGE + 19.4, 6.6)] {
        let top = lo + h;
        for side in [-1., 1.] {
            let z = side * 17.;
            s.block(c, [face - 0.5 * out, z, out, 26.], top, top + 0.9);
            if whole {
                for i in 0..10 {
                    let p = Vec2::new(face - 1., z + 2.7 * (i as f32 - 4.5));
                    // The side doors stay clear.
                    if lo < 2. && (p.y.abs() - 19.).abs() < 1.6 {
                        continue;
                    }
                    s.smooth_column(MARBLE, p, lo, [0.36, h]);
                }
                s.block(MARBLE, [face - 0.9, z, 1.6, 27.], top, top + 1.);
            }
        }
    }
    if !whole {
        // The few columns put up again beside the middle door.
        if matches!(s.phase, Some("restored" | "roof")) {
            for (z, h) in [(-5.4, 8.), (-7.9, 8.), (5.4, 8.), (7.9, 4.2)] {
                s.smooth_column(MARBLE, Vec2::new(face - 1.4, z), STAGE, [0.4, h]);
            }
            s.block(
                MARBLE,
                [face - 1.4, -6.65, 1.1, 3.8],
                STAGE + 8.,
                STAGE + 9.,
            );
        }
        // Raw patches where the marble was torn off.
        for i in 0..s.steps(22, 10, 0) {
            let z = 58. * (spread(i * 3 + 7) - 0.5);
            let y = 4. + 26. * spread(i * 5 + 2);
            if z.abs() < 3.4 {
                continue;
            }
            let w = 1.4 + 2. * spread(i + 60);
            s.block(WORN, [face - 0.04, z, 0.3, w], y, y + 1.2);
        }
    }
}

/// The halls at the two ends of the stage, and the vaults that lead in beside them.
fn wings(s: &mut Site, c: Colour, whole: bool) {
    for side in [-1., 1.] {
        let z = side * 41.;
        let top = if whole { 30. } else { 24. };
        s.room(
            c,
            [26.6, z, 12.4, 20.],
            1.4,
            [0., top],
            [[3.2, 6.], NONE, NONE, NONE],
        );
        for y in [10., 18.] {
            s.block(PATCH, [26.6, z, 9.8, 17.4], y, y + 0.5);
        }
        if s.near() {
            for y in [11.6, 19.4] {
                for u in [-6., 0., 6.] {
                    let line = arch(2., 3.6, false, s.steps(4, 2, 1));
                    let at = Vec3::new(20.4, y, z + u);
                    s.relief(DARK, at, Vec2::NEG_X, &line, 0.05);
                }
            }
        }
        if whole {
            s.with_finish(Finish::RoofTile, |s| {
                s.taper(CLAY_TILE, [26.6, z, 13., 20.8], top, top + 3., [0.4, 14.]);
            });
        }
    }
}

/// The masts that held the sails, in the corbels of the street front.
fn masts(s: &mut Site) {
    for i in 0..s.steps(22, 11, 6) {
        let n = s.steps(22, 11, 6) as f32;
        let z = (LONG - 6.) * ((i as f32 + 0.5) / n - 0.5);
        let x = WALL + 1.6;
        s.beam(TIMBER, Vec3::new(x, 27., z), Vec3::new(x, 40., z), 0.16);
    }
    // Two sails out over the seats.
    for side in [-1., 1.] {
        let up = [Vec3::new(-20., 21., 0.), Vec3::new(20., 31., 0.)];
        s.placed(Vec2::new(0., side * 13.), 0., |s| {
            plate(s, SAIL, up, 23.);
        });
    }
}

const SAIL: Colour = [214, 196, 158];

/// Houses that filled the theatre for three hundred years.
fn town(s: &mut Site) {
    for i in 0..34 {
        let (row, k) = (i / 9, i % 9);
        let p = Vec2::new(
            -2. + 8.6 * row as f32,
            6.6 * (k as f32 - 4.) + 1.4 * spread(i),
        );
        if (p.x < 13. && p.distance(Vec2::new(13., 0.)) > 24.) || p.y.abs() > 29. {
            continue;
        }
        let hi = 6. + 4. * spread(i * 7 + 3);
        let c = [PLASTER, PATCH, WORN][i % 3];
        let at = [p.x, p.y, 7., 5.8];
        s.block(c, at, 0., hi);
        s.with_finish(Finish::RoofTile, |s| {
            s.gable(CLAY_TILE, [p.x, p.y, 7.4, 6.2], hi, 1.6);
        });
        if s.near() {
            for y in [1.6, 4.2] {
                s.block(DARK, [p.x - 3.52, p.y, 0.1, 0.9], y, y + 1.3);
            }
        }
    }
}
