//! Brazil: gold towns, sugar towns, a theatre in the forest and a church like a wave.
use super::andean::sash;
use super::antillas::{TILES, hut, palm};
use super::carib::boat;
use super::virreinal::{LIME, OAK, PANE, PAVING, SIDES, Tier, Tower, cross, folk, pane, tone};
use super::*;

mod congonhas;
mod diamantina;
mod goias;
mod manaus;
mod olinda;
mod ouro_preto;
mod pampulha;
mod salvador;
mod sao_cristovao;
mod sao_luis;
mod sitio;
mod valongo;

const WHITE: Colour = [244, 243, 238];
const SOAPSTONE: Colour = [150, 158, 146];
const WATER: Colour = [70, 118, 128];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "ouro-preto-sao-francisco" => ouro_preto::church(s),
        "olinda-se" => olinda::cathedral(s),
        "elevador-lacerda" => salvador::lift(s),
        "congonhas-bom-jesus" => congonhas::sanctuary(s),
        "sao-luis-tiled-houses" => sao_luis::street(s),
        "diamantina-casa-da-gloria" => diamantina::bridge(s),
        "goias-cora-coralina" => goias::house(s),
        "sao-francisco-square" => sao_cristovao::square(s),
        "pampulha-sao-francisco" => pampulha::church(s),
        "cais-do-valongo" => valongo::wharf(s),
        "teatro-amazonas" => manaus::theatre(s),
        "sitio-burle-marx" => sitio::garden(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A long house with a tiled roof and a row of windows on every floor, front and back.
fn town_house(
    s: &mut Site,
    [wall, trim]: [Colour; 2],
    [x, z, l, w]: [f32; 4],
    floors: usize,
    n: usize,
) {
    let hi = 3.7 * floors as f32 + 0.5;
    s.block(wall, [x, z, l, w], 0., hi);
    s.block(trim, [x, z, l + 0.3, w + 0.3], hi - 0.5, hi);
    s.ridged(TILES, [x, z, l + 1.4, w + 1.4], hi - 0.1, 0.24 * w);
    for v in [Vec2::Y, Vec2::NEG_Y] {
        for f in 0..floors {
            for i in 0..n {
                let q = x + l * ((i as f32 + 0.5) / n as f32 - 0.5);
                let door = f == 0 && i % 2 == n / 2 % 2;
                let y = 3.7 * f as f32 + if door { 0.6 } else { 1.5 };
                sash(
                    s,
                    trim,
                    Vec3::new(q, y, z + (0.5 * w + 0.03) * v.y),
                    v,
                    [1.2, if door { 2.6 } else { 1.7 }],
                );
            }
        }
    }
}

/// A white church with stone edges: `x` runs from its front to its back.
pub(super) fn plain_church(s: &mut Site, trim: Colour, [a, b, w, h]: [f32; 4]) {
    let [m, l] = [0.5 * (a + b), b - a];
    s.block(WHITE, [m, 0., l, w], 0., h);
    s.block(trim, [m, 0., l + 0.5, w + 0.5], h - 0.5, h);
    s.ridged(TILES, [m, 0., l + 1., w + 1.6], h - 0.1, 0.27 * w);
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for x in [a, b] {
            s.block(trim, [x, 0.5 * w * side, 1.1, 1.1], 0., h);
        }
        for i in 0..4 {
            let x = a + l * (i as f32 + 0.7) / 4.4;
            sash(
                s,
                trim,
                Vec3::new(x, 0.55 * h, (0.5 * w + 0.03) * side),
                v,
                [1.5, 0.22 * h],
            );
        }
    }
}
