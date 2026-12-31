//! What is green on the roof, and what children play on: the lawns, the trees that grow in a few
//! feet of soil, the vegetable garden, the greenhouse, the pools' deck, the playgrounds, the loop
//! where the bus turns and the amphitheatre by the water.
use super::*;
use timefly_geom::people::Skins;
use timefly_geom::swings::{Seat, Swing, Wardrobe};

const LAWN: Colour = [96, 134, 72];
const BEDS: Colour = [116, 92, 66];
const CROPS: Colour = [92, 142, 66];
const ROAD: Colour = [126, 124, 122];
const RUBBER: Colour = [96, 112, 120];
const LEAVES: [Colour; 4] = [[74, 108, 52], [88, 122, 60], [64, 98, 54], [104, 128, 62]];
const TRUNK: Colour = [104, 82, 62];
const GLASS: Colour = [150, 190, 196];
const PLAY: [Colour; 4] = [[222, 72, 58], [244, 196, 60], [62, 128, 196], [86, 166, 96]];
const STEEL: Colour = [150, 156, 160];

const POOL: ny_pools::RoofPool = ny_pools::RoofPool {
    deck: [-146., -124., -88., -44.],
    swim: [-140.5, -126.5, -86., -62.],
    lanes: 6,
    wade: ([-144., -132., -57., -46.], 3.),
};

