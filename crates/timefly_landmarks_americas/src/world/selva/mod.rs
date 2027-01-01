//! The big woods, and the wet grass in the middle of them.
use super::antillas::{THATCH, hut, palm};
use super::corals::{
    FLOOR, LEAF, LOW, SOOT, along, bird, canoe, cottage, glider, ground, launch, tree,
};
use super::spray::odd;
use super::virreinal::{LIME, OAK, PANE, folk, pane, tone};
use super::*;
use timefly_core::ease::smoothstep_f32 as ease;

mod grass;
mod heights;
mod shores;
mod trunks;

pub(super) const TEA: Colour = [92, 74, 52];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "velho-airao" => shores::airao(s),
        "barra-velha" => shores::pataxo(s),
        "superagui" => shores::superagui(s),
        "voltzberg" => heights::voltzberg(s),
        "chiribiquete" => heights::chiribiquete(s),
        "arcoiris-falls" => heights::rainbow(s),
        "pantanal-jabiru" => grass::pantanal(s),
        "emas-mounds" => grass::emas(s),
        "alerce-abuelo" => trunks::alerce(s),
        "casa-del-arbol" => trunks::swing(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// `a`, going over to `b` by the time `t` is one, so there's no edge to it.
pub(super) fn mix(a: Colour, b: Colour, t: f32) -> Colour {
    let t = t.clamp(0., 1.);
    std::array::from_fn(|i| (f32::from(a[i]) + t * (f32::from(b[i]) - f32::from(a[i]))) as u8)
}

/// Forest wherever `ok` says, with `palms` in it where it's warm, tall enough to have a top and a middle that don't know one another.
pub(super) fn jungle(
    s: &mut Site,
    half: [f32; 2],
    n: usize,
    tall: f32,
    palms: bool,
    lo: impl Fn(Vec2) -> f32,
    ok: impl Fn(Vec2) -> bool,
) {
    let v = Vec2::from(half);
    for i in 0..s.steps(n, 3 * n / 4, n / 2) {
        let u = Vec2::new(2. * odd(i + 11) - 1., 2. * odd(i + 1311) - 1.);
        let p = u * v;
        if u.length() > 0.83 || !ok(p) {
            continue;
        }
        let c = mix([62, 102, 54], [112, 142, 68], odd(i + 2311));
        let h = tall * (0.7 + 0.5 * odd(i + 3311));
        if i % 9 == 4 && palms {
            palm(s, p, lo(p) - 0.3, 0.9 * h);
        } else {
            tree(s, c, p, lo(p), h);
        }
    }
}

/// Something with four legs. `[l, w, h]` is its middle, held up on `leg`.
pub(super) fn beast(
    s: &mut Site,
    c: Colour,
    p: Vec2,
    turn: f32,
    lo: f32,
    [l, w, h]: [f32; 3],
    leg: f32,
) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        s.taper(
            c,
            [0., 0., l, w],
            lo + leg,
            lo + leg + h,
            [0.8 * l, 0.7 * w],
        );
        s.taper(
            c,
            [0.6 * l, 0., 0.4 * l, 0.6 * w],
            lo + leg + 0.3 * h,
            lo + leg + h,
            [0.26 * l, 0.44 * w],
        );
        for (a, b) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            let q = [0.36 * a * l, 0.3 * b * w, 0.16 * l, 0.26 * w];
            s.block(c, q, lo - 0.1, lo + leg + 0.2 * h);
        }
    });
}
