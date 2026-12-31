//! The sewage plant: concrete walls in the river with rows of arches like the viaduct's behind them,
//! three great blue ones at the south end, the wharf along their foot, and the stacks.
use super::*;

const SHADE: Colour = [44, 46, 50];
const BLUE: Colour = [58, 72, 116];
const EDGE: Colour = [206, 199, 184];
const WHITE_STACK: Colour = [232, 232, 226];
const GREEN_STEEL: Colour = [64, 112, 86];
/// The ground among the trees at the water's edge, in the wall's recess.
pub(super) const GROVE_M: f32 = 3.2;
pub(super) const GROVE: [f32; 4] = [16., 119., -109., -68.];
/// The arches' bay (m), and the parapet's height.
const BAY_M: f32 = 12.6;
const PARAPET_M: f32 = 1.1;
/// Where the steps go up from the park to the courts at its south end.
pub(super) const STEPS_Z: [f32; 2] = [16., 26.];
/// Where the two bridges come in, from and to along the inland edge.
const GATES: [[f32; 2]; 2] = [[-273., -259.], [247., 275.]];

pub(super) fn draw(s: &mut Site) {
    s.polygon(CONCRETE, &SOUTH.map(Vec2::from), BED_M, COURTS_M);
    walls(s, &NORTH.map(Vec2::from));
    let [x0, x1, z0, z1] = GROVE;
    s.block(
        CONCRETE,
        [0.5 * (x0 + x1), 0.5 * (z0 + z1), x1 - x0, z1 - z0],
        BED_M,
        GROVE_M,
    );
    south_arches(s);
    arcades(s);
    parapets(s);
    round_tower(s);
    stair_tower(s);
    wharf(s);
    stacks(s);
    sludge_boat(s);
}

/// The plant's walls under the lawns, whose roof [`super::roof`] lays, with holes for the pools.
fn walls(s: &mut Site, ring: &[Vec2]) {
    let turn = area(ring).signum();
    let part = s.m.part(CONCRETE);
    for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        let quad = [
            point(a, BED_M),
            point(b, BED_M),
            point(b, LAWN_M),
            point(a, LAWN_M),
        ];
        face(part, &quad, point(-(b - a).perp() * turn, 0.));
    }
    prism_colliders(&mut s.m, ring, BED_M, LAWN_M);
}

/// Three great arches over the river and three more on the south wall, closed with blue panels.
fn south_arches(s: &mut Site) {
    let walls = [
        (Wall::new([-259.5, -107.], [0., -1.], s.lod), 103., 3),
        (Wall::new([-311., -13.7], [-1., 0.], s.lod), 186., 5),
    ];
    for (wall, long, n) in walls {
        let bay = long / n as f32;
        for u in bays(long, n) {
            let arch = Opening::new(u, 22.6, 2., 13.3, Head::Round);
            wall.pane(s.m.part(BLUE), arch, 0.12);
            if s.near() {
                wall.frame(s.m.part(EDGE), arch, 0.7, 0.35);
                // A row of slots under the coping.
                for v in [-0.3, -0.1, 0.1, 0.3] {
                    let mid = u + v * bay;
                    let slot = Opening::new(mid, 4.6, 17.4, 18.1, Head::Flat);
                    wall.pane(s.m.part(SHADE), slot, 0.12);
                }
            }
        }
        for k in 0..=n {
            let u = long * (k as f32 / n as f32 - 0.5);
            let [a, b] = [u - 1.6, u + 1.6].map(|v| v.clamp(-0.5 * long, 0.5 * long));
            wall.rib(s.m.part(EDGE), [a, b], [0., COURTS_M], 0.7);
        }
        let ends = [-0.5 * long, 0.5 * long];
        wall.rib(s.m.part(EDGE), ends, [COURTS_M - 1.5, COURTS_M], 0.9);
    }
}

