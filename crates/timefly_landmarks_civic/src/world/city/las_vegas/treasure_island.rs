//! Treasure Island (1993): three wings over a pirate village, and Sirens' Cove before it with a
//! ship at anchor (<https://en.wikipedia.org/wiki/Treasure_Island_Hotel_and_Casino>).
use super::plans::{Plan, Windows};
use super::*;

const PEACH: Colour = [222, 190, 160];
const CORAL: Colour = [186, 112, 84];
const TIMBER: Colour = [96, 66, 44];
const CANVAS: Colour = [226, 216, 192];
const WINDOWS: Windows = Windows {
    pane: [110, 84, 66],
    storey: 3.1,
    bay: 4.1,
    share: [0.72, 0.52],
};

/// A ship of three masts, `long` metres of hull, her bow to the south.
fn ship(s: &mut Site, [x, z]: [f32; 2], long: f32) {
    let hull = |half: f32, l: f32| {
        [
            (0., 0.5),
            (0.62, 0.34),
            (1., 0.1),
            (1., -0.34),
            (0.76, -0.5),
            (-0.76, -0.5),
            (-1., -0.34),
            (-1., 0.1),
            (-0.62, 0.34),
        ]
        .map(|(u, v)| Vec2::new(x + u * half, z + v * l))
    };
    prism(s.m.part(TIMBER), &hull(3.4, long), 0.3, 3.4, false);
    prism(s.m.part(CORAL), &hull(3.7, long * 1.02), 3.4, 4.4, true);
    s.block(TIMBER, [x, z - 0.38 * long, 6., 0.22 * long], 3., 7.2);
    s.block(TIMBER, [x, z + 0.3 * long, 3.6, 0.14 * long], 3., 5.6);
    let bow = Vec3::new(x, 5., z + 0.46 * long);
    s.rod(TIMBER, bow, bow + Vec3::new(0., 3.4, 0.24 * long), 0.16);
    for (at, high) in [(0.24, 21.), (-0.04, 25.), (-0.3, 18.)] {
        let mast = z + at * long;
        s.rod(
            TIMBER,
            Vec3::new(x, 3., mast),
            Vec3::new(x, high, mast),
            0.26,
        );
        if !s.near() {
            continue;
        }
        for (k, wide) in [(0.36, 10.), (0.62, 8.), (0.84, 5.6)] {
            let y = 3. + (high - 3.) * k;
            s.rod(
                TIMBER,
                Vec3::new(x - 0.5 * wide, y, mast),
                Vec3::new(x + 0.5 * wide, y, mast),
                0.13,
            );
            // Her sails are furled on the yards.
            s.block(CANVAS, [x, mast, 0.86 * wide, 0.7], y - 0.75, y - 0.1);
        }
    }
}

pub(super) fn build(s: &mut Site) {
    let plan = Plan::of("treasure-island");
    let podium = plan.rings("podium").collect::<Vec<_>>();
    for ring in &podium {
        s.raised(PEACH, ring, [0., 14.]);
    }
    let tower = plan.ring("tower");
    s.tower_on(PEACH, &tower, [0., 104.], WINDOWS);
    s.raised(CORAL, &tower, [104., 112.]);
    if s.near() {
        s.cornice_on(CORAL, &podium, [13., 14.8], 0.7);
        for y in [22., 88., 103.4, 111.2] {
            s.band_on(CORAL, &tower, [y, y + 1.2], 0.8);
        }
    }
    let cove = [
        [84., -36.],
        [98., -58.],
        [116., -56.],
        [118., -30.],
        [112., 4.],
        [100., 34.],
        [90., 26.],
        [80., 0.],
    ]
    .map(Vec2::from);
    s.lake_on(WATER, &cove, 0.62);
    ship(s, [101., -14.], 34.);
}
