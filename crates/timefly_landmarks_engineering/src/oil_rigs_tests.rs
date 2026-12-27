use super::*;
use timefly_landmarks_kit::RIVER_FOOTING_M;

fn min_y(m: &Model) -> f32 {
    m.triangles()
        .flatten()
        .map(|p| p.y)
        .fold(f32::INFINITY, f32::min)
}

#[test]
fn all_oil_rig_styles_build_across_lods() {
    let styles = [
        OilRigStyle::WoodenDerrick,
        OilRigStyle::Pumpjack,
        OilRigStyle::LandRig,
        OilRigStyle::OffshorePier,
        OilRigStyle::OffshoreJacket,
        OilRigStyle::OffshoreGravityBase,
        OilRigStyle::OffshoreFloating,
    ];
    for style in styles {
        let p = OilRig {
            style,
            size: 3,
            water_m: Some(120.0),
            flare: true,
            seed: 42,
        };
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = oil_rig(&p, &Seat::default(), lod).expect("rig builds");
            assert!(m.has_parts());
            if style.offshore() {
                assert!(
                    min_y(&m) <= -RIVER_FOOTING_M + 0.5,
                    "{style:?} {lod:?} must reach seabed footing"
                );
            }
        }
    }
}

#[test]
fn pumpjack_exposes_animated_beam_for_full_and_mid() {
    let p = OilRig {
        style: OilRigStyle::Pumpjack,
        size: 2,
        water_m: None,
        flare: false,
        seed: 7,
    };
    assert!(pumpjack_motion_part(&p, &Seat::default(), Lod::Full).is_some());
    assert!(pumpjack_motion_part(&p, &Seat::default(), Lod::Mid).is_some());
    assert!(pumpjack_motion_part(&p, &Seat::default(), Lod::Far).is_none());
}
