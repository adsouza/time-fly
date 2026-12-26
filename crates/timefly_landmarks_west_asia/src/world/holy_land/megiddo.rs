//! Megiddo, a mound of some twenty-five towns over the pass from the plain of Jezreel. `+x` runs
//! east and `+z` south.
use super::*;

const LIME: Colour = [208, 196, 166];
const LIME_WORN: Colour = [180, 168, 138];
const GRASS: Colour = [150, 142, 92];
const NONE: [f32; 2] = [0., 0.];

/// The flat top's edge, drawn from the shape of the ground.
const RIM: [[f32; 2]; 14] = [
    [146., 6.],
    [138., 62.],
    [96., 104.],
    [36., 118.],
    [-34., 112.],
    [-92., 92.],
    [-132., 46.],
    [-140., -10.],
    [-118., -62.],
    [-70., -96.],
    [-14., -112.],
    [44., -110.],
    [100., -84.],
    [136., -40.],
];
/// The gate, on the north, and the altar's place on the east.
const GATE: Vec2 = Vec2::new(-8., -100.);
const ALTAR: Vec2 = Vec2::new(98., -20.);

pub(super) fn mound(s: &mut Site) {
    let h = match s.phase {
        Some("altar") => 14.,
        Some("palace") => 22.,
        Some("stables") => 28.,
        _ => 30.,
    };
    let rim = RIM.map(Vec2::from);
    let rings = [
        (wider(&rim, 2.6 * h), 0.),
        (wider(&rim, 1.1 * h), 0.55 * h),
        (rim.to_vec(), h),
    ];
    let bare = matches!(s.phase, Some("mound" | "dug"));
    let cap = if bare { GRASS } else { EARTH };
    s.crag(&[GRASS, GRASS, cap], &rings, 9., 0.012);
    let within = |p: Vec2, share: f32| p.length() < share * reach(&rim, p.normalize_or(Vec2::X));
    match s.phase {
        Some("altar") => {
            altar(s, h, true);
            wall(s, &rim, MUD, [h, 4.4], 4.);
            s.houses([0., 0., 280., 230.], h, 17., 3., |p| {
                within(p, 0.86) && p.distance(ALTAR - Vec2::new(16., 0.)) > 42.
            });
        }
        Some("palace") => {
            wall(s, &rim, MUD, [h, 5.6], 3.4);
            gate(s, h, MUD, 2);
            palace(s, h);
            temple_tower(s, h);
            s.houses([0., 0., 280., 230.], h, 19., 3.4, |p| {
                within(p, 0.84)
                    && (p - Vec2::new(-10., -62.)).abs().max_element() > 40.
                    && p.distance(ALTAR) > 28.
                    && (p.x + 8.).abs() > 6.
            });
        }
        Some("stables") => {
            wall(s, &rim, LIME, [h, 6.4], 3.6);
            gate(s, h, LIME, 3);
            stables(s, h, true);
            shaft(s, h, true);
            s.yard_house(LIME, [66., 62., 34., 30.], 8., [h, h + 7.]);
            s.houses([0., 0., 280., 230.], h, 18., 3.4, |p| {
                within(p, 0.84)
                    && !(p.x < -20. && p.y > 0.)
                    && !(p.x < -60. && p.y < 6.)
                    && !(p.x > 4. && p.y < -30.)
                    && (p - Vec2::new(66., 62.)).abs().max_element() > 28.
                    && (p.x + 8.).abs() > 6.
            });
        }
        Some("mound") => {
            for i in 0..s.steps(26, 14, 6) {
                let p = Vec2::new(
                    240. * (spread(i * 3) - 0.5),
                    190. * (spread(i * 7 + 1) - 0.5),
                );
                if within(p, 0.9) {
                    let r = 1. + 1.5 * spread(i + 5);
                    s.roundel(
                        SCRUB,
                        p.into(),
                        &[(r, h - 0.2), (0.8 * r, h + r), (0., h + 1.4 * r)],
                    );
                }
            }
            s.tree(Vec2::new(30., 10.), h - 0.1, 7.);
        }
        _ => dug(s, h),
    }
}

/// A town wall along the rim, open at the gate.
fn wall(s: &mut Site, rim: &[Vec2], c: Colour, [lo, h]: [f32; 2], thick: f32) {
    let line = wider(rim, -0.6 * thick);
    let step = s.steps(9, 18, 40) as f32;
    for (i, &a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        let n = ((b - a).length() / step).ceil() as usize;
        for k in 0..n {
            let at = |k: usize| a.lerp(b, k as f32 / n as f32);
            let mid = at(k).lerp(at(k + 1), 0.5);
            if s.phase != Some("altar") && mid.distance(GATE) < 14. {
                continue;
            }
            // Set in and out by turns.
            let out = mid.normalize() * if k % 2 == 0 { 0.5 } else { -0.3 };
            segment(
                &mut s.m,
                c,
                at(k) + out,
                at(k + 1) + out,
                lo - 1.,
                lo + h,
                thick,
            );
        }
    }
}

