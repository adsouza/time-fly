//! The Mahabodhi temple at Bodh Gaya and the fig tree behind it, where the Buddha is said to have
//! woken. `+x` runs east, out of the temple's door.
use super::*;

const STONE: Colour = [196, 182, 156];
const DARK_STONE: Colour = [150, 136, 114];
const TREE: Vec2 = Vec2::new(-22., 0.);
/// The hall's floor and roof, and the top of the tower's walls.
const FLOOR: f32 = 1.2;
const ROOF: f32 = 11.5;
const NECK: f32 = 44.;

pub(super) fn temple(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.great_fig(TREE, 0., 16.);
    s.block(SAND, [TREE.x + 4.6, 0., 1.6, 2.6], 0., 1.);
    match phase {
        "throne" => {
            fence(s, [[-34., -12.], [-9., 9.]], TIMBER, 1.8);
            return;
        }
        "shrine" => {
            open_hall(s);
            fence(s, [[-36., 2.], [-13., 13.]], SAND, 2.2);
            return;
        }
        _ => {}
    }
    let c = match phase {
        "temple" => LIME,
        "ruin" => OLD_BRICK,
        _ => STONE,
    };
    body(s, c);
    let whole = phase != "ruin";
    tower(s, c, phase);
    if whole {
        for (i, j) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            turret(s, c, Vec2::new(i * 9.2, j * 8.2));
        }
        fence(s, [[-33., 27.], [-19., 19.]], SAND, 2.2);
    } else {
        for i in 0..s.steps(16, 9, 4) {
            // Fallen brick, with bushes growing on it.
            let p = radial(i, s.steps(16, 9, 4)) * Vec2::new(18., 16.);
            if p.x > 9. && p.y.abs() < 5. {
                continue;
            }
            let hi = 1.6 + 2.4 * spread(i * 3);
            s.taper(OLD_BRICK, [p.x, p.y, 7., 6.], 0., hi, [2., 2.]);
        }
    }
    small_stupas(s, c, whole);
}

/// The square stone fence about the tree, open to the east.
fn fence(s: &mut Site, [[x0, x1], [z0, z1]]: [[f32; 2]; 2], c: Colour, h: f32) {
    let corner = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]].map(Vec2::from);
    for i in 0..4 {
        let (a, b) = (corner[i], corner[(i + 1) % 4]);
        let way = (b - a).normalize();
        let long = a.distance(b);
        let runs = if i == 1 {
            vec![[0., 0.5 * long - 2.5], [0.5 * long + 2.5, long]]
        } else {
            vec![[0., long]]
        };
        for [from, to] in runs {
            let mid = a + way * 0.5 * (from + to);
            let size = |across: f32| {
                let v = way.abs() * (to - from) + way.perp().abs() * across;
                [mid.x, mid.y, v.x, v.y]
            };
            if !s.near() {
                s.block(c, size(0.3), 0., h);
                continue;
            }
            for k in 0..3 {
                let y = h * (0.18 + 0.24 * k as f32);
                s.block(c, size(0.16), y, y + 0.13 * h);
            }
            s.block(c, size(0.4), 0.88 * h, h);
            let n = ((to - from) / if s.full() { 1.3 } else { 3. }) as usize;
            for k in 0..=n {
                let p = a + way * (from + (to - from) * k as f32 / n as f32);
                s.block(c, [p.x, p.y, 0.32, 0.32], 0., 0.88 * h);
            }
        }
    }
}

/// The pillared gallery round the tree, as it is carved at Sanchi and Bharhut.
fn open_hall(s: &mut Site) {
    let n = 16;
    for i in 0..n {
        let p = TREE + radial(i, n) * 7.6;
        s.post(SAND, p, &[(0.36, 0.), (0.3, 4.6)], s.steps(8, 6, 4));
        let q = TREE + radial(i, n) * 7.2;
        if s.near() {
            s.block(TIMBER, [q.x, q.y, 0.3, 0.3], 5., 7.4);
        }
    }
    for (r, wide, y) in [(6.6, 1.8, 4.6), (6.2, 2.2, 7.4)] {
        let m = s.steps(24, 16, 8);
        s.arc(TIMBER, TREE, [r, wide], [0., TAU], m, [y, y + 0.4]);
    }
    s.arc(
        TILE,
        TREE,
        [6.6, 1.2],
        [0., TAU],
        s.steps(24, 16, 8),
        [7.8, 8.4],
    );
}

