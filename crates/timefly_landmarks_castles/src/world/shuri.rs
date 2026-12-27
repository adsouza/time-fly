//! Shuri, the castle of the kings of Ryukyu, red as a boiled lobster, on a hill of coral. Its
//! great hall has burnt down five times. `+z` is the front, a little south of west.
use super::east_asia::Style;
use super::japan_roof::{self as roof, Cover};
use super::*;

const GILT: Colour = [222, 180, 78];
const LIME: Colour = [234, 230, 218];
const TRUNK: Colour = [112, 84, 62];
const WOOD: Colour = [122, 94, 68];

const HALF: Vec2 = Vec2::new(84., 88.);
const YARD: f32 = LOW + 0.05;
/// The great hall's middle, and its size.
const HALL: [f32; 4] = [5., -38.5, 29., 17.];
const CORAL: Colour = [196, 186, 162];
const LACQUER: Colour = [168, 54, 40];
const RED_TILE: Colour = [178, 98, 72];
const PAINTED: Style = Style {
    post: LACQUER,
    wall: [150, 48, 38],
    roof: RED_TILE,
    laid: Finish::RoofTile,
    gable: [176, 60, 44],
    trim: LIME,
};
/// The kings' own rooms and the offices.
const BARE: Style = Style {
    post: WOOD,
    wall: [168, 128, 88],
    roof: RED_TILE,
    laid: Finish::RoofTile,
    gable: LIME,
    trim: LIME,
};
/// The castle before there were red tiles.
const SHINGLED: Style = Style {
    post: [142, 104, 72],
    wall: [176, 142, 100],
    roof: [128, 112, 92],
    laid: Finish::Timber,
    gable: [176, 142, 100],
    trim: [128, 112, 92],
};

/// The wall of the inner castle, curved so that nothing can hide at its foot.
const WALL: [[f32; 2]; 14] = [
    [-34., 58.],
    [-52., 44.],
    [-66., 16.],
    [-70., -10.],
    [-60., -42.],
    [-44., -70.],
    [-16., -82.],
    [26., -84.],
    [58., -78.],
    [76., -52.],
    [78., -18.],
    [74., 20.],
    [60., 48.],
    [36., 60.],
];

pub(super) fn castle(s: &mut Site) {
    let state = s.phase.unwrap_or("now");
    s.block([124, 132, 80], [0., 0., 168., 176.], 0., LOW);
    coral_wall(s);
    match state {
        "campus" => return campus(s),
        "shingled" => {
            court(s, [CORAL, [184, 172, 146]]);
            great_hall(s, SHINGLED, false);
            offices(s, SHINGLED);
        }
        "works" => {
            court(s, [CORAL, [184, 172, 146]]);
            works(s);
        }
        _ => {
            court(s, [[168, 84, 66], [206, 190, 164]]);
            great_hall(s, PAINTED, true);
            offices(s, BARE);
        }
    }
    s.trees_of_the_south(26, |p| {
        let inside = Vec2::new((p.x - 6.) / 66., (p.y + 14.) / 62.).length();
        inside > 0.86 && inside < 0.98 && p.y < 34.
    });
}

/// Walls of coral limestone, six metres high and as thick at the foot as a room.
fn coral_wall(s: &mut Site) {
    let ring = s.smooth_ring(&WALL);
    let n = ring.len();
    s.with_finish(Finish::Stone, |s| {
        for i in 0..n {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            // The way in is in the front, where the gate is.
            let mid = 0.5 * (a + b);
            if mid.y > 40. && mid.x.abs() < 22. {
                continue;
            }
            s.walling(CORAL, [a, b], 4.2, [0., LOW + 2.6]);
            s.walling(CORAL, [a, b], 3.4, [LOW + 2.6, LOW + 5.2]);
            s.walling(CORAL, [a, b], 1., [LOW + 5.2, LOW + 6.4]);
        }
        // The gate in it: an arch in the wall, and a wooden room on top.
        for v in [-1., 1.] {
            s.block(CORAL, [v * 13., 60., 20., 7.], 0., LOW + 6.);
            let horn = [
                (1., LOW + 6.),
                (0.9, LOW + 7.),
                (0.3, LOW + 7.8),
                (0., LOW + 8.2),
            ];
            s.post(CORAL, Vec2::new(v * 22., 60.), &horn, 6);
        }
        s.block(CORAL, [0., 60., 6.4, 7.], LOW + 3.8, LOW + 6.);
    });
}

