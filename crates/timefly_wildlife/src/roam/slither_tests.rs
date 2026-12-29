use super::super::STEP_S;
use super::*;
use crate::modern::{self, Animal};
use crate::snakes::{BOA, PYTHON};

fn kinds() -> [(usize, Snake); 2] {
    [
        (modern::BASE + Animal::Python as usize, PYTHON),
        (modern::BASE + Animal::Boa as usize, BOA),
    ]
}

fn slope(p: DVec2) -> f64 {
    40. + 0.05 * p.x - 0.03 * p.y
}

fn snake(which: usize, trees: &[(DVec2, f64)], seed: u32) -> Slither {
    let range = Range::new(DVec2::ZERO, 32., trees.to_vec(), slope, |_| false);
    let (kind, snake) = kinds()[which];
    Slither::new(kind, snake, 1., range, DVec2::new(1., 2.), seed)
}

fn wood() -> Vec<(DVec2, f64)> {
    let mut dice = Dice::new(7);
    (0..90)
        .map(|_| {
            let at = DVec2::new(dice.between(-30., 30.), dice.between(-30., 30.));
            (at, dice.between(0.1, 0.6))
        })
        .filter(|(at, r)| at.distance(DVec2::new(1., 2.)) > 1.6 + r)
        .collect()
}

#[test]
fn it_crosses_its_tile_and_rests() {
    for which in 0..2 {
        for seed in 0..4 {
            let mut s = snake(which, &[], seed);
            let (mut gone, mut coiled, mut lay) = (0., 0, 0);
            let mut furthest = 0f64;
            let start = s.place(0.);
            for _ in 0..(600. / STEP_S) as usize {
                let at = s.place(0.);
                s.advance(STEP_S);
                gone += s.place(0.).distance(at);
                furthest = furthest.max(s.place(0.).distance(start));
                match s.doing {
                    Doing::Lie { coiled: true, .. } => coiled += 1,
                    Doing::Lie { .. } => lay += 1,
                    _ => {}
                }
            }
            assert!(gone > 8. * s.long, "{which} {seed}: {gone}");
            assert!(furthest > 2. * s.long, "{which} {seed}: {furthest}");
            assert!(coiled + lay > 1000, "{which} {seed}: {coiled} {lay}");
        }
    }
}

#[test]
fn the_body_passes_where_the_head_went() {
    for which in 0..2 {
        let mut s = snake(which, &wood(), 5);
        let mut heads: Vec<DVec2> = Vec::new();
        let mut gone = 0.;
        while gone < 1.5 * s.long {
            let at = s.place(0.);
            s.advance(STEP_S);
            gone += at.distance(s.place(0.));
            heads.push(s.place(0.));
        }
        for i in 0..=20 {
            let p = s.place(s.long * f64::from(i) / 20.);
            let off = heads.iter().map(|h| h.distance(p)).fold(f64::MAX, f64::min);
            assert!(off < 0.6 * s.step_m() + 0.01, "{which} {i}: {off}");
        }
    }
}

#[test]
fn it_keeps_off_trunks_and_moves_smoothly() {
    let trees = wood();
    for which in 0..2 {
        for seed in 0..8 {
            let mut s = snake(which, &trees, seed);
            let mut gone = 0.;
            for i in 0..6000 {
                let before = s.spine(&slope);
                s.advance(STEP_S);
                let after = s.spine(&slope);
                gone += before[0].0.distance(after[0].0);
                for ((a, _), (b, turn)) in before.iter().zip(&after) {
                    // Over its own coils a joint also rises and sinks.
                    let (flat, up) = ((*b - *a).with_y(0.).length(), (b.y - a.y).abs());
                    assert!(
                        flat <= 1.01 * PACE_PS * s.long * STEP_S,
                        "{which} {seed} {i}"
                    );
                    assert!(up <= 0.5 * s.girth_m(), "{which} {seed} {i}: {up}");
                    assert!(turn.is_finite() && turn.is_normalized());
                }
                for (at, r) in &trees {
                    let gap = s.front().distance(*at) - r;
                    assert!(
                        gap > 0.99 * SQUEEZE * s.girth_m(),
                        "{which} {seed} {i}: {gap}"
                    );
                }
            }
            assert!(gone > 8. * s.long, "{which} {seed}: held up after {gone} m");
        }
    }
}

#[test]
fn a_part_that_crosses_another_lies_on_top() {
    let mut crossings = 0;
    for seed in 0..8 {
        let mut s = snake(seed as usize % 2, &[], seed);
        let next = (8. * s.girth_m() * (JOINTS - 1) as f64 / s.long).ceil() as usize;
        for _ in 0..2000 {
            s.advance(STEP_S);
            let spine = s.spine(&|_| 0.);
            for i in 0..JOINTS {
                assert!(spine[i].0.y >= 0.7 * s.radius_m(i));
                for k in i + next..JOINTS {
                    let off = spine[i].0 - spine[k].0;
                    if off.with_y(0.).length() < 0.3 * (s.radius_m(i) + s.radius_m(k)) {
                        crossings += 1;
                        assert!(off.y > 0.5 * s.radius_m(k), "{seed}: {i} over {k}: {off}");
                    }
                }
            }
        }
    }
    assert!(crossings > 100, "{crossings}");
}

#[test]
fn it_winds_from_side_to_side_and_its_head_leads() {
    let mut s = snake(0, &[], 1);
    let mut wide = 0f64;
    let mut out = 0;
    for _ in 0..8000 {
        s.advance(STEP_S);
        let spine = s.spine(&slope);
        let f = s.figure(&slope);
        out += usize::from(f.gape > 0.5);
        let ahead = f.turn * Vec3::X;
        let on = (spine[0].0 - spine[1].0).as_vec3().with_y(0.).normalize();
        assert!(ahead.dot(on) > 0.95, "{ahead} {on}");
        assert!((f.at.y - slope(DVec2::new(f.at.x, f.at.z))).abs() < 0.8);
        if let Doing::Crawl { .. } = s.doing
            && s.mps > 0.9 * PACE_PS * s.long
        {
            let (a, b) = (s.place(0.), s.place(0.8 * s.long));
            let line = (b - a).normalize();
            let aside = |i: i32| (s.place(0.02 * f64::from(i) * s.long) - a).perp_dot(line);
            let (lo, hi) = (0..40)
                .map(aside)
                .fold((0f64, 0f64), |(lo, hi), v| (lo.min(v), hi.max(v)));
            wide = wide.max(hi - lo);
        }
    }
    assert!(wide > 0.08 * s.long, "{wide}");
    assert!(out > 100, "{out}");
}
