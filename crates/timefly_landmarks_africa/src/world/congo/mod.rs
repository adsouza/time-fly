//! The big forests of the Congo and of Guinea: green all the way up and brown all the way down, with
//! somebody hairy sitting halfway.
use super::grassland::beasts::*;
use super::grassland::{LIME, LOW, OAK, THATCH, ease, ground, hut, tent};
use super::moons::{folk, odd, tone};
use super::*;

mod apes;
mod bais;
mod camps;
mod rivers;

pub(super) const LEAF: Colour = [70, 108, 62];
pub(super) const FLOOR: Colour = [104, 98, 66];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "salonga-bonobos" => apes::bonobos(s),
        "kahuzi-casimir" => apes::casimir(s),
        "tai-nut-crackers" => apes::nuts(s),
        "odzala-bai" => bais::odzala(s),
        "dzanga-bai" => bais::dzanga(s),
        "lope-mandrills" => bais::lope(s),
        "epulu-okapis" => camps::okapis(s),
        "gangala-na-bodio" => camps::school(s),
        "dja-bouamir" => camps::bouamir(s),
        "ivindo-kongou-falls" => rivers::kongou(s),
        "tiwai-island" => rivers::tiwai(s),
        "mount-nimba" => rivers::nimba(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// One of the tall trees: a long bare trunk with feet, and all its leaves at the top where the light is.
pub(super) fn giant(s: &mut Site, p: Vec2, lo: f32, h: f32, seed: usize) {
    let r = 0.02 * h;
    s.post(
        [132, 118, 100],
        p,
        &[
            (2.6 * r, lo - 0.4),
            (1.1 * r, lo + 0.14 * h),
            (0.8 * r, lo + 0.76 * h),
        ],
        6,
    );
    let c = tone(LEAF, (26. * odd(seed)) as i32 - 13);
    s.boulder(c, p, lo + 0.84 * h, 0.2 * h);
    if s.near() {
        let a = Vec2::from_angle(TAU * odd(seed + 5)) * 0.15 * h;
        s.boulder(tone(c, 10), p + a, lo + 0.78 * h, 0.13 * h);
    }
}

/// Forest over an oval `half` across, `n` trees of it, but not where `clear` says.
pub(super) fn forest(
    s: &mut Site,
    half: [f32; 2],
    n: usize,
    high: impl Fn(Vec2) -> f32,
    clear: impl Fn(Vec2) -> bool,
) {
    let place = |i: usize| {
        let a = Vec2::from_angle(TAU * odd(i + 11));
        a * Vec2::from(half) * (0.82 * odd(i + 1011).sqrt())
    };
    // The one that comes out highest is always there, however few there are.
    let up = |i: &usize| high(place(*i)) + 13. * odd(*i + 2011);
    let best = (0..n)
        .filter(|i| !clear(place(*i)))
        .max_by(|a, b| up(a).total_cmp(&up(b)));
    let few = s.steps(n, 2 * n / 3, n / 3);
    for i in (0..few).chain(best.filter(|i| *i >= few)) {
        let p = place(i);
        if !clear(p) {
            giant(s, p, high(p), 14. + 13. * odd(i + 2011), i);
        }
    }
}

/// Somebody very like us sitting down: a gorilla, a chimpanzee or a bonobo, `k` of a big gorilla.
pub(super) fn ape(s: &mut Site, p: Vec2, turn: f32, lo: f32, k: f32, back: Colour) {
    if !s.full() {
        return;
    }
    let c = [52, 48, 48];
    s.placed(p, turn, |s| {
        s.boulder(c, Vec2::ZERO, lo + 0.5 * k, 0.56 * k);
        if !s.near() {
            return;
        }
        s.boulder(back, Vec2::new(-0.16 * k, 0.), lo + 0.6 * k, 0.5 * k);
        s.boulder(c, Vec2::new(0.16 * k, 0.), lo + 1.2 * k, 0.28 * k);
        s.block(
            [112, 92, 84],
            [0.4 * k, 0., 0.1 * k, 0.26 * k],
            lo + 1.06 * k,
            lo + 1.28 * k,
        );
        for z in [-1., 1.] {
            s.beam(
                c,
                Vec3::new(0.1 * k, lo + 0.9 * k, 0.46 * z * k),
                Vec3::new(0.66 * k, lo + 0.1, 0.4 * z * k),
                0.12 * k,
            );
        }
    });
}