/// The lower storey, with a passage in from the east to a room with a gilded Buddha.
fn body(s: &mut Site, c: Colour) {
    s.block(c, [0., 0., 30., 25.], 0., FLOOR);
    for side in [-1., 1.] {
        s.block(c, [0., side * 7.25, 24., 7.5], FLOOR, 7.);
        s.block(c, [7.5, side * 2.5, 9., 2.], FLOOR, 7.);
        s.block(c, [15., side * 4., 6., 5.], FLOOR, 7.);
    }
    s.block(c, [-8.5, 0., 7., 7.], FLOOR, 7.);
    s.block(c, [7.5, 0., 9., 3.], 5., 7.);
    s.block(c, [15., 0., 6., 3.], 5.4, 7.);
    s.block(c, [0., 0., 24., 22.], 7., ROOF);
    s.block(c, [15., 0., 6., 13.], 7., 9.4);
    s.climb(
        c,
        Vec3::new(19.4, 0., 0.),
        Vec3::new(17.8, FLOOR, 0.),
        4.,
        0.,
    );
    s.block(DARK_STONE, [-3.6, 0., 2.4, 5.], FLOOR, FLOOR + 1.2);
    s.seated(GOLD, Vec2::new(-3.4, 0.), Vec2::X, FLOOR + 1.2, 3.2);
    // Two rows of niches round the outside, and the mouldings between.
    for (y, proud) in [(4.6, 0.5), (7.6, 0.3), (ROOF - 0.7, 0.7)] {
        for side in [-1., 1.] {
            s.block(c, [0., side * 11., 24. + proud, 2. * proud], y, y + 0.5);
        }
        s.block(c, [-12., 0., 2. * proud, 22. + proud], y, y + 0.5);
    }
    if !s.near() {
        return;
    }
    for y in [2., 5.3, 8.4] {
        for side in [-1., 1.] {
            let at = Vec3::new(0., y, side * 11.02);
            s.lights(SHADE, at, Vec2::Y * side, [8., 2.7], [1.3, 1.9]);
        }
        let at = Vec3::new(-12.02, y, 0.);
        s.lights(SHADE, at, Vec2::NEG_X, [7., 2.7], [1.3, 1.9]);
    }
}

/// The great straight-sided tower in tiers, each with its row of niches.
fn tower(s: &mut Site, c: Colour, phase: &str) {
    let tiers = s.steps(9, 6, 3);
    let whole = phase != "ruin";
    let kept = if whole { tiers } else { tiers - tiers / 3 };
    let high = NECK - ROOF;
    let size = |t: f32| 15.4 - 9.6 * t;
    for i in 0..kept {
        let [a, b] = [i, i + 1].map(|k| k as f32 / tiers as f32);
        let (lo, hi) = (ROOF + high * a, ROOF + high * b);
        let [wide, next] = [size(a), size(b)];
        s.taper(c, [0., 0., wide, wide], lo, hi, [next + 0.3, next + 0.3]);
        let lip = wide + 0.5;
        s.block(c, [0., 0., lip, lip], lo, lo + 0.45);
        if !s.near() {
            continue;
        }
        for k in 0..4 {
            let out = radial(k, 4);
            let at = point(out * (0.5 * wide - 0.12), lo + 0.7);
            let n = if i < 6 { 5. } else { 3. };
            let niche = [0.09 * wide, 0.5 * (hi - lo)];
            s.lights(SHADE, at, out, [n, 0.17 * wide], niche);
        }
    }
    if !whole {
        let lo = ROOF + high * kept as f32 / tiers as f32;
        s.block(c, [-1., 0.8, 5., 4.6], lo, lo + 2.6);
        return;
    }
    let n = s.steps(20, 12, 8);
    let gilt = if phase == "gilt" { GOLD } else { c };
    let line = [
        (2.4, NECK),
        (2.2, NECK + 0.8),
        (3.2, NECK + 1.4),
        (3.3, NECK + 2.4),
        (2.3, NECK + 3.2),
    ];
    s.post(c, Vec2::ZERO, &line, n);
    let line = [
        (2.1, NECK + 3.2),
        (2.2, NECK + 4.6),
        (1.3, NECK + 5.8),
        (1.2, NECK + 6.4),
        (0.5, NECK + 9.),
        (0., NECK + 11.),
    ];
    s.post(gilt, Vec2::ZERO, &line, n);
}

fn turret(s: &mut Site, c: Colour, p: Vec2) {
    let n = s.steps(4, 3, 2);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| k as f32 / n as f32);
        let [wide, next] = [a, b].map(|t| 4.4 - 2.6 * t);
        let [lo, hi] = [a, b].map(|t| ROOF + 9. * t);
        s.taper(c, [p.x, p.y, wide, wide], lo, hi, [next, next]);
        if s.near() {
            s.block(c, [p.x, p.y, wide + 0.3, wide + 0.3], lo, lo + 0.3);
        }
    }
    let y = ROOF + 9.;
    let line = [
        (0.8, y),
        (1.1, y + 0.6),
        (0.8, y + 1.2),
        (0.7, y + 1.9),
        (0., y + 3.6),
    ];
    s.post(c, p, &line, s.steps(12, 8, 5));
}

fn small_stupas(s: &mut Site, c: Colour, whole: bool) {
    for i in 0..s.steps(26, 26, 10) {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let x = -30. + 4.4 * (i / 2) as f32;
        let p = Vec2::new(x, side * (23. + 3. * spread(i * 7)));
        let r = 0.9 + 0.7 * spread(i * 3 + 1);
        s.block(c, [p.x, p.y, 2.4 * r, 2.4 * r], 0., 0.8 * r);
        if whole || spread(i * 11) < 0.4 {
            s.cupola(c, p, 0.8 * r, r, 1.4 * r);
            if whole && s.near() {
                let y = 2.1 * r;
                s.post(c, p, &[(0.35 * r, y), (0., y + 1.3 * r)], 6);
            }
        }
    }
}
