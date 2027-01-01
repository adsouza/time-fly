//! Places that are mostly water, with somebody up to their knees in it.
use super::*;

const DEEP: Colour = [58, 82, 78];
const SAND: Colour = [222, 204, 160];

/// The Okavango, which is a river that's gone the wrong way and doesn't mind. `+x` is east.
pub(super) fn okavango(s: &mut Site) {
    let phase = s.phase.unwrap_or("reserve");
    let isles: [(f32, f32, f32, f32); 5] = [
        (30., 22., 62., 34.),
        (-84., -38., 30., 20.),
        (64., -62., 34., 17.),
        (-66., 60., 28., 17.),
        (-10., -70., 18., 12.),
    ];
    let isle = |p: Vec2| {
        isles
            .iter()
            .map(|&(x, z, l, w)| ((p - Vec2::new(x, z)) / Vec2::new(l, w)).length())
            .fold(f32::MAX, f32::min)
    };
    let high = |p: Vec2| 1.7 * ease(1.05, 0.78, isle(p));
    ground(s, [170., 126.], [112, 84], high, |p, _, _| match isle(p) {
        // It's salt. The trees have drunk everything else.
        d if d < 0.4 => LIME,
        d if d < 0.78 => [196, 178, 116],
        d if d < 1.04 => [104, 128, 68],
        _ if (0.05 * p.x + 1.4 * (0.04 * p.y).sin()).sin() * (0.06 * p.y).cos() > 0.1 => {
            [92, 126, 72]
        }
        _ => DEEP,
    });
    // Palms and big dark trees, round the edge where the water's still all right.
    for (k, &(x, z, l, w)) in isles.iter().enumerate() {
        let n = if k == 0 { 26 } else { 9 };
        for i in 0..s.steps(n, 2 * n / 3, n / 3) {
            let a = Vec2::from_angle(TAU * (i as f32 + 0.5 * odd(i + 9 * k)) / n as f32);
            let p = Vec2::new(x, z) + a * Vec2::new(l, w) * (0.76 + 0.12 * odd(i + 50 * k));
            if i % 3 == 0 {
                palm(s, p, high(p) + 0.4, 9. + 5. * odd(i + 7 * k));
            } else {
                giant(s, p, high(p) + 0.4, 9. + 6. * odd(i + 13 * k), i + 60 * k);
            }
        }
    }
    // The ants started it. One of them put down some mud, and now it's an island.
    s.post(
        [176, 158, 134],
        Vec2::new(12., 14.),
        &[(3.4, 1.6), (2.4, 3.4), (1.1, 5.2), (0.3, 6.4)],
        9,
    );
    for i in 0..s.steps(16, 12, 0) {
        let p = Vec2::new(
            -52. + 5. * (i % 6) as f32,
            -14. + 7. * odd(i + 5) + (i / 6) as f32,
        );
        if isle(p) > 1.05 {
            beast(s, KOB, p, 0.4 + 0.5 * odd(i), LOW - 0.3);
        }
    }
    for (x, z, k) in [(-34., 30., 1.), (-40., 35., 0.8), (-37., 26., 0.4)] {
        elephant(s, Vec2::new(x, z), 0.3, LOW - 0.6, k);
    }
    for i in 0..6 {
        let p = Vec2::new(96. + 6. * odd(i), -20. + 4. * i as f32);
        hippo(s, p, TAU * odd(i + 3), LOW);
    }
    let wood = [122, 92, 66];
    let people = [(-2.4, 0.), (0.6, 0.)];
    match phase {
        "mokoro" => {
            canoe(s, wood, Vec2::new(-18., -28.), 0.2, &people);
            canoe(s, wood, Vec2::new(-30., -33.), 0.3, &people);
            for (x, z) in [(34., 30.), (42., 26.), (38., 20.)] {
                hut(s, Vec2::new(x, z), high(Vec2::new(x, z)) + LOW, 2.);
            }
            folk(s, &[(36., 25.), (30., 25.)], 1.7 + LOW - 0.1);
        }
        "reserve" => {
            for i in 0..3 {
                let p = Vec2::new(-14. - 13. * i as f32, -27. - 3. * i as f32);
                canoe(
                    s,
                    [226, 226, 216],
                    p,
                    0.2,
                    &[(-2.4, 0.), (0.2, 0.), (1.4, 0.)],
                );
            }
            for i in 0..5 {
                let p = Vec2::new(18. + 9. * i as f32, 32. - 0.6 * i as f32);
                s.block(OAK, [p.x, p.y, 6., 5.], 1.6, LOW + 2.1);
                tent(s, [196, 188, 152], p, LOW + 2.1);
            }
            folk(s, &[(22., 26.), (30., 25.6)], 1.7 + LOW - 0.1);
        }
        _ => {}
    }
}

