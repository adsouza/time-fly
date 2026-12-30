//! What Casa Loma is dressed with, inside and out: battlements, leaded windows, chimneys, panelling.
use super::*;
use crate::world::facade::{Head, Opening, Wall};

/// A block over `[x0, x1, z0, z1]`, from `y[0]` to `y[1]`.
pub(super) fn mass(s: &mut Site, c: Colour, at: [f32; 4], [lo, hi]: [f32; 2]) {
    s.block(c, rect(at), lo, hi);
}

/// A wall that faces a point of the compass, along which places are given as in the plan: `x` along
/// a north or south wall, `z` along an east or west one.
#[derive(Clone, Copy)]
pub(super) struct Side {
    pub(super) wall: Wall,
    turn: f32,
}

pub(super) fn south(s: &Site, z: f32) -> Side {
    side(s, [0., z], [0., 1.], 1.)
}
pub(super) fn north(s: &Site, z: f32) -> Side {
    side(s, [0., z], [0., -1.], -1.)
}
pub(super) fn east(s: &Site, x: f32) -> Side {
    side(s, [x, 0.], [1., 0.], -1.)
}
pub(super) fn west(s: &Site, x: f32) -> Side {
    side(s, [x, 0.], [-1., 0.], 1.)
}
fn side(s: &Site, at: [f32; 2], out: [f32; 2], turn: f32) -> Side {
    Side {
        wall: Wall::new(at, out, s.lod),
        turn,
    }
}
/// The outer face of the wall from `a` to `b`, seen from its left end to its right one. Places on
/// it are given from its middle.
pub(super) fn slant(s: &Site, a: [f32; 2], b: [f32; 2]) -> Side {
    let [a, b] = [Vec2::from(a), Vec2::from(b)];
    let mid: [f32; 2] = ((a + b) / 2.).into();
    side(s, mid, (b - a).perp().into(), 1.)
}

impl Side {
    pub(super) fn at(&self, t: f32) -> f32 {
        self.turn * t
    }
    fn span(&self, [a, b]: [f32; 2]) -> [f32; 2] {
        let [a, b] = [self.at(a), self.at(b)];
        [a.min(b), a.max(b)]
    }
    /// A box on the wall, `proud` of it.
    pub(super) fn rib(&self, s: &mut Site, c: Colour, u: [f32; 2], y: [f32; 2], proud: f32) {
        self.wall.rib(s.m.part(c), self.span(u), y, proud);
    }
    /// A flat patch of the wall, `proud` of it.
    pub(super) fn patch(&self, s: &mut Site, c: Colour, u: [f32; 2], y: [f32; 2], proud: f32) {
        let [a, b] = self.span(u);
        let p = |u, y| self.wall.point(u, y, proud);
        let ring = [p(a, y[0]), p(b, y[0]), p(b, y[1]), p(a, y[1])];
        face(s.m.part(c), &ring, point(self.wall.out, 0.));
    }
}

/// How a window is made: its glass, its frame, and its lights across and up.
#[derive(Clone, Copy)]
pub(super) struct Glazing {
    pub(super) pane: Colour,
    pub(super) frame: Colour,
    pub(super) lights: [usize; 2],
}
/// Two lights over two in cast stone, as most of the castle's windows are.
pub(super) const TWO: Glazing = Glazing {
    pane: LEADED,
    frame: CAST,
    lights: [2, 2],
};
pub(super) const ONE: Glazing = Glazing {
    lights: [1, 2],
    ..TWO
};
pub(super) const FOUR: Glazing = Glazing {
    lights: [4, 2],
    ..TWO
};
impl Glazing {
    /// The same window from the room behind it.
    pub(super) fn within(self) -> Self {
        Glazing {
            pane: DAY,
            frame: TRIM,
            ..self
        }
    }
}

