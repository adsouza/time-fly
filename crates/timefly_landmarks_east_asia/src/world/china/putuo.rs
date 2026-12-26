//! Putuo Zongcheng at Chengde: the emperor's own Potala, built for his mother's eightieth
//! birthday. A red block on a white one, with a gold roof down inside. `+z` runs down the valley,
//! south; `+x` east.
use super::*;

const LIME_WALL: Colour = [226, 218, 200];
const RED_WALL: Colour = [158, 66, 52];
const GOLD: Colour = [214, 164, 66];
const SLOPE: Colour = [104, 112, 70];
const GLAZE_GREEN: Colour = [62, 118, 88];
const GLAZE_GOLD: Colour = [206, 158, 58];
const FLOOR: Colour = [170, 160, 140];
const HALF: Vec2 = Vec2::new(84., 118.);
/// Where the white block's front stands, the ground there, its top, and the red block's top.
const FRONT: f32 = -10.;
const FOOT: f32 = 15.;
const TERRACE: f32 = FOOT + 17.;
const TOP: f32 = FOOT + 42.5;

/// The valley's side: steps down to the south, and a hill on either hand.
fn ground(p: Vec2) -> f32 {
    let slope = FOOT * (1. - eased(-6., 108., p.y));
    let sides = 9. * eased(52., 84., p.x.abs()) * (1. - eased(40., 112., p.y));
    let behind = 16. * eased(-40., -112., p.y);
    let rough = 0.5 * (0.13 * p.x + (0.09 * p.y).sin()).sin();
    (slope + sides + behind + rough).max(LOW)
}

pub(super) fn red_platform(s: &mut Site) {
    s.land(HALF, [46, 62], ground, |p, steep| {
        Some(if p.x.abs() < 5. && p.y > FRONT {
            FLOOR
        } else if steep > 1.1 {
            [150, 138, 112]
        } else {
            SLOPE
        })
    });
    s.heap(HALF, 4., ground);
    white_block(s);
    red_block(s);
    wings(s);
    for (i, &[x, z, w, d, h]) in HOUSES.iter().enumerate() {
        flat_house(s, i, [x, z, w, d], h);
    }
    // The path up, with steps between terraces.
    for i in 0..5 {
        let z = 108. - 23. * i as f32;
        let (a, b) = (Vec2::new(0., z), Vec2::new(0., z - 19.));
        let high = |p| ground(p) + 0.35;
        s.climb(FLOOR, point(a, high(a)), point(b, high(b)), 4., 0.);
    }
    s.pines(HALF - 3., 190, [5., 10.], |p| {
        let built = (p.x.abs() < 78. && (-104. ..14.).contains(&p.y)) || p.x.abs() < 7.;
        let near = HOUSES
            .iter()
            .any(|h| (p.x - h[0]).abs() < h[2] && (p.y - h[1]).abs() < h[3]);
        (!built && !near).then(|| ground(p) - 0.2)
    });
}

/// The white halls down the slope: `[x, z, width, depth, height]`.
const HOUSES: [[f32; 5]; 11] = [
    [-24., 22., 20., 13., 9.],
    [26., 20., 24., 14., 10.],
    [-46., 38., 18., 13., 8.],
    [48., 34., 20., 12., 9.],
    [20., 50., 17., 13., 8.],
    [-26., 58., 20., 13., 9.],
    [44., 62., 18., 13., 8.],
    [-50., 72., 16., 12., 7.],
    [22., 84., 18., 13., 8.],
    [-22., 94., 18., 13., 7.],
    [50., 92., 14., 14., 8.],
];

