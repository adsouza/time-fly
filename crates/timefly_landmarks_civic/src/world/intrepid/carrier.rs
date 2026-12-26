//! USS Intrepid (CV-11) as she was refitted in the 1950s: an angled deck, an enclosed bow and the
//! deck-edge lifts. Measured along the ship from amidships (`+x` to her bow, `+z` to starboard),
//! with heights over the water.
use super::super::*;
use super::hulls::{ANTIFOULING, BOOT_TOP, DECK, HAZE, Station, hull};
use super::{Berth, Fleet};

/// The flight deck, and the hangar deck the visitors board at (m over the water).
pub(super) const FLIGHT_DECK: f32 = 17.;
pub(super) const HANGAR_DECK: f32 = 8.;

const CANVAS: Colour = [226, 229, 228];
const SHED: Colour = [170, 175, 174];
const OPENING: Colour = [66, 71, 74];
/// The wooden planking of the deck-edge lift, bare again since the restoration.
const PLANKS: Colour = [118, 88, 66];
const AMBER: Colour = [206, 160, 52];

/// The port deck-edge lift's place in the flight deck: `[x, z, length, width]`.
const PORT_LIFT: [f32; 4] = [16., -22.4, 17., 14.4];
/// The starboard one, lowered to the hangar deck.
const STARBOARD_LIFT: [f32; 4] = [-67., 22.4, 17., 12.4];

/// The flight deck's outline without its port lift, traced from the 2023 orthophoto.
const OUTLINE: [[f32; 2]; 18] = [
    [-135.5, -12.],
    [-128., -14.4],
    [-109., -17.5],
    [-84., -23.],
    [-59., -28.],
    [-38., -30.5],
    [-16.5, -32.],
    [0., -31.],
    [7.4, -29.8],
    [7.4, -15.],
    [24.6, -15.],
    [28., -20.8],
    [75., -21.],
    [100., -18.6],
    [135.5, -15.8],
    [135.5, 15.6],
    [40., 16.6],
    [-133., 16.2],
];

/// The hull, from its cut-away stern to the stem under the overhanging bow.
fn stations() -> [Station<4>; 12] {
    [
        Station(-131., [[-1.4, 2.], [0.5, 7.5], [8., 11.2], [16., 12.]]),
        Station(-120., [[-5., 5.], [0.5, 11.2], [8., 13.2], [16., 12.6]]),
        Station(-95., [[-8.5, 9.], [0.5, 13.6], [8., 14.2], [16., 12.6]]),
        Station(-60., [[-8.5, 12.], [0.5, 14.1], [8., 14.2], [16., 12.6]]),
        Station(0., [[-8.5, 12.4], [0.5, 14.2], [8., 14.2], [16., 12.6]]),
        Station(60., [[-8.5, 11.4], [0.5, 13.8], [8., 14.2], [16., 12.6]]),
        Station(90., [[-8.5, 7.], [0.5, 9.4], [8., 12.6], [16., 13.2]]),
        Station(112., [[-8.5, 2.8], [0.5, 4.4], [8., 9.2], [16., 13.4]]),
        Station(124., [[-8., 0.6], [0.5, 1.4], [8., 5.4], [16., 12.6]]),
        Station(129., [[-0.6, 0.2], [0.5, 0.5], [8., 3.6], [16., 11.6]]),
        Station(133., [[5., 0.15], [6., 0.3], [8., 2.], [16., 10.6]]),
        Station(135.4, [[9., 0.15], [9.6, 0.3], [10.4, 0.8], [16., 9.6]]),
    ]
}

pub(super) fn draw(s: &mut Site, fleet: Fleet) {
    hull(s, 0., &stations(), &[ANTIFOULING, HAZE, HAZE], DECK);
    s.polygon(
        DECK,
        &OUTLINE.map(Vec2::from),
        FLIGHT_DECK - 1.,
        FLIGHT_DECK,
    );
    lifts(s, fleet);
    sides(s);
    island(s);
    if fleet == Fleet::Today {
        shuttle_pavilion(s);
        restoration_shed(s);
    }
}

fn lifts(s: &mut Site, fleet: Fleet) {
    let today = fleet == Fleet::Today;
    let (deck, colour) = if today {
        (FLIGHT_DECK, PLANKS)
    } else {
        (HANGAR_DECK, DECK)
    };
    s.block(colour, PORT_LIFT, deck - 0.8, deck);
    s.block(DECK, STARBOARD_LIFT, HANGAR_DECK - 0.8, HANGAR_DECK);
    // The tent stood over whichever lift the visitors came in by.
    let [x, z, l, w] = if today { STARBOARD_LIFT } else { PORT_LIFT };
    for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let p = Vec2::new(x + u * (l / 2. - 1.), z + v * (w / 2. - 1.));
        s.block(METAL, [p.x, p.y, 0.3, 0.3], HANGAR_DECK, HANGAR_DECK + 3.4);
    }
    s.taper(
        CANVAS,
        [x, z, l - 1., w - 1.],
        HANGAR_DECK + 3.4,
        HANGAR_DECK + 6.,
        [l * 0.5, w * 0.12],
    );
    if s.full() {
        for u in [-0.42, 0.42] {
            s.beam(
                HAZE,
                Vec3::new(x + u * l, HANGAR_DECK - 0.8, z + w * 0.4),
                Vec3::new(x + u * l, 2., 13.8),
                0.25,
            );
        }
    }
}

