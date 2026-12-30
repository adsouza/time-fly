//! Yoshio Taniguchi's museum of 2004, and the galleries west of it of 2019: a lobby through the
//! block from street to street, over it the great hall with a helicopter hung in it, and two of the
//! floors of rooms beside the hall.
use super::rooms::{ENTRY, LILIES, Rooms, floors};
use super::*;

const SLATE: Colour = [64, 66, 68];
const GRANITE: Colour = [46, 48, 50];
const PALE: Colour = [188, 194, 196];
const CLEAR: Colour = [104, 118, 126];
const WALNUT: Colour = [104, 74, 50];

/// The galleries' west and east walls, the great hall's west wall, and the roof.
const WEST: f32 = -46.4;
const EAST: f32 = 31.5;
const HALL_W: f32 = -14.;
const ROOF: f32 = 41.;
/// The street front, just behind that of 1939.
const SOUTH: f32 = 30.25;
/// The lobby's floor and ceiling, and its arm to the garden behind the tower.
const LOBBY: [f32; 2] = [FLOOR, 6.2];
const LOBBY_X: [f32; 2] = [-13.2, 8.2];
const ARM_Z: [f32; 2] = [-29.9, -5.1];
/// The great hall over it, `[x0, x1, z0, z1]`, its floor and ceiling, and the hole for the stair.
const GREAT: [f32; 4] = [-13.2, 8.2, -22., 10.];
const GREAT_Y: [f32; 2] = [7., 37.];
const WELL: [f32; 4] = [-3., 8.2, -1., 10.];
/// The two floors of rooms beside it.
const NEW: [f32; 2] = [7., 13.4];
const OLD: [f32; 2] = [21., 27.4];
const SUITE: [f32; 4] = [-45.6, -14.8, -21.5, 9.5];

const STREET_DOORS: &[[f32; 3]] = &[[-9.6, -6., 3.8], [-5.4, -1.8, 3.8]];
const GARDEN_DOORS: &[[f32; 3]] = &[[-20., -16.4, 3.8], [-15.8, -12.2, 3.8]];

pub(super) fn draw(s: &mut Site) {
    masses(s);
    west(s);
    porch(s);
    if s.near() {
        lobby(s);
        great_hall(s);
        suites(s);
    }
}

/// What is solid, and the fronts on it.
fn masses(s: &mut Site) {
    // Plant on the roof, set back.
    s.block(ALUMINIUM, rect([-40., 4., -20., 16.]), ROOF, ROOF + 4.6);
    let far = !s.near();
    let glass = [1.5, 5.6];
    // From the great hall to the street, and to 54th Street.
    let [_, _, hz0, hz1] = GREAT;
    let mid = [HALL_W, TOWER[0]];
    if far {
        s.block(GRANITE, rect([mid[0], mid[1], NORTH, SOUTH]), 0., 7.);
        s.block(PALE, rect([WEST, TOWER[0], NORTH, SOUTH]), GREAT_Y[0], ROOF);
        s.block(GRANITE, rect([WEST, HALL_W, NORTH, SOUTH]), 0., 7.);
        s.block(PALE, rect([TOWER[0], EAST, NORTH, TOWER[2]]), 0., ROOF);
        return;
    }
    glazed(
        s,
        CLEAR,
        PALE,
        [mid[0], mid[1], hz1 + 0.8, SOUTH],
        [7., ROOF],
        glass,
    );
    glazed(
        s,
        CLEAR,
        PALE,
        [mid[0], mid[1], NORTH, hz0 - 0.8],
        [7., ROOF],
        glass,
    );
    glazed(
        s,
        CLEAR,
        PALE,
        [TOWER[0], EAST, NORTH, TOWER[2]],
        [7., ROOF],
        glass,
    );
    // The rooms' side: white glass over black granite on both streets.
    let [_, _, sz0, sz1] = SUITE;
    for z in [[NORTH, sz0 - 0.8], [sz1 + 0.8, SOUTH]] {
        s.block(GRANITE, rect([WEST, HALL_W, z[0], z[1]]), 0., 7.);
        s.block(PALE, rect([WEST, HALL_W, z[0], z[1]]), 7., ROOF);
        s.roofing(rect([WEST, HALL_W, z[0], z[1]]), ROOF);
    }
    for (z, out) in [(SOUTH, 1.), (NORTH, -1.)] {
        let side = Wall::new([(WEST + HALL_W) / 2., z], [0., out], s.lod);
        bars(
            s,
            ALUMINIUM,
            &[(side, HALL_W - WEST)],
            [7., ROOF],
            [2.7, 5.6],
        );
        let band = Wall::new([(WEST + HALL_W) / 2., z], [0., out], s.lod);
        for y in [17.4, 28.6] {
            band.rib(s.m.part(STEELWORK), [-14., 14.], [y, y + 4.6], 0.06);
        }
    }
    let middle = [WEST, HALL_W, sz0 - 0.8, sz1 + 0.8];
    for [lo, hi] in [[0., NEW[0]], [NEW[1], OLD[0]], [OLD[1], ROOF]] {
        s.block(PALE, rect(middle), lo, hi);
    }
    s.roofing(rect([-40., 4., -20., 16.]), ROOF + 4.6);
}

