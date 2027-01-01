//! The hot half of Spain, where they came up from Africa and stayed for eight hundred years, and left the
//! water on. A tower you could ride up, half a palace, two monasteries, a silk shop, two graves, a palm, a
//! bullring with people living in it, a chapel for one man, a tower with a clock missing, and a tower with a
//! road through the bottom.
use super::castile::climb;
use super::france::fronts::tone;
use super::france::{DARK, LEAD, OAK, TURF};
use super::lowlands::tree;
use super::mezzo::dome;
use super::portico::{POND, TILE, WHITE, along, house, odd};
use super::rus::SIDES;
use super::sund::{folk, glaze};
use super::*;

mod courts;
mod fields;
mod towers;

const BRICK: Colour = [206, 156, 112];
const STONE: Colour = [214, 196, 158];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "giralda-seville" => towers::giralda(s),
        "teruel-san-martin" => towers::martin(s),
        "caceres-bujaco" => towers::bujaco(s),
        "llotja-valencia" => towers::llotja(s),
        "medina-azahara" => courts::medina(s),
        "poblet-monastery" => courts::poblet(s),
        "guadalupe-monastery" => courts::guadalupe(s),
        "ubeda-el-salvador" => courts::ubeda(s),
        "dolmen-of-menga" => fields::menga(s),
        "naveta-des-tudons" => fields::tudons(s),
        "elche-imperial-palm" => fields::elche(s),
        "almaden-bullring" => fields::almaden(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A date palm: `h` to the top of the stalk.
pub(super) fn palm(s: &mut Site, p: Vec2, lo: f32, h: f32, i: usize) {
    let lean = 0.05 * h * Vec2::from_angle(TAU * odd(i + 60));
    s.beam(
        [142, 116, 86],
        point(p, lo - 0.2),
        point(p + lean, lo + h),
        0.24,
    );
    crown(s, p + lean, lo + h, i);
}

fn crown(s: &mut Site, p: Vec2, y: f32, i: usize) {
    let n = s.steps(14, 8, 5);
    for k in 0..n {
        let v = Vec2::from_angle(TAU * (k as f32 + 0.3 * odd(i)) / n as f32);
        let c = tone([98, 128, 72], 8 * (k % 3) as i32 - 8);
        let up = if k % 2 == 0 { 1.5 } else { 0.6 };
        let bend = point(p + 1.5 * v, y + up);
        s.beam(c, point(p, y), bend, if s.near() { 0.12 } else { 0.24 });
        s.beam(
            c,
            bend,
            point(p + 3.1 * v, y + up - 1.5),
            if s.near() { 0.1 } else { 0.2 },
        );
    }
    if s.near() {
        s.boulder([206, 142, 62], p + Vec2::new(0.3, 0.2), y - 0.5, 0.4);
    }
}

/// A stork, on what a stork thinks is a tidy heap.
fn stork(s: &mut Site, p: Vec2, y: f32) {
    s.post(
        [112, 92, 72],
        p,
        &[(0.6, y), (0.95, y + 0.6), (0.8, y + 0.8)],
        8,
    );
    if s.near() {
        s.rod([206, 82, 52], point(p, y + 0.7), point(p, y + 1.5), 0.04);
        s.boulder(WHITE, p, y + 1.7, 0.3);
        s.rod(
            WHITE,
            point(p, y + 1.8),
            point(p + Vec2::new(0.3, 0.), y + 2.5),
            0.06,
        );
        s.rod(
            [206, 82, 52],
            point(p + Vec2::new(0.3, 0.), y + 2.5),
            point(p + Vec2::new(0.8, 0.), y + 2.3),
            0.04,
        );
    }
}
