//! The National Aquarium on Pier 3, with the submarine Torsk and the lightship Chesapeake along
//! the pier's harbour side.
//!
//! Local `+x` is east and `+z` south. The pier, the buildings and the ships are placed from the
//! orthophoto of 2023 and from OpenStreetMap. Heights are over the water.
use super::letters::Lettering;
use super::*;
use crate::world::intrepid::hulls::{Station, hull};

const CONCRETE: Colour = [206, 204, 197];
const SHADE: Colour = [128, 130, 130];
const STRIPE: Colour = [44, 96, 150];
const SUBMARINE: Colour = [58, 62, 66];
const SHIP_RED: Colour = [170, 40, 38];
const PIER_TOP: f32 = 2.1;

const PIER: [[f32; 2]; 5] = [
    [-34.5, -102.],
    [21., -102.],
    [36.5, 100.],
    [-26.5, 78.],
    [-30., -20.],
];
/// The main hall, and the lower hall that joins it to the entrance.
const HALL: [[f32; 2]; 6] = [
    [-12., 19.],
    [-22.5, 33.],
    [-21., 56.],
    [15.5, 56.],
    [28.7, 51.4],
    [24., 20.],
];
const LINK: [[f32; 2]; 6] = [
    [-24.5, -13.4],
    [-6., 2.8],
    [9.3, -7.5],
    [21., -17.3],
    [23.8, 20.],
    [-12., 19.],
];

pub(super) fn draw(s: &mut Site) -> Option<()> {
    let (lightship, pavilion) = match s.phase? {
        "opened" => (false, false),
        "moored" => (true, false),
        "pavilion" => (true, true),
        _ => return None,
    };
    pier(s);
    halls(s);
    if pavilion {
        glass_pavilion(s);
    } else {
        // The first way in: a low canopy on the plaza.
        s.block(
            CONCRETE,
            [-6., -26., 26., 12.],
            PIER_TOP + 4.,
            PIER_TOP + 5.2,
        );
        for x in [-17., -6., 5.] {
            s.block(CONCRETE, [x, -26., 0.8, 0.8], PIER_TOP, PIER_TOP + 4.);
        }
    }
    s.set_down([-35.4, 30.], -1.535, torsk);
    if lightship {
        s.set_down([-41.1, -51.], 1.605, chesapeake);
    }
    Some(())
}

fn pier(s: &mut Site) {
    let edge = PIER.map(Vec2::from);
    s.polygon(PAVED, &edge, PIER_TOP - 1.2, PIER_TOP);
    if s.full() {
        s.founded = true;
        for j in 0..16 {
            let z = -97. + 11. * j as f32;
            for x in [-27., -8., 12.] {
                s.block(
                    DARK,
                    [x + (z + 100.) * 0.05, z, 0.9, 0.9],
                    -4.,
                    PIER_TOP - 1.2,
                );
            }
        }
        s.founded = false;
    }
}

/// A pyramid of glass on a flat roof, its frame drawn over the panes.
fn glass_peak(s: &mut Site, foot: &[Vec3], peak: Vec3) {
    let centre = foot.iter().sum::<Vec3>() / foot.len() as f32;
    s.skin(GLASS, |s, c| {
        for i in 0..foot.len() {
            let [a, b] = [foot[i], foot[(i + 1) % foot.len()]];
            let out = (a + b) / 2. - centre;
            face(s.m.part(c), &[a, b, peak], out.with_y(0.) + Vec3::Y * 0.2);
        }
    });
    for (i, &a) in foot.iter().enumerate() {
        let b = foot[(i + 1) % foot.len()];
        s.rod(METAL, a, peak, 0.22);
        if s.near() {
            let lines = s.steps(6, 3, 0);
            for k in 1..lines {
                let t = k as f32 / lines as f32;
                s.rod(METAL, a.lerp(peak, t), b.lerp(peak, t), 0.09);
                s.rod(METAL, a.lerp(b, t), peak, 0.07);
            }
        }
    }
    // Boxes that shrink toward the peak stop the fly at the panes.
    let slices = 7;
    for k in 0..slices {
        let t = (k as f32 + 0.5) / slices as f32;
        let ring: Vec<_> = foot.iter().map(|p| p.lerp(peak, t).xz()).collect();
        let y = |t: f32| centre.y + (peak.y - centre.y) * t;
        crate::parts::prism_colliders_in_rows(
            &mut s.m,
            &ring,
            y(k as f32 / slices as f32),
            y((k + 1) as f32 / slices as f32),
            4,
        );
    }
}

