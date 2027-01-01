//! Kenya: a river that can't make up its mind, a good many elephants, two waterfalls' worth of trees, and a
//! tower that used to be a girl. There's always somebody about.
use super::congo::{FLOOR, LEAF, forest, giant};
use super::grassland::beasts::{
    Beast, KOB, KOB_BLACK, LION, WILDEBEEST, beast, bird, croc, elephant, hippo,
};
use super::grassland::{LIME, LOW, OAK, THATCH, ease, hut, tent};
use super::moons::{folk, odd, ring, tone};
use super::*;

mod caves;
mod plains;
pub(super) mod waters;
mod woods;

const DUST: Colour = [186, 164, 124];
const WET: Colour = [112, 134, 128];
const RED: Colour = [152, 66, 48];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "tana-delta" => waters::tana(s),
        "amboseli-noomotio" => plains::noomotio(s),
        "sheldrick-falls" => waters::sheldrick(s),
        "ngangao-forest" => woods::ngangao(s),
        "fischers-tower" => plains::tower(s),
        "mama-mutere" => woods::mutere(s),
        "panga-ya-saidi" => caves::panga(s),
        "marakwet-furrows" => waters::furrow(s),
        "mara-crossing" => plains::crossing(s),
        "elsas-grave" => plains::elsa(s),
        "mfangano-mawanga" => caves::mawanga(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Ground that's as high as `high` says it is, `LOW` and all. The one it's made from starts counting at `LOW`.
pub(in crate::world) fn ground(
    s: &mut Site,
    half: [f32; 2],
    cells: [usize; 2],
    high: impl Fn(Vec2) -> f32,
    paint: impl Fn(Vec2, f32, f32) -> Colour,
) {
    let above = |p: Vec2| high(p) - LOW;
    let paint = |p: Vec2, y: f32, steep: f32| paint(p, y + LOW, steep);
    super::grassland::ground(s, half, cells, above, paint);
}

/// Somewhere between two colours.
pub(in crate::world) fn mix(a: Colour, b: Colour, t: f32) -> Colour {
    let t = t.clamp(0., 1.);
    std::array::from_fn(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t) as u8)
}

/// A slow wobble, one way up and then the other.
pub(in crate::world) fn slow(p: Vec2, k: f32) -> f32 {
    (k * p.x + 1.3 * (0.7 * k * p.y).sin()).sin() * (1.1 * k * p.y + 0.6).cos()
}

/// A thorn tree with a flat top, or what's left when an elephant's been.
pub(in crate::world) fn thorn(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    s.post(OAK, p, &[(0.05 * h, lo - 0.4), (0.03 * h, lo + 0.8 * h)], 5);
    let c = [122, 136, 78];
    s.post(
        c,
        p,
        &[
            (0.2 * h, lo + 0.74 * h),
            (0.58 * h, lo + 0.82 * h),
            (0.42 * h, lo + 0.9 * h),
            (0., lo + 0.93 * h),
        ],
        8,
    );
}

/// Thorn trees over an oval, wherever `free` says.
pub(in crate::world) fn thorns(
    s: &mut Site,
    half: [f32; 2],
    n: usize,
    high: &dyn Fn(Vec2) -> f32,
    free: &dyn Fn(Vec2) -> bool,
) {
    let tree = |i: usize| {
        let a =
            Vec2::from_angle(TAU * odd(i + 7)) * Vec2::from(half) * (0.84 * odd(i + 307).sqrt());
        (a, 5. + 4. * odd(i + 607))
    };
    // The one that sticks up most is there from however far away you look.
    let top = |i: &usize| high(tree(*i).0) + tree(*i).1;
    let tallest = (0..n)
        .filter(|&i| free(tree(i).0))
        .max_by(|a, b| top(a).total_cmp(&top(b)));
    let few = s.steps(n, 2 * n / 3, n / 3);
    for i in (0..few).chain(tallest.filter(|&i| i >= few)) {
        let (p, tall) = tree(i);
        if free(p) {
            thorn(s, p, high(p), tall);
        }
    }
}

/// A dug-out canoe, and somebody in it with a pole.
pub(in crate::world) fn canoe(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    s.placed(p, turn, |s| {
        let side = [
            (-3.4, 0.),
            (-2.6, 0.5),
            (2.6, 0.5),
            (3.4, 0.),
            (2.6, -0.5),
            (-2.6, -0.5),
        ];
        s.polygon(OAK, &side.map(Vec2::from), lo - 0.1, lo + 0.4);
        s.rod(
            OAK,
            Vec3::new(1.3, lo + 0.2, 0.7),
            Vec3::new(1.8, lo + 3.2, 0.9),
            0.05,
        );
        folk(s, &[(1., 0.), (-1.4, 0.)], lo + 0.3);
    });
}

/// A cow, any colour she likes.
pub(in crate::world) fn cow(s: &mut Site, p: Vec2, turn: f32, lo: f32, i: usize) {
    let coat = [
        [232, 226, 212],
        [152, 92, 62],
        [66, 58, 54],
        [206, 172, 126],
    ][i % 4];
    let b = Beast {
        coat,
        size: [2., 1.35, 0.66],
        horns: 0.6,
    };
    beast(s, b, p, turn, lo);
}
