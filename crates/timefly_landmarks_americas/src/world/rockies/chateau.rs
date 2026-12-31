//! The Chateau at Lake Louise. It started as a cabin with two bedrooms and it got ideas. `+z` is the lake.
use super::*;

const LAKE: Colour = [96, 178, 182];
const WALL: Colour = [226, 212, 182];
const ROOF: Colour = [92, 126, 140];
const TIMBER: Colour = [138, 100, 72];

pub(super) fn hotel(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block([112, 144, 88], [0., 6., 214., 92.], 0., LOW);
    let lake: Vec<Vec2> = (0..=10)
        .map(|i| {
            let x = -104. + 20.8 * i as f32;
            Vec2::new(x, 41. + 0.0012 * x * x)
        })
        .chain([Vec2::new(104., 62.), Vec2::new(-104., 62.)])
        .collect();
    s.polygon(LAKE, &lake, 0., LOW + 0.05);
    for i in 0..s.steps(44, 26, 12) {
        let x = -104. + 208. * odd(i + 20);
        let z = -37. + 7. * odd(i + 90);
        fir(s, Vec2::new(x, z), 0.4, 12. + 9. * odd(i + 150));
    }
    if phase == "chalet" {
        chalet(s);
    } else {
        wing(s, [54., 0., 70., 16.], 7);
        wing(s, [-28., 0., 94., 18.], 8);
        tower(s, Vec2::new(19., 2.), 33.);
        tower(s, Vec2::new(-74., 2.), 29.);
        // A long low room with big round windows, for having tea and saying "well" in.
        s.block(WALL, [-28., 13., 60., 8.], 0.2, 6.4);
        s.block(LIME, [-28., 13., 60.8, 8.8], 6.3, 7.);
        for i in 0..s.steps(11, 11, 6) {
            let n = s.steps(11, 11, 6) as f32;
            let x = -28. + 58. * ((i as f32 + 0.5) / n - 0.5);
            s.light(PANE, Vec3::new(x, 1., 17.04), Vec2::Y, [3.4, 4.6], false);
        }
        if phase == "now" {
            s.placed(Vec2::new(94., -12.), 0.35, |s| {
                wing(s, [0., 0., 34., 15.], 7);
            });
            canoes(s);
        }
        garden(s);
    }
}

/// A big wing: pale walls, `floors` rows of windows, a steep roof with little windows in that too.
fn wing(s: &mut Site, [x, z, l, w]: [f32; 4], floors: usize) {
    let h = 3.3 * floors as f32 - 2.;
    s.block([168, 156, 140], [x, z, l + 0.5, w + 0.5], 0., 3.4);
    s.block(WALL, [x, z, l, w], 3.2, h);
    s.block(LIME, [x, z, l + 0.8, w + 0.8], h - 0.5, h);
    s.taper(ROOF, [x, z, l + 1.6, w + 1.8], h, h + 7.4, [l - 5., 3.]);
    rows(s, [x, z, l, w], floors - 1, 1.2);
    let n = (l / if s.near() { 8. } else { 14. }) as usize;
    for i in 0..n {
        let u = x + l * ((i as f32 + 0.5) / n as f32 - 0.5);
        for v in [-1., 1.] {
            let c = z + v * (0.5 * w - 1.);
            s.block(WALL, [u, c, 2.4, 2.4], h, h + 2.7);
            s.gable(ROOF, [u, c, 2.9, 3.], h + 2.6, 1.5);
            pane(
                s,
                PANE,
                Vec3::new(u, h + 0.7, c + 1.22 * v),
                Vec2::Y * v,
                [1.2, 1.6],
            );
        }
    }
}

fn rows(s: &mut Site, [x, z, l, w]: [f32; 4], floors: usize, wide: f32) {
    let n = (l / if s.near() { 3.6 } else { 7.2 }) as usize;
    for f in 0..floors {
        let y = 1. + 3.1 * f as f32;
        for i in 0..n {
            let u = x + l * ((i as f32 + 0.5) / n as f32 - 0.5);
            for v in [-1., 1.] {
                let at = Vec3::new(u, y, z + v * (0.5 * w + 0.28));
                if s.full() {
                    sash(s, LIME, at, Vec2::Y * v, [wide, 1.8]);
                } else {
                    pane(s, PANE, at, Vec2::Y * v, [wide, 1.8]);
                }
            }
        }
    }
}

