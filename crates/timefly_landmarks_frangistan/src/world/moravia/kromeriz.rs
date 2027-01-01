//! The Flower Garden at Kroměříž, made on a swamp from 1665 to 1675: an eight-sided house in the middle, a
//! colonnade 244 m long, and a lot of clipped hedge. `+x` runs along the colonnade; it stands at `-z`.
use super::*;

const WALL: Colour = [240, 226, 190];
const TRIM: Colour = [252, 246, 230];
const HEDGE: Colour = [64, 100, 54];
const GRASS: Colour = [128, 160, 88];
const FAR: f32 = -126.;

pub(super) fn garden(s: &mut Site) {
    s.with_finish(Finish::Plaster, |s| {
        colonnade(s);
        rotunda(s);
    });
    beds(s);
}

fn colonnade(s: &mut Site) {
    let [mid, long] = [-7., 244.];
    s.block(FLAGS, [mid, FAR + 1., long + 2., 10.], 0., LOW);
    s.block(WALL, [mid, FAR - 3., long, 1.2], 0., 7.);
    s.block(WALL, [mid, FAR, long, 7.2], 5.8, 7.4);
    s.block(TRIM, [mid, FAR, long + 0.6, 7.8], 7.2, 7.8);
    s.taper(
        [148, 88, 68],
        [mid, FAR, long + 0.6, 7.8],
        7.8,
        10.,
        [long, 1.],
    );
    let n = s.steps(46, 46, 23);
    let step = long / n as f32;
    for (i, u) in bays(long, n).enumerate() {
        let x = mid + u;
        // An arch, then a pier with a Greek or a Roman in front of it.
        s.block(WALL, [x + 0.5 * step, FAR + 3., 1.6, 1.2], 0., 6.);
        s.block(WALL, [x, FAR + 3., step, 1.], 4.9, 6.);
        if s.near() {
            for side in [-1., 1.] {
                let q = Vec3::new(x + side * (0.5 * step - 1.2), 4.8, FAR + 3.);
                s.beam(
                    WALL,
                    q - Vec3::Y * 0.7,
                    q + Vec3::new(-side * 0.9, 0.3, 0.),
                    0.5,
                );
            }
            s.figure(TRIM, Vec2::new(x, FAR - 2.), LOW + 1., 2.2);
            s.block(TRIM, [x, FAR - 2., 0.9, 0.9], LOW, LOW + 1.);
            if i % 2 == 0 {
                s.medal(
                    TRIM,
                    Vec3::new(x + 0.5 * step, 4.6, FAR + 3.64),
                    Vec2::Y,
                    0.55,
                );
            }
        }
    }
    for x in [mid - 0.5 * long, mid + 0.5 * long] {
        s.block(WALL, [x, FAR, 6., 9.], 0., 9.);
        s.ridged([148, 88, 68], [x, FAR, 6.8, 9.8], 9., 3.);
        s.light(
            DARK,
            Vec3::new(x, LOW, FAR + 4.54),
            Vec2::Y,
            [3., 5.4],
            false,
        );
    }
}

/// Eight sides, with a dome and a lantern. Water jets out of the floor inside when guests don't expect it.
fn rotunda(s: &mut Site) {
    let o = Vec2::ZERO;
    s.placed(o, PI / 8., |s| {
        s.post(FLAGS, o, &[(19., 0.), (19., LOW)], 8);
        s.post(WALL, o, &[(14.6, 0.), (14.6, 10.)], 8);
        s.post(TRIM, o, &[(14.8, 9.4), (15.3, 10.), (15.3, 10.6)], 8);
        s.post(WALL, o, &[(9.4, 10.), (9.4, 15.)], 8);
        s.post(TRIM, o, &[(9.6, 14.4), (10., 15.), (10., 15.4)], 8);
        let dome = [(9.8, 15.4), (9., 18.4), (6.6, 21.4), (2.6, 23.4)];
        s.post([148, 88, 68], o, &dome, 8);
        s.post([148, 88, 68], o, &[(15.2, 10.6), (9.6, 13.)], 8);
        s.post(TRIM, o, &[(2., 23.), (2., 26.)], 8);
        s.post(COPPER, o, &[(2.5, 26.), (1.6, 27.6), (0.1, 30.)], 8);
    });
    for i in 0..8 {
        let v = Vec2::from_angle(TAU * i as f32 / 8.);
        let r = 14.6 * (PI / 8.).cos() + 0.04;
        let door = i % 2 == 0;
        let at = point(v * r, LOW);
        s.light(TRIM, at, v, [if door { 5. } else { 3.6 }, 8.], false);
        s.light(
            if door { DARK } else { PANE },
            at + point(v * 0.08, 0.3),
            v,
            [2.8, 6.6],
            false,
        );
        for k in [-4.4, 4.4] {
            let p = v * (r + 0.02) + v.perp() * k;
            s.square_pane(TRIM, point(p, LOW), v, [0.9, 8.6]);
        }
        let q = v * (9.4 * (PI / 8.).cos() + 0.04);
        s.light(PANE, point(q, 11.4), v, [1.8, 2.8], false);
    }
}

