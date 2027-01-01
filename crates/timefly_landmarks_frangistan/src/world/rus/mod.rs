//! The old capitals of the Rus: white churches whose walls end in round gables, helmets and onions of gold
//! and lead, towers like tents, a mosque with a minaret, and a house for looking at stars.
use super::BRICK;
use super::france::fronts::cross;
use super::france::{DARK, FLAGS, GOLD, LOW, OAK};
use super::hansa::PANE;
use super::lowlands::tree;
use crate::world::facade::bays;

use super::*;

mod bolgar;
mod kazan;
mod kolomenskoye;
mod kyiv;
mod lavra;
mod mirozh;
mod nerl;
mod novgorod;
mod novodevichy;
mod observatory;
mod sviyazhsk;
mod yaroslavl;

pub(super) const SIDES: [Vec2; 4] = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y];
pub(super) const WHITE: Colour = [238, 236, 228];
pub(super) const CREAM: Colour = [226, 214, 188];
pub(super) const LEAD: Colour = [128, 136, 142];
pub(super) const IRON: Colour = [96, 130, 108];
pub(super) const STONE: Colour = [214, 206, 186];
pub(super) const EARTH: Colour = [150, 128, 96];
pub(super) const GRASS: Colour = [112, 142, 78];
pub(super) const LOG: Colour = [150, 122, 92];
pub(super) const SHAKES: Colour = [152, 146, 136];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "novgorod-sophia" => novgorod::sophia(s),
        "nerl-church" => nerl::church(s),
        "kolomenskoye-ascension" => kolomenskoye::ascension(s),
        "trinity-lavra" => lavra::monastery(s),
        "novodevichy-convent" => novodevichy::convent(s),
        "yaroslavl-elijah" => yaroslavl::elijah(s),
        "kazan-soyembika" => kazan::tower(s),
        "sviyazhsk-trinity" => sviyazhsk::trinity(s),
        "mirozhsky-cathedral" => mirozh::cathedral(s),
        "bolgar-mosque" => bolgar::mosque(s),
        "engelhardt-observatory" => observatory::engelhardt(s),
        "kyiv-sophia" => kyiv::sophia(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// What sits on a drum.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Cap {
    /// A low round lid.
    Lid,
    /// A pointed helmet, as the oldest churches had.
    Helmet,
    /// An onion, wider than its drum.
    Onion,
}

/// A round drum with thin windows and its dome: `[wall, roof]` the colours, `r` the drum's radius and
/// `[lo, eaves]` its foot and top. Gives the height of the dome's point.
pub(super) fn drum(
    s: &mut Site,
    [wall, roof]: [Colour; 2],
    p: Vec2,
    r: f32,
    [lo, eaves]: [f32; 2],
    cap: Cap,
) -> f32 {
    let n = s.steps(16, 12, 8);
    s.post(
        wall,
        p,
        &[
            (r, lo),
            (r, eaves - 0.3),
            (1.1 * r, eaves - 0.2),
            (1.1 * r, eaves),
            (0., eaves),
        ],
        n,
    );
    if s.near() {
        for i in 0..8 {
            let v = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (i as f32 + 0.5));
            let high = (0.62 * (eaves - lo)).min(4. * r);
            let at = point(p + v * r, eaves - 0.4 - high);
            s.light(DARK, at, v, [0.26 * r, high - 0.2], false);
        }
    }
    let rise = match cap {
        Cap::Lid => 0.75 * r,
        Cap::Helmet => 1.55 * r,
        Cap::Onion => 2.3 * r,
    };
    let swell = match cap {
        Cap::Lid => 0.,
        Cap::Helmet => 0.1,
        Cap::Onion => 0.42,
    };
    s.onion(roof, p, eaves, [1.05 * r, rise], swell);
    let top = eaves + rise;
    cross(s, p, top - 0.1 * r, 0.8 + 0.5 * r);
    top
}

/// Round gables along the top of a wall from `a` to `b` that looks along `out`: `n` of them from `y` up, each
/// the end of a vault that runs `deep` metres back.
pub(super) fn scallops(
    s: &mut Site,
    [wall, roof]: [Colour; 2],
    [a, b]: [Vec2; 2],
    out: Vec2,
    y: f32,
    n: usize,
    deep: f32,
) {
    let r = 0.5 * a.distance(b) / n as f32;
    let k = s.steps(8, 5, 3);
    for i in 0..n {
        let mid = a.lerp(b, (i as f32 + 0.5) / n as f32);
        let line: Vec<_> = (0..=k)
            .map(|j| r * Vec2::from_angle(std::f32::consts::PI * j as f32 / k as f32))
            .collect();
        s.relief(wall, point(mid, y), out, &line, 0.12);
        let across = point(out.perp(), 0.);
        let back = -deep * point(out, 0.);
        let part = s.m.part(roof);
        for w in line.windows(2) {
            let [p, q] =
                [w[0], w[1]].map(|v| point(mid, y) + across * 1.04 * v.x + Vec3::Y * 1.04 * v.y);
            let up = across * (w[0].x + w[1].x) + Vec3::Y * (w[0].y + w[1].y + 0.01);
            face(part, &[p, q, q + back, p + back], up);
        }
    }
}

