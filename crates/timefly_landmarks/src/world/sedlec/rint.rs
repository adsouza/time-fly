//! What František Rint made of the bones in 1870 for the Schwarzenbergs: the chandelier, the four
//! candelabra round it, the garlands, their coat of arms, the goblets and monstrances in their
//! niches, and his name.
use super::bones::{HOLLOW, Heap};
use super::hall::{NICHE, tread};
use super::*;
use crate::ornament::Panel;

/// A skull's height and a long bone's shaft, as the garlands are strung.
const SKULL: f32 = 0.23;
const SHAFT: f32 = 0.017;
/// The chandelier's skulls: how far out, and how high.
const RING: [f32; 2] = [1.25, 4.15];

pub(super) fn works(s: &mut Site) {
    let mut heap = Heap::default();
    chandelier(s, &mut heap);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            candelabrum(s, &mut heap, Vec2::new(x, z) * 1.8);
        }
    }
    garlands(&mut heap);
    for k in [-1., 1.] {
        goblet(s, &mut heap, k);
        monstrance(s, &mut heap, k);
    }
    // On the grille of the pyramid to the left of the stairs' foot.
    let shield = Panel::wall(v(PIER - 0.2, FLOOR + 1.6, -7.1), Vec3::NEG_X);
    let board = [
        [-1., -0.45],
        [0., -1.1],
        [1., -0.45],
        [1., 0.95],
        [0., 1.5],
        [-1., 0.95],
    ];
    shield.paint(&mut s.m, HOLLOW, -0.03, &board.map(Vec2::from));
    coat_of_arms(&mut heap, shield);
    signature(&mut heap);
    heap.draw(&mut s.m);
}

/// Points `step` metres or a little more apart along a curve from 0 to 1.
fn spaced(curve: impl Fn(f32) -> Vec3, step: f32) -> Vec<Vec3> {
    const FINE: usize = 200;
    let fine: Vec<Vec3> = (0..=FINE).map(|i| curve(i as f32 / FINE as f32)).collect();
    let long: f32 = fine.windows(2).map(|w| w[0].distance(w[1])).sum();
    let n = (long / step).floor().max(1.);
    let mut points = vec![fine[0]];
    let mut run = 0.;
    for w in fine.windows(2) {
        run += w[0].distance(w[1]);
        if run >= long * points.len() as f32 / n - 1e-3 {
            points.push(w[1]);
        }
    }
    points
}

/// A string of skulls looking along `out`, with crossed bones between each and the next.
fn garland(heap: &mut Heap, points: &[Vec3], out: Vec3) {
    for (i, &p) in points.iter().enumerate() {
        heap.skull(p, out, SKULL);
        if let Some(&q) = points.get(i + 1) {
            crossed(heap, 0.5 * (p + q), out, (q - p).normalize());
        }
    }
}

/// Two crossed bones about `c`.
fn crossed(heap: &mut Heap, c: Vec3, out: Vec3, along: Vec3) {
    let side = out.cross(along).normalize_or(Vec3::Y);
    for k in [-1., 1.] {
        let d = (along * 0.6 + side * k) * 0.15;
        heap.bone(c - d + out * 0.02 * k, c + d + out * 0.02 * k, SHAFT);
    }
}

/// A vault arch's curve, `t` from 0 to 1, over a half span of `half`, `under` its crown.
fn over(half: f32, under: f32) -> impl Fn(f32) -> Vec2 {
    move |t| {
        let a = PI * (0.06 + 0.88 * t);
        Vec2::new(-half * a.cos(), SPRING + (CROWN - SPRING - under) * a.sin())
    }
}