/// A palm: a pole with a surprised expression.
fn palm(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    s.post([152, 138, 116], p, &[(0.26, lo - 0.4), (0.18, lo + h)], 5);
    if !s.near() {
        s.boulder([112, 142, 82], p, lo + h, 1.7);
        return;
    }
    for i in 0..8 {
        let a = Vec2::from_angle(TAU * i as f32 / 8.) * 2.4;
        s.beam(
            [112, 142, 82],
            Vec3::new(p.x, lo + h, p.y),
            Vec3::new(
                p.x + a.x,
                lo + h + if i % 2 == 0 { 1.1 } else { -0.7 },
                p.y + a.y,
            ),
            0.16,
        );
    }
}

/// A winterthorn, which has its leaves on when nobody else has.
fn winterthorn(s: &mut Site, p: Vec2, lo: f32, h: f32, seed: usize) {
    let bark = [142, 126, 106];
    s.post(
        bark,
        p,
        &[(0.06 * h, lo - 0.4), (0.036 * h, lo + 0.4 * h)],
        6,
    );
    for i in 0..4 {
        let a = Vec2::from_angle(TAU * (i as f32 + odd(seed)) / 4.);
        let q = p + a * 0.24 * h;
        if s.near() {
            s.beam(
                bark,
                Vec3::new(p.x, lo + 0.36 * h, p.y),
                Vec3::new(q.x, lo + 0.72 * h, q.y),
                0.014 * h,
            );
        }
        let c = tone([132, 152, 98], (18. * odd(seed + i)) as i32 - 9);
        s.boulder(c, q, lo + (0.76 + 0.06 * odd(seed + i)) * h, 0.2 * h);
    }
    s.boulder([140, 158, 104], p, lo + 0.9 * h, 0.22 * h);
}

/// Boswell, having a stretch. He's looking along `turn`, and up.
fn tiptoe(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.full() {
        return;
    }
    let c = [138, 128, 122];
    s.placed(p, turn, |s| {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, lo + y, z);
        s.beam(c, at(-0.7, 1.7, 0.), at(0.9, 4.3, 0.), 1.05);
        s.beam(c, at(1., 4.5, 0.), at(1.9, 5.4, 0.), 0.62);
        for z in [-0.6, 0.6] {
            s.beam(c, at(-0.9, 1.9, z), at(-0.7, -0.1, z), 0.38);
        }
        if !s.near() {
            return;
        }
        for z in [-0.7, 0.7] {
            s.beam(c, at(1., 3.9, z), at(2.1, 2.9, z), 0.3);
            s.beam(tone(c, -12), at(0.9, 5.1, z), at(0.7, 3.9, 1.7 * z), 0.3);
            s.rod(LIME, at(2., 5., 0.5 * z), at(2.9, 5.6, 0.6 * z), 0.09);
        }
        s.beam(c, at(2.2, 5.5, 0.), at(2.6, 7.6, 0.), 0.22);
    });
}

