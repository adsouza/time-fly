//! Three wild places: the heronry of Keoladeo at Bharatpur, the grassland of Kaziranga with its
//! hills made for floods, and the forest house at Mathanguri in Manas.
use super::*;

const TRUNK: Colour = [104, 82, 62];
const ACACIA: Colour = [112, 130, 80];
const REEDS: Colour = [150, 156, 84];
const CONCRETE: Colour = [184, 178, 166];
const TIN: Colour = [168, 66, 54];
const STORK: Colour = [240, 236, 230];
const WING: Colour = [44, 46, 52];

const MARSH: Plan = Plan {
    mid: Vec2::new(400., 150.),
    yaw: 90.,
};
/// The dyke along the road and the path that leaves it, on the survey.
const DYKES: [&[[f32; 2]]; 2] = [
    &[
        [325., 252.],
        [339., 222.],
        [377., 142.],
        [385., 125.],
        [401., 116.],
        [440., 108.],
        [505., 112.],
    ],
    &[
        [377., 142.],
        [390., 146.],
        [412., 155.],
        [439., 168.],
        [505., 196.],
    ],
];
/// The shallow lagoons between them.
const LAGOONS: [&[[f32; 2]]; 4] = [
    &[
        [296., 246.],
        [294., 140.],
        [320., 126.],
        [368., 130.],
        [330., 212.],
        [314., 246.],
    ],
    &[
        [296., 118.],
        [296., 48.],
        [367., 59.],
        [446., 72.],
        [505., 84.],
        [505., 102.],
        [440., 98.],
        [396., 106.],
        [374., 118.],
        [320., 114.],
    ],
    &[
        [400., 122.],
        [440., 118.],
        [505., 122.],
        [505., 184.],
        [442., 158.],
        [414., 145.],
        [396., 136.],
    ],
    &[
        [350., 218.],
        [384., 154.],
        [410., 165.],
        [436., 178.],
        [505., 208.],
        [505., 250.],
        [338., 250.],
    ],
];
/// The islets with nesting trees on them.
const ISLETS: [[f32; 2]; 12] = [
    [306., 226.],
    [316., 186.],
    [310., 156.],
    [340., 152.],
    [330., 82.],
    [384., 80.],
    [436., 86.],
    [470., 142.],
    [434., 138.],
    [392., 184.],
    [440., 206.],
    [474., 230.],
];

pub(super) fn keoladeo(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let p = MARSH;
    for pool in LAGOONS {
        let line: Vec<_> = pool.iter().map(|q| p.at(q[0], q[1])).collect();
        s.polygon(POOL, &line, 0., 0.64);
    }
    for dyke in DYKES {
        for w in dyke.windows(2) {
            let ends = [p.at(w[0][0], w[0][1]), p.at(w[1][0], w[1][1])];
            s.strip(EARTH, ends, [0., 1.7], 7.);
            s.strip(LAWN, ends, [0., 1.2], 11.);
            for (c, r, y) in [(EARTH, 3.5, 1.7), (LAWN, 5.5, 1.2)] {
                s.post(c, ends[0], &[(r, 0.), (r, y)], 12);
            }
        }
    }
    for (i, q) in ISLETS.iter().enumerate() {
        let q = p.at(q[0], q[1]);
        s.taper(LAWN, [q.x, q.y, 10., 9.], 0., 1.3, [5., 4.4]);
        let h = if i == 0 { 8. } else { 5.6 + 2. * spread(i) };
        thorn(s, q, 1.2, h);
        if phase != "shoot" {
            nests(s, q, 1.2 + h, i);
        }
    }
    shrine(s, p.at(350., 134.));
    if phase == "shoot" {
        // Shooting butts: low screens of brushwood out in the water.
        for (e, n) in [
            (318., 100.),
            (356., 92.),
            (410., 92.),
            (300., 200.),
            (462., 170.),
        ] {
            let q = p.at(e, n);
            s.round_wall(TRUNK, q, [1.6, 0.3], [0.5, 2.2], 0.5 * PI, 0.9);
        }
        return;
    }
    // The slab that lists each year's shoot, kept as a warning.
    let slab = p.at(357., 144.);
    s.block(SANDSTONE, [slab.x, slab.y, 5.2, 0.5], 0., 2.6);
    s.block(BUFF, [slab.x, slab.y + 0.27, 4.4, 0.06], 0.5, 2.3);
    if phase == "storks" {
        for i in 0..7 {
            // Siberian cranes, who flew here over the Himalaya each winter.
            let q = p.at(330. + 5.4 * i as f32, 74. + 8. * spread(i));
            wader(s, q, 0.6, 1.4, [246, 244, 240]);
        }
    }
    if phase == "now" {
        tower(s, p.at(403., 114.), 1.6);
    }
}

