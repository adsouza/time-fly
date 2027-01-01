//! Creatures who aren't in a hurry.
use super::*;

const LAKE: Colour = [66, 112, 92];

/// The edge of Jellyfish Lake, off the map, going round.
const EDGE: [(f32, f32); 32] = [
    (-184., -24.),
    (-187., 1.),
    (-174., -15.),
    (-156., -33.),
    (-144., -56.),
    (-138., -83.),
    (-152., -104.),
    (-117., -101.),
    (-70., -72.),
    (-19., -75.),
    (43., -43.),
    (100., -37.),
    (145., -45.),
    (189., -52.),
    (208., -22.),
    (256., 7.),
    (271., 29.),
    (252., 67.),
    (195., 92.),
    (101., 78.),
    (89., 56.),
    (67., 59.),
    (45., 91.),
    (15., 108.),
    (-29., 106.),
    (-52., 93.),
    (-99., 106.),
    (-139., 101.),
    (-145., 80.),
    (-158., 68.),
    (-183., 61.),
    (-186., 20.),
];

/// How far `p` is from the lake's edge, less than nothing when it's in the lake.
fn wet(p: Vec2) -> f32 {
    let mut best = f32::MAX;
    let mut inside = false;
    for (i, a) in EDGE.iter().enumerate() {
        let a = Vec2::from(*a);
        let b = Vec2::from(EDGE[(i + 1) % EDGE.len()]);
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0., 1.);
        best = best.min((p - a - t * ab).length());
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + ab.x * (p.y - a.y) / ab.y {
            inside = !inside;
        }
    }
    if inside { -best } else { best }
}

/// Jellyfish Lake: twelve million of them, and none of them minds.
pub(super) fn jellyfish(s: &mut Site) {
    let phase = s.phase.unwrap_or("back");
    let half = [380., 270.];
    let shift = Vec2::new(-42., 0.);
    let high = |p: Vec2| {
        let d = wet(p - shift);
        let bump = 6. * (0.05 * p.x + 1.).sin() * (0.043 * p.y).cos();
        (34. + 2. * bump) * ease(-1., 74., d)
    };
    ground(s, half, [112, 80], high, |p, y, steep| {
        if y < 0.05 {
            let deep = -wet(p - shift);
            tone(LAKE, (16. - 0.4 * deep.min(60.)) as i32)
        } else if steep > 1.4 {
            [156, 152, 138]
        } else {
            tone(
                [72, 102, 54],
                (12. * (0.11 * p.x + 0.13 * p.y).sin()) as i32,
            )
        }
    });
    for i in 0..s.steps(620, 420, 200) {
        let p = Vec2::new(2. * odd(i + 11) - 1., 2. * odd(i + 911) - 1.) * Vec2::from(half);
        let d = wet(p - shift);
        if d > 3. && (p / Vec2::from(half)).length() < 0.78 {
            let c = tone(LEAF, (30. * odd(i + 1811)) as i32 - 15);
            tree(s, c, p, high(p), 9. + 8. * odd(i + 2711));
        }
    }
    // The rest of the wood, which is only the tops, because you can't see in.
    for i in 0..s.steps(900, 640, 320) {
        let p = Vec2::new(2. * odd(i + 71) - 1., 2. * odd(i + 1371) - 1.) * Vec2::from(half);
        let r = 4. + 4.5 * odd(i + 2171);
        if wet(p - shift) > 0.7 * r && (p / Vec2::from(half)).length() < 0.78 {
            let c = tone([72, 108, 54], (34. * odd(i + 3171)) as i32 - 17);
            s.boulder(c, p, high(p) + 0.3 * r, r);
        }
    }
    // They follow the sun across, all together, and then they follow it back.
    let sun = Vec2::new(60., -6.) + shift;
    for i in 0..s.steps(420, 260, 90) {
        let a = Vec2::from_angle(TAU * odd(i + 21)) * odd(i + 321).sqrt();
        let p = sun + a * Vec2::new(110., 42.);
        if wet(p - shift) < -5. {
            let r = 0.5 + 0.5 * odd(i + 621);
            let c = tone([222, 156, 82], (30. * odd(i + 921)) as i32 - 15);
            s.post(
                c,
                p,
                &[
                    (r, LOW - 0.3),
                    (0.8 * r, LOW + 0.24),
                    (0., LOW + 0.5 * r + 0.1),
                ],
                7,
            );
        }
    }
    let dock = Vec2::new(-134., -88.) + shift;
    if phase != "quiet" {
        let wood = [168, 146, 116];
        s.placed(dock, 0.9, |s| {
            s.block(wood, [2., 0., 16., 3.], 0.9, 1.2);
            s.block(wood, [12., 0., 7., 7.], 0.9, 1.2);
            for x in [-4., 4., 9., 15.] {
                for z in [-1.4, 1.4] {
                    s.block(OAK, [x, z, 0.24, 0.24], 0., 1.5);
                }
            }
            folk(s, &[(11., 1.), (13., -2.), (10., -2.), (2., 0.4)], 1.2);
        });
        // And up the steps, holding on to the rope. That's how you get in.
        for i in 0..18 {
            let p = dock + Vec2::from_angle(0.9 + PI) * (7. + 1.7 * i as f32);
            let y = high(p) + LOW;
            s.block(wood, [p.x, p.y, 1.8, 1.8], y - 0.8, y + 0.16);
        }
    }
    let who: &[(f32, f32)] = match phase {
        "swim" => &[(10., -14.), (13., -12.)],
        "back" => &[
            (10., -14.),
            (13., -12.),
            (-6., 4.),
            (-9., 6.),
            (24., 8.),
            (40., -8.),
            (42., -6.),
        ],
        _ => &[],
    };
    for (i, (x, z)) in who.iter().enumerate() {
        swimmer(s, Vec2::new(*x, *z), 1.3 * i as f32);
    }
}

