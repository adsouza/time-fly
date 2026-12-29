//! The ground of a castle: its moats, its wards raised on dry stone walls or grass banks, the
//! plaster parapets along them, the drives over them, and their trees.
use super::super::super::models::{GROUND_TOP_M, jitter};
use super::super::super::parts::{prism_colliders_in_rows, triangulate};
use super::*;

/// The water's surface over the pad, clear of its seat.
const WATER_TOP_M: f32 = GROUND_TOP_M + 0.05;
const MOAT: Colour = [62, 92, 84];
/// The walls' stones, a few shades of one granite.
const STONES: [Colour; 3] = [[139, 133, 121], [148, 141, 128], [131, 127, 117]];
const BANK: Colour = [98, 126, 66];
/// How the walls stand: their foot swings out and they steepen as they climb.
const SWEEP: f32 = 1.6;
const PARAPET_M: f32 = 1.9;
/// A ward's walls collide this deep behind their faces (m), and its top in rows this wide.
const WALL_M: f32 = 3.;
const ROW_M: f32 = 9.;

/// A moat, or what fills it.
#[derive(Debug, Deserialize)]
pub(super) struct Pool {
    ring: Ring,
    ground: Option<String>,
    #[serde(flatten)]
    pub span: Span,
}

/// Ground raised from `lo` to `hi`: `foot` and `top` are its walls' rings (its outline, then
/// its holes), corner for corner, and `caps` its top in simple pieces.
#[derive(Debug, Deserialize)]
pub(super) struct Ward {
    foot: Vec<Ring>,
    top: Vec<Ring>,
    caps: Vec<Ring>,
    lo: f32,
    hi: f32,
    skin: String,
    cap: String,
    /// The years a plaster parapet ran along its edge.
    parapet: Option<[CalendarYear; 2]>,
    #[serde(flatten)]
    pub span: Span,
}

#[derive(Debug, Deserialize)]
pub(super) struct Drive {
    points: Ring,
    width: f32,
    base: f32,
    kind: String,
    #[serde(flatten)]
    pub span: Span,
}

#[derive(Debug, Deserialize)]
pub(super) struct Grove {
    ring: Ring,
    spacing: f32,
    base: f32,
    kind: String,
    #[serde(flatten)]
    pub span: Span,
}

fn sheet(m: &mut Model, c: Colour, ring: &[Vec2], y: f32) {
    let part = m.part(c);
    for t in triangulate(ring) {
        face(part, &t.map(|i| point(ring[i], y)), Vec3::Y);
    }
}

pub(super) fn pool(s: &mut Site, p: &Pool) {
    let c = match p.ground.as_deref() {
        Some(_) => LAWN,
        None => MOAT,
    };
    sheet(&mut s.m, c, &p.ring, WATER_TOP_M);
}

fn cap_colour(kind: &str) -> Colour {
    if kind == "gravel" { GRAVEL } else { LAWN }
}

pub(super) fn ward(s: &mut Site, w: &Ward, year: CalendarYear, ways: &[(Vec2, Vec2, f32)]) {
    for ring in &w.caps {
        sheet(&mut s.m, cap_colour(&w.cap), ring, w.hi);
        let (lo, hi) = ring
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.y), b.max(p.y)));
        let rows = ((hi - lo) / ROW_M).ceil().max(1.) as usize;
        prism_colliders_in_rows(&mut s.m, ring, w.lo, w.hi, rows);
    }
    let walled = w.parapet.is_some_and(|[a, b]| (a..b).contains(&year));
    for (foot, top) in w.foot.iter().zip(&w.top) {
        for i in 0..foot.len() {
            let j = (i + 1) % foot.len();
            wall(s, w, [foot[i], foot[j]], [top[i], top[j]], i);
            if walled && s.near() {
                parapet(s, [top[i], top[j]], w.hi, ways);
            }
        }
    }
}

