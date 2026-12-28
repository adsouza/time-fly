//! The Venetian (1999): Venice's landmarks round a lagoon on the Strip, before a tower of three
//! wings, and its later neighbour the Palazzo (2007).
//!
//! The lagoon, the towers, the Campanile and the bridges stand where they are mapped. The fronts
//! follow the buildings they copy: the Doge's Palace on the lagoon, the Ca' d'Oro and the clock
//! tower to its north, the Rialto Bridge over the drive to its south
//! (<https://en.wikipedia.org/wiki/The_Venetian_Las_Vegas>).
use super::plans::{Plan, Windows};
use super::*;
use timefly_landmarks_kit::world::masonry::facing;

const CREAM: Colour = [228, 212, 180];
const BLUSH: Colour = [224, 178, 156];
const LACE: Colour = [238, 230, 214];
const OCHRE: Colour = [212, 158, 92];
/// The Campanile's brick.
const UMBER: Colour = [148, 92, 72];
const CLAY: Colour = [178, 98, 68];
const LAGOON: Colour = [20, 96, 112];
const SHADE: Colour = [58, 50, 48];
const LAPIS: Colour = [34, 62, 128];
const WATER_M: f32 = 0.62;
const WINDOWS: Windows = Windows {
    pane: [78, 84, 88],
    storey: 3.7,
    bay: 4.3,
    share: [0.52, 0.55],
};

/// The palace: `[x, z, w, d]`, its long front on the lagoon to the west.
const PALACE: [f32; 4] = [-64.5, -52., 23., 72.];
const ARCADE_M: f32 = 7.2;
const LOGGIA_M: f32 = 12.6;
const PALACE_M: f32 = 24.;

/// A front of the Doge's Palace, `len` long: an arcade, a loggia twice as close over it, and the
/// great wall in rose and white with its few wide windows.
fn palace_front(s: &mut Site, wall: Wall, len: f32) {
    let wide = (len / 4.235).round() as usize;
    let bay = len / wide as f32;
    if !s.near() {
        return;
    }
    let mut storey = |n: usize, [lo, spring, crown, top]: [f32; 4], gap: f32, r: f32| {
        let bay = len / n as f32;
        for u in bays(len, n) {
            let arch = Opening::new(u, bay * gap, lo, crown, Head::Pointed);
            wall.arch(s.m.part(LACE), arch, [bay, top], [-0.8, 0.]);
        }
        for i in 0..=n {
            let foot = wall.point(len * (i as f32 / n as f32 - 0.5), 0., -0.4);
            let lod = s.lod;
            column(s.m.part(LACE), foot.xz(), r, [lo, spring + 0.4], lod);
        }
    };
    storey(wide, [0., 3.6, 6.2, ARCADE_M], 0.8, 0.5);
    storey(2 * wide, [ARCADE_M, 9.3, 11.0, LOGGIA_M], 0.72, 0.2);
    wall.rib(
        s.m.part(LACE),
        [-len / 2., len / 2.],
        [ARCADE_M - 0.3, ARCADE_M + 0.3],
        0.35,
    );
    wall.rib(
        s.m.part(LACE),
        [-len / 2., len / 2.],
        [LOGGIA_M - 0.3, LOGGIA_M + 0.4],
        0.35,
    );
    // Lozenges of white stone in the rose.
    if s.full() {
        let across = (len / 2.4).round() as usize;
        for (k, y) in [14.4_f32, 16.8, 19.2, 21.6].into_iter().enumerate() {
            for u in bays(len, across) {
                let u = u + if k % 2 == 0 {
                    0.
                } else {
                    0.5 * len / across as f32
                };
                if u.abs() > 0.5 * len - 1.1 {
                    continue;
                }
                let at = |du: f32, dy: f32| wall.point(u + du, y + dy, 0.03);
                let lozenge = [at(-0.8, 0.), at(0., -0.8), at(0.8, 0.), at(0., 0.8)];
                face(s.m.part(LACE), &lozenge, point(wall.out, 0.));
            }
        }
    }
    let windows = (len / 11.).round().max(1.) as usize;
    for u in bays(len, windows) {
        let o = Opening::new(u, 3.3, 14.2, 20.4, Head::Pointed);
        s.window([SHADE, LACE], wall, o);
        let eye = Opening::new(u, 1.5, 21., 22.5, Head::Round);
        s.window([SHADE, LACE], wall, eye);
    }
    wall.merlons(s.m.part(LACE), len, [PALACE_M, 1.8], bay * 0.22, 0.4);
}

