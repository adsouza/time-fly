//! Vat Phou: a Khmer temple laid out down a mountainside, from the spring under the cliff to two
//! great courts on the plain. `+x` runs down the axis, east by south.
use super::*;
use crate::world::maya::Plan;

const PLAN: Plan = Plan {
    mid: Vec2::new(-409., 0.),
    yaw: 98.,
};
const HALF: Vec2 = Vec2::new(225., 110.);
/// The axis of the temple runs a little south of the model's middle.
const AXIS: f32 = 10.;
const ROCK: Colour = [126, 114, 100];
const LOW: f32 = 0.66;
/// The floor of the upper terrace, where the sanctuary stands.
const TOP: f32 = 70.;

/// The hillside's height over the plain, every 25 m down the axis and every 24 m across it.
const SLOPE: [[f32; 10]; 19] = [
    [90., 94., 97., 97., 95., 93., 92., 92., 85., 81.],
    [76., 78., 80., 80., 77., 78., 79., 78., 68., 63.],
    [66., 67., 68., 70., 72., 72., 70., 65., 54., 49.],
    [56., 56., 59., 61., 61., 61., 58., 52., 45., 38.],
    [45., 46., 46., 46., 47., 48., 45., 42., 38., 31.],
    [33., 34., 34., 34., 36., 37., 36., 35., 33., 28.],
    [26., 26., 27., 28., 29., 29., 28., 28., 27., 24.],
    [20., 21., 22., 23., 22., 21., 21., 23., 23., 21.],
    [16., 17., 17., 18., 18., 17., 18., 18., 20., 18.],
    [13., 14., 14., 15., 15., 14., 14., 12., 15., 14.],
    [12., 12., 13., 13., 11., 10., 9., 8., 11., 9.],
    [12., 11., 10., 9., 6., 5., 3., 2., 4., 3.],
    [12., 10., 8., 4., 2., 2., 2., 1., 0., 1.],
    [10., 9., 7., 3., 1., 2., 2., 0., 0., 1.],
    [7., 8., 7., 4., 1., 2., 2., 0., 0., 0.],
    [4., 4., 3., 1., 0., 1., 1., 0., 0., 0.],
    [1., 2., 1., 0., 0., 0., 0., 0., 0., 0.],
    [0., 1., 0., 0., 0., 0., 0., 0., 0., 0.],
    [0., 0., 0., 0., 0., 0., 0., 0., 0., 0.],
];

/// The terraces down the axis: where each begins and ends, half its width, and its height.
const TERRACES: [([f32; 2], f32, f32); 7] = [
    ([-214., -172.], 33., TOP),
    ([-144., -118.], 20., 46.),
    ([-118., -90.], 17., 36.),
    ([-90., -58.], 15., 27.),
    ([-58., -26.], 15., 20.),
    ([-26., 4.], 15., 14.),
    ([4., 22.], 18., 7.),
];

pub(super) fn hillside(s: &mut Site) {
    let look = Look::of(s);
    ground(s);
    terraces(s, look);
    sanctuary(s, look);
    spring(s);
    way(s, look);
    for (at, south) in [(PLAN.at(-245., 5.), false), (PLAN.at(-257., -76.), true)] {
        quadrangle(s, look, at, south);
    }
    nandin(s, look);
    let many = if look == Look::Lost { 230 } else { 150 };
    s.jungle([0., 0., 440., 212.], many, |p| {
        let v = (p.y - AXIS).abs();
        let court = p.x > 112. && v < 78. && look != Look::Lost;
        let upper = p.x < -140. && v < 35.;
        let hall = p.x > 122. && p.y.abs() < 84.;
        (v > 19. && !court && !upper && !hall).then(|| slope(p))
    });
}

/// The hill's height at `p`.
fn slope(p: Vec2) -> f32 {
    let u = ((p.x + HALF.x) / 25.).clamp(0., 17.99);
    let v = ((p.y + HALF.y) / 220. * 9.).clamp(0., 8.99);
    let (i, k) = (u as usize, v as usize);
    let (u, v) = (u.fract(), v.fract());
    let row = |i: usize| SLOPE[i][k] * (1. - v) + SLOPE[i][k + 1] * v;
    (row(i) * (1. - u) + row(i + 1) * u).min(cut(p)).max(LOW)
}