/// A white hall with a flat roof and windows that are only painted on.
fn flat_house(s: &mut Site, i: usize, [x, z, w, d]: [f32; 4], h: f32) {
    let lo = ground(Vec2::new(x, z)) - 0.5;
    s.taper(LIME_WALL, [x, z, w, d], lo - 5., lo + h, [w - 1., d - 0.8]);
    s.block(
        RED_WALL,
        [x, z, w - 0.6, d - 0.4],
        lo + h - 0.1,
        lo + h + 0.7,
    );
    windows(s, [x, z + 0.5 * d, w], [lo + 1.6, lo + h - 0.8], [0.4, 0.4]);
    if i % 3 == 1 {
        // Five little pagodas in the five colours of the five schools.
        for k in 0..5 {
            let c = [[90, 90, 90], LIME_WALL, GOLD, GLAZE_GREEN, RED_WALL][k];
            let p = Vec2::new(x + (k as f32 - 2.) * 0.17 * w, z);
            let y = lo + h + 0.7;
            let line = [
                (1., y),
                (0.9, y + 0.8),
                (1.2, y + 1.9),
                (0.3, y + 2.6),
                (0., y + 4.4),
            ];
            s.post(c, p, &line, s.steps(8, 6, 4));
        }
    }
}

/// Rows of trapezium windows on a face looking `+z`: the wall's `[x, z, width]`, from and to what
/// height, and how much the wall leans in at the top.
fn windows(s: &mut Site, [x, z, w]: [f32; 3], [lo, hi]: [f32; 2], [lean, _]: [f32; 2]) {
    if !s.near() {
        return;
    }
    let rows = ((hi - lo) / 3.4).floor().max(1.) as usize;
    let n = (w / 4.6) as usize;
    let tall = (hi - lo) / rows as f32;
    for r in 0..rows {
        let y = lo + tall * (r as f32 + 0.3);
        let back = lean * (r as f32 + 0.8) / rows as f32;
        for i in 0..n {
            let u = x + w * ((i as f32 + 0.5) / n as f32 - 0.5) * 0.94;
            let line = [
                Vec2::new(-0.75, 0.),
                Vec2::new(0.75, 0.),
                Vec2::new(0.55, 0.5 * tall),
                Vec2::new(-0.55, 0.5 * tall),
            ];
            s.relief(RED_WALL, Vec3::new(u, y, z - back), Vec2::Y, &line, 0.12);
            if s.full() {
                let line = line.map(|p| p * 0.6 + Vec2::Y * 0.08 * tall);
                s.relief(
                    SHADE,
                    Vec3::new(u, y, z - back + 0.12),
                    Vec2::Y,
                    &line,
                    0.05,
                );
            }
        }
    }
}

fn white_block(s: &mut Site) {
    let (w, d) = (146., 92.);
    let z = FRONT - 0.5 * d;
    s.taper(LIME_WALL, [0., z, w, d], 0., TERRACE, [w - 3., d - 3.]);
    s.block(
        FLOOR,
        [0., z, w - 4., d - 4.],
        TERRACE - 0.4,
        TERRACE + 0.05,
    );
    windows(
        s,
        [0., FRONT, 0.94 * w],
        [FOOT + 2., TERRACE - 1.4],
        [1.4, 0.],
    );
    for side in [-1., 1.] {
        // Stairs up the front from both ends, behind a parapet.
        let foot = Vec3::new(side * 46., FOOT + 0.4, FRONT + 2.);
        let head = Vec3::new(side * 6., TERRACE, FRONT + 2.);
        s.climb(LIME_WALL, foot, head, 3.6, FOOT - 2.);
    }
    s.block(LIME_WALL, [0., FRONT + 2., 12.4, 3.6], FOOT - 2., TERRACE);
    for side in [-1., 1.] {
        s.block(
            LIME_WALL,
            [side * 0.5 * (w - 4.), z, 1., d - 4.],
            TERRACE - 0.5,
            TERRACE + 1.3,
        );
    }
}

