//! Nathan Phillips Square: the ramp up to the podium, the pool under its three arches, and the
//! raised walks round it all.
use super::*;

/// The pool, as `[x0, x1, z0, z1]`.
const POOL: [f32; 4] = [-6.2, 48.5, 41.3, 71.4];
/// The paved ground's west and east edges, and the gardens' west one.
pub(super) const PAVED: [f32; 2] = [-54.4, 82.2];
pub(super) const WEST: f32 = -92.9;
pub(super) const SOUTH: f32 = 90.9;

/// The part of the podium that the ramp curls round.
const ARM: [[f32; 2]; 6] = [
    [67.6, SEAM],
    [67.9, -14.5],
    [57.9, -27.4],
    [53.6, -31.],
    [43.6, -36.3],
    [33.1, SEAM],
];
/// The ramp's middle, from the podium's roof down to the paving.
const RAMP: [[f32; 2]; 13] = [
    [22., -34.9],
    [28., -33.7],
    [33.8, -31.8],
    [42.4, -28.9],
    [46.7, -26.9],
    [51., -23.8],
    [57.5, -17.4],
    [60.9, -12.],
    [63.9, -2.8],
    [64.5, 2.2],
    [64.5, 12.],
    [64.5, 23.],
    [64.4, 34.7],
];
/// The raised walk's middle: down the west side, along Queen Street and up the east side.
const WALKS: [[f32; 2]; 4] = [[-51.5, -26.], [-50.9, 87.2], [78.1, 85.8], [77.1, SEAM]];

/// What has come to the square by a stage.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Era {
    Opened,
    Archer,
    Peace,
    Rebuilt,
    Spirit,
}

pub(in super::super) fn draw(s: &mut Site) {
    let era = match s.phase {
        Some("archer") => Era::Archer,
        Some("peace-garden") => Era::Peace,
        Some("rebuilt") => Era::Rebuilt,
        Some("spirit-garden") => Era::Spirit,
        _ => Era::Opened,
    };
    on_plan(s, SQUARE_AT, |s| {
        paving(s);
        pool(s);
        arches(s);
        arm(s);
        ramp(s);
        walks(s);
        if era >= Era::Archer {
            works::archer(s, [-13.5, -19.9]);
        }
        works::pavilion(s, era >= Era::Rebuilt);
        gardens::lawns(s, era >= Era::Rebuilt, era >= Era::Spirit);
        if era == Era::Peace {
            gardens::old_peace_garden(s, [8., 4.]);
        }
        if era >= Era::Rebuilt {
            works::stage(s);
            gardens::peace_garden(s);
        }
        if era >= Era::Spirit {
            gardens::spirit_garden(s);
        }
    });
}

fn paving(s: &mut Site) {
    let [west, east] = PAVED;
    let [x0, x1, z0, z1] = POOL;
    let slabs = [
        [west, east, SEAM, z0],
        [west, x0, z0, z1],
        [x1, east, z0, z1],
        [west, east, z1, SOUTH],
    ];
    for slab in slabs {
        s.block(PAVING, plan(slab), 0., GROUND);
        if !s.full() {
            continue;
        }
        // The joints of its great slabs of concrete.
        let [x0, x1, z0, z1] = slab;
        let lines = |lo: f32, hi: f32| {
            let first = (lo / 9.).ceil() as i32;
            let last = (hi / 9.).floor() as i32;
            (first..=last).map(|k| 9. * k as f32)
        };
        let y = GROUND + 0.025;
        let across = lines(x0, x1).map(|x| [x - 0.12, x + 0.12, z0, z1]);
        let along = lines(z0, z1).map(|z| [x0, x1, z - 0.12, z + 0.12]);
        for [a, b, c, d] in across.chain(along) {
            let quad = [[a, c], [b, c], [b, d], [a, d]].map(|[x, z]| Vec3::new(x, y, z));
            face(s.m.part(JOINT), &quad, Vec3::Y);
        }
    }
}

