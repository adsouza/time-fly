//! The Great Temple of Thanjavur, a tower of granite 60 m high in a walled court. `+x` runs down
//! the court toward its two gates, a little north of east.
use super::*;

/// The middle of the tower, and its foot. The walls inside are left out.
const TOWER: Vec2 = Vec2::new(-100.6, 1.4);
/// The court's walk: its middle, length and width.
const WALK: [f32; 4] = [-40.4, 0., 243., 121.];

pub(super) fn court(s: &mut Site) {
    let c = GRANITE;
    let later = s.phase == Some("later");
    cloister(s);
    great_tower(s);
    // The long hall and the wide porch before the tower.
    s.block(c, [-61.4, 1.4, 48., 19.], 0., 4.2);
    s.block(c, [-61.4, 1.4, 46., 17.6], 4.2, 9.6);
    s.block(c, [-61.4, 1.4, 48.6, 19.6], 9.4, 10.6);
    s.pillared(c, [-31., 1.4, 14., 26.], [4.2, 9.6], [4, 7]);
    for side in [-1., 1.] {
        let foot = Vec3::new(-31., 0., 1.4 + side * 20.4);
        let head = Vec3::new(-31., 4.2, 1.4 + side * 13.);
        s.climb(c, foot, head, 6., 0.);
    }
    let foot = Vec3::new(-16., 0., 1.4);
    s.climb(c, foot, Vec3::new(-24., 4.2, 1.4), 8., 0.);
    s.bull(DOLERITE, Vec2::new(18.8, 0.), Vec2::NEG_X, 1.6, 3.6);
    if later {
        s.pillared(c, [18.8, 0., 13., 12.2], [1.6, 7.6], [4, 4]);
        annexes(s);
    } else {
        s.block(c, [18.8, 0., 12., 9.], 0., 1.6);
    }
    s.gate_tower([c, STUCCO], Vec2::new(79.4, 0.), [16., 30.], [8.6, 24.], 3);
    s.gate_tower([c, STUCCO], Vec2::new(148., 0.), [14., 27.], [9., 30.], 5);
}

const DOLERITE: Colour = [72, 70, 70];

fn cloister(s: &mut Site) {
    let c = GRANITE;
    let [x, z, l, w] = WALK;
    let gate = 30.;
    for side in [-1., 1.] {
        let v = z + side * 0.5 * (w - 1.4);
        s.block(c, [x, v, l, 1.4], 0., 7.);
        let v = z + side * 0.5 * (w - 9.4);
        s.pillared(c, [x, v, l - 18., 6.], [0.9, 5.6], [36, 2]);
        let part = 0.5 * (w - gate);
        let v = z + side * 0.5 * (gate + part);
        s.block(c, [x + 0.5 * (l - 1.4), v, 1.4, part], 0., 7.);
        s.pillared(
            c,
            [x + 0.5 * l - 4.7, v - side * 3.6, 6., part - 9.],
            [0.9, 5.6],
            [2, 7],
        );
    }
    s.block(c, [x - 0.5 * (l - 1.4), z, 1.4, w], 0., 7.);
    let at = [x - 0.5 * l + 4.7, z, 6., w - 3.];
    s.pillared(c, at, [0.9, 5.6], [2, 18]);
    // Small bulls sit in a row along the wall.
    for i in 0..s.steps(40, 20, 0) {
        let u = x + (l - 4.) * ((i as f32 + 0.5) / s.steps(40, 20, 1) as f32 - 0.5);
        for side in [-1., 1.] {
            let v = z + side * 0.5 * (w - 1.4);
            s.taper(c, [u, v, 1.5, 0.9], 7., 7.9, [0.9, 0.4]);
        }
    }
}

