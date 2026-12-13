use super::*;

pub(super) fn bixby(s: &mut Site) {
    s.block(PALE, [0., 0., 218., 8.], 79., 81.);
    for side in SIDES {
        let z = side * 3.3;
        let arch = |x: f32| Vec3::new(x, 76. - 43. * (x / 55.).powi(2), z);
        let n = s.steps(36, 24, 12);
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|j| arch(j as f32 * 110. / n as f32 - 55.));
            s.beam(PALE, a, b, 1.35);
        }
        for i in -6..=6 {
            let p = arch(i as f32 * 8.);
            s.block(PALE, [p.x, z, 1., 1.], p.y, 79.);
        }
        for end in SIDES {
            for (x, y) in [(55., 29.), (73., 42.), (91., 56.), (107., 68.)] {
                s.taper(PALE, [x * end, z, 2.8, 2.], y, 79., [1.6, 1.6]);
            }
        }
        s.block(PALE, [side * 55., 0., 6., 11.], 27., 34.);
        s.block(PALE, [side * 55., 0., 3., 10.], 80., 85.);
        s.block(STONE, [0., z, 218., 0.6], 81., 82.);
    }
}

pub(super) fn henderson(s: &mut Site) {
    let honey = [176, 115, 64];
    s.roadway(honey, [8., 0.65], s.steps(96, 48, 24), |t| {
        Vec3::new(274. * t - 137., 36., 0.)
    });
    // The steel spine alternately makes seats above the walk and
    // deep ribs below. Slats turn over it to reveal the open side.
    let wave = |t: f32, v: f32| {
        let a = t * TAU * 6.5;
        let h = 4.4 * a.sin();
        let arc = v * PI * 0.69;
        Vec3::new(
            274. * t - 137.,
            36. + h * arc.sin(),
            -3.7 + (1. - arc.cos()) * h.abs() * 0.82,
        )
    };
    let n = s.steps(208, 104, 52);
    s.shell(honey, n, s.steps(6, 4, 2), wave);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| k as f32 / n as f32);
        for v in [0.35, 0.68, 1.] {
            s.beam(WHITE, wave(a, v), wave(b, v), 0.18);
        }
        if s.near() && i % 16 != 0 {
            for j in 0..6 {
                s.rod(
                    honey,
                    wave(a, j as f32 / 6.),
                    wave(a, (j + 1) as f32 / 6.),
                    0.15,
                );
            }
        }
    }
    for i in 0..=6 {
        let x = (i as f32 - 3.) * 41.;
        s.taper(STONE, [x, 0., 3., 3.], -4., 32., [2., 2.]);
        for z in [-3., 3.] {
            s.beam(PALE, Vec3::new(x, 30., 0.), Vec3::new(x, 35.5, z), 0.62);
        }
    }
}

pub(super) fn zayed(s: &mut Site) {
    for side in SIDES {
        s.block(METAL, [0., 12. * side, 842., 19.], 19., 23.);
        for x in [-392., -319., -240., -75., 152., 306., 405.] {
            s.loft(
                PALE,
                Vec3::new(x, -4., side * 7.),
                Vec3::new(x + 12., 20., side * 13.),
                Vec2::new(11., 9.),
            );
        }
    }
    for (a, b, h, side) in [
        (-240., -75., 45., -1.),
        (-75., 152., 64., 1.),
        (152., 306., 40., -1.),
    ] {
        let crest = |t: f32| {
            let f = (PI * t).sin();
            Vec3::new(
                a + (b - a) * t,
                4. + (h - 4.) * f * (1.24 - 0.48 * t),
                side * (26. - 21. * f),
            )
        };
        let n = s.steps(40, 24, 12);
        for i in 0..n {
            let [u, v] = [i, i + 1].map(|j| j as f32 / n as f32);
            s.beam(WHITE, crest(u), crest(v), 3. + 1.9 * (TAU * u).cos());
        }
        for i in 2..=8 {
            let p = crest(i as f32 / 10.);
            for z in [-19., 19.] {
                s.rod(WHITE, p, Vec3::new(p.x, 22., z), 0.3);
            }
        }
        for x in [a, b] {
            s.block(PALE, [x, 0., 16., 59.], -3., 7.);
        }
    }
}

pub(super) fn oresund(s: &mut Site) {
    // The 490 m navigation span sits between two pairs of free-standing
    // pylons. Both decks descend towards Sweden and Peberholm.
    let line = |x: f32| {
        let d = (x.abs() - 546.).max(0.);
        let bend = if x > 0. { -0.000022 } else { -0.000025 };
        Vec3::new(x, 67. - 0.014 * d, x * x * bend)
    };
    let n = s.steps(240, 168, 96);
    let route = |t: f32| line(7810. * t - 3540.);
    s.roadway(METAL, [23.5, 1.6], n, route);
    s.roadway(IRON, [14., 1.4], n, |t| route(t) - Vec3::Y * 8.5);
    for side in SIDES {
        s.lattice(IRON, 0.64, n, |t| {
            let p = route(t) + Vec3::Z * (side * 8.);
            [p - Vec3::Y, p - Vec3::Y * 9.]
        });
        let mast = line(side * 245.);
        s.block(STONE, [mast.x, mast.z, 28., 55.], -5., 6.);
        for z in SIDES {
            s.taper(
                PALE,
                [mast.x, mast.z + z * 16., 14., 8.],
                5.,
                204.,
                [7., 5.],
            );
            for end in SIDES {
                for i in 1..=20 {
                    let t = i as f32 / 20.;
                    let tip = mast + Vec3::new(0., 50. + 83. * t, z * 16.);
                    s.rod(
                        WHITE,
                        tip,
                        line(mast.x + end * t * 239.) + Vec3::Z * (11. * z),
                        0.4,
                    );
                }
            }
        }
        let bays = if side > 0. { 26 } else { 22 };
        for i in 0..=bays {
            let distance = if side > 0. { 3724. } else { 2994. };
            let p = line(side * (546. + distance * i as f32 / bays as f32));
            s.taper(STONE, [p.x, p.z, 10., 17.], -5., p.y - 9., [6., 14.]);
        }
    }
}

