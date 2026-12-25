//! Thonis, called Heracleion by the Greeks: Egypt's gate to the sea before Alexandria. Islands and
//! quays in a lagoon beside the Nile, with canals for streets, jetties, ships of the kind Herodotus
//! describes, and from about 450 BCE the temple of Amun-Gereb on the middle island, where each new
//! king came to be given his titles. The clay under the temple gave way late in the second century
//! BCE, and a village lived among its stones until the rest went down.
//!
//! The shores follow the excavators' plan ([`super::thonis_plan`]), and so does where the two
//! temples stood; streets, houses, gardens and most moorings are the builder's own.
use super::thonis_plan::*;
use super::*;

/// How high the islands stand over the sea.
const GROUND: f32 = 2.5;
const BANK: Colour = [142, 120, 88];
const PASTURE: Colour = [158, 150, 100];
const GARDEN: Colour = [106, 132, 66];

/// The precinct of Amun-Gereb: its middle, its turn, and its length and width inside the walls.
const AMUN: (Vec2, f32) = (Vec2::new(-85., 57.), -0.16);
const PRECINCT: Vec2 = Vec2::new(130., 58.);
/// The temple of Khonsu, the Greeks' Heracles, on the point over the Grand Canal.
const KHONSU: Vec2 = Vec2::new(-85., 6.);
/// The small Greek sanctuary east of the great temple.
const GREEKS: Vec2 = Vec2::new(56., 17.);
/// The older sanctuary on the north side, and the chapel on its island in the west.
const OLD_CHAPEL: Vec2 = Vec2::new(-130., -335.);
const WEST_CHAPEL: Vec2 = Vec2::new(-455., -76.);

/// What of the city there is.
#[derive(Clone, Copy, PartialEq)]
enum Age {
    /// The first town, north of the canals.
    Harbour,
    /// With the temple on the middle island.
    City,
    /// A village among the fallen stones.
    Village,
}

struct Island {
    shore: Vec<Vec2>,
    /// Fields and palms rather than streets.
    green: bool,
    /// One house to so many metres each way, by [`Age`]; none at 0.
    apart: [f32; 3],
    /// Its houses keep to the ground south of the first and north of the second (m).
    built: [f32; 2],
}

fn metres<const N: usize>(rows: &[[i16; 2]; N]) -> Vec<Vec2> {
    rows.iter()
        .map(|&[x, z]| Vec2::new(f32::from(x), f32::from(z)))
        .collect()
}

fn islands() -> [Island; 10] {
    let all = [-1000., 1000.];
    let island = |shore, green, apart, built| Island {
        shore,
        green,
        apart,
        built,
    };
    [
        island(metres(&NORTH), true, [17., 20., 40.], [-330., -140.]),
        island(metres(&NORTH_WEST), false, [15., 14., 0.], all),
        island(metres(&SHRINE), false, [0., 0., 0.], all),
        island(metres(&LONG), false, [15., 13., 28.], all),
        island(metres(&CENTRAL), false, [34., 13., 24.], all),
        island(metres(&SOUTH_TEMPLE), false, [0., 13., 0.], all),
        island(metres(&SOUTH), true, [0., 18., 0.], [110., 250.]),
        island(metres(&PORT), false, [0., 14., 0.], all),
        island(metres(&EAST), false, [0., 14., 0.], all),
        island(metres(&NORTH_EAST), true, [0., 30., 0.], [-260., -150.]),
    ]
}

pub(super) fn city(s: &mut Site) {
    let age = match s.phase {
        Some("harbour") => Age::Harbour,
        Some("village") => Age::Village,
        _ => Age::City,
    };
    let islands = islands();
    for (i, island) in islands.iter().enumerate() {
        // Grass grows where no one lives yet, or any more.
        let empty = age != Age::City && island.apart[age as usize] <= 0.;
        ground(s, &island.shore, island.green || empty);
        streets(s, island, age, 1000 * i);
    }
    let far_side = metres(&SOUTH_EAST);
    ground(s, &far_side, true);
    countryside(s, &islands, &far_side, age);
    s.with_finish(Finish::Stone, |s| {
        s.placed(OLD_CHAPEL, 0.1, |s| {
            chapel(s, [16., 11., 5.5], age == Age::Village);
        });
        match age {
            Age::Harbour => {}
            Age::City => temples(s),
            Age::Village => fallen(s),
        }
    });
    waterfront(s, age);
}

