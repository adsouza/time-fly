//! Mount Rushmore's carving: each president's portrait ([`crate::presidents`]) standing out of
//! the escarpment, the broken granite they stand in, the scree below them and the pines round
//! the mountain.

use std::f32::consts::TAU;

use timefly_core::landmarks::params::monuments::President;

use super::*;
use crate::presidents::{HIGH, LOW, carved, portrait};
use crate::sculpt::{Carving, carve, egg, limb, melt, surface};

/// One head: whose it is, where along the face its middle stands, its chin's height, its height
/// from chin to crown, its turn (degrees, positive toward `+x`), how far the face is cut back
/// round it (m), and how far its carving has gone (0 untouched, under 0.5 roughed out, 1
/// finished).
pub(super) struct Head {
    pub who: President,
    pub x: f32,
    pub chin: f32,
    pub size: f32,
    pub turn: f32,
    pub recess: f32,
    pub carved: f32,
}

impl Head {
    /// The skull's half-width.
    pub fn half(&self) -> f32 {
        0.36 * self.size
    }

    /// Where the ears stand: the head is free of the rock from there forward.
    pub fn ears_z(&self, ms: &Massif) -> f32 {
        ms.face_z(self.x, self.chin + 0.35 * self.size) + 0.12 * self.size
    }

    /// The head's own units ([`crate::presidents`]) to the site's metres. Jefferson lifts his
    /// chin, Lincoln bows his.
    fn place(&self, ms: &Massif) -> impl Fn(Vec3) -> Vec3 {
        let nod = match self.who {
            President::Jefferson => -9.0_f32,
            President::Lincoln => 3.0,
            _ => 0.0,
        };
        let turn =
            Quat::from_rotation_y(self.turn.to_radians()) * Quat::from_rotation_x(nod.to_radians());
        let (origin, size) = (Vec3::new(self.x, self.chin, self.ears_z(ms)), self.size);
        move |p| origin + turn * p * size
    }

    fn finished(&self) -> bool {
        self.carved >= 0.5
    }

    /// Whether his coat was carved too.
    fn dressed(&self) -> bool {
        self.who == President::Washington && self.finished()
    }
}

/// A head only roughed out, `out` of the way (0 to 1): the bare block of it, still in the flat
/// planes the drills left.
fn block_out(p: Vec3, out: f32) -> f32 {
    let skull = egg(p, Vec3::new(0.0, 0.58, 0.0), Vec3::new(0.4, 0.48, 0.42));
    let jaw = egg(p, Vec3::new(0.0, 0.22, 0.12), Vec3::new(0.32, 0.34, 0.36));
    let brow = p.z + 0.35 * (p.y - 0.6) - 0.36;
    let side = p.x.abs() + 0.45 * p.z - 0.44;
    let chipped = 0.02 * ((23.0 * p.x + 9.0 * p.y).sin() + (17.0 * p.y - 11.0 * p.x).sin());
    melt(skull, jaw, 0.2).max(brow).max(side) + chipped + 0.16 * (1.0 - out)
}

/// Washington's collar, stock and lapels, all of him below the chin that was finished.
fn bust(p: Vec3) -> f32 {
    let side = Vec3::new(p.x.abs(), p.y, p.z);
    let v = Vec3::new;
    let chest = egg(p, v(0.0, -0.75, -0.12), v(0.56, 0.62, 0.36));
    let shoulder = limb(side, v(0.15, -0.3, -0.1), v(0.42, -0.5, -0.18), [0.2, 0.2]);
    let stock = egg(p, v(0.0, -0.14, 0.02), v(0.22, 0.13, 0.22));
    let ruffle = egg(p, v(0.0, -0.38, 0.19), v(0.09, 0.22, 0.09));
    let collar = limb(side, v(0.17, -0.1, 0.05), v(0.3, -0.36, 0.1), [0.06, 0.07]);
    let lapel = limb(
        side,
        v(0.28, -0.34, 0.12),
        v(0.15, -0.88, 0.23),
        [0.085, 0.06],
    );
    let slit = limb(
        side,
        v(0.4, -0.33, 0.12),
        v(0.22, -0.42, 0.24),
        [0.012, 0.012],
    );
    let body = melt(melt(chest, shoulder, 0.15), stock, 0.04);
    let dressed = melt(body, collar.min(lapel).min(ruffle), 0.02);
    carve(dressed, slit, 0.015).max(-0.95 - p.y)
}

