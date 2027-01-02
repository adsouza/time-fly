//! Two from Iran and ten from Turkey. There's a green pointy one, a striped one, and some houses shaped like beehives with nobody in who
//! can sting you.
use super::decapolis::{bits, crowd, flat, steppe};
use super::qamariya::on;
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LOW, beast, bush, camel, dhow, ease, ground, mix, odd, slow, tone,
};

mod faith;
mod kings;
mod stone;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "sheikh-jam-shrine" => faith::jam(s),
        "alahan-monastery" => faith::alahan(s),
        "mevlana-museum" => faith::mevlana(s),
        "mardin" => faith::mardin(s),
        "fin-garden" => kings::fin(s),
        "red-tower-alanya" => kings::red_tower(s),
        "ishak-pasha-palace" => kings::ishak(s),
        "sultan-han" => kings::han(s),
        "karain-cave" => stone::karain(s),
        "termessos" => stone::termessos(s),
        "harran" => stone::harran(s),
        "simena-kekova" => stone::simena(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Four walls and nothing in them yet.
fn yard(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], t: f32, [lo, hi]: [f32; 2]) {
    for (i, k) in [-0.5, 0.5].into_iter().enumerate() {
        let i = i as i32;
        s.block(tone(c, 4 * i - 2), [x, z + k * (w - t), l, t], lo, hi);
        s.block(
            tone(c, 3 - 7 * i),
            [x + k * (l - t), z, t, w - 2. * t],
            lo,
            hi,
        );
    }
}

/// A row of arches along a wall. `a` and `b` are the two ends, and `out` is the way they look.
fn arches(s: &mut Site, c: Colour, [a, b]: [Vec2; 2], out: Vec2, n: usize, y: f32, size: [f32; 2]) {
    for i in 0..if s.near() { n } else { 0 } {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32) + 0.06 * out;
        s.light(c, Vec3::new(p.x, y, p.y), out, size, true);
    }
}

/// A dome with ribs on, like a pumpkin, or a lemon squeezer if it's upside down.
fn pumpkin(s: &mut Site, c: Colour, p: Vec2, y: f32, r: f32, rise: f32) {
    s.dome_on(c, [p.x, p.y], y, r, rise);
    for i in 0..if s.near() { 14 } else { 0 } {
        let d = Vec2::from_angle(TAU * i as f32 / 14.);
        let at = |k: usize| {
            let a = 0.3 * k as f32;
            let q = p + d * r * a.cos();
            Vec3::new(q.x, y + rise * a.sin(), q.y)
        };
        for k in 0..4 {
            s.beam(tone(c, -14), at(k), at(k + 1), 0.11 * r);
        }
    }
}

/// A stork's favourite: a thin round tower with a balcony and a pointed lid.
fn minaret(s: &mut Site, c: Colour, lid: Colour, p: Vec2, y: f32, [r, h]: [f32; 2]) {
    let n = s.steps(14, 10, 6);
    s.block(
        tone(c, -8),
        [p.x, p.y, 2.5 * r, 2.5 * r],
        y - 1.,
        y + 0.24 * h,
    );
    s.post(c, p, &[(r, y + 0.23 * h), (0.9 * r, y + 0.68 * h)], n);
    s.post(
        tone(c, 10),
        p,
        &[
            (0.9 * r, y + 0.66 * h),
            (1.6 * r, y + 0.7 * h),
            (1.6 * r, y + 0.73 * h),
        ],
        n,
    );
    s.post(
        c,
        p,
        &[(0.76 * r, y + 0.72 * h), (0.74 * r, y + 0.86 * h)],
        n,
    );
    s.post(lid, p, &[(0.95 * r, y + 0.855 * h), (0., y + h)], n);
}

/// Little houses round about, if there's room for them.
fn homes(s: &mut Site, c: Colour, n: usize, half: [f32; 2], y: f32, keep: impl Fn(Vec2) -> bool) {
    for i in 0..n {
        let p = Vec2::from_angle(2.4 * i as f32)
            * Vec2::from(half)
            * (0.3 + 0.5 * (i as f32 / n as f32));
        if !on(1.08 * p, half) || keep(p) {
            continue;
        }
        let c = tone(c, (i as i32 * 7) % 21 - 10);
        let h = 3.4 + 2.6 * odd(i + 3);
        s.block(c, [p.x, p.y, 9. + 3. * odd(i), 8.], y - 1., y + h);
        s.block(tone(c, 12), [p.x, p.y, 8., 6.], y + h - 0.1, y + h + 0.4);
    }
}

const GOAT: Beast = Beast {
    coat: [86, 66, 56],
    size: [0.9, 0.68, 0.34],
    horns: 0.26,
};
const SHEEP: Beast = Beast {
    coat: [228, 218, 200],
    size: [0.95, 0.7, 0.4],
    horns: 0.,
};
