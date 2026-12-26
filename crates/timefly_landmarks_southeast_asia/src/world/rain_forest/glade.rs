//! Two clearings: one with the largest and the tallest flower there are, one where the beasts of
//! Huai Kha Khaeng come to lick salt.
use super::*;

/// A glade at the foot of the Barisan range. The flowers are as large as life.
pub(super) fn giants(s: &mut Site) {
    let half = Vec2::splat(26.);
    let rise = |p: Vec2| {
        let edge = 1. - eased(0.7, 1., (p.abs() / half).max_element());
        LOW + edge * (0.5 + 0.5 * waves(p * 0.17))
    };
    s.land(half, [30, 30], rise, |p, _| {
        let fleck = spread(p.dot(Vec2::new(73., 31.)).abs() as usize) - 0.5;
        let litter = waves(p * 0.4 + 2.) + 0.8 * fleck > 0.;
        Some(if litter { [112, 92, 62] } else { FLOOR })
    });
    s.heap(half, 4., rise);
    let on = |x: f32, z: f32| {
        let p = Vec2::new(x, z);
        point(p, rise(p))
    };
    // The vine whose roots feed them loops over the ground and up a tree.
    let vine = [
        on(-7., -5.),
        on(-2.6, 0.5),
        on(1.2, 1.1),
        on(4., 3.4),
        on(9., 5.),
        Vec3::new(12., 7., 6.5),
        Vec3::new(12.6, 15., 7.4),
    ];
    for w in vine.windows(2) {
        s.beam(BARK, w[0] + Vec3::Y * 0.08, w[1] + Vec3::Y * 0.08, 0.09);
    }
    rafflesia(s, on(0., 0.), 0.52);
    rafflesia(s, on(-4.4, -3.2), 0.44);
    for (x, z, r) in [(1.5, 1.7, 0.17), (2.9, 1.9, 0.11), (-2.2, -0.2, 0.2)] {
        let p = on(x, z);
        let n = s.steps(12, 8, 5);
        let bud = [
            (0.7 * r, p.y - 0.05),
            (r, p.y + 0.8 * r),
            (0.7 * r, p.y + 1.5 * r),
            (0., p.y + 1.8 * r),
        ];
        s.post([170, 92, 64], Vec2::new(x, z), &bud, n);
    }
    arum(s, on(6.2, -4.4), 2.9);
    arum_leaf(s, on(-6.6, 5.4), 4.4);
    arum_leaf(s, on(9.4, -9.), 3.6);
    for i in 0..s.steps(120, 50, 0) {
        let p = Vec2::new(spread(i * 7 + 1), spread(i * 19 + 5)) * 44. - 22.;
        if p.length() > 6. {
            fern(s, on(p.x, p.y), 0.5 + 0.6 * spread(i * 3), i);
        }
    }
    s.rain_forest(half - 2., 60, [22., 36.], |p| {
        (p.length() > 11.).then(|| rise(p))
    });
}

/// Five fat lobes, spotted white, round a bowl with a floor of spikes.
fn rafflesia(s: &mut Site, at: Vec3, r: f32) {
    let red: Colour = [178, 64, 44];
    let wart: Colour = [226, 182, 156];
    let n = s.steps(8, 5, 3);
    for i in 0..5 {
        let way = radial(i, 5);
        let lobe = |k: usize, up: f32| {
            let v = radial(k, 2 * n);
            let p = way * (0.66 * r + 0.36 * r * v.x) + way.perp() * 0.37 * r * v.y;
            at + point(p, up + 0.05 * r * (1. - v.x))
        };
        let mid = at + point(way * 0.66 * r, 0.24 * r);
        for k in 0..2 * n {
            face(
                s.m.part(red),
                &[mid, lobe(k, 0.14 * r), lobe(k + 1, 0.14 * r)],
                Vec3::Y,
            );
            let out = point(radial(k, 2 * n).rotate(way), 0.);
            let rim = [
                lobe(k, 0.14 * r),
                lobe(k + 1, 0.14 * r),
                lobe(k + 1, -0.05),
                lobe(k, -0.05),
            ];
            face(s.m.part(red), &rim, out);
        }
        for k in 0..s.steps(9, 4, 0) {
            let v = radial(k * 4 + i, 9) * (0.1 + 0.2 * spread(k * 3 + i)) * r;
            let p = at.xz() + way * 0.7 * r + v;
            let y = at.y + 0.17 * r;
            let b = 0.035 * r;
            s.block(wart, [p.x, p.y, b * 2., b * 2.], y, y + 0.05 * r);
        }
    }
    let y = |t: f32| at.y + t * r;
    let bowl = [
        (0.38 * r, y(0.1)),
        (0.42 * r, y(0.36)),
        (0.24 * r, y(0.46)),
        (0.22 * r, y(0.4)),
        (0.34 * r, y(0.3)),
        (0.3 * r, y(0.14)),
        (0., y(0.14)),
    ];
    s.post([196, 88, 58], at.xz(), &bowl, 2 * n);
    let disc = [
        (0.05 * r, y(0.1)),
        (0.16 * r, y(0.26)),
        (0.15 * r, y(0.3)),
        (0., y(0.27)),
    ];
    s.post([142, 44, 34], at.xz(), &disc, n);
}

