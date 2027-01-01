//! Birka, a town of the Vikings on an island. They had silver from Baghdad and silk from further, and the
//! streets were made of planks because of the mud. `+x` is east and `+z` south, where the fort's hill is.
use super::*;

const REED: Colour = [176, 156, 108];
const CLAY: Colour = [198, 178, 142];
const HILL: Vec2 = Vec2::new(-26., 122.);

pub(super) fn town(s: &mut Site) {
    let phase = s.phase;
    let busy = phase == Some("town");
    s.placed(HILL, 0., |s| {
        s.mound(
            GRASS,
            &[(62., 0.), (52., 2.6), (36., 7.), (20., 9.), (0., 9.6)],
            5.,
        );
        for (a, r, h) in [
            (0.3, 40., 3.),
            (1.7, 36., 3.4),
            (2.8, 46., 2.4),
            (4.1, 38., 3.),
            (5.2, 34., 2.8),
        ] {
            let v = Vec2::from_angle(a);
            s.boulder(STONE, r * v, 9.4 - 0.19 * r, h);
        }
    });
    rampart(s, busy);
    if busy {
        houses(s);
        ships(s);
        folk(
            s,
            &[
                (-40., -60.),
                (-41., -58.),
                (0., -90.),
                (2., -91.),
                (20., -40.),
                (-70., -100.),
                (-72., -98.),
                (30., -120.),
            ],
            0.64,
        );
    } else {
        // The ground's black where the town was, from all the dinners.
        s.block([98, 104, 66], [-20., -86., 96., 120.], 0., 0.63);
        for i in 0..9 {
            let p = Vec2::new(
                -52. + 11. * (i % 4) as f32 + 3. * (i / 4) as f32,
                -130. + 36. * (i / 4) as f32,
            );
            sheep(s, p, i);
        }
    }
    graves(s, if busy { 22 } else { 44 });
    if phase == Some("cross") {
        // Ansgar's cross, for the monk who came in 829 and was sent away again, twice.
        s.placed(HILL, 0., |s| {
            s.block(STONE, [0., 0., 3., 3.], 9., 10.6);
            s.block(STONE, [0., 0., 0.8, 0.6], 10.4, 15.6);
            s.block(STONE, [0., 0., 3., 0.6], 13.3, 14.2);
        });
        folk(
            s,
            &[(-40., -60.), (-41., -58.), (-38., -59.), (-39., -62.)],
            0.64,
        );
    }
}

/// A bank of earth round the town's back, with a fence and towers on it, and a stone one on the hill.
fn rampart(s: &mut Site, new: bool) {
    let at = |t: f32| Vec2::new(-30., -84.) + Vec2::from_angle(t) * Vec2::new(82., 90.);
    let n = s.steps(26, 16, 10);
    let step = 2.7 / n as f32;
    for i in 0..n {
        // A gap for the gate.
        if (n / 2..n / 2 + 1 + n / 20).contains(&i) {
            continue;
        }
        let [a, b] = [i as f32, i as f32 + 1.].map(|k| at(-1.45 + k * step));
        let h = if new { 2.8 } else { 1.7 };
        s.placed(0.5 * (a + b), (b - a).to_angle(), |s| {
            let l = a.distance(b) + 1.6;
            s.taper(GRASS, [0., 0., l, 9.], 0., h, [l, 2.6]);
            if new {
                s.block(LOG, [0., 0., l, 0.5], h - 0.1, h + 2.2);
            }
        });
        if new && i % (n / 5) == 1 {
            s.block(LOG, [a.x, a.y, 5., 5.], 0., 7.4);
            s.hipped(REED, [a.x, a.y, 6.2, 6.2], [8.6, 11.]);
            for (x, z) in [(-2.2, -2.2), (2.2, -2.2), (2.2, 2.2), (-2.2, 2.2)] {
                s.block(OAK, [a.x + x, a.y + z, 0.4, 0.4], 7.3, 8.7);
            }
        }
    }
    s.placed(HILL, 0., |s| {
        let n = s.steps(18, 12, 8);
        for i in 0..n {
            if i == n / 4 {
                continue;
            }
            // Open where the cliff is, as nobody could climb it.
            let v = Vec2::from_angle(-2.2 + 4.6 * i as f32 / n as f32);
            let l = 4.6 * 27. / n as f32 + 1.6;
            s.placed(27. * v, facing(v), |s| {
                s.taper(
                    STONE,
                    [0., 0., l, 5.],
                    7.,
                    if new { 10.8 } else { 9.8 },
                    [l, 1.8],
                );
                if new {
                    s.block(LOG, [0., 0., l, 0.5], 10.7, 12.8);
                }
            });
        }
        if new {
            // The warriors' hall.
            hall(s, Vec2::new(-6., -4.), 0.3, 19., 9.5);
        }
    });
}

