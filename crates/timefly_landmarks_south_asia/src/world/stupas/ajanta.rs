//! The caves of Ajanta: temples and monks' halls cut into a horseshoe of cliff over the Waghora.
//! The model stands on the river's bed, in a cut as deep as the gorge; `+x` runs east.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(2., 15.),
    yaw: 90.,
};
const HALF: Vec2 = Vec2::new(240., 148.);
const ROCK: Colour = [126, 110, 94];
/// The grass on the plateau is dry for most of the year.
const DRY: Colour = [165, 145, 93];
const CUT: Colour = [160, 140, 116];
const SCREE: Colour = [142, 128, 98];
/// Painted plaster, when it was new and as it is left.
const PAINT: [Colour; 2] = [[168, 84, 58], [134, 96, 72]];
/// The cave mouths' floor over the river, and the top of the cliff.
pub(super) const TOP: f32 = 50.;
const LEDGE: f32 = 16.;
/// How far behind the cliff's face the caves' own rock is laid.
const BACK: f32 = 42.;

/// The foot of the cliff on the survey, from the first cave in the east round to the last.
const FACE: [[f32; 2]; 15] = [
    [196., -133.],
    [178., -101.],
    [150., -55.],
    [124., -14.],
    [100., 20.],
    [76., 51.],
    [38., 89.],
    [-4., 103.],
    [-46., 115.],
    [-80., 116.],
    [-110., 109.],
    [-147., 83.],
    [-176., 46.],
    [-188., 20.],
    [-190., -133.],
];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// A hall of cells: porch, front wall, pillared hall and a Buddha at the back.
    Hall,
    /// A long vaulted temple with a stupa at its end.
    Temple,
    /// A porch cut a few metres deep, with doors in its back wall.
    Porch,
}
use Kind::{Hall, Porch, Temple};

/// Each cave from the first: its kind, how wide and how deep it is, and whether it is one of the
/// old ones, five hundred years older than the rest.
const CAVES: [(Kind, f32, f32, bool); 27] = [
    (Hall, 21., 25., false),
    (Hall, 17., 21., false),
    (Porch, 8., 3., false),
    (Porch, 26., 7., false),
    (Porch, 9., 3., false),
    (Porch, 16., 5., false),
    (Porch, 15., 5., false),
    (Porch, 10., 3., true),
    (Temple, 9., 18., true),
    (Temple, 13., 30., true),
    (Porch, 10., 4., false),
    (Porch, 11., 4., true),
    (Porch, 8., 3., true),
    (Porch, 11., 4., false),
    (Porch, 12., 4., false),
    (Hall, 21., 25., false),
    (Hall, 21., 24., false),
    (Porch, 5., 3., false),
    (Temple, 9., 16., false),
    (Porch, 10., 4., false),
    (Porch, 18., 5., false),
    (Porch, 6., 3., false),
    (Porch, 18., 5., false),
    (Porch, 20., 5., false),
    (Porch, 8., 3., false),
    (Temple, 13., 25., false),
    (Porch, 8., 3., false),
];

/// How the caves are at one date.
#[derive(Clone, Copy)]
struct State {
    old_only: bool,
    lost: bool,
    paint: Colour,
}

pub(super) fn gorge(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let state = State {
        old_only: phase == "first",
        lost: phase == "lost",
        paint: PAINT[usize::from(phase != "painted")],
    };
    let slots = slots();
    let mut ends = vec![(at(FACE[0]), None)];
    for (i, &(p, way)) in slots.iter().enumerate() {
        let (kind, wide, deep, old) = CAVES[i];
        let open = !state.old_only || old;
        s.placed(p, way.to_angle(), |s| {
            cave(s, kind, [wide, deep], state, open);
        });
        // The caves run on along `-perp`, from the first in the east to the last.
        let along = -way.perp() * 0.5 * wide;
        ends.push((p - along, Some(way)));
        ends.push((p + along, Some(way)));
    }
    ends.push((at(FACE[FACE.len() - 1]), None));
    cliffs(s, &ends);
    valley(s, state.lost);
    if phase == "now" {
        lookout(s);
    }
}