/// Titan arum: a pleated collar, wine red inside, round a spike taller than a man.
fn arum(s: &mut Site, at: Vec3, h: f32) {
    let n = s.steps(24, 14, 8);
    let ring = |k: usize, [r, y]: [f32; 2]| {
        let pleat = 1. + if k.is_multiple_of(2) { 0.08 } else { -0.06 };
        at + point(radial(k, n) * r * h * pleat, y * h)
    };
    let cup = [[0.03, 0.04], [0.1, 0.16], [0.15, 0.28], [0.25, 0.4]];
    for k in 0..n {
        let out = point(radial(2 * k + 1, 2 * n), 0.);
        for w in cup.windows(2) {
            let quad = [
                ring(k, w[0]),
                ring(k + 1, w[0]),
                ring(k + 1, w[1]),
                ring(k, w[1]),
            ];
            face(s.m.part([124, 142, 84]), &quad, out - Vec3::Y * 0.4);
            face(s.m.part([112, 32, 52]), &quad, Vec3::Y * 0.4 - out);
        }
    }
    let y = |t: f32| at.y + t * h;
    let spike = [
        (0.025 * h, y(0.02)),
        (0.05 * h, y(0.3)),
        (0.045 * h, y(0.6)),
        (0.02 * h, y(0.95)),
        (0., y(1.)),
    ];
    s.post([206, 186, 112], at.xz(), &spike, s.steps(10, 7, 5));
}

/// The one leaf it puts up in other years, as big as a small tree.
fn arum_leaf(s: &mut Site, at: Vec3, h: f32) {
    let stalk: Colour = [120, 144, 96];
    s.beam(stalk, at, at + Vec3::Y * 0.72 * h, 0.07);
    let fork = at + Vec3::Y * 0.7 * h;
    for i in 0..3 {
        let way = radial(i, 3);
        let tip = fork + point(way * 0.42 * h, 0.26 * h);
        s.rod(stalk, fork, tip, 0.035);
        for k in 0..s.steps(7, 5, 3) {
            let along = 0.3 + 0.7 * k as f32 / 6.;
            let p = fork.lerp(tip, along);
            for side in [-1., 1.] {
                let out = (way.perp() * side + way * 0.5).normalize();
                let end = p + point(out * 0.2 * h, 0.02 * h);
                let w = point(out.perp() * 0.045 * h, 0.);
                let mid = p.lerp(end, 0.5);
                for up in [Vec3::Y, Vec3::NEG_Y] {
                    face(s.m.part([80, 124, 58]), &[p, mid + w, end, mid - w], up);
                }
            }
        }
    }
}

fn fern(s: &mut Site, at: Vec3, h: f32, seed: usize) {
    for i in 0..5 {
        let way = radial(i * 2 + seed, 11);
        let (mid, tip) = (
            at + point(way * 0.5 * h, 0.7 * h),
            at + point(way * 1.1 * h, 0.42 * h),
        );
        let w = point(way.perp() * 0.12 * h, 0.);
        for up in [Vec3::Y, Vec3::NEG_Y] {
            face(s.m.part([86, 122, 58]), &[at, mid + w, tip, mid - w], up);
        }
    }
}