/// An island's ground, with banks of mud that slope into the water.
fn ground(s: &mut Site, shore: &[Vec2], green: bool) {
    let (top, wide) = if green { (PASTURE, 7.) } else { (TRODDEN, 2.6) };
    s.polygon(top, shore, -4., GROUND);
    let n = shore.len();
    let turn: f32 = (0..n).map(|i| shore[i].perp_dot(shore[(i + 1) % n])).sum();
    let out = |a: Vec2, b: Vec2| -(b - a).perp().normalize_or_zero() * turn.signum();
    let foot = |i: usize| {
        let (before, here, after) = (shore[(i + n - 1) % n], shore[i], shore[(i + 1) % n]);
        let way = (out(before, here) + out(here, after)).normalize_or_zero();
        here + way * wide
    };
    for i in 0..n {
        let j = (i + 1) % n;
        let quad = [
            point(shore[i], GROUND),
            point(shore[j], GROUND),
            point(foot(j), -1.6),
            point(foot(i), -1.6),
        ];
        let way = point(out(shore[i], shore[j]), 0.8);
        face(s.m.part(BANK), &quad[..3], way);
        face(s.m.part(BANK), &[quad[0], quad[2], quad[3]], way);
    }
}

/// How far `p` lies outside the box `half` about `at`, turned by `yaw`.
fn off_box(p: Vec2, at: Vec2, yaw: f32, half: Vec2) -> f32 {
    let q = Vec2::from_angle(-yaw).rotate(p - at).abs() - half;
    q.max_element()
}

/// Whether a house of about `r` metres may stand at `p`, clear of temples and the way to them.
fn free(p: Vec2, r: f32, age: Age) -> bool {
    let clear = |at: Vec2, yaw: f32, half: Vec2| off_box(p, at, yaw, half) > r;
    if !clear(OLD_CHAPEL, 0.1, Vec2::new(11., 8.)) {
        return false;
    }
    if age == Age::Harbour {
        return true;
    }
    let (at, yaw) = AMUN;
    let west = at + Vec2::from_angle(yaw) * -115.;
    clear(at, yaw, 0.5 * PRECINCT + 4.)
        && clear(west, yaw, Vec2::new(62., 11.))
        && clear(KHONSU, 0., Vec2::new(11., 18.))
        && clear(GREEKS, 0., Vec2::new(12., 9.))
}

/// The houses of an island, in crooked rows along its length.
fn streets(s: &mut Site, island: &Island, age: Age, seed: usize) {
    let apart = island.apart[age as usize];
    if apart <= 0. {
        return;
    }
    let lo = island
        .shore
        .iter()
        .copied()
        .reduce(Vec2::min)
        .unwrap_or_default();
    let hi = island
        .shore
        .iter()
        .copied()
        .reduce(Vec2::max)
        .unwrap_or_default();
    let n = ((hi - lo) / apart).ceil();
    for k in 0..n.y as usize {
        for i in 0..n.x as usize {
            let id = seed + 61 * k + i;
            let shake = Vec2::new(spread(3 * id), spread(3 * id + 1)) - 0.5;
            // A village on the fields is laid out less closely than the port.
            let loose = if island.green { 0.42 } else { 0.22 };
            let p = lo + (Vec2::new(i as f32, k as f32) + 0.5 + loose * shake) * apart;
            if p.y < island.built[0] || p.y > island.built[1] {
                continue;
            }
            // Every seventh row and column is a street or a yard.
            let gaps = if island.green { 0.22 } else { 0.12 };
            if spread(3 * id + 2) < gaps || inside(&island.shore, p) < 7.5 || !free(p, 7.5, age) {
                continue;
            }
            let yaw = 0.5 * PI * (id % 4) as f32 + 0.5 * loose * shake.x - 0.08;
            let size = |k: usize| 7.4 + 2.8 * spread(5 * id + k);
            s.placed(p, yaw, |s| {
                if age == Age::City && id.is_multiple_of(9) {
                    tower_house(s, GROUND, [7.6, 9. + 4. * spread(id)], id);
                } else {
                    let floors = if spread(7 * id) < 0.3 { 5.6 } else { 3.1 };
                    house(s, GROUND, [size(0), size(1), floors], id);
                }
            });
        }
    }
}

