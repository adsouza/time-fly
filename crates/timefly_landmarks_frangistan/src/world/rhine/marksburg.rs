//! The Marksburg, on a steep cone of slate over the Rhine: the one castle on this reach of the river that
//! was never taken and never pulled down. `+x` is east and `+z` is south; the river lies to the west.
use super::*;

const RUBBLE: Colour = [172, 158, 136];
const WASH: Colour = [228, 218, 196];
const WALLS: Walls = Walls {
    wall: WASH,
    trim: RUBBLE,
    roof: SLATE,
    pane: PANE,
};

/// The three corners of the inner ward, clockwise from the north.
const WARD: [Vec2; 4] = [
    Vec2::new(-6., -27.),
    Vec2::new(13., -20.),
    Vec2::new(9., 24.),
    Vec2::new(-13., 22.),
];

pub(super) fn castle(s: &mut Site) {
    let gothic = s.phase != Some("keep");
    let palas = matches!(s.phase, Some("hall" | "guns"));
    s.with_finish(Finish::Plaster, |s| {
        s.polygon(RUBBLE, &WARD, 0., 0.62);
        for i in 0..4 {
            let line = [WARD[i], WARD[(i + 1) % 4]];
            s.strip(RUBBLE, line, [0., 8.], 1.8);
            s.merlons(RUBBLE, line, 8., 2.1, [1.2, 1.3, 0.8]);
        }
        keep(s);
        // The old hall of the lords, on the north side.
        s.block(WASH, [2., -16., 18., 9.], 0., 13.);
        steps_roof(s, [2., -16., 18., 9.], [13., 20.]);
        for x in [-4., 0., 4., 8.] {
            for (y, out) in [(3., Vec2::NEG_Y), (8.4, Vec2::NEG_Y), (8.4, Vec2::Y)] {
                s.light(
                    PANE,
                    Vec3::new(x, y, -16. + 4.5 * out.y),
                    out,
                    [1.3, 2.4],
                    false,
                );
            }
        }
        if gothic {
            chapel(s);
        }
        if palas {
            palace(s);
            outworks(s);
        }
        if s.phase == Some("guns") {
            battery(s);
        }
    });
}

fn steps_roof(s: &mut Site, plan: [f32; 4], [lo, hi]: [f32; 2]) {
    let [x, z, l, w] = plan;
    if l >= w {
        s.ridged(SLATE, [x, z, l + 0.7, w + 0.7], lo, hi - lo);
    } else {
        s.gabled(SLATE, [x, z, l + 0.7, w + 0.7], [lo, hi]);
    }
}

/// The keep in the middle: a square tower, and on top of it a thin round one, like the churn that butter
/// was made in.
fn keep(s: &mut Site) {
    let p = Vec2::new(-1., 0.);
    s.block(WASH, [p.x, p.y, 6.4, 6.4], 0., 20.);
    for i in 0..if s.near() { 3 } else { 0 } {
        for side in [-1., 1.] {
            let at = Vec3::new(p.x, 5. + 5. * i as f32, side * 3.2);
            s.light(DARK, at, Vec2::new(0., side), [0.5, 1.5], false);
        }
    }
    // Corbels, a parapet, and a round turret at each corner.
    s.block(RUBBLE, [p.x, p.y, 7.6, 7.6], 19., 22.);
    s.teeth(RUBBLE, [p.x, p.y, 7.6, 7.6], 22., 1.2);
    let n = s.steps(16, 10, 6);
    s.post(WASH, p, &[(2., 20.), (2., 34.)], n);
    s.post(RUBBLE, p, &[(2., 33.4), (2.4, 34.), (2.4, 35.4)], n);
    s.steep(SLATE, p, [2.2, 35.4, 39.], n);
}

/// The Gothic hall along the east wall, with its great kitchen under it.
fn palace(s: &mut Site) {
    let plan = [9., 3., 8.6, 28.];
    s.block(WASH, plan, 0., 12.);
    steps_roof(s, plan, [12., 20.]);
    for i in 0..6 {
        let z = -8.6 + 4.6 * i as f32;
        for y in [3., 7.8] {
            s.light(PANE, Vec3::new(13.3, y, z), Vec2::X, [1.4, 2.2], y > 7.);
            s.light(PANE, Vec3::new(4.7, y, z), Vec2::NEG_X, [1.4, 2.2], y > 7.);
        }
    }
    for z in [-5., 9.] {
        s.block(RUBBLE, [9., z, 1.3, 1.6], 16., 22.);
    }
    // Rooms of timber hang out over the court.
    s.block(WASH, [4.2, 12., 2., 7.], 7., 12.);
    timbers(s, Vec3::new(3.2, 7., 12.), Vec2::NEG_X, [7., 5.]);
}

/// The chapel tower of 1372 at the south end, five floors of it.
fn chapel(s: &mut Site) {
    let p = Vec2::new(-5., 19.);
    s.post(WASH, p, &[(5.6, 0.), (5.6, 19.)], 8);
    s.steep(SLATE, p, [6.1, 19., 28.], 8);
    for i in 0..8 {
        let v = Vec2::from_angle(PI * (i as f32 + 0.5) / 4.);
        let far = 5.6 * (PI / 8.).cos();
        if v.y > 0. {
            s.light(PANE, point(p + v * far, 8.), v, [1.3, 4.], true);
        }
        s.light(PANE, point(p + v * far, 14.8), v, [0.9, 1.7], false);
    }
}

/// The outer wards that were built against guns: a ring of low walls with round towers, a gate house
/// half of timber.
fn outworks(s: &mut Site) {
    let ring = [
        Vec2::new(-36., -29.),
        Vec2::new(12., -33.),
        Vec2::new(19., 0.),
        Vec2::new(14., 30.),
        Vec2::new(-14., 30.),
        Vec2::new(-28., -2.),
    ];
    for i in 0..6 {
        let line = [ring[i], ring[(i + 1) % 6]];
        s.strip(RUBBLE, line, [0., 5.4], 1.6);
        s.merlons(RUBBLE, line, 5.4, 2.4, [1.5, 1.2, 0.8]);
        let n = s.steps(14, 10, 6);
        s.post(RUBBLE, ring[i], &[(3.6, 0.), (3.2, 7.6)], n);
        s.steep(SLATE, ring[i], [3.6, 7.6, 12.], n);
    }
    // The way in from the north climbs through three gates.
    house(s, WALLS, [-16., -31., 12., 6.], [8., 13.]);
    s.light(
        DARK,
        Vec3::new(-16., 0.2, -34.02),
        Vec2::NEG_Y,
        [3., 4.2],
        false,
    );
    timbers(s, Vec3::new(-16., 4.8, -34.), Vec2::NEG_Y, [11.6, 3.]);
}

/// The great battery, which looks down on the river.
fn battery(s: &mut Site) {
    s.block(WASH, [-17.5, -4., 5., 18.], 0., 7.);
    s.taper(SLATE, [-17.5, -4., 5.6, 18.6], 7., 10.4, [0.3, 18.]);
    for i in 0..4 {
        let at = Vec3::new(-20., 2.6, -10. + 4. * i as f32);
        s.light(DARK, at, Vec2::NEG_X, [1.8, 1.7], false);
    }
}
