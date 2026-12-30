//! The galleries where the boilers were: a well in the middle, open to the Turbine Hall and to the
//! river front, and on the floor above the street three rooms to each side of it.
use super::*;

const LINING: Colour = [168, 166, 160];
const BOARDS: Colour = [136, 104, 70];
const BRONZE: Colour = [122, 88, 50];

/// The well between its side walls and its ceiling, and the picture floor and its ceiling.
const WELL: f32 = 13.;
const WELL_TOP: f32 = 14.;
const LEVEL: [f32; 2] = [6., 12.];
/// The rooms' sides, from the river wall to the hall's.
const ROOMS_Z: [f32; 2] = [-49.2, -34.4];
/// The way from the well through every room: its sides and its head.
const WAY: &[[f32; 3]] = &[[-44.8, -39.8, 9.8]];
/// The edge of the deck that crosses the well at the picture floor, by the open slot.
const DECK_Z: f32 = -39.2;
/// The doors on the river front.
const RIVER_DOORS: &[[f32; 3]] = &[[-12.4, -7.6, 4.2]];
/// The two suites: their wings and their rooms along `x`.
const SUITES: [[f32; 4]; 2] = [[WEST, -WELL, -80.9, -14.], [WELL, EAST, 14., 72.8]];

/// The modern half of the parodies, by the year of the original.
const WORKS: [Work; 26] = [
    ("parody-sunrise", 1.301, 1872),
    ("parody-boating", 1.325, 1874),
    ("parody-dance-class", 0.925, 1874),
    ("parody-folies-bergere", 1.340, 1882),
    ("parody-grande-jatte", 1.501, 1884),
    ("parody-sunflowers", 0.792, 1889),
    ("parody-bandaged-ear", 0.822, 1889),
    ("parody-starry-night", 1.264, 1889),
    ("tate-surprised", 1.240, 1891),
    ("parody-card-players", 1.256, 1892),
    ("parody-scream", 0.806, 1893),
    ("parody-chat-noir", 0.693, 1896),
    ("parody-adele", 0.808, 1907),
    ("parody-kiss", 0.789, 1908),
    ("parody-dance", 1.495, 1910),
    ("tate-blue-horse", 0.758, 1911),
    ("tate-discs", 1.000, 1912),
    ("tate-sunblind", 0.702, 1914),
    ("parody-malevich", 1.000, 1916),
    ("tate-architectonic", 0.750, 1916),
    ("tate-red-wedge", 1.249, 1919),
    ("tate-hebuterne", 0.649, 1919),
    ("tate-senecio", 0.951, 1922),
    ("parody-kandinsky", 1.000, 1923),
    ("parody-mondrian", 1.000, 1930),
    ("parody-american-gothic", 0.829, 1930),
];

/// How many of them each room has, from the west end to the east.
const SHARES: [usize; 6] = [5, 4, 4, 4, 4, 5];

pub(super) fn draw(s: &mut Site) {
    well(s);
    let mut works = WORKS.as_slice();
    for (k, wing) in SUITES.into_iter().enumerate() {
        suite(s, wing);
        let [.., a, b] = wing;
        for (j, share) in SHARES[3 * k..][..3].iter().enumerate() {
            let at = |j: usize| a + (b - a) * j as f32 / 3.;
            let (here, rest) = works.split_at(*share);
            works = rest;
            room(s, [at(j), at(j + 1)], here);
        }
    }
}

/// Three rooms in a row, with the walls between them.
fn suite(s: &mut Site, [x0, x1, a, b]: [f32; 4]) {
    let west = x0 < 0.;
    let hall = Hall {
        wing: [x0, x1, NORTH, WING_Z[0]],
        hall: [a, b, ROOMS_Z[0], ROOMS_Z[1]],
        y: LEVEL,
        top: ROOF,
        ways: if west {
            [&[], &[], &[], WAY]
        } else {
            [&[], &[], WAY, &[]]
        },
        foot: LEVEL[0],
        stone: BRICKWORK,
        lining: LINING,
        paving: BOARDS,
    };
    hall.build(&mut s.m);
    for k in 1..3 {
        let x = a + (b - a) * k as f32 / 3.;
        wall(
            &mut s.m,
            LINING,
            false,
            ROOMS_Z,
            [x - 0.3, x + 0.3],
            LEVEL,
            WAY,
        );
    }
    let room = hall.room_and(if west {
        [0., 1.1, 0., 0.]
    } else {
        [1.1, 0., 0., 0.]
    });
    for k in 0..6 {
        let x = a + (b - a) * (k as f32 + 0.5) / 6.;
        daylight(s, 0.66, v(x, LEVEL[1] - 1.4, -41.8), 13., room);
    }
}

