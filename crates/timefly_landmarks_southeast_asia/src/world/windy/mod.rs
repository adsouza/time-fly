//! Wide places, mostly wind. Everybody in them is either going somewhere or waiting to.
use super::atolls::{LIME, LOW, SOOT, bird, cottage, glider, ground, mix, tree};
use super::moana::{OAK, folk, odd, tone};
use super::mossy::{along, beast, jungle, tent, wobble};
use super::*;
use timefly_core::ease::smoothstep_f32 as ease;

mod dry;
mod high;
mod wet;

pub(super) use wet::deer;

const FELT: Colour = [232, 228, 216];
const STEPPE: Colour = [152, 146, 96];
const LAKE: Colour = [92, 142, 166];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "shaman-rock" => wet::shaman(s),
        "ukok-mound" => dry::ukok(s),
        "tsugeer-dunes" => dry::dunes(s),
        "torey-lakes" => wet::torey(s),
        "korgalzhyn-flamingos" => wet::flamingos(s),
        "bayanbulak-swans" => wet::swans(s),
        "aksu-canyon" => high::aksu(s),
        "usoi-dam" => high::usoi(s),
        "tigrovaya-balka" => wet::reeds(s),
        "wubei-bridge" => dry::wubei(s),
        "golestan-forest" => high::golestan(s),
        "sakhalvasho" => high::raptors(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A felt tent that a whole family can put up before dinner.
fn ger(s: &mut Site, p: Vec2, lo: f32) {
    let n = s.steps(12, 9, 7);
    s.post(
        FELT,
        p,
        &[
            (3., lo - 0.4),
            (3., lo + 1.7),
            (0.7, lo + 2.9),
            (0., lo + 3.),
        ],
        n,
    );
    if s.near() {
        s.block([186, 92, 52], [p.x, p.y + 2.96, 0.9, 0.24], lo, lo + 1.5);
    }
}

/// Lots of the same animal, wandering the same way. `at` is the middle and `wide` how far they've spread.
pub(super) fn herd(
    s: &mut Site,
    [c, d]: [Colour; 2],
    [at, wide]: [Vec2; 2],
    n: usize,
    turn: f32,
    lo: impl Fn(Vec2) -> f32,
    size: [f32; 4],
) {
    let [l, w, h, leg] = size;
    for i in 0..n {
        let u = Vec2::new(2. * odd(i + 41) - 1., 2. * odd(i + 741) - 1.);
        let p = at + u * wide;
        let k = if i % 4 == 3 { 0.6 } else { 1. };
        let t = turn + 0.7 * (odd(i + 1441) - 0.5);
        beast(
            s,
            if i % 3 == 1 { d } else { c },
            p,
            t,
            lo(p),
            [l * k, w * k, h * k],
            leg * k,
        );
    }
}

/// A tiger. There aren't any of this sort now. It's not doing anything, it's just being one.
pub(super) fn tiger(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    beast(s, [216, 132, 56], p, turn, lo, [1.9, 0.64, 0.66], 0.5);
    if s.near() {
        s.placed(p, turn, |s| {
            for i in 0..5 {
                let x = -0.66 + 0.32 * i as f32;
                s.block(SOOT, [x, 0., 0.09, 0.62], lo + 0.62, lo + 1.19);
            }
            s.boulder([222, 142, 66], Vec2::new(1.24, 0.), lo + 1.1, 0.3);
            s.boulder(LIME, Vec2::new(1.42, 0.), lo + 1.02, 0.16);
            s.beam(
                [206, 122, 52],
                Vec3::new(-0.9, lo + 1., 0.),
                Vec3::new(-1.7, lo + 0.5, 0.2),
                0.07,
            );
        });
    }
}

/// A bird that's mostly legs, `k` high.
pub(super) fn wader(s: &mut Site, [c, tip]: [Colour; 2], p: Vec2, turn: f32, lo: f32, k: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        for z in [-0.06, 0.06] {
            s.rod(
                tip,
                Vec3::new(0., lo - 0.1, z * k),
                Vec3::new(0., lo + 0.52 * k, z * k),
                0.02 * k,
            );
        }
        s.taper(
            c,
            [0., 0., 0.5 * k, 0.24 * k],
            lo + 0.46 * k,
            lo + 0.7 * k,
            [0.3 * k, 0.12 * k],
        );
        s.beam(
            c,
            Vec3::new(0.18 * k, lo + 0.6 * k, 0.),
            Vec3::new(0.3 * k, lo + 0.98 * k, 0.),
            0.04 * k,
        );
        s.beam(
            tip,
            Vec3::new(0.29 * k, lo + 0.98 * k, 0.),
            Vec3::new(0.44 * k, lo + 0.9 * k, 0.),
            0.035 * k,
        );
    });
}

/// Reeds, or something else that comes up to your chin, wherever `ok` says.
pub(super) fn tufts(
    s: &mut Site,
    half: [f32; 2],
    [n, tall]: [f32; 2],
    [c, d]: [Colour; 2],
    lo: impl Fn(Vec2) -> f32,
    ok: impl Fn(Vec2) -> bool,
) {
    let n = n as usize;
    for i in 0..s.steps(n, n / 2, n / 6) {
        let u = Vec2::new(2. * odd(i + 71) - 1., 2. * odd(i + 2071) - 1.);
        let p = u * Vec2::from(half);
        if u.length() > 0.8 || !ok(p) {
            continue;
        }
        let y = lo(p);
        let h = tall * (0.7 + 0.5 * odd(i + 3071));
        let c = mix(c, d, odd(i + 4071));
        s.post(
            c,
            p,
            &[(0.07 * h, y - 0.3), (0.13 * h, y + 0.7 * h), (0., y + h)],
            4,
        );
    }
}
