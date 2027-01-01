//! Two mountains, and a hotel up a tree.
use super::*;

/// Lake Paradise: a hole in the top of a mountain, with a lake in it. They were hoping for a volcano.
pub(super) fn paradise(s: &mut Site) {
    let phase = s.phase.unwrap_or("ahmed");
    let half = [186., 166.];
    let bowl =
        |p: Vec2| ((p - Vec2::new(0., 6.)) / Vec2::new(104., 88.)).length() + 0.05 * slow(p, 0.04);
    let high = |p: Vec2| {
        let q = bowl(p);
        let rim = 34. + 5. * slow(p, 0.03);
        LOW + rim * ease(0.52, 1.02, q) * ease(1.74, 1.08, q) + 0.3 * slow(p, 0.12)
    };
    let lake = |p: Vec2| bowl(p) < 0.44;
    let meadow = |p: Vec2| bowl(p) < 0.62;
    let camp = |p: Vec2| phase == "film" && (p - Vec2::new(-96., 40.)).length() < 26.;
    ground(s, half, [124, 110], high, |p, _, steep| {
        if lake(p) {
            return mix([96, 132, 134], [122, 152, 112], 0.4 + slow(p, 0.08));
        }
        if meadow(p) {
            return [122, 152, 78];
        }
        if camp(p) {
            return [156, 142, 92];
        }
        mix(
            mix(FLOOR, LEAF, 0.6 + 0.4 * slow(p, 0.12)),
            [132, 108, 84],
            1.1 * steep - 0.3,
        )
    });
    forest(s, [206., 184.], 330, high, |p| bowl(p) < 0.68 || camp(p));
    for i in 0..9 {
        let v = Vec2::from_angle(0.5 * i as f32 + 0.4) * Vec2::new(54., 46.) + Vec2::new(0., 6.);
        elephant(s, v, 0.5 * i as f32 + 3.4, high(v), 0.5 + 0.5 * odd(i + 2));
    }
    for i in 0..s.steps(26, 12, 0) {
        let v = Vec2::from_angle(TAU * odd(i)) * Vec2::new(34., 28.) * odd(i + 40).sqrt()
            + Vec2::new(0., 6.);
        bird(s, [226, 228, 222], v, i as f32, LOW, 0.);
    }
    match phase {
        "film" => {
            let c = Vec2::new(-96., 40.);
            for (i, (x, z, l)) in [(-7., -9., 9.), (7., -7., 6.), (-9., 6., 6.), (4., 9., 7.)]
                .into_iter()
                .enumerate()
            {
                let p = c + Vec2::new(x, z);
                let y = high(p);
                s.block([136, 106, 76], [p.x, p.y, l, 5.], y - 2.5, y + 2.6);
                s.ridged(THATCH, [p.x, p.y, l + 1.6, 6.8], y + 2.5, 2.4);
                s.block(DARK_DOOR, [p.x + 0.5 * l, p.y, 0.12, 1.], y, y + 2.);
                // Sweet potatoes, in rows, for the people. The elephants have been very nice about it.
                let g = c + Vec2::new(-15., -4. + 3. * i as f32);
                s.block(
                    [82, 122, 58],
                    [g.x, g.y, 9., 1.2],
                    high(g) - 1.5,
                    high(g) + 0.6,
                );
            }
            let p = Vec2::new(-62., 26.);
            tripod(s, p, high(p));
            folk(s, &[(p.x - 1.2, p.y), (p.x - 1., p.y + 1.4)], high(p));
        }
        "ahmed" => {
            let p = Vec2::new(53., 24.);
            let y = high(p);
            elephant(s, p, 2.5, y, 1.25);
            if s.near() {
                // They go all the way down. He has to walk backwards to say goodbye.
                s.placed(p, 2.5, |s| {
                    for z in [-0.5, 0.5] {
                        let pts = [
                            (3.5, 2.6, z),
                            (4.5, 1.3, 1.3 * z),
                            (5.3, 0.5, 1.2 * z),
                            (5.9, 0.35, 0.5 * z),
                        ];
                        for w in pts.windows(2) {
                            let [a, b] = [w[0], w[1]].map(|(x, h, z)| Vec3::new(x, y + h, z));
                            s.beam(LIME, a, b, 0.13);
                        }
                    }
                });
            }
            for (x, z) in [(58., 18.), (57., 31.)] {
                let q = Vec2::new(x, z);
                s.figure([112, 124, 76], q, high(q), 1.75);
                s.rod(
                    [62, 54, 48],
                    Vec3::new(x + 0.3, high(q) + 0.8, z),
                    Vec3::new(x + 0.4, high(q) + 2., z),
                    0.04,
                );
            }
        }
        _ => {}
    }
}

