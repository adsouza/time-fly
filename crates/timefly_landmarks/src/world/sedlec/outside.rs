//! The upper chapel on its terrace, and the porch before the lower one, from outside.
use super::*;
use crate::ornament::Panel;

/// The upper chapel's nave and choir: from and to along the axis, half the width, and the eaves
/// and the ridge over the terrace.
struct Body {
    x: [f32; 2],
    half: f32,
    eaves: f32,
    ridge: f32,
}
const NAVE: Body = Body {
    x: [-10.3, 0.6],
    half: 5.5,
    eaves: 8.3,
    ridge: 12.4,
};
const CHOIR: Body = Body {
    x: [0.6, 9.2],
    half: 3.9,
    eaves: 7.6,
    ridge: 11.2,
};
/// The west towers: how far off the axis, their radius, and their stonework's top.
const TOWER_Z: f32 = 5.2;
const TOWER_R: f32 = 1.3;
const TOWER_TOP: f32 = TERRACE + 12.2;

/// A pointed window or panel's outline about the middle of its sill.
fn lancet(half: f32, sill: f32, head: f32, n: usize) -> Vec<Vec2> {
    let spring = head - kit::arch_rise(half, 0.8);
    let mut p = vec![Vec2::new(-half, sill), Vec2::new(half, sill)];
    p.extend(
        kit::arch_section(half, 0.8, n)
            .into_iter()
            .rev()
            .map(|q| Vec2::new(q.x, spring + q.y)),
    );
    p
}

/// A pointed panel on a wall, white plaster or leaded glass, in a chamfered stone frame.
fn panel(s: &mut Site, wall: Panel, half: f32, [sill, head]: [f32; 2], glass: bool) {
    if !s.near() {
        return;
    }
    let n = s.steps(8, 4, 2);
    let colour = if glass { LEADED } else { LIMEWASH };
    wall.paint(&mut s.m, colour, 0.04, &lancet(half, sill, head, n));
    if s.full() && glass {
        let out = 0.07 * wall.right.cross(wall.up);
        let at = |x: f32, y: f32| wall.point(Vec2::new(x, y)) + out;
        let spring = head - kit::arch_rise(half, 0.8);
        let part = s.m.part(ASHLAR);
        for x in [-0.33 * half, 0.33 * half] {
            wire(
                part,
                at(x, sill),
                at(x, spring + 0.5 * (head - spring)),
                0.05,
            );
        }
        for (a, b) in [(-half, 0.33 * half), (half, -0.33 * half)] {
            wire(part, at(a, spring), at(b, head - 0.35), 0.05);
        }
        wire(part, at(-half, spring), at(half, spring), 0.04);
    }
}

/// A stepped buttress against a wall at `at`, standing out along `out`.
fn buttress(s: &mut Site, at: Vec2, out: Vec2, top: f32) {
    let wide = 0.8;
    let side = out.perp().abs() * wide;
    for (deep, lo, hi) in [(1.1, -0.1, 0.52 * top), (0.7, 0.52 * top, top)] {
        let c = at + out * 0.5 * deep;
        let size = side + out.abs() * deep;
        s.block(
            ASHLAR,
            [c.x, c.y, size.x, size.y],
            TERRACE + lo,
            TERRACE + hi,
        );
        if !s.near() {
            continue;
        }
        // The weathering on its head slopes up to the wall.
        let y = TERRACE + hi;
        let edge = |t: f32, k: f32| at + out * t + out.perp() * k * 0.5 * wide;
        let (a, b) = (point(edge(deep, -1.), y), point(edge(deep, 1.), y));
        let (c, d) = (point(edge(0., 1.), y + 0.6), point(edge(0., -1.), y + 0.6));
        let part = s.m.part(ASHLAR);
        face(part, &[a, b, c, d], point(out, 1.));
        for (p, q, k) in [(b, c, 1.), (a, d, -1.)] {
            face(part, &[p, q, q.with_y(y)], point(out.perp() * k, 0.));
        }
    }
}

