//! The herds of the living animals and of the Ice Ages, as the surveys stand them in a tile.

use super::{Figure, Mover, Party, Range, STEP_S, Stood, goes_in_herds, way};
use crate::cenozoic::{self, Species};
use crate::limbs::{Limb, limbs};
use crate::modern::{self, Animal};
use crate::{
    BROWSER, HORNED, PLATED, browser, desert, dinosaur, early, grazers, herds, kangaroo, on_foot,
};
use bevy_math::{DVec2, DVec3, Vec3, Vec3Swizzles};

/// The legs of the model of `kind`.
pub(super) fn legs_of(kind: usize) -> Vec<Limb> {
    let model = match kind {
        BROWSER => browser(),
        HORNED => grazers::horned(),
        PLATED => grazers::plated(),
        k if dinosaur(k).is_some() => dinosaur(k).unwrap(),
        k if desert::is_camel(k) => desert::camel(k > desert::BASE),
        k if k >= on_foot::BASE => {
            let mut models = on_foot::models().into_iter();
            models.nth(k - on_foot::BASE).unwrap()
        }
        k if k >= modern::BASE => modern::model(modern::ALL[k - modern::BASE]),
        k if k >= cenozoic::BASE => cenozoic::model(cenozoic::ALL[k - cenozoic::BASE]),
        k => early::models().into_iter().nth(k - early::LYSTRO).unwrap(),
    };
    limbs(model.iter().map(|(_, m)| *m))
}

fn slope(p: DVec2) -> f64 {
    40. + 0.05 * p.x - 0.03 * p.y
}

/// `count` of `kind`, `gap` (m) apart, the second a young one, in one 64 m tile.
fn herd(kind: usize, count: usize, gap: f64, seed: u32) -> Party {
    let place = |i: usize| {
        let out = if i == 0 {
            0.
        } else {
            gap * (1.08 + ((i - 1) as f64 * 0.31).sqrt() * 0.64)
        };
        way(2.399_963 * i as f64) * out
    };
    let one = |i: usize| Stood {
        kind,
        at: DVec2::new(2., -3.) + place(i),
        yaw: 0.4 * i as f32,
        scale: if i == 1 { 0.58 } else { 0.9 + 0.01 * i as f32 },
    };
    let stood: Vec<_> = (0..count).map(one).collect();
    let range = Range::new(DVec2::ZERO, 32., Vec::new(), slope, |_| false);
    let legs = legs_of(kind);
    Party::group(range, &|_| legs.clone(), &stood, seed).unwrap()
}

/// The kinds that a survey stands together, how many at most and how far apart.
fn all() -> Vec<(usize, usize, f64)> {
    let living = |a: Animal, count, gap| (modern::BASE + a as usize, count, gap);
    let fossil = |s: Species, count, gap| (cenozoic::BASE + s as usize, count, gap);
    let lioness = on_foot::walking(herds::LIONESS).unwrap();
    vec![
        living(Animal::Elephant, 7, 7.1),
        living(Animal::Giraffe, 5, 5.7),
        living(Animal::Llama, 7, 2.8),
        living(Animal::Ostrich, 5, 2.5),
        living(Animal::Emu, 5, 2.2),
        living(Animal::Roo, 10, 3.8),
        (lioness, 6, 4.1),
        fossil(Species::Bison, 15, 5.6),
        fossil(Species::Yak, 10, 5.4),
        fossil(Species::Muskox, 12, 4.2),
        fossil(Species::Gomphotherium, 3, 4.6),
        fossil(Species::Woolly, 3, 4.6),
        fossil(Species::Columbian, 3, 4.6),
    ]
}

