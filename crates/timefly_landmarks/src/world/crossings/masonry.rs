use super::*;

pub(super) fn mostar(s: &mut Site) {
    for side in SIDES {
        let x = side * 19.;
        s.taper(STONE, [x, 0., 11., 15.], -3., 16., [9., 12.]);
        let h = if side > 0. { 32. } else { 29. };
        s.block(PALE, [x, side * 5., 7., 6.], 15., h);
        s.taper(DARK, [x, side * 5., 8., 7.], h, h + 3., [1., 1.]);
        for i in -1..=1 {
            s.block(
                DARK,
                [x + i as f32 * 1.8, side * 8., 0.55, 0.2],
                h - 4.,
                h - 2.,
            );
        }
    }
    if s.phase == Some("gap") {
        return;
    }
    s.voussoirs(PALE, 4., s.steps(32, 16, 10), |t| {
        let a = t * PI;
        (
            Vec3::new(-14.5 * a.cos(), 22. - 6. * a.cos().abs(), 0.),
            8. + 12. * a.sin(),
        )
    });
    for side in SIDES {
        for end in SIDES {
            s.beam(
                STONE,
                Vec3::new(0., 22.4, side * 1.9),
                Vec3::new(end * 14.5, 16.4, side * 1.9),
                0.36,
            );
        }
    }
}

pub(super) fn landwasser(s: &mut Site) {
    // Six bays along a 100 m radius curve, with the eastern track
    // continuing through the open mouth of the rock tunnel.
    let rail = |t: f32| Vec3::new(100. * t.sin(), 65., 100. * (0.89 - t.cos()));
    for i in 0..=6 {
        let a = (i as f32 - 3.) * 0.225;
        let p = rail(a);
        s.taper(STONE, [p.x, p.z, 7., 10.], -4., 53., [3., 6.]);
        if i == 6 {
            break;
        }
        s.voussoirs(STONE, 6., s.steps(20, 12, 8), |t| {
            let u = t * PI;
            (rail(a + 0.1125 * (1. - u.cos())), 52. + 10.5 * u.sin())
        });
    }
    for side in SIDES {
        let p = rail(0.675);
        s.block(STONE, [p.x, p.z + side * 4., 4., 2.], 63., 72.);
        s.block(PALE, [p.x, p.z + side * 4., 4.4, 2.4], 71., 72.);
        for i in 0..s.steps(32, 16, 8) {
            let n = s.steps(32, 16, 8) as f32;
            let [a, b] = [i, i + 1]
                .map(|k| rail(1.35 * (k as f32 / n - 0.5)) + Vec3::new(0., 0.15, side * 0.65));
            s.rod(IRON, a, b, 0.12);
            if s.full() {
                s.rod(OAK, a - Vec3::Z * 1.7, a + Vec3::Z * 1.7, 0.1);
            }
        }
    }
    let p = rail(0.675);
    for i in 0..12 {
        let [a, b] = [i, i + 1].map(|j| {
            let u = PI * j as f32 / 12.;
            p + Vec3::new(0., 7. + 3.8 * u.sin(), 3.8 * u.cos())
        });
        s.beam(STONE, a, b, 1.2);
    }
}

pub(super) fn khaju(s: &mut Site) {
    let sand = [202, 152, 96];
    for i in -11..=11 {
        let x = i as f32 * 6.;
        s.arch_bay(sand, [x, 0., 6., 12.], 1.5, 2.4, 4.8);
        for side in SIDES {
            let z = side * 4.8;
            s.arch_bay(sand, [x, z, 6., 2.4], 7.6, 2.3, 10.6);
            if s.near() {
                s.block(GLASS, [x, z, 1.2, 2.5], 10., 10.5);
            }
        }
    }
    for i in 0..=23 {
        let x = i as f32 * 6. - 69.;
        s.taper(STONE, [x, 0., 2.8, 16.], -2., 2., [1.9, 13.]);
        s.stairs([x, 8.5, 2., 6.], 0., 2.);
        for side in SIDES {
            s.block(sand, [x, side * 4.8, 1.3, 2.4], 4.8, 8.);
        }
    }
    for side in SIDES {
        let z = side * 7.;
        s.taper(STONE, [0., z, 10., 8.], -2., 5., [9., 6.]);
        for x in [-4., 0., 4.] {
            s.block(sand, [x, z, 1.2, 5.], 5., 12.);
        }
        s.block(PALE, [0., z, 11., 6.], 11., 12.);
        s.dome_on(GLASS, [0., z], 12., 3., 1.3);
    }
}

