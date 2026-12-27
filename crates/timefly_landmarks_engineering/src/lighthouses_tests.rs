use super::*;
use crate::GroundGrid;

fn light(style: Style, era: Era) -> Lighthouse {
    Lighthouse {
        style,
        era,
        lights: 1,
        range_nmi: Some(15.0),
        lantern_m: None,
        seed: 7,
    }
}

/// Level ground `m` over the sea under a whole footprint.
fn on(m: f32) -> Seat {
    Seat {
        approach_end_m: None,
        ground: Some(GroundGrid {
            origin_m: [-60.0, -20.0],
            step_m: 10.0,
            cols: 13,
            rows: 5,
            heights_m: vec![m - crate::EMBED_M as f32; 65],
        }),
    }
}

fn top(m: &Model) -> f32 {
    m.triangles()
        .flatten()
        .map(|p| p.y)
        .fold(f32::NEG_INFINITY, f32::max)
}

const STYLES: [Style; 3] = [Style::Tower, Style::Harbour, Style::Lightship];
const ERAS: [Era; 3] = [Era::Medieval, Era::CoalFire, Era::Lantern];
const LODS: [Lod; 3] = [Lod::Full, Lod::Mid, Lod::Far];

#[test]
fn every_light_builds_inside_its_footprint_at_every_distance() {
    for style in STYLES {
        for era in ERAS {
            for lights in 1..=3u8 {
                for (ground, lantern) in [(-12.0, None), (-12.0, Some(70.0)), (30.0, Some(48.0))] {
                    let mut p = light(style, era);
                    p.lights = lights;
                    p.lantern_m = lantern;
                    let half = match style {
                        Style::Lightship => Vec2::new(18.0, 6.0),
                        Style::Harbour => Vec2::splat(7.0),
                        Style::Tower => Vec2::splat(20.0),
                    };
                    let row = if style == Style::Lightship {
                        0.0
                    } else {
                        f32::from(lights - 1) * PAIR_M as f32 * 0.5
                    };
                    let half = half + Vec2::X * row;
                    let tops = LODS.map(|lod| {
                        let m = lighthouse(&p, &on(ground), lod).unwrap();
                        assert!(!m.colliders.is_empty());
                        for q in m.triangles().flatten() {
                            assert!(q.is_finite());
                            let inside = q.x.abs() <= half.x && q.z.abs() <= half.y;
                            assert!(inside, "{style:?} {era:?} x{lights} {q}");
                        }
                        top(&m)
                    });
                    // Nothing grows or shrinks as the fly comes near.
                    assert!(tops.iter().all(|t| (t - tops[0]).abs() < 0.01), "{tops:?}");
                }
            }
        }
    }
}

#[test]
fn the_lantern_height_is_over_the_sea_and_not_the_towers_own() {
    let mut p = light(Style::Tower, Era::Lantern);
    p.lantern_m = Some(70.0);
    let height = |p: &Lighthouse, ground: f32| {
        let foot = footing(p, &on(ground), 0.0, 0.0, 4.0);
        (foot.floor, light_m(p, foot.floor))
    };
    // On a 50 m cliff the tower makes up the rest.
    let (floor, tall) = height(&p, 50.0);
    assert!((floor + tall - 70.0).abs() < 0.2, "{floor} + {tall}");
    // Ground drawn too low or too high for any tower gets one of the usual size.
    assert_eq!([10.0, 90.0].map(|g| height(&p, g).1), [22.0, 22.0]);
    // Drawn in the sea, the light of a headland stands on a low rock, not on a pillar.
    assert_eq!(height(&p, -20.0), (CRAG_M, 22.0));
    // A sea rock's tower reaches its lantern, off a rock no higher than it needs.
    p.lantern_m = Some(45.0);
    let (rock, tall) = height(&p, -20.0);
    assert!(
        (rock + tall - 45.0).abs() < 0.2 && rock < 10.0,
        "{rock} + {tall}"
    );
    p.lantern_m = Some(22.0);
    assert_eq!(height(&p, -20.0), (ROCK_M, 19.0));
    p.lantern_m = None;
    assert_eq!(height(&p, 50.0).1, 22.0);
}

#[test]
fn a_harbour_light_in_the_water_stands_on_a_pier_and_a_dwelling_only_on_land() {
    let p = light(Style::Harbour, Era::Lantern);
    let foot = footing(&p, &on(-3.0), 0.0, 0.0, 4.0);
    assert_eq!((foot.floor, foot.dry), (PIER_M, false));
    let tower = light(Style::Tower, Era::Lantern);
    let slate = |ground: f32| {
        lighthouse(&tower, &on(ground), Lod::Mid)
            .unwrap()
            .meshes()
            .iter()
            .any(|(c, _)| *c == SLATE)
    };
    assert!(slate(20.0) && !slate(-20.0));
}

#[test]
fn a_lightship_floats_with_a_lantern_a_mast() {
    let p = light(Style::Lightship, Era::Lantern);
    let one = lighthouse(&p, &Seat::default(), Lod::Mid).unwrap();
    let two = lighthouse(&Lighthouse { lights: 2, ..p }, &Seat::default(), Lod::Mid).unwrap();
    assert!(two.triangles().count() > one.triangles().count());
    let keel = one.triangles().flatten().map(|q| q.y).fold(0.0, f32::min);
    assert!((-2.0..-1.0).contains(&keel), "{keel}");
    // Her planks run fore and aft; the grain of her masts stands upright.
    let planked = |finish| {
        let looks = one.looks();
        looks.iter().filter(|(l, _)| l.finish == finish).count()
    };
    assert_eq!((planked(Finish::Planking), planked(Finish::Timber)), (3, 1));
}
