//! Butrint's theatre under its castle hill, and its round baptistery.
use super::*;

const HOUSE: Theatre = Theatre {
    centre_x: -2.,
    front: 5.,
    tiers: &[Tier {
        rows: 15,
        row: [0.72, 0.4],
        wedges: 5,
        sweep: 184.,
    }],
    walk: [1.2, 0.8],
    bank: 3.,
    earth: SCRUB,
};
const LIME: Colour = [196, 188, 168];
const POOL: Colour = [86, 112, 92];

/// `+x` runs down from the seats to the stage.
pub(super) fn theatre(s: &mut Site) {
    let phase = s.phase;
    let look = match phase {
        Some("greek" | "roman") => Seats::Whole,
        Some("buried") => Seats::Buried,
        _ => Seats::Worn,
    };
    let rows = [Tier {
        rows: 11,
        ..HOUSE.tiers[0]
    }];
    if phase == Some("greek") {
        Theatre {
            tiers: &rows,
            ..HOUSE
        }
        .seats(s, look);
    } else {
        HOUSE.seats(s, look);
    }
    match phase {
        Some("buried") => return,
        // Ground water stands on the round floor most of the year.
        Some("now") => {
            HOUSE.orchestra(s, 4.4, POOL, LIME);
            s.with_finish(Finish::Glass, |s| {
                s.block(POOL, [2.4, 0., 6., 9.], 0., 0.61);
            });
        }
        _ => HOUSE.orchestra(s, 4.4, PATCH, LIME),
    }
    s.with_finish(Finish::Stone, |s| match phase {
        Some("greek") => {
            s.block(LIME, [9.5, 0., 4., 16.], 0., 4.);
            for i in 0..6 {
                let p = Vec2::new(6.9, 2.8 * (i as f32 - 2.5));
                s.smooth_column(LIME, p, 0., [0.24, 3.]);
            }
            s.block(TIMBER, [7.2, 0., 1.2, 16.], 3., 3.3);
        }
        Some("roman") => {
            // Two storeys with niches for statues, and three doors.
            s.block(LIME, [6.6, 0., 3., 20.], 0., 1.1);
            let doors = [[-6., 1.6, 3.8], [0., 2., 4.4], [6., 1.6, 3.8]];
            s.gateway(BRICK, Vec2::new(9.4, 0.), [0., 9.6], [22., 1.4], &doors);
            for lo in [1.1, 5.6] {
                for i in 0..8 {
                    let z = 2.8 * (i as f32 - 3.5);
                    let p = Vec2::new(8., z);
                    s.smooth_column(MARBLE, p, lo, [0.22, 3.6]);
                }
                s.block(MARBLE, [8.2, 0., 0.9, 21.], lo + 3.6, lo + 4.1);
            }
            s.block(BRICK, [13., 0., 5.8, 22.], 0., 7.);
            for z in [-3., 3.] {
                s.figure(MARBLE, Vec2::new(8.3, z), 1.1, 2.);
            }
            s.with_finish(Finish::RoofTile, |s| {
                s.gable_along(CLAY_TILE, [13., 0., 6.4, 22.6], 7., 1.6);
            });
        }
        _ => {
            let doors = [[-6., 1.6, 2.4], [0., 2., 2.7], [6., 1.6, 2.4]];
            s.gateway(
                WORN_BRICK,
                Vec2::new(9.4, 0.),
                [0., 3.6],
                [22., 1.4],
                &doors,
            );
            for (x, z, l, w) in [
                (12.4, -10.4, 4.6, 1.2),
                (12.4, 10.4, 4.6, 1.2),
                (15.2, 0., 1., 20.),
                (12.4, 3.4, 4.6, 0.9),
                (12.4, -3.4, 4.6, 0.9),
            ] {
                s.broken(WORN_BRICK, [x, z, l, w], 0., 1.9);
            }
            s.block(LIME, [6.8, 0., 2.4, 18.], 0., 0.9);
        }
    });
}

impl Site<'_> {
    /// A gable whose ends face `±z`, over `[x, z, l, w]`.
    pub(super) fn gable_along(&mut self, c: Colour, at: [f32; 4], lo: f32, rise: f32) {
        self.taper(c, at, lo, lo + rise, [0.05, at[3]]);
    }
}

/// The baptistery's radius, and its two rings of columns.
const ROUND: f32 = 7.25;
const RINGS: [f32; 2] = [2.9, 5.1];
const GRANITE: Colour = [150, 142, 136];
const SAND: Colour = [196, 180, 146];