/// Two towers and `pairs` of guardrooms, reached by a ramp up the north slope.
fn gate(s: &mut Site, h: f32, c: Colour, pairs: usize) {
    let long = 5.6 * pairs as f32 + 2.;
    for side in [-1., 1.] {
        let x = GATE.x + side * 6.6;
        s.block(
            c,
            [x + side * 3.2, GATE.y + 0.5 * long - 4., 1.6, long],
            h - 1.,
            h + 7.4,
        );
        for i in 0..=pairs {
            let z = GATE.y - 4. + 5.6 * i as f32 + 0.8;
            s.block(c, [x, z, 8., 1.7], h - 1., h + 7.4);
        }
        s.block(c, [x + side * 0.6, GATE.y - 7., 8.4, 7.], h - 3., h + 9.4);
        s.teeth(c, [x + side * 0.6, GATE.y - 7., 8.4, 7.], h + 9.4, 2.);
        s.block(
            ROOF,
            [x, GATE.y + 0.5 * long - 4., 8., long],
            h + 7.4,
            h + 7.7,
        );
    }
    s.block(
        ROOF,
        [GATE.x, GATE.y + 0.5 * long - 4., 6., long],
        h + 6.4,
        h + 7.,
    );
    // The road comes up along the slope from the east, then turns in.
    road(s, h, 7.);
}

/// The road to the gate, `wide` across.
fn road(s: &mut Site, h: f32, wide: f32) {
    let (foot, turn) = (Vec2::new(104., -170.), Vec2::new(GATE.x, -122.));
    let n = s.steps(28, 14, 7);
    for i in 0..n {
        let at = |k: usize| foot.lerp(turn, k as f32 / n as f32);
        let hi = (h * (i as f32 + 1.) / n as f32).max(0.62);
        segment(&mut s.m, LIME_WORN, at(i), at(i + 1), 0., hi, wide);
    }
    s.block(LIME_WORN, [turn.x, turn.y + 6., wide + 1., 20.], 0., h);
}

/// The round altar, 8 m across, with three temples alike before it.
fn altar(s: &mut Site, y: f32, whole: bool) {
    let steps = s.steps(6, 4, 4);
    s.post(LIME, ALTAR, &[(4., y), (3.9, y + 1.5)], s.steps(20, 12, 8));
    let a = point(ALTAR + Vec2::X * 6.6, y);
    if steps > 0 {
        s.climb(LIME, a, point(ALTAR + Vec2::X * 3.6, y + 1.5), 2., y);
    }
    for (x, z) in [(80., -34.), (80., -12.), (104., -44.)] {
        let at = [x, z, 17., 13.];
        if whole {
            s.room(MUD, at, 1.8, [y, y + 5.4], [NONE, [2.4, 3.4], NONE, NONE]);
            s.block(ROOF, at, y + 5.4, y + 5.9);
            for side in [-2.8, 2.8] {
                s.post(
                    TIMBER,
                    Vec2::new(x + 11., z + side),
                    &[(0.5, y), (0.42, y + 4.6)],
                    8,
                );
                s.block(MUD, [x + 10.4, z + side * 2.14, 4.4, 1.4], y, y + 5.);
            }
            s.block(ROOF, [x + 10.4, z, 5., 13.4], y + 5., y + 5.4);
        } else {
            s.rooms_left(LIME_WORN, at, [1, 1], 1.8, [y, 1.2]);
        }
    }
}

/// The princes' palace beside the gate, round two courts.
fn palace(s: &mut Site, y: f32) {
    s.yard_house(MUD, [-34., -62., 30., 34.], 8., [y, y + 7.6]);
    s.yard_house(PLASTER, [18., -66., 28., 30.], 7., [y, y + 6.4]);
    s.teeth(MUD, [-34., -62., 30., 34.], y + 7.6, 2.4);
}

/// The temple with two towers at its door, over the old altar's place.
fn temple_tower(s: &mut Site, y: f32) {
    let [x, z] = [ALTAR.x - 4., ALTAR.y];
    s.room(
        LIME,
        [x, z, 21., 16.],
        3.,
        [y, y + 10.],
        [NONE, NONE, [3.4, 5.], NONE],
    );
    s.block(ROOF, [x, z, 20., 15.], y + 10., y + 10.4);
    s.teeth(LIME, [x, z, 21., 16.], y + 10., 2.2);
    for side in [-1., 1.] {
        s.block(LIME, [x + side * 6.6, z - 10., 6., 5.], y, y + 13.);
        s.teeth(LIME, [x + side * 6.6, z - 10., 6., 5.], y + 13., 1.8);
    }
}