/// The `i`th of a row of places that fill the unit square evenly but in no lines.
fn strewn(i: usize) -> Vec2 {
    let i = i as f32;
    Vec2::new(0.754_877_7 * i, 0.569_840_3 * i).fract()
}

/// Palms, garden plots and reeds.
fn countryside(s: &mut Site, islands: &[Island], far_side: &[Vec2], age: Age) {
    let greens: Vec<&[Vec2]> = islands
        .iter()
        .filter(|i| i.green)
        .map(|i| i.shore.as_slice())
        .chain([far_side])
        .collect();
    for i in 0..s.steps(340, 230, 110) {
        let p = Vec2::new(-580., -480.) + Vec2::new(1160., 920.) * strewn(i);
        if greens.iter().any(|g| inside(g, p) > 5.) && free(p, 3., age) {
            let near_house = p.y > -330. && p.y < 250.;
            if !near_house || i.is_multiple_of(3) {
                date_palm(s, p, GROUND, 8. + 5. * spread(i), i);
            }
        }
    }
    for i in 0..60 {
        let q = strewn(i + 400);
        let from = [-455., 265.][i % 2];
        let at = Vec2::new(-400. + 960. * q.x, from + [105., 160.][i % 2] * q.y);
        if greens.iter().any(|g| inside(g, at) > 17.) && free(at, 12., age) {
            let size = [18. + 8. * spread(i), 11. + 5. * spread(i + 7)];
            s.placed(at, 0.3 * spread(i) - 0.15, |s| {
                s.block(
                    BANK,
                    [0., 0., size[0], size[1]],
                    GROUND - 0.5,
                    GROUND + 0.12,
                );
                for k in 0..4 {
                    let x = size[0] * ((k as f32 + 0.5) / 4. - 0.5);
                    let bed = [x, 0., 0.21 * size[0], 0.92 * size[1]];
                    s.block(GARDEN, bed, GROUND, GROUND + 0.4);
                }
            });
        }
    }
    for (g, shore) in greens.iter().enumerate() {
        for i in 0..shore.len() {
            let (a, b) = (shore[i], shore[(i + 1) % shore.len()]);
            for k in 0..(a.distance(b) / 26.) as usize {
                let id = 700 * g + 37 * i + k;
                let p = a.lerp(b, spread(id));
                let mid = p + (b - a).perp().normalize_or_zero() * 5.;
                let p = if inside(shore, mid) < 0. {
                    mid
                } else {
                    2. * p - mid
                };
                let edge = Vec2::new(590., 480.);
                if spread(id + 9) < 0.6 && p.abs().cmplt(edge).all() && p.y < 440. {
                    reeds(s, p, 1.4 + spread(id), id);
                }
            }
        }
    }
}

/// A plain chapel `[l, w, h]`, its door toward `+x`; its walls' feet are all that is left in ruin.
fn chapel(s: &mut Site, [l, w, h]: [f32; 3], ruined: bool) {
    s.block(WORN, [0., 0., l + 4., w + 4.], 0., GROUND + 0.35);
    let lo = GROUND + 0.35;
    if ruined {
        for (x, z, a, b) in [
            (0., -0.45, 0.8, 0.12),
            (-0.44, 0., 0.1, 0.9),
            (0.2, 0.45, 0.5, 0.12),
        ] {
            s.block(LIMESTONE, [x * l, z * w, a * l, b * w], lo, lo + 0.9);
        }
        return;
    }
    hall(s, LIMESTONE, [0., 0., l, w], lo, h);
    let front = Vec3::new(0.5 * l - 0.02 * h, lo, 0.);
    patch(
        s,
        SHADOW,
        front + Vec3::X * 0.05,
        Vec2::X,
        [0.24 * w, 0.62 * h],
    );
}

fn temples(s: &mut Site) {
    let (at, yaw) = AMUN;
    s.placed(at, yaw, amun);
    s.placed(KHONSU, 0.5 * PI, |s| {
        // Steps lead from the canal's quay to its gate.
        s.block(WORN, [0., 0., 34., 19.], 0., GROUND + 0.4);
        s.placed(Vec2::new(-13., 0.), 0., |s| {
            pylon(s, GROUND + 0.4, [15., 8.], 3., 2.6);
        });
        for side in [-1., 1.] {
            for k in 0..4 {
                let p = Vec2::new(-9. + 3. * k as f32, side * 5.);
                papyrus(s, LIMESTONE, p, GROUND + 0.4, [0.45, 5.], 1.);
            }
            s.block(
                LIMESTONE,
                [-4.5, side * 5., 11., 1.2],
                GROUND + 5.4,
                GROUND + 6.2,
            );
        }
        hall(s, LIMESTONE, [8.5, 0., 16., 12.], GROUND + 0.4, 6.4);
        let door = Vec3::new(0.7, GROUND + 0.4, 0.);
        patch(s, SHADOW, door, Vec2::NEG_X, [2.4, 4.4]);
    });
    greek_shrine(s);
    s.placed(WEST_CHAPEL, 0.2, |s| chapel(s, [15., 10., 5.], false));
}

