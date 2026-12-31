//! China's cave temples and holy mountains: painted caves in a desert cliff, Buddhas as tall as
//! houses, the oldest halls and pagodas still standing, a tower that measured the year, and a
//! weir that has watered a plain since before there was an emperor. Then its palaces and tombs,
//! from a cave with the ash of the first fires to a pagoda with moving stairs. Its old towns are in
//! `south`.
use super::greek::TIMBER;
use super::greek::order::spread;
use super::*;
pub(super) use timefly_landmarks_kit::world::east_asia::Look;
pub(super) use timefly_landmarks_kit::world::rain_forest::eased;

mod baoding;
mod colossus;
mod forest;
mod general;
mod halls;
mod leifeng;
mod liangzhu;
mod longmen;
mod misty;
mod mogao;
mod peking_man;
mod putuo;
mod south;
mod summit;
mod tower;
mod xanadu;
mod xixia;
mod yinxu;
mod yungang;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "mogao-cave-96" => mogao::cliff(s),
        "longmen-fengxian" => longmen::shrine(s),
        "yungang-cave-20" => yungang::cliff(s),
        "baoding-buddha-bend" => baoding::bend(s),
        "tayuan-white-pagoda" => halls::white_pagoda(s),
        "foguang-east-hall" => halls::foguang(s),
        "wudang-golden-hall" => summit::golden_hall(s),
        "taishan-south-gate" => summit::south_gate(s),
        "songyue-pagoda" => tower::songyue(s),
        "gaocheng-observatory" => tower::observatory(s),
        "shaolin-pagoda-forest" => forest::pagodas(s),
        "putuo-zongcheng" => putuo::red_platform(s),
        "yinxu-palace" => yinxu::palace(s),
        "liangzhu-palace-hill" => liangzhu::palace_hill(s),
        "xanadu-muqing-pavilion" => xanadu::pavilion(s),
        "western-xia-tomb-3" => xixia::tomb(s),
        "tomb-of-the-general" => general::tomb(s),
        "peking-man-cave" => peking_man::dragon_bone_hill(s),
        "leifeng-pagoda" => leifeng::pagoda(s),
        _ => misty::build(s, id).or_else(|| south::build(s, id))?,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const RED: Colour = [152, 58, 44];
const OCHRE: Colour = [186, 104, 78];
const LIME: Colour = [226, 218, 200];
const GREY_TILE: Colour = [96, 98, 96];
const GREY_BRICK: Colour = [138, 134, 126];
const GRANITE: Colour = [166, 160, 148];
const SHADE: Colour = [52, 44, 40];
const GILDED: Colour = [218, 176, 78];
const PINE: Colour = [62, 88, 60];
const BARK: Colour = [96, 78, 60];
/// The top of the ground each model lays, clear of the pad it stands on.
const LOW: f32 = 0.66;

/// The painted halls most temples have had since the Ming.
const TEMPLE: Look = Look {
    post: RED,
    wall: OCHRE,
    tile: GREY_TILE,
};

impl Site<'_> {
    /// Eaves round the front (`+z`) and both ends of a storey that stands against a cliff:
    /// `[half its width, its back, its front]`, reaching `out` from its walls, `rise` high.
    fn cliff_eaves(
        &mut self,
        c: Colour,
        [w, back, front]: [f32; 3],
        y: f32,
        [out, rise]: [f32; 2],
    ) {
        let n = self.steps(8, 4, 2);
        let line = |t: f32, up: f32| {
            // Along one end, the front and the other end.
            let (a, b) = (w + out * (1. - up), front + out * (1. - up));
            let q = match t {
                t if t < 1. => Vec2::new(-a, back + (b - back) * t),
                t if t <= 2. => Vec2::new(-a + 2. * a * (t - 1.), b),
                t => Vec2::new(a, b + (back - b) * (t - 2.)),
            };
            let corner = (1. - (t - 1.).abs().min((t - 2.).abs()) * 3.).max(0.);
            point(q, y + rise * up + 0.5 * out * corner.powi(2) * (1. - up))
        };
        self.with_finish(Finish::RoofTile, |s| {
            for i in 0..3 * n {
                let [a, b] = [i, i + 1].map(|k| k as f32 / n as f32);
                let quad = [line(a, 0.), line(b, 0.), line(b, 1.), line(a, 1.)];
                let mid = 0.5 * (quad[0] + quad[1]);
                let away = Vec3::new(mid.x, 0., (mid.z - front).max(0.) * 9.).normalize_or_zero();
                for t in [[0, 1, 2], [0, 2, 3]] {
                    let t = t.map(|k: usize| quad[k]);
                    face(s.m.part(c), &t, away + Vec3::Y);
                    face(
                        s.m.part(SHADE),
                        &t.map(|p| p - Vec3::Y * 0.12),
                        -away - Vec3::Y,
                    );
                }
            }
        });
        let mid = y + 0.5 * rise;
        let span = 2. * (w + out);
        self.m.collide(
            Vec3::new(0., mid, front + 0.5 * out),
            Vec3::new(span, rise, out),
        );
        for side in [-1., 1.] {
            let at = Vec3::new(side * (w + 0.5 * out), mid, 0.5 * (back + front));
            self.m.collide(at, Vec3::new(out, rise, front - back));
        }
    }

    /// The skin of a carved `shape` between `lo` and `hi`, coloured by `paint` from where each
    /// facet is and which way it looks.
    fn sculpted(
        &mut self,
        shape: impl Fn(Vec3) -> f32,
        [lo, hi]: [Vec3; 2],
        cell: f32,
        paint: impl Fn(Vec3, Vec3) -> Colour,
    ) {
        let skin = crate::sculpt::surface(&shape, lo, hi, cell);
        for t in &skin.triangles {
            let t = t.map(|i| skin.points[i]);
            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
            let c = paint((t[0] + t[1] + t[2]) / 3., n);
            self.m.smooth_part(c).add(&t, &[[0, 1, 2]]);
        }
    }
}
