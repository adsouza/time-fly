//! Sanssouci at Potsdam, where a king went to have no worries: a low yellow palace over six terraces of
//! vines behind glass, with a fountain at their foot. `+x` is east and `+z` the park.
use super::*;

const YELLOW: Colour = [232, 196, 112];
const STONE: Colour = [226, 214, 186];
const DOME: Colour = [122, 156, 138];
const VINE: Colour = [92, 122, 62];
/// How high the palace stands over the park, and the terraces under it.
const HILL: f32 = 18.;
const STEPS: usize = 6;
/// The palace's garden front, and the edge of the hill before it.
const FRONT: f32 = -33.;
const EDGE: f32 = -19.;
const DEEP: f32 = 12.;
const HALF: f32 = 76.;

pub(super) fn palace(s: &mut Site) {
    let late = s.phase == Some("now");
    hill(s);
    s.with_finish(Finish::Plaster, |s| {
        body(s);
        wings(s, late);
    });
    court(s);
    pool(s, late);
    for side in [-1., 1.] {
        for i in 0..s.steps(6, 6, 3) {
            let p = Vec2::new(side * (30. + 11. * i as f32), 84.);
            tree(s, p, if late { 12. } else { 5. }, i);
        }
    }
}

/// The front of terrace `i` bends in toward the middle, so that the sun warms all of it.
fn brink(i: usize, x: f32) -> f32 {
    EDGE + DEEP * i as f32 + 9. * (x / HALF).powi(2)
}

fn hill(s: &mut Site) {
    let top = |i: usize| HILL * (1. - i as f32 / STEPS as f32);
    // The ground under the palace and its court.
    s.block(
        LAWN,
        [0., 0.5 * (EDGE - 95.), 2. * HALF + 20., EDGE + 95.],
        0.,
        HILL,
    );
    s.taper(
        LAWN,
        [0., 0.5 * (EDGE - 95.), 198., EDGE + 95.],
        0.,
        HILL - 0.1,
        [2. * HALF + 20., EDGE + 95.],
    );
    let n = s.steps(12, 8, 4);
    for i in 0..STEPS {
        for k in 0..n {
            let x = |k: usize| HALF * (2. * k as f32 / n as f32 - 1.);
            let [a, b] = [x(k), x(k + 1)];
            let back = if i == 0 {
                EDGE - 1.
            } else {
                EDGE + DEEP * (i as f32 - 1.)
            };
            let [p, q] = [Vec2::new(a, brink(i, a)), Vec2::new(b, brink(i, b))];
            let quad = [Vec2::new(a, back), Vec2::new(b, back), q, p];
            s.polygon(FLAGS, &quad, 0., top(i));
            glazing(s, [p, q], [top(i + 1), top(i)], k);
        }
        flight(s, i, [top(i + 1), top(i)]);
    }
}

/// Glass doors with fig trees behind them, and vines on the wall between.
fn glazing(s: &mut Site, [a, b]: [Vec2; 2], [lo, hi]: [f32; 2], k: usize) {
    let mid = 0.5 * (a + b);
    if mid.x.abs() < 6. {
        return;
    }
    let way = (b - a).normalize();
    let out = if way.perp().y > 0. {
        way.perp()
    } else {
        -way.perp()
    };
    s.strip(
        VINE,
        [a + out * 0.1, b + out * 0.1],
        [lo.max(LOW), hi - 0.2],
        0.5,
    );
    s.strip(STONE, [a, b], [hi - 0.2, hi + 0.1], 0.9);
    if !s.near() {
        return;
    }
    let long = a.distance(b);
    for u in bays(long, s.steps(4, 2, 1)) {
        let p = mid + way * u + out * 0.36;
        s.square_pane(WHITE, point(p, lo + 0.1), out, [1.8, hi - lo - 0.6]);
        let p = p + out * 0.03;
        s.square_pane(
            [104, 128, 116],
            point(p, lo + 0.2),
            out,
            [1.5, hi - lo - 0.8],
        );
    }
    if k.is_multiple_of(2) {
        // A yew cut to a point.
        s.steep([54, 84, 52], mid - out * 2.4, [0.9, hi, hi + 2.4], 6);
    }
}

