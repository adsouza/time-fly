//! The top half of Spain: a palace for somebody who didn't like going out, a cathedral with a fly-catcher in
//! it, a house with shells on, the end of a long walk and a bridge in the middle of it, a palace the size of a
//! shed, a lighthouse in a coat, houses hanging over a drop, a school, a garden, a cave, and a thin tower.
use super::france::fronts::tone;
use super::france::{COPPER, DARK, FLAGS, LEAD, OAK, TURF};
use super::lowlands::tree;
use super::mezzo::dome;
use super::portico::{POND, TILE, WHITE, along, house, odd};
use super::rus::SIDES;
use super::sund::{folk, glaze};
use super::*;

mod north;
mod plain;

/// Granite, that's got sparkles in if you're near enough; and the sandstone of Salamanca, that's got honey in it.
const GRANITE: Colour = [176, 172, 162];
const HONEY: Colour = [218, 178, 112];
const SLATE: Colour = [92, 98, 110];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "el-escorial" => plain::escorial(s),
        "burgos-cathedral" => plain::burgos(s),
        "casa-de-las-conchas" => plain::conchas(s),
        "cuenca-hanging-houses" => plain::cuenca(s),
        "alcala-san-ildefonso" => plain::alcala(s),
        "aranjuez-palace" => plain::aranjuez(s),
        "santiago-cathedral" => north::santiago(s),
        "puente-la-reina" => north::reina(s),
        "santa-maria-del-naranco" => north::naranco(s),
        "tower-of-hercules" => north::hercules(s),
        "san-millan-suso" => north::suso(s),
        "sant-climent-de-taull" => north::taull(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A pointed hat with a ball on it, the way they had them round Madrid.
fn hat(s: &mut Site, p: Vec2, half: f32, lo: f32, tall: f32) {
    s.taper(
        SLATE,
        [p.x, p.y, 2. * half, 2. * half],
        lo,
        lo + 0.3 * tall,
        [1.1 * half, 1.1 * half],
    );
    s.taper(
        SLATE,
        [p.x, p.y, 1.1 * half, 1.1 * half],
        lo + 0.3 * tall,
        lo + tall,
        [0.2, 0.2],
    );
    s.post(
        COPPER,
        p,
        &[
            (0.1, lo + tall - 0.3),
            (0.5, lo + tall + 0.4),
            (0.1, lo + tall + 1.1),
            (0., lo + tall + 2.6),
        ],
        8,
    );
}

/// A tall Gothic window with a bar down the middle.
fn lancet(s: &mut Site, at: Vec3, out: Vec2, [w, h]: [f32; 2]) {
    s.light([62, 76, 112], at, out, [w, h], true);
    if s.near() {
        let p = Vec2::new(at.x, at.z) + 0.04 * out;
        s.rod(WHITE, point(p, at.y), point(p, at.y + 0.86 * h), 0.09);
    }
}

/// Stairs filling `plan`, going up the way `up` points, from `lo` to `hi`, in `n` goes.
pub(super) fn climb(
    s: &mut Site,
    c: Colour,
    [x, z, a, b]: [f32; 4],
    [lo, hi]: [f32; 2],
    up: Vec2,
    n: usize,
) {
    let n = s.steps(n, (n / 2).max(3), (n / 4).max(2));
    let long = if up.x == 0. { b } else { a };
    for i in 0..n {
        let from = long * (i as f32 / n as f32 - 0.5);
        let mid = 0.5 * (from + 0.5 * long);
        let deep = 0.5 * long - from;
        let plan = if up.x == 0. {
            [x, z + up.y * mid, a, deep]
        } else {
            [x + up.x * mid, z, deep, b]
        };
        s.block(c, plan, 0., lo + (hi - lo) * (i as f32 + 1.) / n as f32);
    }
}