/// The black band along the waterline, the hangar's roller doors, the gun galleries and the two
/// booms that caught the catapult bridles.
fn sides(s: &mut Site) {
    for w in stations().windows(2).take(9) {
        for side in [-1., 1.] {
            let at = |st: &Station<4>, y: f32| {
                let t = (y - st.1[1][0]) / (st.1[2][0] - st.1[1][0]);
                let half = st.1[1][1] + (st.1[2][1] - st.1[1][1]) * t;
                Vec3::new(st.0, y, side * (half + 0.05))
            };
            face(
                s.m.part(BOOT_TOP),
                &[
                    at(&w[0], 0.5),
                    at(&w[1], 0.5),
                    at(&w[1], 1.6),
                    at(&w[0], 1.6),
                ],
                Vec3::Z * side,
            );
        }
    }
    for plan in [
        [-106., 15.4, 19., 5.2],
        [-82., 15.4, 11., 5.2],
        [90., 15.4, 21., 4.8],
        [-107., -14.8, 15., 5.2],
        [66., -16.2, 20., 6.4],
        [96., -15.6, 16., 5.6],
    ] {
        s.block(HAZE, plan, 12.4, 15.2);
        if s.full() {
            s.block(
                OPENING,
                [plan[0], plan[1], plan[2] - 1.6, plan[3] + 0.1],
                13.8,
                14.8,
            );
        }
    }
    for z in [-7.6, 9.6] {
        s.block(
            HAZE,
            [139., z, 7., 1.7],
            FLIGHT_DECK - 1.4,
            FLIGHT_DECK - 0.1,
        );
    }
    if s.near() {
        for x in [-46., -24., -2., 34., 56.] {
            for side in [-1., 1.] {
                s.block(OPENING, [x, side * 13.3, 9., 0.9], HANGAR_DECK + 0.6, 13.6);
            }
        }
        // The boat crane abaft the island.
        s.beam(
            HAZE,
            Vec3::new(-57., 9., 17.4),
            Vec3::new(-57., 21., 17.4),
            0.5,
        );
        s.beam(
            AMBER,
            Vec3::new(-57., 12., 18.),
            Vec3::new(-41., 20., 21.5),
            0.35,
        );
    }
    if s.full() {
        // Her pennant number on both bows.
        for side in [-1., 1.] {
            for x in [104., 107.] {
                let z = side * (if x < 105. { 12.4 } else { 12.2 });
                s.m.part(CANVAS).cuboid(
                    Vec3::new(x, 11.4, z),
                    Vec3::new(0.9, 4., 0.9),
                    Quat::from_rotation_x(side * 0.45),
                );
            }
        }
    }
}

/// The island on the starboard side: two decks of plotting rooms, the bridges, the raked funnel,
/// the pole mast with its radars, and the ribbed radome abaft it.
fn island(s: &mut Site) {
    let y = FLIGHT_DECK;
    for (plan, lo, hi) in [
        ([11., 11., 41., 8.6], 0., 5.6),
        ([13., 11.2, 32., 7.6], 5.6, 9.4),
        ([19., 11., 15., 7.], 9.4, 13.2),
        ([20., 10.6, 9.6, 5.8], 13.2, 16.4),
    ] {
        s.block(HAZE, plan, y + lo, y + hi);
    }
    s.taper(HAZE, [4., 11.4, 13., 6.2], y + 9.4, y + 17.6, [10., 5.]);
    s.block(BOOT_TOP, [4., 11.4, 10.2, 5.2], y + 17.6, y + 18.8);
    // The mast.
    let (foot, head) = (Vec3::new(12.6, y + 9.4, 11.), Vec3::new(12.6, 55., 11.));
    s.beam(HAZE, foot, head, 0.42);
    s.roundel(
        CANVAS,
        [-10., 7.4],
        &[
            (1.5, y),
            (1.5, y + 4.6),
            (2.9, y + 5.6),
            (3.5, y + 7.8),
            (2.9, y + 10.),
            (0., y + 11.3),
        ],
    );
    if !s.near() {
        return;
    }
    // Windows round the flag bridge and the navigating bridge.
    s.block(GLASS, [19., 11., 15.2, 7.2], y + 11.2, y + 12.3);
    s.block(GLASS, [20., 10.6, 9.8, 6.], y + 14.6, y + 15.7);
    for (x, z) in [(7.4, 8.6), (7.4, 13.4)] {
        s.beam(
            HAZE,
            Vec3::new(x, y + 17., z),
            Vec3::new(12.6, y + 27., 11.),
            0.24,
        );
    }
    for (up, half) in [(24., 5.2), (29.5, 3.6), (33.5, 2.2)] {
        s.beam(
            HAZE,
            Vec3::new(12.6, y + up, 11. - half),
            Vec3::new(12.6, y + up, 11. + half),
            0.16,
        );
    }
    // The air search radar's lattice, the height finder's dish, and a second lattice aft.
    s.block(HAZE, [12.6, 11., 3., 3.], y + 20.4, y + 20.8);
    s.block(METAL, [14.2, 11., 0.5, 7.6], y + 21., y + 23.4);
    s.block(METAL, [-3.4, 11., 0.5, 8.6], y + 12.6, y + 15.4);
    s.block(HAZE, [-3.4, 11., 1.4, 1.4], y + 5.6, y + 12.6);
    s.block(HAZE, [25.4, 11., 1.2, 1.2], y + 13.2, y + 18.);
    let part = s.m.round_part(METAL);
    crate::geometry::taper(
        part,
        Vec3::new(25.6, y + 19.4, 11.),
        Vec3::new(26.7, y + 19.9, 11.),
        0.5,
        2.3,
    );
    s.m.collide(Vec3::new(26.2, y + 19.6, 11.), Vec3::new(1.2, 4.2, 4.2));
    if s.full() {
        // Galleries outside each level, and the pale stripes down the funnel.
        for (x, l, up) in [(13., 34., 5.6), (19., 17., 9.4)] {
            for z in [6.6, 15.5] {
                s.block(HAZE, [x, z, l, 0.12], y + up, y + up + 1.1);
            }
        }
        for z in [8.4, 14.4] {
            s.block(CANVAS, [4., z, 0.8, 0.25], y + 10., y + 15.);
        }
        for up in [28., 31.] {
            s.block(METAL, [12.6, 11., 1.2, 1.2], y + up, y + up + 0.7);
        }
    }
}

