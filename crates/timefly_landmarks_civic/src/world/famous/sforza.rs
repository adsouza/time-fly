//! Milan's Sforza Castle: a square of brick ranges round a parade ground and two inner courts,
//! with round towers and Filarete's gate tower toward the city.
//!
//! Local `+z` faces the city (south-east) and `+x` north-east. The plan and the towers' steps are
//! OpenStreetMap's.
use super::*;

const BRICK_RED: Colour = [170, 98, 68];
const DARK_BRICK: Colour = [142, 80, 56];
const SERIZZO: Colour = [158, 148, 134];
const STONE_TRIM: Colour = [222, 210, 186];
const COPPO: Colour = [176, 106, 74];
const VOID: Colour = [64, 56, 52];
const YARD: Colour = [198, 184, 156];
const GRASS_COURT: Colour = [112, 144, 74];

pub(super) fn sforza_castle(s: &mut Site) {
    s.block(YARD, [0., -5., 190., 186.], 0., 0.6);
    for x in [-45., 47.] {
        s.block(GRASS_COURT, [x, 26., 70., 76.], 0., 0.7);
    }
    s.with_finish(Finish::Brick, |s| {
        city_front(s);
        rocchetta(s);
        ducal_court(s);
    });
    for x in [-91.7, 92.6] {
        round_tower(s, [x, 88.4]);
    }
    if s.phase != Some("ruined") {
        filarete(s);
    }
}

/// A brick range with swallowtail battlements on the sides named in `edges` (out along `+z`,
/// `-z`, `+x`, `-x`).
fn range(s: &mut Site, body: [f32; 4], h: f32, edges: [bool; 4], roofed: bool) {
    s.block(BRICK_RED, body, 0., h);
    let [x, z, w, d] = body;
    if roofed {
        s.with_finish(Finish::RoofTile, |s| {
            s.hipped(COPPO, [x, z, w + 0.6, d + 0.6], [h, h + 0.24 * w.min(d)]);
        });
    }
    for ((wall, len), edge) in Wall::sides(body, s.lod).into_iter().zip(edges) {
        if edge {
            battlement(s, wall, len, h);
        }
        s.window_rows(
            [VOID, STONE_TRIM],
            wall,
            len,
            &[(0.5 * h, 0.72 * h, Head::Pointed)],
            [7., 1.8],
        );
    }
}

/// Machicolations under a parapet of swallowtail merlons.
fn battlement(s: &mut Site, wall: Wall, len: f32, h: f32) {
    if !s.near() {
        return;
    }
    let half = 0.5 * len;
    wall.rib(s.m.part(BRICK_RED), [-half, half], [h - 1.6, h + 0.6], 0.6);
    if !s.full() {
        return;
    }
    let n = (len / 2.6).round() as usize;
    for u in bays(len, n) {
        let part = s.m.part(BRICK_RED);
        wall.bar(part, [u - 0.65, u + 0.65], [h + 0.6, h + 1.7], [0.1, 0.6]);
        for v in [-1., 1.] {
            // A swallow's tail: the merlon's top dips to the middle.
            let tail = [(0.65, 1.7), (0.65, 2.6), (0., 1.7)]
                .map(|(a, y)| wall.point(u + v * a, h + y, 0.6));
            face(part, &tail, point(wall.out, 0.));
            let tail = tail.map(|p| p - point(wall.out, 0.) * 0.5);
            face(part, &tail, point(-wall.out, 0.));
        }
        let corbel = Opening::new(u, 1.2, h - 2.9, h - 1.6, Head::Round);
        wall.pane(s.m.part(DARK_BRICK), corbel, 0.08);
    }
}

fn city_front(s: &mut Site) {
    range(
        s,
        [-47., 85., 76., 8.],
        18.,
        [true, false, false, false],
        true,
    );
    range(
        s,
        [50., 85., 74., 8.],
        18.,
        [true, false, false, false],
        true,
    );
    range(
        s,
        [-87.6, 27., 8., 104.],
        18.,
        [false, false, false, true],
        true,
    );
    range(
        s,
        [91.6, 27., 8., 104.],
        18.,
        [false, false, true, false],
        true,
    );
    // The wall across the parade ground's inner side.
    range(
        s,
        [37., -35., 104., 14.],
        20.,
        [true, false, false, false],
        true,
    );
}

