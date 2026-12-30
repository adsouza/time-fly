//! Stairs, sloping walls, balustrades and piers, as Vaux and Mould built them.
use super::*;

/// A box with a level foot whose top slopes along `x`: a stair's side wall.
pub(super) struct Rake {
    pub x: [f32; 2],
    /// Its two faces.
    pub z: [f32; 2],
    pub foot: f32,
    /// How high its top is at each end.
    pub top: [f32; 2],
}

impl Rake {
    pub(super) fn draw(&self, s: &mut Site, c: Colour) {
        let Self {
            x,
            z,
            foot,
            top: [y0, y1],
        } = *self;
        let at = |i: usize, y: f32, k: usize| Vec3::new(x[i], y, z[k]);
        let part = s.m.part(c);
        for (k, out) in [(0, Vec3::NEG_Z), (1, Vec3::Z)] {
            let side = [at(0, foot, k), at(1, foot, k), at(1, y1, k), at(0, y0, k)];
            face(part, &side, out);
        }
        let cap = [at(0, y0, 0), at(1, y1, 0), at(1, y1, 1), at(0, y0, 1)];
        face(part, &cap, Vec3::Y);
        for (i, y, out) in [(0, y0, Vec3::NEG_X), (1, y1, Vec3::X)] {
            let end = [at(i, foot, 0), at(i, foot, 1), at(i, y, 1), at(i, y, 0)];
            face(part, &end, out);
        }
        let n = ((y1 - y0).abs() / 0.6).ceil().max(1.) as usize;
        for i in 0..n {
            let share = (i as f32 + 0.5) / n as f32;
            let high = y0 + (y1 - y0) * share;
            let mid = Vec3::new(
                x[0] + (x[1] - x[0]) * share,
                0.5 * (foot + high),
                0.5 * (z[0] + z[1]),
            );
            let size = Vec3::new((x[1] - x[0]) / n as f32, high - foot, z[1] - z[0]).abs();
            s.m.collide(mid, size);
        }
    }
}

/// Steps that climb along `x` from `from` (`[x, y]`) to `to`, solid down to `foot`.
pub(super) fn flight(
    s: &mut Site,
    c: Colour,
    [from, to]: [[f32; 2]; 2],
    [z0, z1]: [f32; 2],
    foot: f32,
) {
    let rise = to[1] - from[1];
    let n = s.steps(
        (rise / 0.18).round() as usize,
        (rise / 0.5).ceil() as usize,
        3,
    );
    for i in 0..n {
        let x = |i: usize| from[0] + (to[0] - from[0]) * i as f32 / n as f32;
        let mid = 0.5 * (x(i) + x(i + 1));
        let top = from[1] + rise * (i + 1) as f32 / n as f32;
        let tread = [mid, 0.5 * (z0 + z1), (x(i + 1) - x(i)).abs(), z1 - z0];
        s.block(c, tread, foot, top);
    }
}

/// A pierced balustrade from `a` to `b` on a floor at `y`.
pub(super) fn balustrade(s: &mut Site, [c, shade]: [Colour; 2], [a, b]: [[f32; 2]; 2], y: f32) {
    let line = [Vec2::from(a), Vec2::from(b)];
    s.strip(c, line, [y - 0.1, y + 0.28], 0.44);
    s.strip(c, line, [y + 0.28, y + 0.82], 0.2);
    s.strip(c, line, [y + 0.82, y + 1.05], 0.5);
    if !s.full() {
        return;
    }
    let long = line[0].distance(line[1]);
    let way = (line[1] - line[0]) / long;
    for side in [-1., 1.] {
        let out = way.perp() * side;
        let mid = 0.5 * (line[0] + line[1]);
        let wall = Wall::new((mid + 0.1 * out).into(), out.into(), s.lod);
        for u in bays(long - 0.3, (long / 0.62) as usize) {
            let hole = Opening::new(u, 0.4, y + 0.36, y + 0.76, Head::Round);
            wall.pane(s.m.part(shade), hole, 0.02);
        }
    }
}

/// A square pier `wide` across from `lo` to `hi`, with a carved panel on each side and a cap.
pub(super) fn pier(s: &mut Site, [c, shade]: [Colour; 2], at: [f32; 2], wide: f32, y: [f32; 2]) {
    let [x, z] = at;
    let [lo, hi] = y;
    // One that goes down into the ground has no foot to show.
    if lo > 0. {
        s.block(c, [x, z, wide * 1.14, wide * 1.14], lo, lo + 0.35);
    }
    s.block(c, [x, z, wide, wide], lo, hi - 0.3);
    s.block(c, [x, z, wide * 1.22, wide * 1.22], hi - 0.3, hi);
    let cap = 0.4 * wide;
    s.taper(
        c,
        [x, z, wide * 1.05, wide * 1.05],
        hi,
        hi + cap,
        [0.3 * wide; 2],
    );
    if s.full() {
        for (wall, _) in Wall::sides([x, z, wide, wide], s.lod) {
            let high = hi - 0.55;
            let panel = Opening::new(
                0.,
                0.62 * wide,
                (lo + 0.6).min(high - 0.2),
                high,
                Head::Flat,
            );
            wall.pane(s.m.part(shade), panel, 0.02);
            let boss = Opening::new(0., 0.34 * wide, high - 0.6 * wide, high - 0.12, Head::Round);
            wall.pane(s.m.part(c), boss, 0.05);
        }
    }
}