/// A clearing trodden bare round salty mud, and the tower people watch it from.
pub(super) fn salt_lick(s: &mut Site) {
    let half = Vec2::new(46., 40.);
    let rise = |p: Vec2| {
        let edge = 1. - eased(0.75, 1., (p.abs() / half).max_element());
        let dip = eased(30., 12., (p * Vec2::new(0.8, 1.)).length());
        LOW + edge * (1.7 + 0.5 * waves(p * 0.12)) * (1. - 0.8 * dip)
    };
    s.land(half, [46, 40], rise, |p, _| {
        let r = (p * Vec2::new(0.8, 1.)).length() + 5. * waves(p * 0.11);
        Some(match r {
            r if r < 9. => [150, 116, 88],
            r if r < 20. => [184, 152, 116],
            r if r < 25. => [150, 136, 90],
            _ => [122, 124, 70],
        })
    });
    s.heap(half, 4., rise);
    // Puddles, and the holes where elephants dig for more.
    for (x, z, r) in [
        (-2., 1., 4.2),
        (6., -4., 2.4),
        (-9., -5., 1.8),
        (3., 8., 1.6),
        (-6., 9., 1.2),
    ] {
        let p = Vec2::new(x, z);
        let y = rise(p) + 0.34;
        let n = s.steps(16, 11, 7);
        s.post([134, 112, 84], p, &[(r, y - 0.6), (r, y), (0., y)], n);
        for k in 0..s.steps(9, 5, 0) {
            let q = p + radial(k, 9) * (r + 0.3 + 0.4 * spread(k + 3));
            s.boulder([168, 134, 102], q, rise(q), 0.3 + 0.3 * spread(k * 3));
        }
    }
    // A termite hill, licked smooth on one side.
    let hill = Vec2::new(16., 11.);
    let y = rise(hill);
    let profile = [
        (1.9, y - 0.3),
        (1.2, y + 0.9),
        (0.5, y + 1.9),
        (0., y + 2.3),
    ];
    s.post([170, 118, 84], hill, &profile, s.steps(10, 7, 5));
    let tower = Vec2::new(-30., -23.);
    s.rain_forest(half - 2., 90, [8., 19.], |p| {
        let open = (p * Vec2::new(0.8, 1.)).length() > 27. && p.distance(tower) > 8.;
        open.then(|| rise(p))
    });
    if s.phase == Some("now") {
        watchtower(s, tower, rise(tower));
    }
}

/// Four long legs, a ladder and a roofed box with slits to look through.
fn watchtower(s: &mut Site, at: Vec2, lo: f32) {
    let (deck, eaves) = (lo + 8., lo + 10.6);
    s.placed(at, 0.65, |s| {
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                let (a, b) = (
                    Vec3::new(2.3 * x, lo - 0.3, 2.3 * z),
                    Vec3::new(1.8 * x, eaves, 1.8 * z),
                );
                s.beam(TIMBER, a, b, 0.15);
            }
        }
        for (i, y) in [lo + 0.6, lo + 4.2].into_iter().enumerate() {
            for z in [-1., 1.] {
                let (r, q) = (2.25 - 0.2 * i as f32, 2.05 - 0.2 * i as f32);
                s.beam(
                    TIMBER,
                    Vec3::new(-r, y, r * z),
                    Vec3::new(q, y + 3.4, q * z),
                    0.08,
                );
                s.beam(
                    TIMBER,
                    Vec3::new(r * z, y, r),
                    Vec3::new(q * z, y + 3.4, -q),
                    0.08,
                );
            }
        }
        s.block(TIMBER, [0., 0., 4.6, 4.6], deck - 0.2, deck);
        for (x, z, l, w) in [
            (0., 2.1, 4.4, 0.12),
            (0., -2.1, 4.4, 0.12),
            (2.1, 0., 0.12, 4.4),
            (-2.1, 1.1, 0.12, 2.1),
        ] {
            s.block([134, 112, 84], [x, z, l, w], deck, deck + 1.1);
        }
        s.taper(
            [104, 112, 88],
            [0., 0., 5.8, 5.8],
            eaves,
            eaves + 1.7,
            [5.8, 0.1],
        );
        for z in [-1.3, -0.7] {
            s.beam(
                TIMBER,
                Vec3::new(-4., lo - 0.2, z),
                Vec3::new(-2.2, deck, z),
                0.06,
            );
        }
        for i in 0..s.steps(16, 8, 0) {
            let t = (i as f32 + 0.5) / 16.;
            let (x, y) = (-4. + 1.8 * t, lo + 8. * t);
            s.rod(TIMBER, Vec3::new(x, y, -1.3), Vec3::new(x, y, -0.7), 0.04);
        }
    });
}
