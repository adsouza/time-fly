//! The Residence of the Metropolitans in Chernivtsi, 1864 to 1882: three red brick palaces round a yard, with
//! tiled roofs like a woven carpet. `+x` is south-east, out of the gate. Josef Hlávka drew it.
use super::*;

const BRICK: Colour = [172, 84, 62];
const PALE: Colour = [218, 198, 160];
/// The roof tiles, laid in zigzags of four colours.
const TILING: [Colour; 4] = [[150, 64, 50], [78, 110, 78], [206, 168, 92], [92, 60, 52]];

pub(super) fn residence(s: &mut Site) {
    s.block(GRASS, [0., 4., 146., 172.], 0., LOW);
    s.block(FLAGS, [17., -19., 100., 9.], 0., LOW + 0.06);
    s.block(FLAGS, [-20., -19., 10., 74.], 0., LOW + 0.05);
    s.with_finish(Finish::Brick, |s| {
        palace(s);
        seminary(s);
        monastery(s);
        gate(s);
    });
    for (i, (x, z)) in [
        (0., -36.),
        (24., -38.),
        (48., -36.),
        (0., 0.),
        (22., 2.),
        (50., 2.),
    ]
    .into_iter()
    .enumerate()
    {
        tree(s, Vec2::new(x, z), 9. + (i % 3) as f32, i % 2);
    }
}

/// Brick with pale bands, a row of teeth, and round-headed windows in pairs of floors.
fn walls(s: &mut Site, at: [f32; 4], top: f32) {
    s.block(BRICK, at, 0., top);
    let [x, z, l, w] = at;
    for y in [1.4, 0.5 * top, top - 0.7] {
        s.block(PALE, [x, z, l + 0.3, w + 0.3], y, y + 0.35);
    }
    if !s.near() {
        return;
    }
    let o = Vec2::new(x, z);
    for v in SIDES {
        let [far, long] = if v.x == 0. { [w, l] } else { [l, w] };
        for u in bays(long - 1.6, (long / 4.2).round().max(1.) as usize) {
            for y in [2.2, 0.5 * top + 0.9] {
                let at = o + v * (0.5 * far + 0.05) + v.perp() * u;
                let high = 0.5 * top - 2.6;
                s.light(PALE, point(at, y), v, [2., high + 0.4], false);
                s.light(PANE, point(at + v * 0.06, y + 0.1), v, [1.3, high], false);
            }
        }
    }
}

/// The roof in thin slices, each of the next colour.
fn carpet(s: &mut Site, [x, z, l, w]: [f32; 4], [lo, hi]: [f32; 2]) {
    let short = l.min(w);
    let end = [l - short + 0.3, w - short + 0.3];
    let n = s.steps(8, 8, 4);
    for i in 0..n {
        let at = |t: f32| [l + (end[0] - l) * t, w + (end[1] - w) * t];
        let [a, b] = [i as f32 / n as f32, (i + 1) as f32 / n as f32];
        let y = |t: f32| lo + (hi - lo) * t;
        let foot = at(a);
        s.taper(TILING[i % 4], [x, z, foot[0], foot[1]], y(a), y(b), at(b));
    }
}

fn house(s: &mut Site, at: [f32; 4], top: f32, rise: f32) {
    walls(s, at, top);
    carpet(
        s,
        [at[0], at[1], at[2] + 1.2, at[3] + 1.2],
        [top, top + rise],
    );
}

/// The Metropolitan's own house stands across the end of the yard.
fn palace(s: &mut Site) {
    house(s, [-47.5, -19.5, 23., 77.], 13., 9.);
    house(s, [-42., -66., 54., 16.], 14., 9.);
    house(s, [-42.5, 27., 53., 16.], 14., 9.);
    house(s, [-34., -18., 18., 16.], 16., 10.);
    let v = Vec2::X;
    s.light(PALE, Vec3::new(-24.95, LOW, -18.), v, [6., 8.4], true);
    s.light(OAK, Vec3::new(-24.88, LOW, -18.), v, [4.4, 7.], true);
    // Slim turrets stand at the corners, and the chapel's round end looks north-east.
    for z in [-26., -10.] {
        turret(s, Vec2::new(-25., z), 21.);
    }
    let p = Vec2::new(-43., -75.);
    s.post(BRICK, p, &[(6., 0.), (6., 12.)], 8);
    s.post(TILING[1], p, &[(6.6, 12.), (0.2, 18.)], 8);
}

fn turret(s: &mut Site, p: Vec2, top: f32) {
    s.post(BRICK, p, &[(1.3, 0.), (1.3, top)], 8);
    s.post(PALE, p, &[(1.6, top - 1.), (1.6, top)], 8);
    s.steep(TILING[1], p, [1.8, top, top + 5.4], 8);
}