/// The flood plain at Mana Pools, by the Zambezi, which is at `-z`.
pub(super) fn mana(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let bank = |p: Vec2| p.y + 62. + 6. * (0.03 * p.x).sin();
    let pool = |p: Vec2| ((p - Vec2::new(-62., 44.)) / Vec2::new(48., 15.)).length();
    let high = |p: Vec2| 1.8 * ease(0., 9., bank(p)).min(ease(0.92, 1.24, pool(p)));
    ground(s, [170., 124.], [100, 74], high, |p, y, _| {
        if y < 0.12 {
            if bank(p) < 1. { DEEP } else { [104, 126, 88] }
        } else if y < 1.4 {
            SAND
        } else {
            tone([186, 156, 106], (8. * (0.05 * p.x).sin()) as i32)
        }
    });
    let g = 1.8 + LOW - 0.1;
    for i in 0..s.steps(58, 40, 20) {
        let p = Vec2::new(-140. + 280. * odd(i + 3), -46. + 140. * odd(i + 103));
        let near_him = (p - Vec2::new(8., 0.)).length() < 17.;
        if (p / Vec2::new(170., 124.)).length() < 0.8 && pool(p) > 1.3 && !near_him {
            winterthorn(s, p, g, 13. + 7. * odd(i + 203), i);
        }
    }
    winterthorn(s, Vec2::new(8.6, 1.2), g, 14., 3);
    tiptoe(s, Vec2::new(3., 0.), 0.1, g);
    for (x, z, t, k) in [
        (-6., 9., 0.6, 0.9),
        (-10., 4., 0.2, 0.8),
        (19., -9., 2.6, 1.),
    ] {
        elephant(s, Vec2::new(x, z), t, g, k);
    }
    for i in 0..14 {
        let p = Vec2::new(-92. + 4.4 * i as f32, 42. + 6. * odd(i + 8));
        hippo(s, p, TAU * odd(i + 30), LOW);
    }
    for i in 0..5 {
        let p = Vec2::new(-90. + 14. * i as f32, 26. + 2. * odd(i));
        croc(s, p, 1.5 + odd(i), high(p) + LOW - 0.1);
    }
    let impala = Beast {
        coat: [192, 126, 76],
        ..KOB
    };
    for i in 0..18 {
        let p = Vec2::new(34. + 30. * odd(i + 60), 20. + 24. * odd(i + 80));
        beast(s, impala, p, TAU * odd(i + 90), g);
    }
    match phase {
        // How deep it's going to be.
        "dam" => {
            for x in [-30., 30., 74.] {
                let p = Vec2::new(x, -36.);
                s.block(LIME, [p.x, p.y, 0.3, 0.3], g - 0.4, g + 16.);
                s.block([206, 62, 52], [p.x, p.y, 2.2, 0.36], g + 14., g + 15.4);
                folk(s, &[(p.x + 2., p.y), (p.x + 3.2, p.y + 1.)], g);
            }
            for x in [40., 46.] {
                tent(s, [168, 172, 142], Vec2::new(x, -28.), g);
            }
        }
        "now" => {
            folk(s, &[(-6., -14.), (-4.4, -14.4), (-2.8, -14.)], g);
            for x in [-30., -23., -16.] {
                canoe(
                    s,
                    [92, 128, 92],
                    Vec2::new(x, -76.),
                    0.1,
                    &[(-1.2, 0.), (1.2, 0.)],
                );
            }
        }
        _ => {}
    }
}

/// The way into a Kosi fish trap, from the shore at `p`: a bending fence, and a basket where it stops.
fn trap(s: &mut Site, p: Vec2, turn: f32, long: f32) {
    let pole = [104, 86, 68];
    s.placed(p, turn, |s| {
        let line = |t: f32| Vec2::new(long * t, 0.3 * long * t * t);
        let n = s.steps((long / 0.9) as usize, (long / 2.) as usize, 8);
        for i in 0..=n {
            let q = line(i as f32 / n as f32);
            s.block(pole, [q.x, q.y, 0.16, 0.16], 0.2, LOW + 0.8 + 0.4 * odd(i));
        }
        for i in 0..8 {
            let [a, b] = [line(i as f32 / 8.), line((i + 1) as f32 / 8.)];
            s.beam(
                tone(pole, 14),
                Vec3::new(a.x, LOW + 0.42, a.y),
                Vec3::new(b.x, LOW + 0.42, b.y),
                0.09,
            );
        }
        // Round and round, and it can't find the door. It's behind it.
        let c = line(1.) + Vec2::new(1.6, 2.6);
        let n = s.steps(26, 16, 8);
        for i in 0..n {
            let a = Vec2::from_angle(-1.2 + 5.4 * i as f32 / n as f32);
            let q = c + a * (3.4 - 0.9 * i as f32 / n as f32);
            s.block(pole, [q.x, q.y, 0.2, 0.2], 0.2, LOW + 1. + 0.4 * odd(i + 7));
        }
    });
}