impl Site<'_> {
    /// A closed line through `corners` with no corners in it.
    fn smooth_ring(&self, corners: &[[f32; 2]]) -> Vec<Vec2> {
        let n = corners.len();
        let k = self.steps(4, 3, 2);
        let at = |i: usize| Vec2::from(corners[i % n]);
        (0..n * k)
            .map(|j| {
                let (i, t) = (j / k + n, (j % k) as f32 / k as f32);
                let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
                0.5 * (2. * b
                    + (c - a) * t
                    + (2. * a - 5. * b + 4. * c - d) * t * t
                    + (3. * b - a - 3. * c + d) * t * t * t)
            })
            .collect()
    }

    /// Round low trees with dark leaves, where `keep` lets them stand.
    fn trees_of_the_south(&mut self, n: usize, keep: impl Fn(Vec2) -> bool) {
        let mut i = 0;
        let mut set = 0;
        while set < n && i < 40 * n {
            let p = 2. * HALF * (Vec2::new(spread(i * 13 + 5), spread(i * 29 + 3)) - 0.5);
            i += 1;
            if !keep(p) {
                continue;
            }
            set += 1;
            let r = 2.2 + 1.4 * spread(i * 7);
            let k = self.steps(8, 6, 5);
            self.post(TRUNK, p, &[(0.3, 0.), (0.22, LOW + 2.4)], 5);
            let crown = [
                (0.7 * r, LOW + 1.4),
                (r, LOW + 2.8),
                (0.7 * r, LOW + 4.),
                (0., LOW + 4.8),
            ];
            self.post([74, 104, 58], p, &crown, k);
        }
    }
}

/// The court where the officials stood in rows: stripes of two colours, a little off square, and a
/// way up the middle for the king.
fn court(s: &mut Site, [a, b]: [Colour; 2]) {
    s.block(b, [4., -6., 42., 38.], 0., YARD);
    for i in 0..7 {
        let x = -13.6 + 5.8 * i as f32;
        if (x - 5.).abs() > 2.6 {
            s.block(a, [x, -6., 2.9, 38.], 0., YARD + 0.05);
        }
    }
    s.block(a, [5., -6., 3.4, 38.], 0., YARD + 0.12);
    s.block(CORAL, [0., 42., 24., 32.], 0., YARD);
}