/// Two storeys of upright wall and thirteen that draw in, under one great domed stone.
fn great_tower(s: &mut Site) {
    let c = GRANITE;
    let p = TOWER;
    s.block(c, [p.x, p.y, 30.2, 30.2], 0., 4.2);
    if s.near() {
        s.block(c, [p.x, p.y, 31., 31.], 0., 1.2);
        s.block(c, [p.x, p.y, 31., 31.], 3.2, 4.);
    }
    s.block(c, [p.x, p.y, 26., 26.], 4.2, 16.);
    s.block(c, [p.x, p.y, 27., 27.], 9.4, 10.4);
    s.block(c, [p.x, p.y, 27., 27.], 15.2, 16.4);
    if s.near() {
        for y in [4.6, 10.8] {
            for k in 0..4 {
                let out = radial(k, 4);
                for i in [-1.5, -0.5, 0.5, 1.5] {
                    let q = p + out * 13.05 + out.perp() * i * 6.4;
                    let size = [out.x.abs() * 1. + 0.5, out.y.abs() + 0.5].map(|v: f32| v.max(0.5));
                    for side in [-1.4, 1.4] {
                        let r = q + out.perp() * side;
                        s.block(c, [r.x, r.y, size[0], size[1]], y, y + 4.2);
                    }
                    s.block(SHADE, [q.x, q.y, 1.6, 1.6].map(|v| v), y + 0.2, y + 3.4);
                }
            }
        }
    }
    let n = 13;
    let (lo, hi) = (16.4, 50.);
    let step = (hi - lo) / n as f32;
    for i in 0..n {
        let k = |j: usize| 25. - 17.4 * j as f32 / n as f32;
        let (w0, w1) = (k(i), k(i + 1));
        let y = lo + step * i as f32;
        s.taper(c, [p.x, p.y, w0, w0], y, y + 0.6 * step, [w0 - 0.7; 2]);
        s.block(c, [p.x, p.y, w1, w1], y + 0.6 * step, y + step);
        if s.near() {
            s.little_shrines(c, p, [w0 - 0.3; 2], [y + 0.6 * step, 0.5 * step]);
            for m in 0..4 {
                // A horseshoe arch in the middle of every face.
                let q = p + radial(m, 4) * 0.5 * w1;
                s.block(c, [q.x, q.y, 0.2 * w0, 0.2 * w0], y + 0.2 * step, y + step);
            }
        }
    }
    s.block(c, [p.x, p.y, 7.8, 7.8], hi, hi + 1.2);
    for (x, z) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
        s.bull(c, p + Vec2::new(x, z) * 3., Vec2::new(x, 0.), hi + 1.2, 1.1);
    }
    let dome = [
        (2.5, hi + 1.2),
        (2.5, hi + 2.6),
        (4., hi + 3.2),
        (4., hi + 4.6),
        (2.6, hi + 6.4),
        (0.5, hi + 7.2),
    ];
    s.post(c, p, &dome, s.steps(16, 8, 8));
    let pot = [
        (0.5, hi + 7.),
        (0.9, hi + 8.),
        (0.5, hi + 9.),
        (0.25, hi + 9.6),
        (0., hi + 11.),
    ];
    s.post(GILT, p, &pot, s.steps(12, 8, 5));
}

/// The shrines that the Nayak and Maratha rulers added about the court.
fn annexes(s: &mut Site) {
    let c = GRANITE;
    // The goddess's temple, its hall toward the south.
    s.block(c, [2., -29., 15., 15.], 0., 5.4);
    s.storeyed_tower(STUCCO, Vec2::new(2., -31.), [9., 9.], [5.4, 14.], 3);
    s.pillared(c, [2., -15.4, 17., 12.], [1.3, 5.6], [5, 4]);
    // Murugan's, carved as finely as a jewel box.
    s.block(c, [-122., -42., 12., 11.], 0., 6.);
    s.storeyed_tower(c, Vec2::new(-124., -42.), [8.4, 8.4], [6., 17.], 4);
    s.pillared(c, [-109., -42., 14., 9.], [1.6, 5.8], [4, 3]);
    s.block(c, [-136.5, -16., 7., 8.], 0., 4.4);
    s.storeyed_tower(STUCCO, Vec2::new(-136.5, -16.), [6., 6.], [4.4, 10.], 2);
    s.block(c, [-137., 27., 9., 9.], 0., 4.8);
    s.storeyed_tower(STUCCO, Vec2::new(-137., 27.), [7., 7.], [4.8, 11.4], 2);
    s.pillared(c, [50.7, -39., 10., 16.], [1.2, 5.4], [3, 5]);
}