/// The white tent over the after flight deck, open at its forward end toward the island: inside
/// stands the shuttle Enterprise, her nose to the bow.
fn shuttle_pavilion(s: &mut Site) {
    let (x0, x1, half) = (-129.5, -60., 14.6);
    let (eaves, ridge) = (FLIGHT_DECK + 10., FLIGHT_DECK + 20.);
    let axis = -1.6;
    let out = |v: f32| {
        // Upright walls to the eaves, then an arched roof.
        let t = v.abs();
        if t > 0.75 {
            [half, eaves - (t - 0.75) * 4. * (eaves - FLIGHT_DECK)]
        } else {
            let a = t / 0.75 * PI / 2.;
            [half * a.sin(), eaves + (ridge - eaves) * a.cos()]
        }
    };
    let rows = s.steps(18, 9, 1);
    let cols = s.steps(16, 16, 8);
    s.shell(CANVAS, rows, cols, |u, v| {
        let v = 2. * v - 1.;
        let [w, y] = out(v);
        Vec3::new(x0 + (x1 - x0) * u, y, axis + w * v.signum())
    });
    // The after wall is closed.
    s.shell(CANVAS, 1, cols, |u, v| {
        let v = 2. * v - 1.;
        let [w, y] = out(v);
        let y = FLIGHT_DECK + (y - FLIGHT_DECK) * u;
        Vec3::new(x0, y, axis + w * v.signum())
    });
    if s.full() {
        for i in 0..=9 {
            let x = x0 + (x1 - x0) * i as f32 / 9.;
            for k in 0..12 {
                let at = |k: usize| {
                    let v = 2. * k as f32 / 12. - 1.;
                    let [w, y] = out(v);
                    Vec3::new(x, y + 0.08, axis + (w + 0.08) * v.signum())
                };
                wire(s.m.part(METAL), at(k), at(k + 1), 0.14);
            }
        }
    }
    if s.near() {
        s.m.lamps
            .extend([-112., -90., -68.].map(|x| crate::doors::Lamp {
                at: Vec3::new(x, ridge - 2., axis),
                reach_m: 16.,
                room: crate::models::Collider {
                    shell: None,
                    yaw: 0.,
                    centre: Vec3::new((x0 + x1) / 2., (FLIGHT_DECK + ridge) / 2., axis),
                    half: Vec3::new((x1 - x0) / 2. - 0.3, (ridge - FLIGHT_DECK) / 2., half - 0.3),
                },
                colour: crate::doors::WARM,
            }));
    }
    super::park(
        s,
        &Berth {
            deck: FLIGHT_DECK,
            craft: &super::ENTERPRISE_AT,
        },
    );
}

/// The gabled shed abaft the island where the museum restores its aircraft.
fn restoration_shed(s: &mut Site) {
    let [x, z, l, w] = [-32.8, 6., 32., 17.];
    s.block(SHED, [x, z, l, w], FLIGHT_DECK, FLIGHT_DECK + 5.6);
    s.taper(
        CANVAS,
        [x, z, l + 0.6, w + 0.6],
        FLIGHT_DECK + 5.6,
        FLIGHT_DECK + 8.6,
        [l + 0.6, 0.3],
    );
    if s.near() {
        s.block(
            OPENING,
            [x - l / 2., z, 0.3, 9.],
            FLIGHT_DECK,
            FLIGHT_DECK + 4.8,
        );
    }
}
