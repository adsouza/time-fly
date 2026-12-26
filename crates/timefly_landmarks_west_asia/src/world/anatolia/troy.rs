//! Troy: nine towns one on top of another on a low hill, and the wooden horse at today's gate.
use super::*;

/// An ellipse's outline, `n` points round.
fn oval(half: Vec2, n: usize) -> Vec<Vec2> {
    (0..n).map(|i| radial(i, n) * half).collect()
}

/// The hill the towns stand on, in steps up to the middle.
fn hill(s: &mut Site, c: Colour, steps: &[([f32; 2], f32)]) {
    let n = s.steps(40, 24, 14);
    for &(half, top) in steps {
        s.polygon(c, &oval(half.into(), n), 0., top);
    }
}

/// A wall round the hill in straight lengths, open at the gates.
fn circuit(
    s: &mut Site,
    c: Colour,
    half: Vec2,
    [lo, hi]: [f32; 2],
    width: f32,
    n: usize,
    gates: &[usize],
) {
    for i in 0..n {
        if !gates.contains(&i) {
            let (a, b) = (radial(i, n) * half, radial(i + 1, n) * half);
            let more = (b - a).normalize() * 0.3 * width;
            segment(&mut s.m, c, a - more, b + more, lo, hi, width);
        }
    }
}

/// A long hall with a porch, its flat roof of clay.
fn megaron(s: &mut Site, wall: Colour, [l, w]: [f32; 2], lo: f32, h: f32) {
    let t = 1.;
    s.with_finish(Finish::Plaster, |s| {
        for z in [-1., 1.] {
            s.block(wall, [0., z * 0.5 * (w - t), l, t], lo, lo + h);
        }
        s.block(wall, [-0.5 * (l - t), 0., t, w - 2. * t], lo, lo + h);
        let side = 0.5 * (w - 2. * t - 2.2);
        for z in [-1., 1.] {
            let at = [0.5 * l - 0.24 * l, z * 0.5 * (side + 2.2), t, side];
            s.block(wall, at, lo, lo + h);
        }
        s.block(ROOF, [0., 0., l + 0.7, w + 0.7], lo + h, lo + h + 0.6);
    });
    for z in [-0.18, 0.18] {
        s.beam(
            TIMBER,
            Vec3::new(0.46 * l, lo, z * w),
            Vec3::new(0.46 * l, lo + h, z * w),
            0.22,
        );
    }
}

const MUD: Colour = [196, 168, 124];
const DAUB: Colour = [212, 190, 150];

pub(super) fn citadel(s: &mut Site) {
    match s.phase {
        Some("first") => first(s),
        Some("second") => second(s),
        Some("village") => village(s),
        Some("sixth") => sixth(s, false),
        Some("low") => sixth(s, true),
        Some("shrine") => {
            hill(s, SCRUB, &[([92., 70.], 1.2), ([74., 54.], 3.2)]);
            circuit(s, RUBBLE, Vec2::new(93., 71.), [0., 3.2], 4.2, 36, &GATES);
            s.placed(Vec2::new(26., -22.), 0., |s| {
                megaron(s, DAUB, [15., 7.5], 3.2, 4.2);
                s.block(ASHLAR, [15., 0., 3., 4.], 3.2, 4.4);
            });
        }
        Some("athena") => athena(s),
        Some("mound") => {
            hill(
                s,
                SCRUB,
                &[
                    ([98., 74.], 1.),
                    ([91., 68.], 2.3),
                    ([83., 61.], 3.7),
                    ([73., 53.], 5.),
                    ([60., 43.], 6.),
                    ([44., 30.], 6.7),
                ],
            );
        }
        _ => dug(s),
    }
}