/// The temple of Amun-Gereb about the middle of its precinct, its gate in the west.
fn amun(s: &mut Site) {
    let lo = GROUND + 0.12;
    let half = 0.5 * PRECINCT;
    s.block(WORN, [0., 0., PRECINCT.x + 4., PRECINCT.y], 0., lo);
    // The wall about it.
    let (wall, thick) = (lo + 6.5, 2.6);
    for side in [-1., 1.] {
        let z = side * (half.y - 0.5 * thick);
        s.block(LIMESTONE, [0., z, PRECINCT.x, thick], lo, wall);
        let long = half.y - 17.;
        let z = side * (17. + 0.5 * long);
        s.block(LIMESTONE, [-half.x + 0.5 * thick, z, thick, long], lo, wall);
    }
    s.block(
        LIMESTONE,
        [half.x - 0.5 * thick, 0., thick, PRECINCT.y],
        lo,
        wall,
    );
    s.placed(Vec2::new(-half.x + 2., 0.), 0., |s| {
        pylon(s, lo, [36., 14.], 7., 4.6);
    });
    // A court with a colonnade down each side.
    for side in [-1., 1.] {
        let n = 7;
        for k in 0..n {
            let p = Vec2::new(-52. + 4.6 * k as f32, side * 13.);
            papyrus(s, LIMESTONE, p, lo, [0.75, 7.], 1.);
        }
        s.block(LIMESTONE, [-38.2, side * 14.5, 32., 5.], lo + 7., lo + 8.2);
    }
    // The columned porch, the pillared hall, and the sanctuary behind it, lower and darker.
    for k in 0..6 {
        let z = [-11., -6.6, -2.9, 2.9, 6.6, 11.][k];
        papyrus(s, LIMESTONE, Vec2::new(-15., z), lo, [0.95, 9.4], 1.);
    }
    for side in [-1., 1.] {
        s.block(LIMESTONE, [-15., side * 7., 0.9, 7.6], lo, lo + 4.2);
        s.block(LIMESTONE, [-12.5, side * 13.4, 8., 1.8], lo, lo + 9.4);
    }
    s.block(LIMESTONE, [-12.5, 0., 8., 28.6], lo + 9.4, lo + 10.6);
    s.taper(
        LIMESTONE,
        [-12.5, 0., 8., 28.6],
        lo + 10.6,
        lo + 11.4,
        [9.4, 30.],
    );
    hall(s, LIMESTONE, [2.5, 0., 22., 28.], lo, 10.4);
    patch(s, SHADOW, Vec3::new(-8.55, lo, 0.), Vec2::NEG_X, [4., 7.4]);
    hall(s, LIMESTONE, [26., 0., 25., 21.], lo, 8.2);
    s.block(WORN, [50., 0., 9., 9.], lo, lo + 1.);
    s.block(GRANITE, [50., 0., 2.4, 2.2], lo + 1., lo + 5.);
    s.taper(GRANITE, [50., 0., 2.4, 2.2], lo + 5., lo + 5.9, [0.2, 0.2]);
    // The sacred lake.
    s.block(WORN, [26., 20., 22., 9.], lo, lo + 0.5);
    s.with_finish(Finish::Pond, |s| {
        s.block([58, 98, 96], [26., 20., 20., 7.], lo, lo + 0.56);
    });
    // King, queen and the Nile's god before the gate, and sphinxes down to the western landing.
    for (who, z) in [(0, -8.), (1, 8.), (2, 14.5)] {
        s.placed(Vec2::new(-72., z), PI, |s| colossus(s, GROUND, 5.2, who));
    }
    for k in 0..s.steps(10, 10, 10) {
        for side in [-1., 1.] {
            let p = Vec2::new(-80. - 9.4 * k as f32, side * 5.6);
            s.placed(p, -side * 0.5 * PI, |s| sphinx(s, GROUND));
        }
    }
}

