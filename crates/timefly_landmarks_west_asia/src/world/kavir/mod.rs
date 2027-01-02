//! Iran, the fourth lot. There's a tree that's older than the alphabet, and a gate that looks like it's about to fly off.
use super::decapolis::{crowd, flat};
use super::qamariya::on;
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LOW, beast, bush, camel, dhow, ease, ground, mix, odd, palm, slow, tone,
};

mod city;
mod coast;
mod old;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "karim-khan-arg" => old::arg(s),
        "ferdowsi-tomb" => old::ferdowsi(s),
        "zuzan-mosque" => old::zuzan(s),
        "vank-cathedral" => old::vank(s),
        "azadi-tower" => city::azadi(s),
        "tehran-university" => city::university(s),
        "valiasr-street" => city::valiasr(s),
        "laft" => coast::laft(s),
        "kong-port" => coast::kong(s),
        "touran" => coast::touran(s),
        "chega-sofla" => coast::chega(s),
        "abarkuh-cypress" => coast::cypress(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const MUD: Colour = [202, 168, 126];

/// Dust again. I think it's following me.
fn dust(p: Vec2) -> Colour {
    mix([216, 190, 152], [194, 164, 126], 0.5 + 0.9 * slow(p, 0.05))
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

/// A plane tree. They're very tall and they've got patchy trousers.
fn plane(s: &mut Site, p: Vec2, y: f32, h: f32, k: usize) {
    s.post(
        [186, 176, 152],
        p,
        &[(0.5, y - 0.4), (0.34, y + 0.55 * h)],
        s.steps(7, 5, 3),
    );
    let green: Colour = [[98, 142, 66], [112, 152, 72], [88, 130, 62]][k % 3];
    s.boulder(green, p, y + 0.42 * h, 0.27 * h);
    if s.near() {
        let a = 2.4 * k as f32;
        s.boulder(
            tone(green, 9),
            p + 0.16 * h * Vec2::from_angle(a),
            y + 0.62 * h,
            0.19 * h,
        );
        s.boulder(
            tone(green, -7),
            p - 0.15 * h * Vec2::from_angle(a),
            y + 0.5 * h,
            0.2 * h,
        );
    }
}

/// A house with a wind tower on, and the door on the +z side.
fn badgir(s: &mut Site, c: Colour, p: Vec2, y: f32, h: f32, k: usize) {
    s.block(c, [p.x, p.y, 12., 11.], y - 3., y + h);
    s.block(tone(c, 10), [p.x, p.y, 12.4, 0.5], y + h - 0.1, y + h + 0.6);
    for u in [-3.6, 0., 3.6] {
        if s.near() {
            s.patch(
                [112, 82, 58],
                Vec3::new(p.x + u, y + 1., p.y + 5.56),
                Vec2::Y,
                [-0.6, 0.6],
                [0., 2.],
            );
        }
    }
    let t = h + 4.5 + 2. * odd(k + 3);
    let q = p + Vec2::new(-3.4 + 6.8 * odd(k), -2.4);
    s.block(tone(c, 7), [q.x, q.y, 3.4, 3.4], y + h - 0.2, y + t);
    s.block(tone(c, 14), [q.x, q.y, 3.9, 3.9], y + t - 0.1, y + t + 0.4);
    for k in [-1., 1.] {
        s.patch(
            SHADE,
            Vec3::new(q.x, y + t - 3., q.y + 1.76 * k),
            Vec2::Y * k,
            [-1.2, 1.2],
            [0., 2.5],
        );
        s.patch(
            SHADE,
            Vec3::new(q.x + 1.76 * k, y + t - 3., q.y),
            Vec2::X * k,
            [-1.2, 1.2],
            [0., 2.5],
        );
    }
}