/// A flat-topped thorn tree, `h` high.
fn thorn(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let k = s.steps(3, 2, 1);
    for i in 0..k {
        let q = p + radial(i, k) * 0.24 * h;
        s.beam(TRUNK, point(p, lo - 0.3), point(q, lo + 0.62 * h), 0.12);
    }
    let r = 0.52 * h;
    let line = [
        (0.5 * r, lo + 0.56 * h),
        (r, lo + 0.72 * h),
        (0.86 * r, lo + 0.9 * h),
        (0., lo + h),
    ];
    s.post(ACACIA, p, &line, s.steps(11, 7, 5));
}

/// Painted storks on their nests, crowded over the top of a tree.
fn nests(s: &mut Site, p: Vec2, top: f32, seed: usize) {
    let n = s.steps(8, 5, 0);
    for i in 0..n {
        let r = 2.4 * (0.35 + 0.65 * spread(i * 7 + seed));
        let q = p + Vec2::from_angle(2.4 * i as f32 + seed as f32) * r;
        let y = top - 0.36 - 0.1 * r;
        s.post(TRUNK, q, &[(0.3, y - 0.3), (0.5, y)], 6);
        if spread(i * 3 + seed) > 0.3 {
            wader(s, q, y, 0.9, STORK);
        }
    }
}

/// A long-legged white bird with dark wing tips, `h` high.
fn wader(s: &mut Site, p: Vec2, lo: f32, h: f32, c: Colour) {
    let at = |x: f32, y: f32| Vec3::new(p.x + x * h, lo + y * h, p.y);
    s.rod(TIN, at(0., 0.), at(0., 0.45), 0.02 * h);
    s.taper(
        c,
        [p.x, p.y, 0.44 * h, 0.2 * h],
        lo + 0.42 * h,
        lo + 0.68 * h,
        [0.3 * h, 0.12 * h],
    );
    s.block(
        WING,
        [p.x - 0.24 * h, p.y, 0.16 * h, 0.12 * h],
        lo + 0.46 * h,
        lo + 0.58 * h,
    );
    s.rod(c, at(0.16, 0.6), at(0.24, 0.95), 0.045 * h);
    s.rod(TIN, at(0.22, 0.95), at(0.46, 0.88), 0.028 * h);
}

/// The little temple of Shiva that the park is named after.
fn shrine(s: &mut Site, q: Vec2) {
    let white = [238, 230, 214];
    s.block(SANDSTONE, [q.x, q.y, 9., 9.], 0., 1.);
    s.room(
        white,
        [q.x, q.y, 5., 5.],
        0.6,
        [1., 4.4],
        [[0., 0.], [1.4, 2.4], [0., 0.], [0., 0.]],
    );
    let y = 4.4;
    let spire = [
        (2.5, y),
        (2.4, y + 1.4),
        (1.8, y + 3.2),
        (0.8, y + 4.8),
        (0., y + 5.6),
    ];
    s.post(white, q, &spire, s.steps(12, 8, 6));
    s.post(TRUNK, q, &[(0.4, 1.), (0.36, 1.7), (0., 1.9)], 8);
    thorn(s, Vec2::new(q.x - 7., q.y + 7.), 0., 7.);
}

