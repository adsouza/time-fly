//! Erik-Anders, a farm in Hälsingland. The farmers made money from linen and wood, and spent it on a house
//! with a painted room for parties. They could have one party and then it was a very big cupboard. `+x`
//! runs along the house.
use super::*;

const OCHRE: Colour = [222, 184, 108];

pub(super) fn farm(s: &mut Site) {
    let red = s.phase == Some("red");
    house(s, red);
    if red {
        barn(s);
    } else {
        // Two low houses where the great barn is now.
        for (x, l) in [(17., 14.), (33., 12.)] {
            shed(s, [x, -1., l, 8.], 3.4, false);
        }
    }
    s.placed(Vec2::new(-31., -7.), 0.5 * PI, |s| {
        shed(s, [0., 0., 30., 10.], 4.6, red)
    });
    shed(s, [-16., 18., 14., 10.], 4.8, red);
    // The place is a yard in the middle, so that everybody could see who was late.
    s.block([192, 172, 136], [-4., 1., 30., 22.], 0., 0.63);
    for (i, (x, z)) in [
        (-46., 22.),
        (18., 28.),
        (46., 22.),
        (-12., -36.),
        (26., -32.),
        (-48., -34.),
    ]
    .into_iter()
    .enumerate()
    {
        tree(s, Vec2::new(x, z), 11. + (i % 3) as f32, i);
    }
    // Hay on long fences, or flax if it's the right month.
    for i in 0..4 {
        let z = 36. + 5. * i as f32;
        s.block([206, 184, 112], [4., z, 34., 1.2], 0.9, 2.4);
        for x in [-12., -4., 4., 12., 20.] {
            s.block(LOG, [x, z, 0.24, 0.24], 0., 2.8);
        }
    }
    folk(
        s,
        &[(-2., 0.), (-3.4, 1.), (6., 4.), (-12., 6.), (2., 30.)],
        0.63,
    );
    if !red {
        s.block(LOG, [8., 8., 4., 1.8], 1., 1.8);
        for x in [7., 9.] {
            for z in [7., 9.] {
                s.post(
                    OAK,
                    Vec2::new(x, z),
                    &[(0.1, 0.4), (0.7, 0.62), (0.7, 0.8), (0., 0.9)],
                    8,
                );
            }
        }
    }
}

fn house(s: &mut Site, red: bool) {
    let c = [2., -18., 14.6, 9.6];
    s.block(STONE, [2., -18., 15., 10.], 0., 1.);
    let paint = if red { FALU } else { OCHRE };
    cottage(s, [paint, TILES], c, [7.6, 11.8]);
    glaze(s, Some(WHITE), c, &[1.8, 4.8], [1., 1.6, 2.9]);
    // The door has no porch, though everybody else's has.
    s.square_pane(WHITE, Vec3::new(2., 0.8, -13.1), Vec2::Y, [2.6, 3.4]);
    s.square_pane(
        [74, 112, 104],
        Vec3::new(2., 0.8, -13.04),
        Vec2::Y,
        [1.8, 2.7],
    );
    s.block(STONE, [2., -12.4, 3.4, 1.6], 0., 0.8);
    for x in [-1.6, 5.6] {
        chimney(s, WHITE, Vec2::new(x, -18.), [10.4, 13.6]);
    }
}

/// A long house of logs for hay, sheep or bread.
fn shed(s: &mut Site, c: [f32; 4], h: f32, red: bool) {
    let paint = if red { FALU } else { LOG };
    let roof = if red { TILES } else { SHAKES };
    cottage(s, [paint, roof], c, [h, h + 0.42 * c[3]]);
    let [x, z, l, w] = c;
    for side in [-1., 1.] {
        for t in [-0.28, 0.24] {
            s.square_pane(
                OAK,
                Vec3::new(x + t * l, 0.7, z + side * (0.5 * w + 0.04)),
                Vec2::new(0., side),
                [2.2, 2.6],
            );
        }
    }
}

/// The one great barn that took the place of all the little ones, with a bridge for driving in upstairs.
fn barn(s: &mut Site) {
    shed(s, [22., 5., 34., 12.], 6.4, true);
    s.block(FALU, [31., -7., 11., 14.], 0., 6.4);
    s.ridged(TILES, [31., -7., 11.8, 15.], 6.4, 5.);
    s.gabled(FALU, [31., -7., 11., 14.], [6.3, 11.2]);
    s.taper(STONE, [12., 14.6, 5., 8.], 0., 3.4, [4.4, 0.6]);
    s.square_pane(OAK, Vec3::new(12., 3.3, 11.06), Vec2::Y, [3., 3.]);
}
