//! Places the sea goes in and out of, and the people and birds who go in and out after it.
use super::grassland::beasts::*;
use super::grassland::{LIME, LOW, OAK, THATCH, ease, ground};
use super::moons::{folk, odd, tone};
use super::*;

mod dry;
mod mangrove;
mod mud;
mod sails;

const SAND: Colour = [232, 216, 178];
const SOOT: Colour = [58, 54, 52];
const PANE: Colour = [52, 60, 74];
const BRICK: Colour = [172, 98, 74];
const LEAF: Colour = [78, 112, 62];
const FEATHER: Colour = [240, 238, 230];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "banc-darguin-iouik" => sails::iouik(s),
        "poilao-turtles" => sails::poilao(s),
        "shekhertek-temple" => mangrove::shekhertek(s),
        "netidhopani" => mangrove::netidhopani(s),
        "tiaozini-birds" => mud::tiaozini(s),
        "beolgyo-getbol" => mud::beolgyo(s),
        "ichkeul" => dry::ichkeul(s),
        "fadhloun-mosque" => dry::fadhloun(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// `a`, going over to `b` by the time `t` is one.
fn mix(a: Colour, b: Colour, t: f32) -> Colour {
    let t = t.clamp(0., 1.);
    std::array::from_fn(|i| (f32::from(a[i]) + t * (f32::from(b[i]) - f32::from(a[i]))) as u8)
}

/// A flat pane on a wall that looks along `out`, from the middle of its foot.
fn pane(s: &mut Site, c: Colour, at: Vec3, out: Vec2, size: [f32; 2]) {
    masonry::arabia::pane(s, c, at, out, size);
}

/// A tree that isn't thinking about it.
fn tree(s: &mut Site, c: Colour, p: Vec2, lo: f32, h: f32) {
    s.post(
        [142, 126, 106],
        p,
        &[(0.05 * h, lo - 0.4), (0.03 * h, lo + 0.7 * h)],
        5,
    );
    s.boulder(c, p, lo + 0.74 * h, 0.3 * h);
    if s.full() {
        let q = p + Vec2::from_angle(p.x + 2. * p.y) * 0.2 * h;
        s.boulder(tone(c, 8), q, lo + 0.62 * h, 0.2 * h);
    }
}

/// A bird with its wings out, `wide` from tip to tip.
fn glider(s: &mut Site, c: Colour, at: Vec3, turn: f32, wide: f32) {
    s.placed(Vec2::new(at.x, at.z), turn, |s| {
        let m = Vec3::new(0., at.y, 0.);
        s.rod(
            c,
            m - 0.2 * wide * Vec3::X,
            m + 0.2 * wide * Vec3::X,
            0.05 * wide,
        );
        if !s.near() {
            return;
        }
        for z in [-0.5, 0.5] {
            s.rod(c, m, m + wide * Vec3::new(-0.08, 0.08, z), 0.03 * wide);
        }
    });
}

/// A small house with a pitched roof, its door at `+z`.
fn house(s: &mut Site, [wall, roof]: [Colour; 2], [x, z, l, w]: [f32; 4], lo: f32, high: f32) {
    s.block(wall, [x, z, l, w], lo - 1., lo + high);
    s.ridged(roof, [x, z, l + 1.2, w + 1.4], lo + high - 0.1, 0.36 * w);
    if !s.near() {
        return;
    }
    let n = (l / 2.6) as usize;
    for i in 0..n {
        let q = x - 0.5 * l + l * (i as f32 + 0.5) / n as f32;
        let (foot, tall) = if i == n / 2 { (0., 1.9) } else { (0.8, 1.) };
        let at = Vec3::new(q, lo + foot, z + 0.5 * w);
        pane(s, SOOT, at, Vec2::Y, [0.9, tall]);
    }
}
