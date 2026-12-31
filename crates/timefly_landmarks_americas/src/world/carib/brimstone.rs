//! Brimstone Hill on St Kitts: a lump of old volcano with walls of its own black stone on top, all of it
//! carried up by slaves. `-x` looks at the sea.
use super::*;

const BLACK: Colour = [104, 98, 92];
const QUOIN: Colour = [206, 194, 168];

pub(super) fn fortress(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let ring = |a: f32, b: f32| -> Vec<Vec2> {
        (0..36)
            .map(|i| {
                let t = TAU * (i as f32 + 0.37) / 36.;
                Vec2::new(a * t.cos(), b * t.sin()) * (1. + 0.06 * (3. * t).sin())
            })
            .collect()
    };
    let rings = [
        (ring(150., 124.), 0.),
        (ring(112., 92.), 12.),
        (ring(66., 60.), 21.),
        (ring(50., 46.), 36.),
    ];
    s.crag(&[TURF, tone(TURF, -10), ROCK, TURF], &rings, 8., 0.03);
    match phase {
        "guns" => {
            for i in 0..4 {
                let v = Vec2::from_angle(PI + 0.36 * (i as f32 - 1.5));
                gun(s, 34. * v, 36., v);
            }
            for (x, z) in [(6., -12.), (8., 10.)] {
                hut(s, [x, z, 8., 5.], 36., 2.4);
            }
            flag(s, Vec2::new(-20., 0.), 36.);
            folk(s, &[(-28., 4.), (-30., -6.), (-14., 6.), (-12., -2.)], 36.);
        }
        _ => {
            lower(s, phase);
            citadel(s, phase);
            path(s);
        }
    }
    if phase == "siege" {
        // The French, with a hundred guns in the cane fields. Some of the cannonballs missed the whole hill.
        for i in 0..5 {
            let p = Vec2::new(-150. + 5. * i as f32, 60. + 13. * i as f32);
            gun(s, p, 0.6, -p.normalize());
            s.ridged(LIME, [p.x - 12., p.y + 8., 5., 4.], 0.2, 2.6);
        }
        for i in 0..7 {
            let v = Vec2::from_angle(2.2 + 0.2 * i as f32);
            s.boulder([70, 64, 60], 58. * v, 26., 2. + (i % 3) as f32);
        }
    }
    if phase == "now" {
        folk(s, &[(-16., 4.), (-15., 5.), (0., -8.), (14., 2.)], 46.);
        folk(s, &[(-96., 4.), (-94., 5.), (-90., -10.)], 25.);
    }
}

/// The citadel, a star with thick sides, and rooms inside the walls where it's cool.
fn citadel(s: &mut Site, phase: &str) {
    let old = matches!(phase, "siege");
    let empty = phase == "empty";
    let r = if old { 27. } else { 31. };
    let star: Vec<Vec2> = (0..12)
        .map(|i| {
            Vec2::from_angle(TAU * i as f32 / 12. + 0.2) * if i % 2 == 0 { r } else { 0.76 * r }
        })
        .collect();
    let top = if old { 42. } else { 46. };
    s.polygon(BLACK, &star, 34., top);
    if old {
        for i in 0..12 {
            s.strip(
                BLACK,
                [0.97 * star[i], 0.97 * star[(i + 1) % 12]],
                [top, top + 1.6],
                1.4,
            );
        }
        s.broken(BLACK, [-20., 0., 3., 20.], top, 1.8);
        flag(s, Vec2::ZERO, top);
        return;
    }
    let rim: Vec<Vec2> = star.iter().map(|p| 1.02 * *p).collect();
    s.polygon(QUOIN, &rim, top - 1.4, top - 0.9);
    for i in 0..12 {
        let [a, b] = [0.96 * star[i], 0.96 * star[(i + 1) % 12]];
        if !(empty && i % 4 == 1) {
            parapet(s, BLACK, &[a, b], top);
        }
        if i % 2 == 0 {
            let v = star[i].normalize();
            s.post(QUOIN, star[i], &[(0.8, 34.), (0.7, top)], 5);
            gun(s, 0.8 * star[i], top, v);
        }
    }
    // The barrack rooms round the yard, one side with a row of arches.
    s.block(QUOIN, [6., 0., 9., 26.], top - 0.1, top + 4.4);
    for i in 0..6 {
        s.light(
            DARK,
            Vec3::new(1.46, top, -10.5 + 4.2 * i as f32),
            Vec2::NEG_X,
            [2.8, 3.6],
            false,
        );
    }
    if empty {
        s.broken(QUOIN, [6., 0., 9., 26.], top + 4.3, 1.);
        for i in 0..8 {
            let v = Vec2::from_angle(2.4 * i as f32) * (4. + 2.4 * i as f32);
            s.boulder([92, 128, 70], v, top - 0.2, 1.2);
        }
    } else {
        s.block(BLACK, [6., 0., 9.6, 26.6], top + 4.3, top + 5.);
        flag(s, Vec2::new(16., -8.), top);
    }
    s.stairs([-39., 0., 16., 5.], 36., top);
}

/// The Prince of Wales's bastion and the barracks lower down, where the road comes up.
fn lower(s: &mut Site, phase: &str) {
    let ring: Vec<Vec2> = [
        (-126., -22.),
        (-108., -34.),
        (-80., -30.),
        (-72., 0.),
        (-80., 30.),
        (-108., 34.),
        (-126., 22.),
        (-134., 0.),
    ]
    .map(Vec2::from)
    .to_vec();
    let top = 25.;
    s.polygon(BLACK, &ring, 0., top);
    for i in [0, 1, 4, 5, 6, 7] {
        let [a, b] = [0.99 * ring[i], 0.99 * ring[(i + 1) % 8]];
        parapet(s, BLACK, &[a, b], top);
    }
    for i in 0..5 {
        gun(s, Vec2::new(-124., -14. + 7. * i as f32), top, Vec2::NEG_X);
    }
    let c = [-94., -14., 26., 8.];
    if phase == "empty" {
        s.rooms_left(BLACK, c, [4, 1], 0.9, [top, 4.]);
    } else {
        s.block(BLACK, c, top - 0.1, top + 4.6);
        s.hipped(SHINGLE, [c[0], c[1], 27.6, 9.6], [top + 4.5, top + 8.]);
        for i in 0..5 {
            pane(
                s,
                LIME,
                Vec3::new(-103. + 4.6 * i as f32, top + 1.2, -9.96),
                Vec2::Y,
                [1.4, 2.2],
            );
        }
    }
}

fn path(s: &mut Site) {
    let line = [
        (-72., 8., 25.),
        (-62., 18., 25.4),
        (-50., 14., 33.),
        (-46., 2., 36.2),
    ];
    for w in line.windows(2) {
        s.beam(
            PAVING,
            Vec3::new(w[0].0, w[0].2, w[0].1),
            Vec3::new(w[1].0, w[1].2, w[1].1),
            1.3,
        );
    }
}

fn flag(s: &mut Site, p: Vec2, y: f32) {
    s.beam(LIME, point(p, y), point(p, y + 12.), 0.14);
    s.block(
        [34, 50, 110],
        [p.x + 2.4, p.y, 4.6, 0.08],
        y + 8.6,
        y + 11.6,
    );
    s.block(
        [196, 48, 48],
        [p.x + 2.4, p.y, 4.6, 0.12],
        y + 9.8,
        y + 10.4,
    );
    s.block(
        [196, 48, 48],
        [p.x + 2.4, p.y, 0.6, 0.12],
        y + 8.6,
        y + 11.6,
    );
}
