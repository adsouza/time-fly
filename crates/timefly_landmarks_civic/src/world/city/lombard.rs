//! Lombard Street between Hyde and Leavenworth: the crooked block on Russian Hill.
//!
//! `+x` runs down the street, a little north of east, and `+z` is its south side. The bends' middle
//! line is OpenStreetMap's and the slope is the game's own ground, which follows the national survey
//! ([`LIE`]). Until 1922 the block was a straight cobbled street that few cars could climb; then the
//! city laid eight bends of red brick between planted beds, with stairs up both sides.
//!
//! The beds' planting is an estimate: shrubs at first, and hydrangeas from the middle of the
//! century on. So is the earth track of the city's first years.
use super::lombard_lie::LIE;
use super::*;

/// The bends' middle line. The map's swings are drawn in by a fifth, or the kerbs would run over the
/// stairs.
pub(super) const BENDS: [[f32; 2]; 32] = [
    [-63., 0.],
    [-60.5, 0.],
    [-52.5, -5.3],
    [-49.1, -5.6],
    [-44.8, -3.5],
    [-39.6, 3.1],
    [-37.1, 4.6],
    [-34.3, 5.],
    [-31., 3.2],
    [-25., -4.2],
    [-20., -5.4],
    [-16.1, -3.7],
    [-9.6, 3.9],
    [-7.9, 4.8],
    [-5.2, 5.2],
    [-2., 3.8],
    [4.5, -3.9],
    [8.1, -4.9],
    [10.9, -4.5],
    [13.4, -3.],
    [19.4, 4.4],
    [24., 5.5],
    [27.6, 4.1],
    [33.7, -3.7],
    [37.3, -4.7],
    [40., -4.3],
    [42.2, -3.3],
    [47.3, 3.8],
    [52.1, 5.9],
    [55.6, 5.3],
    [60.8, -0.2],
    [63., -0.2],
];
/// Half the length of the block, and of the street between its houses' fronts.
const HALF: Vec2 = Vec2::new(63., 10.5);
/// Half the brick carriageway's width, its kerbs' width, and how far out a kerb's hedge stands.
const LANE: f32 = 2.5;
const KERB: f32 = 0.3;
const HEDGE: f32 = 3.25;
/// Where the stairs run, and half their width.
const STAIRS: f32 = 9.4;
const TREAD: f32 = 0.95;
/// The beds end here, short of the stairs.
const BEDS: f32 = 8.1;

const BRICKS: Colour = [158, 78, 62];
const COBBLES: Colour = [122, 116, 108];
const EARTH: Colour = [150, 126, 96];
const CONCRETE: Colour = [186, 180, 168];
const IRON: Colour = [44, 48, 50];
const STEP: Colour = [172, 166, 156];
const SOIL: Colour = [86, 104, 58];
const BOX: Colour = [58, 92, 48];
const SHRUB: Colour = [84, 118, 64];
const BLOOMS: [Colour; 5] = [
    [214, 122, 160],
    [124, 142, 208],
    [236, 226, 226],
    [176, 118, 184],
    [226, 150, 172],
];

/// How far (m) the paving and the planted ground lie over the drawn ground, whose small roughness
/// they hide.
const OVER: f32 = 0.22;
const GROUND: f32 = 0.12;

/// `p` on the slope, `up` over it.
fn on(p: Vec2, up: f32) -> Vec3 {
    point(p, LIE.at(p) + up)
}