/// The most the hill may rise at `p` without burying the terraces and courts cut into it.
fn cut(p: Vec2) -> f32 {
    let v = (p.y - AXIS).abs();
    let mut most = f32::MAX;
    for ([a, b], half, y) in TERRACES {
        if v < half + 8. && p.x > a - 6. && p.x < b + 6. {
            most = most.min(y - 0.5);
        }
    }
    if v < 35. && (-178. ..-138.).contains(&p.x) {
        most = most.min(TOP - 1.5 + 0.75 * (-172. - p.x).min(0.) - 3.);
    }
    let way = p.x > 14. && v < 18.;
    let bull = (p - PLAN.at(-321., -54.)).abs().max_element() < 18.;
    if way {
        most = most.min(if p.x < 56. { 3.2 } else { LOW });
    }
    if bull {
        most = most.min(1.2);
    }
    if p.x > 112. { most.min(LOW) } else { most }
}

fn ground(s: &mut Site) {
    let n = s.m.colliders.len();
    let steps = [s.steps(90, 60, 30), s.steps(44, 30, 15)];
    s.shell(TURF, steps[0], steps[1], |u, v| {
        let p = Vec2::new(2. * u - 1., 2. * v - 1.) * HALF;
        point(p, slope(p))
    });
    // The rim down to the plain, so that nobody sees under the hill.
    for side in [-1., 1.] {
        s.shell(TURF, steps[0], 1, |u, v| {
            let p = Vec2::new(2. * u - 1., side) * HALF;
            point(p, slope(p) * v)
        });
        s.shell(TURF, steps[1], 1, |u, v| {
            let p = Vec2::new(side, 2. * u - 1.) * HALF;
            point(p, slope(p) * v)
        });
    }
    s.m.colliders.truncate(n);
    s.heap(HALF, 10., slope);
}

/// Seven narrow tiers under the sanctuary, and below them terraces with a stair from each to the
/// next.
fn terraces(s: &mut Site, look: Look) {
    let c = if look == Look::New { SANDSTONE } else { ROCK };
    let laid = |s: &mut Site, [a, b]: [f32; 2], half: f32, y: f32| {
        let at = [0.5 * (a + b), AXIS, b - a, 2. * half];
        s.block(c, at, 0., y);
        s.block(PATH, [at[0], at[1], at[2] - 1., at[3] - 1.], y, y + 0.1);
    };
    for ([a, b], half, y) in TERRACES {
        laid(s, [a, b], half, y);
    }
    for i in 0..7 {
        let a = -172. + 4. * i as f32;
        laid(
            s,
            [a, a + 4.],
            27. - 0.6 * i as f32,
            TOP - 3. * (i + 1) as f32,
        );
    }
    s.climb(
        SANDSTONE,
        Vec3::new(-141., 46., AXIS),
        Vec3::new(-172., TOP, AXIS),
        5.,
        44.,
    );
    for w in TERRACES[1..].windows(2) {
        let (x, hi, lo) = (w[0].0[1], w[0].2, w[1].2);
        s.climb(
            SANDSTONE,
            Vec3::new(x + 1.1 * (hi - lo), lo, AXIS),
            Vec3::new(x, hi, AXIS),
            6.,
            lo - 1.,
        );
    }
    // Frangipani trees lean over the stairs.
    for i in 0..s.steps(16, 12, 8) {
        let ([a, b], _, y) = TERRACES[1 + i % 5];
        let side = if i % 2 == 0 { -1. } else { 1. };
        let x = a + (b - a) * (0.2 + 0.6 * spread(i * 3));
        s.tree(
            Vec2::new(x, AXIS + side * 6.5),
            y - 0.2,
            4.5 + 1.5 * spread(i),
        );
    }
}

