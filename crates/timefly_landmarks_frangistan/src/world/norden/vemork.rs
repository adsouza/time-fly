//! Vemork, once the biggest power station anywhere. The water came down eleven pipes from the top of the
//! hill. `+z` is south, up the hill; the gorge is at `-z`.
use super::*;

const GRANITE: Colour = [172, 166, 156];
/// The hill, brown and green.
const HILL: Colour = [116, 126, 92];
const PALE: Colour = [206, 198, 180];
const PIPE: Colour = [92, 98, 96];

pub(super) fn plant(s: &mut Site) {
    let busy = s.phase == Some("plant");
    s.block(FLAGS, [0., -14., 124., 36.], 0., 0.63);
    hall(s);
    pipes(s);
    if busy {
        hydrogen(s);
        folk(
            s,
            &[(-30., -20.), (-31., -19.), (4., -16.), (40., -14.)],
            0.63,
        );
    } else {
        // Only the floor's left, and under it the cellar everybody talks about.
        s.block([150, 146, 138], [38., -33., 34., 32.], 0., 0.9);
        s.block(PALE, [38., -30., 14., 10.], 0.8, 4.2);
        s.block(COPPER, [38., -30., 14.8, 10.8], 4.1, 4.6);
        glaze(s, None, [38., -30., 14., 10.], &[1.4], [2.4, 2.2, 3.4]);
        folk(
            s,
            &[
                (20., -22.),
                (21., -23.),
                (22., -21.6),
                (18., -22.),
                (-30., -20.),
            ],
            0.63,
        );
    }
    for (i, (x, z)) in [
        (-66., -24.),
        (-70., -6.),
        (68., -10.),
        (72., 14.),
        (-74., -40.),
        (76., -36.),
        (-78., 4.),
        (80., -52.),
    ]
    .into_iter()
    .enumerate()
    {
        pine(s, Vec2::new(x, z), 15. + (i % 4) as f32, i);
    }
}

/// The hall of turbines, 110 metres of stone with tall windows, and a middle like a castle's.
fn hall(s: &mut Site) {
    let c = [0., 4., 110., 21.5];
    s.block(tone(GRANITE, -22), [0., 4., 110.8, 22.3], 0., 3.);
    s.block(GRANITE, c, 2.9, 14.);
    s.block(PALE, [0., 4., 111., 22.5], 13.4, 14.4);
    s.hipped(COPPER, [0., 4., 109., 20.6], [14.4, 17.6]);
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for (i, x) in crate::world::facade::bays(108., 22).enumerate() {
            let p = Vec3::new(x, 3.4, 4. + 10.75 * side);
            if side < 0. && x.abs() < 14. {
                continue;
            }
            s.light(PANE, p, v, [2.8, 8.6], false);
            if i % 2 == 0 {
                s.block(PALE, [x - 2.45, 4. + 10.9 * side, 1., 0.5], 0.4, 13.6);
            }
        }
    }
    // The middle, with the offices and two square towers.
    let m = [0., -12., 26., 11.];
    s.block(GRANITE, m, 0., 18.);
    s.block(PALE, [0., -12., 26.8, 11.8], 17.6, 18.6);
    s.hipped(COPPER, [0., -12., 25., 10.], [18.6, 21.6]);
    glaze(s, Some(PALE), m, &[2., 6., 10., 14.], [1.3, 2.3, 3.2]);
    for x in [-15.4, 15.4] {
        s.block(GRANITE, [x, -11., 6., 8.], 0., 22.4);
        s.block(PALE, [x, -11., 6.8, 8.8], 22., 22.9);
        glaze(
            s,
            None,
            [x, -11., 6., 8.],
            &[4., 9., 14., 18.6],
            [0.9, 2., 3.],
        );
    }
    s.light(
        OAK,
        Vec3::new(0., 0.6, -17.54),
        Vec2::NEG_Y,
        [3., 4.4],
        false,
    );
}

/// Eleven pipes, going up the hill side by side. They're so steep that you'd fall down them.
fn pipes(s: &mut Site) {
    let rise = 0.52;
    let [a, b] = [16., 84.];
    let top = rise * (b - a);
    s.taper(
        HILL,
        [6., b + 6., 150., 2. * (b - a) + 12.],
        0.,
        top,
        [64., 12.],
    );
    // The house for the valves, at the top.
    s.block(GRANITE, [6., b + 6., 48., 7.], top - 0.2, top + 6.);
    s.hipped(COPPER, [6., b + 6., 49., 8.], [top + 6., top + 8.6]);
    for i in 0..11 {
        let x = 6. + 3.8 * (i as f32 - 5.);
        let r = if i == 10 { 1.2 } else { 0.9 };
        let lift = 1.6;
        let at = |z: f32| Vec3::new(x, lift + rise * (z - a), z);
        s.beam(PIPE, Vec3::new(x, 1.8, 13.), at(a + 2.), r);
        s.beam(PIPE, at(a + 2.), at(b), r);
        if s.near() {
            for k in 1..6 {
                let z = a + (b - a) * k as f32 / 6.;
                let y = lift + rise * (z - a);
                s.block(FLAGS, [x, z, 2.2, 1.2], y - 2.2, y - 0.4);
            }
        }
    }
}

/// The hydrogen plant of 1929, seven floors, with the heavy water at the bottom.
fn hydrogen(s: &mut Site) {
    let c = [38., -33., 34., 32.];
    s.block(PALE, c, 0., 28.);
    s.block(tone(PALE, -24), [38., -33., 34.8, 32.8], 27.4, 28.6);
    s.block(PALE, [38., -33., 14., 12.], 28.5, 33.);
    glaze(
        s,
        None,
        c,
        &[1.6, 5.6, 9.6, 13.6, 17.6, 21.6, 25.],
        [2.2, 2.4, 3.8],
    );
    for x in [30., 38., 46.] {
        s.post(
            PIPE,
            Vec2::new(x, -24.),
            &[(0.9, 28.4), (0.9, 34.), (0., 34.6)],
            8,
        );
    }
}
