//! The holy terrace of Sarmizegetusa Regia, the Dacians' capital in the mountains: temples of
//! wooden and stone pillars, a paved road and a sun of stone. `+x` runs north and `+z` east.
use super::*;

const LIME: Colour = [206, 200, 182];
const ANDESITE: Colour = [138, 134, 132];
const SHINGLE: Colour = [128, 108, 84];
const LOG: Colour = [138, 104, 72];

/// An oblong temple of pillars in rows.
struct Hall {
    at: [f32; 2],
    /// Degrees.
    turn: f32,
    /// Pillars along and across, and the gaps between them.
    rows: [usize; 2],
    gap: [f32; 2],
    stone: Colour,
}

const fn hall(at: [f32; 2], turn: f32, rows: [usize; 2], gap: [f32; 2], stone: Colour) -> Hall {
    Hall {
        at,
        turn,
        rows,
        gap,
        stone,
    }
}

const HALLS: [Hall; 5] = [
    hall([-59.2, -8.4], 19., [15, 4], [2.1, 3.4], LIME),
    hall([-46.6, -25.1], 21., [8, 4], [2.2, 3.4], LIME),
    hall([30.2, -25.9], 22., [10, 6], [3.8, 5.8], ANDESITE),
    hall([61.9, 17.9], 174., [6, 3], [2.4, 3.4], ANDESITE),
    hall([57.5, 4.1], 174., [6, 3], [2.6, 3.4], ANDESITE),
];
const GREAT: Vec2 = Vec2::new(21.2, 27.7);
const SMALL: Vec2 = Vec2::new(56.8, 36.3);
const SUN: Vec2 = Vec2::new(12.8, 5.3);

pub(super) fn terrace(s: &mut Site) {
    let whole = s.phase == Some("holy");
    s.with_finish(Finish::Stone, |s| {
        for (i, hall) in HALLS.iter().enumerate() {
            pillars(s, i, hall, whole);
        }
        sun(s, whole);
        road(s, whole);
        bank(s, whole);
    });
    rings(s, whole);
}

/// An oblong temple: round bases in rows, with the pillars and the roof they carried.
fn pillars(s: &mut Site, i: usize, hall: &Hall, whole: bool) {
    let ([n, m], gap, c) = (hall.rows, hall.gap, hall.stone);
    let r = if i == 2 { 1. } else { 0.55 };
    let tall = if i == 2 { 6.4 } else { 4.6 };
    s.placed(hall.at.into(), hall.turn.to_radians(), |s| {
        let (l, w) = (gap[0] * n as f32, gap[1] * m as f32);
        if whole {
            s.block(EARTH, [0., 0., l + 0.8, w + 0.8], 0., 0.6);
        }
        for a in 0..n {
            for b in 0..m {
                let p = Vec2::new(
                    gap[0] * (a as f32 - 0.5 * (n - 1) as f32),
                    gap[1] * (b as f32 - 0.5 * (m - 1) as f32),
                );
                let sides = s.steps(12, 8, 5);
                s.post(c, p, &[(r, 0.), (r, 0.72)], sides);
                if whole {
                    let shaft = if c == ANDESITE && i != 2 { c } else { LOG };
                    s.post(shaft, p, &[(0.5 * r, 0.72), (0.46 * r, tall)], sides);
                } else if spread(a * 7 + b * 3 + i) > 0.86 {
                    s.post(c, p, &[(0.7 * r, 0.72), (0.66 * r, 1.7)], sides);
                }
            }
        }
        if whole {
            s.block(LOG, [0., 0., l + 0.4, w + 0.4], tall, tall + 0.4);
            s.gable(SHINGLE, [0., 0., l + 1.6, w + 1.6], tall + 0.4, 0.3 * w);
        }
    });
}

