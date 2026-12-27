use super::oil_rigs;
use super::*;
use timefly_landmarks_kit::RIVER_FOOTING_M;

fn min_y(m: &Model) -> f32 {
    m.triangles()
        .flatten()
        .map(|p| p.y)
        .fold(f32::INFINITY, f32::min)
}

#[test]
fn all_bespoke_oil_landmarks_build_across_phases_and_lods() {
    let cases: &[(&str, &[Option<&str>], bool)] = &[
        ("drake-well", &[Some("original"), Some("museum")], false),
        (
            "spindletop",
            &[Some("boom"), Some("deep-boom"), Some("monument")],
            false,
        ),
        ("summerland-oil-field", &[Some("early"), Some("peak")], true),
        ("bibi-heybat", &[Some("derricks"), Some("pumpjacks")], false),
        ("neft-dashlari", &[Some("early"), Some("city")], true),
        ("ship-shoal-32", &[Some("standing")], true),
        (
            "ekofisk",
            &[Some("early"), Some("tank"), Some("barrier")],
            true,
        ),
        ("troll-a", &[Some("standing")], true),
        ("hibernia", &[Some("standing")], true),
        ("thunder-horse", &[Some("standing")], true),
    ];
    for &(id, phases, offshore) in cases {
        for &phase in phases {
            for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                let mut s = Site::new(lod, phase, false);
                assert!(oil_rigs::build(&mut s, id), "{id} should dispatch");
                assert!(
                    s.0.m.has_parts(),
                    "{id} {phase:?} {lod:?} must have geometry"
                );
                if offshore {
                    assert!(
                        min_y(&s.0.m) <= -RIVER_FOOTING_M + 0.5,
                        "{id} {phase:?} {lod:?} must reach seabed footing"
                    );
                }
            }
        }
    }
}
