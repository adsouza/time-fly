//! The eleven plans. What each basin holds at a phase is a table at the head of its plan.
use super::basins::Fill::{Deep, Derelict, Dry, Paved, Play, Sand, Spray, Turf, Wading, Water};
use super::basins::{
    Basin, Fill, KERB, STANDS, Shape, YELLOW, bend, boards, cross_lanes, deck, fence, guards,
    lanes, stand,
};
use super::halls::{Row, Works, drum, gate, hall, hipped, shades, steps, tower, wing};
use super::*;

pub(super) const POOLS: &[Pool] = &[
    Pool {
        id: "newyorkcity-hamilton-fish-pool",
        deck: [-94., 40., -37., 34.],
        draw: hamilton_fish,
    },
    Pool {
        id: "newyorkcity-thomas-jefferson-pool",
        deck: [-90., 46., -34., 34.],
        draw: thomas_jefferson,
    },
    Pool {
        id: "newyorkcity-astoria-pool",
        deck: [-94., 97., -46., 62.],
        draw: astoria,
    },
    Pool {
        id: "newyorkcity-lyons-pool",
        deck: [-52., 32., -44., 67.],
        draw: lyons,
    },
    Pool {
        id: "newyorkcity-highbridge-pool",
        deck: [-64., 62., -98., 34.],
        draw: highbridge,
    },
    Pool {
        id: "newyorkcity-sunset-park-pool",
        deck: [-76., 78., -60., 60.],
        draw: sunset,
    },
    Pool {
        id: "newyorkcity-crotona-pool",
        deck: [-99., 90., -38., 38.],
        draw: crotona,
    },
    Pool {
        id: "newyorkcity-mccarren-park-pool",
        deck: [-94., 90., -44., 57.],
        draw: mccarren,
    },
    Pool {
        id: "newyorkcity-betsy-head-pool",
        deck: [-56., 90., -50., 30.],
        draw: betsy_head,
    },
    Pool {
        id: "newyorkcity-jackie-robinson-pool",
        deck: [-42., 82., -21., 33.],
        draw: jackie_robinson,
    },
    Pool {
        id: "newyorkcity-red-hook-pool",
        deck: [-68., 68., -72., 49.],
        draw: red_hook,
    },
];

const RED_BRICK: Works = Works {
    wall: [148, 80, 60],
    trim: [206, 194, 172],
    pane: [66, 84, 92],
    roof: [120, 116, 110],
};
const BUFF_BRICK: Works = Works {
    wall: [186, 142, 104],
    trim: [214, 204, 184],
    pane: [104, 138, 148],
    roof: [132, 128, 122],
};
const PLAZA: Colour = [178, 170, 160];
/// Roofs planted in recent years.
const GREEN_ROOF: Colour = [104, 122, 76];
const COPPER: Colour = [112, 158, 136];

const WEST: [f32; 2] = [-1., 0.];
const EAST: [f32; 2] = [1., 0.];
const NORTH: [f32; 2] = [0., -1.];
const SOUTH: [f32; 2] = [0., 1.];

/// Changing rooms: small windows high in the wall.
const HIGH_LIGHTS: Row = Row([2.6, 3.7], Head::Flat, [4., 1.8]);
/// A hall's tall windows.
const TALL: Row = Row([1.2, 4.2], Head::Flat, [4.5, 2.2]);
const ARCHED: Row = Row([0.6, 4.2], Head::Round, [5.4, 3.]);

/// What the basins hold at `phase`.
fn at<const N: usize>(phase: &str, table: &[(&str, [Fill; N])]) -> Option<[Fill; N]> {
    table.iter().find(|row| row.0 == phase).map(|row| row.1)
}

/// The colour of the kerbs.
fn rim(phase: &str) -> Colour {
    if phase == "today" { YELLOW } else { KERB }
}