fn at([e, n]: [f32; 2]) -> Vec2 {
    PLAN.at(e, n)
}

/// Where each cave's mouth has its middle, and the way into the rock there.
fn slots() -> Vec<(Vec2, Vec2)> {
    let line: Vec<_> = FACE.map(at).into();
    let total: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
    let wide: f32 = CAVES.iter().map(|c| c.1).sum();
    // The last stretch in the west, past the caves, is bare.
    let gap = (total - 76. - wide) / (CAVES.len() + 1) as f32;
    let mut along = 0.;
    CAVES
        .iter()
        .map(|c| {
            along += gap + 0.5 * c.1;
            let mid = on(&line, along);
            let [a, b] = [-0.5, 0.5].map(|k| on(&line, along + k * c.1));
            along += 0.5 * c.1;
            (mid, (b - a).normalize().perp())
        })
        .collect()
}

/// The place `along` metres down `line`.
fn on(line: &[Vec2], mut along: f32) -> Vec2 {
    for w in line.windows(2) {
        let long = w[0].distance(w[1]);
        if along <= long {
            return w[0].lerp(w[1], along / long);
        }
        along -= long;
    }
    line[line.len() - 1]
}

/// Rock from `lo` up to the grass on the cliff's top.
fn rock(s: &mut Site, at: [f32; 4], lo: f32) {
    s.block(ROCK, at, lo, TOP - 1.);
    s.block(DRY, at, TOP - 1., TOP);
}

/// The rock between the caves, and all of it behind them.
fn cliffs(s: &mut Site, ends: &[(Vec2, Option<Vec2>)]) {
    let first = ends[1].1.unwrap_or(Vec2::X);
    let last = ends[ends.len() - 2].1.unwrap_or(Vec2::NEG_X);
    let way = |i: usize| ends[i].1.unwrap_or(if i == 0 { first } else { last });
    let mut back = Vec::new();
    for i in (0..ends.len()).step_by(2) {
        let (a, b) = (ends[i].0, ends[i + 1].0);
        let (u, v) = (way(i), way(i + 1));
        let quad = [a, a + u * BACK, b + v * BACK, b].map(clamp);
        let turn = (u + v).normalize();
        s.placed(a, turn.to_angle(), |s| {
            let quad = quad.map(|p| Vec2::from_angle(-turn.to_angle()).rotate(p - a));
            s.polygon(ROCK, &quad, 0., TOP - 1.);
            s.polygon(DRY, &quad, TOP - 1., TOP);
        });
        back.extend([quad[1], quad[2]]);
    }
    // Everything beyond, out to the model's edge.
    let end = back[back.len() - 1];
    back.extend([
        Vec2::new(-HALF.x, end.y),
        -HALF,
        Vec2::new(HALF.x, -HALF.y),
        Vec2::new(HALF.x, HALF.y),
        Vec2::new(back[0].x, HALF.y),
    ]);
    back.dedup_by(|a, b| a.distance(*b) < 0.5);
    for (c, lo, hi) in [(ROCK, 0., TOP - 1.), (DRY, TOP - 1., TOP)] {
        prism(s.m.part(c), &back, lo, hi, false);
    }
    crate::parts::outline_colliders(&mut s.m, &back, 0., TOP);
}

fn clamp(p: Vec2) -> Vec2 {
    p.clamp(-HALF, HALF)
}

/// The cliff's face drawn in toward the middle of the horseshoe, `k` of its size.
fn drawn(k: f32) -> Vec<Vec2> {
    let hub = at([0., -133.]);
    FACE.map(|p| hub + (at(p) - hub) * k).into()
}

/// The valley from the cliff inward: how far out it is, as a share of the face, and how high.
const FALL: [[f32; 2]; 6] = [
    [1.004, LEDGE],
    [0.955, LEDGE],
    [0.92, 9.],
    [0.88, 5.],
    [0.835, 0.9],
    [0.775, 0.9],
];
const HILL: [[f32; 2]; 7] = [
    [0.775, 0.9],
    [0.74, 5.],
    [0.66, 13.],
    [0.56, 25.],
    [0.44, 36.],
    [0.3, 44.],
    [0.14, 47.],
];