fn palace(s: &mut Site) {
    let [x, z, w, d] = PALACE;
    // The arcades run round three sides in front of the rooms.
    s.block(BLUSH, [x, z, w - 4., d - 8.8], 0., LOGGIA_M);
    s.block(LACE, [x, z, w, d], ARCADE_M - 0.2, ARCADE_M);
    s.block(BLUSH, PALACE, LOGGIA_M, PALACE_M);
    s.hipped(CLAY, [x, z, w - 3., d - 3.], [PALACE_M, PALACE_M + 3.4]);
    palace_front(s, Wall::new([x - w / 2., z], [-1., 0.], s.lod), d);
    for side in [-1., 1.] {
        let end = Wall::new([x, z + side * d / 2.], [0., side], s.lod);
        palace_front(s, end, w);
    }
    // The balcony of the great front's middle window.
    if s.near() {
        let front = Wall::new([x - w / 2., z], [-1., 0.], s.lod);
        front.rib(s.m.part(LACE), [-3.2, 3.2], [13.2, 14.2], 1.3);
        front.gable(s.m.part(LACE), [0., 6.4], [PALACE_M, 5.], 0.3);
    }
}

/// St Mark's Campanile: brick to the bells, white where they hang, and a green spire.
fn campanile(s: &mut Site) {
    s.placed(Vec2::new(-147.2, 21.6), -0.148, |s| {
        // The loggia at its foot.
        s.block(LACE, [0., -9.4, 14., 5.], 0., 8.);
        let loggia = [(0.4, 5.6, Head::Round)];
        s.windows([SHADE, PALE], [0., -9.4, 14., 5.], &loggia, [4., 2.2]);
        s.block(UMBER, [0., 0., 13., 13.], 0., 57.);
        if s.near() {
            for (wall, len) in Wall::sides([0., 0., 13., 13.], s.lod) {
                for u in bays(len - 1.2, 5) {
                    wall.rib(s.m.part(UMBER), [u - 0.55, u + 0.55], [2., 55.], 0.45);
                }
            }
        }
        s.block(LACE, [0., 0., 14.4, 14.4], 57., 58.6);
        s.block(LACE, [0., 0., 12.6, 12.6], 58.6, 67.);
        if s.near() {
            for (wall, len) in Wall::sides([0., 0., 12.6, 12.6], s.lod) {
                for u in bays(len - 1.6, 4) {
                    let o = Opening::new(u, 1.8, 59.6, 65.6, Head::Round);
                    s.window([SHADE, LACE], wall, o);
                }
            }
        }
        s.block(LACE, [0., 0., 14., 14.], 67., 68.4);
        s.block(UMBER, [0., 0., 12., 12.], 68.4, 75.);
        for (wall, _) in Wall::sides([0., 0., 12., 12.], s.lod) {
            wall.rib(s.m.part(LACE), [-2., 2.], [69.6, 73.8], 0.3);
        }
        s.block(LACE, [0., 0., 12.8, 12.8], 75., 76.);
        s.taper(COPPER, [0., 0., 12., 12.], 76., 92.2, [0.8, 0.8]);
        // Gabriel, gilt.
        s.turn(
            GOLD,
            [0., 0.],
            &[(0.7, 92.), (0.45, 93.4), (0.6, 94.4), (0., 96.)],
        );
        if s.full() {
            for side in [-1., 1.] {
                let wing = [
                    Vec3::new(0., 94.4, 0.),
                    Vec3::new(side * 1.7, 95.4, 0.3),
                    Vec3::new(side * 1.1, 93., 0.3),
                ];
                face(s.m.part(GOLD), &wing, Vec3::Z);
                face(s.m.part(GOLD), &wing, Vec3::NEG_Z);
            }
        }
    });
}

