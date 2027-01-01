//! Reefs and islands on the right-hand side of the world: lighthouses, a lake with nobody in it that stings, and
//! a great many tortoises.
use super::moana::{LEAF, OAK, canoe, folk, odd, palm, tone};
use super::*;
use timefly_core::ease::smoothstep_f32 as ease;

mod ashore;
mod creatures;
mod lights;
mod planes;

/// The top of any flat thing that lies on a pad, clear of the pad.
pub(super) const LOW: f32 = 0.64;
const SAND: Colour = [232, 220, 186];
pub(super) const LIME: Colour = [238, 234, 224];
const FEATHER: Colour = [242, 240, 234];
pub(super) const SOOT: Colour = [58, 54, 52];
pub(super) const PANE: Colour = [52, 60, 74];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "low-isles-light" => lights::low_isles(s),
        "vlamingh-head-light" => lights::vlamingh(s),
        "amedee-lighthouse" => lights::amedee(s),
        "sanganeb-lighthouse" => lights::sanganeb(s),
        "tubbataha-ranger-station" => lights::tubbataha(s),
        "hamelin-pool-stromatolites" => ashore::hamelin(s),
        "vallee-de-mai" => ashore::palms(s),
        "socotra-dragon-trees" => ashore::dragons(s),
        "jellyfish-lake" => creatures::jellyfish(s),
        "aldabra-tortoises" => creatures::tortoises(s),
        "lake-tegano-catalina" => planes::tegano(s),
        "kanton-lagoon" => planes::kanton(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A flat pane on a wall that looks along `out`, from the middle of its foot.
pub(super) fn pane(s: &mut Site, c: Colour, at: Vec3, out: Vec2, size: [f32; 2]) {
    masonry::arabia::pane(s, c, at, out, size);
}

/// Ground as high as `high` says, in an oval on a pad, with its edge tucked in. `paint` gets the place, how
/// high it is and how steep.
pub(super) fn ground(
    s: &mut Site,
    half: [f32; 2],
    cells: [usize; 2],
    high: impl Fn(Vec2) -> f32,
    paint: impl Fn(Vec2, f32, f32) -> Colour,
) {
    let v = Vec2::from(half);
    let tucked = |p: Vec2| {
        let k = 1. - ease(0.78, 0.98, (p / v).length());
        LOW * (2. * k - 1.) + k * high(p)
    };
    s.land(v, cells, tucked, |p, steep| {
        ((p / v).length() < 1.).then(|| paint(p, high(p), steep))
    });
    crown(s, v, cells, |p| paint(p, high(p), 0.), tucked);
}

/// The top of the land, put back on by hand: from far off every other corner's skipped, and it might be the
/// one that matters.
fn crown(
    s: &mut Site,
    half: Vec2,
    cells: [usize; 2],
    c: impl Fn(Vec2) -> Colour,
    high: impl Fn(Vec2) -> f32,
) {
    if s.full() {
        return;
    }
    let step = 2. * half / Vec2::new(cells[0] as f32, cells[1] as f32);
    let peak = (0..=cells[0])
        .flat_map(|i| (0..=cells[1]).map(move |k| Vec2::new(i as f32, k as f32) * step - half))
        .max_by(|a, b| high(*a).total_cmp(&high(*b)));
    let Some(p) = peak else { return };
    let r = 2. * step.max_element();
    let low = (0..8)
        .map(|i| high(p + r * Vec2::from_angle(i as f32 * PI / 4.)))
        .fold(high(p), f32::min);
    s.post(c(p), p, &[(r, low), (0., high(p))], 8);
}

/// An island in the real sea, which goes on down until nobody's looking.
pub(super) fn isle(
    s: &mut Site,
    half: [f32; 2],
    cells: [usize; 2],
    high: impl Fn(Vec2) -> f32,
    paint: impl Fn(Vec2, f32, f32) -> Colour,
) {
    s.land(half.into(), cells, &high, |p, steep| {
        let y = high(p);
        (y > -30.).then(|| paint(p, y, steep))
    });
    crown(s, half.into(), cells, |p| paint(p, high(p), 0.), &high);
}

/// `a`, going over to `b` by the time `t` is one, so there's no edge to it.
pub(super) fn mix(a: Colour, b: Colour, t: f32) -> Colour {
    let t = t.clamp(0., 1.);
    std::array::from_fn(|i| (f32::from(a[i]) + t * (f32::from(b[i]) - f32::from(a[i]))) as u8)
}

/// A sea bird, standing about.
pub(super) fn bird(s: &mut Site, c: Colour, p: Vec2, turn: f32, lo: f32, k: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        s.taper(
            c,
            [0., 0., 0.7 * k, 0.4 * k],
            lo,
            lo + 0.42 * k,
            [0.4 * k, 0.2 * k],
        );
        s.block(
            c,
            [0.3 * k, 0., 0.2 * k, 0.2 * k],
            lo + 0.3 * k,
            lo + 0.74 * k,
        );
        if s.full() {
            s.block(
                [226, 168, 96],
                [0.5 * k, 0., 0.22 * k, 0.08 * k],
                lo + 0.54 * k,
                lo + 0.64 * k,
            );
            s.block(
                SOOT,
                [-0.26 * k, 0., 0.36 * k, 0.42 * k],
                lo + 0.2 * k,
                lo + 0.36 * k,
            );
        }
    });
}

