//! León Viejo, the first Spanish town of Nicaragua, buried under a volcano's ash, and the white
//! cathedral of the León that took its place.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(-52., -10.),
    yaw: 90.,
};
/// Walls of rammed earth and brick, whole and worn.
const EARTHEN: Colour = [206, 184, 148];
const LOW_BRICK: Colour = [174, 116, 88];
const TILE: Colour = [172, 96, 66];
const WHITE: Colour = [240, 238, 230];

/// The buildings dug out: east, north, length, width and the bearing of their length, then how
/// many rooms they had.
const BUILT: [([f32; 2], [f32; 3], usize); 7] = [
    // The cathedral, La Merced and its convent.
    ([69.5, 157.4], [32.7, 20.7, 6.], 0),
    ([-18.4, -116.4], [21.4, 13.6, 7.], 0),
    ([-40.1, -194.4], [29.2, 20.9, 5.], 4),
    // The house of Gonzalo Caño, the foundry and the row by the main street.
    ([-100.3, -91.2], [49.7, 18.3, 2.], 5),
    ([2.6, -24.4], [33.4, 8.6, 173.], 4),
    ([-17., 72.], [54., 8.6, 11.], 7),
    ([-90.5, 92.6], [28.6, 10.4, 96.], 2),
];

pub(super) fn old_town(s: &mut Site) {
    match s.phase {
        Some("camp") => camp(s),
        Some("town") => town(s),
        _ => ruins(s),
    }
}

/// Huts of cane and straw about the first church.
fn camp(s: &mut Site) {
    let p = PLAN.at(69., 157.);
    s.room(
        EARTH,
        [p.x, p.y, 9., 18.],
        0.5,
        [0., 4.],
        [[0.; 2], [0.; 2], [0.; 2], [2., 2.6]],
    );
    s.thatched([p.x, p.y, 11., 20.], [3.8, 5.]);
    s.block(TIMBER, [p.x, p.y + 12., 0.3, 0.3], 0., 6.);
    s.block(TIMBER, [p.x, p.y + 12., 2., 0.3], 4.4, 4.7);
    for i in 0..30 {
        let (e, n) = (-190. + 62. * (i % 5) as f32, -170. + 58. * (i / 5) as f32);
        let q = PLAN.at(e + 16. * spread(i + 3), n + 14. * spread(i * 3 + 1));
        if q.distance(p) < 26. {
            continue;
        }
        let [l, w] = [5.4 + 3. * spread(i + 8), 4.4];
        s.room(
            EARTH,
            [q.x, q.y, l, w],
            0.3,
            [0., 2.3],
            [[0.; 2], [0.; 2], [0.; 2], [1.1, 1.8]],
        );
        s.thatched([q.x, q.y, l + 1.6, w + 1.6], [2.2, 3.]);
    }
}

/// The town of rammed earth: churches and rich houses under tiles, the rest under straw.
fn town(s: &mut Site) {
    s.with_finish(Finish::Plaster, |s| {
        for (i, ([e, n], [l, w, bearing], rooms)) in BUILT.into_iter().enumerate() {
            let p = PLAN.at(e, n);
            s.placed(p, (bearing - 90_f32).to_radians(), |s| {
                let h = [7.5, 6., 5., 4.4, 4., 4., 4.][i];
                let wall = if i < 3 { LIMEWASH } else { EARTHEN };
                let end = [2.4, 0.6 * h];
                let doors = if rooms == 0 {
                    [end, [0.; 2], [0.; 2], [0.; 2]]
                } else {
                    [[0.; 2], [0.; 2], end, end]
                };
                s.room(wall, [0., 0., l, w], 1., [0., h], doors);
                pitched(
                    s,
                    TILE,
                    [-0.5 * l - 0.5, 0.5 * l + 0.5],
                    0.,
                    0.5 * w + 0.6,
                    [h, h + 0.28 * w],
                );
                for side in [-1., 1.] {
                    s.gable_wall(wall, side * (0.5 * l - 0.4), w - 0.3, h, 0.26 * w);
                }
                if i == 0 {
                    // A low tower for the bells.
                    s.block(LIMEWASH, [-0.5 * l + 2.6, 0.5 * w + 2.8, 5., 5.], 0., 11.);
                    s.taper(
                        TILE,
                        [-0.5 * l + 2.6, 0.5 * w + 2.8, 5.8, 5.8],
                        11.,
                        13.6,
                        [0.3, 0.3],
                    );
                }
            });
        }
        // Houses along the streets.
        for i in 0..24 {
            let (e, n) = (-182. + 60. * (i % 5) as f32, -176. + 62. * (i / 5) as f32);
            let q = PLAN.at(e + 10. * spread(i), n + 10. * spread(i * 3));
            let near = BUILT
                .iter()
                .any(|b| PLAN.at(b.0[0], b.0[1]).distance(q) < 0.5 * b.1[0] + 13.);
            if near {
                continue;
            }
            let [l, w] = [9. + 5. * spread(i + 4), 6.];
            s.room(
                EARTHEN,
                [q.x, q.y, l, w],
                0.6,
                [0., 2.9],
                [[0.; 2], [0.; 2], [0.; 2], [1.3, 2.1]],
            );
            s.thatched([q.x, q.y, l + 1.6, w + 1.6], [2.8, 2.8]);
        }
    });
}

