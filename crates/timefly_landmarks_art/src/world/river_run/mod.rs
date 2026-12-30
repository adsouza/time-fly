//! River Run Playground in Riverside Park (at West 83rd Street), as it is before its rebuilding:
//! the Hudson in small. A fountain in a round basin named for the Adirondack Mountains feeds a
//! winding runnel that crosses the playground to a round of paving with New York Harbor's shores
//! on it. Beyond lies the sand pit that G. Augustine Lynas sculpted in 1999 ([`sandpit`]).
//!
//! Laid out from the parks department's plan of what stands there today. Local `+x` points up the
//! river to the comfort station (north-north-east) and `+z` to Riverside Drive.
use super::climbing_fish::{chance, curved};
use super::*;
use timefly_geom::people::Skins;
use timefly_geom::swings::{Seat, Swing, Wardrobe};
use timefly_landmarks_kit::fountains::{Jet, Nozzle};

mod equipment;
mod sandpit;

/// The asphalt's height (m), and how far one patch of paving lies over another, clear of flicker.
const GROUND: f32 = 0.6;
const PATCH_M: f32 = 0.03;

const ASPHALT: Colour = [148, 147, 143];
const CONCRETE: Colour = [172, 168, 158];
const WET_CONCRETE: Colour = [118, 116, 104];
const LINE: Colour = [222, 220, 212];
const SETTS: [Colour; 2] = [[164, 160, 154], [138, 136, 134]];
const RIVER: Colour = [70, 84, 58];
const IRON: Colour = [40, 42, 44];
const SCHIST: Colour = [104, 104, 108];
const BRONZE: Colour = [122, 92, 54];
const RUBBER: Colour = [92, 74, 70];
const SLATS: Colour = [78, 62, 46];

pub fn build(s: &mut Site, id: &str) -> Option<()> {
    (id == "newyorkcity-river-run").then(|| playground(s))
}

/// A place read off the plan, in the pixels of its drawing, 9.52 of them to the metre.
fn plan([x, y]: [f32; 2]) -> Vec2 {
    Vec2::new((x - 998.) / 9.52 + 34.5, (y - 356.) / 9.52)
}

/// A closed line drawn round through places on the plan.
fn round(places: &[[f32; 2]], per_place: usize) -> Vec<Vec2> {
    let through: Vec<Vec2> = places.iter().map(|&p| plan(p)).collect();
    curved(&through, per_place)
}

/// The fountain's nozzle and its basin's radius; the harbour's middle and radius (m).
const SPRING: Vec2 = Vec2::new(22.4, 0.);
const BASIN_M: f32 = 3.34;
const HARBOR: Vec2 = Vec2::new(-17.9, -0.1);
const HARBOR_M: f32 = 3.31;

/// The middle of the river from the harbour up to the basin.
#[rustfmt::skip]
const COURSE: [[f32; 2]; 25] = [
    [-14.8, 0.74], [-13.2, 0.74], [-12.3, 0.25], [-10.9, -0.28], [-9.8, 0.15], [-8.6, -0.06],
    [-6.7, 0.40], [-5.5, 0.53], [-3.9, 0.15], [-2.1, 0.06], [-0.2, 0.56], [1.3, 1.33],
    [2.6, 1.49], [4.1, 1.73], [6.0, 2.01], [8.1, 1.70], [9.4, 2.41], [11.1, 3.03],
    [12.5, 2.57], [13.4, 1.33], [14.5, 0.96], [16.0, 1.11], [17.3, 0.40], [18.35, -0.59],
    [19.3, -0.90],
];
const RIVER_M: f32 = 0.93;

/// The river's middle and the way it runs at each step, smoothed.
fn course(per_place: usize) -> Vec<(Vec2, Vec2)> {
    let n = COURSE.len();
    let at = |i: usize| Vec2::from(COURSE[i.min(n - 1)]);
    let line: Vec<Vec2> = (0..=(n - 1) * per_place)
        .map(|k| {
            let (i, t) = (k / per_place, (k % per_place) as f32 / per_place as f32);
            let [a, b, c, d] = [at(i.saturating_sub(1)), at(i), at(i + 1), at(i + 2)];
            0.5 * (2. * b
                + (c - a) * t
                + (2. * a - 5. * b + 4. * c - d) * t * t
                + (3. * b - a - 3. * c + d) * t * t * t)
        })
        .collect();
    (0..line.len())
        .map(|k| {
            let way = line[(k + 1).min(line.len() - 1)] - line[k.saturating_sub(1)];
            (line[k], way.normalize_or(Vec2::X))
        })
        .collect()
}