#[test]
fn herds_walk_on_together_without_running_into_each_other() {
    for (kind, count, gap) in all() {
        assert!(goes_in_herds(on_foot::resting(kind)));
        let mut p = herd(kind, count, gap, 7);
        let began: Vec<_> = p.movers().iter().map(|m| m.at).collect();
        assert_eq!(began.len(), count);
        let mut farthest = vec![0f64; count];
        // Two that stand nearer than this side by side are in each other.
        let sizes: Vec<_> = p.beasts().iter().map(|b| f64::from(b.scale)).collect();
        let girth = 0.7 * f64::from(crate::footprint(kind).2);
        let (mut brushed, mut widest) = (0, 0f64);
        let steps = (400. / STEP_S) as usize;
        for _ in 0..steps {
            p.advance(STEP_S);
            let at: Vec<_> = p.movers().iter().map(|m| m.at).collect();
            for (i, a) in at.iter().enumerate() {
                farthest[i] = farthest[i].max(a.distance(began[i]));
                let near = (at[..i].iter().zip(&sizes))
                    .filter(|(b, size)| b.distance(*a) < girth * (**size + sizes[i]));
                brushed += near.count();
                widest = widest.max(a.distance(at[0]));
            }
        }
        assert!(farthest.iter().all(|d| *d > 4.), "{kind}: {farthest:?}");
        assert!(brushed < steps * count / 50, "{kind}: {brushed}");
        assert!(widest < 64., "{kind}: {widest}");
    }
}

#[test]
fn no_foot_of_a_herd_slides_and_the_legs_reach_them_all() {
    for (kind, count, gap) in all() {
        let mut p = herd(kind, count.min(5), gap, 3);
        let legs = legs_of(kind);
        let mut worst = 0f64;
        for _ in 0..4000 {
            let before: Vec<_> = p.movers().into_iter().map(Mover::gait_planted).collect();
            p.advance(STEP_S);
            let sizes = p.beasts();
            let figures = p.figures(&slope);
            for (i, m) in p.movers().into_iter().enumerate() {
                let feet = before[i].iter().zip(m.gait_planted());
                for ((was, is), limb) in feet.zip(&legs) {
                    let Some(is) = is else { continue };
                    if let Some(was) = was {
                        assert_eq!(*was, is, "{kind}: a foot slid");
                    }
                    let want = DVec3::new(is.x, slope(is), is.y);
                    let off = figures[i].sole(limb, sizes[i].scale).distance(want);
                    worst = worst.max(off / f64::from(limb.hip.y * sizes[i].scale));
                }
            }
        }
        assert!(worst < 0.06, "{kind}: {worst}");
    }
}

/// A point of the neck's end piece, as `figure` holds it, over the ground (m).
fn head_m(figure: &Figure, p: Vec3) -> f64 {
    let [_, head] = figure.nod(0.).unwrap();
    let p = figure.at + (figure.turn * head.apply(p)).as_dvec3();
    p.y - slope(p.xz())
}

#[test]
fn kangaroos_hop_with_both_feet_at_once_and_graze_with_their_mouths_at_the_grass() {
    let kind = modern::BASE + Animal::Roo as usize;
    let nose = kangaroo::NECK.poll + Vec3::new(0.38, -0.1, 0.);
    let stood = |i: usize| Stood {
        kind,
        at: DVec2::new(3.8 * i as f64, 0.),
        yaw: 0.,
        scale: 1.,
    };
    let range = Range::new(DVec2::ZERO, 32., Vec::new(), slope, |_| false);
    let legs = legs_of(kind);
    let mut p = Party::group(range, &|_| legs.clone(), &[0, 1, 2].map(stood), 4).unwrap();
    let hip = |f: &Figure| {
        let hip = f.at + (f.turn * (legs[0].hip * Vec3::new(1., 1., 0.))).as_dvec3();
        hip.y - slope(hip.xz())
    };
    let (mut hops, mut highest, mut grazed) = (0, 0f64, 0);
    let mut was = 0.;
    for _ in 0..(200. / STEP_S) as usize {
        let before = p.movers()[0].gait_planted();
        p.advance(STEP_S);
        let after = p.movers()[0].gait_planted();
        assert_eq!(after[0].is_some(), after[1].is_some());
        hops += usize::from(before[0].is_some() && after[0].is_none());
        let figure = p.figures(&slope)[0];
        let now = hip(&figure);
        assert!((0.55..1.6).contains(&now), "{now}");
        // Its body never jerks.
        assert!(was == 0. || (now - was).abs() < 3. * STEP_S, "{was} {now}");
        was = now;
        if after[0].is_none() && figure.going > 0.9 && figure.bow < 0.3 {
            highest = highest.max(now);
        }
        if figure.bow > 0.99 && figure.going == 0. {
            let mouth = head_m(&figure, nose);
            assert!((-0.12..0.12).contains(&mouth), "{mouth}");
            grazed += 1;
        }
    }
    assert!(hops > 30, "{hops}");
    assert!(highest > 1.2, "{highest}");
    assert!(grazed > 1000, "{grazed}");
}