/// A lookout on legs, with stairs that turn back on themselves.
fn tower(s: &mut Site, q: Vec2, lo: f32) {
    let c = CONCRETE;
    let top = lo + 7.;
    for (x, z) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
        s.block(c, [q.x + 1.9 * x, q.y + 1.9 * z, 0.36, 0.36], 0., top + 2.8);
    }
    let mid = 0.5 * (lo + top);
    for (y, wide) in [(mid, 1.2), (top, 5.)] {
        let off = if y == top { 0. } else { -1.9 };
        s.block(c, [q.x + off, q.y, wide, 5.], y - 0.22, y);
    }
    let foot = Vec3::new(q.x - 3.2, lo - 0.6, q.y + 2.);
    s.climb(c, foot, Vec3::new(q.x - 3.2, mid, q.y - 2.4), 1.1, 0.);
    if s.near() {
        let [a, b] = [
            Vec3::new(q.x - 1.9, mid, q.y - 2.),
            Vec3::new(q.x - 1.9, top, q.y + 2.2),
        ];
        s.beam(c, a, b, 0.18);
        for side in [-1., 1.] {
            for y in [top + 0.5, top + 1.] {
                let z = q.y + 2.4 * side;
                s.rod(
                    IRON,
                    Vec3::new(q.x - 2.4, y, z),
                    Vec3::new(q.x + 2.4, y, z),
                    0.04,
                );
                let x = q.x + 2.4 * side;
                s.rod(
                    IRON,
                    Vec3::new(x, y, q.y - 2.4),
                    Vec3::new(x, y, q.y + 2.4),
                    0.04,
                );
            }
        }
    }
    s.taper(TIN, [q.x, q.y, 6.6, 6.6], top + 2.8, top + 4.4, [0.3, 0.3]);
}

pub(super) fn kaziranga(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = Vec2::new(44., 26.);
    let hump = |p: Vec2, mid: Vec2, half: Vec2, h: f32| {
        let q = ((p - mid) / half).abs();
        let r = (q.x.powi(4) + q.y.powi(4)).powf(0.25);
        h * ((1. - r) / 0.22).clamp(0., 1.)
    };
    if now {
        for (mid, half, h) in HIGH {
            mound_of_earth(s, mid.into(), half.into(), h);
        }
    }
    let ground = |p: Vec2| {
        HIGH.iter()
            .map(|(m, w, h)| hump(p, Vec2::from(*m), Vec2::from(*w), *h))
            .fold(0., f32::max)
    };
    let lie = |p: Vec2| if now { ground(p) } else { 0. };
    // The grass stands taller than an elephant.
    let n = s.steps(1100, 520, 170);
    for i in 0..n {
        let p = Vec2::new(
            150. * (spread(i * 13 + 1) - 0.5),
            150. * (spread(i * 29 + 4) - 0.5),
        );
        let water = (p.x + 46.).abs() < 19. && (p.y - 46.).abs() < 13.;
        let stand = p.distance(Vec2::new(46., -42.)) < 14.;
        // On the high ground the animals keep it short.
        if !(water || stand || now && (p / half).length() < 0.86) {
            tall_grass(s, p, lie(p), 2.4 + 2. * spread(i * 7), i);
        }
    }
    let pond = [-46., 46., 34., 22.];
    s.block(POOL, pond, 0., 0.64);
    for (i, p) in [
        [-20., -58.],
        [18., -62.],
        [-62., -30.],
        [64., 30.],
        [36., 62.],
    ]
    .into_iter()
    .enumerate()
    {
        s.tree(
            p.into(),
            lie(p.into()),
            if i == 0 { 14. } else { 9. + 3. * spread(i) },
        );
    }
    let q = Vec2::new(52., -44.);
    if now {
        tower(s, q, 0.6);
    } else {
        lookout(s, q);
        // The stand that visitors climb to get up on an elephant.
        s.block(TIMBER, [q.x - 12., q.y + 4., 2.4, 5.], 2.3, 2.5);
        for z in [-2., 2.] {
            s.block(TIMBER, [q.x - 12., q.y + 4. + z, 0.24, 0.24], 0., 3.4);
        }
        let head = Vec3::new(q.x - 12., 2.5, q.y + 6.5);
        s.climb(TIMBER, head.with_y(0.) + Vec3::Z * 4., head, 1.4, 0.);
    }
}

