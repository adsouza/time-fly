//! Local +x follows the crossing, +z runs across the deck. Heights are
//! relative to the water or valley floor. All dimensions are in metres.
use super::*;
mod delhi;
mod heritage;
mod istanbul;
mod masonry;
mod metal;
mod modern;
mod montreal;
mod old_london;
mod suspension;
mod timber;

const OAK: Colour = [125, 81, 51];
const IRON: Colour = [73, 89, 95];
const GOLD: Colour = [230, 173, 53];
const SIDES: [f32; 2] = [-1., 1.];

pub(super) fn build(s: &mut Site, id: &str, ends: Option<[f32; 2]>) -> Option<()> {
    let name = id.strip_prefix("crossing-")?;
    build_part_1(s, name, ends)
        .or_else(|| build_part_2(s, name, ends))
        .or_else(|| build_part_3(s, name, ends))
        .or_else(|| build_more(s, name, ends))
}

fn build_part_1(s: &mut Site, name: &str, ends: Option<[f32; 2]>) -> Option<()> {
    match name {
        "stari-most" => masonry::mostar(s),
        "golden" => timber::golden(s),
        "kintai" => timber::kintai(s),
        "landwasser" => masonry::landwasser(s),
        "dom-luis" => metal::porto(s),
        "khaju" => masonry::khaju(s),
        "puente-nuevo" => masonry::ronda(s),
        "chengyang" => timber::chengyang(s),
        "victoria-falls" => metal::falls(s),
        "gateshead" => metal::gateshead(s),
        "jk" => metal::brasilia(s, ends),
        "vizcaya" => metal::vizcaya(s),
        _ => return None,
    }
    Some(())
}

fn build_part_2(s: &mut Site, name: &str, ends: Option<[f32; 2]>) -> Option<()> {
    match name {
        "octavio-frias" => metal::sao_paulo(s),
        "rialto" => masonry::rialto(s),
        "charles" => masonry::prague(s),
        "qeswachaka" => timber::grass(s),
        "akashi" => suspension::akashi(s),
        "bixby" => modern::bixby(s),
        "chain" => suspension::budapest(s),
        "henderson" => modern::henderson(s),
        "sheikh-zayed" => modern::zayed(s),
        "oresund" => modern::oresund(s),
        "howrah" => modern::howrah(s),
        "erasmus" => modern::erasmus(s, ends),
        _ => return None,
    }
    Some(())
}

fn build_part_3(s: &mut Site, name: &str, ends: Option<[f32; 2]>) -> Option<()> {
    match name {
        "nongriat" => heritage::nongriat(s),
        "dragon" => heritage::dragon(s),
        "clifton" => suspension::clifton(s),
        "huajiang" => suspension::huajiang(s),
        "sea-cliff" => modern::sea_cliff(s, ends),
        "maputo" => suspension::maputo(s, ends),
        "old-london" => old_london::build(s),
        "avignon" => heritage::avignon(s),
        _ => return None,
    }
    Some(())
}

fn build_more(s: &mut Site, name: &str, ends: Option<[f32; 2]>) -> Option<()> {
    istanbul::build(s, name)
        .or_else(|| delhi::build(s, name))
        .or_else(|| montreal::build(s, name, ends))
}

impl Site<'_> {
    // Triangulated web between two chords. Keep the fine diagonal
    // bracing visual only, as with the cables on suspension bridges.
    fn lattice(&mut self, c: Colour, r: f32, n: usize, at: impl Fn(f32) -> [Vec3; 2]) {
        for i in 0..n {
            let [[a, b], [p, q]] = [i, i + 1].map(|j| at(j as f32 / n as f32));
            self.beam(c, a, p, r);
            self.beam(c, b, q, r);
            if self.near() {
                self.rod(c, a, b, r * 0.6);
                if i % 2 == 0 {
                    self.rod(c, a, q, r * 0.65)
                } else {
                    self.rod(c, b, p, r * 0.65)
                }
            }
        }
    }
}