/// One straight run of a ward's wall.
fn wall(s: &mut Site, w: &Ward, foot: [Vec2; 2], top: [Vec2; 2], i: usize) {
    let grass = w.skin == "grass";
    let courses = if grass { 1 } else { s.steps(3, 2, 1) };
    let at = |k: usize, t: f32| {
        let out = (1. - t).powf(if grass { 1. } else { SWEEP });
        point(top[k].lerp(foot[k], out), w.lo + (w.hi - w.lo) * t)
    };
    let mid = |p: [Vec2; 2]| (p[0] + p[1]) * 0.5;
    let along = (top[1] - top[0]).normalize_or(foot[1] - foot[0]);
    let out = {
        let d = mid(foot) - mid(top);
        let n = along.perp();
        if n.dot(d) < 0. { -n } else { n }
    };
    let (c, finish) = if grass {
        (BANK, Finish::Matte)
    } else {
        (STONES[i % STONES.len()], Finish::Stone)
    };
    finished(&mut s.m, finish, |m| {
        let part = m.part(c);
        for k in 0..courses {
            let (t, u) = (k as f32 / courses as f32, (k + 1) as f32 / courses as f32);
            let quad = [at(0, t), at(1, t), at(1, u), at(0, u)];
            face(part, &quad, point(out, 0.4));
        }
    });
    if (top[1] - top[0]).length() > 0.3 {
        let lean = mid(foot) - mid(top);
        let back = lean * 0.35 - out * WALL_M * 0.5;
        bar(&mut s.m, top[0] + back, top[1] + back, w.lo, w.hi, WALL_M);
    }
}

/// How far `p` is from the line `a` to `b`.
fn off_line(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared()).clamp(0., 1.);
    p.distance(a + d * t)
}

/// A white plaster parapet with a tiled coping along a wall's top, open at the ways in.
fn parapet(s: &mut Site, [a, b]: [Vec2; 2], y: f32, ways: &[(Vec2, Vec2, f32)]) {
    let n = ((b - a).length() / 10.).ceil().max(1.) as usize;
    let shut = |k: usize| {
        let p = a.lerp(b, (k as f32 + 0.5) / n as f32);
        ways.iter()
            .all(|&(from, to, clear)| off_line(p, from, to) > clear + 3.)
    };
    let mut k = 0;
    while k < n {
        let first = k;
        while k < n && shut(k) {
            k += 1;
        }
        if k > first {
            let at = |i: usize| a.lerp(b, i as f32 / n as f32);
            run_of_parapet(&mut s.m, at(first), at(k), y);
        }
        k += 1;
    }
}

fn run_of_parapet(m: &mut Model, a: Vec2, b: Vec2, y: f32) {
    let side = (b - a).normalize_or(Vec2::X).perp();
    let top = y + PARAPET_M;
    for sign in [-1., 1.] {
        let (n, eave) = (side * sign * 0.2, side * sign * 0.6);
        let part = m.part(PLASTER);
        let quad = [
            point(a + n, y),
            point(b + n, y),
            point(b + n, top),
            point(a + n, top),
        ];
        face(part, &quad, point(n, 0.));
        let slope = [
            point(a + eave, top - 0.1),
            point(b + eave, top - 0.1),
            point(b, top + 0.4),
            point(a, top + 0.4),
        ];
        finished(m, Finish::RoofTile, |m| {
            face(m.part(roof::TILES), &slope, point(n, 1.));
        });
    }
    bar(m, a, b, y, top + 0.3, 0.5);
}

pub(super) fn drive(s: &mut Site, d: &Drive) {
    let c = if d.kind == "paving" { PALE } else { GRAVEL };
    let half = d.width * 0.5;
    let y = d.base + 0.07;
    let n = d.points.len();
    // Each corner's side is mitred between its two runs.
    let side = |i: usize| {
        let before = (d.points[i] - d.points[i.saturating_sub(1)]).normalize_or_zero();
        let after = (d.points[(i + 1).min(n - 1)] - d.points[i]).normalize_or_zero();
        let along = (before + after).normalize_or(Vec2::X);
        let run = if after == Vec2::ZERO { before } else { after };
        along.perp() * half / along.dot(run).max(0.5)
    };
    let part = s.m.part(c);
    for i in 0..n - 1 {
        let (p, q) = (d.points[i], d.points[i + 1]);
        let quad = [p - side(i), q - side(i + 1), q + side(i + 1), p + side(i)];
        face(part, &quad.map(|v| point(v, y)), Vec3::Y);
    }
}

