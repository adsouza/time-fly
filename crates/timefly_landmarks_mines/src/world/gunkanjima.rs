//! Hashima, called Gunkanjima, the battleship island: a rock in the sea off Nagasaki with coal
//! under it, walled and filled out to three times its size, on which five thousand people lived in
//! concrete blocks until the mine shut in January 1974. The blocks are where they are mapped.
//! `+x` runs along the island, a little east of north; `-z` is the side of the open sea.
use super::*;

const WOOD: Colour = [122, 94, 68];
const BARK: Colour = [116, 98, 80];

/// The island's shore as it has been since 1931.
const SHORE: [[f32; 2]; 34] = [
    [-198., 79.],
    [-172., 79.],
    [-90., 91.],
    [-20., 86.],
    [60., 85.],
    [135., 84.],
    [154., 91.],
    [177., 86.],
    [223., 68.],
    [234., 47.],
    [248., 40.],
    [254., 20.],
    [243., -10.],
    [224., -54.],
    [220., -73.],
    [165., -73.],
    [106., -72.],
    [93., -70.],
    [84., -81.],
    [39., -75.],
    [-20., -82.],
    [-79., -72.],
    [-95., -79.],
    [-108., -67.],
    [-124., -70.],
    [-137., -47.],
    [-154., -50.],
    [-160., -68.],
    [-181., -78.],
    [-237., -70.],
    [-240., -47.],
    [-254., -30.],
    [-239., -3.],
    [-206., 30.],
];
/// The rock as it was: about 320 metres by 120.
const REEF: [[f32; 2]; 14] = [
    [-150., 18.],
    [-118., 38.],
    [-60., 48.],
    [10., 54.],
    [80., 50.],
    [130., 36.],
    [164., 8.],
    [150., -24.],
    [104., -48.],
    [40., -58.],
    [-30., -60.],
    [-90., -46.],
    [-136., -28.],
    [-156., -6.],
];
/// The ground inside the walls, and the top of the walls.
const DECK: f32 = 5.5;
const WALL: f32 = 9.;
const SEABED: f32 = -14.;
const MASONRY: Colour = [142, 128, 110];
const FILL: Colour = [164, 152, 132];
const ROCK: Colour = [132, 122, 106];
const SCRUB: Colour = [104, 122, 70];
const FRESH: Colour = [198, 192, 178];
const GREYED: Colour = [160, 152, 138];
const RUST: Colour = [128, 88, 66];
const TIN: Colour = [120, 112, 106];
const TIMBERED: Colour = [118, 98, 80];
const HOLE: Colour = [58, 58, 56];
const COAL: Colour = [54, 52, 52];

/// When the island was as it is drawn.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Age {
    Rock,
    Pit,
    Blocks,
    Crowded,
    Full,
    Empty,
}
use Age::*;

/// A concrete block: its middle, sizes and turn (degrees), its floors, and when it was there from.
struct Block {
    at: [f32; 2],
    size: [f32; 2],
    turn: f32,
    floors: usize,
    from: Age,
}

const fn b(at: [f32; 2], size: [f32; 2], turn: f32, floors: usize, from: Age) -> Block {
    Block {
        at,
        size,
        turn,
        floors,
        from,
    }
}