/// The Rialto Bridge, over the drive from the Campanile to the upper floor of the casino.
fn rialto(s: &mut Site) {
    let ends = [Vec2::new(-121., 27.), Vec2::new(-79., -4.)];
    let way = ends[1] - ends[0];
    let half = way.length() * 0.5;
    const SPAN: f32 = 14.;
    const DECK: f32 = 8.2;
    let climb = move |x: f32| DECK * (1. - (x.abs() / half).powf(1.6)) + 0.7;
    s.placed((ends[0] + ends[1]) * 0.5, way.to_angle(), |s| {
        let n = s.steps(36, 18, 10);
        let step = 2. * half / n as f32;
        for i in 0..n {
            let x = -half + step * (i as f32 + 0.5);
            let under = if x.abs() < SPAN {
                6.4 * (1. - (x / SPAN).powi(2)).sqrt()
            } else {
                0.
            };
            let deck = climb(x);
            s.block(LACE, [x, 0., step, 12.], under.min(deck - 0.6), deck);
            if s.near() {
                for side in [-1., 1.] {
                    s.m.part(LACE).cuboid(
                        Vec3::new(x, deck + 0.3, side * 5.8),
                        Vec3::new(step, 1.4, 0.35),
                        Quat::IDENTITY,
                    );
                }
            }
        }
        // Two rows of shops climb to the arch in the middle.
        for side in [-1., 1.] {
            for i in 0..12 {
                let x = -half + 2. * half * (i as f32 + 0.5) / 12.;
                if x.abs() < 3. || x.abs() > half - 3. {
                    continue;
                }
                let y = climb(x);
                let shop = [x, side * 3.5, 4.1, 3.2];
                s.block(LACE, shop, y - 0.8, y + 3.6);
                s.taper(
                    METAL,
                    [x, side * 3.5, 4.4, 3.8],
                    y + 3.6,
                    y + 4.7,
                    [4.2, 0.4],
                );
                let wall = Wall::new([x, side * 5.1], [0., side], s.lod);
                let o = Opening::new(0., 2.6, y + 0.4, y + 3.2, Head::Round);
                s.window([SHADE, LACE], wall, o);
            }
        }
        let y = climb(0.);
        for side in [-1., 1.] {
            s.block(LACE, [side * 2.6, 0., 1.2, 10.4], y - 0.5, y + 5.);
        }
        s.block(LACE, [0., 0., 6.4, 10.4], y + 5., y + 6.2);
        s.taper(METAL, [0., 0., 7., 11.], y + 6.2, y + 8.4, [0.5, 10.6]);
    });
}

/// The clock tower: a blue and gold dial over an arch, a lion over that and a bell on the roof.
fn clock_tower(s: &mut Site) {
    s.placed(Vec2::new(-79., -124.), facing(Vec2::new(-0.9, 0.42)), |s| {
        s.block(LACE, [0., 0., 11., 8.], 0., 26.);
        let front = Wall::new([0., 4.], [0., 1.], s.lod);
        s.window(
            [SHADE, LACE],
            front,
            Opening::new(0., 4.4, 0., 7., Head::Round),
        );
        if s.near() {
            front.rib(s.m.part(LAPIS), [-4., 4.], [8.6, 16.2], 0.2);
            front.rib(s.m.part(LAPIS), [-4., 4.], [20.6, 25.], 0.2);
            for y in [8.2, 16.4, 20.2, 25.4] {
                front.rib(s.m.part(LACE), [-5.8, 5.8], [y, y + 0.5], 0.5);
            }
            // The lion of St Mark.
            front.rib(s.m.part(GOLD), [-2.4, 1.4], [21.8, 23.2], 0.6);
            front.rib(s.m.part(GOLD), [1., 2.4], [22.6, 24.2], 0.6);
            front.rib(s.m.part(GOLD), [-1., 0.4], [23., 24.4], 0.5);
            clock(s, 0., 4.35, 12.4, 3.2);
        }
        for side in [-1., 1.] {
            s.masonry(CREAM, [side * 9., -0.5, 7., 7.], 0., 17.);
        }
        // The bell and the two bronze men who strike it.
        s.turn(
            COPPER,
            [0., 0.],
            &[(1.2, 26.6), (1., 27.8), (0.5, 28.6), (0., 28.9)],
        );
        for side in [-1., 1.] {
            s.block(DARK, [side * 2., 0., 0.8, 0.8], 26., 29.);
        }
    });
}

/// The Ca' d'Oro's front: lace over an arcade, under a crest of white stone.
fn golden_house(s: &mut Site) {
    let [a, b] = [Vec2::new(-71., -122.3), Vec2::new(-61.9, -92.2)];
    let along = (b - a).normalize();
    let len = a.distance(b);
    let mut out = along.perp();
    if out.x > 0. {
        out = -out;
    }
    s.placed((a + b) * 0.5 + out * 1.5, facing(out), |s| {
        s.block(BLUSH, [0., -1.5, len, 5.], 0., 20.);
        let front = Wall::new([0., 1.], [0., 1.], s.lod);
        if s.near() {
            for (n, lo, hi) in [(7, 0.4, 5.), (12, 7., 11.4), (12, 13.2, 17.6)] {
                for u in bays(len - 2., n) {
                    let w = 0.72 * (len - 2.) / n as f32;
                    s.window(
                        [SHADE, LACE],
                        front,
                        Opening::new(u, w, lo, hi, Head::Pointed),
                    );
                }
            }
            for y in [6., 12.2, 18.6] {
                front.rib(s.m.part(LACE), [-len / 2., len / 2.], [y, y + 0.5], 0.4);
            }
            front.merlons(s.m.part(LACE), len, [20., 2.], 0.7, 0.4);
        }
    });
}

