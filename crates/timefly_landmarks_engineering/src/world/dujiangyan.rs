//! The Fish Mouth at Dujiangyan: a bank of stones that has split a river in two since about 256
//! BCE, half of it for the fields. `+x` runs downstream, and `+z` toward the outer river.
use super::*;

const GREY_TILE: Colour = [96, 98, 96];

const COBBLE: Colour = [168, 164, 152];
const WET: Colour = [128, 128, 118];
const CONCRETE: Colour = [186, 182, 170];
const BAMBOO: Colour = [184, 164, 104];
const RIVER: Colour = [86, 134, 132];
const FOAM: Colour = [214, 226, 224];
const BANK: Colour = [104, 126, 76];
const IRON: Colour = [74, 70, 68];
const HALF: Vec2 = Vec2::new(92., 150.);
/// The top of the water.
const LEVEL: f32 = 1.;
/// Where the bridge crosses.
const CROSSING: f32 = 46.;
/// The bank's crown over the water, and where it begins.
const NOSE: f32 = -62.;

/// The dividing bank's half width at `x`: a fish's snout, then its body.
fn wide(x: f32) -> f32 {
    let t = ((x - NOSE) / 60.).clamp(0., 1.);
    21. * t.powf(0.62) + 0.07 * (x - NOSE - 60.).max(0.)
}

/// The middle of the bank, which bends a little toward the inner river.
fn middle(x: f32) -> f32 {
    2. * (0.02 * (x - NOSE)).sin()
}

/// The near bank of each river, `side` -1 for the inner one.
fn shore(x: f32, side: f32) -> f32 {
    let wave = 5. * (0.031 * x + side).sin() + 2.4 * (0.083 * x).sin();
    if side < 0. {
        -84. + wave - 0.1 * x
    } else {
        116. + wave
    }
}

pub(super) fn fish_mouth(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(RIVER, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LEVEL);
    banks(s);
    let stone = matches!(phase, "iron" | "now");
    divide(s, stone, phase);
    ripples(s);
    match phase {
        "baskets" | "again" => tripods(s),
        "iron" => turtle(s),
        _ => (),
    }
    if matches!(phase, "bridge" | "now") {
        rope_bridge(s, phase == "now");
    }
}

/// The far banks: shingle by the water, and trees behind.
fn banks(s: &mut Site) {
    let n = s.steps(24, 14, 8);
    for side in [-1., 1.] {
        for (c, from, y) in [(COBBLE, 0., LEVEL + 0.35), (BANK, 7., LEVEL + 1.6)] {
            let mut line: Vec<Vec2> = (0..=n)
                .map(|i| {
                    let x = HALF.x * (2. * i as f32 / n as f32 - 1.);
                    Vec2::new(x, shore(x, side) + side * from)
                })
                .collect();
            line.push(Vec2::new(HALF.x, side * HALF.y));
            line.push(Vec2::new(-HALF.x, side * HALF.y));
            s.polygon(c, &line, 0., y);
        }
        for i in 0..s.steps(64, 40, 22) {
            let x = 178. * (spread(i * 7 + 2) - 0.5);
            let room = HALF.y - shore(x, side).abs() - 14.;
            let z = shore(x, side) + side * (10. + room.max(0.) * spread(i * 3 + 1));
            if (x - CROSSING).abs() > 6. {
                s.tree(Vec2::new(x, z), LEVEL + 1.4, 7. + 6. * spread(i));
            }
        }
    }
}

/// The bank that divides the river.
fn divide(s: &mut Site, stone: bool, phase: &str) {
    let n = s.steps(30, 16, 9);
    let ring = |inset: f32, from: f32| -> Vec<Vec2> {
        let xs = (0..=n).map(|i| {
            let t = i as f32 / n as f32;
            from + (HALF.x - from) * t * t.sqrt()
        });
        let mut left: Vec<Vec2> = xs
            .map(|x| Vec2::new(x, middle(x) - (wide(x) - inset).max(0.4)))
            .collect();
        let right: Vec<Vec2> = left
            .iter()
            .rev()
            .map(|p| Vec2::new(p.x, 2. * middle(p.x) - p.y))
            .collect();
        left.extend(right);
        left
    };
    let (skirt, crown) = if phase == "now" {
        (CONCRETE, CONCRETE)
    } else {
        (WET, COBBLE)
    };
    s.polygon(skirt, &ring(0., NOSE), 0., LEVEL + 1.);
    s.polygon(crown, &ring(2.2, NOSE + 5.), 0., LEVEL + 2.6);
    if stone {
        s.polygon(PALE, &ring(3.4, NOSE + 8.), 0., LEVEL + 4.);
    }
    s.polygon(
        BANK,
        &ring(5.6, NOSE + 40.),
        0.,
        LEVEL + if stone { 4.3 } else { 3.2 },
    );
    if !stone {
        // Long baskets of split bamboo, full of stones, laid nose to the stream.
        for i in 0..s.steps(46, 26, 12) {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let x = NOSE + 3.4 * (i / 2) as f32 * s.steps(1, 2, 4) as f32 + 3.;
            let z = |x: f32| middle(x) + side * (wide(x) - 0.6);
            let (a, b) = (x.min(86.), (x + 7.).min(90.));
            let y = LEVEL + 0.9;
            s.beam(
                BAMBOO,
                Vec3::new(a, y, z(a)),
                Vec3::new(b, y + 0.2, z(b)),
                0.62,
            );
        }
    }
    for i in 0..s.steps(16, 12, 6) {
        let x = -14. + 6.4 * i as f32;
        let z = middle(x) + (wide(x) - 9.) * (2. * spread(i * 5) - 1.);
        if (x - CROSSING).abs() > 7. {
            s.tree(Vec2::new(x, z), LEVEL + 3., 6. + 4. * spread(i));
        }
    }
}