const BLOCKS: [Block; 40] = [
    // Number 30 of 1916, the first of its kind in Japan.
    b([-125., -17.], [26., 22.], 10., 7, Blocks),
    // Numbers 16 to 20: nine floors, side by side.
    b([86., -46.], [10., 34.], -22., 9, Blocks),
    b([73., -39.], [9., 38.], -22., 9, Blocks),
    b([58., -35.], [10.4, 33.], -22., 9, Blocks),
    b([45., -28.], [10., 37.], -22., 9, Blocks),
    b([-32., -17.], [16., 9.], 9., 3, Blocks),
    b([-97., -27.], [12., 17.], 44., 5, Blocks),
    b([23., -16.], [27., 10.], -20., 5, Crowded),
    b([101., -18.], [22., 12.6], 21., 3, Crowded),
    b([108., -38.], [21., 9.6], 0., 4, Crowded),
    // Number 66, and number 65, the biggest, about a yard.
    b([158., -64.], [28., 11.], 0., 4, Crowded),
    b([153., -34.], [68., 13.4], 0., 9, Crowded),
    b([126., -9.], [13., 37.], 0., 9, Full),
    b([180.6, -9.], [13., 37.], 0., 10, Full),
    b([48., -2.], [24., 9.4], 5., 3, Full),
    b([16., 2.], [40., 9.8], 3., 4, Full),
    b([4., -37.], [12., 16.], 7., 5, Full),
    b([-14., -42.], [10., 15.], 6., 5, Full),
    b([-3., -60.], [11., 15.], 4., 3, Full),
    b([-12., -19.], [22., 11.], 19., 4, Full),
    b([-87., -49.], [68., 8.4], -21., 6, Full),
    b([23., -58.], [33., 7.8], -3., 5, Full),
    b([59., -63.], [31., 8.8], -23., 8, Full),
    b([103., -58.], [7.4, 20.], 0., 5, Full),
    b([119., -58.], [7.6, 20.], 2., 5, Full),
    b([135., -58.], [7.6, 20.], 1., 5, Full),
    b([186., -56.], [18., 21.], 1., 4, Full),
    b([208., -49.], [10.6, 21.], -1., 2, Full),
    b([212., -30.], [39., 9.], 8., 4, Full),
    b([198., -16.], [10., 14.], 8., 4, Full),
    // The school, the gymnasium, the pool's changing rooms and the offices.
    b([159., 41.], [14., 54.], -1., 7, Full),
    b([142., 30.], [16.6, 26.], -1., 2, Full),
    b([235., 1.], [6., 21.], -2., 2, Full),
    b([-132., 10.], [26., 12.6], 26., 2, Crowded),
    b([-135., 31.], [38., 24.], 25., 2, Crowded),
    b([-162., 11.], [22., 10.], 18., 2, Full),
    b([-154., -4.], [18., 19.], 26., 2, Crowded),
    b([-186., -27.], [14.6, 11.6], 15., 2, Crowded),
    b([121., 70.], [31., 12.], -8., 2, Crowded),
    b([-73., 1.], [27., 5.], 16., 1, Crowded),
];

/// The sheds over the pit and the washery, which went when the mine did.
const SHEDS: [[f32; 5]; 11] = [
    [100., 40., 12., 14., 1.],
    [101., 26., 14., 12., 0.],
    [86., 42., 17., 9., -1.],
    [83., 27., 23., 11., 0.],
    [52., 44., 7., 17., -1.],
    [44., 80., 10., 7., -2.],
    [9., 36., 47., 11., 2.],
    [-20., 30., 11., 13., 1.],
    [-63., 62., 11., 6., 1.],
    [-92., 56., 24., 12., 6.],
    [-6., 54., 26., 12., 0.],
];

pub(super) fn island(s: &mut Site) {
    let age = match s.phase {
        Some("rock") => Rock,
        Some("pit") => Pit,
        Some("blocks") => Blocks,
        Some("crowded") => Crowded,
        Some("full") => Full,
        _ => Empty,
    };
    ground(s, age);
    if age == Rock {
        return;
    }
    if age == Pit {
        huts(s, 60, -108., 108.);
    } else {
        for (i, block) in BLOCKS.iter().enumerate().filter(|b| b.1.from <= age) {
            concrete(s, block, age, i);
        }
        if age < Full {
            huts(s, 90, -110., 205.);
        }
    }
    if age < Empty {
        works(s, age);
    } else {
        left_behind(s);
    }
    shrine(s, age);
}

/// How high the rock stands at `p`: a ridge along the middle.
fn ridge(p: Vec2) -> f32 {
    let along = eased(-112., -62., p.x) * (1. - eased(84., 124., p.x));
    let top = 29. + 4. * (0.05 * p.x + 1.).sin() + 2.4 * (0.14 * p.x).sin();
    let mid = p.y + 2. - 5. * (0.03 * p.x).sin();
    let across = 1. - eased(6., 26. + 2. * (0.11 * p.x).sin(), mid.abs());
    top * along * across
}