/// The garlands: round the middle bay's four arches, looped from its crown to its piers, over
/// the stairs, and down both sides of the niches beside them.
fn garlands(heap: &mut Heap) {
    let bay = over(2.8, 0.5 * DROP);
    for (out, right) in [(Vec3::X, Vec3::Z), (Vec3::Z, Vec3::X)] {
        for k in [-1., 1.] {
            let back = out * k * (2.8 - 0.1);
            let points = spaced(|t| right * bay(t).x + Vec3::Y * bay(t).y + back, 0.4);
            garland(heap, &points, -out * k);
        }
    }
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let pier = v(2.55 * x, SPRING + 1.5, 2.55 * z);
            let boss = v(0.14 * x, CROWN - 0.3, 0.14 * z);
            let loop_of = |t: f32| boss.lerp(pier, t) - Vec3::Y * 2.2 * t * (1. - t);
            // They look toward the stairs, each pair the mirror of the other.
            garland(heap, &spaced(loop_of, 0.4), v(-1., 0., x * z));
        }
    }
    // Over the arch as the fly comes down, and a fringe of arm bones under its curve.
    let [half, spring, top] = ARCH;
    let arch =
        |r: f32, a: f32| Vec2::new(-(half + r) * a.cos(), spring + (top - spring + r) * a.sin());
    let west = |x: f32, p: Vec2| v(x, p.y, p.x);
    let points = spaced(
        |t| west(-OUT - 0.32, arch(0.28, PI * (0.16 + 0.68 * t))),
        0.4,
    );
    garland(heap, &points, Vec3::NEG_X);
    for i in 0..26 {
        let p = west(-OUT, arch(-0.04, PI * (0.14 + 0.72 * i as f32 / 25.)));
        heap.bone(p, p - Vec3::Y * 0.34, SHAFT);
    }
    let [mid, wide, ..] = NICHE;
    for k in [-1., 1.] {
        for side in [-1., 1.] {
            let x = mid + side * (wide + 0.28);
            let at = |t: f32| v(x, 4.5 - 1.9 * t, k * 2.68);
            garland(heap, &spaced(at, 0.4), v(0., 0., -k));
        }
    }
}

/// The chandelier: every bone of the body at least once, eight arms with a skull and a candle on
/// each, chains of jawbones from its head and thigh bones hung between the arms.
fn chandelier(s: &mut Site, heap: &mut Heap) {
    let [out, y] = RING;
    let at = |r: f32, y: f32, a: f32| point(Vec2::from_angle(TAU * a / 8.) * r, y);
    s.rod(IRON, Vec3::Y * CROWN, Vec3::Y * 5.9, 0.02);
    for i in 0..8 {
        let a = i as f32;
        // The stem: thigh bones in a sheaf, flared where it opens, drawn in to a drop below.
        heap.bone(at(0.09, 5.95, a), at(0.11, 5.3, a), 0.026);
        heap.bone(at(0.12, 5.3, a + 0.5), at(0.16, 4.7, a + 0.5), 0.026);
        heap.bone(at(0.14, 4.75, a), at(0.42, 4.2, a), 0.026);
        heap.bone(at(0.42, 4.15, a + 0.5), at(0.1, 3.45, a + 0.5), 0.024);
        // The arm, the hip bones that make its dish, the skull and the candle.
        heap.bone(at(0.36, 4.05, a), at(0.8, 3.82, a), 0.028);
        heap.bone(at(0.8, 3.82, a), at(out, y - 0.16, a), 0.028);
        let c = Vec2::from_angle(TAU * a / 8.) * out;
        let dish = [
            (0.04, y - 0.18),
            (0.2, y - 0.08),
            (0.17, y - 0.06),
            (0., y - 0.07),
        ];
        crate::parts::lathe(s.m.part(STUCCO), c, &dish, 7, a);
        heap.skull(point(c, y + 0.05), at(1., 0., a), SKULL);
        crate::parts::lathe(
            s.m.part(RED_TILE),
            c,
            &[(0.05, y + 0.16), (0.03, y + 0.24)],
            6,
            0.,
        );
        let candle = [(0.028, y + 0.24), (0.028, y + 0.4), (0., y + 0.43)];
        crate::parts::lathe(s.m.part(GILT), c, &candle, 5, 0.);
        // The chain down to it.
        let chain = |t: f32| at(0.12 + (out - 0.3) * t * t, 5.85 - 1.55 * t, a);
        for w in spaced(chain, 0.26).windows(2) {
            let side = at(1., 0., a + 2.) * 0.05;
            heap.bone(w[0] - side, 0.5 * (w[0] + w[1]) + side, 0.013);
            heap.bone(0.5 * (w[0] + w[1]) + side, w[1] - side, 0.013);
        }
        // The fringe.
        for j in 0..9 {
            let t = (j as f32 + 0.5) / 9.;
            let sag = 0.42 * 4. * t * (1. - t);
            let p = at(out - 0.05, y - 0.16 - sag, a + t);
            heap.bone(p, p - Vec3::Y * 0.42, 0.016);
        }
    }
    for i in 0..4 {
        heap.skull(
            at(0.16, 5.72, 2. * i as f32 + 1.),
            at(1., 0., 2. * i as f32 + 1.),
            0.2,
        );
        heap.skull(
            at(0.3, 4.05, 2. * i as f32 + 1.),
            at(1., 0., 2. * i as f32 + 1.),
            0.2,
        );
    }
    for (r, lo, hi) in [(1.1, 3.4, 4.6), (0.4, 4.6, 5.9)] {
        s.m.collide(v(0., 0.5 * (lo + hi), 0.), v(1.8 * r, hi - lo, 1.8 * r));
    }
}

