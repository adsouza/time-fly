//! Grass, trees, animals and people: what goes round a place that's mostly outdoors.
use super::*;

pub const THATCH: Colour = [172, 146, 98];

pub const OAK: Colour = [112, 88, 66];

pub const LOW: f32 = 0.64;

pub const LEAF: Colour = [76, 112, 62];

pub const DARK: Colour = [52, 44, 40];

/// From 0 at `a` to 1 at `b`, without a corner at either end.
pub fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Ground as high as `high` says, in an oval, with its edge tucked in under `LOW`. `paint` gets the place, how high it
/// is and how steep.
pub fn ground(
    s: &mut Site,
    half: [f32; 2],
    cells: [usize; 2],
    high: impl Fn(Vec2) -> f32,
    paint: impl Fn(Vec2, f32, f32) -> Colour,
) {
    let v = Vec2::from(half);
    let tucked = |p: Vec2| {
        let k = 1. - ease(0.78, 0.98, (p / v).length());
        LOW * (2. * k - 1.) + k * (high(p) - LOW)
    };
    s.land(v, cells, tucked, |p, steep| {
        ((p / v).length() < 1.).then(|| paint(p, high(p), steep))
    });
    crown(s, v, cells, |p| paint(p, high(p), 0.), tucked);
}

/// The top of the land, put back on by hand: from far off every other corner's skipped, and it might be the
/// one that matters.
pub fn crown(
    s: &mut Site,
    half: Vec2,
    cells: [usize; 2],
    c: impl Fn(Vec2) -> Colour,
    high: impl Fn(Vec2) -> f32,
) {
    if s.full() {
        return;
    }
    let step = 2. * half / Vec2::new(cells[0] as f32, cells[1] as f32);
    let peak = (0..=cells[0])
        .flat_map(|i| (0..=cells[1]).map(move |k| Vec2::new(i as f32, k as f32) * step - half))
        .max_by(|a, b| high(*a).total_cmp(&high(*b)));
    let Some(p) = peak else { return };
    let r = 2. * step.max_element();
    let low = (0..8)
        .map(|i| high(p + r * Vec2::from_angle(i as f32 * PI / 4.)))
        .fold(high(p), f32::min);
    s.post(c(p), p, &[(r, low), (0., high(p))], 8);
}

/// A tent for one, or for two who get on.
pub fn tent(s: &mut Site, c: Colour, p: Vec2, lo: f32) {
    s.ridged(c, [p.x, p.y, 3.4, 2.6], lo - 0.1, 2.);
}

/// A round hut with a thatched hat.
pub fn hut(s: &mut Site, p: Vec2, lo: f32, r: f32) {
    s.post([206, 178, 138], p, &[(r, lo - 0.3), (r, lo + 2.3)], 10);
    s.post(
        THATCH,
        p,
        &[(1.35 * r, lo + 1.9), (0., lo + 2.3 + 1.2 * r)],
        10,
    );
}

/// What an animal is like, once you've stopped minding about the details.
#[derive(Clone, Copy)]
pub struct Beast {
    pub coat: Colour,
    /// How long, how high at the back and how wide.
    pub size: [f32; 3],
    /// How long its horns are, or none.
    pub horns: f32,
}

pub const KOB: Beast = Beast {
    coat: [186, 122, 70],
    size: [1.2, 0.95, 0.42],
    horns: 0.5,
};

/// One of them, standing at `p` and looking along `turn`. From far away it's only a dot.
pub fn beast(s: &mut Site, b: Beast, p: Vec2, turn: f32, lo: f32) {
    if !s.full() {
        return;
    }
    let [l, h, w] = b.size;
    let (c, near) = (b.coat, s.near());
    s.placed(p, turn, |s| {
        let belly = lo + if near { 0.46 * h } else { 0.1 };
        s.block(c, [0., 0., l, w], belly, lo + h);
        if !near {
            return;
        }
        for (x, z) in [(-0.42, -0.3), (0.42, -0.3), (0.42, 0.3), (-0.42, 0.3)] {
            s.block(
                c,
                [x * l, z * w, 0.09 * l, 0.24 * w],
                lo - 0.1,
                lo + 0.5 * h,
            );
        }
        s.block(
            c,
            [0.62 * l, 0., 0.36 * l, 0.5 * w],
            lo + 0.84 * h,
            lo + 1.24 * h,
        );
        if b.horns > 0. {
            for z in [-1., 1.] {
                s.rod(
                    [62, 54, 50],
                    Vec3::new(0.56 * l, lo + 1.2 * h, 0.1 * z),
                    Vec3::new(0.46 * l, lo + 1.2 * h + b.horns, 0.24 * z),
                    0.03,
                );
            }
        }
    });
}

