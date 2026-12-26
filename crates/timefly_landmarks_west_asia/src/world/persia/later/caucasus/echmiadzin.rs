//! The mother church of Etchmiadzin, by tradition the oldest cathedral there is: a square of stone
//! with a round end on every side, a dome in the middle and four red belfries round it.
//!
//! `+x` is the altar's end, a little south of east.
use super::*;

const STONE_GREY: Colour = [178, 166, 150];
const RED_TUFA: Colour = [170, 98, 78];
const CAP: Colour = [162, 148, 132];

pub(super) fn cathedral(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    s.block(TURF, [0., 0., 76., 60.], 0., LOW);
    s.block(FLAGS, [0., 0., 74., 44.], 0., LOW + 0.05);
    let x = -3.4;
    let look = [STONE_GREY, CAP];
    s.with_finish(Finish::Stone, |s| {
        s.placed(Vec2::new(x, 0.5), 0., |s| {
            s.block(STONE_GREY, [0., 0., 27., 23.6], 0., 11.);
            s.taper(CAP, [0., 0., 27.6, 24.2], 11., 13.4, [17., 14.]);
            for (i, out) in WAYS.into_iter().enumerate() {
                end(s, out, if i % 2 == 0 { 13.4 } else { 12.2 }, stage);
            }
            s.block(STONE_GREY, [0., 0., 10.4, 10.4], 12., 16.4);
            crown(s, look, Vec2::ZERO, [4.9, 16.2, 24.4, 33.], 12);
            sides(s);
        });
        if stage != "vahan" {
            tower(s);
        }
        if stage == "now" {
            // The treasury of 1868 behind the altar.
            s.block(STONE_GREY, [18., 0.5, 13., 23.2], 0., 7.4);
            s.taper(CAP, [18., 0.5, 13.6, 23.8], 7.4, 9., [8., 18.]);
            s.post(
                STONE_GREY,
                Vec2::new(24.4, 0.5),
                &[(3.4, 0.), (3.4, 7.4)],
                s.steps(16, 10, 6),
            );
            for z in [-7.4, 8.4] {
                s.panel(NIGHT, Vec2::new(24.5, z), Vec2::X, [1.4, 3.4], 2.4);
            }
        }
    });
    for i in 0..s.steps(14, 10, 5) {
        let z = if i % 2 == 0 { 25. } else { -25. };
        s.cypress(
            Vec2::new(-34. + 5.2 * i as f32, z),
            LOW,
            7. + 3. * spread(i),
        );
    }
}

/// A round end with its cap, and from 1682 a red belfry on its shoulder.
fn end(s: &mut Site, out: Vec2, far: f32, stage: &str) {
    let n = s.steps(5, 5, 5) * 2;
    let p = out * far;
    s.post(STONE_GREY, p, &[(4.8, 0.), (4.8, 11.)], n);
    s.post(CAP, p, &[(5.1, 11.), (0., 13.6)], n);
    s.panel(NIGHT, p + out * 4.6, out, [1.2, 3.], 5.);
    if stage != "vahan" && out.x > -0.5 {
        let q = out * (far - 1.6);
        s.post(RED_TUFA, q, &[(2., 12.), (2., 14.6)], 6);
        belfry(s, [RED_TUFA, CAP], q, [1.9, 14.4, 17.6, 21.], 6);
    }
}

fn sides(s: &mut Site) {
    if !s.near() {
        return;
    }
    for z in [-1., 1.] {
        for x in [-9.6, 9.6] {
            s.panel(NIGHT, Vec2::new(x, 11.8 * z), Vec2::Y * z, [1.3, 3.2], 5.);
            s.panel(CAP, Vec2::new(x, 11.8 * z), Vec2::Y * z, [3., 8.8], LOW);
        }
    }
}

/// The carved tower at the west door, three floors of red and grey stone.
fn tower(s: &mut Site) {
    let p = Vec2::new(-24.4, 0.);
    s.placed(p, 0., |s| {
        for out in WAYS {
            s.placed(out * 3.2, facing(out), |s| {
                s.bay(RED_TUFA, Vec2::ZERO, 0., [3.4, 5.4, 7.6], [4.2, 1.2], false);
            });
        }
        s.block(RED_TUFA, [0., 0., 8., 8.], 7.6, 8.4);
        s.block(RED_TUFA, [0., 0., 6., 6.], 8.4, 13.4);
        for out in WAYS {
            s.panel(NIGHT, out * 3., out, [2.4, 3.8], 8.8);
        }
        s.block(CAP, [0., 0., 6.8, 6.8], 13.4, 13.9);
        belfry(s, [RED_TUFA, CAP], Vec2::ZERO, [2.9, 13.9, 18.6, 23.4], 8);
        for [x, z] in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]] {
            belfry(
                s,
                [RED_TUFA, CAP],
                Vec2::new(3. * x, 3. * z),
                [0.8, 13.9, 15.4, 16.8],
                5,
            );
        }
    });
    s.block(STONE_GREY, [-18.4, 0., 6., 9.], 0., 8.);
}
