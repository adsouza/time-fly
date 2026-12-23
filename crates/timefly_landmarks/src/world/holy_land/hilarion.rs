//! The monastery of Saint Hilarion on the dunes south of Gaza. `+x` runs east and `+z` south, where
//! the church stood over the saint's tomb.
use super::*;

const SANDY: Colour = [206, 186, 146];
const WORN_SAND: Colour = [186, 166, 128];
const MOSAIC: Colour = [196, 150, 112];
const NONE: [f32; 2] = [0., 0.];
/// The church over the crypt.
const CHURCH: [f32; 4] = [14., 24., 36., 20.];

pub(super) fn monastery(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| match s.phase {
        Some("first") => first(s),
        Some("monastery") => whole(s),
        Some("ruin") => {
            left(s, 2.8);
            s.strewn(
                WORN_SAND,
                [0., 0., 116., 84.],
                0.,
                s.steps(180, 70, 20),
                1.8,
            );
        }
        _ => {
            left(s, 1.2);
            shelter(s);
        }
    });
}

/// A hermit's hut, and a first small church with its brothers' cells.
fn first(s: &mut Site) {
    let at = [14., 24., 18., 10.];
    s.room(SANDY, at, 0.8, [0., 5.], [[1.4, 2.4], NONE, NONE, NONE]);
    s.gable(CLAY_TILE, [14., 24., 18.8, 11.], 5., 2.4);
    for i in 0..9 {
        let p = Vec2::new(-34. + 11. * (i % 5) as f32, if i < 5 { -6. } else { 6. });
        s.block(MUD, [p.x, p.y, 6., 5.], 0., 2.8);
        s.block(ROOF, [p.x, p.y, 6.4, 5.4], 2.8, 3.1);
        s.block(DARK, [p.x, p.y + 2.52, 1., 0.08], 0., 1.9);
    }
    well(s);
    s.tree(Vec2::new(-14., 24.), 0., 6.);
    s.tree(Vec2::new(34., -8.), 0., 6.5);
}

fn well(s: &mut Site) {
    s.ring(SANDY, Vec2::new(-2., -14.), [1.4, 2.2], 0., 1.1);
    s.block(DARK, [-2., -14., 2., 2.], 0., 0.64);
}

/// The great house: church and crypt on the south, cells in the middle, baths and an inn on the
/// north.
fn whole(s: &mut Site) {
    let wall = [0., 0., 122., 90.];
    s.room(SANDY, wall, 1.2, [0., 4.6], [[3.4, 3.6], NONE, NONE, NONE]);
    let [x, z, l, w] = CHURCH;
    s.block(MOSAIC, [x, z, l - 1., w - 1.], 0., 0.64);
    s.room(SANDY, CHURCH, 1., [0., 7.], [[2.4, 3.8], NONE, NONE, NONE]);
    let n = s.steps(12, 8, 5);
    for side in [-1., 1.] {
        for i in 0..8 {
            let p = Vec2::new(x - 14. + 3.7 * i as f32, z + side * 4.6);
            s.post(
                MARBLE,
                p,
                &[(0.5, 0.64), (0.36, 1.2), (0.34, 5.2), (0.58, 5.9)],
                n,
            );
        }
        s.block(SANDY, [x, z + side * 4.6, l, 0.8], 5.9, 10.6);
        s.block(CLAY_TILE, [x, z + side * 7.4, l, 5.2], 7., 7.5);
        s.block(SANDY, [x + side * 0.5 * (l - 0.8), z, 0.8, 9.2], 7., 10.6);
        for i in 0..s.steps(7, 4, 0) {
            let u = x - 14. + 28. * i as f32 / (s.steps(7, 4, 2) - 1) as f32;
            let at = Vec3::new(u, 8., z + side * 5.);
            s.relief(DARK, at, Vec2::Y * side, &arch(1.1, 2., false, 3), 0.05);
        }
    }
    s.gable(CLAY_TILE, [x, z, l + 0.6, 11.4], 10.6, 2.9);
    // The round end behind the altar.
    let m = s.steps(8, 6, 4);
    for i in 0..m {
        let at = |i: usize| {
            Vec2::new(x + 0.5 * l - 0.4, z)
                + Vec2::from_angle(PI * (i as f32 / m as f32 - 0.5)) * 4.2
        };
        segment(&mut s.m, SANDY, at(i), at(i + 1), 0., 7.6, 0.9);
        let fan = [
            point(at(i), 7.6),
            point(at(i + 1), 7.6),
            Vec3::new(x + 0.5 * l, 9.6, z),
        ];
        face(s.m.part(CLAY_TILE), &fan, Vec3::Y);
    }
    // A walk before the church, cells round their yards, the baths and the inn.
    for i in 0..6 {
        let p = Vec2::new(-12., 15.4 + 3.4 * i as f32);
        s.post(MARBLE, p, &[(0.42, 0.), (0.34, 3.4), (0.52, 4.)], n);
    }
    s.block(CLAY_TILE, [-8.6, 24., 8.4, 20.], 4., 4.5);
    s.yard_house(SANDY, [-38., 22., 34., 32.], 6., [0., 4.4]);
    s.yard_house(PLASTER, [36., -8., 34., 22.], 6., [0., 4.4]);
    s.yard_house(SANDY, [-36., -26., 38., 28.], 6.5, [0., 6.2]);
    s.block(SANDY, [10., -31., 30., 18.], 0., 5.);
    for (dx, r) in [(-9., 3.6), (0., 4.4), (9., 3.6)] {
        s.dome_on(PLASTER, [10. + dx, -31.], 5., r, 0.7 * r);
    }
    s.post(SANDY, Vec2::new(26., -38.), &[(0.9, 0.), (0.7, 9.)], 8);
    well(s);
    for (px, pz) in [(-14., 2.), (12., 4.), (46., 30.), (-6., 36.), (46., -30.)] {
        s.tree(Vec2::new(px, pz), 0., 6.);
    }
}

