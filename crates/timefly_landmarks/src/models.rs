//! Landmark generators dispatcher: routes each stage's typed `Params` to the owning thematic or
//! regional landmark crate.
//!
//! Model types live in [`timefly_landmarks_kit::models`]; this module keeps [`build`].

pub use timefly_landmarks_kit::models::*;

use super::Seat;
use timefly_core::landmarks::params::Params;
use timefly_landmarks_engineering::wheels::Wheel;

#[cfg(test)]
use crate::prelude::*;
#[cfg(test)]
use timefly_core::landmarks::params::monuments::SphinxSand;
#[cfg(test)]
pub(crate) use timefly_landmarks_kit::test_json::parse;

/// The armories, the castles, the stadiums and the power plants, each drawn from its row of a generic table.
fn generic(params: &Params, lod: Lod) -> Option<Model> {
    match params {
        Params::Armory(p) => Some(timefly_landmarks_civic::world::armory(p, lod)),
        Params::CastleFort(p) => Some(timefly_landmarks_castles::generic::build(p, lod)),
        Params::PowerPlant(p) => Some(timefly_landmarks_engineering::power_plants::power_plant(
            p, lod,
        )),
        Params::Stadium(p) => timefly_landmarks_civic::stadium::stadium(p, lod),
        _ => None,
    }
}

/// The generator for a stage's model, given its typed parameters and where the shell seats it
/// (`seat`: the street ends and drawn ground some models fit to), or `None` where the
/// parameters don't describe a drawable landmark.
pub fn build(params: &Params, seat: &Seat, lod: Lod) -> Option<Model> {
    use Params as P;
    match params {
        P::Pyramid(_)
        | P::Sphinx(_)
        | P::RockTemple(_)
        | P::Carthage(_)
        | P::NubianCemetery(_)
        | P::Terraces(_)
        | P::TaludTablero(_)
        | P::PuebloGreatHouse(_)
        | P::PovertyPoint(_)
        | P::SteppedEarthwork(_)
        | P::StoneCircle(_)
        | P::DoricTemple(_)
        | P::PillarEnclosures(_)
        | P::RiverMonument(_)
        | P::Mughal(_) => build_part_1(params, seat, lod),
        P::RockCitadel(_)
        | P::PalaceHalls(_)
        | P::Kofun(_)
        | P::MonksMound(_)
        | P::SurveyedMound(_)
        | P::PotalaPalace(_)
        | P::CliffBuddha(_)
        | P::KhmerTemple(_)
        | P::TempleField(_)
        | P::FortifiedHalls(_)
        | P::EuropeanMonument(_)
        | P::RomanMilecastle(_)
        | P::OpenPit(_)
        | P::AbbeyMount(_)
        | P::Monastery(_) => build_part_2(params, seat, lod),
        P::StPeters(_)
        | P::SagradaFamilia(_)
        | P::SurveyedParts(_)
        | P::SultanahmetPrecinct(_)
        | P::HistoricSanctuary(_)
        | P::StoneMonument(_)
        | P::GuggenheimNy(_)
        | P::GuggenheimAbuDhabi(_)
        | P::ShellHouse(_)
        | P::Liberty(_)
        | P::UnityStatue(_)
        | P::SummitStatue(_)
        | P::CliffNiches(_)
        | P::SummitHeads(_)
        | P::MoaiRow(_) => build_part_3(params, seat, lod),
        P::Park(_)
        | P::FormalGarden(_)
        | P::TerracedWater(_)
        | P::SemucChampey(_)
        | P::SurveyedLandscape(_)
        | P::ChannelTerminal(_)
        | P::ArchBridge(_)
        | P::SuspensionBridge(_)
        | P::CantileverBridge(_)
        | P::BasculeBridge(_)
        | P::Lighthouse(_)
        | P::LockFlight(_)
        | P::HighRoller(_)
        | P::LondonEye(_)
        | P::LatticeTower(_) => build_part_4(params, seat, lod),
        P::Causeway(_)
        | P::Dam(_)
        | P::GravityDam(_)
        | P::ShipLift(_)
        | P::ForthBridge(_)
        | P::MillauViaduct(_)
        | P::Reflector(_)
        | P::ReclaimedShores(_)
        | P::KansaiTerminal(_)
        | P::OilRig(_)
        | P::Armory(_)
        | P::CastleFort(_)
        | P::PowerPlant(_)
        | P::Stadium(_)
        | P::Colosseum(_)
        | P::SetbackTower(_)
        | P::FootprintBlocks(_)
        | P::NarrowIsland(_) => build_part_5(params, seat, lod),
        P::Chrysler(_)
        | P::Petronas(_)
        | P::CnTower(_)
        | P::Taipei101(_)
        | P::TokyoSkytree(_)
        | P::LujiazuiTower(_)
        | P::PudongWaterfront(_)
        | P::CulturalSite(_)
        | P::Daibutsu(_)
        | P::PonteVecchio(_)
        | P::Neuschwanstein(_)
        | P::MarinaBaySands(_)
        | P::HistoricPrecinct(_)
        | P::Westminster(_)
        | P::NationalMall(_) => build_part_6(params, seat, lod),
        P::Etoile(_) | P::WorldSite(_) => build_part_7(params, seat, lod),
    }
}