/// A window about `t` along a wall, `wide` across and from `y[0]` to `y[1]`.
pub(super) fn window(s: &mut Site, side: Side, t: f32, wide: f32, [lo, hi]: [f32; 2], g: Glazing) {
    if !s.near() {
        return;
    }
    let u = side.at(t);
    let o = Opening::new(u, wide, lo, hi, Head::Flat);
    side.wall.pane(s.m.part(g.pane), o, 0.07);
    side.wall.frame(s.m.part(g.frame), o, 0.2, 0.16);
    if !s.full() {
        return;
    }
    let half = wide / 2.;
    let part = s.m.part(g.frame);
    side.wall.rib(
        part,
        [u - half - 0.28, u + half + 0.28],
        [lo - 0.2, lo],
        0.22,
    );
    let [across, up] = g.lights;
    for k in 1..across {
        let u = u - half + wide * k as f32 / across as f32;
        side.wall.rib(part, [u - 0.06, u + 0.06], [lo, hi], 0.12);
    }
    for k in 1..up {
        // The upper lights are the shorter ones.
        let y = lo + (hi - lo) * (k as f32 / up as f32).powf(0.75);
        side.wall
            .rib(part, [u - half, u + half], [y - 0.05, y + 0.05], 0.1);
    }
}

/// Rows of the same window: at each of `ts` along the wall and each `(foot, crown)` up it.
pub(super) fn windows(
    s: &mut Site,
    side: Side,
    ts: &[f32],
    wide: f32,
    ys: &[[f32; 2]],
    g: Glazing,
) {
    for &t in ts {
        for &y in ys {
            window(s, side, t, wide, y, g);
        }
    }
}

/// A straight wall of any bearing from `a` to `b`, `thick` through, with one box to stop the fly.
pub(super) fn upright(s: &mut Site, c: Colour, [a, b]: [Vec2; 2], [lo, hi]: [f32; 2], thick: f32) {
    let way = b - a;
    let side = way.normalize().perp() * 0.5 * thick;
    let ring = [a + side, b + side, b - side, a - side];
    prism(s.m.part(c), &ring, lo, hi, true);
    s.m.colliders.push(crate::models::Collider {
        shell: None,
        yaw: -way.to_angle(),
        centre: point((a + b) / 2., (lo + hi) / 2.),
        half: v(way.length() / 2., (hi - lo) / 2., thick / 2.),
    });
}

/// A battlemented parapet on the wall's top at `y`, from `a` to `b`.
pub(super) fn crenel(s: &mut Site, a: [f32; 2], b: [f32; 2], y: f32) {
    let [a, b] = [Vec2::from(a), Vec2::from(b)];
    if !s.near() {
        upright(s, CAST, [a, b], [y, y + 0.9], 0.5);
        return;
    }
    upright(s, CAST, [a, b], [y, y + 0.6], 0.5);
    if !s.full() {
        return;
    }
    let long = a.distance(b);
    let wall = Wall::new(((a + b) / 2.).into(), (b - a).perp().into(), s.lod);
    let n = (long / 1.7).round().max(1.) as usize;
    let part = s.m.part(CAST);
    for u in crate::world::facade::bays(long, n) {
        wall.bar(
            part,
            [u - 0.45, u + 0.45],
            [y + 0.6, y + 1.15],
            [-0.25, 0.25],
        );
    }
}

/// [`crenel`] round the block over `[x0, x1, z0, z1]`.
pub(super) fn crenel_round(s: &mut Site, [x0, x1, z0, z1]: [f32; 4], y: f32) {
    let ring = [[x0, z0], [x1, z0], [x1, z1], [x0, z1], [x0, z0]];
    for w in ring.windows(2) {
        crenel(s, w[0], w[1], y);
    }
}

/// A carved crest with a pinnacle over a parapet, `high` above `y`.
pub(super) fn crest(s: &mut Site, [x, z]: [f32; 2], y: f32, high: f32) {
    if !s.near() {
        return;
    }
    let line = [
        (0.42, 0.),
        (0.42, 0.45),
        (0.16, 0.6),
        (0.24, 0.75),
        (0., 1.),
    ];
    s.roundel(CAST, [x, z], &line.map(|(r, t)| (r, y + high * t)));
}

