//! Two cities that sank into Abu Qir Bay, at the Nile's Canopic mouth: Thonis, Heracleion to the
//! Greeks, a port on islands round the temple of Amun-Gereb; and Canopus, where the sick slept in
//! the temple of Serapis and, when that was pulled down in 391, in a monastery.
//!
//! `+x` is east and `+z` south. Heights are above the sea.
use super::greek::order::spread;
use super::greek::{TIMBER, WORN};
use super::*;

mod canopus;
mod thonis;
mod thonis_plan;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "thonis-heracleion" => s.with_finish(Finish::Plaster, thonis::city),
        "canopus" => s.with_finish(Finish::Plaster, canopus::town),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const MUD_BRICK: Colour = [184, 154, 114];
const MUD_PALE: Colour = [206, 182, 144];
const LIMEWASH: Colour = [232, 224, 206];
const LIMESTONE: Colour = [222, 208, 178];
const GRANITE: Colour = [168, 104, 90];
const SHADOW: Colour = [52, 42, 36];
const PLANK: Colour = [146, 112, 76];
const REED: Colour = [128, 142, 78];
const FROND: Colour = [84, 114, 56];
const TRUNK: Colour = [128, 106, 82];
const LINEN: Colour = [226, 212, 182];
const PENNANT: Colour = [168, 58, 46];
const TRODDEN: Colour = [178, 154, 116];

/// How far inside `outline` the point `p` lies, negative outside.
fn inside(outline: &[Vec2], p: Vec2) -> f32 {
    let mut edge = f32::MAX;
    for (i, &a) in outline.iter().enumerate() {
        let way = outline[(i + 1) % outline.len()] - a;
        let t = ((p - a).dot(way) / way.length_squared().max(0.01)).clamp(0., 1.);
        edge = edge.min(p.distance(a + way * t));
    }
    if crate::parts::within(outline, p) {
        edge
    } else {
        -edge
    }
}

/// The yaw that turns `+x` to look along `out`.
fn facing(out: Vec2) -> f32 {
    out.y.atan2(out.x)
}

/// A flat patch, `[wide, high]`, on a wall at `at`, the middle of its foot, that looks along `out`.
fn patch(s: &mut Site, c: Colour, at: Vec3, out: Vec2, [wide, high]: [f32; 2]) {
    let across = point(out.perp() * 0.5 * wide, 0.);
    let a = at + point(out * 0.05, 0.);
    let up = Vec3::Y * high;
    let quad = [a - across, a + across, a + across + up, a - across + up];
    face(s.m.part(c), &quad, point(out, 0.));
}

/// A date palm `h` high on the ground at `lo`.
fn date_palm(s: &mut Site, p: Vec2, lo: f32, h: f32, seed: usize) {
    let lean = Vec2::from_angle(TAU * spread(seed)) * 0.08 * h;
    let top = point(p + lean, lo + h);
    s.rod(TRUNK, point(p, lo), top, 0.2);
    let n = s.steps(9, 6, 4);
    for i in 0..n {
        let way = Vec2::from_angle(TAU * (i as f32 / n as f32 + spread(seed + 3)));
        let mid = top + point(way * 1.7, 0.9);
        let end = top + point(way * 3.3, -0.7);
        let side = point(way.perp() * 0.5, 0.);
        let part = s.m.part(FROND);
        for up in [Vec3::Y, Vec3::NEG_Y] {
            face(part, &[top, mid + side, end, mid - side], up);
        }
    }
}

/// A tuft of reeds standing in the shallows.
fn reeds(s: &mut Site, p: Vec2, h: f32, seed: usize) {
    let n = s.steps(5, 3, 2);
    for i in 0..n {
        let way = Vec2::from_angle(TAU * (i as f32 / n as f32 + spread(seed)));
        let foot = point(p + way * 0.5, -0.6);
        let tip = point(p + way * (1. + spread(seed + i)), h);
        let side = point(way.perp() * 0.45, 0.);
        let part = s.m.part(REED);
        for out in [way, -way] {
            face(part, &[foot - side, foot + side, tip], point(out, 0.));
        }
    }
}

