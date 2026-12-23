//! Zili village near Kaiping: rice, ponds, and concrete towers that men paid for with money from
//! America, against floods and bandits. `+x` is east.
use super::*;

const CONCRETE: Colour = [176, 170, 156];
const PLASTER: Colour = [196, 186, 162];
const BRICK: Colour = [148, 138, 124];
const RUST: Colour = [96, 84, 74];
const HALF: Vec2 = Vec2::new(80., 78.);

/// A tower: `[x, z, width, depth]`, its floors, the year it was there, and its crown.
type Tower = ([f32; 4], usize, i32, Crown);

#[derive(Clone, Copy, PartialEq)]
enum Crown {
    /// A gallery of columns and a little temple on the roof.
    Temple,
    /// A round-headed gable over a gallery.
    Shell,
    /// Turrets at the corners.
    Turrets,
}

const TOWERS: [Tower; 10] = [
    ([31., 30., 10.6, 10.6], 5, 1925, Crown::Temple),
    ([-25., 2., 9.4, 9.4], 5, 1921, Crown::Shell),
    ([-58., -1., 8.4, 8.4], 4, 1917, Crown::Turrets),
    ([65., -4., 8.4, 8.4], 4, 1924, Crown::Turrets),
    ([52., 33., 9., 9.], 4, 1924, Crown::Shell),
    ([38., -1., 8., 8.], 4, 1929, Crown::Shell),
    ([-57., -51., 9., 9.], 4, 1922, Crown::Turrets),
    ([-52., -62., 8., 8.], 3, 1926, Crown::Shell),
    ([21., 51., 11., 8.], 3, 1930, Crown::Temple),
    ([-24., 70., 10., 8.], 3, 1935, Crown::Shell),
];

