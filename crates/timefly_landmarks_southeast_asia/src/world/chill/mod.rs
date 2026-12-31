//! Cold places, and one or two that are only a long way off.
use super::atolls::{
    LIME, LOW, PANE, SOOT, bird, cottage, glider, ground, isle, launch, mix, pane, tree,
};
use super::moana::{LEAF, OAK, folk, odd, palm, tone};
use super::*;
use timefly_core::ease::smoothstep_f32 as ease;

mod north;
mod penguins;
mod south;
mod stacks;

const RUST: Colour = [146, 82, 56];
const TIN: Colour = [152, 158, 156];
const SNOW: Colour = [240, 244, 246];
const TUSSOCK: Colour = [142, 146, 86];
const ROCK: Colour = [112, 106, 102];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "heard-atlas-cove" => penguins::heard(s),
        "lusitania-bay-penguins" => penguins::lusitania(s),
        "campbell-loneliest-tree" => south::campbell(s),
        "port-jeanne-darc" => south::jeanne(s),
        "gough-station" => south::gough(s),
        "balls-pyramid" => stacks::pyramid(s),
        "henderson-north-beach" => stacks::henderson(s),
        "wrangel-ushakovskoye" => north::wrangel(s),
        "puerto-piramides-whales" => north::piramides(s),
        "shiretoko-goko" => north::shiretoko(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A hut with a tin roof, its door at `+z`.
fn hut(s: &mut Site, [wall, roof]: [Colour; 2], [x, z, l, w]: [f32; 4], lo: f32, high: f32) {
    s.block(wall, [x, z, l, w], lo - 1.2, lo + high);
    s.ridged(roof, [x, z, l + 0.6, w + 0.6], lo + high - 0.05, 0.3 * w);
    if !s.near() {
        return;
    }
    let n = ((l / 2.6) as usize).max(1);
    for i in 0..n {
        let q = x - 0.5 * l + l * (i as f32 + 0.5) / n as f32;
        let (c, foot, tall) = if i == n / 2 {
            (SOOT, 0., 1.9)
        } else {
            (PANE, 0.9, 0.9)
        };
        pane(
            s,
            c,
            Vec3::new(q, lo + foot, z + 0.5 * w),
            Vec2::Y,
            [0.9, tall],
        );
    }
}

/// A barrel, standing up.
fn barrel(s: &mut Site, c: Colour, p: Vec2, lo: f32) {
    s.post(
        c,
        p,
        &[(0.3, lo - 0.2), (0.38, lo + 0.45), (0.3, lo + 0.9)],
        7,
    );
}

/// An elephant seal, lying about, `k` long.
fn slug(s: &mut Site, p: Vec2, turn: f32, lo: f32, k: f32) {
    if !s.near() {
        return;
    }
    let c = tone([122, 104, 88], (20. * (3. * p.x).sin()) as i32);
    s.placed(p, turn, |s| {
        s.taper(
            c,
            [0., 0., k, 0.36 * k],
            lo - 0.1,
            lo + 0.24 * k,
            [0.8 * k, 0.16 * k],
        );
        s.taper(
            c,
            [0.46 * k, 0., 0.26 * k, 0.2 * k],
            lo,
            lo + 0.34 * k,
            [0.16 * k, 0.12 * k],
        );
        s.block(c, [-0.54 * k, 0., 0.16 * k, 0.24 * k], lo, lo + 0.06 * k);
    });
}

/// How far it is from `p` to the line through `line`, which is a path.
fn off(p: Vec2, line: &[(f32, f32)]) -> f32 {
    line.windows(2)
        .map(|w| {
            let [a, b] = [Vec2::from(w[0]), Vec2::from(w[1])];
            let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
            (p - a - t * (b - a)).length()
        })
        .fold(f32::MAX, f32::min)
}
