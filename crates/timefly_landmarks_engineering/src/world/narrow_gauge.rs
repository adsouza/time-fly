//! Two places on India's mountain railways: the Batasia Loop below Darjeeling, where the line
//! climbs over itself, and the arched bridge at Kanoh on the way up to Shimla.
use super::maya::Plan;
use super::*;

const IRON: Colour = [62, 64, 68];

const STONEWORK: Colour = [166, 150, 128];
const BALLAST: Colour = [124, 116, 108];
/// Rough hill grass on the banks.
const BANK: Colour = [88, 112, 60];
const GRANITE: Colour = [188, 182, 174];
const BRONZE: Colour = [92, 78, 58];
const PETALS: [Colour; 3] = [[204, 62, 74], [232, 184, 66], [186, 96, 168]];

const LOOP: Plan = Plan {
    mid: Vec2::new(7., -7.),
    yaw: 90.,
};
/// The line on the survey, from the Darjeeling side: once round outside, then again inside.
const LINE: [[f32; 2]; 43] = [
    [84., 24.],
    [66., 13.],
    [49., 9.],
    [31., 13.],
    [2., 32.],
    [-10., 39.],
    [-21., 41.],
    [-34., 38.],
    [-46., 29.],
    [-53., 19.],
    [-60., 2.],
    [-58., -13.],
    [-53., -26.],
    [-41., -36.],
    [-29., -40.],
    [-10., -44.],
    [17., -47.],
    [32., -48.],
    [42., -48.],
    [53., -38.],
    [56., -32.],
    [58., -25.],
    [57., -20.],
    [53., -9.],
    [44., -1.],
    [34., 2.],
    [22., 6.],
    [10., 13.],
    [-2., 22.],
    [-12., 25.],
    [-23., 21.],
    [-32., 16.],
    [-38., 7.],
    [-40., -3.],
    [-37., -11.],
    [-33., -17.],
    [-26., -22.],
    [-16., -25.],
    [2., -25.],
    [17., -27.],
    [30., -32.],
    [43., -39.],
    [55., -51.],
];
/// How far the line rises for each metre along, and how high it starts.
const CLIMB: f32 = 0.0245;
const START: f32 = 0.9;
/// The garden inside the loop.
const LEVEL: f32 = 6.4;

pub(super) fn batasia(s: &mut Site) {
    let flat = LINE.map(|q| LOOP.at(q[0], q[1]));
    let mut run = START;
    let mut line = vec![point(flat[0], run)];
    for w in flat.windows(2) {
        run += CLIMB * w[0].distance(w[1]);
        line.push(point(w[1], run));
    }
    let last = line.len() - 1;
    // Across the line at each bend, halfway between the stretches that meet there.
    let across: Vec<_> = (0..=last)
        .map(|i| {
            (flat[(i + 1).min(last)] - flat[i.saturating_sub(1)])
                .normalize()
                .perp()
        })
        .collect();
    for i in 0..last {
        if i + 1 == last {
            over(s, line[i], line[i + 1]);
        } else {
            bank(s, [line[i], line[i + 1]], [across[i], across[i + 1]]);
        }
        rails(s, line[i], line[i + 1], 0.61);
    }
    garden(s, s.phase == Some("now"));
}

/// A stretch of the line on its bank of earth, `side` being across it at each end.
fn bank(s: &mut Site, [a, b]: [Vec3; 2], side: [Vec2; 2]) {
    let foot = |p: Vec3, v: Vec2, k: f32| point(p.xz() + v * k * (1.7 + 1.1 * p.y), 0.);
    let lip = |p: Vec3, v: Vec2, k: f32| p + point(v, 0.) * k * 1.7;
    let [u, v] = side;
    let way = (b.xz() - a.xz()).normalize();
    for k in [-1., 1.] {
        let quad = [foot(a, u, k), foot(b, v, k), lip(b, v, k), lip(a, u, k)];
        face(s.m.part(BANK), &quad, point(way.perp() * k, 0.8));
    }
    let top = [lip(a, u, -1.), lip(b, v, -1.), lip(b, v, 1.), lip(a, u, 1.)];
    face(s.m.part(BALLAST), &top, Vec3::Y);
    for (p, v, out) in [(a, u, -way), (b, v, way)] {
        let end = [
            foot(p, v, -1.),
            foot(p, v, 1.),
            lip(p, v, 1.),
            lip(p, v, -1.),
        ];
        face(s.m.part(BANK), &end, point(out, 0.));
    }
    let n = (a.distance(b) / 5.).ceil().max(1.) as usize;
    let long = way.abs() * (a.distance(b) / n as f32);
    let wide = way.perp().abs();
    for i in 0..n {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
        for (share, w) in [(1., 3.4), (0.5, 3.4 + 1.1 * p.y)] {
            let size = long + wide * w;
            let y = share * p.y;
            s.m.collide(p.with_y(0.5 * y), Vec3::new(size.x, y, size.y));
        }
    }
}