fn playground(s: &mut Site) {
    paving(s);
    river(s);
    spring(s);
    harbor(s);
    sandpit::lay(s);
    equipment::lay(s);
    planting(s);
    furniture(s);
}

/// The way round just inside the fence, and the gap in it at the comfort station.
#[rustfmt::skip]
const EDGE: [[f32; 2]; 27] = [
    [966., 300.], [968., 225.], [985., 200.], [930., 170.], [850., 145.], [775., 131.],
    [700., 130.], [620., 141.], [545., 164.], [480., 194.], [425., 228.], [392., 272.],
    [376., 325.], [376., 385.], [388., 435.], [420., 480.], [475., 520.], [545., 549.],
    [625., 566.], [700., 573.], [780., 573.], [860., 561.], [930., 540.], [985., 515.],
    [985., 480.], [966., 440.], [966., 370.],
];

fn paving(s: &mut Site) {
    let edge = round(&EDGE, s.steps(3, 2, 1));
    s.polygon(ASPHALT, &edge, 0., GROUND);
    // Belts of granite setts under the trees.
    #[rustfmt::skip]
    let belts: [&[[f32; 2]]; 2] = [
        &[
            [475., 235.], [530., 205.], [600., 185.], [668., 177.], [760., 175.], [850., 190.],
            [945., 208.], [942., 230.], [850., 211.], [760., 196.], [668., 198.], [605., 206.],
            [545., 228.], [490., 260.],
        ],
        &[
            [455., 452.], [490., 482.], [560., 514.], [650., 537.], [760., 541.], [870., 529.],
            [965., 503.], [974., 484.], [958., 470.], [930., 486.], [860., 508.], [760., 520.],
            [660., 516.], [590., 502.], [520., 468.], [475., 438.],
        ],
    ];
    for belt in belts {
        let belt = round(belt, s.steps(3, 2, 1));
        patch(s, SETTS[0], &belt, 1);
    }
    // Rubber under the big climbers, the little ones' and the swings.
    #[rustfmt::skip]
    let mats: [&[[f32; 2]]; 3] = [
        &[
            [512., 262.], [548., 306.], [560., 298.], [574., 310.], [918., 318.], [918., 290.],
            [932., 288.], [932., 236.], [850., 220.], [760., 206.], [668., 206.], [595., 222.],
            [530., 250.],
        ],
        &[
            [485., 440.], [510., 412.], [546., 402.], [590., 425.], [597., 470.], [575., 488.],
            [520., 466.],
        ],
        &[[606., 416.], [822., 418.], [832., 506.], [720., 519.], [596., 500.]],
    ];
    for mat in mats {
        let mat: Vec<Vec2> = mat.iter().map(|&p| plan(p)).collect();
        patch(s, RUBBER, &mat, 1);
    }
}

/// A patch of ground of one colour, `layer` patches over the asphalt.
fn patch(s: &mut Site, c: Colour, outline: &[Vec2], layer: usize) {
    let y = GROUND + PATCH_M * layer as f32;
    prism(s.m.part(c), outline, GROUND - 0.1, y, false);
}

/// A thin sheet of water of one outline, `layer` patches over the asphalt.
fn water(s: &mut Site, outline: &[Vec2], layer: usize) {
    s.with_finish(Finish::Pond, |s| patch(s, RIVER, outline, layer));
}

fn circle(at: Vec2, r: f32, sides: usize) -> Vec<Vec2> {
    (0..sides).map(|k| at + radial(k, sides) * r).collect()
}

/// A line `wide` metres across painted or cut along `points`.
fn stripe(s: &mut Site, c: Colour, points: &[Vec2], wide: f32, layer: usize) {
    for pair in points.windows(2) {
        let side = (pair[1] - pair[0]).normalize_or_zero().perp() * 0.5 * wide;
        let ring = [
            pair[0] - side,
            pair[1] - side,
            pair[1] + side,
            pair[0] + side,
        ];
        patch(s, c, &ring, layer);
    }
}

