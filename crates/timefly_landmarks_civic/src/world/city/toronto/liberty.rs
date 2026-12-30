//! Liberty Village: the brick works that stood along the railway from the 1870s, and are
//! offices, shops and lofts today.
//!
//! The plans are OpenStreetMap's outlines, and the fronts follow photographs. In each model
//! `+x` runs up Liberty Street (east by north) and `+z` south to the lake.
use super::fronts::Front;
use super::*;
use parks::grove;

pub(super) const RED_BRICK: Colour = [146, 76, 58];
/// The prison's, dug and burnt by its prisoners.
const PRISON_BRICK: Colour = [112, 80, 66];
/// The green copper and paint of the mills' cornices.
const CORNICE: Colour = [52, 98, 84];
pub(super) const LINTEL: Colour = [206, 196, 172];
/// The panes of the bridge.
const PANE: Colour = [43, 48, 53];
const SIDING: Colour = [214, 200, 164];
pub(super) const STEEL: Colour = [58, 62, 66];
const CANOPY: Colour = [178, 48, 40];
pub(super) const YARD: Colour = [142, 116, 100];

/// How a works' fronts are laid out.
#[derive(Clone, Copy)]
struct Mill {
    /// From one floor to the next.
    floor_m: f32,
    /// One window and the pier beside it.
    bay_m: f32,
    /// Whether the piers join in arches over the top floor's windows.
    arcade: bool,
    cornice: Colour,
}

const TALL_MILL: Mill = Mill {
    floor_m: 4.1,
    bay_m: 3.6,
    arcade: true,
    cornice: CORNICE,
};
const LOW_MILL: Mill = Mill {
    arcade: false,
    ..TALL_MILL
};
const WORKS: Mill = Mill {
    floor_m: 4.4,
    bay_m: 4.6,
    arcade: false,
    cornice: LINTEL,
};

/// A front of windows with low arched heads between brick piers.
fn front(s: &mut Site, m: &Mill, wall: &Front, floors: usize) {
    let bays = (wall.long / m.bay_m).round().max(1.) as usize;
    let bay = wall.long / bays as f32;
    let top = m.floor_m * floors as f32;
    for i in 0..bays {
        let mid = bay * (i as f32 + 0.5);
        let half = bay * 0.29;
        for k in 0..floors {
            let y = m.floor_m * k as f32;
            let [lo, hi] = [y + 1.1, y + m.floor_m - 0.55];
            let last = k + 1 == floors;
            let rise = if last && m.arcade { half } else { 0.3 };
            window(s, wall, [mid - half, mid + half], [lo, hi], rise);
        }
    }
    if !s.near() {
        return;
    }
    s.with_finish(Finish::Brick, |s| {
        for i in 0..=bays {
            let at = (bay * i as f32).clamp(0.35, wall.long - 0.35);
            wall.block(
                s,
                RED_BRICK,
                [at - 0.35, at + 0.35],
                [0., 0.3],
                [0., top - 0.4],
            );
        }
        wall.block(s, RED_BRICK, [0., wall.long], [0., 0.36], [0., 0.8]);
    });
}

/// A window of small panes in an arched opening, over a stone sill.
fn window(s: &mut Site, wall: &Front, [a, b]: [f32; 2], [lo, hi]: [f32; 2], rise: f32) {
    s.skin(GLASS, |s, c| wall.arch(s, c, [a, b], [lo, hi], rise, 0.07));
    if s.near() {
        wall.quad(s, LINTEL, [a - 0.1, b + 0.1], [lo - 0.22, lo], 0.1);
    }
    if s.full() {
        let mid = (a + b) / 2.;
        wall.quad(s, CORNICE, [mid - 0.06, mid + 0.06], [lo, hi - 0.1], 0.1);
        let rail = lo + (hi - lo) * 0.52;
        wall.quad(s, CORNICE, [a, b], [rail - 0.06, rail + 0.06], 0.1);
    }
}

