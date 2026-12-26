//! A corner of the old city of Sana'a: tower houses with walls of dark stone below and baked brick
//! above, every window and every floor drawn round in white gypsum. The style is a thousand years
//! old, and most of today's towers are some hundreds.
//!
//! `+x` is east, `+z` south.
use super::*;

/// `[x, z, length, width, turn in degrees, floors]`, from the outlines on the map.
const HOUSES: [[f32; 6]; 19] = [
    [-33., -17., 9.9, 16.7, -2., 6.],
    [-47., 6., 8.9, 10.6, 1., 5.],
    [-39., 17., 6.2, 7., -5., 4.],
    [-16., -41., 6.4, 6.2, -1., 4.],
    [-16., -30., 9.8, 10.7, -1., 7.],
    [-18., 43., 13.3, 19., -8., 5.],
    [-1., -46., 10.4, 18., -25., 5.],
    [8., -23., 7., 9.1, -2., 5.],
    [-10., -14., 8., 9., -9., 6.],
    [-24., 8., 12., 13., -9., 7.],
    [-33., 2., 7., 9., -4., 5.],
    [1., 34., 9.1, 9., -10., 6.],
    [1., 47., 7.6, 9.8, -2., 4.],
    [21., -39., 16., 13., -14., 6.],
    [18., -20., 6.4, 9., -9., 5.],
    [13., 1., 9., 8.6, -23., 7.],
    [28., 23., 10.5, 8.6, -2., 6.],
    [29., 39., 8., 12.4, 16., 5.],
    [46., 7., 7., 12.5, 3., 5.],
];
const BASALT: Colour = [118, 104, 92];
const BRICK: Colour = [166, 116, 78];
const GLASS_RED: Colour = [156, 62, 52];
const GLASS_BLUE: Colour = [58, 104, 142];

pub(super) fn quarter(s: &mut Site) {
    let now = s.phase == Some("now");
    s.block(DUST, [0., 0., 108., 112.], 0., LOW);
    for (i, [x, z, l, w, turn, floors]) in HOUSES.into_iter().enumerate() {
        s.placed(Vec2::new(x, z), turn.to_radians(), |s| {
            tower(s, [l, w], floors as usize, i, now);
        });
    }
    // A garden behind walls, watered from the mosque.
    s.block([112, 122, 70], [36., -8., 18., 15.], 0., LOW + 0.1);
    s.room(
        CLAY,
        [36., -8., 19., 16.],
        0.6,
        [0., 2.6],
        [[0., 0.], [0., 0.], [0., 0.], [2., 2.]],
    );
    for (i, [x, z]) in [[31., -5.], [41., -12.], [38., -4.], [30., -12.]]
        .into_iter()
        .enumerate()
    {
        s.tree(Vec2::new(x, z), LOW, 4.4 + spread(i));
    }
}

fn tower(s: &mut Site, [l, w]: [f32; 2], floors: usize, seed: usize, now: bool) {
    let storey = 3.6;
    let h = storey * floors as f32;
    let stone = 2. * storey;
    s.with_finish(Finish::Stone, |s| {
        s.block(BASALT, [0., 0., l, w], 0., stone);
    });
    s.with_finish(Finish::Brick, |s| {
        s.block(BRICK, [0., 0., l - 0.16, w - 0.16], stone, h);
    });
    // The room with a view, on the roof.
    let top = [0.5 * l, 0.56 * w];
    let p = Vec2::new(0.22 * l, -0.18 * w);
    s.block(BRICK, [p.x, p.y, top[0], top[1]], h, h + 3.);
    s.block(
        GYPSUM,
        [p.x, p.y, top[0] + 0.2, top[1] + 0.2],
        h + 3.,
        h + 3.5,
    );
    let rim = [0., 0., l + 0.1, w + 0.1];
    s.room(GYPSUM, rim, 0.3, [h, h + 0.8], [[0., 0.]; 4]);
    if !s.near() {
        return;
    }
    for f in 2..floors {
        let y = storey * f as f32;
        s.block(GYPSUM, [0., 0., l + 0.04, w + 0.04], y - 0.28, y + 0.12);
        if s.full() {
            zigzag(s, [l, w], y + 0.12);
        }
    }
    sides([l, w], h, 0., |i, out, long, far| {
        let n = (long / 2.9).round().max(1.) as usize;
        for f in 1..floors {
            for k in 0..n {
                let u = 0.9 * long * ((k as f32 + 0.5) / n as f32 - 0.5);
                let y = storey * f as f32 + 0.9;
                let p = point(out * (far(y) - 0.02) + out.perp() * u, y);
                window(s, p, out, f, seed * 31 + i * 7 + f * 3 + k);
            }
        }
        if i == 0 {
            s.panel(TIMBER, out * far(0.), out, [1.5, 2.4], 0.6);
        }
    });
    if now && s.full() {
        let q = Vec2::new(-0.3 * l, 0.28 * w);
        s.post([222, 224, 222], q, &[(0.7, h + 0.4), (0.7, h + 2.)], 8);
        dish(s, Vec3::new(-0.3 * l, h + 1.4, -0.3 * w));
    }
}

/// A bowl that looks up at a satellite.
fn dish(s: &mut Site, p: Vec3) {
    let grey = [206, 206, 200];
    s.beam([110, 108, 104], p - Vec3::Y * 1.4, p, 0.05);
    let away = Vec3::new(-0.6, 0.6, 0.5).normalize();
    s.rod(grey, p, p + 0.12 * away, 0.6);
}

/// A white frame, a dark pane, and over it a fanlight of coloured glass.
fn window(s: &mut Site, p: Vec3, out: Vec2, floor: usize, seed: usize) {
    let big = floor > 1;
    let [wide, high] = if big { [1.2, 1.3] } else { [0.7, 0.9] };
    if !s.full() {
        pane(s, GYPSUM, p, out, [wide + 0.5, high + 1.]);
        return;
    }
    let edge = if big { 0.5 } else { 0.24 };
    let lift = |d: f32| point(out * d, 0.);
    pane(
        s,
        GYPSUM,
        p - Vec3::Y * 0.16,
        out,
        [wide + edge, high + 0.3],
    );
    pane(s, NIGHT, p + lift(0.05), out, [wide, high]);
    if !big {
        return;
    }
    let glass = if seed.is_multiple_of(2) {
        GLASS_RED
    } else {
        GLASS_BLUE
    };
    let at = p + Vec3::Y * (high + 0.14);
    for (c, r, d) in [
        (GYPSUM, 0.5 * (wide + edge), 0.06),
        (glass, 0.38 * wide, 0.11),
    ] {
        let fan: Vec<Vec3> = (0..=6)
            .map(|i| {
                let (sin, cos) = (PI * i as f32 / 6.).sin_cos();
                at + lift(d) + point(out.perp() * r * cos, r * sin)
            })
            .collect();
        face(s.m.part(c), &fan, point(out, 0.));
    }
}

/// White triangles all along the foot of a floor.
fn zigzag(s: &mut Site, [l, w]: [f32; 2], y: f32) {
    sides([l, w], 1., 0., |_, out, long, far| {
        let n = (long / 0.9) as usize;
        let part = s.m.part(GYPSUM);
        for i in 0..n {
            let u = |t: f32| long * ((i as f32 + t) / n as f32 - 0.5);
            let at = |t: f32, up: f32| point(out * (far(0.) + 0.02) + out.perp() * u(t), y + up);
            face(
                part,
                &[at(0.1, 0.), at(0.9, 0.), at(0.5, 0.42)],
                point(out, 0.),
            );
        }
    });
}
