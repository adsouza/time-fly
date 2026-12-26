//! The palace Ardashir built by a round pool about AD 224: three domes over square rooms, some of
//! the first ever raised so.
use super::*;

const STONE_ROUGH: Colour = [172, 150, 118];
const FALLEN: Colour = [150, 130, 104];
const H: f32 = 14.5;
const DOME: f32 = 22.5;

pub(super) fn palace(s: &mut Site) {
    let whole = s.phase == Some("palace");
    let c = if whole { PLASTER } else { STONE_ROUGH };
    s.block(EARTH, [0., 0., 112., 60.], 0., 0.62);
    let finish = if whole {
        Finish::Plaster
    } else {
        Finish::Stone
    };
    s.with_finish(finish, |s| {
        front(s, c, whole);
        domes(s, c, whole);
        court(s, c, whole);
        buttresses(s, c, whole);
        if !whole {
            for i in 0..s.steps(46, 24, 8) {
                let p = Vec2::new(44. + 12. * spread(i), 20. * (spread(i + 90) - 0.5) * 2.);
                let k = 1.2 + 2.2 * spread(i + 30);
                s.taper(
                    FALLEN,
                    [p.x.min(53.), p.y, k, k],
                    0.3,
                    0.8 + 0.9 * k * spread(i + 7),
                    [0.5 * k, 0.4 * k],
                );
            }
        }
    });
}

/// A long vault along `x`: walls stay with whoever calls. The half-barrel's inside radius is `r`.
fn vault(s: &mut Site, c: Colour, [x0, x1, z]: [f32; 3], spring: f32, r: f32, t: f32) {
    let n = s.steps(10, 6, 4);
    let along = 0.5 * (x0 + x1);
    let mut line: Vec<_> = (0..=n)
        .map(|i| Vec2::from_angle(PI * i as f32 / n as f32) * (r + t))
        .collect();
    line.extend(
        (0..=n)
            .rev()
            .map(|i| Vec2::from_angle(PI * i as f32 / n as f32) * r),
    );
    let at = Vec3::new(along, spring, z);
    s.pierced(c, at, Vec2::Y, &line, x1 - x0);
    for i in 0..n {
        let a = Vec2::from_angle(PI * (i as f32 + 0.5) / n as f32) * (r + 0.5 * t);
        let half = PI * (r + t) / n as f32;
        s.m.collide(
            Vec3::new(along, spring + a.y, z + a.x),
            Vec3::new(x1 - x0, half.min(2. * a.y + t), half),
        );
    }
}

/// The great open vault facing the pool, with two rooms on each side of it.
fn front(s: &mut Site, c: Colour, whole: bool) {
    let r = 6.9;
    for side in [-1., 1.] {
        // The walls of the deep porch.
        let top = match (whole, side < 0.) {
            (true, _) => H,
            (_, true) => 12.,
            _ => 10.4,
        };
        s.block(c, [35., side * (r + 2.), 36., 4.], 0.5, top);
        // Rooms beside it, vaulted across.
        let z = side * 19.5;
        if whole {
            s.block(c, [35., z, 36., 17.6], 0.5, H);
            s.block(c, [35., side * 28., 36., 1.4], H, H + 1.);
        } else {
            for x in [18.6, 35., 51.4] {
                let at = [x, z, 3.2, 17.6];
                if x > 50. {
                    s.broken(c, at, 0.5, 8.);
                } else {
                    s.block(c, at, 0.5, 12.6);
                }
            }
            s.broken(c, [35., side * 27., 36., 2.8], 0.5, 9.5);
        }
        for x in [27., 43.] {
            let line = arch(3., 6., false, s.steps(6, 4, 2));
            s.relief(
                DARK,
                Vec3::new(x, 0.6, side * r),
                Vec2::Y * -side,
                &line,
                0.1,
            );
        }
    }
    if whole {
        vault(s, c, [17., 53., 0.], 11., r, 1.8);
        s.block(c, [16., 0., 2.2, 16.], H, 18.6);
        // The high flat front round the mouth.
        for side in [-1., 1.] {
            s.block(c, [52., side * 18.4, 2., 19.8], H, H + 3.4);
        }
        let mut line = vec![
            Vec2::new(-9., -2.),
            Vec2::new(-9., 9.),
            Vec2::new(9., 9.),
            Vec2::new(9., -2.),
            Vec2::new(r, -2.),
        ];
        let n = s.steps(10, 6, 4);
        line.extend((0..=n).map(|i| Vec2::from_angle(PI * i as f32 / n as f32) * r));
        line.push(Vec2::new(-r, -2.));
        s.pierced(c, Vec3::new(52., 11., 0.), Vec2::Y, &line, 2.);
    } else {
        // Its outer half came down.
        vault(s, c, [17., 25., 0.], 11., r, 1.6);
    }
}

