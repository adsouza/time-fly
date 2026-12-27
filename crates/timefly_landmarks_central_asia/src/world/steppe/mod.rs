//! Mongolia: stones with flying deer on them, a lord of the Xiongnu under a square hill, the
//! monastery with a hundred stupas in its wall and the palace that stood there before it, and a
//! heap of poles on the way to a mountain nobody may climb.
use super::east_asia::{Look, eased};
use super::greek::TIMBER;
use super::greek::order::spread;
use super::*;

mod deer;
mod erdene;
mod karakorum;
mod ovoo;
mod xiongnu;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "erdene-zuu" => erdene::zuu(s),
        "uushigiin-ovor" => deer::stones(s),
        "gol-mod-tomb" => xiongnu::tomb(s),
        "bosgo-ovoo" => ovoo::pass(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Late summer grass.
const STEPPE: Colour = [146, 142, 92];
const DUST: Colour = [170, 154, 116];
const FELT: Colour = [232, 228, 216];
const GREY: Colour = [140, 134, 124];
const LIME: Colour = [234, 230, 218];
const GOLD: Colour = [206, 164, 72];
/// The top of the ground each model lays, clear of the pad it stands on.
const LOW: f32 = 0.66;
const TEMPLE: Look = Look {
    post: [150, 62, 48],
    wall: [178, 156, 124],
    tile: [84, 112, 88],
};

impl Site<'_> {
    /// A felt tent.
    fn ger(&mut self, p: Vec2, r: f32) {
        let line = [
            (r, 0.3),
            (r, LOW + 1.7),
            (0.24 * r, LOW + 1.7 + 0.42 * r),
            (0., LOW + 1.75 + 0.42 * r),
        ];
        self.post(FELT, p, &line, self.steps(12, 8, 6));
        if self.near() {
            let door = [p.x - r, p.y, 0.24, 0.9];
            self.block([176, 92, 50], door, LOW, LOW + 1.5);
        }
    }

    /// A larch: a straight trunk and a thin cone.
    fn larch(&mut self, p: Vec2, lo: f32, h: f32) {
        let n = self.steps(7, 5, 4);
        self.post(
            [112, 92, 72],
            p,
            &[(0.02 * h, lo - 0.4), (0.012 * h, lo + 0.4 * h)],
            n,
        );
        let cone = [
            (0.05 * h, lo + 0.16 * h),
            (0.17 * h, lo + 0.24 * h),
            (0., lo + h),
        ];
        self.post([116, 124, 62], p, &cone, n);
    }
}