/// The two rails, `gauge` apart, and the sleepers under them.
fn rails(s: &mut Site, a: Vec3, b: Vec3, gauge: f32) {
    let side = point((b.xz() - a.xz()).normalize().perp(), 0.);
    for k in [-0.5, 0.5] {
        let off = side * k * gauge + Vec3::Y * 0.2;
        s.rod(IRON, a + off, b + off, 0.07);
    }
    let n = if s.full() {
        (a.distance(b) / 1.6) as usize
    } else {
        0
    };
    for i in 0..n {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32) + Vec3::Y * 0.09;
        s.rod(TIMBER, p - side * gauge, p + side * gauge, 0.09);
    }
}

/// The short bridge where the upper line crosses the lower.
fn over(s: &mut Site, a: Vec3, b: Vec3) {
    let (p, q) = (a.xz(), b.xz());
    let way = (q - p).normalize();
    for end in [p + way * 0.1, q - way * 0.3] {
        let [m, n] = [end - way.perp() * 2.3, end + way.perp() * 2.3];
        s.strip(STONEWORK, [m, n], [0., a.y - 0.5], 2.2);
    }
    // Beyond it the line runs on along the hill.
    let hill = q + way * 6.;
    s.taper(BANK, [hill.x, hill.y, 26., 24.], 0., a.y - 0.1, [13., 12.]);
    rails(s, b, b + point(way * 8.6, 0.), 0.61);
    let y = [a.y - 0.6, a.y];
    s.strip(IRON, [p, q], y, 3.);
    for k in [-1.4, 1.4] {
        let off = way.perp() * k;
        s.strip(IRON, [p + off, q + off], [a.y, a.y + 0.9], 0.12);
    }
}