/// A tall stack of `flues` round flues along `x` on one foot.
pub(super) fn chimney(s: &mut Site, [x, z]: [f32; 2], [lo, hi]: [f32; 2], flues: usize) {
    let pitch = 1.25;
    let wide = pitch * flues as f32 + 0.2;
    let foot = lo + 0.35 * (hi - lo);
    s.block(CAST, [x, z, wide, 1.5], lo, foot);
    for k in 0..flues {
        let x = x + pitch * (k as f32 - 0.5 * (flues as f32 - 1.));
        let line = [
            (0.62, foot),
            (0.5, foot + 0.4),
            (0.5, hi - 1.1),
            (0.68, hi - 0.8),
            (0.68, hi - 0.35),
            (0.56, hi),
        ];
        let n = s.steps(8, 6, 4);
        s.post(CAST, v2(x, z), &line, n);
    }
}

/// A gable's wall with steps up both sides, over `[a, b]` along the wall from `eaves` to `ridge`.
pub(super) fn stepped(s: &mut Site, side: Side, [a, b]: [f32; 2], [eaves, ridge]: [f32; 2]) {
    let n = s.steps(7, 7, 3);
    let wide = (b - a) / (2 * n + 1) as f32;
    let along_x = side.wall.out.x.abs() < 0.5;
    let at = side.wall.at;
    for k in 0..=n {
        let [u0, u1] = [a + wide * k as f32, b - wide * k as f32];
        let top = |k: usize| eaves + (ridge - eaves) * (k as f32 + 1.15) / (n as f32 + 0.5);
        let foot = if k == 0 { eaves - 0.4 } else { top(k - 1) };
        let back = side.wall.out * -0.31;
        let slab = |y: [f32; 2], proud: f32, s: &mut Site, c: Colour| {
            let t = 0.72 + proud;
            let r = if along_x {
                [(u0 + u1) / 2., at.y + back.y, u1 - u0, t]
            } else {
                [at.x + back.x, (u0 + u1) / 2., t, u1 - u0]
            };
            s.block(c, r, y[0], y[1]);
        };
        slab([foot, top(k)], 0., s, SANDSTONE);
        if s.full() {
            slab([top(k) - 0.02, top(k) + 0.16], 0.16, s, CAST);
        }
    }
}

/// A pierced balustrade of cast stone from `a` to `b` on the terrace.
pub(super) fn balustrade(s: &mut Site, a: [f32; 2], b: [f32; 2]) {
    let [a, b] = [Vec2::from(a), Vec2::from(b)];
    let y = TERRACE;
    upright(s, CAST, [a, b], [y, y + 0.22], 0.35);
    upright(s, CAST, [a, b], [y + 0.88, y + 1.06], 0.4);
    let long = a.distance(b);
    let bays = (long / 4.).round().max(1.) as usize;
    for k in 0..=bays {
        let p = a.lerp(b, k as f32 / bays as f32);
        s.block(CAST, [p.x, p.y, 0.55, 0.55], y, y + 1.3);
    }
    if s.full() {
        let n = (long / 0.55) as usize;
        for k in 0..n {
            let p = a.lerp(b, (k as f32 + 0.5) / n as f32);
            wire(s.m.part(CAST), point(p, y + 0.2), point(p, y + 0.9), 0.09);
        }
    }
}

/// One bay of an open arcade in a wall `thick` deep: the arch about `t`, `wide` across, its crown
/// at `y[1]` and the wall over it up to `y[2]`, with the bay's piers standing from `y[0]`.
pub(super) fn arch(
    s: &mut Site,
    c: Colour,
    side: Side,
    [t, wide, bay]: [f32; 3],
    [lo, hi, top]: [f32; 3],
    thick: f32,
) {
    let u = side.at(t);
    let o = Opening::new(u, wide, lo, hi, Head::Round);
    let spring = hi - wide / 2.;
    // The wall behind the face, and the face again from behind.
    side.wall.arch(s.m.part(c), o, [bay, top], [-thick, 0.]);
    let back = Wall {
        at: side.wall.at - side.wall.out * thick,
        out: -side.wall.out,
        lod: s.lod,
    };
    let o = Opening::new(-u, wide, lo, hi, Head::Round);
    back.arch(s.m.part(c), o, [bay, top], [0., 0.]);
    let slab = |a: f32, b: f32| {
        let p = side.wall.point(u + a, 0., 0.);
        let q = side.wall.point(u + b, 0., -thick);
        [p.min(q), p.max(q)]
    };
    for e in [-1., 1.] {
        let [lo_p, hi_p] = slab(e * wide / 2., e * bay / 2.);
        if bay - wide > 0.05 {
            solid_box(&mut s.m, c, lo_p.with_y(lo), hi_p.with_y(spring + 0.01));
        }
        // What the arch fills beside its crown.
        let [lo_p, hi_p] = slab(e * wide * 0.36, e * bay / 2.);
        let [lo_p, hi_p] = [lo_p.with_y(hi - 0.2 * wide), hi_p.with_y(top)];
        s.m.collide((lo_p + hi_p) / 2., hi_p - lo_p);
    }
    let [lo_p, hi_p] = slab(-bay / 2., bay / 2.);
    let [lo_p, hi_p] = [lo_p.with_y(hi), hi_p.with_y(top)];
    s.m.collide((lo_p + hi_p) / 2., hi_p - lo_p);
}