/// The bottom lake at Kosi. The sea's off to `+x`, behind the dune, and `+z` is south.
pub(super) fn kosi(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let shore = |p: Vec2| p.y + 74. + 12. * (0.026 * p.x + 0.6).sin();
    let dune = |p: Vec2| p.x - 104. + 10. * (0.03 * p.y).sin();
    let bar = |p: Vec2| ((p - Vec2::new(48., 40.)) / Vec2::new(40., 11.)).length();
    let high = |p: Vec2| {
        (3. * ease(4., -14., shore(p)) + 16. * ease(-4., 44., dune(p)))
            .max(0.5 * ease(1., 0.7, bar(p)))
    };
    ground(s, [180., 130.], [120, 88], high, |p, y, _| {
        if y > 1.6 {
            FLOOR
        } else if y > 0.15 {
            SAND
        } else {
            let k = (0.04 * p.x + 1.2 * (0.05 * p.y).sin()).sin();
            tone([112, 162, 152], (18. * k) as i32)
        }
    });
    forest(
        s,
        [180., 130.],
        210,
        |p| 0.7 * high(p) + 0.6,
        |p| high(p) < 2.2,
    );
    let traps: &[(f32, f32, f32, f32)] = match phase {
        "quiet" => &[],
        "traps" => &[
            (-96., -62., 1.3, 38.),
            (-52., -78., 1.4, 44.),
            (-4., -84., 1.5, 40.),
        ],
        _ => &[
            (-120., -58., 1.2, 34.),
            (-88., -66., 1.3, 40.),
            (-54., -78., 1.4, 46.),
            (-20., -84., 1.4, 42.),
            (12., -82., 1.5, 44.),
            (-100., 10., 0.9, 30.),
            (-60., 6., 0.9, 36.),
            (-20., 4., 0.8, 38.),
        ],
    };
    for &(x, z, t, l) in traps {
        trap(s, Vec2::new(x, z), t, l);
    }
    // There's a fish eagle on one of the poles. He says it's his.
    if s.near() && phase != "quiet" {
        s.block([92, 62, 46], [-52., -40., 0.5, 0.9], LOW + 1.2, LOW + 1.7);
        s.block(LIME, [-51.8, -40., 0.4, 0.4], LOW + 1.6, LOW + 2.);
    }
    for i in 0..5 {
        let p = Vec2::new(-20. + 5. * i as f32, 72. + 4. * odd(i));
        hippo(s, p, TAU * odd(i + 12), LOW);
    }
    for i in 0..16 {
        let p = Vec2::new(24. + 3. * i as f32, 39. + 5. * odd(i + 4));
        bird(s, [240, 234, 224], p, TAU * odd(i), LOW + 0.3, 0.4);
    }
    if phase != "quiet" {
        // Up to the waist, with a spear. The fish's sort of on his side.
        folk(s, &[(-46., -34.), (-90., -26.)], LOW - 0.6);
        canoe(s, [142, 112, 82], Vec2::new(-30., -30.), 0.5, &[(0., 0.)]);
    }
    if phase == "park" {
        canoe(
            s,
            [226, 226, 216],
            Vec2::new(4., 20.),
            0.2,
            &[(-1.6, 0.), (-0.2, 0.), (1.2, 0.)],
        );
        folk(s, &[(52., 40.), (54., 41.), (56., 40.5)], LOW + 0.4);
    }
}

/// Fish that look as if a child had got at them.
fn mbuna(s: &mut Site, p: Vec2, turn: f32, seed: usize) {
    if !s.near() {
        return;
    }
    let c = [
        [62, 122, 226],
        [246, 206, 62],
        [92, 196, 222],
        [232, 128, 62],
        [122, 92, 202],
    ][seed % 5];
    s.placed(p, turn, |s| {
        s.taper(c, [0., 0., 0.9, 0.3], LOW - 0.1, LOW + 0.3, [0.6, 0.1]);
        s.block(tone(c, -24), [-0.55, 0., 0.3, 0.08], LOW - 0.1, LOW + 0.24);
    });
}

