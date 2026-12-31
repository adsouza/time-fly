//! The Horseshoe Estate in Berlin: 350 metres of flats bent round an old pond, so that everyone who lives
//! there looks at the same garden. `+x` is the open end.
use super::*;

const BLUE: Colour = [62, 92, 142];
const CLINKER: Colour = [168, 92, 68];
const TALL: f32 = 9.8;
const DEEP: f32 = 11.;
/// How far the middle of the row is from the garden's middle, at each angle from the closed end.
const CURVE: [(f32, f32); 7] = [
    (0., 76.),
    (30., 76.),
    (60., 76.),
    (90., 76.),
    (110., 80.),
    (130., 92.),
    (146., 103.),
];
const MID: Vec2 = Vec2::new(-5., 0.);

fn reach(deg: f32) -> f32 {
    let a = deg.abs();
    let i = CURVE.iter().rposition(|c| c.0 <= a).unwrap_or(0).min(5);
    let [p, q] = [CURVE[i], CURVE[i + 1]];
    p.1 + (q.1 - p.1) * ((a - p.0) / (q.0 - p.0)).min(1.)
}

/// A point on the row, `off` out from its middle line.
fn on(deg: f32, off: f32) -> Vec2 {
    let v = Vec2::from_angle(PI + deg.to_radians());
    MID + v * (reach(deg) + off)
}

pub(super) fn estate(s: &mut Site) {
    s.with_finish(Finish::Plaster, |s| {
        let n = s.steps(25, 25, 13);
        for i in 0..n {
            let at = |i: usize| -146. + 292. * i as f32 / n as f32;
            unit(s, [at(i), at(i + 1)]);
        }
        for side in [-1., 1.] {
            gate_house(s, side);
        }
    });
    garden(s);
}

fn unit(s: &mut Site, [a, b]: [f32; 2]) {
    let half = 0.5 * DEEP;
    let quad = |o: f32| {
        [
            on(a, -half - o),
            on(b, -half - o),
            on(b, half + o),
            on(a, half + o),
        ]
    };
    s.polygon(CLINKER, &quad(0.1), 0., 0.9);
    s.polygon(WHITE, &quad(0.), 0.9, 7.4);
    // The loft has its own colour, a blue band under the eaves.
    s.polygon(BLUE, &quad(0.02), 7.4, TALL);
    s.polygon([96, 92, 90], &quad(0.5), TALL, TALL + 0.4);
    let [p, q] = [on(a, -half), on(b, -half)];
    front(s, [p, q], true);
    front(s, [on(b, half), on(a, half)], false);
    if s.near() {
        let c = 0.25 * quad(0.).into_iter().sum::<Vec2>();
        s.block(CLINKER, [c.x, c.y, 1.6, 1.], TALL, TALL + 1.8);
    }
}

/// One stair's piece of the wall: blue balconies over the garden, a door on the street.
fn front(s: &mut Site, [a, b]: [Vec2; 2], garden: bool) {
    let way = (b - a).normalize();
    let mid = 0.5 * (a + b);
    let long = a.distance(b);
    let to = (MID - mid).normalize();
    let out = if (way.perp().dot(to) > 0.) == garden {
        way.perp()
    } else {
        -way.perp()
    };
    let k = long / 14.;
    if garden {
        for f in 0..3 {
            let y = 1. + 2.9 * f as f32;
            for u in [-0.25, 0.25] {
                let p = mid + way * u * long;
                s.square_pane(BLUE, point(p, y), out, [3.2 * k, 2.3]);
                s.square_pane(WHITE, point(p + out * 0.06, y), out, [3. * k, 0.9]);
            }
        }
    } else {
        let p = mid + out * 0.05;
        s.square_pane([196, 74, 54], point(p, LOW), out, [1.6 * k, 8.4]);
        s.square_pane(PANE, point(p + out * 0.03, 3.4), out, [1. * k, 4.8]);
    }
    if !s.near() {
        return;
    }
    for f in 0..3 {
        let y = 1.5 + 2.9 * f as f32;
        for u in [-0.42_f32, -0.08, 0.08, 0.42] {
            if !garden && u.abs() < 0.1 {
                continue;
            }
            let p = mid + way * u * long;
            let high = if f == 2 { 0.9 } else { 1.5 };
            s.square_pane(PANE, point(p, y), out, [1.3 * k, high]);
        }
    }
}

/// The ends turn in toward each other, with a gap between them and wide steps down to the pond.
fn gate_house(s: &mut Site, side: f32) {
    let z = side * 39.;
    let plan = [82., z, 11., 34.];
    s.block(WHITE, plan, 0., TALL);
    s.block(BLUE, [82., z, 11.1, 34.1], TALL - 2.4, TALL);
    s.block([96, 92, 90], [82., z, 12., 35.], TALL, TALL + 0.4);
    // The corner where the bent row meets this straight end.
    let join = |o: f32| {
        [
            on(-side * 146., -0.5 * DEEP - o),
            on(-side * 146., 0.5 * DEEP + o),
            Vec2::new(87.5 + o, side * 56.),
            Vec2::new(82., side * 50.),
        ]
    };
    s.polygon(WHITE, &join(0.), 0., 7.4);
    s.polygon(BLUE, &join(0.02), 7.4, TALL);
    s.polygon([96, 92, 90], &join(0.5), TALL, TALL + 0.4);
    s.placed(Vec2::new(82., z), 0.5 * PI, |s| {
        windows(
            s,
            [0., 0., 34., 11.2],
            &[[1.5, 1.5], [4.4, 1.5], [7.5, 0.9]],
            8,
            1.3,
        );
    });
    // A shop looks at the street between them.
    let x = 78.;
    let near = side * 18.;
    s.block(CLINKER, [x, near, 9., 9.], 0., 4.2);
    s.square_pane(PANE, Vec3::new(x + 4.5, 0.8, near), Vec2::X, [6.4, 2.6]);
}

fn garden(s: &mut Site) {
    let n = s.steps(28, 18, 12);
    let pond = |r: f32| -> Vec<Vec2> {
        (0..n)
            .map(|i| {
                let v = radial(i, n);
                Vec2::new(16. + 31. * r * v.x, 1. + (11. - 3. * v.x) * r * v.y)
            })
            .collect()
    };
    s.polygon(SAND, &pond(1.1), 0., LOW);
    s.polygon(WATER, &pond(1.), 0., LOW + 0.04);
    for i in 0..5 {
        let x = 56. + 3.2 * i as f32;
        s.block(FLAGS, [x, 0., 3.2, 14.], 0., LOW + 0.24 * i as f32);
    }
    for i in 0..s.steps(22, 14, 8) {
        let deg = -120. + 240. * i as f32 / (s.steps(22, 14, 8) - 1) as f32;
        let p = on(deg, -34. - 6. * (i % 3) as f32);
        tree(s, p, 8. + 2. * (i % 4) as f32, i);
    }
    if s.near() {
        // Each home on the ground floor has its strip of garden, behind a hedge.
        for i in 0..25 {
            let at = |i: usize| -140. + 280. * i as f32 / 25.;
            let [a, b] = [on(at(i), -22.), on(at(i + 1), -22.)];
            s.strip([78, 108, 60], [a, b], [0., 1.2], 0.8);
        }
    }
}