/// A flamingo or a pelican: a body on a stick, or without one.
pub fn bird(s: &mut Site, c: Colour, p: Vec2, turn: f32, lo: f32, legs: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        s.block(c, [0., 0., 0.62, 0.34], lo + legs, lo + legs + 0.34);
        if legs > 0. {
            s.block(
                [206, 122, 122],
                [0., 0., 0.06, 0.06],
                lo - 0.1,
                lo + legs + 0.1,
            );
        }
        s.rod(
            c,
            Vec3::new(0.26, lo + legs + 0.2, 0.),
            Vec3::new(0.42, lo + 1.5 * legs + 0.72, 0.),
            0.05,
        );
        s.block(
            [226, 164, 92],
            [0.6, 0., 0.42, 0.1],
            lo + 1.5 * legs + 0.6,
            lo + 1.5 * legs + 0.74,
        );
    });
}

pub fn tone(c: Colour, by: i32) -> Colour {
    c.map(|v| (v as i32 + by).clamp(0, 255) as u8)
}

/// A number from 0 to 1 that looks picked by nobody.
pub fn odd(i: usize) -> f32 {
    let mut h = (i as u32 + 7).wrapping_mul(0x9E37_79B9);
    for by in [0x85EB_CA6B, 0xC2B2_AE35_u32] {
        h = (h ^ (h >> 15)).wrapping_mul(by);
    }
    ((h ^ (h >> 16)) >> 8) as f32 / (1 << 24) as f32
}

/// A few people in big coats. Only near by, since nobody can see a person from there anyway.
pub fn folk(s: &mut Site, all: &[(f32, f32)], lo: f32) {
    const COATS: [Colour; 5] = [
        [196, 62, 54],
        [226, 164, 62],
        [70, 104, 146],
        [228, 220, 204],
        [104, 128, 88],
    ];
    if s.near() {
        for (i, &(x, z)) in all.iter().enumerate() {
            s.figure(
                COATS[(i + (7.3 * x + 300.) as usize + (3.1 * z + 300.) as usize) % 5],
                Vec2::new(x, z),
                lo,
                1.6 + 0.05 * (i % 3) as f32,
            );
        }
    }
}

/// A round green tree, `h` tall.
pub fn bush(s: &mut Site, p: Vec2, lo: f32, h: f32, i: usize) {
    let c = tone(LEAF, (34. * odd(i + 7)) as i32 - 17);
    s.post(
        [122, 102, 80],
        p,
        &[(0.05 * h, lo - 0.4), (0.035 * h, lo + 0.6 * h)],
        5,
    );
    s.post(
        c,
        p,
        &[
            (0.12 * h, lo + 0.42 * h),
            (0.34 * h, lo + 0.62 * h),
            (0.27 * h, lo + 0.86 * h),
            (0., lo + h),
        ],
        7,
    );
}

/// Trees dotted about over an oval `half` across, but not where `clear` says.
pub fn wood(
    s: &mut Site,
    half: [f32; 2],
    n: usize,
    h: f32,
    high: impl Fn(Vec2) -> f32,
    clear: impl Fn(Vec2) -> bool,
) {
    let tree = |i: usize| {
        let p =
            Vec2::from_angle(TAU * odd(i + 311)) * Vec2::from(half) * (0.86 * odd(i + 711).sqrt());
        (p, h * (0.6 + 0.4 * odd(i + 911)))
    };
    // The one that sticks up most is there from however far away you look.
    let top = |i: &usize| high(tree(*i).0) + tree(*i).1;
    let tallest = (0..n)
        .filter(|&i| !clear(tree(i).0))
        .max_by(|a, b| top(a).total_cmp(&top(b)));
    let few = s.steps(n, n / 2, n / 4);
    for i in (0..few).chain(tallest.filter(|&i| i >= few)) {
        let (p, tall) = tree(i);
        if !clear(p) {
            bush(s, p, high(p), tall, i);
        }
    }
}

/// Somewhere between two colours.
pub fn mix(a: Colour, b: Colour, t: f32) -> Colour {
    let t = t.clamp(0., 1.);
    std::array::from_fn(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t) as u8)
}