/// Seiden: two storeys outside and three inside, a bowed gable over the steps, and dragons on
/// every part that will hold one.
fn great_hall(s: &mut Site, st: Style, dragons: bool) {
    let [x, z, l, w] = HALL;
    let lo = LOW + 1.5;
    s.block(CORAL, [x, z, l + 5., w + 5.], 0., lo);
    let front = z + 0.5 * w;
    for (u, wide) in [(0., 7.), (-9.4, 3.), (9.4, 3.)] {
        s.climb(
            CORAL,
            Vec3::new(x + u, LOW, front + 6.4),
            Vec3::new(x + u, lo, front + 2.4),
            wide,
            0.,
        );
    }
    s.shut_room(st, HALL, [lo, lo + 4.2], 11);
    s.block(st.post, [x, z, l + 1.6, w + 1.6], lo + 4.2, lo + 4.8);
    let cover = s.cover(st);
    s.placed(Vec2::new(x, z), 0., |s| {
        let y = lo + 4.8;
        let half = 0.5 * Vec2::new(l, w);
        roof::skirt(&mut s.m, cover, half + 2.7, y, half - 0.7, y + 1.9);
        s.m.collide(Vec3::Y * (y + 0.7), Vec3::new(l + 4., 1.3, w + 4.));
    });
    let up = lo + 6.4;
    let (l2, w2) = (l - 1.6, w - 1.6);
    s.shut_room(st, [x, z, l2, w2], [up, up + 2.8], 11);
    s.block(st.post, [x, z, l2 + 1.4, w2 + 1.4], up + 2.8, up + 3.3);
    s.irimoya(st, [x, z, l2, w2], up + 3.3, [2.4, 5.6]);
    // The porch: four posts and the bowed gable that Ryukyu and Japan both liked.
    for u in [-5., -1.9, 1.9, 5.] {
        s.block(st.post, [x + u, front + 3.2, 0.6, 0.6], lo - 0.2, lo + 6.6);
    }
    s.block(st.post, [x, front + 3.2, 11., 0.6], lo + 6., lo + 6.7);
    let bowed = Cover {
        gable: if dragons { [188, 70, 48] } else { st.wall },
        ..cover
    };
    let at = Vec3::new(x, lo + 6.6, front + 3.4);
    roof::gable(&mut s.m, bowed, at, 0.5 * PI, Vec3::new(13., 3., 6.4), true);
    s.m.collide(Vec3::new(x, lo + 7.6, front + 1.4), Vec3::new(9., 1.6, 5.));
    if !dragons {
        return;
    }
    s.block(GILT, [x, front + 3.52, 2.2, 0.1], lo + 7.1, lo + 8.3);
    for u in [-1., 1.] {
        s.block(
            GILT,
            [x + u * 3., front + 3.52, 2.4, 0.1],
            lo + 7.,
            lo + 7.7,
        );
        // The two stone dragons beside the steps, four metres tall, with no legs to speak of.
        s.stone_dragon(Vec2::new(x + u * 4.7, front + 5.6), LOW, 4.1, u);
        // And the ones on the roof, which are made of tile.
        let ridge = up + 8.9;
        let end = Vec2::new(x + u * 12., z);
        s.dragon_head(end, ridge, 2.4, u);
    }
    s.dragon_head(Vec2::new(x, front + 2.6), lo + 9.6, 2., 1.);
}

impl Site<'_> {
    /// A pillar that is a dragon: a coiled body with its head turned toward its brother.
    fn stone_dragon(&mut self, p: Vec2, lo: f32, h: f32, side: f32) {
        let c = [184, 178, 160];
        self.block(c, [p.x, p.y, 0.9, 0.9], lo - 0.2, lo + 0.5);
        let n = self.steps(14, 8, 4);
        let at = |t: f32| {
            let a = TAU * 1.6 * t;
            let r = 0.24 * (1. - 0.4 * t);
            Vec3::new(
                p.x + r * a.cos(),
                lo + 0.4 + 0.76 * h * t,
                p.y + r * a.sin(),
            )
        };
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|k| k as f32 / n as f32);
            self.rod(c, at(a), at(b), 0.25 - 0.07 * a);
        }
        self.m
            .collide(Vec3::new(p.x, lo + 0.5 * h, p.y), Vec3::new(0.8, h, 0.8));
        let head = Vec3::new(p.x - side * 0.22, lo + 0.88 * h, p.y);
        self.block(c, [head.x, head.z, 0.86, 0.44], head.y - 0.24, head.y + 0.2);
        for v in [-0.14, 0.14] {
            let from = head + Vec3::new(side * 0.2, 0.15, v);
            self.rod(c, from, from + Vec3::new(side * 0.4, 0.32, v), 0.06);
        }
    }

    /// A tile dragon's head and neck, `h` high, looking along `+z`.
    fn dragon_head(&mut self, p: Vec2, lo: f32, h: f32, side: f32) {
        let c = [206, 142, 88];
        self.taper(
            c,
            [p.x, p.y, 0.5 * h, 0.6 * h],
            lo - 0.4,
            lo + 0.62 * h,
            [0.36 * h, 0.4 * h],
        );
        self.block(
            c,
            [p.x, p.y + 0.24 * h, 0.4 * h, 0.72 * h],
            lo + 0.5 * h,
            lo + 0.78 * h,
        );
        for v in [-1., 1.] {
            let from = Vec3::new(p.x + v * 0.12 * h, lo + 0.74 * h, p.y);
            let to = from + Vec3::new(v * 0.14 * h, 0.3 * h, -0.24 * h * side.abs());
            self.rod(c, from, to, 0.05 * h);
        }
    }
}