/// A clump of blades, `h` high, too soft to bump into.
fn tall_grass(s: &mut Site, p: Vec2, lo: f32, h: f32, seed: usize) {
    let n = s.steps(5, 3, 3);
    let stout = if s.near() { 0.22 } else { 0.5 };
    for i in 0..n {
        let way = radial(i, n).rotate(Vec2::from_angle(seed as f32));
        let side = way.perp() * stout;
        let [a, b] = [-1., 1.].map(|k| point(p + way * 0.3 + side * k, lo));
        let tip = point(p + way * 0.34 * h, lo + h * (0.8 + 0.2 * spread(seed + i)));
        for up in [Vec3::Y, Vec3::NEG_Y] {
            face(s.m.part(REEDS), &[a, b, tip], up);
        }
    }
}

/// The hills made for the animals: the middle of each, half its length and breadth, its height.
const HIGH: [([f32; 2], [f32; 2], f32); 2] =
    [([0., 0.], [44., 26.], 5.), ([-30., -52.], [24., 15.], 4.)];

/// A long flat-topped bank of earth that stays dry when the river comes over the plain.
fn mound_of_earth(s: &mut Site, mid: Vec2, half: Vec2, h: f32) {
    let n = s.steps(40, 24, 12);
    let line = |k: f32| -> Vec<Vec2> {
        (0..n)
            .map(|i| {
                let way = radial(i, n);
                // A square with well rounded corners.
                let r = (way.x.powi(4) + way.y.powi(4)).powf(-0.25);
                mid + way * r * half * k
            })
            .collect()
    };
    let (foot, rim) = (line(1.), line(0.78));
    for i in 0..n {
        let j = (i + 1) % n;
        let quad = [
            point(foot[i], 0.),
            point(foot[j], 0.),
            point(rim[j], h),
            point(rim[i], h),
        ];
        face(s.m.part(LAWN), &quad, point(foot[i] - mid, 20.));
        let cap = [point(mid, h), point(rim[i], h), point(rim[j], h)];
        face(s.m.part(LAWN), &cap, Vec3::Y);
    }
    for (k, lo, hi) in [(0.95, 0., 0.25), (0.88, 0.25, 0.55), (0.8, 0.55, 1.)] {
        let size = half * 1.7 * k;
        let y = 0.5 * (lo + hi) * h;
        s.m.collide(point(mid, y), Vec3::new(size.x, (hi - lo) * h, size.y));
    }
}

/// The first kind of watchtower, a hut of bamboo and thatch on tall timber legs.
fn lookout(s: &mut Site, q: Vec2) {
    let top = 6.;
    for (x, z) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
        let foot = Vec3::new(q.x + 2.2 * x, 0., q.y + 2.2 * z);
        s.beam(
            TIMBER,
            foot,
            Vec3::new(q.x + 1.7 * x, top + 2.4, q.y + 1.7 * z),
            0.16,
        );
    }
    s.block(TIMBER, [q.x, q.y, 4.4, 4.4], top - 0.2, top);
    s.room(
        REEDS,
        [q.x, q.y, 4., 4.],
        0.12,
        [top, top + 1.1],
        [[0., 0.], [1., 1.], [0., 0.], [0., 0.]],
    );
    s.taper(
        [172, 144, 94],
        [q.x, q.y, 6.2, 6.2],
        top + 2.2,
        top + 4.8,
        [0.4, 0.4],
    );
    for side in [-0.4, 0.4] {
        s.rod(
            TIMBER,
            Vec3::new(q.x + 4.4, 0., q.y + side),
            Vec3::new(q.x + 2.2, top, q.y + side),
            0.07,
        );
    }
    for i in 0..s.steps(12, 6, 0) {
        let t = (i as f32 + 0.5) / s.steps(12, 6, 1) as f32;
        let p = Vec3::new(q.x + 4.4 - 2.2 * t, top * t, q.y);
        s.rod(TIMBER, p - Vec3::Z * 0.4, p + Vec3::Z * 0.4, 0.05);
    }
}

