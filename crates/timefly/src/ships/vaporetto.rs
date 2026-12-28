//! Venice's water buses ([`super::craft`]): the steamers that began on the Grand Canal in 1881, and
//! the motor boats that took over from them.

use bevy::prelude::*;
use timefly_core::maritime::Hull;
use timefly_geom::{Builder, taper};

use super::KitHeights;
use super::below::painted;
use super::craft::{Craft, Finish, Layers, Lines, linear};

/// How a type of water bus looks.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    steam: bool,
    hull: [u8; 3],
    /// The band along the waterline.
    band: [u8; 3],
    house: [u8; 3],
    roof: [u8; 3],
}

const GLASS: [u8; 3] = [38, 50, 58];
const DECK: [u8; 3] = [116, 112, 104];
const RUBBER: [u8; 3] = [30, 30, 32];
const ORANGE: [u8; 3] = [226, 96, 32];
const CREAM: [u8; 3] = [234, 229, 212];
const TEAK: [u8; 3] = [118, 74, 42];

/// The funnel's height (m) over the deck: it goes under the Grand Canal's bridges.
const FUNNEL_M: f32 = 3.5;

/// The look of `type_id`; `None` for a type that isn't a water bus.
pub fn look(type_id: &str) -> Option<Look> {
    Some(match type_id {
        "steam-vaporetto" => Look {
            steam: true,
            hull: [28, 30, 34],
            band: [128, 38, 32],
            house: TEAK,
            roof: CREAM,
        },
        "vaporetto" => Look {
            steam: false,
            hull: [236, 234, 226],
            band: [34, 44, 52],
            house: [240, 239, 233],
            roof: [226, 226, 220],
        },
        _ => return None,
    })
}

/// A cabin between `from` and `to` (m) with a row of windows round it, under a roof.
struct Cabin {
    from: f32,
    to: f32,
    half: f32,
    foot: f32,
    height: f32,
    windows: usize,
}

impl Cabin {
    fn build(&self, gloss: &mut Layers, look: &Look) {
        let (long, middle) = (self.to - self.from, (self.to + self.from) / 2.0);
        let top = self.foot + self.height;
        gloss.of(look.house).cuboid(
            Vec3::new(middle, self.foot + self.height / 2.0, 0.0),
            Vec3::new(long, self.height, 2.0 * self.half),
            Quat::IDENTITY,
        );
        let glass = gloss.of(GLASS);
        let (sill, head) = (self.foot + 0.42 * self.height, top - 0.14 * self.height);
        let pane = long / self.windows as f32;
        for side in [-1.0, 1.0] {
            for k in 0..self.windows {
                let x = self.from + (k as f32 + 0.5) * pane;
                glass.cuboid(
                    Vec3::new(x, (sill + head) / 2.0, side * self.half),
                    Vec3::new(pane - 0.14, head - sill, 0.05),
                    Quat::IDENTITY,
                );
            }
        }
        for x in [self.from, self.to] {
            for side in [-0.5, 0.5] {
                glass.cuboid(
                    Vec3::new(x, (sill + head) / 2.0, side * self.half),
                    Vec3::new(0.05, head - sill, 0.82 * self.half),
                    Quat::IDENTITY,
                );
            }
        }
    }
}

/// A flat roof between `from` and `to`.
fn roof(b: &mut Builder, from: f32, to: f32, half: f32, y: f32) {
    b.cuboid(
        Vec3::new((from + to) / 2.0, y, 0.0),
        Vec3::new(to - from, 0.09, 2.0 * half),
        Quat::IDENTITY,
    );
}

