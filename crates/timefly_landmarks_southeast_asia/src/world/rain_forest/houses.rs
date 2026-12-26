//! Houses at the edge of the wild: a hunting lodge, a wooden temple, and a walk above a swamp.
use super::*;

/// The Kasara hunting lodge, now the seat of the park at Chitwan. `+z` is the back.
pub(super) fn lodge(s: &mut Site) {
    let now = s.phase == Some("now");
    let lawn: Colour = if now { GRASS } else { [122, 128, 74] };
    s.block(lawn, [0., 0., 64., 70.], 0., LOW);
    s.block([178, 164, 134], [0., -24., 5., 22.], 0.3, 0.72);
    let wall: Colour = [234, 228, 208];
    let roof: Colour = if now { [150, 74, 56] } else { [138, 128, 112] };
    let trim: Colour = if now { [108, 66, 44] } else { [92, 84, 70] };
    s.block([172, 164, 148], [0., -7.6, 32., 17.2], 0.3, 1.3);
    s.block([172, 164, 148], [-1.4, 11.4, 16.4, 22.], 0.3, 1.3);
    // Two storeys behind a two-storeyed veranda, and a wing for the kitchen and the servants.
    let front = [-0.3, -5.6, 30., 11.2];
    s.block(wall, front, 1.2, 8.8);
    s.block(wall, [-1.45, 11.5, 14.9, 19.6], 1.2, 7.2);
    s.block(wall, [5., 1.6, 13.8, 7.2], 1.2, 7.2);
    s.four_sided(roof, [-0.3, -7.6, 32., 17.4], 8.8, 3.6);
    s.four_sided(roof, [-1.45, 11.7, 16.6, 21.4], 7.2, 2.6);
    let bays = 9;
    for i in 0..=bays {
        let x = -15. + 29.4 * i as f32 / bays as f32;
        s.block(wall, [x, -14.8, 0.6, 0.6], 1.2, 8.8);
    }
    s.block(trim, [-0.3, -13., 30., 4.2], 4.7, 5.);
    s.block(wall, [-0.3, -14.9, 30., 0.4], 8.1, 8.8);
    if s.near() {
        for y in [2.1, 5.9] {
            s.beam(
                trim,
                Vec3::new(-15., y, -14.8),
                Vec3::new(14.4, y, -14.8),
                0.06,
            );
        }
        for i in 0..bays {
            let x = -13.4 + 29.4 * i as f32 / bays as f32;
            for y in [1.4, 5.1] {
                let tall = if i == 4 { 2.7 } else { 2.3 };
                s.block(trim, [x, -11.22, 1.3, 0.12], y, y + tall);
            }
        }
        for i in 0..6 {
            let z = 4.4 + 3. * i as f32;
            for side in [-1., 1.] {
                for y in [2.2, 5.] {
                    s.block(trim, [-1.45 + side * 7.48, z, 0.12, 1.2], y, y + 1.5);
                }
            }
        }
    }
    for (i, p) in [
        [-25., -26.],
        [25., -28.],
        [-26., 24.],
        [24., 26.],
        [27., 2.],
    ]
    .into_iter()
    .enumerate()
    {
        // Sal and silk-cotton trees, small when the hunters came.
        let h = if now { 19. - i as f32 } else { 13. - i as f32 };
        s.forest_tree(p.into(), 0.5, h, i);
    }
    if !now {
        // The hunters' tents.
        for i in 0..4 {
            let at = [-21. + 7. * i as f32, -27., 4.4, 3.4];
            if i != 3 {
                s.taper([214, 206, 178], at, 0.6, 3.2, [4.4, 0.1]);
            }
        }
    }
}

impl Site<'_> {
    /// A roof that slopes at all four sides over `[x, z, l, w]`, its ridge along the longer.
    fn four_sided(&mut self, c: Colour, [x, z, l, w]: [f32; 4], eaves: f32, rise: f32) {
        self.block(c, [x, z, l, w], eaves - 0.2, eaves);
        let ridge = |a: f32, b: f32| if a > b { a - 0.8 * b } else { 0.1 * b };
        let cap = [ridge(l, w), ridge(w, l)];
        self.taper(c, [x, z, l, w], eaves, eaves + rise, cap);
    }
}

