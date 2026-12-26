//! World-site landmark builders (art).

pub use crate::prelude::*;
pub use timefly_landmarks_kit::finished;
pub use timefly_landmarks_kit::world::{
    BRICK, Colour, DARK, FOUNDED_BELOW_M, Finish, GLASS, GRASS, Lod, METAL, Model, PALE, PI, RED,
    STONE, TAU, TILE, WATER, WHITE, castles, face, persia_later, point, prism, prism_colliders,
    radial, wire,
};
pub use timefly_landmarks_kit::world::{
    anatolia, falls, greek, holy_land, italy, maya, mining, persia, stations,
};

use std::ops::{Deref, DerefMut};

mod architecture;
mod churches;
mod cordoba;
mod florence;
mod monastery;
mod mosques;
mod parks;
mod rock_art;
mod temples;
mod theme_parks;

/// Thin wrapper around `timefly_landmarks_kit::world::Site` so this crate can attach its own
/// inherent `impl Site<'_>` methods.
pub struct Site<'a>(pub timefly_landmarks_kit::world::Site<'a>);

impl<'a> Deref for Site<'a> {
    type Target = timefly_landmarks_kit::world::Site<'a>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Site<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<'a> Site<'a> {
    pub fn new(lod: Lod, phase: Option<&'a str>, founded: bool) -> Self {
        Self(timefly_landmarks_kit::world::Site::new(lod, phase, founded))
    }

