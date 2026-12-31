//! Wortel: a colony laid out with a ruler on the heath, where the poor of the towns were sent to learn
//! to farm. First a row of the same small farms; then, for people picked up for begging, one great
//! shut square and a farm for all of them. The roads cross at the middle; `+z` is south.
use super::*;

const HEATH: Colour = [146, 128, 104];
const RYE: Colour = [196, 176, 104];
const GREEN: Colour = [122, 146, 82];
const SAND_ROAD: Colour = [192, 176, 142];
const THATCH: Colour = [146, 126, 88];
const WHITE: Colour = [224, 218, 202];

/// Long buildings of the shut institution: the middle, the turn in degrees and the sides.
const INSTITUTION: [[f32; 5]; 9] = [
    [69., -44., -2., 100., 10.],
    [69., -138., -2., 100., 10.],
    [20., -91., 88., 84., 9.],
    [118., -91., 88., 84., 9.],
    [69., -91., 88., 82., 9.],
    [44., -72., -2., 38., 8.],
    [94., -112., -2., 38., 8.],
    [69., -52., -2., 14., 14.],
    [40., -112., -2., 26., 9.],
];

pub(super) fn colony(s: &mut Site) {
    let begin = s.phase == Some("farms");
    fields(s);
    for (plan, long) in [([0., 0., 6., 294.], 294.), ([0., 0., 254., 6.], 254.)] {
        s.block(SAND_ROAD, plan, 0., 0.73);
        avenue(s, plan[2] < plan[3], long, begin);
    }
    if begin {
        for side in [-1., 1.] {
            for i in 0..4 {
                let u = 30. + 31. * i as f32;
                small_farm(s, Vec2::new(side * 17., u), -side);
                small_farm(s, Vec2::new(side * 17., -u), -side);
            }
        }
        // The director's house, the school and the hall where they spun.
        for [x, z, l, w] in [
            [42., 17., 16., 9.],
            [-44., 17., 18., 8.],
            [-44., -17., 26., 9.],
        ] {
            barn(s, [x, z, l, w], [WHITE, TILES], [4., 8.4]);
        }
        return;
    }
    institution(s);
    s.placed(Vec2::new(45., 45.), (-46_f32).to_radians(), big_farm);
    for (x, z) in [(-20., 40.), (-20., -46.), (-20., -84.), (24., 104.)] {
        barn(s, [x, z, 9., 15.], [BRICK, TILES], [5.2, 10.]);
    }
}

/// The land in strips, as it was cut up.
fn fields(s: &mut Site) {
    for (i, (x, z)) in [(-66., -78.), (66., -78.), (-66., 78.), (66., 78.)]
        .into_iter()
        .enumerate()
    {
        for k in 0..6 {
            let c = [HEATH, RYE, GREEN, RYE, GREEN, TURF][(k * 5 + i * 2) % 6];
            let u = z + 22.6 * (k as f32 - 2.5);
            s.block(c, [x, u, 120., 22.], 0., 0.62 + 0.03 * (k % 3) as f32);
        }
    }
}

/// Two rows of trees along a road.
fn avenue(s: &mut Site, along_z: bool, long: f32, young: bool) {
    let n = s.steps(28, 24, 14);
    for i in 0..n {
        let u = (long - 12.) * ((i as f32 + 0.5) / n as f32 - 0.5);
        if u.abs() < 9. {
            continue;
        }
        for side in [-5.4, 5.4] {
            let p = if along_z {
                Vec2::new(side, u)
            } else {
                Vec2::new(u, side)
            };
            tree(s, p, if young { 4.6 } else { 15. + (i % 3) as f32 }, i);
        }
    }
}

/// A long building with a ridge and windows on both sides.
fn barn(s: &mut Site, [x, z, l, w]: [f32; 4], [wall, roof]: [Colour; 2], [eaves, ridge]: [f32; 2]) {
    let along = l >= w;
    s.with_finish(Finish::Brick, |s| s.block(wall, [x, z, l, w], 0., eaves));
    s.ridged(roof, [x, z, l + 0.6, w + 0.6], eaves, ridge - eaves);
    let (long, half) = if along { (l, 0.5 * w) } else { (w, 0.5 * l) };
    let n = (long / if s.near() { 4. } else { 9. }).max(1.) as usize;
    for i in 0..n {
        let u = long * ((i as f32 + 0.5) / n as f32 - 0.5);
        for side in [-1., 1.] {
            let v = side * (half + 0.03);
            let (p, out) = if along {
                (Vec2::new(u, v), Vec2::new(0., side))
            } else {
                (Vec2::new(v, u), Vec2::new(side, 0.))
            };
            let door = i == n / 2;
            let (c, foot, size) = if door {
                (OAK, LOW, [1.6, 2.4])
            } else {
                (PANE, 1.2, [1.5, 1.9])
            };
            s.light(c, point(p + Vec2::new(x, z), foot), out, size, false);
            if eaves > 6.5 {
                s.light(
                    PANE,
                    point(p + Vec2::new(x, z), 4.8),
                    out,
                    [1.5, 1.7],
                    false,
                );
            }
        }
    }
}

/// Room for a family at one end, for two cows and the hay at the other, all under one roof of straw.
fn small_farm(s: &mut Site, p: Vec2, out: f32) {
    barn(s, [p.x, p.y, 7., 13.], [BRICK, THATCH], [2.6, 6.8]);
    s.block(WHITE, [p.x, p.y + 4.4, 1., 1.], 6., 7.8);
    s.block(OAK, [p.x - out * 7., p.y - 3., 3., 3.6], 0., 2.2);
    s.ridged(THATCH, [p.x - out * 7., p.y - 3., 3.6, 4.2], 2.2, 1.4);
}

fn institution(s: &mut Site) {
    s.block(COBBLES, [69., -91., 92., 88.], 0., 0.76);
    for (i, [x, z, turn, l, w]) in INSTITUTION.into_iter().enumerate() {
        s.placed(Vec2::new(x, z), turn.to_radians(), |s| {
            let tops = if i == 7 {
                [9.4, 14.]
            } else if i < 5 {
                [7.2, 11.6]
            } else {
                [5., 9.]
            };
            barn(
                s,
                [0., 0., l, w],
                [BRICK, if i % 2 == 0 { SLATE } else { TILES }],
                tops,
            );
        });
    }
    // The gate house, with a clock in a small tower.
    s.block(BRICK, [69., -52., 3.4, 3.4], 12., 17.);
    s.steep(SLATE, Vec2::new(69., -52.), [2.6, 17., 22.], 8);
    s.light(
        WHITE,
        Vec3::new(69., 14.6, -50.28),
        Vec2::Y,
        [1.7, 1.7],
        false,
    );
    s.light(OAK, Vec3::new(69., LOW, -44.9), Vec2::Y, [3.6, 4.6], true);
    // A wall all round.
    for side in [-1., 1.] {
        s.block(BRICK, [69., -91. + side * 53.6, 112., 0.5], 0., 3.);
        s.block(BRICK, [69. + side * 56., -91., 0.5, 107.], 0., 3.);
    }
}

/// Stables and barns round one yard.
fn big_farm(s: &mut Site) {
    s.block(COBBLES, [0., 0., 28., 28.], 0., 0.76);
    for side in [-1., 1.] {
        barn(s, [0., side * 17., 44., 10.], [BRICK, TILES], [5.4, 11.4]);
        barn(s, [side * 17., 0., 10., 22.], [BRICK, TILES], [5., 10.]);
    }
}