fn flight(s: &mut Site, i: usize, [lo, hi]: [f32; 2]) {
    let z = brink(i, 0.);
    s.stairs([0., z + 3., 9., 6.], lo, hi);
    for side in [-1., 1.] {
        s.block(STONE, [side * 4.9, z + 3., 0.7, 6.4], lo.max(0.), lo + 1.);
    }
}

fn body(s: &mut Site) {
    let foot = HILL;
    let (z, w) = (FRONT - 8., 16.);
    s.block(YELLOW, [0., z, 76., w], foot - 0.2, foot + 9.);
    s.block(STONE, [0., z, 77., w + 1.], foot + 8.4, foot + 9.2);
    s.taper(
        COPPER,
        [0., z, 75., w - 1.],
        foot + 9.,
        foot + 12.,
        [66., 5.],
    );
    // The rail of the roof with vases on it.
    s.block(STONE, [0., FRONT, 76., 0.5], foot + 9.2, foot + 10.1);
    // The oval hall stands out in the middle, under the dome.
    let n = s.steps(24, 16, 10);
    let p = Vec2::new(0., FRONT - 1.);
    s.post(YELLOW, p, &[(7.4, foot - 0.2), (7.4, foot + 9.6)], n);
    s.post(STONE, p, &[(7.9, foot + 9.2), (7.9, foot + 10.)], n);
    s.post(
        DOME,
        p,
        &[
            (7.2, foot + 10.),
            (6.6, foot + 12.6),
            (4.6, foot + 15.2),
            (1.6, foot + 16.6),
        ],
        n,
    );
    s.post(
        GOLD,
        p,
        &[(1.6, foot + 16.4), (1.1, foot + 17.4), (0.1, foot + 19.)],
        8,
    );
    for end in [-1., 1.] {
        let p = Vec2::new(end * 38., FRONT - 6.);
        s.post(YELLOW, p, &[(4.6, foot - 0.2), (4.6, foot + 9.)], n);
        s.post(
            DOME,
            p,
            &[(5., foot + 9.), (3.4, foot + 11.6), (0., foot + 12.8)],
            n,
        );
    }
    for i in 0..7 {
        let a = 0.5 * PI + 0.36 * (i as f32 - 3.);
        let v = Vec2::from_angle(a);
        if i % 2 == 1 {
            s.light(
                PANE,
                point(p_mid() + v * 7.4, foot + 0.3),
                v,
                [2., 6.8],
                false,
            );
        } else {
            giant(s, p_mid() + v * 7.7, v);
        }
    }
    for side in [-1., 1.] {
        for i in 0..8 {
            let x = side * (10. + 3.6 * i as f32);
            let at = Vec3::new(x, foot + 0.3, FRONT);
            s.light(PANE, at, Vec2::Y, [1.7, 6.4], false);
            giant(s, Vec2::new(x + side * 1.8, FRONT + 0.4), Vec2::Y);
        }
        for i in 0..s.steps(14, 7, 0) {
            let x = side * (6. + 28. * i as f32 / s.steps(14, 7, 1) as f32);
            s.steep(
                STONE,
                Vec2::new(x, FRONT),
                [0.4, foot + 10.1, foot + 11.6],
                6,
            );
        }
    }
    // The name over the middle window, in letters too small to read from here.
    if s.full() {
        let at = Vec3::new(0., foot + 8.6, FRONT + 6.96);
        s.square_pane(GOLD, at, Vec2::Y, [3.4, 0.4]);
    }
    for x in bays(74., 17) {
        let at = Vec3::new(x, foot + 1., FRONT - 16.);
        s.light(PANE, at, Vec2::NEG_Y, [1.5, 5.4], false);
    }
}

fn p_mid() -> Vec2 {
    Vec2::new(0., FRONT - 1.)
}

/// One of the wine god's friends, who holds the roof up and laughs about it.
fn giant(s: &mut Site, p: Vec2, out: Vec2) {
    if !s.near() {
        return;
    }
    let y = HILL;
    let line = [
        (0.24, y + 0.6),
        (0.4, y + 4.4),
        (0.66, y + 6.),
        (0.5, y + 6.8),
    ];
    s.post(STONE, p, &line, 6);
    let head = p + out * 0.2;
    s.post(
        STONE,
        head,
        &[(0., y + 6.7), (0.32, y + 7.1), (0., y + 7.6)],
        6,
    );
    for a in [-1., 1.] {
        let arm = point(p + out.perp() * a * 0.55, y + 6.6);
        s.beam(STONE, arm, arm + Vec3::Y * 1.8, 0.16);
    }
}