/// A mud-brick house `[l, w, h]` with a flat roof, its door along `+z`: a parapet, a room on the roof
/// or an awning, a few small windows high up.
fn house(s: &mut Site, lo: f32, [l, w, h]: [f32; 3], seed: usize) {
    let c = [MUD_BRICK, MUD_PALE, LIMEWASH, MUD_BRICK, MUD_PALE][seed % 5];
    let top = lo + h;
    s.block(c, [0., 0., l, w], lo - 1., top);
    if seed.is_multiple_of(3) {
        let (a, b) = (0.45 * l, 0.6 * w);
        let at = [0.5 * (l - a), -0.5 * (w - b), a, b];
        s.block(c, at, top, top + 2.3);
    }
    if !s.near() {
        return;
    }
    let t = 0.35;
    for side in [-1., 1.] {
        s.block(c, [0., side * 0.5 * (w - t), l, t], top, top + 0.6);
        s.block(c, [side * 0.5 * (l - t), 0., t, w - 2. * t], top, top + 0.6);
    }
    let front = 0.5 * w;
    patch(
        s,
        SHADOW,
        Vec3::new(-0.2 * l, lo, front),
        Vec2::Y,
        [1.1, 1.9],
    );
    if !s.full() {
        return;
    }
    for x in [-0.36, 0.02, 0.3] {
        let at = Vec3::new(x * l, top - 1.1, front);
        patch(s, SHADOW, at, Vec2::Y, [0.6, 0.45]);
        patch(
            s,
            SHADOW,
            at * Vec3::new(1., 1., -1.),
            Vec2::NEG_Y,
            [0.6, 0.45],
        );
    }
    if seed % 3 == 1 {
        // A mat on four sticks, to sleep under.
        let (x, z) = (0.2 * l, 0.1 * w);
        let mat = [-1., 1.].map(|k| [-1., 1.].map(|j| Vec2::new(x + k * 1.3, z + j)));
        for p in mat.into_iter().flatten() {
            s.rod(TIMBER, point(p, top), point(p, top + 1.9), 0.06);
        }
        s.block(LINEN, [x, z, 3., 2.4], top + 1.9, top + 2.);
    }
}

/// A tower-house, several floors on a small plot, as the delta's crowded islands had.
fn tower_house(s: &mut Site, lo: f32, [side, h]: [f32; 2], seed: usize) {
    let c = [MUD_PALE, LIMEWASH, MUD_BRICK][seed % 3];
    let cap = 0.86 * side;
    s.block(c, [0., 0., side, side], lo - 1., lo);
    s.taper(c, [0., 0., side, side], lo, lo + h, [cap, cap]);
    s.block(c, [0., 0., cap + 0.5, cap + 0.5], lo + h, lo + h + 0.5);
    if !s.near() {
        return;
    }
    let floors = (h / 3.) as usize;
    for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        for floor in 0..floors {
            let y = 3. * floor as f32 + 1.6;
            let off = 0.5 * (side + (cap - side) * y / h) + 0.02;
            for u in [-0.22, 0.22] {
                let at = out * off + out.perp() * u * side;
                patch(s, SHADOW, point(at, lo + y), out, [0.6, 0.8]);
            }
        }
    }
    patch(
        s,
        SHADOW,
        Vec3::new(0., lo, 0.5 * side),
        Vec2::Y,
        [1.2, 2.1],
    );
}

/// The two towers of a temple's gate across `x`, `[wide, high]`, `deep` through, with flagpoles on
/// the side of `-x`, and the doorway between them left open.
fn pylon(s: &mut Site, lo: f32, [wide, high]: [f32; 2], deep: f32, door: f32) {
    let tower = 0.5 * (wide - door);
    for side in [-1., 1.] {
        let z = side * 0.5 * (door + tower);
        let cap = [0.72 * deep, 0.9 * tower];
        s.taper(LIMESTONE, [0., z, deep, tower], lo, lo + high, cap);
        // The cornice flares out over the walls.
        s.taper(
            LIMESTONE,
            [0., z, cap[0], cap[1]],
            lo + high,
            lo + high + 1.,
            [cap[0] + 1.4, cap[1] + 1.4],
        );
        for k in [-0.22, 0.22] {
            let foot = Vec2::new(-0.5 * deep - 0.5, z + k * tower);
            let top = lo + 1.45 * high;
            s.beam(TIMBER, point(foot, lo), point(foot, top), 0.18);
            s.m.flags.push(
                timefly_landmarks_kit::flags::Flag::new(
                    point(foot, top),
                    3.4,
                    1.6,
                    0.19,
                    timefly_landmarks_kit::flags::Pattern::Solid(PENNANT),
                )
                .with_shape(timefly_landmarks_kit::flags::Shape::Pennant),
            );
        }
    }
    let lintel = lo + 0.62 * high;
    s.block(
        LIMESTONE,
        [0., 0., 0.8 * deep, door + 0.6],
        lintel,
        lintel + 1.6,
    );
    s.taper(
        LIMESTONE,
        [0., 0., 0.8 * deep, door + 0.6],
        lintel + 1.6,
        lintel + 2.3,
        [deep, door + 0.6],
    );
}