/// Somebody lying on the water with their face in it. They're all right. They're looking.
fn swimmer(s: &mut Site, p: Vec2, turn: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        s.block([62, 92, 142], [0., 0., 0.8, 0.5], LOW - 0.2, LOW + 0.2);
        s.block([186, 142, 112], [0.6, 0., 0.3, 0.3], LOW - 0.1, LOW + 0.24);
        s.block([226, 92, 72], [0.62, 0.2, 0.06, 0.06], LOW, LOW + 0.6);
        for z in [-0.15, 0.15] {
            s.block([186, 142, 112], [-0.8, z, 0.9, 0.18], LOW - 0.2, LOW + 0.1);
            s.block([236, 196, 82], [-1.4, z, 0.5, 0.24], LOW - 0.1, LOW + 0.14);
        }
    });
}

/// A giant tortoise, `k` metres long, thinking about going along `+x`.
fn tortoise(s: &mut Site, p: Vec2, turn: f32, lo: f32, k: f32, out: bool) {
    s.placed(p, turn, |s| {
        let shell = tone([82, 78, 70], (17. * (3. * p.x).sin()) as i32);
        s.post(
            shell,
            Vec2::ZERO,
            &[
                (0.46 * k, lo + 0.16 * k),
                (0.5 * k, lo + 0.26 * k),
                (0.42 * k, lo + 0.46 * k),
                (0.22 * k, lo + 0.6 * k),
                (0., lo + 0.63 * k),
            ],
            if s.full() { 10 } else { 7 },
        );
        if !s.near() {
            return;
        }
        let skin = [106, 100, 90];
        for x in [-0.32, 0.32] {
            for z in [-0.3, 0.3] {
                s.block(
                    skin,
                    [x * k, z * k, 0.2 * k, 0.18 * k],
                    lo - 0.1,
                    lo + 0.24 * k,
                );
            }
        }
        if out {
            let neck = Vec3::new(0.42 * k, lo + 0.3 * k, 0.);
            let head = Vec3::new(0.76 * k, lo + 0.52 * k, 0.);
            s.rod(skin, neck, head, 0.06 * k);
            s.block(
                skin,
                [0.8 * k, 0., 0.22 * k, 0.14 * k],
                lo + 0.45 * k,
                lo + 0.6 * k,
            );
        }
    });
}

