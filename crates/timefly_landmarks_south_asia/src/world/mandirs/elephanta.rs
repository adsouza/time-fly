//! The great cave of Elephanta: a hall of pillars cut into a hillside, open on three sides, with a
//! three-headed Shiva at the back. `+x` runs east. The mouth is on the north.
use super::*;

/// The rock above the floor, and how far it reaches from the hall's middle.
const ROOF: f32 = 5.4;
const HALL: f32 = 39.;
const BASALT: Colour = [128, 112, 96];
const HEWN: Colour = [146, 128, 106];
/// The scrub on the hill's back.
const SCRUB: Colour = [78, 102, 54];

pub(super) fn cave(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let hurt = phase != "new";
    s.block(HEWN, [0., 0., 104., 78.], 0., 0.62);
    hillside(s);
    pillars(s, phase);
    shrine(s, hurt);
    three_heads(s);
    panels(s, hurt);
    east_court(s, hurt);
    daylight(s);
    if phase == "now" {
        // A path and a few trees outside the mouth.
        for i in 0..s.steps(9, 7, 4) {
            let x = 11. * i as f32 - 44.;
            if x.abs() > 9. {
                s.tree(Vec2::new(x, -36.), 0.62, 5. + 2. * spread(i));
            }
        }
    }
}

/// How high the hill stands at `(x, z)`: it falls away on three sides and is cut off sheer at the
/// mouth of the cave.
fn hill(x: f32, z: f32) -> f32 {
    let ease = |t: f32| {
        let t = t.clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let crest = 24.;
    let rise = if z < crest {
        9.2 + 8. * ease((z + 0.5 * HALL) / (crest + 0.5 * HALL))
    } else {
        17.2 * ease((BACK - z) / (BACK - crest))
    };
    rise * ease((SIDE - x.abs()) / (SIDE - 26.))
}

/// Where the hill ends at the sides and the back, and where the side courts lie.
const SIDE: f32 = 66.;
const BACK: f32 = 64.;
const COURT: [f32; 2] = [0.5 * HALL + 5., 48.];
const COURT_BACK: f32 = 16.5;

/// Rock on every side of the hall, and the hill on its roof.
fn hillside(s: &mut Site) {
    let half = 0.5 * HALL;
    // Behind the hall, with the deep niche for the great image.
    for side in [-1., 1.] {
        s.block(BASALT, [side * 15.2, half + 2.5, 18.6, 5.], 0., 8.6);
    }
    s.block(BASALT, [0., half + 5.5, 12., 4.], 0., 8.6);
    s.block(BASALT, [0., half + 1.75, 12., 3.6], ROOF + 1.4, 8.6);
    for side in [-1., 1.] {
        // Side mouths open on small courts to the east and west.
        let wide = 14.;
        let part = half - 0.5 * wide;
        for z in [-half + 0.5 * part, half - 0.5 * part] {
            s.block(BASALT, [side * (half + 2.5), z, 5., part], 0., ROOF + 0.62);
        }
        let mid = side * 0.5 * (COURT[0] + COURT[1]);
        s.block(
            BASALT,
            [mid, -half + 1.6, COURT[1] - COURT[0], 3.2],
            0.,
            4.6,
        );
    }
    let roof = [0., 0., HALL + 10., HALL];
    s.block(HEWN, roof, ROOF + 0.62, ROOF + 0.9);
    s.block(BASALT, roof, ROOF + 0.9, 8.6);
    turf(s, [-COURT[0], COURT[0]], [-half, BACK]);
    cut_face(
        s,
        Vec2::new(-COURT[0], -half),
        Vec2::new(COURT[0], -half),
        8.4,
    );
    for side in [-1., 1.] {
        let [a, b, c] = [COURT[0], COURT[1], SIDE].map(|x| side * x);
        turf(s, [a, b], [COURT_BACK, BACK]);
        turf(s, [b, c], [-half, BACK]);
        cut_face(s, Vec2::new(a, -half), Vec2::new(a, COURT_BACK), 8.4);
        cut_face(s, Vec2::new(a, COURT_BACK), Vec2::new(b, COURT_BACK), 0.);
        cut_face(s, Vec2::new(b, COURT_BACK), Vec2::new(b, -half), 0.);
        cut_face(s, Vec2::new(b, -half), Vec2::new(c, -half), 0.);
    }
    // One tree stands highest however far away the hill is seen from.
    s.tree(Vec2::new(3., 27.), hill(3., 27.) - 0.3, 6.8);
    s.forest([0., 22., 120., 78.], s.steps(80, 50, 22), [4., 7.], |p| {
        let court = p.x.abs() > COURT[0] - 2. && p.x.abs() < COURT[1] + 2. && p.y < COURT_BACK + 2.;
        let lo = hill(p.x, p.y);
        (!court && lo > 1.5).then_some(lo - 0.3)
    });
}

/// The hill's surface between two `x`s and two `z`s.
fn turf(s: &mut Site, x: [f32; 2], z: [f32; 2]) {
    let gap = [3.5, 6., 12.][s.steps(0, 1, 2)];
    let count = |[a, b]: [f32; 2]| ((b - a).abs() / gap).ceil() as usize;
    s.shell(SCRUB, count(x), count(z), |u, v| {
        let (x, z) = (x[0] + (x[1] - x[0]) * u, z[0] + (z[1] - z[0]) * v);
        Vec3::new(x, hill(x, z), z)
    });
}

/// A sheer face of rock from `lo` up to the hill's surface.
fn cut_face(s: &mut Site, a: Vec2, b: Vec2, lo: f32) {
    let gap = [3.5, 6., 12.][s.steps(0, 1, 2)];
    let n = (a.distance(b) / gap).ceil() as usize;
    s.shell(BASALT, n, 1, |u, v| {
        let p = a.lerp(b, u);
        point(p, lo + (hill(p.x, p.y) - lo).max(0.) * v)
    });
}

/// Fluted pillars with cushion heads, six to a row.
fn pillars(s: &mut Site, phase: &str) {
    // Even rows leave a clear way from the mouth to the great image.
    let gap = HALL / 7.;
    for i in 0..6 {
        for k in 0..6 {
            let p = Vec2::new(gap * (i as f32 - 2.5), gap * (k as f32 - 2.5));
            // The shrine takes the place of four pillars toward the west.
            if i < 2 && (2..4).contains(&k) {
                continue;
            }
            let lost = phase == "broken" && (i * 3 + k * 5) % 4 == 1;
            pillar(s, p, lost);
        }
    }
    for x in [-1.5, -0.5, 0.5, 1.5] {
        pillar(s, Vec2::new(x * gap, -0.5 * HALL + 0.9), false);
    }
    for side in [-1., 1.] {
        for z in [-0.32, 0.32] {
            pillar(s, Vec2::new(side * (0.5 * HALL + 0.6), z * gap), false);
        }
    }
    // Beams run across between the pillars' heads.
    for i in 0..6 {
        let u = gap * (i as f32 - 2.5);
        s.block(HEWN, [u, 0., 1.1, HALL], ROOF - 0.1, ROOF + 0.62);
    }
}

fn pillar(s: &mut Site, p: Vec2, lost: bool) {
    let lo = 0.62;
    let n = s.steps(12, 8, 5);
    s.block(
        HEWN,
        [p.x, p.y, 1.7, 1.7],
        lo,
        lo + if lost { 1.1 } else { 2.3 },
    );
    if lost {
        s.post(
            HEWN,
            p,
            &[(0.5, ROOF - 0.7), (0.8, ROOF - 0.3), (0.8, ROOF + 0.62)],
            n,
        );
        return;
    }
    let line = [
        (0.68, lo + 2.3),
        (0.56, lo + 3.6),
        (0.95, lo + 4.1),
        (0.95, lo + 4.4),
        (0.6, lo + 4.8),
        (0.9, ROOF + 0.62),
    ];
    s.post(HEWN, p, &line, n);
}

/// The free-standing shrine with a door on each side and two giants beside each door.
fn shrine(s: &mut Site, hurt: bool) {
    let p = Vec2::new(-11.1, 0.);
    let door = [1.6, 3.];
    s.block(HEWN, [p.x, p.y, 8.4, 8.4], 0.62, 1.7);
    s.room(
        HEWN,
        [p.x, p.y, 7.6, 7.6],
        1.3,
        [1.7, ROOF + 0.62],
        [door; 4],
    );
    s.block(HEWN, [p.x, p.y, 2.8, 2.8], 1.7, 2.6);
    let n = s.steps(12, 8, 5);
    let line = [(0.42, 2.6), (0.42, 3.4), (0.24, 3.7), (0., 3.8)];
    s.post(BASALT, p, &line, n);
    for k in 0..4 {
        let out = radial(k, 4);
        for side in [-1., 1.] {
            let q = p + out * 4.15 + out.perp() * side * 2.4;
            let h = if hurt && (k + (side > 0.) as usize).is_multiple_of(2) {
                2.7
            } else {
                4.2
            };
            s.block(HEWN, [q.x, q.y, 0.9, 0.9], 1.4, 1.4 + 0.76 * h);
            if h > 4. {
                s.cupola(HEWN, q, 1.4 + 0.76 * h, 0.42, 1.1);
            }
        }
        let foot = point(p + out * 6.4, 0.62);
        s.climb(HEWN, foot, point(p + out * 4.2, 1.7), 1.8, 0.62);
    }
}

/// Shiva with three faces, 5.4 m high, in the niche at the back.
fn three_heads(s: &mut Site) {
    let z = 0.5 * HALL + 1.6;
    s.block(HEWN, [0., z + 0.2, 6.6, 2.6], 0.62, 1.7);
    s.taper(HEWN, [0., z + 0.4, 5.6, 2.], 1.7, 3.5, [4.4, 1.6]);
    let n = s.steps(14, 9, 6);
    for (x, dz, r) in [(0., 0., 1.05), (-1.5, 0.45, 0.85), (1.5, 0.45, 0.85)] {
        let p = Vec2::new(x, z + dz);
        let line = [
            (0.5 * r, 3.3),
            (0.86 * r, 3.7),
            (r, 4.3),
            (0.94 * r, 4.9),
            (0.72 * r, 5.),
            (0.8 * r, 5.5),
            (0.55 * r, 6.2),
            (0., 6.7),
        ];
        s.post(HEWN, p, &line, n);
        // Each face has a nose, a mouth and shut eyes.
        let way = Vec2::new(0.8 * x, -1.).normalize();
        let q = p + way * r * 0.98;
        s.block(HEWN, [q.x, q.y, 0.24, 0.24], 4.15, 4.75);
        s.block(HEWN, [q.x, q.y, 0.5, 0.16], 3.86, 4.02);
        for side in [-1., 1.] {
            let e = p + Vec2::from_angle(way.to_angle() + side * 0.42) * r * 0.99;
            s.block(SHADE, [e.x, e.y, 0.3, 0.12], 4.6, 4.68);
        }
    }
}

/// The great carved scenes in their shallow frames round the walls.
fn panels(s: &mut Site, hurt: bool) {
    let half = 0.5 * HALL;
    let spots = [
        (Vec2::new(-10.6, half - 0.2), Vec2::NEG_Y),
        (Vec2::new(10.6, half - 0.2), Vec2::NEG_Y),
        (Vec2::new(-half + 0.2, 13.), Vec2::X),
        (Vec2::new(half - 0.2, 13.), Vec2::NEG_X),
        (Vec2::new(-half + 0.2, -13.), Vec2::X),
        (Vec2::new(half - 0.2, -13.), Vec2::NEG_X),
    ];
    for (i, (p, out)) in spots.into_iter().enumerate() {
        let along = out.perp();
        let size = |a: f32, b: f32| {
            [
                along.x.abs() * a + out.x.abs() * b,
                along.y.abs() * a + out.y.abs() * b,
            ]
        };
        let [l, w] = size(5., 0.24);
        s.block(SHADE, [p.x, p.y, l, w], 1.3, 5.2);
        for k in 0..s.steps(5, 3, 1) {
            let u = [0., -1.4, 1.4, -2.1, 2.1][k];
            let tall = [3.4, 2.1, 2.1, 1.3, 1.3][k];
            let q = p + along * u + out * 0.22;
            let h = if hurt { 0.76 * tall } else { tall };
            let [l, w] = size(0.8 - 0.06 * k as f32, 0.5);
            s.taper(HEWN, [q.x, q.y, l, w], 1.3, 1.3 + h, [0.7 * l, 0.7 * w]);
            if !hurt || (i + k) % 3 > 0 {
                s.cupola(HEWN, q, 1.3 + h, 0.3, 0.7);
            }
        }
    }
}

/// Daylight from the three open sides, which reaches the hall and the great image.
fn daylight(s: &mut Site) {
    let half = 0.5 * HALL;
    let room = [
        Vec3::new(-half - 1., 0.4, -half - 1.),
        Vec3::new(half + 1., 7.4, half + 5.),
    ];
    // Faint, so that the pillars still stand in shade.
    let sky = Vec3::new(0.34, 0.31, 0.27);
    for (x, z) in [(0., -11.), (0., 12.), (12., -2.), (-14.5, 0.)] {
        s.m.light_in(sky, Vec3::new(x, 4., z), 14., room);
    }
}

fn east_court(s: &mut Site, hurt: bool) {
    let p = Vec2::new(33., 1.);
    let n = s.steps(20, 12, 8);
    s.post(HEWN, p, &[(4., 0.62), (4., 1.3)], n);
    if !hurt {
        s.bull(BASALT, p, Vec2::NEG_X, 1.3, 1.6);
    }
    let q = Vec2::new(33., 11.4);
    for x in [-3., 3.] {
        pillar(s, q + Vec2::X * x, false);
    }
    s.block(BASALT, [33., 13., 9., 6.], ROOF + 0.62, 7.4);
}