/// The lobby: the desks, benches, and doors on both streets and the garden.
fn lobby(s: &mut Site) {
    let [x0, x1] = LOBBY_X;
    let [a0, a1] = ARM_Z;
    let y = LOBBY;
    let m = &mut s.m;
    solid_box(m, SLATE, v(HALL_W, 0., NORTH), v(x1, FLOOR, SOUTH));
    solid_box(m, SLATE, v(x1, 0., NORTH), v(EAST, FLOOR, a1 + 0.8));
    wall(m, LINING, false, [NORTH, SOUTH], [x0 - 0.8, x0], y, &[]);
    wall(m, LINING, false, [a1, SOUTH], [x1, x1 + 0.8], y, &[]);
    wall(m, LINING, true, [x1 + 0.8, EAST], [a1, a1 + 0.8], y, &[]);
    for (at, inward) in [(SOUTH - 0.2, -1.), (a0 - 0.2, 1.)] {
        let north = inward > 0.;
        let along = [x0, if north { EAST } else { x1 }];
        let screen = Screen {
            on_x: true,
            along,
            at,
            y,
            cells: [s.steps(if north { 22 } else { 12 }, 8, 1), 3],
            doors: STREET_DOORS,
        };
        screen.build(s, STEELWORK);
        s.m.hang_doors(STEELWORK, true, STREET_DOORS, [at, inward], FLOOR);
    }
    let screen = Screen {
        on_x: false,
        along: [a0, a1],
        at: EAST - 0.2,
        y,
        cells: [s.steps(12, 6, 1), 3],
        doors: GARDEN_DOORS,
    };
    screen.build(s, STEELWORK);
    s.m.hang_doors(STEELWORK, false, GARDEN_DOORS, [EAST - 0.2, -1.], FLOOR);
    // The canopy of steel of 2019 over the street doors.
    s.block(STEELWORK, rect([-13., 4., SOUTH - 0.2, 33.]), 4.6, 4.85);
    // Desks of black stone, a wall of walnut behind them, benches.
    let m = &mut s.m;
    deco_box(m, WALNUT, v(x0, FLOOR, 12.), v(x0 + 0.1, 5.2, 27.));
    for z in [14., 21.] {
        solid_box(m, GRANITE, v(-10.4, FLOOR, z), v(-9.2, FLOOR + 1.1, z + 5.));
        deco_box(
            m,
            WALNUT,
            v(-10.5, FLOOR + 1.1, z - 0.1),
            v(-9.1, FLOOR + 1.18, z + 5.1),
        );
    }
    for z in [-9., -14., -26.] {
        bench(s, [-10.6, z], FLOOR, [0.9, 3.4]);
    }
    statue(s, STEELWORK, v(14., FLOOR, -9.), -2.2, 2.4);
    let room = [
        v(x0 - 0.1, 0.5, NORTH - 0.2),
        v(x1 + 0.1, GREAT_Y[0] + 0.1, SOUTH + 0.2),
    ];
    for z in [-25., -13., 2., 14., 25.] {
        for x in [-8., 3.] {
            lamp(s, 0.5, v(x, 5.4, z), 13., room);
        }
    }
    let arm = [
        v(x1 - 0.1, 0.5, NORTH - 0.2),
        v(EAST + 0.2, y[1] + 0.1, a1 + 0.1),
    ];
    for x in [13., 25.] {
        lamp(s, 0.6, v(x, 5.2, -17.5), 16., arm);
    }
    for k in [1, 3, 5] {
        let door = s.m.doors[k];
        s.m.light_doorway(&door);
    }
}