/// A slow wobble, one way up and then the other.
pub fn slow(p: Vec2, k: f32) -> f32 {
    (k * p.x + 1.3 * (0.7 * k * p.y).sin()).sin() * (1.1 * k * p.y + 0.6).cos()
}

/// A thorn tree with a flat top, or what's left when an elephant's been.
pub fn thorn(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    s.post(OAK, p, &[(0.05 * h, lo - 0.4), (0.03 * h, lo + 0.8 * h)], 5);
    let c = [122, 136, 78];
    s.post(
        c,
        p,
        &[
            (0.2 * h, lo + 0.74 * h),
            (0.58 * h, lo + 0.82 * h),
            (0.42 * h, lo + 0.9 * h),
            (0., lo + 0.93 * h),
        ],
        8,
    );
}

/// A dug-out canoe, and somebody in it with a pole.
pub fn canoe(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    s.placed(p, turn, |s| {
        let side = [
            (-3.4, 0.),
            (-2.6, 0.5),
            (2.6, 0.5),
            (3.4, 0.),
            (2.6, -0.5),
            (-2.6, -0.5),
        ];
        s.polygon(OAK, &side.map(Vec2::from), lo - 0.1, lo + 0.4);
        s.rod(
            OAK,
            Vec3::new(1.3, lo + 0.2, 0.7),
            Vec3::new(1.8, lo + 3.2, 0.9),
            0.05,
        );
        folk(s, &[(1., 0.), (-1.4, 0.)], lo + 0.3);
    });
}

/// A cow, any colour she likes.
pub fn cow(s: &mut Site, p: Vec2, turn: f32, lo: f32, i: usize) {
    let coat = [
        [232, 226, 212],
        [152, 92, 62],
        [66, 58, 54],
        [206, 172, 126],
    ][i % 4];
    let b = Beast {
        coat,
        size: [2., 1.35, 0.66],
        horns: 0.6,
    };
    beast(s, b, p, turn, lo);
}

/// A camel. It's got one hump and it isn't happy about it.
pub fn camel(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    let b = Beast {
        coat: [196, 156, 106],
        size: [2., 2., 0.6],
        horns: 0.,
    };
    beast(s, b, p, turn, lo);
    s.post(
        [182, 142, 94],
        p,
        &[(0.5, lo + 1.5), (0.34, lo + 2.2), (0., lo + 2.5)],
        7,
    );
}

/// A small boat with one big sail.
pub fn dhow(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    s.placed(p, turn, |s| {
        let side = [(-5., 1.), (3.4, 1.4), (6., 0.), (3.4, -1.4), (-5., -1.)];
        s.polygon(OAK, &side.map(Vec2::from), lo - 0.6, lo + 1.1);
        let top = Vec3::new(0.6, lo + 8.6, 0.);
        s.rod(OAK, Vec3::new(0.6, lo, 0.), top, 0.12);
        for i in 0..5 {
            let t = i as f32;
            s.block(
                [236, 226, 202],
                [-1.6 + 0.36 * t, 0., 5. - 0.9 * t, 0.1],
                lo + 2. + 1.25 * t,
                lo + 3.25 + 1.25 * t,
            );
        }
        folk(s, &[(-3.6, 0.), (3., 0.)], lo + 1.1);
    });
}

/// A dark opening `w` wide and `h` tall on a wall that faces `+z` at `z`.
pub fn door(s: &mut Site, [x, z]: [f32; 2], lo: f32, [w, h]: [f32; 2]) {
    let u = [-0.5 * w, 0.5 * w];
    s.patch(DARK, Vec3::new(x, lo, z + 0.03), Vec2::Y, u, [0., h]);
}

/// A flat-topped house over [x, z, l, w], with its feet `deep` in the ground.
pub fn house(s: &mut Site, c: Colour, at: [f32; 4], lo: f32, [deep, h]: [f32; 2]) {
    let [x, z, l, w] = at;
    s.block(c, at, lo - deep, lo + h);
    if s.near() {
        let edge = tone(c, 10);
        for d in [-0.5, 0.5] {
            s.block(
                edge,
                [x + d * (l - 0.4), z, 0.4, w],
                lo + h - 0.1,
                lo + h + 0.5,
            );
            s.block(
                edge,
                [x, z + d * (w - 0.4), l - 0.8, 0.4],
                lo + h - 0.1,
                lo + h + 0.5,
            );
        }
        door(s, [x - 0.2 * l, z + 0.5 * w], lo, [1., 2.]);
        door(s, [x + 0.2 * l, z + 0.5 * w], lo + 0.55 * h, [0.6, 0.7]);
    }
}

