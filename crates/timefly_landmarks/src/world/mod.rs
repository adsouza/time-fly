//! Site-specific architecture. Plans use [x, z, length, width] in metres and
//! absolute elevations above the site datum. The catalog selects the visible phase.
use super::castles::{self, Colour, PALE, RED, STONE, TILE, WHITE};
use super::models::{Finish, Lod, Model};
use super::parts::{face, prism, prism_colliders, wire};
use crate::prelude::*;
use std::f32::consts::{PI, TAU};
#[macro_use]
mod finished;
mod abu_qir;
mod africa;
mod alexandria;
mod amarna;
mod anahuac;
mod anatolia;
mod andes;
mod angkor;
mod architecture;
mod babylon;
mod beijing;
mod blue_lagoon;
mod brasilia_cathedral;
mod cairo;
mod campuses;
mod caral;
mod catalhoyuk;
mod china;
mod churches;
mod city;
mod colleges;
mod cordoba;
mod crossings;
mod damascus;
mod delhi;
mod europe;
mod falls;
mod falun;
mod famous;
mod florence;
mod forts;
mod grand_central;
mod great_court;
mod greek;
mod hallstatt;
mod hanoi;
mod hassan_ii;
mod hattusa;
mod historic;
mod holy_land;
mod indus;
mod intrepid;
mod isfahan;
mod italy;
mod japan;
mod jordan;
mod khewra;
mod khmer_cham;
mod khorsabad;
mod knossos;
mod konark;
mod korea;
mod lanka;
mod levant;
mod lima;
mod linzi;
mod llechwedd;
mod lotus;
mod mandirs;
mod mari;
mod maya;
mod medieval;
mod mexico;
mod mining;
mod monastery;
mod mosques;
mod mycenae;
mod naica;
mod nimrud;
mod nineveh;
mod nusantara;
mod old_timers;
mod parks;
mod persia;
mod potosi;
mod rain_forest;
mod rajput;
mod registan;
mod reichstag;
mod rock_art;
mod romans;
mod salt_cathedral;
mod sedlec;
mod shah_mosque;
mod siam_viet;
mod sistine;
mod st_elijah;
mod st_pancras;
mod stations;
mod steppe;
mod stupas;
mod suzhou;
mod temples;
#[cfg(test)]
mod tests;
mod thebes;
mod theme_parks;
mod tilya_kori;
mod towers;
mod turda;
mod ur;
mod uruk;
mod vessel;
mod waterloo;
mod wieliczka;
mod xian;
mod yamato;
mod yazd;
mod yogini;
mod zhengzhou;
mod zollverein;

const GLASS: Colour = [61, 109, 129];
const METAL: Colour = [172, 186, 192];
const DARK: Colour = [49, 53, 55];
const GRASS: Colour = [114, 146, 76];
const WATER: Colour = [52, 117, 131];
const BRICK: Colour = [165, 89, 57];

/// A crossing's part whose foot is this low (m) or lower is one of its foundations.
const FOUNDED_BELOW_M: f32 = -3.0;