/// The hall over the lobby, as high as the roof, lit from above and through slots high in its
/// walls.
fn great_hall(s: &mut Site) {
    let [x0, x1, z0, z1] = GREAT;
    let [floor, ceiling] = GREAT_Y;
    // Over the whole lobby, with the well cut in it.
    slab(s, [x0, x1, NORTH, SOUTH], WELL, [LOBBY[1], floor]);
    slab(
        s,
        [x1, EAST, NORTH, TOWER[2]],
        [x1, x1, NORTH, NORTH],
        [LOBBY[1], floor],
    );
    let m = &mut s.m;
    let mid = (SUITE[2] + SUITE[3]) / 2.;
    let way = |y: f32| [mid + ENTRY[0], mid + ENTRY[1], y + 3.2];
    for (y, ways) in [
        (NEW, vec![way(NEW[0])]),
        ([NEW[1], OLD[0]], vec![]),
        (OLD, vec![way(OLD[0])]),
        ([OLD[1], ceiling], vec![]),
    ] {
        wall(
            m,
            LINING,
            false,
            [z0 - 0.8, z1 + 0.8],
            [x0 - 0.8, x0],
            y,
            &ways,
        );
    }
    let y = GREAT_Y;
    wall(
        m,
        LINING,
        false,
        [z0 - 0.8, z1 + 0.8],
        [x1, x1 + 0.8],
        y,
        &[],
    );
    wall(m, LINING, true, [x0, x1], [z0 - 0.8, z0], y, &[]);
    wall(m, LINING, true, [x0, x1], [z1, z1 + 0.8], y, &[]);
    solid_box(
        m,
        PALE,
        v(x0 - 0.8, ceiling, z0 - 0.8),
        v(x1 + 0.8, ROOF, z1 + 0.8),
    );
    // The skylights between deep beams.
    for u in bays(z1 - z0, 8) {
        let z = (z0 + z1) / 2. + u;
        let pane = [(x0, -1.), (x1, -1.), (x1, 1.), (x0, 1.)]
            .map(|(x, k)| v(x, ceiling - 0.06, z + 1.4 * k));
        face(m.part(DAY), &pane, Vec3::NEG_Y);
        deco_box(
            m,
            LINING,
            v(x0, ceiling - 0.9, z + 1.7),
            v(x1, ceiling, z + 2.3),
        );
    }
    slots(s);
    // A balcony before the way to the upper rooms.
    solid_box(
        &mut s.m,
        LINING,
        v(x0, OLD[0] - 0.5, mid - 4.),
        v(x0 + 2.4, OLD[0], mid + 8.),
    );
    let y = OLD[0] + 1.;
    s.beam(
        STEELWORK,
        v(x0 + 2.4, y, mid - 4.),
        v(x0 + 2.4, y, mid + 8.),
        0.05,
    );
    // The stair up from the lobby, and the rail round the well.
    let [w0, w1, wz0, wz1] = WELL;
    flight(
        s,
        SLATE,
        v(w1 - 2., FLOOR, wz1),
        v(w1 - 2., floor, wz0),
        3.6,
    );
    let y = floor + 1.;
    for (a, b) in [
        (v(w0, y, wz0), v(w0, y, wz1)),
        (v(w0, y, wz0), v(w1 - 4., y, wz0)),
    ] {
        s.beam(STEELWORK, a, b, 0.05);
        for k in 0..=6 {
            let p = a.lerp(b, k as f32 / 6.);
            s.beam(STEELWORK, p.with_y(floor), p, 0.03);
        }
    }
    // The pond, along the east wall.
    let side = Wall::new([x1, -11.6], [-1., 0.], s.lod);
    let (name, shape, _) = LILIES;
    framed(s, LINING, side, (name, shape), [0., floor + 3.1], 5.2);
    bench(s, [0., -12.], floor, [0.9, 3.6]);
    helicopter::draw(s, v(-6.4, 27.4, 0.4));
    let room = [
        v(x0 - 1., floor - 1., z0 - 0.1),
        v(x1 + 0.1, ceiling + 0.1, z1 + 0.1),
    ];
    for y in [11., 22., 33.] {
        for z in [-15., 3.] {
            daylight(s, 0.4, v(-2.5, y, z), 19., room);
        }
    }
}

