//! The clock tower on the Schlossberg, whose long hand tells the hour. `+x` looks north-north-east.
use super::*;

const WALL: Colour = [236, 228, 208];
const ROOF: Colour = [122, 62, 50];
const GALLERY: Colour = [112, 76, 52];
const HALF: f32 = 5.2;
const TOP: f32 = 17.;

pub(super) fn clock(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(FLAGS, [0., 0., 22., 24.], -8., LOW);
    let w = 2. * HALF;
    s.with_finish(Finish::Plaster, |s| {
        s.block(WALL, [0., 0., w, w], 0., TOP);
        s.block([206, 196, 176], [0., 0., w + 0.5, w + 0.5], 0., 1.6);
        s.block(WALL, [-HALF - 2., 2., 5., 5.], 0., 9.);
        s.taper(ROOF, [-HALF - 2., 2., 5.6, 5.6], 9., 12., [2., 0.2]);
    });
    dials(s, phase == "three");
    gallery(s);
    roof(s);
    if phase != "now" {
        walls(s);
    } else {
        flowers(s);
    }
}

/// Dials more than 5 m wide. Only the hour hand was there at first, so it stayed the long one.
fn dials(s: &mut Site, three: bool) {
    for v in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        let at = |out: f32, u: f32, y: f32| point(v * (HALF + out) + v.perp() * u, y);
        s.square_pane(PANE, at(0.05, 2.6, 4.), v, [1., 1.5]);
        s.square_pane(PANE, at(0.05, -2.6, 4.), v, [1., 1.5]);
        if three && v == Vec2::X {
            continue;
        }
        s.medal(DARK, at(0.05, 0., 12.4), v, 2.8);
        s.medal([240, 236, 222], at(0.1, 0., 12.4), v, 2.6);
        s.medal(WALL, at(0.15, 0., 12.4), v, 1.5);
        if s.near() {
            for i in 0..12 {
                let a = TAU * i as f32 / 12.;
                let (u, y) = (2.05 * a.sin(), 12.4 + 2.05 * a.cos());
                s.medal(DARK, at(0.16, u, y), v, 0.2);
            }
        }
        let hub = at(0.3, 0., 12.4);
        let long = at(0.3, 1.9, 13.6);
        s.beam(GOLD, hub, long, 0.13);
        s.medal(GOLD, at(0.34, 1.9, 13.6), v, 0.36);
        if !three {
            s.beam(GOLD, hub, at(0.3, -0.5, 11.), 0.12);
        }
    }
    let arms = Vec3::new(0., 5.6, HALF + 0.08);
    s.square_pane([190, 60, 52], arms, Vec2::Y, [1.8, 2.2]);
}

/// The wooden walk all round, where the fire watch went on its rounds.
fn gallery(s: &mut Site) {
    let r = HALF + 1.5;
    s.with_finish(Finish::Timber, |s| {
        s.block(GALLERY, [0., 0., 2. * r, 2. * r], TOP - 0.1, TOP + 0.3);
        for v in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            for y in [0.3, 1.3] {
                let [a, b] = [-1., 1.].map(|k| point(v * r + v.perp() * k * r, TOP + y));
                s.beam(GALLERY, a, b, 0.12);
            }
            for u in bays(2. * r, s.steps(8, 6, 4)) {
                let p = v * r + v.perp() * u;
                s.beam(GALLERY, point(p, TOP), point(p, TOP + 3.2), 0.12);
                let q = v * HALF + v.perp() * u;
                s.beam(GALLERY, point(q, TOP - 1.8), point(p, TOP), 0.13);
            }
        }
        let k = 2. * HALF - 0.6;
        s.block([206, 190, 158], [0., 0., k, k], TOP + 0.3, TOP + 3.2);
    });
}

fn roof(s: &mut Site) {
    let r = 2. * HALF + 4.2;
    s.taper(ROOF, [0., 0., r, r], TOP + 3.1, TOP + 8.6, [2.6, 2.6]);
    s.block(GALLERY, [0., 0., 2., 2.], TOP + 8.4, TOP + 9.8);
    s.taper(ROOF, [0., 0., 2.8, 2.8], TOP + 9.8, TOP + 11.4, [0.1, 0.1]);
    // Bay windows in the roof, one for each bell.
    for v in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        let p = v * 4.4;
        s.block(ROOF, [p.x, p.y, 2., 2.], TOP + 4., TOP + 6.2);
        s.light(DARK, point(p + v * 1.05, TOP + 4.6), v, [1.2, 1.3], false);
    }
    s.rod(GOLD, Vec3::Y * (TOP + 11.2), Vec3::Y * (TOP + 12.8), 0.06);
}

/// The fortress's wall, till Napoleon had it blown up. The town paid to keep its clock.
fn walls(s: &mut Site) {
    let c = [176, 160, 134];
    s.with_finish(Finish::Stone, |s| {
        for line in [
            [Vec2::new(4., HALF), Vec2::new(8., 46.)],
            [Vec2::new(4., -HALF), Vec2::new(0., -46.)],
        ] {
            s.strip(c, line, [-10., 7.], 2.4);
            s.merlons(c, line, 7., 2.6, [1.4, 1.2, 0.8]);
        }
        tower(s, [c, ROOF], Vec2::new(8., 46.), 4.4, [11., 16.]);
    });
}

fn flowers(s: &mut Site) {
    for (x, z) in [(-9., 9.), (0., 9.6), (9., 9.)] {
        s.block([92, 128, 70], [x, z, 6., 2.6], 0., LOW + 0.1);
        s.block([208, 72, 78], [x, z, 5., 1.7], 0., LOW + 0.3);
    }
    for (i, (x, z)) in [(-14., 16.), (-16., -12.), (12., -16.)]
        .into_iter()
        .enumerate()
    {
        tree(s, Vec2::new(x, z), 8. + i as f32, i);
    }
}