/// The first village: a rough stone wall with a towered gate, and rows of long houses inside.
fn first(s: &mut Site) {
    hill(s, EARTH, &[([50., 42.], 0.9)]);
    let ring = Vec2::new(47., 39.);
    s.with_finish(Finish::Stone, |s| {
        circuit(s, RUBBLE, ring, [0., 3.4], 2.6, 28, &[6]);
        for i in [6, 7] {
            let p = radial(i, 28) * ring;
            s.taper(RUBBLE, [p.x, p.y, 6., 6.], 0., 5.4, [4.6, 4.6]);
        }
    });
    s.with_finish(Finish::Plaster, |s| {
        circuit(s, MUD, ring, [3.4, 5.4], 1.4, 28, &[6]);
    });
    for (i, z) in [-26_f32, -17.5, -9., -0.5, 8., 16.5, 25.]
        .into_iter()
        .enumerate()
    {
        let x = 4. * spread(i) - 2.;
        for side in [-1., 1.] {
            if z.abs() > 24. && side > 0. {
                continue;
            }
            s.placed(
                Vec2::new(x + side * 14.5, z),
                if side > 0. { PI } else { 0. },
                |s| {
                    megaron(s, MUD, [17., 6.4], 0.9, 3.);
                },
            );
        }
    }
}

/// The town Schliemann took for Priam's: a ramp of slabs up to the gate, and one great hall.
fn second(s: &mut Site) {
    let ring = Vec2::new(55., 50.);
    hill(s, EARTH, &[([54., 49.], 3.2)]);
    s.with_finish(Finish::Stone, |s| {
        let n = 24;
        for i in 0..n {
            if [4, 10].contains(&i) {
                continue;
            }
            let (a, b) = (radial(i, n) * ring, radial(i + 1, n) * ring);
            let mid = (a + b) * 0.5;
            let yaw = (b - a).to_angle();
            let long = (b - a).length() + 1.6;
            s.placed(mid, yaw, |s| {
                s.taper(RUBBLE, [0., 0., long, 5.], 0., 4.6, [long, 3.2])
            });
            if i % 3 == 0 {
                s.placed(mid, yaw, |s| {
                    s.taper(RUBBLE, [0., 0., 5., 8.], 0., 5., [4., 6.])
                });
            }
        }
    });
    s.with_finish(Finish::Plaster, |s| {
        circuit(s, MUD, ring, [4.6, 8.], 2.6, 24, &[4, 10]);
        for i in (0..24).filter(|i| i % 3 == 0) {
            let p = radial(i, 24).lerp(radial(i + 1, 24), 0.5) * ring;
            s.block(MUD, [p.x, p.y, 4.4, 4.4], 4.6, 9.6);
        }
    });
    // The gates: the ramp climbs to the south-western one.
    for i in [4, 10] {
        let way = radial(2 * i + 1, 48);
        let at = way * ring;
        s.placed(at, way.to_angle(), |s| {
            for z in [-1., 1.] {
                s.block(MUD, [-3., z * 5.4, 16., 2.2], 0., 7.4);
            }
            s.block(TIMBER, [-3., 0., 9., 11.], 6.6, 7.4);
            let n = s.steps(14, 7, 4);
            for k in 0..n {
                let t = (n - k) as f32 / n as f32;
                let deep = 19. / n as f32;
                let x = 2. + deep * (k as f32 + 0.5);
                s.block(ASHLAR, [x, 0., deep, 7.4], 0., (3.2 * t).max(0.61));
            }
            s.block(ASHLAR, [-5., 0., 14., 7.4], 0., 3.21);
        });
    }
    // The great hall with its round hearth, two lesser ones beside it, and a walled court.
    megaron(s, DAUB, [35., 13.], 3.2, 6.);
    for (z, l) in [(-13., 26.), (12.5, 24.)] {
        s.placed(Vec2::new(-3., z), 0., |s| {
            megaron(s, DAUB, [l, 8.], 3.2, 4.6)
        });
    }
    s.with_finish(Finish::Plaster, |s| {
        s.block(MUD, [25., 22., 1., 26.], 3.2, 6.);
        for z in [-29., 27.] {
            for i in 0..4 {
                let at = [11. * (i as f32 - 1.5), z, 9.4, 8.6];
                s.block(MUD, at, 3.2, 6.4);
                s.block(ROOF, [at[0], at[1], 10., 9.2], 6.4, 6.9);
            }
        }
    });
}