fn build_part_1(params: &Params, seat: &Seat, lod: Lod) -> Option<Model> {
    use Params as P;
    match params {
        // Africa
        P::Pyramid(p) => timefly_landmarks_africa::giza::pyramid(p, lod),
        P::Sphinx(p) => timefly_landmarks_africa::giza::sphinx(p, lod),
        P::RockTemple(p) => timefly_landmarks_africa::temples::rock_temple(p, lod),
        P::Carthage(p) => timefly_landmarks_africa::carthage::build(p, lod).and_then(compact),
        P::NubianCemetery(p) => timefly_landmarks_africa::nubian::cemetery(p, lod),
        // Americas
        P::Terraces(p) => timefly_landmarks_americas::inca::terraces(p, lod),
        P::TaludTablero(p) => timefly_landmarks_americas::mesoamerica::talud_tablero(p, lod),
        P::PuebloGreatHouse(p) => timefly_landmarks_americas::earthworks::pueblo(p, lod),
        P::PovertyPoint(p) => timefly_landmarks_americas::earthworks::poverty_point(p, lod),
        P::SteppedEarthwork(p) => {
            timefly_landmarks_americas::ancient_monuments::build(p, seat, lod)
        }
        // Frangistan
        P::StoneCircle(p) => timefly_landmarks_frangistan::stones::stone_circle(p, lod),
        P::DoricTemple(p) => timefly_landmarks_frangistan::doric::temple(p, lod),
        // West Asia
        P::PillarEnclosures(p) => timefly_landmarks_west_asia::enclosures::enclosures(p, lod),
        P::RiverMonument(p) => timefly_landmarks_west_asia::river_temples::build(p, seat, lod),
        // South Asia
        P::Mughal(p) => timefly_landmarks_south_asia::mughal::mughal(p, lod),
        _ => unreachable!("routed by models::build"),
    }
}