/// A solid temple building `[x, z, l, w]` with leaning walls and a flared cornice.
fn hall(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, h: f32) {
    let (tl, tw) = (l - 0.08 * h, w - 0.08 * h);
    s.taper(c, [x, z, l, w], lo, lo + h, [tl, tw]);
    s.taper(c, [x, z, tl, tw], lo + h, lo + h + 0.7, [tl + 1., tw + 1.]);
}

/// A column with a capital like a bundle of papyrus; `share` of it is left.
fn papyrus(s: &mut Site, c: Colour, p: Vec2, lo: f32, [r, h]: [f32; 2], share: f32) {
    let n = s.steps(12, 8, 6);
    if share < 1. {
        s.post(c, p, &[(r, lo), (0.93 * r, lo + h * share)], n);
        return;
    }
    let line = [
        (0.9 * r, lo),
        (r, lo + 0.1 * h),
        (0.8 * r, lo + 0.82 * h),
        (1.4 * r, lo + 0.96 * h),
        (1.4 * r, lo + h),
    ];
    s.post(c, p, &line, n);
}

/// A figure striding, `h` high, looking along `+x`: king, queen or the Nile's god with his tray.
fn colossus(s: &mut Site, lo: f32, h: f32, who: usize) {
    let k = h / 5.;
    let y = |v: f32| lo + v * k;
    s.block(GRANITE, [0., 0., 2. * k, 1.5 * k], lo, y(0.35));
    s.block(GRANITE, [-0.55 * k, 0., 0.4 * k, 0.8 * k], y(0.35), y(4.2));
    for (side, step) in [(-1., -0.1), (1., 0.45)] {
        let z = side * 0.24 * k;
        s.block(GRANITE, [step * k, z, 0.4 * k, 0.36 * k], y(0.35), y(2.2));
        s.block(
            GRANITE,
            [0., side * 0.66 * k, 0.34 * k, 0.24 * k],
            y(2.1),
            y(3.75),
        );
    }
    // The kilt or gown, chest, neck and head.
    let skirt = if who == 1 { 0.4 } else { 1.7 };
    s.taper(
        GRANITE,
        [0.05 * k, 0., 0.8 * k, 0.98 * k],
        y(skirt),
        y(2.6),
        [0.5 * k, 0.8 * k],
    );
    s.taper(
        GRANITE,
        [0., 0., 0.5 * k, 0.8 * k],
        y(2.6),
        y(3.75),
        [0.56 * k, 1.2 * k],
    );
    let n = s.steps(10, 7, 5);
    let head = [(0.2, 3.7), (0.32, 3.95), (0.33, 4.3), (0.18, 4.5)].map(|(r, v)| (r * k, y(v)));
    s.post(GRANITE, Vec2::new(0.04 * k, 0.), &head, n);
    match who {
        // The double crown.
        0 => s.post(
            GRANITE,
            Vec2::ZERO,
            &[(0.3 * k, y(4.35)), (0.34 * k, y(4.6)), (0.1 * k, y(5.))],
            n,
        ),
        // Horns and a disc.
        1 => s.block(GRANITE, [0., 0., 0.14 * k, 0.5 * k], y(4.45), y(5.)),
        // A tuft of papyrus, and the tray of offerings.
        _ => {
            s.taper(
                GRANITE,
                [0., 0., 0.2 * k, 0.24 * k],
                y(4.45),
                y(5.),
                [0.24 * k, 0.6 * k],
            );
            s.block(GRANITE, [0.6 * k, 0., 0.8 * k, 1.2 * k], y(2.75), y(2.92));
        }
    }
}

/// A sphinx lying on its stone, looking along `+x`.
fn sphinx(s: &mut Site, lo: f32) {
    s.block(LIMESTONE, [0., 0., 3., 1.2], lo, lo + 0.7);
    s.block(LIMESTONE, [-0.2, 0., 2.2, 0.8], lo + 0.7, lo + 1.4);
    s.block(LIMESTONE, [0.95, 0., 0.9, 0.7], lo + 0.7, lo + 0.95);
    s.block(LIMESTONE, [0.65, 0., 0.6, 0.6], lo + 1.4, lo + 2.1);
}

/// How a boat goes.
#[derive(Clone, Copy, PartialEq)]
enum Rig {
    /// Its mast down.
    Bare,
    Moored,
    Sailing,
}

