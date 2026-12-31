//! Augustusburg at Brühl, the summer house of an archbishop of Cologne: three wings round a court of
//! honour, and a garden laid out in France's way, with pools, clipped hedges and scrolls of box. `+x` is the
//! court's open side, toward the east, and `+z` the garden.
use super::*;

const WALLS: Walls = Walls {
    wall: [236, 208, 140],
    trim: [226, 224, 214],
    roof: SLATE,
    pane: PANE,
};
const BOX: Colour = [70, 100, 58];
const FLOWERS: [Colour; 3] = [[196, 74, 84], [226, 190, 90], [158, 116, 176]];
const POOL: Colour = [92, 122, 130];

pub(super) fn palace(s: &mut Site) {
    // The middle of the model lies between the house and its garden.
    s.placed(Vec2::new(6., -62.), 0., house_and_garden);
}

fn house_and_garden(s: &mut Site) {
    let rows = [[1.6, 2.8], [6.6, 3.8], [12., 2.]];
    let wing = Range {
        walls: WALLS,
        plan: [0.; 4],
        foot: 0.,
        eaves: 15.6,
        ridge: 23.,
        top: Top::Mansard,
        rows: &rows,
        wide: 1.5,
        bay: 3.9,
        arched: false,
        dormers: true,
        chimneys: 4,
    };
    s.block(FLAGS, [17.5, 0., 35., 32.], 0., 0.62);
    Range {
        plan: [-8., 0., 16., 62.],
        ..wing
    }
    .build(s);
    for side in [-1., 1.] {
        Range {
            plan: [17.5, side * 23.5, 35., 15.],
            ..wing
        }
        .build(s);
        // A low gallery on arches runs from each side to the orangeries behind.
        Range {
            plan: [-44., side * 28., 56., 6.],
            eaves: 7.,
            ridge: 11.,
            top: Top::Hip,
            rows: &[[0.8, 4.8]],
            arched: true,
            dormers: false,
            chimneys: 0,
            ..wing
        }
        .build(s);
    }
    middle(s);
    gate(s);
    garden(s, s.phase == Some("laid-out"));
}

/// The middle of the main wing on the court side: a gable with the arms of the house of Bavaria.
fn middle(s: &mut Site) {
    let x = 0.4;
    s.block(WALLS.wall, [x, 0., 1.4, 15.], 0., 16.4);
    s.roof_end(WALLS.trim, x + 0.2, 7.5, [16.4, 21.], 1.2);
    for z in [-4.6, 0., 4.6] {
        s.light(
            DARK,
            Vec3::new(x + 0.7, 0.62, z),
            Vec2::X,
            [2.4, 4.4],
            false,
        );
        s.light(PANE, Vec3::new(x + 0.7, 6.6, z), Vec2::X, [2., 5.], false);
    }
    for z in [-6.9, -2.3, 2.3, 6.9] {
        s.block(WALLS.trim, [x + 0.8, z, 0.4, 0.8], 0.6, 16.);
    }
    s.medal(GOLD, Vec3::new(x + 0.94, 18., 0.), Vec2::X, 1.2);
}

/// The iron rail and its two stone posts, at the open side of the court.
fn gate(s: &mut Site) {
    for side in [-1., 1.] {
        s.block(WALLS.trim, [35., side * 3., 1.2, 1.2], 0., 4.4);
        s.block(WALLS.trim, [35., side * 9.6, 0.5, 12.], 0., 0.9);
        let n = s.steps(26, 9, 0);
        for i in 0..n {
            let z = side * (3.8 + 11.8 * i as f32 / n as f32);
            s.rod(DARK, Vec3::new(35., 0.9, z), Vec3::new(35., 3.2, z), 0.035);
        }
        if s.near() {
            let at = |z: f32| Vec3::new(35., 3., side * z);
            s.rod(GOLD, at(3.6), at(15.8), 0.05);
        }
    }
}

/// The terrace on the south, the two mirrored beds of scrolls with their four round pools, and the long
/// pool behind them.
fn garden(s: &mut Site, new: bool) {
    s.block(FLAGS, [13., 38., 66., 14.], 0., 1.2);
    s.stairs([13., 47., 24., 4.], 0., 1.2);
    s.block(GRAVEL, [13., 101., 84., 104.], 0., LOW);
    for side in [-1., 1.] {
        let x = 13. + side * 18.;
        for (z, r) in [(80., 5.6), (128., 5.6)] {
            pool(s, Vec2::new(x, z), r);
            s.rod(
                [214, 228, 236],
                Vec3::new(x, 1., z),
                Vec3::new(x, 5.4, z),
                0.09,
            );
        }
        bed(s, [x, 104., 28., 32.]);
        for z in [62., 143.] {
            for u in [-1., 1.] {
                s.block(TURF, [x + u * 9., z, 9., 14.], LOW, LOW + 0.1);
            }
        }
        // Lime trees in rows down both sides.
        for i in 0..s.steps(12, 9, 5) {
            let step = 100. / s.steps(12, 9, 5) as f32;
            let p = Vec2::new(13. + side * 47., 56. + step * i as f32);
            tree(s, p, if new { 7. } else { 14. }, i);
        }
    }
    // The mirror pool at the end.
    s.block(WALLS.trim, [13., 162., 46., 14.], 0., 1.);
    s.block(POOL, [13., 162., 44.6, 12.6], 1., 1.06);
}

fn pool(s: &mut Site, p: Vec2, r: f32) {
    let n = s.steps(24, 16, 8);
    s.post(WALLS.trim, p, &[(r, 0.), (r, 1.)], n);
    s.post(POOL, p, &[(r - 0.5, 1.), (r - 0.5, 1.06)], n);
}

/// One bed: a frame of box with flowers in its edge, and scrolls of box on coloured gravel.
fn bed(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    s.block([190, 150, 120], [x, z, l, w], LOW, LOW + 0.05);
    for side in [-1., 1.] {
        s.block(BOX, [x + side * 0.5 * l, z, 1.2, w], LOW, LOW + 0.5);
        s.block(BOX, [x, z + side * 0.5 * w, l, 1.2], LOW, LOW + 0.5);
        for i in 0..if s.near() { 8 } else { 0 } {
            let v = z + w * ((i as f32 + 0.5) / 8. - 0.5);
            let c = FLOWERS[i % 3];
            s.block(c, [x + side * (0.5 * l - 1.4), v, 0.9, 3.2], LOW, LOW + 0.4);
        }
    }
    // Four pairs of scrolls: each a curl of box that winds in on itself.
    let n = s.steps(18, 9, 0);
    for (sx, sz) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        for (cx, cz, r, start) in [(7., 9., 5., 0.), (9.6, 3., 2.6, 2.)] {
            let at = |k: usize| {
                let t = k as f32 / n as f32;
                let v = Vec2::from_angle(start + 8. * t) * r * (1. - 0.82 * t);
                let p = Vec2::new(cx, cz) + v;
                Vec2::new(x + sx * p.x, z + sz * p.y)
            };
            for k in 0..n {
                s.strip(BOX, [at(k), at(k + 1)], [LOW, LOW + 0.36], 0.55);
            }
        }
    }
}
