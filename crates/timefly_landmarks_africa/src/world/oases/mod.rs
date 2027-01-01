//! Places with a lot of nothing round them, which is why they're there. Morocco and Algeria.
use super::grassland::beasts::bird;
use super::grassland::{LOW, OAK, ease, tent};
use super::gulfs::camel;
use super::lofty::bush;
use super::moons::{folk, odd, tone};
use super::rift::{ground, mix, slow};
use super::*;

mod drylands;
mod gorges;
mod towns;

pub(in crate::world) const DARK: Colour = [50, 42, 38];
pub(in crate::world) const MUD: Colour = [198, 150, 108];
pub(in crate::world) const WHITE: Colour = [240, 236, 224];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "ajgal-dragon-trees" => gorges::ajgal(s),
        "cabo-blanco-seals" => gorges::seals(s),
        "ghoufi" => gorges::ghoufi(s),
        "khnifiss" => drylands::khnifiss(s),
        "tighmert" => drylands::tighmert(s),
        "aghem-draa" => drylands::aghem(s),
        "medracen" => drylands::medracen(s),
        "figuig-minaret" => towns::figuig(s),
        "casablanca-wilaya" => towns::wilaya(s),
        "tetouan-church" => towns::church(s),
        "augustine-olive" => towns::olive(s),
        "boussemghoun" => towns::ksar(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A dark opening `w` wide and `h` tall on a wall that faces `+z` at `z`.
pub(in crate::world) fn door(s: &mut Site, [x, z]: [f32; 2], lo: f32, [w, h]: [f32; 2]) {
    let u = [-0.5 * w, 0.5 * w];
    s.patch(DARK, Vec3::new(x, lo, z + 0.03), Vec2::Y, u, [0., h]);
}

/// A flat-topped house over [x, z, l, w], with its feet `deep` in the ground.
pub(in crate::world) fn house(s: &mut Site, c: Colour, at: [f32; 4], lo: f32, [deep, h]: [f32; 2]) {
    let [x, z, l, w] = at;
    s.block(c, at, lo - deep, lo + h);
    if s.near() {
        let edge = tone(c, 10);
        for d in [-0.5, 0.5] {
            s.block(
                edge,
                [x + d * (l - 0.4), z, 0.4, w],
                lo + h - 0.1,
                lo + h + 0.5,
            );
            s.block(
                edge,
                [x, z + d * (w - 0.4), l - 0.8, 0.4],
                lo + h - 0.1,
                lo + h + 0.5,
            );
        }
        door(s, [x - 0.2 * l, z + 0.5 * w], lo, [1., 2.]);
        door(s, [x + 0.2 * l, z + 0.5 * w], lo + 0.55 * h, [0.6, 0.7]);
    }
}

/// A date palm.
pub(in crate::world) fn palm(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    s.post([142, 116, 86], p, &[(0.34, lo - 0.4), (0.24, lo + h)], 6);
    let n = s.steps(9, 7, 5);
    let top = Vec3::new(p.x, lo + h, p.y);
    for i in 0..n {
        let a = Vec2::from_angle(TAU * i as f32 / n as f32 + 0.3);
        let mid = top + Vec3::new(1.4 * a.x, 0.7, 1.4 * a.y);
        let end = top + Vec3::new(2.9 * a.x, -0.6, 2.9 * a.y);
        s.beam([96, 132, 72], top, mid, 0.34);
        s.beam([86, 122, 66], mid, end, 0.26);
    }
    if s.near() {
        s.boulder([176, 106, 52], p, lo + h - 0.7, 0.5);
    }
}

/// Up to `n` palms over `w` by `d`, where `no` doesn't say no.
pub(in crate::world) fn palms(
    s: &mut Site,
    [w, d]: [f32; 2],
    n: usize,
    high: impl Fn(Vec2) -> f32,
    no: impl Fn(Vec2) -> bool,
) {
    for i in 0..s.steps(n, n * 2 / 3, n / 4) {
        let p = Vec2::new((odd(i) - 0.5) * 2. * w, (odd(i + 211) - 0.5) * 2. * d);
        if !no(p) {
            palm(s, p, high(p), 6.5 + 3.5 * odd(i + 77));
        }
    }
}