/// One brick building of `floors` floors over the rectangle `x` by `z`, windows on the sides
/// `lit` (west, south, east, north).
fn works(
    s: &mut Site,
    m: &Mill,
    [x0, x1]: [f32; 2],
    [z0, z1]: [f32; 2],
    floors: usize,
    lit: [bool; 4],
) {
    let roof = m.floor_m * floors as f32 + 0.5;
    let p = [(x0 + x1) / 2., (z0 + z1) / 2., x1 - x0, z1 - z0];
    s.with_finish(Finish::Brick, |s| s.block(RED_BRICK, p, 0., roof));
    let [x, z, l, w] = p;
    s.block(m.cornice, [x, z, l + 1.1, w + 1.1], roof - 0.1, roof + 0.55);
    s.roofing([x, z, l + 1., w + 1.], roof + 0.55);
    let sides = [
        Front::new([x0, z0], [x0, z1]),
        Front::new([x0, z1], [x1, z1]),
        Front::new([x1, z1], [x1, z0]),
        Front::new([x1, z0], [x0, z0]),
    ];
    for (side, _) in sides.iter().zip(lit).filter(|(_, lit)| *lit) {
        front(s, m, side, floors);
    }
}

/// A round brick stack with a corbelled cap.
fn chimney(s: &mut Site, at: [f32; 2], r: f32, top: f32) {
    s.with_finish(Finish::Brick, |s| {
        s.turn(
            RED,
            at,
            &[
                (r, 0.),
                (r * 0.62, top - 1.8),
                (r * 0.78, top - 1.2),
                (r * 0.78, top - 0.3),
                (r * 0.6, top),
                (0., top - 0.1),
            ],
        );
    });
}

/// A long gable roof of slates over a hall.
fn gabled_hall(s: &mut Site, p: [f32; 4], eaves: f32, rise: f32) {
    s.with_finish(Finish::Brick, |s| {
        s.range([RED_BRICK, TILE], p, eaves, rise)
    });
}

/// The Toronto Carpet Factory: a long mill on Mowat Avenue and lower ranges round a yard, with
/// the powerhouse and its stack in the middle.
pub(super) fn carpet_factory(s: &mut Site) {
    const ALL: [bool; 4] = [true; 4];
    works(s, &TALL_MILL, [-42., -21.5], [-53., 97.], 6, ALL);
    works(s, &LOW_MILL, [-10.5, 14.], [-18.5, 75.], 3, ALL);
    // The ranges along King Street and Fraser Avenue.
    works(s, &LOW_MILL, [-39., -4.], [-94., -55.], 4, ALL);
    works(
        s,
        &LOW_MILL,
        [-4., 25.],
        [-94., -81.],
        4,
        [false, true, false, true],
    );
    works(
        s,
        &LOW_MILL,
        [25., 41.5],
        [-94., -28.],
        4,
        [true, true, true, true],
    );
    gabled_hall(s, [30.5, -8., 21., 29.], 6.2, 4.4);
    // The powerhouse, taller than its two floors, and the stack.
    works(
        s,
        &LOW_MILL,
        [-12., 18.],
        [-48., -31.],
        2,
        [true, true, true, false],
    );
    works(
        s,
        &LOW_MILL,
        [3., 18.],
        [-61., -48.],
        2,
        [true, false, true, true],
    );
    chimney(s, [-4., -26.5], 2.5, 43.);
    // The bridge over Mowat Avenue, clad in ribbed metal.
    let bridge = [-51., 88., 18., 4.6];
    s.block(CORNICE, [-51., 88., 18., 5.], 9.4, 9.9);
    s.block(SIDING, bridge, 9.9, 13.);
    s.block(CORNICE, [-51., 88., 18., 5.2], 13., 13.4);
    for z in [90.3, 85.7] {
        let out = if z > 88. { [-60., -42.] } else { [-42., -60.] };
        let wall = Front::new([out[0], z], [out[1], z]);
        for i in 0..3 {
            let at = 2.4 + 5.2 * i as f32;
            wall.quad(s, PANE, [at, at + 2.8], [11., 12.3], 0.06);
        }
    }
    // The company's name along the mill's south end, over Liberty Street.
    s.block(LINTEL, [-31.75, 97.75, 15., 0.2], 24.55, 25.05);
    if s.near() {
        s.block(YARD, [-16., 28., 10., 90.], 0., 0.55);
        grove(s, 5, |t| [-16., -10. + 85. * t], 0.5, 6.);
    }
}