/// The columns of St Mark and St Theodore, with what stands on them.
fn columns(s: &mut Site) {
    for (at, winged) in [([-129., -56.], true), ([-147., -9.], false)] {
        let [x, z] = at;
        s.stairs([x, z, 5., 5.], 0., 1.2);
        s.turn(
            STONE,
            at,
            &[(1.1, 1.), (0.95, 13.), (1.6, 14.), (1.6, 14.6)],
        );
        if winged {
            s.block(DARK, [x, z, 2.6, 0.8], 15.2, 16.4);
            s.block(DARK, [x - 1.2, z, 0.8, 0.8], 16., 17.4);
        }
        s.block(DARK, [x, z, 0.9, 0.9], 14.6, 17.);
    }
}

/// The bridge to the palace's doors, about its middle: one flat arch between two banks, high enough
/// for a gondolier standing, under a balustrade.
fn palace_bridge(s: &mut Site) {
    /// Half the bridge's length, its width and the arch.
    const HALF: Vec3 = Vec3::new(14., 7.5, 9.);
    let deck = |x: f32| 1.2 + 3.6 * (0.5 * PI * x / HALF.x).cos();
    let under = |x: f32| 4.2 * (1. - (x / HALF.z).powi(2)).max(0.).sqrt();
    let n = s.steps(20, 12, 6);
    let arch = (0..=n).map(|i| HALF.z * (PI * (i as f32 / n as f32 - 0.5)).sin());
    let xs: Vec<f32> = [-HALF.x, -11.5]
        .into_iter()
        .chain(arch)
        .chain([11.5, HALF.x])
        .collect();
    for w in xs.windows(2) {
        let [x0, x1] = [w[0], w[1]];
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let stone = s.m.part(LACE);
        for side in [-1., 1.] {
            let z = side * HALF.y;
            let front = [
                at(x0, under(x0), z),
                at(x1, under(x1), z),
                at(x1, deck(x1), z),
                at(x0, deck(x0), z),
            ];
            face(stone, &front, Vec3::Z * side);
        }
        let across = |y: &dyn Fn(f32) -> f32| {
            [
                at(x0, y(x0), -HALF.y),
                at(x1, y(x1), -HALF.y),
                at(x1, y(x1), HALF.y),
                at(x0, y(x0), HALF.y),
            ]
        };
        face(stone, &across(&deck), Vec3::Y);
        face(stone, &across(&under), Vec3::NEG_Y);
        let middle = 0.5 * (x0 + x1);
        let (lo, hi) = (under(middle), deck(middle));
        s.m.collide(
            at(middle, 0.5 * (lo + hi), 0.),
            at(x1 - x0, hi - lo, 2. * HALF.y),
        );
    }
    for end in [-1., 1.] {
        let at = |y: f32, side: f32| Vec3::new(end * HALF.x, y, side * HALF.y);
        let y = deck(HALF.x);
        let foot = [at(0., -1.), at(0., 1.), at(y, 1.), at(y, -1.)];
        face(s.m.part(LACE), &foot, Vec3::X * end);
    }
    if !s.near() {
        return;
    }
    // The balustrade, over a string course along the face of the bridge.
    let bays = 28;
    let step = 2. * HALF.x / bays as f32;
    for side in [-1., 1.] {
        for i in 0..bays {
            let [x0, x1] = [i, i + 1].map(|i| i as f32 * step - HALF.x);
            let z = side * (HALF.y - 0.2);
            let foot = |x: f32, y: f32| Vec3::new(x, deck(x) + y, z);
            for (y, half) in [(-0.1, [0.42, 0.14]), (1.05, [0.24, 0.1])] {
                let sides = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]];
                let corner =
                    |x: f32, [w, h]: [f32; 2]| foot(x, y + h * half[1]) + Vec3::Z * w * half[0];
                for k in 0..4 {
                    let (c, d) = (sides[k], sides[(k + 1) % 4]);
                    let out = Vec3::new(0., c[1] + d[1], c[0] + d[0]);
                    let strip = [corner(x0, c), corner(x1, c), corner(x1, d), corner(x0, d)];
                    face(s.m.part(LACE), &strip, out);
                }
            }
            let posts = if s.full() { 2 } else { 1 };
            for k in 0..posts {
                let x = x0 + step * (k as f32 + 0.5) / posts as f32;
                let y = deck(x);
                s.block(LACE, [x, z, 0.24, 0.24], y, y + 1.);
            }
        }
        for end in [-1., 1.] {
            let y = deck(HALF.x);
            s.block(
                LACE,
                [end * (HALF.x - 0.3), side * (HALF.y - 0.2), 0.7, 0.7],
                y,
                y + 1.5,
            );
        }
    }
}