/// A camera on three legs, and the box it thinks with.
fn tripod(s: &mut Site, p: Vec2, lo: f32) {
    for k in 0..3 {
        let v = 0.6 * Vec2::from_angle(TAU * k as f32 / 3.);
        s.rod(
            OAK,
            Vec3::new(p.x + v.x, lo, p.y + v.y),
            Vec3::new(p.x, lo + 1.3, p.y),
            0.04,
        );
    }
    s.block([52, 48, 46], [p.x, p.y, 0.6, 0.35], lo + 1.25, lo + 1.75);
}

/// Mount Kulal: a mountain with a crack right through it, and a small wood on each half.
pub(super) fn kulal(s: &mut Site) {
    let phase = s.phase.unwrap_or("halves");
    let crack = |p: Vec2| (p.y - 15. * (0.022 * p.x).sin() - 7. * (0.06 * p.x).sin()).abs();
    let high = |p: Vec2| {
        let q = (p / Vec2::new(176., 166.)).length();
        // Ribs all the way down, like an umbrella that's been sat on.
        let ribs = 0.5 + 0.5 * (11. * p.y.atan2(p.x) + 2. * slow(p, 0.02)).sin();
        let hill = 74. * ease(0.94, 0.1, q) - 13. * ribs * ease(0.16, 0.5, q) * ease(0.95, 0.6, q);
        LOW + hill.max(0.) * (1. - 0.9 * ease(32., 5., crack(p)) * ease(1., 0.5, q))
    };
    let wood = |p: Vec2| {
        (p / Vec2::new(80., 80.)).length() < 0.92 + 0.14 * slow(p, 0.06) && crack(p) > 21.
    };
    ground(s, [184., 172.], [132, 124], high, |p, y, steep| {
        if wood(p) {
            return mix(FLOOR, LEAF, 0.6 + 0.4 * slow(p, 0.14));
        }
        let dry = mix([132, 104, 84], [162, 138, 98], 0.5 + 0.6 * slow(p, 0.06));
        mix(
            mix(dry, [122, 134, 82], (y - 26.) / 26.),
            [92, 72, 64],
            0.9 * steep - 0.35,
        )
    });
    forest(s, [98., 98.], 250, high, |p| !wood(p));
    // It's the only tall thing for miles, so all the clouds come here to be sick.
    for i in 0..s.steps(5, 4, 0) {
        let x = -64. + 32. * i as f32;
        let side = if i % 2 == 0 { -1. } else { 1. };
        for k in 0..s.steps(5, 4, 3) {
            let t = k as f32 - 2.;
            let q = Vec2::new(x + 9. * t, side * (46. + 9. * odd(i)) + 3. * odd(i + k));
            s.boulder(
                [232, 236, 238],
                q,
                82. + 1.5 * odd(i + k),
                8. - 1.8 * t.abs(),
            );
        }
    }
    thorns(s, [170., 160.], 30, &high, &|p| high(p) < 14.);
    for i in 0..s.steps(24, 12, 0) {
        let p = Vec2::new(-118. + 22. * odd(i), 52. + 22. * odd(i + 40));
        let b = Beast {
            coat: [[238, 232, 222], [92, 74, 62], [196, 162, 122]][i % 3],
            size: [0.9, 0.7, 0.34],
            horns: 0.2,
        };
        beast(s, b, p, TAU * odd(i + 80), high(p));
    }
    if phase != "quiet" {
        for i in 0..6 {
            let p = Vec2::new(-124., 84.) + 9. * Vec2::from_angle(TAU * i as f32 / 6.);
            let y = high(p);
            s.post(
                [162, 132, 96],
                p,
                &[(2., y - 1.), (1.9, y + 1.1), (1., y + 1.8), (0., y + 2.)],
                9,
            );
        }
        folk(
            s,
            &[(-118., 78.), (-116., 79.), (-104., 66.)],
            high(Vec2::new(-117., 78.)),
        );
    }
}