fn build_part_2(params: &Params, seat: &Seat, lod: Lod) -> Option<Model> {
    use Params as P;
    match params {
        P::RockCitadel(p) => timefly_landmarks_south_asia::sinhala::rock_citadel(p, lod),
        // East Asia
        P::PalaceHalls(p) => timefly_landmarks_east_asia::imperial::palace_halls(p, lod),
        P::Kofun(p) => timefly_landmarks_east_asia::kofun::kofun(p, lod),
        P::MonksMound(p) => timefly_landmarks_east_asia::kofun::monks_mound(p, lod),
        P::SurveyedMound(p) => timefly_landmarks_east_asia::surveyed_mound::build(p, lod),
        P::PotalaPalace(p) => timefly_landmarks_east_asia::tibetan::palace(p, lod),
        P::CliffBuddha(p) => timefly_landmarks_east_asia::buddha::cliff_buddha(p, lod),
        // Southeast Asia
        P::KhmerTemple(p) => timefly_landmarks_southeast_asia::khmer::khmer_temple(p, lod),
        P::TempleField(p) => timefly_landmarks_southeast_asia::pagan::temple_field(p, seat, lod),
        // Castles
        P::FortifiedHalls(p) => timefly_landmarks_castles::castles::build(p, lod),
        P::EuropeanMonument(p) => {
            timefly_landmarks_castles::frangistani_castles::build(p, seat, lod)
        }
        P::RomanMilecastle(p) => timefly_landmarks_castles::milecastle::build(p, lod),
        // Mines
        P::OpenPit(p) => timefly_landmarks_mines::open_pit::open_pit(p, lod),
        // Sacred
        P::AbbeyMount(p) => timefly_landmarks_sacred::abbey::abbey_mount(p, lod),
        P::Monastery(p) => super::world::abbey(p, lod),
        _ => unreachable!("routed by models::build"),
    }
}

fn build_part_3(params: &Params, seat: &Seat, lod: Lod) -> Option<Model> {
    use Params as P;
    match params {
        P::StPeters(p) => timefly_landmarks_sacred::basilica::st_peters(p, lod),
        P::SagradaFamilia(p) => timefly_landmarks_sacred::gaudi::sagrada_familia(p, lod),
        P::SurveyedParts(p) => timefly_landmarks_sacred::domes::surveyed_parts(p, lod),
        P::SultanahmetPrecinct(p) => timefly_landmarks_sacred::sultanahmet::build(p, seat, lod),
        P::HistoricSanctuary(p) => {
            timefly_landmarks_sacred::historic_sanctuaries::build(p, seat, lod)
        }
        P::StoneMonument(p) => timefly_landmarks_sacred::stone_monuments::build(p, seat, lod),
        // Art
        P::GuggenheimNy(p) => compact(timefly_landmarks_art::guggenheim::manhattan(
            lod, p.annex_m, p.lobby,
        )),
        P::GuggenheimAbuDhabi(_) => compact(timefly_landmarks_art::guggenheim::abu_dhabi(lod)),
        P::ShellHouse(p) => timefly_landmarks_art::shells::shell_house(p, lod),
        P::Liberty(p) => timefly_landmarks_art::statues::liberty(p, lod),
        P::UnityStatue(_) => timefly_landmarks_art::unity::unity(lod),
        P::SummitStatue(p) => timefly_landmarks_art::redeemer::summit_statue(p, lod),
        P::CliffNiches(p) => timefly_landmarks_art::carvings::cliff_niches(p, lod),
        P::SummitHeads(p) => timefly_landmarks_art::carvings::summit_heads(p, lod),
        P::MoaiRow(p) => timefly_landmarks_art::moai::moai_row(p, lod),
        _ => unreachable!("routed by models::build"),
    }
}

fn build_part_4(params: &Params, seat: &Seat, lod: Lod) -> Option<Model> {
    use Params as P;
    match params {
        P::Park(p) => timefly_landmarks_art::park::park(p, lod),
        P::FormalGarden(p) => timefly_landmarks_art::baroque::formal_garden(p, lod),
        P::TerracedWater(p) => {
            timefly_landmarks_art::terraces::build(&p.site, lod).and_then(compact)
        }
        P::SemucChampey(_) => compact(timefly_landmarks_art::semuc::pools(lod)),
        P::SurveyedLandscape(p) => timefly_landmarks_art::landscapes::landscape(p, seat, lod),
        // Engineering
        P::ChannelTerminal(p) => {
            timefly_landmarks_engineering::channel_terminals::build(p, seat, lod)
        }
        P::ArchBridge(p) => timefly_landmarks_engineering::arches::arch_bridge(p, seat, lod),
        P::SuspensionBridge(p) => {
            timefly_landmarks_engineering::bridges::suspension_bridge(p, seat, lod)
        }
        P::CantileverBridge(p) => {
            timefly_landmarks_engineering::cantilevers::cantilever_bridge(p, seat, lod)
        }
        P::BasculeBridge(p) => {
            timefly_landmarks_engineering::bascules::bascule_bridge(p, seat, lod)
        }
        P::Lighthouse(p) => timefly_landmarks_engineering::lighthouses::lighthouse(p, seat, lod),
        P::LockFlight(p) => timefly_landmarks_engineering::locks::lock_flight(p, lod),
        P::HighRoller(_) => Some(Wheel::HighRoller.build(lod)),
        P::LondonEye(_) => Some(Wheel::LondonEye.build(lod)),
        P::LatticeTower(p) => timefly_landmarks_engineering::lattice::lattice_tower(p, lod),
        _ => unreachable!("routed by models::build"),
    }
}

