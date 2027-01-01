//! Sinai, mostly, and the sand on either side of it. Two castles, a lot of birds, and the oldest road there is.
use super::grassland::beasts::{Beast, beast, bird};
use super::grassland::{LOW, OAK, ease, tent};
use super::moons::{folk, odd, tone};
use super::rift::waters::palm;
use super::rift::{ground, mix, slow};
use super::*;

mod castles;
mod monks;
mod towns;
mod wilds;

const SAND: Colour = [214, 190, 146];
const MUD: Colour = [176, 142, 104];
const STONE: Colour = [206, 184, 142];
const DARK: Colour = [62, 50, 42];
const WATER: Colour = [72, 132, 146];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "el-gindi" => castles::gindi(s),
        "pharaohs-island" => castles::island(s),
        "nuweiba-castle" => castles::nuweiba(s),
        "raithu" => monks::raithu(s),
        "wadi-feiran" => monks::feiran(s),
        "sikait" => monks::sikait(s),
        "dahab-lighthouse" => towns::dahab(s),
        "beni-hasan" => towns::beni_hasan(s),
        "al-qasr-dakhla" => towns::qasr(s),
        "ras-mohammed" => wilds::ras(s),
        "widan-el-faras" => wilds::widan(s),
        "zaranik" => wilds::zaranik(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Sand, with ripples if you look.
fn sandy(p: Vec2) -> Colour {
    mix(SAND, [196, 168, 124], 0.5 + 0.7 * slow(p, 0.05))
}

/// Red granite, which is what there is.
fn red(p: Vec2) -> Colour {
    mix([172, 122, 92], [142, 102, 84], 0.5 + 0.6 * slow(p, 0.11))
}

/// A wall from one place to another, standing on whatever's there.
fn wall(s: &mut Site, c: Colour, [a, b]: [Vec2; 2], thick: f32, [lo, hi]: [f32; 2]) {
    let along = b - a;
    let yaw = along.y.atan2(along.x);
    let long = along.length();
    s.placed(0.5 * (a + b), yaw, |s| {
        s.block(c, [0., 0., long, thick], lo, hi);
    });
}

/// A camel. It's got one hump and it isn't happy about it.
pub(in crate::world) fn camel(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    let b = Beast {
        coat: [196, 156, 106],
        size: [2., 2., 0.6],
        horns: 0.,
    };
    beast(s, b, p, turn, lo);
    s.post(
        [182, 142, 94],
        p,
        &[(0.5, lo + 1.5), (0.34, lo + 2.2), (0., lo + 2.5)],
        7,
    );
}

/// A small boat with one big sail.
pub(in crate::world) fn dhow(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    s.placed(p, turn, |s| {
        let side = [(-5., 1.), (3.4, 1.4), (6., 0.), (3.4, -1.4), (-5., -1.)];
        s.polygon(OAK, &side.map(Vec2::from), lo - 0.6, lo + 1.1);
        let top = Vec3::new(0.6, lo + 8.6, 0.);
        s.rod(OAK, Vec3::new(0.6, lo, 0.), top, 0.12);
        for i in 0..5 {
            let t = i as f32;
            s.block(
                [236, 226, 202],
                [-1.6 + 0.36 * t, 0., 5. - 0.9 * t, 0.1],
                lo + 2. + 1.25 * t,
                lo + 3.25 + 1.25 * t,
            );
        }
        folk(s, &[(-3.6, 0.), (3., 0.)], lo + 1.1);
    });
}

/// A ring of points, a bit out of true.
fn round(at: Vec2, half: [f32; 2], n: usize) -> Vec<Vec2> {
    (0..n)
        .map(|i| {
            let a = TAU * (i as f32 + 0.3) / n as f32;
            at + Vec2::from_angle(a) * Vec2::from(half) * (0.95 + 0.1 * odd(i + n))
        })
        .collect()
}