pub(super) fn village(s: &mut Site) {
    let year = if s.phase == Some("begun") { 1925 } else { 1950 };
    s.block(PADDY, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    // Banks between the fields, and a path from tower to tower.
    for i in 0..5 {
        let u = 32. * i as f32 - 64.;
        s.block(
            [132, 122, 84],
            [u, 0., 0.9, 2. * HALF.y - 4.],
            0.,
            LOW + 0.3,
        );
        s.block(
            [132, 122, 84],
            [0., u, 2. * HALF.x - 4., 0.9],
            0.,
            LOW + 0.3,
        );
    }
    s.block(YARD, [4., 14., 124., 3.], 0., LOW + 0.36);
    s.block(YARD, [-50., -24., 3., 78.], 0., LOW + 0.36);
    let pond = [
        [-18., 26.],
        [0., 20.],
        [16., 27.],
        [14., 42.],
        [-4., 40.],
        [-15., 38.],
    ];
    s.pond(&pond.map(Vec2::from), LOW + 0.4);
    for (i, &(at, floors, since, crown)) in TOWERS.iter().enumerate() {
        if since <= year {
            tower(s, i, at, floors, crown);
        }
    }
    // Low brick houses in a row, all alike.
    for i in 0..6 {
        let p = Vec2::new(12. + 11. * (i % 3) as f32, -40. - 13. * (i / 3) as f32);
        s.block(BRICK, [p.x, p.y, 8.6, 9.6], 0., LOW + 4.4);
        s.placed(p, 0.5 * PI, |s| {
            s.gable(SLATE, [0., 0., 10., 9.4], LOW + 4.4, 2.)
        });
        s.block(SHADE, [p.x, p.y + 4.84, 1.4, 0.1], LOW, LOW + 2.4);
    }
    s.trees(HALF - 3., 60, LOW, |p| {
        let near = TOWERS
            .iter()
            .any(|t| p.distance(Vec2::new(t.0[0], t.0[1])) < 11.);
        !near && (p.y < -66. || p.x.abs() > 70. || p.y > 58.)
    });
}

fn tower(s: &mut Site, i: usize, [x, z, w, d]: [f32; 4], floors: usize, crown: Crown) {
    let c = [CONCRETE, PLASTER, BRICK][i % 3];
    let h = 3.5;
    let top = LOW + 0.6 + h * floors as f32;
    let o = Vec2::new(x, z);
    s.block(STONE, [x, z, w + 1.2, d + 1.2], 0., LOW + 0.6);
    s.taper(c, [x, z, w, d], LOW + 0.5, top, [w - 0.5, d - 0.5]);
    for k in 0..floors {
        let y = LOW + 0.6 + h * k as f32;
        s.block(c, [x, z, w + 0.4, d + 0.4], y + h - 0.35, y + h - 0.1);
        if !s.near() {
            continue;
        }
        for side in 0..4 {
            let way = radial(side, 4);
            let reach = 0.5 * if side % 2 == 0 { w } else { d };
            for u in [-1., 0., 1.] {
                // Small windows, with iron shutters; the door is on the ground floor.
                let p = o + way * (reach - 0.12) + way.perp() * u * 0.31 * w;
                let door = k == 0 && u == 0. && side == 1;
                let (a, b) = if door { (0.7, 2.5) } else { (0.42, 1.3) };
                let y = if door { y } else { y + 1. };
                let hole = [[-a, 0.], [a, 0.], [a, b], [-a, b]].map(Vec2::from);
                s.relief(RUST, point(p, y), way, &hole, 0.2);
            }
        }
    }
    // The top floor leans out on brackets, with holes in its floor to shoot down through.
    let out = 1.5;
    s.taper(
        c,
        [x, z, w, d],
        top - 0.9,
        top,
        [w + 2. * out, d + 2. * out],
    );
    s.block(c, [x, z, w + 2. * out, d + 2. * out], top, top + 0.4);
    let y = top + 0.4;
    s.block(c, [x, z, w - 1.6, d - 1.6], y, y + 3.2);
    let n = s.steps(5, 4, 2);
    for side in 0..4 {
        let way = radial(side, 4);
        let half = Vec2::new(0.5 * w + out - 0.4, 0.5 * d + out - 0.4);
        for k in 0..n {
            let u = 2. * k as f32 / (n - 1).max(1) as f32 - 1.;
            let p = o + (way + way.perp() * u) * half;
            s.post(LIME, p, &[(0.26, y), (0.2, y + 2.6)], s.steps(7, 5, 4));
        }
    }
    let y = y + 2.6;
    s.block(
        c,
        [x, z, w + 2. * out + 0.3, d + 2. * out + 0.3],
        y,
        y + 0.7,
    );
    let y = y + 0.7;
    match crown {
        Crown::Temple => {
            for k in 0..6 {
                let p = o + radial(k, 6) * 0.26 * w;
                s.post(LIME, p, &[(0.2, y), (0.17, y + 2.8)], s.steps(6, 5, 4));
            }
            let r = 0.36 * w;
            let roof = [
                (r, y + 2.7),
                (r, y + 3.1),
                (0.8 * r, y + 3.5),
                (0., y + 5.2),
            ];
            s.post([112, 134, 104], o, &roof, 6);
        }
        Crown::Shell => {
            for side in [-1., 1.] {
                let mut gable = vec![Vec2::new(-0.42 * w, 0.), Vec2::new(0.42 * w, 0.)];
                gable.extend((0..=6).map(|k| {
                    let a = PI * k as f32 / 6.;
                    Vec2::new(0.3 * w * a.cos(), 0.8 + 2. * a.sin().max(0.))
                }));
                let at = point(o + Vec2::Y * side * (0.5 * d + out - 0.4), y);
                s.relief(c, at, Vec2::Y * side, &gable, 0.4);
                s.relief(c, at, Vec2::NEG_Y * side, &gable, 0.);
            }
            s.block(c, [x, z, 0.5 * w, 0.5 * d], y, y + 2.4);
        }
        Crown::Turrets => {
            for k in 0..4 {
                let p = o + Vec2::from_angle((k as f32 + 0.5) * 0.5 * PI) * 0.62 * w;
                let line = [(1., y - 0.7), (1., y + 1.5), (1.2, y + 1.6), (0., y + 2.6)];
                s.post(c, p, &line, s.steps(9, 7, 5));
            }
            s.block(c, [x, z, 0.5 * w, 0.5 * d], y, y + 2.2);
        }
    }
}
