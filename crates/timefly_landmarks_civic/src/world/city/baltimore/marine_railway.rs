//! The marine railway at the foot of Philpot Street in Fells Point. James and Henry Muller had one
//! there by 1853. In 1866 Black caulkers and their neighbours bought a yard here for themselves,
//! the Chesapeake Marine Railway and Dry Dock Company, and kept it until 1884.
//!
//! The plan is the Sanborn insurance map's of 1880 (volume 2, sheet 45), laid over today's streets
//! to within about 9 m. `+z` runs down the railway into the dock, 13.5° west of south, and `+x`
//! toward Point Street. Heights are over the water.
use super::shipwrights::*;
use super::*;
use timefly_people::caulkers::Era;

/// The wharf's top, clear of the land that the game draws under its inland side.
const WHARF: f32 = 2.7;
const EARTH: Colour = [138, 122, 98];
const OLD_BRICK: Colour = [150, 84, 64];
const SHINGLES: Colour = [116, 104, 92];
const BOARDS: Colour = [142, 122, 98];

/// The yard and the wharves on both sides of its dock, from the north-west corner by the street.
/// The railway runs down the slot in it.
const EDGE: [[f32; 2]; 18] = [
    [-48.5, -84.],
    [25., -82.],
    [26., -56.],
    [41., -40.],
    [52., -20.],
    [49., 75.],
    [41., 76.],
    [44., 5.],
    [25.4, 2.],
    [25.4, -54.],
    [16., -54.],
    [16., 2.],
    [0., 1.],
    [0., 84.],
    [-15., 75.5],
    [-13., -17.],
    [-22., -16.],
    [-31., 36.],
];
const WEST: [f32; 2] = [-50., 40.];

const RAILS: Railway = Railway {
    x: 20.7,
    head: -55.,
    long: 104.,
    top: WHARF + 0.4,
    fall: 0.052,
    gauge: 4.2,
};

/// A schooner of the Chesapeake, built sharp.
pub(super) const SCHOONER: Vessel = Vessel {
    long: 27.,
    half_beam: 3.5,
    depth: 3.9,
    masts: &[(0.3, 21.), (-0.24, 22.5)],
};
/// Where her middle lies along the railway.
const BERTH: f32 = -31.;

pub(super) fn yard(s: &mut Site) -> Option<()> {
    let (engine, busy) = match s.phase? {
        "muller" => (false, true),
        "company" => (true, true),
        "quiet" => (true, false),
        "gone" => return Some(()),
        _ => return None,
    };
    wharf(s);
    RAILS.draw(s);
    let ends = [BERTH - 11., BERTH + 11.];
    if busy {
        let keel = RAILS.cradle(s, ends, 5.6);
        // Her bow points up the railway.
        s.set_down([RAILS.x, BERTH], -PI / 2., |s| {
            SCHOONER.draw(s, keel);
            SCHOONER.stage(s, keel, WHARF);
            s.m.crew.extend(SCHOONER.caulkers(keel, Era::Sail, 5));
        });
    } else {
        RAILS.cradle(s, [-52., -36.], 5.6);
    }
    if engine {
        engine_house(s);
    } else {
        horse_gin(s);
    }
    let smithy = Walls(Finish::Brick, OLD_BRICK, SHINGLES);
    s.set_down([14., -77.], 0., |s| {
        shed(s, [14., 7.], WHARF, [3.4, 2.4], smithy);
        s.with_finish(Finish::Brick, |s| {
            s.block(OLD_BRICK, [5.6, -1.6, 1.1, 1.1], WHARF + 3., WHARF + 7.6);
        });
    });
    let store = Walls(Finish::Timber, BOARDS, SHINGLES);
    s.set_down([-8., -72.], 0., |s| {
        shed(s, [17., 8.], WHARF, [4.2, 2.8], store);
    });
    stores(s, busy);
    Some(())
}

