//! Tianluokeng: four round houses and a square one on a hillside, which everybody calls "four
//! dishes and a soup". A whole clan lives in each. `+x` is east.
use super::*;

const MUD: Colour = [196, 164, 112];
const TERRACE: Colour = [112, 134, 70];
const WOOD: Colour = [112, 78, 54];
const HALF: Vec2 = Vec2::new(108., 66.);

/// `[x, z, half its length, half its width]`: Zhenchang, Wenchang, Hechang and Ruiyun.
const ROUND: [[f32; 4]; 4] = [
    [-47., -33., 16., 16.],
    [-70., 17., 21., 15.],
    [57., -20., 17., 17.],
    [33., 11., 17., 17.],
];
const SOUP: Vec2 = Vec2::new(8., -20.);

pub(super) fn cluster(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(TERRACE, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    // Steps of rice at the foot of the houses.
    for i in 0..4 {
        let z = 40. + 6.5 * i as f32;
        let w = 2. * HALF.x - 12.;
        s.block(YARD, [0., z, w, 0.7], 0., LOW + 1.1 - 0.2 * i as f32);
        s.block(PADDY, [0., z - 3., w, 5.4], 0., LOW + 0.9 - 0.2 * i as f32);
    }
    s.block(YARD, [0., -9., 176., 78.], 0., LOW + 0.12);
    let [zhenchang, wenchang, hechang, ruiyun] = ROUND;
    match phase {
        "first" => square_house(s, SOUP, 15.5),
        "burnt" => {
            burnt(s, SOUP, 15.5);
            for at in [zhenchang, hechang, ruiyun] {
                round_house(s, at);
            }
        }
        _ => {
            square_house(s, SOUP, 15.5);
            for at in [zhenchang, wenchang, hechang, ruiyun] {
                round_house(s, at);
            }
        }
    }
    let taken = |p: Vec2| {
        ROUND
            .iter()
            .any(|r| p.distance(Vec2::new(r[0], r[1])) < r[2] + 6.)
            || p.distance(SOUP) < 25.
    };
    for (i, p) in [
        [-22., -8.],
        [-30., 4.],
        [-18., 8.],
        [68., 16.],
        [86., -4.],
        [-84., -26.],
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::from(p);
        s.placed(p, 0.7 * spread(i) - 0.3, |s| {
            s.block(MUD, [0., 0., 9., 6.], 0., LOW + 4.);
            s.gable(SLATE, [0., 0., 10.4, 7.6], LOW + 4., 1.9);
        });
    }
    s.trees(HALF - 3., 70, LOW, |p| {
        !taken(p) && (p.y < -52. || p.x.abs() > 94.) && p.y < 36.
    });
}

/// A ring of rooms three floors high behind an earth wall, with a gallery to each floor inside,
/// one gate, and a hall for the ancestors in the middle.
fn round_house(s: &mut Site, [x, z, a, b]: [f32; 4]) {
    let n = s.steps(40, 24, 14);
    let size = Vec2::new(a, b);
    let mid = Vec2::new(x, z);
    let at = |i: usize, r: f32| mid + radial(i, n) * (size - r);
    let (top, eaves) = (LOW + 11.2, LOW + 10.4);
    // The gate looks down the hill.
    let gate = n / 4;
    for i in 0..n {
        let wedge = |lo: f32, hi: f32, out: f32, back: f32| {
            (
                [at(i, out), at(i + 1, out), at(i + 1, back), at(i, back)],
                lo,
                hi,
            )
        };
        let mut lay =
            |c: Colour, (ring, lo, hi): ([Vec2; 4], f32, f32)| s.polygon(c, &ring, lo, hi);
        let door = i == gate || i + 1 == gate;
        lay(
            MUD,
            wedge(if door { LOW + 3.4 } else { 0. }, eaves, 0., 1.3),
        );
        // Rooms, and under them the way in.
        lay(
            WOOD,
            wedge(if door { LOW + 3.4 } else { 0.3 }, eaves, 1.3, 4.6),
        );
        for floor in 1..3 {
            let y = LOW + 3.4 * floor as f32;
            lay(WOOD, wedge(y, y + 0.25, 4.6, 6.1));
            lay([150, 110, 74], wedge(y + 1., y + 1.15, 5.9, 6.1));
        }
        if s.near() && i % 2 == 0 {
            let p = at(i, 6.);
            s.post(TIMBER, p, &[(0.14, LOW), (0.12, eaves)], 4);
            if !door {
                let way = (at(i, 0.) + at(i + 1, 0.) - 2. * mid).normalize();
                let w = point(0.5 * (at(i, 0.) + at(i + 1, 0.)), LOW + 7.6);
                let hole = [[-0.35, 0.], [0.35, 0.], [0.35, 0.9], [-0.35, 0.9]];
                s.relief(SHADE, w, way, &hole.map(Vec2::from), 0.06);
            }
        }
    }
    // The roof slopes both ways from its ridge, and further out than in.
    let rows = [(-2.2, eaves - 0.1), (3., top + 1.7), (7., eaves + 0.3)];
    s.with_finish(Finish::RoofTile, |s| {
        for i in 0..n {
            for w in rows.windows(2) {
                let [(r, y), (q, h)] = [w[0], w[1]];
                let quad = [
                    point(at(i, r), y),
                    point(at(i + 1, r), y),
                    point(at(i + 1, q), h),
                    point(at(i, q), h),
                ];
                face(s.m.part(SLATE), &quad, Vec3::Y);
                face(
                    s.m.part(WOOD),
                    &quad.map(|p| p - Vec3::Y * 0.25),
                    Vec3::NEG_Y,
                );
                let (lo, hi) = (
                    quad[0].min(quad[1]).min(quad[2]),
                    quad[0].max(quad[1]).max(quad[2]),
                );
                s.m.collide(0.5 * (lo + hi), (hi - lo).max(Vec3::splat(0.4)));
            }
        }
    });
    s.block(STONE, [x, z, 9., 7.], 0., LOW + 0.5);
    s.block(WOOD, [x, z - 1.5, 6., 3.], LOW + 0.5, LOW + 3.4);
    for side in [-1., 1.] {
        s.post(
            TIMBER,
            Vec2::new(x + side * 2.8, z + 2.),
            &[(0.16, LOW), (0.14, LOW + 3.4)],
            5,
        );
    }
    s.gable(SLATE, [x, z, 8.4, 6.6], LOW + 3.4, 1.7);
}

/// The same for a square house, set cornerwise on the hill, `h` half its side.
fn square_house(s: &mut Site, at: Vec2, h: f32) {
    let eaves = LOW + 10.;
    s.placed(at, 0.78, |s| {
        for side in 0..4 {
            s.placed(Vec2::ZERO, 0.5 * PI * side as f32, |s| {
                let gate = side == 1;
                let wall = |lo: f32| [lo, eaves];
                if gate {
                    for u in [-1., 1.] {
                        let part = h - 1.6;
                        let x = u * (1.6 + 0.5 * part);
                        s.block(MUD, [x, h - 0.6, part, 1.2], 0., eaves);
                        s.block(WOOD, [x - 0.7 * u, h - 2.8, part - 1.4, 3.2], 0.3, eaves);
                    }
                }
                let [lo, hi] = wall(if gate { LOW + 3.4 } else { 0. });
                s.block(MUD, [0., h - 0.6, 2. * h, 1.2], lo, hi);
                s.block(WOOD, [0., h - 2.8, 2. * h - 2.4, 3.2], lo.max(0.3), hi);
                for floor in 1..3 {
                    let y = LOW + 3.3 * floor as f32;
                    s.block(WOOD, [0., h - 5.1, 2. * h - 9., 1.4], y, y + 0.25);
                    s.block(
                        [150, 110, 74],
                        [0., h - 5.7, 2. * h - 11., 0.14],
                        y + 1.,
                        y + 1.15,
                    );
                }
                if s.near() {
                    for k in 0..7 {
                        let u = (2. * h - 5.) * (k as f32 / 6. - 0.5);
                        let hole = [[-0.35, 0.], [0.35, 0.], [0.35, 0.9], [-0.35, 0.9]];
                        let at = Vec3::new(u, LOW + 7.2, h);
                        s.relief(SHADE, at, Vec2::Y, &hole.map(Vec2::from), 0.06);
                    }
                }
                // Its roof, cut slantwise at the corners.
                let (o, r, i) = (h + 2., h - 2.8, h - 6.6);
                let y = [eaves - 0.1, eaves + 2.4, eaves + 0.3];
                s.with_finish(Finish::RoofTile, |s| {
                    for (a, b, lo, hi) in [(o, r, y[0], y[1]), (i, r, y[2], y[1])] {
                        let quad = [
                            Vec3::new(-a, lo, a),
                            Vec3::new(a, lo, a),
                            Vec3::new(b, hi, b),
                            Vec3::new(-b, hi, b),
                        ];
                        face(s.m.part(SLATE), &quad, Vec3::Y);
                        face(
                            s.m.part(WOOD),
                            &quad.map(|p| p - Vec3::Y * 0.25),
                            Vec3::NEG_Y,
                        );
                        let z = 0.5 * (a + b);
                        let size = Vec3::new(2. * z, hi - lo, (a - b).abs());
                        s.m.collide(Vec3::new(0., 0.5 * (lo + hi), z), size);
                    }
                });
            });
        }
        s.block(STONE, [0., 0., 8., 7.], 0., LOW + 0.5);
        s.block(WOOD, [0., -1.4, 6., 3.], LOW + 0.5, LOW + 3.3);
        s.gable(SLATE, [0., 0., 7.6, 6.4], LOW + 3.3, 1.6);
    });
}

/// What fire leaves of an earth house: its wall.
fn burnt(s: &mut Site, at: Vec2, h: f32) {
    s.placed(at, 0.78, |s| {
        for side in 0..4 {
            s.placed(Vec2::ZERO, 0.5 * PI * side as f32, |s| {
                let n = s.steps(8, 5, 3);
                for k in 0..n {
                    let w = 2. * h / n as f32;
                    let u = w * (k as f32 + 0.5) - h;
                    let top = 2.5 + 6. * spread(k * 5 + side * 7);
                    s.block([168, 134, 96], [u, h - 0.6, w, 1.2], 0., LOW + top);
                }
            });
        }
        s.block(
            [110, 94, 80],
            [0., 0., 2. * h - 3., 2. * h - 3.],
            0.,
            LOW + 0.2,
        );
    });
}
