//! Radimlja near Stolac: 133 big tombstones in a field, of the lords Miloradović and their people.
//! One of the carved men holds up a very large hand.
//!
//! `+x` is east, `+z` south.
use super::*;

const LIMESTONE: Colour = [208, 204, 190];
const LICHEN: Colour = [172, 168, 150];
const CARVED: Colour = [148, 144, 130];
const MEADOW: Colour = [128, 134, 78];

pub(super) fn field(s: &mut Site) {
    let few = s.phase == Some("first");
    s.block(MEADOW, [0., 0., 84., 64.], 0., LOW);
    let mut seed = 0;
    for row in 0..11 {
        for k in 0..13 {
            seed += 1;
            // Ten gaps leave 133 of them. The oldest lie in the middle.
            if seed % 14 == 5 {
                continue;
            }
            let p = Vec2::new(
                6. * (k as f32 - 6.) + 2.2 * spread(seed * 3) - 1.1 + 0.4 * row as f32 - 2.,
                5.4 * (row as f32 - 5.) + 1.6 * spread(seed * 5) - 0.8,
            );
            if few && (p / Vec2::new(24., 15.)).length() > 1. {
                continue;
            }
            stone(s, p, seed);
        }
    }
    for i in 0..s.steps(6, 4, 3) {
        s.cypress(
            Vec2::new(-39. + 15.4 * i as f32, -30.4),
            LOW,
            6. + 3. * spread(i),
        );
    }
}

/// One stone: a slab, a chest or a house with a roof, some on a plinth, three in ten carved.
fn stone(s: &mut Site, p: Vec2, seed: usize) {
    let turn = 0.16 * (spread(seed * 7) - 0.5);
    let kind = seed % 10;
    let c = if seed.is_multiple_of(3) {
        LICHEN
    } else {
        LIMESTONE
    };
    let base = LOW - 0.2;
    s.placed(p, turn, |s| match kind {
        0..=2 => s.block(c, [0., 0., 1.9, 1.], base, LOW + 0.34),
        3..=6 => {
            let y = LOW + if kind > 4 { 0.24 } else { 0. };
            if kind > 4 {
                s.block(LICHEN, [0., 0., 2.5, 1.7], base, y);
            }
            let h = if kind == 6 { 1.6 } else { 1. };
            s.taper(c, [0., 0., 1.7, 0.9], y - 0.1, y + h, [1.86, 1.06]);
            if kind == 6 {
                figure(s, y);
            }
        }
        _ => {
            s.block(LICHEN, [0., 0., 2.7, 1.6], base, LOW + 0.24);
            s.taper(c, [0., 0., 1.8, 0.86], LOW + 0.2, LOW + 1.2, [2.06, 1.1]);
            s.taper(c, [0., 0., 2.06, 1.1], LOW + 1.2, LOW + 1.75, [2.06, 0.08]);
            if s.full() {
                for x in [-0.6, 0., 0.6] {
                    let line = arch(0.46, 0.8, false, 3);
                    s.relief(CARVED, Vec3::new(x, LOW + 0.3, 0.5), Vec2::Y, &line, 0.04);
                }
            }
        }
    });
}

/// The man with the raised hand, and a bow beside him.
fn figure(s: &mut Site, y: f32) {
    if !s.full() {
        return;
    }
    let mut stroke = |a: [f32; 2], b: [f32; 2], r: f32| {
        let at = |p: [f32; 2]| Vec3::new(p[0], y + p[1], 0.55);
        s.rod(CARVED, at(a), at(b), r);
    };
    stroke([-0.2, 0.5], [-0.2, 1.], 0.12);
    stroke([-0.2, 1.1], [-0.2, 1.24], 0.09);
    stroke([-0.28, 0.5], [-0.3, 0.12], 0.05);
    stroke([-0.12, 0.5], [-0.1, 0.12], 0.05);
    stroke([-0.08, 0.95], [0.12, 1.12], 0.04);
    stroke([0.12, 1.12], [0.14, 1.36], 0.08);
    stroke([0.44, 0.4], [0.58, 0.8], 0.03);
    stroke([0.58, 0.8], [0.44, 1.2], 0.03);
}
