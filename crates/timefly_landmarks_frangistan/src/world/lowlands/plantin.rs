//! The house of the printers Plantin and Moretus in Antwerp: rooms round a quiet court with a vine, the
//! presses still standing in a row where they printed from 1580 on. `+z` is the Friday market.
use super::*;
use crate::interiors as kit;

const TRIM: Colour = [214, 204, 178];
const WHITE: Colour = [226, 222, 208];
const LEAF: Colour = [82, 116, 58];
const PAPER: Colour = [236, 230, 212];
const BLACK: Colour = [52, 48, 46];
/// The court: from and to along x and z.
const COURT: [f32; 4] = [-19., 11., -10., 2.];

pub(super) fn house(s: &mut Site) {
    let first = s.phase == Some("press");
    let last = s.phase == Some("now");
    let [x0, x1, z0, z1] = COURT;
    s.block(
        COBBLES,
        [0.5 * (x0 + x1), 0.5 * (z0 + z1), x1 - x0, z1 - z0],
        0.,
        0.62,
    );
    s.block(COBBLES, [0., 19.4, 54., 1.2], 0., 0.62);
    front(s, last);
    shop(s);
    if first {
        // A garden where the west and north wings will be.
        s.block(TURF, [-8., -15., 38., 10.], 0., 0.66);
        s.block(BRICK, [-26.7, -9., 0.5, 22.], 0., 3.2);
        s.block(BRICK, [-8., -19.7, 38., 0.5], 0., 3.2);
        for i in 0..4 {
            tree(s, Vec2::new(-22. + 9. * i as f32, -15.), 5.5, i);
        }
    } else {
        wings(s);
        vine(s);
    }
    beds(s);
}

fn walls() -> Walls {
    Walls {
        wall: BRICK,
        trim: TRIM,
        roof: TILES,
        pane: PANE,
    }
}

fn range(plan: [f32; 4], [foot, eaves, ridge]: [f32; 3], rows: &[[f32; 2]]) -> Range<'_> {
    Range {
        walls: walls(),
        plan,
        foot,
        eaves,
        ridge,
        top: Top::Gable,
        rows,
        wide: 1.7,
        bay: 3.,
        arched: false,
        dormers: true,
        chimneys: 2,
    }
}

/// The front houses: a row of small ones at first, one long face of grey stone from 1763.
fn front(s: &mut Site, last: bool) {
    range(
        [0., 6.6, 54., 9.],
        [0., 8.8, 13.2],
        &[[1., 2.4], [4.8, 2.4]],
    )
    .build(s);
    if !last {
        for i in 0..7 {
            let wide = 54. / 7.;
            let at = Vec2::new(-27. + wide * (i as f32 + 0.5), 18.8);
            let high = 8.6 + 0.7 * (i * 3 % 4) as f32;
            House {
                wall: if i % 3 == 1 { TRIM } else { BRICK },
                trim: TRIM,
                roof: TILES,
                wide: wide - 0.1,
                deep: 8.,
                eaves: high,
                top: high + 6.4,
                floors: 3,
                gable: if i % 4 == 2 {
                    Gable::Plain
                } else {
                    Gable::Stepped
                },
                gilt: false,
            }
            .build(s, at, Vec2::Y);
        }
        return;
    }
    let face = Range {
        walls: Walls {
            wall: TRIM,
            trim: WHITE,
            roof: SLATE,
            pane: PANE,
        },
        top: Top::Mansard,
        ..range(
            [0., 14.6, 54., 7.6],
            [0., 11.4, 16.4],
            &[[1.3, 2.9], [5., 2.8], [8.5, 1.9]],
        )
    };
    face.build(s);
    // The middle steps out, with a gate and the compasses of the house over it.
    s.with_finish(Finish::Stone, |s| {
        s.block(TRIM, [0., 18.5, 11., 0.6], 0., 11.6)
    });
    let line = [Vec2::new(-5.9, 0.), Vec2::new(5.9, 0.), Vec2::new(0., 2.8)];
    s.pierced(WHITE, Vec3::new(0., 11.6, 18.4), Vec2::X, &line, 0.7);
    s.light(OAK, Vec3::new(0., LOW, 18.82), Vec2::Y, [2.8, 3.8], true);
    for x in [-3.7, 3.7] {
        s.light(PANE, Vec3::new(x, 1.3, 18.82), Vec2::Y, [1.7, 2.9], true);
    }
    for x in [-3.7, 0., 3.7] {
        s.light(PANE, Vec3::new(x, 5.4, 18.82), Vec2::Y, [1.7, 3.2], true);
        s.light(PANE, Vec3::new(x, 9.2, 18.82), Vec2::Y, [1.5, 1.6], true);
    }
    s.block(WHITE, [0., 19., 4.4, 0.9], 4.8, 5.1);
    if s.near() {
        let hinge = Vec3::new(0., 13.6, 18.9);
        for x in [-0.8, 0.8] {
            s.rod(GOLD, hinge, Vec3::new(x, 12., 18.9), 0.09);
        }
    }
}