/// Otter Point at Cape Maclear. The bay's to the north, `-z`, and the rocks go in without a splash.
pub(super) fn maclear(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let shore = |p: Vec2| p.y - 6. + 13. * (0.024 * p.x + 0.5).sin() - 0.16 * p.x;
    let high = |p: Vec2| 1.6 * ease(-2., 7., shore(p)) + 26. * ease(30., 110., shore(p));
    ground(s, [170., 130.], [108, 82], high, |p, y, steep| {
        if y < 0.1 {
            // You can see all the way down.
            let k = ease(-60., -2., shore(p));
            [
                (52. + 74. * k) as u8,
                (92. + 88. * k) as u8,
                (118. + 58. * k) as u8,
            ]
        } else if y < 1.7 {
            SAND
        } else if steep > 0.42 {
            [152, 118, 98]
        } else {
            [138, 128, 82]
        }
    });
    // Boulders, going from the hill to the lake one at a time.
    for i in 0..s.steps(76, 52, 26) {
        let x = -120. + 170. * odd(i + 2);
        let d = -26. + 62. * odd(i + 102);
        let p = Vec2::new(x, d + 6. - 13. * (0.024 * x + 0.5).sin() + 0.16 * x);
        let r = 1.6 + 3.4 * odd(i + 202) * odd(i + 302);
        s.boulder(
            tone([156, 138, 122], (20. * odd(i + 402)) as i32 - 10),
            p,
            high(p) + 0.4 * r,
            r,
        );
    }
    forest(s, [170., 130.], 70, |p| high(p) + 0.3, |p| shore(p) < 26.);
    for i in 0..60 {
        let x = -110. + 160. * odd(i + 11);
        let d = -34. + 30. * odd(i + 111);
        let p = Vec2::new(x, d + 6. - 13. * (0.024 * x + 0.5).sin() + 0.16 * x);
        mbuna(s, p, TAU * odd(i + 211), i);
    }
    let y = 1.6 + LOW - 0.1;
    let beach = |x: f32, d: f32| Vec2::new(x, d + 6. - 13. * (0.024 * x + 0.5).sin() + 0.16 * x);
    if phase != "quiet" {
        // They're looking at the lake.
        for i in 0..5 {
            let p = beach(84. + 3.4 * i as f32, 24.);
            s.block(LIME, [p.x, p.y, 0.9, 0.3], y - 0.3, y + 1.1);
            s.block([176, 160, 134], [p.x, p.y + 1.3, 1., 2.], y - 0.3, y + 0.2);
        }
    }
    match phase {
        "graves" => {
            // What's left of the houses.
            for (x, w) in [(56., 9.), (70., 6.)] {
                let p = beach(x, 17.);
                for z in [-2.6, 2.6] {
                    s.block([186, 142, 108], [p.x, p.y + z, w, 0.5], y - 0.3, y + 1.5);
                }
                s.block(
                    [186, 142, 108],
                    [p.x - w / 2., p.y, 0.5, 5.7],
                    y - 0.3,
                    y + 2.3,
                );
            }
            canoe(s, OAK, beach(70., -16.), 0.4, &[(0., 0.)]);
        }
        "boat" => {
            solent(s, beach(74., -56.));
            let p = beach(62., -8.);
            s.block(OAK, [p.x, p.y, 2., 22.], LOW + 0.5, LOW + 0.9);
            folk(s, &[(p.x, p.y - 8.), (p.x, p.y - 5.)], LOW + 0.9);
            let p = beach(50., 22.);
            s.block(LIME, [p.x, p.y, 20., 7.], y - 0.3, y + 3.);
            s.hipped([176, 92, 72], [p.x, p.y, 22., 9.], [y + 2.9, y + 5.4]);
        }
        "park" => {
            for (x, d) in [(10., -12.), (16., -15.), (24., -13.), (-6., -11.)] {
                let p = beach(x, d);
                // People, face down, with a tube. They're all right.
                s.block([226, 164, 132], [p.x, p.y, 1.5, 0.4], LOW - 0.1, LOW + 0.24);
                s.block([246, 206, 62], [p.x + 0.8, p.y, 0.1, 0.1], LOW, LOW + 0.6);
            }
            canoe(s, OAK, beach(40., -20.), 0.4, &[(-1., 0.), (1., 0.)]);
            for x in [46., 57., 68.] {
                let p = beach(x, 20.);
                hut(s, p, y, 2.6);
            }
            folk(s, &[(beach(50., 9.).x, beach(50., 9.).y)], y);
        }
        _ => {}
    }
}

/// A Solent: a boat that's got ideas. Its nose points along `+x`.
fn solent(s: &mut Site, p: Vec2) {
    let c = [226, 228, 228];
    s.placed(p, 0.5, |s| {
        s.taper(c, [0., 0., 17., 1.6], LOW - 0.2, LOW + 1.6, [21., 3.2]);
        s.block(c, [0., 0., 21., 3.2], LOW + 1.5, LOW + 4.6);
        s.taper(c, [0., 0., 21., 3.2], LOW + 4.5, LOW + 5.5, [17., 1.8]);
        s.beam(
            c,
            Vec3::new(-9., LOW + 4., 0.),
            Vec3::new(-15.4, LOW + 5.4, 0.),
            1.1,
        );
        s.block(c, [2., 0., 4.4, 34.], LOW + 5.4, LOW + 6.);
        s.block(c, [-14.6, 0., 3., 12.], LOW + 6.2, LOW + 6.5);
        s.block([62, 82, 128], [-14.8, 0., 3., 0.4], LOW + 5., LOW + 10.4);
        for z in [-10., -5., 5., 10.] {
            s.block([176, 180, 182], [4.6, z, 2.6, 1.3], LOW + 5.1, LOW + 6.4);
        }
        for z in [-12., 12.] {
            s.taper(c, [2., z, 3.4, 0.6], LOW - 0.2, LOW + 1., [4.4, 1.]);
            s.block([176, 180, 182], [2., z, 0.4, 0.4], LOW + 0.9, LOW + 5.5);
        }
        if s.near() {
            for i in 0..9 {
                let x = -7. + 1.8 * i as f32;
                s.block([62, 72, 86], [x, 0., 0.7, 3.3], LOW + 3., LOW + 3.8);
            }
        }
    });
}