/// Low walls dug out of the ash, on grass.
fn ruins(s: &mut Site) {
    s.with_finish(Finish::Brick, |s| {
        for ([e, n], [l, w, bearing], rooms) in BUILT {
            let p = PLAN.at(e, n);
            s.placed(p, (bearing - 90_f32).to_radians(), |s| {
                s.block(EARTHEN, [0., 0., l - 0.4, w - 0.4], 0., 0.61);
                s.rooms_left(LOW_BRICK, [0., 0., l, w], [rooms.max(1), 1], 0.8, [0., 1.2]);
                s.block(LOW_BRICK, [-0.5 * l + 0.4, 0., 0.8, 2.2], 0., 2.2);
                if rooms == 0 {
                    // The altar's steps, where the first bishops lay.
                    s.block(LOW_BRICK, [0.5 * l - 4., 0., 5., 0.6 * w], 0., 1.);
                }
            });
        }
    });
    for (i, (e, n)) in [
        (30., 60.),
        (-60., 30.),
        (-130., 0.),
        (60., -60.),
        (-150., -140.),
        (20., 120.),
        (-70., 150.),
        (30., -170.),
        (80., 30.),
        (-170., 50.),
    ]
    .into_iter()
    .enumerate()
    {
        s.tree(PLAN.at(e, n), 0., 8. + 5. * spread(i + 12));
    }
}

impl Site<'_> {
    /// The end of a house under its roof: a triangle of wall across `x`.
    fn gable_wall(&mut self, c: Colour, x: f32, w: f32, lo: f32, rise: f32) {
        let line = [(-0.5 * w, 0.), (0.5 * w, 0.), (0., rise)].map(Vec2::from);
        self.pierced(c, Vec3::new(x, lo - 0.1, 0.), Vec2::Y, &line, 0.7);
    }
}

/// The cathedral of León: broad and low, white all over, with a walk among the domes of its roof.
/// Its front looks west, along `-x`.
pub(super) fn cathedral(s: &mut Site) {
    let phase = s.phase;
    let half_built = phase == Some("begun");
    let (west, east) = (-51., 26.);
    s.with_finish(Finish::Whitewash, |s| {
        let mid = 0.5 * (west + east);
        let long = east - west;
        if half_built {
            // The outer walls and the piers of the eastern bays, waiting for their vaults.
            for side in [-1., 1.] {
                s.broken(EARTHEN, [mid + 14., side * 22., long - 28., 2.], 0., 7.);
            }
            s.broken(EARTHEN, [east - 1., 0., 2., 44.], 0., 8.);
            for i in 4..10 {
                for z in [-15.6, -6.6, 6.6, 15.6] {
                    let x = west + 5. + 7.2 * i as f32;
                    let h = 3.5 + 0.75 * i as f32;
                    s.block(EARTHEN, [x, z, 1.9, 1.9], 0., h);
                }
            }
            for x in [-6., 12.] {
                for z in [-24.6, 24.6] {
                    s.block(TIMBER, [x, z, 0.3, 0.3], 0., 9.);
                    s.block(TIMBER, [x + 6., z, 0.3, 0.3], 0., 9.);
                    s.block(TIMBER, [x + 3., z, 6.6, 1.8], 5., 5.2);
                }
            }
            return;
        }
        s.room(
            WHITE,
            [mid, 0., long, 46.],
            2.4,
            [0., 11.],
            [[4., 7.], [0.; 2], [3.4, 5.6], [3.4, 5.6]],
        );
        for i in 0..10 {
            for z in [-15.6, -6.6, 6.6, 15.6] {
                let x = west + 8. + 7. * i as f32;
                s.block(WHITE, [x, z, 1.9, 1.9], 0., 11.);
                s.block(WHITE, [x, z, 2.6, 2.6], 9.6, 11.);
            }
        }
        // The roof: a white terrace with a parapet, higher over the nave, with a dome to each bay.
        for side in [-1., 1.] {
            s.block(WHITE, [mid, side * 14.6, long, 16.8], 11., 11.8);
            s.block(WHITE, [mid, side * 22.6, long, 0.8], 11.8, 12.9);
            s.block(WHITE, [mid, side * 6.4, long - 5., 1.], 11.8, 14.);
            for i in 0..8 {
                let x = west + 11.5 + 8. * i as f32;
                for z in [10.8, 18.6].iter().take(if i % 4 == 3 { 1 } else { 2 }) {
                    s.dome_on(WHITE, [x, side * z], 11.8, 2.5, 1.5);
                    s.block(WHITE, [x, side * z, 0.6, 0.6], 13.2, 14.);
                }
            }
            for i in 0..11 {
                let x = west + 5. + 7. * i as f32;
                s.block(WHITE, [x, side * 23.4, 1.6, 1.4], 0., 11.);
                if i < 10 && i != 4 && i != 5 {
                    s.block(DARK, [x + 3.5, side * 23.02, 1.5, 0.2], 5., 8.);
                }
            }
        }
        s.block(WHITE, [mid, 0., long - 5., 13.8], 14., 14.7);
        for i in [0, 1, 2, 3, 4, 7] {
            s.dome_on(WHITE, [west + 11.5 + 8. * i as f32, 0.], 14.7, 3.4, 2.);
        }
        let x = west + 11.5 + 8. * 5.5;
        s.turn(WHITE, [x, 0.], &[(5.6, 14.7), (5.6, 18.4)]);
        s.dome_on(WHITE, [x, 0.], 18.4, 5.6, 5.);
        s.turn(WHITE, [x, 0.], &[(1., 23.2), (1., 25.), (0., 26.)]);
        west_front(s, west, phase == Some("figures"));
        // The chapel of the Sacrament and the walled garden behind the church.
        s.court_walls([39.5, 1., 26., 56.], 8.);
        s.block(GRASS, [39.5, 1., 11., 17.], 0., 0.62);
    });
}

