//! Bawbawgyi, the oldest great stupa in Burma: a tall drum of brick outside the walls of Sri
//! Ksetra, with a shaft up its middle that can be entered.
use super::greek::order::spread;
use super::*;

const LIME: Colour = [240, 236, 224];
const SAND: Colour = [206, 184, 146];
const GOLD: Colour = [216, 172, 66];

/// The terraces' height, the drum's top, the cone's and the whole.
const DECK: f32 = 8.;
const DRUM: f32 = DECK + 22.3;
const CONE: f32 = DRUM + 7.3;
const RADIUS: f32 = 11.;
const DOOR: f32 = 2.7;

pub(super) fn bawbawgyi(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c = if phase == "new" { LIME } else { BRICK };
    s.block(
        if phase == "new" { SAND } else { DRY },
        [0., 0., 70., 70.],
        0.,
        0.62,
    );
    let n = s.steps(40, 24, 14);
    let mut line = vec![(20., 0.3)];
    for i in 0..5 {
        let r = 20. - 1.8 * i as f32;
        line.push((r, 0.62 + 1.476 * i as f32));
        line.push((r, 0.62 + 1.476 * (i + 1) as f32));
    }
    line.push((0., DECK));
    let had = s.m.colliders.len();
    s.post(c, Vec2::ZERO, &line, n);
    s.m.colliders.truncate(had);
    for w in line[1..].as_chunks::<2>().0 {
        // Three crossed boxes make each round terrace.
        let r = w[0].0;
        for (l, d) in [(1.9, 0.62), (1.42, 1.42), (0.62, 1.9)] {
            let y = 0.5 * (w[0].1 + w[1].1);
            s.m.collide(
                Vec3::new(0., y, 0.),
                Vec3::new(l * r, w[1].1 - w[0].1, d * r),
            );
        }
    }
    drum(s, c);
    // Stairs up the terraces on the east.
    s.climb(
        c,
        Vec3::new(26., 0.62, 0.),
        Vec3::new(12.4, DECK, 0.),
        3.,
        0.6,
    );
    let cone = [
        (RADIUS - 0.2, DRUM),
        (0.8 * RADIUS, DRUM + 1.6),
        (0.62 * RADIUS, DRUM + 3.4),
        (0.3 * RADIUS, DRUM + 5.9),
        (0.14 * RADIUS, CONE),
        (0.2 * RADIUS, CONE + 0.5),
        (0.18 * RADIUS, CONE + 1.),
        (0.07 * RADIUS, CONE + 1.53),
    ];
    s.post(c, Vec2::ZERO, &cone, n);
    // The iron umbrella, tier over tier.
    let foot = CONE + 1.5;
    let iron = if phase == "worn" { IRON } else { GOLD };
    s.beam(iron, Vec3::Y * foot, Vec3::Y * 46.63, 0.1);
    for i in 0..s.steps(6, 4, 3) {
        let y = foot + 0.4 + i as f32 * 4.6 / s.steps(6, 4, 3) as f32;
        let r = 1.35 - 0.8 * (y - foot) / 5.;
        s.post(
            iron,
            Vec2::ZERO,
            &[(r, y), (0.6 * r, y + 0.45)],
            s.steps(12, 8, 6),
        );
    }
    if phase != "new" {
        for i in 0..s.steps(26, 18, 10) {
            let p = Vec2::from_angle(2.4 * i as f32) * (28. + 5. * spread(i));
            if p.x < 22. {
                s.tree(p, 0.5, 5. + 4. * spread(i + 3));
            }
        }
    }
    for side in [-1., 1.] {
        // The lions that guard the stair.
        let p = Vec2::new(27.5, 3.4 * side);
        s.block(c, [p.x, p.y, 2.4, 1.6], 0.62, 1.5);
        s.taper(c, [p.x, p.y, 1.7, 1.], 1.5, 3., [0.8, 0.8]);
        s.cupola(c, p + Vec2::X * 0.4, 3., 0.55, 0.9);
    }
}

/// The drum: rings of wall round a shaft 3.1 m across, with a way in at its foot.
fn drum(s: &mut Site, c: Colour) {
    let shaft = 1.55;
    let rings = 4;
    let t = (RADIUS - shaft) / rings as f32;
    let n = s.steps(40, 24, 14);
    for i in 0..rings {
        let r = shaft + t * i as f32;
        let skin = i == 0 || i + 1 == rings;
        let half = (0.85 / (r + 0.5 * t)).asin();
        s.arc(
            c,
            Vec2::ZERO,
            [r, t],
            [half, TAU - half],
            n,
            [DECK, DECK + DOOR],
        );
        if skin {
            s.arc(c, Vec2::ZERO, [r, t], [0., TAU], n, [DECK + DOOR, DRUM]);
        }
    }
    // Over the passage, between the two skins.
    let mid = 0.5 * (shaft + RADIUS);
    s.block(
        c,
        [mid, 0., RADIUS - shaft - 0.4, 2.2],
        DECK + DOOR,
        DECK + DOOR + 1.,
    );
    for (x, l) in [(6., 7.)] {
        for side in [-1., 1.] {
            s.block(c, [x, side * 1.05, l, 0.4], DECK, DECK + DOOR);
        }
    }
    if s.full() {
        for i in 1..5 {
            // Rough bands where repairs met.
            let y = DECK + 4. * i as f32;
            s.arc(c, Vec2::ZERO, [RADIUS, 0.12], [0., TAU], n, [y, y + 0.3]);
        }
    }
}

/// Dry grass, as on the fields round it.
const DRY: Colour = [164, 144, 92];
const IRON: Colour = [112, 88, 70];