/// Small houses crowded along narrow lanes, on the ruins of the burnt town.
fn village(s: &mut Site) {
    hill(s, EARTH, &[([58., 52.], 2.4), ([50., 44.], 4.4)]);
    s.with_finish(Finish::Plaster, |s| {
        circuit(s, MUD, Vec2::new(52., 46.), [2., 6.6], 1.8, 26, &[5, 17]);
        let mut seed = 0;
        for row in -5..=5 {
            for k in -6..=6 {
                seed += 1;
                let p = Vec2::new(7.3 * k as f32, 7.6 * row as f32);
                if (p / Vec2::new(45., 39.)).length() > 0.98 || spread(seed) < 0.1 {
                    continue;
                }
                let size = Vec2::new(6.2 + spread(seed + 200), 4.6 + 1.1 * spread(seed + 400));
                let h = 2.7 + 0.9 * spread(seed + 600);
                s.block(MUD, [p.x, p.y, size.x, size.y], 4.4, 4.4 + h);
                s.block(
                    ROOF,
                    [p.x, p.y, size.x + 0.5, size.y + 0.5],
                    4.4 + h,
                    4.8 + h,
                );
                if s.near() {
                    s.block(DARK, [p.x, p.y + 0.5 * size.y, 0.9, 0.12], 4.4, 6.2);
                }
            }
        }
    });
}

const WALL: [f32; 2] = [96., 73.];
const GATES: [usize; 5] = [1, 8, 14, 21, 33];

/// The citadel of the great walls: five gates, towers, and halls on rising terraces. In its last
/// days (`low`) small houses crowded behind the patched walls.
fn sixth(s: &mut Site, low: bool) {
    let ring = Vec2::from(WALL);
    let n = 36;
    hill(
        s,
        EARTH,
        &[([93., 70.], 1.), ([66., 48.], 3.6), ([42., 29.], 6.4)],
    );
    s.with_finish(Finish::Stone, |s| {
        for i in (0..n).filter(|i| !GATES.contains(i)) {
            let (a, b) = (radial(i, n) * ring, radial(i + 1, n) * ring);
            let long = (b - a).length() + 1.4;
            // Each length stands a hand proud of the last, the saw teeth of Troy's walls.
            let jog = 0.3 * (i % 2) as f32;
            s.placed((a + b) * 0.5, (b - a).to_angle(), |s| {
                s.taper(ASHLAR, [0., jog, long, 4.9], 0., 5.6, [long, 3.4]);
                s.block(
                    ASHLAR,
                    [0., jog, long, 2.2],
                    5.6,
                    if low { 6.6 } else { 9. },
                );
            });
        }
        for (i, size) in [(2, 9.), (9, 10.), (15, 8.), (22, 8.), (32, 11.)] {
            let way = radial(i, n);
            let p = way * (ring + 2.5);
            s.placed(p, way.to_angle(), |s| {
                s.taper(
                    ASHLAR,
                    [0., 0., size, size],
                    0.,
                    7.,
                    [size - 1.4, size - 1.4],
                );
                s.block(ASHLAR, [0., 0., size - 1.6, size - 1.6], 7., 10.4);
            });
        }
        // Low walls hold up the terraces.
        for (half, lo, hi) in [([66.6, 48.6], 1., 3.9), ([42.6, 29.6], 3.6, 6.7)] {
            circuit(s, RUBBLE, half.into(), [lo - 1., hi], 1.2, 30, &[4, 12, 27]);
        }
    });
    s.with_finish(Finish::Plaster, |s| {
        for (i, (half, lo, count)) in [([80., 60.], 1., 13), ([54., 39.], 3.6, 9)]
            .into_iter()
            .enumerate()
        {
            for k in 0..count {
                let way = radial(2 * k + i, 2 * count);
                let p = way * Vec2::from(half);
                let size = [15. + 5. * spread(k + 20 * i), 9. + 2. * spread(k + 50)];
                s.placed(p, way.to_angle() + PI, |s| {
                    megaron(s, DAUB, size, lo, 5. + 1.6 * spread(k + 80));
                });
            }
        }
        s.placed(Vec2::ZERO, 0.2, |s| megaron(s, DAUB, [32., 15.], 6.4, 7.));
        if low {
            for i in 0..60 {
                let way = radial(i, 60);
                let gate = GATES.iter().any(|g| (i * 36 / 60).abs_diff(*g) < 1);
                if gate {
                    continue;
                }
                let p = way * Vec2::new(89., 66.);
                s.placed(p, way.to_angle(), |s| {
                    s.block(MUD, [0., 0., 4.6, 6.4], 1., 3.6 + 0.5 * spread(i));
                    s.block(ROOF, [0., 0., 5., 6.8], 3.6 + 0.5 * spread(i), 4.4);
                });
            }
        }
    });
}