/// A date palm.
pub fn palm(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    s.post([142, 116, 86], p, &[(0.34, lo - 0.4), (0.24, lo + h)], 6);
    let n = s.steps(9, 7, 5);
    let top = Vec3::new(p.x, lo + h, p.y);
    for i in 0..n {
        let a = Vec2::from_angle(TAU * i as f32 / n as f32 + 0.3);
        let mid = top + Vec3::new(1.4 * a.x, 0.7, 1.4 * a.y);
        let end = top + Vec3::new(2.9 * a.x, -0.6, 2.9 * a.y);
        s.beam([96, 132, 72], top, mid, 0.34);
        s.beam([86, 122, 66], mid, end, 0.26);
    }
    if s.near() {
        s.boulder([176, 106, 52], p, lo + h - 0.7, 0.5);
    }
}

/// Up to `n` palms over `w` by `d`, where `no` doesn't say no.
pub fn palms(
    s: &mut Site,
    [w, d]: [f32; 2],
    n: usize,
    high: impl Fn(Vec2) -> f32,
    no: impl Fn(Vec2) -> bool,
) {
    for i in 0..s.steps(n, n * 2 / 3, n / 4) {
        let p = Vec2::new((odd(i) - 0.5) * 2. * w, (odd(i + 211) - 0.5) * 2. * d);
        if !no(p) {
            palm(s, p, high(p), 6.5 + 3.5 * odd(i + 77));
        }
    }
}

/// A house made of mud with a flat top and a bit of a wall round it. The door's at `+z`.
pub fn mudhouse(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, h: f32) {
    s.taper(c, [x, z, l, w], lo - 0.8, lo + h, [0.97 * l, 0.97 * w]);
    s.block(
        tone(c, -16),
        [x, z, 0.9 * l, 0.88 * w],
        lo + h - 0.1,
        lo + h + 0.06,
    );
    for d in [-1., 1.] {
        s.block(
            c,
            [x, z + 0.465 * w * d, 0.97 * l, 0.3],
            lo + h - 0.1,
            lo + h + 0.5,
        );
        s.block(
            c,
            [x + 0.47 * l * d, z, 0.3, 0.93 * w],
            lo + h - 0.1,
            lo + h + 0.5,
        );
    }
    if s.near() {
        let z = z + 0.5 * w + 0.04;
        s.patch(
            DARK,
            Vec3::new(x + 0.14 * l, lo, z),
            Vec2::Y,
            [-0.45, 0.45],
            [0., 1.9_f32.min(h - 0.5)],
        );
        for k in 0..(l / 2.2) as usize {
            let u = x - 0.42 * l + 2.2 * k as f32;
            s.rod(
                OAK,
                Vec3::new(u, lo + h - 0.3, z - 0.3),
                Vec3::new(u, lo + h - 0.3, z + 0.4),
                0.06,
            );
        }
    }
}

/// Is `p` well inside the oval of land, where things can stand?
pub fn on(p: Vec2, half: [f32; 2]) -> bool {
    (p / Vec2::from(half)).length() < 0.79
}

/// Land that's flat, `y` up, with sides you can walk down.
pub fn flat(s: &mut Site, half: [f32; 2], y: f32, tint: impl Fn(Vec2) -> Colour) {
    let [a, b] = half;
    let high = move |p: Vec2| {
        LOW + y * ease(a - 4., a - 32., p.x.abs()) * ease(b - 4., b - 30., p.y.abs())
    };
    ground(s, half, [64, 56], high, |p, _, _| tint(p));
}

/// `n` people standing about over [x, z, l, w].
pub fn crowd(s: &mut Site, n: usize, [x, z, l, w]: [f32; 4], y: f32) {
    let all: Vec<_> = (0..n)
        .map(|i| (x + l * (odd(i + 7) - 0.5), z + w * (odd(i + 57) - 0.5)))
        .collect();
    folk(s, &all, y);
}

/// What's left of four walls round [x, z, l, w].
pub fn rooms(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, mean: f32) {
    let t = 1.1;
    for k in [-0.5, 0.5] {
        s.broken(c, [x, z + k * (w - t), l, t], lo, mean);
        s.broken(c, [x + k * (l - t), z, t, w - 2. * t], lo, mean);
    }
}

