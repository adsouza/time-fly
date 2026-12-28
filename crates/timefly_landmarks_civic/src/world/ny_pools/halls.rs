//! The buildings: bathhouses, filter houses, towers and gates.
use super::basins::Shape;
use super::*;

/// What a building is made of.
#[derive(Clone, Copy)]
pub(super) struct Works {
    pub wall: Colour,
    pub trim: Colour,
    pub pane: Colour,
    pub roof: Colour,
}

/// A row of openings: foot, crown and head, with the pitch between them and their width.
#[derive(Clone, Copy)]
pub(super) struct Row(pub [f32; 2], pub Head, pub [f32; 2]);

/// `[x0, x1, z0, z1]` as `[x, z, w, d]`.
pub(super) fn centred([x0, x1, z0, z1]: [f32; 4]) -> [f32; 4] {
    [0.5 * (x0 + x1), 0.5 * (z0 + z1), x1 - x0, z1 - z0]
}

fn walls(s: &mut Site, c: Colour, at: [f32; 4], lo: f32, hi: f32) {
    s.with_finish(Finish::Brick, |s| s.block(c, at, lo, hi));
}

/// A flat-roofed block `high` over the deck: brick on a stone foot, with a coping round the roof.
pub(super) fn hall(s: &mut Site, w: &Works, at: [f32; 4], high: f32, rows: &[Row]) {
    let at = centred(at);
    let top = DECK_M + high;
    walls(s, w.wall, at, 0., top);
    let [x, z, l, d] = at;
    s.block(w.roof, [x, z, l - 0.8, d - 0.8], top, top + 0.12);
    if s.near() {
        s.course(w.trim, at, [DECK_M, DECK_M + 0.5], 0.08);
        s.course(w.trim, at, [top - 0.45, top - 0.02], 0.14);
    }
    openings(s, w, at, rows);
}

fn openings(s: &mut Site, w: &Works, at: [f32; 4], rows: &[Row]) {
    for Row([lo, hi], head, pitch) in rows {
        let floor = [(DECK_M + lo, DECK_M + hi, *head)];
        s.windows([w.pane, w.trim], at, &floor, *pitch);
    }
}

/// A block under a hipped roof that rises `rise` above its walls.
pub(super) fn hipped(s: &mut Site, w: &Works, at: [f32; 4], [high, rise]: [f32; 2], rows: &[Row]) {
    let [x, z, l, d] = centred(at);
    let eaves = DECK_M + high;
    walls(s, w.wall, [x, z, l, d], 0., eaves);
    s.hipped(w.roof, [x, z, l + 0.8, d + 0.8], [eaves, eaves + rise]);
    if s.near() {
        s.course(w.trim, [x, z, l, d], [eaves - 0.4, eaves - 0.02], 0.2);
    }
    openings(s, w, [x, z, l, d], rows);
}

/// A round hall or tower of radius `r`, with `n` tall windows and a flat cap.
pub(super) fn drum(s: &mut Site, w: &Works, c: [f32; 2], [r, high]: [f32; 2], n: usize) {
    let top = DECK_M + high;
    s.with_finish(Finish::Brick, |s| s.turn(w.wall, c, &[(r, 0.), (r, top)]));
    s.turn(
        w.trim,
        c,
        &[(r + 0.2, top - 0.5), (r + 0.2, top), (0., top + 0.1)],
    );
    s.turn(
        w.roof,
        c,
        &[(r - 0.5, top), (r - 0.5, top + 0.15), (0., top + 0.25)],
    );
    let wide = (0.45 * TAU * r / n.max(1) as f32).min(1.6);
    for k in 0..n {
        let wall = Wall::round(c.into(), r + 0.05, TAU * k as f32 / n as f32, s.lod);
        let o = Opening::new(0., wide, DECK_M + 0.35 * high, top - 1., Head::Flat);
        s.window([w.pane, w.trim], wall, o);
    }
}