/// Athena's temple in the city the Greeks and Romans rebuilt as Ilion.
const ATHENA: Temple = Temple {
    floor: [35.7, 16.4],
    columns: [12, 6],
    radius: 0.62,
    height: 6.6,
    order: Order::Doric,
    steps: (3, 0.4),
    walls: ([-13., 12.5], 4.7, 1.),
    porches: [3.6, 4.6],
    entablature: 1.9,
    rise: 2.6,
    tile: CLAY_TILE,
};

fn athena(s: &mut Site) {
    hill(s, EARTH, &[([98., 74.], 0.8)]);
    s.with_finish(Finish::Stone, |s| {
        s.block(ASHLAR, [16., -8., 104., 84.], 0., 5.4);
    });
    s.placed(Vec2::new(22., -10.), 0., |s| {
        ATHENA.whole(s, &PLAIN);
        s.m.raise(5.4);
    });
    s.block(ASHLAR, [54., -10., 6., 12.], 5.4, 7.);
    // Covered walks on three sides of the court.
    for (a, b, out) in [
        (Vec2::new(-32., -44.), Vec2::new(64., -44.), Vec2::NEG_Y),
        (Vec2::new(-32., 28.), Vec2::new(64., 28.), Vec2::Y),
        (Vec2::new(-30., -42.), Vec2::new(-30., 26.), Vec2::NEG_X),
    ] {
        let long = (b - a).length();
        let n = s.steps(
            (long / 2.7) as usize,
            (long / 5.4) as usize,
            (long / 11.) as usize,
        );
        for i in 0..=n {
            let p = a.lerp(b, i as f32 / n as f32);
            s.order_column(MARBLE, Order::Doric, p, 5.4, [0.34, 4.4], 1.);
        }
        let mid = (a + b) * 0.5 + out * 2.;
        let span = (b - a).abs() + out.abs() * 5. + Vec2::splat(0.8);
        s.block(MARBLE, [mid.x, mid.y, span.x, span.y], 9.8, 10.7);
        let wall = mid + out * 2.;
        let size = (b - a).abs() + out.abs() * 0.7;
        s.with_finish(Finish::Stone, |s| {
            s.block(ASHLAR, [wall.x, wall.y, size.x, size.y], 5.4, 9.8)
        });
        s.with_finish(Finish::RoofTile, |s| {
            let cap = (b - a).abs() + out.abs() * 0.3;
            s.taper(
                CLAY_TILE,
                [mid.x, mid.y, span.x + 0.5, span.y + 0.5],
                10.7,
                12.1,
                cap.into(),
            );
        });
    }
    // The council's little theatre, below on the south side.
    s.with_finish(Finish::Stone, |s| {
        s.block(ASHLAR, [30., 57., 24., 17.], 0., 6.4);
        s.block(ASHLAR, [-14., 55., 26., 12.], 0., 5.);
    });
    s.with_finish(Finish::RoofTile, |s| {
        s.taper(CLAY_TILE, [30., 57., 25., 18.], 6.4, 9.6, [16., 0.4]);
        s.taper(CLAY_TILE, [-14., 55., 27., 13.], 5., 7.6, [18., 0.4]);
    });
}