/// The gate with three doors, the two long halls either side of the court, and the houses behind,
/// where the king's family lived and no other man could go.
fn offices(s: &mut Site, st: Style) {
    let red = Style {
        post: st.post,
        ..if st.laid == Finish::RoofTile {
            PAINTED
        } else {
            st
        }
    };
    let lo = LOW + 0.8;
    // Hōshinmon.
    let gate = [-3., 21.5, 50., 8.];
    s.block(CORAL, [-3., 21.5, 53., 11.], 0., lo);
    for (x, l) in [
        (-19.5, 17.),
        (16.5, 11.),
        (-6.6, 1.2),
        (-0.6, 1.2),
        (5.4, 1.2),
    ] {
        s.shut_room(
            red,
            [x + 1., 21.5, l, 7.],
            [lo, lo + 4.],
            (l / 2.8).max(1.) as usize,
        );
    }
    s.block(red.post, [gate[0], gate[1], 50., 8.], lo + 4., lo + 4.7);
    s.irimoya(red, gate, lo + 4.7, [1.6, 3.8]);
    s.block(red.post, [2., 21.5, 14., 7.4], lo + 7., lo + 8.6);
    s.irimoya(red, [2., 21.5, 14., 6.], lo + 8.6, [1.6, 3.2]);
    for z in [28.4, 14.6] {
        let v = if z > 21. { 1. } else { -1. };
        s.climb(
            CORAL,
            Vec3::new(1.4, LOW, z + v * 1.),
            Vec3::new(1.4, lo, z - v * 1.4),
            14.,
            0.,
        );
    }
    // Hokuden for the envoys of China, Nanden for the men from Satsuma, on opposite sides.
    let halls: [([f32; 4], f32, Style, usize); 6] = [
        ([-26.4, -8.5, 32., 10.], 0.5, red, 11),
        ([34.6, -4.5, 34., 10.], -0.5, st, 10),
        ([31., -54., 11., 34.], 0., st, 4),
        ([45., -62., 12., 18.], 0., st, 4),
        ([55., -2., 28., 9.], -0.5, st, 8),
        ([-14., -68., 10., 10.], 0., st, 3),
    ];
    for (i, ([x, z, l, w], turn, st, bays)) in halls.into_iter().enumerate() {
        s.placed(Vec2::new(x, z), turn * PI, |s| {
            let at = [0., 0., l, w];
            let floor = LOW + 0.9;
            s.block(CORAL, [0., 0., l + 2., w + 2.], 0., LOW + 0.4);
            s.block(st.post, [0., 0., l + 0.6, w + 0.6], LOW, floor);
            s.shut_room(st, at, [floor, floor + 3.6], bays);
            if i == 3 {
                // The house with two floors.
                s.block(st.post, [0., 0., l + 1.6, w + 1.6], floor + 3.6, floor + 4.);
                s.shut_room(
                    st,
                    [0., 0., l - 2., w - 2.],
                    [floor + 4., floor + 6.8],
                    bays,
                );
                s.irimoya(st, [0., 0., l - 2., w - 2.], floor + 6.8, [1.8, 3.8]);
            } else {
                s.irimoya(st, at, floor + 3.6, [1.8, 0.24 * l.min(w) + 1.6]);
            }
        });
    }
}

