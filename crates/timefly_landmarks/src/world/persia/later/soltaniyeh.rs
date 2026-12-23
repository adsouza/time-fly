//! The dome of Soltaniyeh, 1312: a khan of the Mongols built his tomb with eight sides, eight
//! towers and a turquoise dome in two shells 49 m up, a hundred years before Florence tried the
//! same. A fly can go in and round the gallery.
//!
//! `+z` looks north, `-z` is where the older-looking chapel sticks out behind.
use super::super::super::super::parts::hollow_dome;
use super::*;

/// From the middle to the middle of a side, outside and in.
const OUT: f32 = 19.;
const IN: f32 = 12.8;
/// The heights of the gallery's floor, the cornice and the dome's foot.
const GALLERY: f32 = 24.5;
const EAVES: f32 = 31.5;
const FOOT: f32 = 33.;
const TOP: f32 = 50.;
const SIDE: f32 = 0.828_427_1;

pub(super) fn tomb(s: &mut Site) {
    let bare = s.phase == Some("bare");
    s.block(FLAGS, [0., 0., 44., 54.], 0., LOW);
    let skin = if bare { WORN } else { TURQUOISE };
    s.with_finish(Finish::Brick, |s| {
        for i in 0..8 {
            let out = radial(i, 8);
            wall(s, out, i, bare);
        }
        let floor =
            |r: f32| -> Vec<Vec2> { (0..8).map(|i| radial(2 * i + 1, 16) * r * 1.0824).collect() };
        s.polygon(FLAGS, &floor(OUT - 2.), 0., LOW + 0.3);
        chapel(s);
    });
    if s.near() {
        let (n, rings) = (s.steps(32, 16, 8), s.steps(9, 5, 3));
        hollow_dome(
            &mut s.m,
            Vec2::ZERO,
            0.,
            TAU,
            IN - 0.2,
            IN + 1.6,
            FOOT,
            TOP - FOOT,
            n,
            rings,
            skin,
            CREAM,
            BUFF,
            12,
        );
    } else {
        s.onion(skin, Vec2::ZERO, FOOT, [IN + 1.6, TOP - FOOT], 0.);
    }
    s.ring(skin, Vec2::ZERO, [IN - 0.2, IN + 1.9], EAVES, FOOT + 0.8);
    for i in 0..8 {
        let p = radial(2 * i + 1, 16) * (OUT - 2.4) * 1.08;
        if bare {
            // Stumps, of all lengths, and one that was left whole.
            let h = if i == 3 { 12. } else { 2. + 5. * spread(i * 5) };
            s.post(
                WORN,
                p,
                &[(1.6, EAVES), (1.4, EAVES + h)],
                s.steps(10, 8, 5),
            );
        } else {
            s.spire(BUFF, TURQUOISE, p, [EAVES, 17., 1.6]);
        }
    }
}

/// One side: a great blind arch below, a door in some, and three arches of the gallery over it.
fn wall(s: &mut Site, out: Vec2, i: usize, bare: bool) {
    let near = s.near();
    s.placed(Vec2::ZERO, facing(out), |s| {
        let (mid, deep) = (0.5 * (OUT + IN), OUT - IN);
        let long = OUT * SIDE;
        if !near {
            let [a, b] = [0.5 * long, 0.5 * IN * SIDE];
            let line = [[-a, OUT], [a, OUT], [b, IN], [-b, IN]].map(Vec2::from);
            s.polygon(BUFF, &line, 0., EAVES);
            s.panel(NIGHT, Vec2::new(0., OUT), Vec2::Y, [7., 15.], LOW);
            return;
        }
        // Each side is as long as the inner face, and the corners are filled.
        let inner = IN * SIDE;
        let wide = 7.6;
        s.bay(
            BUFF,
            Vec2::new(0., mid),
            0.,
            [wide, 17., GALLERY],
            [inner - wide, deep],
            true,
        );
        for side in [-1., 1.] {
            let [a, b] = [0.5 * inner, 0.5 * long];
            let line = [[side * a, IN], [side * a, OUT], [side * b, OUT]].map(Vec2::from);
            s.polygon(BUFF, &line, 0., EAVES);
        }
        // Doors to the north and the east; elsewhere the arch is shut with a thinner wall.
        if i == 2 || i == 0 {
            s.bay(
                FIRED,
                Vec2::new(0., OUT - 1.4),
                LOW,
                [2.8, 6., 17.6],
                [wide - 2.6, 0.8],
                true,
            );
        } else {
            s.block(FIRED, [0., OUT - 1.4, wide + 0.2, 0.8], 0., 17.4);
            s.panel(NIGHT, Vec2::new(0., OUT - 0.98), Vec2::Y, [2., 3.4], 10.);
        }
        let third = inner / 3.;
        for k in [-1., 0., 1.] {
            let crown = if k == 0. { 5.2 } else { 4.4 };
            for z in [OUT - 0.7, IN + 0.5] {
                s.bay(
                    BUFF,
                    Vec2::new(k * third, z),
                    GALLERY,
                    [third - 1.1, GALLERY + crown, EAVES - 0.8],
                    [1.1, 1.],
                    true,
                );
            }
        }
        s.block(BUFF, [0., mid, inner, deep], EAVES - 0.8, EAVES);
        let band = if bare { WORN } else { TURQUOISE };
        for (y, high) in [(EAVES - 0.4, 0.9), (GALLERY - 0.6, 0.5)] {
            s.block(band, [0., OUT, long - 0.4, 0.3], y, y + high);
        }
        if !bare {
            let line = pointed(wide + 1.6, 18.2, 6);
            let hole = pointed(wide + 0.2, 17.1, 6);
            let at = |p: Vec2| Vec3::new(p.x, p.y, OUT + 0.08);
            for (a, b) in line.windows(2).zip(hole.windows(2)) {
                let quad = [at(a[0]), at(a[1]), at(b[1]), at(b[0])];
                face(s.m.part(COBALT), &quad, Vec3::Z);
            }
        }
    });
}

/// The chapel behind, where he may lie.
fn chapel(s: &mut Site) {
    let at = [0., -22.2, 17.6, 7.8];
    s.block(FIRED, at, 0., 15.4);
    s.block(BUFF, [0., -22.2, 18.2, 8.4], 15.4, 16.2);
    let [a, b] = [-7.6, 7.6].map(|x| Vec2::new(x, -26.1));
    s.blind(NIGHT, [a, b], Vec2::NEG_Y, 3, [4., 2.6, 8.]);
}
