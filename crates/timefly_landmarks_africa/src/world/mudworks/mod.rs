//! Things made of mud, and a pink lake, and a bridge for looking at the tops of trees. Senegal, Ghana and Mali.
use super::coast::baobab;
use super::lofty::bush;
use super::oases::{DARK, WHITE, palm};
use super::*;
use super::{
    grassland::{
        LOW, OAK, THATCH,
        beasts::{Beast, beast, bird, croc, elephant},
        ease, hut, tent,
    },
    gulfs::camel,
    moons::{folk, odd, tone},
    rift::{canoe, cow, ground, mix, slow, thorn},
};

mod mosques;
mod rocks;
mod towns;
mod waters;

pub(super) const MUD: Colour = [196, 148, 106];
pub(super) const TIN: Colour = [176, 178, 178];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "lake-retba" => waters::retba(s),
        "rufisque" => towns::rufisque(s),
        "mole-park" => waters::mole(s),
        "tenzug" => rocks::tenzug(s),
        "navrongo-cathedral" => towns::navrongo(s),
        "larabanga-mosque" => mosques::larabanga(s),
        "kakum-walkway" => waters::kakum(s),
        "boucle-du-baoule" => waters::baoule(s),
        "es-souk" => rocks::essouk(s),
        "hamdullahi" => mosques::hamdullahi(s),
        "medine-fort" => towns::medine(s),
        "niono-mosque" => mosques::niono(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A house made of mud with a flat top and a bit of a wall round it. The door's at `+z`.
pub(super) fn mudhouse(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, h: f32) {
    s.taper(c, [x, z, l, w], lo - 0.8, lo + h, [0.97 * l, 0.97 * w]);
    s.block(
        tone(c, -16),
        [x, z, 0.9 * l, 0.88 * w],
        lo + h - 0.1,
        lo + h + 0.06,
    );
    for d in [-1., 1.] {
        s.block(
            c,
            [x, z + 0.465 * w * d, 0.97 * l, 0.3],
            lo + h - 0.1,
            lo + h + 0.5,
        );
        s.block(
            c,
            [x + 0.47 * l * d, z, 0.3, 0.93 * w],
            lo + h - 0.1,
            lo + h + 0.5,
        );
    }
    if s.near() {
        let z = z + 0.5 * w + 0.04;
        s.patch(
            DARK,
            Vec3::new(x + 0.14 * l, lo, z),
            Vec2::Y,
            [-0.45, 0.45],
            [0., 1.9_f32.min(h - 0.5)],
        );
        for k in 0..(l / 2.2) as usize {
            let u = x - 0.42 * l + 2.2 * k as f32;
            s.rod(
                OAK,
                Vec3::new(u, lo + h - 0.3, z - 0.3),
                Vec3::new(u, lo + h - 0.3, z + 0.4),
                0.06,
            );
        }
    }
}

/// A tower that's wider at the bottom, with sticks in. They're for climbing up when it needs patting.
pub(super) fn spike(s: &mut Site, c: Colour, p: Vec2, lo: f32, [w, top, h]: [f32; 3], rows: usize) {
    s.taper(c, [p.x, p.y, w, w], lo - 0.8, lo + h, [top, top]);
    s.taper(
        c,
        [p.x, p.y, 0.5 * top, 0.5 * top],
        lo + h - 0.1,
        lo + 1.16 * h,
        [0.1, 0.1],
    );
    if !s.near() {
        return;
    }
    for k in 0..rows {
        let t = (k as f32 + 0.7) / rows as f32;
        let y = lo + h * t * 0.96;
        let half = 0.5 * (w + (top - w) * t) + 0.5;
        for u in [-0.26, 0., 0.26] {
            let u = 2. * u * (half - 0.5);
            s.rod(
                OAK,
                Vec3::new(p.x + u, y, p.y - half),
                Vec3::new(p.x + u, y, p.y + half),
                0.07,
            );
            s.rod(
                OAK,
                Vec3::new(p.x - half, y, p.y + u),
                Vec3::new(p.x + half, y, p.y + u),
                0.07,
            );
        }
    }
}

/// A wall with thin towers stood against it, `n` of them, and a point on each. It goes from `a` to `b`.
pub(super) fn ribbed(s: &mut Site, c: Colour, [a, b]: [Vec2; 2], [lo, h]: [f32; 2], n: usize) {
    s.walling(c, [a, b], 0.9, [lo - 0.8, lo + h]);
    for k in 0..n {
        let p = a.lerp(b, (k as f32 + 0.5) / n as f32);
        s.taper(c, [p.x, p.y, 1.5, 1.5], lo - 0.8, lo + h + 0.3, [1., 1.]);
        s.taper(
            c,
            [p.x, p.y, 0.8, 0.8],
            lo + h + 0.2,
            lo + h + 1.5,
            [0.2, 0.2],
        );
    }
}