fn ground(s: &mut Site, age: Age) {
    let shore: Vec<Vec2> = if age < Blocks {
        REEF.map(Vec2::from).to_vec()
    } else {
        SHORE.map(Vec2::from).to_vec()
    };
    let deck = if age == Rock { 2.2 } else { DECK };
    if age == Rock {
        s.polygon(ROCK, &shore, SEABED, deck);
    } else {
        s.polygon(FILL, &shore, SEABED, deck);
        let top = if age == Pit { deck + 1.4 } else { WALL };
        s.with_finish(Finish::Stone, |s| {
            for i in 0..shore.len() {
                let wall = [shore[i], shore[(i + 1) % shore.len()]];
                s.walling(MASONRY, wall, 2.2, [SEABED, top]);
            }
        });
    }
    let half = Vec2::new(132., 36.);
    let green = age == Rock || age == Empty;
    s.land(half, [66, 24], ridge, |p, steep| {
        let y = ridge(p);
        let c = if steep < 0.75 && green && y > deck + 3. {
            SCRUB
        } else {
            ROCK
        };
        (y > deck - 2.6).then_some(c)
    });
    s.heap(half, 4., |p| {
        let y = ridge(p);
        if y > deck { y } else { 0. }
    });
    if age == Rock {
        for i in 0..s.steps(34, 20, 9) {
            let way = radial(i, s.steps(34, 20, 9));
            let r = 0.8 + 0.18 * spread(i * 7);
            let p = way * Vec2::new(150., 50.) * r;
            s.boulder(ROCK, p, deck - 0.8, 2. + 3. * spread(i * 3));
        }
    }
    if green {
        for i in 0..s.steps(110, 60, 20) {
            let p = Vec2::new(
                210. * (spread(i * 5) - 0.5),
                50. * (spread(i * 9 + 1) - 0.5),
            );
            let y = ridge(p);
            if y > 14. && clear(p, 3.) {
                let r = 1.4 + 1.2 * spread(i);
                let bush = [(0.6 * r, y - 0.6), (r, y + 0.5 * r), (0., y + 1.3 * r)];
                s.post([92, 112, 62], p, &bush, 6);
            }
        }
    }
}

/// Whether no block stands within `r` of `p`.
fn clear(p: Vec2, r: f32) -> bool {
    BLOCKS.iter().all(|b| {
        let q = Vec2::from_angle(-b.turn.to_radians()).rotate(p - Vec2::from(b.at));
        q.x.abs() > 0.5 * b.size[0] + r || q.y.abs() > 0.5 * b.size[1] + r
    })
}

/// What `b` stands on: the ground, or a shelf cut in the rock.
fn foot(b: &Block) -> f32 {
    (ridge(Vec2::from(b.at)) - 3.).max(DECK)
}

fn concrete(s: &mut Site, b: &Block, age: Age, seed: usize) {
    let lo = foot(b);
    let high = lo + 3.1 * b.floors as f32 + 0.8;
    let [l, w] = b.size;
    let empty = age == Empty;
    let c = if empty {
        [GREYED, [148, 138, 122], [168, 160, 146]][seed % 3]
    } else {
        [FRESH, [186, 178, 162], [206, 200, 188]][seed % 3]
    };
    s.placed(Vec2::from(b.at), b.turn.to_radians(), |s| {
        let at = [0., 0., l, w];
        s.block(c, at, lo - 2., high);
        s.block(TIN, [0., 0., l - 0.8, w - 0.8], high - 0.1, high + 0.08);
        if s.near() {
            for f in 0..b.floors {
                let y = lo + 3.1 * f as f32;
                let gap = if s.full() { 3.4 } else { 7. };
                let pane = if empty { HOLE } else { [84, 92, 94] };
                s.glazed(pane, at, gap, 0.62 * gap, [y + 0.9, y + 2.5]);
            }
        }
        if s.full() && b.floors > 3 {
            // Balconies along the long sides, their rails of wood while anybody lived there.
            for side in [-1., 1.] {
                for f in 1..b.floors {
                    if empty && (f + seed).is_multiple_of(3) {
                        continue;
                    }
                    let y = lo + 3.1 * f as f32;
                    let slab = if l >= w {
                        [0., side * (0.5 * w + 0.45), l - 1., 0.9]
                    } else {
                        [side * (0.5 * l + 0.45), 0., 0.9, w - 1.]
                    };
                    let rail = if empty { c } else { TIMBERED };
                    s.block(c, slab, y - 0.1, y + 0.1);
                    if !empty {
                        s.block(rail, slab, y + 0.8, y + 0.94);
                    }
                }
            }
        }
        if !empty && b.floors > 4 {
            // Gardens and washing on the roofs, where there was room for them.
            s.block([104, 134, 70], [0., 0., 0.4 * l, 0.4 * w], high, high + 0.3);
            s.block(c, [0.36 * l, 0.3 * w, 2.6, 2.6], high, high + 2.4);
        }
    });
}