/// The main pool with lanes and lifeguards' chairs, where there is water in it.
fn swum(s: &mut Site, main: [f32; 4], what: Fill, n: usize) {
    if what == Water {
        lanes(s, main, n);
        guards(s, main);
    }
}

fn hamilton_fish(s: &mut Site, phase: &str) -> Option<()> {
    let [main, dive] = at(
        phase,
        &[
            ("opened", [Water, Deep]),
            ("closed", [Dry, Dry]),
            ("rebuilt", [Water, Wading]),
        ],
    )?;
    let pool = [-25., 25., -14.5, 15.];
    let half = Shape::Bow([-37., 0.3], [14.8, 21.], WEST);
    deck(
        s,
        [-94., 40., -37., 34.],
        rim(phase),
        &[Basin(Shape::Box(pool), main), Basin(half, dive)],
    );
    swum(s, pool, main, 10);
    if phase == "rebuilt" {
        // A promenade of red tiles took the place of the stands.
        s.block([164, 92, 74], [-73., 0., 11., 60.], DECK_M, DECK_M + 0.06);
    } else {
        bend(s, [-37., 0.3], [25., 29.], [0.55 * PI, 1.45 * PI], 1.6);
    }
    if dive == Deep {
        boards(
            s,
            half,
            &[[-34.6, -6.], [-34.6, 0.], [-34.6, 6.]],
            WEST,
            1.6,
        );
    }
    // The pavilion by Carrère and Hastings, of 1900.
    let old = Works {
        wall: [158, 92, 70],
        trim: [220, 212, 194],
        pane: [70, 88, 94],
        roof: COPPER,
    };
    hipped(s, &old, [-91., -80., -22.5, 23.], [6.6, 2.4], &[ARCHED]);
    hipped(s, &old, [-93., -78.8, -6., 6.], [7.6, 3.], &[]);
    for x in [-93., -78.8] {
        let out = if x < -86. { WEST } else { EAST };
        let door = Opening::new(0., 5., DECK_M, DECK_M + 6., Head::Round);
        let wall = Wall::new([x, 0.], out, s.lod);
        s.window([old.pane, old.trim], wall, door);
    }
    hall(s, &RED_BRICK, [30., 38., -35., 32.], 3.6, &[HIGH_LIGHTS]);
    steps(s, [-97., 0.], EAST, 12.);
    fence(s, &[[-78., 33.], [30., 33.]]);
    fence(s, &[[-78., -36.], [30., -36.]]);
    Some(())
}

fn thomas_jefferson(s: &mut Site, phase: &str) -> Option<()> {
    let [main, dive] = at(
        phase,
        &[("opened", [Water, Deep]), ("rebuilt", [Water, Wading])],
    )?;
    let pool = [-36.5, 38., -15., 15.];
    let below = Shape::Cut([-62.5, -47., -14.5, 14.5], 4.);
    deck(
        s,
        [-90., 46., -34., 34.],
        rim(phase),
        &[Basin(Shape::Box(pool), main), Basin(below, dive)],
    );
    swum(s, pool, main, 10);
    if dive == Deep {
        boards(
            s,
            below,
            &[[-54.7, -17.], [-57.5, -17.], [-52., -17.]],
            SOUTH,
            1.4,
        );
        boards(s, below, &[[-54.7, 17.], [-57.5, 17.]], NORTH, 1.4);
    }
    let w = &RED_BRICK;
    hall(s, w, [-87., -72., -20., -6.], 4., &[TALL_LOW]);
    hall(s, w, [-87., -72., 6., 20.], 4., &[TALL_LOW]);
    gate(s, w, [-89., -71., -6., 6.], 5., [6., 4.]);
    for z in [[-32., -22.], [22., 32.]] {
        hall(s, w, [-80., -21., z[0], z[1]], 3.8, &[HIGH_LIGHTS]);
    }
    steps(s, [-93., 0.], EAST, 10.);
    fence(s, &[[-21., -33.], [45., -33.], [45., 33.], [-21., 33.]]);
    Some(())
}

