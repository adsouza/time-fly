//! Gabon's beach, and Namibia, and Botswana. There's a plant that's only got two leaves and it's had them for a thousand years.
use std::f32::consts::FRAC_PI_2;

use super::congo::forest;
use super::lofty::{bush, wood};
use super::mudworks::TIN;
use super::oases::{DARK, WHITE};
use super::*;
use super::{
    grassland::{
        LOW, OAK, THATCH,
        beasts::{Beast, LION, WILDEBEEST, beast, bird, elephant, hippo},
        ease, hut,
    },
    moons::{folk, odd, tone},
    pylons::deserts::giraffe,
    rift::{cow, ground, mix, slow, thorn},
};

mod drinks;
mod homes;
mod leaves;
mod shores;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "loango-beach" => shores::loango(s),
        "mercury-island" => shores::mercury(s),
        "brandberg-white-lady" => homes::brandberg(s),
        "fish-river-canyon-view" => leaves::lookout(s),
        "welwitschia-plains" => leaves::welwitschia(s),
        "succulent-karoo" => leaves::karoo(s),
        "okaukuejo-waterhole" => drinks::okaukuejo(s),
        "deception-valley" => drinks::deception(s),
        "linyanti" => drinks::linyanti(s),
        "nyae-nyae" => homes::nyae(s),
        "toutswemogala" => homes::toutswe(s),
        "gcwihaba-caves" => homes::gcwihaba(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const GEMSBOK: Beast = Beast {
    coat: [172, 152, 132],
    size: [1.8, 1.2, 0.5],
    horns: 1.,
};

const SPRINGBOK: Beast = Beast {
    coat: [206, 152, 96],
    size: [1.2, 0.8, 0.36],
    horns: 0.3,
};

/// A zebra. It's a horse that couldn't decide.
fn zebra(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    let b = Beast {
        coat: [236, 232, 222],
        size: [1.9, 1.25, 0.56],
        horns: 0.,
    };
    beast(s, b, p, turn, lo);
    if s.near() {
        s.placed(p, turn, |s| {
            for x in [-0.72, -0.36, 0., 0.36, 0.72] {
                s.block(DARK, [x, 0., 0.15, 0.6], lo + 0.6, lo + 1.28);
            }
            s.block(DARK, [1.5, 0., 0.12, 0.3], lo + 1.1, lo + 1.5);
        });
    }
}

/// Grass the colour of a lion, so that's handy for the lions.
fn gold(p: Vec2) -> Colour {
    mix([206, 184, 116], [176, 164, 98], 0.5 + 0.8 * slow(p, 0.05))
}

/// A tree like a candlestick. They keep water in the trunk and don't mention it.
fn quiver(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let bark: Colour = [206, 176, 124];
    let n = s.steps(8, 6, 5);
    s.post(
        bark,
        p,
        &[(0.09 * h, lo - 0.3), (0.05 * h, lo + 0.55 * h)],
        n,
    );
    for i in 0..6 {
        let v = Vec2::from_angle(TAU * i as f32 / 6. + p.x);
        let (a, b) = (p + 0.02 * h * v, p + 0.26 * h * v);
        let y = lo + (0.8 + 0.05 * (i % 2) as f32) * h;
        s.rod(
            bark,
            Vec3::new(a.x, lo + 0.5 * h, a.y),
            Vec3::new(b.x, y, b.y),
            0.02 * h,
        );
        s.post(
            [132, 152, 124],
            b,
            &[
                (0.03 * h, y - 0.03 * h),
                (0.13 * h, y + 0.05 * h),
                (0., y + 0.13 * h),
            ],
            n,
        );
    }
    s.post(
        [132, 152, 124],
        p,
        &[
            (0.04 * h, lo + 0.54 * h),
            (0.12 * h, lo + 0.86 * h),
            (0., lo + h),
        ],
        n,
    );
}
