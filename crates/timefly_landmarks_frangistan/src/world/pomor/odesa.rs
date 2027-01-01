//! The opera of Odesa: first a white temple that looked at the sea, and after it burned, a horseshoe of
//! arches and columns under a green lid. `+z` is towards the front, round and full of doors.
use super::*;

const IVORY: Colour = [234, 218, 184];
const PATINA: Colour = [116, 146, 128];

pub(super) fn opera(s: &mut Site) {
    s.block(FLAGS, [0., 0., 104., 104.], 0., 0.62);
    if s.phase == Some("temple") {
        temple(s);
    } else {
        horseshoe(s);
    }
    for (i, p) in [(-46., -40.), (-46., 40.), (46., 40.), (-46., 0.), (46., 8.)]
        .into_iter()
        .enumerate()
    {
        tree(s, Vec2::from(p), 7., i);
    }
}

fn temple(s: &mut Site) {
    s.block(WHITE, [0., 4., 26., 44.], 0., 12.);
    s.gabled(LEAD, [0., 0., 28., 54.], [12.9, 18.]);
    s.block(WHITE, [0., 0., 27.4, 53.4], 12., 13.);
    s.stairs([0., -26., 28., 7.], 0., 1.6);
    for x in bays(26., 8) {
        s.order_column(
            WHITE,
            super::greek::order::Order::Ionic,
            Vec2::new(x, -24.6),
            1.6,
            [0.95, 10.4],
            1.,
        );
    }
    for v in [Vec2::X, Vec2::NEG_X] {
        for t in bays(42., 9) {
            for y in [2., 7.6] {
                s.square_pane(
                    PANE,
                    point(Vec2::new(0., 4.) + 13. * v + t * v.perp(), y),
                    v,
                    [1.4, 2.6],
                );
            }
        }
    }
    for x in [-6., 0., 6.] {
        s.square_pane(OAK, Vec3::new(x, 1.6, -18.02), Vec2::NEG_Y, [2., 4.6]);
    }
}

fn horseshoe(s: &mut Site) {
    // The stage in the north, high and square, and the round house for the audience in the south.
    let c = Vec2::new(-3., 6.);
    let front = |r: f32, k: usize| -> Vec<Vec2> {
        let mut line: Vec<_> = (0..=k)
            .map(|i| {
                c + r
                    * Vec2::from_angle(std::f32::consts::PI * i as f32 / k as f32)
                    * Vec2::new(1., 0.92)
            })
            .collect();
        line.push(c + Vec2::new(-r, -20.));
        line.push(c + Vec2::new(r, -20.));
        line
    };
    let k = s.steps(24, 14, 8);
    s.polygon(IVORY, &front(27., k), 0., 8.);
    s.polygon(WHITE, &front(27.7, k), 7.8, 8.8);
    s.polygon(IVORY, &front(26., k), 8.7, 16.);
    s.polygon(WHITE, &front(27., k), 15.8, 17.);
    s.polygon(IVORY, &front(20., k), 16.9, 23.);
    s.polygon(WHITE, &front(20.8, k), 22.8, 23.8);
    s.post(
        PATINA,
        c,
        &[(20., 23.7), (15., 28.), (6., 31.4), (0., 32.4)],
        k,
    );
    for i in 0..15 {
        let v = Vec2::from_angle(std::f32::consts::PI * (i as f32 + 0.5) / 15.);
        let v = Vec2::new(v.x, 0.92 * v.y);
        let out = v.normalize();
        s.light(DARK, point(c + 26.9 * v, LOW), out, [3.4, 6.], false);
        s.light(PANE, point(c + 25.95 * v, 9.6), out, [2.8, 5.], false);
        s.light(PANE, point(c + 19.95 * v, 18.), out, [1.8, 3.6], false);
        let w = Vec2::from_angle(std::f32::consts::PI * i as f32 / 15.) * Vec2::new(1., 0.92);
        for t in [-0.02, 0.02] {
            let w = Vec2::from_angle(t).rotate(w);
            s.post(WHITE, c + 26.6 * w, &[(0.5, 8.8), (0.42, 15.8)], 8);
        }
        if s.near() {
            // Somebody in stone on every pillar.
            s.figure(STONE, c + 26.2 * w, 17., 2.4);
        }
    }
    s.block(IVORY, [-1., -30., 34., 32.], 0., 26.);
    s.block(WHITE, [-1., -30., 35., 33.], 25.4, 26.4);
    s.taper(PATINA, [-1., -30., 35., 33.], 26.3, 33., [16., 14.]);
    for [x, z, l, w] in [
        [-32., -16., 16., 24.],
        [32., -14., 14., 24.],
        [-22., -40., 16., 12.],
        [30., -40., 26., 12.],
    ] {
        s.block(IVORY, [x, z, l, w], 0., 15.);
        s.block(WHITE, [x, z, l + 0.8, w + 0.8], 14.4, 15.4);
        s.taper(
            PATINA,
            [x, z, l + 0.4, w + 0.4],
            15.3,
            18.4,
            [0.5 * l, 0.5 * w],
        );
        for v in SIDES {
            let (half, long) = if v.x != 0. {
                (0.5 * l, w)
            } else {
                (0.5 * w, l)
            };
            for t in bays(long, 4) {
                for y in [1.6, 8.8] {
                    s.light(
                        PANE,
                        point(Vec2::new(x, z) + half * v + t * v.perp(), y),
                        v,
                        [1.6, 4.],
                        false,
                    );
                }
            }
        }
    }
    // The great door in the middle, with a chariot on top. The panthers don't stop for anybody.
    let d = Vec2::new(c.x, c.y + 26.);
    s.block(IVORY, [d.x, d.y, 13., 6.], 0., 19.);
    s.gabled(WHITE, [d.x, d.y, 6.6, 13.4], [18.9, 19.1]);
    s.block(WHITE, [d.x, d.y, 14., 7.], 18.4, 19.4);
    s.light(
        DARK,
        Vec3::new(d.x, LOW, d.y + 3.02),
        Vec2::Y,
        [5.4, 8.],
        false,
    );
    s.light(
        PANE,
        Vec3::new(d.x, 10., d.y + 3.02),
        Vec2::Y,
        [5., 6.6],
        false,
    );
    for x in [-5.4, -3.8, 3.8, 5.4] {
        s.post(WHITE, d + Vec2::new(x, 3.3), &[(0.6, 9.), (0.5, 18.4)], 8);
    }
    s.figure(STONE, d, 20.6, 3.2);
    s.block(STONE, [d.x, d.y, 2., 2.4], 19.3, 20.8);
    for x in [-2.4, -0.8, 0.8, 2.4] {
        s.beam(
            STONE,
            Vec3::new(d.x + x, 20.6, d.y + 0.6),
            Vec3::new(d.x + 1.2 * x, 20.8, d.y + 3.),
            0.7,
        );
    }
}