/// A little temple with a pitched roof, for sailors a long way from home.
fn greek_shrine(s: &mut Site) {
    s.placed(GREEKS, 0.1, |s| {
        let lo = GROUND + 0.7;
        s.block(WORN, [0., 0., 14.6, 8.6], 0., lo);
        s.block(LIMESTONE, [1.4, 0., 8.6, 5.2], lo, lo + 4.2);
        patch(s, SHADOW, Vec3::new(-2.95, lo, 0.), Vec2::NEG_X, [1.6, 3.]);
        for x in [-6., 6.6] {
            for z in [-3.2, -1.1, 1.1, 3.2] {
                let line = [(0.36, lo), (0.29, lo + 3.9), (0.46, lo + 4.2)];
                s.post(LIMESTONE, Vec2::new(x, z), &line, s.steps(10, 7, 5));
            }
        }
        s.block(LIMESTONE, [0.3, 0., 14., 7.6], lo + 4.2, lo + 5.);
        s.taper(
            [176, 98, 64],
            [0.3, 0., 14.4, 8.2],
            lo + 5.,
            lo + 6.7,
            [14.4, 0.05],
        );
    });
}

/// The great temple after the clay gave way: feet of walls, broken columns, blocks in heaps.
fn fallen(s: &mut Site) {
    let (at, yaw) = AMUN;
    s.placed(at, yaw, |s| {
        let half = 0.5 * PRECINCT;
        for k in 0..13 {
            let x = -half.x + 10. * k as f32 + 5.;
            for side in [-1., 1.] {
                let h = 0.8 + 2.6 * spread(2 * k + usize::from(side > 0.));
                if h > 1.5 {
                    s.block(LIMESTONE, [x, side * half.y, 9.4, 2.4], 0., GROUND + h);
                }
            }
        }
        for side in [-1., 1.] {
            let stump = [5.5, 3.2][usize::from(side > 0.)];
            let tower = [-half.x + 2., side * 10.4, 7., 14.];
            s.taper(LIMESTONE, tower, GROUND, GROUND + stump, [5.6, 11.]);
            for k in 0..7 {
                let p = Vec2::new(-52. + 4.6 * k as f32, side * 13.);
                let share = 0.08 + 0.5 * spread(3 * k + usize::from(side > 0.) + 40);
                papyrus(s, LIMESTONE, p, GROUND, [0.75, 7.], share);
            }
        }
        s.block(LIMESTONE, [2., 13., 24., 2.], GROUND - 1., GROUND + 2.6);
        s.block(LIMESTONE, [26., -10., 20., 2.], GROUND - 1., GROUND + 1.7);
        s.block(GRANITE, [50., 0., 2.4, 2.2], GROUND - 1., GROUND + 3.4);
        for i in 0..90 {
            let p = Vec2::new(
                -58. + 116. * spread(4 * i + 300),
                -25. + 50. * spread(4 * i + 301),
            );
            let l = 0.9 + 1.5 * spread(4 * i + 302);
            s.placed(p, TAU * spread(4 * i + 303), |s| {
                s.block(
                    LIMESTONE,
                    [0., 0., l, 0.6 * l],
                    GROUND - 0.5,
                    GROUND + 0.45 * l + 0.2,
                );
            });
        }
        // The king has lost his head and shoulders; the others lie where they fell.
        s.placed(Vec2::new(-72., -8.), PI, |s| {
            s.block(GRANITE, [0., 0., 2., 1.5], GROUND - 1., GROUND + 0.4);
            s.block(GRANITE, [0., 0., 0.8, 1.], GROUND + 0.4, GROUND + 2.3);
        });
        for (z, yaw) in [(7., 0.5), (15., -0.3)] {
            s.placed(Vec2::new(-74., z), yaw, |s| {
                s.block(GRANITE, [0., 0., 3.4, 1.1], GROUND - 0.3, GROUND + 0.7);
                s.block(GRANITE, [2.4, 0.2, 0.8, 0.8], GROUND - 0.3, GROUND + 0.6);
            });
        }
    });
    s.placed(KHONSU, 0.5 * PI, |s| {
        s.block(WORN, [0., 0., 34., 19.], 0., GROUND + 0.4);
        s.block(LIMESTONE, [16., 0., 1.4, 11.], GROUND, GROUND + 3.);
        s.block(LIMESTONE, [9., 5.4, 12., 1.3], GROUND, GROUND + 1.9);
    });
    s.placed(WEST_CHAPEL, 0.2, |s| chapel(s, [15., 10., 5.], true));
}

