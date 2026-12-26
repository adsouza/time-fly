//! The Tomioka Silk Mill of 1872: two brick warehouses for a year of cocoons and, between them, a
//! hall where a hundred and fifty women at a time unwound them, all in a timber frame filled with
//! brick. `+x` runs along the reeling hall, a little south of east; `+z` is south, to the river.
use super::*;

const HALF: Vec2 = Vec2::new(105., 106.);
const FRAME: Colour = [150, 128, 104];
const BRICKS: Colour = [168, 92, 70];
const PANE: Colour = [72, 84, 90];
const WHITE: Colour = [226, 224, 214];
const SHUTTER: Colour = [186, 190, 182];
const GROUND: Colour = [176, 166, 142];
const LAWN: Colour = [118, 142, 82];
const IRON: Colour = [96, 90, 86];
const CONCRETE: Colour = [178, 174, 164];

pub(super) fn mill(s: &mut Site) {
    let first = s.phase == Some("first");
    s.block(GROUND, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    s.block(LAWN, [-23., -52., 96., 60.], 0., LOW + 0.08);
    // The warehouses, 104 metres long, with galleries on the sides that look at the yard.
    warehouse(s, [49.2, -42.1, 12.3, 104.4], -1.);
    warehouse(s, [-88.1, -42.3, 12.3, 104.4], 1.);
    reeling(s);
    let brick = |s: &mut Site, at: [f32; 4], eaves: f32| {
        framed(s, at, LOW + eaves);
        let [x, z, l, w] = at;
        s.tiled([x, z, l + 1.6, w + 1.6], LOW + eaves, 0.3 * l.min(w));
    };
    brick(s, [-23.7, -1.3, 12., 30.], 6.);
    bungalow(s, [56., 80., 31., 31.]);
    bungalow(s, [78.4, -35.9, 11., 23.]);
    bungalow(s, [84.3, 1.5, 19., 16.]);
    tank(s);
    if first {
        let line = [(2.4, 0.), (1.6, 12.), (1.1, 36.), (1.3, 36.4), (1.3, 37.)];
        s.post(IRON, Vec2::new(-12., 1.), &line, s.steps(14, 10, 6));
    } else {
        later(s);
    }
    for i in 0..s.steps(26, 20, 10) {
        let p = Vec2::new(-68. + 100. * spread(i * 7), -76. + 46. * spread(i * 5 + 1));
        let clear = p.x > -76. && p.x < 36. && (first || p.y < -48. || p.x > 42.);
        if clear {
            s.tree(p, LOW, 5. + 4. * spread(i));
        }
    }
}

impl Site<'_> {
    /// A pitched roof of grey tiles.
    fn tiled(&mut self, at: [f32; 4], eaves: f32, rise: f32) {
        self.with_finish(Finish::RoofTile, |s| s.ridged(TILE, at, eaves, rise));
    }
}

/// Brick walls up to `top` between the posts of a timber frame.
fn framed(s: &mut Site, at: [f32; 4], top: f32) {
    let [x, z, l, w] = at;
    s.block(GRANITE, [x, z, l + 0.3, w + 0.3], 0., LOW + 0.5);
    s.with_finish(Finish::Brick, |s| s.block(BRICKS, at, LOW + 0.5, top));
    if !s.near() {
        return;
    }
    for wall in Site::sides(at) {
        let long = (wall[1] - wall[0]).length();
        let n = (long / 3.7).round() as usize;
        let way = (wall[1] - wall[0]) / long;
        // Posts at the ends of the bays: openings in the wall that are made of wood.
        let half = way * 0.5 * long / n as f32;
        s.openings_in(
            FRAME,
            [wall[0] - half, wall[1] + half],
            n + 1,
            0.34,
            [LOW + 0.5, top],
        );
    }
}

/// A warehouse of two storeys, `side` being the way its gallery looks.
fn warehouse(s: &mut Site, at: [f32; 4], side: f32) {
    let [x, z, l, w] = at;
    let (floor, top) = (LOW + 5.6, LOW + 10.6);
    framed(s, at, top);
    s.tiled([x, z, l + 2., w + 2.], top, 4.2);
    if s.near() {
        for (lo, hi) in [(LOW + 1.8, LOW + 4.4), (LOW + 7., LOW + 9.4)] {
            for wall in Site::sides(at) {
                let n = ((wall[1] - wall[0]).length() / 3.7).round() as usize;
                s.openings_in(SHUTTER, wall, n, 1.9, [lo, hi]);
                s.lifted(PANE, wall, n, 1., [lo + 0.1, hi - 0.1]);
            }
        }
        for y in [floor, top - 0.4] {
            s.block(FRAME, [x, z, l + 0.24, w + 0.24], y, y + 0.36);
        }
    }
    // The gallery along the yard, on white posts.
    let g = x + side * (0.5 * l + 1.5);
    s.block(FRAME, [g, z, 3., w], floor, floor + 0.25);
    s.block(TILE, [g + 0.2 * side, z, 3.6, w + 1.], top - 0.3, top);
    let edge = g + 1.35 * side;
    for i in 0..=s.steps(28, 14, 7) {
        let v = w * (i as f32 / s.steps(28, 14, 7) as f32 - 0.5);
        s.block(WHITE, [edge, z + v, 0.24, 0.24], LOW, top - 0.3);
    }
    s.block(WHITE, [edge, z, 0.1, w], floor + 1.1, floor + 1.24);
    // The arch in the middle, with the year on its keystone.
    s.block(DARK, [x, z + 8., l + 0.3, 3.6], LOW, LOW + 3.6);
    s.block(GRANITE, [x, z + 8., l + 0.4, 0.5], LOW + 3.5, LOW + 4.3);
}

