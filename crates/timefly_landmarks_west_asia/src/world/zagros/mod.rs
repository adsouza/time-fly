//! Iran, the second lot. It's kings in a cliff, and then it's mostly mountains showing off.
use super::decapolis::{bits, crowd, flat, rooms};
use super::qamariya::on;
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LOW, beast, bush, camel, ease, ground, mix, odd, palm, slow, thorn, tone,
};

mod brick;
mod rock;
mod wild;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "ganjali-khan" => brick::ganjali(s),
        "agha-bozorg" => brick::bozorg(s),
        "khayyam-tomb" => brick::khayyam(s),
        "tepe-sialk" => brick::sialk(s),
        "naqsh-e-rostam" => rock::rostam(s),
        "karaftu-caves" => rock::karaftu(s),
        "istakhr" => rock::istakhr(s),
        "kuh-e-khwaja" => rock::khwaja(s),
        "khabr" => wild::khabr(s),
        "stars-valley" => wild::stars(s),
        "sabalan" => wild::sabalan(s),
        "jashak-salt-dome" => wild::jashak(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const BRICK: Colour = [206, 170, 126];
const MUD: Colour = [200, 166, 124];
const SKY: Colour = [66, 162, 172];

/// Town dust, or desert dust. It's the same dust. It commutes.
fn dust(p: Vec2) -> Colour {
    mix([216, 190, 152], [194, 164, 126], 0.5 + 0.9 * slow(p, 0.05))
}

/// A tall front with one big arch in it.
fn iwan(
    s: &mut Site,
    c: Colour,
    p: Vec2,
    turn: f32,
    [w, h]: [f32; 2],
    lo: f32,
    tile: Option<Colour>,
) {
    s.placed(p, turn, |s| {
        s.block(c, [0., -1., w, 3.], lo - 1., lo + h);
        if let Some(t) = tile {
            s.light(
                t,
                Vec3::new(0., lo, 0.56),
                Vec2::Y,
                [0.84 * w, 0.92 * h],
                true,
            );
        }
        s.light(
            tone(c, -62),
            Vec3::new(0., lo, 0.64),
            Vec2::Y,
            [0.7 * w, 0.82 * h],
            true,
        );
        s.light(
            SHADE,
            Vec3::new(0., lo, 0.72),
            Vec2::Y,
            [0.2 * w, 0.3 * h],
            true,
        );
    });
}

/// A wall of arches from `a` to `b`. They look left as you walk, to see who you're with.
fn arcade(s: &mut Site, c: Colour, a: Vec2, b: Vec2, [lo, h]: [f32; 2], n: usize) {
    let d = b - a;
    s.placed(0.5 * (a + b), d.y.atan2(d.x), |s| {
        let l = d.length();
        s.block(c, [0., -2., l, 4.], lo - 1., lo + h);
        for i in 0..if s.near() { n } else { 0 } {
            let u = l * ((i as f32 + 0.5) / n as f32 - 0.5);
            s.light(
                tone(c, -58),
                Vec3::new(u, lo, 0.05),
                Vec2::Y,
                [0.68 * l / n as f32, 0.74 * h],
                true,
            );
        }
    });
}

/// Houses in a ring, minding their own business.
fn houses(s: &mut Site, n: usize, [r0, r1]: [f32; 2], half: [f32; 2], y: f32) {
    for i in 0..n {
        let p = Vec2::from_angle(TAU * i as f32 / n as f32) * (r0 + (r1 - r0) * odd(i));
        if !on(1.08 * p, half) {
            continue;
        }
        let c = tone(MUD, (i as i32 * 7) % 21 - 10);
        s.block(c, [p.x, p.y, 11., 10.], y - 1., y + 3.6 + odd(i + 3));
        for k in 0..2 {
            s.dome_on(
                tone(c, 8),
                [p.x - 2.6 + 5.2 * k as f32, p.y],
                y + 3.5 + odd(i + 3),
                2.5,
                1.7,
            );
        }
    }
}
