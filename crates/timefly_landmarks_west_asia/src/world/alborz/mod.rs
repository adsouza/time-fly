//! Iran, the third lot. There's a wall that was called a snake, and a village where your roof's somebody's pavement.
use super::decapolis::{crowd, flat, rooms};
use super::qamariya::on;
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LOW, beast, bush, camel, canoe, dhow, ease, ground, mix, odd, palm, slow,
    tone,
};

mod houses;
mod rocks;
mod walls;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "gorgan-wall" => walls::gorgan(s),
        "izadkhast" => walls::izadkhast(s),
        "narin-castle" => walls::narin(s),
        "tarikhaneh" => walls::tarikhaneh(s),
        "masuleh" => houses::masuleh(s),
        "abyaneh" => houses::abyaneh(s),
        "borujerdi-house" => houses::borujerdi(s),
        "ramsar-palace" => houses::ramsar(s),
        "taq-e-bostan" => rocks::bostan(s),
        "pol-e-dokhtar" => rocks::dokhtar(s),
        "kul-e-farah" => rocks::farah(s),
        "siraf" => rocks::siraf(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const BRICK: Colour = [206, 170, 126];
const MUD: Colour = [202, 168, 126];
const SKY: Colour = [66, 162, 172];

/// Dust again. I think it's following me.
fn dust(p: Vec2) -> Colour {
    mix([216, 190, 152], [194, 164, 126], 0.5 + 0.9 * slow(p, 0.05))
}

/// A wall of arches from `a` to `b`, looking left as you go along.
fn arcade(s: &mut Site, c: Colour, a: Vec2, b: Vec2, [lo, h]: [f32; 2], n: usize) {
    let d = b - a;
    s.placed(0.5 * (a + b), d.y.atan2(d.x), |s| {
        let l = d.length();
        s.block(c, [0., -1.5, l, 3.], lo - 1., lo + h);
        for i in 0..if s.near() { n } else { 0 } {
            let u = l * ((i as f32 + 0.5) / n as f32 - 0.5);
            s.light(
                tone(c, -58),
                Vec3::new(u, lo, 0.05),
                Vec2::Y,
                [0.66 * l / n as f32, 0.74 * h],
                true,
            );
        }
    });
}

/// Windows, in a row, on the front of something.
fn panes(
    s: &mut Site,
    c: Colour,
    [x0, x1]: [f32; 2],
    [y, z]: [f32; 2],
    [w, h]: [f32; 2],
    n: usize,
) {
    for i in 0..if s.near() { n } else { 0 } {
        let x = x0 + (x1 - x0) * (i as f32 + 0.5) / n as f32;
        s.patch(
            c,
            Vec3::new(x, y, z + 0.06),
            Vec2::Y,
            [-0.5 * w, 0.5 * w],
            [0., h],
        );
    }
}