/// How high the valley's ground is at `p`.
fn ground(face: &[Vec2], p: Vec2) -> f32 {
    let hub = at([0., -133.]);
    let way = p - hub;
    // Where the ray from the hub through `p` meets the cliff.
    let k = face.windows(2).find_map(|w| {
        let (a, along) = (w[0] - hub, w[1] - w[0]);
        let across = way.perp_dot(along);
        let share = a.perp_dot(way) / across;
        let out = a.perp_dot(along) / across;
        ((0. ..=1.).contains(&share) && out > 0.).then_some(1. / out)
    });
    let Some(k) = k else { return 0. };
    FALL.windows(2)
        .chain(HILL.windows(2))
        .find(|w| k <= w[0][0] && k >= w[1][0])
        .map_or(if k < 0.2 { HILL[6][1] } else { 0. }, |w| {
            let t = (w[0][0] - k) / (w[0][0] - w[1][0]);
            w[0][1] + t * (w[1][1] - w[0][1])
        })
}

/// The ledge before the caves, the scree under it, the river, and the hill inside the bend.
fn valley(s: &mut Site, lost: bool) {
    for (i, w) in FALL.windows(2).chain(HILL.windows(2)).enumerate() {
        let c = match i {
            0 if lost => TURF,
            0 => CUT,
            1 | 3 => SCREE,
            4 => POOL,
            _ => TURF,
        };
        let (far, near) = (drawn(w[0][0]), drawn(w[1][0]));
        for j in 0..far.len() - 1 {
            let quad = [
                point(far[j], w[0][1]),
                point(far[j + 1], w[0][1]),
                point(near[j + 1], w[1][1]),
                point(near[j], w[1][1]),
            ];
            face(s.m.part(c), &quad, Vec3::Y);
        }
    }
    let crown: Vec<_> = drawn(HILL[6][0])
        .iter()
        .map(|p| point(*p, HILL[6][1]))
        .collect();
    let hub = point(at([0., -133.]), HILL[6][1]);
    for w in crown.windows(2) {
        face(s.m.part(TURF), &[hub, w[0], w[1]], Vec3::Y);
    }
    let line = drawn(1.);
    s.heap(HALF, 7., |p| ground(&line, p));
    let n = s.steps(110, 60, 24);
    for i in 0..n {
        let k = 0.2 + 0.54 * spread(i * 7 + 1);
        let p = on(&drawn(k), 40. + 520. * k * spread(i * 13 + 5));
        if p.x.abs() < HALF.x - 5. && p.y.abs() < HALF.y - 5. {
            s.tree(p, ground(&line, p) - 0.3, 4. + 4. * spread(i * 3));
        }
    }
}

/// The round shelter on the hill across the river, where the whole horseshoe is seen.
fn lookout(s: &mut Site) {
    let p = at([-30., -88.]);
    s.post(CUT, p, &[(4., 43.), (4., 47.6)], s.steps(16, 10, 6));
    for i in 0..6 {
        let q = p + radial(i, 6) * 3.;
        s.block(TIMBER, [q.x, q.y, 0.25, 0.25], 47.6, 50.2);
    }
    s.post(TILE, p, &[(3.9, 50.2), (0.2, 52.4)], s.steps(16, 10, 6));
}

/// One cave in its own frame: `+x` runs into the rock and `z` along the cliff.
fn cave(s: &mut Site, kind: Kind, [w, deep]: [f32; 2], state: State, open: bool) {
    if !open {
        rock(s, [0.5 * BACK, 0., BACK, w], 0.);
        return;
    }
    let ceiling = LEDGE
        + match kind {
            Hall => 5.6,
            Temple => 0.62 * w + 4.6,
            Porch => 4.4,
        };
    let d = deep.min(BACK - 6.);
    s.block(ROCK, [0.5 * BACK, 0., BACK, w], 0., LEDGE);
    s.block(CUT, [0.5 * d, 0., d, w], LEDGE, LEDGE + 0.12);
    rock(s, [0.5 * d, 0., d, w], ceiling);
    match kind {
        Hall => hall(s, [w, d], ceiling, state),
        Temple => temple(s, [w, d], ceiling, state),
        Porch => porch(s, [w, d], ceiling),
    }
    if state.lost {
        for i in 0..s.steps(4, 3, 1) {
            let z = w * (0.24 * i as f32 - 0.36);
            let y = LEDGE + 1.6 + 1.6 * spread(i * 5 + w as usize);
            s.taper(LEAF, [-1.4, z, 2.6, 0.24 * w], LEDGE, y, [1., 0.1 * w]);
        }
    }
}