fn beds(s: &mut Site) {
    // Eight beds round the house, cut by paths like a cake.
    for i in 0..8 {
        let a = TAU * (i as f32 + 0.5) / 8.;
        let line: Vec<Vec2> = [(24., -0.3), (24., 0.3), (40., 0.34), (40., -0.34)]
            .map(|(r, t)| Vec2::from_angle(a + t) * r)
            .to_vec();
        s.polygon(GRASS, &line, 0., LOW);
        s.with_finish(Finish::Matte, |s| {
            for j in 0..4 {
                s.strip(HEDGE, [line[j], line[(j + 1) % 4]], [0., LOW + 0.6], 0.7);
            }
        });
        let c = [
            [214, 78, 92],
            [238, 196, 82],
            [228, 140, 178],
            [240, 238, 230],
        ][i % 4];
        let p = Vec2::from_angle(a) * 32.;
        s.post(c, p, &[(4., 0.), (4., LOW + 0.3)], s.steps(16, 12, 8));
        s.post(GRASS, p, &[(2., 0.), (2., LOW + 0.5)], 8);
        s.steep(HEDGE, p, [1., LOW, 4.], 8);
    }
    for (x, z) in [(-84., -66.), (70., -66.), (-84., 46.), (70., 46.)] {
        maze(s, Vec2::new(x, z), 17.);
    }
    // Two round ponds, and two hills shaped like strawberries that ladies could walk up.
    let n = s.steps(24, 18, 12);
    for x in [-42., 42.] {
        let p = Vec2::new(x, -84.);
        s.post(TRIM, p, &[(11., 0.), (11., LOW + 0.2)], n);
        s.post(WATER, p, &[(10.2, 0.), (10.2, LOW + 0.26)], n);
        let q = Vec2::new(x, 68.);
        s.with_finish(Finish::Matte, |s| {
            for (r, y) in [(9., 1.4), (7., 2.8), (5., 4.2), (3., 5.6)] {
                s.post(HEDGE, q, &[(r, 0.), (r, y)], n);
            }
        });
        s.post(TRIM, q, &[(0.9, 5.6), (0.9, 7.8)], 6);
        s.steep(COPPER, q, [1.4, 7.8, 9.6], 6);
    }
    let edge = [
        Vec2::new(-116., -110.),
        Vec2::new(102., -110.),
        Vec2::new(102., 84.),
        Vec2::new(-116., 84.),
    ];
    s.with_finish(Finish::Matte, |s| {
        for i in 0..4 {
            s.strip(HEDGE, [edge[i], edge[(i + 1) % 4]], [0., 5.], 1.6);
        }
    });
}

fn maze(s: &mut Site, p: Vec2, half: f32) {
    s.block(SAND, [p.x, p.y, 2. * half, 2. * half], 0., LOW);
    s.with_finish(Finish::Matte, |s| {
        let mut r = half - 0.6;
        let mut k = 0;
        while r > 2.5 {
            let c = [
                Vec2::new(-r, -r),
                Vec2::new(r, -r),
                Vec2::new(r, r),
                Vec2::new(-r, r),
            ];
            for i in 0..4 {
                let [a, b] = [p + c[i], p + c[(i + 1) % 4]];
                // One gap in every square, never next to the last.
                let b = if i == k % 4 { a.lerp(b, 0.84) } else { b };
                s.strip(HEDGE, [a, b], [0., LOW + 1.7], 0.9);
            }
            r -= 3.6;
            k += 1;
        }
        s.steep(HEDGE, p, [1.2, LOW, 5.], 8);
    });
}
