//! The beguinage of Bruges, a small town of women who prayed and spun and never had to ask a husband:
//! white houses round a lawn of tall trees, a church without a tower, and a gate over the water that
//! is still shut every night. Drawn from the map: `+x` is east.
use super::*;

const WHITE: Colour = [232, 230, 220];
const PLINTH: Colour = [92, 92, 90];
const DOOR: Colour = [74, 96, 78];
const THATCH: Colour = [142, 122, 84];
const CLAY: Colour = [186, 160, 120];

/// The houses: the middle, the long side's turn in degrees, and the two sides.
const HOUSES: [[f32; 5]; 23] = [
    [29., 84., -6., 14.6, 8.3],
    [16., 70., 88., 13.2, 9.8],
    [0., 69., 88., 8.4, 8.],
    [-7., 74., 88., 21., 8.],
    [-27., 71., -84., 26., 5.4],
    [-44., 73., -70., 30., 9.],
    [-58., 65., 8., 16.9, 9.],
    [-49., 42., 88., 34., 9.],
    [-79., 42., 88., 34., 6.],
    [-68., 22., 6., 40., 5.9],
    [-59., 14., 4., 24., 9.],
    [-64., -14., -54., 14.8, 9.4],
    [-57., -24., 36., 18.5, 8.],
    [-34., -40., -26., 14.1, 9.],
    [-49., -36., 60., 18., 7.],
    [-26., -45., 68., 18., 7.7],
    [-14., -46., 72., 13., 8.8],
    [21., -40., 80., 18., 7.6],
    [47., -36., 12., 14., 8.],
    [34., -38., -8., 18., 7.],
    [58., -15., 78., 18., 7.],
    [57., 4., -88., 14.2, 9.],
    [-53., 3., 0., 13.9, 10.6],
];
/// The gate stands on the bridge, at this place and turned like this.
const GATE: [f32; 3] = [62., -36., 0.9];

pub(super) fn court(s: &mut Site) {
    let old = s.phase == Some("founded");
    s.block([170, 160, 140], [0., 14., 128., 122.], 0., 0.62);
    let lawn = [
        [-40., -20.],
        [34., -23.],
        [4., 58.],
        [-38., 58.],
        [-42., 40.],
    ];
    let line: Vec<_> = lawn.iter().map(|&p| Vec2::from(p)).collect();
    s.polygon(TURF, &line, 0., 0.82);
    for (i, [x, z, turn, l, w]) in HOUSES.into_iter().enumerate() {
        if old && i % 2 == 1 {
            continue;
        }
        s.placed(Vec2::new(x + 4., z - 9.), turn.to_radians(), |s| {
            if old {
                cottage(s, [l.min(13.), w.min(6.5)]);
            } else {
                house(s, [l, w], i);
            }
        });
    }
    church(s, old);
    trees(s, old);
    if s.phase == Some("gate") {
        gate(s);
    }
}

/// Clay on a frame of sticks, under straw.
fn cottage(s: &mut Site, [l, w]: [f32; 2]) {
    s.block(CLAY, [0., 0., l, w], 0., 2.8);
    s.taper(THATCH, [0., 0., l + 1., w + 1.], 2.6, 7., [l - 3., 0.3]);
    for side in [-1., 1.] {
        s.light(
            DARK,
            Vec3::new(0.2 * l, 0.64, side * 0.5 * w),
            Vec2::new(0., side),
            [1., 1.9],
            false,
        );
    }
}

fn house(s: &mut Site, [l, w]: [f32; 2], i: usize) {
    let eaves = 4.6 + 0.8 * (i % 3) as f32;
    let ridge = eaves + 0.62 * w;
    s.with_finish(Finish::Whitewash, |s| {
        s.block(WHITE, [0., 0., l, w], 0., eaves);
        // Both ends go up over the roof; some of them in steps.
        for side in [-1., 1.] {
            let n = s.steps(5, 4, 2);
            for k in 0..n {
                let y = |k: usize| eaves + (ridge + 0.4 - eaves) * k as f32 / n as f32;
                let wide = w * (1. - k as f32 / n as f32);
                s.block(
                    WHITE,
                    [side * (0.5 * l - 0.25), 0., 0.5, wide],
                    y(k),
                    y(k + 1),
                );
            }
        }
    });
    s.taper(
        TILES,
        [0., 0., l - 1., w + 0.5],
        eaves,
        ridge,
        [l - 1., 0.2],
    );
    s.block(PLINTH, [0., 0., l + 0.12, w + 0.12], 0., 0.8);
    s.block(BRICK_DARK, [0.3 * l, 0., 1., 0.8], ridge - 1., ridge + 1.5);
    if !s.near() {
        return;
    }
    let n = (l / 2.8).floor().max(1.) as usize;
    for side in [-1., 1.] {
        let out = Vec2::new(0., side);
        for k in 0..n {
            let x = l * ((k as f32 + 0.5) / n as f32 - 0.5);
            let at = |y: f32| Vec3::new(x, y, side * (0.5 * w + 0.07));
            if k == n / 2 {
                s.light(DOOR, at(0.3), out, [1.1, 2.2], false);
            } else {
                s.light(PANE, at(1.2), out, [1., 1.6], false);
            }
            if eaves > 5. {
                s.light(PANE, at(3.4), out, [0.9, 1.3], false);
            }
        }
        if s.full() && l > 10. {
            let z = side * 0.32 * w;
            s.block(WHITE, [-0.15 * l, z, 1.5, 1.4], eaves + 0.6, eaves + 2.4);
            s.taper(
                TILES,
                [-0.15 * l, z, 1.8, 1.8],
                eaves + 2.4,
                eaves + 3.5,
                [0.1, 1.8],
            );
        }
    }
}

