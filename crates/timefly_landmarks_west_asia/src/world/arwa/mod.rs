//! The other half of Yemen. There's a bridge, and a house on a stick of rock, and turtles.
use super::decapolis::{bits, crowd, flat, rooms};
use super::qamariya::{LIME, on, tall};
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    Beast, DARK as SHADE, LOW, OAK, beast, bush, camel, ease, ground, mix, odd, palm, slow, tone,
};

mod coast;
mod high;
mod towns;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "qana-port" => coast::qana(s),
        "sharma-beach" => coast::sharma(s),
        "hudaydah-houses" => coast::hudaydah(s),
        "mokha" => coast::mokha(s),
        "shaharah-bridge" => high::shaharah(s),
        "dar-al-hajar" => high::dar(s),
        "wadi-hadramawt" => high::wadi(s),
        "baraqish" => high::baraqish(s),
        "jiblah" => towns::jiblah(s),
        "ashrafiya" => towns::ashrafiya(s),
        "saada" => towns::saada(s),
        "bayt-al-faqih" => towns::faqih(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const GOAT: Beast = Beast {
    coat: [66, 58, 54],
    size: [0.9, 0.62, 0.34],
    horns: 0.3,
};

const MUD: Colour = [206, 164, 118];
const STONE: Colour = [176, 156, 134];

/// Sand for a town to stand on.
fn dust(p: Vec2) -> Colour {
    mix([218, 188, 150], [198, 166, 128], 0.5 + 0.9 * slow(p, 0.05))
}

/// A minaret: a square foot, a long neck, a collar, and a hat. `lo` to the very tip is `h`.
fn minaret(s: &mut Site, c: Colour, p: Vec2, [lo, h]: [f32; 2], r: f32) {
    s.block(
        tone(c, -5),
        [p.x, p.y, 2.3 * r, 2.3 * r],
        lo - 1.,
        lo + 0.22 * h,
    );
    s.post(
        c,
        p,
        &[
            (r, lo + 0.2 * h),
            (0.86 * r, lo + 0.62 * h),
            (1.45 * r, lo + 0.66 * h),
            (1.45 * r, lo + 0.71 * h),
            (0.76 * r, lo + 0.72 * h),
            (0.7 * r, lo + 0.88 * h),
            (0.86 * r, lo + 0.9 * h),
            (0., lo + h),
        ],
        s.steps(12, 8, 6),
    );
    if s.near() {
        for k in 0..8 {
            let a = Vec2::from_angle(0.25 * PI * k as f32 + 0.2);
            for f in [0.32, 0.46] {
                let q = p + 0.97 * r * a;
                s.light(
                    SHADE,
                    Vec3::new(q.x, lo + f * h, q.y),
                    a,
                    [0.34 * r, 0.07 * h],
                    true,
                );
            }
        }
    }
}