/// Each head as it stands at its stage, pale where the light catches it and shaded in its
/// hollows.
pub(super) fn head(m: &mut Model, ms: &Massif, h: &Head, lod: Lod, to: &dyn Fn(Vec3) -> Vec3) {
    let place = h.place(ms);
    let lay = |p: Vec3| to(place(p));
    if h.finished() {
        let who = h.who;
        put(
            m,
            carved(who, lod, false),
            &|p| portrait(who, p),
            true,
            &lay,
        );
        if h.dressed() {
            let cell = match lod {
                Lod::Full => 0.045,
                Lod::Mid => 0.08,
                Lod::Far => 0.18,
            };
            let made = surface(
                bust,
                Vec3::new(-0.8, -1.0, -0.2),
                Vec3::new(0.8, 0.06, 0.45),
                cell,
            );
            put(m, &made, &bust, true, &lay);
        }
    } else {
        let out = h.carved / 0.5;
        let cell = if lod == Lod::Full { 0.1 } else { 0.16 };
        let made = surface(|p| block_out(p, out), LOW.with_z(-0.12), HIGH, cell);
        put(m, &made, &|p| block_out(p, out), false, &lay);
    }
    let back = ms.face_z(h.x, h.chin) - 4.0;
    let reach = if h.finished() { 0.42 } else { 0.2 };
    let front = h.ears_z(ms) + reach * h.size;
    collide(
        m,
        Vec3::new(h.x - h.half(), h.chin - 0.3 * h.size, back),
        Vec3::new(h.x + h.half(), h.chin + h.size, front),
        to,
    );
}

/// `made` laid in the model by `lay`, each triangle toned by how open the air is before it.
fn put(
    m: &mut Model,
    made: &Carving,
    shape: &dyn Fn(Vec3) -> f32,
    finished: bool,
    lay: &dyn Fn(Vec3) -> Vec3,
) {
    const REACH: f32 = 0.06;
    let palette = if finished {
        [HEAD_SHADOW, CUT_GRANITE, HEAD_LIGHT]
    } else {
        [GRANITE_DARK, GRANITE_LIGHT, GRANITE_LIGHT]
    };
    for (colour, tris) in palette.into_iter().zip(made.by_openness(shape, REACH)) {
        if tris.is_empty() {
            continue;
        }
        let b = if finished {
            m.smooth_part(colour)
        } else {
            m.part(colour)
        };
        for t in tris {
            let mid = (t[0] + t[1] + t[2]) / 3.0;
            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
            face(b, &t.map(lay), lay(mid + n) - lay(mid));
        }
    }
}

/// How far the rock stands out of the smooth escarpment at `(x, y)`: `rough`, piled up round
/// the heads to the plane of their ears and under them to their throats, and sunk into the
/// mountain at the edges.
fn stand(ms: &Massif, heads: &[Head], [x, y]: [f32; 2], rough: f32, top: f32) -> f32 {
    let mut out = rough;
    for h in heads.iter().filter(|h| h.carved > 0.0) {
        let (dx, dy) = ((x - h.x) / h.size, (y - h.chin) / h.size);
        let ears = h.ears_z(ms) - ms.face_z(x, y);
        let near =
            1.0 - smoothstep_f32(0.85, 1.7, Vec2::new(dx / 0.5, (dy - 0.42) / 0.66).length());
        out = out.max(rough + (ears - 0.05 * h.size - rough) * near);
        // Under the chin, the uncut rock slopes away from the throat, or from the coat's hem.
        let (hem, reach, half) = if h.dressed() {
            (-0.82, 0.24, 0.62)
        } else {
            (0.02, 0.2, 0.36)
        };
        let below = 1.0 - smoothstep_f32(0.6, 1.5, dx.abs() / half);
        let down =
            smoothstep_f32(hem + 0.12, hem - 0.04, dy) * (1.0 - smoothstep_f32(hem, hem - 1.7, dy));
        out = out.max(rough + (ears + reach * h.size - 0.5 * rough) * below * down);
    }
    let edge = (EDGE_X - x.abs())
        .min(y - FOOT_Y)
        .min(2.0 + 2.0 * (top - y));
    out - 5.0 * (1.0 - smoothstep_f32(0.0, 6.0, edge))
}