    pub fn with_finish(&mut self, finish: Finish, f: impl FnOnce(&mut Self)) {
        let previous = self.0.m.set_finish(finish);
        f(self);
        self.0.m.set_finish(previous);
    }
    // FWD_BEGIN
    pub fn placed(&mut self, at: Vec2, yaw: f32, f: impl FnOnce(&mut Self)) {
        let before = std::mem::take(&mut self.0.m);
        f(self);
        let laid = std::mem::replace(&mut self.0.m, before);
        self.0.m.extend_placed(laid, at, yaw);
    }
    pub fn full(&self) -> bool {
        self.0.full()
    }
    pub fn near(&self) -> bool {
        self.0.near()
    }
    pub fn steps(&self, a0: usize, a1: usize, a2: usize) -> usize {
        self.0.steps(a0, a1, a2)
    }
    pub fn block(&mut self, a0: Colour, a1: [f32; 4], a2: f32, a3: f32) {
        self.0.block(a0, a1, a2, a3)
    }
    pub fn foot(&self, a0: f32) -> f32 {
        self.0.foot(a0)
    }
    pub fn taper(&mut self, a0: Colour, a1: [f32; 4], a2: f32, a3: f32, a4: [f32; 2]) {
        self.0.taper(a0, a1, a2, a3, a4)
    }
    pub fn turn(&mut self, a0: Colour, a1: [f32; 2], a2: &[(f32, f32)]) {
        self.0.turn(a0, a1, a2)
    }
    pub fn polygon(&mut self, a0: Colour, a1: &[Vec2], a2: f32, a3: f32) {
        self.0.polygon(a0, a1, a2, a3)
    }
    pub fn rod(&mut self, a0: Colour, a1: Vec3, a2: Vec3, a3: f32) {
        self.0.rod(a0, a1, a2, a3)
    }
    pub fn beam(&mut self, a0: Colour, a1: Vec3, a2: Vec3, a3: f32) {
        self.0.beam(a0, a1, a2, a3)
    }
    pub fn loft(&mut self, a0: Colour, a1: Vec3, a2: Vec3, a3: Vec2) {
        self.0.loft(a0, a1, a2, a3)
    }
    pub fn ring(&mut self, a0: Colour, a1: Vec2, a2: [f32; 2], a3: f32, a4: f32) {
        self.0.ring(a0, a1, a2, a3, a4)
    }
    pub fn shell(&mut self, a0: Colour, a1: usize, a2: usize, a3: impl Fn(f32, f32) -> Vec3) {
        self.0.shell(a0, a1, a2, a3)
    }
    pub fn roundel(&mut self, a0: Colour, a1: [f32; 2], a2: &[(f32, f32)]) {
        self.0.roundel(a0, a1, a2)
    }
    pub fn dome_on(&mut self, a0: Colour, a1: [f32; 2], a2: f32, a3: f32, a4: f32) {
        self.0.dome_on(a0, a1, a2, a3, a4)
    }
    pub fn stairs(&mut self, a0: [f32; 4], a1: f32, a2: f32) {
        self.0.stairs(a0, a1, a2)
    }
    pub fn colonnade(&mut self, a0: Colour, a1: [f32; 3], a2: f32, a3: f32, a4: usize, a5: f32) {
        self.0.colonnade(a0, a1, a2, a3, a4, a5)
    }
    pub fn pavilion(&mut self, a0: [f32; 4], a1: f32, a2: f32, a3: Colour) {
        self.0.pavilion(a0, a1, a2, a3)
    }
    pub fn figure(&mut self, a0: Colour, a1: Vec2, a2: f32, a3: f32) {
        self.0.figure(a0, a1, a2, a3)
    }
    pub fn gable(&mut self, a0: Colour, a1: [f32; 4], a2: f32, a3: f32) {
        self.0.gable(a0, a1, a2, a3)
    }
    pub fn heap(&mut self, a0: Vec2, a1: f32, a2: impl Fn(Vec2) -> f32) {
        self.0.heap(a0, a1, a2)
    }
    pub fn relief(&mut self, a0: Colour, a1: Vec3, a2: Vec2, a3: &[Vec2], a4: f32) {
        self.0.relief(a0, a1, a2, a3, a4)
    }
    pub fn post(&mut self, a0: Colour, a1: Vec2, a2: &[(f32, f32)], a3: usize) {
        self.0.post(a0, a1, a2, a3)
    }
    pub fn room(&mut self, a0: Colour, a1: [f32; 4], a2: f32, a3: [f32; 2], a4: [[f32; 2]; 4]) {
        self.0.room(a0, a1, a2, a3, a4)
    }
    pub fn tree(&mut self, a0: Vec2, a1: f32, a2: f32) {
        self.0.tree(a0, a1, a2)
    }
    pub fn door_frame(&mut self, a0: Colour, a1: Vec2, a2: bool, a3: f32, a4: [f32; 2]) {
        self.0.door_frame(a0, a1, a2, a3, a4)
    }
    pub fn teeth(&mut self, a0: Colour, a1: [f32; 4], a2: f32, a3: f32) {
        self.0.teeth(a0, a1, a2, a3)
    }
    pub fn climb(&mut self, a0: Colour, a1: Vec3, a2: Vec3, a3: f32, a4: f32) {
        self.0.climb(a0, a1, a2, a3, a4)
    }
    pub fn cupola(&mut self, a0: Colour, a1: Vec2, a2: f32, a3: f32, a4: f32) {
        self.0.cupola(a0, a1, a2, a3, a4)
    }
    pub fn bay(&mut self, a0: Colour, a1: Vec2, a2: f32, a3: [f32; 3], a4: [f32; 2], a5: bool) {
        self.0.bay(a0, a1, a2, a3, a4, a5)
    }
    pub fn pierced(&mut self, a0: Colour, a1: Vec3, a2: Vec2, a3: &[Vec2], a4: f32) {
        self.0.pierced(a0, a1, a2, a3, a4)
    }
    pub fn rock_skin(
        &mut self,
        a0: impl Fn(Vec3) -> f32,
        a1: [Vec3; 2],
        a2: f32,
        a3: [Colour; 3],
        a4: Option<(f32, Colour)>,
    ) {
        self.0.rock_skin(a0, a1, a2, a3, a4)
    }
    pub fn solid_rock(&mut self, a0: Vec2, a1: f32, a2: f32, a3: impl Fn(Vec3) -> f32) {
        self.0.solid_rock(a0, a1, a2, a3)
    }
    pub fn waterfall(&mut self, a0: falls::Fall) {
        self.0.waterfall(a0)
    }
    pub fn order_column(
        &mut self,
        a0: Colour,
        a1: greek::order::Order,
        a2: Vec2,
        a3: f32,
        a4: [f32; 2],
        a5: f32,
    ) {
        self.0.order_column(a0, a1, a2, a3, a4, a5)
    }
    pub fn broken(&mut self, a0: Colour, a1: [f32; 4], a2: f32, a3: f32) {
        self.0.broken(a0, a1, a2, a3)
    }
    pub fn iwan(&mut self, a0: Colour, a1: persia_later::Iwan) {
        self.0.iwan(a0, a1)
    }
    pub fn panel(&mut self, a0: Colour, a1: Vec2, a2: Vec2, a3: [f32; 2], a4: f32) {
        self.0.panel(a0, a1, a2, a3, a4)
    }
    pub fn blind(&mut self, a0: Colour, a1: [Vec2; 2], a2: Vec2, a3: usize, a4: [f32; 3]) {
        self.0.blind(a0, a1, a2, a3, a4)
    }
    pub fn onion(&mut self, a0: Colour, a1: Vec2, a2: f32, a3: [f32; 2], a4: f32) {
        self.0.onion(a0, a1, a2, a3, a4)
    }
    pub fn spire(&mut self, a0: Colour, a1: Colour, a2: Vec2, a3: [f32; 3]) {
        self.0.spire(a0, a1, a2, a3)
    }
    pub fn cupolas(
        &mut self,
        a0: Colour,
        a1: [f32; 4],
        a2: f32,
        a3: f32,
        a4: impl Fn(Vec2) -> bool,
    ) {
        self.0.cupolas(a0, a1, a2, a3, a4)
    }
    pub fn cypress(&mut self, a0: Vec2, a1: f32, a2: f32) {
        self.0.cypress(a0, a1, a2)
    }
    pub fn strewn(&mut self, a0: Colour, a1: [f32; 4], a2: f32, a3: usize, a4: f32) {
        self.0.strewn(a0, a1, a2, a3, a4)
    }
    pub fn lights(&mut self, a0: Colour, a1: Vec3, a2: Vec2, a3: [f32; 2], a4: [f32; 2]) {
        self.0.lights(a0, a1, a2, a3, a4)
    }
    pub fn boulder(&mut self, a0: Colour, a1: Vec2, a2: f32, a3: f32) {
        self.0.boulder(a0, a1, a2, a3)
    }
    pub fn gabled(&mut self, a0: Colour, a1: [f32; 4], a2: [f32; 2]) {
        self.0.gabled(a0, a1, a2)
    }
    pub fn ridged(&mut self, a0: Colour, a1: [f32; 4], a2: f32, a3: f32) {
        self.0.ridged(a0, a1, a2, a3)
    }
    pub fn rooms_broken(&mut self, a0: Colour, a1: [f32; 4], a2: f32, a3: f32) {
        self.0.rooms_broken(a0, a1, a2, a3)
    }
    pub fn standing(&mut self, a0: Colour, a1: Vec2, a2: Vec2, a3: f32, a4: f32) {
        self.0.standing(a0, a1, a2, a3, a4)
    }
    pub fn gateway(&mut self, a0: Colour, a1: Vec2, a2: [f32; 2], a3: [f32; 2], a4: &[[f32; 3]]) {
        self.0.gateway(a0, a1, a2, a3, a4)
    }
    pub fn smooth_column(&mut self, a0: Colour, a1: Vec2, a2: f32, a3: [f32; 2]) {
        self.0.smooth_column(a0, a1, a2, a3)
    }
    pub fn stump(&mut self, a0: Colour, a1: Vec2, a2: f32, a3: [f32; 2], a4: f32) {
        self.0.stump(a0, a1, a2, a3, a4)
    }
    pub fn row(&mut self, a0: Colour, a1: [Vec2; 2], a2: usize, a3: f32, a4: [f32; 2], a5: f32) {
        self.0.row(a0, a1, a2, a3, a4, a5)
    }
    pub fn bow(
        &mut self,
        a0: Colour,
        a1: Vec2,
        a2: [f32; 2],
        a3: [f32; 2],
        a4: usize,
        a5: [f32; 2],
    ) {
        self.0.bow(a0, a1, a2, a3, a4, a5)
    }
    pub fn crag(&mut self, a0: &[Colour], a1: &[(Vec<Vec2>, f32)], a2: f32, a3: f32) {
        self.0.crag(a0, a1, a2, a3)
    }
    pub fn rooms_left(&mut self, a0: Colour, a1: [f32; 4], a2: [usize; 2], a3: f32, a4: [f32; 2]) {
        self.0.rooms_left(a0, a1, a2, a3, a4)
    }
    pub fn yard_house(&mut self, a0: Colour, a1: [f32; 4], a2: f32, a3: [f32; 2]) {
        self.0.yard_house(a0, a1, a2, a3)
    }
    pub fn mound(&mut self, a0: Colour, a1: &[(f32, f32)], a2: f32) {
        self.0.mound(a0, a1, a2)
    }
    pub fn houses(&mut self, a0: [f32; 4], a1: f32, a2: f32, a3: f32, a4: impl Fn(Vec2) -> bool) {
        self.0.houses(a0, a1, a2, a3, a4)
    }
    pub fn slab_round(&mut self, a0: Colour, a1: [f32; 4], a2: &[[f32; 4]], a3: f32, a4: f32) {
        self.0.slab_round(a0, a1, a2, a3, a4)
    }
    pub fn land(
        &mut self,
        a0: Vec2,
        a1: [usize; 2],
        a2: impl Fn(Vec2) -> f32,
        a3: impl Fn(Vec2, f32) -> Option<Colour>,
    ) {
        self.0.land(a0, a1, a2, a3)
    }
    pub fn seated(&mut self, a0: Colour, a1: Vec2, a2: Vec2, a3: f32, a4: f32) {
        self.0.seated(a0, a1, a2, a3, a4)
    }
    pub fn crest(&mut self, a0: Colour, a1: Vec3, a2: Vec2, a3: &[Vec2], a4: f32) {
        self.0.crest(a0, a1, a2, a3, a4)
    }
    pub fn roadway(&mut self, a0: Colour, a1: [f32; 2], a2: usize, a3: impl Fn(f32) -> Vec3) {
        self.0.roadway(a0, a1, a2, a3)
    }
    pub fn arch_bay(&mut self, a0: Colour, a1: [f32; 4], a2: f32, a3: f32, a4: f32) {
        self.0.arch_bay(a0, a1, a2, a3, a4)
    }
    pub fn range(&mut self, a0: [Colour; 2], a1: [f32; 4], a2: f32, a3: f32) {
        self.0.range(a0, a1, a2, a3)
    }
    pub fn fallen(&mut self, a0: Colour, a1: Vec2, a2: Vec2, a3: f32, a4: f32, a5: usize) {
        self.0.fallen(a0, a1, a2, a3, a4, a5)
    }
    pub fn finial(&mut self, a0: Colour, a1: Vec2, a2: f32, a3: f32) {
        self.0.finial(a0, a1, a2, a3)
    }
    pub fn patch(&mut self, a0: Colour, a1: Vec3, a2: Vec2, a3: [f32; 2], a4: [f32; 2]) {
        self.0.patch(a0, a1, a2, a3, a4)
    }
    pub fn forest(
        &mut self,
        a0: [f32; 4],
        a1: usize,
        a2: [f32; 2],
        a3: impl Fn(Vec2) -> Option<f32>,
    ) {
        self.0.forest(a0, a1, a2, a3)
    }
    pub fn arc(
        &mut self,
        a0: Colour,
        a1: Vec2,
        a2: [f32; 2],
        a3: [f32; 2],
        a4: usize,
        a5: [f32; 2],
    ) {
        self.0.arc(a0, a1, a2, a3, a4, a5)
    }
    pub fn round_wall(
        &mut self,
        a0: Colour,
        a1: Vec2,
        a2: [f32; 2],
        a3: [f32; 2],
        a4: f32,
        a5: f32,
    ) {
        self.0.round_wall(a0, a1, a2, a3, a4, a5)
    }
    pub fn cone(&mut self, a0: Vec2, a1: f32, a2: [f32; 2]) {
        self.0.cone(a0, a1, a2)
    }
    pub fn half_round(&mut self, a0: Colour, a1: [f32; 4], a2: [f32; 2], a3: f32, a4: bool) {
        self.0.half_round(a0, a1, a2, a3, a4)
    }
    // FWD_END
}