fn halls(s: &mut Site) {
    let [hall, link] = [HALL.map(Vec2::from), LINK.map(Vec2::from)];
    s.polygon(CONCRETE, &hall, PIER_TOP, 24.);
    s.polygon(SHADE, &link, PIER_TOP, 15.);
    // Bands of blue and shade run round the blank concrete.
    if s.near() {
        let middle = hall.iter().sum::<Vec2>() / hall.len() as f32;
        let wrap = |by: f32| hall.map(|p| p + (p - middle).normalize() * by);
        for (colour, by, lo, hi) in [
            (STRIPE, 0.16, 7., 8.6),
            (SHADE, 0.1, 14., 14.6),
            (SHADE, 0.1, 19., 19.6),
        ] {
            prism(s.m.part(colour), &wrap(by), lo, hi, true);
        }
    }
    // The rain forest under its glass pyramid, and the smaller peak over the way in.
    let at = |[x, z]: [f32; 2], y: f32| Vec3::new(x, y, z);
    let forest = [[-11., 21.], [24., 55.], [-19., 55.]].map(|p| at(p, 24.));
    glass_peak(s, &forest, at([-4., 45.], 44.));
    let entry = [[-23.5, -11.], [-8., 3.4], [-13.5, 17.]].map(|p| at(p, 15.));
    glass_peak(s, &entry, at([-15., 3.], 28.));
    // The round of the seal pool at the pier's end.
    s.turn(
        CONCRETE,
        [8., 66.],
        &[(9., PIER_TOP), (9., 7.), (8.2, 7.), (8.2, 6.)],
    );
}

/// The glass hall of 2005: a tilted block of panes over a waterfall and a gorge.
fn glass_pavilion(s: &mut Site) {
    let plan = [[-27., -27.], [-4., -49.], [19., -21.], [-5.5, 2.]].map(Vec2::from);
    let tops = [27., 37., 37., 27.];
    let ring = |lift: f32| -> Vec<Vec3> {
        plan.iter()
            .zip(tops)
            .map(|(p, top)| point(*p, PIER_TOP + (top - PIER_TOP) * lift))
            .collect()
    };
    let [foot, roof] = [ring(0.), ring(1.)];
    let centre = plan.iter().sum::<Vec2>() / 4.;
    s.skin(GLASS, |s, c| {
        let part = s.m.part(c);
        face(part, &roof[..3], Vec3::Y);
        face(part, &[roof[0], roof[2], roof[3]], Vec3::Y);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let out = point((plan[i] + plan[j]) / 2. - centre, 0.);
            face(part, &[foot[i], foot[j], roof[j], roof[i]], out);
        }
    });
    crate::parts::prism_colliders(&mut s.m, &plan, PIER_TOP, 32.);
    let [bays, floors] = [s.steps(8, 4, 1), s.steps(7, 4, 1)];
    for i in 0..4 {
        let j = (i + 1) % 4;
        s.beam(METAL, foot[i], roof[i], 0.3);
        for k in 0..=bays {
            let t = k as f32 / bays as f32;
            s.rod(
                METAL,
                foot[i].lerp(foot[j], t),
                roof[i].lerp(roof[j], t),
                0.09,
            );
        }
        for k in 1..=floors {
            let row = ring(k as f32 / floors as f32);
            s.rod(METAL, row[i], row[j], 0.1);
        }
    }
    if s.near() {
        for k in 1..bays {
            let t = k as f32 / bays as f32;
            s.rod(
                METAL,
                roof[0].lerp(roof[1], t),
                roof[3].lerp(roof[2], t),
                0.1,
            );
            s.rod(
                METAL,
                roof[1].lerp(roof[2], t),
                roof[0].lerp(roof[3], t),
                0.1,
            );
        }
    }
}