/// The water bus of `type_id` with this hull; `None` for another type.
pub fn craft(type_id: &str, hull: &Hull) -> Option<Craft> {
    let look = look(type_id)?;
    let l = Lines {
        half_length_m: hull.length_m as f32 / 2.0,
        half_beam_m: hull.beam_m as f32 / 2.0,
        draft_m: hull.draft_m as f32,
        side_m: if look.steam { 0.75 } else { 0.68 },
        rise_m: if look.steam { [0.15, 0.5] } else { [0.1, 0.45] },
        rise_power: 2.6,
        rocker_m: hull.draft_m as f32 * 0.7,
        fullness: if look.steam { 4.0 } else { 7.0 },
        floor: 0.6,
        lopsided_m: 0.0,
    };
    let (mut gloss, mut matte, mut metal) =
        (Layers::default(), Layers::default(), Layers::default());
    l.skin(gloss.of(look.hull));
    // The band: a second skin low on the first.
    for side in [1.0f32, -1.0] {
        gloss.of(look.band).sheet(1, 20, |s, t| {
            let u = 0.98 * side * (2.0 * s - 1.0);
            let low = l.at(u, side, 0.45, -0.035);
            let high = l.at(u, side, 0.78, -0.035);
            high.lerp(low, t)
        });
    }
    l.deck(matte.of(DECK), -1.0, 1.0, 0.03);
    l.rail(matte.of(RUBBER), -0.985, 0.985, 0.1, 0.05);
    let deck = l.side_m;
    let half = l.half_beam_m;
    let (long, inner) = (l.half_length_m, half - 0.42);
    let mut exhaust = None;
    let top_m;
    if look.steam {
        // A long low saloon aft and a short one ahead, an awning over both, the funnel between.
        let saloon = |from: f32, to: f32, windows: usize| Cabin {
            from: from * long,
            to: to * long,
            half: inner - 0.1,
            foot: deck,
            height: 1.35,
            windows,
        };
        saloon(-0.62, -0.08, 6).build(&mut gloss, &look);
        saloon(0.2, 0.52, 4).build(&mut gloss, &look);
        let eaves = deck + 2.15;
        roof(
            gloss.of(look.roof),
            -0.7 * long,
            0.62 * long,
            inner + 0.1,
            eaves,
        );
        let posts = metal.of([70, 70, 74]);
        for k in 0..7 {
            let x = (-0.68 + 0.213 * k as f32) * long;
            for side in [-1.0, 1.0] {
                let foot = Vec3::new(x, deck, side * inner);
                posts.prism(foot, Vec3::new(x, eaves, side * inner), 0.03);
            }
        }
        let foot = Vec3::new(0.06 * long, deck, 0.0);
        let mouth = foot + Vec3::Y * FUNNEL_M;
        taper(gloss.of([24, 24, 26]), foot, mouth, 0.27, 0.24);
        taper(
            gloss.of([176, 44, 36]),
            foot + Vec3::Y * (FUNNEL_M - 0.8),
            foot + Vec3::Y * (FUNNEL_M - 0.5),
            0.265,
            0.262,
        );
        metal.of([190, 150, 70]).prism(
            foot + Vec3::new(0.45, 0.0, 0.3),
            foot + Vec3::new(0.45, 2.9, 0.3),
            0.05,
        );
        // The boiler's casing.
        gloss.of(look.house).cuboid(
            foot + Vec3::new(0.0, 0.5, 0.0),
            Vec3::new(1.9, 1.0, 1.3),
            Quat::IDENTITY,
        );
        exhaust = Some(mouth);
        top_m = mouth.y;
    } else {
        // Two glazed saloons with the open boarding deck between them, one roof over all.
        let cabin = |from: f32, to: f32, foot: f32, height: f32, windows: usize| Cabin {
            from: from * long,
            to: to * long,
            half: inner + 0.12,
            foot,
            height,
            windows,
        };
        cabin(-0.76, -0.06, deck - 0.1, 1.62, 8).build(&mut gloss, &look);
        cabin(0.24, 0.68, deck - 0.1, 1.62, 5).build(&mut gloss, &look);
        let eaves = deck + 1.98;
        // The raised wheelhouse at the front of the boarding deck.
        Cabin {
            from: 0.2 * long,
            to: 0.32 * long,
            half: 0.95,
            foot: deck + 1.3,
            height: 1.25,
            windows: 1,
        }
        .build(&mut gloss, &look);
        roof(
            gloss.of(look.roof),
            -0.79 * long,
            0.2 * long,
            inner + 0.24,
            deck + 1.57,
        );
        roof(
            gloss.of(look.roof),
            0.2 * long,
            0.71 * long,
            inner + 0.24,
            deck + 1.57,
        );
        roof(
            gloss.of(look.roof),
            0.18 * long,
            0.34 * long,
            1.08,
            eaves + 0.6,
        );
        let posts = metal.of([150, 152, 156]);
        for x in [-0.06, 0.09, 0.24] {
            for side in [-1.0, 1.0] {
                let at = Vec3::new(x * long, deck, side * (inner + 0.1));
                posts.prism(at, at + Vec3::Y * 1.55, 0.035);
            }
        }
        // Its rails, which slide aside at a stage.
        for side in [-1.0, 1.0] {
            for y in [0.5, 1.0] {
                let a = Vec3::new(-0.06 * long, deck + y, side * (inner + 0.1));
                posts.prism(a, Vec3::new(0.24 * long, a.y, a.z), 0.022);
            }
        }
        let rings = matte.of(ORANGE);
        for x in [-0.7, -0.3, 0.45] {
            for side in [-1.0, 1.0] {
                let at = Vec3::new(x * long, deck + 1.72, side * (inner + 0.05));
                rings.cuboid(at, Vec3::new(0.62, 0.16, 0.3), Quat::IDENTITY);
            }
        }
        top_m = eaves + 0.65;
    }
    let mut below = Builder::default();
    l.skin(&mut below);
    let body = [
        (Finish::Gloss, gloss.mesh()),
        (Finish::Matte, matte.mesh()),
        (Finish::Metal, metal.mesh()),
    ];
    Some(Craft {
        body: body
            .into_iter()
            .filter_map(|(f, m)| Some((f, m?)))
            .collect(),
        below: painted(&below, |_| linear(look.band)),
        crew: Vec::new(),
        heights: KitHeights {
            deck_m: deck + if look.steam { 1.35 } else { 1.6 },
            top_m,
            top_x_m: if look.steam { 0.06 } else { 0.26 } * long,
        },
        exhaust,
    })
}