/// As `TALL`, in a hall no higher than its changing rooms.
const TALL_LOW: Row = Row([1., 3.1], Head::Flat, [3.6, 1.7]);

fn astoria(s: &mut Site, phase: &str) -> Option<()> {
    let splash = Spray([[214, 150, 84], [226, 204, 160]]);
    let [main, dive, wade] = at(
        phase,
        &[
            ("opened", [Water, Deep, Wading]),
            ("drained", [Water, Dry, Wading]),
            ("plaza", [Water, Paved(PLAZA), Wading]),
            ("closed", [Dry, Paved(PLAZA), splash]),
            ("today", [Water, Paved(PLAZA), splash]),
        ],
    )?;
    let pool = [-50.5, 50.5, -24., 26.];
    let below = Shape::Half([-60., 1.], 25., WEST);
    deck(
        s,
        [-94., 97., -46., 62.],
        rim(phase),
        &[
            Basin(Shape::Box(pool), main),
            Basin(below, dive),
            Basin(Shape::Half([61., 1.], 25., EAST), wade),
        ],
    );
    if main == Water {
        cross_lanes(s, pool, 20);
        guards(s, pool);
    }
    diving_tower(s, [-88., 1.]);
    if dive == Deep {
        boards(s, below, &[[-57.6, -10.], [-57.6, 12.]], WEST, 3.);
    }
    let w = &BUFF_BRICK;
    hall(s, w, [-50., 52., 47., 60.], 5., &[HIGH_LIGHTS]);
    hall(s, w, [-46., 48., 50., 60.], 8., &[]);
    glazed(s, [-46., 48.], 50., [5.6, 7.4], NORTH);
    hall(s, w, [-10., 9., 44., 61.], 8.6, &[TALL]);
    glazed(s, [-8., 7.], 44., [5.2, 7.6], NORTH);
    steps(s, [-0.5, 65.], NORTH, 16.);
    // The filter house, round at both ends, under the stands' wall.
    hall(s, w, [-20., 18., -43., -34.], 3.6, &[HIGH_LIGHTS]);
    for x in [-20., 18.] {
        drum(s, w, [x, -38.5], [4.5, 3.6], 0);
    }
    stand(s, STANDS, [-50., -11., 36., 44.], SOUTH, 2.4);
    stand(s, STANDS, [10., 50., 36., 44.], SOUTH, 2.4);
    bend(s, [-60., 1.], [28.5, 33.], [0.56 * PI, 0.92 * PI], 2.4);
    bend(s, [-60., 1.], [28.5, 33.], [1.08 * PI, 1.44 * PI], 2.4);
    bend(s, [61., 1.], [28.5, 33.], [-0.44 * PI, 0.44 * PI], 2.4);
    fence(s, &[[-93., -45.], [-24., -45.]]);
    fence(s, &[[22., -45.], [96., -45.], [96., 61.], [52., 61.]]);
    fence(s, &[[-93., -45.], [-93., 61.], [-50., 61.]]);
    Some(())
}

/// Astoria's concrete tower of three platforms, 32 feet to the highest.
fn diving_tower(s: &mut Site, [x, z]: [f32; 2]) {
    let white = [222, 218, 206];
    let top = DECK_M + 9.8;
    for side in [-1.5, 1.5] {
        s.taper(white, [x + 0.6, z + side, 3., 0.5], DECK_M, top, [1.8, 0.5]);
    }
    for (high, reach) in [(3., 5.4), (6., 4.4), (9.8, 5.4)] {
        let y = DECK_M + high;
        let at = [x + 0.5 * reach - 0.4, z, reach, 2.6];
        s.block(white, at, y - 0.35, y);
        for side in [-1.2, 1.2] {
            let rail = |u: f32| Vec3::new(u, y + 1., z + side);
            s.rod(METAL, rail(x - 0.8), rail(x + reach - 1.2), 0.05);
        }
    }
    s.rod(
        METAL,
        Vec3::new(x - 1., DECK_M, z),
        Vec3::new(x - 1., top + 1., z),
        0.12,
    );
}

