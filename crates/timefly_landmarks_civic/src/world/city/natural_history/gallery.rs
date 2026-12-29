//! The dinosaurs on the fourth floor of the southeast wing, and the shaft that climbs to them
//! from the foyer.
use super::*;

const WHITE: Colour = [172, 170, 162];
const FLOORING: Colour = [120, 104, 86];
const BASE: Colour = [92, 90, 86];
/// The way in from the shaft: its sides and its head.
const WAY: &[[f32; 3]] = &[[66., 70., 19.4]];

const HALL: Hall = Hall {
    wing: [25.6, 76., 57., 77.7],
    hall: [26.6, 73., 58., 76.7],
    y: [UPPER, 22.6],
    top: EAVES,
    ways: [&[], &[], WAY, &[]],
    foot: UPPER,
    stone: GRANITE,
    lining: WHITE,
    paving: FLOORING,
};

pub(super) fn draw(s: &mut Site, age: Age) {
    shaft(&mut s.m);
    HALL.build(&mut s.m);
    let [x0, x1, z0, z1] = HALL.hall;
    let (mid_x, mid_z) = ((x0 + x1) / 2., (z0 + z1) / 2.);
    // Daylight stands in the tall windows, and a cornice runs round.
    for (z, out) in [(z0, 1.), (z1, -1.)] {
        let wall = Wall::new([mid_x, z], [0., out], s.lod);
        for u in crate::world::facade::bays(x1 - x0, 9) {
            let o = Opening::new(u, 2.4, UPPER + 1.6, UPPER + 5.4, Head::Round);
            wall.pane(s.m.part([150, 168, 178]), o, 0.03);
            if s.full() {
                wall.frame(s.m.part(WOOD), o, 0.18, 0.12);
                for x in [-0.4, 0.4] {
                    let at = [u + x - 0.04, u + x + 0.04];
                    wall.rib(s.m.part(WOOD), at, [o.lo, o.hi - 0.7], 0.07);
                }
            }
        }
        wall.rib(s.m.part(WOOD), [x0 - mid_x, x1 - mid_x], [22.2, 22.5], 0.3);
    }
    let floor = UPPER + 0.45;
    let mut plinth = |ends: [f32; 4]| s.block(BASE, rect(ends), UPPER, floor);
    plinth([33., 44.5, 60.2, 64.4]);
    plinth([47., 70.5, 64.6, 70.6]);
    plinth([33.5, 43.5, 71.2, 75.2]);
    // The museum lowered its Tyrannosaurus to a stalking pose in the 1990s.
    let hunter = Stand::new(v(39., floor, 62.3), 0., 0.98);
    creatures::hunter(s, hunter, age < Age::Now);
    creatures::walking(s, Stand::new(v(58.6, floor, 67.6), PI, 1.08));
    creatures::triceratops(s, Stand::new(v(38.6, floor, 73.2), PI, 1.05));
    for (at, size) in [
        (v(38., 18., 62.3), v(9.6, 5., 1.6)),
        (v(58.6, 18.4, 67.6), v(8., 6., 2.6)),
        (v(68., 19., 67.6), v(8., 2.4, 1.)),
        (v(49.6, 19.6, 67.6), v(8., 2., 1.)),
        (v(38.6, 17.4, 73.2), v(6.4, 3.4, 1.9)),
    ] {
        s.m.collide(at, size);
    }
    let room = HALL.room();
    for x in [32., 44.5, 57., 68.] {
        for z in [mid_z - 5.4, mid_z + 5.4] {
            s.m.light_in(Vec3::new(0.6, 0.56, 0.48), v(x, 21.6, z), 10., room);
        }
    }
}

/// The stairwell beside the foyer, its flights left out so that the fly can climb it.
fn shaft(m: &mut Model) {
    let [x0, x1, z0, z1] = [15.6, 25.6, 57., 84.];
    let [a0, a1, b0, b1] = [16.4, 24.8, 60., 76.];
    let top = 22.6;
    solid_box(m, GRANITE, v(x0, 0., z0), v(x1, LEVEL, z1));
    solid_box(m, GRANITE, v(x0, top, z0), v(x1, 24., z1));
    for y in [[LEVEL, UPPER], [UPPER, top]] {
        for across in [[z0, b0], [b1, z1]] {
            wall(m, WHITE, true, [x0, x1], across, y, &[]);
        }
        let (west, east): (&[[f32; 3]], &[[f32; 3]]) = if y[0] == LEVEL {
            (&[[66., 70., 9.]], &[])
        } else {
            (&[], WAY)
        };
        wall(m, WHITE, false, [b0, b1], [x0, a0], y, west);
        wall(m, WHITE, false, [b0, b1], [a1, x1], y, east);
    }
    deco_box(
        m,
        FLOORING,
        v(a0, LEVEL - 0.02, b0),
        v(a1, LEVEL + 0.02, b1),
    );
    // Landings at two ends mark the floors between, clear of the middle.
    for y in [8.4, 11.9] {
        for (z0, z1) in [(b0, b0 + 3.), (b1 - 3., b1)] {
            solid_box(m, WHITE, v(a0, y - 0.3, z0), v(a1, y, z1));
            let z = if z0 == b0 { z1 } else { z0 };
            solid_box(m, BRONZE, v(a0, y, z - 0.05), v(a1, y + 1., z + 0.05));
        }
    }
    let room = [
        v(a0 - 0.1, LEVEL - 0.1, b0 - 0.1),
        v(a1 + 0.1, top + 0.1, b1 + 0.1),
    ];
    for y in [10., 20.4] {
        let at = v(20.6, y, 68.);
        m.light_in(Vec3::new(0.52, 0.5, 0.44), at, 11., room);
    }
}