struct Site<'a> {
    m: Model,
    lod: Lod,
    phase: Option<&'a str>,
    /// Whether it stands in a river: what is founded under the water's level goes on down to the
    /// bed ([`crate::RIVER_FOOTING_M`]), where the nymph swims round it.
    founded: bool,
}
pub(super) fn build(
    id: &str,
    phase: Option<&str>,
    ends: Option<[f32; 2]>,
    lod: Lod,
) -> Option<Model> {
    let mut s = Site {
        m: Model::default(),
        lod,
        phase,
        founded: id.starts_with("crossing-"),
    };
    match id {
        "goryokaku" => forts::goryokaku(&mut s),
        "citadelle-laferriere" => forts::citadelle_laferriere(&mut s),
        "hallgrimskirkja" => churches::hallgrimskirkja(&mut s),
        "las-lajas" => churches::las_lajas(&mut s),
        "sutro-tower" => towers::sutro_tower(&mut s),
        "canton-tower" => towers::canton_tower(&mut s),
        "cctv-headquarters" => architecture::cctv_headquarters(&mut s),
        "tjibaou-centre" => architecture::tjibaou_centre(&mut s),
        "fort-jesus" => forts::fort_jesus(&mut s),
        "mehrangarh" => forts::mehrangarh(&mut s),
        "krak-des-chevaliers" => forts::krak_des_chevaliers(&mut s),
        "suomenlinna" => forts::suomenlinna(&mut s),
        "malbork" => forts::malbork(&mut s),
        "elmina" => forts::elmina(&mut s),
        "san-felipe-barajas" => forts::san_felipe_barajas(&mut s),
        "fort-denison" => forts::fort_denison(&mut s),
        "fort-santiago" => forts::fort_santiago(&mut s),
        "san-marcos" => forts::san_marcos(&mut s),
        "bellver" => forts::bellver(&mut s),
        "fasil-ghebbi" => forts::fasil_ghebbi(&mut s),
        "el-morro" => forts::el_morro(&mut s),
        "santa-teresa" => forts::santa_teresa(&mut s),
        "kizhi" => churches::kizhi(&mut s),
        "florence-duomo" => churches::florence_duomo(&mut s),
        "yamoussoukro" => churches::yamoussoukro(&mut s),
        "cologne-cathedral" => churches::cologne_cathedral(&mut s),
        "maringa-cathedral" => churches::maringa_cathedral(&mut s),
        "saint-joseph-oratory" => churches::saint_joseph_oratory(&mut s),
        "paoay-church" => churches::paoay_church(&mut s),
        "good-shepherd-tekapo" => churches::good_shepherd_tekapo(&mut s),
        "saint-mary-tokyo" => churches::saint_mary_tokyo(&mut s),
        "saint-mary-sydney" => churches::saint_mary_sydney(&mut s),
        "saint-mary-sf" => churches::saint_mary_sf(&mut s),
        "ronchamp" => churches::ronchamp(&mut s),
        "georgetown-cathedral" => churches::georgetown_cathedral(&mut s),
        "voto-nacional" => churches::voto_nacional(&mut s),
        "shukhov" => towers::shukhov(&mut s),
        "berlin-fernsehturm" => towers::berlin_fernsehturm(&mut s),
        "zizkov" => towers::zizkov(&mut s),
        "milad" => towers::milad(&mut s),
        "tashkent-tv" => towers::tashkent_tv(&mut s),
        "lotus-tower" => towers::lotus_tower(&mut s),
        "hillbrow" => towers::hillbrow(&mut s),
        "cairo-tower" => towers::cairo_tower(&mut s),
        "auckland-sky-tower" => towers::auckland_sky_tower(&mut s),
        "telstra-tower" => towers::telstra_tower(&mut s),
        "torre-entel" => towers::torre_entel(&mut s),
        "montjuic-tower" => towers::montjuic_tower(&mut s),
        "n-seoul" => towers::n_seoul(&mut s),
        "riga-tv" => towers::riga_tv(&mut s),
        "mac-niteroi" => architecture::mac_niteroi(&mut s),
        "guggenheim-bilbao" => architecture::guggenheim_bilbao(&mut s),
        "zeitz-mocaa" => architecture::zeitz_mocaa(&mut s),
        "habitat-67" => architecture::habitat_67(&mut s),
        "fallingwater" => architecture::fallingwater(&mut s),
        "heydar-aliyev-centre" => architecture::heydar_aliyev_centre(&mut s),
        "louvre-abu-dhabi" => architecture::louvre_abu_dhabi(&mut s),
        "qatar-national-museum" => architecture::qatar_national_museum(&mut s),
        "twa-flight-center" => architecture::twa_flight_center(&mut s),
        "casa-mila" => architecture::casa_mila(&mut s),
        "masp" => architecture::masp(&mut s),
        "dhaka-parliament" => architecture::dhaka_parliament(&mut s),
        "bibliotheca-alexandrina" => architecture::bibliotheca_alexandrina(&mut s),
        "elbphilharmonie" => architecture::elbphilharmonie(&mut s),
        "gardens-by-the-bay" => parks::gardens_by_the_bay(&mut s),
        "park-guell" => parks::park_guell(&mut s),
        "mumbai-terminus" => stations::mumbai_terminus(&mut s),
        "liege-guillemins" => stations::liege_guillemins(&mut s),
        "samarra" => mosques::samarra(&mut s),
        "hassan-ii" => hassan_ii::hassan_ii(&mut s),
        "kailasa-ellora" => temples::kailasa_ellora(&mut s),
        "wat-arun" => temples::wat_arun(&mut s),
        "high-line" => parks::high_line(&mut s),
        "ibirapuera" => parks::ibirapuera(&mut s),
        "grand-central" => stations::grand_central(&mut s),
        "antwerpen-centraal" => stations::antwerpen_centraal(&mut s),
        "sheikh-zayed" => mosques::sheikh_zayed(&mut s),
        "faisal" => mosques::faisal(&mut s),
        "meenakshi" => temples::meenakshi(&mut s),
        "kinkaku-ji" => temples::kinkaku_ji(&mut s),
        "chapultepec" => parks::chapultepec(&mut s),
        "kirstenbosch" => parks::kirstenbosch(&mut s),
        "kanazawa" => stations::kanazawa(&mut s),
        "st-pancras" => stations::st_pancras(&mut s),
        "shah-isfahan" => shah_mosque::shah_mosque(&mut s),
        "xian-mosque" => mosques::xian_mosque(&mut s),
        "kiyomizu" => temples::kiyomizu(&mut s),
        "qufu" => temples::qufu(&mut s),
        "al-azhar" => parks::al_azhar(&mut s),
        "kenrokuen" => parks::kenrokuen(&mut s),
        "helsinki" => stations::helsinki(&mut s),
        "flinders-street" => stations::flinders_street(&mut s),
        "omar-ali" => mosques::omar_ali(&mut s),
        "istiqlal" => mosques::istiqlal(&mut s),
        "hanging-temple" => temples::hanging_temple(&mut s),
        "bulguksa" => temples::bulguksa(&mut s),
        "butchart" => parks::butchart(&mut s),
        "summer-palace" => parks::summer_palace(&mut s),
        "dunedin" => stations::dunedin(&mut s),
        "luz" => stations::luz(&mut s),
        "ibn-tulun" => mosques::ibn_tulun(&mut s),
        "touba" => mosques::touba(&mut s),
        "ulun-danu" => temples::ulun_danu(&mut s),
        "lotus-temple" => lotus::lotus_temple(&mut s),
        "la-villette" => parks::la_villette(&mut s),
        "keukenhof" => parks::keukenhof(&mut s),
        "retiro-mitre" => stations::retiro_mitre(&mut s),
        "haydarpasa" => stations::haydarpasa(&mut s),
        "selimiye" => mosques::selimiye(&mut s),
        "umayyad" => damascus::umayyad_precinct(&mut s),
        "philae" | "philae-original" => temples::philae(&mut s),
        "hatshepsut" => temples::hatshepsut(&mut s),
        "sydney-garden" => parks::sydney_garden(&mut s),
        "majorelle" => parks::majorelle(&mut s),
        "marrakesh" => stations::marrakesh(&mut s),
        "la-union" => stations::la_union(&mut s),
        "cordoba" => mosques::cordoba(&mut s),
        "jama-masjid" => mosques::jama_masjid(&mut s),
        "bacchus" => temples::bacchus(&mut s),
        "inscriptions" => temples::inscriptions(&mut s),
        "cosmic-speculation" => parks::cosmic_speculation(&mut s),
        "parque-amor" => parks::parque_amor(&mut s),
        "tokyo-station" => stations::tokyo_station(&mut s),
        "kuala-lumpur" => stations::kuala_lumpur(&mut s),
        "west-sumatra" => mosques::west_sumatra(&mut s),
        "bobo-dioulasso" => mosques::bobo_dioulasso(&mut s),
        "paro-taktsang" => temples::paro_taktsang(&mut s),
        "concordia" => temples::concordia(&mut s),
        "registan" => registan::registan(&mut s),
        "ta-prohm" => angkor::ta_prohm(&mut s),
        "bayon" => angkor::bayon(&mut s),
        "konark" => konark::konark(&mut s),
        "oxford-radcliffe" => campuses::oxford_radcliffe(&mut s),
        "virginia-lawn" => campuses::virginia_lawn(&mut s),
        "unam-library" => campuses::unam_library(&mut s),
        "boya-pagoda" => campuses::boya_pagoda(&mut s),
        "cape-town-hall" => campuses::cape_town_hall(&mut s),
        "coimbra-palace" => campuses::coimbra_palace(&mut s),
        "sydney-quad" => campuses::sydney_quad(&mut s),
        "stanford-quad" => campuses::stanford_quad(&mut s),
        "kings-cambridge" => colleges::kings_cambridge(&mut s),
        "princeton-college" => colleges::princeton_college(&mut s),
        "moscow-university" => colleges::moscow_university(&mut s),
        "caracas-aula" => colleges::caracas_aula(&mut s),
        "mumbai-fort" => colleges::mumbai_fort(&mut s),
        "otago-clocktower" => colleges::otago_clocktower(&mut s),
        "curzon-hall" => colleges::curzon_hall(&mut s),
        "glasgow-gilmorehill" => colleges::glasgow_gilmorehill(&mut s),
        "disneyland-matterhorn" => theme_parks::disneyland_matterhorn(&mut s),
        "epcot-sphere" => theme_parks::epcot_sphere(&mut s),
        "islands-coaster" => theme_parks::islands_coaster(&mut s),
        "disneysea-volcano" => theme_parks::disneysea_volcano(&mut s),
        "efteling-entrance" => theme_parks::efteling_entrance(&mut s),
        "tivoli-flyer" => theme_parks::tivoli_flyer(&mut s),
        "ferrari-world" => theme_parks::ferrari_world(&mut s),
        "lotte-adventure" => theme_parks::lotte_adventure(&mut s),
        id if id.starts_with("crossing-") => crossings::build(&mut s, id, ends)?,
        _ => fallback(&mut s, id, ends)?,
    }
    Some(s.m)
}