fn build_direct_0(s: &mut Site, id: &str) -> bool {
    match id {
        "hallgrimskirkja" => churches::hallgrimskirkja(s),
        "las-lajas" => churches::las_lajas(s),
        "cctv-headquarters" => architecture::cctv_headquarters(s),
        "tjibaou-centre" => architecture::tjibaou_centre(s),
        "kizhi" => churches::kizhi(s),
        "florence-duomo" => churches::florence_duomo(s),
        "yamoussoukro" => churches::yamoussoukro(s),
        "cologne-cathedral" => churches::cologne_cathedral(s),
        "maringa-cathedral" => churches::maringa_cathedral(s),
        "saint-joseph-oratory" => churches::saint_joseph_oratory(s),
        "paoay-church" => churches::paoay_church(s),
        "good-shepherd-tekapo" => churches::good_shepherd_tekapo(s),
        "saint-mary-tokyo" => churches::saint_mary_tokyo(s),
        "saint-mary-sydney" => churches::saint_mary_sydney(s),
        "saint-mary-sf" => churches::saint_mary_sf(s),
        "ronchamp" => churches::ronchamp(s),
        _ => return false,
    }
    true
}
fn build_direct_1(s: &mut Site, id: &str) -> bool {
    match id {
        "georgetown-cathedral" => churches::georgetown_cathedral(s),
        "voto-nacional" => churches::voto_nacional(s),
        "mac-niteroi" => architecture::mac_niteroi(s),
        "guggenheim-bilbao" => architecture::guggenheim_bilbao(s),
        "zeitz-mocaa" => architecture::zeitz_mocaa(s),
        "habitat-67" => architecture::habitat_67(s),
        "fallingwater" => architecture::fallingwater(s),
        "heydar-aliyev-centre" => architecture::heydar_aliyev_centre(s),
        "louvre-abu-dhabi" => architecture::louvre_abu_dhabi(s),
        "qatar-national-museum" => architecture::qatar_national_museum(s),
        "twa-flight-center" => architecture::twa_flight_center(s),
        "casa-mila" => architecture::casa_mila(s),
        "masp" => architecture::masp(s),
        "dhaka-parliament" => architecture::dhaka_parliament(s),
        "bibliotheca-alexandrina" => architecture::bibliotheca_alexandrina(s),
        "elbphilharmonie" => architecture::elbphilharmonie(s),
        _ => return false,
    }
    true
}
fn build_direct_2(s: &mut Site, id: &str) -> bool {
    match id {
        "gardens-by-the-bay" => parks::gardens_by_the_bay(s),
        "park-guell" => parks::park_guell(s),
        "samarra" => mosques::samarra(s),
        "kailasa-ellora" => temples::kailasa_ellora(s),
        "wat-arun" => temples::wat_arun(s),
        "high-line" => parks::high_line(s),
        "ibirapuera" => parks::ibirapuera(s),
        "sheikh-zayed" => mosques::sheikh_zayed(s),
        "faisal" => mosques::faisal(s),
        "meenakshi" => temples::meenakshi(s),
        "kinkaku-ji" => temples::kinkaku_ji(s),
        "chapultepec" => parks::chapultepec(s),
        "kirstenbosch" => parks::kirstenbosch(s),
        "xian-mosque" => mosques::xian_mosque(s),
        "kiyomizu" => temples::kiyomizu(s),
        "qufu" => temples::qufu(s),
        _ => return false,
    }
    true
}
fn build_direct_3(s: &mut Site, id: &str) -> bool {
    match id {
        "al-azhar" => parks::al_azhar(s),
        "kenrokuen" => parks::kenrokuen(s),
        "omar-ali" => mosques::omar_ali(s),
        "istiqlal" => mosques::istiqlal(s),
        "hanging-temple" => temples::hanging_temple(s),
        "bulguksa" => temples::bulguksa(s),
        "butchart" => parks::butchart(s),
        "summer-palace" => parks::summer_palace(s),
        "ibn-tulun" => mosques::ibn_tulun(s),
        "touba" => mosques::touba(s),
        "ulun-danu" => temples::ulun_danu(s),
        "la-villette" => parks::la_villette(s),
        "keukenhof" => parks::keukenhof(s),
        "selimiye" => mosques::selimiye(s),
        "philae" | "philae-original" => temples::philae(s),
        "hatshepsut" => temples::hatshepsut(s),
        _ => return false,
    }
    true
}
fn build_direct_4(s: &mut Site, id: &str) -> bool {
    match id {
        "sydney-garden" => parks::sydney_garden(s),
        "majorelle" => parks::majorelle(s),
        "cordoba" => mosques::cordoba(s),
        "jama-masjid" => mosques::jama_masjid(s),
        "bacchus" => temples::bacchus(s),
        "inscriptions" => temples::inscriptions(s),
        "cosmic-speculation" => parks::cosmic_speculation(s),
        "parque-amor" => parks::parque_amor(s),
        "west-sumatra" => mosques::west_sumatra(s),
        "bobo-dioulasso" => mosques::bobo_dioulasso(s),
        "paro-taktsang" => temples::paro_taktsang(s),
        "concordia" => temples::concordia(s),
        "disneyland-matterhorn" => theme_parks::disneyland_matterhorn(s),
        "epcot-sphere" => theme_parks::epcot_sphere(s),
        "islands-coaster" => theme_parks::islands_coaster(s),
        "disneysea-volcano" => theme_parks::disneysea_volcano(s),
        _ => return false,
    }
    true
}
fn build_direct_5(s: &mut Site, id: &str) -> bool {
    match id {
        "efteling-entrance" => theme_parks::efteling_entrance(s),
        "tivoli-flyer" => theme_parks::tivoli_flyer(s),
        "ferrari-world" => theme_parks::ferrari_world(s),
        "lotte-adventure" => theme_parks::lotte_adventure(s),
        _ => return false,
    }
    true
}
fn build_fallback_0(s: &mut Site, id: &str, ends: Option<[f32; 2]>) -> Option<()> {
    let _ = ends;
    rock_art::build(s, id)
}