pub(super) fn ronda(s: &mut Site) {
    let ochre = [188, 153, 112];
    for side in SIDES {
        let x = side * 13.;
        s.taper(ochre, [x, 0., 13., 20.], -4., 98., [9., 14.]);
        s.block(STONE, [side * 30., 0., 6., 15.], 65., 98.);
        for y in [60., 77., 92.] {
            s.block(PALE, [x, 0., 11.8, 17.], y, y + 1.);
        }
        s.arch_bay(ochre, [side * 22., 0., 11., 13.], 89., 6., 98.);
        for u in [17.5, 26.5] {
            s.block(ochre, [side * u, 0., 2., 13.], 72., 90.);
        }
        s.block(ochre, [side * 22., 0., 12., 13.], 69., 78.);
    }
    s.arch_bay(ochre, [0., 0., 18., 13.], 61., 13., 98.);
    for z in [-6.5, 6.5] {
        s.block(DARK, [0., z, 2.5, 0.3], 82., 86.);
        s.block(PALE, [0., z, 66., 0.6], 98., 99.);
    }
}

pub(super) fn rialto(s: &mut Site) {
    match s.phase {
        Some("pontoon") => rialto_pontoon(s),
        Some("timber") => rialto_timber(s, false),
        Some("timber-shops") => rialto_timber(s, true),
        _ => rialto_stone(s),
    }
}

/// 1181 Ponte della Moneta: moored wooden pontoon hulls carrying a low timber deck
/// across the narrowed Grand Canal between the 1.5 m Venetian quays.
fn rialto_pontoon(s: &mut Site) {
    let deck = |x: f32| {
        let t = ((x.abs() - 14.) / 10.).clamp(0., 1.);
        2.0 - 0.5 * t
    };
    for end in SIDES {
        s.block(STONE, [end * 19.5, 0., 9., 6.], -2.5, 1.5);
    }
    let n = s.steps(16, 10, 6);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|j| {
            let x = 48. * j as f32 / n as f32 - 24.;
            Vec3::new(x, deck(x), 0.)
        });
        s.girder(OAK, 5.4, a, b, [a.y - 0.45, b.y - 0.45]);
    }
    for i in -3..=3 {
        let x = i as f32 * 4.;
        s.taper(DARK, [x, 0., 2., 9.], -0.5, 0.9, [2.1, 9.4]);
        s.block(OAK, [x, 0., 2.1, 9.2], 0.9, 1.55);
        if s.near() {
            for z_end in SIDES {
                s.taper(DARK, [x, z_end * 5.1, 2.0, 1.2], -0.3, 1.2, [0.35, 1.2]);
            }
        }
    }
    // Keep railings visible at every LOD so the deck profile matches top_m.
    for side in SIDES {
        let z = side * 2.55;
        for (x0, x1) in [(-24., -14.), (-14., 14.), (14., 24.)] {
            s.beam(
                OAK,
                Vec3::new(x0, deck(x0) + 0.98, z),
                Vec3::new(x1, deck(x1) + 0.98, z),
                0.11,
            );
        }
        if s.near() {
            let step = if s.full() { 3. } else { 6. };
            let mut x = -24.;
            while x <= 24.01 {
                let y = deck(x);
                s.block(OAK, [x, z, 0.16, 0.16], y, y + 0.95);
                x += step;
            }
        }
    }
}