/// A generic Cistercian abbey ([`monastery`]).
pub(super) fn abbey(
    p: &timefly_core::landmarks::params::monuments::Monastery,
    lod: Lod,
) -> Option<Model> {
    let mut s = Site {
        m: Model::default(),
        lod,
        phase: None,
        founded: false,
    };
    monastery::draw(&mut s, p)?;
    Some(s.m)
}

fn fallback(s: &mut Site, id: &str, ends: Option<[f32; 2]>) -> Option<()> {
    famous::build(s, id, ends)
        .or_else(|| japan::build(s, id))
        .or_else(|| beijing::build(s, id))
        .or_else(|| suzhou::build(s, id))
        .or_else(|| yazd::build(s, id))
        .or_else(|| cairo::build(s, id))
        .or_else(|| mexico::build(s, id))
        .or_else(|| alexandria::build(s, id))
        .or_else(|| damascus::build(s, id))
        .or_else(|| lima::build(s, id))
        .or_else(|| delhi::build(s, id))
        .or_else(|| hanoi::build(s, id))
        .or_else(|| xian::build(s, id))
        .or_else(|| ur::build(s, id))
        .or_else(|| uruk::build(s, id))
        .or_else(|| abu_qir::build(s, id))
        .or_else(|| babylon::build(s, id))
        .or_else(|| nineveh::build(s, id))
        .or_else(|| hattusa::build(s, id))
        .or_else(|| thebes::build(s, id))
        .or_else(|| zhengzhou::build(s, id))
        .or_else(|| linzi::build(s, id))
        .or_else(|| mari::build(s, id))
        .or_else(|| amarna::build(s, id))
        .or_else(|| caral::build(s, id))
        .or_else(|| knossos::build(s, id))
        .or_else(|| mycenae::build(s, id))
        .or_else(|| nimrud::build(s, id))
        .or_else(|| khorsabad::build(s, id))
        .or_else(|| catalhoyuk::build(s, id))
        .or_else(|| historic::build(s, id))
        .or_else(|| medieval::build(s, id))
        .or_else(|| isfahan::build(s, id))
        .or_else(|| vessel::build(s, id))
        .or_else(|| intrepid::build(s, id))
        .or_else(|| brasilia_cathedral::build(s, id))
        .or_else(|| rock_art::build(s, id))
        .or_else(|| sistine::build(s, id))
        .or_else(|| waterloo::build(s, id))
        .or_else(|| blue_lagoon::build(s, id))
        .or_else(|| salt_cathedral::build(s, id))
        .or_else(|| wieliczka::build(s, id))
        .or_else(|| sedlec::build(s, id))
        .or_else(|| khewra::build(s, id))
        .or_else(|| turda::build(s, id))
        .or_else(|| hallstatt::build(s, id))
        .or_else(|| old_timers::build(s, id))
        .or_else(|| st_elijah::build(s, id))
        .or_else(|| yamato::meiji::silver::build(s, id))
        .or_else(|| europe::cellar::build(s, id))
        .or_else(|| persia::later::qanat::build(s, id))
        .or_else(|| yogini::build(s, id))
        .or_else(|| greek::build(s, id))
        .or_else(|| anatolia::build(s, id))
        .or_else(|| persia::build(s, id))
        .or_else(|| europe::build(s, id))
        .or_else(|| levant::build(s, id))
        .or_else(|| holy_land::build(s, id))
        .or_else(|| jordan::build(s, id))
        .or_else(|| africa::build(s, id))
        .or_else(|| italy::build(s, id))
        .or_else(|| romans::build(s, id))
        .or_else(|| maya::build(s, id))
        .or_else(|| anahuac::build(s, id))
        .or_else(|| andes::build(s, id))
        .or_else(|| indus::build(s, id))
        .or_else(|| stupas::build(s, id))
        .or_else(|| mandirs::build(s, id))
        .or_else(|| rajput::build(s, id))
        .or_else(|| khmer_cham::build(s, id))
        .or_else(|| siam_viet::build(s, id))
        .or_else(|| nusantara::build(s, id))
        .or_else(|| rain_forest::build(s, id))
        .or_else(|| china::build(s, id))
        .or_else(|| korea::build(s, id))
        .or_else(|| steppe::build(s, id))
        .or_else(|| yamato::build(s, id))
        .or_else(|| lanka::build(s, id))
        .or_else(|| city::build(s, id))
        .or_else(|| naica::build(s, id))
        .or_else(|| llechwedd::build(s, id))
        .or_else(|| potosi::build(s, id))
        .or_else(|| zollverein::build(s, id))
        .or_else(|| falun::build(s, id))
}

