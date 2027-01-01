//! The rest of old Egypt: big front doors, two lots of monks, and a stick for asking the river how it is.
use super::grassland::beasts::{Beast, beast, bird, croc};
use super::grassland::{LOW, OAK, ease, tent};
use super::gulfs::{camel, dhow};
use super::moons::{folk, odd, tone};
use super::rift::waters::palm;
use super::rift::{ground, mix, slow};
use super::*;

pub(super) mod deserts;
mod gods;
mod river;
mod walls;

const SAND: Colour = [214, 190, 146];
const MUD: Colour = [176, 142, 104];
const STONE: Colour = [210, 180, 136];
const DARK: Colour = [62, 50, 42];
const WATER: Colour = [72, 122, 132];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "cave-of-swimmers" => deserts::swimmers(s),
        "regenfeld" => deserts::rain(s),
        "nakhl-fortress" => walls::nakhl(s),
        "saint-anthony" => walls::anthony(s),
        "saint-bishoi" => walls::bishoi(s),
        "abydos-seti" => gods::abydos(s),
        "edfu-horus" => gods::edfu(s),
        "kom-ombo" => gods::ombo(s),
        "petosiris" => gods::petosiris(s),
        "roda-nilometer" => river::gauge(s),
        "fayoum-waterwheels" => river::wheels(s),
        "amasyali-house" => river::house(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Sand, and it's been combed.
fn sandy(p: Vec2) -> Colour {
    mix(SAND, [196, 168, 124], 0.5 + 0.7 * slow(p, 0.05))
}

/// A column with a flower on top, or as much of one as there is.
fn lotus(s: &mut Site, c: Colour, p: Vec2, lo: f32, [r, h]: [f32; 2]) {
    s.post(
        c,
        p,
        &[
            (1.15 * r, lo - 0.3),
            (1.15 * r, lo + 0.3),
            (r, lo + 0.34),
            (0.9 * r, lo + 0.8 * h),
            (1.45 * r, lo + 0.95 * h),
            (1.45 * r, lo + h),
        ],
        12,
    );
}

/// A wall all the way round, with a gap in the `+z` side `gap` wide (or no gap at all).
fn yard(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], t: f32, gap: f32, [lo, hi]: [f32; 2]) {
    for d in [-1., 1.] {
        s.block(c, [x + d * 0.5 * (l - t), z, t, w - 2. * t], lo, hi);
        let part = 0.5 * (l - gap);
        s.block(
            c,
            [x + d * 0.5 * (gap + part), z + 0.5 * (w - t), part, t],
            lo,
            hi,
        );
    }
    s.block(c, [x, z - 0.5 * (w - t), l, t], lo, hi);
}

/// A white church dome on a square bit.
fn cupola(s: &mut Site, c: Colour, p: Vec2, lo: f32, r: f32) {
    s.post(
        c,
        p,
        &[
            (r, lo - 0.3),
            (r, lo + 0.4 * r),
            (0.86 * r, lo + 0.85 * r),
            (0.5 * r, lo + 1.2 * r),
            (0., lo + 1.34 * r),
        ],
        12,
    );
}