/// A river boat `[long, wide]` about the origin, afloat, its bow along `+x`: broad and shallow, its
/// ends curving up out of the water, built of short planks like bricks (a baris, as Herodotus saw it
/// and Thonis's Ship 17 is).
fn baris(s: &mut Site, [long, wide]: [f32; 2], rig: Rig) {
    let k = long / 27.;
    let half = |t: f32| 0.5 * wide * (1. - t.abs().powf(2.6)).max(0.).sqrt();
    let rail = |t: f32| (1.1 + 2.1 * t.abs().powi(3)) * k;
    let keel = |t: f32| (-0.7 + 2.9 * t.abs().powi(3)) * k;
    let rows = s.steps(10, 7, 5);
    s.shell(PLANK, rows, s.steps(5, 4, 4), |u, v| {
        let t = (2. * u - 1.) * 0.995;
        let a = PI * v;
        let y = keel(t) + (rail(t) - keel(t)) * (1. - a.sin()).powf(0.8);
        Vec3::new(0.5 * long * t, y, half(t) * a.cos())
    });
    for i in 0..rows {
        let [a, b] = [i, i + 1].map(|i| (2. * i as f32 / rows as f32 - 1.) * 0.93);
        let at = |t: f32, side: f32| Vec3::new(0.5 * long * t, rail(t) - 0.35 * k, side * half(t));
        let quad = [at(a, -1.), at(b, -1.), at(b, 1.), at(a, 1.)];
        face(s.m.part([168, 134, 92]), &quad, Vec3::Y);
    }
    let deck = rail(0.) - 0.35 * k;
    // The cabin of mats, and the rudder's long oar through the stern.
    s.block(
        LINEN,
        [-0.22 * long, 0., 0.16 * long, 0.5 * wide],
        deck,
        deck + 1.8 * k,
    );
    let stern = Vec3::new(-0.43 * long, rail(-0.86) + 1.3 * k, 0.);
    s.rod(
        TIMBER,
        stern,
        stern + Vec3::new(-1.7, -3.4, 0.4) * k,
        0.12 * k,
    );
    let step = Vec3::new(0.08 * long, deck, 0.);
    let head = step + Vec3::Y * 0.42 * long;
    if rig == Rig::Bare {
        let fore = Vec3::new(0.4 * long, deck + 1.3 * k, 0.5 * k);
        s.rod(TIMBER, stern + Vec3::Z * 0.5 * k, fore, 0.14 * k);
        return;
    }
    s.beam(TIMBER, step, head, 0.16 * k);
    let yard = if rig == Rig::Sailing { 0.38 } else { 0.12 } * long;
    let half_yard = Vec3::new(0., 0., 0.26 * long);
    let mid = step + Vec3::new(0.25 * k, yard, 0.);
    s.rod(TIMBER, mid - half_yard, mid + half_yard, 0.1 * k);
    if rig == Rig::Sailing {
        let n = s.steps(6, 4, 2);
        s.shell(LINEN, n, n, |u, v| {
            let belly = (PI * u).sin().max(0.) * (PI * v).sin().max(0.);
            Vec3::new(
                step.x + 0.3 * k + 0.07 * long * belly,
                deck + 1.6 * k + (yard - 1.6 * k) * u,
                (v - 0.5) * 0.5 * long,
            )
        });
    } else {
        // The sail, furled along the yard.
        let roll = Vec3::Y * 0.25 * k;
        s.rod(
            LINEN,
            mid - half_yard * 0.9 + roll,
            mid + half_yard * 0.9 + roll,
            0.28 * k,
        );
    }
    if s.full() {
        for end in [-0.95, 0.95] {
            s.rod(
                TIMBER,
                head,
                Vec3::new(0.5 * long * end, rail(end), 0.),
                0.04,
            );
        }
    }
}

/// A papyrus or plank skiff for one or two fishermen, its bow along `+x`.
fn skiff(s: &mut Site, seed: usize) {
    let c = [REED, PLANK][seed % 2];
    let long = 5. + 1.5 * spread(seed);
    s.shell(c, s.steps(8, 6, 4), s.steps(4, 3, 2), |u, v| {
        let t = 2. * u - 1.;
        let half = 0.6 * (1. - t * t).max(0.).sqrt();
        let rise = 0.9 * t.abs().powi(3);
        let a = PI * v;
        Vec3::new(0.5 * long * t, 0.45 + rise - 0.6 * a.sin(), half * a.cos())
    });
}

/// A jetty of planks on piles from `a` to `b`, `wide` across, its deck at `top`.
fn jetty(s: &mut Site, a: Vec2, b: Vec2, wide: f32, top: f32) {
    let way = b - a;
    let long = way.length();
    s.placed((a + b) * 0.5, facing(way), |s| {
        s.block(PLANK, [0., 0., long, wide], top - 0.25, top);
        let n = ((long / s.steps(5, 8, 14) as f32) as usize).max(1);
        for i in 0..=n {
            let x = long * (i as f32 / n as f32 - 0.5) * 0.98;
            for side in [-1., 1.] {
                let foot = Vec3::new(x, -4., side * 0.46 * wide);
                s.beam(TIMBER, foot, foot.with_y(top + 0.7), 0.16);
            }
        }
    });
}
