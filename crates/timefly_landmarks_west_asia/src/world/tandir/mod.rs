//! Turkey, the last lot. Castles, clocks, and a house with a hat on its hat.
use super::anadolu::{TILE, arches, panes};
use super::beylik::{LEAD, keep, walls};
use super::decapolis::{bits, crowd, flat};
use super::esnaf::sea;
use super::kilim::pine;
use super::qamariya::on;
use super::zeytin::big;
use super::*;
use timefly_landmarks_kit::world::outdoors::{
    DARK as SHADE, LOW, bush, canoe, ease, ground, mix, odd, palm, slow, tone,
};

mod forts;
mod rocks;
mod towns;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "koramaz-columbarium" => rocks::koramaz(s),
        "zerzevan-castle" => forts::zerzevan(s),
        "karatepe-aslantas" => forts::karatepe(s),
        "beypazari" => towns::beypazari(s),
        "izmir-clock-tower" => towns::clock(s),
        "mor-gabriel" => rocks::gabriel(s),
        "kemaliye" => towns::kemaliye(s),
        "ankara-second-parliament" => towns::parliament(s),
        "metu-campus" => towns::metu(s),
        "guvercinada-castle" => forts::guvercinada(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A house where every floor sticks out further than the one under it. I don't know how it doesn't fall on its face.
/// `hat` is a little room on top of the roof, for your best things, in case there's a fire.
struct Konak {
    wall: Colour,
    wood: Colour,
    roof: Colour,
    hat: bool,
    flat: bool,
}

impl Konak {
    /// `w` along x and `d` along z, and the front's at +z.
    fn put(&self, s: &mut Site, p: Vec2, turn: f32, y: f32, [w, d]: [f32; 2]) {
        s.placed(p, turn, |s| {
            s.block([176, 164, 146], [0., 0., w, d], y - 4., y + 3.1);
            let door = Vec2::new(-0.2 * w, 0.5 * d);
            panes(
                s,
                tone(self.wood, -16),
                [door, door + Vec2::X],
                Vec2::Y,
                1,
                y,
                [1.9, 2.5],
            );
            let mut h = y + 3.;
            for k in 1..3 {
                let out = 0.55 * k as f32;
                let r = [0., 0.5 * out, w + 0.3 * out, d + out];
                s.block(tone(self.wall, 3 - 3 * k), r, h, h + 3.);
                s.block(
                    self.wood,
                    [r[0], r[1], r[2] + 0.16, r[3] + 0.16],
                    h - 0.12,
                    h + 0.14,
                );
                let z = r[1] + 0.5 * r[3];
                let n = (w / 2.1) as usize;
                let (a, b) = (-0.46 * w, 0.46 * w);
                panes(
                    s,
                    self.wood,
                    [Vec2::new(a, z), Vec2::new(b, z)],
                    Vec2::Y,
                    n,
                    h + 0.65,
                    [1.3, 1.95],
                );
                panes(
                    s,
                    [78, 92, 104],
                    [Vec2::new(a, z + 0.04), Vec2::new(b, z + 0.04)],
                    Vec2::Y,
                    n,
                    h + 0.8,
                    [0.95, 1.65],
                );
                for v in [-1., 1.] {
                    let x = 0.5 * r[2] * v;
                    panes(
                        s,
                        self.wood,
                        [Vec2::new(x, -0.4 * d), Vec2::new(x, 0.4 * d)],
                        Vec2::X * v,
                        3,
                        h + 0.7,
                        [1.1, 1.8],
                    );
                }
                h += 3.;
            }
            let r = [0., 0.5, w + 2., d + 2.6];
            if self.flat {
                s.block(
                    tone(self.roof, -14),
                    [r[0], r[1], w + 1.2, d + 1.8],
                    h - 0.1,
                    h + 0.4,
                );
                return;
            }
            s.hipped(self.roof, r, [h - 0.05, h + 2.3]);
            if self.hat {
                s.block(self.wall, [0.1 * w, 0.8, 0.44 * w, 0.44 * d], h, h + 3.5);
                let z = 0.8 + 0.22 * d;
                panes(
                    s,
                    self.wood,
                    [Vec2::new(-0.1 * w, z), Vec2::new(0.3 * w, z)],
                    Vec2::Y,
                    3,
                    h + 1.5,
                    [0.9, 1.5],
                );
                s.hipped(
                    self.roof,
                    [0.1 * w, 0.8, 0.44 * w + 1.5, 0.44 * d + 1.5],
                    [h + 3.45, h + 4.9],
                );
            }
        });
    }
}

/// A pigeon. They walk about going yes, yes, yes, and nobody's asked them anything.
fn pigeon(s: &mut Site, i: usize, p: Vec2, lo: f32) {
    if !s.near() {
        return;
    }
    let c = tone([168, 174, 190], (i as i32 * 11) % 41 - 24);
    s.placed(p, TAU * odd(i + 9), |s| {
        s.block(c, [0., 0., 0.34, 0.2], lo + 0.08, lo + 0.28);
        s.block(tone(c, -26), [-0.24, 0., 0.2, 0.12], lo + 0.12, lo + 0.2);
        s.block([92, 132, 122], [0.16, 0., 0.12, 0.13], lo + 0.22, lo + 0.44);
        s.block([226, 132, 112], [0., 0., 0.08, 0.14], lo, lo + 0.1);
    });
}