fn domes(s: &mut Site, c: Colour, whole: bool) {
    // The way on from the porch to the middle dome.
    let line = arch(5., 8., false, s.steps(6, 4, 2));
    s.relief(DARK, Vec3::new(17., 0.62, 0.), Vec2::X, &line, 0.12);
    s.block(c, [2., 0., 30., 58.], 0.5, H);
    for (i, z) in [-19., 0., 19.].into_iter().enumerate() {
        s.block(c, [2., z, 17., 17.], H, H + 1.6);
        let r = 7.8;
        let line = [
            (r, H + 1.6),
            (0.96 * r, H + 3.6),
            (0.8 * r, H + 5.6),
            (0.52 * r, H + 7.2),
            (0.2 * r, DOME),
            (0.16 * r, DOME - 0.4),
            (0., DOME - 0.4),
        ];
        // A ring open to the sky at the crown.
        s.turn(if whole { WHITE_LIME } else { c }, [2., z], &line);
        s.block(DARK, [2., z, 1.6, 1.6], DOME - 0.5, DOME - 0.35);
        if !whole && i == 0 {
            // One dome has a hole in its shoulder.
            let way = Vec2::new(0.8, 0.6);
            let at = point(Vec2::new(2., z) + way * 7.1, H + 3.2);
            s.relief(DARK, at, way, &arch(3.4, 2.6, false, 4), 0.35);
        }
    }
}

const WHITE_LIME: Colour = [232, 222, 198];

/// The inner court, with an open vault at each end.
fn court(s: &mut Site, c: Colour, whole: bool) {
    let mean = if whole { 0. } else { 7. };
    for side in [-1., 1.] {
        let at = [-34., side * 19.5, 42., 19.];
        if whole {
            s.block(c, at, 0.5, H - 1.);
        } else {
            for (x, z, l, w) in [
                (-34., side * 11.4, 42., 2.6),
                (-34., side * 27.4, 42., 2.8),
                (-54., side * 19.4, 2.6, 13.),
                (-34., side * 19.4, 2.2, 13.),
            ] {
                s.broken(c, [x, z, l, w], 0.5, mean);
            }
        }
        for x in [-28., -22., -16.] {
            let line = arch(2.6, 5., false, s.steps(6, 4, 2));
            s.relief(
                DARK,
                Vec3::new(x, 0.62, side * 10.1),
                Vec2::Y * -side,
                &line,
                0.1,
            );
        }
    }
    if whole {
        vault(s, c, [-55., -46., 0.], 8., 6., 1.4);
        for side in [-1., 1.] {
            s.block(c, [-50.5, side * 8., 9., 4.], 0.5, 8.4);
        }
        s.block(c, [-54.6, 0., 1.4, 14.], 0.5, 11.);
    } else {
        s.broken(c, [-54.4, 0., 2.4, 19.], 0.5, 5.);
    }
}

/// Half-round shafts and tall niches along the outside.
fn buttresses(s: &mut Site, c: Colour, whole: bool) {
    let n = s.steps(17, 9, 0);
    let h = if whole { H - 1.6 } else { 5.4 };
    for i in 0..n {
        let x = -53. + 105. * i as f32 / (n.max(2) - 1) as f32;
        for side in [-1., 1.] {
            s.block(
                c,
                [x, side * 28.9, 1.4, 1.6],
                0.5,
                h + if whole { 0. } else { 3. * spread(i) },
            );
        }
    }
}