/// The outline of the pools' deck, for which the roof leaves a hole.
pub(super) fn pool_deck() -> Vec<Vec2> {
    let [x0, x1, z0, z1] = POOL.deck;
    [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
        .map(Vec2::from)
        .into()
}

/// The lawns, `[x0, x1, z0, z1]`.
const LAWNS: [[f32; 4]; 16] = [
    [-206., -190., -92., 12.],
    [-206., -166., 32., 80.],
    [-166., -146., -90., -46.],
    [-188., -168., -90., -36.],
    [-52., -36., -96., -38.],
    [-36., 12., -58., -22.],
    [-2., 12., -96., -60.],
    [22., 60., 4., 32.],
    [80., 118., -66., -10.],
    [124., 226., -70., 6.],
    [120., 190., 6., 40.],
    [78., 118., 52., 84.],
    [78., 226., 94., 108.],
    [212., 246., 78., 112.],
    [238., 262., 48., 78.],
    [272., 292., 82., 124.],
];

/// The walks across them, from one end to the other with their width.
const WALKS: [([[f32; 2]; 2], f32); 13] = [
    ([[76., -84.], [186., 44.]], 6.),
    ([[120., -26.], [152., -68.]], 3.5),
    ([[196., 24.], [230., -14.]], 3.5),
    ([[136., 0.], [146., -52.]], 3.),
    ([[146., -52.], [198., -56.]], 3.),
    ([[198., -56.], [212., -24.]], 3.),
    ([[212., -24.], [190., 2.]], 3.),
    ([[190., 2.], [164., -14.]], 3.),
    ([[164., -14.], [136., -26.]], 3.),
    ([[-192., -80.], [-196., -14.]], 3.),
    ([[74., 38.], [112., 84.]], 3.),
    ([[-208., -34.], [-14., -34.]], 5.),
    ([[-14., -34.], [18., -2.]], 5.),
];

/// The woods: where they stand and how far apart their trees are.
const WOODS: [([f32; 4], f32); 19] = [
    ([-206., -190., -92., 12.], 8.),
    ([-206., -168., 58., 80.], 8.),
    ([-190., -168., -90., -38.], 9.),
    ([-184., -36., -31., -28.], 9.),
    ([-50., -36., -96., -38.], 8.),
    ([-30., 12., -56., -24.], 8.),
    ([0., 12., -96., -60.], 8.),
    ([24., 58., 5., 7.], 7.),
    ([24., 58., 29., 31.], 7.),
    ([82., 116., -62., -12.], 9.),
    ([124., 226., -70., 6.], 9.),
    ([122., 188., 8., 38.], 10.),
    ([80., 116., 54., 82.], 9.),
    ([80., 226., 95., 107.], 9.),
    ([214., 244., 80., 110.], 9.),
    ([240., 261., 50., 76.], 8.),
    ([273., 291., 84., 122.], 8.),
    ([-160., 14., 81.5, 84.], 9.),
    ([-306., -300., -96., -20.], 11.),
];

/// Where no tree may stand: halls, lawns kept open, the ways of the bus and the carousel.
const CLEAR: [[f32; 4]; 7] = [
    [-126., -50., -90., -36.],
    [18., 78., -58., -4.],
    [160., 202., -54., -16.],
    [196., 226., 0., 52.],
    [74., 122., -10., 52.],
    [-36., 0., -98., -66.],
    [-82., 10., 62., 87.],
];

/// The road from the bridge at 145th Street and the loop where the bus turns.
const DRIVE: [[f32; 2]; 5] = [
    [264., 129.5],
    [250., 104.],
    [232., 86.],
    [210., 68.],
    [190., 57.],
];
const LOOP: ([f32; 2], [f32; 2]) = ([159., 73.], [27., 17.]);
const ISLAND: [f32; 2] = [19., 9.5];

pub(super) fn draw(s: &mut Site) {
    let y = LAWN_M + 0.08;
    for lawn in LAWNS {
        mat(s, LAWN, lawn, y);
    }
    if s.near() {
        for (way, w) in WALKS {
            line(s, PAVING, way, w, y + 0.03);
        }
    }
    drive(s);
    ny_pools::on_roof(s, &POOL, LAWN_M + 0.1);
    vegetables(s);
    greenhouse(s);
    playground(s, [-14., -80.], 12.5, LAWN_M);
    playground(s, [-269., 42.], 9., COURTS_M);
    amphitheatre(s);
    woods(s);
    swift_tower(s);
}

fn drive(s: &mut Site) {
    let y = LAWN_M + 0.12;
    let (at, half) = LOOP;
    let n = s.steps(24, 14, 8);
    sheet(s, ROAD, &oval(at, half, n), y);
    let island = oval(at, ISLAND, n);
    s.polygon(CONCRETE, &island, LAWN_M, LAWN_M + 0.3);
    sheet(s, LAWN, &island, LAWN_M + 0.34);
    for (i, way) in DRIVE.windows(2).enumerate() {
        line(s, ROAD, [way[0], way[1]], 9., y + 0.01 * (i + 1) as f32);
        sheet(s, ROAD, &oval(way[1], [4.5, 4.5], 10), y + 0.005);
    }
}

/// Rows of vegetables, for which the park is soil enough.
fn vegetables(s: &mut Site) {
    let [x0, x1, z0, z1] = [-157., -69., 66., 81.];
    let top = LAWN_M + 0.5;
    s.block(
        BEDS,
        [0.5 * (x0 + x1), 0.5 * (z0 + z1), x1 - x0, z1 - z0],
        LAWN_M,
        top,
    );
    let n = s.steps(26, 13, 0);
    for i in 0..n {
        let x = x0 + (x1 - x0) * (i as f32 + 0.5) / n as f32;
        let high = 0.3 + 0.5 * chance(i);
        s.block(
            if i % 3 == 0 { LEAVES[1] } else { CROPS },
            [x, 0.5 * (z0 + z1), 1.4, z1 - z0 - 1.6],
            top,
            top + high,
        );
    }
}

fn greenhouse(s: &mut Site) {
    let [x, z, l, w] = [-57., 75., 15., 11.];
    s.block(CONCRETE, [x, z, l, w], LAWN_M, LAWN_M + 0.7);
    s.block(GLASS, [x, z, l - 0.2, w - 0.2], LAWN_M + 0.7, 21.8);
    s.gable(GLASS, [x, z, l - 0.2, w - 0.2], 21.8, 1.8);
    if s.near() {
        for i in 0..=6 {
            let at = x + (l - 0.2) * (i as f32 / 6. - 0.5);
            for side in [-1., 1.] {
                let eave = Vec3::new(at, 21.8, z + side * 0.5 * w);
                s.rod(PANEL, eave.with_y(LAWN_M + 0.7), eave, 0.05);
                s.rod(PANEL, eave, Vec3::new(at, 23.65, z), 0.05);
            }
        }
    }
}

/// A round of rubber matting `r` across from its middle, with a tower to climb, slides and swings.
fn playground(s: &mut Site, at: [f32; 2], r: f32, ground: f32) {
    let n = s.steps(20, 12, 8);
    let y = ground + 0.12;
    sheet(s, RUBBER, &oval(at, [r, r], n), y);
    s.placed(at.into(), 0.4, |s| {
        let reach = r / 12.5;
        let towers = [[-3.5, -2.], [2.5, -3.], [0., 3.]].map(|p| Vec2::from(p) * reach);
        for (i, p) in towers.into_iter().enumerate() {
            let deck = y + 1.3 + 0.4 * i as f32;
            s.block(PLAY[(i + 2) % 4], [p.x, p.y, 1.8, 1.8], deck - 0.12, deck);
            s.taper(
                PLAY[i],
                [p.x, p.y, 2.3, 2.3],
                deck + 2.,
                deck + 3.1,
                [0.1, 0.1],
            );
            for [u, v] in [[-0.8, -0.8], [0.8, -0.8], [0.8, 0.8], [-0.8, 0.8]] {
                let post = p + Vec2::new(u, v);
                s.rod(
                    PLAY[(i + 1) % 4],
                    point(post, y),
                    point(post, deck + 2.),
                    0.07,
                );
            }
            let out = p.normalize();
            let side = 0.3 * out.perp();
            let [head, foot] = [p + 0.9 * out, p + (1.2 + 1.5 * (deck - y)) * out];
            let chute = [
                point(head - side, deck),
                point(head + side, deck),
                point(foot + side, y + 0.25),
                point(foot - side, y + 0.25),
            ];
            face(s.m.part(PLAY[(i + 1) % 4]), &chute, Vec3::Y);
            face(s.m.part(PLAY[(i + 1) % 4]), &chute, Vec3::NEG_Y);
        }
        for w in towers.windows(2) {
            s.beam(PLAY[1], point(w[0], y + 1.4), point(w[1], y + 1.6), 0.3);
        }
        swings(s, Vec2::new(0., -7.6) * reach, y);
    });
}

fn swings(s: &mut Site, at: Vec2, y: f32) {
    let top = y + 2.8;
    let bar = [-3.6, 3.6].map(|x| Vec3::new(at.x + x, top, at.y));
    s.beam(STEEL, bar[0], bar[1], 0.05);
    for end in bar {
        for z in [-1.1, 1.1] {
            s.beam(STEEL, Vec3::new(end.x, y, end.z + z), end, 0.05);
        }
    }
    for (i, x) in [-2.7, -0.9, 0.9, 2.7].into_iter().enumerate() {
        s.m.swings.push(Swing {
            pivot: Vec3::new(at.x + x, top, at.y),
            yaw: 0.,
            drop_m: 2.3,
            seat: Seat::Belt,
            wardrobe: Wardrobe::New,
            skins: Skins::EVERYONE,
            seed: (y * 90.) as u64 + 1_000 * i as u64,
        });
    }
}

/// Curved steps down to a small stage among the trees at the river's edge.
fn amphitheatre(s: &mut Site) {
    let ground = plant::GROVE_M;
    let [x0, x1, z0, z1] = plant::GROVE;
    mat(s, LAWN, [x0 + 1., x1 - 1., z0 + 5., z1], ground + 0.05);
    let stage = Vec2::new(55., -104.);
    sheet(
        s,
        PAVING,
        &oval(stage.into(), [6., 6.], s.steps(16, 10, 6)),
        ground + 0.1,
    );
    for row in 0..3 {
        let r = 8. + 2.4 * row as f32;
        let n = s.steps(12, 8, 4);
        for k in 0..n {
            let a = PI * (0.12 + 0.76 * (k as f32 + 0.5) / n as f32);
            let long = 0.8 * PI * r / n as f32;
            s.placed(stage + r * Vec2::from_angle(a), a + 0.5 * PI, |s| {
                let top = ground + 0.45 * (row + 1) as f32;
                s.block(CONCRETE, [0., 0., long, 2.4], ground, top);
            });
        }
    }
}

/// The tower put up for chimney swifts to nest in.
fn swift_tower(s: &mut Site) {
    let at = [-180., -33.];
    let foot = LAWN_M + 0.1;
    s.block(TRUNK, [at[0], at[1], 0.9, 0.9], foot + 2.5, 26.);
    for [u, v] in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]] {
        let p = Vec2::from(at) + 0.4 * Vec2::new(u, v);
        s.rod(
            STEEL,
            point(p + 0.5 * Vec2::new(u, v), foot),
            point(p, foot + 2.7),
            0.06,
        );
    }
}