/// A candelabrum: a tapering pier of dark marble with gilt arrises, five shelves of skulls on
/// crossed bones round it, 22 in all, and a gilt cherub on top.
fn candelabrum(s: &mut Site, heap: &mut Heap, c: Vec2) {
    let base = FLOOR + 0.85;
    let foot = [
        (0.52, FLOOR),
        (0.52, FLOOR + 0.12),
        (0.42, FLOOR + 0.16),
        (0.42, base - 0.1),
    ];
    let cap = [(0.5, base - 0.1), (0.5, base)];
    let (tall, wide, slim) = (2., 0.3, 0.12);
    let shaft = [(wide, base), (slim, base + tall)];
    for part in [&foot[..], &cap, &shaft] {
        castles::round(&mut s.m, MARBLE, c, part, 6);
    }
    let gilt = s.m.part(GILT);
    for k in 0..6 {
        let d = radial(k, 6);
        wire(
            gilt,
            point(c + d * wide, base),
            point(c + d * slim, base + tall),
            0.018,
        );
    }
    for (row, n) in [5, 5, 4, 4, 4].into_iter().enumerate() {
        let y = base + 0.16 + 0.4 * row as f32;
        let r = wide + (slim - wide) * (y - base) / tall + 0.1;
        for i in 0..n {
            let d = Vec2::from_angle(TAU * (i as f32 + 0.5 * (row % 2) as f32) / n as f32);
            let p = point(c + d * r, y);
            heap.skull(p, point(d, 0.), 0.21);
            let side = point(d.perp(), 0.) * 0.17;
            let under = p - Vec3::Y * 0.13;
            heap.bone(under - side, under + side, 0.02);
        }
    }
    let y = base + tall;
    let cherub = [
        (0.14, y),
        (0.16, y + 0.05),
        (0.07, y + 0.1),
        (0.11, y + 0.24),
        (0.05, y + 0.38),
    ];
    let head = [
        (0., y + 0.36),
        (0.08, y + 0.45),
        (0.07, y + 0.52),
        (0., y + 0.57),
    ];
    for part in [&cherub[..], &head] {
        crate::parts::lathe(s.m.part(GILT), c, part, 7, 0.);
    }
}

/// A goblet of bones on a bracket, in the niche on the `k` side of the stairs.
fn goblet(s: &mut Site, heap: &mut Heap, k: f32) {
    let [x, _, sill, .., deep] = NICHE;
    let c = Vec2::new(x, k * (2.8 + 0.5 * deep));
    let foot = sill + 0.35;
    debug_assert!(foot > tread(x));
    let bracket = [
        (0.12, sill),
        (0.2, sill + 0.08),
        (0.17, foot - 0.08),
        (0.24, foot),
    ];
    crate::parts::lathe(s.m.part(STUCCO), c, &bracket, 8, 0.);
    for i in 0..6 {
        let d = radial(i, 6);
        heap.bone(
            point(c + d * 0.13, foot),
            point(c + d * 0.05, foot + 0.4),
            0.02,
        );
        heap.stud(point(c + d * 0.06, foot + 0.42), point(d, 0.), 0.05);
    }
    for i in 0..12 {
        let d = radial(i, 12);
        heap.bone(
            point(c + d * 0.09, foot + 0.45),
            point(c + d * 0.21, foot + 1.),
            0.018,
        );
        heap.stud(point(c + d * 0.21, foot + 1.), Vec3::Y, 0.045);
    }
}