/// A band of glass blocks along `x` on the face at `z` that looks `out`.
fn glazed(s: &mut Site, [x0, x1]: [f32; 2], z: f32, [lo, hi]: [f32; 2], out: [f32; 2]) {
    if !s.near() {
        return;
    }
    let wall = Wall::new([0.5 * (x0 + x1), z], out, s.lod);
    let half = 0.5 * (x1 - x0) - 0.4;
    let block = s.m.part([164, 196, 196]);
    wall.rib(block, [-half, half], [DECK_M + lo, DECK_M + hi], 0.1);
}

fn lyons(s: &mut Site, phase: &str) -> Option<()> {
    let [main, dive, wade] = at(
        phase,
        &[
            ("opened", [Water, Deep, Wading]),
            ("closed", [Dry, Dry, Dry]),
            ("today", [Water, Derelict, Paved([158, 92, 74])]),
        ],
    )?;
    let pool = [-25., 25., -15., 15.];
    let below = Shape::Box([4.5, 25., 25.5, 54.5]);
    deck(
        s,
        [-52., 32., -44., 67.],
        rim(phase),
        &[
            Basin(Shape::Box(pool), main),
            Basin(below, dive),
            Basin(Shape::Box([-24.5, -4.5, 25.5, 54.5]), wade),
        ],
    );
    if main == Water {
        cross_lanes(s, pool, 14);
        guards(s, pool);
    }
    if dive == Deep {
        boards(s, below, &[[10., 57.], [15., 57.], [20., 57.]], NORTH, 1.6);
    }
    let w = &RED_BRICK;
    hall(s, w, [-37., 16., -42., -27.], 5., &[TALL]);
    wing(s, w, Shape::Half([16., -34.5], 7.5, EAST), 5.);
    hall(s, w, [-50., -36., -30., 65.], 5., &[TALL]);
    hall(s, w, [-51., -35.5, 13., 28.], 6.4, &[ARCHED]);
    drum(s, w, [-43., -36.], [7.2, 9.4], 14);
    let crown = DECK_M + 9.4;
    s.turn(
        COPPER,
        [-43., -36.],
        &[(6., crown), (3., crown + 0.8), (0., crown + 1.)],
    );
    stand(s, STANDS, [-24., 24., 59.6, 65.], SOUTH, 2.);
    steps(s, [-43., -47.], SOUTH, 9.);
    fence(s, &[[24., -43.], [31., -43.], [31., 66.], [-36., 66.]]);
    Some(())
}

fn highbridge(s: &mut Site, phase: &str) -> Option<()> {
    let jets = Spray([[142, 190, 212], [164, 206, 224]]);
    let [main, wade] = at(
        phase,
        &[("opened", [Water, Wading]), ("today", [Water, jets])],
    )?;
    let pool = [-35., 34.5, -24.5, 25.5];
    deck(
        s,
        [-64., 62., -98., 34.],
        rim(phase),
        &[
            Basin(Shape::Box(pool), main),
            Basin(Shape::Box([-35., 34.5, -61.5, -32.5]), wade),
        ],
    );
    cross_lanes(s, [-35., 20., -24.5, 25.5], 14);
    guards(s, pool);
    boards(
        s,
        Shape::Box(pool),
        &[[37., -12.], [37., 0.], [37., 12.]],
        WEST,
        1.2,
    );
    let w = &BUFF_BRICK;
    hall(s, w, [-45., -10., -88., -71.], 5.5, &[TALL]);
    hall(s, w, [8., 42., -88., -71.], 5.5, &[TALL]);
    hall(
        s,
        w,
        [-10., 8., -97., -71.],
        8.2,
        &[Row([1., 6.4], Head::Flat, [3.6, 2.])],
    );
    hall(s, w, [-53., -45., -90., -71.], 4., &[HIGH_LIGHTS]);
    hall(s, w, [42., 53., -90., -71.], 4., &[HIGH_LIGHTS]);
    // Terraces with rounded ends run out from both sides of the bathhouse.
    wing(s, w, Shape::Half([-50., -66.], 6., WEST), 3.);
    hall(s, w, [-50., -41., -72., -60.], 3., &[]);
    wing(s, w, Shape::Half([50., -66.], 6., EAST), 3.);
    hall(s, w, [41., 50., -72., -60.], 3., &[]);
    stand(s, STANDS, [42., 50., -56., 30.], EAST, 2.4);
    steps(s, [-1., -101.], SOUTH, 12.);
    fence(s, &[[-63., -59.], [-63., 33.], [61., 33.], [61., -59.]]);
    Some(())
}