/// The sanctuary: a stone hall with three doors, and behind it an older cell of brick.
fn sanctuary(s: &mut Site, look: Look) {
    let new = look == Look::New;
    let c = SANDSTONE;
    let floor = TOP + 1.6;
    s.block(c, [-189., AXIS, 24., 13.], TOP, floor);
    s.climb(
        c,
        Vec3::new(-174.6, TOP, AXIS),
        Vec3::new(-177.4, floor, AXIS),
        4.,
        TOP - 0.4,
    );
    let hall = Hall {
        tone: [c, if new { TILE } else { MOSS }],
        high: 4.8,
        rise: 3.8,
        whole: new,
    };
    s.long_hall(&hall, [-184.6, AXIS, 13., 8.], floor);
    if !new {
        // Tin over the holy place, since the stone roof fell.
        s.gabled(TILE, [-193., AXIS, 7., 9.], [floor + 5.4, floor + 7.2]);
    }
    for side in [-1., 1.] {
        s.prasat(
            c,
            Vec2::new(-184.6, AXIS + side * 4.6),
            floor - 0.4,
            [3.4, 6.4],
            false,
            if new { 1. } else { 0.7 },
        );
    }
    let cell = Vec2::new(-195.4, AXIS);
    s.prasat(
        BRICK,
        cell,
        floor,
        [8., 13.],
        false,
        if new { 1. } else { 0.4 },
    );
    // The three gods cut in the rock behind, the library, and the stone crocodile and elephant.
    let gods = [
        Vec2::new(-1.6, 0.),
        Vec2::new(1.6, 0.),
        Vec2::new(1.6, 1.3),
        Vec2::new(0.7, 1.7),
        Vec2::new(0., 2.3),
        Vec2::new(-0.7, 1.7),
        Vec2::new(-1.6, 1.3),
    ];
    s.block(ROCK, [-206., -6., 4., 7.], TOP, TOP + 3.6);
    s.relief(c, Vec3::new(-204., TOP + 0.4, -6.), Vec2::X, &gods, 0.25);
    s.long_hall(
        &Hall {
            high: 3.,
            rise: 2.,
            ..hall
        },
        [-183., AXIS + 17., 7., 4.6],
        TOP,
    );
    let stones = [Vec2::new(-196., -17.), Vec2::new(-186., -19.5)];
    for (i, p) in stones.into_iter().enumerate() {
        s.taper(
            ROCK,
            [p.x, p.y, 4.6, 3.],
            TOP,
            TOP + 1.6 + i as f32,
            [3.6, 2.2],
        );
        let beast = [
            Vec2::new(-1.4, 0.2),
            Vec2::new(1.4, 0.2),
            Vec2::new(1., 1.),
            Vec2::new(-1., 1.2),
        ];
        s.relief(
            c,
            Vec3::new(p.x, TOP + 0.2, p.y + 1.3),
            Vec2::Y,
            &beast,
            0.3,
        );
    }
}

/// The cliff over the upper terrace, with the spring that runs from its foot.
fn spring(s: &mut Site) {
    for (i, z) in [-18., -2., 14., 30., 44.].into_iter().enumerate() {
        let h = 17. + 5. * spread(i + 2);
        let x = -218.6 + 1.6 * spread(i);
        let at = [x, z, 11., 17.];
        s.taper(ROCK, at, TOP - 4., TOP + h, [8., 16.]);
        // The brow leans out over the spring.
        s.taper(
            ROCK,
            [x + 1., z, 11., 16.],
            TOP + 0.62 * h,
            TOP + h,
            [9., 15.],
        );
    }
    let p = Vec2::new(-209.6, AXIS + 6.);
    s.block(SANDSTONE, [p.x, p.y, 4., 5.], TOP, TOP + 0.9);
    s.block(WATER, [p.x, p.y, 3., 4.], TOP, TOP + 0.96);
    s.block(SANDSTONE, [-204., p.y, 8., 0.5], TOP + 1.4, TOP + 1.7);
    for i in 0..3 {
        let x = -207. + 3. * i as f32;
        s.block(SANDSTONE, [x, p.y, 0.4, 0.4], TOP, TOP + 1.4);
    }
}