/// Carved pillars in a row along the mouth.
fn columns(s: &mut Site, x: f32, w: f32, n: usize, hi: f32) {
    for i in 0..n {
        let z = w * ((i as f32 + 0.5) / n as f32 - 0.5);
        column(s, Vec2::new(x, z), hi);
    }
}

fn column(s: &mut Site, p: Vec2, hi: f32) {
    let tall = hi - LEDGE;
    s.block(CUT, [p.x, p.y, 1.1, 1.1], LEDGE, LEDGE + 0.16 * tall);
    let line = [
        (0.46, LEDGE + 0.16 * tall),
        (0.42, LEDGE + 0.8 * tall),
        (0.6, LEDGE + 0.86 * tall),
    ];
    s.post(CUT, p, &line, s.steps(8, 6, 4));
    s.block(CUT, [p.x, p.y, 0.9, 1.9], LEDGE + 0.86 * tall, hi);
}

fn porch(s: &mut Site, [w, d]: [f32; 2], hi: f32) {
    rock(s, [0.5 * (d + BACK), 0., BACK - d, w], LEDGE);
    let n = (w / 3.4).round().max(2.) as usize;
    columns(s, 0.7, w, if s.near() { n } else { n / 2 }, hi);
    if s.near() {
        let at = Vec3::new(d - 0.03, LEDGE + 0.12, 0.);
        let doors = (w / 4.5).floor().max(1.);
        s.lights(SHADE, at, Vec2::NEG_X, [doors, 4.2], [1.3, 2.5]);
    }
}

/// Porch, wall, pillared hall and the Buddha in his own small room at the back.
fn hall(s: &mut Site, [w, d]: [f32; 2], hi: f32, state: State) {
    let front = 3.4;
    columns(s, 0.8, w, 6, hi);
    let doors = [[-0.32 * w, 1.6, 2.6], [0., 2.4, 3.6], [0.32 * w, 1.6, 2.6]];
    s.gateway(
        CUT,
        Vec2::new(front + 0.6, 0.),
        [LEDGE, hi],
        [w, 1.2],
        &doors,
    );
    // The room at the back is cut out of the rock behind the hall.
    let deep = 5.;
    rock(s, [0.5 * (d + deep + BACK), 0., BACK - d - deep, w], LEDGE);
    rock(s, [d + 0.5 * deep, 0., deep, 4.6], LEDGE + 4.2);
    for side in [-1., 1.] {
        let part = 0.5 * (w - 4.6);
        let z = side * 0.5 * (4.6 + part);
        rock(s, [d + 0.5 * deep, z, deep, part], LEDGE);
        // Painted plaster on the hall's walls.
        let long = d - front - 1.2;
        let mid = front + 1.2 + 0.5 * long;
        let z = side * (0.5 * w - 0.06);
        s.block(state.paint, [mid, z, long, 0.12], LEDGE + 0.6, hi - 0.4);
        s.block(
            state.paint,
            [d - 0.06, side * 0.5 * (4.6 + part), 0.12, part - 0.2],
            LEDGE + 0.6,
            hi - 0.4,
        );
        if s.near() {
            let at = Vec3::new(mid, LEDGE + 0.12, side * (0.5 * w - 0.14));
            s.lights(SHADE, at, Vec2::NEG_Y * side, [4., 4.], [1.1, 2.2]);
        }
    }
    s.block(CUT, [d + 3.2, 0., 2.2, 2.8], LEDGE, LEDGE + 0.8);
    s.seated(CUT, Vec2::new(d + 3.3, 0.), Vec2::NEG_X, LEDGE + 0.8, 2.8);
    if !s.near() {
        return;
    }
    // A square of pillars leaves a walk all round.
    let (x0, x1, z1) = (front + 4.6, d - 3., 0.5 * w - 3.6);
    let n = if w > 18. { 6 } else { 4 };
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        for p in [
            Vec2::new(x0, z1 * (2. * t - 1.)),
            Vec2::new(x1, z1 * (2. * t - 1.)),
        ] {
            column(s, p, hi);
        }
        if i > 0 && i + 1 < n {
            for side in [-1., 1.] {
                column(s, Vec2::new(x0 + (x1 - x0) * t, side * z1), hi);
            }
        }
    }
    s.block(
        state.paint,
        [0.5 * (x0 + x1), 0., x1 - x0 - 1.4, 2. * z1 - 1.4],
        hi - 0.1,
        hi,
    );
}

