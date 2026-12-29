use std::collections::HashMap;

use bevy::math::Vec3Swizzles;
use timefly_core::transport::elevated::decks::Decks;
use timefly_railways::urban::Support;
use timefly_railways::{elevated, piers};
use timefly_settlement::survey::Survey;

use super::*;

/// The streets of a part of New York, and the elevated lines' columns there.
struct Laid {
    faces: Vec<[Vec3; 4]>,
    groups: Vec<piers::Group>,
}

const GROUND_M: f32 = 10.0;

fn lay(year: i32, lat: f64, lon: f64) -> Laid {
    let (_, source) = flat_in(year, lat, lon);
    let key = SettlementTileKey { ix: 0, iz: 0 };
    let mut inputs = shipped_inputs(&source, key);
    inputs.roads.collect_landings(&source, key);
    let (mut survey, mut placed) = (Survey::default(), Vec::new());
    while inputs.pending() {
        inputs.step(&source, key, &mut survey, &mut placed);
    }
    let chunks = survey.chunks.values();
    let faces = chunks.flat_map(|c| {
        let raised = c.freeways.iter().map(|r| r.corners);
        c.roads.iter().map(|r| r.corners).chain(raised)
    });
    let faces: Vec<_> = faces.collect();
    let spec = &source.grid.spec;
    let basis = spec.frame().basis();
    let decks = Decks::new(&basis, spec.snapshot.year(), |_| GROUND_M.into()).expect("the lines");
    // Well inside the streets that were laid.
    let mut groups = HashMap::new();
    let inside = |at: DVec2| at.min_element() > 30.0 && at.max_element() < 1_500.0;
    for bent in decks.bents().filter(|b| inside(b.at)) {
        let rise = bent.height as f32 - GROUND_M;
        if rise < 3.0 {
            continue;
        }
        let support = Support {
            span: elevated::over(&bent, DVec2::ZERO, rise),
            arch: false,
            keep_off: Vec::new(),
        };
        piers::group(&mut groups, DVec2::ZERO, support);
    }
    Laid {
        faces,
        groups: groups.into_values().collect(),
    }
}

/// Whether `p` is on the street `face` in plan.
fn on(face: &[Vec3; 4], p: Vec2) -> bool {
    let corners = face.map(|c| c.xz());
    let turns = [0, 1, 2, 3].map(|i| (corners[(i + 1) % 4] - corners[i]).perp_dot(p - corners[i]));
    turns.iter().all(|&t| t > 0.0) || turns.iter().all(|&t| t < 0.0)
}

/// The street faces by the squares their bounds touch: a corner needs only its own square's.
struct Squares<'a>(HashMap<IVec2, Vec<&'a [Vec3; 4]>>);

impl<'a> Squares<'a> {
    fn new(faces: &'a [[Vec3; 4]]) -> Self {
        let mut squares: HashMap<_, Vec<_>> = HashMap::new();
        for face in faces {
            let [a, b, c, d] = face.map(|c| c.xz());
            let low = Self::square(a.min(b).min(c).min(d));
            let high = Self::square(a.max(b).max(c).max(d));
            for x in low.x..=high.x {
                for z in low.y..=high.y {
                    squares.entry(IVec2::new(x, z)).or_default().push(face);
                }
            }
        }
        Self(squares)
    }

    fn square(p: Vec2) -> IVec2 {
        (p / 16.0).floor().as_ivec2()
    }

    fn any_on(&self, p: Vec2) -> bool {
        let near = self.0.get(&Self::square(p));
        near.is_some_and(|faces| faces.iter().any(|f| on(f, p)))
    }
}

/// How many columns' corners stand in the ground, and how many of those in a street.
fn feet(laid: &Laid, streets: &Squares, roads: &[&[[Vec3; 4]]]) -> [usize; 2] {
    let mut feet = [0; 2];
    for mesh in laid.groups.iter().filter_map(|g| g.mesh(roads)) {
        let points = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        for p in points.as_float3().unwrap() {
            if p[1] < GROUND_M - 1.0 {
                let p = Vec2::new(p[0], p[2]);
                feet[0] += 1;
                feet[1] += usize::from(streets.any_on(p));
            }
        }
    }
    feet
}

/// Tony, 2026-12-28: "We should make sure the elevated train pillars never block the streets
/// below."
#[test]
fn no_pillar_of_an_elevated_line_stands_in_a_street() {
    // Queens Plaza, with its many lanes, and Broadway in Brooklyn.
    for (year, lat, lon) in [(2026, 40.7555, -73.9450), (2026, 40.7120, -73.9650)] {
        let laid = lay(year, lat, lon);
        let streets = Squares::new(&laid.faces);
        let [under_the_deck, in_the_way] = feet(&laid, &streets, &[]);
        let [stand, block] = feet(&laid, &streets, &[&laid.faces]);
        println!("{lat} {lon}: {in_the_way} of {under_the_deck}, now {block} of {stand}");
        assert!(in_the_way > 0);
        assert_eq!(block, 0);
        // The decks still stand on most of them.
        assert!(stand * 10 > under_the_deck * 7);
    }
}