/// A monstrance of bones on a bracket beside the altar: a sunburst on a stem.
fn monstrance(s: &mut Site, heap: &mut Heap, k: f32) {
    let c = v(IN - 0.3, 3.75, k * 2.1);
    let sill = 2.6;
    let bracket = [(0.05, sill - 0.5), (0.22, sill - 0.08), (0.22, sill)];
    crate::parts::lathe(s.m.part(STUCCO), c.xz(), &bracket, 8, 0.);
    for i in 0..5 {
        let d = point(radial(i, 5), 0.);
        heap.bone(
            c.with_y(sill) + d * 0.14,
            c - Vec3::Y * 0.6 + d * 0.03,
            0.02,
        );
    }
    let wall = Panel::wall(c, Vec3::NEG_X);
    for i in 0..18 {
        let d = radial(i, 18);
        let long = if i % 2 == 0 { 0.6 } else { 0.46 };
        heap.bone(wall.point(d * 0.16), wall.point(d * long), 0.017);
    }
    heap.skull(c + Vec3::NEG_X * 0.08, Vec3::NEG_X, 0.24);
}

/// The arms of the Schwarzenbergs, about 2 m high: a crown over a shield of bones, with the
/// raven that pecks at the eye of a Turk's head for the taking of Raab in 1598.
fn coat_of_arms(heap: &mut Heap, wall: Panel) {
    let at = |x: f32, y: f32| wall.point(Vec2::new(x, y));
    let out = wall.right.cross(wall.up);
    // The crown: a band, two fans over it, and a cross.
    for i in 0..15 {
        let x = 0.06 * (i as f32 - 7.);
        heap.bone(at(x, 0.72), at(1.1 * x, 0.86), 0.016);
    }
    for k in [-1., 1.] {
        let c = Vec2::new(0.24 * k, 0.92);
        for i in 0..9 {
            let d = Vec2::from_angle(PI * i as f32 / 8.);
            let (p, q) = (c + d * 0.08, c + d * 0.27);
            heap.bone(at(p.x, p.y), at(q.x, q.y), 0.02);
            heap.stud(at(q.x, q.y), out, 0.045);
        }
        heap.skull(at(c.x, c.y + 0.08) + out * 0.05, out, 0.17);
    }
    heap.skull(at(0., 1.16) + out * 0.03, out, 0.14);
    heap.bone(at(0., 1.22), at(0., 1.42), 0.016);
    heap.bone(at(-0.09, 1.34), at(0.09, 1.34), 0.016);
    // The upper quarters: the pales of Schwarzenberg, and the towers of Sulz.
    for i in 0..5 {
        let x = -0.62 + 0.115 * i as f32;
        heap.bone(at(x, 0.02), at(x, 0.32), 0.026);
        heap.bone(at(x, 0.32), at(x, 0.62), 0.026);
        let x = 0.16 + 0.115 * i as f32;
        heap.bone(at(x, 0.02), at(x, 0.4), 0.02);
        heap.bone(at(x - 0.06, 0.44), at(x + 0.06, 0.44), 0.018);
        heap.bone(
            at(0.12, 0.5 + 0.035 * i as f32),
            at(0.66, 0.5 + 0.035 * i as f32),
            0.014,
        );
    }
    for y in 0..9 {
        let y = 0.6 - 0.14 * y as f32;
        heap.bone(at(-0.09, y), at(0.09, y), 0.02);
        for k in [-1., 1.] {
            heap.stud(at(0.72 * k, 0.6 - 0.35 * (0.6 - y)), out, 0.045);
        }
    }
    // The foot of the shield: bones fanned to its edge.
    for i in 0..34 {
        let d = Vec2::from_angle(PI * (1. + (i as f32 + 0.5) / 34.));
        let (p, q) = (d * Vec2::new(0.5, 0.42), d * Vec2::new(0.82, 0.78));
        heap.bone(at(p.x, p.y), at(q.x, q.y), 0.018);
    }
    for i in 0..6 {
        let y = -0.05 - 0.062 * i as f32;
        heap.bone(at(-0.46 + 0.02 * i as f32, y), at(-0.12, y), 0.016);
    }
    heap.bone(at(0., -0.6), at(0., -0.98), 0.026);
    // The raven on the Turk's head.
    let lift = out * 0.06;
    heap.skull(at(0.24, -0.26) + lift, out, 0.2);
    heap.bone(at(0.3, -0.17) + lift, at(0.42, -0.08) + lift, 0.016);
    heap.skull(at(0.46, -0.08) + lift, -wall.right, 0.12);
    for i in 0..5 {
        let y = -0.16 - 0.05 * i as f32;
        heap.bone(at(0.4, -0.14) + lift, at(0.62, y) + lift, 0.016);
    }
}