/// The long walls' two rows of arches, whose dark openings let air into the plant.
fn arcades(s: &mut Site) {
    // Each wall's middle, the way it faces and the number of its bays.
    let walls: [([f32; 2], [f32; 2], usize); 5] = [
        ([-103., -104.4], [0., -1.], 16),
        ([64., -68.], [0., -1.], 7),
        ([173.5, -78.], [0., -1.], 9),
        ([235., -17.], [1., 0.], 9),
        ([295.5, 87.5], [1., 0.], 6),
    ];
    for (at, out, n) in walls {
        let wall = Wall::new(at, out, s.lod);
        let long = BAY_M * n as f32;
        for (i, u) in bays(long, n).enumerate() {
            let high = Opening::new(u, 9.8, 9.7, 14.6, Head::Round);
            wall.pane(s.m.part(SHADE), high, 0.1);
            let low = Opening::new(u, 6.4, 3.6, 6.8, Head::Round);
            let has_low = i > 0 && i + 1 < n;
            if has_low {
                wall.pane(s.m.part(SHADE), low, 0.1);
            }
            if s.near() {
                wall.frame(s.m.part(EDGE), high, 0.45, 0.3);
                if has_low {
                    wall.frame(s.m.part(EDGE), low, 0.35, 0.3);
                }
            }
        }
        if s.near() {
            let ends = [-0.5 * long, 0.5 * long];
            wall.rib(s.m.part(EDGE), ends, [16.4, 16.8], 0.15);
            for k in 0..=n {
                let u = long * (k as f32 / n as f32 - 0.5);
                wall.rib(s.m.part(EDGE), [u - 0.4, u + 0.4], [2.5, 16.4], 0.2);
            }
        }
    }
}

/// The concrete parapet round the roof, open where a bridge comes in.
fn parapets(s: &mut Site) {
    let rings: [(&[[f32; 2]], f32); 2] = [(&SOUTH, COURTS_M), (&NORTH, LAWN_M)];
    for (ring, y) in rings {
        for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            // The two parts of the roof meet along one wall, which has only the upper one's.
            if y == LAWN_M && a[0] == -208. && b[0] == -208. {
                continue;
            }
            let open = if a[0] == b[0] && a[0] == -208. {
                // The steps between the two levels.
                let at = |z: f32| Vec2::new(a[0], z);
                vec![[at(a[1]), at(STEPS_Z[0])], [at(STEPS_Z[1]), at(b[1])]]
            } else {
                outside_gates(*a, *b)
            };
            for [a, b] in open {
                s.strip(CONCRETE, [a, b], [y, y + PARAPET_M], 0.35);
                if s.near() {
                    s.strip(EDGE, [a, b], [y + PARAPET_M, y + PARAPET_M + 0.12], 0.55);
                }
            }
        }
    }
}

/// The parts of the wall from `a` to `b` with no gate in them.
fn outside_gates(a: [f32; 2], b: [f32; 2]) -> Vec<[Vec2; 2]> {
    let [a, b] = [Vec2::from(a), Vec2::from(b)];
    let [west, east] = if a.x < b.x { [a, b] } else { [b, a] };
    let at = |x: f32| west.lerp(east, (x - west.x) / (east.x - west.x));
    let gate = GATES.iter().find(|[g0, g1]| {
        west.x <= *g0 && *g1 <= east.x && west.y > 60. && (east.y - west.y).abs() < 20.
    });
    match gate {
        Some(&[g0, g1]) => vec![[west, at(g0)], [at(g1), east]],
        None => vec![[a, b]],
    }
}

/// The round concrete tower at the south-east corner.
fn round_tower(s: &mut Site) {
    let at = [-322., 42.];
    s.turn(CONCRETE, at, &[(10.8, BED_M), (10.8, 26.3), (0., 26.35)]);
    s.ring(CONCRETE, at.into(), [10.1, 10.8], 26.3, 27.7);
    if s.near() {
        for k in 0..5 {
            let wall = Wall::round(at.into(), 10.78, PI * (0.72 + 0.14 * k as f32), s.lod);
            let slot = Opening::new(0., 1.3, 4., 22., Head::Flat);
            wall.pane(s.m.part(SHADE), slot, 0.12);
        }
    }
}

/// The stairs from the park down to the trees by the water, round a concrete shaft.
fn stair_tower(s: &mut Site) {
    let [x, z] = [66., -73.];
    s.turn(CONCRETE, [x, z], &[(2.4, 0.), (2.4, 24.5), (0., 24.6)]);
    s.block(
        GREEN_STEEL,
        [x, z + 1.5, 8., 7.],
        LAWN_M - 0.2,
        LAWN_M + 0.1,
    );
    if !s.near() {
        return;
    }
    for i in 0..5 {
        let y = GROVE_M + 3.1 * i as f32;
        let side = if i % 2 == 0 { 1. } else { -1. };
        let [a, b] = [-side, side].map(|k| Vec2::new(x + 4.2 * k, z - 3.4));
        s.beam(GREEN_STEEL, point(a, y), point(b, y + 3.1), 0.35);
        s.block(
            GREEN_STEEL,
            [x + 4.2 * side, z - 1.5, 2.4, 5.4],
            y + 2.95,
            y + 3.15,
        );
    }
    for k in [-1., 1.] {
        let foot = Vec2::new(x + 5.2 * k, z - 4.);
        s.rod(GREEN_STEEL, point(foot, 0.), point(foot, LAWN_M + 1.), 0.16);
    }
}