fn wings(s: &mut Site, late: bool) {
    let long = if late { 40. } else { 24. };
    for side in [-1., 1.] {
        let x = side * (37. + 0.5 * long);
        let plan = [x, FRONT - 15., long, 10.];
        let high = if late { 8. } else { 6. };
        s.block(YELLOW, plan, HILL - 0.2, HILL + high);
        s.block(
            STONE,
            [x, FRONT - 15., long + 0.6, 10.6],
            HILL + high - 0.4,
            HILL + high,
        );
        s.taper(
            COPPER,
            plan,
            HILL + high,
            HILL + high + 2.6,
            [long - 6., 1.],
        );
        windows(s, plan, &[[HILL + 1.2, 4.2]], (long / 4.) as usize, 1.5);
        // Round arbours of gilded trellis stand at both ends of the terrace.
        let p = Vec2::new(side * 66., FRONT + 3.);
        if s.near() {
            s.post(
                [120, 146, 96],
                p,
                &[(2.6, HILL + 3.6), (1.8, HILL + 5.2), (0., HILL + 6.)],
                10,
            );
            for i in 0..8 {
                s.post(
                    GOLD,
                    p + radial(i, 8) * 2.4,
                    &[(0.12, HILL), (0.12, HILL + 3.7)],
                    4,
                );
            }
            s.steep(GOLD, p, [0.5, HILL + 6., HILL + 7.2], 6);
        }
    }
}

/// Two bent rows of columns hold the court on the side away from the garden.
fn court(s: &mut Site) {
    let mid = Vec2::new(0., -56.);
    s.block(COBBLES, [0., -70., 60., 40.], HILL, HILL + 0.06);
    let n = s.steps(20, 12, 8);
    for side in [-1., 1.] {
        let at = |i: usize, r: f32| {
            let a = -0.5 * PI + side * (0.14 + 1.4 * i as f32 / n as f32);
            mid + Vec2::from_angle(a) * r
        };
        for i in 0..=n {
            for r in [31., 35.] {
                let p = at(i, r);
                s.post(
                    STONE,
                    p,
                    &[(0.5, HILL), (0.42, HILL + 6.)],
                    s.steps(8, 5, 4),
                );
            }
            if i < n {
                let quad = [at(i, 30.2), at(i + 1, 30.2), at(i + 1, 35.8), at(i, 35.8)];
                s.polygon(STONE, &quad, HILL + 6., HILL + 7.4);
            }
        }
    }
}

fn pool(s: &mut Site, late: bool) {
    let p = Vec2::new(0., 76.);
    let n = s.steps(28, 18, 12);
    s.post(STONE, p, &[(17., 0.), (17., 1.1)], n);
    s.post(WATER, p, &[(16.2, 0.), (16.2, 1.14)], n);
    for i in 0..s.steps(12, 6, 0) {
        let v = radial(i, 12);
        let q = p + v * 18.2;
        if q.y > 59. && q.y < 94. {
            s.block(WHITE, [q.x, q.y, 0.9, 0.9], 0., 1.7);
            s.figure(WHITE, q, 1.7, 2.2);
        }
    }
    if late {
        // Steam did what the king's windmills never could: the water goes up 38 metres.
        const JET: Colour = [226, 236, 240];
        s.post(JET, p, &[(0.5, 1.1), (0.34, 24.), (0.8, 34.), (0., 38.)], 7);
        for i in 0..s.steps(9, 6, 3) {
            let v = radial(i, s.steps(9, 6, 3));
            let foot = point(p + v * 2.6, 1.1);
            let top = point(p + v * 0.9, 33. - (i % 3) as f32 * 3.);
            s.beam(JET, foot, top, 0.16);
        }
    } else {
        // A pile of gilded rock, and no water.
        s.post(GOLD, p, &[(1.2, 1.1), (0.7, 2.4), (0., 3.2)], 7);
    }
}
