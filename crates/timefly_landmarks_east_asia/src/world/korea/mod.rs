//! Korea's palaces, shrines and forts: a throne hall burnt and built again, the longest shrine
//! there is for the kings' ghosts, a gate with an arm round it, a wooden pagoda, a library of
//! eighty thousand blocks, and graves from a stone table to a king under silver grass.
use super::china::{Look, eased};
use super::greek::TIMBER;
use super::greek::order::spread;
use super::*;

mod dolmen;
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
}