/// The two round temples. The great one had a ring of stone, a ring of wooden pillars and a room
/// shaped like a horseshoe at its heart.
fn rings(s: &mut Site, whole: bool) {
    let post = |s: &mut Site, p: Vec2, h: f32| {
        s.post(LOG, p, &[(0.2, 0.), (0.18, h)], s.steps(8, 5, 4));
    };
    s.placed(GREAT, 0., |s| {
        s.with_finish(Finish::Stone, |s| {
            s.ring(ANDESITE, Vec2::ZERO, [14.2, 14.7], 0., 0.66);
            // Thirty groups of six narrow pillars and one broad one.
            let n = s.steps(210, 105, 42);
            for i in 0..n {
                if !whole && spread(i * 3) > 0.8 {
                    continue;
                }
                let broad = i % 7 == 6;
                let p = radial(i, n) * 13.85;
                let h = if broad { 0.7 } else { 1.3 };
                s.block(ANDESITE, [p.x, p.y, 0.3, 0.3], 0., h);
            }
        });
        let n = s.steps(84, 42, 24);
        let tall = if whole { 4.6 } else { 3. };
        for i in 0..n {
            // Four doorways, on a cross.
            if (i * 4) % n < 4 * n / 42 {
                continue;
            }
            post(s, radial(i, n) * 9.9, tall);
        }
        let n = s.steps(34, 20, 12);
        for i in 0..n {
            let a = 0.2 * PI + 1.6 * PI * i as f32 / (n - 1) as f32;
            let p = Vec2::new(4.6 * a.cos(), 3.4 * a.sin());
            post(s, p, if whole { 5.4 } else { 1.8 });
        }
        if whole {
            s.ring(PLASTER, Vec2::ZERO, [9.5, 9.7], 1.2, 4.4);
            cone(s, 13.4, [3.4, 10.4]);
        }
    });
    s.placed(SMALL, 0., |s| {
        s.with_finish(Finish::Stone, |s| {
            let n = s.steps(114, 57, 26);
            for i in 0..n {
                if !whole && spread(i * 5 + 1) > 0.82 {
                    continue;
                }
                let h = if i % 9 == 8 { 0.7 } else { 1.1 };
                let p = radial(i, n) * 6.1;
                s.block(ANDESITE, [p.x, p.y, 0.26, 0.26], 0., h);
            }
        });
        if whole {
            for i in 0..12 {
                post(s, radial(i, 12) * 4., 3.6);
            }
            cone(s, 6., [2.6, 6.]);
        }
    });
}

/// A round roof of shingles that a fly can go in under.
fn cone(s: &mut Site, r: f32, [eaves, top]: [f32; 2]) {
    let n = s.steps(28, 16, 10);
    let before = s.m.colliders.len();
    for d in [0., 0.25] {
        s.shell(SHINGLE, 1, n, |u, v| {
            point(
                Vec2::from_angle(TAU * v) * r * (1. - 0.998 * u),
                eaves + (top - eaves) * u + d,
            )
        });
    }
    s.m.colliders.truncate(before);
    for ring in 0..3 {
        let t = (ring as f32 + 0.5) / 3.;
        let w = r / 3.;
        let y = eaves + (top - eaves) * t;
        for i in 0..12 {
            let p = radial(i, 12) * r * (1. - t);
            s.m.collide(point(p, y), Vec3::new(w, (top - eaves) / 3., w));
        }
    }
}

/// The sun of andesite, laid flat on the ground: a round heart and ten rays.
fn sun(s: &mut Site, whole: bool) {
    s.placed(SUN, 0., |s| {
        s.turn(ANDESITE, [0., 0.], &[(0.75, 0.), (0.75, 0.7)]);
        for i in 0..10 {
            if !whole && i == 7 {
                continue;
            }
            let ray: Vec<_> = [(0.85, -0.1), (0.85, 0.1), (3.5, 0.5), (3.5, -0.5)]
                .into_iter()
                .map(|(r, a): (f32, f32)| Vec2::from_angle(TAU * i as f32 / 10. + 0.56 * a) * r)
                .collect();
            s.polygon(ANDESITE, &ray, 0., 0.68);
        }
        // The long stone that points north.
        s.block(LIME, [7., 0., 4.6, 0.5], 0., 0.64);
    });
}

/// The paved road down from the fortress's gate, and the drain beside it.
fn road(s: &mut Site, whole: bool) {
    let line = [(-78., -46.), (-40., -44.), (-6., -20.), (6., -4.)].map(Vec2::from);
    for w in line.windows(2) {
        let long = w[0].distance(w[1]);
        let n = (long / 3.2) as usize;
        for i in 0..n {
            if !whole && spread(i * 3 + long as usize) > 0.86 {
                continue;
            }
            let at = |k: f32| w[0].lerp(w[1], k / n as f32);
            let (a, b) = (at(i as f32 + 0.03), at(i as f32 + 0.97));
            segment(&mut s.m, LIME, a, b, 0., 0.62, 4.4);
        }
    }
}

/// The great wall that holds the terrace above up, of stone blocks tied with beams.
fn bank(s: &mut Site, whole: bool) {
    let line = [(-78., -52.), (-10., -52.), (66., -50.)].map(Vec2::from);
    for w in line.windows(2) {
        let n = 10;
        for i in 0..n {
            let (a, b) = (
                w[0].lerp(w[1], i as f32 / 10.),
                w[0].lerp(w[1], (i + 1) as f32 / 10.),
            );
            let hi = if whole {
                4.2
            } else {
                1. + 2. * spread(i * 3 + w[0].x.abs() as usize)
            };
            segment(&mut s.m, LIME, a, b, 0., hi, 2.);
            if whole && s.near() {
                segment(&mut s.m, LOG, a, b, 2., 2.2, 2.06);
            }
        }
    }
    if whole {
        return;
    }
    // Beeches all round the clearing.
    for i in 0..s.steps(26, 16, 8) {
        let x = -74. + 6. * i as f32;
        for z in [-56., 50.] {
            let p = Vec2::new(x + 3. * spread(i), z + 3. * (spread(i * 3) - 0.5));
            if x < 72. {
                s.tree(p, 0., 11. + 5. * spread(i * 7));
            }
        }
    }
}
