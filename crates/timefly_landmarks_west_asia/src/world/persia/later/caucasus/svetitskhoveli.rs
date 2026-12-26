//! Svetitskhoveli at Mtskheta, the coronation church of the Georgian kings, in a court with a
//! toothed wall and eight towers. King Vakhtang's basilica stood here first; the architect
//! Arsukidze built the great church round it.
//!
//! `+x` is east, `+z` south. The church stands south of the court's middle.
use super::*;

const YELLOW: Colour = [206, 178, 126];
const GREEN: Colour = [160, 164, 128];
const COBBLE: Colour = [164, 152, 132];
const AT: Vec2 = Vec2::new(2.6, 18.);
/// The wall's corners, clockwise from the north-west.
const WALL: [[f32; 2]; 13] = [
    [-62., -59.],
    [-30., -58.],
    [-9., -63.],
    [62., -49.],
    [60., 10.],
    [54., 62.],
    [-12., 60.],
    [-21., 60.],
    [-59., 59.],
    [-58., 15.],
    [-63., 3.],
    [-63., -15.],
    [-63., -24.],
];

pub(super) fn cathedral(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    s.block(TURF, [0., 0., 134., 134.], 0., LOW);
    s.block(FLAGS, [-30., 16., 60., 9.], 0., LOW + 0.05);
    if stage == "basilica" {
        s.placed(AT, 0., basilica);
        return;
    }
    s.placed(AT, 0., |s| church(s, stage));
    if stage == "now" {
        court(s);
    }
}

fn basilica(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        s.block(YELLOW, [0., 0., 40., 21.], 0., 7.);
        s.taper(CLAY, [0., 0., 41., 22.], 7., 9.4, [41., 11.]);
        s.block(YELLOW, [0., 0., 39.6, 10.], 7., 12.);
        saddle(s, CLAY, [0., 0., 39.6, 10.], 12., 3.2);
        for z in [-1., 1.] {
            for i in 0..s.steps(8, 8, 0) {
                let x = -16.6 + 4.7 * i as f32;
                s.panel(NIGHT, Vec2::new(x, 10.5 * z), Vec2::Y * z, [1.1, 2.2], 3.);
                s.panel(NIGHT, Vec2::new(x, 5. * z), Vec2::Y * z, [1., 1.6], 9.8);
            }
        }
        for z in [-5.6, 0., 5.6] {
            s.panel(NIGHT, Vec2::new(-20., z), Vec2::NEG_X, [2., 3.6], LOW);
        }
    });
}
const CLAY: Colour = [168, 96, 68];

fn church(s: &mut Site, stage: &str) {
    s.with_finish(Finish::Stone, |s| {
        let look = [YELLOW, SLAB];
        cruciform(
            s,
            look,
            Cross4 {
                size: [53.4, 27.],
                arms: [11.6, 11.6],
                at: 7.,
                low: 14.5,
                high: 24.,
                rise: 5.4,
            },
        );
        // The porch before the west door, and the high middle of the front over it.
        s.block(YELLOW, [-31., 0., 9., 12.], 0., 8.);
        saddle(s, SLAB, [-31., 0., 9., 12.], 8., 3.);
        s.panel(NIGHT, Vec2::new(-35.5, 0.), Vec2::NEG_X, [4., 6.2], LOW);
        arcades(s);
        let mid = Vec2::new(7., 0.);
        s.block(YELLOW, [7., 0., 12.4, 12.4], 23., 29.);
        match stage {
            "arsukidze" => crown(s, [GREEN, SLAB], mid, [5.9, 28.8, 43., 54.], 16),
            "fallen" => {
                for i in 0..10 {
                    let q = mid + radial(i, 10) * 5.;
                    s.block(GREEN, [q.x, q.y, 2.6, 2.6], 28.8, 30. + 2.6 * spread(i));
                }
            }
            _ => crown(s, [GREEN, SLAB], mid, [5.9, 28.8, 39.6, 49.], 16),
        }
        if stage == "fallen" {
            for i in 0..14 {
                let q = Vec2::new(24. * spread(i * 3) - 6., 15. + 5. * spread(i * 5));
                s.block(COBBLE, [q.x, q.y, 2.4, 2.], 0., LOW + 1.6 * spread(i * 7));
            }
        }
    });
}

/// Rows of tall blind arches, the tallest in the middle, on the walls of the church.
fn arcades(s: &mut Site) {
    if !s.near() {
        return;
    }
    let shade = [186, 156, 106];
    for z in [-1., 1.] {
        for i in 0..11 {
            let x = -24.2 + 4.84 * i as f32;
            if (x - 7.).abs() < 6.2 {
                continue;
            }
            s.panel(shade, Vec2::new(x, 13.5 * z), Vec2::Y * z, [3.7, 12.4], LOW);
            s.panel(NIGHT, Vec2::new(x, 13.55 * z), Vec2::Y * z, [1., 3.4], 7.);
            s.panel(NIGHT, Vec2::new(x, 5.75 * z), Vec2::Y * z, [0.9, 2.6], 20.2);
        }
    }
    for x in [-26.7, 26.7] {
        for z in [-10., 10.] {
            s.panel(
                shade,
                Vec2::new(x, z),
                Vec2::X * x.signum(),
                [4.4, 11.6],
                LOW,
            );
        }
    }
}

/// The wall King Erekle put round the court, its towers, and the gate with a bell loft.
fn court(s: &mut Site) {
    let line = WALL.map(Vec2::from);
    s.with_finish(Finish::Stone, |s| {
        each_side(&line, |a, b, _| {
            if a.x < -62. && b.x < -62. && a.y < -14. {
                return;
            }
            rampart(s, COBBLE, [a, b], [0., 7.4], 1.6, 1.);
        });
        for i in [0, 2, 3, 4, 5, 8] {
            let p = line[i];
            s.post(
                COBBLE,
                p,
                &[(3.7, 0.), (3.3, 9.4), (3.5, 9.6), (3.5, 10.6)],
                s.steps(16, 10, 7),
            );
        }
        for p in [[-30., -61.], [-16., 62.4]] {
            s.taper(COBBLE, [p[0], p[1], 6., 6.], 0., 11., [5.6, 5.6]);
            s.teeth(COBBLE, [p[0], p[1], 5.6, 5.6], 11., 1.3);
        }
        s.placed(Vec2::new(-62.6, -19.6), 0.5 * PI, |s| {
            s.bay(COBBLE, Vec2::ZERO, 0., [3.6, 5., 9.], [5., 5.], false);
            hip(s, SLAB, [0., 0., 8.6, 5.], 9., 2.);
        });
    });
    for i in 0..s.steps(16, 10, 5) {
        let p = Vec2::new(-50. + 100. * spread(i * 3), -46. + 34. * spread(i * 5 + 1));
        s.cypress(p, LOW, 7. + 4. * spread(i));
    }
}