/// Shangchul Mahadev's house at Shangarh: beams of cedar and courses of stone, under three roofs
/// of slate. `+z` looks over the meadow.
pub(super) fn temple(s: &mut Site) {
    let stone: Colour = [150, 146, 136];
    let cedar: Colour = [118, 78, 50];
    let slate: Colour = [94, 98, 104];
    s.block([112, 132, 74], [0., 0., 56., 46.], 0., LOW);
    s.block(stone, [0., 0., 15., 11.4], 0.3, 1.5);
    s.block(stone, [0., 6.4, 4., 1.6], 0.3, 1.05);
    // Dry stone and timber, course upon course, so that an earthquake shakes it and no more.
    let courses = 8;
    for i in 0..courses {
        let y = 1.4 + 0.42 * i as f32;
        let c = if i % 2 == 0 { stone } else { cedar };
        let out = if i % 2 == 0 { 0. } else { 0.12 };
        s.block(c, [0., 0., 8.6 + out, 5.4 + out], y, y + 0.42);
    }
    let gallery = 1.4 + 0.42 * courses as f32;
    s.block(cedar, [0., 0., 11.4, 7.6], gallery - 0.2, gallery);
    for i in 0..12 {
        let p = radial(i, 12);
        let p = p / p.abs().max_element() * Vec2::new(5.4, 3.5);
        s.block(cedar, [p.x, p.y, 0.22, 0.22], 1.4, gallery + 2.);
    }
    let mut lo = gallery;
    for (k, (l, w)) in [(8., 5.), (5.6, 3.6), (3.4, 2.4)].into_iter().enumerate() {
        let hi = lo + 2.1 - 0.2 * k as f32;
        s.block(cedar, [0., 0., l, w], lo - 0.3, hi);
        for side in [-1., 1.] {
            let n = 4 - k;
            let ends = [-0.42, 0.42].map(|t| Vec2::new(t * l, side * 0.5 * w));
            for i in 0..n {
                let p = ends[0].lerp(ends[1], (i as f32 + 0.5) / n as f32);
                s.block(DARK, [p.x, p.y, 0.7, 0.1], lo + 0.5, lo + 1.3);
            }
        }
        // Roofs that sweep out far, hung with little wooden bells.
        let (reach, rise) = (4.6 - 0.7 * k as f32, if k == 2 { 2.4 } else { 1.7 });
        let cap = if k == 2 {
            [0.5, 0.2]
        } else {
            [0.62 * l, 0.62 * w]
        };
        s.taper(slate, [0., 0., l + reach, w + reach], hi, hi + rise, cap);
        s.block(
            cedar,
            [0., 0., l + reach - 0.1, w + reach - 0.1],
            hi - 0.16,
            hi,
        );
        lo = hi + 0.72 * rise;
    }
    let top = lo + 0.7;
    s.post(
        [206, 170, 82],
        Vec2::ZERO,
        &[(0.24, top - 0.4), (0.3, top + 0.2), (0., top + 1.3)],
        6,
    );
    s.block(DARK, [0., 2.78, 1.2, 0.1], 1.5, 3.3);
    // The standing stones that the Pandavas are said to have left, and cedars round the back.
    for i in 0..5 {
        let x = -16. + 8. * i as f32;
        s.taper(
            stone,
            [x, 17. + 2. * spread(i), 0.7, 0.4],
            0.5,
            1.9,
            [0.4, 0.2],
        );
    }
    for i in 0..15 {
        let p = Vec2::new(
            -25. + 3.5 * i as f32,
            -19. + 7. * spread(i * 3) * if i % 2 == 0 { 1. } else { 0.2 },
        );
        cedar_tree(
            s,
            p,
            if i == 4 {
                24.
            } else {
                14. + 8. * spread(i * 5)
            },
        );
    }
}

/// A deodar: level boughs in tiers.
fn cedar_tree(s: &mut Site, p: Vec2, h: f32) {
    let n = s.steps(8, 6, 4);
    s.post(
        BARK,
        p,
        &[(0.022 * h, 0.4), (0.008 * h, 0.9 * h)],
        s.steps(6, 5, 3),
    );
    let tiers = 6;
    for i in 0..tiers {
        let t = i as f32 / tiers as f32;
        let (y, r) = (LOW + h * (0.2 + 0.66 * t), 0.2 * h * (1. - 0.82 * t));
        let up = if i + 1 == tiers {
            LOW + h
        } else {
            y + 0.15 * h
        };
        let c = if i % 2 == 0 {
            [62, 88, 66]
        } else {
            [72, 98, 70]
        };
        s.post(c, p, &[(0.2 * r, y - 0.01 * h), (r, y), (0., up)], n);
    }
}

/// The walk's line above the swamp at Loh Buaya, from the jetty to the hall and round again.
const RING: [[f32; 2]; 24] = [
    [-147., 14.],
    [-139.8, 4.],
    [-91.1, -38.1],
    [-86.4, -47.2],
    [-80.8, -61.1],
    [-74., -65.2],
    [-62.7, -68.2],
    [-53., -66.7],
    [-45.6, -61.7],
    [-37.9, -43.4],
    [-24.6, -2.1],
    [-42.5, -3.6],
    [-47.5, -0.8],
    [-59.3, 24.],
    [-70.4, 38.2],
    [-77.5, 50.8],
    [-87.4, 58.3],
    [-96.1, 65.4],
    [-111.3, 60.6],
    [-120., 54.6],
    [-129.5, 44.1],
    [-138.3, 33.8],
    [-144.6, 16.3],
    [-147., 14.],
];
const ON: [[f32; 2]; 6] = [
    [-24.6, -2.1],
    [-12.2, -1.1],
    [5.9, 2.4],
    [17.7, 8.4],
    [22.6, 14.5],
    [82., 20.],
];

