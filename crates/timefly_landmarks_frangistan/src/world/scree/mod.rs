//! Up, and in. Half of these are the tops of things and the other half's their insides. A railway in a
//! mountain, three fingers, a waterfall with a wall round it, a hole the sun looks through, four caves, a
//! hut, some reindeer, and seven men who should have looked where they were going.
use super::azulejo::aloft;
use super::castile::climb;
use super::france::fronts::tone;
use super::france::{DARK, OAK, TURF};
use super::klint::sheep;
use super::lowlands::tree;
use super::portico::{POND, WHITE, along, odd};
use super::sund::folk;
use super::*;

mod insides;
mod tops;

const SNOW: Colour = [244, 246, 250];
const ROCK: Colour = [132, 130, 126];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "jungfraujoch-sphinx" => tops::joch(s),
        "tre-cime-di-lavaredo" => tops::cime(s),
        "gavarnie-falls" => tops::gavarnie(s),
        "martinsloch" => tops::martin(s),
        "manpupuner" => tops::seven(s),
        "skocjan-cerkvenik-bridge" => insides::skocjan(s),
        "baradla-cave" => insides::baradla(s),
        "vjetrenica-cave" => insides::wind(s),
        "tana-del-re-tiberio" => insides::tiberio(s),
        "madriu-orri" => insides::madriu(s),
        "laponia-reindeer" => insides::laponia(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A pointy mountain standing on `p`: `r` across the bottom, `h` tall, with `n` corners and a wobble.
fn crag(s: &mut Site, c: Colour, p: Vec2, [r, h]: [f32; 2], lo: f32, i: usize) {
    let n = s.steps(9, 7, 5);
    let line = [(1., 0.), (0.9, 0.22), (0.7, 0.5), (0.42, 0.78), (0.05, 1.)];
    for k in 0..4 {
        let [a, b] = [line[k], line[k + 1]];
        let turn = 0.4 * odd(i + k);
        s.placed(p, turn, |s| {
            s.post(
                tone(c, 7 * (k % 2) as i32 - 3),
                Vec2::ZERO,
                &[(r * a.0, lo + h * a.1), (r * b.0, lo + h * b.1)],
                n,
            )
        });
    }
}

/// A reindeer. They've both got horns, him and her, and hers stay on longer.
fn deer(s: &mut Site, p: Vec2, y: f32, i: usize) {
    let c = tone([152, 134, 116], (40. * odd(i)) as i32 - 14);
    let v = Vec2::from_angle(TAU * odd(i + 33));
    let q = |a: f32, b: f32| p + a * v + b * v.perp();
    s.beam(
        c,
        point(q(-0.6, 0.), y + 1.),
        point(q(0.5, 0.), y + 1.05),
        0.3,
    );
    s.beam(
        [226, 220, 208],
        point(q(0.5, 0.), y + 1.1),
        point(q(0.95, 0.), y + 1.4),
        0.17,
    );
    s.beam(
        c,
        point(q(0.9, 0.), y + 1.4),
        point(q(1.3, 0.), y + 1.3),
        0.11,
    );
    for (a, b) in [(-0.55, -0.16), (-0.55, 0.16), (0.45, -0.16), (0.45, 0.16)] {
        s.rod(c, point(q(a, b), y), point(q(a, b), y + 0.9), 0.05);
    }
    if s.near() {
        for e in [-1., 1.] {
            s.rod(
                [112, 92, 76],
                point(q(0.95, 0.06 * e), y + 1.5),
                point(q(0.6, 0.3 * e), y + 2.),
                0.025,
            );
            s.rod(
                [112, 92, 76],
                point(q(0.6, 0.3 * e), y + 2.),
                point(q(0.95, 0.42 * e), y + 2.4),
                0.025,
            );
        }
    }
}
