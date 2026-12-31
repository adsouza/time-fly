//! San Clemente in Coro, a church shaped like a cross, made of mud. Beside it there's an older cross in a
//! cage. `+z` is the front.
use super::*;

const YOLK: Colour = [238, 206, 128];
const TRIM: Colour = [246, 242, 230];
const MUD: Colour = [176, 134, 98];

pub(super) fn church(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    s.block([196, 178, 146], [8., 12., 64., 44.], 0., 0.63);
    if phase == "mass" {
        old_cross(s, Vec2::new(24., 10.));
        for (x, z) in [(-14., -4.), (-4., -9.), (36., -4.), (8., -10.)] {
            hut(s, [x, z, 7., 5.], 0.6, 2.2);
        }
        s.figure([240, 236, 224], Vec2::new(24., 12.4), 0.63, 1.7);
        folk(
            s,
            &[
                (19., 16.),
                (21., 17.),
                (23., 18.),
                (25., 17.6),
                (27., 18.),
                (29., 16.4),
                (20., 20.),
                (24., 21.),
                (28., 20.4),
            ],
            0.63,
        );
        for (x, z) in [(-20., 24.), (38., 26.), (-22., -4.)] {
            cactus(s, Vec2::new(x, z));
        }
        return;
    }
    let rain = phase == "rain";
    let parts = [[0., 0., 7.4, 26.], [0., -4.5, 20., 9.]];
    for c in parts {
        s.block(YOLK, c, 0., 6.4);
        s.block(TRIM, [c[0], c[1], c[2] + 0.4, c[3] + 0.4], 0., 1.1);
        s.block(TRIM, [c[0], c[1], c[2] + 0.5, c[3] + 0.5], 6., 6.5);
    }
    s.placed(Vec2::ZERO, 0.5 * PI, |s| {
        s.ridged(TILES, [0., 0., 27., 9.], 6.4, 3.)
    });
    s.ridged(TILES, [0., -4.5, 21.4, 10.6], 6.4, 3.);
    front(s);
    for side in [-1., 1.] {
        let v = Vec2::new(side, 0.);
        s.light(
            TRIM,
            Vec3::new(10.04 * side, 2.2, -4.5),
            v,
            [2.2, 3.2],
            false,
        );
        s.light(OAK, Vec3::new(10.1 * side, 2.4, -4.5), v, [1.6, 2.7], false);
        s.light(TRIM, Vec3::new(3.74 * side, 2.2, 5.), v, [2., 3.], false);
        s.light(OAK, Vec3::new(3.8 * side, 2.4, 5.), v, [1.4, 2.5], false);
    }
    // The cross in its little house with bars.
    let p = Vec2::new(24., 10.);
    old_cross(s, p);
    s.block(TRIM, [p.x, p.y, 6.4, 6.4], 0., 1.1);
    for v in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        s.block(TRIM, [p.x + 2.8 * v.0, p.y + 2.8 * v.1, 0.8, 0.8], 0., 4.6);
    }
    for v in SIDES {
        for i in 0..9 {
            let q = p + 2.8 * v + 0.56 * (i as f32 - 4.) * v.perp();
            s.rod(DARK, point(q, 1.), point(q, 4.4), 0.05);
        }
    }
    s.hipped(TILES, [p.x, p.y, 7.6, 7.6], [4.5, 6.8]);
    if rain {
        // Two winters of rain, on a town that's made of mud.
        for (x, z, l, w) in [(-8., 0.03, 5., 2.8), (7., 0.03, 4., 3.4)] {
            pane(s, MUD, Vec3::new(x, 1.2, z), Vec2::Y, [l, w]);
        }
        pane(s, MUD, Vec3::new(-1.6, 1.2, 13.2), Vec2::Y, [2., 2.2]);
        s.boulder(MUD, Vec2::new(-12., 3.), 0.3, 1.5);
        for i in 0..4 {
            s.block(
                [122, 130, 128],
                [-14. + 11. * i as f32, 22. + 3. * (i % 2) as f32, 7., 4.],
                0.6,
                0.66,
            );
        }
        for i in 0..5 {
            s.beam(
                OAK,
                Vec3::new(-10. + 4.4 * i as f32, 0.6, if i == 2 { 17. } else { 3.4 }),
                Vec3::new(-10. + 4.4 * i as f32, 5., if i == 2 { 13.4 } else { 0.2 }),
                0.14,
            );
        }
    }
    for (x, z, h) in [(36., 26., 6.), (-20., 26., 7.), (36., -4., 6.)] {
        s.tree(Vec2::new(x, z), 0.5, h);
    }
    folk(
        s,
        &[(16., 16.), (17., 17.), (4., 20.), (-10., 18.), (30., 20.)],
        0.66,
    );
}

/// The front, with a wavy top and a row of three bells.
fn front(s: &mut Site) {
    let z = 13.;
    s.block(YOLK, [0., z, 8.6, 1.2], 0., 8.2);
    s.block(TRIM, [0., z, 9., 1.5], 8.1, 8.6);
    s.block(YOLK, [0., z, 5.4, 1.1], 8.5, 11.2);
    s.block(TRIM, [0., z, 5.8, 1.4], 11.1, 11.5);
    s.taper(YOLK, [0., z, 3.4, 1.1], 11.4, 13.2, [0.8, 1.]);
    let out = Vec2::Y;
    for side in [-1., 1.] {
        s.block(TRIM, [3.9 * side, z + 0.6, 0.8, 0.6], 0., 8.2);
        s.light(
            DARK,
            Vec3::new(1.3 * side, 9., z + 0.6),
            out,
            [1.4, 1.8],
            false,
        );
        s.post(
            TRIM,
            Vec2::new(4. * side, z),
            &[(0.5, 8.5), (0.3, 9.6), (0., 10.2)],
            6,
        );
    }
    s.light(TRIM, Vec3::new(0., 0.6, z + 0.64), out, [3.2, 4.4], false);
    s.light(OAK, Vec3::new(0., 0.6, z + 0.7), out, [2.4, 3.8], false);
    s.light(PANE, Vec3::new(0., 5.8, z + 0.64), out, [1.4, 1.7], false);
    cross(s, Vec2::new(0., z), 13., 1.8);
}

/// Two bits of thorn wood, tied together, from the first time anybody said mass here.
fn old_cross(s: &mut Site, p: Vec2) {
    s.block([176, 168, 156], [p.x, p.y, 1.4, 1.4], 0., 1.3);
    s.beam([92, 70, 52], point(p, 1.2), point(p, 4.2), 0.13);
    s.beam(
        [92, 70, 52],
        point(p - Vec2::new(0.9, 0.), 3.3),
        point(p + Vec2::new(0.9, 0.), 3.3),
        0.12,
    );
}

fn cactus(s: &mut Site, p: Vec2) {
    let c = [96, 132, 84];
    s.post(c, p, &[(0.4, 0.), (0.45, 3.), (0., 5.)], 6);
    for side in [-1., 1.] {
        let q = p + Vec2::new(1.3 * side, 0.);
        s.beam(c, point(p, 1.6), point(q, 1.8), 0.26);
        s.post(c, q, &[(0.3, 1.7), (0.3, 3.2), (0., 4.)], 6);
    }
}