fn pool(s: &mut Site) {
    let [x0, x1, z0, z1] = POOL;
    s.with_finish(Finish::Pond, |s| {
        s.block(WATER, plan(POOL), 0., 0.6);
    });
    for side in [
        [x0 - 0.35, x1 + 0.35, z0 - 0.35, z0 + 0.15],
        [x0 - 0.35, x1 + 0.35, z1 - 0.15, z1 + 0.35],
        [x0 - 0.35, x0 + 0.15, z0, z1],
        [x1 - 0.15, x1 + 0.35, z0, z1],
    ] {
        s.block(CONCRETE, plan(side), 0., 0.95);
    }
    if !s.full() {
        return;
    }
    let mut bench = |x: f32, z: f32, [l, w]: [f32; 2]| {
        s.block(CONCRETE, [x, z, l, w], GROUND, GROUND + 0.45);
    };
    for k in 0..8 {
        bench(0.5 + 6.6 * k as f32, 74.6, [2.4, 0.6]);
    }
    for k in 0..5 {
        bench(50.6, 44. + 6.5 * k as f32, [0.6, 2.4]);
        bench(75., 43. + 7.5 * k as f32, [0.6, 2.4]);
    }
}

/// Three concrete arches over the pool from bank to bank.
fn arches(s: &mut Site) {
    const MIDDLE: f32 = 56.35;
    const HALF: f32 = 16.5;
    const CROWN: f32 = 9.9;
    let n = s.steps(28, 16, 8);
    for x in [29., 37., 45.] {
        // Along the arch: where its middle line is, and how wide and deep it is there.
        let ring = |k: usize| {
            let t = 2. * k as f32 / n as f32 - 1.;
            let t = (t * PI / 2.).sin();
            let y = GROUND - 0.3 + (CROWN - GROUND) * (1. - t.abs().powf(2.3));
            let foot = t * t * t * t;
            let [w, d] = [0.55 + 0.25 * foot, 0.3 + 0.3 * foot];
            // Across the arch it is square to its own slope.
            let slope = -2.3 * t.signum() * t.abs().powf(1.3) * (CROWN - GROUND) / HALF;
            let up = Vec3::new(0., 1., -slope).normalize();
            let mid = Vec3::new(x, y, MIDDLE + HALF * t);
            [(-w, -d), (w, -d), (w, d), (-w, d)].map(|(a, b)| mid + Vec3::X * a + up * b)
        };
        for k in 0..n {
            let [a, b] = [ring(k), ring(k + 1)];
            let mid = (a[0] + a[2] + b[0] + b[2]) / 4.;
            for i in 0..4 {
                let j = (i + 1) % 4;
                let quad = [a[i], a[j], b[j], b[i]];
                let out = (quad[0] + quad[1] + quad[2] + quad[3]) / 4. - mid;
                face(s.m.part(CONCRETE), &quad, out);
            }
            let corners = a.iter().chain(&b);
            let lo = corners.clone().copied().fold(Vec3::MAX, Vec3::min);
            let hi = corners.copied().fold(Vec3::MIN, Vec3::max);
            s.m.collide((lo + hi) / 2., hi - lo);
        }
    }
}

/// The podium's south-east part, on its columns like the rest.
fn arm(s: &mut Site) {
    let line = points(&ARM);
    hall::deck(s, &line, &line);
    let glass = points(&[
        [63.2, SEAM],
        [63.2, -28.],
        [59., -33.],
        [54., -36.5],
        [47., SEAM],
    ]);
    hall::glass_hall(s, &glass);
    hall::columns(s, &beside(&line, 1.3), 8.);
}

/// A raised way along `line`, each point with its level: its deck between two solid sides.
fn raised(s: &mut Site, line: &[Vec2], level: &[f32], width: f32, sides: [f32; 2]) {
    let [left, right] = [-0.5, 0.5].map(|k| beside(line, k * width));
    let inner = [-0.5, 0.5].map(|k| beside(line, k * (width - 0.5)));
    for i in 0..line.len() - 1 {
        let [y, z] = [level[i], level[i + 1]];
        let deck = [
            (left[i], y),
            (left[i + 1], z),
            (right[i + 1], z),
            (right[i], y),
        ];
        face(s.m.part(PAVING), &deck.map(|(p, y)| point(p, y)), Vec3::Y);
        let under = deck.map(|(p, y)| point(p, (y + sides[0]).max(0.)));
        face(s.m.part(SHADED), &under, Vec3::NEG_Y);
        for (edge, lip, way) in [(&left, &inner[0], -1.), (&right, &inner[1], 1.)] {
            let out = point((line[i + 1] - line[i]).perp() * way, 0.);
            let up = |p: Vec2, y: f32, k: usize| point(p, (y + sides[k]).max(0.));
            let outside = [
                up(edge[i], y, 0),
                up(edge[i + 1], z, 0),
                up(edge[i + 1], z, 1),
                up(edge[i], y, 1),
            ];
            let inside = [
                point(lip[i], y),
                point(lip[i + 1], z),
                up(lip[i + 1], z, 1),
                up(lip[i], y, 1),
            ];
            let top = [outside[3], outside[2], inside[2], inside[3]];
            let part = s.m.part(CONCRETE);
            face(part, &outside, out);
            face(part, &inside, -out);
            face(part, &top, Vec3::Y);
        }
        // What is solid follows the bends in short boxes.
        let n = (line[i].distance(line[i + 1]) / 6.).ceil() as usize;
        for k in 0..n {
            let [a, b] = [k, k + 1].map(|k| k as f32 / n as f32);
            let ends = [&left, &right].map(|e| [e[i].lerp(e[i + 1], a), e[i].lerp(e[i + 1], b)]);
            let all = ends.concat();
            let lo = all.iter().copied().fold(Vec2::MAX, Vec2::min);
            let hi = all.iter().copied().fold(Vec2::MIN, Vec2::max);
            let top = y + (z - y) * (a + b) / 2.;
            let foot = (top + sides[0]).max(0.);
            s.m.collide(
                point((lo + hi) / 2., (foot + top) / 2.),
                point(hi - lo, (top - foot).max(0.2)),
            );
        }
    }
    for (i, next) in [(0, 1), (line.len() - 1, line.len() - 2)] {
        let out = point(line[i] - line[next], 0.);
        let [lo, hi] = [(level[i] + sides[0]).max(0.), level[i]];
        let end = [(left[i], lo), (right[i], lo), (right[i], hi), (left[i], hi)];
        face(s.m.part(SHADED), &end.map(|(p, y)| point(p, y)), out);
    }
}

