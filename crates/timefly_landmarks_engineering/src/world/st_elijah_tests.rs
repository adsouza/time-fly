use super::*;
use crate::interiors::probe::blocked;
use crate::mine::probe::{closed, lamps_hang, whole};
use timefly_core::flight::underground::Cavity;

fn at(lod: Lod) -> Model {
    super::super::build(ID, Some("church"), None, lod).expect("the church")
}

#[test]
fn the_fly_goes_in_over_the_gallery_to_the_altar_and_the_hall() {
    let m = at(Lod::Full);
    let rooms = Cavity(m.rooms.clone());
    let way = [
        Vec3::new(3., 2.4, 0.),
        Vec3::new(START_X, FLOOR_M + 2., 0.),
        Vec3::new(NAVE_X[0], GALLERY_M + 2.2, 0.),
        Vec3::new(92., GALLERY_M + 2., 0.),
        Vec3::new(100., NAVE_M + 2.2, 0.),
        Vec3::new(112., NAVE_M + 2.2, 0.),
        Vec3::new(100., NAVE_M + 2.2, 0.),
        Vec3::new(100., NAVE_M + 2., 9.),
        Vec3::new(100., NAVE_M + 2.4, 15.),
    ];
    for leg in way.windows(2) {
        assert_eq!(blocked(&m, leg[0], leg[1]), None, "{leg:?}");
        for i in 0..=100 {
            let p = leg[0].lerp(leg[1], i as f32 / 100.);
            assert!(rooms.contains(p.as_dvec3()), "{p}");
        }
    }
}

#[test]
fn the_rock_closes_round_the_church() {
    let m = at(Lod::Full);
    let halls = mine().halls;
    closed(&m, &halls, |p| p.x < START_X);
    lamps_hang(&m, &halls);
    whole(
        &m,
        &[
            Vec3::new(100., NAVE_M + 2.6, 0.),
            Vec3::new(100., NAVE_M + 2.4, 12.),
            Vec3::new(100., NAVE_M + 2., 5.),
        ],
    );
}

#[test]
fn the_nave_has_its_published_size() {
    let h = nave();
    assert_eq!(h.hi - h.lo, Vec3::new(30., 7., 5.3));
}

#[test]
fn from_afar_only_the_yard_is_drawn() {
    for lod in [Lod::Mid, Lod::Far] {
        let m = at(lod);
        assert!(m.rooms.is_empty() && m.lamps.is_empty());
        assert!(m.triangles().flatten().all(|p| p.x < 66. && p.y > -5.));
    }
}
