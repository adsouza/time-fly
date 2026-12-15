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
    // The span ends on the abutments, still inside the painted Grand Canal.
    // Carry the steps through to the quays on its two unequal sides.
    for end in [-40_f32, 34.] {
        let start = end.signum() * 20.;
        s.roadway(PALE, [22., 1.2], s.steps(12, 8, 4), |u| {
            let t = if end < 0. { 1. - u } else { u };
            Vec3::new(start + (end - start) * t, 4.6 - 1.7 * t, 0.)
        });
        s.block(
            STONE,
            [(start + end) / 2., 0., (end - start).abs(), 21.],
            -3.,
            2.6,
        );
    }
    let road = |x: f32| 9.5 - 0.31 * x.abs();
    s.voussoirs(PALE, 23., s.steps(32, 16, 10), |t| {
        let x = 32. * t - 16.;
        (
            Vec3::new(x, road(x), 0.),
            1. + 6.3 * (1. - (x / 16.).powi(2)),
        )
    });
    for side in SIDES {
        let z = side * 5.4;
        s.block(STONE, [side * 18., 0., 5., 23.], -2., 4.6);
        // A vaulted passage interrupts the two ascending rows of shops.
        s.arch_bay(WHITE, [0., z, 5., 4.6], 13., 2., 16.);
        for end in SIDES {
            for i in 0..6 {
                let x = end * (3.75 + 2.5 * i as f32);
                let y = road(x);
                s.block(STONE, [x, z, 2.6, 4.], y - 0.7, y + 3.6);
                s.block(OAK, [x, z, 1.9, 4.1], y, y + 2.7);
                s.block(WHITE, [x - end * 1.24, z, 0.48, 4.6], y - 0.4, y + 4.);
                s.taper(TILE, [x, z, 3., 5.], y + 3.5, y + 4.7, [2.8, 0.2]);
            }
            s.block(WHITE, [end * 2.5, z, 0.85, 4.6], 8., 13.5);
            s.beam(
                WHITE,
                Vec3::new(0., 10., side * 11.2),
                Vec3::new(end * 18., 4.4, side * 11.2),
                0.44,
            );
        }
        s.taper(TILE, [0., z, 6., 5.], 16., 17.3, [0.25, 5.]);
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