/// A roof with its eaves round the plan and its ridge along `x`, hipped by these lengths at
/// either end (a gable where 0).
fn roof(s: &mut Site, b: &Body, hips: [f32; 2]) {
    let over = 0.35;
    let [x0, x1] = [b.x[0] - over * f32::from(hips[0] > 0.), b.x[1] + over];
    let (z, y, top) = (b.half + over, TERRACE + b.eaves, TERRACE + b.ridge);
    let [r0, r1] = [v(x0 + hips[0], top, 0.), v(x1 - hips[1], top, 0.)];
    let c = |x: f32, k: f32| v(x, y, k * z);
    let mid = v(0.5 * (x0 + x1), y, 0.);
    let mut put = |colour: Colour, pts: &[Vec3]| {
        let out = pts.iter().copied().sum::<Vec3>() / pts.len() as f32 - mid;
        face(s.m.part(colour), pts, out);
    };
    for k in [-1., 1.] {
        put(SLATE, &[c(x0, k), c(x1, k), r1, r0]);
    }
    put(
        if hips[0] > 0. { SLATE } else { ASHLAR },
        &[c(x0, -1.), c(x0, 1.), r0],
    );
    put(SLATE, &[c(x1, -1.), c(x1, 1.), r1]);
    face(
        s.m.part(ASHLAR),
        &[c(x0, -1.), c(x1, -1.), c(x1, 1.), c(x0, 1.)],
        Vec3::NEG_Y,
    );
    for i in 0..6 {
        let t = (i as f32 + 0.5) / 6.;
        let (lo, hi) = (x0 + hips[0] * t, x1 - hips[1] * t);
        s.m.collide(
            v(0.5 * (lo + hi), y + (top - y) * t, 0.),
            v(hi - lo, (top - y) / 6., 2. * z * (1. - t)),
        );
    }
}

/// The upper chapel, its towers and flèche, and the terrace's edge.
pub(super) fn upper(s: &mut Site, stage: Stage) {
    for b in [&NAVE, &CHOIR] {
        let [x0, x1] = b.x;
        let plan = [0.5 * (x0 + x1), 0., x1 - x0, 2. * b.half];
        s.block(ASHLAR, plan, TERRACE - 0.1, TERRACE + b.eaves);
        if s.near() {
            let plinth = [plan[0], 0., plan[2] + 0.4, plan[3] + 0.4];
            s.block(ASHLAR, plinth, TERRACE - 0.1, TERRACE + 1.1);
            let cornice = [plan[0], 0., plan[2] + 0.5, plan[3] + 0.5];
            s.block(ASHLAR, cornice, TERRACE + b.eaves - 0.3, TERRACE + b.eaves);
        }
    }
    roof(s, &NAVE, [0., 3.2]);
    roof(s, &CHOIR, [0., 2.2]);
    if s.near() {
        sides(s);
    }
    west_front(s, stage);
    let baroque = stage >= Stage::Santini;
    for side in [-1., 1.] {
        tower(s, Vec2::new(NAVE.x[0] + 0.4, side * TOWER_Z), baroque);
    }
    fleche(s, baroque);
}

