//! The Dutch square of Melaka: the Stadthuys, where the governors lived, and Christ Church beside
//! it. `+x` runs east along the Stadthuys' front, and the square lies on its `-z` side, north.
use super::*;

/// The front of the Stadthuys, and the church's plan. Places are measured from the model's middle.
const FRONT: f32 = -17.6;
const CHURCH: [f32; 4] = [12.6, -32., 26., 15.8];

pub(super) fn square(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let red = matches!(phase, "red" | "now");
    let wall: Colour = if red { [176, 72, 54] } else { [230, 220, 200] };
    let trim: Colour = if red {
        [232, 224, 208]
    } else {
        [196, 184, 162]
    };
    s.block(PATH, [0., 0., 116., 84.], 0., LOW);
    s.block(TURF, [2., 22., 30., 32.], 0.3, 0.8);
    stadthuys(s, wall, trim);
    if phase != "first" {
        church(s, wall, trim, red);
    }
    if red {
        clock(s, wall, trim);
        fountain(s, trim);
    }
    for i in 0..s.steps(9, 7, 4) {
        let p = Vec2::new(
            -6. + 3. * (i % 3) as f32 + 20. * (i / 3) as f32,
            31. + 3. * spread(i),
        );
        s.tree(p, 0.5, if i == 0 { 13. } else { 6. + 6. * spread(i * 5) });
    }
}

/// Thick walls, heavy doors and rows of louvred windows, in a long front and two wings that run
/// back up the hill.
fn stadthuys(s: &mut Site, wall: Colour, trim: Colour) {
    let blocks = [
        ([-29.6, FRONT + 9.2, 52.8, 18.4], 9.6),
        ([26.8, FRONT + 6.6, 60., 13.2], 8.),
        ([-48.8, 19., 12., 37.], 8.4),
        ([-25.6, 18., 9.6, 36.], 7.6),
    ];
    for (i, (at, h)) in blocks.into_iter().enumerate() {
        let [x, z, l, w] = at;
        s.block(wall, at, 0., h);
        s.block(trim, [x, z, l + 0.4, w + 0.4], h, h + 0.4);
        s.four_slopes(TILE, [x, z, l + 1.2, w + 1.2], h + 0.58, 0.34 * l.min(w));
        if i < 2 {
            let n = s.steps(if i == 0 { 13 } else { 14 }, 8, 0);
            let ends = [-0.5, 0.5].map(|k| Vec2::new(x + k * l, z - 0.5 * w));
            for y in [1.8, 0.5 * h + 1.2] {
                s.openings(trim, ends, Vec2::NEG_Y, n, y - 0.2, [1.7, 2.3]);
                s.openings(SHUTTER, ends, Vec2::NEG_Y * 1.6, n, y, [1.2, 1.9]);
            }
        } else {
            let ends = [-0.5, 0.5].map(|k| Vec2::new(x - 0.5 * l, z + k * w));
            s.openings(
                SHUTTER,
                ends,
                Vec2::NEG_X,
                s.steps(9, 5, 0),
                4.6,
                [1.2, 1.9],
            );
        }
    }
    // The great door, up a double stair, under a small gable.
    let x = -29.6;
    s.block(trim, [x, FRONT - 0.7, 5., 1.6], 0., 7.);
    s.block(DARK, [x, FRONT - 1.52, 2.2, 0.14], 1.6, 4.8);
    s.placed(Vec2::new(x, FRONT - 0.7), 0.5 * PI, |s| {
        s.gable(TILE, [0., 0., 2.2, 5.6], 7., 1.8)
    });
    for side in [-1., 1.] {
        let (a, b) = (
            Vec3::new(x + side * 6., LOW, FRONT - 2.6),
            Vec3::new(x + side * 1.6, 1.6, FRONT - 2.6),
        );
        s.climb(STONE, a, b, 1.8, 0.4);
    }
    s.block(STONE, [x, FRONT - 2.6, 3.4, 2.2], 0.4, 1.6);
}

const SHUTTER: Colour = [104, 70, 56];