/// The processional way between its stone posts, up from the plain.
fn way(s: &mut Site, look: Look) {
    let runs = [([22., 60.], 3.8), ([60., 200.], 1.4)];
    for ([a, b], y) in runs {
        s.block(PATH, [0.5 * (a + b), AXIS, b - a, 9.], 0.2, y);
        let ends = [a + 2., b - 2.].map(|x| Vec2::new(x, AXIS));
        s.bud_posts(ends, 10.6, y - 0.8, 4.6);
    }
    s.climb(
        SANDSTONE,
        Vec3::new(25.6, 3.8, AXIS),
        Vec3::new(22., 7., AXIS),
        6.,
        3.,
    );
    s.climb(
        SANDSTONE,
        Vec3::new(63., 1.4, AXIS),
        Vec3::new(60., 3.8, AXIS),
        6.,
        1.,
    );
    // Galleries on pillars once stood on both sides.
    let n = s.steps(12, 8, 4);
    for side in [-1., 1.] {
        for i in 0..n {
            let x = 66. + 42. * i as f32 / (n - 1) as f32;
            let whole = look == Look::New || i % 3 == 0;
            let top = if whole { 4.6 } else { 2.4 };
            s.block(LATERITE, [x, AXIS + side * 9.6, 0.7, 0.7], 0.4, top);
        }
        if look == Look::New {
            let at = [87., AXIS + side * 9., 45., 4.];
            s.gabled(TILE, at, [4.6, 6.6]);
        }
    }
    // The guardian with his club, still upright by the stair.
    let p = Vec2::new(-6., AXIS - 9.);
    s.placed(p, 0., |s| {
        s.taper(SANDSTONE, [0., 0., 0.8, 1.2], 13.6, 15.4, [0.5, 1.1]);
        s.post(
            SANDSTONE,
            Vec2::ZERO,
            &[(0.28, 15.4), (0.3, 15.8), (0., 16.2)],
            6,
        );
        s.block(SANDSTONE, [0.6, 0.1, 0.2, 0.2], 13.6, 15.);
    });
}

/// One of the two courts by the way: long halls round a yard, blind outside but for windows with
/// turned stone bars.
fn quadrangle(s: &mut Site, look: Look, p: Vec2, south: bool) {
    let new = look == Look::New;
    let c = if south { LATERITE } else { SANDSTONE };
    let (l, w) = (64., 42.);
    let facing = if south { -1. } else { 1. };
    s.block(PATH, [p.x, p.y, l + 3., w + 3.], 0.4, 1.4);
    let hall = |high, rise, whole| Hall {
        tone: [c, if new { TILE } else { MOSS }],
        high,
        rise,
        whole,
    };
    let floor = 1.4;
    let near = p.y + facing * (0.5 * w - 3.);
    let far = p.y - facing * (0.5 * w - 3.);
    s.long_hall(&hall(5.2, 3.8, new), [p.x, near, l - 12., 6.], floor);
    s.long_hall(&hall(4., 2.8, new), [p.x, far, l - 10., 4.6], floor);
    for side in [-1., 1.] {
        let x = p.x + side * (0.5 * l - 2.4);
        s.long_hall(&hall(4., 2.8, new), [x, p.y, 4.6, w - 3.], floor);
    }
    // The main door, with a tall carved gable, faces the way.
    let porch = [p.x, near + facing * 3.4, 6., 5.];
    s.block(c, porch, floor, floor + 0.3);
    s.long_hall(&hall(5.4, 4.4, true), porch, floor + 0.3);
    if !new {
        s.strewn(c, [p.x, p.y, 40., 22.], floor, s.steps(24, 14, 6), 1.1);
    }
    if look == Look::Now && !south {
        // Props and new blocks from the repairs.
        for i in 0..s.steps(6, 4, 2) {
            let x = p.x - 20. + 8. * i as f32;
            let a = Vec3::new(x, floor, near - facing * 6.);
            s.beam(
                TIMBER,
                a,
                Vec3::new(x, floor + 4., near - facing * 3.2),
                0.14,
            );
        }
    }
}

/// The small temple of Shiva's bull, south of the way.
fn nandin(s: &mut Site, look: Look) {
    let p = PLAN.at(-321., -54.);
    let new = look == Look::New;
    let whole = look != Look::Lost;
    s.block(SANDSTONE, [p.x, p.y, 9., 24.], 0.4, 1.8);
    let hall = Hall {
        tone: [SANDSTONE, if new { TILE } else { MOSS }],
        high: 4.,
        rise: 3.,
        whole: new,
    };
    s.long_hall(&hall, [p.x, p.y + 5., 5.6, 12.], 1.8);
    let share = if whole { 1. } else { 0.4 };
    s.prasat(
        SANDSTONE,
        Vec2::new(p.x, p.y - 5.),
        1.8,
        [6., 9.],
        false,
        share,
    );
}