/// Panelling along a wall from `u[0]` to `u[1]`: raised panels of the lighter wood under a rail.
pub(super) fn panels(s: &mut Site, side: Side, u: [f32; 2], y: [f32; 2], [c, light]: [Colour; 2]) {
    side.patch(s, c, u, y, 0.03);
    side.rib(s, c, u, [y[1] - 0.12, y[1]], 0.1);
    side.rib(s, c, u, [y[0], y[0] + 0.18], 0.07);
    if !s.full() {
        return;
    }
    let n = ((u[1] - u[0]) / 0.95).round().max(1.) as usize;
    let rows = ((y[1] - y[0]) / 1.5).round().max(1.) as usize;
    let (w, h) = ((u[1] - u[0]) / n as f32, (y[1] - y[0] - 0.36) / rows as f32);
    for k in 0..n {
        for j in 0..rows {
            let a = u[0] + w * k as f32;
            let b = y[0] + 0.21 + h * j as f32;
            side.patch(
                s,
                light,
                [a + 0.12, a + w - 0.12],
                [b + 0.08, b + h - 0.08],
                0.05,
            );
        }
    }
}

/// A fireplace of `stone` in a wall, lit.
pub(super) fn fireplace(s: &mut Site, side: Side, t: f32, y: f32, stone: Colour) {
    let [lo, hi] = [
        side.wall.point(side.at(t) - 1.5, y, 0.),
        side.wall.point(side.at(t) + 1.5, y + 2.3, 0.45),
    ];
    side.patch(s, SOOT, [t - 0.8, t + 0.8], [y, y + 1.4], 0.06);
    for e in [-1.15, 1.15] {
        side.rib(s, stone, [t + e - 0.35, t + e + 0.35], [y, y + 1.6], 0.45);
    }
    side.rib(s, stone, [t - 1.5, t + 1.5], [y + 1.4, y + 2.1], 0.45);
    side.rib(s, stone, [t - 1.65, t + 1.65], [y + 2.1, y + 2.3], 0.6);
    let part = s.m.part([232, 124, 44]);
    let u = side.at(t);
    for (k, x) in [-0.4, 0., 0.4].into_iter().enumerate() {
        let p = |x: f32, h: f32| side.wall.point(u + x, y + 0.1 + h, 0.2);
        let tip = p(x, [0.6, 0.9, 0.5][k]);
        face(
            part,
            &[p(x - 0.22, 0.), p(x + 0.22, 0.), tip],
            point(side.wall.out, 0.),
        );
    }
    let [lo, hi] = [lo.min(hi), lo.max(hi)];
    s.m.collide((lo + hi) / 2., hi - lo);
}

/// A lamp's fitting: a ring of iron with candles, hung from `top`.
pub(super) fn ring_light(s: &mut Site, at: Vec3, r: f32, top: f32) {
    let n = s.steps(12, 8, 0);
    let p = |k: usize, r: f32| at + point(radial(k, n), 0.) * r;
    for k in 0..n {
        wire(s.m.part(IRON), p(k, r), p(k + 1, r), 0.05);
        if k % 2 == 0 {
            wire(
                s.m.part([250, 226, 170]),
                p(k, r),
                p(k, r) + Vec3::Y * 0.22,
                0.045,
            );
        }
        if k % (n / 4) == 0 {
            wire(
                s.m.part(IRON),
                p(k, r),
                at + Vec3::Y * (2. * r).min(top - at.y),
                0.025,
            );
        }
    }
    let knot = at + Vec3::Y * (2. * r).min(top - at.y);
    wire(s.m.part(IRON), knot, at.with_y(top), 0.03);
}