/// A plain hall under one steep roof, its gable stepping up to a small belfry.
fn church(s: &mut Site, wall: Colour, trim: Colour, red: bool) {
    let [x, z, l, w] = CHURCH;
    let high = 9.6;
    s.room(
        wall,
        [x, z, l, w],
        0.9,
        [0., high],
        [[2.4, 4.4], [0., 0.], [0., 0.], [0., 0.]],
    );
    s.block(PATH, [x, z, l - 1.6, w - 1.6], 0.4, 0.9);
    s.gable(TILE, [x, z, l + 0.6, w + 1.], high, 6.4);
    // Great beams, each from one tree, cross the hall with nothing under them.
    for i in 0..s.steps(9, 5, 2) {
        let u = x + (l - 5.) * ((i as f32 + 0.5) / s.steps(9, 5, 2) as f32 - 0.5);
        s.block(TIMBER, [u, z, 0.4, w - 1.8], high - 0.6, high - 0.1);
    }
    for i in 0..s.steps(6, 4, 1) {
        for side in [-1., 1.] {
            s.block(
                TIMBER,
                [x + 9. - 2.4 * i as f32, z + 3.4 * side, 0.7, 4.4],
                0.9,
                1.7,
            );
        }
    }
    s.m.light(
        Vec3::new(x, 6.4, z),
        16.,
        [
            Vec3::new(x - 12., 0.6, z - 7.),
            Vec3::new(x + 12., high + 5., z + 7.),
        ],
    );
    let face = x - 0.5 * l;
    let steps = [
        (w + 1.4, 10.2),
        (0.82 * w, 12.4),
        (0.56 * w, 14.6),
        (0.3 * w, 16.8),
    ];
    let mut lo = high - 0.2;
    for (wide, y) in steps {
        s.block(wall, [face - 0.2, z, 1.2, wide], lo, y);
        s.block(trim, [face - 0.2, z, 1.5, wide + 0.3], y, y + 0.3);
        lo = y;
    }
    for side in [-1., 1.] {
        s.block(wall, [face - 0.2, z + 1.3 * side, 1.2, 0.8], 17., 19.);
    }
    s.block(wall, [face - 0.2, z, 1.2, 3.4], 19., 19.7);
    s.post(
        [150, 120, 70],
        Vec2::new(face - 0.2, z),
        &[(0.5, 17.7), (0.3, 18.5), (0., 18.8)],
        8,
    );
    let cross: Colour = trim;
    s.block(cross, [face - 0.2, z, 0.22, 0.22], 19.7, 21.6);
    s.block(cross, [face - 0.2, z, 0.22, 1.2], 20.7, 20.95);
    for side in [-1., 1.] {
        let ends = [-0.5, 0.5].map(|k| Vec2::new(x + k * l, z + side * 0.5 * w));
        let tall = if red { [1.5, 3.4] } else { [2.2, 5.] };
        s.openings(DARK, ends, Vec2::Y * side, s.steps(5, 5, 0), 3., tall);
    }
    if red {
        // The British added the porch.
        s.block(wall, [face - 2.6, z, 4., 6.4], 5.2, 6.2);
        for side in [-1., 1.] {
            s.block(wall, [face - 4., z + 2.6 * side, 1.1, 1.1], 0., 5.2);
        }
        s.gable(TILE, [face - 2.6, z, 4.2, 6.8], 6.2, 1.8);
    }
}

/// The clock tower that a merchant's family gave in 1886.
fn clock(s: &mut Site, wall: Colour, trim: Colour) {
    let p = Vec2::new(-27., -31.);
    s.block(wall, [p.x, p.y, 3.6, 3.6], 0., 4.4);
    s.block(trim, [p.x, p.y, 4., 4.], 4.4, 4.7);
    s.block(wall, [p.x, p.y, 3., 3.], 4.7, 9.8);
    for k in 0..4 {
        let way = radial(k, 4);
        let q = p + way * 1.52;
        let across = way.perp().abs() * 1.5 + way.abs() * 0.12;
        s.block(LIME, [q.x, q.y, across.x, across.y], 7.4, 8.9);
        let slit = way.perp().abs() * 0.7 + way.abs() * 0.12;
        s.block(DARK, [q.x, q.y, slit.x, slit.y], 5.2, 6.8);
    }
    s.block(trim, [p.x, p.y, 3.6, 3.6], 9.8, 10.1);
    s.four_slopes(TILE, [p.x, p.y, 3.8, 3.8], 10.3, 1.9);
}

/// The marble fountain for a queen's jubilee.
fn fountain(s: &mut Site, c: Colour) {
    let p = Vec2::new(-10., -31.);
    let n = s.steps(20, 12, 8);
    s.post(c, p, &[(3., LOW), (3., 1.3)], n);
    s.post(WATER, p, &[(2.6, 1.2), (2.6, 1.36)], n);
    let line = [
        (0.8, 1.3),
        (0.5, 2.4),
        (1.4, 2.8),
        (1.4, 3.),
        (0.4, 3.2),
        (0.3, 5.),
        (0.7, 5.3),
        (0., 6.4),
    ];
    s.post(c, p, &line, n);
}