fn boxed([x0, x1, z0, z1]: [f32; 4], p: Vec2) -> bool {
    (x0..=x1).contains(&p.x) && (z0..=z1).contains(&p.y)
}

fn near_way(p: Vec2, [a, b]: [[f32; 2]; 2], reach: f32) -> bool {
    let [a, b] = [Vec2::from(a), Vec2::from(b)];
    let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
    p.distance(a.lerp(b, t)) < reach
}

/// Whether a tree may stand at `p`.
fn free(p: Vec2) -> bool {
    let (at, half) = LOOP;
    !(CLEAR.iter().any(|c| boxed(*c, p))
        || boxed(POOL.deck, p)
        || WALKS
            .iter()
            .any(|(way, w)| near_way(p, *way, 0.5 * w + 0.8))
        || DRIVE.windows(2).any(|w| near_way(p, [w[0], w[1]], 6.5))
        || ((p - Vec2::from(at)) / (Vec2::from(half) + 2.)).length() < 1.)
}

/// Where every tree stands, on the roof and in the grove by the water.
pub(super) fn trees() -> Vec<Vec3> {
    let mut out = Vec::new();
    let mut put = |[x0, x1, z0, z1]: [f32; 4], gap: f32, foot: f32, free: &dyn Fn(Vec2) -> bool| {
        let [nx, nz] = [x1 - x0, z1 - z0].map(|l| (l / gap).round().max(1.) as usize);
        for i in 0..nx * nz {
            let cell = Vec2::new((i % nx) as f32 + 0.5, (i / nx) as f32 + 0.5);
            let stray = 0.55 * Vec2::new(chance(3 * i + nx) - 0.5, chance(5 * i + 2) - 0.5);
            let share = (cell + stray) / Vec2::new(nx as f32, nz as f32);
            let p = Vec2::new(x0, z0) + share * Vec2::new(x1 - x0, z1 - z0);
            if free(p) {
                out.push(point(p, foot));
            }
        }
    };
    for (wood, gap) in WOODS {
        let foot = if wood[1] < -208. { COURTS_M } else { LAWN_M };
        put(wood, gap, foot, &free);
    }
    let (at, _) = LOOP;
    // The stacks stand in the island's middle.
    let round = |p: Vec2| (p.x - at[0]).abs() > 5.;
    put([143., 175., 68., 78.], 6., LAWN_M + 0.3, &round);
    let [x0, x1, z0, z1] = plant::GROVE;
    let stage = |p: Vec2| p.distance(Vec2::new(55., -104.)) > 17.;
    put(
        [x0 + 3., x1 - 3., z0 + 8., z1 - 3.],
        8.,
        plant::GROVE_M,
        &stage,
    );
    out
}

