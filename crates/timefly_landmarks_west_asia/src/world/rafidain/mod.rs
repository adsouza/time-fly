//! Between two rivers. They had all this mud and nobody'd invented anything, so they invented everything out of the mud.
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LOW, OAK, beast, bush, ease, folk, ground, mix, odd, palm, slow, thorn,
    tone,
};

mod brick;
mod hills;
mod mounds;
mod prayers;

/// Yellow brick.
const BRICK: Colour = [206, 172, 124];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "ukhaidir" => brick::ukhaidir(s),
        "wasit-gate" => brick::wasit(s),
        "baghdad-qishla" => brick::qishla(s),
        "nippur-ziggurat" => mounds::nippur(s),
        "aqar-quf" => mounds::aqar_quf(s),
        "bestansur" => mounds::bestansur(s),
        "al-kifl" => prayers::kifl(s),
        "al-hadba-minaret" => prayers::hadba(s),
        "lalish" => prayers::lalish(s),
        "wadi-al-salam" => prayers::salam(s),
        "amedi-gate" => hills::amedi(s),
        "kirkuk-citadel" => hills::kirkuk(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Flat ground that goes down at the edges, with a bit of a wobble in it.
fn plain(s: &mut Site, half: [f32; 2], y: f32, tint: impl Fn(Vec2) -> Colour) {
    let [a, b] = half;
    let high = move |p: Vec2| {
        let side = ease(a - 4., a - 34., p.x.abs()) * ease(b - 4., b - 30., p.y.abs());
        LOW + side * y
    };
    ground(s, half, [56, 50], high, |p, _, _| tint(p));
}

/// Dusty ground.
fn dust(p: Vec2) -> Colour {
    mix([212, 190, 152], [186, 162, 124], 0.5 + 0.8 * slow(p, 0.045))
}

/// Some people stood about in a rectangle. They're waiting for something. They don't say what.
fn crowd(s: &mut Site, n: usize, [x, z, l, w]: [f32; 4], y: f32) {
    let all: Vec<_> = (0..n)
        .map(|i| (x + l * (odd(i + 7) - 0.5), z + w * (odd(i + 57) - 0.5)))
        .collect();
    folk(s, &all, y);
}

/// A dark arch on a wall, `out` the way it looks.
fn arch(s: &mut Site, c: Colour, at: Vec3, out: Vec2, [w, h]: [f32; 2]) {
    let a = 0.5 * w;
    let line = [
        (-a, 0.),
        (-a, 0.62 * h),
        (-0.66 * a, 0.84 * h),
        (0., h),
        (0.66 * a, 0.84 * h),
        (a, 0.62 * h),
        (a, 0.),
    ];
    s.relief(c, at, out, &line.map(Vec2::from), 0.06);
}

/// A round tower of brick with a balcony and a bit more tower, and a little hat. `lean` is how far over its top is.
fn tower(s: &mut Site, c: Colour, p: Vec2, [lo, h]: [f32; 2], r: f32, lean: f32) {
    let n = 9;
    let high = |t: f32| lo + 0.8 * h * t;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let u = (i + 1) as f32 / n as f32;
        // It leans more at the bottom than the top, like it changed its mind.
        let over = lean * (1. - (1. - t) * (1. - t));
        let tint = tone(c, if i % 2 == 0 { 7 } else { -11 });
        let q = p + Vec2::new(over, 0.);
        s.post(
            tint,
            q,
            &[
                (r * (1. - 0.16 * t), high(t)),
                (r * (1. - 0.16 * u), high(u) + 0.05),
            ],
            14,
        );
    }
    let q = p + Vec2::new(lean, 0.);
    let y = lo + 0.8 * h;
    s.post(
        c,
        q,
        &[(0.9 * r, y - 0.9), (1.36 * r, y), (1.36 * r, y + 1.)],
        14,
    );
    s.post(
        tone(c, 7),
        q,
        &[(0.5 * r, y + 0.9), (0.46 * r, lo + 0.94 * h)],
        10,
    );
    s.post(
        c,
        q,
        &[
            (0.56 * r, lo + 0.94 * h),
            (0.4 * r, lo + 0.97 * h),
            (0., lo + h),
        ],
        10,
    );
}