fn river(s: &mut Site) {
    let line = course(s.steps(6, 3, 1));
    let half = |k: usize| {
        // It widens into the basin and out into the harbour.
        let from_end = k.min(line.len() - 1 - k) as f32 / line.len() as f32;
        RIVER_M * (0.5 + 0.35 * (1. - from_end / 0.03).max(0.))
    };
    let across = |k: usize, r: f32| {
        let (at, way) = line[k];
        [at - way.perp() * r, at + way.perp() * r]
    };
    for k in 0..line.len() - 1 {
        let quad = |wider: f32| {
            let ([a, b], [d, e]) = (
                across(k, half(k) + wider),
                across(k + 1, half(k + 1) + wider),
            );
            [a, d, e, b]
        };
        let (bank, bed) = (quad(0.22), quad(0.));
        patch(s, CONCRETE, &bank, 1);
        water(s, &bed, 2);
    }
    if !s.near() {
        return;
    }
    // Setts stand along both banks, some of them sunk.
    for side in [-1., 1.] {
        let mut gone = 0.;
        let mut n = 0;
        for k in 0..line.len() - 1 {
            let edge = |k: usize| {
                let (at, way) = line[k];
                at + way.perp() * side * (half(k) + 0.08)
            };
            let (a, b) = (edge(k), edge(k + 1));
            gone += a.distance(b);
            if gone < 0.27 {
                continue;
            }
            gone = 0.;
            n += 1;
            let way = (b - a).normalize_or(Vec2::X);
            let high = 0.075 + 0.035 * chance(n, 3);
            s.m.part(SETTS[n % 2]).cuboid(
                point(b, GROUND + 0.5 * high),
                Vec3::new(0.24, high, 0.15),
                Quat::from_rotation_y(-way.to_angle()),
            );
        }
    }
}

/// The round basin with its nozzle in the middle and the boulders about it.
fn spring(s: &mut Site) {
    #[rustfmt::skip]
    let apron: Vec<Vec2> = [
        [265., 125.], [310., 108.], [345., 118.], [362., 130.], [385., 122.], [430., 150.],
        [432., 185.], [460., 215.], [440., 250.], [410., 265.], [330., 278.], [300., 262.],
        [262., 265.], [243., 245.], [238., 222.], [232., 200.], [250., 175.], [258., 150.],
    ]
    .map(|[x, y]| plan([740. + x / 2.286, 270. + y / 2.286]))
    .to_vec();
    patch(s, CONCRETE, &apron, 1);
    let sides = s.steps(40, 24, 12);
    let rim = circle(SPRING, BASIN_M - 0.12, sides);
    water(s, &rim, 2);
    // The white kerb stops where the river leaves.
    let arc: Vec<Vec2> = (0..=36)
        .map(|k| SPRING + Vec2::from_angle(-2.75 + 5.6 * k as f32 / 36.) * BASIN_M)
        .collect();
    stripe(s, LINE, &arc, 0.16, 3);
    for (i, ([x, y], r)) in [
        ([-16.5, 2.4], 0.55),
        ([-14.1, 4.3], 0.75),
        ([-11.7, 4.2], 0.6),
        ([-11.9, -4.3], 0.6),
        ([-7.8, -3.6], 0.65),
        ([-13.4, -4.4], 0.45),
    ]
    .into_iter()
    .enumerate()
    {
        let at = Vec2::new(x + 34.5, -y);
        s.boulder(SCHIST, at, r, GROUND + r * (0.75 + 0.3 * chance(i, 5)));
    }
    let top = GROUND + 0.36;
    s.turn(
        IRON,
        SPRING.into(),
        &[
            (0.13, GROUND),
            (0.13, top - 0.12),
            (0.2, top - 0.1),
            (0.2, top - 0.02),
            (0.12, top),
        ],
    );
    let rings = [(0.12, 8), (0.36, 12), (0.6, 16), (0.82, 20), (1., 24)];
    s.m.jets
        .extend(rings.iter().enumerate().flat_map(|(i, &(order, n))| {
            (0..n).map(move |k| {
                let turned = (k as f32 + 0.5 * (i % 2) as f32) / n as f32;
                let sways = Vec2::from_angle(TAU * turned);
                Jet {
                    foot: point(SPRING + sways * 0.1 * order, top),
                    nozzle: Nozzle::Fan,
                    order,
                    sways,
                }
            })
        }));
}