/// A plain church of brick with one tiny bell.
fn church(s: &mut Site, old: bool) {
    let wall = if old { CLAY } else { BRICK };
    let (x, z) = (36., 17.);
    let (eaves, ridge) = if old { (6., 11.) } else { (8.4, 17.4) };
    s.with_finish(Finish::Brick, |s| {
        for (dz, w) in if old {
            vec![(0., 9.)]
        } else {
            vec![(0., 9.6), (-9., 8.4), (9., 8.4)]
        } {
            let l = if dz == 0. { 37. } else { 25. };
            let mid = if dz == 0. { x } else { x - 5. };
            let top = if dz == 0. { ridge } else { ridge - 3. };
            s.block(wall, [mid, z + dz, l, w], 0., eaves);
            let roof = if old { THATCH } else { SLATE };
            s.taper(
                roof,
                [mid, z + dz, l - 0.8, w + 0.5],
                eaves,
                top,
                [l - 0.8, 0.3],
            );
            for end in [-1., 1.] {
                let line = [
                    Vec2::new(-0.5 * w, 0.),
                    Vec2::new(0.5 * w, 0.),
                    Vec2::new(0., top - eaves + 0.3),
                ];
                s.pierced(
                    wall,
                    Vec3::new(mid + end * (0.5 * l - 0.3), eaves, z + dz),
                    Vec2::Y,
                    &line,
                    0.6,
                );
                let at = Vec3::new(mid + end * 0.5 * l, 2.6, z + dz);
                tracery(s, SAND, at, Vec2::new(end, 0.), [0.36 * w, 7.]);
            }
        }
        for side in [-1., 1.] {
            let half = if old { 4.5 } else { 13.2 };
            for i in 0..5 {
                let at = Vec3::new(x - 14.6 + 4.8 * i as f32, 2.4, z + side * half);
                tracery(s, SAND, at, Vec2::new(0., side), [1.7, 4.4]);
            }
        }
    });
    if old {
        return;
    }
    s.block(WHITE, [x - 18.7, z, 0.5, 3.4], 0., 5.);
    s.light(
        DOOR,
        Vec3::new(x - 18.95, LOW, z),
        Vec2::NEG_X,
        [1.9, 3.4],
        true,
    );
    s.block(OAK, [x - 9., z, 1.5, 1.5], ridge - 1., ridge + 2.4);
    s.steep(
        SLATE,
        Vec2::new(x - 9., z),
        [1.5, ridge + 2.4, ridge + 6.4],
        8,
    );
}

/// Poplars and elms that lean a little to the sun.
fn trees(s: &mut Site, old: bool) {
    let n = s.steps(30, 24, 14);
    for i in 0..n {
        let t = i as f32 * 0.618;
        let u = (t - t.floor()) * 58. - 32.;
        let v = 70. * (i as f32 + 0.5) / n as f32 - 14.;
        // The lawn narrows to the south.
        if u > 24. - 0.36 * (v + 14.) {
            continue;
        }
        let high = if old { 9. } else { 19. } + (i * 5 % 7) as f32;
        let p = Vec2::new(u, v);
        let r = 0.17 * high;
        let trunk = [(0.26, 0.), (0.18, 0.6 * high)];
        s.post(OAK, p, &trunk, 5);
        let crown = [
            (0.3 * r, 0.42 * high),
            (r, 0.62 * high),
            (0.8 * r, 0.82 * high),
            (0., high),
        ];
        s.post(LEAVES[i % 2], p, &crown, s.steps(8, 6, 5));
    }
}

/// The gate of 1776, with Saint Elizabeth over it, and the bridge with three arches.
fn gate(s: &mut Site) {
    let [x, z, turn] = GATE;
    s.placed(Vec2::new(x, z), turn, |s| {
        s.with_finish(Finish::Whitewash, |s| {
            for side in [-1., 1.] {
                s.block(WHITE, [side * 2.8, 0., 2.6, 2.4], 0., 5.);
                s.block(SAND, [side * 1.8, 0., 0.7, 2.8], 0., 5.4);
            }
            s.block(WHITE, [0., 0., 8.2, 2.4], 5., 6.8);
            let line = [Vec2::new(-4.4, 0.), Vec2::new(4.4, 0.), Vec2::new(0., 2.6)];
            s.pierced(SAND, Vec3::new(0., 6.8, 0.), Vec2::X, &line, 2.8);
        });
        s.m.collide(Vec3::new(0., 7.6, 0.), Vec3::new(5., 1.6, 2.8));
        for z in [1.26f32, -1.26] {
            let out = Vec2::new(0., z.signum());
            s.light(DARK, Vec3::new(0., 5.3, z), out, [1., 1.4], false);
            s.post(
                WHITE,
                Vec2::new(0., z * 1.1),
                &[(0.26, 5.4), (0.16, 6.2), (0., 6.6)],
                5,
            );
        }
    });
}