pub(super) fn build(s: &mut Site) {
    ground(s);
    footing(s);
    let straight = even(&[-HALF * Vec2::X, HALF * Vec2::X], 2.);
    match s.phase {
        Some("track") => carriageway(s, &straight, EARTH, Finish::Matte, 3.),
        Some("cobbled") => {
            carriageway(s, &straight, COBBLES, Finish::Stone, 4.6);
            kerbs(s, &straight, 4.6);
            for side in [-1., 1.] {
                band(
                    s,
                    STEP,
                    &straight,
                    [side * (STAIRS - TREAD), side * (STAIRS + TREAD)],
                    OVER + 0.1,
                );
            }
        }
        phase => {
            let step = s.steps(2, 4, 8) as f32 * 0.6;
            let mut line = even(&smooth(&BENDS.map(Vec2::from)), step);
            // The bricks end square to the streets they meet.
            let ends = [line[0], line[line.len() - 1]];
            line.retain(|p| p.x.abs() < HALF.x - 1.6);
            line.splice(0..0, [ends[0], ends[0] + Vec2::X * 1.5]);
            line.extend([ends[1] - Vec2::X * 1.5, ends[1]]);
            carriageway(s, &line, BRICKS, Finish::Brick, LANE);
            if s.near() {
                kerbs(s, &line, LANE);
            }
            for side in [-1., 1.] {
                stairs(s, side);
            }
            planting(s, &line, phase == Some("gardens"));
        }
    }
}

/// The mapped line with its corners rounded off (Chaikin's way), its ends kept.
fn smooth(line: &[Vec2]) -> Vec<Vec2> {
    let mut line = line.to_vec();
    for _ in 0..2 {
        let mut out = vec![line[0]];
        for w in line.windows(2) {
            out.extend([w[0].lerp(w[1], 0.25), w[0].lerp(w[1], 0.75)]);
        }
        out.extend(line.last());
        line = out;
    }
    line
}

/// Points `gap` apart, or a little less, along `line`.
fn even(line: &[Vec2], gap: f32) -> Vec<Vec2> {
    let long: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
    let n = (long / gap).ceil();
    let mut out = vec![line[0]];
    let (mut gone, mut next) = (0., long / n);
    for w in line.windows(2) {
        let d = w[0].distance(w[1]);
        while next <= gone + d && out.len() < n as usize {
            out.push(w[0].lerp(w[1], (next - gone) / d));
            next += long / n;
        }
        gone += d;
    }
    out.extend(line.last());
    out
}

/// The way across `line` at each of its points, to its right.
fn across(line: &[Vec2]) -> Vec<Vec2> {
    let last = line.len() - 1;
    (0..=last)
        .map(|i| {
            (line[(i + 1).min(last)] - line[i.saturating_sub(1)])
                .normalize()
                .perp()
        })
        .collect()
}

/// The ground between the houses' fronts.
fn ground(s: &mut Site) {
    let cell = s.steps(3, 6, 12) as f32;
    let n = (2. * HALF / cell).ceil().as_uvec2();
    let at = |i: u32, k: u32| {
        let t = Vec2::new(i as f32 / n.x as f32, k as f32 / n.y as f32);
        on((2. * t - 1.) * HALF, GROUND)
    };
    let c = if s.phase == Some("track") {
        GRASS
    } else {
        SOIL
    };
    for i in 0..n.x {
        for k in 0..n.y {
            let quad = [at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)];
            face(s.m.part(c), &quad[..3], Vec3::Y);
            face(s.m.part(c), &[quad[0], quad[2], quad[3]], Vec3::Y);
        }
    }
}

fn carriageway(s: &mut Site, line: &[Vec2], c: Colour, finish: Finish, half: f32) {
    let side = across(line);
    s.with_finish(finish, |s| {
        for i in 0..line.len() - 1 {
            // Four strips, so that the paving bends with the slope across it.
            for k in 0..4 {
                let [u, v] = [k, k + 1].map(|k| half * (0.5 * k as f32 - 1.));
                let quad = [
                    on(line[i] + side[i] * u, OVER),
                    on(line[i + 1] + side[i + 1] * u, OVER),
                    on(line[i + 1] + side[i + 1] * v, OVER),
                    on(line[i] + side[i] * v, OVER),
                ];
                face(s.m.part(c), &quad[..3], Vec3::Y);
                face(s.m.part(c), &[quad[0], quad[2], quad[3]], Vec3::Y);
            }
        }
    });
}