/// The hill today, cut by the diggers' great trench from north to south.
fn dug(s: &mut Site) {
    let n = s.steps(36, 24, 14);
    // Two halves of the hill, either side of the trench.
    for side in [-1., 1.] {
        for (half, top) in [
            ([97., 73.], 0.8),
            ([88., 64.], 2.2),
            ([74., 53.], 3.8),
            ([58., 41.], 5.2),
        ] {
            let half = Vec2::from(half);
            let cut = 14. + 3. * top;
            let line: Vec<_> = (0..=n / 2)
                .map(|i| Vec2::from_angle(PI * (i as f32 / (n / 2) as f32 - 0.5)) * half)
                .filter(|p| p.x > cut)
                .map(|p| Vec2::new(side * p.x, p.y))
                .collect();
            s.polygon(if top > 3. { EARTH } else { SCRUB }, &line, 0., top);
        }
    }
    s.with_finish(Finish::Stone, |s| {
        // The first village's long walls at the bottom of the trench.
        for i in 0..6 {
            s.broken(RUBBLE, [0., 6. * (i as f32 - 2.5), 22., 1.1], 0., 1.2);
        }
        // The great walls on the east and south, still up to 5 m high.
        for i in [34, 35, 0, 2, 3, 4, 5, 6, 7, 9, 10, 11] {
            let ring = Vec2::from(WALL) - 1.5;
            let (a, b) = (radial(i, 36) * ring, radial(i + 1, 36) * ring);
            let long = (b - a).length() + 1.;
            let h = 2.6 + 2.2 * spread(i);
            s.placed((a + b) * 0.5, (b - a).to_angle(), |s| {
                s.taper(
                    ASHLAR,
                    [0., 0.3 * (i % 2) as f32, long, 4.6],
                    0.,
                    h,
                    [long, 3.6],
                );
            });
        }
        let p = radial(2, 36) * (Vec2::from(WALL) - 1.5);
        s.taper(ASHLAR, [p.x, p.y, 8., 8.], 0., 5.4, [7., 7.]);
        // The second town's ramp of slabs, outside its gate.
        s.placed(Vec2::new(-26., 37.), 2.2, |s| {
            for k in 0..6 {
                let t = (6 - k) as f32 / 6.;
                s.block(ASHLAR, [2.6 * k as f32, 0., 2.6, 6.], 0., 5.4 * t);
            }
        });
        // House walls of many ages on the banks.
        for i in 0..22 {
            let way = radial(i, 22);
            if way.x.abs() < 0.42 {
                continue;
            }
            let p = way * Vec2::new(48., 32.);
            s.placed(p, way.to_angle(), |s| {
                let l = 8. + 6. * spread(i);
                s.broken(RUBBLE, [0., -3., l, 0.9], 5., 1.4);
                s.broken(RUBBLE, [0., 3., l, 0.9], 5., 1.2);
                s.broken(RUBBLE, [-0.5 * l, 0., 0.9, 6.], 5., 1.3);
            });
        }
        // The little theatre, and pieces of Athena's temple laid out.
        for i in 0..6 {
            let r = 6. + 1.1 * i as f32;
            let hi = 0.7 + 0.42 * i as f32;
            for k in 0..8 {
                let a = PI * (k as f32 + 0.5) / 8.;
                let p = Vec2::new(30., 59.) + Vec2::from_angle(-a) * r;
                let long = PI * r / 8. + 0.4;
                s.placed(p, FRAC_PI_2 - a, |s| {
                    s.block(ASHLAR, [0., 0., long, 1.2], 0., hi)
                });
            }
        }
    });
    for i in 0..7 {
        let p = Vec2::new(40. + 5. * i as f32, -46. + 3. * spread(i));
        s.fallen(MARBLE, p, Vec2::from_angle(spread(i + 5)), 2.2, 0.5, 3);
    }
}