/// `n` arches in a row, painted on a wall from `a` to `b` that looks along `out`.
pub fn arches(
    s: &mut Site,
    c: Colour,
    [a, b]: [Vec2; 2],
    out: Vec2,
    n: usize,
    y: f32,
    size: [f32; 2],
) {
    for i in 0..if s.near() { n } else { 0 } {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32) + 0.06 * out;
        s.panel(c, p, out, size, y);
    }
}

/// The same with flat tops.
pub fn panes(
    s: &mut Site,
    c: Colour,
    [a, b]: [Vec2; 2],
    out: Vec2,
    n: usize,
    y: f32,
    [w, h]: [f32; 2],
) {
    for i in 0..if s.near() { n } else { 0 } {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32) + 0.06 * out;
        s.patch(c, Vec3::new(p.x, y, p.y), out, [-0.5 * w, 0.5 * w], [0., h]);
    }
}

/// Which way `i` of `n` is, going round.
pub fn round(i: usize, n: usize) -> Vec2 {
    Vec2::from_angle(TAU * i as f32 / n as f32)
}

/// How much of a hill is left near the edge of the oval, `inset` metres in.
pub fn rim(p: Vec2, half: [f32; 2], inset: f32) -> f32 {
    let r = (p / Vec2::from(half)).length();
    ease(0.98, 0.98 - inset / half[0].min(half[1]), r)
}

/// A lump of something: how wide it is at the bottom, how high, and what its shape is on the way up.
pub struct Lump<'a> {
    pub at: Vec2,
    pub half: [f32; 2],
    pub lo: f32,
    pub h: f32,
    pub shape: &'a [(f32, f32)],
    pub seed: usize,
}

/// A lump of rock. It's all corners. Each of its bands has a colour of its own, and none of them's quite on top of the one below.
pub fn lump(s: &mut Site, skin: &[Colour], l: &Lump) {
    let n = s.steps(17, 13, 9);
    let half = Vec2::from(l.half);
    let out = |i: usize, way: Vec2| {
        let a = way.to_angle() + l.seed as f32;
        let wander = (2. * a).sin() + 0.8 * (3. * a + 1.).sin() + 0.7 * (5. * a + 2.).sin();
        let own = (4. * a + 2.3 * i as f32).sin();
        (l.shape[i].0 * (0.94 + 0.075 * wander + 0.05 * own)).max(0.05)
    };
    let up = |i: usize| l.lo + l.shape[i].1 * l.h;
    let last = l.shape.len() - 1;
    let way = |j: usize| round(j % n, n);
    s.placed(l.at, 0., |s| {
        let at = |i: usize, j: usize| point(way(j) * out(i, way(j)) * half, up(i));
        for i in 0..last {
            let c = skin[i % skin.len()];
            for j in 0..n {
                let c = tone(c, 4 * ((j * 5 + i + l.seed) % 4) as i32 - 6);
                let [a, b, d, e] = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
                let away = point(way(j), 0.1);
                face(s.m.part(c), &[a, b, d], away);
                face(s.m.part(c), &[a, d, e], away);
            }
        }
        for j in 0..n {
            let top = Vec3::Y * up(last);
            face(
                s.m.part(skin[last % skin.len()]),
                &[top, at(last, j), at(last, j + 1)],
                Vec3::Y,
            );
        }
        let wide = half * l.shape[0].0 * 1.15;
        s.heap(wide, (0.3 * wide.max_element()).max(1.5), |p| {
            let q = p / half;
            let d = q.normalize_or(Vec2::X);
            let line: Vec<_> = (0..=last).map(|i| (out(i, d), up(i))).collect();
            if q.length() <= line[last].0 {
                return up(last);
            }
            anatolia::on(&line, q.length())
        });
    });
}

/// People who've come to have a look. Nobody's wearing the same hat.
pub fn trippers(s: &mut Site, n: usize, [x, z, l, w]: [f32; 4], high: impl Fn(Vec2) -> f32) {
    for i in 0..n {
        let p = Vec2::new(x + l * (odd(i + 3) - 0.5), z + w * (odd(i + 41) - 0.5));
        let c = [
            [226, 72, 56],
            [72, 132, 182],
            [242, 202, 72],
            [236, 232, 222],
        ][i % 4];
        s.figure(c, p, high(p), 1.6);
    }
}
