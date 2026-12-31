//! The islands and coasts that Britain and the Netherlands held: dockyards, forts, two towns that floated or
//! sank, and buildings made of whatever there was.
use super::antillas::{ROCK, THATCH, TILES, TURF, gun, hut, palm, parapet};
use super::virreinal::{LIME, OAK, PANE, PAVING, SIDES, cornice, cross, folk, pane, tone};
use super::*;

mod bermuda;
mod bridgetown;
mod brimstone;
mod coro;
mod dockyard;
mod paramaribo;
mod port_royal;
mod savanne;
mod willemstad;

pub(super) use dockyard::boat;

/// Bricks that came over in ships as ballast.
const BRICK: Colour = [168, 98, 76];
const CORAL: Colour = [222, 208, 176];
pub(super) const SHINGLE: Colour = [116, 108, 102];
const SEA: Colour = [58, 112, 134];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "bridgetown-parliament" => bridgetown::parliament(s),
        "nelsons-dockyard" => dockyard::yard(s),
        "brimstone-hill" => brimstone::fortress(s),
        "port-royal" => port_royal::town(s),
        "st-peters-bermuda" => bermuda::church(s),
        "willemstad-handelskade" => willemstad::harbour(s),
        "paramaribo-cathedral" => paramaribo::cathedral(s),
        "jodensavanne-synagogue" => savanne::synagogue(s),
        "coro-san-clemente" => coro::church(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A row of windows with louvred shutters, along a wall from `a` to `b` that faces `out`.
pub(super) fn louvres(
    s: &mut Site,
    c: Colour,
    [a, b]: [Vec2; 2],
    out: Vec2,
    y: f32,
    n: usize,
    [w, h]: [f32; 2],
) {
    for i in 0..n {
        let q = a.lerp(b, (i as f32 + 0.5) / n as f32);
        pane(s, LIME, point(q, y - 0.15), out, [w + 0.4, h + 0.3]);
        pane(s, c, point(q + 0.06 * out, y), out, [w, h]);
        if s.near() {
            for k in 1..6 {
                pane(
                    s,
                    tone(c, -22),
                    point(q + 0.1 * out, y + h * k as f32 / 6.),
                    out,
                    [0.86 * w, 0.06],
                );
            }
        }
    }
}

/// A gravestone lying flat, which is how these people did it.
fn slab(s: &mut Site, c: Colour, p: Vec2, long: f32) {
    s.block(c, [p.x, p.y, long, 0.46 * long], 0., 0.64);
    s.block(tone(c, -26), [p.x, p.y, 0.8 * long, 0.3 * long], 0.6, 0.67);
}
