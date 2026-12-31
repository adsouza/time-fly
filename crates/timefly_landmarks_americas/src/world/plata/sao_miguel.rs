//! São Miguel. It had a porch with seven arches, and a tower, and lightning kept coming to see it.
//! `-x` is the front.
use super::*;

pub(super) fn church(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    let whole = phase == "new";
    let c = if whole { [226, 214, 196] } else { SAND };
    s.block(SAND, [-40., 0., 12., 32.], 0., 0.75);
    if whole {
        s.block(c, [3., 0., 80., 26.], 0., 10.);
        s.block(c, [3., 0., 80., 12.], 9.9, 15.);
        s.ridged(TILES, [4., 0., 80., 14.], 14.8, 3.8);
        for side in [-1., 1.] {
            s.block(TILES, [3., 9.8 * side, 81., 8.4], 9.9, 10.5);
            for i in 0..9 {
                let x = -28. + 8. * i as f32;
                s.block(SAND, [x + 4., 13.2 * side, 1.4, 0.9], 0., 9.6);
                sash(
                    s,
                    SAND,
                    Vec3::new(x, 5.4, 13.03 * side),
                    Vec2::new(0., side),
                    [1.6, 2.6],
                );
                sash(
                    s,
                    SAND,
                    Vec3::new(x, 11.6, 6.03 * side),
                    Vec2::new(0., side),
                    [1.3, 1.7],
                );
            }
        }
    } else {
        // Four walls, and the sky for a roof.
        for side in [-1., 1.] {
            s.broken(
                c,
                [3., 12.2 * side, 80., 1.7],
                0.,
                if phase == "burnt" { 8.6 } else { 7. },
            );
            for i in 0..8 {
                let x = -24. + 8. * i as f32;
                s.broken(
                    c,
                    [x, 5.6 * side, 1.8, 1.8],
                    0.,
                    if phase == "burnt" { 7. } else { 2.6 },
                );
                s.light(
                    DARK,
                    Vec3::new(x + 4., 1., 13.07 * side),
                    Vec2::new(0., side),
                    [1.7, 3.4],
                    false,
                );
            }
        }
        s.broken(c, [42.2, 0., 1.7, 26.], 0., 8.);
        if phase == "burnt" {
            for i in 0..6 {
                s.beam(
                    [58, 50, 46],
                    Vec3::new(-20. + 10. * i as f32, 0.8, -4.),
                    Vec3::new(-17. + 10. * i as f32, 3., 5.),
                    0.3,
                );
            }
        }
    }
    front(s, c, phase);
    porch(s, c, phase);
    tower(s, c, phase != "fallen");
    match phase {
        "new" => {
            for (x, z) in [(-60., -26.), (-60., 26.)] {
                s.block(SAND, [x, z, 1.4, 1.4], 0., 1.4);
                s.post(SAND, Vec2::new(x, z), &[(0.3, 1.4), (0.24, 5.)], 6);
                s.beam(
                    SAND,
                    Vec3::new(x, 4., z - 1.),
                    Vec3::new(x, 4., z + 1.),
                    0.24,
                );
            }
            folk(
                s,
                &[
                    (-52., 2.),
                    (-53., 4.),
                    (-55., -3.),
                    (-51., -8.),
                    (-56., 9.),
                    (-50., 12.),
                ],
                0.,
            );
        }
        "burnt" => folk(s, &[(-54., 5.)], 0.),
        "fallen" => {
            for (x, z, h) in [
                (-10., -2., 9.),
                (12., 3., 11.),
                (30., -4., 8.),
                (-28., 6., 7.),
                (-44., -9., 6.),
                (22., 15., 9.),
            ] {
                s.tree(Vec2::new(x, z), 0., h);
            }
        }
        _ => folk(s, &[(-52., 3.), (-53., 4.), (-20., 1.), (10., -2.)], 0.),
    }
}

fn front(s: &mut Site, c: Colour, phase: &str) {
    let x = -37.;
    let out = Vec2::NEG_X;
    s.block(c, [x, 0., 2.4, 27.], 0., 11.);
    s.block(tone(c, -16), [x, 0., 3., 27.6], 10.5, 11.2);
    s.block(c, [x, 0., 2.2, 15.], 11.2, 16.4);
    s.block(tone(c, -16), [x, 0., 2.8, 15.6], 16., 16.7);
    if phase != "fallen" {
        s.taper(c, [x, 0., 2., 15.], 16.7, 20.4, [1.6, 1.2]);
    } else {
        s.taper(c, [x, -3., 2., 6.], 16.7, 18.8, [1.6, 1.4]);
    }
    if phase == "new" {
        cross(s, Vec2::new(x, 0.), 20.3, 1.8);
    }
    let f = x - 1.24;
    for z in [-9., 0., 9.] {
        arch(
            s,
            SAND,
            Vec3::new(f, 0.7, z),
            out,
            [
                if z == 0. { 3. } else { 2.2 },
                if z == 0. { 5.6 } else { 4.4 },
            ],
        );
    }
    for z in [-4.6, 0., 4.6] {
        arch(s, SAND, Vec3::new(f + 0.1, 12., z), out, [1.5, 3.]);
    }
    for z in [-12.6, -5.6, 5.6, 12.6] {
        s.block(tone(c, 14), [f - 0.1, z, 0.7, 1.1], 0., 10.5);
    }
}

fn porch(s: &mut Site, c: Colour, phase: &str) {
    let gone = phase == "fallen" || phase == "mended";
    let x = -43.;
    for i in 0..8 {
        let z = -13. + 26. * i as f32 / 7.;
        if !gone {
            s.block(c, [x, z, 1.5, 1.5], 0., 6.6);
        } else if i % 3 != 1 {
            s.block(c, [x, z, 1.5, 1.5], 0., 1.8 + (i % 3) as f32);
        }
    }
    if !gone {
        s.block(c, [x, 0., 1.6, 27.6], 6.4, 9.);
        s.block(tone(c, -16), [x + 2.6, 0., 7.4, 28.], 8.8, 9.4);
        for i in 0..7 {
            let z = -11.14 + 26. * i as f32 / 7.;
            s.light(
                tone(c, -16),
                Vec3::new(x - 0.83, 4.9, z),
                Vec2::NEG_X,
                [2.3, 1.8],
                false,
            );
        }
    }
}

fn tower(s: &mut Site, c: Colour, bells: bool) {
    let p = Vec2::new(-32.6, 17.4);
    s.block(c, [p.x, p.y, 8., 8.], 0., 9.);
    s.block(tone(c, -16), [p.x, p.y, 8.7, 8.7], 8.8, 9.5);
    for v in [1., -1.] {
        for w in [1., -1.] {
            s.block(c, [p.x + 2.9 * v, p.y + 2.9 * w, 2., 2.], 9.5, 13.6);
        }
    }
    s.block(c, [p.x, p.y, 7.8, 7.8], 13.2, 14.4);
    for v in SIDES {
        s.light(DARK, point(p + 4.03 * v, 3.), v, [1.3, 2.6], false);
    }
    if bells {
        s.post(
            [150, 116, 66],
            p,
            &[(1., 10.4), (0.8, 11.2), (0.4, 12.2), (0., 12.4)],
            10,
        );
    }
}