fn holds(ring: &[Vec2], p: Vec2) -> bool {
    let mut inside = false;
    for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
            inside = !inside;
        }
    }
    inside
}

/// A tree's crown: its radius, its foot and top over the ground (m), and its greens.
fn crown(kind: &str) -> (f32, f32, f32, [Colour; 3]) {
    match kind {
        "pine" => (3.6, 3.2, 9.5, [[52, 84, 50], [60, 92, 54], [46, 76, 48]]),
        "cherry" => (
            4.4,
            2.0,
            7.5,
            // In blossom, as every cherry in the game.
            [[240, 200, 212], [246, 212, 222], [232, 188, 202]],
        ),
        "plum" => (
            2.4,
            1.2,
            4.2,
            [[104, 130, 72], [114, 138, 78], [96, 122, 68]],
        ),
        // A wood's crowns close over: each stands for a few trees.
        "forest" => (11., 2.4, 16., [[58, 90, 48], [68, 100, 52], [50, 80, 46]]),
        _ => (6.4, 2.6, 14., [[66, 98, 52], [76, 106, 56], [58, 88, 50]]),
    }
}

/// Trees scattered over a ring, fewer and larger from far off.
pub(super) fn grove(s: &mut Site, g: &Grove) {
    let thin = [1., 1.7, 2.8][s.steps(0, 1, 2)];
    let (radius, foot, top, greens) = crown(&g.kind);
    let step = g.spacing * thin;
    let grow = thin.powf(0.45);
    let sides = s.steps(5, 4, 3);
    let lo = g.ring.iter().copied().fold(Vec2::MAX, Vec2::min);
    let hi = g.ring.iter().copied().fold(Vec2::MIN, Vec2::max);
    let size = hi - lo;
    let n = (size.x * size.y / (step * step)).ceil() as u32;
    let mut trees: [Vec<(Vec2, f32)>; 3] = Default::default();
    for k in 0..n {
        // A low-discrepancy scatter: no rows, no clumps.
        let u = Vec2::new(
            (k as f32 * 0.754_877_7 + 0.5).fract(),
            (k as f32 * 0.569_840_3 + 0.5).fract(),
        );
        // The scatter's own lines are broken by a third of a step's jitter.
        let hash = |s: f32| ((k as f32 * s).sin() * 43_758.547).fract();
        let p = lo + size * u + Vec2::new(hash(12.99), hash(78.23)) * step * 0.33;
        if holds(&g.ring, p) {
            let size = 0.78 + 0.44 * (k as f32 * 0.618_034).fract();
            trees[k as usize % 3].push((p, size));
        }
    }
    for (i, (group, green)) in trees.iter().zip(greens).enumerate() {
        for &(p, size) in group {
            let (r, y) = (radius * size * grow, g.base);
            let h = |v: f32| y + v * size * grow;
            let profile = [
                (r * 0.45, h(foot)),
                (r, h(foot + (top - foot) * 0.42)),
                (0., h(top)),
            ];
            let turn = p.x * 0.37 + i as f32;
            super::super::super::parts::lathe_sides(s.m.part(green), p, &profile, sides, turn);
            s.m.collide(
                point(p, (h(foot) + h(top)) * 0.5),
                Vec3::new(r * 1.2, h(top) - h(foot), r * 1.2),
            );
            // A wood's trunks are out of sight under it.
            if s.full() && g.kind != "forest" {
                let bark = jitter(TIMBER, i as u32, 6);
                wire(s.m.part(bark), point(p, y), point(p, h(foot + 1.)), 0.28);
            }
        }
    }
}