/// The red block, hollow, with the gold hall down in its court.
fn red_block(s: &mut Site) {
    const W: f32 = 59.7;
    let front = FRONT - 11.;
    let z = front - 0.5 * W;
    let deep = 11.;
    for side in [-1., 1.] {
        s.wall_leaning([side * 0.5 * (W - deep), z, deep, W], [2.2, 2.4]);
        s.wall_leaning(
            [0., z + side * 0.5 * (W - deep), W - 1.4 * deep, deep],
            [0., 2.2],
        );
    }
    windows(
        s,
        [0., front, W - 4.],
        [TERRACE + 1.5, TOP - 2.6],
        [1.1, 0.],
    );
    // A ladder of glazed niches up the middle, a Buddha in each.
    for i in 0..6 {
        let y = TERRACE + 2.4 + 3.6 * i as f32;
        let at = Vec3::new(0., y, front - 0.15 * i as f32);
        let c = [GLAZE_GOLD, GLAZE_GREEN][i % 2];
        s.relief(c, at + Vec3::Y * 0.3, Vec2::Y, &panel(3.4, 2.7), 0.34);
        s.relief(
            SHADE,
            at + Vec3::new(0., 0.6, 0.34),
            Vec2::Y,
            &panel(2., 1.8),
            0.05,
        );
        s.relief(
            GLAZE_GOLD,
            at + Vec3::new(0., 0.7, 0.39),
            Vec2::Y,
            &panel(0.9, 1.3),
            0.3,
        );
        s.block(c, [0., at.z + 0.4, 4.2, 1.], y + 3., y + 3.36);
    }
    // Battlements of glazed tiles.
    for side in [-1., 1.] {
        s.block(
            GLAZE_GOLD,
            [0., z + side * (0.5 * W - 1.6), W - 2.4, 0.8],
            TOP - 1.1,
            TOP,
        );
        s.block(
            GLAZE_GOLD,
            [side * (0.5 * W - 1.6), z, 0.8, W - 2.4],
            TOP - 1.1,
            TOP,
        );
    }
    let c = Vec2::new(0., z);
    let y = TERRACE + 5.;
    s.block(FLOOR, [0., z, 38., 38.], TERRACE - 1., y);
    s.block(RED, [0., z, 18., 18.], y, y + 11.);
    s.swept_roof(GOLD, c, Vec2::splat(12.4), 7., [y + 8.4, 2.4]);
    s.block(RED, [0., z, 14., 14.], y + 10., y + 13.);
    s.swept_roof(GOLD, c, Vec2::splat(9.4), 0.4, [y + 13., 7.]);
    let top = y + 20.;
    s.post(
        GOLD,
        c,
        &[
            (0.9, top - 0.6),
            (1.1, top + 0.5),
            (0.5, top + 1.2),
            (0., top + 2.4),
        ],
        8,
    );
}

impl Site<'_> {
    /// A stretch of the red block over `[x, z, l, w]`, less wide at the top by `lean`.
    fn wall_leaning(&mut self, [x, z, l, w]: [f32; 4], lean: [f32; 2]) {
        let small = [l - lean[0] * 0.5, w - lean[1] * 0.5];
        self.taper(RED_WALL, [x, z, l, w], TERRACE, TOP - 0.9, small);
    }
}

fn panel(w: f32, h: f32) -> [Vec2; 4] {
    let w = 0.5 * w;
    [
        Vec2::new(-w, 0.),
        Vec2::new(w, 0.),
        Vec2::new(w, h),
        Vec2::new(-w, h),
    ]
}

/// The lower red block to the east, with its theatre, and the pavilions on the corners.
fn wings(s: &mut Site) {
    let z = FRONT - 34.;
    s.taper(
        RED_WALL,
        [51., z, 32., 48.],
        TERRACE - 1.,
        TERRACE + 13.,
        [31., 46.],
    );
    windows(
        s,
        [51., z + 24., 30.],
        [TERRACE + 1., TERRACE + 12.],
        [0.9, 0.],
    );
    s.taper(
        LIME_WALL,
        [-52., z - 4., 30., 40.],
        TERRACE - 1.,
        TERRACE + 8.,
        [29., 38.6],
    );
    windows(
        s,
        [-52., z + 16., 28.],
        [TERRACE + 1., TERRACE + 7.4],
        [0.6, 0.],
    );
    for (x, z, y, n, c) in [
        (-23., FRONT - 63., TOP - 1., 6, GOLD),
        (56., FRONT - 50., TERRACE + 13., 8, GOLD),
        (-54., FRONT - 44., TERRACE + 8., 4, GLAZE_GOLD),
    ] {
        let p = Vec2::new(x, z);
        s.post(RED, p, &[(2.3, y), (2.2, y + 3.6)], n);
        let roof = [
            (3.8, y + 3.5),
            (2.7, y + 4.4),
            (1.5, y + 5.6),
            (0.5, y + 7.),
            (0., y + 8.2),
        ];
        s.with_finish(Finish::RoofTile, |s| s.post(c, p, &roof, n));
    }
}
