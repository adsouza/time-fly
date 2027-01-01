//! Guaita, the first tower of San Marino: a five-sided tower that stands on the bare rock at the edge of the
//! mountain, inside two rings of walls. `+x` is east, where the cliff is, and `+z` is south.
use super::*;

const WALL: Colour = [196, 184, 158];
const DARKER: Colour = [172, 160, 136];
/// The outer wall, as the map has it, from the southern bastion round by the west to the north-east.
const OUTER: [[f32; 2]; 19] = [
    [23., 17.],
    [27., 25.],
    [26., 28.],
    [6., 20.],
    [4., 23.],
    [-1., 20.],
    [0., 17.],
    [-16., 3.],
    [-20., 6.],
    [-23., 0.],
    [-20., -2.],
    [-22., -22.],
    [-25., -22.],
    [-25., -27.],
    [-22., -27.],
    [-17., -24.],
    [-7., -22.],
    [-3., -23.],
    [4., -16.],
];
/// The five sides of the tower.
const KEEP: [[f32; 2]; 5] = [[5.4, 1.2], [10.6, 7.6], [13.6, 5.6], [13., 0.], [9., -3.8]];

pub(super) fn tower(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(SCRUB, [2., 0., 72., 72.], 0., 0.62);
    let mid = Vec2::new(10.2, 2.2);
    let keep = KEEP.map(Vec2::from);
    s.placed(mid, 0., |s| {
        let ring = |k: f32, more: f32| -> Vec<Vec2> {
            (0..14)
                .map(|i| {
                    let v = Vec2::from_angle(std::f32::consts::TAU * i as f32 / 14.);
                    let r = 6.4 * k + more * (1. + 0.3 * (2. * v.y - v.x));
                    r * v
                })
                .collect()
        };
        let rings = [
            (ring(1.2, 7.), 0.),
            (ring(1.1, 3.), 4.4),
            (ring(1., 0.6), 8.),
        ];
        s.crag(&[ROCK, SHADE, SCRUB], &rings, 5., 0.03);
    });
    // The cliff's edge runs along the east side.
    for i in 0..9 {
        let z = -30. + 7. * i as f32;
        let x = 25. + 4. * (1.3 * i as f32).sin();
        s.boulder(ROCK, Vec2::new(x, z), 0., 3. + 1.4 * (i % 3) as f32);
    }
    let top = if phase == "first" { 23. } else { 27. };
    s.with_finish(Finish::Stone, |s| {
        s.polygon(WALL, &keep, 5., top);
        let centre = keep.iter().sum::<Vec2>() / 5.;
        let wide = keep.map(|p| centre + (p - centre) * 1.1);
        if phase == "first" {
            ringed(s, WALL, &keep, [top - 0.1, top + 1.4], 0.8, true);
        } else {
            // A room that stands out on little arches, with a sloping roof over it.
            s.polygon(DARKER, &wide, top - 0.6, top + 3.2);
        }
        if phase != "first" {
            let over = keep.map(|p| centre + (p - centre) * 1.2);
            let part = s.m.part(TILES);
            let a = point(centre, top + 6.2);
            for i in 0..5 {
                let [p, q] = [over[i], over[(i + 1) % 5]];
                let out = 0.5 * (p + q) - centre;
                face(
                    part,
                    &[point(p, top + 3.1), point(q, top + 3.1), a],
                    point(out, 6.),
                );
            }
            for i in 0..5 {
                let [p, q] = [wide[i], wide[(i + 1) % 5]];
                let v = (0.5 * (p + q) - centre).normalize();
                let along = (q - p).normalize();
                let v = if v.dot(along.perp()) > 0. {
                    along.perp()
                } else {
                    -along.perp()
                };
                let at = 0.5 * (p + q) + v * 0.05;
                s.square_pane(DARK, point(at, top + 1.), v, [1., 1.3]);
            }
            s.beam(
                DARK,
                point(centre, top + 6.),
                point(centre, top + 10.),
                0.07,
            );
            s.square_pane(
                [232, 236, 240],
                point(centre + 0.9 * Vec2::X, top + 9.3),
                Vec2::Y,
                [1.7, 0.6],
            );
            s.square_pane(
                [116, 176, 214],
                point(centre + 0.9 * Vec2::X, top + 8.7),
                Vec2::Y,
                [1.7, 0.6],
            );
        }
    });
    // The door is high up, and there is a ladder.
    let [p, q] = [keep[0], keep[4]];
    let along = (q - p).normalize();
    let v = -along.perp();
    let v = if v.x < 0. { v } else { -v };
    let at = 0.5 * (p + q) + v * 0.06;
    s.light(OAK, point(at, 12.), v, [1.1, 2.1], false);
    for side in [-0.4, 0.4] {
        let foot = at + v * 3.4 + along * side;
        s.beam(
            WOOD,
            point(foot, 6.2),
            point(at + v * 0.1 + along * side, 12.4),
            0.08,
        );
    }
    let line = OUTER.map(Vec2::from);
    if phase == "first" {
        s.with_finish(Finish::Timber, |s| {
            for w in line.windows(2) {
                let n = (w[0].distance(w[1]) / 0.9) as usize + 1;
                for k in 0..n {
                    let p = w[0].lerp(w[1], k as f32 / n as f32);
                    s.block(WOOD, [p.x, p.y, 0.3, 0.3], 0., 3. + 0.3 * (k % 3) as f32);
                }
            }
        });
        return;
    }
    s.with_finish(Finish::Stone, |s| {
        for w in line.windows(2) {
            let [a, b] = [w[0], w[1]];
            s.strip(WALL, [a, b], [0., 7.6], 1.1);
            let n = (a.distance(b) / 2.) as usize;
            for k in 0..n {
                let p = a.lerp(b, (k as f32 + 0.5) / n as f32);
                s.placed(p, (b - a).y.atan2((b - a).x), |s| {
                    s.block(WALL, [0., 0., 1.1, 1.1], 7.5, 8.9);
                });
            }
        }
        // The inner ring climbs to the tower.
        for (a, b) in [
            ((-5., -9.), (-4., -8.)),
            ((-4., -8.), (6., 1.)),
            ((-5., -9.), (1., -14.)),
        ] {
            s.strip(WALL, [a.into(), b.into()], [0., 11.], 1.);
        }
        // Corner towers.
        for (at, hi) in [([1.6, 20.4, 6., 6.6], 11.), ([-23.4, -24.6, 5., 6.], 11.)] {
            s.block(WALL, at, 0., hi);
            let [x, z, l, w] = at;
            s.taper(TILES, [x, z, l + 0.9, w + 0.9], hi, hi + 1.9, [0.4, 0.4]);
        }
    });
    // The guards' rooms, and the bell tower at their corner.
    s.placed(Vec2::new(-7., -16.6), 0.86, |s| {
        s.block(WALL, [0., 0., 13., 7.6], 0., 8.4);
        s.ridged(TILES, [0., 0., 13.8, 8.6], 8.4, 2.2);
        panes(
            s,
            [Vec2::new(-5.6, 3.85), Vec2::new(5.6, 3.85)],
            Vec2::Y,
            &[[1.8, 1.3], [5., 1.3]],
            4,
            0.8,
        );
        let p = Vec2::new(-8.6, 0.6);
        s.block(WALL, [p.x, p.y, 4.4, 4.4], 0., 17.);
        s.louvres(p, 2.25, [1., 1.3, 13., 2.6], false);
        s.taper(TILES, [p.x, p.y, 5.2, 5.2], 17., 19., [0.3, 0.3]);
    });
    if phase == "now" {
        // The chapel of St Barbara, and two old cannons for the feast days.
        s.block(PALE, [-14., -4., 6., 4.4], 0., 4.6);
        s.ridged(TILES, [-14., -4., 6.8, 5.2], 4.6, 1.3);
        s.light(OAK, Vec3::new(-14., LOW, -1.76), Vec2::Y, [1.2, 2.3], false);
        for x in [-9., -5.] {
            let p = Vec3::new(x, 1.5, 4.);
            s.beam([70, 72, 74], p, p + Vec3::new(0., 0.3, 1.8), 0.16);
            s.block(WOOD, [x, 3.8, 0.8, 1.4], 0.6, 1.4);
        }
    }
    for (i, p) in [
        (-28., 14.),
        (-30., -8.),
        (-12., 28.),
        (-6., -31.),
        (12., -30.),
    ]
    .iter()
    .enumerate()
    {
        tree(s, Vec2::from(*p), 5. + (i % 3) as f32, i);
    }
}
