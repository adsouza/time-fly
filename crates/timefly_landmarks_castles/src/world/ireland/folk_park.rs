//! Bunratty Folk Park: farmhouses, a weaver's shed and a forge from all over the west of Ireland, set down
//! behind the castle. `+x` is east and `+z` south.
use super::*;

const TURF: Colour = [92, 70, 52];
const HAY: Colour = [206, 180, 104];
const DOORS: [Colour; 4] = [[176, 52, 44], [52, 106, 88], [52, 88, 138], [214, 162, 62]];

/// A house: its middle, its length and width, the bearing (deg) of its length, and if it is
/// slated.
struct House([f32; 2], [f32; 2], f32, bool);

const HOUSES: [House; 11] = [
    House([-37.8, 41.6], [13.8, 5.1], 85., false),
    House([-35.5, 56.3], [17.7, 6.9], 85., false),
    House([-32.8, 24.6], [15.8, 6.7], 81., false),
    House([-36., 1.], [6., 3.4], 90., false),
    House([10.9, 36.6], [21.9, 7.8], -86., false),
    House([17.4, 4.4], [12.1, 5.4], -82., false),
    House([29., -9.6], [15.1, 6.5], -79., true),
    House([-17.2, -40.7], [10.8, 5.3], 87., false),
    House([38.4, -50.7], [11.6, 4.7], -79., false),
    House([28.7, -56.3], [14.5, 6.1], 11., true),
    House([-6., 57.], [9., 5.], 0., false),
];

pub(super) fn village(s: &mut Site) {
    for (i, h) in HOUSES.iter().enumerate() {
        s.placed(h.0.into(), h.2.to_radians(), |s| house(s, i, h.1, h.3));
    }
    // Dry stone walls round the haggards, with ricks of hay and stacks of turf.
    s.with_finish(Finish::Stone, |s| {
        for w in [
            [[-24., 64.], [-24., 14.]],
            [[-24., 14.], [-42., 14.]],
            [[2., 22.], [2., 52.]],
            [[2., 52.], [22., 54.]],
            [[8., -8.], [8., 16.]],
            [[-28., -30.], [-6., -30.]],
            [[-6., -30.], [-6., -52.]],
        ] {
            s.walling(OLD, w.map(Vec2::from), 0.7, [0., 1.3]);
        }
    });
    for (x, z) in [
        (-28., 47.),
        (-28., 34.),
        (6., 27.),
        (13., -5.),
        (-11., -36.),
    ] {
        let n = s.steps(12, 8, 6);
        let rick = [(1.7, 0.), (2., 1.6), (1.4, 2.8), (0., 3.9)];
        s.post(HAY, Vec2::new(x, z), &rick, n);
        s.taper(TURF, [x + 3.6, z + 0.5, 1.6, 3.2], 0., 1.5, [0.7, 2.6]);
    }
    for (i, (x, z)) in [
        (-14., 46.),
        (-10., 26.),
        (-14., 6.),
        (-2., -14.),
        (20., -28.),
        (-30., -52.),
        (10., -46.),
        (38., 20.),
        (36., 50.),
        (-40., -20.),
    ]
    .into_iter()
    .enumerate()
    {
        s.tree(Vec2::new(x, z), 0., 6.5 + 3. * spread(i * 3));
    }
}

/// One low house of a single row of rooms, its thatch rounded over the walls.
fn house(s: &mut Site, i: usize, [l, w]: [f32; 2], slated: bool) {
    let eaves = 2.5;
    let ridge = eaves + 0.56 * w;
    s.block(LIMEWASH, [0., 0., l, w], 0., eaves);
    if slated {
        s.gabled(LIMEWASH, [0., 0., l, w], [eaves - 0.02, ridge - 0.1]);
        s.gabled(
            SLATE,
            [0., 0., l - 0.8, w + 0.7],
            [eaves - 0.1, ridge + 0.1],
        );
    } else {
        let mid = eaves + 0.62 * (ridge - eaves);
        s.taper(
            STRAW,
            [0., 0., l + 0.6, w + 0.9],
            eaves - 0.25,
            mid,
            [l + 0.2, 0.5 * w],
        );
        s.taper(
            STRAW,
            [0., 0., l + 0.2, 0.5 * w],
            mid - 0.02,
            ridge,
            [l - 0.2, 0.6],
        );
    }
    for x in [-0.5 * l + 0.8, 0.12 * l] {
        s.block(LIMEWASH, [x, 0., 0.9, 0.8], ridge - 0.8, ridge + 0.9);
    }
    let door = DOORS[i % DOORS.len()];
    for (wall, _) in &Wall::sides([0., 0., l, w], s.lod)[..2] {
        s.window(
            [door, LIMEWASH],
            *wall,
            Opening::new(0.02 * l, 1.05, 0., 2., Head::Flat),
        );
        for u in [-0.3, 0.24, 0.38] {
            s.window(
                [DARK, door],
                *wall,
                Opening::new(u * l, 0.75, 0.9, 1.8, Head::Flat),
            );
        }
    }
}