/// Rows of wooden houses on whatever ground is free between `x0` and `x1`.
fn huts(s: &mut Site, n: usize, x0: f32, x1: f32) {
    let (mut i, mut set) = (0, 0);
    while set < n && i < 12 * n {
        let (row, k) = (i / 26, i % 26);
        let p = Vec2::new(
            x0 + (x1 - x0) * (k as f32 + 0.5) / 26.,
            -44. + 11. * row as f32,
        );
        i += 1;
        if p.y > 30. {
            return;
        }
        let y = ridge(p);
        let level = y < DECK || y > 26.;
        if !level || !clear(p, 5.4) || p.distance(Vec2::new(78., -6.)) < 13. {
            continue;
        }
        set += 1;
        let lo = y.max(DECK);
        s.block(TIMBERED, [p.x, p.y, 6.8, 5.4], lo - 1., lo + 4.4);
        s.ridged(TILE, [p.x, p.y, 7.8, 6.6], lo + 4.4, 1.7);
        if s.near() {
            s.glazed(HOLE, [p.x, p.y, 6.8, 5.4], 2.6, 1.3, [lo + 0.7, lo + 2.1]);
        }
    }
}

/// The mine: a tower over each shaft, sheds, a belt of coal to the ships, and a chimney.
fn works(s: &mut Site, age: Age) {
    let steel = age >= Blocks;
    let towers: &[[f32; 2]] = if steel {
        &[[-122., 56.], [66., 52.]]
    } else {
        &[[-86., 28.]]
    };
    for &[x, z] in towers {
        let (c, high) = if steel { (RUST, 30.) } else { (TIMBERED, 17.) };
        headframe(s, Vec2::new(x, z), c, high);
    }
    let chimney = Vec2::new(
        if steel { 30. } else { -50. },
        if steel { 62. } else { 32. },
    );
    let tall = if steel { 44. } else { 24. };
    let line = [
        (2.2, DECK - 1.),
        (1.3, DECK + tall),
        (1.5, DECK + tall + 0.4),
    ];
    s.with_finish(Finish::Brick, |s| {
        s.post(BRICK, chimney, &line, s.steps(14, 10, 6))
    });
    if !steel {
        s.block(TIMBERED, [-66., 30., 18., 10.], DECK - 1., DECK + 6.);
        s.ridged(TIN, [-66., 30., 19., 11.], DECK + 6., 2.4);
        return;
    }
    for [x, z, l, w, turn] in SHEDS {
        s.placed(Vec2::new(x, z), turn.to_radians(), |s| {
            let high = DECK + 6. + 0.24 * l.min(20.);
            s.block(TIN, [0., 0., l, w], DECK - 1., high);
            s.ridged(RUST, [0., 0., l + 0.8, w + 0.8], high, 0.22 * w);
            if s.near() {
                s.glazed(HOLE, [0., 0., l, w], 5., 2.6, [high - 2.6, high - 1.]);
            }
        });
    }
    basin(s, false);
    belt(s, true);
    for (x, r) in [(-186., 9.), (-206., 7.), (-168., 7.)] {
        let heap = [
            (r, DECK - 0.4),
            (0.5 * r, DECK + 0.4 * r),
            (0., DECK + 0.62 * r),
        ];
        s.post(COAL, Vec2::new(x, 48.), &heap, s.steps(12, 8, 6));
    }
}

/// The tower over a shaft, `high`, with two wheels at its top and legs that lean on the winding
/// house's side.
fn headframe(s: &mut Site, p: Vec2, c: Colour, high: f32) {
    let top = DECK + high;
    let foot = |u: f32, v: f32| point(p + Vec2::new(u, v), DECK - 0.5);
    let head = |u: f32, v: f32| point(p + Vec2::new(u, v), top);
    for v in [-1., 1.] {
        for u in [-1., 1.] {
            s.beam(c, foot(3. * u, 3. * v), head(1.8 * u, 2. * v), 0.32);
        }
        s.beam(c, foot(-14., 3.4 * v), head(-1.4, 2. * v), 0.36);
        for i in 1..s.steps(5, 3, 2) {
            let t = i as f32 / s.steps(5, 3, 2) as f32;
            let at = |u: f32| foot(3. * u, 3. * v).lerp(head(1.8 * u, 2. * v), t);
            s.beam(c, at(-1.), at(1.), 0.18);
        }
    }
    s.block(c, [p.x, p.y, 5., 5.4], top - 0.3, top + 0.2);
    for v in [-1., 1.] {
        let hub = point(p + Vec2::new(0., v), top + 2.);
        s.m.part(c)
            .prism(hub - Vec3::Z * 0.14, hub + Vec3::Z * 0.14, 1.9);
    }
    s.m.collide(point(p, top + 2.), Vec3::new(3.8, 3.8, 2.6));
}