/// The hill inside the loop, a garden round the memorial to the Gorkha soldiers.
fn garden(s: &mut Site, now: bool) {
    let inner = [
        [48., -8.],
        [32., -2.],
        [18., 2.],
        [6., 9.],
        [-4., 17.],
        [-13., 20.],
        [-22., 16.],
        [-29., 10.],
        [-33., 4.],
        [-34., -4.],
        [-30., -11.],
        [-24., -17.],
        [-14., -20.],
        [4., -20.],
        [20., -22.],
        [34., -27.],
        [47., -33.],
        [51., -26.],
    ];
    let line: Vec<_> = inner.iter().map(|q| LOOP.at(q[0], q[1])).collect();
    s.polygon(BANK, &line, 0., LEVEL);
    let q = LOOP.at(4., -6.);
    let trees = if now { 9 } else { 14 };
    for i in 0..trees {
        let way = radial(i, trees);
        let p = q + way * Vec2::new(24. + 6. * spread(i), 9.);
        let e = LOOP.mid + Vec2::new(p.x, -p.y);
        if e.distance(Vec2::new(4., -6.)) > 11. {
            // Tall dark cedars of the hills.
            let h = if i == 0 { 13. } else { 7. + 5. * spread(i * 3) };
            let line = [
                (0.26 * h, LEVEL + 0.12 * h),
                (0.16 * h, LEVEL + 0.55 * h),
                (0., LEVEL + h),
            ];
            s.post([62, 88, 62], p, &line, s.steps(9, 6, 5));
            s.post(TIMBER, p, &[(0.2, LEVEL), (0.2, LEVEL + 0.14 * h)], 5);
        }
    }
    if !now {
        return;
    }
    for (i, r) in [(0, 9.6), (1, 7.8)] {
        let c = if i == 0 { STONEWORK } else { GRANITE };
        let y = LEVEL + 0.35 * (i as f32 + 1.);
        s.post(c, q, &[(r, LEVEL), (r, y)], s.steps(28, 14, 8));
    }
    let base = LEVEL + 0.7;
    let beds = s.steps(24, 12, 0);
    for i in 0..beds {
        let p = q + radial(i, beds) * 13.;
        s.block(PETALS[i % 3], [p.x, p.y, 1.8, 1.8], LEVEL, LEVEL + 0.5);
    }
    // A three-sided stone, nine metres tall, and a soldier with his head bowed.
    let side = |r: f32| (0..3).map(|i| q + radial(i, 3) * r).collect::<Vec<_>>();
    s.polygon(GRANITE, &side(2.6), base, base + 1.4);
    let (low, high) = (side(1.5), side(0.7));
    for i in 0..3 {
        let j = (i + 1) % 3;
        let [lo, hi] = [base + 1.4, base + 9.1];
        let quad = [
            point(low[i], lo),
            point(low[j], lo),
            point(high[j], hi),
            point(high[i], hi),
        ];
        let out = 0.5 * (low[i] + low[j]) - q;
        face(s.m.part(GRANITE), &quad, point(out, 0.));
    }
    let top: Vec<_> = high.iter().map(|p| point(*p, base + 9.1)).collect();
    face(s.m.part(GRANITE), &top, Vec3::Y);
    s.m.collide(point(q, base + 5.2), Vec3::new(1.8, 7.8, 1.8));
    let man = Vec2::new(q.x, q.y + 4.6);
    s.block(GRANITE, [man.x, man.y, 1.6, 1.6], base, base + 1.4);
    s.figure(BRONZE, man, base + 1.4, 2.7);
    let hand = point(man, base + 3.);
    s.rod(
        BRONZE,
        hand + Vec3::new(0.5, 0.4, 0.2),
        hand + Vec3::new(0.5, -1.6, 0.4),
        0.06,
    );
}

/// How far out the bridge's curve is struck from, and its spans.
const BEND: f32 = 62.;
const SPAN: f32 = 4.8;
/// Its four rows of arches from the bottom, thirty-four in all.
const ROWS: [usize; 4] = [5, 8, 10, 11];
const TIER: f32 = 5.5;

/// A place `u` metres along the bridge, and the way it runs there.
fn on_bend(u: f32) -> (Vec2, f32) {
    let a = u / BEND;
    (Vec2::new(BEND * a.sin(), BEND * (1. - a.cos()) - 2.8), a)
}

pub(super) fn kanoh(s: &mut Site) {
    for (i, &n) in ROWS.iter().enumerate() {
        let lo = TIER * i as f32;
        let deep = 3.7 - 0.4 * i as f32;
        for k in 0..n {
            let (p, a) = on_bend(SPAN * (k as f32 - 0.5 * (n - 1) as f32));
            s.placed(p, a, |s| {
                let size = [3.7, lo + 4.5, lo + TIER];
                s.bay(
                    STONEWORK,
                    Vec2::ZERO,
                    lo,
                    size,
                    [SPAN - 3.7 + 0.06, deep],
                    false,
                );
                if s.near() {
                    let y = lo + TIER;
                    s.block(BRICK, [0., 0., SPAN, deep + 0.3], y - 0.2, y + 0.06);
                }
            });
        }
        // The hillside takes over where the row of arches stops.
        let rest = 0.5 * SPAN * (ROWS[3] - n) as f32;
        for side in [-1., 1.] {
            if rest > 0. {
                let u = side * (0.5 * SPAN * n as f32 + 0.5 * rest);
                let (p, a) = on_bend(u);
                s.placed(p, a, |s| {
                    s.block(STONEWORK, [0., 0., rest, deep], lo, lo + TIER)
                });
                s.placed(p, a, |s| {
                    let long = rest + 0.3;
                    s.taper(EARTH, [0., 0., long, 9.6], 0., lo + 4.2, [long, deep + 0.4]);
                });
            }
        }
    }
    let deck = TIER * 4.;
    let n = s.steps(22, 11, 6);
    let half = 0.5 * SPAN * ROWS[3] as f32;
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| on_bend(half * (2. * k as f32 / n as f32 - 1.)).0);
        let side = (b - a).normalize().perp();
        s.strip(STONEWORK, [a, b], [deck, deck + 0.3], 3.1);
        for k in [-1.4, 1.4] {
            s.strip(
                BRICK,
                [a + side * k, b + side * k],
                [deck + 0.3, deck + 1.],
                0.3,
            );
        }
        rails(s, point(a, deck + 0.3), point(b, deck + 0.3), 0.762);
    }
}