/// A long house with bent walls and a roof of reed.
fn hall(s: &mut Site, p: Vec2, turn: f32, l: f32, w: f32) {
    let lo = if p.y > -10. { 8.8 } else { 0. };
    s.placed(p, turn, |s| {
        s.block(CLAY, [0., 0., l, w - 1.4], lo, lo + 2.6);
        s.gabled(CLAY, [0., 0., l, w - 1.4], [lo + 2.5, lo + 5.4]);
        s.ridged(REED, [0., 0., l + 0.8, w], lo + 2., 0.5 * w + 0.6);
        if s.near() {
            s.square_pane(
                OAK,
                Vec3::new(0.2 * l, lo + 0.2, 0.5 * w - 0.66),
                Vec2::Y,
                [1.2, 1.9],
            );
            for e in [-1., 1.] {
                for side in [-1., 1.] {
                    let y = lo + 2.4 + 0.5 * w;
                    s.beam(
                        OAK,
                        Vec3::new(e * (0.5 * l + 0.4), y, 0.5 * side),
                        Vec3::new(e * (0.5 * l + 0.4), y + 1.4, -0.6 * side),
                        0.1,
                    );
                }
            }
        }
    });
}

fn houses(s: &mut Site) {
    for z in [-150., -122., -94., -66., -38.] {
        s.block(LOG, [-32., z + 12., 112., 2.4], 0., 0.64);
    }
    s.block(LOG, [-34., -84., 2.6, 156.], 0., 0.65);
    for j in 0..5 {
        for i in 0..7 {
            let k = i + 7 * j;
            let p = Vec2::new(
                -84. + 16.4 * i as f32,
                -148. + 28. * j as f32 + 1.6 * (k % 3) as f32,
            );
            let inside = ((p.x + 30.) / 70.).powi(2) + ((p.y + 84.) / 78.).powi(2);
            if (p.x + 34.).abs() < 6. || (inside > 1. && p.x > -40.) {
                continue;
            }
            hall(
                s,
                p,
                0.5 * PI + 0.05 * ((k * 5 % 7) as f32 - 3.),
                11. + (k % 4) as f32,
                5.6,
            );
            if k % 2 == 0 && s.near() {
                s.block(REED, [p.x + 6.6, p.y + 4., 3.4, 3.], 0.4, 2.2);
            }
        }
    }
}

/// Ships pulled up on the shore, with their masts down or up.
fn ships(s: &mut Site) {
    for i in 0..5 {
        s.placed(
            Vec2::new(-110., -140. + 27. * i as f32),
            0.12 * (i as f32 - 2.),
            |s| {
                let l = 16. + 2. * (i % 3) as f32;
                for side in [-1., 1.] {
                    for k in 0..6 {
                        let x = |k: usize| l * (k as f32 / 6. - 0.5);
                        let z =
                            |k: usize| side * 1.9 * (1. - (2. * x(k) / l).powi(2)).max(0.).sqrt();
                        let y = |k: usize| 1.5 + 1.9 * (2. * x(k) / l).powi(4);
                        s.beam(
                            OAK,
                            Vec3::new(x(k), y(k), z(k)),
                            Vec3::new(x(k + 1), y(k + 1), z(k + 1)),
                            0.22,
                        );
                        s.beam(
                            OAK,
                            Vec3::new(x(k), y(k) - 0.6, 0.72 * z(k)),
                            Vec3::new(x(k + 1), y(k + 1) - 0.6, 0.72 * z(k + 1)),
                            0.3,
                        );
                    }
                }
                s.block(LOG, [0., 0., 0.72 * l, 2.2], 0.5, 0.95);
                if i % 2 == 0 {
                    s.block(OAK, [0., 0., 0.26, 0.26], 0.8, 9.6);
                    s.beam(
                        [188, 84, 66],
                        Vec3::new(0., 8.6, -3.4),
                        Vec3::new(0., 8.6, 3.4),
                        0.36,
                    );
                }
            },
        );
    }
}

/// The small round hills where they put people, hundreds of them, outside the bank.
fn graves(s: &mut Site, n: usize) {
    for i in 0..n {
        let (row, k) = (i / 11, i % 11);
        let p = Vec2::new(
            66. + 9. * row as f32 + 2. * (k % 2) as f32,
            -170. + 17. * k as f32 + 5. * (row % 2) as f32,
        );
        let r = 2.4 + 0.5 * ((i * 7) % 4) as f32;
        s.post(
            [124, 150, 88],
            p,
            &[(r, 0.), (0.72 * r, 1.1), (0., 1.7)],
            s.steps(9, 7, 5),
        );
    }
}