/// The mouth of the mine at `site` in model space, if it is one.
pub(super) fn mouth(site: &str) -> Option<super::Mouth> {
    match site {
        salt_cathedral::ID => Some(salt_cathedral::mouth()),
        wieliczka::ID => Some(wieliczka::mouth()),
        khewra::ID => Some(khewra::mouth()),
        turda::ID => Some(turda::mouth()),
        hallstatt::ID => Some(hallstatt::mouth()),
        old_timers::ID => Some(old_timers::mouth()),
        naica::ID => Some(naica::mouth()),
        llechwedd::ID => Some(llechwedd::mouth()),
        potosi::ID => Some(potosi::mouth()),
        st_elijah::ID => Some(st_elijah::mouth()),
        yamato::meiji::silver::ID => Some(yamato::meiji::silver::mouth()),
        europe::cellar::ID => Some(europe::cellar::mouth()),
        persia::later::qanat::ID => Some(persia::later::qanat::mouth()),
        _ => None,
    }
}

/// Whether the mapped railway edge from `a` to `b` (latitude, longitude) lies in a mine, across its
/// yard or on a mountain railway's model, which have their own rails.
pub(super) fn replaces_track(a: [f64; 2], b: [f64; 2]) -> bool {
    let mut key = [a, b].map(|p| [p[1], p[0]].map(|v| (v * 1e5).round() as i32));
    key.sort_unstable();
    hallstatt::TRACKS.contains(&key) || rajput::TRACKS.contains(&key)
}