/// Treetops: two rooms up a fig tree, and then it got out of hand. The water's along `+z`.
pub(super) fn treetops(s: &mut Site) {
    let phase = s.phase.unwrap_or("hotel");
    let pool =
        |p: Vec2| ((p - Vec2::new(4., 52.)) / Vec2::new(40., 22.)).length() + 0.1 * slow(p, 0.12);
    let open = |p: Vec2| {
        pool(p) < 1.9 || p.length() < 17. || phase == "hotel" && p.x.abs() < 40. && p.y.abs() < 15.
    };
    let high = |p: Vec2| {
        LOW + 0.5 * ease(0.9, 1.3, pool(p)) + 0.5 * slow(p, 0.06) * ease(1.1, 1.9, pool(p)) + 0.4
    };
    ground(s, [112., 104.], [80, 74], high, |p, _, _| {
        if pool(p) < 0.96 {
            return [126, 122, 98];
        }
        if open(p) {
            return mix(
                [156, 122, 88],
                [132, 142, 82],
                1.4 * pool(p) - 1.6 + 0.4 * slow(p, 0.1),
            );
        }
        mix(FLOOR, LEAF, 0.5)
    });
    forest(s, [122., 114.], 190, high, open);
    let y = high(Vec2::ZERO);
    match phase {
        "hut" => {
            fig(s, y, true);
            cabin(s, [0., 2., 5., 4.4], y + 10.6);
            ladder(s, y, y + 10.6);
        }
        "princess" => {
            fig(s, y, true);
            cabin(s, [0., 2., 10., 5.6], y + 10.6);
            for (x, z) in [(-4.6, 4.4), (4.6, 4.4), (-4.6, -0.4), (4.6, -0.4)] {
                s.rod(
                    OAK,
                    Vec3::new(x, y - 0.4, z),
                    Vec3::new(x, y + 10.8, z),
                    0.18,
                );
            }
            ladder(s, y, y + 10.6);
            s.figure([236, 212, 142], Vec2::new(1., 5.6), y + 10.9, 1.63);
            s.figure([92, 102, 122], Vec2::new(2., 5.5), y + 10.9, 1.8);
        }
        "burnt" => {
            fig(s, y, false);
            for i in 0..s.steps(11, 8, 5) {
                let a = 7. * Vec2::from_angle(2.4 * i as f32) * odd(i + 5);
                let b = a + 3. * Vec2::from_angle(5. * i as f32);
                s.beam(
                    [46, 42, 40],
                    Vec3::new(a.x, y + 0.2, a.y),
                    Vec3::new(b.x, y + 0.7, b.y),
                    0.22,
                );
            }
        }
        _ => hotel(s, y),
    }
    for (i, k) in [1., 0.9, 0.5, 0.8, 0.95].into_iter().enumerate() {
        let p = Vec2::new(-22. + 11. * i as f32, 32. + 3. * odd(i));
        elephant(s, p, 1.5 + 0.3 * odd(i + 6), high(p), k);
    }
    for i in 0..s.steps(13, 8, 0) {
        let p = Vec2::new(22. + 26. * odd(i), 34. + 12. * odd(i + 20));
        let b = Beast {
            coat: [58, 50, 48],
            size: [2.2, 1.5, 0.84],
            horns: 0.5,
        };
        beast(s, b, p, 1.8 + odd(i + 50), high(p));
    }
}

