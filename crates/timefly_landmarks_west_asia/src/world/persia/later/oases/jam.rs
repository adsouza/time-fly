//! The minaret of Jam, 1194: 65 m of brick lace and one band of turquoise letters, alone where two
//! rivers meet at the bottom of a gorge in Afghanistan. The city that stood round it, the summer
//! capital of the Ghurids, was gone within thirty years.
use super::*;

pub(super) fn minaret(s: &mut Site) {
    let city = s.phase == Some("city");
    s.taper([150, 138, 116], [0., 0., 44., 40.], 0., 1.4, [38., 34.]);
    s.with_finish(Finish::Brick, |s| {
        let p = Vec2::ZERO;
        let n = s.steps(28, 16, 8);
        s.post(FIRED, p, &[(5., 1.), (4.7, 7.)], 8);
        banded(s, [BUFF, FIRED], p, [(4.4, 7.), (3.4, 36.)], 9, n);
        // Diamonds of raised brick up the first shaft.
        if s.full() {
            for i in 0..8 {
                let out = radial(i, 8);
                for k in 0..5 {
                    let y = 9.4 + 5.2 * k as f32;
                    let r = 4.4 - 0.0345 * (y - 7.) + 0.02;
                    let line = [[0., -1.9], [1.1, 0.], [0., 1.9], [-1.1, 0.]].map(Vec2::from);
                    s.relief([208, 180, 138], point(out * r, y), out, &line, 0.14);
                }
            }
        }
        s.post(TURQUOISE, p, &[(3.6, 33.), (3.54, 35.)], n);
        balcony(s, 36., 3.4);
        banded(s, [BUFF, FIRED], p, [(2.6, 38.), (2.1, 51.)], 4, n);
        s.post([206, 178, 136], p, &[(2.3, 47.6), (2.26, 48.6)], n);
        balcony(s, 51., 2.1);
        s.post(BUFF, p, &[(1.7, 53.), (1.5, 58.)], n);
        for i in 0..s.steps(6, 6, 0) {
            s.post(BUFF, radial(i, 6) * 1.25, &[(0.32, 58.), (0.3, 62.)], 5);
        }
        s.post(NIGHT, p, &[(0.8, 58.), (0.8, 62.)], 6);
        if city {
            s.post(BUFF, p, &[(1.8, 62.), (1.6, 63.), (0., 65.4)], n);
        } else {
            s.post(WORN, p, &[(1.7, 62.), (1., 62.9), (0., 63.4)], n);
        }
    });
    if city {
        // Walls and houses of mud close about its foot.
        for (i, [x, z, l, w]) in [
            [-14.5, -10., 8., 9.],
            [-15., 4., 8., 8.],
            [13.6, -11., 9., 8.],
            [15., 6., 7., 11.],
            [0., -13.4, 9., 6.],
        ]
        .into_iter()
        .enumerate()
        {
            let h = 4.6 + 2. * spread(i * 7);
            s.block(ADOBE, [x, z, l, w], 1., h);
            s.block(NIGHT, [x, z + 0.5 * w, 1.2, 0.2], 1.4, 3.3);
            s.block(TIMBER, [x, z, l + 0.4, w + 0.4], h, h + 0.2);
        }
        return;
    }
    // Baskets of stones, put there to keep the river off.
    for (i, x) in [-15., -9., -3., 3., 9., 15.].into_iter().enumerate() {
        s.block(RUBBLE, [x, 15.4, 5.6, 2.], 0., 2.4 + 0.3 * spread(i * 3));
    }
    for i in 0..s.steps(9, 6, 3) {
        let q = Vec2::new(30. * (spread(i * 5) - 0.5), -9. - 6. * spread(i * 3));
        s.tree(q, 1.3, 3. + 1.6 * spread(i));
    }
}

/// A gallery on a flare of little arches; its floor of wood is gone.
fn balcony(s: &mut Site, y: f32, r: f32) {
    let n = s.steps(24, 14, 8);
    let line = [
        (r, y - 0.4),
        (r + 0.5, y + 0.6),
        (r + 1., y + 1.4),
        (r + 1., y + 2.),
    ];
    s.post([206, 178, 136], Vec2::ZERO, &line, n);
}
