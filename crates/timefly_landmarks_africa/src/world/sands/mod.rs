//! Sand, mostly, and what turns up in it: lakes, whales, a temple, a ship, and for a while one tree.
//! They're from all over the world, but sand is sand.
use super::moons::{folk, odd, ring, tone};
use super::*;

mod dunes;
mod lakes;
mod maheno;
mod rocks;
mod temple;
mod tree;
mod whales;

/// The top of any flat thing that lies on a pad, clear of the pad.
const LOW: f32 = 0.64;
const LIME: Colour = [238, 232, 218];
const OAK: Colour = [112, 88, 66];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "shahdad-kaluts" => rocks::kaluts(s),
        "cerro-colorado-crater" => rocks::crater(s),
        "deadvlei" => dunes::deadvlei(s),
        "uruq-dunes" => dunes::uruq(s),
        "singing-dune" => dunes::singing(s),
        "lencois-lagoons" => lakes::lencois(s),
        "ounianga-lakes" => lakes::ounianga(s),
        "badain-jaran-temple" => temple::temple(s),
        "tree-of-tenere" => tree::tree(s),
        "wadi-al-hitan" => whales::valley(s),
        "maheno-wreck" => maheno::wreck(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// From 0 at `a` to 1 at `b`, without a corner at either end.
fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// A dune: `h` high on a crest that runs along `x` at `z`, long and easy on one side, steep on the other.
/// `lee` says which side is steep.
fn ridge(p: Vec2, z: f32, h: f32, w: f32, lee: f32) -> f32 {
    let d = (p.y - z) * lee;
    let t = if d > 0. {
        1. - d / (0.62 * w)
    } else {
        1. + d / w
    };
    h * t.max(0.).powf(1.15)
}

/// How much of a patch of ground `half` across is left at `p`: all of it inside, none at its round edge.
fn rim(p: Vec2, half: [f32; 2]) -> f32 {
    1. - ease(0.74, 0.98, (p / Vec2::from(half)).length())
}

/// Sand of the height that `high` says, in an oval, with its edge tucked into the ground. `c` is the easy
/// side's colour and `d` the steep side's.
fn sand(
    s: &mut Site,
    half: [f32; 2],
    cells: [usize; 2],
    [c, d]: [Colour; 2],
    high: impl Fn(Vec2) -> f32,
) {
    let v = Vec2::from(half);
    let height = |p: Vec2| {
        let k = rim(p, half);
        LOW * (2. * k - 1.) + k * high(p)
    };
    s.land(v, cells, height, |p, steep| {
        ((p / v).length() < 1.).then_some(if steep > 0.42 {
            d
        } else if steep > 0.2 {
            tone(c, -9)
        } else {
            c
        })
    });
    // From far off the corners get skipped, and it might be the top one. So the top one's put on by hand.
    let step = 2. * v / Vec2::new(cells[0] as f32, cells[1] as f32);
    let peak = (0..=cells[0])
        .flat_map(|i| (0..=cells[1]).map(move |k| Vec2::new(i as f32, k as f32) * step - v))
        .filter(|p| (*p / v).length() < 0.95)
        .max_by(|a, b| height(*a).total_cmp(&height(*b)));
    if let Some(p) = peak.filter(|p| height(*p) > 20.) {
        let top = height(p);
        s.post(c, p, &[(16., top - 11.), (0., top)], s.steps(12, 8, 6));
    }
}

/// A camel, which has everything it needs with it.
fn camel(s: &mut Site, p: Vec2, turn: f32, lo: f32, load: Option<Colour>) {
    if !s.near() {
        return;
    }
    let c = [186, 148, 104];
    s.placed(p, turn, |s| {
        s.block(c, [0., 0., 1.9, 0.7], lo + 1.2, lo + 1.9);
        s.taper(c, [-0.1, 0., 0.9, 0.6], lo + 1.8, lo + 2.4, [0.3, 0.3]);
        for (x, z) in [(-0.8, -0.24), (0.8, -0.24), (0.8, 0.24), (-0.8, 0.24)] {
            s.block(c, [x, z, 0.16, 0.16], lo - 0.1, lo + 1.3);
        }
        s.beam(
            c,
            Vec3::new(0.9, lo + 1.6, 0.),
            Vec3::new(1.6, lo + 2.5, 0.),
            0.16,
        );
        s.block(c, [1.8, 0., 0.6, 0.26], lo + 2.35, lo + 2.65);
        if let Some(load) = load {
            for z in [-0.55, 0.55] {
                s.block(load, [-0.1, z, 1., 0.44], lo + 1.2, lo + 1.95);
            }
        }
    });
}

/// A white oryx: two long horns, and from the side only one.
fn oryx(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        s.block(LIME, [0., 0., 1.4, 0.5], lo + 0.6, lo + 1.15);
        for (x, z) in [(-0.6, -0.16), (0.6, -0.16), (0.6, 0.16), (-0.6, 0.16)] {
            s.block([92, 66, 52], [x, z, 0.12, 0.12], lo - 0.1, lo + 0.7);
        }
        s.beam(
            LIME,
            Vec3::new(0.6, lo + 1., 0.),
            Vec3::new(1., lo + 1.45, 0.),
            0.13,
        );
        s.block([92, 66, 52], [1.12, 0., 0.42, 0.18], lo + 1.35, lo + 1.58);
        for z in [-0.07, 0.07] {
            s.rod(
                [62, 52, 48],
                Vec3::new(0.95, lo + 1.55, z),
                Vec3::new(0.62, lo + 2.2, 1.8 * z),
                0.03,
            );
        }
    });
}

/// A low round tent.
fn tent(s: &mut Site, c: Colour, p: Vec2, lo: f32, r: f32) {
    s.post(
        c,
        p,
        &[
            (r, lo - 0.2),
            (0.94 * r, lo + 0.55 * r),
            (0., lo + 0.95 * r),
        ],
        s.steps(12, 8, 6),
    );
}
