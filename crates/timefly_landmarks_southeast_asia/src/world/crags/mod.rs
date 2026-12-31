//! Rocks that stand up, and two that you can go inside. Nobody built any of these. Some people came and
//! looked, and one or two put up a ladder.
use super::moana::{LEAF, OAK, canoe, folk, odd, palm, shore, tone};
use super::*;

mod bungle;
mod deer_cave;
mod lena;
mod seongsan;
mod tsingy;
mod uluru;
mod under_river;

/// The top of any flat thing that lies on a pad, clear of the pad.
const LOW: f32 = 0.64;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "uluru" => uluru::rock(s),
        "bungle-bungle-domes" => bungle::domes(s),
        "lena-pillars" => lena::pillars(s),
        "puerto-princesa-river-mouth" => under_river::mouth(s),
        "mulu-deer-cave" => deer_cave::door(s),
        "seongsan-ilchulbong" => seongsan::crater(s),
        "grand-tsingy" => tsingy::needles(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Bats, going out for the evening, from `from`, in a long ribbon that wobbles.
fn bats(s: &mut Site, from: Vec3, way: Vec3) {
    let n = s.steps(150, 50, 0);
    // The one at the front is there from any distance.
    for i in 0..=n {
        let t = i as f32 / n.max(1) as f32;
        let a = 9. * t;
        let p = from
            + way * t
            + Vec3::new(
                9. * t * a.sin(),
                7. * t * (1.3 * a).cos(),
                12. * t * a.cos(),
            )
            + 3.4 * Vec3::new(odd(i) - 0.5, odd(i + 500) - 0.5, odd(i + 900) - 0.5);
        let p = if i == n { from + way + 6. * Vec3::Y } else { p };
        let w = 0.7 + 0.4 * odd(i + 40);
        let part = s.m.part([44, 38, 40]);
        let v = Vec3::new(0.3, 0.25, w);
        let u = Vec3::new(0.3, 0.25, -w);
        face(part, &[p, p + u, p + 0.5 * Vec3::X, p + v], Vec3::Y);
        face(part, &[p, p + v, p + 0.5 * Vec3::X, p + u], Vec3::NEG_Y);
    }
}

/// A cliff of limestone with the forest hanging off it: one lump, `half` across and `high`.
fn karst(s: &mut Site, p: Vec2, half: [f32; 2], high: f32, seed: usize) {
    const LIME: Colour = [176, 170, 156];
    let ring = |k: f32, n: usize| -> Vec<Vec2> {
        shore(half, k)
            .iter()
            .enumerate()
            .map(|(i, p)| *p * (0.92 + 0.14 * odd(i + n + seed)))
            .collect()
    };
    s.placed(p, 0., |s| {
        s.crag(
            &[tone(LEAF, -6), LIME, tone(LIME, -16), LIME, tone(LEAF, 8)],
            &[
                (ring(1.1, 0), -3.),
                (ring(1., 9), 0.12 * high),
                (ring(0.94, 18), 0.44 * high),
                (ring(0.86, 27), 0.78 * high),
                (ring(0.56, 36), high),
            ],
            0.24 * half[0].min(half[1]),
            0.04,
        );
        for i in 0..s.steps(26, 15, 7) {
            let a = TAU * odd(i + seed);
            let k = 0.62 * odd(i + seed + 60).sqrt();
            let q = Vec2::new(half[0] * k * a.cos(), half[1] * k * a.sin());
            s.boulder(
                tone(LEAF, 10 * (i as i32 % 3) - 8),
                q,
                high - 0.05 * high * odd(i),
                (0.07 + 0.05 * odd(i + 80)) * high.min(90.),
            );
        }
    });
}
