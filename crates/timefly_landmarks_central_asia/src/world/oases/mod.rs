//! The oases of the Silk Road, from the Caspian to the Pamirs: minarets and domes in turquoise,
//! forts and towns of mud, a caravanserai on the steppe, a mosque cut into a rock, and a market
//! under a dome of concrete.
use super::greek::order::spread;
use super::greek::{EARTH, RUBBLE, TIMBER};
use super::masonry::{
    BUFF, COBALT, CREAM, FIRED, FLAGS, Iwan, LOW, NIGHT, TURQUOISE, WORN, facing,
};
use super::persia::PLASTER;
use super::*;

mod bukhara;
mod chorsu;
mod hulbuk;
mod jam;
mod kesh;
mod merv;
mod nisa;
mod osh;
mod rabat;
mod sarazm;
mod shakpak;
mod urgench;
mod yasawi;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "po-i-kalyan" => bukhara::square(s),
        "ak-saray" => kesh::gate(s),
        "sultan-sanjar-mausoleum" => merv::tomb(s),
        "kutlug-timur-minaret" => urgench::minaret(s),
        "old-nisa" => nisa::halls(s),
        "yasawi-mausoleum" => yasawi::tomb(s),
        "rabat-i-malik" => rabat::inn(s),
        "sarazm" => sarazm::town(s),
        "hulbuk-palace" => hulbuk::citadel(s),
        "minaret-of-jam" => jam::minaret(s),
        "sulaiman-too" => osh::rock_house(s),
        "shakpak-ata" => shakpak::mosque(s),
        "chorsu-bazaar" => chorsu::market(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// The ground of the oases, and the mud their walls were made of.
const LOESS: Colour = [178, 152, 112];
const ADOBE: Colour = [186, 156, 112];
const SOOT: Colour = [122, 98, 76];

/// What is left of a wall over `[x, z, l, w]`: lumps of mud between `low` and `high`, rounded by
/// the rain.
fn stub(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], [low, high]: [f32; 2], seed: usize) {
    let long = l.max(w);
    let n = ((long / 5.) as usize).clamp(1, s.steps(9, 5, 2));
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32 - 0.5;
        let h = low + (high - low) * spread(seed * 13 + i * 7);
        let at = if l > w {
            [x + l * t, z, l / n as f32 + 0.05, w]
        } else {
            [x, z + w * t, l, w / n as f32 + 0.05]
        };
        s.taper(c, at, 0., h, [0.94 * at[2], 0.94 * at[3]]);
    }
}

/// The four walls of a room, `t` thick, worn down to stubs.
fn worn_room(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], t: f32, h: [f32; 2], seed: usize) {
    for (i, side) in [-1., 1.].into_iter().enumerate() {
        let across = [x, z + side * 0.5 * (w - t), l, t];
        let along = [x + side * 0.5 * (l - t), z, t, w - 2. * t];
        stub(s, c, across, h, seed + i);
        stub(s, c, along, h, seed + i + 2);
    }
}

/// A lozenge of tiles, `size` across and up, with a smaller one of `inner` in it, on a wall that
/// looks along `out`.
fn lozenge(s: &mut Site, [c, inner]: [Colour; 2], at: Vec3, out: Vec2, size: Vec2) {
    let shape =
        |k: f32| [[0., -0.5], [0.5, 0.], [0., 0.5], [-0.5, 0.]].map(|p| Vec2::from(p) * k * size);
    s.relief(c, at, out, &shape(1.), 0.1);
    s.relief(inner, at, out, &shape(0.5), 0.18);
}

/// Bands of patterned brick round a round tower that narrows from `foot` to `head`, each given as
/// `(radius, height)`: `n` of them, in two tones by turns.
fn banded(
    s: &mut Site,
    [a, b]: [Colour; 2],
    p: Vec2,
    [foot, head]: [(f32, f32); 2],
    n: usize,
    sides: usize,
) {
    let at = |t: f32| {
        (
            foot.0 + (head.0 - foot.0) * t,
            foot.1 + (head.1 - foot.1) * t,
        )
    };
    s.post(a, p, &[foot, head], sides);
    if !s.near() {
        return;
    }
    for i in 0..n {
        let t = (i as f32 + 0.25) / n as f32;
        let (lo, hi) = (at(t), at(t + 0.5 / n as f32));
        s.post(b, p, &[(lo.0 + 0.09, lo.1), (hi.0 + 0.09, hi.1)], sides);
    }
}
