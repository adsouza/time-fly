//! Two gardens: the forest that was planted on worn-out tin land at Kepong, round the institute
//! that studies it, and the bandstand in Singapore's Botanic Gardens.
use super::*;

/// The institute at Kepong: two storeys with a porch, on a slope of saplings or under great trees.
/// `+x` runs along the front, and the porch looks out along `+z`.
pub(super) fn planted_forest(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let bare = phase == "planted";
    s.block(
        if bare { [166, 150, 100] } else { TURF },
        [0., 0., 150., 130.],
        0.,
        LOW,
    );
    let wall: Colour = [226, 220, 200];
    for (at, h) in [
        ([0., 0., 52., 13.], 8.4),
        ([-22., 9.5, 12., 8.], 8.4),
        ([22., 9.5, 12., 8.], 8.4),
        ([0., 10., 9., 7.], 5.),
    ] {
        let [x, z, l, w] = at;
        s.block(wall, at, 0., h);
        s.four_slopes(TILE, [x, z, l + 2., w + 2.], h + 0.18, 0.36 * l.min(w));
        for side in [-1., 1.] {
            let ends = [-0.5, 0.5].map(|k| Vec2::new(x + k * l, z + side * 0.5 * w));
            let n = s.steps((l / 3.4) as usize, (l / 5.) as usize, 0);
            for y in [1.4, 5.2] {
                if y + 2. < h {
                    s.openings(DARK, ends, Vec2::Y * side, n, y, [1.6, 1.9]);
                }
            }
        }
    }
    s.block(PATH, [0., 26., 6., 28.], 0.3, 0.8);
    s.block(PATH, [0., 40., 146., 5.], 0.3, 0.8);
    // Straight rows, all planted at once. The trees leave gaps between their crowns.
    let gap = 13.;
    let tall: f32 = match phase {
        "planted" => 2.6,
        "young" => 17.,
        _ => 34.,
    };
    let mut first = true;
    let skip = s.steps(1, 1, 2);
    for i in 0..11 {
        for k in 0..10 {
            let p = Vec2::new(
                gap * (i as f32 - 5.),
                gap * (k as f32 - 4.5) + 0.3 * tall.min(9.) * (spread(i * 7 + k) - 0.5),
            );
            let house = p.x.abs() < 34. && p.y > -14. && p.y < 24.;
            if house || (p.y - 40.).abs() < 5. || p.x.abs() < 7. && p.y > 0. {
                continue;
            }
            if !first && (i + k) % skip == 1 {
                continue;
            }
            let h = if first {
                1.22
            } else {
                0.9 + 0.28 * spread(i * 11 + k * 3)
            };
            first = false;
            planted(s, p, tall * h, bare);
        }
    }
}

/// A tall straight trunk under a round crown that stops short of its neighbours'.
fn planted(s: &mut Site, p: Vec2, h: f32, sapling: bool) {
    if sapling {
        s.tree(p, 0.5, h);
        return;
    }
    let bark: Colour = [126, 104, 84];
    let leaf: Colour = [66, 104, 48];
    let n = s.steps(8, 6, 4);
    s.post(bark, p, &[(0.028 * h, 0.4), (0.014 * h, 0.72 * h)], n);
    let r = 5.6_f32.min(0.3 * h);
    let crown = [
        (0.2, 0.62 * h),
        (0.86 * r, 0.7 * h),
        (r, 0.8 * h),
        (0.66 * r, 0.93 * h),
        (0., h),
    ];
    s.post(leaf, p, &crown, n);
}

/// An open eight-sided bandstand on its round lawn, in a ring of yellow rain trees.
pub(super) fn bandstand(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(TURF, [0., 0., 50., 50.], 0., LOW);
    let n = s.steps(40, 22, 12);
    // The hill was cut flat for parades in the 1860s.
    s.post(PATH, Vec2::ZERO, &[(16., 0.3), (16., 0.9)], n);
    s.post(
        TURF,
        Vec2::ZERO,
        &[(12.6, 0.4), (12.6, 1.), (6.4, 1.5), (0., 1.5)],
        n,
    );
    let leaf: Colour = [186, 180, 74];
    for i in 0..8 {
        let p = radial(i, 8).rotate(Vec2::from_angle(0.39)) * 19.4;
        let h = if phase == "parade" {
            5.
        } else {
            9.4 + 1.2 * spread(i * 3)
        };
        let k = s.steps(9, 7, 5);
        let r = 4.6_f32.min(0.5 * h);
        s.post([104, 86, 68], p, &[(0.05 * h, 0.4), (0.03 * h, 0.6 * h)], 6);
        s.post(
            leaf,
            p,
            &[(0.3, 0.46 * h), (r, 0.62 * h), (0.8 * r, 0.84 * h), (0., h)],
            k,
        );
    }
    if phase == "parade" {
        return;
    }
    let white: Colour = [240, 238, 230];
    s.post(white, Vec2::ZERO, &[(4.4, 1.2), (4.4, 2.3)], 8);
    for i in 0..8 {
        let p = radial(i, 8) * 3.9;
        s.post(
            white,
            p,
            &[(0.22, 2.3), (0.13, 2.7), (0.13, 5.2), (0.24, 5.5)],
            s.steps(8, 6, 4),
        );
        let q = radial(i + 1, 8) * 3.9;
        if i != 2 {
            s.beam(white, point(p, 3.2), point(q, 3.2), 0.06);
            for t in 1..s.steps(6, 3, 1) {
                let w = p.lerp(q, t as f32 / 6.);
                s.block(white, [w.x, w.y, 0.05, 0.05], 2.3, 3.2);
            }
        }
    }
    s.post(white, Vec2::ZERO, &[(4.2, 5.4), (4.2, 5.7)], 8);
    s.post(TILE, Vec2::ZERO, &[(4.9, 5.6), (2.6, 7.1), (0.9, 7.9)], 8);
    s.post(white, Vec2::ZERO, &[(0.9, 7.8), (0.8, 8.5)], 8);
    s.post(TILE, Vec2::ZERO, &[(1.2, 8.5), (0.2, 9.3), (0., 9.8)], 8);
    s.climb(
        white,
        Vec3::new(0., 1.4, 6.2),
        Vec3::new(0., 2.3, 4.4),
        1.8,
        1.,
    );
}
