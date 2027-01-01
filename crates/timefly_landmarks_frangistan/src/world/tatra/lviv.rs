//! The Dormition Church in Lviv and the tower a wine merchant paid for: Kostiantyn Korniakt's, of 1571 to
//! 1578, which got its fourth floor and its cap after a fire in 1695. `+x` is east-north-east.
use super::*;

const STONE: Colour = [170, 160, 140];
const PALE: Colour = [206, 196, 174];
const TOWER: Vec2 = Vec2::new(12.4, -8.6);

pub(super) fn church(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(FLAGS, [0., 1., 50., 40.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        tower(s, phase == "now");
        if phase != "tower" {
            nave(s);
        }
        // The small chapel beside the tower has three caps in a row.
        s.block(STONE, [-1., -6.4, 11., 5.4], 0., 8.6);
        for u in [-4.6, -1., 2.6] {
            let p = Vec2::new(u, -6.4);
            s.post(PALE, p, &[(1.4, 8.6), (1.4, 10.4)], 8);
            let cap = [
                (1.7, 10.4),
                (1.6, 11.4),
                (0.6, 12.6),
                (0.5, 13.4),
                (0.7, 13.6),
                (0.1, 15.),
            ];
            s.post(COPPER, p, &cap, 8);
        }
        s.light(
            OAK,
            Vec3::new(-1., LOW, -9.14),
            Vec2::NEG_Y,
            [1.6, 3.],
            false,
        );
    });
}

fn nave(s: &mut Site) {
    let [z, w] = [4.8, 15.6];
    let [lo, hi] = [-18.4, 13.];
    let x = 0.5 * (lo + hi);
    s.block(STONE, [x, z, hi - lo, w], 0., 15.4);
    s.post(STONE, Vec2::new(hi, z), &[(6., 0.), (6., 13.)], 12);
    s.post(
        COPPER,
        Vec2::new(hi, z),
        &[(6.5, 13.), (3.4, 16.), (0.1, 17.4)],
        12,
    );
    s.block(PALE, [x, z, hi - lo + 0.8, w + 0.8], 14.4, 15.4);
    s.taper(
        COPPER,
        [x, z, hi - lo + 1., w + 1.],
        15.4,
        19.,
        [hi - lo - 6., 1.],
    );
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for u in bays(hi - lo - 1., 6) {
            // Flat pillars with a round arch between each two.
            let at = Vec2::new(x + u, z + side * (0.5 * w + 0.05));
            s.light(PALE, point(at, 5.), v, [3.2, 7.4], false);
            s.light(PANE, point(at + v * 0.06, 5.6), v, [2., 6.2], false);
            s.block(PALE, [at.x + 2.6, at.y, 0.8, 0.5], 0., 14.4);
        }
    }
    for (u, r, up) in [(-12.4, 2.6, 0.), (-2., 3.6, 3.), (8.4, 2.6, 0.)] {
        let p = Vec2::new(u, z);
        let y = 17. + up;
        s.post(PALE, p, &[(r, 16.), (r, y + 3.6)], 8);
        for k in 0..8 {
            let out = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (k as f32 + 0.5));
            s.light(
                PANE,
                point(p + out * (0.93 * r), y + 0.6),
                out,
                [0.8, 2.4],
                false,
            );
        }
        let cap = [
            (1.12, 0.),
            (1.1, 0.5),
            (0.7, 1.1),
            (0.3, 1.4),
            (0.26, 2.),
            (0.38, 2.2),
            (0.03, 3.),
        ];
        s.post(COPPER, p, &cap.map(|(a, b)| (a * r, y + 3.6 + b * r)), 8);
        cross(s, p, y + 3.4 + 3. * r, 1.8);
    }
    let v = Vec2::NEG_X;
    s.light(PALE, Vec3::new(lo - 0.05, LOW, z), v, [3.6, 5.4], false);
    s.light(OAK, Vec3::new(lo - 0.12, LOW, z), v, [2.4, 4.4], false);
}

/// Each floor is narrower than the one below, with three arches on every side.
fn tower(s: &mut Site, new: bool) {
    let p = TOWER;
    let floors: &[[f32; 3]] = if new {
        &[
            [12., 0., 13.],
            [11.2, 13., 26.],
            [10.4, 26., 38.],
            [9.6, 38., 49.],
        ]
    } else {
        &[[12., 0., 13.], [11.2, 13., 26.], [10.4, 26., 38.]]
    };
    for &[w, lo, hi] in floors {
        s.block(STONE, [p.x, p.y, w, w], lo, hi);
        s.block(PALE, [p.x, p.y, w + 1., w + 1.], hi - 0.9, hi);
        for v in SIDES {
            for u in [-1., 0., 1.] {
                let at = p + v * (0.5 * w + 0.05) + v.perp() * u * 0.3 * w;
                s.light(PALE, point(at, lo + 2.), v, [2.4, hi - lo - 4.], false);
                if lo > 0. {
                    let c = if hi > 30. { DARK } else { PANE };
                    s.light(c, point(at + v * 0.06, lo + 3.), v, [1.4, 6.], false);
                }
            }
            for u in [-0.46, -0.15, 0.15, 0.46] {
                let q = p + v * 0.5 * w + v.perp() * u * w;
                s.block(PALE, [q.x, q.y, 0.7, 0.7], lo, hi - 0.9);
            }
        }
    }
    s.light(
        OAK,
        point(p + Vec2::NEG_Y * 6.12, LOW),
        Vec2::NEG_Y,
        [2.2, 3.6],
        false,
    );
    if !new {
        s.taper(COPPER, [p.x, p.y, 11.4, 11.4], 38., 45., [0.4, 0.4]);
        cross(s, p, 44.8, 2.);
        return;
    }
    let cap = [
        (6.4, 49.),
        (5.9, 51.4),
        (3., 53.6),
        (2.2, 54.2),
        (2.2, 57.),
        (2.8, 57.4),
        (2., 59.2),
        (0.7, 60.4),
        (0.1, 63.),
    ];
    s.post(COPPER, p, &cap, 8);
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        let q = p + 4.2 * Vec2::new(x, z);
        s.post(PALE, q, &[(0.5, 49.), (0.5, 51.)], 6);
        s.steep(COPPER, q, [0.8, 51., 55.], 6);
    }
    cross(s, p, 62.8, 2.2);
}
