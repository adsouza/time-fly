//! The Lacerda lift. Salvador's in two halves, one on top of a cliff and one at the bottom, and this is the
//! quick way. `-x` is the harbour.
use super::*;

const CREAM: Colour = [240, 226, 188];
const BRICK: Colour = [180, 112, 84];
const HALF: Vec2 = Vec2::new(62., 40.);
const TOP: f32 = 58.;

fn cliff(p: Vec2) -> f32 {
    let ease = |t: f32| t.clamp(0., 1.);
    let edge = ease((HALF.x - 1. - p.x) / 14.).min(ease((HALF.y - 1. - p.y.abs()) / 13.));
    let up = ease((p.x + 4. + 2.6 * (0.21 * p.y).sin()) / 24.);
    TOP * up * edge
}

pub(super) fn lift(s: &mut Site) {
    let now = s.phase != Some("water");
    s.land(HALF, [62, 40], cliff, |p, steep| {
        let h = cliff(p);
        Some(if h < 0.4 {
            [176, 170, 158]
        } else if h > 0.97 * TOP {
            PAVING
        } else if steep > 2. && (0.6 * p.y).sin() > 0.1 {
            [142, 112, 88]
        } else {
            [76, 122, 70]
        })
    });
    s.heap(HALF, 4., cliff);
    let [wall, trim] = if now {
        [CREAM, tone(CREAM, -30)]
    } else {
        [BRICK, tone(BRICK, 34)]
    };
    // The low tower stands clear of the cliff, and there's a bridge from the top of it.
    let p = Vec2::new(-22., 0.);
    let high = if now { 72. } else { 63. };
    s.block(wall, [p.x, p.y, 9., 9.], 0., high);
    s.block(wall, [p.x - 5., p.y, 20., 14.], 0., 7.);
    s.block(trim, [p.x - 5., p.y, 21., 15.], 6.8, 7.6);
    for side in [-1., 1.] {
        for k in [-1., 1.] {
            s.block(trim, [p.x + 4.5 * k, 4.5 * side, 1.5, 1.5], 7., high + 0.4);
        }
    }
    let mut y = 11.;
    while y < high - 7. {
        for v in SIDES {
            if now {
                s.light(PANE, point(p + 4.53 * v, y), v, [2.6, 3.8], false);
            } else {
                s.light(DARK, point(p + 4.53 * v, y), v, [1.4, 2.4], false);
            }
        }
        y += 6.;
    }
    let deck = TOP + 0.3;
    if now {
        // 1930: corners off, everything smooth, and a crown.
        s.block(wall, [p.x, p.y, 10.6, 10.6], deck - 1., high - 5.);
        s.block(trim, [p.x, p.y, 11.4, 11.4], high - 5.4, high - 4.4);
        s.block(wall, [p.x, p.y, 7., 7.], high, high + 3.);
        for v in SIDES {
            s.block(
                trim,
                [p.x + 5.5 * v.x, p.y + 5.5 * v.y, 2.4, 2.4],
                7.,
                high - 3.,
            );
            s.light(PANE, point(p + 5.33 * v, deck + 1.4), v, [6., 3.4], false);
        }
    } else {
        s.hipped(TILES, [p.x, p.y, 10.6, 10.6], [high - 0.1, high + 4.]);
        for v in SIDES {
            s.light(PANE, point(p + 4.53 * v, deck + 1.), v, [3.4, 2.6], false);
        }
    }
    // The bridge.
    let [a, b] = [-17., 26.];
    s.block(wall, [0.5 * (a + b), 0., b - a, 6.4], deck - 1.4, deck);
    for side in [-1., 1.] {
        s.block(
            wall,
            [0.5 * (a + b), 3.1 * side, b - a, 0.3],
            deck,
            deck + 1.2,
        );
        if now {
            s.block(wall, [0.5 * (a + b), 0., b - a, 7.], deck + 4.2, deck + 5.);
            for i in 0..8 {
                s.block(
                    wall,
                    [a + 2. + 5.4 * i as f32, 3.1 * side, 0.6, 0.5],
                    deck,
                    deck + 4.3,
                );
            }
        }
        s.beam(
            trim,
            Vec3::new(a, deck - 13., 2.4 * side),
            Vec3::new(4., deck - 1.6, 2.4 * side),
            0.6,
        );
    }
    s.block(wall, [31., 0., 12., 13.], TOP - 1., TOP + 7.);
    s.block(trim, [31., 0., 12.8, 13.8], TOP + 6.6, TOP + 7.3);
    s.light(
        DARK,
        Vec3::new(37.04, TOP + 0.3, 0.),
        Vec2::X,
        [5., 4.4],
        false,
    );
    s.light(
        DARK,
        Vec3::new(-37.04, 0.4, 0.),
        Vec2::NEG_X,
        [6., 4.4],
        false,
    );
    for z in [-4.6, 4.6] {
        s.light(
            PANE,
            Vec3::new(-37.04, 1.2, z),
            Vec2::NEG_X,
            [2., 3.],
            false,
        );
    }
    if !now {
        for z in [-22., 22.] {
            s.placed(Vec2::new(-54., z), 1.4, |s| boat(s, 8., 0.4));
        }
    }
    folk(
        s,
        &[
            (-42., 2.),
            (-43., 3.),
            (-44., -5.),
            (-46., 9.),
            (-41., -11.),
            (-40., 6.),
        ],
        0.,
    );
    folk(
        s,
        &[(41., 1.), (42., 2.), (40., -7.), (43., 9.), (4., 1.)],
        TOP + 0.3,
    );
}
