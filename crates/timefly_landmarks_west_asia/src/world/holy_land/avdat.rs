//! Avdat, a Nabataean town on the incense road. `+x` runs along the acropolis north of east and
//! `+z` south-east.
use super::*;

const CREAM: Colour = [220, 196, 148];
const CREAM_WORN: Colour = [198, 172, 126];
/// The top of the terrace the temple stands on.
const TERRACE: f32 = 4.2;
const NONE: [f32; 2] = [0., 0.];
/// The mapped fortress and the churches.
const FORT: [f32; 4] = [36.5, -9.5, 62., 43.];
const THEODORE: [f32; 4] = [-17., 16., 24., 13.4];
const NORTH: [f32; 4] = [-52., -10., 25., 14.];

pub(super) fn town(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        // The terrace, faced with drafted stones on its west and north.
        s.block(CREAM_WORN, [-40., -6., 88., 58.], 0., TERRACE);
        s.climb(
            CREAM,
            Vec3::new(-92., 0., -4.),
            Vec3::new(-84., TERRACE, -4.),
            6.,
            0.,
        );
        // The way on to the fortress and out to the east is level with the terrace.
        s.block(CREAM_WORN, [50., -6., 92., 58.], 0., TERRACE - 0.1);
        for x in [-70., -40., -10., 20., 50., 80.] {
            s.taper(CREAM_WORN, [x, 27., 30., 9.], 0., TERRACE - 0.3, [30., 1.]);
            s.taper(CREAM_WORN, [x, -39., 30., 9.], 0., TERRACE - 0.3, [30., 1.]);
        }
        match s.phase {
            Some("temple") => temple(s),
            Some("churches") => {
                fort(s, true);
                church(s, THEODORE, true);
                church(s, NORTH, true);
                houses(s, true);
            }
            _ => {
                fort(s, false);
                church(s, THEODORE, false);
                church(s, NORTH, false);
                houses(s, false);
                let n = s.steps(150, 60, 18);
                s.strewn(CREAM_WORN, [-10., -4., 140., 48.], TERRACE - 0.2, n, 1.2);
            }
        }
        lookout(s);
    });
    if s.phase == Some("dug") {
        // Vines grown again the old way, and a shelter for visitors.
        for i in 0..s.steps(40, 24, 8) {
            let p = Vec2::new(-70. + 6. * (i % 10) as f32, 40. + 4. * (i / 10) as f32);
            s.roundel(LEAF, p.into(), &[(0.7, 0.), (0.9, 0.8), (0., 1.5)]);
        }
    }
}

/// The temple of the deified King Obodas, behind a colonnade along the terrace's edge.
fn temple(s: &mut Site) {
    let y = TERRACE;
    s.block(ASHLAR, [-54., -8., 18., 15.], y, y + 1.2);
    s.room(
        CREAM,
        [-55., -8., 14., 11.],
        1.1,
        [y + 1.2, y + 9.6],
        [NONE, [2.4, 4.6], NONE, NONE],
    );
    s.block(ROOF, [-55., -8., 12.6, 9.6], y + 9.6, y + 9.8);
    s.teeth(CREAM, [-55., -8., 14., 11.], y + 9.6, 1.8);
    let n = s.steps(12, 8, 5);
    for z in [-12., -8. - 1.6, -8. + 1.6, -4.] {
        let line = [
            (0.6, y + 1.2),
            (0.48, y + 1.7),
            (0.42, y + 7.8),
            (0.75, y + 8.6),
        ];
        s.post(CREAM, Vec2::new(-46.4, z), &line, n);
    }
    s.block(CREAM, [-46.9, -8., 2.6, 10.6], y + 8.6, y + 9.6);
    // Covered walks round the court, and the gate tower on the south.
    for i in 0..17 {
        let x = -80. + 5. * i as f32;
        for z in [-31., 19.] {
            s.post(
                CREAM,
                Vec2::new(x, z),
                &[(0.42, y), (0.34, y + 3.6), (0.55, y + 4.2)],
                n,
            );
        }
    }
    for (z, wall) in [(-31., -34.4), (19., 22.4)] {
        s.block(CREAM, [-40., wall, 86., 1.], y, y + 4.2);
        s.block(
            CLAY_TILE,
            [-40., 0.5 * (z + wall), 86., 4.6],
            y + 4.2,
            y + 4.8,
        );
    }
    s.room(
        CREAM,
        [-10., -34., 9., 9.],
        1.4,
        [y, y + 8.4],
        [NONE, NONE, [2.4, 4.], [2.4, 4.]],
    );
    s.block(ROOF, [-10., -34., 9., 9.], y + 8.4, y + 8.8);
    // The camp of goat-hair tents beyond.
    for i in 0..8 {
        let p = Vec2::new(28. + 14. * (i % 4) as f32, -14. + 18. * (i / 4) as f32);
        s.taper([70, 58, 50], [p.x, p.y, 8., 5.], y, y + 2.2, [6.4, 0.3]);
    }
}

