use super::*;
use crate::models::Lod;

fn model(site: &str, phase: &str, lod: Lod) -> Model {
    crate::world::build(site, Some(phase), None, lod).unwrap()
}

fn top(m: &Model) -> f32 {
    m.triangles().flatten().map(|p| p.y).fold(0., f32::max)
}

/// How high the solid ground stands at `p`.
fn solid(m: &Model, p: Vec2) -> f32 {
    m.colliders
        .iter()
        .filter(|c| {
            let d = Vec2::from_angle(c.yaw).rotate(p - c.centre.xz());
            d.x.abs() <= c.half.x && d.y.abs() <= c.half.z
        })
        .map(|c| c.centre.y + c.half.y)
        .fold(0., f32::max)
}

#[test]
fn heights_follow_the_surveys() {
    for (site, phase, height, within) in [
        ("xanthos-harpy-tomb", "pair", 8.87, 0.01),
        ("nemrut-dag", "dug", 49., 0.6),
        ("gordion-midas-mound", "worn", 53., 0.5),
        ("ani-cathedral", "dome", 38., 0.1),
        ("pergamon-theatre", "worn", 36., 0.7),
        ("ephesus-celsus-library", "raised", 16.7, 0.5),
        // Pliny's 140 Roman or Greek feet: 41.4 to 44.8 m.
        ("halicarnassus-mausoleum", "whole", 44., 1.),
    ] {
        let got = top(&model(site, phase, Lod::Full));
        assert!((got - height).abs() <= within, "{site}: {got}");
    }
}

#[test]
fn a_mound_is_solid_under_its_slope() {
    let m = model("gordion-midas-mound", "worn", Lod::Full);
    for (x, height) in [(0., 53.), (46., 44.), (100., 19.), (140., 3.)] {
        let got = solid(&m, Vec2::new(x, 3.));
        assert!((got - height).abs() < 3., "{x} m out: {got}");
    }
    assert_eq!(solid(&m, Vec2::new(156., 0.)), 0.);
}

#[test]
fn stadium_seats_are_solid_and_its_track_is_open() {
    let m = model("aphrodisias-stadium", "games", Lod::Full);
    for x in [-90., 0., 90.] {
        assert!(solid(&m, Vec2::new(x, 0.)) < 1.);
        let (low, high) = (solid(&m, Vec2::new(x, 18.)), solid(&m, Vec2::new(x, 32.)));
        assert!(low > 1.5 && high > low + 6., "{low} to {high}");
    }
    assert!(solid(&m, Vec2::new(131., 0.)) > 10.);
}

#[test]
fn ani_loses_its_dome_and_then_a_corner() {
    let corner = Vec2::new(-13., -10.2);
    let [dome, open, fallen] =
        ["dome", "open", "corner"].map(|p| model("ani-cathedral", p, Lod::Full));
    assert!(top(&dome) > top(&open) + 12.);
    assert!(solid(&dome, Vec2::ZERO) > 30.);
    assert!(solid(&open, Vec2::ZERO) < 2.);
    assert!(solid(&open, corner) > 12.);
    assert!(solid(&fallen, corner) < 7.);
}

#[test]
fn the_harpy_tomb_loses_its_reliefs() {
    let count = |p: &str| {
        model("xanthos-harpy-tomb", p, Lod::Full)
            .triangles()
            .count()
    };
    assert!(count("bare") < count("pair"));
}

#[test]
fn an_arch_runs_round_to_its_crown() {
    for pointed in [false, true] {
        let line = arch(2., 5., pointed, 6);
        let high = line.iter().map(|p| p.y).fold(0., f32::max);
        assert!((high - 5.).abs() < 1e-4);
        assert_eq!(line.first().map(|p| p.x), Some(1.));
        assert_eq!(line.last().map(|p| (p.x, p.y)), Some((-1., 0.)));
    }
}

#[test]
fn mausolus_has_36_columns_with_air_between_them() {
    use super::halicarnassus::RING;
    let ring = RING.ring();
    assert_eq!(ring.len(), 36);
    let m = model("halicarnassus-mausoleum", "whole", Lod::Full);
    let y = RING.floor_m() + 6.;
    let blocked = |p: Vec2| {
        m.colliders
            .iter()
            .any(|c| ((point(p, y) - c.centre).abs() - c.half).max_element() <= 0.)
    };
    for (i, &p) in ring.iter().enumerate() {
        assert!(blocked(p), "column {i}");
        assert!(!blocked((p + ring[(i + 1) % 36]) * 0.5), "bay {i}");
    }
}
