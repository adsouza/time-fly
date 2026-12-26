use super::*;

fn at(phase: &str, lod: Lod) -> Model {
    super::super::build(ID, Some(phase), None, lod).expect("the mine")
}

fn top(m: &Model) -> f32 {
    m.triangles().flatten().map(|p| p.y).fold(0., f32::max)
}

#[test]
fn the_chimney_stands_only_while_the_mine_works() {
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        assert!((top(&at("works", lod)) - CHIMNEY_M).abs() < 0.2);
        for phase in ["shut", "museum"] {
            let high = top(&at(phase, lod));
            assert!((high - TOWER_M).abs() < 0.7, "{phase} {high}");
        }
    }
}

#[test]
fn the_orange_stairs_come_with_the_museum() {
    let orange = |phase| {
        at(phase, Lod::Full)
            .meshes()
            .iter()
            .any(|(c, _)| *c == ORANGE)
    };
    assert!(!orange("works") && !orange("shut") && orange("museum"));
}

#[test]
fn the_works_stand_on_their_pad() {
    for phase in ["works", "shut", "museum"] {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let m = at(phase, lod);
            let n = m.triangles().count();
            assert!(n < [60_000, 20_000, 8_000][lod as usize], "{phase} {n}");
            for p in m.triangles().flatten() {
                assert!(p.x.abs() < 175. && p.z.abs() < 150., "{phase} {p}");
            }
        }
    }
}