impl Site<'_> {
    /// As `openings_in`, a hand's breadth further out.
    fn lifted(&mut self, c: Colour, [a, b]: [Vec2; 2], n: usize, wide: f32, y: [f32; 2]) {
        let out = -(b - a).normalize_or_zero().perp() * 0.05;
        self.openings_in(c, [a + out, b + out], n, wide, y);
    }
}

/// The reeling hall: 140 metres of glass, and a raised ridge to let the steam out.
fn reeling(s: &mut Site) {
    let at = [-20.3, 23.3, 140.4, 12.3];
    let [x, z, l, w] = at;
    let top = LOW + 7.6;
    framed(s, at, top);
    if s.near() {
        for wall in Site::sides(at) {
            let n = ((wall[1] - wall[0]).length() / 3.7).round() as usize;
            s.openings_in(WHITE, wall, n, 3.1, [LOW + 1.4, LOW + 6.6]);
            s.lifted(PANE, wall, 2 * n, 1.36, [LOW + 1.6, LOW + 4.4]);
            s.lifted(PANE, wall, 2 * n, 1.36, [LOW + 4.6, LOW + 6.4]);
        }
    }
    s.tiled([x, z, l + 1.8, w + 1.8], top, 3.7);
    s.block(FRAME, [x, z, l - 14., 2.6], top + 2.6, top + 4.);
    if s.near() {
        s.glazed(DARK, [x, z, l - 14., 2.6], 2., 1.3, [top + 3.3, top + 3.9]);
    }
    s.tiled([x, z, l - 13., 4.2], top + 4., 1.1);
    s.block(BRICKS, [x + 74., z, 9., 9.], 0., LOW + 6.);
    s.tiled([x + 74.6, z, 10.4, 10.4], LOW + 6., 2.8);
}

/// A house for the French: one floor, raised on posts, with a deep porch all round.
fn bungalow(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    let (floor, eaves) = (LOW + 1.5, LOW + 5.2);
    s.block(FRAME, [x, z, l, w], floor - 0.3, floor);
    s.block(GRANITE, [x, z, l - 5., w - 5.], 0., floor - 0.3);
    let walls = [x, z, l - 5.4, w - 5.4];
    s.block(WHITE, walls, floor, eaves);
    if s.near() {
        s.glazed(PANE, walls, 3.4, 1.3, [floor + 0.4, floor + 2.7]);
    }
    let bays = |v: f32| (v / 3.8).round() as usize;
    s.posts(
        WHITE,
        [x, z, l - 0.6, w - 0.6],
        [0., eaves],
        [bays(l), bays(w)],
        0.26,
    );
    let look = Style {
        roof: TILE,
        ..TEMPLE
    };
    let (half, along) = (0.5 * Vec2::new(l, w) + 0.7, l >= w);
    let spare = (0.5 * (l - w)).abs();
    let turn = if along { 0. } else { 0.5 * PI };
    let half = if along { half } else { half.yx() };
    s.placed(Vec2::new(x, z), turn, |s| {
        s.hosho(
            look,
            Vec2::ZERO,
            half,
            spare + 0.6,
            [eaves - 0.2, 0.3 * l.min(w)],
        );
    });
}

/// The tank of riveted iron, built like a ship's side in Yokohama, that held the mill's water.
fn tank(s: &mut Site) {
    let n = s.steps(28, 18, 10);
    let line = [
        (7., LOW + 1.4),
        (7., LOW + 4.),
        (6.6, LOW + 4.),
        (6.6, LOW + 3.6),
        (0., LOW + 3.6),
    ];
    s.post(
        GRANITE,
        Vec2::new(-53.7, 0.1),
        &[(7.2, 0.), (7.2, LOW + 1.4)],
        n,
    );
    s.post(IRON, Vec2::new(-53.7, 0.1), &line, n);
}

/// What was added by about 1940: sheds of iron and wood, dormitories, and a taller chimney.
fn later(s: &mut Site) {
    let line = [(1.9, 0.), (1.2, 37.), (1.35, 37.2), (1.35, 37.6)];
    s.post(CONCRETE, Vec2::new(-12., -4.), &line, s.steps(16, 10, 6));
    let boards: Colour = [150, 136, 116];
    for (at, eaves) in [
        ([6.8, -37.4, 60., 11.], 4.6),
        ([32.5, -6.2, 12., 38.], 5.2),
        ([17.6, -6.7, 8.4, 38.], 4.4),
        ([-20.7, 42.5, 142., 9.4], 4.4),
        ([-34.3, 55.9, 86., 5.4], 3.6),
        ([-54.6, -23., 38., 10.6], 7.6),
        ([-45.1, 86.4, 53., 8.8], 6.),
        ([-45.5, 72.2, 53., 11.], 6.),
        ([24.3, 70.9, 22., 10.6], 5.6),
        ([87.6, 72.4, 22., 6.], 3.6),
        ([82.6, 57.7, 13., 9.6], 3.8),
        ([75.2, -20., 9.4, 18.], 5.8),
    ] {
        s.block(boards, at, 0., LOW + eaves);
        if s.near() {
            s.glazed(PANE, at, 3.4, 2., [LOW + 1.2, LOW + 2.9]);
            if eaves > 5.5 {
                s.glazed(PANE, at, 3.4, 2., [LOW + 4.1, LOW + 5.3]);
            }
        }
        let [x, z, l, w] = at;
        s.tiled([x, z, l + 1.2, w + 1.2], LOW + eaves, 0.3 * l.min(w));
    }
}