/// White water off the snout and down both sides.
fn ripples(s: &mut Site) {
    for i in 0..s.steps(60, 30, 10) {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let x = NOSE - 5. + 2.4 * i as f32 * if s.full() { 1. } else { 2. };
        if x > 86. {
            continue;
        }
        let z = middle(x) + side * (wide(x.max(NOSE)) + 1.2 + 5. * spread(i * 3));
        let l = 2.4 + 3.4 * spread(i * 7);
        let at = Vec3::new(x, LEVEL + 0.03, z);
        let quad =
            [(-l, -0.24), (l, -0.12), (l, 0.12), (-l, 0.24)].map(|(a, b)| at + Vec3::new(a, 0., b));
        face(s.m.part(FOAM), &quad, Vec3::Y);
    }
}

/// Tripods of logs weighted with stones: a dam that comes out in spring with an axe and a rope.
fn tripods(s: &mut Site) {
    for i in 0..s.steps(12, 12, 6) {
        let step = if s.near() { 6.2 } else { 12.4 };
        let z = -26. - step * i as f32 * 0.72;
        let x = NOSE + 18. - 2.2 * (z + 26.) / 6.;
        let top = Vec3::new(x, LEVEL + 4.6, z);
        for k in 0..3 {
            let way = radial(k, 3) * 2.6;
            let foot = Vec3::new(x + way.x, 0.4, z + way.y);
            s.rod(TIMBER, foot, top + (top - foot) * 0.12, 0.17);
        }
        s.m.collide(top - Vec3::Y * 2., Vec3::new(2.6, 4., 2.6));
        s.block(BAMBOO, [x, z, 3., 4.6], LEVEL - 0.2, LEVEL + 1.1);
    }
}

/// The iron turtle of 1335, eight tonnes of it, there to hold the stones down.
fn turtle(s: &mut Site) {
    let (x, y) = (NOSE + 15., LEVEL + 4.);
    let p = Vec2::new(x, middle(x));
    s.block(PALE, [p.x, p.y, 5.6, 4.4], 0., y + 0.3);
    let shell = [
        (1.3, y + 0.5),
        (1.5, y + 0.8),
        (1.1, y + 1.4),
        (0., y + 1.8),
    ];
    s.post(IRON, p, &shell, s.steps(12, 8, 6));
    s.rod(
        IRON,
        Vec3::new(x - 1.2, y + 0.8, p.y),
        Vec3::new(x - 2.4, y + 1.3, p.y),
        0.32,
    );
    for (a, b) in [(-1., -1.2), (-1., 1.2), (1., -1.2), (1., 1.2)] {
        s.block(IRON, [p.x + a, p.y + b, 0.7, 0.6], y + 0.3, y + 0.8);
    }
}

/// The Anlan bridge: planks on ropes from bank to bank, by way of the dividing bank. `steel` is
/// whether the ropes are chains.
fn rope_bridge(s: &mut Site, steel: bool) {
    let rope = if steel { IRON } else { BAMBOO };
    let x = CROSSING;
    let deck = LEVEL + 9.;
    let stops = [
        shore(x, -1.) - 10.,
        -48.,
        middle(x),
        38.,
        76.,
        shore(x, 1.) + 10.,
    ];
    for (i, &z) in stops.iter().enumerate() {
        let end = i == 0 || i == 5;
        let house = end || i == 2;
        if house {
            // A gatehouse where the ropes are wound tight.
            s.block(PALE, [x, z, 6.4, 7.], 0., deck);
            for (a, b) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
                let p = Vec2::new(x + 2.5 * a, z + 2.6 * b);
                s.post(RED, p, &[(0.24, deck), (0.22, deck + 4.)], s.steps(7, 5, 4));
            }
            let p = Vec2::new(x, z);
            s.cliff_free_eaves(p, Vec2::splat(2.4), deck + 3.4);
            s.block(RED, [x, z, 4.6, 4.8], deck + 4.4, deck + 5.8);
            s.swept_roof(GREY_TILE, p, Vec2::splat(4.), 0.6, [deck + 5.8, 3.]);
        } else {
            for a in [-1.8, 1.8] {
                let c = if steel { CONCRETE } else { TIMBER };
                s.beam(
                    c,
                    Vec3::new(x + a, 0., z),
                    Vec3::new(x + 0.7 * a, deck + 1.4, z),
                    0.4,
                );
            }
            s.block(TIMBER, [x, z, 4.6, 0.7], deck - 0.7, deck - 0.1);
        }
    }
    for w in stops.windows(2) {
        let n = s.steps(12, 7, 4);
        let sag = 0.035 * (w[1] - w[0]);
        let at = |t: f32| Vec3::new(x, deck - 4. * sag * t * (1. - t), w[0] + (w[1] - w[0]) * t);
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|k| at(k as f32 / n as f32));
            for &h in s.rails() {
                for side in [-1.25, 1.25] {
                    let up = Vec3::new(side, h, 0.);
                    s.rod(rope, a + up, b + up, 0.055);
                }
            }
            let mid = 0.5 * (a + b);
            let long = b.z - a.z;
            s.block(TIMBER, [x, mid.z, 2.5, long], mid.y - 0.1, mid.y + 0.1);
        }
    }
}

impl Site<'_> {
    /// The heights of a rope bridge's rails.
    fn rails(&self) -> &'static [f32] {
        match self.lod {
            Lod::Full => &[0.3, 0.6, 0.9, 1.2],
            Lod::Mid => &[0.6, 1.2],
            Lod::Far => &[1.2],
        }
    }
}