fn woods(s: &mut Site) {
    let sides = s.steps(6, 5, 4);
    for (i, foot) in trees().into_iter().enumerate() {
        if s.lod == Lod::Far && i % 2 == 1 {
            continue;
        }
        // Little soil keeps those on the roof small; the grove's reach for the light.
        let tall = if foot.y < 10. { 9. } else { 5.2 } + 2.8 * chance(7 * i + 3);
        let r = tall * (0.36 + 0.08 * chance(i)) * if s.near() { 1. } else { 1.3 };
        let turn = Vec2::from_angle(i as f32);
        if s.near() {
            s.rod(TRUNK, foot, foot + 0.5 * tall * Vec3::Y, 0.03 * tall);
        }
        let rings = [(0.55, 0.26), (1., 0.52), (0.72, 0.84)];
        let p = |(out, up): (f32, f32), k: usize| {
            let way = turn.rotate(radial(k, sides)) * r * out;
            foot + point(way, up * tall)
        };
        let part = s.m.round_part(LEAVES[i % 4]);
        let [top, low] = [1., 0.2].map(|up| foot + up * tall * Vec3::Y);
        for k in 0..sides {
            let out = point(turn.rotate(radial(2 * k + 1, 2 * sides)), 0.);
            for (w, up) in rings.windows(2).zip([-0.3, 0.5]) {
                let quad = [p(w[0], k), p(w[0], k + 1), p(w[1], k + 1), p(w[1], k)];
                face(part, &quad, out + up * Vec3::Y);
            }
            face(
                part,
                &[p(rings[2], k), p(rings[2], k + 1), top],
                out + 2. * Vec3::Y,
            );
            face(
                part,
                &[p(rings[0], k), p(rings[0], k + 1), low],
                out - 2. * Vec3::Y,
            );
        }
        s.m.collide(
            foot + 0.6 * tall * Vec3::Y,
            Vec3::new(1.3 * r, 0.6 * tall, 1.3 * r),
        );
    }
}