/// Two squat towers under bell-shaped caps, with a broad gable between them.
fn west_front(s: &mut Site, west: f32, figures: bool) {
    let x = west - 0.4;
    for side in [-1., 1.] {
        let z = side * 17.4;
        s.block(WHITE, [x + 2., z, 9., 11.], 0., 14.);
        s.block(WHITE, [x + 2., z, 9.6, 11.6], 13.4, 14.2);
        for (a, b) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            s.block(WHITE, [x + 2. + a * 3., z + b * 3.8, 2.4, 2.8], 14.2, 18.8);
        }
        s.block(DARK, [x + 2., z, 1.4, 1.4], 16., 17.6);
        s.block(WHITE, [x + 2., z, 9.2, 11.2], 18.8, 19.6);
        s.turn(
            WHITE,
            [x + 2., z],
            &[
                (4., 19.6),
                (3.8, 21.4),
                (1.6, 23.2),
                (0.7, 24.6),
                (0., 25.6),
            ],
        );
        for dz in [-4.6, -1.8, 1.8, 4.6] {
            s.block(WHITE, [x - 2.8, z + dz, 0.8, 0.9], 0., 13.4);
        }
        // Three doors in the front, the side ones blind.
        s.block(DARK, [x - 2.56, z, 0.2, 2.2], 0., 5.);
        for dz in [3.6, 6.4, 10.4] {
            s.roundel(
                WHITE,
                [x - 1.4, side * dz],
                &[(0.6, 0.), (0.55, 9.6), (0.8, 10.4)],
            );
        }
        if figures {
            // Giants of cement carry the cornice.
            s.figure(WHITE, Vec2::new(x - 1.3, side * 10.2), 14., 3.2);
        }
    }
    s.block(WHITE, [x - 0.4, 0., 3.4, 23.], 10.6, 12.);
    s.block(WHITE, [x + 0.6, 0., 2., 21.], 12., 14.);
    let line = [(-9., 0.), (9., 0.), (5., 2.6), (0., 4.6), (-5., 2.6)].map(Vec2::from);
    s.pierced(WHITE, Vec3::new(x + 0.6, 14., 0.), Vec2::Y, &line, 1.8);
    s.m.collide(Vec3::new(x + 0.6, 15.6, 0.), Vec3::new(1.8, 3.4, 11.));
    if figures {
        s.block(WHITE, [x + 0.6, 0., 1.8, 1.8], 18., 19.);
        s.figure(WHITE, Vec2::new(x + 0.6, 0.), 19., 3.4);
    }
}

impl Site<'_> {
    /// Rooms under a flat roof round an open garden.
    fn court_walls(&mut self, [x, z, l, w]: [f32; 4], h: f32) {
        let deep = 6.;
        for side in [-1., 1.] {
            self.block(WHITE, [x, z + side * 0.5 * (w - 16.), l, 16.], 0., h);
            self.block(
                WHITE,
                [x + side * 0.5 * (l - deep), z, deep, w - 32.],
                0.,
                h - 1.,
            );
        }
    }
}