/// Rows of long stalls: five round a square yard on the south, twelve on the north-east.
fn stables(s: &mut Site, y: f32, whole: bool) {
    s.block(PATCH, [-52., 74., 52., 40.], y, y + 0.15);
    for i in 0..5 {
        stall(s, [-88. + 12. * i as f32, 36., 11., 22.], y, whole);
    }
    for i in 0..5 {
        stall(s, [28. + 12. * i as f32, -58., 11., 22.], y, whole);
    }
    for i in 0..4 {
        stall(
            s,
            [
                18. + 12. * i as f32,
                -86. + 3. * (i as f32 - 1.5).abs(),
                11.,
                20.,
            ],
            y,
            whole,
        );
    }
}

/// One unit: a passage between two rows of pillars with mangers, and the horses' aisles.
fn stall(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32, whole: bool) {
    let h = 3.6;
    if whole {
        s.room(
            LIME,
            [x, z, l, w],
            0.7,
            [y, y + h],
            [NONE, NONE, NONE, [2., 2.6]],
        );
        s.block(ROOF, [x, z, l, w], y + h, y + h + 0.35);
        s.block(ROOF, [x, z, 3.4, w - 1.], y + h + 0.35, y + h + 1.2);
        return;
    }
    s.rooms_left(LIME_WORN, [x, z, l, w], [1, 1], 0.7, [y, 0.8]);
    for i in 0..s.steps(6, 4, 2) {
        let v = z + (w - 4.) * (i as f32 / (s.steps(6, 4, 2) - 1) as f32 - 0.5);
        for side in [-1.7, 1.7] {
            let k = 0.9 + 0.7 * spread(i + x.abs() as usize);
            s.block(LIME, [x + side, v, 0.5, 0.5], y, y + k);
            s.block(LIME_WORN, [x + side, v + 1.2, 0.6, 1.], y, y + 0.7);
        }
    }
}

/// The head of the shaft that led down 35 m and along a tunnel to the spring outside the wall.
fn shaft(s: &mut Site, y: f32, whole: bool) {
    let p = Vec2::new(-104., -10.);
    s.block(DARK, [p.x, p.y, 8., 8.], y, y + 0.12);
    let mut at = |x: f32, z: f32, l: f32, w: f32| {
        s.block(LIME, [p.x + x, p.y + z, l, w], y, y + 1.1);
    };
    at(0., -4.8, 11., 1.6);
    at(0., 4.8, 11., 1.6);
    at(-4.8, 0., 1.6, 8.);
    if whole {
        for (x, z) in [(-4.8, -4.8), (4.8, -4.8), (-4.8, 4.8), (4.8, 4.8)] {
            s.block(LIME, [p.x + x, p.y + z, 1.4, 1.4], y, y + 3.6);
        }
        s.block(ROOF, [p.x, p.y, 11.6, 11.6], y + 3.6, y + 4.);
    }
    for i in 0..s.steps(6, 4, 0) {
        let k = i as f32;
        s.block(
            LIME_WORN,
            [p.x + 3.6 - 1.1 * k, p.y - 3.2, 1., 1.6],
            y,
            y + 0.9 - 0.12 * k,
        );
    }
}

/// The digs: the round altar in a deep cut, the gate, stalls and a grain pit with double stairs.
fn dug(s: &mut Site, y: f32) {
    altar(s, y, false);
    stables(s, y, false);
    shaft(s, y, false);
    let long = 18.8;
    for side in [-1., 1.] {
        let x = GATE.x + side * 6.6;
        for i in 0..=3 {
            let z = GATE.y - 4. + 5.6 * i as f32 + 0.8;
            s.block(
                LIME_WORN,
                [x, z, 8., 1.7],
                y - 1.,
                y + 1.6 + 0.6 * spread(i),
            );
        }
        s.broken(
            LIME_WORN,
            [x + side * 3.2, GATE.y + 0.5 * long - 4., 1.6, long],
            y - 1.,
            2.6,
        );
    }
    road(s, y, 5.);
    // The round grain store.
    let pit = Vec2::new(-8., 24.);
    s.ring(LIME, pit, [5.4, 6.4], y, y + 0.8);
    s.block(DARK, [pit.x, pit.y, 7.4, 7.4], y, y + 0.1);
    s.rooms_left(LIME_WORN, [-34., -62., 30., 34.], [3, 3], 1.4, [y, 1.4]);
    s.rooms_left(LIME_WORN, [66., 62., 34., 30.], [4, 3], 1.2, [y, 1.2]);
    // The digs' floors, bare earth against the grass.
    for at in [
        [92., -26., 52., 48.],
        [48., -70., 70., 44.],
        [-64., 36., 64., 28.],
        [66., 62., 40., 36.],
        [-34., -62., 36., 40.],
        [6., 20., 12., 90.],
    ] {
        s.block(EARTH, at, y - 0.5, y + 0.06);
    }
    for (i, (x, z)) in [
        (-26., -88.),
        (4., -88.),
        (-52., -60.),
        (20., 60.),
        (-20., 90.),
    ]
    .into_iter()
    .enumerate()
    {
        s.tree(Vec2::new(x, z), y - 0.1, 7. - 0.4 * i as f32);
    }
}