/// USS Torsk (1944), 95 m long, her bow toward `+x`, with a shark's grin painted on it.
fn torsk(s: &mut Site) {
    let stations = [
        Station(-47.4, [[-1.4, 0.1], [-0.8, 0.3], [0.4, 0.4], [1.3, 0.2]]),
        Station(-38., [[-4., 0.5], [-1., 2.], [0.5, 2.1], [2.1, 1.5]]),
        Station(-22., [[-4.8, 1.4], [-1.2, 3.9], [0.4, 3.9], [2.4, 2.2]]),
        Station(8., [[-4.9, 1.6], [-1.2, 4.16], [0.4, 4.1], [2.6, 2.6]]),
        Station(26., [[-4.8, 1.2], [-1., 3.6], [0.6, 3.6], [3.1, 2.7]]),
        Station(39., [[-4.2, 0.4], [-0.8, 1.8], [0.8, 1.9], [3.9, 2.2]]),
        Station(45.5, [[-2.4, 0.1], [-0.6, 0.6], [1., 0.6], [4.5, 1.1]]),
        Station(47.4, [[0.4, 0.05], [0.8, 0.1], [1.6, 0.15], [4.6, 0.2]]),
    ];
    hull(s, 0., &stations, &[SUBMARINE; 3], SHADE);
    let sail = [
        [-6., 0.],
        [-3., -1.3],
        [6., -1.3],
        [9., 0.],
        [6., 1.3],
        [-3., 1.3],
    ]
    .map(Vec2::from);
    s.polygon(SUBMARINE, &sail, 2.4, 7.4);
    if !s.near() {
        return;
    }
    for (x, top) in [(0., 12.4), (1.8, 13.4), (4., 10.2)] {
        s.beam(SHADE, Vec3::new(x, 7.4, 0.), Vec3::new(x, top, 0.), 0.13);
    }
    s.block(SHADE, [15., 0., 2.4, 1.6], 2.7, 3.7);
    s.beam(
        SUBMARINE,
        Vec3::new(15., 3.9, 0.),
        Vec3::new(20., 4.5, 0.),
        0.12,
    );
    // The grin: red, with white teeth above and below, on each side of the bow.
    for side in [-1., 1.] {
        let mouth = |x: f32, y: f32| {
            let t = (x - 39.) / 6.5;
            Vec3::new(x, y, side * (2.05 - 1.2 * t + 0.09))
        };
        let gape = [
            mouth(39.4, 1.1),
            mouth(45., 0.9),
            mouth(45., 2.4),
            mouth(40.4, 2.1),
        ];
        face(s.m.part(SHIP_RED), &gape, Vec3::Z * side);
        for i in 0..6 {
            let x = 40.2 + 0.8 * i as f32;
            let lift = Vec3::Z * side * 0.05;
            for tooth in [
                [mouth(x, 2.35), mouth(x + 0.8, 2.4), mouth(x + 0.4, 1.7)],
                [mouth(x, 0.95), mouth(x + 0.8, 0.9), mouth(x + 0.4, 1.5)],
            ] {
                face(s.m.part(WHITE), &tooth.map(|p| p + lift), Vec3::Z * side);
            }
        }
    }
}

/// The lightship Chesapeake (1930), 40.6 m long, her bow toward `+x`: red, with her station's
/// name on both sides and a lantern on each mast.
fn chesapeake(s: &mut Site) {
    let stations = [
        Station(-20.2, [[-0.6, 0.6], [0.3, 2.2], [3.6, 3.]]),
        Station(-15., [[-3., 1.4], [0.3, 4.], [3.4, 4.4]]),
        Station(-4., [[-3.4, 2.2], [0.3, 4.5], [3.4, 4.55]]),
        Station(8., [[-3.4, 1.6], [0.3, 4.1], [3.8, 4.4]]),
        Station(16., [[-3.2, 0.3], [0.3, 1.8], [4.6, 3.]]),
        Station(20.2, [[-0.6, 0.1], [0.4, 0.2], [5.1, 0.5]]),
    ];
    hull(s, 0., &stations, &[TILE, SHIP_RED], SHADE);
    s.block(WHITE, [-2., 0., 17., 5.6], 3.4, 6.1);
    s.block(WHITE, [4.6, 0., 5., 5.], 6.1, 8.6);
    s.turn([196, 156, 84], [-3.6, 0.], &[(1.1, 6.1), (1.1, 11.4)]);
    for (x, top) in [(9.8, 19.4), (-10.6, 17.6)] {
        s.beam(
            [196, 156, 84],
            Vec3::new(x, 3.4, 0.),
            Vec3::new(x, top - 2., 0.),
            0.24,
        );
        s.roundel(
            METAL,
            [x, 0.],
            &[(0.9, top - 2.4), (0.9, top - 0.6), (0., top)],
        );
    }
    if !s.near() {
        return;
    }
    for z in [-2.55, 2.55] {
        s.block(GLASS, [4.6, z, 4., 0.1], 7.2, 8.1);
    }
    let name = Lettering {
        colour: WHITE,
        size: [1.25, 1.9],
        pitch: 1.95,
        stroke: 0.15,
    };
    if s.full() {
        for turn in [0., PI] {
            s.set_down([-3.6, 0.], turn, |s| {
                name.spell(s, "CHESAPEAKE", [0., 1.1, 4.62], false)
            });
        }
    }
}