/// 1255 wooden drawbridge and 1444 shop-lined wooden drawbridge on pile bents,
/// with a clear central 7 m navigation opening beneath the lifting gantry.
fn rialto_timber(s: &mut Site, shops: bool) {
    let crown = if shops { 6.0 } else { 5.6 };
    let ramp_w = if shops { 15.4 } else { 8.0 };
    let draw_w = if shops { 7.4 } else { 8.0 };
    let deck = |x: f32| {
        let t = ((x.abs() - 3.5).max(0.) / 20.5).min(1.);
        crown - (crown - 1.5) * t
    };
    // Central movable drawbridge leaf (open channel underneath below crown - 0.5).
    s.block(OAK, [0., 0., 7., draw_w], crown - 0.5, crown);
    rialto_timber_ramps(s, shops, ramp_w, &deck);
    rialto_timber_gantry(s, shops, crown, draw_w);
    if shops {
        rialto_timber_shops(s, crown, &deck);
    } else {
        for side in SIDES {
            let z = side * 3.85;
            for end in SIDES {
                s.beam(
                    OAK,
                    Vec3::new(end * 3.5, crown + 0.95, z),
                    Vec3::new(end * 24., deck(24.) + 0.95, z),
                    0.11,
                );
            }
            s.beam(
                OAK,
                Vec3::new(-3.5, crown + 0.95, z),
                Vec3::new(3.5, crown + 0.95, z),
                0.11,
            );
        }
    }
}

fn rialto_timber_ramps(s: &mut Site, shops: bool, ramp_w: f32, deck: &impl Fn(f32) -> f32) {
    let segs = s.steps(8, 5, 3);
    let pile_zs: [f32; 4] = if shops {
        [-6.5, -2.2, 2.2, 6.5]
    } else {
        [-3.4, -1.1, 1.1, 3.4]
    };
    for end in SIDES {
        for i in 0..segs {
            let [x0, x1] = [i, i + 1].map(|j| end * (3.5 + 20.5 * j as f32 / segs as f32));
            let (lo, hi) = if x0 < x1 { (x0, x1) } else { (x1, x0) };
            let a = Vec3::new(lo, deck(lo), 0.);
            let b = Vec3::new(hi, deck(hi), 0.);
            s.girder(OAK, ramp_w, a, b, [a.y - 0.5, b.y - 0.5]);
        }
        for x_abs in [4.0_f32, 8.5, 13.0, 17.5, 22.0] {
            let x = end * x_abs;
            let top = deck(x) - 0.45;
            for z in pile_zs {
                s.block(OAK, [x, z, 0.48, 0.48], -2.5, top);
            }
            s.block(OAK, [x, 0., 0.55, ramp_w - 0.6], top - 0.35, top + 0.05);
            if s.near() && top > 0.6 {
                for pair in pile_zs.windows(2) {
                    s.rod(
                        OAK,
                        Vec3::new(x, 0.1, pair[0]),
                        Vec3::new(x, top - 0.2, pair[1]),
                        0.1,
                    );
                }
            }
        }
    }
}

fn rialto_timber_gantry(s: &mut Site, shops: bool, crown: f32, draw_w: f32) {
    let gantry_z = if shops { 3.5 } else { 3.8 };
    let gantry_top = if shops { 11.5 } else { 10.6 };
    for end in SIDES {
        let x = end * 3.8;
        for side in SIDES {
            let z = side * gantry_z;
            s.block(OAK, [x, z, 0.55, 0.55], crown - 0.6, gantry_top - 0.4);
            if s.near() {
                s.rod(
                    IRON,
                    Vec3::new(x, gantry_top - 0.5, z),
                    Vec3::new(end * 0.6, crown + 0.1, side * (draw_w * 0.5 - 0.15)),
                    0.08,
                );
            }
        }
        s.block(
            OAK,
            [x, 0., 0.55, gantry_z * 2. + 0.6],
            gantry_top - 0.45,
            gantry_top,
        );
    }
}

