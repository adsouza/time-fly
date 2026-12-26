//! The castle of Gjirokastra, half a kilometre of wall on a ridge no wider than a street in places,
//! with a stone town spread out under it. The walls stand on the outline of the map.
//!
//! `+x` runs along the ridge to the north-east, `+z` is the south-east side.
use super::*;

const GREY: Colour = [158, 156, 144];
const GREY_DARK: Colour = [128, 126, 116];
const SLATE: Colour = [142, 146, 144];
const TURF: Colour = [116, 126, 76];

const OLD: [[f32; 2]; 20] = [
    [-22., 34.],
    [-15., 35.],
    [54., 36.],
    [59., 41.],
    [69., 40.],
    [74., 29.],
    [131., 26.],
    [156., 30.],
    [159., 0.],
    [157., -31.],
    [141., -37.],
    [124., -40.],
    [112., -37.],
    [90., -34.],
    [79., -37.],
    [66., -39.],
    [53., -39.],
    [-22., -38.],
    [-31., -10.],
    [-31., 14.],
];
const WHOLE: [[f32; 2]; 47] = [
    [-97., 22.],
    [-42., 32.],
    [-35., 33.],
    [-28., 41.],
    [-21., 37.],
    [-15., 35.],
    [54., 36.],
    [59., 41.],
    [69., 40.],
    [74., 29.],
    [131., 26.],
    [156., 30.],
    [203., 28.],
    [207., 32.],
    [214., 32.],
    [218., 26.],
    [243., 17.],
    [251., 10.],
    [246., 3.],
    [236., 5.],
    [230., -15.],
    [220., -23.],
    [212., -16.],
    [197., -22.],
    [191., -17.],
    [157., -31.],
    [141., -37.],
    [124., -40.],
    [112., -37.],
    [90., -34.],
    [79., -37.],
    [66., -39.],
    [53., -39.],
    [-22., -38.],
    [-49., -33.],
    [-48., -21.],
    [-97., -8.],
    [-109., -13.],
    [-131., -4.],
    [-162., 1.],
    [-210., 1.],
    [-240., -2.],
    [-251., 13.],
    [-230., 24.],
    [-156., 20.],
    [-135., 24.],
    [-99., 31.],
];

pub(super) fn castle(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let line: Vec<Vec2> = if stage == "zenebisi" {
        OLD.map(Vec2::from).to_vec()
    } else {
        WHOLE.map(Vec2::from).to_vec()
    };
    let top = if stage == "zenebisi" { 11. } else { 15. };
    s.with_finish(Finish::Stone, |s| {
        let floor = if stage == "zenebisi" { 3. } else { 8. };
        s.polygon(TURF, &line, 0., floor);
        each_side(&line, |a, b, _| {
            rampart(s, GREY, [a, b], [0., top], 2.6, 2.4)
        });
        for (i, p) in towers(stage).into_iter().enumerate() {
            tower(s, p, top + 1.6, i);
        }
        inside(s, stage, floor);
    });
    if stage == "now" {
        clock(s, 8.);
        plane(s, 8.);
    }
}

fn towers(stage: &str) -> Vec<Vec2> {
    let old = [
        [156., 28.],
        [64., 38.],
        [141., -36.],
        [60., -38.],
        [-24., -36.],
        [-24., 35.],
    ];
    let new = [
        [246., 10.],
        [216., -20.],
        [-104., 24.],
        [-104., -10.],
        [-240., 9.],
    ];
    let mut all = old.map(Vec2::from).to_vec();
    if stage != "zenebisi" {
        all.extend(new.map(Vec2::from));
    }
    all
}

fn tower(s: &mut Site, p: Vec2, top: f32, i: usize) {
    if i.is_multiple_of(3) {
        s.post(
            GREY_DARK,
            p,
            &[(8., 0.), (6.8, top - 1.), (7.2, top - 0.8), (7.2, top)],
            s.steps(16, 10, 7),
        );
    } else {
        s.taper(GREY_DARK, [p.x, p.y, 13., 13.], 0., top, [11.6, 11.6]);
        s.teeth(GREY_DARK, [p.x, p.y, 11.6, 11.6], top, 2.6);
    }
}