/// The buttresses, the windows and the blind panels between them.
fn sides(s: &mut Site) {
    for k in [-1., 1.] {
        let out = Vec2::new(0., k);
        let wall = |x: f32, half: f32| Panel::wall(v(x, TERRACE, k * half), v(0., 0., k));
        for x in [-7., -3.4, 0.2] {
            buttress(s, Vec2::new(x, k * NAVE.half), out, 6.9);
        }
        for x in [4.3, 8.8] {
            buttress(s, Vec2::new(x, k * CHOIR.half), out, 6.);
        }
        panel(s, wall(-8.35, NAVE.half), 0.65, [1.5, 7.2], false);
        panel(s, wall(-5.2, NAVE.half), 0.95, [2.9, 7.2], true);
        panel(s, wall(-1.6, NAVE.half), 0.75, [1.5, 7.2], false);
        panel(s, wall(2.3, CHOIR.half), 0.95, [3.4, 6.6], true);
        panel(s, wall(6.6, CHOIR.half), 1.2, [1.5, 6.6], false);
        // The low panel under the choir's window.
        let low = wall(2.3, CHOIR.half);
        low.fill(
            &mut s.m,
            LIMEWASH,
            0.04,
            Vec2::new(-0.95, 1.5),
            Vec2::new(0.95, 3.1),
        );
        let east = Vec2::new(CHOIR.x[1], k * (CHOIR.half - 0.4));
        buttress(s, east, Vec2::X, 6.);
    }
    let east = Panel::wall(v(CHOIR.x[1], TERRACE, 0.), Vec3::X);
    panel(s, east, 1.4, [2., 7.], true);
}

/// The west front between the towers, with a stone gable or Santini's white one.
fn west_front(s: &mut Site, stage: Stage) {
    let x = NAVE.x[0];
    let front = Panel::wall(v(x, TERRACE, 0.), Vec3::NEG_X);
    panel(s, front, 1.05, [3., 7.5], true);
    for k in [-1., 1.] {
        panel(
            s,
            front.placed(Vec2::new(2.6 * k, 0.), 1.),
            0.6,
            [3., 7.2],
            false,
        );
    }
    let eaves = TERRACE + NAVE.eaves;
    if stage < Stage::Santini {
        // The stone gable stands over the roof, stepped to its cross.
        for i in 0..4 {
            let half = 4.4 - 1.15 * i as f32;
            let y = eaves + 1.2 * i as f32;
            s.block(ASHLAR, [x + 0.25, 0., 0.7, 2. * half], y, y + 1.2);
        }
        let top = eaves + 4.8;
        s.block(ASHLAR, [x + 0.25, 0., 0.16, 0.16], top, top + 1.2);
        s.block(ASHLAR, [x + 0.25, 0., 0.16, 0.8], top + 0.65, top + 0.8);
        return;
    }
    // Santini's: a white screen that sweeps in to a segmental top, with the Virgin over it.
    let n = s.steps(10, 5, 2);
    let mut ring = vec![Vec2::new(-4., 0.), Vec2::new(4., 0.), Vec2::new(4., 1.5)];
    let sweep = |k: f32| {
        (1..=n).map(move |i| {
            let a = 0.5 * PI * i as f32 / n as f32;
            Vec2::new(k * (4. - 1.6 * a.sin()), 3.1 - 1.6 * a.cos())
        })
    };
    ring.extend(sweep(1.));
    ring.extend((0..=2 * n).map(|i| {
        let t = 1. - i as f32 / n as f32;
        Vec2::new(2.4 * t, 3.3 + 1.1 * (1. - t * t))
    }));
    ring.extend(sweep(-1.).collect::<Vec<_>>().into_iter().rev());
    ring.push(Vec2::new(-4., 1.5));
    let poly: Vec<Vec2> = ring.iter().map(|p| Vec2::new(p.x, p.y + eaves)).collect();
    screen(s, [x - 0.1, x + 0.5], &poly);
    if s.full() {
        let face_of = Panel::wall(v(x - 0.1, eaves, 0.), Vec3::NEG_X);
        let recess = lancet(1.5, 0.5, 2.9, 8);
        face_of.paint(&mut s.m, STUCCO, 0.03, &recess);
    }
    for (half, y) in [(4.15, 0.), (2.6, 3.1)] {
        s.block(
            ASHLAR,
            [x + 0.2, 0., 0.9, 2. * half],
            eaves + y,
            eaves + y + 0.2,
        );
    }
    let foot = eaves + 4.3;
    s.block(ASHLAR, [x + 0.2, 0., 0.6, 0.6], foot, foot + 0.4);
    s.roundel(
        ASHLAR,
        [x + 0.2, 0.],
        &[
            (0.34, foot + 0.4),
            (0.26, foot + 1.),
            (0.3, foot + 1.45),
            (0.12, foot + 1.65),
            (0.15, foot + 1.8),
            (0., foot + 2.),
        ],
    );
}