fn rialto_timber_shops(s: &mut Site, crown: f32, deck: &impl Fn(f32) -> f32) {
    for side in SIDES {
        let z = side * 5.4;
        for end in SIDES {
            for i in 0..5 {
                let x = end * (6.0 + 2.8 * i as f32);
                let y = deck(x);
                s.block(PALE, [x, z, 2.6, 3.8], y - 0.4, y + 3.2);
                s.block(OAK, [x, z, 1.9, 3.9], y, y + 2.3);
                if s.full() {
                    for dx in [-1.25, 1.25] {
                        s.block(OAK, [x + dx, z, 0.22, 3.95], y - 0.4, y + 3.25);
                    }
                }
                s.taper(RED, [x, z, 2.8, 4.4], y + 3.2, y + 4.4, [2.8, 0.25]);
            }
            // Outer ramp railings beyond the shops.
            s.beam(
                OAK,
                Vec3::new(end * 18.6, deck(18.6) + 0.95, side * 7.5),
                Vec3::new(end * 24., deck(24.) + 0.95, side * 7.5),
                0.11,
            );
        }
        // Central drawbridge railings.
        s.beam(
            OAK,
            Vec3::new(-3.5, crown + 0.95, side * 3.55),
            Vec3::new(3.5, crown + 0.95, side * 3.55),
            0.11,
        );
    }
}

/// 1591 Antonio da Ponte stone Rialto Bridge: true 28.8 m segmental circular arch
/// landing directly on the 1.5 m Venetian quays, stepped stone walkways across three
/// parallel paths, 24 round-arched shop bays under continuous lead roofs, central
/// open portico with canal-facing pediments, and Istrian stone balustrades.
fn rialto_stone(s: &mut Site) {
    let deck = |x: f32| 8.7 - 0.3364 * (x.abs() - 2.6).max(0.);
    let soffit = |x: f32| -11.7 + (19.2_f32.powi(2) - x * x).max(0.).sqrt();
    let step_drop = if s.near() { 0.20 } else { 0. };
    let base_deck = |x: f32| deck(x) - step_drop;

    rialto_stone_deck(s, &deck, &soffit, &base_deck);
    rialto_stone_arcades(s, &deck);
    rialto_stone_balustrades(s, &deck);
}