/// A sea bird that's got off the ground, `wide` from tip to tip.
pub(super) fn glider(s: &mut Site, c: Colour, at: Vec3, turn: f32, wide: f32) {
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

/// A tree that isn't thinking about it.
pub(super) fn tree(s: &mut Site, c: Colour, p: Vec2, lo: f32, h: f32) {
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

/// A house with a pitched roof, a door at `+z` and somewhere to sit outside.
pub(super) fn cottage(
    s: &mut Site,
    [wall, roof]: [Colour; 2],
    [x, z, l, w]: [f32; 4],
    lo: f32,
    high: f32,
) {
    s.block(wall, [x, z, l, w], lo - 0.4, lo + high);
    s.ridged(roof, [x, z, l + 0.8, w + 0.8], lo + high, 0.34 * w);
    if !s.near() {
        return;
    }
    s.block(
        roof,
        [x, z + 0.5 * w + 1.3, l, 2.6],
        lo + high - 0.5,
        lo + high - 0.3,
    );
    let n = (l / 3.) as usize;
    for i in 0..=n {
        let q = x - 0.5 * l + 0.2 + (l - 0.4) * i as f32 / n as f32;
        s.block(
            LIME,
            [q, z + 0.5 * w + 2.4, 0.16, 0.16],
            lo - 0.4,
            lo + high - 0.4,
        );
    }
    for i in 0..n {
        let q = x - 0.5 * l + l * (i as f32 + 0.5) / n as f32;
        let (foot, tall) = if i == n / 2 { (0., 2.1) } else { (0.9, 1.1) };
        pane(
            s,
            PANE,
            Vec3::new(q, lo + foot, z + 0.5 * w),
            Vec2::Y,
            [1., tall],
        );
    }
}

/// A launch with an engine on the back, floating at `lo`.
pub(super) fn launch(s: &mut Site, c: Colour, p: Vec2, turn: f32, lo: f32, who: &[(f32, f32)]) {
    s.placed(p, turn, |s| {
        s.taper(c, [0., 0., 5.6, 1.4], lo - 0.4, lo + 0.7, [7., 2.1]);
        s.block(SOOT, [-3.5, 0., 0.5, 0.5], lo + 0.2, lo + 1.3);
        folk(s, who, lo + 0.4);
    });
}

/// A boat for living on while you're looking for something underneath it.
fn dive_boat(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    s.placed(p, turn, |s| {
        s.taper(LIME, [0., 0., 25., 5.4], lo - 1., lo + 2.2, [31., 7.6]);
        s.block(LIME, [-1., 0., 19., 6.2], lo + 2., lo + 4.8);
        s.block(LIME, [1., 0., 12., 5.4], lo + 4.8, lo + 7.2);
        s.block([72, 104, 142], [-1., 0., 19.1, 6.3], lo + 3.2, lo + 4.1);
        s.block([72, 104, 142], [1., 0., 12.1, 5.5], lo + 5.6, lo + 6.5);
        s.block(SOOT, [0., 0., 0.3, 0.3], lo + 7.2, lo + 11.);
        s.block([74, 92, 128], [-11., 0., 5., 5.], lo + 4.7, lo + 4.9);
        folk(s, &[(-12., 1.), (-11., -1.5), (12., 0.)], lo + 2.2);
    });
}