fn inside(s: &mut Site, stage: &str, y: f32) {
    if stage == "zenebisi" {
        for i in 0..14 {
            let p = Vec2::new(-8. + 11.4 * i as f32, if i % 2 == 0 { 14. } else { -14. });
            s.placed(p, 0.2 * spread(i), |s| {
                s.block(GREY, [0., 0., 8., 6.4], 0., y + 4.);
                hip(s, SLATE, [0., 0., 8., 6.4], y + 4., 1.8);
            });
        }
        return;
    }
    // The long vaulted halls, a tomb with a dome, and the prison added in 1932.
    s.block(GREY, [20., 14., 74., 20.], 0., y + 6.4);
    for k in 0..s.steps(9, 6, 3) {
        let n = s.steps(9, 6, 3);
        let x = 20. + 74. * ((k as f32 + 0.5) / n as f32 - 0.5);
        s.panel(NIGHT, Vec2::new(x, 4.), Vec2::NEG_Y, [4.6, 5.], y);
    }
    s.block(GREY, [-70., 6., 44., 22.], 0., y + 4.);
    let tomb = Vec2::new(-128., 9.);
    s.post(GREY, tomb, &[(4., y - 1.), (4., y + 4.)], 8);
    s.post(
        SLATE,
        tomb,
        &[(4.4, y + 4.), (3.2, y + 6.), (0., y + 7.4)],
        8,
    );
    if stage == "now" {
        s.block([190, 184, 168], [36., -20., 40., 11.], 0., y + 8.);
        hip(s, SLATE, [36., -20., 40., 11.], y + 8., 2.4);
        s.placed(Vec2::new(36., -20.), 0., |s| {
            for f in 0..2 {
                windows(s, GREY_DARK, [40., 11.], y + 1.4 + 3.4 * f as f32, 1.5);
            }
        });
        // The stage of the folk festival.
        s.block(FLAGS, [104., 0., 24., 18.], 0., y + 1.);
        for x in [94., 104., 114.] {
            s.placed(Vec2::new(x, -8.), 0., |s| {
                s.bay(
                    PALE_STONE,
                    Vec2::ZERO,
                    y + 1.,
                    [6.6, y + 7.6, y + 9.4],
                    [3., 1.2],
                    false,
                );
            });
        }
    }
    for i in 0..s.steps(16, 10, 5) {
        let p = Vec2::new(-215. + 27. * i as f32, 10. + 3. * spread(i));
        s.tree(p, y - 0.1, 5. + 2. * spread(i * 3));
    }
}

/// The clock tower at the eastern end.
fn clock(s: &mut Site, y: f32) {
    let p = Vec2::new(196., 2.);
    s.taper(GREY, [p.x, p.y, 6.6, 6.6], 0., y + 13., [5.4, 5.4]);
    s.block(GREY_DARK, [p.x, p.y, 6., 6.], y + 13., y + 13.6);
    for out in WAYS {
        let at = p + out * 2.6;
        s.placed(at, facing(out), |s| {
            s.bay(
                GREY,
                Vec2::ZERO,
                y + 13.6,
                [2.4, y + 17., y + 18.4],
                [3., 0.6],
                false,
            );
        });
        let n = s.steps(14, 8, 6);
        let dial: Vec<_> = (0..n).map(|i| 1.3 * radial(i, n)).collect();
        s.relief(LIME, point(p + out * 2.86, y + 11.), out, &dial, 0.1);
    }
    s.post(
        SLATE,
        p,
        &[(4.1, y + 18.4), (2.8, y + 20.4), (0., y + 22.)],
        8,
    );
}

/// An American jet of the 1950s that came down in 1957 and has been on show ever since.
fn plane(s: &mut Site, y: f32) {
    let tin = [176, 178, 176];
    s.placed(Vec2::new(148., 14.), 0.5, |s| {
        let y = y + 1.5;
        s.beam(tin, Vec3::new(-5., y, 0.), Vec3::new(5., y, 0.), 0.7);
        s.block(tin, [-0.4, 0., 2., 11.6], y - 0.2, y + 0.06);
        s.block(tin, [-4.6, 0., 1.2, 4.], y + 0.5, y + 0.66);
        s.taper(tin, [-4.6, 0., 1.6, 0.2], y, y + 2.2, [0.9, 0.2]);
        for z in [-2., 2.] {
            s.beam(
                GREY_DARK,
                Vec3::new(-0.4, y - 1.6, z),
                Vec3::new(-0.4, y, z),
                0.12,
            );
        }
    });
}