/// A flat-roofed block with any outline.
pub(super) fn wing(s: &mut Site, w: &Works, shape: Shape, high: f32) {
    let ring = shape.outline(if s.full() { Lod::Mid } else { Lod::Far });
    let top = DECK_M + high;
    s.with_finish(Finish::Brick, |s| s.polygon(w.wall, &ring, 0., top));
    s.polygon(w.trim, &ring, top, top + 0.1);
    let mid = ring.iter().sum::<Vec2>() / ring.len() as f32;
    let inner: Vec<Vec2> = ring.iter().map(|p| mid.lerp(*p, 0.95)).collect();
    s.polygon(w.roof, &inner, top + 0.1, top + 0.2);
    let sides = ring.iter().zip(ring.iter().cycle().skip(1));
    let ccw = ring.iter().zip(ring.iter().cycle().skip(1));
    let turn: f32 = ccw.map(|(a, b)| a.perp_dot(*b)).sum();
    for (a, b) in sides {
        let out = -(b - a).perp() * turn.signum();
        if a.distance(*b) < 2. {
            continue;
        }
        let wall = Wall::new((0.5 * (a + b)).into(), out.into(), s.lod);
        let floor = [(DECK_M + 1.2, DECK_M + high - 0.9, Head::Flat)];
        s.window_rows([w.pane, w.trim], wall, a.distance(*b), &floor, [3.4, 1.5]);
    }
}

/// A block with an arched way `wide` and `crown` high through it along `z`.
pub(super) fn gate(s: &mut Site, w: &Works, at: [f32; 4], high: f32, [wide, crown]: [f32; 2]) {
    let [x, z, l, d] = centred(at);
    let top = DECK_M + high;
    let pier = 0.5 * (l - wide);
    for side in [-1., 1.] {
        let mid = x + side * 0.5 * (wide + pier);
        walls(s, w.wall, [mid, z, pier, d], 0., top);
        let foot = [mid, z, pier, d];
        s.course(w.trim, foot, [DECK_M, DECK_M + 0.8], 0.1);
    }
    let crown = DECK_M + crown;
    walls(s, w.wall, [x, z, wide, d], crown, top);
    s.block(w.roof, [x, z, l - 0.8, d - 0.8], top, top + 0.12);
    s.course(w.trim, [x, z, l, d], [top - 0.6, top - 0.02], 0.18);
    let front = Wall::new([x, z + 0.5 * d], [0., 1.], s.lod);
    let arch = Opening::new(0., wide, DECK_M, crown, Head::Round);
    s.with_finish(Finish::Brick, |s| {
        front.arch(s.m.part(w.wall), arch, [wide, crown], [-d, 0.]);
    });
    let back = Wall::new([x, z - 0.5 * d], [0., -1.], s.lod);
    s.with_finish(Finish::Brick, |s| {
        back.arch(s.m.part(w.wall), arch, [wide, crown], [-0.1, 0.]);
    });
    if s.near() {
        for wall in [front, back] {
            wall.frame(s.m.part(w.trim), arch, 0.5, 0.2);
        }
    }
}

/// A square tower with a slit up each face and a stone cap.
pub(super) fn tower(s: &mut Site, w: &Works, [x, z]: [f32; 2], wide: f32, high: f32) {
    let at = [x, z, wide, wide];
    let top = DECK_M + high;
    walls(s, w.wall, at, 0., top);
    s.block(w.trim, [x, z, wide + 0.4, wide + 0.4], top - 0.5, top);
    s.block(w.trim, [x, z, 0.7 * wide, 0.7 * wide], top, top + 0.9);
    let slit = [(DECK_M + 0.45 * high, top - 1.2, Head::Flat)];
    s.windows([w.pane, w.trim], at, &slit, [wide, 0.22 * wide]);
}

/// Broad steps from the street at `foot` up to the deck, climbing along `way`.
pub(super) fn steps(s: &mut Site, foot: [f32; 2], way: [f32; 2], wide: f32) {
    let way = Vec2::from(way);
    let run = 3.;
    let mid = Vec2::from(foot) + 0.5 * run * way;
    // A flight climbs toward its own -z.
    s.placed(mid, way.to_angle() + 0.5 * PI, |s| {
        s.stairs([0., 0., wide, run], 0., DECK_M);
    });
}

/// Sunshades: cloth roofs on posts over `[x0, x1, z0, z1]`.
pub(super) fn shades(s: &mut Site, c: Colour, at: [f32; 4], n: usize) {
    if !s.near() {
        return;
    }
    let [x, z, l, d] = centred(at);
    for u in bays(l, n) {
        let y = DECK_M + 3.;
        let own = [x + u, z, 0.86 * l / n as f32, d];
        s.taper(c, own, y, y + 0.8, [0.3 * own[2], 0.3 * d]);
        for (a, b) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
            let p = Vec2::new(x + u + 0.4 * a * own[2], z + 0.45 * b * d);
            s.rod(METAL, point(p, DECK_M), point(p, y + 0.1), 0.08);
        }
    }
}