/// Aldabra: a hundred thousand tortoises, and hardly anybody to say good morning to. The sea's at `-x`.
pub(super) fn tortoises(s: &mut Site) {
    let phase = s.phase.unwrap_or("science");
    let half = [170., 140.];
    let edge = |p: Vec2| p.x + 74. + 8. * (0.04 * p.y).sin();
    let high = |p: Vec2| {
        let d = edge(p);
        2.4 * ease(0., 16., d) + 0.5 * (0.07 * p.y).sin() * ease(30., 60., d)
    };
    ground(s, half, [112, 92], high, |p, _, _| {
        let d = edge(p);
        if d < 1. {
            if d < -26. {
                [84, 152, 166]
            } else {
                [142, 198, 190]
            }
        } else if d < 30. {
            [242, 236, 216]
        } else {
            let k = (0.13 * p.x).sin() * (0.11 * p.y).cos();
            // Tortoises have mown it. It takes them all day and then they start again.
            mix([140, 160, 94], [166, 160, 142], -1.5 * k - 0.2)
        }
    });
    let ok = |p: Vec2| (p / Vec2::from(half)).length() < 0.76 && edge(p) > 14.;
    let house = |p: Vec2| phase != "quiet" && p.x.abs() < 40. && p.y.abs() < 24.;
    for i in 0..s.steps(120, 80, 34) {
        let p = Vec2::new(-90. + 220. * odd(i + 2), -106. + 212. * odd(i + 402));
        if !ok(p) || house(p) || (p.y.abs() < 30. && p.x < 60.) {
            continue;
        }
        if edge(p) < 46. {
            palm(s, p, high(p) - 0.1, 9. + 6. * odd(i + 802));
        } else {
            tree(
                s,
                tone([92, 122, 72], 8),
                p,
                high(p),
                4. + 3. * odd(i + 802),
            );
        }
    }
    let n = match phase {
        "quiet" => 90,
        "camp" => 5,
        _ => 84,
    };
    for i in 0..n {
        let p = Vec2::new(-52. + 150. * odd(i + 4), -62. + 124. * odd(i + 604));
        if ok(p) && !house(p) && (s.near() || i % 2 == 0) {
            let k = 0.8 + 0.5 * odd(i + 904);
            tortoise(
                s,
                p,
                TAU * odd(i + 1204),
                high(p) + LOW - 0.1,
                k,
                i % 4 != 0,
            );
        }
    }
    // In the shade of the only tree, all of them, in the order they got there.
    let shade = Vec2::new(18., 40.);
    tree(s, LEAF, shade, high(shade), 9.);
    let k = if phase == "camp" { 2 } else { 9 };
    for i in 0..k {
        let a = Vec2::from_angle(TAU * i as f32 / 9.);
        let p = shade + (2. + 1.1 * (i % 3) as f32) * a;
        tortoise(
            s,
            p,
            a.to_angle() + PI,
            high(p) + LOW - 0.1,
            1.1,
            i % 2 == 0,
        );
    }
    let g = 2.4 + LOW;
    match phase {
        "camp" => {
            for (x, z) in [(-22., -12.), (2., -14.), (26., -10.)] {
                cottage(
                    s,
                    [[196, 180, 148], [152, 128, 92]],
                    [x, z, 10., 6.],
                    g,
                    2.6,
                );
            }
            // Upside down, in rows. You keep them like that till the ship comes. I don't like this one.
            for i in 0..12 {
                let p = Vec2::new(-26. + 2. * (i % 6) as f32, 8. + 2.2 * (i / 6) as f32);
                let ring = [(0., g - 0.3), (0.42, g), (0.52, g + 0.3), (0.48, g + 0.4)];
                s.post([92, 88, 78], p, &ring, 8);
                s.post([176, 162, 122], p, &[(0.44, g + 0.38), (0.3, g + 0.48)], 8);
            }
            folk(s, &[(-14., 9.), (-12., 11.), (4., -6.)], g);
            launch(s, OAK, Vec2::new(-92., 6.), 0.2, LOW, &[(0., 0.)]);
            s.placed(Vec2::new(-68., 14.), 0.3, |s| canoe(s, 7., 1.2, false));
        }
        "science" => {
            station(s, g);
        }
        _ => {}
    }
}

fn station(s: &mut Site, g: f32) {
    for (x, z, l) in [
        (-24., -10., 16.),
        (0., -13., 18.),
        (25., -9., 14.),
        (-10., 14., 14.),
    ] {
        for q in [-0.4, 0.4] {
            s.block([176, 170, 158], [x + q * l, z, 0.6, 6.], g - 1., g + 0.7);
        }
        cottage(s, [LIME, [112, 142, 122]], [x, z, l, 7.], g + 0.7, 2.8);
    }
    s.block([54, 68, 104], [30., 12., 12., 5.], g + 1., g + 1.2);
    for x in [25., 35.] {
        s.block(OAK, [x, 12., 0.3, 4.], g - 0.4, g + 1.);
    }
    s.block(SOOT, [12., -4., 0.2, 0.2], g - 0.4, g + 11.);
    // Measuring one. It hasn't noticed yet.
    tortoise(s, Vec2::new(-34., 22.), 0.4, g - 0.2, 1.3, true);
    folk(s, &[(-35., 23.4), (-33., 23.), (10., 6.), (-50., -2.)], g);
    launch(s, LIME, Vec2::new(-90., 8.), 0.2, LOW, &[(0., 0.)]);
}
