//! Loropéni: a walled square in the woods, up to 6 m high and a thousand years old, and nobody
//! knows for certain who built it. It guarded gold.
//!
//! `+x` is about east, `+z` south.
use super::loropeni_walls::WALLS;
use super::*;

const IRONSTONE: Colour = [142, 96, 70];
const DARKER: Colour = [118, 80, 60];

pub(super) fn fort(s: &mut Site) {
    let ruin = s.phase == Some("now");
    s.with_finish(Finish::Stone, |s| {
        for (i, row) in WALLS.iter().enumerate() {
            let v = row.map(|v| 0.1 * f32::from(v));
            let ends = [Vec2::new(v[0], v[1]), Vec2::new(v[2], v[3])];
            let outer = row[4] == 1;
            let n = (ends[0].distance(ends[1]) / if s.full() { 3. } else { 7. })
                .ceil()
                .max(1.) as usize;
            let high = if outer { 6. } else { 2.7 };
            if !ruin {
                piece(s, ends, outer, high, i);
                continue;
            }
            for k in 0..n {
                let [a, b] = ends;
                let bit = [
                    a.lerp(b, k as f32 / n as f32),
                    a.lerp(b, (k + 1) as f32 / n as f32),
                ];
                let seed = i * 17 + k * 5;
                let left = if outer {
                    0.45 + 0.55 * spread(seed)
                } else {
                    0.22 + 0.7 * spread(seed)
                };
                piece(s, bit, outer, high * left, seed);
            }
        }
        if ruin {
            woods(s);
        } else {
            roofs(s);
        }
    });
}

fn piece(s: &mut Site, ends: [Vec2; 2], outer: bool, h: f32, seed: usize) {
    let c = if seed.is_multiple_of(3) {
        DARKER
    } else {
        IRONSTONE
    };
    mudwall(s, c, ends, if outer { 1.4 } else { 0.7 }, [0., h.max(LOW)]);
}

/// Trees grew through the rooms; the wardens have cut most of them back.
fn woods(s: &mut Site) {
    for i in 0..16 {
        let p = Vec2::new(
            -46. + 92. * spread(i * 11 + 3),
            -44. + 88. * spread(i * 7 + 1),
        );
        s.tree(p, 0., 6. + 5. * spread(i * 3));
    }
    for i in 0..22 {
        let p = Vec2::new(
            -48. + 96. * spread(i * 13 + 5),
            -44. + 88. * spread(i * 5 + 2),
        );
        let r = 0.8 + 0.9 * spread(i);
        s.post(
            DARKER,
            p,
            &[(r, 0.), (0.6 * r, 0.62), (0., 0.95)],
            s.steps(7, 5, 4),
        );
    }
}

/// Round huts and flat roofs inside the walls, when people lived here.
fn roofs(s: &mut Site) {
    for i in 0..26 {
        let (col, row) = (i % 6, i / 6);
        let p = Vec2::new(-43. + 16.8 * col as f32, -42. + 19. * row as f32);
        let p = p + Vec2::new(5. * spread(i * 3), 5. * spread(i * 5));
        hut(
            s,
            [LATERITE, STRAW],
            p,
            0.,
            [2.1 + 0.6 * spread(i), 2.2, 2.6],
        );
    }
}
