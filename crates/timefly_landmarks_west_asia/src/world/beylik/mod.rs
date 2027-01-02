//! Turkey, the third lot. There's a lot of lions, a lot of salt, and a stork who's got the best seat in Milas.
use super::anadolu::{HORSE, MARBLE, SHEEP, TILE, arches, cottage, panes, seats};
use super::decapolis::{bits, crowd, flat};
use super::qamariya::on;
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    DARK as SHADE, LOW, beast, bird, bush, canoe, ease, ground, mix, odd, slow, tone,
};

mod old;
mod towers;
mod wild;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "nigde-alaeddin-mosque" => towers::nigde(s),
        "mamure-castle" => towers::mamure(s),
        "becin-castle" => towers::becin(s),
        "odunpazari" => towers::odunpazari(s),
        "erzurum-twin-minaret-madrasa" => towers::erzurum(s),
        "hecatomnus-tomb" => old::hecatomnus(s),
        "laodicea" => old::laodicea(s),
        "anazarbus" => old::anazarbus(s),
        "kultepe" => old::kultepe(s),
        "yesemek" => wild::yesemek(s),
        "kaunos-tombs" => wild::kaunos(s),
        "lake-tuz" => wild::tuz(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

pub(super) const LEAD: Colour = [142, 148, 156];

/// A minaret. `r` is how fat and `h` is how high, and the last bit's a pencil.
pub(super) fn minaret(s: &mut Site, c: Colour, p: Vec2, y: f32, [r, h]: [f32; 2]) {
    let n = s.steps(12, 9, 6);
    s.block(
        tone(c, -5),
        [p.x, p.y, 2.5 * r, 2.5 * r],
        y - 1.,
        y + 0.2 * h,
    );
    s.post(c, p, &[(r, y + 0.19 * h), (0.86 * r, y + 0.72 * h)], n);
    s.post(
        tone(c, 8),
        p,
        &[
            (0.86 * r, y + 0.71 * h),
            (1.5 * r, y + 0.75 * h),
            (1.5 * r, y + 0.79 * h),
        ],
        n,
    );
    s.post(
        c,
        p,
        &[(0.7 * r, y + 0.78 * h), (0.68 * r, y + 0.88 * h)],
        n,
    );
    s.post(LEAD, p, &[(0.95 * r, y + 0.875 * h), (0., y + h)], n);
}

/// A tower that's square, with teeth on.
pub(super) fn keep(s: &mut Site, c: Colour, [x, z, w]: [f32; 3], lo: f32, hi: f32) {
    s.block(c, [x, z, w, w], lo, hi);
    for (a, b, d) in [
        (-1., 0., [0.6, w]),
        (1., 0., [0.6, w]),
        (0., -1., [w, 0.6]),
        (0., 1., [w, 0.6]),
    ] {
        let k = 0.5 * w - 0.3;
        s.block(
            tone(c, 5),
            [x + k * a, z + k * b, d[0], d[1]],
            hi - 0.1,
            hi + 0.7,
        );
    }
    if s.near() {
        for (a, b) in [
            (-1., -1.),
            (1., -1.),
            (1., 1.),
            (-1., 1.),
            (0., 1.),
            (0., -1.),
            (1., 0.),
            (-1., 0.),
        ] {
            let k = 0.5 * w - 0.45;
            s.block(
                tone(c, 9),
                [x + k * a, z + k * b, 0.9, 0.9],
                hi + 0.6,
                hi + 1.5,
            );
        }
    }
}

/// A wall along some corners, with something at each one.
pub(super) fn walls(
    s: &mut Site,
    c: Colour,
    at: &[Vec2],
    [lo, hi]: [f32; 2],
    step: f32,
    towers: &[f32],
) {
    let mut k = 0;
    for w in at.windows(2) {
        let way = w[1] - w[0];
        let n = (way.length() / step).round().max(1.) as usize;
        for i in 0..n {
            let (a, b) = (
                w[0].lerp(w[1], i as f32 / n as f32),
                w[0].lerp(w[1], (i + 1) as f32 / n as f32),
            );
            s.placed(0.5 * (a + b), way.to_angle(), |s| {
                s.block(
                    tone(c, (k as i32 * 5) % 11 - 5),
                    [0., 0., (b - a).length() + 0.3, 2.2],
                    lo,
                    hi + 0.03 * (k % 3) as f32,
                );
                if s.near() {
                    for j in 0..5 {
                        s.block(
                            tone(c, 4),
                            [(j as f32 - 2.) * 0.2 * (b - a).length(), 0.8, 1.1, 0.6],
                            hi,
                            hi + 1.2,
                        );
                    }
                }
            });
            let t = towers[k % towers.len()];
            if t > 0. {
                keep(
                    s,
                    tone(c, (k as i32 * 7) % 13 - 6),
                    [a.x, a.y, 6.6],
                    lo,
                    hi + t,
                );
            }
            k += 1;
        }
    }
}
