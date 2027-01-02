//! The Comoros. They're four islands that came up out of the sea hot, and somebody's planted perfume on them.
use super::gulfs::dhow;
use super::lofty::{bush, wood};
use super::mudworks::TIN;
use super::oases::{DARK, WHITE, palm};
use super::*;
use super::{
    grassland::{LOW, OAK, THATCH, beasts::bird, ease, hut, tent},
    moons::{folk, odd, tone},
    rift::{cow, ground, mix, slow},
};

pub(super) mod craters;
mod gardens;
pub(super) mod shores;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "lac-sale" => craters::salt(s),
        "karthala" => craters::karthala(s),
        "dzialandze" => craters::dzialandze(s),
        "boundouni" => craters::boundouni(s),
        "livingstone-bats" => gardens::bats(s),
        "ylang-still" => gardens::still(s),
        "nyumbadju" => gardens::nyumbadju(s),
        "mbae-trambwe" => gardens::trambwe(s),
        "itsamia-turtles" => shores::turtles(s),
        "moheli-islets" => shores::islets(s),
        "coelacanth-coast" => shores::coelacanth(s),
        "simamboini-mangrove" => shores::mangrove(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// The black stone everything's made of here. It used to be runny.
const LAVA: Colour = [88, 80, 76];

/// Ylang-ylang. They bend it down and down so they can reach the flowers, and it's ended up like an old lady with
/// a lot of elbows.
fn ylang(s: &mut Site, p: Vec2, lo: f32, i: usize) {
    s.post([132, 112, 88], p, &[(0.34, lo - 0.3), (0.22, lo + 1.5)], 5);
    if p.y < -18. {
        // The ones at the back are just a green table.
        let c = tone([112, 142, 66], (i % 3) as i32 * 8 - 8);
        s.post(
            c,
            p,
            &[
                (0.5, lo + 1.),
                (2.4, lo + 1.7),
                (1.6, lo + 2.2),
                (0., lo + 2.4),
            ],
            7,
        );
        return;
    }
    for k in 0..s.steps(5, 3, 2) {
        let v = Vec2::from_angle(1.26 * k as f32 + i as f32);
        let (a, b) = (p + 0.1 * v, p + 1.9 * v);
        s.rod(
            [132, 112, 88],
            Vec3::new(a.x, lo + 1.3, a.y),
            Vec3::new(b.x, lo + 1.7, b.y),
            0.1,
        );
        s.boulder(
            tone([112, 142, 66], (k % 3) as i32 * 8 - 8),
            b,
            lo + 1.1,
            1.1,
        );
        if s.full() {
            let q = p + 2.3 * v;
            s.boulder([240, 214, 82], q, lo + 1.3, 0.36);
        }
    }
}

/// A house made of black stones, with a tin roof. `turn` is which way the door looks.
fn stone_house(s: &mut Site, p: Vec2, turn: f32, lo: f32, [l, w, h]: [f32; 3]) {
    s.placed(p, turn, |s| {
        let c = tone(
            [196, 184, 166],
            (20. * odd((p.x.abs() * 7.) as usize)) as i32 - 10,
        );
        s.block(c, [0., 0., l, w], lo - 0.8, lo + h);
        s.ridged(TIN, [0., 0., l + 0.9, w + 0.9], lo + h - 0.1, 0.24 * w);
        s.block([92, 72, 56], [0., 0.5 * w, 1.1, 0.16], lo, lo + 2.1);
    });
}