fn point(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}
fn radial(i: usize, n: usize) -> Vec2 {
    Vec2::from_angle(TAU * i as f32 / n as f32)
}

impl Site<'_> {
    fn with_finish(&mut self, finish: Finish, f: impl FnOnce(&mut Self)) {
        let previous = self.m.set_finish(finish);
        f(self);
        self.m.set_finish(previous);
    }
    fn full(&self) -> bool {
        self.lod == Lod::Full
    }
    fn near(&self) -> bool {
        self.lod != Lod::Far
    }
    fn steps(&self, full: usize, mid: usize, far: usize) -> usize {
        match self.lod {
            Lod::Full => full,
            Lod::Mid => mid,
            Lod::Far => far,
        }
    }
    fn block(&mut self, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, hi: f32) {
        let lo = self.foot(lo);
        castles::block(&mut self.m, c, Vec2::new(x, z), lo, hi, Vec2::new(l, w));
    }
    /// How far down a straight-sided part whose foot is at `lo` goes.
    fn foot(&self, lo: f32) -> f32 {
        if self.founded && lo <= FOUNDED_BELOW_M {
            -crate::RIVER_FOOTING_M
        } else {
            lo
        }
    }
    fn taper(&mut self, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, hi: f32, cap: [f32; 2]) {
        let foot = self.foot(lo);
        if foot < lo {
            // Straight down from where the batter ends, so nothing above changes.
            self.block(c, [x, z, l, w], foot, lo);
        }
        castles::taper(
            &mut self.m,
            c,
            Vec2::new(x, z),
            lo,
            hi,
            Vec2::new(l, w),
            cap.into(),
        );
    }
    fn turn(&mut self, c: Colour, p: [f32; 2], profile: &[(f32, f32)]) {
        let n = self.steps(32, 16, 8);
        castles::round(&mut self.m, c, p.into(), profile, n)
    }
    fn polygon(&mut self, c: Colour, outline: &[Vec2], lo: f32, hi: f32) {
        let lo = self.foot(lo);
        prism(self.m.part(c), outline, lo, hi, true);
        prism_colliders(&mut self.m, outline, lo, hi);
    }
    fn rod(&mut self, c: Colour, a: Vec3, b: Vec3, r: f32) {
        if self.full() && r >= 0.5 {
            self.m.part(c).prism(a, b, r)
        } else {
            wire(self.m.part(c), a, b, r)
        }
    }
    // Keep space between supports flyable. Subdivide on the second longest
    // axis so a vertical mast costs one collider even at several hundred metres.
    fn beam(&mut self, c: Colour, a: Vec3, b: Vec3, r: f32) {
        self.rod(c, a, b, r);
        let mut span = (b - a).abs().to_array();
        span.sort_by(f32::total_cmp);
        let n = (span[1] / (2. * r).max(2.)).ceil().clamp(1., 32.) as usize;
        let step = (b - a) / n as f32;
        for i in 0..n {
            self.m.collide(
                a + step * (i as f32 + 0.5),
                step.abs() + Vec3::splat(2. * r),
            );
        }
    }
    // Four-corner floor plates can shift as well as taper. Interpolate the
    // collision bounds in horizontal slices along the lean of the building.
    fn loft(&mut self, c: Colour, base: Vec3, roof: Vec3, size: Vec2) {
        let ring = |p: Vec3| {
            [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
                .map(|(x, z)| p + Vec3::new(x * size.x, 0., z * size.y) * 0.5)
        };
        let a = ring(base);
        let b = ring(roof);
        let part = self.m.part(c);
        face(part, &a, Vec3::NEG_Y);
        face(part, &b, Vec3::Y);
        for i in 0..4 {
            let j = (i + 1) % 4;
            face(part, &[a[i], a[j], b[j], b[i]], a[i] + a[j] - 2. * base);
        }
        let n = ((roof - base).xz().length() / 3.).ceil().max(1.);
        for i in 0..n as usize {
            self.m.collide(
                base.lerp(roof, (i as f32 + 0.5) / n),
                Vec3::new(size.x, (roof.y - base.y) / n, size.y),
            );
        }
    }
}