/// The same rooms, their walls `mean` metres high.
fn left(s: &mut Site, mean: f32) {
    let c = WORN_SAND;
    s.rooms_left(c, [0., 0., 122., 90.], [1, 1], 1.2, [0., 1.2 * mean]);
    let [x, z, l, w] = CHURCH;
    s.block(MOSAIC, [x, z, l - 1., w - 1.], 0., 0.64);
    s.rooms_left(c, CHURCH, [1, 1], 1., [0., 1.4 * mean]);
    let n = s.steps(12, 8, 5);
    for side in [-1., 1.] {
        for i in 0..8 {
            let p = Vec2::new(x - 14. + 3.7 * i as f32, z + side * 4.6);
            let hi = 1.2 + mean * spread(i * 2 + 5);
            s.post(MARBLE, p, &[(0.5, 0.6), (0.36, 1.1), (0.34, hi + 0.2)], n);
        }
    }
    for (at, rooms) in [
        ([-38., 22., 34., 32.], [4, 4]),
        ([36., -8., 34., 22.], [5, 3]),
        ([-36., -26., 38., 28.], [6, 3]),
        ([10., -31., 30., 18.], [4, 2]),
    ] {
        s.rooms_left(c, at, rooms, 0.9, [0., mean]);
    }
    // The crypt's stair and its cross-shaped room, under the altar end.
    s.block(DARK, [26., 24., 4., 2.], 0.6, 0.72);
    s.block(DARK, [26., 24., 2., 4.], 0.6, 0.72);
    well(s);
    // One pier that keeps its height.
    s.block(c, [-3.4, 14.6, 1.6, 1.6], 0., 1.9 * mean + 1.4);
}

/// The light roof over the mosaics, 27 by 25 m, put up to keep off the rain.
fn shelter(s: &mut Site) {
    let steel: Colour = [128, 132, 134];
    let (x, z) = (21., 22.);
    for i in 0..4 {
        for side in [-1., 1.] {
            let p = Vec2::new(x - 12.6 + 8.4 * i as f32, z + side * 11.6);
            s.beam(steel, point(p, 0.), point(p, 5.4), 0.12);
        }
    }
    s.shell([222, 220, 210], s.steps(8, 5, 3), 2, |u, v| {
        let t = 2. * u - 1.;
        Vec3::new(x + 27. * (v - 0.5), 5.4 + 2.2 * (1. - t * t), z + 12.5 * t)
    });
}
