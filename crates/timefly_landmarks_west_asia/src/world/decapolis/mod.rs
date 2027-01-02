//! Ten towns that all had columns, because the one next door did. And some castles in the desert, for going on holiday in.
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LOW, OAK, beast, bird, bush, camel, ease, folk, ground, mix, odd, palm,
    slow, tent, thorn, tone,
};

pub(crate) mod columns;
mod forts;
mod gorges;
mod towns;

/// Pale stone that's been in the sun a long time.
pub(crate) const HONEY: Colour = [214, 192, 152];
/// Black stone that used to be lava.
pub(crate) const BASALT: Colour = [82, 78, 80];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "jerash-oval-forum" => towns::jerash(s),
        "gadara" => towns::gadara(s),
        "pella-decapolis" => towns::pella(s),
        "abila" => towns::abila(s),
        "qasr-al-mushatta" => forts::mushatta(s),
        "al-qastal" => forts::qastal(s),
        "qasr-bshir" => forts::bshir(s),
        "shobak-castle" => forts::shobak(s),
        "lots-cave" => gorges::lot(s),
        "dana" => gorges::dana(s),
        "mujib-gorge" => gorges::mujib(s),
        "azraq-wetland" => gorges::azraq(s),
        "jordan-harra" => gorges::harra(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Ground that's flat in the middle and goes down at the edges.
pub(crate) fn flat(s: &mut Site, half: [f32; 2], y: f32, tint: impl Fn(Vec2) -> Colour) {
    let [a, b] = half;
    let high = move |p: Vec2| {
        LOW + y * ease(a - 4., a - 32., p.x.abs()) * ease(b - 4., b - 30., p.y.abs())
    };
    ground(s, half, [64, 56], high, |p, _, _| tint(p));
}

/// Dry ground, and where it's rained a bit there's grass.
pub(crate) fn steppe(p: Vec2) -> Colour {
    let sand = mix([216, 192, 150], [188, 162, 122], 0.5 + 0.8 * slow(p, 0.045));
    mix(sand, [156, 158, 100], ease(0.55, 0.95, 0.5 + slow(p, 0.03)))
}

/// Some people in a rectangle.
pub(crate) fn crowd(s: &mut Site, n: usize, [x, z, l, w]: [f32; 4], y: f32) {
    let all: Vec<_> = (0..n)
        .map(|i| (x + l * (odd(i + 7) - 0.5), z + w * (odd(i + 57) - 0.5)))
        .collect();
    folk(s, &all, y);
}

/// Stones that fell off something.
pub(crate) fn bits(s: &mut Site, c: Colour, n: usize, [x, z, l, w]: [f32; 4], y: f32) {
    for i in 0..s.steps(n, n / 2, 0) {
        let p = Vec2::new(x + l * (odd(i + 17) - 0.5), z + w * (odd(i + 87) - 0.5));
        let tint = tone(c, (16. * odd(i)) as i32 - 10);
        s.block(
            tint,
            [p.x, p.y, 0.8 + odd(i), 0.7 + 0.6 * odd(i + 3)],
            y - 0.3,
            y + 0.58 + 0.5 * odd(i + 5),
        );
    }
}

/// A long flat thing from `a` to `b`, `w` wide. It can go any way it likes.
pub(crate) fn span(s: &mut Site, c: Colour, w: f32, [a, b]: [Vec2; 2], [lo, hi]: [f32; 2]) {
    let way = b - a;
    s.placed(0.5 * (a + b), way.to_angle(), |s| {
        s.block(c, [0., 0., way.length() + 0.1, w], lo, hi)
    });
}

/// Four walls of a room that hasn't got all of its walls.
pub(crate) fn rooms(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, mean: f32) {
    let t = 1.1;
    for k in [-0.5, 0.5] {
        s.broken(c, [x, z + k * (w - t), l, t], lo, mean);
        s.broken(c, [x + k * (l - t), z, t, w - 2. * t], lo, mean);
    }
}