/// The river's mouth: the shores of New York Harbor in a round of paving, north to the river.
fn harbor(s: &mut Site) {
    let zoomed = |[x, y]: [f32; 2]| plan([290. + x / 2.289, 280. + y / 2.289]);
    patch(
        s,
        WET_CONCRETE,
        &circle(HARBOR, HARBOR_M, s.steps(40, 24, 12)),
        1,
    );
    let mut kerb = circle(HARBOR, HARBOR_M, 40);
    kerb.push(kerb[0]);
    stripe(s, LINE, &kerb, 0.13, 2);
    #[rustfmt::skip]
    let jersey = [
        [466., 128.], [470., 146.], [480., 158.], [491., 151.], [502., 163.], [512., 178.],
        [520., 192.],
    ].map(zoomed);
    #[rustfmt::skip]
    let brooklyn = [
        [521., 210.], [512., 221.], [498., 216.], [482., 206.], [464., 203.], [450., 190.],
        [438., 178.], [424., 176.], [416., 184.],
    ].map(zoomed);
    // The sea lies between the shores, out to the kerb.
    let sea: Vec<Vec2> = [430., 455.]
        .into_iter()
        .zip([142., 129.])
        .map(|(x, y)| zoomed([x, y]))
        .collect();
    let bay: Vec<Vec2> = [&sea[1..], &jersey, &brooklyn, &sea[..1]].concat();
    water(s, &bay, 2);
    stripe(s, LINE, &jersey, 0.05, 3);
    stripe(s, LINE, &brooklyn, 0.05, 3);
    // Governors Island and Liberty Island, and the drain.
    for ([x, y], r) in [([499., 205.], 0.2), ([489., 176.], 0.12)] {
        patch(s, WET_CONCRETE, &circle(zoomed([x, y]), r, 8), 3);
    }
    let drain = zoomed([506., 193.]);
    patch(s, IRON, &circle(drain, 0.33, 16), 3);
    stripe(
        s,
        SETTS[1],
        &[drain - Vec2::X * 0.2, drain + Vec2::X * 0.2],
        0.04,
        4,
    );
}

fn planting(s: &mut Site) {
    #[rustfmt::skip]
    let trees = [
        [495., 245.], [580., 204.], [668., 186.], [853., 200.], [937., 222.], [656., 304.],
        [780., 308.], [653., 408.], [777., 412.], [490., 468.], [575., 505.], [668., 527.],
        [762., 530.], [855., 516.],
    ];
    for (i, place) in trees.into_iter().enumerate() {
        let high = [8.5, 6.][usize::from((5..9).contains(&i))] + 1.6 * chance(i, 40);
        let at = plan(place);
        s.tree(at, GROUND, high);
        patch(s, [96, 84, 62], &circle(at, 0.8, 8), 2);
        s.m.collide(point(at, GROUND + 1.5), Vec3::new(0.7, 3., 0.7));
    }
}

/// A slatted bench on iron legs, its back to `-ahead`.
fn bench(s: &mut Site, at: Vec2, ahead: Vec2) {
    let turn = Quat::from_rotation_y(-ahead.perp().to_angle());
    let long = 2.4;
    let base = point(at, GROUND);
    let part = s.m.part(SLATS);
    for (y, z, size) in [
        (0.44, 0.12, [long, 0.04, 0.2]),
        (0.44, -0.12, [long, 0.04, 0.2]),
        (0.66, -0.27, [long, 0.12, 0.04]),
        (0.84, -0.3, [long, 0.12, 0.04]),
    ] {
        let off = ahead * z;
        part.cuboid(base + point(off, y), size.into(), turn);
    }
    let along = ahead.perp();
    for x in [-1., 0., 1.] {
        let foot = along * x;
        let iron = s.m.part(IRON);
        iron.cuboid(base + point(foot, 0.22), Vec3::new(0.05, 0.44, 0.46), turn);
        iron.cuboid(
            base + point(foot - ahead * 0.26, 0.66),
            Vec3::new(0.05, 0.46, 0.05),
            turn,
        );
    }
    let span = (along.abs() * long) + ahead.abs() * 0.5;
    s.m.collide(base + Vec3::Y * 0.4, Vec3::new(span.x, 0.8, span.y));
}

/// A steel picket fence along `points`, `high` metres up.
fn fence(s: &mut Site, points: &[Vec2], high: f32) {
    let top = GROUND + high;
    for pair in points.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let (long, mid) = (a.distance(b), (a + b) / 2.);
        for y in [GROUND + 0.12, top - 0.04] {
            s.rod(IRON, point(a, y), point(b, y), 0.022);
        }
        let every = if s.near() { 0.24 } else { 1.8 };
        let n = (long / every).ceil().max(1.) as usize;
        for k in 0..n {
            let at = a.lerp(b, k as f32 / n as f32);
            s.rod(IRON, point(at, GROUND), point(at, top), 0.012);
        }
        s.rod(IRON, point(a, GROUND), point(a, top + 0.06), 0.035);
        let span = (b - a).abs() + Vec2::splat(0.08);
        // Slanting lengths are left open: a box round one would fill its corner.
        if span.min_element() < 0.5 {
            s.m.collide(
                point(mid, GROUND + high / 2.),
                Vec3::new(span.x, high, span.y),
            );
        }
    }
}

