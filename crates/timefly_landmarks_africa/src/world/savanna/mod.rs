//! The savanna and the desert's edge: mosques of mud with wooden spikes, a king's tomb like a hill,
//! painted courtyards, castles of earth for one family, walls nobody can explain, and granaries in
//! a cliff.
use super::anatolia::arch;
use super::*;
use crate::castles::segment;
use crate::world::masonry::arabia::pane;
use crate::world::masonry::caucasus::Lie;
use crate::world::masonry::maghreb::WAYS;

mod abomey;
mod abomey_halls;
mod agadez;
mod askia;
mod besease;
mod chinguetti;
mod kong;
mod loropeni;
mod loropeni_walls;
mod takienta;
mod teli;
mod teli_lie;
mod tiebele;
mod tiebele_houses;
mod tiwega;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "askia-tomb" => askia::tomb(s),
        "agadez-mosque" => agadez::mosque(s),
        "kong-great-mosque" => kong::mosque(s),
        "teli-bandiagara" => teli::village(s),
        "tiebele-royal-court" => tiebele::court(s),
        "loropeni" => loropeni::fort(s),
        "tiwega-furnaces" => tiwega::furnaces(s),
        "besease-shrine" => besease::shrine(s),
        "abomey-palaces" => abomey::palace(s),
        "koutammakou" => takienta::hamlet(s),
        "chinguetti-mosque" => chinguetti::mosque(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const BANCO: Colour = [190, 146, 100];
const BANCO_DARK: Colour = [160, 118, 80];
const LATERITE: Colour = [158, 98, 70];
const STRAW: Colour = [178, 152, 96];
const STRAW_DARK: Colour = [140, 118, 76];
const PALM: Colour = [92, 68, 48];
const KAOLIN: Colour = [230, 222, 204];
const OXBLOOD: Colour = [146, 70, 48];
const SOOT: Colour = [50, 42, 38];
const TIN: Colour = [156, 142, 128];

/// A mud wall from `a` to `b`, `t` thick, thinner at the top when seen from near.
pub(super) fn mudwall(s: &mut Site, c: Colour, [a, b]: [Vec2; 2], t: f32, [lo, hi]: [f32; 2]) {
    if a.distance(b) < 0.05 {
        return;
    }
    if s.near() && hi - lo > 1.25 {
        let mid = lo + 0.55 * (hi - lo);
        segment(&mut s.m, c, a, b, lo, mid, t);
        segment(&mut s.m, c, a, b, mid, hi, 0.72 * t);
    } else {
        segment(&mut s.m, c, a, b, lo, hi, 0.9 * t);
    }
}

/// Round walls under a pointed roof of straw: the wall's radius and height, and the roof's.
pub(super) fn hut(
    s: &mut Site,
    [wall, roof]: [Colour; 2],
    p: Vec2,
    lo: f32,
    [r, h, peak]: [f32; 3],
) {
    let n = s.steps(14, 9, 6);
    s.post(wall, p, &[(r, lo), (0.94 * r, lo + h)], n);
    let eaves = lo + h - 0.2;
    s.post(
        roof,
        p,
        &[
            (1.32 * r, eaves),
            (0.62 * r, eaves + 0.58 * peak),
            (0., eaves + peak),
        ],
        n,
    );
}

/// Rows of palm-wood ends that stick out of a wall which looks along `out`: `n` of them over
/// `wide`, about `at`.
fn torons(s: &mut Site, at: Vec3, out: Vec2, wide: f32, n: usize, long: f32) {
    if !s.near() {
        return;
    }
    let n = if s.full() { n } else { n.div_ceil(2) };
    for i in 0..n {
        let u = wide * ((i as f32 + 0.5) / n as f32 - 0.5);
        let foot = at + point(out.perp() * u - out * 0.3, 0.);
        s.rod(PALM, foot, foot + point(out * (long + 0.3), 0.), 0.07);
    }
}

/// A square tower of mud `[foot, top]` wide that narrows upward, with rows of wood through it.
fn minaret(
    s: &mut Site,
    c: Colour,
    p: Vec2,
    [lo, hi]: [f32; 2],
    [foot, top]: [f32; 2],
    rows: usize,
) {
    s.taper(c, [p.x, p.y, foot, foot], lo, hi, [top, top]);
    for k in 1..=rows {
        let t = k as f32 / (rows as f32 + 0.6);
        let half = 0.5 * (foot + (top - foot) * t);
        for out in WAYS {
            let at = point(p + out * half, lo + t * (hi - lo));
            torons(s, at, out, 1.5 * half, 5, 0.8);
        }
    }
}

/// A steep roof of straw over a hall `[x, z, l, w]`, hipped, or a low one of tin.
pub(super) fn thatch(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], eaves: f32, rise: f32) {
    s.block(c, [x, z, l, w], eaves - 0.35, eaves);
    let ridge = if l > w {
        [l - 0.72 * w, 0.25]
    } else {
        [0.25, w - 0.72 * l]
    };
    s.taper(c, [x, z, l, w], eaves, eaves + rise, ridge);
}

/// `[east, north]` metres turned into the frame of a model whose `+x` bears `yaw` degrees.
fn laid([e, n]: [f32; 2], yaw: f32) -> Vec2 {
    let (sin, cos) = yaw.to_radians().sin_cos();
    Vec2::new(e * sin + n * cos, e * cos - n * sin)
}