/// The lagoon, the bridge to the palace's doors and the painted mooring posts. Gondolas go round
/// under the bridge and lie between the posts by the quays (`data/culture/maritime.json`).
fn lagoon(s: &mut Site, plan: &Plan) {
    for name in ["lagoon", "basin"] {
        s.lake_on(LAGOON, &plan.ring(name), WATER_M);
    }
    s.placed(Vec2::new(-102., -56.5), 0., palace_bridge);
    if s.full() {
        let posts = [
            [-104., -92.],
            [-109.5, -76.],
            [-111., -68.],
            [-111.5, -44.],
            [-93., -25.],
            [-89.7, -80.7],
            [-89.7, -68.3],
            [-90.1, -43.7],
            [-90.1, -31.3],
            [-66.2, -89.4],
            [-53.8, -89.4],
        ];
        for [x, z] in posts {
            for i in 0..6 {
                let c = if i % 2 == 0 { RED } else { WHITE };
                let y = 0.6 * i as f32;
                s.rod(c, Vec3::new(x, y, z), Vec3::new(x, y + 0.6, z), 0.14);
            }
        }
    }
}

pub(super) fn build(s: &mut Site) {
    let plan = Plan::of("venetian");
    let podium = plan.rings("podium").collect::<Vec<_>>();
    for ring in &podium {
        s.tower_on(
            CREAM,
            ring,
            [0., 16.],
            Windows {
                storey: 5.2,
                bay: 5.,
                share: [0.36, 0.62],
                ..WINDOWS
            },
        );
    }
    if s.near() {
        s.cornice_on(LACE, &podium, [15.2, 17.], 0.6);
    }
    let tower = plan.ring("tower");
    // The podium is mapped round the tower's foot.
    s.raised(CREAM, &tower, [0., 16.]);
    s.tower_on(CREAM, &tower, [16., 134.], WINDOWS);
    s.tower_on(
        LACE,
        &tower,
        [134., 145.],
        Windows {
            storey: 11.,
            share: [0.5, 0.7],
            ..WINDOWS
        },
    );
    let later = plan.ring("venezia");
    s.tower_on(CREAM, &later, [16., 91.], WINDOWS);
    s.raised(LACE, &later, [91., 98.]);
    if s.near() {
        for y in [36., 133., 143.6] {
            s.band_on(LACE, &tower, [y, y + 1.3], 0.9);
        }
        for y in [30., 90.4, 96.8] {
            s.band_on(LACE, &later, [y, y + 1.2], 0.9);
        }
    }
    palace(s);
    campanile(s);
    clock_tower(s);
    golden_house(s);
    rialto(s);
    columns(s);
    lagoon(s, plan);
    // The library's white arcades, from the palace to the corner.
    let library = [-68., -6.5, 12., 17.];
    s.block(LACE, library, 0., 17.);
    let floors = [(0.5, 6.4, Head::Round), (8.6, 14.4, Head::Round)];
    s.windows([SHADE, OCHRE], library, &floors, [3.4, 2.]);
}

/// The Palazzo: a taller tower of three wings to the north, without the Venetian's fancy dress.
pub(super) fn palazzo(s: &mut Site) {
    let plan = Plan::of("palazzo");
    let podium = plan.rings("podium").collect::<Vec<_>>();
    for ring in &podium {
        s.tower_on(
            LACE,
            ring,
            [0., 18.],
            Windows {
                storey: 6.,
                bay: 6.,
                ..WINDOWS
            },
        );
    }
    if s.near() {
        s.cornice_on(LACE, &podium, [17., 19.], 0.6);
    }
    let tower = plan.ring("tower");
    s.raised(CREAM, &tower, [0., 18.]);
    s.tower_on(CREAM, &tower, [18., 184.], WINDOWS);
    s.tower_on(
        LACE,
        &tower,
        [184., 196.],
        Windows {
            storey: 12.,
            share: [0.6, 0.7],
            ..WINDOWS
        },
    );
    if s.near() {
        for y in [52., 118., 183., 194.8] {
            s.band_on(LACE, &tower, [y, y + 1.2], 0.9);
        }
    }
    // The glass dome over the way in.
    let door = [-90., 6.];
    s.turn(
        LACE,
        door,
        &[(15., 18.), (15., 24.), (16., 24.6), (16., 25.4)],
    );
    s.vault(GLASS, [door[0], door[1], 30., 30.], 25., 38.);
}