fn sunset(s: &mut Site, phase: &str) -> Option<()> {
    let spring = Spray([[120, 176, 200], [206, 222, 224]]);
    let [main, dive, wade] = at(
        phase,
        &[
            ("opened", [Water, Deep, Wading]),
            ("closed", [Dry, Dry, Dry]),
            ("reopened", [Water, Sand, Wading]),
            ("fountain", [Water, Sand, spring]),
            ("today", [Water, Turf, spring]),
        ],
    )?;
    let pool = [-39., 40., -25., 25.];
    let below = Shape::Half([-47.5, 0.], 24.5, WEST);
    deck(
        s,
        [-76., 78., -60., 60.],
        rim(phase),
        &[
            Basin(Shape::Box(pool), main),
            Basin(below, dive),
            Basin(Shape::Half([49.5, 0.], 24.5, EAST), wade),
        ],
    );
    swum(s, pool, main, 16);
    if dive == Deep {
        boards(s, below, &[[-45., -8.], [-45., 0.], [-45., 8.]], WEST, 1.6);
    }
    let w = &Works {
        roof: [128, 84, 70],
        ..RED_BRICK
    };
    hipped(s, w, [-41., 41., 42., 57.], [5., 1.8], &[HIGH_LIGHTS]);
    for x in [[-47., -39.], [40., 49.]] {
        hipped(s, w, [x[0], x[1], 35., 57.5], [5., 2.], &[TALL]);
    }
    drum(s, &RED_BRICK, [2., 49.], [10., 8.2], 16);
    let crown = DECK_M + 8.2;
    s.turn(
        w.roof,
        [2., 49.],
        &[(9.6, crown), (5., crown + 1.2), (0., crown + 1.6)],
    );
    if phase == "today" {
        shades(s, [222, 214, 192], [-33., -8., 32., 39.], 3);
        shades(s, [222, 214, 192], [11., 36., 32., 39.], 3);
    }
    stand(s, [92, 132, 168], [-38., 35., -44., -35.], NORTH, 2.8);
    steps(s, [2., 63.], NORTH, 12.);
    hall(s, &RED_BRICK, [-12., 8., -58., -45.], 4., &[HIGH_LIGHTS]);
    fence(
        s,
        &[
            [-47., 59.],
            [-75., 59.],
            [-75., -59.],
            [77., -59.],
            [77., 59.],
            [49., 59.],
        ],
    );
    Some(())
}

