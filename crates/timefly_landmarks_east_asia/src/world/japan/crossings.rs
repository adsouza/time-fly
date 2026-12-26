//! The ways into a castle: earthen causeways, timber bridges, and the palace's stone and iron
//! ones.
use super::super::super::parts::slab;
use super::*;

const IRON: Colour = [58, 74, 68];
const BRIDGE_STONE: Colour = [186, 180, 168];

#[derive(Debug, Deserialize)]
pub(super) struct Ramp {
    pub a: Vec2,
    pub b: Vec2,
    pub width: f32,
    lo: f32,
    hi: f32,
    #[serde(flatten)]
    pub span: Span,
}

#[derive(Debug, Deserialize)]
pub(super) struct Bridge {
    kind: String,
    pub a: Vec2,
    pub b: Vec2,
    pub width: f32,
    lo: f32,
    hi: f32,
    #[serde(flatten)]
    pub span: Span,
}

#[cfg(test)]
impl Ramp {
    /// Its surface a share `t` of the way from `a`.
    pub(super) fn level(&self, t: f32) -> f32 {
        self.lo + (self.hi - self.lo) * t
    }
}

/// Build along `+x` from the middle of `a` to `b`, then lay it there. `x` runs over the length.
fn along(s: &mut Site, a: Vec2, b: Vec2, f: impl FnOnce(&mut Model, f32)) {
    let mut m = Model::default();
    f(&mut m, a.distance(b));
    s.m.extend_placed(m, (a + b) * 0.5, (b - a).to_angle());
}

pub(super) fn ramp(s: &mut Site, r: &Ramp) {
    along(s, r.a, r.b, |m, length| {
        let (x, z) = (length * 0.5, r.width * 0.5);
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (lo, hi) = (r.lo + 0.1, r.hi + 0.1);
        let top = [at(-x, lo, -z), at(x, hi, -z), at(x, hi, z), at(-x, lo, z)];
        face(m.part(GRAVEL), &top, Vec3::Y);
        finished(m, Finish::Stone, |m| {
            for w in [-z, z] {
                let foot = w * 1.12;
                let side = [
                    at(-x, 0., foot),
                    at(x, 0., foot),
                    at(x, hi, w),
                    at(-x, lo, w),
                ];
                face(m.part(GRANITE), &side, Vec3::Z * w);
            }
            let end = [at(x, 0., -z), at(x, 0., z), at(x, hi, z), at(x, hi, -z)];
            face(m.part(GRANITE), &end, Vec3::X);
        });
        steps_of(m, length, r.width, |t| [0., lo + (hi - lo) * t], 10);
    });
}

/// Colliders under (or across) a sloping way: `band` gives each part's foot and top.
fn steps_of(m: &mut Model, length: f32, width: f32, band: impl Fn(f32) -> [f32; 2], n: usize) {
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let [lo, hi] = band(t);
        m.collide(
            Vec3::new(length * (t - 0.5), (lo + hi) * 0.5, 0.),
            Vec3::new(length / n as f32, (hi - lo).max(0.2), width),
        );
    }
}

pub(super) fn bridge(s: &mut Site, b: &Bridge) {
    let (n, near) = (s.steps(12, 6, 3), s.near());
    let arch = match b.kind.as_str() {
        "timber" => 1.4,
        "iron" => 0.5,
        _ => 0.3,
    };
    let deck = |t: f32| b.lo + (b.hi - b.lo) * t + arch * 4. * t * (1. - t) + 0.2;
    along(s, b.a, b.b, |m, length| {
        let (floor, rail) = match b.kind.as_str() {
            "timber" => (TIMBER, TIMBER),
            "iron" => (PALE, IRON),
            _ => (BRIDGE_STONE, BRIDGE_STONE),
        };
        let x = |t: f32| length * (t - 0.5);
        let half = b.width * 0.5;
        for i in 0..n {
            let (t, u) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            planks(m, floor, [x(t), x(u)], [deck(t), deck(u)], half);
            if near {
                railing(m, rail, [x(t), x(u)], [deck(t), deck(u)], half - 0.15);
            }
        }
        steps_of(m, length, b.width, |t| [deck(t) - 0.7, deck(t)], 6);
        match b.kind.as_str() {
            "timber" => trestles(m, length, half, deck),
            "iron" => span(m, length, half, deck, n),
            _ => arches(m, length, half, deck, n),
        }
    });
}