/// The slow ramp that carried processions up to the podium's roof.
fn ramp(s: &mut Site) {
    let line = curve(&points(&RAMP), s.steps(3, 5, 12) as f32);
    let mut run = vec![0.];
    for leg in line.windows(2) {
        run.push(run[run.len() - 1] + leg[0].distance(leg[1]));
    }
    // Level as far as the podium's edge, then down at an even grade.
    let level_m = 12.;
    let long = run[run.len() - 1] - level_m;
    let level: Vec<f32> = run
        .iter()
        .map(|r| {
            let down = ((r - level_m) / long).clamp(0., 1.);
            PODIUM + 0.06 - (PODIUM + 0.03 - GROUND) * down
        })
        .collect();
    raised(s, &line, &level, 6.4, [-1.5, 1.]);
    let landing = [
        [12., SEAM],
        [33.1, SEAM],
        [36., -35.5],
        [22., -36.],
        [12., -38.],
    ];
    s.polygon(SHADED, &points(&landing), SOFFIT_UNDER, PODIUM);
    for (i, p) in line.iter().enumerate().skip(1) {
        let every = s.steps(4, 3, 2);
        if i % every == 0 && level[i] > 3.2 {
            s.roundel(WHITE, (*p).into(), &[(0.6, 0.), (0.6, level[i] - 1.4)]);
        }
    }
}
const SOFFIT_UNDER: f32 = 6.6;

fn walks(s: &mut Site) {
    let line = points(&WALKS);
    raised(s, &line, &[WALK; 4], 6., [-1.3, 1.]);
    for leg in line.windows(2) {
        let long = leg[0].distance(leg[1]);
        let way = (leg[1] - leg[0]) / long;
        let n = (long / 11.5).round() as usize;
        for k in 0..n {
            let p = leg[0] + way * (long * (k as f32 + 0.5) / n as f32);
            let across = way.perp() * 1.6;
            bar(s, SHADED, [p - across, p + across], 0.8, [0., WALK - 1.3]);
        }
    }
    // Across to the podium, and the stairs down into the square and off its north-west end.
    let over = points(&[[67., -35.], [74.4, -35.]]);
    raised(s, &over, &[PODIUM, WALK], 3., [-0.8, 1.]);
    for (top, foot, wide) in [
        ([-25.1, 84.1], [-25.1, 73.6], 3.),
        ([52.7, 83.2], [52.7, 73.6], 3.),
        ([-51.5, -26.], [-51.5, -37.6], 5.4),
    ] {
        flight(s, [top.into(), foot.into()], wide);
    }
}

/// Stairs from the walks down to the paving.
fn flight(s: &mut Site, [top, foot]: [Vec2; 2], wide: f32) {
    let n = s.steps(20, 10, 5);
    for k in 0..n {
        let [a, b] = [k, k + 1].map(|k| top.lerp(foot, k as f32 / n as f32));
        let y = WALK - (WALK - GROUND) * k as f32 / n as f32;
        bar(s, CONCRETE, [a, b], wide, [(y - 1.).max(0.), y]);
    }
}