fn build_part_5(params: &Params, seat: &Seat, lod: Lod) -> Option<Model> {
    use Params as P;
    match params {
        P::Causeway(p) => timefly_landmarks_engineering::causeways::causeway(p, seat, lod),
        P::Dam(p) => timefly_landmarks_engineering::dams::dam(p, lod),
        P::GravityDam(p) => timefly_landmarks_engineering::gorges::gravity_dam(p, lod),
        P::ShipLift(p) => timefly_landmarks_engineering::gorges::ship_lift(p, lod),
        P::ForthBridge(_) => timefly_landmarks_engineering::modern_spans::forth(lod),
        P::MillauViaduct(_) => timefly_landmarks_engineering::modern_spans::millau(lod),
        P::Reflector(p) => timefly_landmarks_engineering::engineering::reflector(p, lod),
        P::ReclaimedShores(p) => timefly_landmarks_engineering::engineering::shores(p, lod),
        P::KansaiTerminal(_) => timefly_landmarks_engineering::engineering::terminal(lod),
        P::OilRig(p) => timefly_landmarks_engineering::oil_rigs::oil_rig(p, seat, lod),
        // Civic and generic
        P::Armory(_) | P::CastleFort(_) | P::PowerPlant(_) | P::Stadium(_) => generic(params, lod),
        P::Colosseum(p) => timefly_landmarks_civic::colosseum::colosseum(p, lod),
        P::SetbackTower(p) => timefly_landmarks_civic::towers::setback_tower(p, lod),
        P::FootprintBlocks(p) => timefly_landmarks_civic::blocks::footprint_blocks(p, lod),
        P::NarrowIsland(p) => timefly_landmarks_civic::blocks::narrow_island(p),
        _ => unreachable!("routed by models::build"),
    }
}

fn build_part_6(params: &Params, _seat: &Seat, lod: Lod) -> Option<Model> {
    use Params as P;
    match params {
        P::Chrysler(p) => compact(timefly_landmarks_civic::city_towers::chrysler(
            lod,
            p.completed,
        )),
        P::Petronas(_) => compact(timefly_landmarks_civic::city_towers::petronas(lod)),
        P::CnTower(_) => compact(timefly_landmarks_civic::city_towers::cn(lod)),
        P::Taipei101(_) => compact(timefly_landmarks_civic::city_towers::taipei(lod)),
        P::TokyoSkytree(_) => compact(timefly_landmarks_civic::city_towers::skytree(lod)),
        P::LujiazuiTower(p) => timefly_landmarks_civic::lujiazui::tower(p, lod),
        P::PudongWaterfront(p) => timefly_landmarks_civic::pudong_waterfront::build(p, lod),
        P::CulturalSite(p) => timefly_landmarks_civic::cultural_sites::build(p, lod),
        P::Daibutsu(p) => compact(timefly_landmarks_civic::modern_sites::daibutsu(
            p.nara,
            p.hall_width_m,
            p.damaged,
            lod,
        )),
        P::PonteVecchio(p) => compact(timefly_landmarks_civic::modern_sites::ponte(
            p.timber, p.corridor, lod,
        )),
        P::Neuschwanstein(p) => compact(timefly_landmarks_civic::modern_sites::castle(p.year, lod)),
        P::MarinaBaySands(_) => compact(timefly_landmarks_civic::modern_sites::sands(lod)),
        P::HistoricPrecinct(p) => timefly_landmarks_civic::precincts::precinct(p, lod),
        P::Westminster(p) => timefly_landmarks_civic::civic_monuments::westminster(p, lod),
        P::NationalMall(p) => timefly_landmarks_civic::civic_monuments::mall(p, lod),
        _ => unreachable!("routed by models::build"),
    }
}

