//! The Hiroshima Peace Memorial: the hall that Jan Letzel built on the Motoyasu river in 1915 for
//! showing what the prefecture made, and what was left of it on 6 August 1945, kept as it was.
//! `+x` is east; the river is to the west.
use super::*;

const HALF: Vec2 = Vec2::new(34., 40.);
/// The outer wall, as it is mapped, from the north end's round corner on.
const WALL: [[f32; 2]; 28] = [
    [9.6, -24.3],
    [-8.2, -22.5],
    [-15.6, -21.7],
    [-18.2, -19.9],
    [-19., -16.7],
    [-18.2, -13.4],
    [-14.9, -11.1],
    [-14.7, -6.3],
    [-13.7, -2.5],
    [-17.5, -1.8],
    [-15.8, 6.4],
    [-11.8, 5.5],
    [-11.9, 8.3],
    [-11.3, 11.1],
    [-9.7, 13.9],
    [-11.8, 15.7],
    [-12.3, 18.5],
    [-11.3, 21.5],
    [-9.6, 23.5],
    [-6.7, 24.],
    [5., 20.6],
    [17.1, 17.1],
    [15.2, 9.6],
    [13.1, 1.5],
    [12., -5.],
    [10.6, -14.5],
    [10.3, -18.],
    [9.9, -21.],
];
/// The stairs' middle, under the dome, and its half sizes.
const CORE: Vec2 = Vec2::new(-7.4, 1.4);
const OVAL: Vec2 = Vec2::new(5., 6.4);
const LEAN: f32 = 0.18;
const PLASTER: Colour = [206, 200, 184];
const STONE: Colour = [178, 172, 158];
const COPPER: Colour = [96, 138, 122];
const BRICKWORK: Colour = [158, 118, 96];
const SCARRED: Colour = [170, 156, 138];
const STEEL: Colour = [104, 88, 78];
const RUBBLE: Colour = [164, 148, 130];
const PANE: Colour = [66, 74, 78];
const LAWN: Colour = [112, 136, 74];

pub(super) fn hall(s: &mut Site) {
    let whole = s.phase == Some("hall");
    let ground = if whole { [186, 176, 156] } else { LAWN };
    s.block(ground, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    if whole {
        before(s);
    } else {
        after(s);
    }
}

fn wall() -> Vec<Vec2> {
    WALL.iter().map(|p| Vec2::from(*p)).collect()
}

/// A point on the oval of the stairs, `r` times its size.
fn oval(i: usize, n: usize, r: f32) -> Vec2 {
    CORE + Vec2::from_angle(LEAN).rotate(radial(i, n) * OVAL * r)
}

fn before(s: &mut Site) {
    let ring = wall();
    s.polygon(STONE, &ring, 0., LOW + 1.4);
    s.polygon(PLASTER, &ring, LOW + 1.4, 14.4);
    let middle = Vec2::new(-1., 0.);
    let out: Vec<_> = ring.iter().map(|&p| middle + (p - middle) * 1.03).collect();
    s.polygon(STONE, &out, 14.4, 15.);
    if s.near() {
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            let n = ((b - a).length() / 3.).floor() as usize;
            for y in [2.9, 6.9, 10.8] {
                // The outline runs anticlockwise from above, so its outside is on the left.
                s.openings_in(PANE, [b, a], n, 1.5, [y, y + 2.5]);
            }
        }
    }
    let n = s.steps(28, 16, 10);
    let tower = |r: f32| (0..n).map(|i| oval(i, n, r)).collect::<Vec<_>>();
    s.polygon(PLASTER, &tower(1.), 14.4, 18.8);
    s.polygon(STONE, &tower(1.09), 18.8, 19.3);
    if s.full() {
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|i| oval(i, n, 1.));
            s.openings_in(PANE, [a, b], 1, 0.7, [15.8, 18.]);
        }
    }
    dome(s, |s| {
        s.shell(COPPER, 6, 24, |u, v| {
            let r = (0.5 * PI * u).cos();
            let p = CORE + Vec2::from_angle(LEAN).rotate(Vec2::from_angle(TAU * v) * OVAL * r);
            point(p, 19.3 + 5. * (0.5 * PI * u).sin())
        });
    });
    s.post(COPPER, CORE, &[(0.7, 24.2), (0.5, 25.), (0., 25.6)], 8);
    // Steps up to the door from the river side, and the garden wall.
    for (i, x) in [-19.6, -18.6].into_iter().enumerate() {
        s.block(STONE, [x, 2.4, 1.6, 6.], 0., LOW + 0.4 * (i as f32 + 1.));
    }
    for side in [-1., 1.] {
        s.block(STONE, [0., side * 34., 56., 0.5], 0., LOW + 1.3);
        for i in 0..s.steps(7, 5, 3) {
            s.tree(Vec2::new(-22. + 8. * i as f32, side * 29.), LOW, 5.5);
        }
    }
}

/// Runs `f`, or a plainer dome from afar.
fn dome(s: &mut Site, f: impl FnOnce(&mut Site)) {
    if s.near() {
        f(s);
    } else {
        let line = [(5.4, 19.3), (4.6, 22.), (2.4, 23.9), (0., 24.3)];
        s.post(COPPER, CORE, &line, 8);
    }
}