/// The fig. It's three hundred years old and nobody asked it.
fn fig(s: &mut Site, y: f32, leaves: bool) {
    let c = if leaves {
        [142, 128, 108]
    } else {
        [56, 50, 48]
    };
    let trunk = [(3.4, y - 0.5), (1.9, y + 2.6), (1.6, y + 9.)];
    s.post(c, Vec2::new(0., -2.), &trunk, 10);
    for k in 0..s.steps(7, 6, 4) {
        let v = Vec2::from_angle(TAU * k as f32 / 7. + 0.5);
        let q = Vec2::new(0., -2.) + 7.2 * v;
        s.beam(
            c,
            Vec3::new(0., y + 7.5, -2.),
            Vec3::new(q.x, y + 14., q.y),
            0.55,
        );
        if leaves && (v.y < 0.55 || k % 2 == 0) {
            s.boulder(tone(LEAF, 5 * (k as i32 % 3)), 1.15 * q, y + 14.2, 4.2);
        }
    }
    if leaves {
        s.boulder(tone(LEAF, 8), Vec2::new(0., -4.), y + 17., 5.4);
    }
}

fn cabin(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32) {
    s.block(OAK, [x, z + 0.5, l + 1.2, w + 2.4], y, y + 0.3);
    s.block([162, 128, 88], [x, z, l, w], y + 0.3, y + 2.8);
    s.ridged(THATCH, [x, z, l + 1., w + 1.2], y + 2.7, 1.9);
    for k in 0..(l / 2.4) as usize {
        let u = x - 0.5 * l + 1.3 + 2.4 * k as f32;
        pane(
            s,
            DARK_DOOR,
            Vec3::new(u, y + 1.1, z + 0.5 * w),
            Vec2::Y,
            [1.3, 1.],
        );
    }
}

fn ladder(s: &mut Site, lo: f32, hi: f32) {
    for x in [-0.35, 0.35] {
        s.rod(
            OAK,
            Vec3::new(x - 2., lo, 8.4),
            Vec3::new(x - 2., hi, 5.),
            0.07,
        );
    }
    for k in 0..s.steps(24, 10, 0) {
        let t = (k as f32 + 0.5) / 24.;
        let [y, z] = [lo + (hi - lo) * t, 8.4 - 3.4 * t];
        s.rod(OAK, Vec3::new(-2.4, y, z), Vec3::new(-1.6, y, z), 0.045);
    }
}

/// Thirty-five rooms on legs. It's not really a tree any more, but they've kept the name.
fn hotel(s: &mut Site, y: f32) {
    let wood: Colour = [98, 76, 62];
    for i in 0..s.steps(11, 11, 6) {
        let x = -30. + 60. * i as f32 / (s.steps(11, 11, 6) - 1) as f32;
        for z in [-4.6, 0., 4.6] {
            s.rod(
                [122, 98, 76],
                Vec3::new(x, y - 0.5, z),
                Vec3::new(x, y + 3.6, z),
                0.26,
            );
        }
    }
    s.block(wood, [0., 0., 64., 11.], y + 3.4, y + 9.6);
    s.block([132, 108, 86], [0., 0., 65., 12.4], y + 9.6, y + 9.95);
    s.block(wood, [-8., -1., 30., 6.], y + 9.95, y + 12.4);
    s.block([132, 108, 86], [-8., -1., 31., 7.], y + 12.4, y + 12.7);
    for (row, z) in [(0, 5.5), (1, 5.5), (0, -5.5), (1, -5.5)] {
        for k in 0..s.steps(18, 9, 0) {
            let u = -30. + 60. * (k as f32 + 0.5) / s.steps(18, 9, 1) as f32;
            let at = Vec3::new(u, y + 4.5 + 3. * row as f32, z);
            pane(
                s,
                [236, 206, 142],
                at,
                Vec2::new(0., z.signum()),
                [1.6, 1.3],
            );
        }
    }
    for (x0, x1, z) in [(-32., 32., 6.1), (-32., 32., -6.1)] {
        s.rod(
            wood,
            Vec3::new(x0, y + 10.9, z),
            Vec3::new(x1, y + 10.9, z),
            0.07,
        );
    }
    let all = (0..9)
        .map(|i| (12. + 2.1 * i as f32, 4.6 + 0.6 * odd(i)))
        .collect::<Vec<_>>();
    folk(s, &all, y + 9.95);
}