fn rialto_stone_deck(
    s: &mut Site,
    deck: &impl Fn(f32) -> f32,
    soffit: &impl Fn(f32) -> f32,
    base_deck: &impl Fn(f32) -> f32,
) {
    // Main circular segmental arch (28.8 m span, 7.5 m crown clearance).
    s.voussoirs(PALE, 22.8, s.steps(32, 16, 10), |t| {
        let x = 28.8 * t - 14.4;
        (Vec3::new(x, base_deck(x), 0.), soffit(x))
    });

    // Solid sloped Istrian stone abutments on both banks (no gap under the ramps).
    for end in SIDES {
        for (a_abs, b_abs) in [(14.4_f32, 19.2_f32), (19.2_f32, 24.0_f32)] {
            let (lo, hi) = if end < 0. {
                (-b_abs, -a_abs)
            } else {
                (a_abs, b_abs)
            };
            s.girder(
                PALE,
                22.8,
                Vec3::new(lo, base_deck(lo), 0.),
                Vec3::new(hi, base_deck(hi), 0.),
                [-2.5, -2.5],
            );
        }
        // Weathered waterline plinth bands tucked beneath the 1.5 m landing.
        s.block(STONE, [end * 19.2, 0., 9.6, 23.0], -2.5, 1.45);
    }

    // Stepped stone treads spanning all three walkways.
    if s.near() {
        s.block(PALE, [0., 0., 5.2, 22.4], 8.45, 8.7);
        let n = if s.full() { 30 } else { 16 };
        let dx = 21.4 / n as f32;
        for end in SIDES {
            for i in 0..n {
                let x0 = 2.6 + dx * i as f32;
                let x1 = x0 + dx;
                let xc = end * (x0 + x1) * 0.5;
                s.block(PALE, [xc, 0., dx + 0.04, 22.2], deck(x1) - 0.35, deck(x0));
            }
        }
    }

    // Canal-facing arch ring, keystone, cornice stringcourse, and spandrel reliefs.
    let ring_n = s.steps(24, 12, 6);
    for side in SIDES {
        let z = side * 11.45;
        for i in 0..ring_n {
            let [x0, x1] = [i, i + 1].map(|j| 28.8 * j as f32 / ring_n as f32 - 14.4);
            s.beam(
                WHITE,
                Vec3::new(x0, soffit(x0), z),
                Vec3::new(x1, soffit(x1), z),
                0.22,
            );
        }
        s.block(WHITE, [0., side * 11.5, 1.1, 0.45], 7.4, 8.45);
        for (x0, x1) in [(-24., -2.6), (-2.6, 2.6), (2.6, 24.)] {
            s.beam(
                WHITE,
                Vec3::new(x0, deck(x0), z),
                Vec3::new(x1, deck(x1), z),
                0.18,
            );
        }
        if s.near() {
            for end in SIDES {
                s.block(WHITE, [end * 10.4, side * 11.48, 2.2, 0.22], 4.55, 6.05);
            }
        }
    }
}

fn rialto_stone_arcades(s: &mut Site, deck: &impl Fn(f32) -> f32) {
    // 24 round-arched shop bays, continuous sloping lead roofs, and central portico.
    for side in SIDES {
        let z = side * 5.3;
        // Tall central open portico and canal-facing classical pediment.
        for end in SIDES {
            s.block(WHITE, [end * 2.45, z, 0.9, 4.6], 8.4, 13.5);
        }
        s.arch_bay(WHITE, [0., z, 4.0, 4.6], 11.4, 2.0, 14.5);
        s.block(WHITE, [0., z, 5.8, 5.0], 14.5, 15.0);
        s.taper(WHITE, [0., z, 5.4, 4.7], 15.0, 16.5, [0.25, 4.7]);
        s.taper(TILE, [0., z, 5.8, 5.1], 15.1, 16.9, [0.25, 5.1]);

        for end in SIDES {
            for i in 0..6 {
                let x = end * (4.0 + 2.8 * i as f32);
                let y = deck(x);
                // Flanking stone piers around each bay opening.
                for p in SIDES {
                    let px = x + p * 1.4;
                    s.block(WHITE, [px, z, 0.55, 4.4], y - 0.7, y + 3.65);
                    if s.full() {
                        s.block(WHITE, [px, z, 0.72, 4.55], y + 1.98, y + 2.15);
                    }
                }
                // Round-headed stone arch spanning the bay.
                s.arch_bay(WHITE, [x, z, 2.26, 4.4], y + 2.05, 1.13, y + 3.65);
                // Recessed shop masonry and warm oak shutters.
                s.block(STONE, [x, z, 2.3, 3.5], y - 0.5, y + 3.25);
                s.block(OAK, [x, z, 1.8, 3.65], y, y + 2.45);
            }
            // Outer end pier closing the 6th bay.
            let ex = end * 19.4;
            let ey = deck(ex);
            s.block(WHITE, [ex, z, 0.6, 4.4], ey - 0.7, ey + 3.65);
            s.taper(
                STONE,
                [end * 19.5, z, 0.35, 4.5],
                ey + 3.6,
                ey + 4.9,
                [0.35, 0.25],
            );

            // Continuous sloping lead roof over the 6-shop wing.
            s.shell(TILE, 1, 2, |u, v| {
                let rx = end * (2.6 + 17.0 * u);
                let dz = (v - 0.5) * 4.9;
                let ridge = if (v - 0.5).abs() < 0.1 { 4.95 } else { 3.65 };
                Vec3::new(rx, deck(rx) + ridge, z + dz)
            });
            // Sloping eaves cornices along both sides of the wing.
            for ez in SIDES {
                s.beam(
                    WHITE,
                    Vec3::new(end * 2.6, deck(2.6) + 3.6, z + ez * 2.35),
                    Vec3::new(end * 19.6, deck(19.6) + 3.6, z + ez * 2.35),
                    0.16,
                );
            }
        }
    }
}