/// What is in one room: its roof light, its seat and its pictures, on the walls to either side.
fn room(s: &mut Site, [x0, x1]: [f32; 2], works: &[Work]) {
    let [floor, ceiling] = LEVEL;
    let x = (x0 + x1) / 2.;
    let half = (x1 - x0) / 2. - 3.;
    let y = ceiling - 0.09;
    for z in [-45.6, -38.] {
        let pane = [
            v(x - half, y, z - 0.7),
            v(x + half, y, z - 0.7),
            v(x + half, y, z + 0.7),
            v(x - half, y, z + 0.7),
        ];
        face(s.m.part(DAY), &pane, Vec3::NEG_Y);
    }
    bench(s, [x, -37.6], floor, [3., 0.9]);
    // Two or three on the river's side, two on the hall's.
    let (river, hall) = works.split_at(works.len().div_ceil(2));
    let reach = (x1 - x0) / 2. - 0.6;
    for (works, z, out) in [(river, ROOMS_Z[0], 1.), (hall, ROOMS_Z[1], -1.)] {
        let side = Wall::new([x, z], [0., out], s.lod);
        let old = works.first().is_some_and(|w| w.2 < 1900);
        let frame = if old { GILT } else { EBONY };
        row(s, frame, side, [-reach, reach], floor + 2.6, 4., works);
    }
}

/// The well: its doors to the river, the decks across it, and a bronze on a block.
fn well(s: &mut Site) {
    let m = &mut s.m;
    let sides = [-WELL, WELL];
    let y = [STREET - 0.05, WELL_TOP];
    wall(m, BRICKWORK, true, sides, [NORTH, -49.4], y, RIVER_DOORS);
    wall(m, LINING, true, sides, [-49.4, ROOMS_Z[0]], y, RIVER_DOORS);
    m.hang_doors(DOORS, true, RIVER_DOORS, [NORTH + 0.5, 1.], STREET);
    solid_box(
        m,
        BRICKWORK,
        v(-WELL, WELL_TOP, NORTH),
        v(WELL, ROOF, WING_Z[0]),
    );
    deco_box(
        m,
        LINING,
        v(-WELL, WELL_TOP - 0.06, ROOMS_Z[0]),
        v(WELL, WELL_TOP, WING_Z[0]),
    );
    deco_box(
        m,
        CONCRETE,
        v(-WELL, STREET - 0.02, ROOMS_Z[0]),
        v(WELL, STREET + 0.02, WING_Z[0]),
    );
    let floor = LEVEL[0];
    let (lo, hi) = (v(-WELL, floor - 0.5, ROOMS_Z[0]), v(WELL, floor, DECK_Z));
    solid_box(m, LINING, lo, hi);
    deco_box(m, BOARDS, lo.with_y(floor), hi.with_y(floor + 0.02));
    hall::rail(s, v(-WELL, floor, DECK_Z), v(WELL, floor, DECK_Z));
    strider(s, v(3., STREET, -43.6));
    let room = [
        v(-WELL - 0.1, STREET - 0.1, NORTH - 0.1),
        v(WELL + 0.1, WELL_TOP + 0.1, WING_Z[0] + 0.1),
    ];
    for x in [-7., 7.] {
        for (y, z) in [(3.6, -44.), (11.6, -40.)] {
            daylight(s, 0.5, v(x, y, z), 13., room);
        }
    }
    let door = *s.m.doors.last().expect("the river doors");
    s.m.light_doorway(&door);
}

/// A bronze of a dragonfly in a hurry, walking upright, its wings blown to flames behind it.
fn strider(s: &mut Site, at: Vec3) {
    solid_box(
        &mut s.m,
        EBONY,
        at - v(1.3, 0.05, 0.8),
        at + v(1.3, 0.9, 0.8),
    );
    let st = Stand::new(at + Vec3::Y * 0.9, PI, 1.15);
    let n = s.steps(10, 6, 0);
    let b = s.m.part(BRONZE);
    let trunk = [
        (v(-0.15, 1.05, 0.), 0.2, 0.2),
        (v(0.05, 1.5, 0.), 0.3, 0.34),
        (v(0.15, 1.9, 0.), 0.32, 0.3),
        (v(0.18, 2.15, 0.), 0.12, 0.12),
    ];
    tube(b, &st, &trunk, n);
    for z in [-0.15, 0.15] {
        let eye = [
            (v(0.06, 2.3, z), 0.08, 0.1),
            (v(0.2, 2.34, z), 0.2, 0.22),
            (v(0.38, 2.28, z), 0.06, 0.08),
        ];
        tube(b, &st, &eye, n);
    }
    for (step, z) in [(0.62, -0.16), (-0.66, 0.16)] {
        let leg = [
            v(-0.1, 1.15, z),
            v(0.45 * step + 0.12, 0.65, z),
            v(step, 0., z),
        ];
        limb(b, &st, &leg, &[0.2, 0.15, 0.09], n);
        // The calf trails back in a fin.
        let fin = [v(0.45 * step + 0.05, 0.7, z), v(step - 0.42, 0.42, z)];
        limb(b, &st, &fin, &[0.13, 0.02], n);
    }
    for (y, z) in [(1.75, -0.3), (1.75, 0.3), (1.35, -0.26), (1.35, 0.26)] {
        let wing = [
            v(0.02, y, z),
            v(-0.5, y + 0.22, 1.7 * z),
            v(-1.05, y - 0.05, 1.3 * z),
        ];
        limb(b, &st, &wing, &[0.1, 0.17, 0.02], n);
    }
    let tail = [v(-0.15, 1.1, 0.), v(-0.6, 0.75, 0.), v(-1., 0.8, 0.)];
    limb(b, &st, &tail, &[0.17, 0.11, 0.03], n);
    s.m.collide(at + Vec3::Y * 2.2, v(1.6, 2.6, 0.9));
}