/// The Rocchetta, the castle's keep, and Bona of Savoy's tower at its corner.
fn rocchetta(s: &mut Site) {
    range(
        s,
        [-85.6, -58., 12., 76.],
        21.,
        [false, false, false, true],
        true,
    );
    range(
        s,
        [-55., -90., 73., 14.],
        21.,
        [false, true, false, false],
        true,
    );
    range(
        s,
        [-24.6, -58., 12., 72.],
        21.,
        [false, false, true, false],
        true,
    );
    range(
        s,
        [-55., -29.4, 73., 10.],
        21.,
        [true, false, false, false],
        true,
    );
    square_tower(s, [-83., -87., 24., 24.], 26., true);
    square_tower(s, [-21.3, -26.8, 11., 10.8], 38., true);
    portico(s, [-55., -60., 44., 44.]);
}

fn ducal_court(s: &mut Site) {
    range(
        s,
        [48.6, -90., 72., 14.],
        21.,
        [false, true, false, false],
        true,
    );
    range(
        s,
        [85.6, -62., 14., 70.],
        21.,
        [false, false, true, false],
        true,
    );
    range(s, [14., -64., 12., 46.], 21., [false; 4], true);
    square_tower(s, [84., -87., 24., 24.], 26., true);
    portico(s, [50., -62., 54., 38.]);
}

/// Round arches on columns round a court's four sides.
fn portico(s: &mut Site, court: [f32; 4]) {
    if !s.full() {
        return;
    }
    for (wall, len) in Wall::sides(court, s.lod) {
        let wall = Wall {
            out: -wall.out,
            ..wall
        };
        let n = (len / 4.4).round() as usize;
        let bay = len / n as f32;
        for u in bays(len, n) {
            let o = Opening::new(u, 0.86 * bay, 0.6, 5.6, Head::Round);
            wall.pane(s.m.part(VOID), o, 0.1);
            wall.frame(s.m.part(STONE_TRIM), o, 0.35, 0.25);
            let c = wall.point(u + 0.5 * bay, 0., 0.3).xz();
            column(s.0.m.part(STONE_TRIM), c, 0.24, [0.6, 3.8], s.0.lod);
        }
    }
}

fn square_tower(s: &mut Site, body: [f32; 4], h: f32, roofed: bool) {
    let [x, z, w, d] = body;
    s.taper(DARK_BRICK, [x, z, w + 1.6, d + 1.6], 0., 5., [w, d]);
    s.block(BRICK_RED, body, 5., h);
    for (wall, len) in Wall::sides(body, s.lod) {
        battlement(s, wall, len, h);
        let rows = [
            (0.4 * h, 0.52 * h, Head::Pointed),
            (0.68 * h, 0.8 * h, Head::Pointed),
        ];
        s.window_rows([VOID, STONE_TRIM], wall, len, &rows, [6., 1.7]);
    }
    if roofed {
        s.with_finish(Finish::RoofTile, |s| {
            s.hipped(COPPO, [x, z, w - 1., d - 1.], [h, h + 0.2 * w.min(d) + 1.]);
        });
    }
}

/// A corner tower of grey stone cut in points, 25 m across, under a brick crown.
fn round_tower(s: &mut Site, c: [f32; 2]) {
    s.turn(SERIZZO, c, &[(12.6, 0.), (11., 5.), (11., 25.)]);
    s.with_finish(Finish::Brick, |s| {
        s.turn(BRICK_RED, c, &[(11., 25.), (12.2, 26.6), (12.2, 30.4)]);
    });
    s.with_finish(Finish::RoofTile, |s| {
        s.turn(COPPO, c, &[(11.4, 31.), (0.3, 36.)]);
    });
    if !s.near() {
        return;
    }
    let at = Vec2::from(c);
    // The stone's diamond points.
    let (rows, around) = (s.steps(9, 0, 0), 32);
    for i in 0..rows {
        let y = 6.2 + 2. * i as f32;
        for k in 0..around {
            let a = TAU * (k as f32 + 0.5 * (i % 2) as f32) / around as f32;
            let wall = Wall::round(at, 11.02, a, s.lod);
            let tip = wall.point(0., y, 0.35);
            let q = [(-0.8, 0.), (0., -0.8), (0.8, 0.), (0., 0.8)]
                .map(|(u, v)| wall.point(u, y + v, 0.));
            for j in 0..4 {
                let [p, r] = [q[j], q[(j + 1) % 4]];
                face(s.m.part(SERIZZO), &[p, r, tip], point(wall.out, 0.));
            }
        }
    }
    let n = s.steps(28, 14, 0);
    for k in 0..n {
        let wall = Wall::round(at, 12.2, TAU * k as f32 / n as f32, s.lod);
        s.with_finish(Finish::Brick, |s| {
            wall.bar(s.m.part(BRICK_RED), [-0.7, 0.7], [30.4, 32.4], [-0.6, 0.]);
        });
        if k % 4 == 0 {
            s.window(
                [VOID, STONE_TRIM],
                wall,
                Opening::new(0., 1.2, 27.4, 29.4, Head::Round),
            );
        }
    }
}