/// The fortress of about 500: walls over 2 m thick with three towers a side, a well and a chapel.
fn fort(s: &mut Site, whole: bool) {
    let [x, z, l, w] = FORT;
    let y = TERRACE - 0.1;
    let restored = s.phase == Some("dug");
    let (c, h) = if whole {
        (CREAM, 6.6)
    } else {
        (CREAM_WORN, if restored { 3.4 } else { 2.2 })
    };
    if whole || restored {
        s.room(
            c,
            FORT,
            2.1,
            [y, y + h],
            [[3., 3.4], [3., 3.4], NONE, [2., 3.]],
        );
    } else {
        s.rooms_left(c, FORT, [1, 1], 2.1, [y, h]);
    }
    if whole {
        s.teeth(c, FORT, y + h, 2.2);
    }
    for i in 0..3 {
        for k in 0..3 {
            if i == 1 && k == 1 {
                continue;
            }
            let p = Vec2::new(x + 0.5 * l * (i as f32 - 1.), z + 0.5 * w * (k as f32 - 1.));
            let at = [p.x, p.y, 6.6, 6.6];
            // Leave the middle gates free.
            if k == 1 {
                for side in [-1., 1.] {
                    let hi = if whole { 8.2 } else { h };
                    s.block(c, [p.x, p.y + 4.4 * side, 6., 4.], y, y + hi);
                }
                continue;
            }
            let hi = if whole {
                9.4
            } else {
                h + 0.6 * spread(3 * i + k)
            };
            s.block(c, at, y, y + hi);
            if whole {
                s.teeth(c, at, y + hi, 1.8);
            }
        }
    }
    s.ring(c, Vec2::new(x, z), [2.2, 3.], y, y + 1.);
    s.block(DARK, [x, z, 3., 3.], y, y + 0.1);
    let chapel = [x - 14., z - 14., 13., 7.];
    if whole {
        s.room(c, chapel, 0.8, [y, y + 5.], [[1.4, 2.4], NONE, NONE, NONE]);
        s.gable(CLAY_TILE, [chapel[0], chapel[1], 13.6, 7.8], y + 5., 1.9);
    } else {
        s.rooms_left(c, chapel, [1, 1], 0.8, [y, 1.6]);
    }
}

/// A church of three aisles with its round east end along `+x` and a yard before it.
fn church(s: &mut Site, [x, z, l, w]: [f32; 4], whole: bool) {
    let y = TERRACE;
    let restored = s.phase == Some("dug");
    let n = s.steps(12, 8, 5);
    s.block(PATCH, [x, z, l - 1., w - 1.], y, y + 0.2);
    for i in 0..7 {
        for side in [-1., 1.] {
            let p = Vec2::new(x - 0.36 * l + 0.115 * l * i as f32, z + side * 0.2 * w);
            let share = if whole {
                1.
            } else {
                0.3 + 0.7 * spread(i * 2 + 7)
            };
            let tall = whole || (restored && i < 4 && x > -30.);
            let hi = if tall { 4.4 } else { 4. * share };
            s.post(CREAM, p, &[(0.42, y), (0.32, y + 0.5), (0.3, y + hi)], n);
            if tall {
                s.block(CREAM, [p.x, p.y, 0.9, 0.9], y + hi, y + hi + 0.4);
            }
        }
    }
    let apse = Vec2::new(x + 0.5 * l - 3.4, z);
    if whole {
        s.room(
            CREAM,
            [x, z, l, w],
            0.8,
            [y, y + 5.6],
            [[1.8, 3.2], NONE, NONE, NONE],
        );
        for side in [-1., 1.] {
            s.block(CREAM, [x, z + side * 0.2 * w, l, 0.8], y + 4.8, y + 8.4);
            s.block(
                CLAY_TILE,
                [x, z + side * 0.36 * w, l, 0.32 * w],
                y + 5.6,
                y + 6.1,
            );
        }
        for side in [-1., 1.] {
            let end = [x + side * 0.5 * (l - 0.8), z, 0.8, 0.4 * w];
            s.block(CREAM, end, y + 5.6, y + 8.4);
        }
        s.gable(CLAY_TILE, [x, z, l + 0.6, 0.4 * w + 1.6], y + 8.4, 2.3);
        s.rooms_left(
            CREAM,
            [x - 0.5 * l - 7., z, 14., 13.],
            [1, 1],
            0.8,
            [y, 3.4],
        );
    } else {
        s.rooms_left(
            CREAM_WORN,
            [x, z, l, w],
            [1, 1],
            0.8,
            [y, if restored { 3. } else { 2. }],
        );
        let m = s.steps(8, 6, 4);
        for i in 0..m {
            let at = |i: usize| apse + Vec2::from_angle(PI * (i as f32 / m as f32 - 0.5)) * 2.6;
            segment(&mut s.m, CREAM, at(i), at(i + 1), y, y + 3.6, 0.7);
        }
        s.rooms_left(
            CREAM_WORN,
            [x - 0.5 * l - 7., z, 14., 13.],
            [1, 1],
            0.8,
            [y, 1.4],
        );
    }
}

/// Houses east of the fortress, and the caves' front rooms.
fn houses(s: &mut Site, whole: bool) {
    let y = TERRACE - 0.1;
    for (x, z, l, w) in [
        (80., -20., 17., 15.),
        (81., 2., 18., 14.),
        (-74., -22., 15., 14.),
    ] {
        if whole {
            s.yard_house(CREAM, [x, z, l, w], 4., [y, y + 3.6]);
        } else {
            s.rooms_left(CREAM_WORN, [x, z, l, w], [3, 2], 0.7, [y, 1.5]);
        }
    }
}

/// The square tower of 293, kept up as a lookout.
fn lookout(s: &mut Site) {
    if s.phase == Some("temple") {
        return;
    }
    let (c, h) = match s.phase {
        Some("ruin") => (CREAM_WORN, 5.2),
        _ => (CREAM, 11.),
    };
    let y = TERRACE - 0.1;
    let at = [91., 17., 6., 6.];
    s.block(c, at, y, y + h);
    let door = Vec3::new(88., y, 17.);
    s.relief(DARK, door, Vec2::NEG_X, &arch(1.2, 2.2, false, 2), 0.06);
    if h > 6. {
        s.teeth(c, at, y + h, 1.8);
    }
}
