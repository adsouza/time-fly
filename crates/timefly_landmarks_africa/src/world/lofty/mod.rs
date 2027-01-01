//! Places people went up, or dug down, or got in by the wrong door. Egypt, Ethiopia and Nigeria.
use super::grassland::{LOW, OAK, THATCH, ease, hut, tent};
use super::gulfs::camel;
use super::moons::{folk, odd, tone};
use super::rift::{canoe, cow, ground, mix, slow};
use super::*;

mod churches;
mod cliffs;
mod deeps;
mod domes;

const DARK: Colour = [52, 44, 40];
const MUD: Colour = [172, 122, 84];
const LEAF: Colour = [76, 112, 62];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "dababiya" => cliffs::stripe(s),
        "abuna-yemata-guh" => cliffs::yemata(s),
        "idanre" => cliffs::idanre(s),
        "kwiambana" => cliffs::kwiambana(s),
        "helwan-observatory" => domes::helwan(s),
        "bagawat" => domes::bagawat(s),
        "sheikh-hussein" => domes::hussein(s),
        "yeha" => churches::yeha(s),
        "ura-kidane-mehret" => churches::tana(s),
        "sof-omar" => deeps::omar(s),
        "benin-iya" => deeps::benin(s),
        "niger-delta" => deeps::delta(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A dome, sitting on whatever's under it.
fn dome(s: &mut Site, c: Colour, p: Vec2, lo: f32, [r, h]: [f32; 2]) {
    s.post(
        c,
        p,
        &[
            (r, lo - 0.2),
            (0.95 * r, lo + 0.34 * h),
            (0.74 * r, lo + 0.68 * h),
            (0.4 * r, lo + 0.91 * h),
            (0., lo + h),
        ],
        12,
    );
}

/// A round green tree, `h` tall.
pub(in crate::world) fn bush(s: &mut Site, p: Vec2, lo: f32, h: f32, i: usize) {
    let c = tone(LEAF, (34. * odd(i + 7)) as i32 - 17);
    s.post(
        [122, 102, 80],
        p,
        &[(0.05 * h, lo - 0.4), (0.035 * h, lo + 0.6 * h)],
        5,
    );
    s.post(
        c,
        p,
        &[
            (0.12 * h, lo + 0.42 * h),
            (0.34 * h, lo + 0.62 * h),
            (0.27 * h, lo + 0.86 * h),
            (0., lo + h),
        ],
        7,
    );
}

/// Trees dotted about over an oval `half` across, but not where `clear` says.
pub(in crate::world) fn wood(
    s: &mut Site,
    half: [f32; 2],
    n: usize,
    h: f32,
    high: impl Fn(Vec2) -> f32,
    clear: impl Fn(Vec2) -> bool,
) {
    let tree = |i: usize| {
        let p =
            Vec2::from_angle(TAU * odd(i + 311)) * Vec2::from(half) * (0.86 * odd(i + 711).sqrt());
        (p, h * (0.6 + 0.4 * odd(i + 911)))
    };
    // The one that sticks up most is there from however far away you look.
    let top = |i: &usize| high(tree(*i).0) + tree(*i).1;
    let tallest = (0..n)
        .filter(|&i| !clear(tree(i).0))
        .max_by(|a, b| top(a).total_cmp(&top(b)));
    let few = s.steps(n, n / 2, n / 4);
    for i in (0..few).chain(tallest.filter(|&i| i >= few)) {
        let (p, tall) = tree(i);
        if !clear(p) {
            bush(s, p, high(p), tall, i);
        }
    }
}