/// How high the outer wall was left at `p`: most round the stairs, least on the garden side.
fn left(p: Vec2) -> f32 {
    let near = 1. - eased(9., 24., p.distance(CORE));
    let river = 1. - eased(-6., 9., p.x);
    let rough = 1.6 * (0.9 * p.x + 1.7 * p.y).sin() + 1.1 * (2.3 * p.y - 0.8 * p.x).sin();
    (3.4 + 3.4 * river + 6.6 * near + rough).max(1.6)
}

fn after(s: &mut Site) {
    let ring = wall();
    let gap = [2.6, 3.4, 5.][s.steps(0, 1, 2)];
    s.with_finish(Finish::Plaster, |s| {
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            let n = ((b - a).length() / gap).round().max(1.) as usize;
            for k in 0..n {
                let at = |t: f32| a.lerp(b, (k as f32 + t) / n as f32);
                let c = if (i + k) % 3 == 0 { BRICKWORK } else { SCARRED };
                broken(s, c, [at(0.), at(1.)], left(at(0.5)));
            }
        }
        inside(s);
        stairs(s);
    });
    ribs(s);
    for i in 0..s.steps(60, 26, 8) {
        let p = Vec2::new(
            26. * (spread(i * 7) - 0.55),
            40. * (spread(i * 11 + 3) - 0.5),
        );
        let half = 0.3 + 0.5 * spread(i * 5);
        let at = point(p, LOW + 0.5 * half);
        let c = if i % 3 == 0 { BRICKWORK } else { RUBBLE };
        s.megalith(c, at, Vec3::new(half, 0.6 * half, 0.8 * half), i);
    }
    // The fence that nobody goes past, and the trees along the river.
    for side in [-1., 1.] {
        s.block(STEEL, [0., side * 34., 58., 0.12], LOW, LOW + 1.2);
        s.block(STEEL, [side * 29., 0., 0.12, 68.], LOW, LOW + 1.2);
    }
    for i in 0..s.steps(16, 12, 7) {
        let along = 5. * i as f32 - 36.;
        let p = Vec2::new(-31.4, along.min(37.));
        // The view from across the river stays open.
        if p.y.abs() > 12. {
            s.tree(p, LOW, 7. + 2. * spread(i));
        }
    }
}

/// A bay of the wall up to `high`, with holes where its windows were.
fn broken(s: &mut Site, c: Colour, [a, b]: [Vec2; 2], high: f32) {
    s.walling(c, [a, b], 0.6, [0., LOW + 1.2]);
    for (i, floor) in [0., 4., 8., 12.].into_iter().enumerate() {
        let (sill, head) = (floor + LOW + 1.2, (floor + 4.).min(high));
        if head <= sill + 0.3 {
            return;
        }
        let post = a.lerp(b, 0.26);
        s.walling(c, [a, post], 0.6, [sill, head]);
        s.walling(c, [a.lerp(b, 0.8), b], 0.6, [sill, head]);
        if head == floor + 4. {
            let top = (head + LOW + 1.2 * f32::from(i < 3)).min(high);
            s.walling(c, [a, b], 0.6, [head - 0.7, top.max(head)]);
        }
    }
}

/// The stumps of the walls between the rooms.
fn inside(s: &mut Site) {
    for (a, b, high) in [
        ([-14., -12.], [10.4, -14.], 2.6),
        ([-1., -13.], [2., 14.], 2.2),
        ([-10., 13.], [15., 9.], 3.),
        ([-2., -2.], [12., -3.6], 1.6),
        ([-8., -22.], [-7., -13.], 3.2),
    ] {
        let (a, b) = (Vec2::from(a), Vec2::from(b));
        let n = s.steps(5, 3, 2);
        for i in 0..n {
            let at = |t: f32| a.lerp(b, (i as f32 + t) / n as f32);
            let top = high * (0.6 + 0.8 * spread(i * 9 + high as usize));
            s.walling(BRICKWORK, [at(0.), at(0.93)], 0.5, [0., LOW + top]);
        }
    }
}

/// The oval walls of the stairs, five storeys of piers and bands with nothing between them.
fn stairs(s: &mut Site) {
    let n = 12;
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|i| oval(i, n, 0.97));
        s.walling(SCARRED, [a.lerp(b, -0.16), a.lerp(b, 0.2)], 0.7, [0., 18.6]);
        for (k, y) in [4., 8., 12., 15.4, 18.6].into_iter().enumerate() {
            let c = if (i + k) % 4 == 1 { BRICKWORK } else { SCARRED };
            let deep = if k == 4 { 0.8 } else { 1.3 };
            s.walling(c, [a, b], 0.62, [y - deep, y + 0.1]);
        }
    }
}

/// The dome's steel, bare since the copper melted.
fn ribs(s: &mut Site) {
    let turn = Vec2::from_angle(LEAN);
    let at = |v: f32, u: f32| {
        let p = CORE + turn.rotate(Vec2::from_angle(TAU * v) * OVAL * (0.5 * PI * u).cos());
        point(p, 18.8 + 5.4 * (0.5 * PI * u).sin())
    };
    let (n, m) = (s.steps(16, 12, 8), s.steps(6, 4, 2));
    for i in 0..n {
        let v = i as f32 / n as f32;
        for k in 0..m {
            let [a, b] = [k, k + 1].map(|k| 0.93 * k as f32 / m as f32);
            s.beam(STEEL, at(v, a), at(v, b), 0.09);
        }
    }
    let hoops = [0., 0.24, 0.46, 0.66, 0.93];
    for u in hoops.into_iter().skip(1 - usize::from(s.near())) {
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|i| i as f32 / n as f32);
            s.beam(STEEL, at(a, u), at(b, u), 0.08);
        }
    }
}