pub(super) fn manas(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let hurt = phase == "hurt";
    s.block(LAWN, [0., 0., 62., 58.], 0., 0.66);
    // The house stands slantwise, with its long veranda to the river.
    s.placed(Vec2::new(0., 2.), -0.72, |s| lodge(s, hurt));
    let lower = Vec2::new(-20., 21.);
    s.placed(lower, 0.6, |s| {
        s.block(CONCRETE, [0., 0., 17., 6.4], 0.66, 1.2);
        s.block([222, 210, 182], [0., 0., 16., 5.4], 1.2, 4.2);
        if !hurt {
            s.taper(TIN, [0., 0., 17.6, 7.2], 4., 6., [14., 0.2]);
        }
        for i in 0..4 {
            let at = Vec3::new(4. * (i as f32 - 1.5), 1.4, 2.72);
            s.niche(SHADE, at, Vec2::Y, [1.2, 2.]);
        }
    });
    if phase == "now" {
        tower(s, Vec2::new(21., -19.), 0.66);
    }
    let q = Vec2::new(10., 19.);
    s.post(CONCRETE, q, &[(3.4, 0.66), (3.4, 1.1)], s.steps(14, 10, 6));
    // The forest comes close on every side.
    let n = s.steps(46, 26, 14);
    for i in 0..n {
        let way = radial(i, n);
        let r = 25. + 3.6 * spread(i * 11);
        let p = way * r * (1. / way.x.abs().max(way.y.abs())).min(1.16);
        let clear = p.distance(lower) < 11. || p.distance(Vec2::new(21., -19.)) < 6.;
        // The view to the river, in the west, is kept open.
        if clear || (way.x < -0.75) {
            continue;
        }
        s.tree(p, 0.6, if i == 0 { 17. } else { 9. + 7. * spread(i * 5) });
    }
}

/// The upper lodge: rooms on two floors behind verandas, under a wide tin roof.
fn lodge(s: &mut Site, hurt: bool) {
    let cream = [226, 214, 186];
    let [l, w] = [21., 11.];
    s.block(CONCRETE, [0., 0., l, w], 0.66, 1.2);
    for (lo, hi) in [(1.2, 4.4), (4.4, 7.6)] {
        s.block(
            if hurt { SMOKED } else { cream },
            [0., -1., l - 2., 6.8],
            lo,
            hi,
        );
        s.block(CONCRETE, [0., 0., l, w - 0.4], hi - 0.22, hi);
        let n = s.steps(7, 7, 4);
        for i in 0..n {
            let x = (l - 1.) * (i as f32 / (n - 1) as f32 - 0.5);
            s.block(cream, [x, 0.5 * w - 0.6, 0.34, 0.34], lo, hi);
            if i + 1 < n && s.near() {
                let mid = x + 0.5 * (l - 1.) / (n - 1) as f32;
                s.niche(SHADE, Vec3::new(mid, lo + 0.05, 2.42), Vec2::Y, [1.4, 2.3]);
                if lo > 2. {
                    let rail = 0.5 * w - 0.6;
                    let gap = (l - 1.) / (n - 1) as f32;
                    s.block(TIMBER, [mid, rail, gap, 0.1], lo + 0.8, lo + 0.95);
                }
            }
        }
    }
    if hurt {
        // Only some of the rafters are left.
        for i in 0..5 {
            let x = 4.4 * (i as f32 - 2.);
            for side in [-1., 1.] {
                let foot = Vec3::new(x, 7.6, side * 5.2);
                s.beam(TIMBER, foot, Vec3::new(x, 10., 0.), 0.12);
            }
        }
        return;
    }
    s.taper(TIN, [0., 0., l + 2., w + 2.], 7.5, 10.6, [l - 7., 0.3]);
    let head = Vec3::new(0.5 * l + 0.8, 4.4, 2.);
    s.climb(CONCRETE, head.with_y(0.66) - Vec3::Z * 6.4, head, 1.4, 0.66);
}

const SMOKED: Colour = [120, 108, 94];
