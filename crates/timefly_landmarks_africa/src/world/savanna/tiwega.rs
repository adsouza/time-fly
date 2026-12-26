//! Three furnaces of clay near Kaya that made iron with no bellows: the tall shaft pulled its own
//! wind through the holes at its foot. Round them lie the heaps of slag they threw away.
use super::*;

const CLAY: Colour = [172, 108, 74];
const BURNT: Colour = [112, 66, 48];
const SLAG: Colour = [66, 58, 56];

pub(super) fn furnaces(s: &mut Site) {
    let cold = s.phase == Some("now");
    s.with_finish(Finish::Plaster, |s| {
        for (i, [x, z]) in [[-9., -2.], [1., 3.], [11., -3.]].into_iter().enumerate() {
            furnace(s, Vec2::new(x, z), i, cold);
        }
        heaps(s, cold);
        if cold {
            return;
        }
        // Charcoal and ore in baskets, and a roof for the master smelter.
        hut(s, [PALM, STRAW], Vec2::new(-2., -13.), 0., [2.2, 2., 2.]);
        for i in 0..7 {
            let p = Vec2::new(-14. + 1.7 * i as f32, 9.5 + spread(i));
            let c = if i % 2 == 0 { SOOT } else { BURNT };
            s.post(c, p, &[(0.6, 0.), (0.75, 0.6), (0., 1.)], s.steps(8, 6, 4));
        }
    });
}

/// A shaft 2.6 m high, thick at the foot, open at the top.
fn furnace(s: &mut Site, p: Vec2, seed: usize, cold: bool) {
    let n = s.steps(18, 10, 6);
    let h = if cold { [2.6, 2.3, 2.5][seed] } else { 2.8 };
    let r = 1.05;
    s.post(
        CLAY,
        p,
        &[
            (1.35 * r, 0.),
            (1.2 * r, 0.7),
            (0.86 * r, 0.66 * h),
            (0.6 * r, h),
        ],
        n,
    );
    let mouth = if cold { SOOT } else { [226, 120, 48] };
    s.post(mouth, p, &[(0.4 * r, h), (0.38 * r, h + 0.04)], n);
    if !s.near() {
        return;
    }
    s.post(BURNT, p, &[(0.62 * r, h - 0.12), (0.64 * r, h + 0.02)], n);
    let holes = s.steps(9, 6, 4);
    for i in 0..holes {
        let way = radial(i, holes);
        let at = p + way * 1.24 * r;
        let (wide, high) = if i == 0 { (0.7, 0.9) } else { (0.3, 0.4) };
        let line = arch(wide, high, false, s.steps(5, 3, 1));
        s.relief(mouth, point(at, 0.12), way, &line, 0.1);
    }
}

/// A ring of slag round the furnaces, taller where they worked longest.
fn heaps(s: &mut Site, cold: bool) {
    let n = s.steps(26, 18, 10);
    for i in 0..n {
        let way = radial(i, n);
        if way.y > 0.8 {
            continue;
        }
        let p = way * (17. + 5. * spread(i * 7));
        let r = 2.2 + 2.6 * spread(i * 3);
        let h = 0.42 * r * if cold { 1. } else { 0.7 };
        s.post(
            SLAG,
            p,
            &[(r, 0.), (0.62 * r, 0.7 * h), (0., h)],
            s.steps(9, 6, 5),
        );
    }
}
