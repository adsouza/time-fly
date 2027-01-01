//! Three wet ones: a wall, a cliff and an island, and somebody in each who'd rather you knocked.
use super::*;

/// The longest beaver dam there is, in Wood Buffalo. You can see it from space. Nobody told the beavers.
pub(super) fn beavers(s: &mut Site) {
    let phase = s.phase.unwrap_or("seen");
    let half = [330., 240.];
    let big = phase == "building" || phase == "seen";
    let reach: f32 = if big {
        216.
    } else if phase == "quiet" {
        46.
    } else {
        0.
    };
    let bend = |x: f32| 34. * (0.0125 * x).cos() + 6. * (0.05 * x).sin() - 6.;
    let behind = |p: Vec2| bend(p.x) - p.y;
    let edge = |p: Vec2| {
        // The pond: wide as the wall, and as far back as the water could be bothered.
        let q = p.x / reach.max(1.);
        behind(p).min(
            (1. - q * q) * (if big { 104. } else { 40. }) - behind(p) + 5. * (0.07 * p.x).sin(),
        )
    };
    let brook = [
        (-40., -240., 1.6),
        (-10., -60., 1.8),
        (6., 40., 1.8),
        (-20., 240., 2.),
    ];
    let wet = |p: Vec2| reach > 0. && edge(p) > 0.;
    let high = |p: Vec2| {
        1.8 + if wet(p) {
            0.
        } else {
            1. * ease(0., 5., along(p, &brook)) + 0.5 * wobble(p, 0.07, 0.06)
        }
    };
    ground(s, half, [172, 126], high, |p, _, _| {
        if wet(p) {
            return mix([92, 122, 116], [52, 84, 92], edge(p) / 26.);
        }
        let c = mix(
            [122, 142, 66],
            [172, 156, 86],
            0.5 + 0.6 * wobble(p, 0.09, 0.08),
        );
        mix(c, [92, 122, 62], 0.4 * wobble(p, 0.21, 0.23))
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    creek(s, [92, 116, 112], &brook, lo, |p| !wet(p));
    firs(s, half, 700, 11., lo, |p| {
        !wet(p)
            && along(p, &brook) > 5.
            && (behind(p) < -26. || behind(p) > 40. || p.x.abs() > reach + 24.)
    });
    if reach > 0. {
        let n = s.steps(
            if big { 1300 } else { 300 },
            if big { 520 } else { 130 },
            90,
        );
        for i in 0..n {
            let x = -reach + 2. * reach * odd(i + 5);
            let k = 1. - (x / reach).powi(4);
            let up = 1.9 * k;
            let t = 2. * odd(i + 1505) - 1.;
            let p = Vec2::new(x, bend(x) + 1.9 * t);
            let v = Vec2::from_angle(0.5 * PI + 1.6 * (odd(i + 2505) - 0.5)) * 1.7;
            let y = LOW + 1.5 + up * (1. - t.abs()) * odd(i + 3505).sqrt();
            let c = mix([122, 98, 72], [172, 156, 136], odd(i + 4505));
            s.beam(c, point(p - v, y - 0.3), point(p + v, y + 0.3), 0.13);
        }
        let mud = s.steps(60, 40, 24);
        for i in 0..mud {
            let [a, b] = [i, i + 1].map(|k| {
                let x = -reach + 2. * reach * k as f32 / mud as f32;
                Vec3::new(x, LOW + 1.5 + 0.7 * (1. - (x / reach).powi(4)), bend(x))
            });
            s.beam([92, 78, 58], a, b, 1.05);
        }
        let homes: &[(f32, f32)] = if big {
            &[(-54., 36.), (62., 30.)]
        } else {
            &[(8., 16.)]
        };
        for &(x, back) in homes {
            let p = Vec2::new(x, bend(x) - back);
            let y = lo(p);
            s.post(
                [112, 92, 68],
                p,
                &[(5., y - 0.4), (3.6, y + 1.6), (0., y + 3.1)],
                s.steps(12, 9, 7),
            );
            if s.near() {
                for i in 0..60 {
                    let v = Vec2::from_angle(TAU * odd(i + 77));
                    let r = 4.6 * odd(i + 177);
                    let h = y + 3.2 * (1. - r / 5.2);
                    let w = v.perp() * 1.4;
                    s.rod(
                        [166, 146, 122],
                        point(p + r * v - w, h),
                        point(p + r * v + w, h + 0.3),
                        0.09,
                    );
                }
            }
        }
        for (i, (x, back)) in [(-8., 7.), (4., 12.), (22., 6.), (-24., 9.)]
            .into_iter()
            .enumerate()
        {
            if s.near() {
                let p = Vec2::new(x, bend(x) - back);
                s.placed(p, 0.9 * i as f32, |s| {
                    let y = 1.8 + LOW - 0.4;
                    s.taper(
                        [112, 76, 52],
                        [0., 0., 1.1, 0.6],
                        y - 0.2,
                        y + 0.3,
                        [0.7, 0.3],
                    );
                    s.boulder([122, 82, 56], Vec2::new(0.6, 0.), y + 0.3, 0.26);
                    s.block([72, 62, 58], [-0.8, 0., 0.7, 0.36], y + 0.02, y + 0.1);
                });
            }
        }
    }
    let y = |x: f32, z: f32| lo(Vec2::new(x, z));
    match phase {
        "furs" => {
            tent(s, [206, 196, 172], [-22., 22.], y(-22., 22.));
            folk(s, &[(-16., 25.), (-13., 24.)], y(-15., 25.));
            for i in 0..5 {
                let x = -10. + 2.2 * i as f32;
                let q = y(x, 16.);
                s.block(OAK, [x, 16., 0.12, 0.12], q - 0.3, q + 1.9);
                s.block([112, 78, 54], [x + 0.6, 16., 0.9, 0.1], q + 0.6, q + 1.7);
            }
        }
        "seen" => {
            let p = Vec2::new(14., bend(14.) + 1.);
            folk(s, &[(p.x, p.y)], LOW + 3.5);
        }
        _ => {}
    }
    let c = [[82, 62, 50], [112, 82, 60]];
    let at = [Vec2::new(-10., 118.), Vec2::new(54., 24.)];
    herd(s, c, at, 16, 0.4, lo, [2., 0.9, 1.1, 0.8]);
}

/// Artery Lake, on the Bloodvein. There are pictures on the rock. They're somebody's, so they aren't here.
pub(super) fn artery(s: &mut Site) {
    let phase = s.phase.unwrap_or("guardians");
    let half = [220., 200.];
    let line = |x: f32| 24. + 10. * (0.02 * x).sin() + 3. * (0.09 * x).sin();
    let far = |p: Vec2| -118. + 12. * (0.024 * p.x + 1.).sin() - p.y;
    let isle = |p: Vec2| 1. - ((p - Vec2::new(-78., -56.)) / Vec2::new(30., 17.)).length();
    let dry = |p: Vec2| (p.y - line(p.x)).max(far(p)).max(30. * isle(p));
    let high = |p: Vec2| {
        let d = p.y - line(p.x);
        let cliff = ease(74., 40., p.x.abs());
        let wall = 13. * ease(0., 4., d) * cliff + 7. * ease(2., 30., d) * (1. - cliff);
        1.8 + wall
            + 6. * ease(10., 60., d)
            + 12. * ease(0., 40., far(p))
            + 7. * ease(0., 0.7, isle(p))
            + 1.2 * wobble(p, 0.11, 0.12) * ease(0., 8., dry(p))
    };
    ground(s, half, [176, 160], high, |p, _, steep| {
        if dry(p) < 0. && steep < 0.4 {
            return mix([96, 132, 146], [46, 76, 102], -dry(p) / 34.);
        }
        let stone = mix(
            [176, 152, 142],
            [142, 126, 122],
            0.5 + 0.6 * wobble(p, 0.4, 0.3),
        );
        let moss = mix(
            [112, 126, 72],
            [172, 166, 136],
            0.4 + 0.7 * wobble(p, 0.1, 0.12),
        );
        mix(moss, stone, 1.8 * steep - 0.3)
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    firs(s, half, 760, 13., lo, |p| {
        dry(p) > 5. && (p.y - line(p.x) > 9. || p.y < 0.)
    });
    let red = [156, 92, 56];
    let y = 1.8 + LOW - 0.4;
    match phase {
        "sketcher" => {
            canoe(s, [172, 46, 42], Vec2::new(6., 12.), 0.2, y, 2);
        }
        "guardians" => {
            launch(
                s,
                [146, 156, 160],
                Vec2::new(-20., 8.),
                0.3,
                y,
                &[(-1.4, 0.), (0.4, 0.3), (1.6, 0.)],
            );
            canoe(s, red, Vec2::new(8., 13.), 0.1, y, 2);
        }
        _ => {
            canoe(s, red, Vec2::new(4., 14.), 0.1, y, 2);
            canoe(s, red, Vec2::new(-10., 4.), 0.3, y, 3);
        }
    }
    // A pinch of something, on a ledge. It's manners.
    let p = Vec2::new(2., line(2.) - 1.6);
    s.boulder([152, 132, 126], p, y - 0.1, 1.);
    for i in 0..3 {
        // Loons.
        let q = Vec2::new(40. + 6. * i as f32, -20. - 5. * i as f32);
        bird(s, SOOT, q, 0.4, y - 0.2, 0.9);
    }
    glider(s, [92, 72, 56], Vec3::new(26., 52., 10.), 0.6, 3.);
}

/// Chesser Island, in the Okefenokee: a dry bit, with a very clean garden.
pub(super) fn chesser(s: &mut Site) {
    let phase = s.phase.unwrap_or("refuge");
    let half = [240., 210.];
    let isle = |p: Vec2| {
        let q = (p - Vec2::new(-30., 26.)) / Vec2::new(98., 66.);
        (1. - q.length() - 0.07 * (3. * q.y.atan2(q.x)).sin()) * 70.
    };
    let lily = |p: Vec2| wobble(p, 0.052, 0.047) + 0.5 * wobble(p, 0.13, 0.11);
    let high = |p: Vec2| {
        1.8 + 2.2 * ease(0., 9., isle(p)) + 0.35 * ease(0.1, 0.4, lily(p)) * ease(0., -4., isle(p))
    };
    let home = Vec2::new(-20., 34.);
    let yard = |p: Vec2| ((p - home) / Vec2::new(25., 19.)).length();
    let lived = phase != "quiet";
    ground(s, half, [150, 130], high, |p, _, _| {
        if lived && yard(p) < 1. {
            return [232, 224, 202];
        }
        if isle(p) > 2. {
            return mix(
                [142, 146, 72],
                [176, 152, 96],
                0.5 + 0.6 * wobble(p, 0.09, 0.1),
            );
        }
        if lily(p) > 0.22 {
            return mix([126, 152, 66], [166, 166, 86], lily(p));
        }
        // It's tea. It's what all those leaves do.
        mix([62, 58, 48], [36, 40, 40], -lily(p))
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    for i in 0..s.steps(260, 190, 120) {
        let u = Vec2::new(2. * odd(i + 21) - 1., 2. * odd(i + 1321) - 1.);
        let p = u * Vec2::from(half);
        if u.length() > 0.8 || (lived && yard(p) < 1.3) {
            continue;
        }
        let y = lo(p);
        if isle(p) > 5. {
            // A pine, which is nearly all leg.
            let h = 19. + 7. * odd(i + 2321);
            s.post(
                [152, 112, 82],
                p,
                &[(0.44, y - 0.4), (0.26, y + 0.76 * h)],
                6,
            );
            s.boulder([76, 112, 56], p, y + 0.84 * h, 0.17 * h);
        } else if isle(p) < -7. && lily(p) > 0.05 {
            cypress(s, p, y, 15. + 8. * odd(i + 2321));
        }
    }
    for (i, (x, z)) in [(70., 66.), (86., 40.), (62., -30.), (-10., 112.)]
        .into_iter()
        .enumerate()
    {
        alligator(s, Vec2::new(x, z), 1.3 * i as f32, lo(Vec2::new(x, z)));
    }
    for i in 0..4 {
        let p = Vec2::new(92. + 7. * i as f32, 2. + 5. * (i % 2) as f32);
        wader(
            s,
            [[172, 172, 170], [186, 62, 56]],
            p,
            0.8 * i as f32,
            lo(p),
            1.4,
        );
    }
    let y = lo(home);
    match phase {
        "settlers" => {
            cabin(s, [-24., 28., 8., 5.4], y + 0.5);
            folk(s, &[(-16., 36.), (-13., 37.)], y);
        }
        "homestead" | "refuge" => {
            let wood = [[166, 142, 112], [132, 124, 116]];
            cottage(s, wood, [-24., 28., 13., 8.], y + 0.8, 3.);
            cottage(s, wood, [-4., 24., 5., 4.], y + 0.4, 2.3);
            // The cane goes round and round, and what comes out is breakfast.
            s.post(SOOT, Vec2::new(-6., 40.), &[(1.3, y), (1.5, y + 0.9)], 9);
            for (x, z) in [(-9., 38.), (-3., 38.), (-9., 43.), (-3., 43.)] {
                s.block(OAK, [x, z, 0.2, 0.2], y - 0.3, y + 2.5);
            }
            s.ridged([142, 122, 96], [-6., 40.5, 8., 7.], y + 2.4, 1.6);
            if phase == "homestead" {
                folk(
                    s,
                    &[
                        (-14., 40.),
                        (-12., 42.),
                        (-17., 38.),
                        (-8., 41.),
                        (-20., 41.),
                    ],
                    y,
                );
                for i in 0..6 {
                    let p = Vec2::new(-34. + 2. * i as f32, 42. + (i % 2) as f32);
                    bird(s, [186, 112, 66], p, 1.1 * i as f32, y, 0.6);
                }
            }
        }
        _ => {}
    }
    if phase == "refuge" {
        for i in 0..17 {
            let x = 62. + 6. * i as f32;
            let q = lo(Vec2::new(x, 18.));
            s.block(OAK, [x, 18., 6., 2.], LOW + 3., LOW + 3.24);
            for z in [-0.95, 0.95] {
                s.block(OAK, [x, 18. + z, 0.16, 0.16], q - 1., LOW + 4.3);
            }
        }
        for (x, z) in [(-1.8, -1.8), (1.8, -1.8), (-1.8, 1.8), (1.8, 1.8)] {
            s.block(OAK, [162. + x, 18. + z, 0.3, 0.3], LOW, LOW + 15.4);
        }
        for k in 1..=3 {
            let h = LOW + 4. * k as f32;
            s.block(OAK, [162., 18., 4.4, 4.4], h, h + 0.24);
        }
        s.ridged([122, 116, 106], [162., 18., 5.4, 5.4], LOW + 15.3, 1.3);
        folk(s, &[(161., 17.), (163., 18.)], LOW + 12.3);
        folk(s, &[(96., 18.), (110., 17.6), (113., 18.3)], LOW + 3.24);
    }
}

/// A cypress: fat at the bottom, with a grey beard, and its knees sticking out of the water.
fn cypress(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let c = [152, 142, 130];
    s.post(
        c,
        p,
        &[(1.3, lo - 0.6), (0.6, lo + 2.2), (0.3, lo + 0.86 * h)],
        7,
    );
    s.boulder([96, 122, 72], p, lo + 0.86 * h, 0.15 * h);
    if s.near() {
        for k in 0..5 {
            let v = Vec2::from_angle(1.3 * k as f32 + p.x);
            let top = point(p + 2.2 * v, lo + 0.74 * h - 0.6 * k as f32);
            s.beam(
                [172, 176, 160],
                top,
                top - Vec3::Y * (2.4 + 0.5 * k as f32),
                0.26,
            );
            s.beam(c, point(p, lo + 0.76 * h - 0.6 * k as f32), top, 0.12);
        }
        for k in 0..3 {
            let v = Vec2::from_angle(2.1 * k as f32 + p.y);
            s.post(c, p + 2. * v, &[(0.3, lo - 0.3), (0.1, lo + 0.8)], 5);
        }
    }
}

/// An alligator. It's a log. It's a log. It's a log.
fn alligator(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    let c = [66, 72, 58];
    s.placed(p, turn, |s| {
        s.taper(c, [0., 0., 2., 0.8], lo - 0.2, lo + 0.4, [1.5, 0.4]);
        s.taper(c, [1.5, 0., 1.2, 0.5], lo - 0.1, lo + 0.3, [1., 0.3]);
        for k in 0..5 {
            let x = -1. - 0.5 * k as f32;
            let r = 0.5 - 0.08 * k as f32;
            s.block(
                c,
                [x, 0.02 * (k * k) as f32, 0.54, r],
                lo - 0.1,
                lo + 0.36 - 0.05 * k as f32,
            );
        }
        for z in [-0.14, 0.14] {
            s.boulder([206, 186, 92], Vec2::new(1.1, z), lo + 0.38, 0.09);
        }
    });
}