/// Where the castle was, from 1950: the first university of the islands.
fn campus(s: &mut Site) {
    let wall = [214, 210, 198];
    for ([x, z, l, w], floors) in [
        ([4., -44., 46., 12.], 3),
        ([-34., -10., 12., 44.], 2),
        ([40., -8., 12., 46.], 2),
        ([4., 26., 40., 11.], 2),
    ] {
        let top = LOW + 3.5 * floors as f32;
        s.block(wall, [x, z, l, w], 0., top);
        s.block([188, 184, 172], [x, z, l + 1.6, w + 1.6], top, top + 0.4);
        for k in 0..floors {
            let y = LOW + 3.5 * k as f32;
            // Long windows, with a shelf over each row to keep out the sun.
            let glass = [92, 110, 118];
            let long = l > w;
            let (gl, gw) = if long {
                (l - 2., w + 0.1)
            } else {
                (l + 0.1, w - 2.)
            };
            s.block(glass, [x, z, gl, gw], y + 1.1, y + 2.6);
            let (cl, cw) = if long { (l, w + 1.6) } else { (l + 1.6, w) };
            s.block(wall, [x, z, cl, cw], y + 2.8, y + 3.);
            if !s.near() {
                continue;
            }
            let n = (l.max(w) / 3.6) as usize;
            for i in 0..=n {
                let u = (l.max(w) - 0.5) * (i as f32 / n as f32 - 0.5);
                let at = if long {
                    [x + u, z, 0.5, w + 0.3]
                } else {
                    [x, z + u, l + 0.3, 0.5]
                };
                s.block(wall, at, y, y + 3.);
            }
        }
    }
    s.block([176, 168, 142], [4., -8., 5., 58.], 0., LOW + 0.1);
    s.block([176, 168, 142], [4., -10., 52., 4.], 0., LOW + 0.12);
    s.trees_of_the_south(34, |p| {
        let q = p - Vec2::new(4., -9.);
        q.x.abs() < 28. && q.y.abs() < 26. && q.x.abs() > 5. && q.y.abs() > 6.
            || p.x < -44. && p.x > -56. && p.y.abs() < 30.
            || p.x > 50. && p.x < 66. && p.y.abs() < 34.
    });
}

/// The great hall in 1991, a year before it was done: a frame of posts and beams under a steel
/// shed with no walls.
fn works(s: &mut Site) {
    let [x, z, l, w] = HALL;
    let lo = LOW + 1.5;
    s.block(CORAL, [x, z, l + 5., w + 5.], 0., lo);
    let fresh = [206, 170, 118];
    for (k, y) in [lo, lo + 4.8].into_iter().enumerate() {
        let shrink = 1.6 * k as f32;
        s.posts(
            fresh,
            [x, z, l - shrink, w - shrink],
            [y, y + 4.8],
            [11, 6],
            0.5,
        );
        for i in 1..s.steps(11, 6, 3) {
            let n = s.steps(11, 6, 3) as f32;
            let u = (l - shrink) * (i as f32 / n - 0.5);
            s.block(fresh, [x + u, z, 0.4, w - shrink], y + 4.3, y + 4.8);
        }
    }
    for i in 0..s.steps(12, 8, 4) {
        let n = (s.steps(12, 8, 4) - 1) as f32;
        let u = (l - 2.) * (i as f32 / n - 0.5);
        let head = Vec3::new(x + u, lo + 14.4, z);
        for v in [-1., 1.] {
            s.rod(fresh, head, Vec3::new(x + u, lo + 9.6, z + v * 9.6), 0.16);
        }
    }
    s.block(fresh, [x, z, l - 1., 0.4], lo + 14.2, lo + 14.7);
    let steel = [150, 158, 162];
    for i in 0..5 {
        let u = 40. * (i as f32 / 4. - 0.5);
        for v in [-14., 14.] {
            s.block(steel, [x + u, z + v, 0.6, 0.6], 0., lo + 17.);
        }
        s.block(steel, [x + u, z, 0.4, 28.], lo + 16.4, lo + 17.);
    }
    s.taper(
        [196, 200, 198],
        [x, z, 43., 31.],
        lo + 17.,
        lo + 20.4,
        [43., 0.6],
    );
    // Timber waiting its turn.
    for (i, p) in [[-22., -20.], [-22., 4.], [34., -14.], [30., 12.]]
        .into_iter()
        .enumerate()
    {
        for k in 0..3 {
            let y = LOW + 0.6 * k as f32;
            let l = 9. - 1.2 * i as f32;
            s.block(
                fresh,
                [p[0], p[1], 3.4 - 0.7 * k as f32, l],
                y - 0.1,
                y + 0.56,
            );
        }
    }
}
