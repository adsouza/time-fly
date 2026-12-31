//! Towns of the Maghreb, from the red kasbahs of Morocco to the blue doors of Sidi Bou Saïd: gates,
//! ramparts and square minarets, and two towns piled up on their hills.
use super::anatolia::arch;
use super::*;
use crate::world::levant_kit::acre::palm;
use crate::world::masonry::arabia::{DUST, GYPSUM, pane, ring, worn_wall};
use crate::world::masonry::gulf::{each_side, rampart};
pub(super) use timefly_landmarks_kit::world::masonry::maghreb::hillside;

mod algiers;
mod gates;
mod ghardaia;
mod ghardaia_houses;
mod hammad;
mod hassan;
mod ksar;
mod mazagan;
mod mogador;
mod sidi_bou;
mod sidi_bou_plan;
mod sousse;
mod zaytuna;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "ait-benhaddou" => ksar::village(s),
        "bab-mansour" => gates::meknes(s),
        "hassan-tower" => hassan::mosque(s),
        "skala-du-port" => mogador::fort(s),
        "bab-el-okla" => gates::tetouan(s),
        "mazagan-cistern" => mazagan::castle(s),
        "ketchaoua-mosque" => algiers::mosque(s),
        "ghardaia" => ghardaia::town(s),
        "beni-hammad-mosque" => hammad::mosque(s),
        "zaytuna-mosque" => zaytuna::mosque(s),
        "ribat-sousse" => sousse::ribat(s),
        "sidi-bou-said" => sidi_bou::village(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const OCHRE: Colour = [196, 152, 104];
const LIMEWASH: Colour = [236, 232, 220];
const GLAZE: Colour = [54, 118, 88];
const BLUE: Colour = [54, 112, 176];

/// A net of diamonds in low relief over a wall that looks along `out`: `[wide, high]` from `at`, the
/// middle of its foot. The masons of the Almohads covered their minarets with it.
fn sebka(s: &mut Site, c: Colour, at: Vec3, out: Vec2, [wide, high]: [f32; 2], cells: usize) {
    if !s.near() {
        return;
    }
    let across = point(out.perp(), 0.);
    let off = point(out * 0.1, 0.);
    let w = wide / cells as f32;
    let rows = (high / (1.5 * w)).round().max(1.) as usize;
    let h = high / rows as f32;
    let lay = |i: f32, k: f32| at + off + across * (i * w - 0.5 * wide) + Vec3::Y * k * h;
    for i in 0..cells {
        for k in 0..rows {
            let (x, y) = (i as f32, k as f32);
            for (a, b) in [
                (lay(x, y + 0.5), lay(x + 0.5, y + 1.)),
                (lay(x + 0.5, y + 1.), lay(x + 1., y + 0.5)),
                (lay(x, y + 0.5), lay(x + 0.5, y)),
                (lay(x + 0.5, y), lay(x + 1., y + 0.5)),
            ] {
                s.rod(c, a, b, 0.09 * w);
            }
        }
    }
}

/// The four ways out of a square, for things that stand on every side of it.
pub(super) const WAYS: [Vec2; 4] = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y];

/// A plain white town house: a box with a low wall round its roof, a door and a few small windows
/// on the side toward `+z`.
fn townhouse(
    s: &mut Site,
    [wall, door]: [Colour; 2],
    [x, z, l, w]: [f32; 4],
    [lo, h]: [f32; 2],
    seed: usize,
) {
    s.block(wall, [x, z, l, w], lo.min(0.), lo + h);
    if !s.near() {
        return;
    }
    s.room(
        wall,
        [x, z, l, w],
        0.3,
        [lo + h, lo + h + 0.8],
        [[0.; 2]; 4],
    );
    if spread(seed * 7) > 0.6 {
        s.block(
            wall,
            [x - 0.2 * l, z - 0.2 * w, 0.4 * l, 0.4 * w],
            lo + h,
            lo + h + 2.6,
        );
    }
    let front = z + 0.5 * w;
    s.panel(
        door,
        Vec2::new(x + 0.2 * l, front),
        Vec2::Y,
        [1.2, 2.3],
        lo.max(LOW),
    );
    for i in 0..2 {
        let at = Vec3::new(x + l * (0.42 * i as f32 - 0.25), lo + 0.62 * h, front);
        pane(s, door, at, Vec2::Y, [0.9, 1.2]);
    }
}

/// A square minaret: a net of diamonds over blind arches on every side, teeth, and a small lantern.
#[derive(Clone, Copy)]
struct Minaret {
    at: Vec2,
    wide: f32,
    lo: f32,
    hi: f32,
    wall: Colour,
    net: Colour,
    band: Colour,
}

impl Minaret {
    fn build(self, s: &mut Site) {
        let Self {
            at,
            wide,
            lo,
            hi,
            wall,
            net,
            band,
        } = self;
        s.block(wall, [at.x, at.y, wide, wide], lo, hi);
        let h = hi - lo;
        for out in WAYS {
            let q = at + out * 0.5 * wide;
            sebka(
                s,
                net,
                point(q, lo + 0.5 * h),
                out,
                [0.74 * wide, 0.36 * h],
                4,
            );
            if s.near() {
                s.panel(net, q, out, [0.6 * wide, 0.24 * h], lo + 0.2 * h);
                s.panel(
                    NIGHT,
                    q + out * 0.06,
                    out,
                    [0.16 * wide, 0.14 * h],
                    lo + 0.24 * h,
                );
            }
        }
        s.block(
            band,
            [at.x, at.y, wide + 0.16, wide + 0.16],
            hi - 0.07 * h,
            hi - 0.02 * h,
        );
        if s.near() {
            s.teeth(wall, [at.x, at.y, wide, wide], hi, 0.24 * wide);
        }
        let top = hi + 0.62 * wide;
        s.block(wall, [at.x, at.y, 0.46 * wide, 0.46 * wide], hi, top);
        for out in WAYS {
            let q = at + out * 0.23 * wide;
            s.panel(net, q, out, [0.24 * wide, 0.44 * wide], hi + 0.04 * wide);
        }
    }

    /// Where the lantern ends.
    fn crown(&self) -> f32 {
        self.hi + 0.62 * self.wide
    }
}