fn furniture(s: &mut Site) {
    // Benches in rows, each row facing the middle of the playground.
    #[rustfmt::skip]
    let benches: [([f32; 2], [f32; 2]); 25] = [
        ([605., 152.], [0.15, 1.]), ([642., 147.], [0.1, 1.]), ([684., 141.], [0., 1.]),
        ([712., 140.], [0., 1.]), ([742., 140.], [0., 1.]), ([770., 141.], [0., 1.]),
        ([862., 230.], [0., -1.]), ([890., 230.], [0., -1.]),
        ([624., 319.], [0., 1.]), ([688., 321.], [0., 1.]), ([748., 322.], [0., 1.]),
        ([813., 323.], [0., 1.]), ([620., 405.], [0., -1.]), ([686., 405.], [0., -1.]),
        ([746., 406.], [0., -1.]), ([808., 407.], [0., -1.]), ([386., 300.], [1., 0.1]),
        ([385., 330.], [1., 0.]), ([385., 361.], [1., 0.]), ([388., 392.], [1., -0.1]),
        ([612., 552.], [-0.1, -1.]), ([650., 557.], [-0.1, -1.]), ([690., 561.], [0., -1.]),
        ([790., 562.], [0., -1.]), ([830., 556.], [0.1, -1.]),
    ];
    for (at, ahead) in benches {
        bench(s, plan(at), Vec2::from(ahead).normalize());
    }
    // The fence, open before the comfort station.
    let mut edge = round(&EDGE, 1);
    edge.rotate_left(2);
    edge.truncate(EDGE.len() - 4);
    fence(s, &edge, 1.1);
    for place in [[535., 221.], [890., 206.], [530., 491.], [907., 501.]] {
        let at = plan(place);
        let top = GROUND + 4.;
        s.post(
            IRON,
            at,
            &[
                (0.18, GROUND),
                (0.12, GROUND + 0.7),
                (0.06, GROUND + 0.9),
                (0.05, top),
            ],
            8,
        );
        s.post(
            [226, 222, 200],
            at,
            &[(0.1, top), (0.2, top + 0.25), (0., top + 0.55)],
            8,
        );
        s.m.collide(point(at, GROUND + 2.2), Vec3::new(0.3, 4.4, 0.3));
    }
    // The bronze arrow in the paving that points north.
    let at = plan([714., 353.]);
    let mut ring = circle(at, 0.95, 24);
    ring.push(ring[0]);
    stripe(s, BRONZE, &ring, 0.09, 1);
    let north = Vec2::from_angle(-(17.5_f32.to_radians()));
    let head = [
        at + north * 0.85,
        at + north.perp() * 0.28 - north * 0.5,
        at - north * 0.25,
        at - north.perp() * 0.28 - north * 0.5,
    ];
    for half in [[head[0], head[1], head[2]], [head[0], head[2], head[3]]] {
        patch(s, BRONZE, &half, 1);
    }
    flag(s, Vec2::new(4.95, 4.58));
}

/// The flagpole of 1997.
fn flag(s: &mut Site, at: Vec2) {
    let top = GROUND + POLE_M;
    s.beam([206, 208, 208], point(at, GROUND), point(at, top), 0.06);
    let [long, high] = [2.3, 1.3];
    let stripe = high / 7.;
    let mut cloth = |c: Colour, x: [f32; 2], y: [f32; 2]| {
        // It hangs a little, and waves.
        let at = |x: f32, y: f32| {
            let wave = 0.09 * (x * 4.).sin() * x / long;
            point(at, top - 0.1) + Vec3::new(x + 0.06, -y - 0.12 * x, wave)
        };
        let n = 6;
        for k in 0..n {
            let [a, b] = [k, k + 1].map(|k| x[0] + (x[1] - x[0]) * k as f32 / n as f32);
            let quad = [at(a, y[0]), at(b, y[0]), at(b, y[1]), at(a, y[1])];
            s.m.part(c)
                .add(&quad, &[[0, 1, 2], [0, 2, 3], [2, 1, 0], [3, 2, 0]]);
        }
    };
    const BLUE: Colour = [44, 58, 110];
    cloth(BLUE, [0., 0.95], [0., 4. * stripe]);
    for k in 0..7 {
        let from = if k < 4 { 0.95 } else { 0. };
        let c = if k % 2 == 0 {
            [186, 44, 52]
        } else {
            [232, 230, 224]
        };
        cloth(
            c,
            [from, long],
            [k as f32 * stripe, (k + 1) as f32 * stripe],
        );
    }
}

/// How high (m) the flagpole stands.
const POLE_M: f32 = 9.8;

#[cfg(test)]
mod tests;
