//! The Land Gate of Campeche and the wall on both sides of it. Pirates came so often that the town built a
//! wall all the way round, and then hardly any pirates came. `+z` is outside.
use super::*;

const STONE_GREY: Colour = [198, 190, 172];
const OLD: Colour = [168, 160, 142];

pub(super) fn gate(s: &mut Site) {
    let now = s.phase == Some("now");
    for side in [-1., 1.] {
        curtain(s, side, now);
    }
    house(s, now);
    bastion(s);
    if now {
        for i in 0..8 {
            let x = -190. + 54. * i as f32;
            if x.abs() > 14. {
                s.block(OAK, [x, 16., 0.24, 0.24], 0., 6.);
                laurel(s, Vec2::new(x + 12., 17.), 6.);
            }
        }
        folk(
            s,
            &[(2., 10.), (3., 11.), (-2., -9.), (30., 9.), (-60., 5.9)],
            0.62,
        );
    } else {
        folk(s, &[(2., 10.), (4., 13.), (-2., -9.), (-3., -10.)], 0.62);
        for x in [-9., 9.] {
            s.figure([70, 88, 128], Vec2::new(x, 0.), 8.2, 1.7);
        }
    }
    s.block(PAVING, [0., 0., 10., 40.], 0., 0.63);
}

/// The wall, with a walk along the back and slots to look through.
fn curtain(s: &mut Site, side: f32, now: bool) {
    let [a, b] = [8., 212.];
    let c = if now { OLD } else { STONE_GREY };
    let runs: &[[f32; 2]] = if now && side > 0. {
        &[[8., 150.]]
    } else {
        &[[8., 212.]]
    };
    for &[lo, hi] in runs {
        let x = 0.5 * side * (lo + hi);
        s.taper(c, [x, 0.4, hi - lo, 4.2], 0., 6.4, [hi - lo, 3.4]);
        s.block(STONE_GREY, [x, 1.7, hi - lo, 0.9], 6.3, 8.);
        s.merlons(
            STONE_GREY,
            [Vec2::new(side * lo, 1.7), Vec2::new(side * hi, 1.7)],
            8.,
            3.,
            [1.8, 0.9, 1.],
        );
        s.block(STONE_GREY, [x, 2.4, hi - lo, 0.4], 5.9, 6.3);
    }
    if now && side > 0. {
        // The rest was taken away to let the breeze in.
        s.broken(OLD, [160., 0.4, 20., 3.6], 0., 3.);
    }
    if s.near() {
        for i in 0..5 {
            let x = side * (a + 20. + (b - a - 60.) * i as f32 / 4.);
            if now && x > 140. {
                continue;
            }
            s.post(
                STONE_GREY,
                Vec2::new(x, 2.7),
                &[(0., 4.4), (0.9, 5.4), (0.9, 8.6), (1.1, 8.7), (0., 10.)],
                8,
            );
        }
    }
}

/// The gatehouse: one door, a room for the guard and a bell on the roof.
fn house(s: &mut Site, now: bool) {
    let wall = if now { STONE_GREY } else { LIME };
    for side in [-1., 1.] {
        s.block(wall, [side * 5.2, 0., 6., 10.], 0., 5.);
    }
    s.arch_bay(wall, [0., 0., 4.4, 10.], 3.2, 1.7, 5.);
    s.block(wall, [0., 0., 16.4, 10.], 4.9, 7.8);
    cornice(s, STONE_GREY, [0., 0., 16.4, 10.], 7.8);
    s.block(STONE_GREY, [0., 5.2, 6., 0.6], 4.6, 7.2);
    s.medal(LIME, Vec3::new(0., 6.2, 5.6), Vec2::Y, 0.8);
    for side in [-1., 1.] {
        s.block(STONE_GREY, [side * 2.7, 5.2, 0.8, 0.6], 0., 5.);
        s.block(wall, [side * 1.3, 4.4, 0.7, 0.8], 8.4, 11.);
    }
    s.block(wall, [0., 4.4, 3.8, 0.8], 10.8, 11.6);
    s.post(
        [150, 116, 66],
        Vec2::new(0., 4.4),
        &[(0.6, 9.4), (0.35, 10.5), (0., 10.8)],
        8,
    );
    if s.near() {
        for x in [-6., 6.] {
            s.beam(DARK, Vec3::new(x, 8.8, 1.), Vec3::new(x, 9., 4.6), 0.24);
            s.block(OAK, [x, 2.2, 1.1, 1.8], 8.4, 8.7);
        }
    }
}

/// Saint John's corner: five sides, pointed out at the country, with guns on top.
fn bastion(s: &mut Site) {
    let ring: Vec<Vec2> = [
        (-212., -3.),
        (-212., 6.),
        (-206., 20.),
        (-228., 28.),
        (-244., 8.),
        (-233., -4.),
    ]
    .map(Vec2::from)
    .to_vec();
    s.polygon(OLD, &ring, 0., 6.4);
    let brim: Vec<Vec2> = ring
        .iter()
        .map(|p| *p + 0.4 * (*p - Vec2::new(-224., 9.)).normalize())
        .collect();
    s.polygon(STONE_GREY, &brim, 6.2, 6.7);
    for i in 1..5 {
        s.merlons(
            STONE_GREY,
            [ring[i], ring[(i + 1) % 6]],
            6.6,
            3.6,
            [2.2, 1., 1.4],
        );
    }
    for (x, z, dx, dz) in [(-218., 20., 0.4, 3.4), (-234., 16., -2.8, 2.2)] {
        s.beam(
            DARK,
            Vec3::new(x, 7.4, z),
            Vec3::new(x + dx, 7.7, z + dz),
            0.28,
        );
    }
}
