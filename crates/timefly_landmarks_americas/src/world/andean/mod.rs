//! Towns in the Andes, and the coast under them. Earthquakes keep joining in.
use super::antillas::{TILES, hut, palm};
use super::carib::boat;
use super::virreinal::{
    LIME, OAK, PANE, PAVING, SIDES, Tier, Tower, body, cornice, cross, dome, folk, pane, tone,
};
use super::*;

mod arequipa;
mod castro;
mod cuenca;
mod finca;
mod humberstone;
mod mompox;
mod quito;
mod sewell;
mod sucre;
mod valparaiso;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "quito-compania" => quito::compania(s),
        "cuenca-new-cathedral" => cuenca::cathedral(s),
        "arequipa-cathedral" => arequipa::cathedral(s),
        "sucre-cathedral" => sucre::cathedral(s),
        "mompox-santa-barbara" => mompox::church(s),
        "salento-coffee-farm" => finca::farm(s),
        "valparaiso-ascensor-concepcion" => valparaiso::funicular(s),
        "castro-san-francisco" => castro::church(s),
        "sewell-staircase" => sewell::town(s),
        "humberstone-theatre" => humberstone::plaza(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// Lumps of what used to be something, in a rough circle.
fn rubble(s: &mut Site, c: Colour, p: Vec2, r: f32, lo: f32) {
    for i in 0..s.steps(14, 8, 4) {
        let v = Vec2::from_angle(2.4 * i as f32) * r * ((i as f32 + 0.5) / 14.).sqrt();
        s.block(
            tone(c, (i % 4) as i32 * 6 - 10),
            [p.x + v.x, p.y + v.y, 1.6 + 0.5 * (i % 3) as f32, 1.3],
            lo,
            lo + 0.8 + 0.4 * (i % 3) as f32,
        );
    }
}

/// A flag on a pole, in bands from the top down.
fn banner(s: &mut Site, p: Vec2, y: f32, bands: &[Colour]) {
    s.beam(LIME, point(p, y), point(p, y + 9.), 0.12);
    s.m.flags.push(timefly_landmarks_kit::flags::Flag::new(
        point(p, y + 8.7),
        4.0,
        2.7,
        0.13,
        timefly_landmarks_kit::flags::Pattern::HorizontalStripes(
            bands.iter().map(|&c| (c, 1)).collect(),
        ),
    ));
}

/// A window with a frame, square, on a wall.
pub(super) fn sash(s: &mut Site, c: Colour, at: Vec3, out: Vec2, [w, h]: [f32; 2]) {
    pane(s, c, at - Vec3::Y * 0.15, out, [w + 0.4, h + 0.3]);
    pane(s, PANE, at + point(0.06 * out, 0.), out, [w, h]);
}