/// The strokes of a letter, on a grid two wide and four high.
fn strokes(letter: char) -> &'static [[u8; 4]] {
    match letter {
        '0' => &[[0, 0, 0, 4], [0, 4, 2, 4], [2, 4, 2, 0], [2, 0, 0, 0]],
        '1' => &[[1, 0, 1, 4], [0, 3, 1, 4]],
        '7' => &[[0, 4, 2, 4], [2, 4, 1, 0]],
        '8' => &[
            [0, 0, 0, 4],
            [0, 4, 2, 4],
            [2, 4, 2, 0],
            [2, 0, 0, 0],
            [0, 2, 2, 2],
        ],
        'F' => &[[0, 0, 0, 4], [0, 4, 2, 4], [0, 2, 1, 2]],
        'R' => &[[0, 0, 0, 4], [0, 4, 2, 3], [2, 3, 0, 2], [0, 2, 2, 0]],
        'i' => &[[1, 0, 1, 2]],
        'n' => &[[0, 0, 0, 2], [0, 2, 2, 2], [2, 2, 2, 0]],
        't' => &[[1, 0, 1, 4], [0, 3, 2, 3]],
        'z' => &[[0, 2, 2, 2], [2, 2, 0, 0], [0, 0, 2, 0]],
        'Č' => &[
            [2, 3, 0, 3],
            [0, 3, 0, 0],
            [0, 0, 2, 0],
            [0, 5, 1, 4],
            [1, 4, 2, 5],
        ],
        'e' => &[[0, 1, 2, 1], [2, 1, 1, 2], [1, 2, 0, 1], [0, 1, 2, 0]],
        's' => &[[2, 2, 0, 2], [0, 2, 2, 0], [2, 0, 0, 0]],
        'k' => &[[0, 0, 0, 4], [0, 1, 2, 2], [0, 1, 2, 0]],
        'é' => &[
            [0, 1, 2, 1],
            [2, 1, 1, 2],
            [1, 2, 0, 1],
            [0, 1, 2, 0],
            [1, 3, 2, 4],
        ],
        'S' => &[[2, 4, 0, 3], [0, 3, 2, 1], [2, 1, 0, 0]],
        'a' => &[[0, 0, 1, 2], [1, 2, 2, 0], [0, 0, 2, 0]],
        'l' => &[[1, 0, 1, 4]],
        'c' => &[[2, 2, 0, 2], [0, 2, 0, 0], [0, 0, 2, 0]],
        _ => &[],
    }
}

/// His name on the wall to the right of the stairs, as he left it: "1870 F. Rint z České Skalice".
fn signature(heap: &mut Heap) {
    let wall = Panel::wall(v(-8.65, 4.75, 2.78), Vec3::NEG_Z);
    let grid = 0.05;
    for (row, line) in ["1870", "F Rint", "z České", "Skalice"]
        .into_iter()
        .enumerate()
    {
        let wide = 2.8 * grid * line.chars().count() as f32;
        for (i, letter) in line.chars().enumerate() {
            let corner = Vec2::new(2.8 * grid * i as f32 - 0.5 * wide, 0.81 - 0.27 * row as f32);
            for &[a, b, c, d] in strokes(letter) {
                let at = |x: u8, y: u8| {
                    wall.point(corner + Vec2::new(f32::from(x), f32::from(y)) * grid)
                };
                heap.bone(at(a, b), at(c, d), 0.011);
            }
        }
    }
}