fn planks(m: &mut Model, c: Colour, [x, u]: [f32; 2], [y, v]: [f32; 2], half: f32) {
    let part = m.part(c);
    for (under, out) in [(0., Vec3::Y), (0.7, Vec3::NEG_Y)] {
        let quad = [
            Vec3::new(x, y - under, -half),
            Vec3::new(u, v - under, -half),
            Vec3::new(u, v - under, half),
            Vec3::new(x, y - under, half),
        ];
        face(part, &quad, out);
    }
    for z in [-half, half] {
        let quad = [
            Vec3::new(x, y - 0.7, z),
            Vec3::new(u, v - 0.7, z),
            Vec3::new(u, v, z),
            Vec3::new(x, y, z),
        ];
        face(part, &quad, Vec3::Z * z);
    }
}

fn railing(m: &mut Model, c: Colour, [x, u]: [f32; 2], [y, v]: [f32; 2], half: f32) {
    for z in [-half, half] {
        castles::block(m, c, Vec2::new(x, z), y, y + 1.3, Vec2::splat(0.32));
        for h in [0.55, 1.05] {
            wire(
                m.part(c),
                Vec3::new(x, y + h, z),
                Vec3::new(u, v + h, z),
                0.1,
            );
        }
    }
}

/// Rows of posts with their cross-beams, under a timber bridge.
fn trestles(m: &mut Model, length: f32, half: f32, deck: impl Fn(f32) -> f32) {
    let n = (length / 7.).round().max(2.) as usize;
    for i in 1..n {
        let t = i as f32 / n as f32;
        let (x, top) = (length * (t - 0.5), deck(t) - 0.6);
        for z in [-0.8, 0., 0.8] {
            castles::block(
                m,
                TIMBER,
                Vec2::new(x, z * half),
                0.,
                top,
                Vec2::splat(0.45),
            );
        }
        let beam = Vec2::new(0.5, half * 2.1);
        castles::block(m, TIMBER, Vec2::new(x, 0.), top - 0.5, top, beam);
    }
}

/// The iron bridge's flat steel arch between its stone abutments.
fn span(m: &mut Model, length: f32, half: f32, deck: impl Fn(f32) -> f32, n: usize) {
    for i in 0..n {
        let (t, u) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let rise = |t: f32| deck(t) - 0.6 - 4.2 * (2. * t - 1.).powi(2);
        for z in [-half + 0.3, half - 0.3] {
            let quad = [
                (t, rise(t) - 0.7),
                (u, rise(u) - 0.7),
                (u, deck(u) - 0.6),
                (t, deck(t) - 0.6),
            ]
            .map(|(t, y)| Vec3::new(length * (t - 0.5), y, z));
            let part = m.part(IRON);
            face(part, &quad, Vec3::Z);
            face(part, &quad, Vec3::NEG_Z);
        }
    }
    for t in [0.03, 0.97] {
        let p = Vec2::new(length * (t - 0.5), 0.);
        castles::block(
            m,
            BRIDGE_STONE,
            p,
            0.,
            deck(t) + 1.4,
            Vec2::new(2.6, half * 2.2),
        );
    }
}

/// The stone bridge's two round arches: their faces and soffits as one row of wedges.
fn arches(m: &mut Model, length: f32, half: f32, deck: impl Fn(f32) -> f32, n: usize) {
    let bays = n * 2;
    let hollow = |t: f32| {
        let v = (t * 2.).fract() * 2. - 1.;
        (1. - (v / 0.84).powi(2)).max(0.).sqrt()
    };
    let soffit = |t: f32| (deck(t) - 1.6) * hollow(t);
    // `slab` extrudes along x, so build across the bridge and turn it.
    let mut turned = Model::default();
    for i in 0..bays {
        let (t, u) = (i as f32 / bays as f32, (i + 1) as f32 / bays as f32);
        let z = |t: f32| length * (t - 0.5);
        let wedge = [
            Vec2::new(z(t), soffit(t + 1e-4)),
            Vec2::new(z(u), soffit(u - 1e-4)),
            Vec2::new(z(u), deck(u) - 0.6),
            Vec2::new(z(t), deck(t) - 0.6),
        ];
        slab(turned.part(BRIDGE_STONE), -half, half, &wedge);
    }
    m.extend_placed(turned, Vec2::ZERO, -PI * 0.5);
    for t in [0.01, 0.5, 0.99] {
        for z in [-half, half] {
            let p = Vec2::new(length * (t - 0.5), z);
            castles::block(m, BRIDGE_STONE, p, 0., deck(t) + 1.7, Vec2::splat(1.1));
            castles::block(m, IRON, p, deck(t) + 1.7, deck(t) + 3.6, Vec2::splat(0.4));
        }
    }
}