/// The mapped railways that these models lay their own rails for, as [`super::super::replaces_track`]
/// knows them: the loop, the bridge at Kanoh, and a rougher tracing of both lines from another map.
pub(in crate::world) const TRACKS: [[[i32; 2]; 2]; 51] = [
    [[7711552, 3099069], [7711766, 3099176]],
    [[7711737, 3099173], [7711783, 3099172]],
    [[7711741, 3099209], [7711804, 3099159]],
    [[7711766, 3099176], [7712002, 3099051]],
    [[8824650, 2701672], [8824651, 2701658]],
    [[8824650, 2701672], [8824656, 2701687]],
    [[8824651, 2701658], [8824657, 2701647]],
    [[8824656, 2701687], [8824664, 2701696]],
    [[8824657, 2701647], [8824669, 2701638]],
    [[8824664, 2701696], [8824676, 2701704]],
    [[8824669, 2701638], [8824681, 2701634]],
    [[8824670, 2701667], [8824672, 2701660]],
    [[8824670, 2701667], [8824672, 2701677]],
    [[8824672, 2701660], [8824676, 2701655]],
    [[8824672, 2701677], [8824678, 2701685]],
    [[8824676, 2701655], [8824684, 2701650]],
    [[8824676, 2701704], [8824689, 2701707]],
    [[8824678, 2701685], [8824686, 2701689]],
    [[8824681, 2701634], [8824700, 2701630]],
    [[8824684, 2701650], [8824694, 2701648]],
    [[8824686, 2701689], [8824698, 2701692]],
    [[8824689, 2701707], [8824699, 2701705]],
    [[8824694, 2701648], [8824713, 2701647]],
    [[8824698, 2701692], [8824708, 2701690]],
    [[8824699, 2701705], [8824712, 2701699]],
    [[8824700, 2701630], [8824727, 2701628]],
    [[8824708, 2701690], [8824720, 2701682]],
    [[8824712, 2701699], [8824742, 2701682]],
    [[8824713, 2701647], [8824727, 2701646]],
    [[8824720, 2701682], [8824732, 2701675]],
    [[8824727, 2701628], [8824743, 2701627]],
    [[8824727, 2701646], [8824740, 2701642]],
    [[8824732, 2701675], [8824745, 2701671]],
    [[8824740, 2701642], [8824754, 2701635]],
    [[8824742, 2701682], [8824760, 2701678]],
    [[8824743, 2701627], [8824752, 2701627]],
    [[8824745, 2701671], [8824754, 2701669]],
    [[8824752, 2701627], [8824763, 2701636]],
    [[8824754, 2701635], [8824764, 2701626]],
    [[8824754, 2701635], [8824795, 2701691]],
    [[8824754, 2701669], [8824764, 2701662]],
    [[8824760, 2701678], [8824777, 2701682]],
    [[8824763, 2701636], [8824767, 2701641]],
    [[8824764, 2701626], [8824774, 2701615]],
    [[8824764, 2701662], [8824768, 2701652]],
    [[8824767, 2701641], [8824769, 2701648]],
    [[8824768, 2701652], [8824769, 2701648]],
    [[8824774, 2701615], [8825027, 2701534]],
    [[8824777, 2701682], [8824787, 2701687]],
    [[8824787, 2701687], [8824795, 2701691]],
    [[8824795, 2701691], [8825017, 2701884]],
];
