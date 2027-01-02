//! Yemen builds up. If there's a rock, they put a house on it, and if there's a house they put a house on that.
use super::decapolis::{bits, crowd, flat, rooms};
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LOW, beast, bush, camel, cow, ease, ground, mix, odd, slow, tone,
};

mod stone;
mod towers;
mod wild;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "lifta" => stone::lifta(s),
        "ein-kerem" => stone::ein_kerem(s),
        "qarnawu" => stone::qarnawu(s),
        "zafar" => stone::zafar(s),
        "thula" => towers::thula(s),
        "al-hajjarah" => towers::hajjarah(s),
        "amiriya-madrasa" => towers::amiriya(s),
        "kawkaban" => towers::kawkaban(s),
        "haid-al-jazil" => towers::haid(s),
        "jabal-bura" => wild::bura(s),
        "hawf" => wild::hawf(s),
        "jabal-iraf" => wild::iraf(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A goat with opinions.
const GOAT: Beast = Beast {
    coat: [66, 58, 54],
    size: [0.9, 0.62, 0.34],
    horns: 0.3,
};

/// A donkey with a job.
const DONKEY: Beast = Beast {
    coat: [146, 126, 106],
    size: [1.3, 1., 0.5],
    horns: 0.,
};

pub(super) const LIME: Colour = [240, 234, 220];

/// How high the land is out at the edge, where it's rolled under like a pie. `y` is how high it'd like to be.
pub(super) fn tuck(p: Vec2, half: [f32; 2], y: f32) -> f32 {
    let k = 1. - ease(0.78, 0.98, (p / Vec2::from(half)).length());
    LOW * (2. * k - 1.) + k * (y - LOW)
}

/// If it's on the land. Past that there's only the edge, and things fall off.
pub(super) fn on(p: Vec2, half: [f32; 2]) -> bool {
    (p / Vec2::from(half)).length() < 0.79
}

/// A Yemeni house: one room wide and all the other rooms on top. The windows have got a half-moon over them, and the
/// half-moon's coloured glass, so the floor inside's got a picnic on. `floors` high from `lo`.
pub(super) fn tall(
    s: &mut Site,
    c: Colour,
    p: Vec2,
    turn: f32,
    [l, w]: [f32; 2],
    [lo, floors]: [f32; 2],
) {
    s.placed(p, turn, |s| {
        let n = floors as usize;
        let h = 3.3;
        let lean = |f: f32| 1. - 0.018 * f;
        s.taper(
            c,
            [0., 0., l, w],
            lo - 7.,
            lo + h * floors,
            [lean(floors) * l, lean(floors) * w],
        );
        if !s.near() {
            return;
        }
        s.block(
            tone(c, -14),
            [0., 0., 0.8 * l, 0.8 * w],
            lo + h * floors - 0.1,
            lo + h * floors + 0.3,
        );
        for side in 0..4 {
            let (half, deep) = if side % 2 == 0 {
                (0.5 * l, 0.5 * w)
            } else {
                (0.5 * w, 0.5 * l)
            };
            s.placed(Vec2::ZERO, 0.5 * PI * side as f32, |s| {
                for f in 1..n {
                    let (y, k) = (lo + h * f as f32, lean(f as f32));
                    let z = k * deep + 0.06;
                    s.patch(
                        LIME,
                        Vec3::new(0., y, z),
                        Vec2::Y,
                        [-k * half, k * half],
                        [0., 0.28],
                    );
                    for x in [-0.45, 0.45] {
                        let at = Vec3::new(x * half * k, y + 0.8, z + 0.01);
                        s.patch(LIME, at, Vec2::Y, [-0.75, 0.75], [-0.1, 2.1]);
                        if s.full() {
                            let at = at + Vec3::new(0., 0., 0.06);
                            s.patch(SHADE, at, Vec2::Y, [-0.45, 0.45], [0., 1.1]);
                            let glass: [Colour; 3] =
                                [[206, 92, 72], [86, 146, 176], [226, 176, 82]];
                            s.patch(
                                glass[(f + side) % 3],
                                at,
                                Vec2::Y,
                                [-0.45, 0.45],
                                [1.3, 1.85],
                            );
                        }
                    }
                }
                if side == 0 {
                    s.light(
                        SHADE,
                        Vec3::new(0., lo, deep + 0.05),
                        Vec2::Y,
                        [1.3, 2.3],
                        true,
                    );
                }
            });
        }
    });
}