/// The Hinde and Dauch paper works, later Irwin Toy, its water tank on the roof.
pub(super) fn toy_factory(s: &mut Site, lofts: bool) {
    const ALL: [bool; 4] = [true; 4];
    works(s, &WORKS, [-56., -7.], [-43.5, -8.], 5, ALL);
    works(s, &WORKS, [-57., -32.], [-8., 41.], 4, ALL);
    works(s, &WORKS, [-8., 24.], [-8., 41.], 5, ALL);
    works(
        s,
        &WORKS,
        [-32., -8.],
        [-8., 15.],
        3,
        [false, true, false, false],
    );
    tank(s, [19., 34.], 23.05);
    if !lofts {
        chimney(s, [40., 28.], 2.2, 36.);
        return;
    }
    // The lofts' new floors, set back in glass and dark steel, and the wing beside them.
    for (p, lo, hi) in [
        ([4., 16., 26., 20.], 23., 32.),
        ([-32., -26., 42., 28.], 23., 29.),
        ([38., 16., 28., 48.], 0., 25.),
    ] {
        s.curtain(GLASS, p, lo, hi);
        let [x, z, l, w] = p;
        for k in 0..=((hi - lo) / 3.1) as usize {
            let y = lo + 3.1 * k as f32;
            s.block(STEEL, [x, z, l + 0.7, w + 0.7], y, (y + 0.35).max(0.55));
        }
    }
    if s.near() {
        grove(s, 4, |t| [-28. + 22. * t, 28.], 0., 6.5);
    }
}

/// A round wooden tank under a cone, on a steel frame.
fn tank(s: &mut Site, [x, z]: [f32; 2], roof: f32) {
    let deck = roof + 11.;
    for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let foot = Vec3::new(x + 2.4 * u, roof, z + 2.4 * v);
        s.beam(STEEL, foot, Vec3::new(x + 1.9 * u, deck, z + 1.9 * v), 0.16);
        if s.near() {
            let next = Vec3::new(x - 2.1 * v, roof + 6., z + 2.1 * u);
            s.rod(STEEL, foot, next, 0.07);
        }
    }
    s.block(STEEL, [x, z, 5.4, 5.4], deck, deck + 0.3);
    s.with_finish(Finish::Timber, |s| {
        s.turn(
            [134, 108, 82],
            [x, z],
            &[(2.6, deck + 0.3), (2.5, deck + 5.3)],
        );
    });
    s.turn(STEEL, [x, z], &[(2.8, deck + 5.3), (0., deck + 7.2)]);
}

/// The John Inglis works: brick machine shops under rows of north lights. `market` is what they
/// are now, shops along a covered street.
pub(super) fn inglis_works(s: &mut Site, market: bool) {
    let ranges = [[-71., -33.], [-33., 5.], [5., 30.]];
    for (i, x) in ranges.into_iter().enumerate() {
        let lit = [i == 0, true, i == 2, true];
        let north = if i == 2 { -34. } else { -47. };
        works(s, &WORKS, x, [north, -6.], 2, lit);
        works(s, &WORKS, x, [6., 47.], 2, lit);
    }
    works(
        s,
        &WORKS,
        [30., 70.],
        [22., 48.],
        2,
        [false, true, true, true],
    );
    for z in [-20., 27.] {
        north_lights(s, [-68., 27.], [z - 13., z + 13.], 9.9);
    }
    if !market {
        chimney(s, [48., 4.], 2.6, 46.);
        s.block(YARD, [-20., 0., 100., 12.], 0., 0.55);
        return;
    }
    // The street through the middle, under a steel frame with red panels.
    s.with_finish(Finish::Brick, |s| {
        s.block(YARD, [-20., 0., 102., 12.], 0., 0.55)
    });
    let posts = 11;
    for i in 0..=posts {
        let x = -70. + 100. * i as f32 / posts as f32;
        for z in [-5.4, 5.4] {
            s.beam(STEEL, Vec3::new(x, 0.5, z), Vec3::new(x, 13., z), 0.18);
        }
        s.block(STEEL, [x, 0., 0.4, 13.], 13., 13.5);
        if i < posts && i % 2 == 0 {
            let mid = x + 50. / posts as f32;
            s.block(CANOPY, [mid, 0., 8.6, 10.6], 13.5, 13.7);
        }
    }
    for z in [-5.6, 5.6] {
        s.block(STEEL, [-20., z, 100.6, 0.4], 12.6, 13.);
    }
    // The sign tower at the street's east end.
    let sign = [33.5, -3., 6., 6.];
    s.block(STEEL, sign, 0., 18.);
    for y in 0..5 {
        s.block(
            METAL,
            [33.5, -3., 6.3, 6.3],
            3. * y as f32 + 3.,
            3. * y as f32 + 3.25,
        );
    }
    s.block(CANOPY, [33.5, -3., 6.4, 6.4], 15.2, 17.4);
}