/// The timber wharf along the foot of the river wall, on piles.
fn wharf(s: &mut Site) {
    let [x0, x1] = [-312., 14.];
    let mid = 0.5 * (x0 + x1);
    s.with_finish(Finish::Planking, |s| {
        s.block(TIMBERS, [mid, -109., x1 - x0, 4.4], 1.9, 2.5);
    });
    let n = s.steps(66, 22, 0);
    for i in 0..n {
        let x = x0 + (x1 - x0) * (i as f32 + 0.5) / n as f32;
        s.rod(
            TIMBERS,
            Vec3::new(x, BED_M, -110.9),
            Vec3::new(x, 3.1, -110.9),
            0.3,
        );
    }
}

/// The boilers' white stack at the south end, and the cluster of rusty ones on the bus loop's
/// island.
pub(super) fn stacks(s: &mut Site) {
    s.turn(
        WHITE_STACK,
        [-297., 73.],
        &[(2., COURTS_M), (1.7, 51.6), (1.4, 51.8), (0., 51.8)],
    );
    for x in [154.5, 160.5] {
        for z in [61.5, 68., 74.5] {
            s.turn(RUST, [x, z], &[(2.3, LAWN_M), (2.1, 48.4), (0., 48.5)]);
        }
    }
    if s.near() {
        for y in [28., 38., 46.] {
            s.block(RUST, [157.5, 68., 8.4, 15.4], y, y + 0.5);
        }
    }
}

/// The city's tanker that takes the sludge away, at the wharf.
fn sludge_boat(s: &mut Site) {
    use super::intrepid::hulls::{Station, hull};
    const HULL: Colour = [152, 162, 164];
    const BOOT: Colour = [44, 50, 58];
    const CABIN: Colour = [230, 230, 224];
    const DECK: Colour = [122, 72, 62];
    const YELLOW: Colour = [224, 178, 62];
    // From the keel up to the waterline and the deck.
    let cut = |x: f32, half: f32, deck: f32| {
        Station(x, [[-3.4, 0.7 * half], [0.3, 0.96 * half], [deck, half]])
    };
    let stations = [
        cut(-162., 4.6, 3.6),
        cut(-154., 6.4, 3.4),
        cut(-84., 6.4, 3.4),
        cut(-74., 4., 4.2),
        cut(-68., 0.4, 5.2),
    ];
    let z = -118.4;
    hull(s, z, &stations, &[BOOT, HULL], DECK);
    s.m.collide(Vec3::new(-116., 0.2, z), Vec3::new(88., 7.4, 11.));
    s.block(CABIN, [-151., z, 13., 9.4], 3.4, 6.4);
    s.block(CABIN, [-150., z, 9., 8.], 6.4, 9.2);
    s.block(CABIN, [-148.5, z, 5., 9.], 9.2, 11.6);
    s.block([44, 76, 134], [-155., z, 3., 3.], 6.4, 12.6);
    if s.near() {
        s.block(SHADE, [-145.95, z, 0.1, 8.4], 10.1, 11.1);
        for (foot, tip) in [([-118., 3.4], [-108., 13.]), ([-96., 3.4], [-103., 11.])] {
            let [a, b] = [foot, tip].map(|[x, y]| Vec3::new(x, y, z));
            s.beam(YELLOW, a, a + 5. * Vec3::Y, 0.35);
            s.beam(YELLOW, a + 5. * Vec3::Y, b, 0.25);
        }
        for i in 0..7 {
            s.block(YELLOW, [-138. + 9. * i as f32, z + 2., 2.2, 1.6], 3.4, 4.3);
        }
        s.rod(
            TIMBERS,
            Vec3::new(-90., 3.9, z),
            Vec3::new(-138., 3.9, z),
            0.25,
        );
    }
}