/// A nave between two rows of pillars under a ribbed vault, lit by one great window.
fn temple(s: &mut Site, [w, d]: [f32; 2], hi: f32, state: State) {
    rock(s, [0.5 * (d + BACK), 0., BACK - d, w], LEDGE);
    let nave = 0.31 * w;
    let spring = LEDGE + 4.2;
    let doors = [[-0.36 * w, 1.1, 2.4], [0., 1.8, 3.], [0.36 * w, 1.1, 2.4]];
    s.gateway(CUT, Vec2::new(0.6, 0.), [LEDGE, spring], [w, 1.2], &doors);
    s.placed(Vec2::new(0.6, 0.), 0.5 * PI, |s| {
        let wide = 1.7 * nave;
        let crown = spring + 0.58 * wide;
        let line = [wide, crown.min(hi - 0.6), hi];
        s.bay(CUT, Vec2::ZERO, spring, line, [w - wide, 1.2], false);
    });
    // The aisles are lower than the nave.
    for side in [-1., 1.] {
        let part = 0.5 * w - nave;
        let at = [0.5 * d + 0.6, side * (nave + 0.5 * part), d - 1.2, part];
        s.block(state.paint, at, spring, hi);
    }
    let end = d - 1.6 - nave;
    let n = s.steps(12, 7, 4);
    s.shell(CUT, n, 1, |u, v| {
        let (sin, cos) = (PI * u).sin_cos();
        Vec3::new(1.2 + (d - 1.2) * v, spring + nave * sin, nave * cos)
    });
    let gap = if s.near() { 1.9 } else { 5. };
    let count = ((end - 2.4) / gap) as usize;
    for i in 0..=count {
        let x = 2.4 + gap * i as f32;
        for side in [-1., 1.] {
            let p = Vec2::new(x, side * nave);
            s.post(CUT, p, &[(0.36, LEDGE), (0.32, spring)], s.steps(8, 6, 4));
        }
        if s.full() && i.is_multiple_of(2) {
            rib(s, [x, spring, nave]);
        }
    }
    let p = Vec2::new(end, 0.);
    let r = 0.52 * nave;
    let m = s.steps(18, 12, 7);
    let line = [
        (1.1 * r, LEDGE),
        (r, LEDGE + 1.7 * r),
        (1.04 * r, LEDGE + 2.2 * r),
        (0.7 * r, LEDGE + 2.8 * r),
        (0.2 * r, LEDGE + 3. * r),
    ];
    s.post(CUT, p, &line, m);
    s.block(
        CUT,
        [p.x, 0., 0.7 * r, 0.7 * r],
        LEDGE + 2.9 * r,
        LEDGE + 3.4 * r,
    );
    s.block(CUT, [p.x, 0., r, r], LEDGE + 3.4 * r, LEDGE + 3.6 * r);
    if !state.old_only && w < 10. && d < 17. {
        s.seated(
            CUT,
            Vec2::new(p.x - 1.05 * r, 0.),
            Vec2::NEG_X,
            LEDGE + 0.5,
            1.8,
        );
    }
}

fn rib(s: &mut Site, [x, spring, r]: [f32; 3]) {
    let at = |i: usize| {
        let (sin, cos) = (PI * i as f32 / 8.).sin_cos();
        Vec3::new(x, spring + (r - 0.12) * sin, (r - 0.12) * cos)
    };
    for i in 0..8 {
        s.rod(TIMBER, at(i), at(i + 1), 0.09);
    }
}