/// A wall of outline `poly` (`z`, `y`) from `x[0]` to `x[1]`, symmetric about the axis.
fn screen(s: &mut Site, x: [f32; 2], poly: &[Vec2]) {
    let b = s.m.part(LIMEWASH);
    for t in crate::parts::triangulate(poly) {
        for (x, out) in [(x[0], Vec3::NEG_X), (x[1], Vec3::X)] {
            face(b, &t.map(|i| v(x, poly[i].y, poly[i].x)), out);
        }
    }
    let mid = poly.iter().copied().sum::<Vec2>() / poly.len() as f32;
    for (p, q) in poly.iter().zip(poly.iter().cycle().skip(1)) {
        let n = (*q - *p).perp();
        let n = if n.dot(0.5 * (*p + *q) - mid) < 0. {
            -n
        } else {
            n
        };
        let at = |x: f32, p: &Vec2| v(x, p.y, p.x);
        let quad = [at(x[0], p), at(x[0], q), at(x[1], q), at(x[1], p)];
        face(b, &quad, v(0., n.y, n.x));
    }
    let [lo, hi] = poly
        .iter()
        .fold([f32::MAX, f32::MIN], |[a, b], p| [a.min(p.y), b.max(p.y)]);
    let rows = 5;
    for i in 0..rows {
        let y = lo + (hi - lo) * (i as f32 + 0.5) / rows as f32;
        let half = poly
            .windows(2)
            .filter(|w| (w[0].y > y) != (w[1].y > y))
            .map(|w| {
                let t = (y - w[0].y) / (w[1].y - w[0].y);
                (w[0].x + t * (w[1].x - w[0].x)).abs()
            })
            .fold(0., f32::max);
        s.m.collide(
            v(0.5 * (x[0] + x[1]), y, 0.),
            v(x[1] - x[0], (hi - lo) / rows as f32, 2. * half),
        );
    }
}

/// A west tower: a slender shaft with a slate spire, or with Santini's openwork helmet.
fn tower(s: &mut Site, p: Vec2, baroque: bool) {
    let (r, top) = (TOWER_R, TOWER_TOP);
    let shaft = [
        (r + 0.35, TERRACE - 0.1),
        (r + 0.35, TERRACE + 1.2),
        (r + 0.12, TERRACE + 1.4),
        (r + 0.12, TERRACE + 6.),
        (r - 0.1, TERRACE + 6.3),
        (r - 0.1, top - 0.3),
        (r + 0.1, top - 0.2),
        (r + 0.1, top),
    ];
    let six = |s: &mut Site, colour: Colour, profile: &[(f32, f32)]| {
        castles::round(&mut s.m, colour, p, profile, 6);
    };
    six(s, ASHLAR, &shaft);
    if !baroque {
        six(s, SLATE, &[(r + 0.15, top), (0., top + 5.)]);
        return;
    }
    six(
        s,
        COPPER,
        &[(r + 0.25, top), (0.95, top + 0.5), (0.85, top + 0.8)],
    );
    lantern(s, p, 0.8, [top + 0.8, top + 2.4]);
    helmet(s, p, 1., top + 2.4);
}

/// An open lantern: six posts round a slim core.
fn lantern(s: &mut Site, p: Vec2, r: f32, y: [f32; 2]) {
    castles::round(
        &mut s.m,
        COPPER,
        p,
        &[(0.45 * r, y[0]), (0.45 * r, y[1])],
        6,
    );
    if s.near() {
        for i in 0..6 {
            let q = p + radial(i, 6) * (r - 0.1);
            s.beam(COPPER, point(q, y[0]), point(q, y[1]), 0.1);
        }
    }
}

