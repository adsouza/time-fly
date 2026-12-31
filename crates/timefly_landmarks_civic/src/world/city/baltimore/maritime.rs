//! The Frederick Douglass-Isaac Myers Maritime Park in Fells Point: the brick warehouse called the
//! Sugar House, the oldest industrial building on the harbor, and since 2006 the hall beside it
//! and a working marine railway.
//!
//! Douglass caulked ships in Fells Point; Myers led the Black workers who bought a shipyard and
//! marine railway of their own near here. `+x` runs east and `+z` south, about the middle of the
//! wharf. Heights are over the water.
use super::shipwrights::*;
use super::*;
use timefly_people::caulkers::{Caulker, Era, Task};

const TARRED: Colour = [70, 62, 54];
const COBBLES: Colour = [134, 126, 114];
const OLD_BRICK: Colour = [158, 86, 64];
/// The wharf's top, clear of the land that the game draws under its inland side.
const WHARF: f32 = 2.7;
/// The middle of the entry, from which the plans were measured.
const MIDDLE: [f32; 2] = [7., -9.];

/// The wharf from its north-west corner round by the east.
const EDGE: [[f32; 2]; 10] = [
    [-46.8, -27.8],
    [32.8, -27.8],
    [32.8, -16.],
    [22., -6.6],
    [32.5, 4.4],
    [-11., 44.],
    [-42.4, 31.4],
    [-38.5, 14.3],
    [-32., -8.],
    [-31.4, -25.],
];

pub(super) fn park(s: &mut Site) -> Option<()> {
    let museum = match s.phase? {
        "warehouse" => false,
        "museum" => true,
        _ => return None,
    };
    s.set_down(MIDDLE, 0., |s| {
        wharf(s, museum);
        s.set_down([-7.9, 16.4], -PI / 4., sugar_house);
        if museum {
            s.set_down([-1.1, -10.3], PI / 4., school);
            // A glass passage joins the two.
            s.set_down([0.6, 6.6], PI / 4., |s| {
                s.skin(GLASS, |s, c| s.block(c, [0., 0., 2.6, 8.4], WHARF, 11.));
                s.block(METAL, [0., 0., 3., 8.4], 11., 11.4);
            });
            marine_railway(s);
            // He looks south-west, over the wharf.
            s.set_down([-25.7, -9.7], PI / 4., |s| douglass::head(s, WHARF));
        }
    });
    Some(())
}

fn wharf(s: &mut Site, museum: bool) {
    let mut edge: Vec<Vec2> = EDGE.map(Vec2::from).into();
    if !museum {
        // Before the railway's slip was cut, the wharf ran straight to the street.
        edge.truncate(8);
    }
    let top = if museum { PAVED } else { COBBLES };
    s.polygon(TARRED, &edge, -4., WHARF - 0.3);
    s.polygon(top, &edge, WHARF - 0.3, WHARF);
    if !s.near() {
        return;
    }
    // Planks along the water.
    let deck = [
        [-38.5, 14.3],
        [-31.7, 14.7],
        [-31.5, 20.5],
        [-19.6, 22.4],
        [-1., 29.5],
        [24., 4.],
        [20.4, -5.],
        [22., -6.6],
        [32.5, 4.4],
        [-11., 44.],
        [-42.4, 31.4],
    ]
    .map(Vec2::from);
    prism(s.m.part(PLANKS), &deck, WHARF - 0.2, WHARF + 0.05, true);
    if museum && s.full() {
        // Pale lines in the brick trace the houses and sheds that stood here.
        for [a, b] in [
            [[-31., -19.], [-16.5, -16.]],
            [[-31., -14.], [-17., -11.]],
            [[-18.5, -17.], [-19.5, -4.]],
            [[-33., -3.], [-20., -2.]],
            [[-30., 5.], [-26., 5.]],
            [[-26., -1.5], [-26.6, 13.]],
            [[-31., 10.], [-26., 10.]],
        ] {
            let [a, b] = [a, b].map(|p| point(Vec2::from(p), WHARF + 0.03));
            s.rod(MARBLE, a, b, 0.14);
        }
        for p in [[-28.5, -16.], [-24.5, -12.], [-33.4, -0.6]] {
            s.block(MARBLE, [p[0], p[1], 1.4, 0.5], WHARF, WHARF + 0.45);
        }
    }
    if museum {
        parks::grove(
            s,
            2,
            |t| [[-29., -5.], [-13., 0.]][(t * 2.) as usize],
            WHARF,
            7.5,
        );
    }
    // Piles stand along the edge of the water.
    for (i, w) in edge[3..8].windows(2).enumerate() {
        let n = ((w[1] - w[0]).length() / 4.5) as usize;
        for k in 0..n {
            let p = w[0].lerp(w[1], (k as f32 + (i % 2) as f32 * 0.5) / n as f32);
            s.beam(TARRED, point(p, -3.), point(p, WHARF + 0.7), 0.2);
        }
    }
}

