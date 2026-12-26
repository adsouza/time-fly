//! Joya de Cerén: a farming village caught by a volcano's ash one evening, and the sheds over the
//! part of it that is dug out. The village leaned thirty degrees, and `+x` runs south of east.
use super::*;

const ADOBE: Colour = [196, 166, 124];
const TILLED: Colour = [122, 96, 68];
const MAIZE: Colour = [116, 142, 62];
const AGAVE: Colour = [122, 150, 132];
const TIN: Colour = [168, 172, 170];

/// The houses, storehouses and halls: middle, length and width.
const HOUSES: [([f32; 2], [f32; 2]); 10] = [
    // Household 1: the house, its storehouse and its workshop.
    ([33., 6.], [4.6, 4.2]),
    ([40., 2.], [3.4, 3.2]),
    ([28., 14.], [3.2, 3.]),
    // Household 2 and its storehouse.
    ([-12., 29.], [4.8, 4.4]),
    ([-18., 24.], [3.6, 3.2]),
    // The hall on the plaza, the largest building.
    ([-28., -12.], [8., 5.]),
    // The storehouse with the agave garden.
    ([-38., -3.], [4., 3.6]),
    // The hall of the festivals and the seer's house.
    ([14., -10.], [5.2, 4.4]),
    ([20., -17.], [4., 3.4]),
    ([-6., -20.], [4.4, 4.]),
];

pub(super) fn village(s: &mut Site) {
    if s.phase == Some("now") {
        return sheds(s);
    }
    s.with_finish(Finish::Plaster, |s| {
        for (i, ([x, z], [l, w])) in HOUSES.into_iter().enumerate() {
            let hall = i == 5;
            let lo = 0.65;
            s.block(ADOBE, [x, z, l + 2.2, w + 1.6], 0., lo);
            let h = if hall { 2.8 } else { 2.2 };
            let doors = [
                [0.; 2],
                [0.; 2],
                [0.; 2],
                [if hall { 1.8 } else { 0.9 }, 1.7],
            ];
            s.room(ADOBE, [x, z, l, w], 0.35, [lo, lo + h], doors);
            s.thatched([x, z, l + 2.4, w + 2.2], [lo + h - 0.1, 0.62 * w]);
        }
        // The round kitchen of cane and thatch.
        let [x, z] = [36., 13.];
        s.ring(TIMBER, Vec2::new(x, z), [1.75, 1.9], 0., 1.9);
        s.roundel(THATCH, [x, z], &[(2.7, 1.8), (0., 4.6)]);
        // The bath of steam: a clay box under a dome under a roof of palm.
        let [x, z] = [-22., 33.];
        s.block(ADOBE, [x, z, 5.4, 5.4], 0., 0.62);
        s.room(
            ADOBE,
            [x, z, 3.8, 3.8],
            0.4,
            [0.62, 1.9],
            [[0.; 2], [0.; 2], [0.5, 0.8], [0.; 2]],
        );
        s.dome_on(ADOBE, [x, z], 1.9, 1.9, 0.73);
        s.shelter([x, z, 6.6, 6.6], [0., 3., 1.7]);
    });
    fields(s);
    // Fruit trees: cacao, guava and calabash.
    for (i, (x, z)) in [
        (25., 1.),
        (45., 10.),
        (-6., 24.),
        (-24., 26.),
        (-42., -12.),
        (4., -4.),
        (8., -22.),
        (-16., -24.),
        (22., 20.),
        (-46., 8.),
        (-8., 2.),
        (48., -12.),
    ]
    .into_iter()
    .enumerate()
    {
        s.tree(Vec2::new(x, z), 0., 4.5 + 3. * spread(i + 4));
    }
}

/// Maize in ridges, its stalks bent over with the ears still on, and a garden of agave.
fn fields(s: &mut Site) {
    for (x, z, l, w) in [
        (38., 27., 34., 18.),
        (-2., 11., 24., 15.),
        (44., -21., 22., 20.),
        (-42., 20., 16., 22.),
    ] {
        let rows = (w / 1.6) as usize;
        for r in 0..rows {
            let v = z - 0.5 * w + 1.6 * (r as f32 + 0.5);
            s.taper(TILLED, [x, v, l, 1.1], 0., 0.62, [l - 0.4, 0.5]);
            if !s.near() {
                continue;
            }
            let n = (l / if s.full() { 1.6 } else { 3.2 }) as usize;
            for i in 0..n {
                let u = x - 0.5 * l + l * (i as f32 + 0.5) / n as f32;
                let h = 0.6 + 1.5 * (0.6 + 0.4 * spread(i * 7 + r * 13));
                s.m.part(MAIZE)
                    .prism(Vec3::new(u, 0.5, v), Vec3::new(u + 0.1, h, v), 0.16);
            }
        }
    }
    for i in 0..24 {
        let p = Vec2::new(-44. + 1.7 * (i % 4) as f32, -3. + 1.7 * (i / 4) as f32);
        s.post(
            AGAVE,
            p,
            &[(0.22, 0.), (0.62, 0.8), (0.1, 0.9)],
            s.steps(7, 5, 4),
        );
    }
}

/// The sheds of today: wide tin roofs over the dug pits, with the clay walls under them.
fn sheds(s: &mut Site) {
    for [x, z, l, w] in [
        [42.6, -3.8, 37.4, 27.4],
        [-10.5, 30.2, 31.8, 25.9],
        [-39.6, 3.2, 42.5, 29.3],
    ] {
        // A bank of ash round the pit, open at one end.
        for side in [-1., 1.] {
            let v = z + side * (0.5 * w - 1.6);
            s.taper(EARTH, [x, v, l, 3.2], 0., 1.5, [l - 0.6, 1.2]);
        }
        s.taper(
            EARTH,
            [x - 0.5 * l + 1.6, z, 3.2, w - 6.6],
            0.,
            1.5,
            [1.2, w - 6.8],
        );
        for ([hx, hz], [hl, hw]) in HOUSES {
            let inside = (hx - x).abs() < 0.5 * l - 3.6 && (hz - z).abs() < 0.5 * w - 3.6;
            if inside {
                s.block(ADOBE, [hx, hz, hl + 1.6, hw + 1.2], 0., 0.65);
                s.rooms_left(ADOBE, [hx, hz, hl, hw], [2, 1], 0.4, [0.65, 1.]);
            }
        }
        let bays = 5;
        for i in 0..=bays {
            let u = x + (l - 1.) * (i as f32 / bays as f32 - 0.5);
            for side in [-1., 1.] {
                let v = z + side * (0.5 * w - 0.5);
                s.beam(TIN, Vec3::new(u, 0., v), Vec3::new(u, 5.2, v), 0.12);
            }
            s.beam(
                TIN,
                Vec3::new(u, 5.2, z - 0.5 * w),
                Vec3::new(u, 5.2, z + 0.5 * w),
                0.1,
            );
        }
        pitched(s, TIN, [x - 0.5 * l, x + 0.5 * l], z, 0.5 * w, [5.4, 8.2]);
    }
    for (i, (x, z)) in [
        (16., 8.),
        (8., -14.),
        (-14., 6.),
        (20., 26.),
        (-26., -22.),
        (24., -27.),
        (52., 22.),
        (-52., 28.),
    ]
    .into_iter()
    .enumerate()
    {
        s.tree(Vec2::new(x, z), 0., 7. + 4. * spread(i + 9));
    }
}