/// A lamp of a warm `strength` at `at` in the box `[x0, x1, z0, z1]`, `y[0]` to `y[1]`.
pub(super) fn lamp(
    s: &mut Site,
    strength: f32,
    at: Vec3,
    reach: f32,
    [x0, x1, z0, z1]: [f32; 4],
    y: [f32; 2],
) {
    let warm = Vec3::new(1., 0.86, 0.66) * strength;
    let g = 0.12;
    let room = [v(x0 - g, y[0] - g, z0 - g), v(x1 + g, y[1] + g, z1 + g)];
    s.m.light_in(warm, at, reach, room);
}

/// Daylight that falls in at `at`.
pub(super) fn daylight(s: &mut Site, strength: f32, at: Vec3, reach: f32, room: [Vec3; 2]) {
    s.m.light_in(Vec3::new(0.94, 0.97, 1.) * strength, at, reach, room);
}

/// A wall as it stands, with places on it given from its own middle.
pub(super) fn slant_of(wall: Wall) -> Side {
    Side { wall, turn: 1. }
}

/// A gentleman or a lady in oils, in a gilt frame.
pub(super) fn portrait(s: &mut Site, side: Side, t: f32, y: f32) {
    side.rib(s, GILT, [t - 0.55, t + 0.55], [y - 0.7, y + 0.7], 0.08);
    side.patch(s, SOOT, [t - 0.42, t + 0.42], [y - 0.57, y + 0.57], 0.1);
    let u = side.at(t);
    let oval = |c: [f32; 2], r: [f32; 2], proud: f32| -> Vec<Vec3> {
        let p = |k: usize| radial(k, 8);
        (0..8)
            .map(|k| {
                side.wall
                    .point(u + c[0] + p(k).x * r[0], y + c[1] + p(k).y * r[1], proud)
            })
            .collect()
    };
    let out = point(side.wall.out, 0.);
    face(
        s.m.part(CRIMSON),
        &oval([0., -0.33], [0.3, 0.24], 0.11),
        out,
    );
    face(
        s.m.part([206, 160, 130]),
        &oval([0., 0.1], [0.13, 0.17], 0.12),
        out,
    );
}

/// A table `[x, z]` across, on four legs.
pub(super) fn table(s: &mut Site, at: Vec3, [w, d]: [f32; 2], c: Colour) {
    let half = v(w / 2., 0., d / 2.);
    solid_box(
        &mut s.m,
        c,
        at - half + Vec3::Y * 0.7,
        at + half + Vec3::Y * 0.8,
    );
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let leg = at + v(x * (w / 2. - 0.14), 0., z * (d / 2. - 0.14));
            deco_box(
                &mut s.m,
                c,
                leg - v(0.07, 0., 0.07),
                leg + v(0.07, 0.7, 0.07),
            );
        }
    }
}

/// A chair with a high back, which faces `way`.
pub(super) fn chair(s: &mut Site, at: Vec3, way: [f32; 2], [wood, cloth]: [Colour; 2]) {
    let w = 0.26;
    let part =
        |s: &mut Site, c: Colour, lo: Vec3, hi: Vec3| deco_box(&mut s.m, c, at + lo, at + hi);
    part(s, cloth, v(-w, 0.4, -w), v(w, 0.52, w));
    part(
        s,
        wood,
        v(-w + 0.05, 0., -w + 0.05),
        v(w - 0.05, 0.4, w - 0.05),
    );
    let back = v(-way[0], 0., -way[1]) * (w - 0.04);
    let half = v(
        if way[0] == 0. { w } else { 0.05 },
        0.,
        if way[1] == 0. { w } else { 0.05 },
    );
    part(
        s,
        wood,
        back - half + Vec3::Y * 0.4,
        back + half + Vec3::Y * 1.2,
    );
    s.m.collide(at + Vec3::Y * 0.5, v(0.5, 1., 0.5));
}