pub fn build_direct(
    id: &str,
    phase: Option<&str>,
    ends: Option<[f32; 2]>,
    lod: Lod,
) -> Option<Model> {
    let mut s = Site::new(lod, phase, id.starts_with("crossing-"));
    let _ = ends;
    if build_direct_0(&mut s, id) {
        return Some(s.0.m);
    }
    if build_direct_1(&mut s, id) {
        return Some(s.0.m);
    }
    if build_direct_2(&mut s, id) {
        return Some(s.0.m);
    }
    if build_direct_3(&mut s, id) {
        return Some(s.0.m);
    }
    if build_direct_4(&mut s, id) {
        return Some(s.0.m);
    }
    if build_direct_5(&mut s, id) {
        return Some(s.0.m);
    }
    None
}
pub fn build_fallback(
    id: &str,
    phase: Option<&str>,
    ends: Option<[f32; 2]>,
    lod: Lod,
) -> Option<Model> {
    let mut s = Site::new(lod, phase, id.starts_with("crossing-"));
    if build_fallback_0(&mut s, id, ends).is_some() {
        return Some(s.0.m);
    }
    None
}
#[cfg(test)]
pub fn build(id: &str, phase: Option<&str>, ends: Option<[f32; 2]>, lod: Lod) -> Option<Model> {
    build_direct(id, phase, ends, lod).or_else(|| build_fallback(id, phase, ends, lod))
}

pub fn abbey(p: &timefly_core::landmarks::params::monuments::Monastery, lod: Lod) -> Option<Model> {
    let mut s = Site::new(lod, None, false);
    monastery::draw(&mut s, p)?;
    Some(s.0.m)
}

#[allow(dead_code)]
#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::landmarks::params::Params;
    use timefly_core::landmarks::standing_at;
    use timefly_core::landmarks::table::shipped;

    pub(super) fn at_lod(id: &str, year: i32, lod: Lod) -> Model {
        let e = shipped().entries.iter().find(|e| e.id == id).unwrap();
        let stage = standing_at(e, YearsBp::of_year(year)).unwrap();
        let Params::WorldSite(ws) = &stage.params else {
            panic!("{id} is not a world site");
        };
        super::build(&ws.site, ws.phase.as_deref(), None, lod).unwrap()
    }

    pub(super) fn at(id: &str, year: i32) -> Model {
        at_lod(id, year, Lod::Full)
    }

    pub(super) fn occupied(m: &Model, x: f32, y: f32, z: f32) -> bool {
        m.colliders
            .iter()
            .any(|b| (Vec3::new(x, y, z) - b.centre).abs().cmple(b.half).all())
    }
}