/// Long windows high in the hall, onto the other floors.
fn slots(s: &mut Site) {
    let [x0, x1, z0, z1] = GREAT;
    let zm = (z0 + z1) / 2.;
    let sides = [
        (
            Wall::new([x1, zm], [-1., 0.], s.lod),
            [-10., 4.],
            [16., 19.],
        ),
        (Wall::new([x1, zm], [-1., 0.], s.lod), [2., 12.], [25., 28.]),
        (
            Wall::new([-2.5, z0], [0., 1.], s.lod),
            [-7., 3.],
            [14.5, 20.],
        ),
        (
            Wall::new([-2.5, z0], [0., 1.], s.lod),
            [-2., 8.],
            [24., 32.],
        ),
        (
            Wall::new([-2.5, z1], [0., -1.], s.lod),
            [-8., 8.],
            [29., 33.],
        ),
        (
            Wall::new([x0, zm], [1., 0.], s.lod),
            [-13., -6.],
            [30., 34.],
        ),
    ];
    for (side, [a, b], [lo, hi]) in sides {
        side.rib(s.m.part(GREY_GLASS), [a, b], [lo, hi], 0.03);
        let bar = s.m.part(STEELWORK);
        for k in 0..=4 {
            let u = a + (b - a) * k as f32 / 4.;
            side.rib(bar, [u - 0.04, u + 0.04], [lo, hi], 0.08);
        }
        side.rib(bar, [a, b], [lo + 1., lo + 1.07], 0.09);
    }
}

/// The rooms beside the hall: the newer pictures below and the older ones above.
fn suites(s: &mut Site) {
    let [x0, x1, z0, z1] = SUITE;
    let [old, new] = floors(true);
    let mid = (z0 + z1) / 2.;
    for (y, works) in [(NEW, new), (OLD, old)] {
        let m = &mut s.m;
        let entry = [mid + ENTRY[0], mid + ENTRY[1], y[0] + 3.2];
        for (on_x, along, across, ways) in [
            (false, [z0 - 0.8, z1 + 0.8], [WEST, x0], vec![]),
            (false, [z0, z1], [x1, HALL_W], vec![entry]),
            (true, [x0, HALL_W], [z0 - 0.8, z0], vec![]),
            (true, [x0, HALL_W], [z1, z1 + 0.8], vec![]),
        ] {
            wall(m, LINING, on_x, along, across, y, &ways);
        }
        deco_box(m, OAK, v(x0, y[0] - 0.02, z0), v(HALL_W, y[0] + 0.02, z1));
        deco_box(
            m,
            LINING,
            v(x0, y[1] - 0.04, z0),
            v(HALL_W, y[1] + 0.02, z1),
        );
        Rooms {
            area: SUITE,
            y,
            entry: 1.,
            upper: y == NEW,
        }
        .draw(s, &works);
    }
}