fn crotona(s: &mut Site, phase: &str) -> Option<()> {
    let sun = Spray([[84, 132, 184], [226, 186, 84]]);
    let [main, dive] = at(
        phase,
        &[
            ("opened", [Water, Deep]),
            ("closed", [Dry, Dry]),
            ("today", [Water, sun]),
        ],
    )?;
    let pool = [-50., 50., -18.5, 18.5];
    let below = Shape::Half([-60., 0.], 24., WEST);
    deck(
        s,
        [-99., 90., -38., 38.],
        rim(phase),
        &[Basin(Shape::Box(pool), main), Basin(below, dive)],
    );
    swum(s, pool, main, 12);
    if dive == Deep {
        boards(
            s,
            below,
            &[[-57.6, -8.], [-57.6, 0.], [-57.6, 8.]],
            WEST,
            1.6,
        );
    }
    bend(s, [-60., 0.], [28., 37.], [0.5 * PI, 1.5 * PI], 3.6);
    stand(s, STANDS, [-60., 50., -34., -26.], NORTH, 2.8);
    let w = &RED_BRICK;
    hall(s, w, [-56., -18., 26., 36.], 4., &[HIGH_LIGHTS]);
    let lofty = Row([1.2, 3.8], Head::Round, [4.6, 2.4]);
    hall(s, w, [58., 66., -21., 31.], 5., &[lofty]);
    hall(s, w, [80., 88., -21., 31.], 5., &[lofty]);
    hall(s, w, [66., 80., 21., 31.], 5., &[lofty]);
    gate(s, w, [66., 80., -29., -20.], 9., [7., 6.6]);
    for x in [64., 82.] {
        tower(s, w, [x, -24.5], 5., 12.);
    }
    steps(s, [73., -41.], SOUTH, 14.);
    fence(s, &[[-18., 37.], [56., 37.]]);
    Some(())
}

fn mccarren(s: &mut Site, phase: &str) -> Option<()> {
    let [main, dive, wade] = at(
        phase,
        &[
            ("opened", [Water, Deep, Wading]),
            ("empty", [Derelict, Derelict, Derelict]),
            ("today", [Water, Sand, Paved(PLAZA)]),
        ],
    )?;
    let whole = [-50.5, 50.5, -24., 26.];
    // Rebuilt round a beach: the pool keeps three sides of the old one.
    let bay = Shape::Ring(&[
        [-50.5, -24.],
        [50.5, -24.],
        [50.5, 24.],
        [25., 24.],
        [25., 1.],
        [-24., 1.],
        [-24., 24.],
        [-50.5, 24.],
    ]);
    let today = phase == "today";
    let swim = if today { bay } else { Shape::Box(whole) };
    let below = Shape::Half([60., 1.], 24.5, EAST);
    deck(
        s,
        [-94., 90., -44., 57.],
        rim(phase),
        &[
            Basin(swim, main),
            Basin(below, dive),
            Basin(Shape::Half([-66., 1.], 24.5, WEST), wade),
        ],
    );
    if today {
        lanes(s, [-24., 50., -24., 1.], 8);
        guards(s, [-50.5, 50.5, -24., 24.]);
    } else {
        swum(s, whole, main, 16);
    }
    if dive == Deep {
        boards(s, below, &[[57.6, -8.], [57.6, 1.], [57.6, 10.]], EAST, 1.6);
    }
    let w = &if phase == "empty" {
        // Painted red against the graffiti, its windows boarded.
        Works {
            wall: [132, 62, 52],
            trim: [150, 128, 112],
            pane: [92, 76, 66],
            roof: [96, 94, 88],
        }
    } else {
        RED_BRICK
    };
    for x in [[-50., -16.], [17., 52.]] {
        hall(s, w, [x[0], x[1], 30., 40.], 3., &[]);
    }
    let clerestory = Row([3.6, 5.], Head::Flat, [4., 2.6]);
    for x in [[-60., -14.], [14., 60.]] {
        hall(s, w, [x[0], x[1], 40., 52.], 6., &[clerestory]);
    }
    // The great gate: three arches between two towers.
    gate(s, w, [-14., 14., 44., 54.], 11., [12., 9.]);
    for x in [-14.5, 14.5] {
        tower(s, w, [x, 49.], 6., 13.);
    }
    for x in [[-73., -62.], [66., 73.]] {
        hall(s, w, [x[0], x[1], 41., 51.], 4., &[HIGH_LIGHTS]);
    }
    steps(s, [0., 60.], NORTH, 22.);
    for x in [-19., 20.] {
        hipped(s, w, [x - 4., x + 4., -43., -35.], [4., 1.8], &[TALL_LOW]);
    }
    stand(s, STANDS, [-15., 16., -42., -34.], NORTH, 2.4);
    fence(s, &[[-23., -43.], [-93., -43.], [-93., 56.], [-73., 56.]]);
    fence(s, &[[24., -43.], [89., -43.], [89., 56.], [73., 56.]]);
    Some(())
}

