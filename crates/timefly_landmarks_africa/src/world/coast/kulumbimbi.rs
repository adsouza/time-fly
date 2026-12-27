//! Kulumbimbi, the cathedral of the kings of Kongo at Mbanza Kongo: people say that angels built it
//! in one night. The church stood 31 m long; the choir and its arch are left.
//!
//! `+z` is west, from the choir to the door.
use super::*;

const DUSK: Colour = [40, 36, 34];

const RUBBLE: Colour = [170, 132, 104];
const DARKER: Colour = [142, 108, 86];
const LIME: Colour = [228, 220, 200];
const GRASS: Colour = [122, 142, 80];

/// The nave's half width, and where the choir's arch and the front stand.
const HALF: f32 = 7.5;
const ARCH: f32 = -8.;
const FRONT: f32 = 16.;

pub(super) fn cathedral(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let whole = stage == "church";
    s.with_finish(Finish::Stone, |s| {
        choir(s, whole);
        if whole {
            nave(s);
        } else {
            footings(s, stage == "lost");
        }
    });
    if stage == "now" {
        s.block(GRASS, [0., 5., 24., 38.], 0., LOW);
        for i in 0..5 {
            for x in [-16., 16.] {
                s.tree(Vec2::new(x, -14. + 8. * i as f32), 0., 5. + 2. * spread(i));
            }
        }
    }
    if stage == "lost" {
        for i in 0..14 {
            let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(14., 20.) * spread(i).sqrt();
            if p.x.abs() > HALF + 1. || p.y > ARCH + 3. && p.x.abs() < HALF - 2. {
                s.tree(p, 0., 4. + 5. * spread(i * 3));
            }
        }
    }
}

/// Three walls with two small windows, and the wide arch that opened to the nave.
fn choir(s: &mut Site, whole: bool) {
    let c = if whole { LIME } else { RUBBLE };
    let high = if whole { 7. } else { 5.6 };
    let (mid, half) = (ARCH - 4.6, 3.9);
    s.block(c, [0., mid - 3.9, 2. * half + 1., 1.], 0., high);
    for x in [-half, half] {
        s.block(c, [x, mid + 1., 1., 1.6], 0., high);
        s.block(c, [x, mid - 2.4, 1., 2.], 0., high);
        s.block(c, [x, mid - 0.6, 1., 1.6], 0., 2.4);
        s.block(c, [x, mid - 0.6, 1., 1.6], 4., high);
        s.block(c, [x, mid + 2.9, 1., 2.2], 0., high);
    }
    if s.near() {
        s.bay(
            c,
            Vec2::new(0., ARCH),
            0.,
            [4.4, 4.9, high],
            [2.4, 1.1],
            false,
        );
    } else {
        for x in [-2.8, 2.8] {
            s.block(c, [x, ARCH, 1.2, 1.1], 0., high);
        }
        s.block(c, [0., ARCH, 4.4, 1.1], 4.9, high);
    }
    // The altar.
    s.block(c, [0., mid - 2.6, 2.6, 1.], 0., 1.3);
    if whole {
        s.with_finish(Finish::Timber, |s| {
            thatch(s, STRAW, [0., mid - 0.4, 9.6, 9.4], 7., 4.);
        });
    } else {
        for (i, x) in [-3.6, -1.4, 2., 3.9].into_iter().enumerate() {
            s.block(
                c,
                [x, mid - 3.9, 1.1, 0.9],
                high,
                high + 0.3 + 0.5 * spread(i),
            );
        }
    }
}

/// The church as it stood: white walls, a roof of straw, and a front with one square window.
fn nave(s: &mut Site) {
    let (z, long) = (0.5 * (ARCH + FRONT), FRONT - ARCH);
    s.room(
        LIME,
        [0., z, 2. * HALF, long],
        0.9,
        [0., 7.6],
        [[1.6, 3.], [1.6, 3.], [4.6, 5.], [2.6, 4.]],
    );
    s.with_finish(Finish::Timber, |s| {
        thatch(s, STRAW, [0., z, 2. * HALF + 1.6, long + 0.6], 7.6, 6.4);
    });
    // The front rises over the straw to a point.
    let front = [[-HALF, 0.], [HALF, 0.], [1., 6.6], [-1., 6.6]].map(Vec2::from);
    s.pierced(LIME, Vec3::new(0., 7.6, FRONT + 0.2), Vec2::X, &front, 0.8);
    pane(
        s,
        DUSK,
        Vec3::new(0., 9.6, FRONT + 0.64),
        Vec2::Y,
        [1.4, 1.4],
    );
    s.block(LIME, [0., FRONT + 0.2, 0.3, 0.3], 14., 16.4);
    s.block(LIME, [0., FRONT + 0.2, 1.3, 0.3], 15.3, 15.6);
    for side in [-1., 1.] {
        for i in 0..4 {
            let at = Vec3::new(side * (HALF + 0.05), 5., ARCH + 3. + 6. * i as f32);
            pane(s, DUSK, at, Vec2::X * side, [0.9, 1.7]);
        }
    }
}

/// What is left of the nave's walls.
fn footings(s: &mut Site, fallen: bool) {
    for side in [-1., 1.] {
        for i in 0..12 {
            let z = ARCH + 1. + 2. * i as f32;
            let tall = if fallen { 2.6 } else { 0.9 };
            let high = (tall * spread(i * 3 + (side > 0.) as usize)).max(0.62)
                + 2.4 * (1. - i as f32 / 3.).max(0.);
            s.block(DARKER, [side * (HALF - 0.45), z, 0.9, 2.], 0., high);
        }
        s.block(
            DARKER,
            [side * 4.6, FRONT - 0.5, 5.8, 0.9],
            0.,
            if fallen { 2.8 } else { 0.7 },
        );
        s.block(RUBBLE, [side * 5.6, ARCH, 3., 1.], 0., 3.4);
    }
}