/// Saw-toothed roof lights over `x` by `z`, their glass to the north.
fn north_lights(s: &mut Site, [x0, x1]: [f32; 2], [z0, z1]: [f32; 2], roof: f32) {
    let teeth = s.steps(4, 4, 2);
    let deep = (z1 - z0) / teeth as f32;
    let rise = 2.6;
    for i in 0..teeth {
        let (a, b) = (z0 + deep * i as f32, z0 + deep * (i + 1) as f32 - 0.3);
        let quad = [
            Vec3::new(x1, roof + rise, a),
            Vec3::new(x0, roof + rise, a),
            Vec3::new(x0, roof, b),
            Vec3::new(x1, roof, b),
        ];
        face(s.m.part(TILE), &quad, Vec3::new(0., deep, rise));
        s.skin(GLASS, |s, c| {
            let wall = Front::new([x1, a], [x0, a]);
            wall.quad(s, c, [0., wall.long], [roof, roof + rise], 0.);
        });
        for (x, out) in [(x0, Vec3::NEG_X), (x1, Vec3::X)] {
            let gable = [
                Vec3::new(x, roof, a),
                Vec3::new(x, roof + rise, a),
                Vec3::new(x, roof, b),
            ];
            s.with_finish(Finish::Brick, |s| face(s.m.part(RED_BRICK), &gable, out));
        }
    }
    let size = Vec3::new(x1 - x0, rise * 0.6, z1 - z0);
    let mid = Vec3::new((x0 + x1) / 2., roof + size.y / 2., (z0 + z1) / 2.);
    s.m.collide(mid, size);
}

/// The Central Prison's Roman Catholic chapel, on the upper floor of a plain brick hall. The
/// prison round it was pulled down; the stub of its wall is still on the chapel's corner.
pub(super) fn prison_chapel(s: &mut Site, alone: bool) {
    let eaves = 9.4;
    s.with_finish(Finish::Brick, |s| {
        s.block(PRISON_BRICK, [0., 0., 12.6, 19.4], 0., eaves);
    });
    s.block(LINTEL, [0., 0., 12.9, 19.7], 3.5, 3.8);
    s.block(STEEL, [0., 0., 13.8, 20.6], eaves, eaves + 0.35);
    s.taper(
        TILE,
        [0., 0., 13.8, 20.6],
        eaves + 0.35,
        eaves + 4.2,
        [0.4, 7.2],
    );
    for turn in [1., -1.] {
        let long = Front::new([6.3 * turn, 9.7 * turn], [6.3 * turn, -9.7 * turn]);
        for i in 0..5 {
            let at = 2.3 + 3.7 * i as f32;
            long.arch(s, CANOPY, [at - 0.62, at + 0.62], [4.8, 8.2], 0.62, 0.08);
            long.quad(s, DARK, [at - 0.55, at + 0.55], [1.4, 2.6], 0.08);
        }
        let end = Front::new([-6.3 * turn, 9.7 * turn], [6.3 * turn, 9.7 * turn]);
        end.arch(s, CANOPY, [2., 3.2], [4.8, 8.2], 0.6, 0.08);
        end.arch(s, CANOPY, [9.4, 10.6], [4.8, 8.2], 0.6, 0.08);
        end.quad(s, DARK, [5.4, 7.2], [0., 2.7], 0.08);
    }
    s.with_finish(Finish::Brick, |s| {
        if alone {
            // Where the cell block was cut away.
            s.block(PRISON_BRICK, [7.4, -8.4, 2.4, 1.6], 0., 11.2);
            s.block(PRISON_BRICK, [7.8, -5.2, 3., 4.8], 0., 4.6);
        }
    });
}