/// The press room, open to the court through five arches, with the proof readers' rooms over it.
fn shop(s: &mut Site) {
    let ([x0, x1], [z0, z1]) = ([11., 27.], [-20., 2.]);
    let (mid, deep) = (0.5 * (x0 + x1), z1 - z0);
    let high = 4.6;
    let up = range(
        [mid, 0.5 * (z0 + z1), x1 - x0, deep],
        [high, 9.4, 14.],
        &[[0.9, 2.2]],
    );
    up.build(s);
    s.block(
        OAK,
        [mid, 0.5 * (z0 + z1), x1 - x0 - 0.8, deep - 0.8],
        high - 0.3,
        high + 0.1,
    );
    s.block(
        FLAGS,
        [mid, 0.5 * (z0 + z1), x1 - x0 - 0.2, deep - 0.2],
        0.,
        LOW,
    );
    if !s.near() {
        s.block(BRICK, [mid, 0.5 * (z0 + z1), x1 - x0, deep], 0., high);
        return;
    }
    let holes: Vec<_> = (0..5)
        .map(|i| -9.4 + 2.35 * i as f32)
        .map(|z| [z, z + 1.7, 3.6])
        .collect();
    kit::wall(
        &mut s.m,
        BRICK,
        false,
        [z0, z1],
        [x0, x0 + 0.5],
        [0., high],
        &holes,
    );
    s.block(BRICK, [x1 - 0.25, 0.5 * (z0 + z1), 0.5, deep], 0., high);
    for z in [z0 + 0.25, z1 - 0.25] {
        s.block(BRICK, [mid, z, x1 - x0, 0.5], 0., high);
    }
    for i in 0..5 {
        let at = Vec3::new(x1 - 0.52, 1.6, -17. + 4. * i as f32);
        s.light([196, 212, 214], at, Vec2::NEG_X, [2.6, 2.4], false);
    }
    for i in 0..5 {
        press(s, Vec2::new(23.6, -17.4 + 4.1 * i as f32));
    }
    // The cases of type, sloping like desks.
    for i in 0..4 {
        let z = -16. + 4.3 * i as f32;
        s.block(OAK, [16.4, z, 1.1, 2.6], LOW, 1.6);
        s.taper(OAK, [16.4, z, 1.1, 2.6], 1.6, 2.1, [0.2, 2.6]);
    }
    // Sheets hung up to dry.
    for i in 0..if s.full() { 9 } else { 0 } {
        let z = -18.4 + 2.2 * i as f32;
        s.rod(OAK, Vec3::new(18.4, 4., z), Vec3::new(22., 4., z), 0.03);
        for k in 0..4 {
            s.block(PAPER, [18.9 + 0.86 * k as f32, z, 0.5, 0.05], 3.6, 4.04);
        }
    }
}

