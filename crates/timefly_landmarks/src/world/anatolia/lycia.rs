//! Lycia: the pillar tombs and the Nereid Monument of Xanthos, and the temple of Leto at Letoon.
use super::*;

const LIME: Colour = [198, 190, 170];

/// The Harpy Tomb, and beside it a house-like coffin raised on a pillar of its own.
pub(super) fn pillars(s: &mut Site) {
    let bare = s.phase == Some("bare");
    let h = Vec2::new(0., -3.6);
    s.with_finish(Finish::Stone, |s| {
        s.block(LIME, [h.x, h.y, 5., 4.8], 0., 0.62);
        s.block(LIME, [h.x, h.y, 3.7, 3.5], 0.62, 1.18);
        s.taper(LIME, [h.x, h.y, 2.6, 2.4], 1.18, 6.61, [2.45, 2.25]);
    });
    // The chamber: carved slabs, or since 1842 the bare stone behind them.
    if bare {
        for (x, z) in [(-0.8, -0.7), (0.8, -0.7), (-0.8, 0.7), (0.8, 0.7)] {
            s.block(LIME, [h.x + x, h.y + z, 0.5, 0.5], 6.61, 7.63);
        }
        s.block(DARK, [h.x, h.y, 1.5, 1.4], 6.61, 7.63);
    } else {
        s.block(MARBLE, [h.x, h.y, 2.5, 2.3], 6.61, 7.63);
        for (out, half, w) in [
            (Vec2::X, 1.25, 1.9),
            (Vec2::NEG_X, 1.25, 1.9),
            (Vec2::Y, 1.15, 2.1),
            (Vec2::NEG_Y, 1.15, 2.1),
        ] {
            let across = out.perp();
            for i in 0..5 {
                // Bird-women carry off small figures at the ends of two sides.
                let p = h + out * (half + 0.03) + across * w * (i as f32 / 4. - 0.5);
                s.figure(MARBLE, p, 6.64, if i % 4 == 0 { 0.72 } else { 0.94 });
            }
        }
    }
    s.with_finish(Finish::Stone, |s| {
        for (i, (size, hi)) in [
            (2.9, 7.88),
            (3.4, 8.13),
            (3.9, 8.4),
            (3.1, 8.64),
            (2.5, 8.87),
        ]
        .into_iter()
        .enumerate()
        {
            let lo = [7.63, 7.88, 8.13, 8.4, 8.64][i];
            s.block(LIME, [h.x, h.y, size, size - 0.2], lo, hi);
        }
    });
    if s.phase == Some("first") {
        return;
    }
    let q = Vec2::new(0.4, 3.4);
    s.with_finish(Finish::Stone, |s| {
        s.block(LIME, [q.x, q.y, 3.6, 3.4], 0., 0.8);
        for i in 0..4 {
            let lo = 0.8 + 0.95 * i as f32;
            let size = 2.5 - 0.05 * i as f32;
            s.block(LIME, [q.x, q.y, size, size - 0.3], lo, lo + 0.95);
        }
        s.block(LIME, [q.x, q.y, 2.9, 2.5], 4.6, 4.9);
        s.block(LIME, [q.x, q.y, 2.6, 1.5], 4.9, 6.2);
        s.block(LIME, [q.x, q.y, 2.9, 1.8], 6.2, 6.4);
    });
    // The lid, like an upturned boat.
    let lid = [(0.85, 6.4), (0.82, 6.8), (0.62, 7.25), (0.22, 7.6)];
    for w in lid.windows(2) {
        let [(a, lo), (b, hi)] = [w[0], w[1]];
        s.taper(LIME, [q.x, q.y, 2.75, 2. * a], lo, hi, [2.75, 2. * b]);
    }
    s.block(LIME, [q.x, q.y, 2.95, 0.2], 7.55, 7.8);
}

/// The Nereid Monument: a little Ionic temple on a tall base ringed with battle scenes.
const NEREIDS: Temple = Temple {
    floor: [10.2, 6.8],
    columns: [6, 4],
    radius: 0.2,
    height: 2.75,
    order: Order::Ionic,
    steps: (1, 3.9),
    walls: ([-3.4, 3.4], 1.75, 0.35),
    porches: [0.9, 0.9],
    entablature: 0.55,
    rise: 1.1,
    tile: MARBLE_TILE,
};