fn rialto_stone_balustrades(s: &mut Site, deck: &impl Fn(f32) -> f32) {
    // Istrian stone balustrades along both outer edges of the bridge.
    for side in SIDES {
        let z = side * 11.15;
        for (x0, x1) in [(-24., -2.6), (-2.6, 2.6), (2.6, 24.)] {
            s.beam(
                WHITE,
                Vec3::new(x0, deck(x0) + 0.15, z),
                Vec3::new(x1, deck(x1) + 0.15, z),
                0.22,
            );
            s.beam(
                WHITE,
                Vec3::new(x0, deck(x0) + 1.05, z),
                Vec3::new(x1, deck(x1) + 1.05, z),
                0.20,
            );
        }
        for px in [-23.7_f32, -14.4, -2.6, 2.6, 14.4, 23.7] {
            let py = deck(px);
            s.block(WHITE, [px, z, 0.65, 0.55], py - 0.2, py + 1.25);
        }
        if s.near() {
            let step = if s.full() { 0.9 } else { 1.8 };
            let mut bx = -22.8_f32;
            while bx <= 22.81 {
                if (bx.abs() - 2.6).abs() > 0.55 && (bx.abs() - 14.4).abs() > 0.55 {
                    let by = deck(bx);
                    s.block(WHITE, [bx, z, 0.18, 0.22], by + 0.20, by + 0.95);
                }
                bx += step;
            }
        }
    }
}

pub(super) fn prague(s: &mut Site) {
    for i in 0..=16 {
        let x = (i as f32 - 8.) * 32.;
        s.taper(STONE, [x, 0., 7., 15.], -2., 5., [5., 10.]);
        if i < 16 {
            s.arch_bay(STONE, [x + 16., 0., 32., 9.5], 4., 8., 14.);
        }
        for side in SIDES {
            let z = side * 4.4;
            if i > 0 && i < 16 && s.phase == Some("saints") {
                s.block(PALE, [x, z, 2.5, 2.], 14., 16.);
                s.taper(DARK, [x, z, 1.6, 1.4], 16., 19., [0.9, 0.7]);
                s.roundel(DARK, [x, z], &[(0.4, 19.), (0.57, 19.5), (0.22, 20.)]);
                if s.near() {
                    s.rod(
                        DARK,
                        Vec3::new(x, 18., z),
                        Vec3::new(x + side, 19., z),
                        0.23,
                    );
                }
            }
        }
    }
    for side in SIDES {
        s.block(PALE, [0., side * 4.5, 512., 0.5], 14., 15.);
        let x = side * 251.;
        let h = if side > 0. { 43. } else { 36. };
        for z in [-5., 5.] {
            s.block(STONE, [x, z, 12., 4.], 13., h);
            for u in [-4., 4.] {
                s.roundel(DARK, [x + u, z], &[(1.5, h), (1.5, h + 6.), (0.1, h + 12.)]);
            }
        }
        s.block(STONE, [x, 0., 12., 14.], 23., h);
        s.taper(DARK, [x, 0., 14., 16.], h, h + 14., [1., 8.]);
        for z in [-3., 0., 3.] {
            s.block(DARK, [x, z, 12.2, 1.5], h - 8., h - 3.);
        }
    }
}