pub(super) fn walk(s: &mut Site) {
    let half = Vec2::new(152., 74.);
    let grass: Colour = [140, 130, 78];
    s.block(grass, [0., 0., 2. * half.x, 2. * half.y], 0., LOW);
    let mud: Colour = [112, 100, 76];
    for i in 0..12 {
        let p = Vec2::new(
            -86. + 70. * (spread(i * 7) - 0.5),
            70. * (spread(i * 5 + 3) - 0.5),
        );
        let r = 8. + 8. * spread(i * 3);
        let ring: Vec<_> = (0..12)
            .map(|k| p + radial(k, 12) * r * (0.8 + 0.2 * spread(k + i)))
            .collect();
        let c = if i % 4 == 3 { WATER } else { mud };
        s.polygon(c, &ring, 0.3, 0.7 + 0.008 * i as f32);
    }
    for path in [&RING[..], &ON[..]] {
        for w in path.windows(2) {
            planks(s, w[0].into(), w[1].into());
        }
    }
    // The hall with its round-ended roof, and the rangers' lodge.
    hall(s, Vec2::new(96., 18.), 0.1, [21., 19.], 9.);
    hall(s, Vec2::new(134., 30.), -0.55, [19., 18.], 7.4);
    // Lontar palms stand about in dry grass.
    for i in 0..s.steps(46, 30, 14) {
        let p = Vec2::new(
            294. * (spread(i * 13 + 4) - 0.5),
            136. * (spread(i * 29 + 7) - 0.5),
        );
        let near = |path: &[[f32; 2]]| {
            path.windows(2).any(|w| {
                let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
                let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
                p.distance(a.lerp(b, t)) < 5.
            })
        };
        if near(&RING) || near(&ON) || p.x > 72. && p.y > -4. {
            continue;
        }
        let h = if i == 1 { 15. } else { 7. + 7. * spread(i * 3) };
        lontar(s, p, h);
    }
}

/// A stretch of deck two metres up, on posts, with a rail at each side.
fn planks(s: &mut Site, a: Vec2, b: Vec2) {
    let (wide, y) = (3., 2.7);
    let along = b - a;
    s.placed(0.5 * (a + b), along.to_angle(), |s| {
        let l = along.length() + 1.;
        s.block(TIMBER, [0., 0., l, wide], y - 0.3, y);
        if !s.near() {
            return;
        }
        let n = (l / 5.).ceil() as usize;
        for side in [-1., 1.] {
            let z = side * (0.5 * wide - 0.1);
            for i in 0..=n {
                let x = l * (i as f32 / n as f32 - 0.5) * 0.98;
                s.block(TIMBER, [x, z, 0.18, 0.18], 0.4, y + 1.1);
            }
            for y in [y + 0.6, y + 1.05] {
                s.beam(
                    TIMBER,
                    Vec3::new(-0.5 * l, y, z),
                    Vec3::new(0.5 * l, y, z),
                    0.05,
                );
            }
        }
    });
}

fn hall(s: &mut Site, at: Vec2, yaw: f32, [l, w]: [f32; 2], high: f32) {
    let thatch: Colour = [128, 112, 90];
    s.placed(at, yaw, |s| {
        s.block(TIMBER, [0., 0., l, w], 2.2, 2.7);
        for i in 0..5 {
            for side in [-1., 1.] {
                let x = 0.46 * l * (i as f32 / 2. - 1.);
                s.block(TIMBER, [x, side * 0.46 * w, 0.35, 0.35], 0.4, 5.6);
            }
        }
        s.block([206, 196, 170], [0., -0.12 * w, 0.8 * l, 0.6 * w], 2.6, 5.6);
        s.block(DARK, [0., 0.185 * w, 3., 0.12], 2.7, 5.);
        s.block(thatch, [0., 0., l + 2., w + 2.], 5.4, 5.7);
        s.taper(
            thatch,
            [0., 0., l + 2., w + 2.],
            5.7,
            high,
            [0.6 * l, 0.3 * w],
        );
        s.taper(
            thatch,
            [0., 0., 0.6 * l, 0.3 * w],
            high,
            high + 1.6,
            [0.5 * l, 0.2],
        );
    });
}

/// A palm with a ball of stiff fans.
fn lontar(s: &mut Site, p: Vec2, h: f32) {
    let n = s.steps(7, 5, 4);
    s.post([104, 94, 82], p, &[(0.3, 0.4), (0.2, h - 1.6)], n);
    let r = 1.7;
    let y = LOW + h - r - LOW;
    let ball = [
        (0.3 * r, y - 0.8 * r),
        (r, y - 0.2 * r),
        (0.8 * r, y + 0.5 * r),
        (0., y + r),
    ];
    s.post([92, 112, 62], p, &ball, n);
}
