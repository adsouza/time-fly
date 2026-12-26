//! Korea's palaces, shrines and forts: a throne hall burnt and built again, the longest shrine
//! there is for the kings' ghosts, a gate with an arm round it, a wooden pagoda, a library of
//! eighty thousand blocks, and graves from a stone table to a king under silver grass.
use super::china::{Look, eased};
use super::greek::TIMBER;
use super::greek::order::spread;
use super::*;

mod dolmen;
mod forts;
mod gaeseong;
mod haeinsa;
mod hahoe;
mod jongmyo;
mod kuryong;
mod mireuksa;
mod palace;
mod sansa;
mod seowon;
mod tombs;
mod tongmyong;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "changdeokgung-injeongjeon" => palace::throne_hall(s),
        "jongmyo-jeongjeon" => jongmyo::shrine(s),
        "hwaseong-janganmun" => forts::north_gate(s),
        "namhansanseong-sueojangdae" => forts::command_post(s),
        "mireuksa-pagodas" => mireuksa::temple(s),
        "geonwolleung" => tombs::kings_mound(s),
        "haeinsa-janggyeong-panjeon" => haeinsa::library(s),
        "beopjusa-palsangjeon" => sansa::palsangjeon(s),
        "byeongsan-seowon" => seowon::school(s),
        "hahoe-yangjindang" => hahoe::houses(s),
        "ganghwa-dolmen" => dolmen::table(s),
        "jisan-dong-tumuli" => tombs::ridge_of_mounds(s),
        "tongmyong-tomb" => tongmyong::mound(s),
        "kaesong-namdaemun" => gaeseong::south_gate(s),
        "kuryong-falls" => kuryong::falls(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

const TILE: Colour = [86, 88, 90];
const GRANITE: Colour = [190, 184, 170];
const SAND: Colour = [188, 172, 140];
const TURFED: Colour = [106, 122, 68];
const LIME: Colour = [226, 218, 200];
const SHADE: Colour = [52, 44, 40];
const THATCH: Colour = [168, 144, 98];
/// The top of the ground each model lays, clear of the pad it stands on.
const LOW: f32 = 0.66;
/// Red posts and green lattice, as palaces and temples are painted.
const PAINTED: Look = Look {
    post: [142, 62, 48],
    wall: [92, 122, 102],
    tile: TILE,
};
/// Bare wood and white plaster, as scholars liked it.
const PLAIN: Look = Look {
    post: [118, 86, 60],
    wall: [214, 204, 182],
    tile: TILE,
};

impl Site<'_> {
    /// A wall of stones and clay with a roof of its own.
    fn tiled_wall(&mut self, [a, b]: [Vec2; 2], h: f32) {
        self.walling(GRANITE, [a, b], 0.7, [0., LOW + 0.5 * h]);
        self.walling([176, 146, 116], [a, b], 0.6, [LOW + 0.5 * h, LOW + h]);
        self.walling(TILE, [a, b], 1.3, [LOW + h, LOW + h + 0.25]);
        self.walling(TILE, [a, b], 0.6, [LOW + h + 0.2, LOW + h + 0.5]);
    }

    /// Tiled walls round `[x, z, l, w]` with a way in, `gap` wide, in the middle of the front.
    fn walled_yard(&mut self, [x, z, l, w]: [f32; 4], h: f32, gap: f32) {
        let at = |u: f32, v: f32| Vec2::new(x + 0.5 * u * l, z + 0.5 * v * w);
        self.tiled_wall([at(-1., -1.), at(1., -1.)], h);
        for side in [-1., 1.] {
            self.tiled_wall([at(side, -1.), at(side, 1.)], h);
            let post = Vec2::new(x + side * 0.5 * gap, z + 0.5 * w);
            self.tiled_wall([at(side, 1.), post], h);
        }
    }

    /// A long low building, open to `+z` along a row of posts.
    fn gallery(&mut self, look: Look, [x, z, l, w]: [f32; 4], lo: f32, h: f32) {
        self.block(look.wall, [x, z - 0.42 * w, l, 0.4], lo - 0.3, lo + h);
        let n = self
            .steps((l / 3.2) as usize, (l / 5.) as usize, (l / 10.) as usize)
            .max(2);
        for i in 0..=n {
            let u = (l - 0.4) * (i as f32 / n as f32 - 0.5);
            let post = [x + u, z + 0.4 * w, 0.34, 0.34];
            self.block(look.post, post, lo - 0.3, lo + h);
        }
        self.block(look.post, [x, z, l, 0.84 * w], lo + h - 0.2, lo + h + 0.15);
        self.with_finish(Finish::RoofTile, |s| {
            s.taper(
                look.tile,
                [x, z, l + 1.4, w + 1.8],
                lo + h + 0.1,
                lo + h + 0.42 * w,
                [l - 1., 0.3],
            );
        });
    }

    /// Low broken foundations where a hall of `[x, z, l, w]` burnt down on its terrace.
    fn charred(&mut self, [x, z, l, w]: [f32; 4], lo: f32) {
        self.block([96, 88, 78], [x, z, l, w], lo - 0.2, lo + 0.12);
        let n = self.steps(9, 7, 5);
        for i in 0..n {
            for v in [-0.46, 0.46] {
                let u = l * ((i as f32 + 0.5) / n as f32 - 0.5);
                let h = 0.5 + 1.6 * spread(i * 7 + (v > 0.) as usize * 3);
                self.block(SHADE, [x + u, z + v * w, 0.7, 0.7], lo, lo + h);
            }
        }
    }
}