/// The broken rock's reach along the face and its foot's height.
const EDGE_X: f32 = 58.0;
const FOOT_Y: f32 = 30.0;

/// The escarpment's broken granite: slabs split along leaning cracks, each tipped its own way,
/// fresh-cut round the heads and weathered elsewhere.
pub(super) fn crag(
    m: &mut Model,
    ms: &Massif,
    heads: &[Head],
    lod: Lod,
    to: &dyn Fn(Vec3) -> Vec3,
) {
    let step = match lod {
        Lod::Full => 2.4,
        Lod::Mid => 4.5,
        Lod::Far => return,
    };
    let (nx, ny) = ((2.0 * EDGE_X / step) as usize, (72.0 / step) as usize);
    let point = |i: usize, k: usize| {
        let r = |j: u32| wobble(ms.seed + 31, (i * 500 + k) as u32 * 3 + j);
        let across = (i as f32 + 0.36 * r(0)) / nx as f32;
        let x = (-EDGE_X + 2.0 * EDGE_X * across).clamp(-EDGE_X, EDGE_X);
        let top = ms.face_top(x) + 0.5;
        let up = ((k as f32 + 0.36 * r(1)) / ny as f32).clamp(0.0, 1.0);
        let y = FOOT_Y + (top - FOOT_Y) * up;
        let rough = 0.32 * step * r(2) + 0.9 * ms.bumps(3.0 * x, 1.2 * y);
        Vec3::new(x, y, ms.face_z(x, y) + stand(ms, heads, [x, y], rough, top))
    };
    let grid: Vec<Vec<Vec3>> = (0..=nx)
        .map(|i| (0..=ny).map(|k| point(i, k)).collect())
        .collect();
    // A box behind every few slabs, as far out as the shallowest of them.
    for i in (0..nx).step_by(3) {
        for k in (0..ny).step_by(3) {
            let (i1, k1) = ((i + 3).min(nx), (k + 3).min(ny));
            let held: Vec<Vec3> = (i..=i1)
                .flat_map(|i| (k..=k1).map(move |k| (i, k)))
                .map(|(i, k)| grid[i][k])
                .collect();
            let lo = held.iter().copied().reduce(Vec3::min).expect("a slab");
            let hi = held.iter().copied().reduce(Vec3::max).expect("a slab");
            collide(
                m,
                lo.with_z(lo.z - 6.0),
                hi.with_z(lo.z + 0.3 * (hi.z - lo.z)),
                to,
            );
        }
    }
    let out = to(Vec3::Z) - to(Vec3::ZERO);
    for (i, pair) in grid.windows(2).enumerate() {
        for k in 0..ny {
            let q = [pair[0][k], pair[1][k], pair[1][k + 1], pair[0][k + 1]];
            // Split along the diagonal that leans with the cracks, more often than not.
            let lean = wobble(ms.seed + 5, (i * 500 + k) as u32) > -0.4;
            let halves = if lean {
                [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]
            } else {
                [[q[0], q[1], q[3]], [q[1], q[2], q[3]]]
            };
            for (n, t) in halves.into_iter().enumerate() {
                let stain = wobble(ms.seed + 9, ((i * 500 + k) * 2 + n) as u32);
                let colour = tone(ms, heads, (t[0] + t[1] + t[2]) / 3.0, stain);
                face(m.part(colour), &t.map(to), out);
            }
        }
    }
}