/// The Sugar House of the 1840s: three storeys of brick under a slate gable, its ridge along `x`.
fn sugar_house(s: &mut Site) {
    const LONG: f32 = 18.4;
    const DEEP: f32 = 15.;
    const EAVES: f32 = WHARF + 10.;
    const RISE: f32 = 4.4;
    s.block(OLD_BRICK, [0., 0., LONG, DEEP], WHARF, EAVES);
    s.taper(
        OLD_BRICK,
        [0., 0., LONG, DEEP],
        EAVES,
        EAVES + RISE,
        [LONG, 0.05],
    );
    // The slates lie on the brick gable and stop short of its ends.
    for side in [-1., 1.] {
        let eave = Vec3::new(0., EAVES - 0.1, side * (DEEP / 2. + 0.3));
        let ridge = Vec3::new(0., EAVES + RISE + 0.12, 0.);
        let half = Vec3::X * (LONG / 2. - 0.3);
        let slope = [eave - half, eave + half, ridge + half, ridge - half];
        face(s.m.part(SLATE), &slope, Vec3::new(0., 1., side));
        let under = slope.map(|p| p - Vec3::Y * 0.12);
        face(s.m.part(SLATE), &under, Vec3::new(0., -1., -side));
    }
    if !s.near() {
        return;
    }
    let window = |s: &mut Site, u: f32, y: f32, [out, yaw]: [f32; 2]| {
        let at = if yaw.abs() % PI < 0.1 {
            [0., out]
        } else {
            [out, 0.]
        };
        s.set_down(at, yaw, |s| {
            for (c, w, h, z) in [(MARBLE, 1.3, 1.95, 0.03), (DARK, 1.05, 1.65, 0.06)] {
                let ring = [(-w, 0.), (w, 0.), (w, h), (-w, h)]
                    .map(|(t, v)| Vec3::new(u + t / 2., y + v + (1.95 - h) / 2., z));
                face(s.m.part(c), &ring, Vec3::Z);
            }
        });
    };
    for (out, yaw) in [(DEEP / 2., 0.), (-DEEP / 2., PI)] {
        for floor in 0..3 {
            for k in 0..5 {
                let u = 3.5 * (k as f32 - 2.);
                window(s, u, WHARF + 1. + 3.2 * floor as f32, [out, yaw]);
            }
        }
    }
    for (out, yaw) in [(LONG / 2., -PI / 2.), (-LONG / 2., PI / 2.)] {
        for floor in 0..4 {
            let row: &[f32] = if floor < 3 {
                &[-5., -1.7, 1.7, 5.]
            } else {
                &[0.]
            };
            for &u in row {
                window(s, u, WHARF + 1. + 3.2 * floor as f32, [out, yaw]);
            }
        }
        s.set_down([out, 0.], yaw, |s| {
            s.block(TARRED, [0., 0.03, 1.5, 0.14], WHARF, WHARF + 2.5)
        });
        // The hoist's beam under the peak.
        let at = Vec3::new(out, EAVES + RISE - 1., 0.);
        s.rod(TARRED, at, at + Vec3::X * out.signum() * 1.2, 0.12);
    }
}

/// The hall of 2006: three storeys of brick and wide windows, with glass toward the water.
fn school(s: &mut Site) {
    const TOP: f32 = 15.4;
    let plan = [-2., 0., 38., 13.2];
    s.block(TOWN_BRICK, plan, WHARF, TOP);
    s.block(METAL, [-2., 0., 38.6, 13.8], TOP, TOP + 0.5);
    s.roofing([-2., 0., 38.6, 13.8], TOP + 0.5);
    s.skin(GLASS, |s, c| {
        s.block(c, [19.4, 0., 4.8, 12.6], WHARF, TOP - 0.6)
    });
    s.block(METAL, [19.6, 0., 5.6, 13.8], TOP - 0.6, TOP);
    s.block(METAL, [-3., -1., 20., 5.], TOP + 0.5, TOP + 2.3);
    if !s.near() {
        return;
    }
    for side in [0., PI] {
        s.set_down([-2., 0.], side, |s| {
            for k in 0..7 {
                let x = 5.2 * (k as f32 - 3.);
                for floor in 0..3 {
                    let y = WHARF + 0.9 + 4.2 * floor as f32;
                    let ring = [(-1.8, 0.), (1.8, 0.), (1.8, 2.6), (-1.8, 2.6)]
                        .map(|(t, v)| Vec3::new(x + t, y + v, 6.65));
                    s.skin(GLASS, |s, c| face(s.m.part(c), &ring, Vec3::Z));
                    for t in [-1.8, -0.6, 0.6, 1.8] {
                        let at = |v: f32| Vec3::new(x + t, y + v, 6.66);
                        s.rod(METAL, at(0.), at(2.6), 0.05);
                    }
                }
            }
        });
    }
    for y in [6.8, 11.] {
        s.block(METAL, [19.4, 0., 4.9, 12.7], y, y + 0.3);
    }
    for z in [-6.3, -3.15, 0., 3.15, 6.3] {
        let at = |y: f32| Vec3::new(21.85, y, z);
        s.rod(METAL, at(WHARF), at(TOP - 0.6), 0.07);
    }
}

/// The railway, as gentle as the shore, so that the rails lie on it.
const RAILS: Railway = Railway {
    x: -39.6,
    head: -25.,
    long: 59.,
    top: WHARF + 0.5,
    fall: 0.065,
    gauge: 3.2,
};
/// A workboat of the Chesapeake, hauled out on the cradle, and where her middle lies.
const WORKBOAT: Vessel = Vessel {
    long: 15.5,
    half_beam: 2.3,
    depth: 2.4,
    masts: &[(0.3, 15.)],
};
const BERTH: f32 = -12.5;

/// Two rails run down into the water, with a wooden boat hauled out on their cradle for repair.
fn marine_railway(s: &mut Site) {
    RAILS.draw(s);
    let keel = RAILS.cradle(s, [BERTH - 6.5, BERTH + 6.5], 4.6);
    // Her bow points up the slip.
    s.set_down([RAILS.x, BERTH], -PI / 2., |s| {
        WORKBOAT.draw(s, keel);
        WORKBOAT.stage(s, keel, 0.6);
        s.m.crew.extend(WORKBOAT.caulkers(keel, Era::Today, 2));
    });
    // One rolls oakum for them on the wharf.
    s.m.crew.push(Caulker {
        feet: Vec3::new(-30.2, WHARF, -13.),
        yaw: PI,
        task: Task::Roll,
        era: Era::Today,
        seed: 11,
    });
}