/// A band along `line` from `near` to `far` to one side of it, from the ground to `up`.
fn band(s: &mut Site, c: Colour, line: &[Vec2], [near, far]: [f32; 2], up: f32) {
    let side = across(line);
    for i in 0..line.len() - 1 {
        let foot = [
            line[i] + side[i] * near,
            line[i + 1] + side[i + 1] * near,
            line[i + 1] + side[i + 1] * far,
            line[i] + side[i] * far,
        ];
        let top = foot.map(|p| on(p, up));
        let low = foot.map(|p| on(p, 0.));
        let part = s.m.part(c);
        face(part, &top[..3], Vec3::Y);
        face(part, &[top[0], top[2], top[3]], Vec3::Y);
        let out = point(side[i] * (far - near).signum(), 0.);
        face(part, &[low[0], low[1], top[1], top[0]], -out);
        face(part, &[low[3], low[2], top[2], top[3]], out);
    }
}

fn kerbs(s: &mut Site, line: &[Vec2], half: f32) {
    for way in [-1., 1.] {
        band(
            s,
            CONCRETE,
            line,
            [way * half, way * (half + KERB)],
            OVER + 0.12,
        );
    }
}

/// The stairs up one side of the block: about 250 steps.
fn stairs(s: &mut Site, side: f32) {
    let n = s.steps(250, 64, 32);
    let tread = 2. * HALF.x / n as f32;
    let z = [side * STAIRS - TREAD, side * STAIRS + TREAD];
    for i in 0..n {
        let x = [i, i + 1].map(|i| i as f32 * tread - HALF.x);
        // Each tread is level, a step below the one uphill of it.
        let high = |x: f32| LIE.at(Vec2::new(x, side * STAIRS)) + OVER + 0.1;
        let (y, next) = (high(x[0]), high(x[1]));
        let part = s.m.part(STEP);
        let quad = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
        face(part, &quad.map(|[x, z]| Vec3::new(x, y, z)), Vec3::Y);
        let riser = [[z[0], y], [z[1], y], [z[1], next], [z[0], next]];
        face(part, &riser.map(|[z, y]| Vec3::new(x[1], y, z)), Vec3::X);
        if s.full() && i % 2 == 0 {
            // The stringers that close the flight's sides.
            for z in z {
                let out = Vec3::Z * (z - side * STAIRS);
                let low = y.min(next) - 0.5;
                let far = high(x[1] + tread);
                let end = (x[1] + tread).min(HALF.x);
                let cheek = [
                    Vec3::new(x[0], low, z),
                    Vec3::new(end, low, z),
                    Vec3::new(end, far, z),
                    Vec3::new(x[0], y, z),
                ];
                face(s.m.part(STEP), &cheek, out);
            }
        }
    }
    if s.full() {
        rail(s, side * (STAIRS - TREAD));
    }
}

/// A handrail down the inner side of the stairs.
fn rail(s: &mut Site, z: f32) {
    const POSTS: usize = 44;
    let at = |i: usize, up: f32| {
        on(
            Vec2::new((2. * i as f32 / POSTS as f32 - 1.) * (HALF.x - 1.), z),
            OVER + up,
        )
    };
    for i in 0..=POSTS {
        s.rod(IRON, at(i, 0.), at(i, 1.), 0.03);
        if i < POSTS {
            s.rod(IRON, at(i, 1.), at(i + 1, 1.), 0.035);
        }
    }
}

