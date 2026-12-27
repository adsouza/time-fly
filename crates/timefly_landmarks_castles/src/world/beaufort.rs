//! Beaufort, a castle on a cliff above the Litani, fought over for nine centuries. `+x` is near
//! north and `+z` near east, over the drop.
use super::anatolia::{ROOF, arch};
use super::castles::segment;
use super::greek::PATCH;
use super::*;

const GREY: Colour = [178, 168, 146];
const GREY_WORN: Colour = [156, 146, 124];

/// The mapped outline, round by the west.
const LINE: [[f32; 2]; 20] = [
    [67., 20.],
    [58., -4.],
    [41., -13.],
    [26., -15.],
    [25., -18.],
    [-11., -35.],
    [-40., -31.],
    [-63., -35.],
    [-67., -28.],
    [-60., -19.],
    [-51., -3.],
    [-43., 3.],
    [-40., 8.],
    [-38., 18.],
    [-58., 18.],
    [-57., 26.],
    [1., 35.],
    [6., 29.],
    [28., 23.],
    [48., 22.],
];

pub(super) fn castle(s: &mut Site) {
    let whole = s.phase == Some("castle");
    let c = if whole { GREY } else { GREY_WORN };
    s.with_finish(Finish::Stone, |s| {
        // The upper ward stands on a long spine of rock.
        s.taper(GREY_WORN, [-8., -14., 104., 34.], 0., 8., [94., 26.]);
        s.taper(GREY_WORN, [-44., -20., 40., 26.], 0., 7.6, [34., 20.]);
        for (i, a) in LINE.into_iter().enumerate() {
            let b = Vec2::from(LINE[(i + 1) % LINE.len()]);
            let a = Vec2::from(a);
            let west = i < 10;
            let h = if west { 17. } else { 9. };
            if whole {
                segment(&mut s.m, c, a, b, 0., h, 2.6);
                let n = ((b - a).length() / 3.) as usize;
                for k in 0..if s.near() { n } else { 0 } {
                    let at = |t: f32| a.lerp(b, (k as f32 + t) / n as f32);
                    segment(&mut s.m, c, at(0.2), at(0.75), h, h + 1.2, 0.9);
                }
                continue;
            }
            // Shells and quarrying left the west side highest.
            let n = s.steps(((b - a).length() / 4.) as usize, 2, 1).max(1);
            for k in 0..n {
                let at = |k: usize| a.lerp(b, k as f32 / n as f32);
                let share = if west { 0.4 } else { 0.24 } + 0.45 * spread(i * 9 + k);
                segment(&mut s.m, c, at(k), at(k + 1), 0., h * share, 2.4);
            }
        }
        keep(s, c, whole);
        towers(s, c, whole);
        halls(s, c, whole);
        // Cut in the rock on the south and west, a dry ditch with cisterns: shown by its bridge.
        s.climb(
            GREY_WORN,
            Vec3::new(-72., 0., -24.),
            Vec3::new(-61., 7., -24.),
            4.,
            0.,
        );
        if !whole {
            let more = if s.phase == Some("scarred") { 2 } else { 1 };
            let n = more * s.steps(50, 24, 8);
            s.strewn(GREY_WORN, [0., 16., 84., 18.], 0., n, 2.2);
            s.strewn(GREY_WORN, [-8., -14., 84., 20.], 7.8, n, 1.8);
        }
    });
}

/// The square keep, 12 m on a side, against the western wall.
fn keep(s: &mut Site, c: Colour, whole: bool) {
    let at = [2., -21.6, 12., 12.];
    let none = [0., 0.];
    let h = if whole { 27. } else { 15.4 };
    s.room(c, at, 2.8, [8., h], [none, none, none, [1.8, 3.2]]);
    if whole {
        s.block(ROOF, [2., -21.6, 12., 12.], h, h + 0.5);
        s.teeth(c, at, h + 0.5, 2.4);
    } else {
        s.broken(c, [2., -26.2, 12., 2.8], h, 1.8);
        s.block(c, [6.6, -26.2, 2.8, 2.8], h, h + 3.5);
    }
    if s.near() {
        let line = arch(3., 4.4, true, s.steps(4, 2, 1));
        let at = Vec3::new(2., 8., -15.58);
        s.relief(PATCH, at, Vec2::Y, &line, 0.05);
        let line = arch(1.8, 3.2, true, s.steps(4, 2, 1));
        s.relief(DARK, at + Vec3::Z * 0.06, Vec2::Y, &line, 0.04);
    }
}

fn towers(s: &mut Site, c: Colour, whole: bool) {
    // Two round-fronted ones on the south, where the ground gives least help.
    for (p, r, h) in [
        (Vec2::new(-62., -30.), 6., 22.),
        (Vec2::new(-56., -12.), 6.5, 21.),
        (Vec2::new(-24., -31.), 5., 21.),
        (Vec2::new(26., -15.), 5., 20.),
        (Vec2::new(60., 6.), 7., 19.),
    ] {
        let h = if whole { h } else { 0.56 * h };
        let n = s.steps(14, 9, 6);
        s.post(c, p, &[(1.18 * r, 0.), (r, 5.), (r, h)], n);
        if whole {
            for i in 0..s.steps(9, 6, 0) {
                let q = p + radial(i, s.steps(9, 6, 1)) * (r - 0.5);
                s.block(c, [q.x, q.y, 1.2, 1.2], h, h + 1.3);
            }
        }
    }
}

/// Vaulted halls in the wards.
fn halls(s: &mut Site, c: Colour, whole: bool) {
    let none = [0., 0.];
    for (at, lo, h) in [
        ([-20., -14., 22., 11.], 8., 8.),
        ([22., -6., 18., 10.], 8., 7.),
        ([-30., 24., 40., 9.], 0., 6.),
        ([18., 18., 34., 8.], 0., 6.),
    ] {
        let [x, z, l, w] = at;
        if whole {
            s.room(
                c,
                at,
                1.4,
                [lo, lo + h],
                [none, none, [2.4, 3.4], [2.4, 3.4]],
            );
            s.block(ROOF, [x, z, l, w], lo + h, lo + h + 0.5);
        } else {
            s.room(
                c,
                at,
                1.4,
                [lo, lo + 0.4 * h],
                [none, none, [2.4, 3.4], [2.4, 3.4]],
            );
            s.broken(c, [x, z - 0.5 * w, l, 1.6], lo, 0.8 * h);
            // Part of a vault still spans the walls.
            if s.phase == Some("ruin") {
                s.block(
                    c,
                    [x + 0.3 * l, z, 0.3 * l, w],
                    lo + 0.8 * h,
                    lo + 0.8 * h + 0.9,
                );
                for side in [-1., 1.] {
                    let z = z + side * 0.5 * (w - 1.4);
                    s.block(c, [x + 0.3 * l, z, 0.3 * l, 1.4], lo, lo + 0.8 * h);
                }
            }
        }
    }
}