/// The round basin where coal dust settled out of the washing water.
fn basin(s: &mut Site, dry: bool) {
    let p = Vec2::new(-43., 52.);
    s.ring(GREYED, p, [9.6, 10.6], DECK - 1., DECK + 4.);
    let c = if dry { SCRUB } else { [62, 74, 74] };
    s.post(
        c,
        p,
        &[(9.7, DECK - 0.6), (9.7, DECK + 1.6)],
        s.steps(24, 16, 10),
    );
}

/// The belt that took the coal along the shore to the ships; only its legs are left.
fn belt(s: &mut Site, running: bool) {
    let n = 16;
    for i in 0..n {
        let x = -150. + 9.4 * i as f32;
        let high = DECK + 6.4;
        for z in [67., 71.] {
            s.block(GREYED, [x, z, 0.8, 0.8], DECK - 1., high);
        }
        s.block(GREYED, [x, 69., 0.8, 6.4], high, high + 0.8);
    }
    if running {
        s.block(TIN, [-79.5, 69., 146., 3.4], DECK + 7.2, DECK + 9.8);
        s.ridged(RUST, [-79.5, 69., 146., 4.], DECK + 9.8, 0.9);
    }
}

/// What the sea has left of the mine: broken walls of brick, the belt's legs, and a path for
/// visitors along the one safe end.
fn left_behind(s: &mut Site) {
    basin(s, true);
    belt(s, false);
    s.with_finish(Finish::Brick, |s| {
        for (i, [x, z, l, w, turn]) in SHEDS.into_iter().enumerate() {
            s.placed(Vec2::new(x, z), turn.to_radians(), |s| {
                for (k, [a, b]) in east_asia::sides([0., 0., l, w]).into_iter().enumerate() {
                    let high = 1. + 6. * spread(i * 13 + k * 5);
                    let end = a.lerp(b, 0.45 + 0.5 * spread(i * 3 + k));
                    s.walling(BRICK, [a, end], 0.5, [DECK - 1., DECK + high]);
                }
            });
        }
    });
    for i in 0..s.steps(150, 60, 16) {
        let p = Vec2::new(360. * (spread(i * 7) - 0.52), 26. + 48. * spread(i * 5 + 2));
        let at = p.x > -200. && p.x < 116. && ridge(p) < DECK && clear(p, 1.);
        if at {
            s.boulder([150, 134, 116], p, DECK - 0.3, 0.6 + 1.3 * spread(i));
        }
    }
    if s.phase == Some("visited") {
        let path: [[f32; 2]; 6] = [
            [-96., 78.],
            [-118., 76.],
            [-150., 60.],
            [-186., 40.],
            [-206., 0.],
            [-214., -34.],
        ];
        for w in path.windows(2) {
            let ends = [Vec2::from(w[0]), Vec2::from(w[1])];
            s.walling([206, 202, 192], ends, 3.4, [DECK - 0.5, DECK + 0.14]);
            for v in [-1.6, 1.6] {
                let side = (ends[1] - ends[0]).normalize_or_zero().perp() * v;
                s.walling(
                    METAL,
                    ends.map(|p| p + side),
                    0.08,
                    [DECK + 1.1, DECK + 1.2],
                );
            }
        }
    }
}

/// The shrine on the top of the rock; its little tower outlived everything of wood.
fn shrine(s: &mut Site, age: Age) {
    let p = Vec2::new(78., -5.);
    let lo = ridge(p) - 1.;
    s.block(GREYED, [p.x, p.y, 15., 9.], lo - 4., lo + 1.6);
    s.placed(p, -0.37, |s| {
        s.posts(GREYED, [4., 0., 3., 3.], [lo + 1., lo + 5.4], [1, 1], 0.4);
        s.ridged(GREYED, [4., 0., 4.4, 4.4], lo + 5.4, 1.4);
        if age < Empty {
            s.block(WOOD, [-3., 0., 5., 5.], lo + 1.6, lo + 4.8);
            s.ridged(BARK, [-3., 0., 7., 6.4], lo + 4.8, 2.4);
        }
    });
}