fn betsy_head(s: &mut Site, phase: &str) -> Option<()> {
    let [main, dive] = at(
        phase,
        &[
            ("opened", [Water, Deep]),
            ("bathhouse", [Water, Deep]),
            ("closed", [Dry, Dry]),
            ("sand", [Water, Sand]),
            ("today", [Water, Turf]),
        ],
    )?;
    let pool = [-50., 50., -25., 25.];
    let below = Shape::Box([59., 75., -26.5, 24.5]);
    deck(
        s,
        [-56., 90., -50., 30.],
        rim(phase),
        &[Basin(Shape::Box(pool), main), Basin(below, dive)],
    );
    if main == Water {
        cross_lanes(s, pool, 20);
        guards(s, pool);
    }
    if dive == Deep {
        boards(
            s,
            below,
            &[[56.6, -12.], [56.6, 0.], [56.6, 12.]],
            EAST,
            1.6,
        );
    }
    let w = &BUFF_BRICK;
    if phase == "opened" {
        // The first bathhouse, an older one made over, which burned in 1937.
        hall(s, &RED_BRICK, [-46., 46., -48., -36.], 4.4, &[HIGH_LIGHTS]);
    } else {
        hall(s, w, [-50., 53., -49., -34.], 4., &[]);
        glazed(s, [-36., 38.], -34., [1.2, 3.2], SOUTH);
        glazed(s, [-36., 38.], -49., [1.2, 3.2], NORTH);
        canopy(s);
    }
    steps(s, [1., -53.], SOUTH, 16.);
    stand(s, [84, 128, 170], [79., 88., -25., 16.], EAST, 3.2);
    fence(
        s,
        &[
            [-50., -49.],
            [-55., -49.],
            [-55., 29.],
            [89., 29.],
            [89., -49.],
            [53., -49.],
        ],
    );
    Some(())
}

/// Betsy Head's roof over the bathhouse terrace, borne on eight parabolic arches of concrete.
fn canopy(s: &mut Site) {
    let pale = [216, 208, 190];
    let foot = DECK_M + 4.;
    let top = DECK_M + 11.4;
    s.block(pale, [0., -41.5, 78., 16.], top, top + 0.45);
    let n = s.steps(12, 8, 4);
    for x in bays(80., 8) {
        let rib = |k: usize| {
            let t = 2. * k as f32 / n as f32 - 1.;
            Vec3::new(x, foot + (top - foot) * (1. - t * t), -41.5 + 6.6 * t)
        };
        for k in 0..n {
            s.beam(pale, rib(k), rib(k + 1), 0.32);
        }
    }
}

