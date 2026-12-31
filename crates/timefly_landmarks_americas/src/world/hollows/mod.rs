//! Places with an inside that nobody built, and the light over a bay that somebody did.
use super::andean::sash;
use super::antillas::TURF;
use super::spray::{odd, shore};
use super::virreinal::{LIME, OAK, PANE, folk, pane, tone};
use super::*;

mod carlsbad;
mod kettle;
mod lobster;
mod mammoth;
mod talampaya;

/// The top of any flat thing that lies on a pad, clear of the pad.
const LOW: f32 = 0.64;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "talampaya-canyon" => talampaya::canyon(s),
        "rabbitkettle-tufa-mound" => kettle::mound(s),
        "lobster-cove-head-lighthouse" => lobster::light(s),
        "carlsbad-natural-entrance" => carlsbad::entrance(s),
        "mammoth-cave-entrance" => mammoth::entrance(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A hill with a hole in it: grass that slopes up to `high` all round an opening `gap` across, which goes
/// down to `floor` and stays dark. Everything stands on `y`, the hill's foot.
struct Hill {
    half: [f32; 2],
    high: f32,
    gap: [f32; 2],
    grass: Colour,
    rock: Colour,
}

impl Hill {
    fn build(&self, s: &mut Site) {
        let n = s.steps(44, 28, 16);
        let on = |i: usize, half: [f32; 2]| {
            let a = TAU * i as f32 / n as f32;
            let k = 0.94 + 0.12 * odd(i % n + 30);
            Vec2::new(k * half[0] * a.cos(), k * half[1] * a.sin())
        };
        let grow = |k: f32| [0, 1].map(|q| self.gap[q] + k * (self.half[q] - self.gap[q]));
        // A way in at the front, `+x`, where the hill's low.
        let up = |i: usize, t: f32| {
            let a = TAU * i as f32 / n as f32;
            let front = a.cos().max(0.).powi(3);
            self.high * t * (1. - 0.62 * front)
        };
        for i in 0..n {
            let j = i + 1;
            for (a, b, ta, tb) in [
                (1., 0.55, 0., 0.66),
                (0.55, 0.16, 0.66, 1.),
                (0.16, 0., 1., 0.97),
            ] {
                let q = [
                    point(on(i, grow(a)), up(i, ta) - if ta == 0. { 1. } else { 0. }),
                    point(on(j, grow(a)), up(j, ta) - if ta == 0. { 1. } else { 0. }),
                    point(on(j, grow(b)), up(j, tb)),
                    point(on(i, grow(b)), up(i, tb)),
                ];
                face(
                    s.m.part(tone(self.grass, 6 * (i as i32 % 3) - 6)),
                    &q,
                    Vec3::Y,
                );
            }
            // Down the hole, a lighter bit and then a dark bit and then you can't tell.
            for (b, (ka, kb)) in [(1., 0.84), (0.84, 0.6), (0.6, 0.4)]
                .into_iter()
                .enumerate()
            {
                let y = |i: usize, k: usize| {
                    [0.97, 0.56, 0.24, 0.02][k] * up(i, 1.).max(0.3 * self.high)
                        + LOW * k as f32 / 3.
                };
                let q = [
                    point(ka * on(i, self.gap), y(i, b)),
                    point(ka * on(j, self.gap), y(j, b)),
                    point(kb * on(j, self.gap), y(j, b + 1)),
                    point(kb * on(i, self.gap), y(i, b + 1)),
                ];
                face(
                    s.m.part(tone(self.rock, -22 * b as i32)),
                    &q,
                    Vec3::Y - 0.4 * point(on(i, [1., 1.]), 0.),
                );
            }
        }
        let bottom: Vec<Vec2> = (0..n).map(|i| 0.42 * on(i, self.gap)).collect();
        s.polygon(DARK, &bottom, 0., LOW + 0.06);
    }
}

/// Bats, going out for the evening, from `from`, in a long ribbon that wobbles.
fn bats(s: &mut Site, from: Vec3, way: Vec3) {
    let n = s.steps(170, 60, 0);
    // The one at the front is there from any distance.
    for i in 0..=n {
        let t = i as f32 / n.max(1) as f32;
        let a = 10. * t;
        let p = from
            + way * t
            + Vec3::new(
                (3. + 7. * t) * a.sin(),
                4. * t * (1.3 * a).cos(),
                (3. + 9. * t) * a.cos(),
            )
            + 2.2 * Vec3::new(odd(i) - 0.5, odd(i + 500) - 0.5, odd(i + 900) - 0.5);
        let p = if i == n { from + way + 6. * Vec3::Y } else { p };
        let w = 0.4 + 0.3 * odd(i + 40);
        let part = s.m.part([44, 38, 40]);
        let v = Vec3::new(0.2, 0.15, w);
        let u = Vec3::new(0.2, 0.15, -w);
        let q = p + 0.35 * Vec3::X;
        face(part, &[p, p + u, q, p + v], Vec3::Y);
        face(part, &[p, p + v, q, p + u], Vec3::NEG_Y);
    }
}