/// `+x` runs from the door to the fountain in the wall.
pub(super) fn baptistery(s: &mut Site) {
    let church = s.phase == Some("church");
    let c = if church { BRICK } else { WORN_BRICK };
    let floor = if s.phase == Some("now") || church {
        0.64
    } else {
        0.7
    };
    s.with_finish(Finish::Stone, |s| {
        // The mosaic: bands of beasts and birds in rounds. Sand lies on it now.
        if church {
            for (i, r) in [6.7, 5.7, 4.5, 3.5, 2.4].into_iter().enumerate() {
                let c = [PATCH, PAINT_RED, PATCH, PAINT_BLUE, MARBLE][i];
                let y = floor + 0.02 * i as f32;
                s.turn(c, [0., 0.], &[(r, 0.), (r, y)]);
            }
        } else {
            s.turn(SAND, [0., 0.], &[(6.7, 0.), (6.7, floor)]);
        }
        // The font, cut like a cross.
        for size in [[2.2, 0.9], [0.9, 2.2]] {
            s.block(MARBLE, [0., 0., size[0], size[1]], 0., floor + 0.35);
        }
        s.block(PAINT_BLUE, [0., 0., 0.7, 0.7], floor + 0.35, floor + 0.38);
        let n = s.steps(24, 12, 8);
        let door = 0.13 * PI;
        let high = 5.6;
        for i in 0..n {
            let a = |i: usize| PI + door + (TAU - 2. * door) * i as f32 / n as f32;
            let on = |a: f32| Vec2::from_angle(a) * (ROUND - 0.4);
            let hi = if church {
                floor + high
            } else {
                0.9 + 0.9 * spread(i * 5 + 1)
            };
            segment(&mut s.m, c, on(a(i)), on(a(i + 1)), 0., hi, 0.8);
            if church && s.near() {
                // Half columns against the wall.
                let p = Vec2::from_angle(a(i)) * (ROUND - 0.9);
                s.post(PLASTER, p, &[(0.18, floor), (0.18, floor + 4.6)], 6);
            }
        }
        for (k, r) in RINGS.into_iter().enumerate() {
            for i in 0..8 {
                let p = radial(2 * i + 1, 16) * r;
                let h = 4.4 + 0.5 * (1 - k) as f32;
                if church {
                    s.smooth_column(GRANITE, p, floor, [0.2, h]);
                    s.block(MARBLE, [p.x, p.y, 0.62, 0.62], floor + h, floor + h + 0.45);
                    let q = radial(2 * i + 3, 16) * r;
                    let y = floor + h + 0.45;
                    segment(&mut s.m, TIMBER, p, q, y, y + 0.35, 0.3);
                } else {
                    // Most of the granite shafts still stand, broken at every height.
                    let share = 0.25 + 0.6 * spread(i * 3 + 5 * k + 2);
                    s.stump(GRANITE, p, floor, [0.2, h], share);
                }
            }
        }
        if church {
            // The fountain's arched recess, and the door.
            let line = arch(1.3, 2.4, false, s.steps(5, 3, 1));
            let at = Vec3::new(ROUND - 0.82, floor + 0.3, 0.);
            s.relief(MARBLE, at, Vec2::NEG_X, &line, 0.1);
            for side in [-1., 1.] {
                let p = Vec2::new(-ROUND + 0.6, side * 2.);
                s.block(c, [p.x, p.y, 1., 1.6], 0., floor + high);
            }
            s.block(c, [-ROUND + 0.6, 0., 1., 5.4], floor + 3.2, floor + high);
        }
    });
    if church {
        let y = floor + 5.6;
        s.with_finish(Finish::RoofTile, |s| {
            let n = s.steps(24, 12, 8);
            let slope = |s: &mut Site, a: (f32, f32), b: (f32, f32)| {
                let before = s.m.colliders.len();
                s.shell(CLAY_TILE, 1, n, |u, v| {
                    let r = a.0 + (b.0 - a.0) * u;
                    point(Vec2::from_angle(TAU * v) * r, a.1 + (b.1 - a.1) * u)
                });
                s.m.colliders.truncate(before);
            };
            slope(s, (ROUND + 0.4, y), (3.2, y + 1.9));
            slope(s, (3.5, y + 3.), (0.02, y + 4.6));
            for i in 0..12 {
                for (r, h) in [(6.4, 0.6), (4.4, 1.4)] {
                    s.m.collide(point(radial(i, 12) * r, y + h), Vec3::new(2.2, 0.5, 2.2));
                }
            }
            s.m.collide(Vec3::new(0., y + 3.6, 0.), Vec3::new(4.6, 1., 4.6));
        });
        // The drum that lets in light over the font.
        for i in 0..8 {
            let (p, q) = (radial(2 * i + 1, 16) * 3.1, radial(2 * i + 3, 16) * 3.1);
            segment(&mut s.m, BRICK, p, q, y + 1.6, y + 3.1, 0.3);
            let mid = (p + q) * 0.5;
            let out = mid.normalize();
            let line = arch(0.9, 1., false, s.steps(4, 2, 1));
            s.relief(DARK, point(mid + out * 0.15, y + 1.95), out, &line, 0.04);
        }
    }
}