/// The horse built for visitors in 1975, with a hut on its back.
pub(super) fn horse(s: &mut Site) {
    const OAK: Colour = [128, 88, 54];
    let floor = 0.64;
    s.block(EARTH, [0., 0., 14., 8.], 0., floor);
    // Legs on a wheeled frame.
    for z in [-1.5, 1.5] {
        s.block(TIMBER, [0., z, 9.4, 0.5], floor, floor + 0.6);
        for x in [-3., 3.] {
            s.beam(
                OAK,
                Vec3::new(x, floor + 0.5, z),
                Vec3::new(x * 0.93, 4.6, z),
                0.42,
            );
            s.beam(
                OAK,
                Vec3::new(x * 0.93, 4., z),
                Vec3::new(x * 0.8, 5.4, z),
                0.6,
            );
        }
    }
    s.with_finish(Finish::Timber, |s| {
        // The barrel of the body, of long planks, higher at the rump and shoulder.
        for (i, (w, lo, hi)) in [
            (2.6, 4.5, 5.),
            (3.6, 5., 5.7),
            (4., 5.7, 7.),
            (3.4, 7., 7.6),
            (2.4, 7.6, 7.95),
        ]
        .into_iter()
        .enumerate()
        {
            let l = 8.2 - 0.5 * (i as f32 - 2.).abs();
            s.block(OAK, [0., 0., l, w], lo, hi);
        }
        // The hut, with its windows and gable.
        s.block(OAK, [-0.9, 0., 4.2, 2.6], 7.95, 9.7);
        s.gable(TIMBER, [-0.9, 0., 4.9, 3.4], 9.7, 1.1);
        for x in [-2.2, -0.9, 0.4] {
            for z in [-1.32, 1.32] {
                s.block(DARK, [x, z, 0.7, 0.08], 8.5, 9.3);
            }
        }
        for x in [-2., 0., 2.] {
            for z in [-2.02, 2.02] {
                s.block(DARK, [x, z, 0.7, 0.08], 6., 6.7);
            }
        }
    });
    // Neck, mane and head.
    for (z, r) in [(-0.45, 0.75), (0.45, 0.75)] {
        s.beam(OAK, Vec3::new(3.2, 6.6, z), Vec3::new(5.3, 11., z), r);
    }
    s.beam(
        TIMBER,
        Vec3::new(2.7, 7.9, 0.),
        Vec3::new(4.7, 12.1, 0.),
        0.3,
    );
    s.loft(
        OAK,
        Vec3::new(6.9, 9.4, 0.),
        Vec3::new(5.2, 11.7, 0.),
        Vec2::new(1.3, 1.5),
    );
    for z in [-0.55, 0.55] {
        s.taper(OAK, [4.9, z, 0.5, 0.4], 11.7, 12.5, [0.1, 0.1]);
        s.block(DARK, [5.95, 1.4 * z, 0.35, 0.1], 10.9, 11.2);
    }
    s.beam(
        TIMBER,
        Vec3::new(-4.1, 7.4, 0.),
        Vec3::new(-5.2, 3.6, 0.),
        0.28,
    );
    // The ladder up into the belly.
    for z in [-0.45, 0.45] {
        s.beam(
            TIMBER,
            Vec3::new(-1.6, floor, z),
            Vec3::new(0.4, 4.6, z),
            0.08,
        );
    }
    for i in 1..10 {
        let t = i as f32 / 10.;
        let p = Vec3::new(-1.6 + 2. * t, floor + 3.96 * t, 0.);
        s.beam(TIMBER, p - Vec3::Z * 0.45, p + Vec3::Z * 0.45, 0.05);
    }
}