/// The swelling roof over a lantern of radius `r`, its spindle and its star.
fn helmet(s: &mut Site, p: Vec2, r: f32, y: f32) {
    s.roundel(
        COPPER,
        [p.x, p.y],
        &[
            (1.05 * r, y),
            (1.1 * r, y + 0.2),
            (0.6 * r, y + 0.5),
            (0.55 * r, y + 0.8),
            (0.72 * r, y + 1.1),
            (0.3 * r, y + 1.5),
            (0.1, y + 1.8),
            (0.06, y + 2.8),
        ],
    );
    if s.near() {
        s.roundel(
            GILT,
            [p.x, p.y],
            &[(0., y + 2.75), (0.16, y + 2.9), (0., y + 3.05)],
        );
        let top = point(p, y + 3.0);
        let b = s.m.part(GILT);
        wire(b, top, top + Vec3::Y * 0.6, 0.03);
        wire(b, top + v(0., 0.35, -0.2), top + v(0., 0.35, 0.2), 0.03);
    }
}

/// The flèche on the nave's ridge.
fn fleche(s: &mut Site, baroque: bool) {
    let p = Vec2::new(-2.9, 0.);
    let foot = TERRACE + NAVE.ridge - 1.;
    if !baroque {
        castles::round(
            &mut s.m,
            SLATE,
            p,
            &[(0.8, foot), (0.6, foot + 2.), (0., foot + 6.)],
            8,
        );
        return;
    }
    castles::round(
        &mut s.m,
        COPPER,
        p,
        &[
            (1., foot),
            (0.75, foot + 1.6),
            (1.05, foot + 1.9),
            (0.8, foot + 2.1),
        ],
        8,
    );
    lantern(s, p, 0.8, [foot + 2.1, foot + 3.7]);
    helmet(s, p, 1.15, foot + 3.7);
}

/// The porch's roof and, in Santini's, its side annexes and the stairs up to the upper chapel.
/// Its walls are the lower chapel's business ([`hall::porch`]), having two sides.
pub(super) fn porch(s: &mut Site, stage: Stage) {
    let long = -OUT - PORCH_X;
    let at = [0.5 * (PORCH_X - OUT), 0., long, 2. * PORCH_Z];
    let over = [at[0], 0., long + 0.6, at[3] + 0.6];
    let baroque = stage >= Stage::Santini;
    s.block(if baroque { LIMEWASH } else { ASHLAR }, over, 7.75, 7.95);
    s.taper(SLATE, over, 7.95, 10.3, [long - 3.6, 0.2]);
    // The steps up to its door.
    s.block(FLAG, [PORCH_X - 0.6, 0., 1.4, 3.4], YARD - 1., PORCH - 0.02);
    s.block(FLAG, [PORCH_X - 1.2, 0., 1.4, 4.6], YARD - 1., PORCH - 0.18);
    if !baroque {
        return;
    }
    for k in [-1., 1.] {
        let z = k * (PORCH_Z + 1.05);
        let annex = [-13.3, z, 2.8, 2.1];
        s.block(LIMEWASH, annex, YARD - 1., YARD + 5.4);
        s.block(LIMEWASH, [-13.3, z, 3.1, 2.4], YARD + 5.4, YARD + 5.6);
        s.taper(
            SLATE,
            [-13.3, z, 3.3, 2.5],
            YARD + 5.6,
            YARD + 6.9,
            [0.2, 0.2],
        );
        // A flight against the porch's side, up to the annex's door.
        let [foot, head] = [-18.9, -14.7];
        let n = s.steps(14, 7, 4);
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let x = foot + (head - foot) * t;
            let top = YARD + 0.35 + 2.35 * (i + 1) as f32 / n as f32;
            let z = k * (PORCH_Z + 0.75);
            s.block(FLAG, [x, z, (head - foot) / n as f32, 1.5], YARD - 1., top);
        }
        let door = Panel::wall(v(-14.7, YARD + 2.7, k * (PORCH_Z + 0.8)), Vec3::NEG_X);
        panel(s, door, 0.5, [0., 2.2], true);
    }
}