/// Quays, jetties, the bridge of boats and everything afloat.
fn waterfront(s: &mut Site, age: Age) {
    let v = Vec2::new;
    if age == Age::City {
        for pier in [metres(&PIER_EAST), metres(&PIER_WEST)] {
            s.polygon(WORN, &pier, -4., 2.2);
        }
        for (a, b) in [
            (v(-296., 7.), v(-296., -9.)),
            (v(-215., 11.), v(-215., -8.)),
            (v(-70., -24.), v(-64., -44.)),
            (v(222., -60.), v(212., -74.)),
            (v(306., -20.), v(328., -18.)),
            (v(306., 0.), v(330., 0.)),
            (v(244., 205.), v(264., 206.)),
            (v(-20., -196.), v(-22., -212.)),
            (v(160., -290.), v(176., -282.)),
        ] {
            jetty(s, a, b, 3., 2.3);
        }
        bridge_of_boats(s);
    }
    use Rig::{Bare, Moored, Sailing};
    let long = [27., 8.];
    let short = [16., 5.];
    let ships: &[(Vec2, f32, [f32; 2], Rig)] = &[
        (v(-245., -8.), 0.05, long, Moored),
        (v(-60., -215.), 0.1, long, Moored),
        (v(-282., -171.), 3.0, short, Moored),
        (v(-470., 62.), -0.6, long, Sailing),
        (v(-150., -28.), 0.08, short, Sailing),
        (v(234., -345.), 2.1, long, Sailing),
        (v(96., -148.), 0.3, long, Moored),
        (v(-430., 190.), 2.5, short, Sailing),
        (v(98., -124.), 0.35, long, Moored),
        (v(103., -97.), 0.2, long, Bare),
        (v(-340., -14.), 0.2, short, Sailing),
        (v(262., 122.), 1.5, long, Moored),
        (v(275., 127.), 1.55, long, Bare),
        (v(300., 112.), 0.9, short, Moored),
        (v(330., 175.), 0.7, long, Sailing),
        (v(270., 185.), 1.6, short, Moored),
        (v(100., 172.), 0.5 * PI, long, Moored),
        (v(118., 176.), 0.5 * PI, short, Bare),
        (v(171., 188.), 0.5 * PI, long, Moored),
        (v(345., -50.), 1.5, short, Moored),
        (v(420., 40.), -0.4, long, Sailing),
        (v(200., -140.), 1.2, short, Moored),
    ];
    let afloat = match age {
        Age::Harbour => 8,
        Age::City => ships.len(),
        Age::Village => 4,
    };
    for &(p, yaw, size, rig) in &ships[..afloat] {
        s.placed(p, yaw, |s| baris(s, size, rig));
    }
    for (i, p) in [
        v(-320., 60.),
        v(-335., 90.),
        v(-440., 20.),
        v(-120., -40.),
        v(-30., -80.),
        v(-380., 130.),
        v(-270., 180.),
        v(-520., -20.),
        v(60., -95.),
        v(230., 90.),
        v(370., 100.),
        v(450., -80.),
        v(380., 300.),
        v(-90., 175.),
    ]
    .into_iter()
    .enumerate()
    {
        s.placed(p, TAU * spread(i + 70), |s| skiff(s, i));
    }
}

/// Ten boats lashed side by side across the harbour's east end, with a road of planks over them.
fn bridge_of_boats(s: &mut Site) {
    let x = 147.;
    let [from, to] = [-198., -84.];
    let n = 10;
    for i in 0..n {
        let z = from + (to - from) * (i as f32 + 0.5) / n as f32;
        s.placed(Vec2::new(x, z), 0.02 * (i % 3) as f32, |s| {
            baris(s, [24., 7.], Rig::Bare);
        });
    }
    let mid = 0.5 * (from + to);
    s.block(PLANK, [x, mid, 3.6, to - from + 14.], 1.9, 2.15);
    if s.near() {
        for side in [-1.7, 1.7] {
            let rail = |z: f32| Vec3::new(x + side, 3., z);
            s.rod(TIMBER, rail(from - 6.), rail(to + 6.), 0.05);
        }
    }
}