fn jackie_robinson(s: &mut Site, phase: &str) -> Option<()> {
    let [main, dive] = at(
        phase,
        &[
            ("opened", [Water, Deep]),
            ("closed", [Dry, Dry]),
            ("today", [Water, Play]),
        ],
    )?;
    let pool = [-24., 37., -13., 12.5];
    // The south end is round.
    let shape = Shape::Ring(&[
        [37., -13.],
        [37., 12.5],
        [-24., 12.5],
        [-29.2, 11.4],
        [-33.4, 8.2],
        [-36., 3.6],
        [-36.4, -0.2],
        [-36., -4.],
        [-33.4, -8.6],
        [-29.2, -11.9],
        [-24., -13.],
    ]);
    let cut = Shape::Ring(&[[42., -13.], [60., -13.], [77., -2.], [77., 13.], [42., 13.]]);
    deck(
        s,
        [-42., 82., -21., 33.],
        rim(phase),
        &[Basin(shape, main), Basin(cut, dive)],
    );
    swum(s, pool, main, 9);
    if dive == Deep {
        boards(s, cut, &[[39.6, -7.], [39.6, 0.], [39.6, 7.]], EAST, 1.6);
    }
    let w = &if phase == "today" {
        Works {
            roof: GREEN_ROOF,
            ..RED_BRICK
        }
    } else {
        RED_BRICK
    };
    hall(s, w, [-34., 74., 17., 31.5], 5.3, &[ARCHED]);
    // Half-round buttresses stand along the street front.
    for x in bays(104., 12) {
        drum(s, w, [x + 20., 31.4], [0.9, 5.3], 0);
    }
    for x in [-29., 10., 33., 73.] {
        drum(s, w, [x, 28.], [4.2, 8.], 6);
    }
    hall(
        s,
        w,
        [12., 31., 16., 32.],
        7.,
        &[Row([0.4, 5.4], Head::Round, [6.3, 4.2])],
    );
    steps(s, [21.5, 36.], NORTH, 14.);
    stand(s, STANDS, [-24., 40., -20., -15.5], NORTH, 1.6);
    fence(
        s,
        &[
            [-34., 32.],
            [-41., 32.],
            [-41., -20.5],
            [81., -20.5],
            [81., 32.],
        ],
    );
    Some(())
}

fn red_hook(s: &mut Site, phase: &str) -> Option<()> {
    let flower = Spray([[176, 74, 66], [120, 190, 208]]);
    let [main, dive] = at(
        phase,
        &[
            ("opened", [Water, Deep]),
            ("closed", [Dry, Dry]),
            ("rebuilt", [Water, flower]),
        ],
    )?;
    let pool = [-50., 50., -20., 18.5];
    let below = Shape::Cut([-22.5, 23., -54.5, -35.], 4.);
    deck(
        s,
        [-68., 68., -72., 49.],
        rim(phase),
        &[Basin(Shape::Box(pool), main), Basin(below, dive)],
    );
    swum(s, pool, main, 12);
    if dive == Deep {
        boards(
            s,
            below,
            &[[-10., -57.], [0., -57.], [10., -57.]],
            SOUTH,
            1.6,
        );
        stand(s, STANDS, [-25., 23., -71., -62.], NORTH, 2.6);
    } else {
        for (i, x) in bays(48., 5).enumerate() {
            let tone = [[64, 156, 164], [70, 112, 170]][i % 2];
            stand(s, tone, [x - 5.4, x + 3.4, -71., -62.], NORTH, 2.6);
        }
    }
    hall(s, &RED_BRICK, [-32., -26., -70., -62.], 3.4, &[]);
    hall(s, &RED_BRICK, [25., 32., -70., -62.], 3.4, &[]);
    let w = &RED_BRICK;
    hall(s, w, [-67., 67., 34., 46.], 4., &[HIGH_LIGHTS]);
    for x in [[-67., -60.], [60., 67.]] {
        hall(s, w, [x[0], x[1], 14., 34.], 4., &[HIGH_LIGHTS]);
    }
    for x in [[-47., -24.], [24., 48.]] {
        hall(
            s,
            w,
            [x[0], x[1], 33., 48.],
            6.4,
            &[Row([1.2, 5.2], Head::Flat, [4.6, 2.8])],
        );
    }
    if phase == "rebuilt" {
        gate(s, w, [-10., 10., 32.5, 47.], 7.4, [8., 5.6]);
    }
    steps(s, [0., 52.], NORTH, 14.);
    fence(s, &[[-67., 14.], [-67., -71.], [67., -71.], [67., 14.]]);
    Some(())
}