/// Flat strips up a wall, which cut it into `n` bays, and a slim window high in each bay.
pub(super) fn strips(
    s: &mut Site,
    c: Colour,
    [a, b]: [Vec2; 2],
    out: Vec2,
    [lo, hi]: [f32; 2],
    n: usize,
) {
    let wide = 0.09 * a.distance(b) / n as f32 + 0.25;
    for i in 0..=n {
        let p = a.lerp(b, i as f32 / n as f32) + 0.12 * out;
        let size = if out.x.abs() > 0.5 {
            [0.5, wide]
        } else {
            [wide, 0.5]
        };
        s.block(c, [p.x, p.y, size[0], size[1]], lo, hi);
    }
    for i in 0..n {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
        let high = 0.24 * (hi - lo);
        s.light(DARK, point(p, hi - 1.35 * high), out, [0.8, high], false);
    }
}

/// The four walls of a church as a block with strips and round gables: `n` the bays along x and along z.
pub(super) fn white_box(
    s: &mut Site,
    tones: [Colour; 2],
    [x, z, l, w]: [f32; 4],
    hi: f32,
    n: [usize; 2],
) {
    s.block(tones[0], [x, z, l, w], 0., hi);
    let c = Vec2::new(x, z);
    for v in SIDES {
        let (half, long, n) = if v.x != 0. {
            (0.5 * l, w, n[1])
        } else {
            (0.5 * w, l, n[0])
        };
        let side = 0.5 * long * v.perp();
        let ends = [c + half * v - side, c + half * v + side];
        strips(s, tones[0], ends, v, [0., hi], n);
        scallops(s, tones, ends, v, hi, n, half);
    }
}

/// Round apses along the east wall at `x`: `(z, r, top)` each.
pub(super) fn apses(s: &mut Site, [wall, roof]: [Colour; 2], x: f32, all: &[(f32, f32, f32)]) {
    let n = s.steps(16, 12, 8);
    for &(z, r, top) in all {
        let p = Vec2::new(x, z);
        s.post(wall, p, &[(r, 0.), (r, top), (0., top)], n);
        s.post(
            roof,
            p,
            &[
                (1.06 * r, top - 0.1),
                (0.7 * r, top + 0.45 * r),
                (0., top + 0.7 * r),
            ],
            n,
        );
        s.light(
            DARK,
            Vec3::new(x + 0.99 * r, 0.55 * top, z),
            Vec2::X,
            [0.6, 0.28 * top],
            false,
        );
    }
}

/// A tower's pointed roof with `n` sides, and an onion on a thin neck at its top. Gives the onion's point.
pub(super) fn tent(
    s: &mut Site,
    [side, dome]: [Colour; 2],
    p: Vec2,
    r: f32,
    [lo, hi]: [f32; 2],
    n: usize,
) -> f32 {
    let neck = 0.13 * r;
    s.post(side, p, &[(1.06 * r, lo), (neck, hi)], n);
    drum(
        s,
        [WHITE, dome],
        p,
        neck.max(0.35),
        [hi - 0.3, hi + 2.2 * neck],
        Cap::Onion,
    )
}

/// Logs laid on one another from `a` to `b`, with `y` the wall's foot and top.
pub(super) fn logs(s: &mut Site, [a, b]: [Vec2; 2], [lo, hi]: [f32; 2]) {
    let n = ((hi - lo) / if s.full() { 0.45 } else { 1.2 })
        .round()
        .max(1.) as usize;
    let h = (hi - lo) / n as f32;
    for i in 0..n {
        let y = lo + (i as f32 + 0.5) * h;
        s.beam(LOG, point(a, y), point(b, y), 0.98 * h);
    }
}

/// A box of logs whose ends stick out at the corners.
pub(super) fn log_box(s: &mut Site, [x, z, l, w]: [f32; 4], y: [f32; 2]) {
    let [hx, hz] = [0.5 * l, 0.5 * w];
    for k in [-1., 1.] {
        logs(
            s,
            [
                Vec2::new(x - hx - 0.4, z + k * hz),
                Vec2::new(x + hx + 0.4, z + k * hz),
            ],
            y,
        );
        logs(
            s,
            [
                Vec2::new(x + k * hx, z - hz - 0.4),
                Vec2::new(x + k * hx, z + hz + 0.4),
            ],
            y,
        );
    }
}