/// A wooden press: two cheeks, a great screw between them, and the bed that slides under it.
fn press(s: &mut Site, p: Vec2) {
    let y = LOW;
    for side in [-1., 1.] {
        s.block(OAK, [p.x, p.y + side * 0.55, 0.36, 0.2], y, y + 2.9);
    }
    for (a, b) in [(2.6, 2.95), (1.75, 1.95)] {
        s.block(OAK, [p.x, p.y, 0.5, 1.3], y + a, y + b);
    }
    s.block(BLACK, [p.x, p.y, 0.16, 0.16], y + 1.2, y + 2.6);
    s.block(OAK, [p.x, p.y, 0.5, 0.7], y + 1.05, y + 1.2);
    s.block(OAK, [p.x - 0.7, p.y, 2.2, 0.7], y + 0.75, y + 0.9);
    s.block(PAPER, [p.x - 1.2, p.y, 0.7, 0.5], y + 0.9, y + 0.94);
    for x in [-1.6, 0.] {
        s.block(OAK, [p.x + x, p.y, 0.16, 0.6], y, y + 0.75);
    }
    s.rod(
        OAK,
        Vec3::new(p.x, y + 1.6, p.y),
        Vec3::new(p.x - 0.9, y + 1.62, p.y + 0.5),
        0.04,
    );
}

/// The west and north wings, with the walk under arches on slim pillars.
fn wings(s: &mut Site) {
    let rows = [[0.9, 2.3], [4.4, 1.8]];
    range(
        [-8., -16.4, 38., 7.2],
        [0., 9., 13.4],
        &[[1., 2.4], [5., 2.4]],
    )
    .build(s);
    range(
        [-23., -5., 8., 16.],
        [0., 9., 13.4],
        &[[1., 2.4], [5., 2.4]],
    )
    .build(s);
    let up = Range {
        chimneys: 0,
        dormers: false,
        top: Top::Flat,
        ..range([-4., -11.4, 30., 2.8], [4., 9., 9.3], &rows[1..])
    };
    Range {
        rows: &[[1., 2.2]],
        ..up
    }
    .build(s);
    let n = s.steps(9, 9, 4);
    for i in 0..n {
        let x = -18.4 + 28.8 * i as f32 / (n - 1) as f32;
        s.post(
            TRIM,
            Vec2::new(x, -10.3),
            &[(0.24, 0.3), (0.2, 3.), (0.34, 3.3), (0.34, 3.5)],
            s.steps(8, 6, 4),
        );
    }
    s.block(TRIM, [-4., -10.4, 30., 0.7], 3.5, 4.1);
    // Busts of the family between the windows.
    for i in 0..if s.near() { 5 } else { 0 } {
        let p = Vec2::new(-15. + 5.6 * i as f32, -9.8);
        s.block(TRIM, [p.x, p.y, 0.8, 0.4], 4.4, 4.6);
        s.post(
            WHITE,
            p,
            &[(0.3, 4.6), (0.12, 5.), (0.2, 5.25), (0., 5.5)],
            6,
        );
    }
}

/// The old vine on the south wall of the court.
fn vine(s: &mut Site) {
    let n = s.steps(26, 16, 6);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let (x, y) = (-18. + 27. * t, 3.7 + 0.5 * (9. * t).sin());
        s.block(LEAF, [x, 1.86, 27. / n as f32, 0.5], y - 0.5, y + 0.6);
        if i % 5 == 2 {
            s.block(LEAF, [x, 1.88, 0.8, 0.4], y, y + 3.);
        }
    }
    s.beam(
        OAK,
        Vec3::new(-10., 0.3, 1.7),
        Vec3::new(-10.4, 3.4, 1.7),
        0.12,
    );
}

/// Low hedges in squares, with flowers in them.
fn beds(s: &mut Site) {
    for i in 0..4 {
        let x = -14.4 + 7. * i as f32;
        s.block(LEAF, [x, -4.2, 5.2, 5.6], 0.3, 1.1);
        s.block([176, 92, 104], [x, -4.2, 3.8, 4.2], 1., 1.22);
        s.post(LEAF, Vec2::new(x, -4.2), &[(0.7, 1.2), (0., 2.7)], 6);
    }
}