/// Filarete's tower, blown up in 1521 and rebuilt by Luca Beltrami in 1905: three shrinking
/// brick stages, an open lantern and a cupola, with a clock over the gate.
fn filarete(s: &mut Site) {
    let c = [1.7, 80.6];
    let lod = s.lod;
    let square = |w: f32, d: f32| [c[0], c[1], w, d];
    s.with_finish(Finish::Brick, |s| {
        s.taper(DARK_BRICK, square(25.4, 17.), 0., 4., [23.4, 17.]);
        s.block(BRICK_RED, square(23.4, 17.), 4., 33.);
        s.block(BRICK_RED, square(25., 18.6), 33., 36.);
        for (wall, len) in Wall::sides(square(25., 18.6), lod) {
            battlement(s, wall, len, 36.);
        }
        s.block(BRICK_RED, square(10.6, 10.6), 36., 49.);
        s.course(STONE_TRIM, square(10.6, 10.6), [48., 48.8], 0.5);
        for (wall, len) in Wall::sides(square(10.6, 10.6), lod) {
            battlement(s, wall, len, 49.6);
            s.window(
                [VOID, STONE_TRIM],
                wall,
                Opening::new(0., 2.6, 41., 46., Head::Pointed),
            );
        }
        s.block(BRICK_RED, square(6.4, 6.4), 49., 52.);
    });
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(COPPO, square(23.4, 17.), 36., 40.5, [10.4, 10.4]);
    });
    // The open lantern's piers, its drum and cupola.
    for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        s.block(
            STONE_TRIM,
            [c[0] + 2.4 * u, c[1] + 2.4 * v, 1.3, 1.3],
            52.,
            58.6,
        );
        s.roundel(
            STONE_TRIM,
            [c[0] + 2.7 * u, c[1] + 2.7 * v],
            &[(0.4, 59.8), (0.3, 61.6), (0., 63.)],
        );
    }
    s.block(BRONZE, square(1.8, 1.8), 53.6, 56.);
    s.block(STONE_TRIM, square(6.8, 6.8), 58.6, 59.8);
    s.turn(
        STONE_TRIM,
        c,
        &[(2.5, 59.8), (2.5, 63.4), (2.9, 63.6), (2.9, 64.2)],
    );
    s.dome_on(TILE, c, 64.2, 2.6, 3.4);
    s.roundel(BRONZE, c, &[(0.3, 67.5), (0.35, 68.4), (0.05, 71.)]);
    if !s.near() {
        return;
    }
    let city = Wall::new([c[0], c[1] + 8.5], [0., 1.], lod);
    let inner = Wall::new([c[0], c[1] - 8.5], [0., -1.], lod);
    for z in [-1., 1.] {
        let side = Wall::new([c[0] + z * 11.7, c[1]], [z, 0.], lod);
        for (lo, hi) in [(20., 23.6), (26.6, 30.)] {
            for u in [-4.4, 4.4] {
                s.window(
                    [VOID, STONE_TRIM],
                    side,
                    Opening::new(u, 2., lo, hi, Head::Pointed),
                );
            }
        }
    }
    for wall in [city, inner] {
        let gate = Opening::new(0., 5.2, 0.6, 9., Head::Pointed);
        wall.pane(s.m.part(VOID), gate, 0.1);
        wall.frame(s.m.part(STONE_TRIM), gate, 0.8, 0.4);
        for u in [-7.6, 7.6] {
            for (lo, hi) in [(10., 14.), (21., 25.)] {
                s.window(
                    [VOID, STONE_TRIM],
                    wall,
                    Opening::new(u, 2.2, lo, hi, Head::Pointed),
                );
            }
        }
        // The clock's sunburst.
        let y = 25.;
        let dial = |r: f32, d: f32| -> Vec<Vec3> {
            (0..20)
                .map(|k| Vec2::from_angle(TAU * k as f32 / 20.) * r)
                .map(|p| wall.point(p.x, y + p.y, d))
                .collect()
        };
        face(s.m.part(STONE_TRIM), &dial(2.6, 0.12), point(wall.out, 0.));
        face(
            s.m.part([204, 146, 62]),
            &dial(1.6, 0.2),
            point(wall.out, 0.),
        );
        // Saint Ambrose and Umberto I's relief under it.
        s.window(
            [DARK_BRICK, STONE_TRIM],
            wall,
            Opening::new(0., 3.6, 11.6, 16.6, Head::Flat),
        );
    }
}

const BRONZE: Colour = [84, 78, 58];