pub(super) fn nereids(s: &mut Site) {
    let [l, w] = NEREIDS.floor;
    match s.phase {
        Some("tomb") => {
            NEREIDS.whole(s, &PLAIN);
            // Two bands of fighting men right round the base.
            for (lo, hi, size) in [(1.9, 2.92, 0.9), (3.05, 3.66, 0.56)] {
                for (out, long, half) in [
                    (Vec2::X, w, 0.5 * l),
                    (Vec2::NEG_X, w, 0.5 * l),
                    (Vec2::Y, l, 0.5 * w),
                    (Vec2::NEG_Y, l, 0.5 * w),
                ] {
                    let across = out.perp();
                    let mid = out * (half + 0.04);
                    let span = across.abs() * (long - 0.1) + out.abs() * 0.08;
                    s.block(PAINT_BLUE, [mid.x, mid.y, span.x, span.y], lo, hi);
                    if s.near() {
                        let n = (long / (0.62 * size * s.steps(1, 2, 4) as f32)) as usize;
                        for i in 0..n {
                            let u = ((i as f32 + 0.5) / n as f32 - 0.5) * long;
                            let p = point(out * (half + 0.1) + across * u, lo);
                            let lean = point(across, 0.) * (spread(i) - 0.5) * 0.5 * size;
                            let top = p + lean + Vec3::Y * 0.72 * size;
                            s.rod(MARBLE, p, top, 0.13 * size);
                            s.rod(MARBLE, p + lean * 1.6, top, 0.1 * size);
                            let part = s.m.part(MARBLE);
                            part.cuboid(
                                top + Vec3::Y * 0.12 * size,
                                Vec3::splat(0.2 * size),
                                Quat::IDENTITY,
                            );
                        }
                    }
                }
                s.block(MARBLE, [0., 0., l + 0.3, w + 0.3], hi, hi + 0.12);
            }
            // The sea nymphs run between the columns, their cloaks blown out.
            let floor = NEREIDS.floor_m();
            let ring = NEREIDS.ring();
            for (i, &p) in ring.iter().enumerate() {
                let q = ring[(i + 1) % ring.len()];
                if (p - q).length() < 2.5 {
                    let mid = (p + q) * 0.5;
                    s.figure(MARBLE, mid, floor, 1.6);
                    let way = point((q - p).normalize(), 0.) * 0.5;
                    let at = point(mid, floor + 1.1);
                    s.rod(MARBLE, at - way, at + way * 0.8 + Vec3::Y * 0.3, 0.09);
                }
            }
        }
        Some("ruin") => {
            stump(s, 2.6);
            for i in 0..8 {
                let way = radial(i, 8);
                let p = way * Vec2::new(8., 6.6) + way.perp() * spread(i);
                s.block(MARBLE, [p.x, p.y, 1.6, 0.9], 0., 0.7 + 0.4 * spread(i + 4));
            }
        }
        _ => stump(s, 1.7),
    }
}

fn stump(s: &mut Site, h: f32) {
    let [l, w] = NEREIDS.floor;
    s.with_finish(Finish::Stone, |s| {
        s.block(LIME, [0., 0., l, w], 0., 0.7);
        for z in [-1., 1.] {
            s.broken(LIME, [0., z * 0.5 * (w - 1.), l, 1.], 0.7, h - 0.7);
        }
        for x in [-1., 1.] {
            s.broken(LIME, [x * 0.5 * (l - 1.), 0., 1., w - 2.], 0.7, h - 0.7);
        }
        s.block(RUBBLE, [0., 0., l - 2., w - 2.], 0.7, 0.62 * h);
    });
}

/// Leto's temple, the largest of three side by side in the Lycians' shared sanctuary.
pub(super) const LETO: Temple = Temple {
    floor: [30.25, 15.75],
    columns: [11, 6],
    radius: 0.43,
    height: 7.8,
    order: Order::Ionic,
    steps: (3, 0.34),
    walls: ([-10.4, 10.4], 3.9, 0.8),
    porches: [0., 5.],
    entablature: 1.7,
    rise: 2.5,
    tile: CLAY_TILE,
};

pub(super) fn leto(s: &mut Site) {
    match s.phase {
        Some("temple") => LETO.whole(s, &PLAIN),
        Some("raised") => LETO.ruin(
            s,
            &Ruin {
                whole: &[23, 24, 25],
                broken: &[(18, 0.5), (22, 0.6), (27, 0.4), (3, 0.3)],
                stumps: 0.06,
                beams: true,
                walls: 4.2,
                fallen: &[2, 8, 11],
            },
        ),
        phase => {
            LETO.ruin(
                s,
                &Ruin {
                    whole: &[],
                    broken: &[(4, 0.2), (13, 0.25), (21, 0.2)],
                    stumps: 0.05,
                    beams: false,
                    walls: 1.6,
                    fallen: &[1, 6, 9, 12, 17, 22, 26],
                },
            );
            // The spring has risen over the lower steps.
            if phase == Some("flooded") {
                s.block(WATER, [0., 0., 36., 21.], 0., 0.62);
            }
        }
    }
}