impl Site<'_> {
    // Annular gallery or wall with a hollow centre, including the inner faces.
    fn ring(&mut self, c: Colour, centre: Vec2, radii: [f32; 2], lo: f32, hi: f32) {
        let n = self.steps(48, 24, 12);
        let [inner, outer] = radii;
        for i in 0..n {
            let a = radial(i, n);
            let b = radial(i + 1, n);
            let wedge = [a * inner, a * outer, b * outer, b * inner].map(|p| centre + p);
            prism(self.m.part(c), &wedge, lo, hi, true);
            let mid = centre + (a + b) * (inner + outer) * 0.25;
            let span = (a - b).abs() * outer + (a + b).abs() * (outer - inner) * 0.5;
            self.m.collide(
                point(mid, (lo + hi) * 0.5),
                Vec3::new(span.x, hi - lo, span.y),
            );
        }
    }
}

impl Site<'_> {
    // A gridded, double-sided shell. Local boxes follow each patch so that
    // projecting roofs and the spaces beneath them remain distinct.
    fn shell(&mut self, c: Colour, rows: usize, cols: usize, at: impl Fn(f32, f32) -> Vec3) {
        let part = self.m.round_part(c);
        let mut bounds = Vec::new();
        for i in 0..rows {
            for j in 0..cols {
                let p = |u: usize, v: usize| {
                    at((i + u) as f32 / rows as f32, (j + v) as f32 / cols as f32)
                };
                let a = p(0, 0);
                let b = p(0, 1);
                let d = p(1, 0);
                let e = p(1, 1);
                for tri in [[a, b, e], [a, e, d]] {
                    if (tri[1] - tri[0]).cross(tri[2] - tri[0]).length_squared() > 1e-10 {
                        part.add(&tri, &[[0, 1, 2], [2, 1, 0]]);
                    }
                }
                let lo = a.min(b).min(e).min(d);
                let hi = a.max(b).max(e).max(d);
                bounds.push(((lo + hi) * 0.5, (hi - lo).max(Vec3::splat(0.2))));
            }
        }
        for (centre, size) in bounds {
            self.m.collide(centre, size);
        }
    }
}
impl Site<'_> {
    // Small repeated solids (eaves, foliage, balusters) need fewer sides
    // than the large domes built with turn.
    fn roundel(&mut self, c: Colour, p: [f32; 2], profile: &[(f32, f32)]) {
        let n = self.steps(12, 8, 5);
        castles::round(&mut self.m, c, p.into(), profile, n);
    }
    fn dome_on(&mut self, c: Colour, p: [f32; 2], y: f32, r: f32, rise: f32) {
        self.turn(
            c,
            p,
            &[
                (r, y),
                (r * 0.94, y + rise * 0.38),
                (r * 0.71, y + rise * 0.72),
                (r * 0.38, y + rise * 0.93),
                (0., y + rise),
            ],
        );
    }
    fn stairs(&mut self, [x, z, l, w]: [f32; 4], lo: f32, hi: f32) {
        // A ground-level flight needs a first tread above the embedded pad at every LOD.
        let mut n = self.steps(16, 8, 4) as f32;
        if lo == 0. {
            n = n.min((hi / super::models::GROUND_TOP_M).floor().max(1.));
        }
        for i in 0..n as usize {
            let t = (i as f32 + 0.5) / n;
            self.block(
                PALE,
                [x, z + w * (0.5 - t), l, w / n],
                lo,
                lo + (hi - lo) * (t + 0.5 / n),
            );
        }
    }
    fn colonnade(
        &mut self,
        c: Colour,
        [x, z, span]: [f32; 3],
        base: f32,
        top: f32,
        bays: usize,
        width: f32,
    ) {
        for j in 0..=bays {
            let u = x + span * (j as f32 / bays as f32 - 0.5);
            self.block(c, [u, z, width, width], base, top);
            if self.full() {
                self.block(
                    c,
                    [u, z, width * 1.45, width * 1.45],
                    top - width * 0.6,
                    top + 0.1,
                );
            }
        }
    }
}
impl Site<'_> {
    fn pavilion(&mut self, [x, z, l, w]: [f32; 4], y: f32, h: f32, tile: Colour) {
        self.block(RED, [x, z, l * 0.9, w * 0.85], y, y + h);
        self.block(DARK, [x, z, l * 0.92, w * 0.86], y + h * 0.3, y + h * 0.81);
        self.colonnade(RED, [x, z + w * 0.44, l * 0.91], y, y + h, 6, 0.75);
        self.taper(tile, [x, z, l, w], y + h, y + h * 1.62, [l * 0.67, 0.65]);
        // A shallow sweep beyond the hipped roof curls up at all four corners.
        let n = self.steps(12, 8, 4);
        for sign in [-1., 1.] {
            self.shell(tile, n, 2, |u, v| {
                let t = 2. * u - 1.;
                Vec3::new(
                    x + l * t * (0.46 + 0.09 * v),
                    y + h * (1.08 - 0.1 * v + 0.17 * t.powi(6) * v),
                    z + sign * w * (0.43 + 0.14 * v),
                )
            });
        }
    }
}