/// The porch on the garden: a roof as high as the building on a wall of aluminium.
fn porch(s: &mut Site) {
    let x = EAST + 6.;
    s.block(
        ALUMINIUM,
        rect([EAST, x, NORTH, TOWER[2]]),
        ROOF - 1.4,
        ROOF - 0.2,
    );
    s.block(
        ALUMINIUM,
        rect([EAST, x, NORTH, NORTH + 0.9]),
        STREET,
        ROOF - 1.4,
    );
}

/// The narrow front of 2019 west of them: a gallery of pale glass on the street, and behind clear
/// glass the stair that hangs from a single blade of steel.
fn west(s: &mut Site) {
    const TOP: f32 = 38.;
    let [x0, x1] = [-58.7, WEST];
    let z = 21.;
    if !s.near() {
        s.block(PALE, rect([x0, x1, -0.5, SOUTH]), 0., TOP);
        return;
    }
    s.block(PALE, rect([x0, x1, -0.5, z]), 0., TOP);
    s.roofing(rect([x0, x1, -0.5, z]), TOP);
    let m = &mut s.m;
    solid_box(m, SLATE, v(x0, 0., z), v(x1, FLOOR, SOUTH));
    solid_box(m, LINING, v(x0, FLOOR, z), v(x0 + 0.4, TOP, SOUTH));
    solid_box(m, ALUMINIUM, v(x0, TOP - 0.5, z), v(x1, TOP, SOUTH));
    let back = Wall::new([(x0 + x1) / 2., z], [0., 1.], s.lod);
    back.rib(s.m.part(LINING), [-5.7, 6.1], [FLOOR, TOP - 0.5], 0.04);
    let east = Wall::new([x1, (z + SOUTH) / 2.], [-1., 0.], s.lod);
    east.rib(s.m.part(LINING), [-4.6, 4.6], [FLOOR, TOP - 0.5], 0.04);
    Screen {
        on_x: true,
        along: [x0 + 0.4, x1],
        at: SOUTH - 0.2,
        y: [FLOOR, TOP - 0.5],
        cells: [s.steps(6, 4, 1), s.steps(12, 6, 1)],
        doors: &[],
    }
    .build(s, ALUMINIUM);
    // The blade, and the flights on it, each with its landing.
    let (a, b) = (x0 + 2., x1 - 2.);
    deco_box(
        &mut s.m,
        STEELWORK,
        v(a - 0.6, FLOOR, 25.8),
        v(b + 0.6, TOP - 2., 25.95),
    );
    let rise = 5.9;
    for k in 0..5 {
        let y = FLOOR + rise * k as f32;
        let mid = (a + b) / 2.;
        for (from, to, z, lift) in [(a, mid + 2.4, 27.2, 0.), (mid + 2.4, a, 24.4, rise / 2.)] {
            let (p, q) = (v(from, y + lift, z), v(to, y + lift + rise / 2., z));
            flight(s, WALNUT, p, q, 2.2);
            s.beam(
                ALUMINIUM,
                p.with_z(z + 1.) + Vec3::Y,
                q.with_z(z + 1.) + Vec3::Y,
                0.04,
            );
        }
        let y = y + rise / 2.;
        deco_box(
            &mut s.m,
            WALNUT,
            v(mid + 2.4, y - 0.2, 23.3),
            v(b + 0.6, y, 28.3),
        );
    }
    let room = [v(x0, FLOOR - 0.1, z - 0.1), v(x1 + 0.1, TOP, SOUTH + 0.1)];
    for y in [4., 13., 22., 31.] {
        lamp(s, 0.6, v(-50., y, 28.6), 13., room);
    }
}