fn build_part_7(params: &Params, seat: &Seat, lod: Lod) -> Option<Model> {
    use Params as P;
    match params {
        P::Etoile(p) => timefly_landmarks_civic::civic_monuments::etoile(p, lod),
        // World sites
        P::WorldSite(p) => {
            super::world::build(&p.site, p.phase.as_deref(), seat.approach_end_m, lod)
                .and_then(compact)
        }
        _ => unreachable!("routed by models::build"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::landmarks::table::shipped;

    /// The signed volume of a closed, outward-wound triangle soup.
    fn volume(m: &Model) -> f32 {
        m.triangles().map(|[a, b, c]| a.dot(b.cross(c)) / 6.0).sum()
    }

    #[test]
    fn every_shipped_stage_builds_at_every_lod() {
        for e in &shipped().entries {
            let drawn = e.stages.iter().filter(|s| s.state.has_footprint());
            for s in drawn {
                for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                    let m = build(&s.params, &Seat::default(), lod)
                        .unwrap_or_else(|| panic!("{} {} {lod:?}", e.id, s.model()));
                    assert!(m.triangles().all(|t| t.iter().all(|p| p.is_finite())));
                    if m.rooms.is_empty() {
                        assert!(volume(&m) > 0.0, "{} {} {lod:?}", e.id, s.from);
                    }
                    if !matches!(s.model(), "surveyed_mound" | "park") {
                        assert!(!m.colliders.is_empty(), "{} {} {lod:?}", e.id, s.from);
                    }
                    let meshes = m.meshes();
                    assert!(!meshes.is_empty());
                    assert!(meshes.iter().all(|(_, mesh)| mesh.count_vertices() > 0));
                    for (i, (c, _)) in meshes.iter().enumerate() {
                        assert!(
                            meshes[..i].iter().all(|(d, _)| d != c),
                            "{} {} {c:?}",
                            e.id,
                            s.from
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_fixed_stage_builds_with_its_street_ends() {
        let mut refused = Vec::new();
        for e in &shipped().entries {
            if e.ground.kind == timefly_core::landmarks::GroundKind::Pad {
                continue;
            }
            for s in e.stages.iter() {
                if !s.state.has_footprint() {
                    continue;
                }
                let seat = Seat {
                    approach_end_m: Some([0.5, 12.0]),
                    ground: None,
                };
                if build(&s.params, &seat, Lod::Full).is_none() {
                    refused.push(format!("{} {} {}", e.id, s.model(), s.from));
                }
            }
        }
        assert!(refused.is_empty(), "{refused:#?}");
    }

    #[test]
    fn surfaces_over_a_pad_clear_the_seat() {
        assert!(f64::from(GROUND_TOP_M) >= crate::EMBED_M + 0.25 - 1e-6);
        let mut low = Vec::new();
        for e in &shipped().entries {
            if e.ground.kind != timefly_core::landmarks::GroundKind::Pad {
                continue;
            }
            for s in e.stages.iter() {
                if !s.state.has_footprint() {
                    continue;
                }
                if s.model() == "surveyed_mound" {
                    continue;
                }
                let Some(m) = build(&s.params, &Seat::default(), Lod::Mid) else {
                    continue;
                };
                let area: f32 = m
                    .triangles()
                    .filter(|[a, b, c]| {
                        let up = (b - a).cross(c - a).y > 0.0;
                        let level = (a.y - b.y).abs().max((a.y - c.y).abs()) < 1e-3;
                        up && level && a.y > 0.01 && a.y < GROUND_TOP_M - 1e-3
                    })
                    .map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0)
                    .sum();
                if area > 25.0 {
                    low.push(format!("{} {} ({area:.0} m²)", e.id, s.from));
                }
            }
        }
        assert!(low.is_empty(), "{low:#?}");
    }

    #[test]
    fn a_step_pyramid_climbs_in_its_platforms() {
        let p = parse(
            "pyramid",
            serde_json::json!({"base_m": 31.24, "height_m": 21.2, "casing": "steps", "steps": 4}),
        );
        let m = build(&p, &Seat::default(), Lod::Full).unwrap();
        let mut ledges: Vec<i32> = m
            .triangles()
            .filter(|[a, b, c]| (b - a).cross(c - a).normalize().y > 0.99)
            .map(|[a, _, _]| (a.y * 10.0).round() as i32)
            .collect();
        ledges.sort_unstable();
        ledges.dedup();
        assert_eq!(ledges, [0, 53, 106, 159, 212]);
        let widest = m
            .triangles()
            .flatten()
            .map(|v| v.x.abs())
            .fold(0.0, f32::max);
        assert!((widest - 15.62).abs() < 0.01);
        assert!(volume(&m) > 0.0);
    }

    #[test]
    fn a_smooth_pyramid_has_the_volume_of_a_pyramid() {
        let p = parse(
            "pyramid",
            serde_json::json!({"base_m": 230.3, "height_m": 146.6, "casing": "smooth"}),
        );
        let m = build(&p, &Seat::default(), Lod::Full).unwrap();
        let expected = 230.3f32 * 230.3 * 146.6 / 3.0;
        assert!((volume(&m) / expected - 1.0).abs() < 1e-3, "{}", volume(&m));
    }

    #[test]
    fn the_stripped_core_steps_and_stays_inside_the_casing() {
        let khufu = shipped()
            .entries
            .iter()
            .find(|e| e.id == "giza-khufu")
            .unwrap();
        let smooth = khufu
            .stages
            .iter()
            .find(|s| {
                matches!(
                    &s.params,
                    Params::Pyramid(p) if p.casing == timefly_core::landmarks::params::monuments::Casing::Smooth
                )
            })
            .unwrap();
        let stripped = khufu
            .stages
            .iter()
            .find(|s| {
                matches!(
                    &s.params,
                    Params::Pyramid(p) if p.casing == timefly_core::landmarks::params::monuments::Casing::Stripped
                )
            })
            .unwrap();
        let a = build(&smooth.params, &Seat::default(), Lod::Full).unwrap();
        let b = build(&stripped.params, &Seat::default(), Lod::Full).unwrap();
        assert!(volume(&b) < volume(&a));
        let top = |m: &Model| m.triangles().flatten().map(|p| p.y).fold(0.0, f32::max);
        assert!((top(&a) - 146.6).abs() < 0.01);
        assert!((top(&b) - 138.5).abs() < 0.01);
        assert!(b.triangles().count() > 4 * 2 * 130);
        let far = build(&stripped.params, &Seat::default(), Lod::Far).unwrap();
        assert!(far.triangles().count() < 20);
    }

    #[test]
    fn the_sphinx_shows_its_stages() {
        let sphinx = shipped()
            .entries
            .iter()
            .find(|e| e.id == "giza-sphinx")
            .unwrap();
        let tris = |i: usize| {
            let s = &sphinx.stages[i];
            build(&s.params, &Seat::default(), Lod::Full)
                .unwrap()
                .triangles()
                .count()
        };
        let by_sand = |sand: SphinxSand| {
            sphinx
                .stages
                .iter()
                .position(|s| matches!(&s.params, Params::Sphinx(p) if p.sand == sand))
                .unwrap()
        };
        assert!(tris(by_sand(SphinxSand::Shoulders)) > tris(by_sand(SphinxSand::Clear)));
    }

    #[test]
    fn tiers_follow_distance() {
        assert_eq!(lod_at(10.0, 230.0), Some(Lod::Full));
        assert_eq!(lod_at(2_000.0, 230.0), Some(Lod::Mid));
        assert_eq!(lod_at(20_000.0, 230.0), Some(Lod::Far));
        assert_eq!(lod_at(40_000.0, 230.0), None);
        assert_eq!(lod_at(5_000.0, 20.0), None);
    }

    mod properties {
        use super::*;
        use proptest::prelude::*;

        fn rank(lod: Option<Lod>) -> u8 {
            match lod {
                Some(Lod::Full) => 0,
                Some(Lod::Mid) => 1,
                Some(Lod::Far) => 2,
                None => 3,
            }
        }

        proptest! {
            #[test]
            fn lod_at_is_monotone_and_respects_range_bounds(
                s1 in 0.0f64..5_000.0,
                ds in 0.0f64..5_000.0,
                d1 in 0.0f64..100_000.0,
                dd in 0.0f64..100_000.0,
            ) {
                let s2 = s1 + ds;
                let (r1, r2) = (far_range_m(s1), far_range_m(s2));
                prop_assert!((MID_RANGE_M..=60_000.0).contains(&r1));
                prop_assert!((MID_RANGE_M..=60_000.0).contains(&r2));
                prop_assert!(r1 <= r2);
                prop_assert!(rank(lod_at(d1, s1)) <= rank(lod_at(d1 + dd, s1)));
                prop_assert!(rank(lod_at_scaled(d1, s1, 1.0)) <= rank(lod_at_scaled(d1, s1, 0.5)));
                prop_assert_eq!(
                    lod_at_scaled(far_range_m(s1), s1, 0.3),
                    Some(Lod::Far)
                );
            }

            #[test]
            fn extend_turned_preserves_heights_radii_and_collider_extents(
                cx in -20.0f32..20.0,
                cy in -5.0f32..20.0,
                cz in -20.0f32..20.0,
                sx in 0.5f32..10.0,
                sy in 0.5f32..10.0,
                sz in 0.5f32..10.0,
                ax in -20.0f32..20.0,
                az in -20.0f32..20.0,
                yaw in -std::f32::consts::PI..std::f32::consts::PI,
            ) {
                let about = Vec2::new(ax, az);
                let centre = Vec3::new(cx, cy, cz);
                let size = Vec3::new(sx, sy, sz);
                let mut child = Model::default();
                child.part([200, 180, 150]).cuboid(centre, size, Quat::IDENTITY);
                child.collide(centre, size);
                let orig_verts: Vec<Vec3> = child.triangles().flatten().collect();
                let orig_half = child.colliders[0].half;

                let mut parent = Model::default();
                parent.extend_turned(child, about, yaw);
                let turned_verts: Vec<Vec3> = parent.triangles().flatten().collect();
                prop_assert_eq!(turned_verts.len(), orig_verts.len());
                for (a, b) in orig_verts.iter().zip(&turned_verts) {
                    prop_assert!((a.y - b.y).abs() <= 1e-4);
                    let ra = Vec2::new(a.x, a.z).distance(about);
                    let rb = Vec2::new(b.x, b.z).distance(about);
                    prop_assert!((ra - rb).abs() <= 1e-3, "{ra} vs {rb}");
                }
                let c = parent.colliders[0];
                prop_assert_eq!(c.half, orig_half);
                let (sin, cos) = yaw.sin_cos();
                let d = Vec2::new(cx - ax, cz - az);
                let expected = Vec3::new(ax + d.x * cos - d.y * sin, cy, az + d.x * sin + d.y * cos);
                prop_assert!(c.centre.distance(expected) <= 1e-3);
            }
        }
    }
}
