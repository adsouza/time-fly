//! The Barran temple at Marib, the "Throne of the Queen of Sheba": a house for the god Almaqah on a
//! high podium, with a stair and six tall pillars before it, over a walled court with a holy well.
//!
//! `+x` runs a little north of east, away from the door; the court lies to the west.
use super::*;

const LIMESTONE: Colour = [206, 186, 148];
const OLD: Colour = [188, 164, 126];
const SAND: Colour = [204, 176, 132];
/// The podium's middle and size, its height, and the pillars' line.
const PODIUM: [f32; 4] = [17., 0., 24., 25.];
const DECK: f32 = 3.8;
const FRONT: f32 = 7.6;

pub(super) fn temple(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let whole = stage == "temple";
    let c = if whole { LIMESTONE } else { OLD };
    s.block(SAND, [0., 0., 78., 64.], 0., LOW);
    podium(s, c);
    pillars(s, c, whole);
    house(s, c, whole);
    if stage == "sand" {
        // Dunes up to the pillars' waists.
        for (i, [x, z, r, h]) in [
            [-14., 6., 24., 3.4],
            [-10., -14., 19., 3.],
            [16., 10., 18., 6.2],
            [20., -9., 17., 5.6],
            [2., 20., 16., 3.6],
        ]
        .into_iter()
        .enumerate()
        {
            let line = [
                (r, 0.3),
                (0.72 * r, 0.42 * h),
                (0.36 * r, 0.86 * h),
                (0., h),
            ];
            let n = s.steps(18, 11, 7);
            s.post(SAND, Vec2::new(x, z + spread(i)), &line, n);
        }
        return;
    }
    court(s, c, whole);
}

/// Two terraces of smooth blocks, the upper a step in.
fn podium(s: &mut Site, c: Colour) {
    let [x, z, l, w] = PODIUM;
    s.block(c, PODIUM, 0., 2.1);
    s.block(c, [x, z, l - 0.8, w - 0.8], 2.1, DECK);
    s.climb(
        c,
        Vec3::new(FRONT - 9., LOW, 0.),
        Vec3::new(FRONT - 2.4, DECK, 0.),
        4.7,
        0.,
    );
}

/// Six pillars in a row, each one stone 8 m high with a small square top.
fn pillars(s: &mut Site, c: Colour, whole: bool) {
    for i in 0..6 {
        let z = 1.5 * (i as f32 - 2.5);
        let h = if whole || i != 1 { 8.2 } else { 2.3 };
        s.block(c, [FRONT, z, 0.87, 0.62], DECK, DECK + h);
        if h > 5. {
            s.block(c, [FRONT, z, 0.56, 0.4], DECK + h, DECK + h + 0.4);
        }
    }
    if whole {
        s.block(c, [FRONT, 0., 1.1, 9.], DECK + 8.6, DECK + 9.5);
    }
}

/// The god's hall behind the pillars, with an altar.
fn house(s: &mut Site, c: Colour, whole: bool) {
    let at = [19.4, 0., 16., 17.];
    if whole {
        let door = [[3.4, 5.2], [0., 0.], [0., 0.], [0., 0.]];
        s.room(c, at, 1.2, [DECK, DECK + 7.4], door);
        s.block(c, [19.4, 0., 16.6, 17.6], DECK + 7.4, DECK + 8.1);
        s.block(TIMBER, [19.4, 0., 13.6, 14.6], DECK + 6.9, DECK + 7.4);
    } else {
        let door = [[3.4, 0.], [0., 0.], [0., 0.], [0., 0.]];
        s.room(c, at, 1.2, [DECK, DECK + 1.1], door);
        s.block(c, [26., 5., 1.4, 5.], DECK + 1.1, DECK + 2.2);
    }
    s.block(c, [24., 0., 1.6, 2.6], DECK, DECK + 1.2);
}

/// The walled court with its well, its porch and the stone seats of the pilgrims.
fn court(s: &mut Site, c: Colour, whole: bool) {
    let at = [-15., 0., 37., 37.];
    let high = if whole { 5. } else { 3. };
    s.block(FLAGS, at, 0., LOW + 0.12);
    let doors = [[0., 0.], [7., high], [3., 3.6_f32.min(high)], [0., 0.]];
    s.room(c, at, 1.1, [0., high], doors);
    if whole {
        s.block(TIMBER, [-30.6, 0., 5., 34.6], 3.7, 4.2);
        s.block(TIMBER, [-13., 15.6, 30., 4.4], 3.7, 4.2);
        s.block(TIMBER, [-13., -15.6, 30., 4.4], 3.7, 4.2);
    }
    let up = if whole { 3.7 } else { 2.2 };
    for i in 0..s.steps(9, 9, 5) {
        let t = i as f32 / (s.steps(9, 9, 5) - 1) as f32 - 0.5;
        s.block(c, [-28.2, 32. * t, 0.6, 0.6], 0., up);
        for z in [-13.4, 13.4] {
            let long = if whole || i % 3 != 1 { up } else { 1. };
            s.block(c, [-13. + 28. * t, z, 0.6, 0.6], 0., long);
        }
    }
    // The well, and a basin on its pedestal.
    let p = Vec2::new(-15., 0.);
    s.room(c, [p.x, p.y, 4.4, 4.4], 0.6, [0., 1.7], [[0., 0.]; 4]);
    s.block([52, 74, 70], [p.x, p.y, 3.4, 3.4], 0., LOW + 0.3);
    s.block(c, [-15., 7.6, 1.2, 1.2], 0., 1.6);
    s.block(c, [-15., 7.6, 2., 2.], 1.6, 2.1);
    for z in [-9., 9.] {
        s.block(c, [-7., z, 5., 1.1], 0., 1.3);
    }
}