fn wharf(s: &mut Site) {
    let mut edge: Vec<Vec2> = EDGE.map(Vec2::from).into();
    edge.push(WEST.into());
    s.polygon(TAR, &edge, -4., WHARF - 0.3);
    s.polygon(EARTH, &edge, WHARF - 0.3, WHARF);
    // The bed of the railway fills the slot, from its head down to the water.
    let bed = |z: f32| RAILS.rail(z) - 0.42;
    let n = s.steps(14, 7, 4);
    let z = |k: usize| -54. + 56. * k as f32 / n as f32;
    for k in 0..n {
        let [a, b] = [z(k), z(k + 1)];
        let corners = [(16., a), (25.4, a), (25.4, b), (16., b)];
        let top = corners.map(|(x, z)| Vec3::new(x, bed(z), z));
        face(s.m.part(EARTH), &top, Vec3::Y);
        let (lo, hi) = (-4., bed(b));
        s.m.collide(
            Vec3::new(20.7, (lo + hi) / 2., (a + b) / 2.),
            Vec3::new(9.4, hi - lo, b - a),
        );
    }
    if !s.near() {
        return;
    }
    // Planked aprons round the dock and down the piers.
    s.with_finish(Finish::Planking, |s| {
        for strip in [
            [[0., 1.], [0., 84.], [-15., 75.5], [-13.6, 0.]],
            [[41., 76.], [44., 5.], [49.8, 4.], [49., 75.]],
            [[44., 5.], [25.4, 2.], [25.4, -3.], [44.4, 0.]],
            [[16., 2.], [0., 1.], [0., -4.], [16., -3.]],
        ] {
            let ring = strip.map(Vec2::from);
            prism(
                s.m.part(planked(PLANKS)),
                &ring,
                WHARF - 0.2,
                WHARF + 0.05,
                true,
            );
        }
    });
    // Piles stand along the water.
    let gap = s.steps(5, 9, 9) as f32;
    for k in (4..8).chain(11..18) {
        piles(s, [edge[k], edge[k + 1]], gap, WHARF);
    }
}

/// The capstan that a horse walked round to haul the cradle up: a drum on a post under a frame,
/// with two long sweeps.
fn horse_gin(s: &mut Site) {
    s.set_down([RAILS.x, -62.5], 0.4, |s| {
        s.ring(PLANKS, Vec2::ZERO, [2.6, 6.], WHARF, WHARF + 0.06);
        let drum = [(0.75, 0.3), (0.5, 0.6), (0.5, 1.5), (0.7, 1.8)];
        s.turn(WET, [0., 0.], &drum.map(|(r, y)| (r, WHARF + y)));
        s.block(WET, [0., 0., 0.36, 0.36], WHARF, WHARF + 3.1);
        for way in [Vec2::X, Vec2::Y] {
            let end = way * 4.8;
            capped(
                s,
                FRESH,
                point(-end, WHARF + 2.),
                point(end, WHARF + 2.),
                0.13,
            );
        }
    });
    haul(s, -61.8);
}

/// The engine house of the insurance map, with its boiler and tall chimney.
fn engine_house(s: &mut Site) {
    let look = Walls(Finish::Brick, OLD_BRICK, SLATE);
    s.set_down([RAILS.x, -62.], 0., |s| {
        shed(s, [9., 10.5], WHARF, [4., 2.6], look);
    });
    s.with_finish(Finish::Brick, |s| {
        let shaft = [(1.1, 0.), (0.95, 2.), (0.7, 16.), (0.9, 16.3), (0.9, 17.)];
        s.turn(OLD_BRICK, [15., -65.2], &shaft.map(|(r, y)| (r, WHARF + y)));
    });
    haul(s, -56.6);
}

/// The chain from the drum down to the head of the cradle.
fn haul(s: &mut Site, from: f32) {
    let a = Vec3::new(RAILS.x, WHARF + 0.9, from);
    let b = Vec3::new(RAILS.x, RAILS.rail(-42.) + 0.7, -42.);
    s.rod(DARK, a, b, 0.07);
}

/// The timber, spars and kettles about the yard.
fn stores(s: &mut Site, busy: bool) {
    // The lumber on the next wharf, which covered most of it.
    for (i, [x, z]) in [[-38., -40.], [-39., -22.], [-40., -4.], [-41., 14.]]
        .into_iter()
        .enumerate()
    {
        s.set_down([x, z], PI / 2., |s| {
            timber(s, [0., 0., 14., 5.], WHARF, 5 + i % 3);
        });
    }
    let piles: &[([f32; 4], usize)] = if busy {
        &[
            ([-4., -48., 11., 2.6], 4),
            ([-5., -42., 12., 2.4], 3),
            ([-4., -22., 9., 2.2], 2),
            ([37., -22., 8., 2.4], 3),
        ]
    } else {
        &[([-4., -48., 11., 2.6], 2)]
    };
    for &(plan, rows) in piles {
        timber(s, plan, WHARF, rows);
    }
    if !s.near() {
        return;
    }
    // Spars lie on blocks along the west pier.
    for (k, x) in [-3., -3.8, -4.7].into_iter().enumerate() {
        let y = WHARF + 0.45;
        let end = 34. - 3. * k as f32;
        capped(s, FRESH, Vec3::new(x, y, 12.), Vec3::new(x, y, end), 0.24);
    }
    for z in [15., 23., 30.] {
        s.block(WET, [-3.9, z, 3., 0.3], WHARF, WHARF + 0.24);
    }
    if busy {
        for (at, seed) in [([11., -37.], 700), ([31., -28.], 720)] {
            pitch_kettle(s, at, WHARF);
            s.m.crew.extend(kettle_hands(at, WHARF, Era::Sail, seed));
        }
    }
}
