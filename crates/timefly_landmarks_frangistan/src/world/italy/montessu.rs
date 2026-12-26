//! Montessu in Sardinia: a hillside bent like a theatre, with the doors of forty tombs that people
//! called fairy houses. `+x` runs south, out of the hollow, and `+z` west.
use super::*;

const ROCK: Colour = [176, 150, 124];
const DEEP: Colour = [156, 128, 104];
const TURF: Colour = [138, 140, 88];
const OCHRE: Colour = [158, 74, 54];
/// The hollow: its middle and how far its cliff stands from there.
const MID: Vec2 = Vec2::new(14., 0.);
const CLIFF: f32 = 34.;
const TALL: f32 = 7.6;
/// The great tombs stand at the two ends of the cliff, face to face.
const END: f32 = 0.56 * PI;

/// How high the ground lies `r` from the middle of the hollow, level behind the cliff and then
/// falling away.
fn top(r: f32) -> f32 {
    8. - 0.42 * (r - CLIFF - 6.).max(0.) + 0.35 * (0.5 * r).sin()
}

/// The hill's rock, less than nothing inside: a cliff with a ledge half way up, round the hollow.
fn hill(p: Vec3) -> f32 {
    let q = p.xz() - MID;
    let (r, a) = (q.length(), q.to_angle());
    let rough = 0.4 + 0.25 * (23. * a + p.y).sin() + 0.2 * (41. * a - 1.7 * p.y).sin();
    let ledge = 2.7 * ((p.y - 3.6) / 0.5).clamp(0., 1.);
    let face = CLIFF + 0.3 + rough + 0.08 * p.y + ledge - r;
    let end = p.x - MID.x + 0.1 + 0.7 * p.y;
    face.max(p.y - top(r) - 0.3 * (9. * a).sin()).max(end)
}

pub(super) fn houses(s: &mut Site) {
    let shut = s.phase == Some("shut");
    s.with_finish(Finish::Stone, |s| {
        let cell = [1.1, 1.9, 3.2][s.steps(0, 1, 2)];
        let (lo, hi) = (Vec3::new(-48., 0., -62.), Vec3::new(17., 10., 62.));
        s.rock_skin(hill, [lo, hi], cell, [DEEP, ROCK, ROCK], Some((3., TURF)));
        s.solid_rock(Vec2::new(48., 62.), 10., 3., hill);
        // Scrub on the slopes behind.
        for i in 0..s.steps(46, 30, 16) {
            let a = PI + 0.94 * (spread(i) - 0.5) * PI;
            let r = CLIFF + 7. + 14. * spread(i * 3 + 1);
            let p = MID + Vec2::from_angle(a) * r;
            let lo = top(r) - 0.6;
            let r = 0.9 + spread(i * 5 + 2);
            let bush = [(r, lo), (0.9 * r, lo + r), (0., lo + 1.5 * r)];
            s.roundel(SCRUB, p.into(), &bush);
        }
        doors(s, shut);
        for side in [-1., 1.] {
            great(s, side, shut);
        }
        let n = s.steps(26, 12, 6);
        s.strewn(ROCK, [10., 0., 44., 40.], 0., n, 0.9);
    });
}

/// Small square doors in the cliff, on two levels, some with a carved frame.
fn doors(s: &mut Site, shut: bool) {
    for i in 0..30 {
        let a = PI + 1.6 * END * ((i as f32 + 0.5) / 30. - 0.5);
        let out = Vec2::from_angle(a);
        let low = i % 2 == 0;
        let (r, y) = if low {
            (CLIFF - 0.3, 0.7 + spread(i))
        } else {
            (CLIFF + 2.2, TALL * 0.6 + 0.6 * spread(i))
        };
        s.placed(MID + out * r, a, |s| {
            // A frame cut back into the rock.
            s.block(ROCK, [0.9, 0., 1.8, 2.6], (y - 1.).max(0.), y + 1.9);
            let door = [(-0.42, 0.), (0.42, 0.), (0.42, 0.9), (-0.42, 0.9)].map(Vec2::from);
            let frame = [(-0.8, -0.2), (0.8, -0.2), (0.8, 1.3), (-0.8, 1.3)].map(Vec2::from);
            let way = Vec2::NEG_X;
            s.relief(DEEP, Vec3::new(0., y, 0.), way, &frame, 0.05);
            let c = if shut { WORN } else { DARK };
            s.relief(c, Vec3::new(-0.05, y, 0.), way, &door, 0.05);
        });
    }
}

/// A great tomb: an open front with three ways in, a long room and a small one behind, with
/// spirals and a false door in red on the wall.
fn great(s: &mut Site, side: f32, shut: bool) {
    let p = MID + Vec2::new(CLIFF * 0.1, side * (CLIFF - 4.));
    // `+x` here runs from the hollow into the rock.
    s.placed(p, side * 0.5 * PI, |s| {
        let floor = 0.62;
        let high = floor + 2.3;
        let [l, w] = [9.6, 7.];
        s.block(DEEP, [5.6, 0., l + 1., w], 0., floor);
        // Three ways through the front.
        s.gateway(
            ROCK,
            Vec2::new(0.6, 0.),
            [0., high + 0.1],
            [w + 5., 1.2],
            &[
                [-2.2, 1.1, floor + 1.5],
                [0., 1.5, floor + 1.9],
                [2.2, 1.1, floor + 1.5],
            ],
        );
        for v in [-1., 1.] {
            s.block(ROCK, [6., v * 4.6, 10.4, 2.8], 0., high);
        }
        // The wall between the two rooms, with a small door.
        s.gateway(
            ROCK,
            Vec2::new(6.4, 0.),
            [0., high],
            [w, 0.8],
            &[[0., 1.2, floor + 1.6]],
        );
        s.block(ROCK, [11.4, 0., 1.8, 12.], 0., high);
        s.taper(ROCK, [6., 0., 13., 12.4], high, TALL * 0.9, [10., 9.]);
        for (z, r) in [(-2.3, 0.5), (2.3, 0.5)] {
            let ring: Vec<_> = (0..14).map(|i| radial(i, 14) * r).collect();
            let at = Vec3::new(6., floor + 1.4, z);
            s.relief(OCHRE, at, Vec2::NEG_X, &ring, 0.03);
            let small: Vec<_> = ring.iter().map(|p| *p * 0.55).collect();
            s.relief(ROCK, at - Vec3::X * 0.03, Vec2::NEG_X, &small, 0.03);
        }
        let frame = [(-0.6, 0.), (0.6, 0.), (0.6, 1.5), (-0.6, 1.5)].map(Vec2::from);
        s.relief(
            OCHRE,
            Vec3::new(10.5, floor + 0.2, 0.),
            Vec2::NEG_X,
            &frame,
            0.03,
        );
        for z in [-2.4, 2.4] {
            s.block(DEEP, [8.8, z, 3., 1.4], floor, floor + 0.35);
        }
        if shut {
            s.block(WORN, [-0.4, 0., 0.4, 1.9], 0., floor + 2.1);
        }
        // Standing stones bend out before the front.
        for i in 0..6 {
            let v = 1.3 * i as f32 - 3.25;
            let u = -3.2 - 0.35 * (9. - v * v).max(0.).sqrt();
            let h = 0.9 + 0.7 * spread(i);
            s.taper(ROCK, [u, 1.6 * v, 0.6, 0.8], 0., h, [0.3, 0.5]);
        }
    });
}