/// The broken rock's colour at `mid`: stained in long streaks, and pale where the blasting laid
/// it bare.
fn tone(ms: &Massif, heads: &[Head], mid: Vec3, stain: f32) -> [u8; 3] {
    let streak = ms.bumps(2.2 * mid.x + 60.0, 0.25 * mid.y) + 0.35 * stain;
    let fresh = heads.iter().any(|h| {
        let reach = 0.62 * h.size + 3.0 * streak;
        h.carved > 0.0 && (mid.x - h.x).abs() < reach && mid.y > h.chin - 1.1 * h.size
    });
    match (fresh, streak) {
        (true, s) if s > -0.35 => CUT_GRANITE,
        (true, _) => GRANITE_LIGHT,
        (false, s) if s < -0.1 => GRANITE,
        _ => GRANITE_LIGHT,
    }
}

/// The scree under the carving, tumbled in boulders over the mountain's own smooth fan.
pub(super) fn scree(m: &mut Model, ms: &Massif, lod: Lod, to: &dyn Fn(Vec3) -> Vec3) {
    let n = match lod {
        Lod::Full => 600,
        Lod::Mid => 260,
        Lod::Far => return,
    };
    if ms.talus <= 0.0 {
        return;
    }
    for i in 0..n {
        let r = |j: u32| wobble(ms.seed + 71, i * 7 + j);
        let x = 1.3 * ms.talus_half * r(0);
        let z = ms.foot_z(x) + 1.5 * ms.talus * (0.5 + 0.5 * r(1)).powf(1.4);
        let y = ms.height(x, z);
        if ms.talus(x, z) < y - 0.3 {
            continue;
        }
        let size = 0.9 + 2.6 * (0.5 + 0.5 * r(2)).powi(4);
        let turn = Quat::from_euler(EulerRot::YXZ, 3.0 * r(3), 0.7 * r(4), 0.7 * r(5));
        let shape = Vec3::new(1.0, 0.7, 0.8) * size;
        let colour = [TALUS, GRANITE_LIGHT, GRANITE][i as usize % 3];
        m.part(colour)
            .cuboid(to(Vec3::new(x, y + 0.1 * size, z)), shape, turn);
    }
}

/// The ponderosa pines on the hill, the knobs' lower slopes and the scree's foot.
pub(super) fn pines(m: &mut Model, ms: &Massif, lod: Lod, to: &dyn Fn(Vec3) -> Vec3) {
    let n = match lod {
        Lod::Full => 1700,
        Lod::Mid => 800,
        Lod::Far => return,
    };
    for i in 0..n {
        let r = |j: u32| wobble(ms.seed + 13, i * 5 + j);
        // Spread evenly over the ground (Roberts' R2 sequence), each a little out of its place.
        let spread = |step: f32| 2.0 * (i as f32 * step).fract() - 1.0;
        let x = 0.97 * ms.half * spread(0.754_877_7) + 6.0 * r(0);
        let z = 0.5 * (ms.front - ms.back)
            + 0.48 * (ms.front + ms.back) * spread(0.569_840_3)
            + 6.0 * r(1);
        let y = ms.height(x, z);
        let slope = Vec3::new(
            ms.height(x - 3.0, z) - ms.height(x + 3.0, z),
            6.0,
            ms.height(x, z - 3.0) - ms.height(x, z + 3.0),
        );
        let ground = Vec3::new(x, y, z);
        if y <= 1.0 - ms.skirt || cover(ms, ground, slope.normalize()) < FOREST - 1 {
            continue;
        }
        let tall = 11.0 + 5.0 * r(2);
        let wide = 0.2 * tall;
        let colour = if i % 3 == 0 { NEEDLES } else { PINES };
        let at = |k: u32, r: f32, y: f32| {
            let a = TAU * k as f32 / 5.0 + i as f32;
            to(ground + Vec3::new(r * a.cos(), y, r * a.sin()))
        };
        let b = m.part(colour);
        for k in 0..5 {
            let out = at(k, 1.0, 0.0) + at(k + 1, 1.0, 0.0) - 2.0 * to(ground);
            let skirt = [at(k, wide, 1.5), at(k + 1, wide, 1.5), at(k, 0.0, tall)];
            face(b, &skirt, out);
        }
    }
}

const NEEDLES: [u8; 3] = [78, 96, 62];