pub(super) fn howrah(s: &mut Site) {
    s.block(IRON, [0., 0., 705., 30.], 10., 12.);
    // Sloped cantilever arms meet the shorter suspended central truss.
    let stations = [
        (-352., 24.),
        (-229., 82.),
        (-87., 34.),
        (87., 34.),
        (229., 82.),
        (352., 24.),
    ];
    for pair in stations.windows(2) {
        let [(a, h), (b, k)] = [pair[0], pair[1]];
        let n = s.steps(14, 10, 6);
        for z in [-12., 12.] {
            s.lattice(METAL, 1., n, |t| {
                let x = a + t * (b - a);
                [Vec3::new(x, 18., z), Vec3::new(x, h + t * (k - h), z)]
            });
        }
        for i in 0..n {
            let t = i as f32 / n as f32;
            let x = a + t * (b - a);
            let y = h + t * (k - h);
            s.beam(METAL, Vec3::new(x, y, -12.), Vec3::new(x, y, 12.), 0.74);
            for z in [-12., 12.] {
                s.rod(IRON, Vec3::new(x, 12., z), Vec3::new(x, 18., z), 0.46);
            }
        }
    }
    for x in [-229., 229.] {
        s.taper(STONE, [x, 0., 24., 39.], -5., 11., [17., 33.]);
        for z in [-12., 12.] {
            s.block(METAL, [x, z, 6., 4.], 11., 82.);
        }
    }
}

pub(super) fn erasmus(s: &mut Site, ends: Option<[f32; 2]>) {
    let ice = [205, 222, 231];
    // North approach, stayed span, short back span and bascule leaf.
    s.block(ice, [-25., 0., 446., 34.], 13., 16.);
    s.block(IRON, [242.5, 0., 89., 34.], 13., 16.);
    for (a, b, y, z) in [
        (-401., -248., ends.unwrap_or([4.; 2])[0], 16.),
        (287., 401., 16., ends.unwrap_or([4.; 2])[1]),
    ] {
        s.roadway(ice, [34., 3.], 10, |t| {
            Vec3::new(a + (b - a) * t, y + (z - y) * t, 0.)
        });
    }
    for x in [-320_f32, -248., 37., 115., 198., 287., 350.] {
        s.taper(
            STONE,
            [x, 0., 10., 26.],
            -4.,
            if x.abs() > 300. { 8. } else { 13. },
            [8., 31.],
        );
    }
    s.block(ice, [287., 0., 17., 39.], 9., 19.);
    for z in SIDES {
        let knee = Vec3::new(82., 76., z * 16.);
        let peak = Vec3::new(69., 139., z * 11.);
        s.loft(ice, Vec3::new(37., 2., z * 18.), knee, Vec2::new(15., 8.));
        s.loft(ice, knee, peak, Vec2::new(9., 5.));
        for i in 1..=32 {
            let t = i as f32 / 32.;
            s.rod(
                WHITE,
                knee.lerp(peak, t),
                Vec3::new(32. - 280. * t, 16., 16. * z),
                0.27,
            );
        }
        for x in [164., 178., 192.] {
            s.beam(WHITE, peak, Vec3::new(x, 16., z * 16.), 0.63);
        }
    }
    s.block(ice, [69., 0., 9., 24.], 133., 139.);
}

pub(super) fn sea_cliff(s: &mut Site, ends: Option<[f32; 2]>) {
    // An endpoint offshore can return the water level. Retain the viaduct
    // elevation there instead of dipping the deck into the sea.
    let [a, b] = ends
        .unwrap_or([29., 33.])
        .map(|h| if h < 5. { 29. } else { h });
    let road = |t: f32| {
        let x = t * 448. - 224.;
        Vec3::new(
            x,
            a + (b - a) * t + 8. * (PI * t).sin(),
            -26. * (TAU * t).sin(),
        )
    };
    s.roadway(PALE, [13., 2.], s.steps(64, 40, 24), road);
    for t in [0.02, 0.15, 0.38, 0.62, 0.85, 0.98] {
        let p = road(t);
        s.taper(STONE, [p.x, p.z, 5., 8.], -5., p.y - 2., [3., 6.]);
        s.taper(PALE, [p.x, p.z, 4., 7.], p.y - 6., p.y - 1., [26., 12.]);
    }
}
