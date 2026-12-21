//! Dated monuments and residential ensembles of historic towns. All lengths in metres.
//! Local +X follows the bearing in the catalogue, +Z points to its right.
use super::*;
mod africa;
mod andes;
mod asia;
mod maghreb;
mod maya;
mod mexico;
mod pueblos;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "uqba-mosque" => maghreb::uqba_mosque(s),
        "aghlabid-basins" => maghreb::aghlabid_basins(s),
        "chua-cau" => asia::chua_cau(s),
        "hoi-an-merchants" => asia::hoi_an_merchants(s),
        "wat-xieng-thong" => asia::wat_xieng_thong(s),
        "haw-kham" => asia::haw_kham(s),
        "nyatapola" => asia::nyatapola(s),
        "fifty-five-windows" => asia::fifty_five_windows(s),
        "jaisalmer-raj-mahal" => asia::jaisalmer_raj_mahal(s),
        "jaisalmer-jain" => asia::jaisalmer_jain(s),
        "pingyao-market-tower" => asia::pingyao_market_tower(s),
        "rishengchang" => asia::rishengchang(s),
        "cheomseongdae" => asia::cheomseongdae(s),
        "hwangnyongsa" => asia::hwangnyongsa(s),
        "daereungwon" => asia::daereungwon(s),
        "ghadames-roofs" => maghreb::ghadames_roofs(s),
        "djenne-market" => africa::djenne_market(s),
        "zanzibar-old-fort" => africa::zanzibar_old_fort(s),
        "beit-al-ajaib" => africa::beit_al_ajaib(s),
        "harar-jugol" => africa::harar_jugol(s),
        "baluarte-chapel" => africa::baluarte_chapel(s),
        "sao-sebastiao" => africa::sao_sebastiao(s),
        "saint-louis-cathedral" => africa::saint_louis_cathedral(s),
        "pont-faidherbe" => africa::pont_faidherbe(s),
        "al-qarawiyyin" => maghreb::al_qarawiyyin(s),
        "chouara" => maghreb::chouara(s),
        "lamu-fort" => africa::lamu_fort(s),
        "lamu-waterfront" => africa::lamu_waterfront(s),
        _ => return americas(s, id),
    }
    Some(())
}

fn americas(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "ollanta-temple-hill" => andes::ollanta_temple_hill(s),
        "ollanta-kancha" => andes::ollanta_kancha(s),
        "qorikancha" => andes::qorikancha(s),
        "cusco-cathedral" => andes::cusco_cathedral(s),
        "taos-north" => pueblos::taos_north(s),
        "taos-south" => pueblos::taos_south(s),
        "acoma-rows" => pueblos::acoma_rows(s),
        "san-estevan" => pueblos::san_estevan(s),
        "uxmal-magician" => maya::uxmal_magician(s),
        "uxmal-governor" => maya::uxmal_governor(s),
        "palenque-palace" => maya::palenque_palace(s),
        "palenque-cross" => maya::palenque_cross(s),
        "chan-chan-bandelier" => andes::chan_chan_bandelier(s),
        "spruce-tree-house" => pueblos::spruce_tree_house(s),
        "tetitla" => mexico::tetitla(s),
        "atetelco" => mexico::atetelco(s),
        "tikal-central-acropolis" => maya::tikal_central_acropolis(s),
        "tikal-group-g" => maya::tikal_group_g(s),
        _ => return None,
    }
    Some(())
}

const SAND: Colour = [206, 175, 127];
const LIME: Colour = [229, 220, 193];
const WOOD: Colour = [101, 60, 38];

/// Four separate wings leave the court open, including for collision.
fn court(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], depth: f32, base: f32, top: f32) {
    for sign in [-1., 1.] {
        s.block(c, [x, z + sign * (w - depth) * 0.5, l, depth], base, top);
        s.block(
            c,
            [x + sign * (l - depth) * 0.5, z, depth, w - 2. * depth],
            base,
            top,
        );
    }
}

fn dome(s: &mut Site, c: Colour, p: [f32; 2], base: f32, r: f32) {
    s.turn(
        c,
        p,
        &[
            (r, base),
            (r, base + 0.22 * r),
            (r * 0.85, base + 0.6 * r),
            (r * 0.52, base + 0.86 * r),
            (0., base + r),
        ],
    );
}

const GOLD: Colour = [227, 169, 58];
const SHADE: Colour = [54, 42, 34];

/// A tiled hip roof with a raised ridge parallel to the frontage.
fn hip(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, hi: f32) {
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(c, [x, z, l, w], lo, hi, [l * 0.74, 0.45]);
        if s.near() {
            s.block(c, [x, z, l * 0.8, 0.6], hi - 0.15, hi + 0.2);
        }
    });
}

/// Veranda floor and a row of slender posts. Leave the gallery itself clear.
fn gallery(s: &mut Site, c: Colour, [x, z, l, d]: [f32; 4], y: f32, h: f32, n: usize) {
    s.block(
        c,
        [x, z, l, d],
        y,
        (y + 0.35).max(crate::models::GROUND_TOP_M),
    );
    for i in 0..=n {
        let u = (i as f32 / n as f32 - 0.5) * (l - 0.6);
        s.block(c, [x + u, z + d * 0.4, 0.45, 0.45], y, y + h);
    }
    if s.near() {
        s.block(c, [x, z + d * 0.4, l, 0.2], y + 1., y + 1.25);
    }
}
