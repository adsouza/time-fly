//! The Emirates. They've got towers that catch the wind and forts that catch everybody else.
use super::decapolis::{bits, crowd, flat};
use super::magan::forts::{box_wall, drum};
use super::qamariya::on;
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LOW, OAK, THATCH, beast, bird, bush, camel, ease, ground, mix, odd, palm,
    slow, thorn, tone,
};

mod forts;
mod shores;
mod tombs;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "umm-an-nar-tombs" => tombs::umm(s),
        "shimal-tombs" => tombs::shimal(s),
        "ed-dur" => tombs::dur(s),
        "wadi-al-helo" => tombs::helo(s),
        "sir-bu-nair" => shores::nair(s),
        "abu-dhabi-sabkha" => shores::sabkha(s),
        "khor-dubai" => shores::dubai(s),
        "jazirat-al-hamra" => shores::hamra(s),
        "sharjah-fort" => forts::sharjah(s),
        "dibba-al-hisn" => forts::dibba(s),
        "al-bidya-mosque" => forts::bidya(s),
        "julfar" => forts::julfar(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const GOAT: Beast = Beast {
    coat: [92, 74, 62],
    size: [0.9, 0.62, 0.34],
    horns: 0.3,
};

/// Walls made out of coral. It was minding its own business in the sea.
const CORAL: Colour = [218, 196, 164];

/// Sand that's been sat on.
fn sand(p: Vec2) -> Colour {
    mix([224, 196, 154], [204, 172, 130], 0.5 + 0.9 * slow(p, 0.05))
}

/// A tower for catching the wind. It goes in at the top and down your neck, and that's how you have a cold house in a hot
/// place. `w` across, with its feet at `lo` and its top at `hi`.
fn barjeel(s: &mut Site, c: Colour, p: Vec2, w: f32, [lo, hi]: [f32; 2]) {
    let sill = hi - 5.2;
    s.block(c, [p.x, p.y, w, w], lo, sill);
    s.block(
        tone(SHADE, 12),
        [p.x, p.y, 0.5 * w, 0.5 * w],
        sill - 0.1,
        hi - 0.6,
    );
    for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        let k = 0.5 * w - 0.25;
        s.block(
            c,
            [p.x + k * a, p.y + k * b, 0.5, 0.5],
            sill - 0.1,
            hi - 0.6,
        );
    }
    s.block(
        tone(c, 8),
        [p.x, p.y, w + 0.3, w + 0.3],
        sill - 0.1,
        sill + 0.25,
    );
    s.block(tone(c, 8), [p.x, p.y, w + 0.3, w + 0.3], hi - 0.7, hi);
    if !s.near() {
        return;
    }
    for i in 0..4 {
        s.placed(p, 0.5 * PI * i as f32, |s| {
            for x in [-0.16, 0.16] {
                s.block(
                    tone(c, 4),
                    [x * w, 0.5 * w - 0.14, 0.2, 0.28],
                    sill,
                    hi - 0.6,
                );
            }
            // Sticks for the next time it wants plastering. They look like it's got whiskers.
            for y in [sill - 0.5, hi - 2.6] {
                for x in [-0.3, 0.3] {
                    s.block([126, 96, 70], [x * w, 0.5 * w + 0.35, 0.1, 0.9], y, y + 0.1);
                }
            }
        });
    }
}

/// A house with a yard in the middle, so you can be outside without going out. It's `l` by `w`, and the door's at +z.
pub(super) fn yard(
    s: &mut Site,
    c: Colour,
    p: Vec2,
    turn: f32,
    [l, w]: [f32; 2],
    [lo, h]: [f32; 2],
) {
    s.placed(p, turn, |s| {
        let t = 3.4;
        for k in [-0.5, 0.5] {
            s.block(c, [0., k * (w - t), l, t], lo - 1., lo + h);
            s.block(
                tone(c, 3),
                [k * (l - t), 0., t, w - 2. * t],
                lo - 1.,
                lo + 0.82 * h,
            );
            s.block(
                tone(c, 9),
                [0., k * (w - 0.3), l + 0.1, 0.3],
                lo + h - 0.1,
                lo + h + 0.6,
            );
        }
        s.block(
            tone(sand(p), 8),
            [0., 0., l - 2. * t, w - 2. * t],
            lo - 1.,
            lo + 0.1,
        );
        if !s.near() {
            return;
        }
        let z = 0.5 * w + 0.04;
        s.light(OAK, Vec3::new(0.12 * l, lo, z), Vec2::Y, [1.7, 2.6], false);
        for i in 0..(l / 3.2) as usize {
            let x = -0.42 * l + 3.2 * i as f32;
            if (x - 0.12 * l).abs() > 1.6 {
                s.light(SHADE, Vec3::new(x, lo + 1.3, z), Vec2::Y, [0.8, 1.2], true);
                if h > 5.5 {
                    s.light(SHADE, Vec3::new(x, lo + 4., z), Vec2::Y, [0.9, 1.6], true);
                }
            }
        }
    });
}

/// A house made of palm leaves. You can hear everything.
pub(super) fn areesh(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    s.placed(p, turn, |s| {
        s.block(THATCH, [0., 0., 6., 4.4], lo - 0.5, lo + 2.2);
        s.block(tone(THATCH, -18), [0., 0., 6.6, 5.], lo + 2.1, lo + 2.6);
        if s.near() {
            for i in 0..7 {
                s.block(
                    tone(THATCH, -24),
                    [-2.7 + 0.9 * i as f32, 2.24, 0.12, 0.1],
                    lo,
                    lo + 2.1,
                );
            }
            s.light(SHADE, Vec3::new(0.5, lo, 2.25), Vec2::Y, [1., 1.8], false);
        }
    });
}

/// A boat having a sit down.
pub(super) fn hull(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    s.placed(p, turn, |s| {
        s.taper(OAK, [0., 0., 5.4, 1.1], lo - 0.1, lo + 1.2, [7.6, 2.2]);
        s.block(tone(OAK, -20), [0., 0., 5.8, 1.5], lo + 1.1, lo + 1.24);
        for x in [-1.6, 0., 1.6] {
            s.block(tone(OAK, 24), [x, 0., 0.3, 2.], lo + 1.2, lo + 1.32);
        }
    });
}