fn tower(s: &mut Site, p: Vec2, top: f32) {
    s.block(WALL, [p.x, p.y, 14., 22.], 0., top - 8.);
    s.block(LIME, [p.x, p.y, 14.9, 22.9], top - 8.6, top - 7.9);
    s.taper(ROOF, [p.x, p.y, 15.6, 23.6], top - 8., top, [5., 9.]);
    for f in 0..(((top - 9.) / 3.1) as usize) {
        for x in [-4., 0., 4.] {
            for v in [-1., 1.] {
                pane(
                    s,
                    PANE,
                    Vec3::new(p.x + x, 1. + 3.1 * f as f32, p.y + 11.02 * v),
                    Vec2::Y * v,
                    [1.5, 1.9],
                );
            }
        }
    }
}

/// Where it began: a log house with a porch, for people who'd got off the train and kept walking.
fn chalet(s: &mut Site) {
    s.block(TIMBER, [-12., 8., 17., 10.], 0.2, 4.4);
    s.ridged([116, 92, 74], [-12., 8., 19., 15.], 4.3, 4.);
    for x in [-19., -14.6, -9.4, -5.] {
        s.block(OAK, [x, 15., 0.3, 0.3], 0.3, 4.3);
    }
    s.block([152, 122, 92], [-12., 14., 17., 3.], 0.3, LOW + 0.4);
    for x in [-17., -7.] {
        sash(s, LIME, Vec3::new(x, 1.4, 13.), Vec2::Y, [1.4, 1.5]);
    }
    pane(s, DARK, Vec3::new(-12., 0.9, 13.), Vec2::Y, [1.3, 2.3]);
    s.block([132, 124, 116], [-6., 5., 1.5, 1.5], 3., 10.);
    for (x, z) in [(14., 20.), (20., 17.)] {
        s.post(
            [226, 216, 194],
            Vec2::new(x, z),
            &[(2.2, LOW - 0.1), (0.1, 3.6)],
            s.steps(6, 5, 4),
        );
    }
    folk(s, &[(-10., 18.), (-6., 20.), (12., 24.)], LOW);
}

/// Poppies. They come up at the last minute and do the whole summer at once.
fn garden(s: &mut Site) {
    s.block([196, 184, 164], [-6., 34., 190., 4.], 0.3, LOW + 0.1);
    for i in 0..s.steps(46, 24, 10) {
        let p = Vec2::new(-90. + 170. * odd(i + 400), 24. + 7. * odd(i + 500));
        s.boulder(
            [[214, 74, 54], [232, 172, 66], [236, 226, 214]][i % 3],
            p,
            LOW,
            0.7 + 0.4 * odd(i),
        );
    }
    folk(
        s,
        &[
            (-50., 34.),
            (-46., 33.4),
            (-20., 34.6),
            (6., 34.),
            (12., 33.),
            (40., 34.4),
        ],
        LOW + 0.1,
    );
}

/// Red canoes, tied up in a row like shoes.
fn canoes(s: &mut Site) {
    s.block([158, 130, 98], [-70., 46., 26., 3.], 0.3, 1.5);
    s.block(TIMBER, [-88., 45., 9., 8.], 0.3, 5.);
    s.ridged([176, 74, 58], [-88., 45., 11., 10.], 4.9, 3.);
    for i in 0..6 {
        let at = if i == 5 {
            Vec2::new(-20., 54.)
        } else {
            Vec2::new(-80. + 4. * i as f32, 50.8)
        };
        s.placed(at, if i == 5 { 0.3 } else { 0.5 * PI }, |s| {
            let hull = [
                (-2.6, 0.),
                (-1.4, 0.5),
                (1.4, 0.5),
                (2.6, 0.),
                (1.4, -0.5),
                (-1.4, -0.5),
            ]
            .map(|(x, z)| Vec2::new(x, z));
            s.polygon([198, 56, 48], &hull, LOW, LOW + 0.5);
        });
    }
    folk(s, &[(-20.8, 53.8), (-19., 54.3)], LOW + 0.4);
}
