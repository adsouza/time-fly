//! The two churches on the square of Tlacotalpan, a river town where everybody paints their house and the
//! river comes in to look at it. `-x` is east.
use super::*;

const BLUE: Colour = [112, 158, 200];
const CORAL: Colour = [218, 142, 118];
const TILES: Colour = [182, 96, 68];

pub(super) fn square(s: &mut Site) {
    let late = s.phase == Some("both");
    s.placed(Vec2::new(-57., 41.), 1.833, |s| candelaria(s));
    if late {
        s.placed(Vec2::new(44.6, -24.8), 0., |s| cristobal(s));
        kiosk(s);
        s.block(LIME, [-24., -14., 60., 50.], 0., 0.63);
        for i in 0..10 {
            let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / 10.) * 20.;
            palm(
                s,
                Vec2::new(-27. + 1.2 * v.x, -16. + v.y),
                9. + (i % 3) as f32,
                i,
            );
        }
    } else {
        for i in 0..6 {
            palm(
                s,
                Vec2::new(-40. + 12. * i as f32, -20. - 6. * (i % 2) as f32),
                10. + (i % 3) as f32,
                i,
            );
        }
        for i in 0..3 {
            // Houses with a roof of leaves, from before the rule about fires.
            let c = [20. + 14. * i as f32, -6. - 12. * (i % 2) as f32, 9., 6.];
            s.block(LIME, c, 0., 2.8);
            s.ridged([176, 150, 100], [c[0], c[1], 10.6, 7.8], 2.7, 3.2);
            pane(s, OAK, Vec3::new(c[0], 0.2, c[1] + 3.), Vec2::Y, [1.2, 2.1]);
        }
    }
    folk(
        s,
        &[
            (-30., -6.),
            (-31., -5.),
            (-12., -26.),
            (0., -20.),
            (1., -21.),
            (-48., 18.),
        ],
        0.63,
    );
}

/// The Virgin of the candles, in coral from the reef. She goes out on a boat every February.
fn candelaria(s: &mut Site) {
    body(s, [CORAL, LIME], [-20., 22.], [0., 5.4], 9.);
    body(s, [CORAL, LIME], [2., 13.], [0., 10.], 8.6);
    dome(s, [LIME, CORAL], Vec2::new(7.5, 0.), 4.6, [9.4, 1.8, 4.4]);
    s.block(CORAL, [-20.6, 0., 1.6, 12.], 0., 10.6);
    s.block(CORAL, [-20.6, 0., 1.6, 7.], 10.5, 12.6);
    Front {
        x: -21.4,
        z: 0.,
        wide: 3.4,
        rows: &[6.4, 10.],
        stone: LIME,
        columns: 1,
    }
    .build(s);
    Tower {
        at: Vec2::new(-18.4, -7.4),
        half: 2.3,
        foot: 9.4,
        wall: CORAL,
        trim: LIME,
        tiers: &[Tier(2., 4.4, 1), Tier(1.5, 3., 1)],
        bells: true,
        cap: (CORAL, 2.),
    }
    .build(s);
}

/// Saint Christopher's, in white and blue.
fn cristobal(s: &mut Site) {
    body(s, [LIME, BLUE], [-18., 21.], [0., 14.], 9.);
    body(s, [LIME, BLUE], [-20., 20.], [0., 6.4], 13.);
    dome(s, [LIME, BLUE], Vec2::new(11., 0.), 5.2, [13.6, 2.6, 5.]);
    s.block(LIME, [-20.6, 0., 2.4, 30.], 0., 11.);
    cornice(s, BLUE, [-20.6, 0., 2.4, 30.], 11.);
    s.block(LIME, [-20.6, 0., 2.4, 12.], 10.9, 15.);
    cornice(s, BLUE, [-20.6, 0., 2.4, 12.], 15.);
    for z in [-14., -10., -6., 6., 10., 14.] {
        s.block(BLUE, [-22., z, 0.5, 0.9], 0.6, 10.9);
    }
    for z in [-12., 0., 12.] {
        s.light(
            BLUE,
            Vec3::new(-21.9, 0.6, z),
            Vec2::NEG_X,
            [3.4, 6.2],
            false,
        );
        s.light(OAK, Vec3::new(-22., 0.6, z), Vec2::NEG_X, [2.6, 5.4], false);
    }
    let p = Vec2::new(-19.6, -12.6);
    Tower {
        at: p,
        half: 2.9,
        foot: 11.4,
        wall: LIME,
        trim: BLUE,
        tiers: &[Tier(2.6, 5.4, 1), Tier(2.1, 4.4, 1)],
        bells: true,
        cap: (BLUE, 2.8),
    }
    .build(s);
    s.medal(DARK, point(p, 9.4) - 2.98 * Vec3::X, Vec2::NEG_X, 0.9);
    s.medal(LIME, point(p, 9.4) - 3.02 * Vec3::X, Vec2::NEG_X, 0.75);
}

/// The bandstand: thin columns, horseshoe arches and a hat.
fn kiosk(s: &mut Site) {
    let p = Vec2::new(-27.5, -16.);
    s.post(LIME, p, &[(4.6, 0.), (4.6, 1.6), (0., 1.6)], 8);
    for i in 0..8 {
        let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
        let w = Vec2::from_angle(TAU * (i as f32 + 1.5) / 8.);
        let [a, b] = [p + 4.2 * v, p + 4.2 * w];
        s.post(BLUE, a, &[(0.14, 1.6), (0.12, 4.6)], 6);
        s.beam(LIME, point(a, 5.), point(b, 5.), 0.24);
        s.rod(BLUE, point(a, 4.), point(a.lerp(b, 0.3), 4.8), 0.07);
        s.rod(BLUE, point(b, 4.), point(b.lerp(a, 0.3), 4.8), 0.07);
        s.rod(DARK, point(a, 2.5), point(b, 2.5), 0.05);
    }
    s.post(
        TILES,
        p,
        &[(5., 5.1), (3.4, 6.2), (1.4, 6.8), (1.2, 7.8), (0., 9.)],
        8,
    );
}

fn palm(s: &mut Site, p: Vec2, h: f32, i: usize) {
    s.post(
        [168, 156, 138],
        p,
        &[(0.3, 0.), (0.22, 0.2 * h), (0.2, h)],
        6,
    );
    let n = s.steps(9, 6, 4);
    for k in 0..n {
        let v = Vec2::from_angle(TAU * k as f32 / n as f32 + i as f32);
        let part = s.m.part([82, 124, 66]);
        let [a, b, c] = [
            point(p, h),
            point(p + 1.7 * v, h + 0.7),
            point(p + 3.3 * v, h - 0.9),
        ];
        let w = 0.42 * point(v.perp(), 0.);
        face(part, &[a, b - w, c, b + w], Vec3::Y);
        face(part, &[a, b + w, c, b - w], Vec3::NEG_Y);
    }
}
