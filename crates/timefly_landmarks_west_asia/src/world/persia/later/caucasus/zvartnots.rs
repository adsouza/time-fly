//! Zvartnots, the church of the Heavenly Angels: three drums, one on another, on a round of steps.
//! It stood for about three hundred years, fell, and was dug out of its own hill in 1901.
//!
//! `+x` is east, `+z` south.
use super::*;

const WARM: Colour = [190, 150, 118];
const GREY: Colour = [134, 128, 122];
const HEAP: Colour = [150, 134, 104];

pub(super) fn temple(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    if stage == "fallen" {
        fallen(s);
        return;
    }
    s.block(TURF, [0., 0., 64., 64.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        let n = s.steps(32, 32, 16);
        for (i, r) in [22., 20.6, 19.2].into_iter().enumerate() {
            let y = 0.7 * (i + 1) as f32;
            s.post(GREY, Vec2::ZERO, &[(r, 0.), (r, y)], n);
        }
        if stage == "whole" {
            whole(s);
        } else {
            standing(s);
        }
    });
}

/// The church as Toramanian drew it from its stones; the sizes are measured, the top is a guess.
fn whole(s: &mut Site) {
    let look = [WARM, SLAB];
    let n = s.steps(32, 32, 16);
    let n2 = s.steps(16, 16, 16);
    s.post(WARM, Vec2::ZERO, &[(17.8, 2.), (17.8, 18.)], n);
    s.post(SLAB, Vec2::ZERO, &[(18.6, 18.), (12.4, 22.)], n);
    s.post(WARM, Vec2::ZERO, &[(12.2, 21.4), (12.2, 31.)], n2);
    s.post(SLAB, Vec2::ZERO, &[(12.9, 31.), (7.2, 34.)], n2);
    crown(s, look, Vec2::ZERO, [6.8, 33.4, 39., 45.], 16);
    if !s.near() {
        return;
    }
    let shade = [164, 126, 98];
    for i in 0..32 {
        let way = Vec2::from_angle(TAU * (i as f32 + 0.5) / 32.);
        let p = way * 17.8 * (PI / 32.).cos();
        s.panel(shade, p, way, [2.7, 10.], 2.1);
        for u in [-1.6, 1.6] {
            s.rod(
                GREY,
                point(p + way.perp() * u, 2.1),
                point(p + way.perp() * u, 10.4),
                0.16,
            );
        }
        s.post(NIGHT, p - way * 0.42, &[(0.62, 14.), (0.62, 15.3)], 6);
        if i % 8 == 4 || i % 8 == 3 {
            s.panel(NIGHT, p + way * 0.1, way, [1.6, 4.], 2.1);
        }
    }
    for i in 0..16 {
        let way = Vec2::from_angle(TAU * (i as f32 + 0.5) / 16.);
        let p = way * 12.2 * (PI / 16.).cos();
        s.panel(shade, p, way, [3.4, 7.4], 22.);
        s.panel(NIGHT, p + way * 0.08, way, [1.3, 3.4], 24.4);
    }
}

/// A low hill of blocks, with grass on it.
fn fallen(s: &mut Site) {
    let hill = |p: Vec2| {
        let t = (1. - p.length() / 27.).max(0.);
        5.6 * t * (1.6 - 0.6 * t) * (0.85 + 0.15 * (0.5 * p.x).sin() * (0.43 * p.y).cos())
    };
    hillside(s, [TURF, HEAP], Vec2::splat(28.), 3.4, &hill);
    for i in 0..s.steps(60, 34, 14) {
        let way = radial(i * 7 % 60, 60);
        let p = way * (5. + 19. * spread(i * 3));
        let size = 1. + 1.7 * spread(i * 5);
        let c = if i % 3 == 0 { GREY } else { WARM };
        s.placed(p, 3. * spread(i * 11), |s| {
            s.block(
                c,
                [0., 0., size, 0.8 * size],
                (hill(p) - 1.).max(0.),
                hill(p) + 0.7 * size + 0.3,
            );
        });
    }
}

/// What the diggers and the builders have put back up: piers, curved rows of columns, and arches.
fn standing(s: &mut Site) {
    s.post(
        WARM,
        Vec2::ZERO,
        &[(17.4, 2.), (17.4, 2.7)],
        s.steps(32, 32, 16),
    );
    // The outer wall's foot, with gaps.
    for i in 0..32 {
        if i % 8 == 0 {
            continue;
        }
        let way = Vec2::from_angle(TAU * (i as f32 + 0.5) / 32.);
        let high = 3.3 + 1.6 * spread(i * 3);
        s.placed(way * 17., facing(way), |s| {
            s.block(WARM, [0., 0., 3.4, 1.2], 2., high)
        });
    }
    for i in 0..4 {
        let way = Vec2::from_angle(0.25 * PI + 0.5 * PI * i as f32);
        s.placed(way * 9.4, facing(way), |s| {
            s.block(WARM, [0., 0., 4.4, 3.2], 2.6, 8. + 3. * spread(i * 5));
        });
        // One column with an eagle on its head stands behind each pier.
        column(s, way * 12.6, 9.4);
    }
    for i in 0..4 {
        let out = Vec2::from_angle(0.5 * PI * i as f32);
        let tall = i == 0 || i == 3;
        let mut last = None;
        for k in 0..6 {
            let a = 0.36 * PI * (k as f32 / 2.5 - 1.);
            let p = out * 4.6 + Vec2::from_angle(out.to_angle() + a) * 5.6;
            if !tall && k % 3 == 1 {
                continue;
            }
            column(
                s,
                p,
                if tall {
                    9.
                } else {
                    4. + 5. * spread(k + 7 * i)
                },
            );
            if let Some(q) = last.filter(|_| tall) {
                let top = |v: Vec2| point(v, 9.3);
                s.beam(WARM, top(q), top(p), 0.36);
            }
            last = Some(p);
        }
    }
    for i in 0..s.steps(26, 16, 6) {
        let way = radial(i, 26);
        let p = way * (24. + 4. * spread(i * 3));
        s.block(
            if i % 2 == 0 { GREY } else { WARM },
            [p.x, p.y, 1.8, 1.4],
            0.,
            LOW + 0.5 + spread(i),
        );
    }
}

fn column(s: &mut Site, p: Vec2, top: f32) {
    let n = s.steps(12, 8, 5);
    s.post(GREY, p, &[(0.7, 2.6), (0.5, 3.3), (0.46, top - 1.1)], n);
    s.post(
        WARM,
        p,
        &[(0.5, top - 1.1), (0.86, top - 0.6), (0.86, top)],
        n,
    );
}
