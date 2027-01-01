//! The wild bits that are left over. A wood nobody chopped down, some bison that came back, a sandhill that
//! ate a village, a very old tree, a ditch up a cliff, a whistle, some mud, a lighthouse the sea walked away
//! from, pelicans, a lynx and a mountain. Nobody built most of this. They just stopped.
use super::albion::{ease, mix};
use super::france::fronts::tone;
use super::france::{DARK, OAK, TURF};
use super::lowlands::tree;
use super::portico::{POND, WHITE, odd};
use super::sund::folk;
use super::*;

mod shores;
mod woods;

const SAND: Colour = [226, 206, 160];
const BARK: Colour = [168, 166, 158];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "rothwald-beeches" => woods::rothwald(s),
        "bialowieza-bison" => woods::bialowieza(s),
        "baikushev-pine" => woods::pine(s),
        "madeira-levada" => woods::levada(s),
        "garajonay-whistle" => woods::whistle(s),
        "fisht-wisent" => woods::fisht(s),
        "parnidis-dune" => shores::nida(s),
        "wadden-walk" => shores::wadden(s),
        "sulina-old-lighthouse" => shores::sulina(s),
        "srebarna-pelicans" => shores::srebarna(s),
        "donana-lynx" => shores::donana(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A bison. It's a cow with a shed on the front.
fn bison(s: &mut Site, p: Vec2, y: f32, i: usize) {
    let c = tone([104, 74, 52], (24. * odd(i)) as i32 - 10);
    let v = Vec2::from_angle(TAU * odd(i + 21));
    let q = |a: f32, b: f32| p + a * v + b * v.perp();
    s.beam(
        c,
        point(q(-1.2, 0.), y + 1.15),
        point(q(0.3, 0.), y + 1.25),
        0.42,
    );
    s.boulder(tone(c, -10), q(0.45, 0.), y + 1.4, 0.62);
    s.boulder(tone(c, -22), q(1.2, 0.), y + 1.12, 0.36);
    for (a, b) in [(-1.1, -0.24), (-1.1, 0.24), (0.5, -0.26), (0.5, 0.26)] {
        s.rod(
            tone(c, -16),
            point(q(a, b), y),
            point(q(a, b), y + 0.95),
            0.1,
        );
    }
    if s.near() {
        for e in [-1., 1.] {
            s.rod(
                DARK,
                point(q(1.15, 0.24 * e), y + 1.36),
                point(q(1.2, 0.42 * e), y + 1.72),
                0.04,
            );
        }
    }
}

/// A big old leaf tree with grey legs: `h` tall. The bottom of it goes out like it's melted.
fn beech(s: &mut Site, p: Vec2, h: f32, i: usize) {
    let r = 0.024 * h;
    s.post(
        tone(BARK, (20. * odd(i)) as i32 - 10),
        p,
        &[
            (1.9 * r, 0.3),
            (1.1 * r, 1.8),
            (0.9 * r, 0.5 * h),
            (0.3 * r, 0.8 * h),
        ],
        s.steps(9, 7, 5),
    );
    for k in 0..s.steps(5, 4, 3) {
        let v = Vec2::from_angle(TAU * odd(i + 3 * k));
        s.boulder(
            tone([98, 134, 62], (26. * odd(i + k)) as i32 - 13),
            p + 0.13 * h * v,
            h * (0.6 + 0.06 * k as f32),
            0.15 * h,
        );
    }
    s.boulder([108, 142, 68], p, 0.86 * h, 0.14 * h);
}

/// A tree lying down. It's not finished, there's somebody in it.
fn log(s: &mut Site, p: Vec2, long: f32, r: f32, turn: f32, y: f32) {
    let v = 0.5 * long * Vec2::from_angle(turn);
    s.beam(
        [122, 104, 84],
        point(p - v, y + 0.7 * r),
        point(p + v, y + 0.7 * r),
        r,
    );
    s.beam(
        [96, 132, 62],
        point(p - 0.8 * v, y + 1.3 * r),
        point(p + 0.7 * v, y + 1.3 * r),
        0.6 * r,
    );
}