/// The beds inside the bends: clipped hedges along the kerbs, and shrubs or hydrangeas behind them.
fn planting(s: &mut Site, line: &[Vec2], gardens: bool) {
    let clear = |p: Vec2| {
        (line.windows(2))
            .map(|w| {
                let way = w[1] - w[0];
                let t = ((p - w[0]).dot(way) / way.length_squared()).clamp(0., 1.);
                p.distance(w[0] + way * t)
            })
            .fold(f32::INFINITY, f32::min)
    };
    let side = across(line);
    if s.near() {
        for way in [-1., 1.] {
            for i in 0..line.len() - 1 {
                let ends = [i, i + 1].map(|i| line[i] + side[i] * way * HEDGE);
                let middle = (ends[0] + ends[1]) * 0.5;
                // None on the inside of a bend too tight for it, at the crossings or on the stairs.
                if clear(middle) > HEDGE - 0.15 && middle.y.abs() < BEDS && middle.x.abs() < 56. {
                    let pair = [line[i], line[i + 1]];
                    band(
                        s,
                        BOX,
                        &pair,
                        [way * (HEDGE - 0.3), way * (HEDGE + 0.3)],
                        0.85,
                    );
                }
            }
        }
    }
    let gap = if gardens { 1.15 } else { 1.7 } * s.steps(2, 3, 5) as f32 * 0.5;
    let n = (Vec2::new(57., BEDS) / gap).floor();
    let mut heaps = Vec::new();
    for i in 0..=(2. * n.x) as usize {
        for k in 0..=(2. * n.y) as usize {
            let seed = i * 31 + k * 17;
            let stray = Vec2::from_angle(2.4 * seed as f32) * 0.22 * gap;
            let p = (Vec2::new(i as f32, k as f32) - n) * gap + stray;
            let room = clear(p) - HEDGE - 0.3;
            if room < 0.35 || p.y.abs() > BEDS {
                continue;
            }
            let r = (0.62 * gap).min(room + 0.35) * (0.85 + 0.05 * (seed % 7) as f32);
            // Each bed is planted in one colour, with a few of the next one's among it.
            let bed = ((p.x + 64.) / 7.2) as usize + usize::from(seed.is_multiple_of(9));
            let c = match gardens {
                true if !seed.is_multiple_of(4) => BLOOMS[bed % BLOOMS.len()],
                _ => SHRUB,
            };
            clump(s, c, p, r, (0.9 + 0.35 * r).min(1.5));
            heaps.push(p);
        }
    }
    for p in heaps.iter().step_by(s.steps(6, 3, 2)) {
        s.m.collide(on(*p, 0.5), Vec3::new(1.6, 1., 1.6));
    }
}

/// A round bush `r` across and `h` high.
fn clump(s: &mut Site, c: Colour, p: Vec2, r: f32, h: f32) {
    let n = s.steps(7, 5, 4);
    let ring = |r: f32, y: f32| {
        (0..n)
            .map(|i| on(p, y) + point(radial(i, n) * r, 0.))
            .collect::<Vec<_>>()
    };
    let (low, wide, high) = (
        ring(0.8 * r, 0.),
        ring(r, 0.55 * h),
        ring(0.55 * r, 0.92 * h),
    );
    let part = s.m.part(c);
    let middle = on(p, 0.5 * h);
    let mut wall = |a: &[Vec3], b: &[Vec3]| {
        for i in 0..n {
            let j = (i + 1) % n;
            let quad = [a[i], a[j], b[j], b[i]];
            face(part, &quad, quad.iter().sum::<Vec3>() * 0.25 - middle);
        }
    };
    wall(&low, &wide);
    wall(&wide, &high);
    face(part, &high, Vec3::Y);
}

/// The slope's own solid, for the fly to land on.
fn footing(s: &mut Site) {
    const LONG: f32 = 4.;
    let n = (2. * HALF.x / LONG) as usize;
    for i in 0..n {
        let x = (i as f32 + 0.5) * LONG - HALF.x;
        let lower =
            (LIE.at(Vec2::new(x + 0.5 * LONG, 0.))).min(LIE.at(Vec2::new(x - 0.5 * LONG, 0.)));
        let y = lower.max(0.2);
        s.m.collide(Vec3::new(x, 0.5 * y, 0.), Vec3::new(LONG, y, 2. * HALF.y));
    }
}