/// The priests' school closes its own small court. Its church has a dome and two bell towers.
fn seminary(s: &mut Site) {
    for at in [
        [15., 27.5, 24., 17.],
        [58., 27.5, 22., 17.],
        [10.5, 53., 15., 34.],
        [62., 53., 14., 34.],
        [36., 74., 66., 22.],
    ] {
        house(s, at, 12.5, 7.6);
    }
    s.block(BRICK, [36.5, 28., 17., 26.], 0., 17.);
    s.post(BRICK, Vec2::new(36.5, 41.), &[(6.4, 0.), (6.4, 14.)], 10);
    s.post(
        TILING[0],
        Vec2::new(36.5, 41.),
        &[(7., 14.), (0.2, 20.)],
        10,
    );
    s.block(PALE, [36.5, 28., 17.6, 26.6], 16.2, 17.);
    carpet(s, [36.5, 28., 18., 27.], [17., 23.]);
    dome(s, Vec2::new(36.5, 30.), 5., 21., 7.);
    for x in [29.4, 43.6] {
        dome(s, Vec2::new(x, 16.6), 2.3, 0., 22.);
    }
    let v = Vec2::NEG_Y;
    s.light(PALE, Vec3::new(36.5, LOW, 14.9), v, [5., 7.4], false);
    s.light(OAK, Vec3::new(36.5, LOW, 14.8), v, [3.6, 6.], false);
    s.medal(PALE, Vec3::new(36.5, 12., 14.9), v, 2.);
    s.medal(PANE, Vec3::new(36.5, 12., 14.84), v, 1.6);
}

/// A drum with windows and a round cap.
fn dome(s: &mut Site, p: Vec2, r: f32, lo: f32, high: f32) {
    let top = lo + high;
    s.post(BRICK, p, &[(r, lo), (r, top)], 12);
    s.post(PALE, p, &[(1.1 * r, top - 0.7), (1.1 * r, top)], 12);
    for k in 0..6 {
        let out = Vec2::from_angle(std::f32::consts::FRAC_PI_3 * k as f32);
        s.light(
            PANE,
            point(p + out * (0.99 * r), top - 4.8),
            out,
            [0.4 * r, 3.6],
            false,
        );
    }
    let cap = [
        (1.15, 0.),
        (1.1, 0.4),
        (0.84, 0.9),
        (0.4, 1.3),
        (0.2, 1.45),
        (0.2, 1.8),
        (0.04, 2.1),
    ];
    s.post(TILING[1], p, &cap.map(|(a, b)| (a * r, top + b * r)), 12);
    cross(s, p, top + 2. * r, 2.);
}

/// The third side has the clock tower. Stars of David on it thank the city's Jewish people, who helped to pay.
fn monastery(s: &mut Site) {
    house(s, [36., -66., 66., 13.], 11.5, 7.);
    for x in [9.5, 62.5] {
        house(s, [x, -67., 14., 20.], 12.5, 8.);
    }
    let p = Vec2::new(36., -61.);
    s.block(BRICK, [p.x, p.y, 7.4, 7.4], 0., 26.);
    for y in [12., 18.4, 25.2] {
        s.block(PALE, [p.x, p.y, 8., 8.], y, y + 0.8);
    }
    for v in SIDES {
        let at = p + v * 3.75;
        s.medal(PALE, point(at, 22.2), v, 2.2);
        s.medal([240, 236, 222], point(at + v * 0.05, 22.2), v, 1.8);
        for (a, b) in [([0., 0.], [0., 1.5]), ([0., 0.], [0.9, 0.4])] {
            let on = |q: [f32; 2]| point(at + v * 0.14 + v.perp() * q[0], 22.2 + q[1]);
            s.beam(DARK, on(a), on(b), 0.16);
        }
        s.light(PANE, point(at, 13.6), v, [1.8, 4.], false);
        star(s, point(at + v * 0.12, 16.2 + 3.), v, 0.7);
    }
    s.light(
        DARK,
        point(p + Vec2::Y * 3.76, LOW),
        Vec2::Y,
        [3.6, 5.6],
        false,
    );
    s.taper(TILING[0], [p.x, p.y, 8.6, 8.6], 26., 34., [0.4, 0.4]);
    s.post(GOLD, p, &[(0.1, 33.6), (0.4, 34.2), (0.1, 34.8)], 6);
}

fn star(s: &mut Site, at: Vec3, out: Vec2, r: f32) {
    if !s.near() {
        return;
    }
    let on = |k: usize| {
        let a = std::f32::consts::FRAC_PI_3 * k as f32 + std::f32::consts::FRAC_PI_2;
        at + point(out.perp() * r * a.cos(), r * a.sin())
    };
    for k in 0..6 {
        s.beam(GOLD, on(k), on((k + 2) % 6), 0.1);
    }
}

fn gate(s: &mut Site) {
    let x = 69.;
    for z in [-24., -14.] {
        s.block(BRICK, [x, z, 3., 3.], 0., 7.);
        s.taper(TILING[1], [x, z, 3.8, 3.8], 7., 10., [0.2, 0.2]);
    }
    for (a, b) in [(-57., -25.6), (-12.4, 18.)] {
        s.block(PALE, [x, 0.5 * (a + b), 0.8, b - a], 0., LOW + 0.9);
        let n = s.steps(((b - a) / 0.9) as usize, 12, 4);
        for u in bays(b - a, n) {
            s.block(DARK, [x, 0.5 * (a + b) + u, 0.09, 0.09], LOW, LOW + 3.);
        }
        s.block(DARK, [x, 0.5 * (a + b), 0.12, b - a], LOW + 2.6, LOW + 2.72);
    }
}
